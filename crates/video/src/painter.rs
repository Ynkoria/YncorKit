use crate::Result;
use crate::device::Device;
use std::mem::ManuallyDrop;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_TEX2D_ARRAY_VPOV, D3D11_TEX2D_VPIV, D3D11_TEX2D_VPOV, D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
    D3D11_VIDEO_PROCESSOR_CAPS, D3D11_VIDEO_PROCESSOR_CONTENT_DESC, D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0, D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0, D3D11_VIDEO_PROCESSOR_ROTATION,
    D3D11_VIDEO_PROCESSOR_STREAM, D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
    D3D11_VPIV_DIMENSION_TEXTURE2D, D3D11_VPOV_DIMENSION_TEXTURE2D,
    D3D11_VPOV_DIMENSION_TEXTURE2DARRAY, ID3D11Texture2D,
    ID3D11VideoContext1, ID3D11VideoDevice, ID3D11VideoProcessor, ID3D11VideoProcessorEnumerator,
    ID3D11VideoProcessorInputView, ID3D11VideoProcessorOutputView,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709, DXGI_COLOR_SPACE_TYPE,
    DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709, DXGI_RATIONAL,
};
use windows::core::{Error, Interface};

pub const RGB: DXGI_COLOR_SPACE_TYPE = DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709;
pub const VIDEO: DXGI_COLOR_SPACE_TYPE = DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709;

pub struct Layer<'a> {
    pub texture: &'a ID3D11Texture2D,
    pub slice: u32,
    pub colors: DXGI_COLOR_SPACE_TYPE,
    pub from: RECT,
    pub to: RECT,
    pub turn: i32,
    pub is_clear: bool,
    pub strength: f32,
}

pub struct Painter {
    device: ID3D11VideoDevice,
    context: ID3D11VideoContext1,
    kinds: ID3D11VideoProcessorEnumerator,
    processor: ID3D11VideoProcessor,
    most_layers: usize,
}

impl Painter {
    pub fn new(device: &Device, size: (u32, u32), colors: DXGI_COLOR_SPACE_TYPE) -> Result<Self> {
        let rate = DXGI_RATIONAL { Numerator: 60, Denominator: 1 };
        let details = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
            InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
            InputFrameRate: rate,
            InputWidth: size.0,
            InputHeight: size.1,
            OutputFrameRate: rate,
            OutputWidth: size.0,
            OutputHeight: size.1,
            Usage: D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
        };
        let video: ID3D11VideoDevice = device.device.cast()?;
        let context: ID3D11VideoContext1 = device.context.cast()?;
        unsafe {
            let kinds = video.CreateVideoProcessorEnumerator(&details)?;
            let processor = video.CreateVideoProcessor(&kinds, 0)?;
            context.VideoProcessorSetOutputColorSpace1(&processor, colors);
            let mut limits = D3D11_VIDEO_PROCESSOR_CAPS::default();
            kinds.GetVideoProcessorCaps(&mut limits)?;
            let most_layers = limits.MaxInputStreams.max(1) as usize;
            Ok(Self { device: video, context, kinds, processor, most_layers })
        }
    }

    pub fn paint(&self, target: (&ID3D11Texture2D, u32), layers: &[Layer]) -> Result<()> {
        let layers = &layers[..layers.len().min(self.most_layers)];
        let output = self.output_view(target)?;
        let mut streams = Vec::with_capacity(layers.len());
        for (number, layer) in layers.iter().enumerate() {
            self.prepare(number as u32, layer);
            streams.push(D3D11_VIDEO_PROCESSOR_STREAM {
                Enable: true.into(),
                pInputSurface: ManuallyDrop::new(Some(self.input_view(layer)?)),
                ..Default::default()
            });
        }
        let painted =
            unsafe { self.context.VideoProcessorBlt(&self.processor, &output, 0, &streams) };
        for stream in &mut streams {
            unsafe { ManuallyDrop::drop(&mut stream.pInputSurface) };
        }
        painted
    }

    fn prepare(&self, number: u32, layer: &Layer) {
        let (context, processor) = (&self.context, &self.processor);
        unsafe {
            context.VideoProcessorSetStreamFrameFormat(
                processor,
                number,
                D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
            );
            context.VideoProcessorSetStreamAutoProcessingMode(processor, number, false);
            context.VideoProcessorSetStreamColorSpace1(processor, number, layer.colors);
            context.VideoProcessorSetStreamSourceRect(processor, number, true, Some(&layer.from));
            context.VideoProcessorSetStreamDestRect(processor, number, true, Some(&layer.to));
            context.VideoProcessorSetStreamAlpha(processor, number, layer.is_clear, layer.strength);
            let turn = D3D11_VIDEO_PROCESSOR_ROTATION(layer.turn);
            context.VideoProcessorSetStreamRotation(processor, number, layer.turn != 0, turn);
        }
    }

    fn input_view(&self, layer: &Layer) -> Result<ID3D11VideoProcessorInputView> {
        let details = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
            FourCC: 0,
            ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
            Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 {
                Texture2D: D3D11_TEX2D_VPIV { MipSlice: 0, ArraySlice: layer.slice },
            },
        };
        let mut view = None;
        unsafe {
            self.device.CreateVideoProcessorInputView(
                layer.texture,
                &self.kinds,
                &details,
                Some(&mut view),
            )?;
        }
        view.ok_or_else(Error::empty)
    }

    fn output_view(
        &self,
        (texture, slice): (&ID3D11Texture2D, u32),
    ) -> Result<ID3D11VideoProcessorOutputView> {
        let details = if slice == 0 {
            D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_VPOV { MipSlice: 0 },
                },
            }
        } else {
            D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2DARRAY,
                Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 {
                    Texture2DArray: D3D11_TEX2D_ARRAY_VPOV {
                        MipSlice: 0,
                        FirstArraySlice: slice,
                        ArraySize: 1,
                    },
                },
            }
        };
        let mut view = None;
        unsafe {
            self.device.CreateVideoProcessorOutputView(
                texture,
                &self.kinds,
                &details,
                Some(&mut view),
            )?;
        }
        view.ok_or_else(Error::empty)
    }
}

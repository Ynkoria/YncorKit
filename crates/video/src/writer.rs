use crate::clock::SECOND;
use crate::device::Device;
use crate::media::attributes;
use crate::sound_file::{add_sound, write_sound};
use crate::types::{Shape, packed_picture, packing, picture, refine};
use crate::{Codec, Quality, Result};
use std::path::Path;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET, D3D11_BIND_VIDEO_ENCODER, ID3D11Texture2D,
};
use windows::Win32::Media::MediaFoundation::{
    IMF2DBuffer, IMFDXGIBuffer, IMFMediaType, IMFSample, IMFSinkWriter, IMFVideoSampleAllocatorEx,
    MF_E_SAMPLEALLOCATOR_EMPTY, MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, MF_SA_D3D11_BINDFLAGS,
    MF_SINK_WRITER_D3D_MANAGER, MF_SINK_WRITER_DISABLE_THROTTLING, MF_TRANSCODE_CONTAINERTYPE,
    MFCreateSinkWriterFromURL, MFCreateVideoSampleAllocatorEx, MFTranscodeContainerType_FMPEG4,
    MFTranscodeContainerType_MPEG4, MFVideoFormat_NV12,
};
use windows::core::{Error, GUID, HSTRING, Interface};

const FIRST_FRAMES: u32 = 4;
const MOST_FRAMES: u32 = 24;

pub type Pair = [i16; 2];

pub struct Packing {
    pub codec: Codec,
    pub quality: Quality,
    pub bits: Option<u32>,
    pub shape: Shape,
    pub has_sound: bool,
    pub is_live: bool,
}

impl Packing {
    fn container(&self) -> &'static GUID {
        if self.is_live && self.codec.survives_cuts() {
            &MFTranscodeContainerType_FMPEG4
        } else {
            &MFTranscodeContainerType_MPEG4
        }
    }
}

pub struct Frame {
    sample: IMFSample,
    pub texture: ID3D11Texture2D,
    pub slice: u32,
}

pub struct Writer {
    sink: IMFSinkWriter,
    frames: IMFVideoSampleAllocatorEx,
    picture: u32,
    sound: Option<u32>,
    rate: u32,
}

unsafe impl Send for Writer {}
unsafe impl Sync for Writer {}
unsafe impl Send for Frame {}

impl Writer {
    pub fn create(path: &Path, packing: &Packing, device: &Device) -> Result<Self> {
        Self::open(path, packing, device, true).or_else(|_| Self::open(path, packing, device, false))
    }

    fn open(path: &Path, packing: &Packing, device: &Device, is_refined: bool) -> Result<Self> {
        let shape = packing.shape;
        let raw = picture(MFVideoFormat_NV12, shape)?;
        let settings = attributes()?;
        unsafe {
            settings.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            settings.SetUINT32(&MF_SINK_WRITER_DISABLE_THROTTLING, 1)?;
            settings.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, packing.container())?;
            settings.SetUnknown(&MF_SINK_WRITER_D3D_MANAGER, &device.manager)?;
            let path = HSTRING::from(path.as_os_str());
            let sink = MFCreateSinkWriterFromURL(&path, None, &settings)?;
            let picture = sink.AddStream(&packed_picture(packing.codec, shape, packing.bits)?)?;
            let details = self::packing(packing.codec, packing.quality, packing.bits, shape.rate)?;
            if is_refined {
                refine(&details, packing.codec, shape)?;
            }
            sink.SetInputMediaType(picture, &raw, &details)?;
            let sound = if packing.has_sound {
                Some(add_sound(&sink, packing.quality)?)
            } else {
                None
            };
            sink.BeginWriting()?;
            let frames = frame_source(&raw, device)?;
            Ok(Self { sink, frames, picture, sound, rate: shape.rate })
        }
    }

    pub fn has_sound(&self) -> bool {
        self.sound.is_some()
    }

    pub fn empty_frame(&self) -> Result<Option<Frame>> {
        let sample = match unsafe { self.frames.AllocateSample() } {
            Ok(sample) => sample,
            Err(error) if error.code() == MF_E_SAMPLEALLOCATOR_EMPTY => return Ok(None),
            Err(error) => return Err(error),
        };
        let (texture, slice) = texture_of(&sample)?;
        Ok(Some(Frame { sample, texture, slice }))
    }

    pub fn write_frame(&self, frame: &Frame, number: u64) -> Result<()> {
        let time = |number: u64| number as i64 * SECOND / i64::from(self.rate);
        unsafe {
            let buffer = frame.sample.GetBufferByIndex(0)?;
            buffer.SetCurrentLength(buffer.cast::<IMF2DBuffer>()?.GetContiguousLength()?)?;
            frame.sample.SetSampleTime(time(number))?;
            frame.sample.SetSampleDuration(time(number + 1) - time(number))?;
            self.sink.WriteSample(self.picture, &frame.sample)
        }
    }

    pub fn write_sound(&self, place: u64, sound: &[Pair]) -> Result<()> {
        let Some(stream) = self.sound else {
            return Ok(());
        };
        write_sound(&self.sink, stream, place, sound)
    }

    pub fn finish(&self) -> Result<()> {
        unsafe { self.sink.Finalize() }
    }
}

pub fn texture_of(sample: &IMFSample) -> Result<(ID3D11Texture2D, u32)> {
    unsafe {
        let buffer: IMFDXGIBuffer = sample.GetBufferByIndex(0)?.cast()?;
        let mut texture = std::ptr::null_mut();
        buffer.GetResource(&ID3D11Texture2D::IID, &mut texture)?;
        if texture.is_null() {
            return Err(Error::empty());
        }
        Ok((ID3D11Texture2D::from_raw(texture), buffer.GetSubresourceIndex()?))
    }
}

fn frame_source(
    raw: &IMFMediaType,
    device: &Device,
) -> Result<IMFVideoSampleAllocatorEx> {
    let mut source = std::ptr::null_mut();
    let details = attributes()?;
    let uses = D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_VIDEO_ENCODER.0;
    unsafe {
        MFCreateVideoSampleAllocatorEx(&IMFVideoSampleAllocatorEx::IID, &mut source)?;
        let source = IMFVideoSampleAllocatorEx::from_raw(source);
        source.SetDirectXManager(&device.manager)?;
        details.SetUINT32(&MF_SA_D3D11_BINDFLAGS, uses as u32)?;
        source.InitializeSampleAllocatorEx(FIRST_FRAMES, MOST_FRAMES, &details, raw)?;
        Ok(source)
    }
}

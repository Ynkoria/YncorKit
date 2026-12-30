// Modified by YNCOR for YncorKit.
use crate::{AssetSource, DevicePixels, IsZero, Result, SharedString, Size};
use std::{borrow::Cow, sync::Arc};
use yncorkit_base::error::{Context as _, ensure};
use yncorkit_shapes::svg::Picture;

/// When rendering SVGs, we render them at twice the size to get a higher-quality result.
pub const SMOOTH_SVG_SCALE_FACTOR: f32 = 2.;

const MAX_SIDE: f32 = 8192.;

#[derive(Clone, PartialEq, Hash, Eq)]
#[expect(missing_docs)]
pub struct RenderSvgParams {
    pub path: SharedString,
    pub size: Size<DevicePixels>,
}

#[derive(Clone)]
/// A struct holding everything necessary to render SVGs.
pub struct SvgRenderer {
    asset_source: Arc<dyn AssetSource>,
}

impl SvgRenderer {
    /// Creates a new SVG renderer with the provided asset source.
    pub fn new(asset_source: Arc<dyn AssetSource>) -> Self {
        Self { asset_source }
    }

    pub(crate) fn render_alpha_mask(
        &self,
        params: &RenderSvgParams,
        bytes: Option<&[u8]>,
    ) -> Result<Option<(Size<DevicePixels>, Vec<u8>)>> {
        ensure!(!params.size.is_zero(), "can't render at a zero size");
        let bytes = match bytes {
            Some(bytes) => Cow::Borrowed(bytes),
            None => match self.asset_source.load(&params.path)? {
                Some(bytes) => bytes,
                None => return Ok(None),
            },
        };
        let picture = std::str::from_utf8(&bytes)
            .ok()
            .and_then(Picture::read)
            .context("reading an SVG")?;
        let width = params.size.width.0 as f32;
        let shrink = (MAX_SIDE / width.max(width * picture.height / picture.width)).min(1.);
        let width = width * shrink;
        let height = width * picture.height / picture.width;
        ensure!(width >= 1. && height >= 1., "the SVG has no size");
        let mask = picture.mask(width as usize, height as usize);
        let size = Size::new(DevicePixels(width as i32), DevicePixels(height as i32));
        Ok(Some((size, mask)))
    }
}

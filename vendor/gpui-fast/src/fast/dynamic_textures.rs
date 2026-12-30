// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Mutable BGRA8 textures for content that changes every frame.
//!
//! A texture allocated through [`crate::Window::create_dynamic_texture`] is
//! owned by the platform renderer, not by the sprite atlas: it lives outside
//! the atlas allocator, so repainting a frame into it never invalidates the
//! glyphs and icons sharing the atlas. Callers paint the current contents
//! with [`crate::Window::paint_dynamic_texture`] and refresh sub-regions with
//! [`crate::Window::update_dynamic_texture`]; the upload goes straight into
//! the existing GPU texture instead of rebuilding an image.
//!
//! Renderer crates can also register a GPU-written texture through
//! [`DynamicTexture::new_gpu`], retaining its GPU memory on their own context.
//! GPUI tracks only the size and content version; no GPU object enters the
//! upload platform or the process-wide metadata table.
//!
//! CPU uploads use [`DynamicTexturePlatform`] and
//! [`set_dynamic_texture_platform`]. Platforms without an upload backend
//! report an error from `create_dynamic_texture`. GPU-written handles refuse
//! CPU updates; their renderer records writes through
//! [`crate::Window::refresh_dynamic_texture`].

use yncorkit_base::error::{Context as _, Result};
use gpui_util::collections::FxHashMap;
use std::{
    borrow::Cow,
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
};

use crate::fast::layers::{Layer, scene::LAYER_TILE_TEXTURE_BASE};
use crate::scene::{PaintOperation, Primitive};
use crate::{
    AtlasTextureId, AtlasTextureKind, AtlasTile, Bounds, DevicePixels, GlobalElementId, Pixels,
    PolychromeSprite, Scene, TileId, Window, point,
};

/// Bytes per pixel of a dynamic texture: BGRA8, matching the scene's
/// polychrome sprite format.
const BYTES_PER_PIXEL: usize = 4;

/// Atlas texture indices at or above this base belong to dynamic textures.
///
/// The sprite atlas numbers its textures from small, densely reused indices,
/// and layer tiles reserve the range at [`LAYER_TILE_TEXTURE_BASE`], so a
/// reserved range below that keeps the three id spaces disjoint without
/// touching `AtlasTextureKind`, which is upstream's type.
///
/// [`LAYER_TILE_TEXTURE_BASE`]: crate::fast::layers::scene::LAYER_TILE_TEXTURE_BASE
const DYNAMIC_INDEX_BASE: u32 = 0xE000_0000;

/// How many dynamic texture ids the reserved atlas index range holds.
const DYNAMIC_ID_LIMIT: u32 = LAYER_TILE_TEXTURE_BASE - DYNAMIC_INDEX_BASE;

/// Identifies one dynamic texture for its lifetime.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DynamicTextureId(u32);

impl DynamicTextureId {
    /// The atlas texture id a sprite of this dynamic texture carries. The
    /// renderer resolves these ids through the dynamic texture backend before
    /// it falls back to the sprite atlas.
    pub fn atlas_texture_id(self) -> AtlasTextureId {
        AtlasTextureId {
            index: DYNAMIC_INDEX_BASE.wrapping_add(self.0),
            kind: AtlasTextureKind::Polychrome,
        }
    }

    /// The dynamic texture id behind an atlas texture id, if it is one.
    pub fn from_atlas_texture_id(id: AtlasTextureId) -> Option<Self> {
        (id.kind == AtlasTextureKind::Polychrome
            && id.index >= DYNAMIC_INDEX_BASE
            && id.index - DYNAMIC_INDEX_BASE < DYNAMIC_ID_LIMIT)
            .then(|| Self(id.index - DYNAMIC_INDEX_BASE))
    }
}

/// A copyable handle to a mutable texture, not an owner of its GPU memory.
///
/// Applications obtain uploaded textures from
/// [`crate::Window::create_dynamic_texture`]. Renderer crates can register
/// GPU-written textures with [`Self::new_gpu`] and own their GPU memory.
/// Removing a texture retires every copy of its handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DynamicTexture {
    id: DynamicTextureId,
    size: crate::Size<DevicePixels>,
}

impl DynamicTexture {
    /// Identifies the texture in its renderer's lookup table.
    /// This is not a GPU resource or an ownership token.
    pub fn id(&self) -> DynamicTextureId {
        self.id
    }

    /// Registers the size and version of a GPU-written texture.
    ///
    /// Renderer crates allocate and own its GPU memory on their own context.
    /// Applications should use their renderer's constructor. This method never
    /// selects or calls the process's upload platform.
    pub fn new_gpu(size: crate::Size<DevicePixels>) -> Result<Self> {
        yncorkit_base::error::ensure!(
            size.width.0 > 0 && size.height.0 > 0,
            "dynamic texture dimensions must be positive"
        );
        allocate(size, TextureSource::Gpu, |_| Ok(()))
    }

    /// Releases the texture without requiring a live window, for example
    /// when the producer is dropped. Other copies of the handle become stale.
    /// Releasing an already removed texture has no effect.
    /// Renderer owners must also release GPU memory held outside the upload
    /// platform; this method retires only the metadata of GPU-written textures.
    pub fn remove(self) {
        remove(self);
    }
}

/// The GPU side of dynamic textures, implemented by the platform crates that
/// can upload into an existing texture.
///
/// Every method receives tightly packed BGRA8 rows — the caller repacks
/// strided input, so the backend never sees row padding.
pub trait DynamicTexturePlatform: Send + Sync {
    /// Allocates a texture of `size` for `id` and uploads `bytes` into it.
    fn create_texture(
        &self,
        id: DynamicTextureId,
        size: crate::Size<DevicePixels>,
        bytes: &[u8],
    ) -> Result<()>;

    /// Uploads `bytes` for `bounds` — relative to the texture's own origin —
    /// into the texture allocated for `id`.
    ///
    /// May fail while the platform still holds earlier staged uploads, for
    /// example when the window has not drawn to drain them. A refused
    /// upload leaves the texture's previous contents in place.
    fn update_texture(
        &self,
        id: DynamicTextureId,
        bounds: Bounds<DevicePixels>,
        bytes: &[u8],
    ) -> Result<()>;

    /// Releases the texture allocated for `id`.
    fn remove_texture(&self, id: DynamicTextureId);
}

static PLATFORM: yncorkit_base::locks::RwLock<Option<Arc<dyn DynamicTexturePlatform>>> =
    yncorkit_base::locks::RwLock::new(None);

/// Installs the platform backend for dynamic textures.
///
/// Called once by the platform's renderer while it is coming up. The first
/// backend wins: every renderer in the process selects the same Metal device,
/// and textures must stay on the device that draws them.
pub fn set_dynamic_texture_platform(backend: Arc<dyn DynamicTexturePlatform>) {
    let mut platform = PLATFORM.write();
    if platform.is_none() {
        *platform = Some(backend);
    }
}

fn platform() -> Result<Arc<dyn DynamicTexturePlatform>> {
    require_platform(PLATFORM.read().clone())
}

/// The backend to use, or the error that says why there is none.
///
/// Split out of [`platform`] so the missing-backend branch can be tested:
/// the global is installed once per process, and a test binary that has
/// already installed a mock can never see it empty again.
fn require_platform(
    platform: Option<Arc<dyn DynamicTexturePlatform>>,
) -> Result<Arc<dyn DynamicTexturePlatform>> {
    platform.context("dynamic textures are not supported on this platform")
}

static NEXT_TEXTURE_ID: AtomicU32 = AtomicU32::new(0);

/// Set the first time the id counter passes the reserved atlas range. The
/// counter is not allowed to wrap: past `u32::MAX` it would count back into
/// ids a live texture may still hold, so once the range runs out no further
/// id is granted for the life of the process.
static IDS_EXHAUSTED: AtomicBool = AtomicBool::new(false);

/// The live dynamic textures, so update and paint can validate their
/// arguments against the size the texture was created with.
static LIVE_TEXTURES: std::sync::LazyLock<yncorkit_base::locks::Mutex<HashMap<DynamicTextureId, TextureState>>> =
    std::sync::LazyLock::new(Default::default);

/// A live texture's created size and its content version.
#[derive(Clone, Copy)]
struct TextureState {
    size: crate::Size<DevicePixels>,
    source: TextureSource,
    /// Bumped on every sub-region update. Painted sprites carry it in
    /// [`PolychromeSprite::pad`], which the scroll-layer tile hashes cover,
    /// so tiles showing refreshed contents are re-rendered instead of
    /// kept from the cache.
    version: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TextureSource {
    Upload,
    Gpu,
}

fn live_textures() -> yncorkit_base::locks::MutexGuard<'static, HashMap<DynamicTextureId, TextureState>>
{
    LIVE_TEXTURES.lock()
}

/// The version a sprite painted now must carry: a changing texture version,
/// so a cached frame holding a sprite of a refreshed texture is told apart
/// from the new one.
fn painted_version(id: DynamicTextureId) -> u32 {
    live_textures()
        .get(&id)
        .map_or(1, |state| state.version.max(1))
}

/// Allocates a mutable BGRA8 texture.
///
/// `bytes` holds the initial contents in `bytes_per_row`-strided rows; padded
/// multi-row inputs are repacked into tight rows before the upload, while
/// tightly packed inputs are borrowed in place. The payload must hold every
/// row's visible bytes; padding on the final row — what a native framebuffer
/// allocation naturally has — is fine, and anything past the rows the
/// texture needs is ignored.
pub(crate) fn create(
    size: crate::Size<DevicePixels>,
    bytes: &[u8],
    bytes_per_row: u32,
) -> Result<DynamicTexture> {
    let width = usize::try_from(size.width.0).context("negative texture width")?;
    let height = usize::try_from(size.height.0).context("negative texture height")?;
    yncorkit_base::error::ensure!(
        width > 0 && height > 0,
        "dynamic texture dimensions must be positive"
    );

    let row_bytes = width
        .checked_mul(BYTES_PER_PIXEL)
        .context("dynamic texture row size overflow")?;
    let stride = usize::try_from(bytes_per_row).context("negative bytes per row")?;
    yncorkit_base::error::ensure!(
        stride >= row_bytes,
        "dynamic texture stride is smaller than one row"
    );

    let required = checked_payload_len(height, stride, row_bytes)?;
    yncorkit_base::error::ensure!(
        bytes.len() >= required,
        "dynamic texture payload is shorter than its dimensions"
    );

    let packed = pack_rows(bytes, stride, row_bytes, height);
    let backend = platform()?;
    allocate(size, TextureSource::Upload, |id| {
        backend.create_texture(id, size, &packed)
    })
}

/// Grants a texture id, has the backend allocate the texture under it with
/// `create`, and tracks it as live.
fn allocate(
    size: crate::Size<DevicePixels>,
    source: TextureSource,
    create: impl FnOnce(DynamicTextureId) -> Result<()>,
) -> Result<DynamicTexture> {
    let id = DynamicTextureId(NEXT_TEXTURE_ID.fetch_add(1, Ordering::Relaxed));
    // Ids count up for the life of the process into the reserved atlas
    // range, so an id past the range would name a layer tile's texture.
    // Refuse — and keep refusing for good: the counter would eventually
    // wrap around and hand out an id a live texture already holds.
    if IDS_EXHAUSTED.load(Ordering::Relaxed) || id.0 >= DYNAMIC_ID_LIMIT {
        IDS_EXHAUSTED.store(true, Ordering::Relaxed);
        yncorkit_base::error::bail!("dynamic texture ids are exhausted");
    }
    create(id).with_context(|| format!("failed to create dynamic texture {id:?}"))?;
    live_textures().insert(
        id,
        TextureState {
            size,
            source,
            version: 1,
        },
    );

    Ok(DynamicTexture { id, size })
}

/// Uploads a BGRA8 sub-region into a mutable texture.
///
/// The region is relative to the texture's own origin and must lie inside it,
/// so a stale texture size cannot scribble over other content. Padded rows are
/// repacked before the upload while tight rows are borrowed in place, and the
/// texture's version advances so cached
/// frames learn about the new contents.
pub(crate) fn update(
    texture: DynamicTexture,
    bounds: Bounds<DevicePixels>,
    bytes: &[u8],
    bytes_per_row: u32,
) -> Result<()> {
    let state = live_textures()
        .get(&texture.id)
        .copied()
        .context("unknown dynamic texture")?;
    yncorkit_base::error::ensure!(
        state.source == TextureSource::Upload,
        "GPU-written textures must be updated by their producer"
    );
    let packed = validate_region(state.size, bounds, bytes, bytes_per_row)?;

    platform()?
        .update_texture(texture.id, bounds, &packed)
        .with_context(|| format!("failed to update dynamic texture {texture:?}"))?;
    if let Some(state) = live_textures().get_mut(&texture.id) {
        state.version = state.version.wrapping_add(1).max(1);
    }

    Ok(())
}

/// Records that a GPU producer wrote new contents into `texture`: the version
/// the next paint carries advances, as an update's does.
pub(crate) fn mark_written(texture: DynamicTexture) -> Result<()> {
    let mut textures = live_textures();
    let state = textures
        .get_mut(&texture.id)
        .context("unknown dynamic texture")?;
    state.version = state.version.wrapping_add(1).max(1);
    Ok(())
}

/// Paints the current contents of a mutable texture into the scene.
///
/// This should only be called as part of the paint phase of element drawing.
pub(crate) fn paint(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    texture: DynamicTexture,
) -> Result<()> {
    window.invalidator.debug_assert_paint();

    let texture_size = live_size(texture.id)?;

    // Every consumer resolves a sprite of this texture through its atlas
    // texture id — the dynamic range the renderer checks first — and never
    // looks the tile up by id in the atlas, so the tile id here only needs
    // to be stable within the scene; it must never be used to reach the
    // sprite atlas.
    let tile = AtlasTile {
        texture_id: texture.id.atlas_texture_id(),
        tile_id: TileId(texture.id.0),
        padding: 0,
        bounds: Bounds {
            origin: point(DevicePixels(0), DevicePixels(0)),
            size: texture_size,
        },
    };
    window.next_frame.scene.insert_primitive(PolychromeSprite {
        order: 0,
        pad: painted_version(texture.id),
        grayscale: false.into(),
        bounds: window.snap_bounds(bounds),
        content_mask: window.snapped_content_mask(),
        corner_radii: Default::default(),
        tile,
        opacity: window.element_opacity(),
    });

    Ok(())
}

/// Releases a mutable texture and its GPU memory.
pub(crate) fn remove(texture: DynamicTexture) {
    let state = live_textures().remove(&texture.id);
    if state.is_some_and(|state| state.source == TextureSource::Upload)
        && let Ok(backend) = platform()
    {
        backend.remove_texture(texture.id);
    }
}

#[derive(Default)]
pub(crate) struct TextureDependencies(FxHashMap<DynamicTextureId, TextureUse>);

#[derive(Default)]
struct TextureUse {
    direct: bool,
    tiled: bool,
    cached_layers: Vec<GlobalElementId>,
}

impl TextureDependencies {
    fn rebuild(&mut self, scene: &Scene, layers: &FxHashMap<GlobalElementId, Layer>) {
        self.0.clear();
        for texture in painted_textures(&scene.paint_operations) {
            self.0.entry(texture).or_default().direct = true;
        }
        for layer in scene
            .layers
            .frames
            .iter()
            .filter(|layer| layer.tile_size != 0)
        {
            for texture in painted_textures(layer.content.operations()) {
                self.0.entry(texture).or_default().tiled = true;
            }
        }
        for (id, layer) in layers {
            if let Some(record) = &layer.record {
                for texture in painted_textures(record.content.operations()) {
                    let cached = &mut self.0.entry(texture).or_default().cached_layers;
                    if cached.last() != Some(id) {
                        cached.push(id.clone());
                    }
                }
            }
        }
    }
}

fn painted_textures<'a>(
    operations: impl IntoIterator<Item = &'a PaintOperation>,
) -> impl Iterator<Item = DynamicTextureId> {
    operations
        .into_iter()
        .filter_map(|operation| match operation {
            PaintOperation::Primitive(Primitive::PolychromeSprite(sprite)) => {
                DynamicTextureId::from_atlas_texture_id(sprite.tile.texture_id)
            }
            _ => None,
        })
}

pub(crate) fn finish_frame(window: &mut Window) {
    if let Some(dependencies) = &mut window.fast_layers.texture_dependencies {
        dependencies.rebuild(&window.next_frame.scene, &window.fast_layers.layers);
    }
}

impl Window {
    /// Allocates a mutable BGRA8 texture for content that changes every
    /// frame, such as a stream of video or remote desktop frames.
    ///
    /// `bytes_per_row` may include padding past the visible width, which is
    /// what surfaces backed by a native framebuffer hand over. The texture
    /// lives outside the sprite atlas, so refreshing it never reallocates the
    /// tiles glyphs and icons share. Subsequent sub-region writes go through
    /// [`Window::update_dynamic_texture`]; platforms without a dynamic
    /// texture backend report an error here.
    pub fn create_dynamic_texture(
        &mut self,
        size: crate::Size<DevicePixels>,
        bytes: &[u8],
        bytes_per_row: u32,
    ) -> Result<DynamicTexture> {
        create(size, bytes, bytes_per_row)
    }

    /// Uploads a BGRA8 sub-region into a mutable texture.
    ///
    /// The region is relative to the texture's own origin and must lie inside
    /// it; both requirements are checked, so a stale texture size cannot
    /// scribble over other content. The platform may also refuse the update
    /// while it still holds earlier staged uploads — a window that has not
    /// drawn to drain them — in which case the error is returned, the
    /// texture keeps its previous contents, and the version the next paint
    /// carries does not advance.
    ///
    /// Called outside a frame, this marks the window for a full redraw, so
    /// cached content showing the texture — a retained view that would draw
    /// nothing again, or a scroll-layer tile — re-renders with the new
    /// contents even though no element state changed. Called while a frame is
    /// drawing, the upload lands on the next frame and the window is not
    /// marked: painting cannot schedule a redraw, so an element that streams
    /// from its own paint should ask the window to draw again itself.
    pub fn update_dynamic_texture(
        &mut self,
        texture: DynamicTexture,
        bounds: Bounds<DevicePixels>,
        bytes: &[u8],
        bytes_per_row: u32,
    ) -> Result<()> {
        update(texture, bounds, bytes, bytes_per_row)?;
        self.refresh();
        Ok(())
    }

    /// Records that a GPU producer wrote new contents into `texture`.
    ///
    /// Like [`Window::update_dynamic_texture`], this advances the version the
    /// next paint carries. A removed texture is refused.
    pub fn refresh_dynamic_texture(&mut self, texture: DynamicTexture) -> Result<()> {
        mark_written(texture)?;
        if !self.invalidator.not_drawing() {
            return Ok(());
        }

        let layers = &mut self.fast_layers;
        let dependencies = layers.texture_dependencies.get_or_insert_with(|| {
            let mut dependencies = TextureDependencies::default();
            dependencies.rebuild(&self.rendered_frame.scene, &layers.layers);
            dependencies
        });
        let Some(usage) = dependencies.0.get(&texture.id) else {
            self.refresh();
            return Ok(());
        };

        for id in &usage.cached_layers {
            if let Some(layer) = layers.layers.get_mut(id) {
                layer.invalidate_content();
            }
        }

        if usage.direct && !usage.tiled && usage.cached_layers.is_empty() {
            self.needs_present.set(true);
            self.platform_window.schedule_frame();
            self.invalidator.wake_platform();
        } else {
            self.refresh();
        }
        Ok(())
    }

    /// Paints the current contents of a mutable texture into the scene.
    ///
    /// This method should only be called as part of the paint phase of
    /// element drawing.
    pub fn paint_dynamic_texture(
        &mut self,
        bounds: Bounds<Pixels>,
        texture: DynamicTexture,
    ) -> Result<()> {
        paint(self, bounds, texture)
    }

    /// Releases a mutable texture and its GPU memory.
    pub fn remove_dynamic_texture(&mut self, texture: DynamicTexture) {
        remove(texture);
    }
}

/// The size a live dynamic texture was created with.
fn live_size(id: DynamicTextureId) -> Result<crate::Size<DevicePixels>> {
    live_textures()
        .get(&id)
        .map(|state| state.size)
        .context("unknown dynamic texture")
}

/// Validates a sub-region against the texture's size and returns its rows
/// tightly packed.
fn validate_region<'a>(
    texture_size: crate::Size<DevicePixels>,
    bounds: Bounds<DevicePixels>,
    bytes: &'a [u8],
    bytes_per_row: u32,
) -> Result<Cow<'a, [u8]>> {
    // i64 arithmetic: the caller's bounds are untrusted, and the i32 sums of
    // origin and size must not wrap before they are compared.
    let (origin_x, origin_y) = (bounds.origin.x.0 as i64, bounds.origin.y.0 as i64);
    let (width, height) = (bounds.size.width.0 as i64, bounds.size.height.0 as i64);
    yncorkit_base::error::ensure!(
        origin_x >= 0
            && origin_y >= 0
            && width > 0
            && height > 0
            && origin_x + width <= texture_size.width.0 as i64
            && origin_y + height <= texture_size.height.0 as i64,
        "dynamic texture update is outside the texture"
    );

    // Positive and bounded by the texture's i32 size, so the usize casts
    // cannot truncate or go negative.
    let (width, height) = (width as usize, height as usize);
    let row_bytes = width
        .checked_mul(BYTES_PER_PIXEL)
        .context("dynamic texture region row size overflow")?;
    let stride = usize::try_from(bytes_per_row).context("negative bytes per row")?;
    yncorkit_base::error::ensure!(
        stride >= row_bytes,
        "dynamic texture stride is smaller than one row"
    );

    let required = checked_payload_len(height, stride, row_bytes)?;
    yncorkit_base::error::ensure!(
        bytes.len() >= required,
        "dynamic texture update is shorter than the region"
    );

    Ok(pack_rows(bytes, stride, row_bytes, height))
}

/// The exact byte length a `height`-row payload needs with `stride` bytes per
/// row and `row_bytes` visible per row.
fn checked_payload_len(height: usize, stride: usize, row_bytes: usize) -> Result<usize> {
    (height - 1)
        .checked_mul(stride)
        .and_then(|length| length.checked_add(row_bytes))
        .context("dynamic texture payload size overflow")
}

/// Borrows already-tight rows in place, or repacks padded multi-row inputs
/// into tightly packed rows.
fn pack_rows(bytes: &[u8], stride: usize, row_bytes: usize, height: usize) -> Cow<'_, [u8]> {
    if stride == row_bytes || height <= 1 {
        return Cow::Borrowed(&bytes[..row_bytes * height]);
    }
    let mut packed = Vec::with_capacity(row_bytes * height);
    for row in 0..height {
        let start = row * stride;
        packed.extend_from_slice(&bytes[start..start + row_bytes]);
    }
    Cow::Owned(packed)
}


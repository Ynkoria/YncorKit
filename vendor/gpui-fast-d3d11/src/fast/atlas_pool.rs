// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Reuse released atlas pages and stage polychrome uploads through bounded
//! CPU-writable textures. The atlas mutex serializes all uploads.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock, Weak};
use std::time::{Duration, Instant};

use gpui::{AtlasTextureKind, Bounds, DevicePixels, Size};
use yncorkit_base::locks::{Held, Mutex};
use windows::Win32::Graphics::Dxgi::IDXGIDevice3;
use windows::core::Interface;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Graphics::{
    Direct3D11::{
        D3D11_BOX, D3D11_CPU_ACCESS_WRITE, D3D11_MAP_FLAG_DO_NOT_WAIT, D3D11_MAP_WRITE,
        D3D11_MAPPED_SUBRESOURCE, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING, ID3D11Device,
        ID3D11DeviceContext, ID3D11ShaderResourceView, ID3D11Texture2D,
    },
    Dxgi::{
        Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC},
        DXGI_ERROR_WAS_STILL_DRAWING,
    },
};
use windows::Win32::System::Threading::{
    CloseThreadpoolTimer, CreateThreadpoolTimer, PTP_CALLBACK_INSTANCE, PTP_TIMER,
    SetThreadpoolTimer,
};

use crate::directx_atlas::{DirectXAtlasTexture, DirectXAtlasTextures};

const MAX_MONOCHROME_POOL: usize = 4;
const MAX_POLYCHROME_POOL: usize = 8;
const MAX_SUBPIXEL_POOL: usize = 2;
const MAX_POOLED_TEXTURE_BYTES: usize = 32 * 1024 * 1024;
const SMALL_SIDE: u32 = 256;
const LARGE_SIDE: u32 = 640;
const SMALL_LIMIT: usize = 48;
const LARGE_LIMIT: usize = 12;
const STAGING_BUDGET: usize = 20 * 1024 * 1024;
// Keep pages through short pauses between batches, even at low frame rates.
const IDLE_TIMEOUT: Duration = Duration::from_secs(5);

#[inline]
fn polychrome_staging_disabled() -> bool {
    false
}

#[inline]
fn record_strip_hit() {}

#[inline]
fn record_strip_wait() {}

#[inline]
fn record_strip_busy() {}

#[inline]
fn record_fallback(_bytes: u64) {}

type TextureView = [Option<ID3D11ShaderResourceView>; 1];

struct PooledTexture {
    size: Size<DevicePixels>,
    byte_size: usize,
    texture: ID3D11Texture2D,
    view: TextureView,
}

// Session clones share one registration per device. Neither a timer nor a
// queued submission keeps a retired device alive.
pub(crate) type IdleFlush = Arc<OnceLock<Submission>>;
pub(crate) type FlushTask = Box<dyn FnOnce() -> bool + Send>;

pub(crate) struct Submission {
    context: ID3D11DeviceContext,
    owner: std::thread::ThreadId,
    pending: AtomicBool,
    post: Box<dyn Fn(FlushTask) + Send + Sync>,
}

pub(crate) fn install(
    registration: &IdleFlush,
    context: &ID3D11DeviceContext,
    post: impl Fn(FlushTask) + Send + Sync + 'static,
) {
    registration.get_or_init(|| Submission {
        context: context.clone(),
        owner: std::thread::current().id(),
        pending: AtomicBool::new(false),
        post: Box::new(post),
    });
}

pub(crate) fn connect(session: &crate::D3D11Session, renderer: &crate::D3D11Renderer) {
    renderer.atlas.state.lock().backend.fast_pool.set_wake(&session.fast_idle_flush);
}

fn request_flush(wake: Weak<OnceLock<Submission>>) {
    let Some(registration) = wake.upgrade() else {
        return;
    };
    let Some(submission) = registration.get() else {
        return;
    };
    // Publish every release, including ones joining an already queued flush.
    if submission.pending.swap(true, Ordering::AcqRel) {
        return;
    }
    (submission.post)(Box::new(move || {
        let Some(registration) = wake.upgrade() else {
            return false;
        };
        let submission = registration.get().expect("installed idle flush hook");
        // Clear before submitting so a concurrent later release queues another turn.
        submission.pending.swap(false, Ordering::AcqRel);
        if std::thread::current().id() != submission.owner {
            return false;
        }
        unsafe {
            submission.context.Flush();
            let device = submission.context.GetDevice().and_then(|device| device.cast::<IDXGIDevice3>());
            if let Ok(device) = device {
                device.Trim();
            }
        };
        true
    }));
}

#[derive(Default)]
pub(crate) struct AtlasPool {
    cache: Arc<Mutex<Cache>>,
}

// The timer can drop only unused resources. It never touches live atlas slots
// or the immediate context, and never takes the outer atlas lock.
#[derive(Default)]
struct Cache {
    wake: Weak<OnceLock<Submission>>,
    deadline: Option<Instant>,
    monochrome: Vec<PooledTexture>,
    polychrome: Vec<PooledTexture>,
    subpixel: Vec<PooledTexture>,
    staging: Staging,
}

#[derive(Default)]
struct Staging {
    small: VecDeque<ID3D11Texture2D>,
    large: VecDeque<ID3D11Texture2D>,
}

impl Staging {
    fn bytes(&self) -> usize {
        4 * (self.small.len() * SMALL_SIDE.pow(2) as usize
            + self.large.len() * LARGE_SIDE.pow(2) as usize)
    }
}

impl Cache {
    fn take_resources(&mut self) -> Self {
        let released = std::mem::take(self);
        self.wake = released.wake.clone();
        released
    }
}

impl AtlasPool {
    pub(crate) fn set_wake(&self, registration: &IdleFlush) {
        self.cache.lock().wake = Arc::downgrade(registration);
    }

    pub(crate) fn clear(&mut self) {
        // Invalidate the old timer even if it already upgraded its weak reference.
        let mut released = std::mem::take(&mut *self.cache.lock());
        self.cache = Arc::new(Mutex::new(Cache {
            wake: std::mem::take(&mut released.wake),
            ..Cache::default()
        }));
    }

    // One outstanding wake per burst. Further uploads and releases just move
    // the deadline under the same lock that transfers ownership of a page.
    // Only color uploads use staging. Unstaged color uploads can still
    // reuse color pages, so extend an existing deadline without arming one.
    // If the timer cannot be created, bypass pooling and staging.
    fn for_upload(&self, kind: AtlasTextureKind) -> Option<Held<'_, Cache>> {
        if kind != AtlasTextureKind::Polychrome {
            return None;
        }
        let staged = !polychrome_staging_disabled();
        let mut cache = self.cache.hold();
        if !staged && cache.deadline.is_none() {
            return None;
        }
        (self.refresh(&mut cache) && staged).then_some(cache)
    }

    fn refresh(&self, cache: &mut Cache) -> bool {
        if cache.deadline.is_none() && !schedule(&self.cache, IDLE_TIMEOUT) {
            return false;
        }
        cache.deadline = Some(Instant::now() + IDLE_TIMEOUT);
        true
    }

    pub(crate) fn recycle(&mut self, texture: DirectXAtlasTexture) {
        let mut cache = self.cache.lock();
        let (pool, max_pool) = match texture.id.kind {
            AtlasTextureKind::Monochrome => (&mut cache.monochrome, MAX_MONOCHROME_POOL),
            AtlasTextureKind::Polychrome => (&mut cache.polychrome, MAX_POLYCHROME_POOL),
            AtlasTextureKind::Subpixel => (&mut cache.subpixel, MAX_SUBPIXEL_POOL),
        };
        let retained: usize = pool.iter().map(|entry| entry.byte_size).sum();
        if pool.len() < max_pool && texture.byte_size <= MAX_POOLED_TEXTURE_BYTES - retained {
            let (width, height) = texture.allocator.size();
            let size = Size {
                width: DevicePixels(width),
                height: DevicePixels(height),
            };
            pool.push(PooledTexture {
                size,
                byte_size: texture.byte_size,
                texture: texture.texture,
                view: texture.view,
            });
            if !self.refresh(&mut cache) {
                // No wake is pending. Do not retain the new page indefinitely.
                let released = cache.take_resources();
                drop(cache);
                drop(released);
            }
            return;
        }
    }

}

// As in WindowsDispatcher, use a relative, one-shot thread pool timer.
// A minimized, lost or destroyed atlas leaves just a weak reference behind.
fn schedule(cache: &Arc<Mutex<Cache>>, delay: Duration) -> bool {
    // Check thread safety before erasing the type for the OS callback.
    fn into_context<T: Send + Sync>(weak: Weak<T>) -> *const T {
        Weak::into_raw(weak)
    }
    let raw = into_context(Arc::downgrade(cache));
    // SAFETY: only the single callback owns this weak reference on success.
    // If creation fails, no callback can run and we reclaim it here.
    unsafe {
        let Ok(timer) = CreateThreadpoolTimer(Some(on_idle), Some(raw.cast_mut().cast()), None)
        else {
            drop(Weak::from_raw(raw));
            return false;
        };
        let due = -(delay.as_nanos().div_ceil(100) as i64) as u64;
        let time = FILETIME {
            dwLowDateTime: due as u32,
            dwHighDateTime: (due >> 32) as u32,
        };
        SetThreadpoolTimer(timer, Some(&time), 0, None);
    }
    true
}

fn remaining(deadline: Instant, now: Instant) -> Option<Duration> {
    deadline.checked_duration_since(now).filter(|delay| !delay.is_zero())
}

unsafe extern "system" fn on_idle(
    _: PTP_CALLBACK_INSTANCE,
    context: *mut std::ffi::c_void,
    timer: PTP_TIMER,
) {
    // SAFETY: schedule transfers one weak reference and one one-shot timer.
    let weak = unsafe { Weak::<Mutex<Cache>>::from_raw(context.cast()) };
    unsafe { CloseThreadpoolTimer(timer) };
    if let Some(cache) = weak.upgrade() {
        let mut entries = cache.lock();
        let Some(deadline) = entries.deadline else {
            return;
        };
        if let Some(delay) = remaining(deadline, Instant::now())
            && schedule(&cache, delay)
        {
            return;
        }
        let mut released = entries.take_resources();
        drop(entries);
        let wake = std::mem::take(&mut released.wake);
        drop(released);
        // Destruction can be deferred until the next submission, even when
        // there will be no more frames. Only wake the owner after Release.
        request_flush(wake);
    }
}

// Use the backing size for the allocator and accounting even when a smaller
// request reuses a larger texture. The atlas assigns the slot in both cases.
pub(crate) fn acquire_texture(
    textures: &mut DirectXAtlasTextures,
    kind: AtlasTextureKind,
    size: Size<DevicePixels>,
    desc: &D3D11_TEXTURE2D_DESC,
) -> Option<(Size<DevicePixels>, ID3D11Texture2D, TextureView)> {
    let mut cache = textures.fast_pool.cache.hold();
    let pool = match kind {
        AtlasTextureKind::Monochrome => &mut cache.monochrome,
        AtlasTextureKind::Polychrome => &mut cache.polychrome,
        AtlasTextureKind::Subpixel => &mut cache.subpixel,
    };
    if let Some((ix, _)) = pool
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.size.width >= size.width && entry.size.height >= size.height)
        .min_by_key(|(_, entry)| entry.byte_size)
    {
        let entry = pool.swap_remove(ix);
        return Some((entry.size, entry.texture, entry.view));
    }
    drop(cache);
    let mut texture = None;
    unsafe { textures.device.CreateTexture2D(desc, None, Some(&mut texture)) }.ok()?;
    let texture = texture?;
    let mut view = None;
    unsafe {
        textures
            .device
            .CreateShaderResourceView(&texture, None, Some(&mut view))
    }
    .ok()?;
    Some((size, texture, [view]))
}

// This also runs before the atlas checks its dimension limits.
pub(crate) fn check_length(size: Size<DevicePixels>, bpp: u32, bytes: &[u8]) -> Result<(), usize> {
    let expected = (size.width.0.max(0) as usize)
        .saturating_mul(size.height.0.max(0) as usize)
        .saturating_mul(bpp as usize);
    if bytes.len() < expected {
        return Err(expected);
    }
    Ok(())
}

pub(crate) fn validate_upload(
    kind: AtlasTextureKind,
    size: Size<DevicePixels>,
    bytes: &[u8],
) -> yncorkit_base::error::Result<()> {
    let bpp = match kind {
        AtlasTextureKind::Monochrome => 1,
        AtlasTextureKind::Polychrome | AtlasTextureKind::Subpixel => 4,
    };
    check_length(size, bpp, bytes).map_err(|expected| {
        yncorkit_base::error::fault!("atlas upload requires {expected} bytes, got {}", bytes.len())
    })
}

// Each queue is in copy submission order, including after growth or
// out-of-order reuse. Its front is the oldest strip of the requested size.
fn acquire_staging_strip(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    cache: &mut Held<'_, Cache>,
    side: u32,
) -> Option<(ID3D11Texture2D, D3D11_MAPPED_SUBRESOURCE)> {
    let staging = &mut cache.staging;
    let fits = staging.bytes() + 4 * side.pow(2) as usize <= STAGING_BUDGET;
    let (queue, limit) = if side == SMALL_SIDE {
        (&mut staging.small, SMALL_LIMIT)
    } else {
        (&mut staging.large, LARGE_LIMIT)
    };
    let grow = fits && queue.len() < limit;
    let flags = D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32;
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    // While growing, probe only the oldest. Scanning the entire busy queue
    // on every insert would cost a quadratic number of Map calls per burst.
    let probes = if grow {
        queue.len().min(1)
    } else {
        queue.len()
    };
    let mut try_map = |strip: &ID3D11Texture2D| {
        unsafe { context.Map(strip, 0, D3D11_MAP_WRITE, flags, Some(&mut mapped)) }
            .map_err(|err| err.code())
    };
    for index in 0..probes {
        match try_map(&queue[index]) {
            Ok(()) => return Some((queue.remove(index)?, mapped)),
            Err(code) if code == DXGI_ERROR_WAS_STILL_DRAWING => record_strip_busy(),
            Err(_) => return None,
        }
    }

    if !grow {
        // Wait for the oldest strip. If the budget prevents growth and this
        // tier is empty, return None so the caller uses UpdateSubresource.
        let oldest = queue.pop_front()?;
        // The outer atlas lock serializes uploads. Let the idle timer drain
        // the other strips even if the driver stalls on this one.
        return cache.without_lock(|| {
            unsafe {
                context.Flush();
                context.Map(&oldest, 0, D3D11_MAP_WRITE, 0, Some(&mut mapped))
            }
            .ok()?;
            record_strip_wait();
            Some((oldest, mapped))
        });
    }

    let desc = D3D11_TEXTURE2D_DESC {
        Width: side,
        Height: side,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_STAGING,
        BindFlags: 0,
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
        MiscFlags: 0,
    };
    let mut tex: Option<ID3D11Texture2D> = None;
    unsafe { device.CreateTexture2D(&desc, None, Some(&mut tex)) }.ok()?;
    let tex = tex?;
    // A newly created strip has no pending GPU work.
    if unsafe { context.Map(&tex, 0, D3D11_MAP_WRITE, 0, Some(&mut mapped)) }.is_err() {
        cache.without_lock(|| drop(tex));
        return None;
    }
    Some((tex, mapped))
}

fn upload_subrect(
    device_context: &ID3D11DeviceContext,
    dst: &ID3D11Texture2D,
    dst_origin: (u32, u32),
    rect: (u32, u32, u32, u32),
    row_bytes: usize,
    bpp: usize,
    bytes: &[u8],
) {
    let (dst_left, dst_top) = dst_origin;
    let (x, y, width, height) = rect;
    record_fallback((width as u64) * (height as u64) * (bpp as u64));
    let src_offset = (y as usize) * row_bytes + (x as usize) * bpp;
    unsafe {
        device_context.UpdateSubresource(
            dst,
            0,
            Some(&D3D11_BOX {
                left: dst_left + x,
                top: dst_top + y,
                front: 0,
                right: dst_left + x + width,
                bottom: dst_top + y + height,
                back: 1,
            }),
            bytes.as_ptr().add(src_offset) as _,
            row_bytes as u32,
            0,
        );
    }
}

pub(crate) fn upload(
    textures: &DirectXAtlasTextures,
    texture: &DirectXAtlasTexture,
    bounds: Bounds<DevicePixels>,
    bytes: &[u8],
) {
    let Some(mut cache) = textures.fast_pool.for_upload(texture.id.kind) else {
        return texture.upload(&textures.device_context, bounds, bytes);
    };
    let dst = &texture.texture;
    let bpp = texture.bytes_per_pixel;
    let tile_w = bounds.size.width.0 as u32;
    let tile_h = bounds.size.height.0 as u32;
    let row_bytes = bounds.size.width.to_bytes(bpp as u8) as usize;
    let dst_left = bounds.left().0 as u32;
    let dst_top = bounds.top().0 as u32;
    let bpp_usize = bpp as usize;
    let side = if tile_w.max(tile_h) <= SMALL_SIDE {
        SMALL_SIDE
    } else {
        LARGE_SIDE
    };
    let mut y = 0u32;
    while y < tile_h {
        let strip_h = (tile_h - y).min(side);
        let mut x = 0u32;
        while x < tile_w {
            let strip_w = (tile_w - x).min(side);
            let Some((strip, mapped)) = acquire_staging_strip(
                &textures.device,
                &textures.device_context,
                &mut cache,
                side,
            ) else {
                if x == 0 {
                    upload_subrect(
                        &textures.device_context,
                        dst,
                        (dst_left, dst_top),
                        (0, y, tile_w, tile_h - y),
                        row_bytes,
                        bpp_usize,
                        bytes,
                    );
                } else {
                    upload_subrect(
                        &textures.device_context,
                        dst,
                        (dst_left, dst_top),
                        (x, y, tile_w - x, strip_h),
                        row_bytes,
                        bpp_usize,
                        bytes,
                    );
                    let next_y = y + strip_h;
                    if next_y < tile_h {
                        upload_subrect(
                            &textures.device_context,
                            dst,
                            (dst_left, dst_top),
                            (0, next_y, tile_w, tile_h - next_y),
                            row_bytes,
                            bpp_usize,
                            bytes,
                        );
                    }
                }
                return;
            };

            let copy_bytes = (strip_w as usize) * bpp_usize;
            record_strip_hit();
            unsafe {
                let dst_pitch = mapped.RowPitch as usize;
                let dst_base = mapped.pData as *mut u8;
                // A full-width, tightly packed strip needs only one copy.
                // Otherwise keep the original row pitch across horizontal tiles.
                let source = bytes.as_ptr().add(y as usize * row_bytes + x as usize * bpp_usize);
                if copy_bytes == row_bytes && copy_bytes == dst_pitch {
                    std::ptr::copy_nonoverlapping(source, dst_base, copy_bytes * strip_h as usize);
                } else {
                    for row in 0..strip_h as usize {
                        std::ptr::copy_nonoverlapping(
                            source.add(row * row_bytes),
                            dst_base.add(row * dst_pitch),
                            copy_bytes,
                        );
                    }
                }
                textures.device_context.Unmap(&strip, 0);
                textures.device_context.CopySubresourceRegion(
                    dst,
                    0,
                    dst_left + x,
                    dst_top + y,
                    0,
                    &strip,
                    0,
                    Some(&D3D11_BOX {
                        left: 0,
                        top: 0,
                        front: 0,
                        right: strip_w,
                        bottom: strip_h,
                        back: 1,
                    }),
                );
            }
            // A long blocking Map can outlive the previous deadline.
            if cache.deadline.is_none() && !textures.fast_pool.refresh(&mut cache) {
                cache.without_lock(|| drop(strip));
            } else if side == SMALL_SIDE {
                cache.staging.small.push_back(strip);
            } else {
                cache.staging.large.push_back(strip);
            }
            x += strip_w;
        }
        y += strip_h;
    }
}


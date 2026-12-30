// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! The global constant buffer written only when it changes.
//!
//! Upstream maps the global parameters buffer with `D3D11_MAP_WRITE_DISCARD`
//! at the start of every frame, which makes the driver rename the buffer and
//! copy the parameters, yet they only change with the viewport size. A dynamic
//! buffer keeps its contents until it is mapped again, so a frame whose
//! parameters are the ones already in the buffer skips the map.
//!
//! What the buffer holds is kept with the buffer ([`UploadedGlobals`] in
//! `DirectXGlobalElements`), not with a frame's state: the renderer draws
//! more than one target through the same buffer — the window, the other
//! GPUI surfaces of window composition, and popups shown beyond the window,
//! each with a frame state of its own and a viewport of its own size — and
//! the buffer holds what the last of them wrote.

use std::cell::Cell;

use yncorkit_base::error::{Context as _, Result};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_MAP_WRITE_DISCARD, D3D11_MAPPED_SUBRESOURCE, ID3D11DeviceContext,
};

use crate::directx_renderer::{DirectXGlobalElements, GlobalParams};

const SIZE: usize = size_of::<GlobalParams>();

/// The bytes last written to the global params buffer it is kept with.
/// Recovering from a lost device makes a new buffer, and with it a new
/// `DirectXGlobalElements` holding none.
#[derive(Default)]
pub(crate) struct UploadedGlobals(Cell<Option<[u8; SIZE]>>);

/// Forwarded to by `DirectXRenderer::pre_draw` in place of its globals write.
pub(crate) fn write_globals(
    globals: &DirectXGlobalElements,
    device_context: &ID3D11DeviceContext,
    [params]: &[GlobalParams; 1],
) -> Result<()> {
    let buffer = globals
        .global_params_buffer
        .as_ref()
        .context("global params buffer missing")?;
    // SAFETY: `GlobalParams` is `repr(C)` and made of 4-byte scalars with its
    // padding spelled out as fields, so all of its bytes are initialized.
    let bytes: [u8; SIZE] = unsafe { std::mem::transmute_copy::<GlobalParams, [u8; SIZE]>(params) };
    let uploaded = &globals.fast_uploaded.0;
    if uploaded.get() == Some(bytes) {
        return Ok(());
    }
    uploaded.set(None);
    unsafe {
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        device_context.Map(buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))?;
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), mapped.pData as *mut u8, SIZE);
        device_context.Unmap(buffer, 0);
    }
    uploaded.set(Some(bytes));
    Ok(())
}


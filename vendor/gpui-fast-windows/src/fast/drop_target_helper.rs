// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! Lazily initializes the Shell `CLSID_DragDropHelper` COM object on first drag,
//! while prewarming its in-process COM server off the UI thread during startup.
//!
//! Upstream instantiates `CLSID_DragDropHelper` synchronously inside
//! `WindowsPlatform::new()`, paying ~10-13 ms on every GUI startup to activate
//! the Shell drag-and-drop COM server (`shell32.dll`, `ThreadingModel =
//! Apartment`) even when an application never receives an external drag.
//!
//! Pure lazy initialization moves that ~10-12 ms into the first `DragEnter`
//! callback on the UI thread, which exceeds a 120 Hz frame budget (8.33 ms).
//! Instead, `LazyDropTargetHelper::new()` spawns a short-lived background
//! thread with its own temporary STA (`COINIT_APARTMENTTHREADED`) that creates
//! and immediately drops a throwaway `CLSID_DragDropHelper` instance before
//! calling `CoUninitialize()`. No COM pointer crosses thread or apartment
//! boundaries, while process-global DLLs and COM class factory caches are
//! warmed off the UI thread. On the first `DragEnter`, the UI thread creates
//! its own STA `IDropTargetHelper` in ~0.14 ms (matching eager baseline).

use std::{cell::OnceCell, rc::Rc};

use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::{HWND, POINT},
    System::{
        Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize, IDataObject,
        },
        Ole::DROPEFFECT,
    },
    UI::Shell::{CLSID_DragDropHelper, IDropTargetHelper},
};

#[derive(Clone, Default)]
pub(crate) struct LazyDropTargetHelper(Rc<OnceCell<Option<IDropTargetHelper>>>);

impl LazyDropTargetHelper {
    pub(crate) fn new() -> Self {
        spawn_com_server_prewarm();
        Self(Rc::new(OnceCell::new()))
    }

    fn get_or_init(&self) -> Option<&IDropTargetHelper> {
        self.0
            .get_or_init(|| {
                match unsafe {
                    CoCreateInstance(&CLSID_DragDropHelper, None, CLSCTX_INPROC_SERVER)
                } {
                    Ok(helper) => Some(helper),
                    Err(error) => {
                        yncorkit_base::log::warn!(
                            "Failed to create CLSID_DragDropHelper; continuing without drag image preview: {error}"
                        );
                        None
                    }
                }
            })
            .as_ref()
    }

    fn get_initialized(&self) -> Option<&IDropTargetHelper> {
        self.0.get().and_then(Option::as_ref)
    }
}

/// Warms `CLSID_DragDropHelper`'s in-process COM server on a dedicated
/// short-lived STA thread so neither `WindowsPlatform::new()` nor the first
/// UI-thread `DragEnter` pays the one-time ~10-13 ms activation cost.
///
/// Using a dedicated thread rather than the shared `BackgroundExecutor` pool
/// avoids apartment-mode conflicts (`RPC_E_CHANGED_MODE`) with worker threads
/// that may already be initialized as MTA.
fn spawn_com_server_prewarm() -> Option<std::thread::JoinHandle<()>> {
    std::thread::Builder::new()
        .name("gpui-dragdrop-prewarm".into())
        .spawn(|| {
            let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            if initialized.is_ok() {
                let helper: windows::core::Result<IDropTargetHelper> =
                    unsafe { CoCreateInstance(&CLSID_DragDropHelper, None, CLSCTX_INPROC_SERVER) };
                std::mem::drop(helper);
                unsafe {
                    CoUninitialize();
                }
            }
        })
        .ok()
}

pub(crate) fn drag_enter(
    helper: &LazyDropTargetHelper,
    hwnd: HWND,
    data_object: &IDataObject,
    cursor_position: &POINT,
    effect: DROPEFFECT,
) {
    if let Some(helper) = helper.get_or_init() {
        unsafe {
            helper
                .DragEnter(hwnd, data_object, cursor_position, effect)
                .log_err();
        }
    }
}

pub(crate) fn drag_over(
    helper: &LazyDropTargetHelper,
    cursor_position: &POINT,
    effect: DROPEFFECT,
) {
    if let Some(helper) = helper.get_initialized() {
        unsafe {
            helper.DragOver(cursor_position, effect).log_err();
        }
    }
}

pub(crate) fn drag_leave(helper: &LazyDropTargetHelper) {
    if let Some(helper) = helper.get_initialized() {
        unsafe {
            helper.DragLeave().log_err();
        }
    }
}

pub(crate) fn drop(
    helper: &LazyDropTargetHelper,
    data_object: &IDataObject,
    cursor_position: &POINT,
    effect: DROPEFFECT,
) {
    if let Some(helper) = helper.get_initialized() {
        unsafe {
            helper.Drop(data_object, cursor_position, effect).log_err();
        }
    }
}


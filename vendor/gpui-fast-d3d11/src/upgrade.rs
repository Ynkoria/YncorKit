// Added by YNCOR for YncorKit. See CHANGES.md.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, sync_channel};
use std::thread;

use crate::D3D11Session;
use crate::directx_devices::DirectXDevices;

const TRIES: u32 = 3;

static STAYS: AtomicBool = AtomicBool::new(false);

/// Keeps every window on the software adapter until it is called with `false`.
pub fn stay_on_software(stays: bool) {
    STAYS.store(stays, Ordering::Release);
}

pub(crate) struct Upgrade {
    left: u32,
    is_wanted: bool,
    coming: Option<Receiver<Opened>>,
}

pub(crate) struct Opened {
    pub(crate) session: D3D11Session,
    pub(crate) is_installed: bool,
}

impl Default for Upgrade {
    fn default() -> Self {
        Self {
            left: TRIES,
            is_wanted: true,
            coming: None,
        }
    }
}

impl Upgrade {
    pub(crate) fn restart(&mut self) {
        self.is_wanted = true;
        self.coming = None;
    }

    /// Opens the card on its own thread, which installs it without waiting for the
    /// next frame: an idle window may not draw one for a long time.
    pub(crate) fn ready(
        &mut self,
        session: &D3D11Session,
        install: impl FnOnce(&D3D11Session) + Send + 'static,
    ) -> Option<Opened> {
        if !self.is_wanted || STAYS.load(Ordering::Acquire) {
            return None;
        }
        let Some(coming) = &self.coming else {
            if self.left > 0 {
                self.left -= 1;
                self.coming = start(session.clone(), install);
            }
            return None;
        };
        match coming.try_recv() {
            Ok(opened) => {
                self.is_wanted = false;
                Some(opened)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.is_wanted = false;
                None
            }
        }
    }
}

fn start(
    mut session: D3D11Session,
    install: impl FnOnce(&D3D11Session) + Send + 'static,
) -> Option<Receiver<Opened>> {
    let (sender, coming) = sync_channel(1);
    let work = move || {
        let Ok(devices) = DirectXDevices::hardware() else {
            return;
        };
        session.devices = devices;
        session.fast_idle_flush = Default::default();
        let is_installed = !STAYS.load(Ordering::Acquire);
        let opened = Opened {
            session: session.clone(),
            is_installed,
        };
        if sender.send(opened).is_ok() && is_installed {
            install(&session);
        }
    };
    thread::Builder::new()
        .name("GraphicsCard".into())
        .spawn(work)
        .ok()
        .map(|_| coming)
}

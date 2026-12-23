use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use super::{ScreenPoint, Shortcut, Signal, Trigger, Watched};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY,
};
use windows::Win32::UI::Shell::{
    QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetWindowTextW, HHOOK, MSLLHOOKSTRUCT, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_RBUTTONDOWN,
    WM_XBUTTONDOWN, WM_XBUTTONUP,
};

const PROTECTED_GAMES: [&str; 2] = ["VALORANT", "League of Legends (TM) Client"];
const UNUSED_KEY: VIRTUAL_KEY = VIRTUAL_KEY(0xe8);

pub static WHEEL_IS_OPEN: AtomicBool = AtomicBool::new(false);

thread_local! {
    static HOOK: RefCell<Option<Rc<Hook>>> = const { RefCell::new(None) };
}

pub type Send = Box<dyn Fn(Signal)>;

struct Hook {
    handle: HHOOK,
    shortcuts: Vec<Shortcut>,
    recording: bool,
    held: Cell<Option<Held>>,
    send: Send,
}

#[derive(Clone, Copy)]
struct Held {
    button: u8,
    swallowed: bool,
}

pub fn watch(watched: &Watched, send: Send) {
    stop();
    let shortcuts: Vec<_> = watched
        .shortcuts
        .iter()
        .copied()
        .filter(|shortcut| matches!(shortcut.trigger, Trigger::Mouse(_)))
        .collect();
    if watched.shortcuts.is_empty() && !watched.recording {
        return;
    }
    if let Ok(handle) = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0) } {
        HOOK.set(Some(Rc::new(Hook {
            handle,
            shortcuts,
            recording: watched.recording,
            held: Cell::new(None),
            send,
        })));
    }
}

pub fn stop() {
    if let Some(hook) = HOOK.take() {
        let _ = unsafe { UnhookWindowsHookEx(hook.handle) };
    }
}

extern "system" fn on_mouse(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    let swallowed = code >= 0 && {
        let data = unsafe { &*(data.0 as *const MSLLHOOKSTRUCT) };
        let hook = HOOK.with_borrow(Clone::clone);
        hook.is_some_and(|hook| hook.handle_message(message.0 as u32, data))
    };
    if swallowed {
        LRESULT(1)
    } else {
        unsafe { CallNextHookEx(None, code, message, data) }
    }
}

impl Hook {
    fn handle_message(&self, message: u32, data: &MSLLHOOKSTRUCT) -> bool {
        let point = ScreenPoint {
            x: data.pt.x,
            y: data.pt.y,
        };
        let side_button = if data.mouseData >> 16 == 1 { 4 } else { 5 };
        match message {
            WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
                if WHEEL_IS_OPEN.load(Ordering::Relaxed) {
                    (self.send)(Signal::ClickedElsewhere(point));
                }
                false
            }
            WM_MBUTTONDOWN => self.press(3, point),
            WM_XBUTTONDOWN => self.press(side_button, point),
            WM_MBUTTONUP => self.release(3, point),
            WM_XBUTTONUP => self.release(side_button, point),
            _ => false,
        }
    }

    fn press(&self, button: u8, point: ScreenPoint) -> bool {
        let shortcut = Shortcut::with_pressed_keys(Trigger::Mouse(button));
        let signal = if self.recording && shortcut.is_allowed() {
            Signal::Recorded(shortcut)
        } else if self.shortcuts.contains(&shortcut) && !protected_game_is_active() {
            Signal::Pressed(point)
        } else {
            return false;
        };
        let swallowed = !game_is_active();
        self.held.set(Some(Held { button, swallowed }));
        if swallowed {
            keep_menus_closed();
        }
        (self.send)(signal);
        swallowed
    }

    fn release(&self, button: u8, point: ScreenPoint) -> bool {
        let Some(held) = self.held.get().filter(|held| held.button == button) else {
            return false;
        };
        self.held.set(None);
        (self.send)(Signal::Released(point));
        held.swallowed
    }
}

fn game_is_active() -> bool {
    unsafe { SHQueryUserNotificationState() }
        .is_ok_and(|state| state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_BUSY)
}

pub fn protected_game_is_active() -> bool {
    let mut title = [0; 64];
    let length = unsafe { GetWindowTextW(GetForegroundWindow(), &mut title) } as usize;
    let title = String::from_utf16_lossy(&title[..length]);
    PROTECTED_GAMES.contains(&title.trim())
}

fn keep_menus_closed() {
    let event = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: UNUSED_KEY,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    let events = [event(KEYBD_EVENT_FLAGS(0)), event(KEYEVENTF_KEYUP)];
    unsafe { SendInput(&events, size_of::<INPUT>() as i32) };
}

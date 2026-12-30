use crate::shortcut::protected_game_is_active;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_0, VK_1, VK_9, VK_B, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, VK_T,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HHOOK, KBDLLHOOKSTRUCT, MSG, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

pub const OWN: usize = 0x594e_434f;
const UNUSED: VIRTUAL_KEY = VIRTUAL_KEY(0xe8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WinKey {
    App { place: usize, opens_new: bool },
    Apps,
    Icons,
}

#[derive(Clone, Copy, Debug, Default)]
struct Held {
    windows: bool,
    shift: bool,
    control: bool,
    alt: bool,
}

struct Watch {
    send: Box<dyn Fn(WinKey)>,
    taken: Cell<u32>,
}

thread_local! {
    static WATCH: RefCell<Option<Rc<Watch>>> = const { RefCell::new(None) };
}

pub struct WinKeys {
    id: u32,
    thread: Option<JoinHandle<()>>,
}

impl WinKeys {
    pub fn start(send: impl Fn(WinKey) + Send + 'static) -> Option<Self> {
        let (ready, started) = mpsc::channel();
        let run = move || {
            WATCH.set(Some(Rc::new(Watch { send: Box::new(send), taken: Cell::new(0) })));
            let mut message = MSG::default();
            unsafe {
                let hook: Option<HHOOK> = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0).ok();
                let _ = ready.send(hook.map(|_| GetCurrentThreadId()));
                let Some(hook) = hook else {
                    return;
                };
                while GetMessageW(&mut message, None, 0, 0).0 > 0 {}
                let _ = UnhookWindowsHookEx(hook);
            }
        };
        let thread = thread::Builder::new().name("keys".to_owned()).spawn(run).ok()?;
        let id = started.recv().ok()??;
        Some(Self { id, thread: Some(thread) })
    }
}

impl Drop for WinKeys {
    fn drop(&mut self) {
        let _ = unsafe { PostThreadMessageW(self.id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

extern "system" fn on_key(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    let is_taken = code >= 0 && {
        let key = unsafe { &*(data.0 as *const KBDLLHOOKSTRUCT) };
        let watch = WATCH.with_borrow(Clone::clone);
        key.dwExtraInfo != OWN && watch.is_some_and(|watch| watch.takes(message.0 as u32, key.vkCode))
    };
    if is_taken { LRESULT(1) } else { unsafe { CallNextHookEx(None, code, message, data) } }
}

impl Watch {
    fn takes(&self, message: u32, key: u32) -> bool {
        match message {
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let Some(wanted) = wanted(key, held) else {
                    return false;
                };
                if self.taken.get() == key {
                    return true;
                }
                if protected_game_is_active() {
                    return false;
                }
                self.taken.set(key);
                keep_start_closed();
                (self.send)(wanted);
                true
            }
            WM_KEYUP | WM_SYSKEYUP if self.taken.get() == key => {
                self.taken.set(0);
                true
            }
            _ => false,
        }
    }
}

fn wanted(key: u32, held: impl Fn() -> Held) -> Option<WinKey> {
    let key = VIRTUAL_KEY(key as u16);
    let is_digit = (VK_0.0..=VK_9.0).contains(&key.0);
    if !is_digit && key != VK_T && key != VK_B {
        return None;
    }
    let held = held();
    match key {
        _ if !held.windows || held.alt => None,
        VK_0 => Some(WinKey::App { place: 9, opens_new: held.shift }),
        _ if is_digit => Some(WinKey::App { place: usize::from(key.0 - VK_1.0), opens_new: held.shift }),
        _ if held.shift || held.control => None,
        VK_T => Some(WinKey::Apps),
        _ => Some(WinKey::Icons),
    }
}

fn held() -> Held {
    let is_down = |key: VIRTUAL_KEY| unsafe { GetAsyncKeyState(key.0.into()) } < 0;
    Held {
        windows: is_down(VK_LWIN) || is_down(VK_RWIN),
        shift: is_down(VK_SHIFT),
        control: is_down(VK_CONTROL),
        alt: is_down(VK_MENU),
    }
}

fn keep_start_closed() {
    press(&[UNUSED]);
}

pub(super) fn press(keys: &[VIRTUAL_KEY]) {
    let event = |key: &VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: *key, dwFlags: flags, dwExtraInfo: OWN, ..Default::default() } },
    };
    let down = keys.iter().map(|key| event(key, KEYBD_EVENT_FLAGS(0)));
    let up = keys.iter().rev().map(|key| event(key, KEYEVENTF_KEYUP));
    let events: Vec<_> = down.chain(up).collect();
    unsafe { SendInput(&events, size_of::<INPUT>() as i32) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_keys_that_raise_the_windows_bar_are_taken() {
        let windows = Held { windows: true, ..Held::default() };
        let at = |key: VIRTUAL_KEY, held: Held| wanted(key.0.into(), || held);
        let app = |place, opens_new| Some(WinKey::App { place, opens_new });
        assert_eq!((at(VK_1, windows), at(VK_9, windows), at(VK_0, windows)), (app(0, false), app(8, false), app(9, false)));
        assert_eq!(at(VK_1, Held { shift: true, ..windows }), app(0, true));
        assert_eq!((at(VK_T, windows), at(VK_B, windows)), (Some(WinKey::Apps), Some(WinKey::Icons)));
        assert_eq!(at(VK_B, Held { shift: true, control: true, ..windows }), None);
        assert_eq!((at(VK_1, Held { alt: true, ..windows }), at(VK_1, Held::default())), (None, None));
        assert_eq!(at(VIRTUAL_KEY(0x41), windows), None);
    }
}

use crate::Result;
use crate::screen::pointer;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use super::hook::{WHEEL_IS_OPEN, self};
use super::{Shortcut, Signal, TrayTexts, Trigger, Watched, tray};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, RemoveClipboardFormatListener,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowW,
    GetMessageW, GetWindowThreadProcessId, MSG, PostMessageW, RegisterClassW,
    RegisterWindowMessageW, WINDOW_EX_STYLE, WM_APP, WM_CLIPBOARDUPDATE, WM_HOTKEY, WM_LBUTTONUP, WM_RBUTTONUP,
    WNDCLASSW, WS_POPUP,
};
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("YncorKitListener");
const WATCH: u32 = WM_APP + 1;
const TRAY: u32 = WM_APP + 2;
const SHOW: u32 = WM_APP + 3;
const NOTIFY: u32 = WM_APP + 4;

type Messages = Arc<Mutex<Vec<[String; 2]>>>;
type Send = Arc<dyn Fn(Signal) + std::marker::Send + Sync>;

thread_local! {
    static STATE: RefCell<Option<Rc<State>>> = const { RefCell::new(None) };
}

struct State {
    send: Send,
    shared: Arc<Mutex<Watched>>,
    tray: RefCell<Option<TrayTexts>>,
    hot_keys: RefCell<Vec<(Shortcut, bool)>>,
    messages: Messages,
    clipboard: Cell<bool>,
    taskbar_created: u32,
}

pub struct Listener {
    window: isize,
    shared: Arc<Mutex<Watched>>,
    messages: Messages,
}

impl Listener {
    pub fn start(send: impl Fn(Signal) + std::marker::Send + Sync + 'static) -> Option<Self> {
        let shared = Arc::new(Mutex::new(Watched::default()));
        let messages = Messages::default();
        let state = State {
            send: Arc::new(send),
            shared: shared.clone(),
            tray: RefCell::new(None),
            hot_keys: RefCell::new(Vec::new()),
            messages: messages.clone(),
            clipboard: Cell::new(false),
            taskbar_created: 0,
        };
        let (ready, started) = mpsc::channel();
        thread::Builder::new()
            .name("shortcut".to_owned())
            .spawn(move || listen(state, &ready))
            .ok()?;
        let window = started.recv().ok()?;
        Some(Self { window, shared, messages })
    }

    pub fn watch(&self, watched: Watched) {
        if let Ok(mut shared) = self.shared.lock() {
            *shared = watched;
        }
        let _ = post(HWND(self.window as _), WATCH);
    }

    pub fn notify(&self, heading: &str, text: &str) {
        if let Ok(mut messages) = self.messages.lock() {
            messages.push([heading.to_owned(), text.to_owned()]);
        }
        let _ = post(HWND(self.window as _), NOTIFY);
    }

    pub fn set_wheel_open(&self, open: bool) {
        WHEEL_IS_OPEN.store(open, Ordering::Relaxed);
    }
}

pub fn show_running() -> bool {
    let Ok(window) = (unsafe { FindWindowW(CLASS, None) }) else {
        return false;
    };
    let mut process = 0;
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut process));
        let _ = AllowSetForegroundWindow(process);
    }
    post(window, SHOW).is_ok()
}

fn post(window: HWND, message: u32) -> Result<()> {
    unsafe { PostMessageW(Some(window), message, WPARAM(0), LPARAM(0)) }
}

fn listen(mut state: State, ready: &mpsc::Sender<isize>) {
    state.taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
    let Ok(window) = create_window() else {
        return;
    };
    STATE.set(Some(Rc::new(state)));
    if ready.send(window.0 as isize).is_err() {
        return;
    }
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        unsafe { DispatchMessageW(&message) };
    }
}

fn create_window() -> Result<HWND> {
    unsafe {
        let module = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: module.into(),
            lpszClassName: CLASS,
            ..Default::default()
        });
        let style = WINDOW_EX_STYLE(0);
        CreateWindowExW(
            style,
            CLASS,
            None,
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module.into()),
            None,
        )
    }
}

extern "system" fn on_message(
    window: HWND,
    message: u32,
    first: WPARAM,
    second: LPARAM,
) -> LRESULT {
    match message {
        WATCH => {
            if let Some(state) = state() {
                state.update(window);
            }
        }
        WM_HOTKEY if !hook::protected_game_is_active() => {
            send(match state().and_then(|state| state.other_key(first.0)) {
                Some(shortcut) => Signal::OtherKeyPressed(shortcut),
                None => Signal::KeyPressed(pointer()),
            });
        }
        NOTIFY => {
            if let Some(state) = state() {
                state.show_messages(window);
            }
        }
        WM_CLIPBOARDUPDATE => send(Signal::Copied),
        SHOW => send(Signal::Show),
        TRAY if second.0 as u32 == WM_LBUTTONUP => send(Signal::Show),
        TRAY if second.0 as u32 == WM_RBUTTONUP => {
            if let Some(signal) = tray_texts().and_then(|texts| tray::choose(window, &texts)) {
                send(signal);
            }
        }
        _ => {
            if is_new_taskbar(message)
                && let Some(texts) = tray_texts()
            {
                tray::show(window, TRAY, &texts);
            }
            return unsafe { DefWindowProcW(window, message, first, second) };
        }
    }
    LRESULT(0)
}

fn state() -> Option<Rc<State>> {
    STATE.with_borrow(Clone::clone)
}

fn send(signal: Signal) {
    if let Some(state) = state() {
        (state.send)(signal);
    }
}

fn tray_texts() -> Option<TrayTexts> {
    state()?.tray.borrow().clone()
}

fn is_new_taskbar(message: u32) -> bool {
    state().is_some_and(|state| state.taskbar_created == message)
}

impl State {
    fn update(&self, window: HWND) {
        let Ok(wanted) = self.shared.lock().map(|shared| shared.clone()) else {
            return;
        };
        self.register_keys(window, &wanted);
        if self.clipboard.replace(wanted.clipboard) != wanted.clipboard {
            let _ = unsafe {
                if wanted.clipboard {
                    AddClipboardFormatListener(window)
                } else {
                    RemoveClipboardFormatListener(window)
                }
            };
        }
        let send = self.send.clone();
        hook::watch(&wanted, Box::new(move |signal| send(signal)));
        let shown = self.tray.replace(wanted.tray.clone());
        if shown != wanted.tray {
            tray::hide(window);
            if let Some(texts) = &wanted.tray {
                tray::show(window, TRAY, texts);
            }
        }
    }

    fn other_key(&self, id: usize) -> Option<Shortcut> {
        let keys = self.hot_keys.borrow();
        keys.get(id).filter(|(_, is_other)| *is_other).map(|(shortcut, _)| *shortcut)
    }

    fn show_messages(&self, window: HWND) {
        let messages = self.messages.lock().map(|mut messages| std::mem::take(&mut *messages));
        if self.tray.borrow().is_some() {
            for [heading, text] in messages.unwrap_or_default() {
                tray::notify(window, &heading, &text);
            }
        }
    }

    fn register_keys(&self, window: HWND, wanted: &Watched) {
        let wheel = wanted.shortcuts.iter().map(|shortcut| (*shortcut, false));
        let others = wanted.mod_keys.iter().chain(&wanted.video_keys).map(|shortcut| (*shortcut, true));
        let keys: Vec<_> = wheel.chain(others).collect();
        let earlier = self.hot_keys.replace(keys.clone());
        for id in 0..earlier.len() {
            let _ = unsafe { UnregisterHotKey(Some(window), id as i32) };
        }
        for (id, (shortcut, _)) in keys.iter().enumerate() {
            let Trigger::Key(key) = shortcut.trigger else {
                continue;
            };
            let result = unsafe {
                RegisterHotKey(Some(window), id as i32, shortcut.modifiers(), key.into())
            };
            if result.is_err() {
                (self.send)(Signal::ShortcutTaken(*shortcut));
            }
        }
    }
}

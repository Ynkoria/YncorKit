use super::covered::{is_covered, is_desktop};
use super::messages::{APPLY, END, LOOK, LOOK_TIMER, RESERVED, SETTLE_TIMER};
use super::reserve::{Reserve, Side, hides_at};
use super::filling::filling_program;
use super::front::front_app;
use super::screens::chosen;
use super::touching::touching;
use super::tray;
use super::walls::{Builder, around};
use super::windows_bar::{keep_hidden, stay_above};
use super::{Area, Edge, Screen, Wanted};
use crate::Result;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{
    HPOWERNOTIFY, POWERBROADCAST_SETTING, RegisterPowerSettingNotification,
    UnregisterPowerSettingNotification,
};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Shell::{ABN_FULLSCREENAPP, ABN_POSCHANGED};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DestroyWindow, DispatchMessageW,
    EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART,
    EVENT_SYSTEM_MOVESIZEEND, GetForegroundWindow, GetMessageW, KillTimer, MSG, OBJID_WINDOW, PBT_POWERSETTINGCHANGE,
    PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SPI_SETWORKAREA, SetTimer,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_DISPLAYCHANGE, WM_ENDSESSION,
    WM_POWERBROADCAST, WM_SETTINGCHANGE, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("YncorKitShelf");
const LOOK_PAUSE: u32 = 700;
const SETTLE_PAUSE: u32 = 600;
const SCREEN_OFF: u32 = 0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Front {
    #[default]
    Desktop,
    Window,
    Filling,
}

#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub shelf: Area,
    pub screen: Area,
    pub free: Area,
    pub walled: Area,
    pub scale: f32,
    pub front: Front,
    pub is_covered: bool,
    pub is_awake: bool,
    pub is_blocked: bool,
    pub is_lifted: bool,
    pub active: isize,
}

type Send = Box<dyn Fn(State)>;

thread_local! {
    static HOLDER: RefCell<Option<Rc<Holder>>> = const { RefCell::new(None) };
}

pub struct Keeper {
    window: isize,
    wanted: Arc<Mutex<Wanted>>,
    thread: Option<JoinHandle<()>>,
}

impl Keeper {
    pub fn start(send: impl Fn(State) + std::marker::Send + 'static) -> Option<Self> {
        let wanted = Arc::<Mutex<Wanted>>::default();
        let (shared, (ready, started)) = (wanted.clone(), mpsc::channel());
        let thread = thread::Builder::new()
            .name("shelf".to_owned())
            .spawn(move || {
                let _ = run(shared, Box::new(send), &ready);
            })
            .ok()?;
        let window = started.recv().ok()?;
        Some(Self { window, wanted, thread: Some(thread) })
    }

    pub fn apply(&self, wanted: Wanted) {
        let mut shared = self.wanted.lock().unwrap_or_else(PoisonError::into_inner);
        if *shared != wanted {
            *shared = wanted;
            drop(shared);
            self.post(APPLY);
        }
    }

    pub fn look(&self) {
        self.post(LOOK);
    }

    fn post(&self, message: u32) {
        let _ = unsafe { PostMessageW(Some(HWND(self.window as _)), message, WPARAM(0), LPARAM(0)) };
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.post(END);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Holder {
    window: HWND,
    wanted: Arc<Mutex<Wanted>>,
    send: Send,
    reserve: Reserve,
    walls: Builder,
    tray: Cell<Option<HWINEVENTHOOK>>,
    is_lifted: Cell<bool>,
    shelf: Cell<Option<Shelf>>,
    sent: RefCell<Option<State>>,
    is_locked: Cell<bool>,
    is_dark: Cell<bool>,
    taskbar_created: u32,
}

#[derive(Clone, Copy)]
struct Shelf {
    place: Area,
    screen: Area,
    free: Area,
    walled: Area,
    scale: f32,
}

struct Watches {
    hooks: Vec<HWINEVENTHOOK>,
    power: Option<HPOWERNOTIFY>,
    window: HWND,
}

impl Watches {
    fn start(window: HWND) -> Self {
        let events = [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZEEND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
        ];
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let hooks = events.map(|(first, last)| unsafe {
            SetWinEventHook(first, last, None, Some(window_changed), 0, 0, flags)
        });
        unsafe {
            let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
            let power = RegisterPowerSettingNotification(
                window.into(),
                &GUID_CONSOLE_DISPLAY_STATE,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            );
            Self { hooks: hooks.to_vec(), power: power.ok(), window }
        }
    }
}

impl Drop for Watches {
    fn drop(&mut self) {
        unsafe {
            for hook in self.hooks.drain(..) {
                let _ = UnhookWinEvent(hook);
            }
            if let Some(power) = self.power.take() {
                let _ = UnregisterPowerSettingNotification(power);
            }
            let _ = WTSUnRegisterSessionNotification(self.window);
        }
    }
}

fn run(wanted: Arc<Mutex<Wanted>>, send: Send, ready: &mpsc::Sender<isize>) -> Result<()> {
    let window = unsafe {
        let module = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: module.into(),
            lpszClassName: CLASS,
            ..Default::default()
        });
        let style = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        CreateWindowExW(style, CLASS, None, WS_POPUP, 0, 0, 0, 0, None, None, None, None)?
    };
    HOLDER.set(Some(Rc::new(Holder {
        window,
        wanted,
        send,
        reserve: Reserve::new(window, RESERVED),
        walls: Builder::new(CLASS),
        tray: Cell::new(None),
        is_lifted: Cell::new(false),
        shelf: Cell::new(None),
        sent: RefCell::new(None),
        is_locked: Cell::new(false),
        is_dark: Cell::new(false),
        taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
    })));
    let watches = Watches::start(window);
    let _ = ready.send(window.0 as isize);
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        unsafe { DispatchMessageW(&message) };
    }
    drop(watches);
    drop(HOLDER.take());
    let _ = unsafe { DestroyWindow(window) };
    Ok(())
}

unsafe extern "system" fn window_changed(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if let Some(holder) = holder() {
        holder.look();
    }
}

unsafe extern "system" fn tray_shown(
    _: HWINEVENTHOOK,
    _: u32,
    window: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if object == OBJID_WINDOW.0 && child == 0 && tray::is_tray(window) {
        keep_hidden();
    }
}

fn holder() -> Option<Rc<Holder>> {
    HOLDER.try_with(|holder| holder.try_borrow().ok().and_then(|holder| holder.clone())).ok()?
}

extern "system" fn on_message(window: HWND, message: u32, first: WPARAM, second: LPARAM) -> LRESULT {
    let Some(holder) = holder() else {
        return unsafe { DefWindowProcW(window, message, first, second) };
    };
    if holder.walls.is(window) && message != RESERVED {
        return unsafe { DefWindowProcW(window, message, first, second) };
    }
    match message {
        APPLY => holder.apply(),
        LOOK => holder.look(),
        END => {
            holder.rest();
            unsafe { PostQuitMessage(0) };
        }
        RESERVED if first.0 as u32 == ABN_POSCHANGED => holder.settle(),
        RESERVED if first.0 as u32 == ABN_FULLSCREENAPP => holder.look(),
        WM_TIMER if first.0 == LOOK_TIMER => holder.look(),
        WM_TIMER if first.0 == SETTLE_TIMER => {
            let _ = unsafe { KillTimer(Some(window), SETTLE_TIMER) };
            holder.apply();
        }
        WM_DISPLAYCHANGE => {
            holder.reserve.release();
            holder.walls.release();
            holder.settle();
        }
        WM_SETTINGCHANGE if first.0 as u32 == SPI_SETWORKAREA.0 => holder.settle(),
        WM_WTSSESSION_CHANGE => {
            match first.0 as u32 {
                WTS_SESSION_LOCK => holder.is_locked.set(true),
                WTS_SESSION_UNLOCK => holder.is_locked.set(false),
                _ => {}
            }
            holder.look();
        }
        WM_POWERBROADCAST if first.0 as u32 == PBT_POWERSETTINGCHANGE && second.0 != 0 => {
            let setting = unsafe { &*(second.0 as *const POWERBROADCAST_SETTING) };
            if setting.PowerSetting == GUID_CONSOLE_DISPLAY_STATE {
                holder.is_dark.set(u32::from(setting.Data[0]) == SCREEN_OFF);
                holder.look();
            }
            return LRESULT(1);
        }
        WM_ENDSESSION if first.0 != 0 => holder.rest(),
        _ => {
            if message == holder.taskbar_created && message != 0 {
                holder.watch_tray(false);
                holder.reserve.forget();
                holder.walls.forget();
                holder.settle();
            }
            return unsafe { DefWindowProcW(window, message, first, second) };
        }
    }
    LRESULT(0)
}

impl Holder {
    fn wanted(&self) -> Wanted {
        self.wanted.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn settle(&self) {
        unsafe { SetTimer(Some(self.window), SETTLE_TIMER, SETTLE_PAUSE, None) };
    }

    fn rest(&self) {
        let _ = unsafe { KillTimer(Some(self.window), LOOK_TIMER) };
        self.watch_tray(false);
        self.reserve.release();
        self.walls.release();
    }

    fn watch_tray(&self, is_wanted: bool) {
        if !is_wanted {
            if let Some(hook) = self.tray.take() {
                let _ = unsafe { UnhookWinEvent(hook) };
            }
            return;
        }
        if self.tray.get().is_none() && let Some((process, thread)) = tray::thread_of_tray() {
            let hook = unsafe {
                let show = EVENT_OBJECT_SHOW;
                SetWinEventHook(show, show, None, Some(tray_shown), process, thread, WINEVENT_OUTOFCONTEXT)
            };
            self.tray.set((!hook.is_invalid()).then_some(hook));
        }
    }

    fn lifts(&self, wanted: &Wanted, screen: Area) -> bool {
        !wanted.reserves
            && !wanted.above.is_empty()
            && filling_program(screen).is_some_and(|program| wanted.above.contains(&program))
    }

    fn apply(&self) {
        let wanted = self.wanted();
        if !wanted.is_shown || wanted.thickness <= 0. {
            self.shelf.set(None);
            self.sent.replace(None);
            return self.rest();
        }
        let Some(screen) = chosen(wanted.screen.as_deref()) else {
            return self.settle();
        };
        let thickness = (wanted.thickness * screen.scale).round() as i32;
        self.watch_tray(wanted.hides_windows);
        self.is_lifted.set(self.lifts(&wanted, screen.whole));
        let reserved = if wanted.reserves || self.is_lifted.get() {
            self.reserve.hold(screen.whole, Side::from(wanted.edge), thickness)
        } else {
            self.reserve.release();
            None
        };
        let shelf = reserved.unwrap_or_else(|| free_shelf(&screen, wanted.edge, thickness));
        self.reserve.moved();
        let walls = self.walls.build(wanted.walls, screen.whole, screen.scale);
        self.walls.moved();
        let free = chosen(wanted.screen.as_deref()).map_or(screen.free, |screen| screen.free);
        let walled = around(free, walls);
        self.shelf.set(Some(Shelf { place: shelf, screen: screen.whole, free, walled, scale: screen.scale }));
        unsafe { SetTimer(Some(self.window), LOOK_TIMER, LOOK_PAUSE, None) };
        self.look();
    }

    fn look(&self) {
        let Some(Shelf { place: shelf, screen, free, walled, scale }) = self.shelf.get() else {
            return;
        };
        let wanted = self.wanted();
        if wanted.hides_windows {
            keep_hidden();
        }
        let is_covered = is_covered(screen);
        if !is_covered && self.lifts(&wanted, screen) != self.is_lifted.get() {
            return self.apply();
        }
        let is_awake = !self.is_locked.get() && !self.is_dark.get();
        let is_seen = is_awake && !is_covered;
        let parts = if is_seen { touching(shelf, wanted.edge) } else { Vec::new() };
        let fills = |part: &super::touching::Touching| part.right - part.left >= shelf.width * 9 / 10;
        let front = if parts.iter().any(fills) {
            Front::Filling
        } else if is_desktop(unsafe { GetForegroundWindow() }) {
            Front::Desktop
        } else {
            Front::Window
        };
        let is_blocked = hides_at(wanted.edge) && tray::is_any_shown();
        if is_blocked && is_seen && wanted.bar != 0 {
            stay_above(wanted.bar, screen);
        }
        let state = State { shelf, screen, free, walled, scale, front, is_covered, is_awake, is_blocked, is_lifted: self.is_lifted.get(), active: front_app() };
        if self.sent.borrow().as_ref() != Some(&state) {
            self.sent.replace(Some(state.clone()));
            (self.send)(state);
        }
    }
}

fn free_shelf(screen: &Screen, edge: Edge, thickness: i32) -> Area {
    let free = screen.free;
    let top = match edge {
        Edge::Bottom => free.bottom() - thickness,
        Edge::Top => free.top,
    };
    Area { left: free.left, top, width: free.width, height: thickness, corner: 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_floating_bar_stays_in_the_free_area() {
        let screen = Screen {
            name: String::new(),
            is_main: true,
            whole: Area { left: 0, top: 0, width: 1920, height: 1080, corner: 0 },
            free: Area { left: 0, top: 0, width: 1920, height: 1032, corner: 0 },
            scale: 1.,
        };
        let below = free_shelf(&screen, Edge::Bottom, 44);
        assert_eq!((below.top, below.bottom(), below.width), (988, 1032, 1920));
        assert_eq!(free_shelf(&screen, Edge::Top, 44).top, 0);
    }
}

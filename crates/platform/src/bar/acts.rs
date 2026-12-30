use super::front::front_window;
use super::store_apps::{app_named, store_app};
use super::tray;
use super::win_keys::press;
use crate::process::program_of;
use crate::windows_list::{OpenWindow, open_windows_and_folders};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_A, VK_B, VK_D, VK_LWIN, VK_N, VK_RETURN, VK_S, VK_TAB, VK_W, VK_X,
};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

const EXPLORER: &str = "explorer";
const FOLDERS: &str = r"shell:AppsFolder\Microsoft.Windows.Explorer";
const LOOKS: usize = 10;
const PAUSE: Duration = Duration::from_millis(40);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    pub window: OpenWindow,
    pub program: PathBuf,
    pub target: PathBuf,
}

pub fn running() -> Vec<Running> {
    open_windows_and_folders().into_iter().filter_map(known).collect()
}

fn known(mut window: OpenWindow) -> Option<Running> {
    let program = program_of(window.app.process)?;
    let is_folder = window.app.name == EXPLORER;
    let own = if is_folder { app_named(FOLDERS) } else { store_app(window.app.process) };
    let Some(app) = own else {
        return Some(Running { window, target: program.clone(), program });
    };
    window.app.name = app.name;
    Some(Running { window, target: app.target.into(), program })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Start,
    Search,
    Tasks,
    Widgets,
    Quick,
    Notices,
    Desktop,
    Tools,
}

pub fn open_panel(panel: Panel) {
    let key = match panel {
        Panel::Start => return press(&[VK_LWIN]),
        Panel::Search => VK_S,
        Panel::Tasks => VK_TAB,
        Panel::Widgets => VK_W,
        Panel::Quick => VK_A,
        Panel::Notices => VK_N,
        Panel::Desktop => VK_D,
        Panel::Tools => VK_X,
    };
    press(&[VK_LWIN, key]);
}

pub fn open_hidden_icons() {
    press(&[VK_LWIN, VK_B]);
    if !open_focused_icons() && !tray::is_any_shown() {
        show_windows_bar();
        open_focused_icons();
    }
}

fn open_focused_icons() -> bool {
    let is_reached = |is_there: fn(HWND) -> bool| {
        (0..LOOKS).any(|_| {
            thread::sleep(PAUSE);
            is_there(HWND(front_window() as _))
        })
    };
    if !is_reached(tray::is_tray) {
        return false;
    }
    press(&[VK_RETURN]);
    is_reached(tray::is_popup)
}

pub fn show_windows_bar() {
    if !tray::is_any_shown() {
        tray::peek();
        thread::sleep(PAUSE);
    }
    press(&[VK_LWIN, VK_B]);
}

pub fn has_contrast_theme() -> bool {
    let size = size_of::<HIGHCONTRASTW>() as u32;
    let mut contrast = HIGHCONTRASTW { cbSize: size, ..Default::default() };
    let target = Some((&raw mut contrast).cast());
    let flags = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
    let is_read = unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, target, flags) }.is_ok();
    is_read && contrast.dwFlags.contains(HCF_HIGHCONTRASTON)
}

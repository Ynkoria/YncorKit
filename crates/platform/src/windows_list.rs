use crate::shown_app::{ShownApp, app_of};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetClassNameW, GetWindow, GetWindowLongPtrW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, SW_RESTORE, SetForegroundWindow, ShowWindow, WS_EX_APPWINDOW,
    WS_EX_TOOLWINDOW,
};
use windows::core::BOOL;

const LONGEST_TITLE: usize = 256;
const SMALLEST: i32 = 64;
const FOLDER: &str = "CabinetWClass";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenWindow {
    pub handle: isize,
    pub app: ShownApp,
    pub title: String,
}

pub fn open_windows() -> Vec<OpenWindow> {
    handles().into_iter().filter_map(|window| read(window, app_of)).collect()
}

pub fn open_windows_and_folders() -> Vec<OpenWindow> {
    handles().into_iter().filter_map(|window| read(window, |window| app_of(window).or_else(|| folder(window)))).collect()
}

fn handles() -> Vec<HWND> {
    let mut handles: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(keep), LPARAM(&raw mut handles as isize)) };
    handles
}

fn folder(window: HWND) -> Option<ShownApp> {
    let mut class = [0; 32];
    let length = unsafe { GetClassNameW(window, &mut class) }.max(0) as usize;
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    let is_folder = String::from_utf16_lossy(&class[..length]) == FOLDER;
    is_folder.then(|| ShownApp { process, name: "explorer".to_owned() })
}

pub fn find_window(wanted: Option<&OpenWindow>, app: &str) -> Option<OpenWindow> {
    choose(open_windows(), wanted, app)
}

fn choose(open: Vec<OpenWindow>, wanted: Option<&OpenWindow>, app: &str) -> Option<OpenWindow> {
    let is_wanted = |window: &OpenWindow| {
        wanted.is_some_and(|wanted| (wanted.handle, &wanted.app) == (window.handle, &window.app))
    };
    let place = open.iter().position(is_wanted);
    let place = place.or_else(|| open.iter().position(|window| window.app.name == app));
    place.and_then(|place| open.into_iter().nth(place))
}

pub fn bring_forward(window: isize) {
    let window = HWND(window as _);
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindow(window, SW_RESTORE);
        }
        let _ = SetForegroundWindow(window);
    }
}

pub fn place_of(window: isize) -> Option<[i32; 4]> {
    let place: RECT = attribute(HWND(window as _), DWMWA_EXTENDED_FRAME_BOUNDS)?;
    Some([place.left, place.top, place.right - place.left, place.bottom - place.top])
}

pub(crate) fn is_cloaked(window: isize) -> bool {
    attribute::<u32>(HWND(window as _), DWMWA_CLOAKED) != Some(0)
}

unsafe extern "system" fn keep(window: HWND, handles: LPARAM) -> BOOL {
    let handles = unsafe { &mut *(handles.0 as *mut Vec<HWND>) };
    handles.push(window);
    true.into()
}

fn read(window: HWND, app: impl Fn(HWND) -> Option<ShownApp>) -> Option<OpenWindow> {
    if !is_shown(window) {
        return None;
    }
    let mut title = [0; LONGEST_TITLE];
    let length = unsafe { GetWindowTextW(window, &mut title) } as usize;
    let title = String::from_utf16_lossy(&title[..length]).trim().to_owned();
    let app = app(window).filter(|_| !title.is_empty())?;
    Some(OpenWindow { handle: window.0 as isize, app, title })
}

fn is_shown(window: HWND) -> bool {
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
        let is_main = GetWindow(window, GW_OWNER).is_err() && style & WS_EX_TOOLWINDOW.0 == 0;
        IsWindowVisible(window).as_bool()
            && (is_main || style & WS_EX_APPWINDOW.0 != 0)
            && !is_cloaked(window.0 as isize)
            && (IsIconic(window).as_bool()
                || place_of(window.0 as isize)
                    .is_some_and(|[_, _, width, height]| width.min(height) >= SMALLEST))
    }
}

fn attribute<T: Default>(window: HWND, name: DWMWINDOWATTRIBUTE) -> Option<T> {
    let mut value = T::default();
    let size = size_of::<T>() as u32;
    unsafe { DwmGetWindowAttribute(window, name, (&raw mut value).cast(), size) }.ok()?;
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(handle: isize, name: &str) -> OpenWindow {
        let app = ShownApp { process: handle as u32, name: name.to_owned() };
        OpenWindow { handle, app, title: format!("{name} {handle}") }
    }

    #[test]
    fn the_chosen_window_comes_before_another_one_of_the_app() {
        let open = || vec![window(1, "osu!"), window(2, "chrome"), window(3, "chrome")];
        let found = |wanted: Option<&OpenWindow>, app: &str| {
            choose(open(), wanted, app).map(|window| window.handle)
        };
        assert_eq!(found(Some(&window(3, "chrome")), "chrome"), Some(3));
        assert_eq!(found(Some(&window(9, "chrome")), "chrome"), Some(2));
        assert_eq!((found(None, "osu!"), found(None, "Discord")), (Some(1), None));
    }
}

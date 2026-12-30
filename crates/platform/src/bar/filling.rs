use super::Area;
use crate::process::program_of;
use crate::shown_app::app_of;
use crate::windows_list::{is_cloaked, place_of};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, IsIconic, IsWindowVisible, IsZoomed};
use windows::core::BOOL;

struct Search {
    screen: Area,
    found: Option<HWND>,
}

pub fn filling_program(screen: Area) -> Option<String> {
    let mut search = Search { screen, found: None };
    let _ = unsafe { EnumWindows(Some(look), LPARAM(&raw mut search as isize)) };
    let program = program_of(app_of(search.found?)?.process)?;
    Some(program.file_stem()?.to_string_lossy().to_lowercase())
}

unsafe extern "system" fn look(window: HWND, search: LPARAM) -> BOOL {
    let search = unsafe { &mut *(search.0 as *mut Search) };
    let is_large = unsafe {
        IsZoomed(window).as_bool() && IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool()
    };
    if is_large && !is_cloaked(window.0 as isize) && is_on(window, search.screen) {
        search.found = Some(window);
    }
    search.found.is_none().into()
}

fn is_on(window: HWND, screen: Area) -> bool {
    place_of(window.0 as isize).is_some_and(|[left, top, width, height]| {
        let (x, y) = (left + width / 2, top + height / 2);
        (screen.left..screen.right()).contains(&x) && (screen.top..screen.bottom()).contains(&y)
    })
}

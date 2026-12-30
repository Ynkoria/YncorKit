use super::Area;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::core::BOOL;

const PRIMARY: u32 = 1;

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub name: String,
    pub is_main: bool,
    pub whole: Area,
    pub free: Area,
    pub scale: f32,
}

pub fn screens() -> Vec<Screen> {
    let mut found: Vec<HMONITOR> = Vec::new();
    let target = LPARAM(&raw mut found as isize);
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(keep), target) };
    let mut screens: Vec<_> = found.into_iter().filter_map(read).collect();
    screens.sort_by_key(|screen| (!screen.is_main, screen.whole.left, screen.whole.top));
    screens
}

pub(super) fn chosen(name: Option<&str>) -> Option<Screen> {
    let mut screens = screens();
    let place = screens.iter().position(|screen| Some(screen.name.as_str()) == name);
    let place = place.or((!screens.is_empty()).then_some(0))?;
    Some(screens.swap_remove(place))
}

unsafe extern "system" fn keep(monitor: HMONITOR, _: HDC, _: *mut RECT, found: LPARAM) -> BOOL {
    let found = unsafe { &mut *(found.0 as *mut Vec<HMONITOR>) };
    found.push(monitor);
    true.into()
}

fn read(monitor: HMONITOR) -> Option<Screen> {
    let mut details = MONITORINFOEXW::default();
    details.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let (mut dots, mut same) = (96, 96);
    unsafe {
        let target = (&raw mut details).cast::<MONITORINFO>();
        GetMonitorInfoW(monitor, target).ok().ok()?;
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dots, &mut same).ok()?;
    }
    let length = details.szDevice.iter().position(|unit| *unit == 0);
    let name = &details.szDevice[..length.unwrap_or(details.szDevice.len())];
    Some(Screen {
        name: String::from_utf16_lossy(name),
        is_main: details.monitorInfo.dwFlags & PRIMARY != 0,
        whole: Area::of(details.monitorInfo.rcMonitor),
        free: Area::of(details.monitorInfo.rcWork),
        scale: dots as f32 / 96.,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_screen_falls_back_to_the_main_one() {
        let main = chosen(None);
        assert!(main.as_ref().is_some_and(|screen| screen.is_main && screen.scale >= 1.));
        assert_eq!(chosen(Some("nowhere")), main);
    }
}

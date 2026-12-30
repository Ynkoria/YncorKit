use crate::Result;
use crate::drive::Drive;
use windows::Win32::Devices::Display::{
    DISPLAY_BRIGHTNESS, DestroyPhysicalMonitors, GetMonitorBrightness,
    GetNumberOfPhysicalMonitorsFromHMONITOR, GetPhysicalMonitorsFromHMONITOR,
    IOCTL_VIDEO_QUERY_DISPLAY_BRIGHTNESS, IOCTL_VIDEO_QUERY_SUPPORTED_BRIGHTNESS,
    IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS, PHYSICAL_MONITOR, SetMonitorBrightness,
};
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};
use windows::core::{BOOL, Error};

const BUILT_IN: &str = "LCD";
const ON_BATTERY: u8 = 2;
const ALWAYS: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Screen {
    BuiltIn,
    External(usize),
}

struct Monitors(Vec<PHYSICAL_MONITOR>);

impl Drop for Monitors {
    fn drop(&mut self) {
        let _ = unsafe { DestroyPhysicalMonitors(&self.0) };
    }
}

pub fn read_brightness() -> Vec<(Screen, u32)> {
    let mut screens = Vec::new();
    if let Ok(percent) = built_in() {
        screens.push((Screen::BuiltIn, percent));
    }
    let monitors = monitors();
    for (index, monitor) in monitors.iter().flat_map(|monitors| &monitors.0).enumerate() {
        if let Some((low, now, high)) = range(monitor) {
            screens.push((Screen::External(index), percent_of(low, now, high)));
        }
    }
    screens
}

pub fn change_brightness(screen: Screen, percent: u32) -> Result<()> {
    let percent = percent.min(100);
    let Screen::External(wanted) = screen else {
        return change_built_in(percent);
    };
    let monitors = monitors();
    let monitor = monitors.iter().flat_map(|monitors| &monitors.0).nth(wanted);
    let Some((monitor, (low, _, high))) = monitor.and_then(|monitor| Some((monitor, range(monitor)?)))
    else {
        return Err(Error::empty());
    };
    let value = low + ((high - low) * percent + 50) / 100;
    if unsafe { SetMonitorBrightness(monitor.hPhysicalMonitor, value) } == 0 {
        return Err(Error::from_thread());
    }
    Ok(())
}

fn built_in() -> Result<u32> {
    let mut state = DISPLAY_BRIGHTNESS::default();
    Drive::open(BUILT_IN)?.ask(IOCTL_VIDEO_QUERY_DISPLAY_BRIGHTNESS, None::<&()>, &mut state)?;
    let is_on_battery = state.ucDisplayPolicy == ON_BATTERY;
    Ok(if is_on_battery { state.ucDCBrightness } else { state.ucACBrightness }.into())
}

fn change_built_in(percent: u32) -> Result<()> {
    let screen = Drive::open(BUILT_IN)?;
    let mut levels = [0; 256];
    let count = screen.ask(IOCTL_VIDEO_QUERY_SUPPORTED_BRIGHTNESS, None::<&()>, &mut levels)?;
    let level = nearest(&levels[..count.min(levels.len())], percent).ok_or_else(Error::empty)?;
    let state = DISPLAY_BRIGHTNESS {
        ucDisplayPolicy: ALWAYS,
        ucACBrightness: level,
        ucDCBrightness: level,
    };
    screen.ask(IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS, Some(&state), &mut ()).map(|_| ())
}

fn nearest(levels: &[u8], percent: u32) -> Option<u8> {
    levels.iter().copied().min_by_key(|level| u32::from(*level).abs_diff(percent))
}

fn percent_of(low: u32, now: u32, high: u32) -> u32 {
    (now.clamp(low, high) - low) * 100 / (high - low)
}

fn range(monitor: &PHYSICAL_MONITOR) -> Option<(u32, u32, u32)> {
    let (mut low, mut now, mut high) = (0, 0, 0);
    let read = unsafe {
        GetMonitorBrightness(monitor.hPhysicalMonitor, &mut low, &mut now, &mut high)
    };
    (read != 0 && high > low).then_some((low, now, high))
}

fn monitors() -> Vec<Monitors> {
    let mut found: Vec<HMONITOR> = Vec::new();
    let place = LPARAM(&raw mut found as isize);
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(remember), place);
        found.into_iter().filter_map(|screen| physical(screen).ok()).collect()
    }
}

unsafe fn physical(screen: HMONITOR) -> Result<Monitors> {
    unsafe {
        let mut count = 0;
        GetNumberOfPhysicalMonitorsFromHMONITOR(screen, &mut count)?;
        let mut monitors = vec![PHYSICAL_MONITOR::default(); count as usize];
        GetPhysicalMonitorsFromHMONITOR(screen, &mut monitors)?;
        Ok(Monitors(monitors))
    }
}

unsafe extern "system" fn remember(
    screen: HMONITOR,
    _: HDC,
    _: *mut RECT,
    place: LPARAM,
) -> BOOL {
    unsafe { (*(place.0 as *mut Vec<HMONITOR>)).push(screen) };
    true.into()
}

#[cfg(test)]
mod tests {
    use super::{nearest, percent_of};

    #[test]
    fn brightness_stays_within_what_the_screen_offers() {
        assert_eq!(nearest(&[0, 25, 50, 100], 40), Some(50));
        assert_eq!(nearest(&[], 40), None);
        assert_eq!(percent_of(20, 60, 100), 50);
        assert_eq!(percent_of(0, 300, 100), 100);
    }
}

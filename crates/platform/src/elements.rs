use crate::com::ComSession;
use crate::shortcut::ScreenPoint;
use crate::windows_list::{is_cloaked, place_of};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation2, IUIAutomationCacheRequest, IUIAutomationCondition,
    IUIAutomationElement, TreeScope_Children, UIA_BoundingRectanglePropertyId,
    UIA_IsOffscreenPropertyId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetWindowLongPtrW, IsIconic, IsWindowVisible, WS_EX_TRANSPARENT,
};
use windows::core::{BOOL, Result};

const DEEPEST: usize = 60;
const SMALLEST: i32 = 3;
const LONGEST_WAIT: u32 = 700;

pub type Area = [i32; 4];

pub struct Finder(Sender<ScreenPoint>);

impl Finder {
    pub fn start(skipped: isize, found: impl Fn(ScreenPoint, Vec<Area>) + Send + 'static) -> Self {
        let (sender, wanted) = channel();
        thread::spawn(move || {
            let _session = ComSession::open(COINIT_MULTITHREADED);
            let reader = Reader::new().ok();
            while let Ok(mut at) = wanted.recv() {
                while let Ok(newer) = wanted.try_recv() {
                    at = newer;
                }
                found(at, areas_at(at, skipped, reader.as_ref()));
            }
        });
        Self(sender)
    }

    pub fn look(&self, at: ScreenPoint) {
        let _ = self.0.send(at);
    }
}

struct Reader {
    automation: IUIAutomation2,
    all: IUIAutomationCondition,
    request: IUIAutomationCacheRequest,
}

impl Reader {
    fn new() -> Result<Self> {
        unsafe {
            let automation: IUIAutomation2 =
                CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            automation.SetConnectionTimeout(LONGEST_WAIT)?;
            automation.SetTransactionTimeout(LONGEST_WAIT)?;
            let all = automation.ControlViewCondition()?;
            let request = automation.CreateCacheRequest()?;
            request.AddProperty(UIA_BoundingRectanglePropertyId)?;
            request.AddProperty(UIA_IsOffscreenPropertyId)?;
            Ok(Self { automation, all, request })
        }
    }

    fn inner(&self, element: &IUIAutomationElement, at: ScreenPoint) -> Result<Vec<Child>> {
        let mut children = Vec::new();
        unsafe {
            let found = element.FindAllBuildCache(TreeScope_Children, &self.all, &self.request)?;
            for index in 0..found.Length()? {
                let element = found.GetElement(index)?;
                let area = area_of(element.CachedBoundingRectangle()?);
                let is_empty = area[2] == 0 || area[3] == 0;
                if is_empty || (contains(area, at) && !element.CachedIsOffscreen()?.as_bool()) {
                    children.push(Child { element, area });
                }
            }
        }
        Ok(children)
    }
}

struct Child {
    element: IUIAutomationElement,
    area: Area,
}

fn areas_at(at: ScreenPoint, skipped: isize, reader: Option<&Reader>) -> Vec<Area> {
    let Some((window, whole)) = window_at(at, skipped) else {
        return Vec::new();
    };
    let mut areas = vec![whole];
    let Some(reader) = reader else {
        return areas;
    };
    let start = unsafe { reader.automation.ElementFromHandleBuildCache(window, &reader.request) };
    let mut current = start.ok();
    for _ in 0..DEEPEST {
        let Some(element) = current else {
            break;
        };
        let children = reader.inner(&element, at).unwrap_or_default();
        let sizes: Vec<_> = children.iter().map(|child| child.area).collect();
        current = next(&sizes).and_then(|index| children.into_iter().nth(index)).map(|child| {
            areas.push(child.area);
            child.element
        });
    }
    tidy(areas, whole)
}

fn next(areas: &[Area]) -> Option<usize> {
    let size = |area: &Area| i64::from(area[2]) * i64::from(area[3]);
    let filled = areas.iter().enumerate().filter(|(_, area)| size(area) > 0);
    let smallest = filled.min_by_key(|(_, area)| size(area)).map(|(index, _)| index);
    smallest.or_else(|| (areas.len() == 1).then_some(0))
}

fn tidy(areas: Vec<Area>, whole: Area) -> Vec<Area> {
    let mut kept: Vec<Area> = Vec::new();
    for area in areas.into_iter().filter_map(|area| shared(area, whole)) {
        if area[2].min(area[3]) >= SMALLEST && kept.last() != Some(&area) {
            kept.push(area);
        }
    }
    kept
}

fn shared(first: Area, second: Area) -> Option<Area> {
    let (left, top) = (first[0].max(second[0]), first[1].max(second[1]));
    let right = (first[0] + first[2]).min(second[0] + second[2]);
    let bottom = (first[1] + first[3]).min(second[1] + second[3]);
    (right > left && bottom > top).then_some([left, top, right - left, bottom - top])
}

fn area_of(place: RECT) -> Area {
    [place.left, place.top, place.right - place.left, place.bottom - place.top]
}

fn contains([left, top, width, height]: Area, at: ScreenPoint) -> bool {
    (left..left + width).contains(&at.x) && (top..top + height).contains(&at.y)
}

struct Search {
    at: ScreenPoint,
    skipped: isize,
    found: Option<(HWND, Area)>,
}

fn window_at(at: ScreenPoint, skipped: isize) -> Option<(HWND, Area)> {
    let mut search = Search { at, skipped, found: None };
    let _ = unsafe { EnumWindows(Some(check), LPARAM(&raw mut search as isize)) };
    search.found
}

unsafe extern "system" fn check(window: HWND, search: LPARAM) -> BOOL {
    let search = unsafe { &mut *(search.0 as *mut Search) };
    let is_seen = unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
        IsWindowVisible(window).as_bool()
            && !IsIconic(window).as_bool()
            && style & WS_EX_TRANSPARENT.0 == 0
    };
    let handle = window.0 as isize;
    if is_seen && handle != search.skipped && !is_cloaked(handle) {
        let area = place_of(handle).filter(|area| contains(*area, search.at));
        search.found = area.map(|area| (window, area));
    }
    search.found.is_none().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smallest_part_under_the_pointer_is_chosen() {
        assert_eq!(next(&[[0, 0, 90, 90], [10, 10, 20, 20], [0, 0, 0, 0]]), Some(1));
        assert_eq!((next(&[[0, 0, 0, 0]]), next(&[])), (Some(0), None));
        assert_eq!(next(&[[0, 0, 0, 0], [0, 0, 0, 0]]), None);
    }

    #[test]
    fn repeated_and_outside_parts_are_left_out() {
        let whole = [100, 100, 400, 300];
        let areas = vec![whole, whole, [50, 120, 200, 40], [600, 0, 10, 10], [120, 125, 2, 30]];
        assert_eq!(tidy(areas, whole), vec![whole, [100, 120, 150, 40]]);
    }
}

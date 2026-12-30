use super::copy::size_of_picture;
use super::{Duplication, Pointer, WindowCapture, turned};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use yncorkit_video::types::Shape;
use yncorkit_video::{Area, Result};

const CLOSE: i32 = 4;

pub enum View {
    Screen(Duplication, Area),
    Window(WindowCapture),
}

pub struct Seen {
    pub from: RECT,
    pub to: RECT,
    pub desktop: RECT,
    pub turn: i32,
}

impl View {
    pub fn update(&mut self, wait: u32) -> Result<()> {
        match self {
            Self::Screen(screen, _) => screen.update(wait),
            Self::Window(window) => window.update(),
        }
    }

    pub fn picture(&self) -> Option<&ID3D11Texture2D> {
        match self {
            Self::Screen(screen, _) => screen.picture.as_ref(),
            Self::Window(window) => window.picture.as_ref(),
        }
    }

    pub fn size(&self) -> (u32, u32) {
        match self {
            Self::Screen(_, area) => (area.width, area.height),
            Self::Window(window) => {
                let (width, height) = window.size();
                (width.unsigned_abs(), height.unsigned_abs())
            }
        }
    }

    pub fn is_closed(&self) -> bool {
        matches!(self, Self::Window(window) if window.is_closed())
    }

    pub fn pointer(&mut self) -> Option<&mut Pointer> {
        match self {
            Self::Screen(screen, _) => Some(&mut screen.pointer),
            Self::Window(_) => None,
        }
    }

    pub fn pointer_place(&self) -> Option<(RECT, RECT)> {
        match self {
            Self::Screen(screen, area) => {
                let (place, _) = screen.screen().ok()?;
                screen.pointer.inside(inside(*area, place))
            }
            Self::Window(_) => None,
        }
    }

    pub fn seen(&self, shape: Shape) -> Result<Seen> {
        match self {
            Self::Screen(screen, area) => {
                let (place, rotation) = screen.screen()?;
                let area = inside(*area, place);
                let size = (place.right - place.left, place.bottom - place.top);
                let desktop = RECT {
                    left: area.left + place.left,
                    top: area.top + place.top,
                    right: area.right + place.left,
                    bottom: area.bottom + place.top,
                };
                Ok(Seen {
                    from: turned(area, size, rotation),
                    to: whole(shape),
                    desktop,
                    turn: (rotation.0 - 1).max(0),
                })
            }
            Self::Window(window) => {
                let size = window.picture.as_ref().map_or_else(|| window.size(), size_of_picture);
                Ok(Seen {
                    from: RECT { left: 0, top: 0, right: size.0, bottom: size.1 },
                    to: fitted(size, shape),
                    desktop: window.place(),
                    turn: 0,
                })
            }
        }
    }
}

fn whole(shape: Shape) -> RECT {
    RECT { left: 0, top: 0, right: shape.width as i32, bottom: shape.height as i32 }
}

fn fitted((width, height): (i32, i32), shape: Shape) -> RECT {
    let (wide, high) = (shape.width as i32, shape.height as i32);
    let across = (i64::from(high) * i64::from(width) / i64::from(height.max(1))) as i32;
    let down = (i64::from(wide) * i64::from(height) / i64::from(width.max(1))) as i32;
    let (across, down) = if across <= wide { (across.max(2), high) } else { (wide, down.max(2)) };
    if (wide - across).max(high - down) <= CLOSE {
        return whole(shape);
    }
    let (left, top) = ((wide - across) / 2, (high - down) / 2);
    RECT { left, top, right: left + across, bottom: top + down }
}

fn inside(area: Area, screen: RECT) -> RECT {
    let (width, height) = (screen.right - screen.left, screen.bottom - screen.top);
    let left = (area.left - screen.left).clamp(0, width - 1);
    let top = (area.top - screen.top).clamp(0, height - 1);
    RECT {
        left,
        top,
        right: (left + area.width as i32).min(width),
        bottom: (top + area.height as i32).min(height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_area_stays_on_its_screen() {
        let screen = RECT { left: -1920, top: 0, right: 0, bottom: 1080 };
        let area = Area { left: -1000, top: 900, width: 1500, height: 400 };
        let part = inside(area, screen);
        assert_eq!((part.left, part.top, part.right, part.bottom), (920, 900, 1920, 1080));
    }

    #[test]
    fn a_window_that_changes_its_shape_is_not_stretched() {
        let shape = Shape { width: 1920, height: 1080, rate: 60 };
        let place = |size| {
            let RECT { left, top, right, bottom } = fitted(size, shape);
            (left, top, right, bottom)
        };
        assert_eq!(place((1280, 720)), (0, 0, 1920, 1080));
        assert_eq!(place((1281, 720)), (0, 0, 1920, 1080));
        assert_eq!(place((1000, 1000)), (420, 0, 1500, 1080));
        assert_eq!(place((2000, 500)), (0, 300, 1920, 780));
    }
}

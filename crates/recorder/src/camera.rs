use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::Builder;
use windows::Win32::Foundation::RECT;
use yncorkit_video::media::MediaSession;
use yncorkit_video::types::Shape;
use yncorkit_video::{Picture, Result, camera};

pub const CAMERA_SIZES: [u32; 3] = [15, 22, 30];

const WHOLE: u32 = 100;
const MARGIN: u32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

impl Corner {
    pub const ALL: [Self; 4] = [Self::TopLeft, Self::TopRight, Self::BottomLeft, Self::BottomRight];

    pub fn name(self) -> &'static str {
        match self {
            Self::TopLeft => "top_left",
            Self::TopRight => "top_right",
            Self::BottomLeft => "bottom_left",
            Self::BottomRight => "bottom_right",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CameraOrder {
    pub device: Option<String>,
    pub corner: Corner,
    pub size: u32,
}

#[derive(Default)]
struct Latest {
    picture: Mutex<Option<Picture>>,
    is_over: AtomicBool,
    stop: AtomicBool,
}

pub struct Watcher {
    latest: Arc<Latest>,
}

impl Watcher {
    pub fn start(device: Option<String>) -> Result<Self> {
        let latest = Arc::new(Latest::default());
        let known = latest.clone();
        Builder::new().name("camera".to_owned()).spawn(move || {
            let _ = watch(device.as_deref(), &known);
            known.is_over.store(true, Relaxed);
        })?;
        Ok(Self { latest })
    }

    pub fn is_over(&self) -> bool {
        self.latest.is_over.load(Relaxed)
    }

    pub fn take(&self) -> Option<Picture> {
        self.latest.picture.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.latest.stop.store(true, Relaxed);
    }
}

fn watch(device: Option<&str>, latest: &Latest) -> Result<()> {
    let _session = MediaSession::open()?;
    let camera = camera::Camera::open(device)?;
    while !latest.stop.load(Relaxed)
        && let Some(picture) = camera.next()?
    {
        *latest.picture.lock().unwrap_or_else(PoisonError::into_inner) = Some(picture);
    }
    Ok(())
}

pub fn place(order: &CameraOrder, picture: (u32, u32), shape: Shape) -> RECT {
    let margin = (shape.height * MARGIN / WHOLE) as i32;
    let width = shape.width * order.size.clamp(5, 50) / WHOLE;
    let height = (width * picture.1 / picture.0.max(1)).clamp(1, shape.height / 2);
    let width = (height * picture.0 / picture.1.max(1)) as i32;
    let (height, right) = (height as i32, shape.width as i32 - margin);
    let bottom = shape.height as i32 - margin;
    let (left, top) = match order.corner {
        Corner::TopLeft => (margin, margin),
        Corner::TopRight => (right - width, margin),
        Corner::BottomLeft => (margin, bottom - height),
        Corner::BottomRight => (right - width, bottom - height),
    };
    RECT { left, top, right: left + width, bottom: top + height }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_stays_in_its_corner() {
        let shape = Shape { width: 1920, height: 1080, rate: 60 };
        let order = |corner| CameraOrder { device: None, corner, size: 22 };
        let found = place(&order(Corner::BottomRight), (1280, 720), shape);
        assert_eq!((found.right, found.bottom), (1899, 1059));
        assert_eq!((found.right - found.left, found.bottom - found.top), (421, 237));
        let found = place(&order(Corner::TopLeft), (1280, 720), shape);
        assert_eq!((found.left, found.top), (21, 21));
    }

    #[test]
    fn a_tall_picture_does_not_fill_the_video() {
        let shape = Shape { width: 1920, height: 1080, rate: 60 };
        let order = CameraOrder { device: None, corner: Corner::TopRight, size: 30 };
        let found = place(&order, (720, 1280), shape);
        assert_eq!((found.bottom - found.top, found.right - found.left), (540, 303));
    }
}

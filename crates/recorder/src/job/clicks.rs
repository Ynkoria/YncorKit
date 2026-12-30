use super::texture::texture;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use yncorkit_video::Result;
use yncorkit_video::device::Device;
use yncorkit_video::painter::{Layer, RGB};
use yncorkit_video::types::Shape;

const SIDE: u32 = 128;
const PART: i32 = 22;
const FADING: Duration = Duration::from_millis(350);
const LEFT_COLOR: [u8; 3] = [0x4c, 0xb8, 0xf5];
const RIGHT_COLOR: [u8; 3] = [0xf5, 0xa8, 0x5c];

pub struct Clicks {
    rings: [ID3D11Texture2D; 2],
    shown: Option<Click>,
}

struct Click {
    place: POINT,
    is_right: bool,
    until: Instant,
}

impl Clicks {
    pub fn new(device: &Device) -> Result<Self> {
        let ring = |color| texture(device, (SIDE, SIDE), &ring(color));
        for key in [VK_LBUTTON, VK_RBUTTON] {
            unsafe { GetAsyncKeyState(key.0.into()) };
        }
        Ok(Self { rings: [ring(LEFT_COLOR)?, ring(RIGHT_COLOR)?], shown: None })
    }

    pub fn update(&mut self) {
        let is_pressed = |key: i32| unsafe { GetAsyncKeyState(key) } != 0;
        let pressed = [VK_LBUTTON, VK_RBUTTON].map(|key| is_pressed(key.0.into()));
        let mut place = POINT::default();
        if pressed.contains(&true) && unsafe { GetCursorPos(&mut place) }.is_ok() {
            let until = Instant::now() + FADING;
            self.shown = Some(Click { place, is_right: !pressed[0], until });
        }
    }

    pub fn layer(&self, area: RECT, shape: Shape) -> Option<Layer<'_>> {
        let click = self.shown.as_ref()?;
        let left = click.until.checked_duration_since(Instant::now())?;
        let (from, to) = placed(click.place, area, shape)?;
        Some(Layer {
            texture: &self.rings[usize::from(click.is_right)],
            slice: 0,
            colors: RGB,
            from,
            to,
            turn: 0,
            is_clear: true,
            strength: left.as_secs_f32() / FADING.as_secs_f32(),
        })
    }
}

fn placed(place: POINT, area: RECT, shape: Shape) -> Option<(RECT, RECT)> {
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    let is_inside = (area.left..area.right).contains(&place.x)
        && (area.top..area.bottom).contains(&place.y);
    if !is_inside {
        return None;
    }
    let (wide, high) = (shape.width as i32, shape.height as i32);
    let x = (place.x - area.left) * wide / width;
    let y = (place.y - area.top) * high / height;
    let half = high / PART;
    let to = RECT {
        left: (x - half).max(0),
        top: (y - half).max(0),
        right: (x + half).min(wide),
        bottom: (y + half).min(high),
    };
    let cut = |value: i32, middle: i32| (value - middle + half) * SIDE as i32 / (2 * half);
    let from = RECT {
        left: cut(to.left, x),
        top: cut(to.top, y),
        right: cut(to.right, x),
        bottom: cut(to.bottom, y),
    };
    (from.right > from.left && from.bottom > from.top).then_some((from, to))
}

fn ring([blue, green, red]: [u8; 3]) -> Vec<u8> {
    let middle = SIDE as f32 / 2.;
    let pixels = (0..SIDE * SIDE).flat_map(|number| {
        let across = (number % SIDE) as f32 + 0.5 - middle;
        let down = (number / SIDE) as f32 + 0.5 - middle;
        let far = across.hypot(down);
        let inner = (middle - 1. - far).clamp(0., 1.) * 0.35;
        let edge = (middle * 0.12 - (far - middle * 0.86).abs()).clamp(0., 1.) * 0.95;
        [blue, green, red, (inner.max(edge) * 255.) as u8]
    });
    pixels.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHAPE: Shape = Shape { width: 1280, height: 720, rate: 60 };

    #[test]
    fn a_click_is_cut_at_the_edge() {
        let area = RECT { left: 1920, top: 0, right: 3840, bottom: 1080 };
        let found = placed(POINT { x: 1920, y: 540 }, area, SHAPE);
        let (from, to) = found.unwrap_or_default();
        assert_eq!((to.left, to.top, to.right, to.bottom), (0, 328, 32, 392));
        assert_eq!((from.left, from.top, from.right, from.bottom), (64, 0, 128, 128));
        assert!(placed(POINT { x: 100, y: 540 }, area, SHAPE).is_none());
    }

    #[test]
    fn a_ring_is_clear_outside() {
        let ring = ring(LEFT_COLOR);
        assert_eq!(ring.len(), (SIDE * SIDE * 4) as usize);
        assert_eq!(ring[3], 0);
        assert!(ring[((SIDE / 2 * SIDE + SIDE / 2) * 4 + 3) as usize] > 80);
    }
}

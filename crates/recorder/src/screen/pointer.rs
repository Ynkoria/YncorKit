use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Dxgi::{
    DXGI_OUTDUPL_POINTER_SHAPE_INFO, DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MASKED_COLOR,
    DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME,
};

#[derive(Default)]
pub struct Pointer {
    pub is_visible: bool,
    pub place: POINT,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub is_new: bool,
}

impl Pointer {
    pub fn change_shape(&mut self, shape: &DXGI_OUTDUPL_POINTER_SHAPE_INFO, content: &[u8]) {
        let is_plain = shape.Type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME.0 as u32;
        let is_masked = shape.Type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MASKED_COLOR.0 as u32;
        let pitch = shape.Pitch as usize;
        self.width = shape.Width;
        self.height = if is_plain { shape.Height / 2 } else { shape.Height };
        self.pixels = if is_plain {
            plain(content, self.width as usize, self.height as usize, pitch)
        } else {
            colored(content, self.width as usize, pitch, is_masked)
        };
        self.is_new = true;
    }

    pub fn inside(&self, area: RECT) -> Option<(RECT, RECT)> {
        if !self.is_visible || self.pixels.is_empty() {
            return None;
        }
        let (x, y) = (self.place.x, self.place.y);
        let on_screen = RECT {
            left: x.max(area.left),
            top: y.max(area.top),
            right: (x + self.width as i32).min(area.right),
            bottom: (y + self.height as i32).min(area.bottom),
        };
        if on_screen.left >= on_screen.right || on_screen.top >= on_screen.bottom {
            return None;
        }
        Some((moved(on_screen, x, y), moved(on_screen, area.left, area.top)))
    }
}

fn moved(area: RECT, x: i32, y: i32) -> RECT {
    RECT {
        left: area.left - x,
        top: area.top - y,
        right: area.right - x,
        bottom: area.bottom - y,
    }
}

fn plain(content: &[u8], width: usize, height: usize, pitch: usize) -> Vec<u8> {
    let bit = |x: usize, y: usize| {
        content.get(y * pitch + x / 8).is_some_and(|byte| byte >> (7 - x % 8) & 1 == 1)
    };
    let mut pixels = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            pixels.extend(match (bit(x, y), bit(x, y + height)) {
                (false, false) => [0, 0, 0, 255],
                (false, true) => [255; 4],
                (true, false) => [0; 4],
                (true, true) => [0, 0, 0, 255],
            });
        }
    }
    pixels
}

fn colored(content: &[u8], width: usize, pitch: usize, is_masked: bool) -> Vec<u8> {
    let rows = content.chunks_exact(pitch.max(1));
    let pixels = rows.flat_map(|row| row.as_chunks::<4>().0.iter().take(width));
    pixels
        .flat_map(|&[blue, green, red, alpha]| {
            match (is_masked, alpha) {
                (false, _) => [blue, green, red, alpha],
                (true, 0) => [blue, green, red, 255],
                (true, _) if [blue, green, red] == [0; 3] => [0; 4],
                (true, _) => [0, 0, 0, 255],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pointer(x: i32, y: i32) -> Pointer {
        Pointer {
            is_visible: true,
            place: POINT { x, y },
            width: 32,
            height: 32,
            pixels: vec![0; 32 * 32 * 4],
            is_new: false,
        }
    }

    #[test]
    fn a_pointer_is_cut_at_the_edge() {
        let area = RECT { left: 100, top: 100, right: 500, bottom: 400 };
        let (from, to) = pointer(90, 380).inside(area).unwrap_or_default();
        assert_eq!((from.left, from.top, from.right, from.bottom), (10, 0, 32, 20));
        assert_eq!((to.left, to.top, to.right, to.bottom), (0, 280, 22, 300));
        assert!(pointer(500, 200).inside(area).is_none());
        assert!(pointer(60, 200).inside(area).is_none());
    }

    #[test]
    fn a_plain_pointer_gets_colors() {
        let content = [0b0011_0000, 0b0101_0000];
        let pixels = plain(&content, 4, 1, 1);
        assert_eq!(pixels[..4], [0, 0, 0, 255]);
        assert_eq!(pixels[4..8], [255; 4]);
        assert_eq!(pixels[8..12], [0; 4]);
    }
}

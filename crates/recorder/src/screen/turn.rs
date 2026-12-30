use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_MODE_ROTATION, DXGI_MODE_ROTATION_ROTATE90, DXGI_MODE_ROTATION_ROTATE180,
    DXGI_MODE_ROTATION_ROTATE270,
};

pub fn turned(area: RECT, (width, height): (i32, i32), rotation: DXGI_MODE_ROTATION) -> RECT {
    match rotation {
        DXGI_MODE_ROTATION_ROTATE90 => RECT {
            left: area.top,
            top: width - area.right,
            right: area.bottom,
            bottom: width - area.left,
        },
        DXGI_MODE_ROTATION_ROTATE180 => RECT {
            left: width - area.right,
            top: height - area.bottom,
            right: width - area.left,
            bottom: height - area.top,
        },
        DXGI_MODE_ROTATION_ROTATE270 => RECT {
            left: height - area.bottom,
            top: area.left,
            right: height - area.top,
            bottom: area.right,
        },
        _ => area,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_screen_keeps_the_size_of_the_area() {
        let area = RECT { left: 100, top: 200, right: 400, bottom: 900 };
        let quarter = turned(area, (1080, 1920), DXGI_MODE_ROTATION_ROTATE90);
        assert_eq!((quarter.left, quarter.top), (200, 680));
        assert_eq!((quarter.right - quarter.left, quarter.bottom - quarter.top), (700, 300));
        let half = turned(area, (1920, 1080), DXGI_MODE_ROTATION_ROTATE180);
        assert_eq!((half.left, half.top, half.right, half.bottom), (1520, 180, 1820, 880));
    }
}

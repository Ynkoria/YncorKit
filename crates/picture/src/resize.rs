use crate::RgbaImage;

impl RgbaImage {
    pub fn resized(&self, width: u32, height: u32) -> Option<Self> {
        let (from_width, from_height) = self.dimensions();
        if [width, height, from_width, from_height].contains(&0) {
            return None;
        }
        let across = shares(from_width, width);
        let mut rows = Vec::with_capacity((width * from_height) as usize);
        for row in self.as_raw().chunks_exact(from_width as usize * 4) {
            let row = row.as_chunks::<4>().0;
            rows.extend(across.iter().map(|(first, parts)| {
                sum(parts, row[*first..].iter().map(|pixel| pixel.map(f32::from)))
            }));
        }
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        for (first, parts) in shares(from_height, height) {
            for column in 0..width as usize {
                let places = rows[column..].iter().step_by(width as usize).skip(first);
                pixels.extend(sum(&parts, places.copied()).map(|part| part.round() as u8));
            }
        }
        Self::from_raw(width, height, pixels)
    }
}

fn shares(from: u32, to: u32) -> Vec<(usize, Vec<f32>)> {
    let step = from as f32 / to as f32;
    let reach = step.max(1.);
    (0..to)
        .map(|place| {
            let middle = (place as f32 + 0.5) * step;
            let first = (middle - reach).floor().max(0.) as u32;
            let end = ((middle + reach).ceil() as u32).clamp(first + 1, from.max(first + 1));
            let part = |place: u32| (1. - ((place as f32 + 0.5 - middle) / reach).abs()).max(0.);
            let whole: f32 = (first..end).map(part).sum();
            (first as usize, (first..end).map(|place| part(place) / whole).collect())
        })
        .collect()
}

fn sum(parts: &[f32], pixels: impl Iterator<Item = [f32; 4]>) -> [f32; 4] {
    let mut whole = [0.; 4];
    for (part, pixel) in parts.iter().zip(pixels) {
        for (sum, color) in whole.iter_mut().zip(pixel) {
            *sum += part * color;
        }
    }
    whole
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves_keep_their_colors() {
        let row = [[250, 0, 10, 255].repeat(30), [0, 90, 200, 255].repeat(30)].concat();
        let picture = RgbaImage::from_raw(60, 12, row.repeat(12));
        let small = picture.as_ref().and_then(|picture| picture.resized(6, 3));
        let pixels: Vec<[u8; 4]> = small.iter().flat_map(RgbaImage::pixels).collect();
        assert_eq!((pixels.len(), pixels[0], pixels[17]), (18, [250, 0, 10, 255], [0, 90, 200, 255]));
        let large = picture.and_then(|picture| picture.resized(120, 24));
        assert_eq!(large.map(|large| large.dimensions()), Some((120, 24)));
        assert!(RgbaImage::default().resized(2, 2).is_none());
    }
}

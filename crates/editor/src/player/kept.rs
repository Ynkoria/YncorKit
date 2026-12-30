use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;

const MOST: usize = 16;

type Size = (u32, u32);

#[derive(Clone, Copy)]
pub struct Place {
    pub from: i64,
    pub until: i64,
}

struct Still<T> {
    path: Arc<PathBuf>,
    place: Place,
    sheet: T,
    size: Size,
}

pub struct Kept<T = ID3D11Texture2D> {
    stills: VecDeque<Still<T>>,
}

impl<T> Default for Kept<T> {
    fn default() -> Self {
        Self { stills: VecDeque::new() }
    }
}

impl<T> Kept<T> {
    pub fn at(&self, path: &Arc<PathBuf>, time: i64) -> Option<(&T, Size)> {
        let is_there = |still: &&Still<T>| {
            still.path == *path && (still.place.from..still.place.until).contains(&time)
        };
        self.stills.iter().rev().find(is_there).map(|still| (&still.sheet, still.size))
    }

    pub fn last(&self, path: &Arc<PathBuf>) -> Option<(&T, Size)> {
        let same = self.stills.iter().filter(|still| still.path == *path);
        same.max_by_key(|still| still.place.from).map(|still| (&still.sheet, still.size))
    }

    pub fn unused(&mut self, size: Size) -> Option<T> {
        if self.stills.len() < MOST {
            return None;
        }
        self.stills.pop_front().filter(|still| still.size == size).map(|still| still.sheet)
    }

    pub fn add(&mut self, path: Arc<PathBuf>, place: Place, sheet: T, size: Size) {
        self.stills.push_back(Still { path, place, sheet, size });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_pictures_are_kept() {
        let path = Arc::new(PathBuf::from("a.mp4"));
        let mut kept = Kept::default();
        for number in 0..40 {
            let sheet = kept.unused((2, 2)).unwrap_or(0);
            let place = Place { from: number * 10, until: number * 10 + 10 };
            kept.add(path.clone(), place, sheet + 1, (2, 2));
        }
        assert_eq!(kept.stills.len(), MOST);
        assert!(kept.at(&path, 239).is_none() && kept.at(&path, 240).is_some());
        assert_eq!(kept.at(&path, 399).map(|(sheet, _)| *sheet), Some(3));
        assert_eq!(kept.last(&path).map(|(sheet, _)| *sheet), Some(3));
        assert!(kept.at(&Arc::new("b.mp4".into()), 399).is_none());
    }
}

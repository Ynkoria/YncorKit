const STEP: i32 = 4;

#[derive(Clone, Copy)]
struct Slot {
    start: i32,
    length: i32,
    used: bool,
}

struct Shelf {
    slot: Slot,
    places: Vec<Slot>,
}

pub struct Shelves {
    width: i32,
    height: i32,
    shelves: Vec<Shelf>,
}

impl Shelves {
    pub fn new(width: i32, height: i32) -> Self {
        let slot = Slot { start: 0, length: height, used: false };
        Self { width, height, shelves: vec![Shelf { slot, places: Vec::new() }] }
    }

    pub fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    pub fn take(&mut self, width: i32, height: i32) -> Option<(i32, i32)> {
        if width <= 0 || height <= 0 || width > self.width {
            return None;
        }
        let most = height + height / 2 + STEP;
        let index = self.fitting(width, height, |shelf| shelf.used && shelf.length <= most);
        let index = match index.or_else(|| self.fitting(width, height, |shelf| !shelf.used)) {
            Some(index) => index,
            None => self.fitting(width, height, |_| true)?,
        };
        if !self.shelves[index].slot.used {
            self.open(index, height);
        }
        let shelf = &mut self.shelves[index];
        let place = shelf.places.iter().position(|place| !place.used && place.length >= width)?;
        let free = shelf.places[place];
        shelf.places[place] = Slot { length: width, used: true, ..free };
        if free.length > width {
            let rest = Slot { start: free.start + width, length: free.length - width, used: false };
            shelf.places.insert(place + 1, rest);
        }
        Some((free.start, shelf.slot.start))
    }

    pub fn give_back(&mut self, left: i32, top: i32) {
        let Ok(index) = self.shelves.binary_search_by_key(&top, |shelf| shelf.slot.start) else {
            return;
        };
        let places = &mut self.shelves[index].places;
        if let Ok(place) = places.binary_search_by_key(&left, |place| place.start) {
            places[place].used = false;
            merge(places, place, |place| place);
        }
        if let [Slot { used: false, .. }] = places[..] {
            places.clear();
            self.shelves[index].slot.used = false;
            merge(&mut self.shelves, index, |shelf| &mut shelf.slot);
        }
    }

    fn fitting(&self, width: i32, height: i32, wanted: impl Fn(&Slot) -> bool) -> Option<usize> {
        let fits = |shelf: &Shelf| {
            let has_room = || shelf.places.iter().any(|place| !place.used && place.length >= width);
            shelf.slot.length >= height && wanted(&shelf.slot) && (!shelf.slot.used || has_room())
        };
        let found = self.shelves.iter().enumerate().filter(|(_, shelf)| fits(shelf));
        found.min_by_key(|(_, shelf)| shelf.slot.length).map(|(index, _)| index)
    }

    fn open(&mut self, index: usize, height: i32) {
        let shelf = &mut self.shelves[index];
        let all = shelf.slot;
        let height = ((height + STEP - 1) / STEP * STEP).min(all.length);
        shelf.slot = Slot { length: height, used: true, ..all };
        shelf.places = vec![Slot { start: 0, length: self.width, used: false }];
        if all.length > height {
            let slot = Slot { start: all.start + height, length: all.length - height, used: false };
            self.shelves.insert(index + 1, Shelf { slot, places: Vec::new() });
        }
    }
}

fn merge<T>(all: &mut Vec<T>, index: usize, slot: impl Fn(&mut T) -> &mut Slot) {
    let first = if index > 0 && !slot(&mut all[index - 1]).used { index - 1 } else { index };
    while first + 1 < all.len() && !slot(&mut all[first + 1]).used {
        let length = slot(&mut all[first + 1]).length;
        slot(&mut all[first]).length += length;
        all.remove(first + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Dice;

    #[test]
    fn places_never_overlap() {
        let mut shelves = Shelves::new(256, 256);
        let mut dice = Dice::new(7);
        let mut taken: Vec<[i32; 4]> = Vec::new();
        let mut count = 0;
        for _ in 0..4000 {
            if !taken.is_empty() && dice.chance(45, 100) {
                let [left, top, ..] = taken.swap_remove(dice.roll() as usize % taken.len());
                shelves.give_back(left, top);
                continue;
            }
            let [width, height] = [0; 2].map(|_: i32| 1 + (dice.roll() % 40) as i32);
            if let Some((left, top)) = shelves.take(width, height) {
                count += 1;
                assert!(left + width <= 256 && top + height <= 256);
                let apart = |other: &[i32; 4]| {
                    left + width <= other[0]
                        || other[0] + other[2] <= left
                        || top + height <= other[1]
                        || other[1] + other[3] <= top
                };
                assert!(taken.iter().all(apart));
                taken.push([left, top, width, height]);
            }
        }
        assert!(count > 1000);
        taken.iter().for_each(|[left, top, ..]| shelves.give_back(*left, *top));
        assert_eq!(shelves.take(256, 256), Some((0, 0)));
        assert_eq!(shelves.take(1, 1), None);
    }
}

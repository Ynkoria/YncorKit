use super::choice::choices;
use serde::{Deserialize, Serialize};

choices!(Part {
    Start = "start",
    Windows = "windows",
    Pins = "pins",
    Apps = "apps",
    Search = "search",
    Tasks = "tasks",
    Widgets = "widgets",
    Wheel = "wheel",
    Media = "media",
    Music = "music",
    Network = "network",
    Processor = "processor",
    Memory = "memory",
    Battery = "battery",
    Volume = "volume",
    Work = "work",
    Hidden = "hidden",
    Quick = "quick",
    Clock = "clock",
    Notices = "notices",
    Desktop = "desktop",
});

choices!(Side { Left = "left", Middle = "middle", Right = "right" });

const LAUNCH: [Part; 6] = [Part::Start, Part::Search, Part::Tasks, Part::Windows, Part::Pins, Part::Apps];
const USUAL: [Part; 21] = [
    Part::Start,
    Part::Search,
    Part::Tasks,
    Part::Wheel,
    Part::Windows,
    Part::Pins,
    Part::Apps,
    Part::Widgets,
    Part::Media,
    Part::Music,
    Part::Work,
    Part::Network,
    Part::Processor,
    Part::Memory,
    Part::Volume,
    Part::Battery,
    Part::Hidden,
    Part::Quick,
    Part::Clock,
    Part::Notices,
    Part::Desktop,
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PartStyle {
    pub left: Vec<Part>,
    pub middle: Vec<Part>,
    pub right: Vec<Part>,
    pub seconds: bool,
    pub date: bool,
    pub only_used: bool,
}

impl Default for PartStyle {
    fn default() -> Self {
        Self {
            left: Vec::new(),
            middle: vec![Part::Start, Part::Windows],
            right: vec![Part::Work, Part::Hidden, Part::Quick, Part::Clock, Part::Notices],
            seconds: false,
            date: true,
            only_used: true,
        }
    }
}

impl PartStyle {
    pub fn repaired(mut self) -> Self {
        let mut known: Vec<Part> = Vec::new();
        for parts in [&mut self.left, &mut self.middle, &mut self.right] {
            parts.retain(|part| {
                let is_new = !known.contains(part);
                known.push(*part);
                is_new
            });
        }
        self
    }

    pub fn of(&self, side: Side) -> &Vec<Part> {
        match side {
            Side::Left => &self.left,
            Side::Middle => &self.middle,
            Side::Right => &self.right,
        }
    }

    fn change(&mut self, side: Side) -> &mut Vec<Part> {
        match side {
            Side::Left => &mut self.left,
            Side::Middle => &mut self.middle,
            Side::Right => &mut self.right,
        }
    }

    pub fn has(&self, part: Part) -> bool {
        self.side_of(part).is_some()
    }

    pub fn side_of(&self, part: Part) -> Option<Side> {
        Side::ALL.iter().copied().find(|side| self.of(*side).contains(&part))
    }

    pub fn put(&mut self, part: Part, side: Option<Side>) {
        for side in Side::ALL {
            self.change(*side).retain(|known| *known != part);
        }
        if let Some(side) = side {
            self.change(side).push(part);
        }
    }

    pub fn place(&mut self, part: Part, side: Side, before: Option<Part>) {
        if before == Some(part) {
            return;
        }
        self.put(part, None);
        let parts = self.change(side);
        let at = before.and_then(|before| parts.iter().position(|known| *known == before));
        parts.insert(at.unwrap_or(parts.len()), part);
    }

    pub fn turn(&mut self, part: Part, is_on: bool) {
        if !is_on {
            return self.put(part, None);
        }
        if self.has(part) {
            return;
        }
        let middle = self.gathered().unwrap_or(Side::Middle);
        let side = match part {
            _ if LAUNCH.contains(&part) || part == Part::Wheel => middle,
            Part::Media | Part::Music | Part::Widgets if middle != Side::Left => Side::Left,
            _ => Side::Right,
        };
        let rank = |part: Part| USUAL.iter().position(|known| *known == part);
        let before = self.of(side).iter().copied().find(|known| rank(*known) > rank(part));
        self.place(part, side, before);
    }

    pub fn gathered(&self) -> Option<Side> {
        [Part::Windows, Part::Apps, Part::Pins, Part::Start].into_iter().find_map(|part| self.side_of(part))
    }

    pub fn gather(&mut self, side: Side) {
        let every = self.left.iter().chain(&self.middle).chain(&self.right);
        let mut moved: Vec<_> = every.copied().filter(|part| LAUNCH.contains(part)).collect();
        moved.iter().for_each(|part| self.put(*part, None));
        let parts = self.change(side);
        moved.append(parts);
        *parts = moved;
    }

    pub fn shift(&mut self, part: Part, forward: bool) {
        let Some(side) = self.side_of(part) else {
            return;
        };
        let parts = self.change(side);
        let Some(place) = parts.iter().position(|known| *known == part) else {
            return;
        };
        let other = if forward { place + 1 } else { place.wrapping_sub(1) };
        if other < parts.len() {
            parts.swap(place, other);
        } else if let Some(next) = beside(side, forward) {
            self.put(part, None);
            let parts = self.change(next);
            let place = if forward { 0 } else { parts.len() };
            parts.insert(place, part);
        }
    }
}

fn beside(side: Side, forward: bool) -> Option<Side> {
    let place = Side::ALL.iter().position(|known| *known == side)?;
    let next = if forward { place + 1 } else { place.wrapping_sub(1) };
    Side::ALL.get(next).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_shown_only_once() {
        let parts = PartStyle {
            left: vec![Part::Clock, Part::Clock],
            middle: vec![Part::Clock],
            right: vec![Part::Pins],
            ..PartStyle::default()
        };
        let parts = parts.repaired();
        assert_eq!((parts.left, parts.middle), (vec![Part::Clock], vec![]));
    }

    #[test]
    fn a_part_comes_back_to_its_usual_place() {
        let first = PartStyle::default();
        for part in Part::ALL.iter().copied().filter(|part| first.has(*part)) {
            let mut parts = first.clone();
            parts.turn(part, false);
            assert!(!parts.has(part));
            parts.turn(part, true);
            assert_eq!(parts, first, "{part:?}");
        }
        assert!(Part::ALL.iter().all(|part| USUAL.contains(part)));
    }

    #[test]
    fn the_apps_move_together() {
        let mut parts = PartStyle::default();
        parts.gather(Side::Right);
        assert_eq!((parts.gathered(), parts.right[0], parts.right[1]), (Some(Side::Right), Part::Start, Part::Windows));
        parts.gather(Side::Middle);
        assert_eq!(parts, PartStyle::default());
    }

    #[test]
    fn a_dropped_part_goes_before_the_other() {
        let mut parts = PartStyle::default();
        parts.place(Part::Clock, Side::Middle, Some(Part::Windows));
        assert_eq!(parts.middle, [Part::Start, Part::Clock, Part::Windows]);
        parts.place(Part::Clock, Side::Left, None);
        assert_eq!((parts.left.as_slice(), parts.middle.len()), ([Part::Clock].as_slice(), 2));
        parts.place(Part::Clock, Side::Left, Some(Part::Clock));
        assert!(parts.has(Part::Clock));
    }

    #[test]
    fn a_part_moves_over_to_the_next_side() {
        let mut parts = PartStyle {
            left: vec![Part::Pins, Part::Apps],
            middle: vec![Part::Media],
            right: Vec::new(),
            ..PartStyle::default()
        };
        parts.shift(Part::Pins, true);
        assert_eq!(parts.left, [Part::Apps, Part::Pins]);
        parts.shift(Part::Pins, true);
        assert_eq!(parts.middle, [Part::Pins, Part::Media]);
        parts.shift(Part::Apps, false);
        assert_eq!(parts.left, [Part::Apps]);
        parts.shift(Part::Pins, false);
        assert_eq!(parts.left, [Part::Apps, Part::Pins]);
    }
}

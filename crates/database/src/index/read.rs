use super::key::key;
use super::layout::*;
use super::{DataFilter, Numbers, ResolvedBy, Rule, Strings};
use crate::bytes::{long, number, part};
use crate::{Error, Status};

#[derive(Default)]
pub struct Index {
    data: Vec<u8>,
    problems: usize,
    slots: usize,
    languages: usize,
    names_start: usize,
    languages_start: usize,
    numbers_start: usize,
    slots_start: usize,
    strings_start: usize,
}

impl Index {
    pub fn new(data: Vec<u8>) -> Result<Self, Error> {
        let size = |place: usize| number(&data, place * 4).map(|size| size as usize).ok_or(Error::Damaged);
        let (problems, slots, languages) = (size(0)?, size(1)?, size(2)?);
        let after = |start: usize, count: usize, size: usize| {
            count.checked_mul(size).and_then(|size| start.checked_add(size)).ok_or(Error::Damaged)
        };
        let names_start = after(HEADER_SIZE, problems, RECORD_SIZE)?;
        let languages_start = after(names_start, problems, 4)?;
        let numbers_start = after(languages_start, languages, 4)?;
        let slots_start = after(numbers_start, size(3)?, 4)?;
        let strings_start = after(slots_start, slots, SLOT_SIZE)?;
        if after(strings_start, size(4)?, 1)? != data.len() || !slots.is_power_of_two() {
            return Err(Error::Damaged);
        }
        Ok(Self {
            data,
            problems,
            slots,
            languages,
            names_start,
            languages_start,
            numbers_start,
            slots_start,
            strings_start,
        })
    }

    pub fn problem_count(&self) -> usize {
        self.problems
    }

    pub fn languages(&self) -> Vec<String> {
        let places = (0..self.languages).filter_map(|place| number(&self.data, self.languages_start + place * 4));
        places.map(|place| self.string(place).to_owned()).collect()
    }

    pub fn name(&self, position: usize) -> &str {
        self.string(self.field(position, NAME))
    }

    pub fn position(&self, name: &str) -> Option<usize> {
        let place = |rank: usize| number(&self.data, self.names_start + rank * 4).unwrap_or(NONE) as usize;
        let (mut start, mut end) = (0, self.problems);
        while start < end {
            let middle = (start + end) / 2;
            if self.name(place(middle)) < name {
                start = middle + 1;
            } else {
                end = middle;
            }
        }
        let position = place(start);
        (start < self.problems && self.name(position) == name).then_some(position)
    }

    pub fn rule(&self, position: usize) -> Option<Rule<'_>> {
        let field = |field: usize| self.field(position, field);
        let optional = |place: usize| Some(field(place)).filter(|value| *value != NONE);
        let flags = field(FLAGS);
        let has = |flag: u32| flags & flag != 0;
        has(HAS_RULE).then(|| Rule {
            position,
            name: self.string(field(NAME)),
            channel: self.string(field(CHANNEL)),
            sources: Strings(self.list(field(SOURCES), field(SOURCES + 1))),
            event_ids: self.list(field(EVENT_IDS), field(EVENT_IDS + 1)),
            contains_any: Strings(self.list(field(WANTED), field(WANTED + 1))),
            data: optional(DATA_INDEX).map(|index| DataFilter {
                index: index as usize,
                values: Strings(self.list(field(DATA_VALUES) >> 8, field(DATA_VALUES) & 0xff)),
                equals: has(DATA_EQUALS),
            }),
            group_by: optional(GROUP_BY).map(|index| index as usize),
            resolved_by: optional(RESOLVED_EVENT).map(|event_id| ResolvedBy {
                event_id,
                index: field(RESOLVED_INDEX) as usize,
            }),
            days: field(DAYS),
            min_count: field(MIN_COUNT) as usize,
            status: match flags >> STATUS_SHIFT & 0xff {
                0 => Status::Fixable,
                1 => Status::Manual,
                2 => Status::Unknown,
                _ => Status::Hidden,
            },
            priority: (flags >> PRIORITY_SHIFT) as u8,
            check_service: has(CHECK_SERVICE),
            store_name: has(STORE_NAME),
        })
    }

    pub fn candidates(&self, channel: &str, source: &str, event_id: u32) -> impl Iterator<Item = Rule<'_>> {
        [Some(event_id), None]
            .map(|event_id| self.find(key(channel, source, event_id)))
            .into_iter()
            .flat_map(|positions| positions.iter())
            .filter_map(|position| self.rule(position as usize))
    }

    fn find(&self, wanted: u64) -> Numbers<'_> {
        let mut slot = wanted as usize;
        for _ in 0..self.slots {
            slot &= self.slots - 1;
            let start = self.slots_start + slot * SLOT_SIZE;
            match long(&self.data, start) {
                Some(found) if found == wanted => {
                    let place = number(&self.data, start + 8).zip(number(&self.data, start + 12));
                    let (start, length) = place.unwrap_or_default();
                    return self.list(start, length);
                }
                Some(0) | None => break,
                Some(_) => slot += 1,
            }
        }
        self.list(0, 0)
    }

    fn field(&self, position: usize, field: usize) -> u32 {
        if position >= self.problems {
            return 0;
        }
        number(&self.data, HEADER_SIZE + position * RECORD_SIZE + field * 4).unwrap_or_default()
    }

    fn list(&self, start: u32, length: u32) -> Numbers<'_> {
        let start = self.numbers_start + start as usize * 4;
        let numbers = self.data.get(..self.slots_start).and_then(|data| part(data, start, length as usize * 4));
        Numbers { index: self, bytes: numbers.unwrap_or_default() }
    }

    pub(super) fn string(&self, place: u32) -> &str {
        let (start, length) = (place as usize >> 8, place as usize & 0xff);
        let text = part(&self.data, self.strings_start + start, length).unwrap_or_default();
        std::str::from_utf8(text).unwrap_or_default()
    }
}

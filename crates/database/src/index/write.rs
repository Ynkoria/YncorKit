use super::key::key;
use super::layout::*;
use crate::{Error, Problem, ProblemRule};
use std::collections::BTreeMap;

const MAX_TEXT: usize = 255;
const MAX_LIST: usize = 16;
const MAX_TEXTS: usize = 1 << 24;

#[derive(Default)]
struct Writer {
    numbers: Vec<u32>,
    strings: Vec<u8>,
    known: BTreeMap<String, u32>,
}

pub fn write(problems: &[Problem], languages: &[String]) -> Result<Vec<u8>, Error> {
    let mut writer = Writer::default();
    let mut records = Vec::new();
    for problem in problems {
        records.extend(writer.record(problem)?);
    }
    let mut names: Vec<_> = (0..problems.len() as u32).collect();
    names.sort_by_key(|position| &problems[*position as usize].name);
    if let Some(pair) = names.windows(2).find(|pair| problems[pair[0] as usize].name == problems[pair[1] as usize].name) {
        return Err(Error::Problem(format!("{}: the name is used twice", problems[pair[0] as usize].name)));
    }
    let languages = languages.iter().map(|name| writer.text(name)).collect::<Result<Vec<_>, _>>()?;
    let slots = writer.slots(problems)?;
    let sizes = [problems.len(), slots.len() / SLOT_SIZE, languages.len(), writer.numbers.len(), writer.strings.len(), 0, 0, 0];
    let numbers = sizes.into_iter().map(|size| size as u32);
    let numbers = numbers.chain(records).chain(names).chain(languages).chain(writer.numbers);
    let mut data: Vec<u8> = numbers.flat_map(u32::to_le_bytes).collect();
    data.extend(slots);
    data.extend(writer.strings);
    Ok(data)
}

impl Writer {
    fn text(&mut self, text: &str) -> Result<u32, Error> {
        if let Some(known) = self.known.get(text) {
            return Ok(*known);
        }
        if text.len() > MAX_TEXT || self.strings.len() >= MAX_TEXTS {
            return Err(Error::Problem(format!("{text}: too long")));
        }
        let place = (self.strings.len() << 8 | text.len()) as u32;
        self.strings.extend(text.bytes());
        self.known.insert(text.to_owned(), place);
        Ok(place)
    }

    fn list(&mut self, values: Vec<u32>) -> [u32; 2] {
        let place = [self.numbers.len() as u32, values.len() as u32];
        self.numbers.extend(values);
        place
    }

    fn texts(&mut self, texts: &[String]) -> Result<[u32; 2], Error> {
        let places = texts.iter().map(|text| self.text(text)).collect::<Result<_, _>>()?;
        Ok(self.list(places))
    }

    fn record(&mut self, problem: &Problem) -> Result<[u32; RECORD_SIZE / 4], Error> {
        let mut record = [0; RECORD_SIZE / 4];
        record[NAME] = self.text(&problem.name)?;
        let Some(rule) = &problem.rule else {
            return Ok(record);
        };
        let wanted = rule.data.as_ref().map(|data| data.1.as_slice()).unwrap_or_default();
        if rule.sources.len().max(rule.event_ids.len()).max(wanted.len()) > MAX_LIST {
            return Err(Error::Problem(format!("{}: more than {MAX_LIST} sources, event numbers or values", problem.name)));
        }
        record[CHANNEL] = self.text(&rule.channel)?;
        record[SOURCES..EVENT_IDS].copy_from_slice(&self.texts(&rule.sources)?);
        record[EVENT_IDS..WANTED].copy_from_slice(&self.list(rule.event_ids.clone()));
        record[WANTED..DATA_INDEX].copy_from_slice(&self.texts(&rule.contains_any)?);
        record[DATA_INDEX] = rule.data.as_ref().map_or(NONE, |data| data.0);
        let [start, length] = self.texts(wanted)?;
        if start as usize >= MAX_TEXTS {
            return Err(Error::Problem(format!("{}: the database is full", problem.name)));
        }
        record[DATA_VALUES] = start << 8 | length;
        record[GROUP_BY] = rule.group_by.unwrap_or(NONE);
        let (event_id, index) = rule.resolved_by.unwrap_or((NONE, NONE));
        record[RESOLVED_EVENT] = event_id;
        record[RESOLVED_INDEX] = index;
        record[DAYS] = rule.days;
        record[MIN_COUNT] = rule.min_count;
        record[FLAGS] = flags(rule);
        Ok(record)
    }

    fn slots(&mut self, problems: &[Problem]) -> Result<Vec<u8>, Error> {
        let mut places: BTreeMap<u64, Vec<u32>> = BTreeMap::new();
        for (position, problem) in (0..).zip(problems) {
            let Some(rule) = &problem.rule else {
                continue;
            };
            let event_ids: Vec<_> = if rule.event_ids.is_empty() {
                vec![None]
            } else {
                rule.event_ids.iter().copied().map(Some).collect()
            };
            for source in &rule.sources {
                for event_id in &event_ids {
                    let positions = places.entry(key(&rule.channel, source, *event_id)).or_default();
                    if positions.last() != Some(&position) {
                        positions.push(position);
                    }
                }
            }
        }
        let count = (places.len() * 2).next_power_of_two();
        let mut slots = vec![(0_u64, [0_u32; 2]); count];
        for (key, positions) in places {
            let mut slot = key as usize & (count - 1);
            while slots[slot].0 != 0 {
                slot = (slot + 1) & (count - 1);
            }
            slots[slot] = (key, self.list(positions));
        }
        let bytes = |(key, [start, length]): (u64, [u32; 2])| {
            let place = u64::from(start) | u64::from(length) << 32;
            [key.to_le_bytes(), place.to_le_bytes()].concat()
        };
        Ok(slots.into_iter().flat_map(bytes).collect())
    }
}

fn flags(rule: &ProblemRule) -> u32 {
    let flag = |is_set: bool, flag: u32| if is_set { flag } else { 0 };
    HAS_RULE
        | flag(rule.data.as_ref().is_some_and(|data| data.2), DATA_EQUALS)
        | flag(rule.check_service, CHECK_SERVICE)
        | flag(rule.store_name, STORE_NAME)
        | (rule.status as u32) << STATUS_SHIFT
        | u32::from(rule.priority) << PRIORITY_SHIFT
}

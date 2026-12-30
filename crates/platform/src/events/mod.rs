mod description;
mod handle;
mod value;

pub use description::description;

use crate::{Error, Result, time};
use handle::Handle;
use std::time::SystemTime;
use value::Values;
use windows::Win32::Foundation::{ERROR_EVT_CHANNEL_NOT_FOUND, ERROR_FILE_CORRUPT, ERROR_NO_MORE_ITEMS};
use windows::Win32::System::EventLog::{
    EvtCreateRenderContext, EvtNext, EvtQuery, EvtQueryChannelPath, EvtQueryReverseDirection,
    EvtRenderContextUser, EvtRenderContextValues,
};
use windows::core::{HSTRING, PCWSTR, w};

const BATCH_SIZE: usize = 64;

const FIELDS: [PCWSTR; 5] = [
    w!("Event/System/Provider/@Name"),
    w!("Event/System/EventID"),
    w!("Event/System/Level"),
    w!("Event/System/TimeCreated/@SystemTime"),
    w!("Event/System/EventRecordID"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub source: String,
    pub event_id: u32,
    pub level: u8,
    pub time: SystemTime,
    pub record_id: u64,
    pub values: Vec<String>,
}

struct Reader {
    system: Handle,
    data: Handle,
}

impl Reader {
    fn new() -> Result<Self> {
        let system =
            unsafe { EvtCreateRenderContext(Some(&FIELDS), EvtRenderContextValues.0 as u32) }?;
        let system = Handle(system);
        let data = Handle(unsafe { EvtCreateRenderContext(None, EvtRenderContextUser.0 as u32) }?);
        Ok(Self { system, data })
    }

    fn convert(&self, event: &Handle) -> Result<Record> {
        let system = Values::read(&self.system, event)?;
        Ok(Record {
            source: system.text(0),
            event_id: system.number(1) as u32,
            level: system.number(2) as u8,
            time: time::from_filetime(system.number(3)),
            record_id: system.number(4),
            values: Values::read(&self.data, event)?.texts(),
        })
    }
}

pub fn read(channel: &str, query: &str) -> Result<Vec<Record>> {
    let results = search(channel, query)?;
    let reader = Reader::new()?;
    let mut records = Vec::new();
    loop {
        let events = next_batch(&results)?;
        if events.is_empty() {
            return Ok(records);
        }
        for event in &events {
            if let Ok(record) = reader.convert(event) {
                records.push(record);
            }
        }
    }
}

pub fn exists(channel: &str) -> Result<bool> {
    match search(channel, "*[System[EventRecordID=0]]") {
        Ok(_) => Ok(true),
        Err(error) if error.code() == ERROR_EVT_CHANNEL_NOT_FOUND.to_hresult() => Ok(false),
        Err(error) => Err(error),
    }
}

pub fn unreadable() -> Error {
    ERROR_FILE_CORRUPT.to_hresult().into()
}

fn search(channel: &str, query: &str) -> Result<Handle> {
    let flags = EvtQueryChannelPath.0 | EvtQueryReverseDirection.0;
    let (channel, query) = (HSTRING::from(channel), HSTRING::from(query));
    unsafe { EvtQuery(None, &channel, &query, flags as u32) }.map(Handle)
}

fn next_batch(results: &Handle) -> Result<Vec<Handle>> {
    let mut batch = [0isize; BATCH_SIZE];
    let mut count = 0;
    match unsafe { EvtNext(results.0, &mut batch, u32::MAX, 0, &mut count) } {
        Ok(()) => Ok(batch
            .into_iter()
            .take(count as usize)
            .map(Handle::raw)
            .collect()),
        Err(error) if error.code() == ERROR_NO_MORE_ITEMS.to_hresult() => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

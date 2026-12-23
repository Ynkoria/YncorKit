use crate::Result;
use super::{handle::Handle, next_batch, search, value::Values};
use windows::Win32::System::EventLog::{
    EvtCreateRenderContext, EvtFormatMessage, EvtFormatMessageEvent, EvtOpenPublisherMetadata,
    EvtRenderContextValues,
};
use windows::core::{HSTRING, w};

pub fn description(channel: &str, record_id: u64) -> Result<Option<String>> {
    let results = search(channel, &format!("*[System[EventRecordID={record_id}]]"))?;
    let Some(event) = next_batch(&results)?.into_iter().next() else {
        return Ok(None);
    };
    let area = [w!("Event/System/Provider/@Name")];
    let context = unsafe { EvtCreateRenderContext(Some(&area), EvtRenderContextValues.0 as u32) }?;
    let source = HSTRING::from(Values::read(&Handle(context), &event)?.text(0));
    let metadata = unsafe { EvtOpenPublisherMetadata(None, &source, None, 0, 0) }?;
    message(&Handle(metadata), &event).map(Some)
}

fn message(metadata: &Handle, event: &Handle) -> Result<String> {
    let flag = EvtFormatMessageEvent.0 as u32;
    let format_into = |buffer: Option<&mut [u16]>, needed: &mut u32| unsafe {
        EvtFormatMessage(Some(metadata.0), Some(event.0), 0, None, flag, buffer, needed)
    };
    let mut needed = 0;
    let first = format_into(None, &mut needed);
    if needed == 0 {
        first?;
    }
    let mut buffer = vec![0u16; needed as usize];
    format_into(Some(&mut buffer), &mut needed)?;
    let last = buffer.iter().position(|letter| *letter == 0);
    let message = &buffer[..last.unwrap_or(buffer.len())];
    Ok(String::from_utf16_lossy(message).trim().to_owned())
}

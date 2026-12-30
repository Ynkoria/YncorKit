const START: u64 = 0xcbf2_9ce4_8422_2325;
const STEP: u64 = 0x0000_0100_0000_01b3;
const ANY_EVENT: u32 = u32::MAX;

pub fn key(channel: &str, source: &str, event_id: Option<u32>) -> u64 {
    let channel = channel.bytes().chain([0]);
    let source = source.bytes().map(|letter| letter.to_ascii_lowercase()).chain([0]);
    let event_id = event_id.unwrap_or(ANY_EVENT).to_le_bytes();
    let hash = channel.chain(source).chain(event_id).fold(START, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(STEP));
    (hash ^ (hash >> 32)).max(1)
}

pub const HEADER_SIZE: usize = 8 * 4;
pub const RECORD_SIZE: usize = 16 * 4;
pub const SLOT_SIZE: usize = 16;
pub const NONE: u32 = u32::MAX;

pub const NAME: usize = 0;
pub const CHANNEL: usize = 1;
pub const SOURCES: usize = 2;
pub const EVENT_IDS: usize = 4;
pub const WANTED: usize = 6;
pub const DATA_INDEX: usize = 8;
pub const DATA_VALUES: usize = 9;
pub const GROUP_BY: usize = 10;
pub const RESOLVED_EVENT: usize = 11;
pub const RESOLVED_INDEX: usize = 12;
pub const DAYS: usize = 13;
pub const MIN_COUNT: usize = 14;
pub const FLAGS: usize = 15;

pub const HAS_RULE: u32 = 1;
pub const DATA_EQUALS: u32 = 1 << 1;
pub const CHECK_SERVICE: u32 = 1 << 2;
pub const STORE_NAME: u32 = 1 << 3;
pub const STATUS_SHIFT: u32 = 8;
pub const PRIORITY_SHIFT: u32 = 16;

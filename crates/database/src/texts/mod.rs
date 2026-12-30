mod read;
mod write;

pub use read::Texts;
pub use write::write;

const ABSENT: u32 = u32::MAX;
const NO_PRIVATE: u16 = u16::MAX;
const AREAS: usize = 4;

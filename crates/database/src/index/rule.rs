use super::Index;
use crate::Status;

#[derive(Clone, Copy)]
pub struct Numbers<'a> {
    pub(super) index: &'a Index,
    pub(super) bytes: &'a [u8],
}

#[derive(Clone, Copy)]
pub struct Strings<'a>(pub(super) Numbers<'a>);

pub struct DataFilter<'a> {
    pub index: usize,
    pub values: Strings<'a>,
    pub equals: bool,
}

pub struct ResolvedBy {
    pub event_id: u32,
    pub index: usize,
}

pub struct Rule<'a> {
    pub position: usize,
    pub name: &'a str,
    pub channel: &'a str,
    pub sources: Strings<'a>,
    pub event_ids: Numbers<'a>,
    pub contains_any: Strings<'a>,
    pub data: Option<DataFilter<'a>>,
    pub group_by: Option<usize>,
    pub resolved_by: Option<ResolvedBy>,
    pub days: u32,
    pub min_count: usize,
    pub status: Status,
    pub priority: u8,
    pub check_service: bool,
    pub store_name: bool,
}

impl<'a> Numbers<'a> {
    pub fn iter(self) -> impl Iterator<Item = u32> + use<'a> {
        self.bytes.as_chunks().0.iter().map(|bytes| u32::from_le_bytes(*bytes))
    }

    pub fn is_empty(self) -> bool {
        self.bytes.is_empty()
    }
}

impl<'a> Strings<'a> {
    pub fn iter(self) -> impl Iterator<Item = &'a str> + use<'a> {
        self.0.iter().map(move |place| self.0.index.string(place))
    }

    pub fn is_empty(self) -> bool {
        self.0.is_empty()
    }
}

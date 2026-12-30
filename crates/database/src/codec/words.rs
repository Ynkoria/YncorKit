use super::short_codes;
use crate::bytes::number;

#[derive(Default)]
pub struct Words {
    table: Vec<u8>,
    ends: Vec<u32>,
    short: usize,
}

impl Words {
    pub fn new(table: Vec<u8>) -> Option<Self> {
        let count = number(&table, 0)? as usize;
        let start = count.checked_add(4)?;
        let mut end = u32::try_from(start).ok()?;
        let mut ends = Vec::with_capacity(table.len().min(count) + 1);
        ends.push(end);
        for length in table.get(4..start)? {
            end = end.checked_add(u32::from(*length))?;
            ends.push(end);
        }
        (end as usize == table.len()).then(|| Self { table, ends, short: short_codes(count) })
    }

    pub fn decode(&self, packed: &[u8]) -> Option<String> {
        let mut output = Vec::with_capacity(packed.len() * 4);
        let mut codes = packed.iter();
        while let Some(first) = codes.next() {
            let first = usize::from(*first);
            let code = if first < self.short {
                first
            } else {
                self.short + (first - self.short) * 256 + usize::from(*codes.next()?)
            };
            let (start, end) = (*self.ends.get(code)?, *self.ends.get(code + 1)?);
            output.extend_from_slice(self.table.get(start as usize..end as usize)?);
        }
        String::from_utf8(output).ok()
    }
}

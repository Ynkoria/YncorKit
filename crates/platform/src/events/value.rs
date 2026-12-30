use crate::Result;
use super::handle::Handle;
use windows::Win32::System::EventLog::{
    EVT_VARIANT, EvtRender, EvtRenderEventValues, EvtVarTypeAnsiString, EvtVarTypeBinary,
    EvtVarTypeBoolean, EvtVarTypeByte, EvtVarTypeFileTime, EvtVarTypeGuid, EvtVarTypeHexInt32,
    EvtVarTypeHexInt64, EvtVarTypeInt16, EvtVarTypeInt32, EvtVarTypeInt64, EvtVarTypeSByte,
    EvtVarTypeSizeT, EvtVarTypeString, EvtVarTypeUInt16, EvtVarTypeUInt32, EvtVarTypeUInt64,
};

const ARRAY_FLAG: u32 = 128;
const USUAL_SIZE: usize = 512;

pub(super) struct Values {
    buffer: Vec<u64>,
    count: usize,
}

impl Values {
    pub fn read(context: &Handle, event: &Handle) -> Result<Self> {
        let (mut needed, mut count) = (0, 0);
        let flag = EvtRenderEventValues.0 as u32;
        let mut render = |buffer: &mut Vec<u64>| {
            let size = size_of_val(buffer.as_slice()) as u32;
            let target = Some(buffer.as_mut_ptr().cast());
            let done = unsafe {
                EvtRender(Some(context.0), event.0, flag, size, target, &mut needed, &mut count)
            };
            (done, needed as usize)
        };
        let mut buffer = vec![0u64; USUAL_SIZE];
        if let (Err(error), needed) = render(&mut buffer) {
            if needed <= size_of_val(buffer.as_slice()) {
                return Err(error);
            }
            buffer = vec![0u64; needed.div_ceil(size_of::<u64>())];
            render(&mut buffer).0?;
        }
        Ok(Self {
            buffer,
            count: count as usize,
        })
    }

    fn list(&self) -> &[EVT_VARIANT] {
        if self.count == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.buffer.as_ptr().cast(), self.count) }
    }

    pub fn text(&self, index: usize) -> String {
        self.list().get(index).map(to_text).unwrap_or_default()
    }

    pub fn number(&self, index: usize) -> u64 {
        self.list().get(index).and_then(to_number).unwrap_or_default()
    }

    pub fn texts(&self) -> Vec<String> {
        self.list().iter().map(to_text).collect()
    }
}

fn to_number(value: &EVT_VARIANT) -> Option<u64> {
    let kind = value.Type as i32;
    let raw = value.Anonymous;
    unsafe {
        if kind == EvtVarTypeByte.0 || kind == EvtVarTypeSByte.0 {
            Some(raw.ByteVal.into())
        } else if kind == EvtVarTypeUInt16.0 || kind == EvtVarTypeInt16.0 {
            Some(raw.UInt16Val.into())
        } else if [EvtVarTypeUInt32.0, EvtVarTypeInt32.0, EvtVarTypeHexInt32.0].contains(&kind) {
            Some(raw.UInt32Val.into())
        } else if kind == EvtVarTypeBoolean.0 {
            Some(raw.BooleanVal.as_bool().into())
        } else if kind == EvtVarTypeSizeT.0 {
            Some(raw.SizeTVal as u64)
        } else {
            [
                EvtVarTypeUInt64.0,
                EvtVarTypeInt64.0,
                EvtVarTypeHexInt64.0,
                EvtVarTypeFileTime.0,
            ]
            .contains(&kind)
            .then_some(raw.UInt64Val)
        }
    }
}

fn to_text(value: &EVT_VARIANT) -> String {
    let kind = value.Type as i32;
    if value.Type & ARRAY_FLAG != 0 {
        return String::new();
    }
    unsafe {
        if kind == EvtVarTypeString.0 {
            value.Anonymous.StringVal.to_string().unwrap_or_default()
        } else if kind == EvtVarTypeAnsiString.0 {
            value.Anonymous.AnsiStringVal.to_string().unwrap_or_default()
        } else if kind == EvtVarTypeGuid.0 && !value.Anonymous.GuidVal.is_null() {
            format!("{{{:?}}}", *value.Anonymous.GuidVal)
        } else if kind == EvtVarTypeBinary.0 && !value.Anonymous.BinaryVal.is_null() {
            let bytes =
                std::slice::from_raw_parts(value.Anonymous.BinaryVal, value.Count as usize);
            from_binary(bytes)
        } else if kind == EvtVarTypeHexInt32.0 || kind == EvtVarTypeHexInt64.0 {
            format!("{:#x}", to_number(value).unwrap_or_default())
        } else {
            to_number(value).map(|number| number.to_string()).unwrap_or_default()
        }
    }
}

fn from_binary(bytes: &[u8]) -> String {
    let letters: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|letter| *letter != 0)
        .collect();
    String::from_utf16(&letters).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::from_binary;

    #[test]
    fn service_name_is_read_from_binary() {
        let raw: Vec<u8> = "Spooler\0"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(from_binary(&raw), "Spooler");
    }

    #[test]
    fn invalid_binary_becomes_empty_text() {
        assert_eq!(from_binary(&[0x00, 0xd8, 0x41, 0x00]), "");
        assert_eq!(from_binary(&[]), "");
    }
}

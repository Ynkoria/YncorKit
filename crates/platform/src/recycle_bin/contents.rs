use std::fs;
use std::path::{Path, PathBuf};
use windows::Win32::Storage::FileSystem::GetLogicalDrives;

const HEADER_LENGTH: usize = 24;
const PATH_LENGTH_SIZE: usize = 4;
const VERSION_WITH_LENGTH: u64 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BinItem {
    pub path: PathBuf,
    pub size: u64,
}

pub fn contents() -> Vec<BinItem> {
    let drives = unsafe { GetLogicalDrives() };
    (b'A'..=b'Z')
        .enumerate()
        .filter(|(index, _)| drives & (1 << index) != 0)
        .flat_map(|(_, letter)| folder_items(&PathBuf::from(format!(
            "{}:\\$Recycle.Bin",
            char::from(letter)
        ))))
        .collect()
}

fn folder_items(bin: &Path) -> Vec<BinItem> {
    let accounts = fs::read_dir(bin).into_iter().flatten().flatten();
    accounts
        .flat_map(|account| fs::read_dir(account.path()).into_iter().flatten().flatten())
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("$I"))
        .filter_map(|entry| parse(&fs::read(entry.path()).ok()?))
        .collect()
}

fn parse(data: &[u8]) -> Option<BinItem> {
    let number = |start: usize| {
        let bytes = data.get(start..start + 8)?;
        Some(u64::from_le_bytes(bytes.try_into().ok()?))
    };
    let text_start = if number(0)? == VERSION_WITH_LENGTH {
        HEADER_LENGTH + PATH_LENGTH_SIZE
    } else {
        HEADER_LENGTH
    };
    let text: Vec<u16> = data
        .get(text_start..)?
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|letter| *letter != 0)
        .collect();
    Some(BinItem {
        path: String::from_utf16_lossy(&text).into(),
        size: number(8)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_record_versions_are_read() {
        let path: Vec<u8> = "C:\\a.txt\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
        let header = |version: u64| {
            [version, 42, 7].into_iter().flat_map(u64::to_le_bytes).collect::<Vec<u8>>()
        };
        let old = [header(1), path.clone()].concat();
        let new = [header(2), 9_u32.to_le_bytes().to_vec(), path].concat();
        for data in [old, new] {
            let item = parse(&data);
            let expected = BinItem {
                path: "C:\\a.txt".into(),
                size: 42,
            };
            assert_eq!(item, Some(expected));
        }
        assert_eq!(parse(&[1, 2, 3]), None);
    }
}

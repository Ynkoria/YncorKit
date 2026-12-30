use crate::drive::Drive;
use std::ffi::c_void;
use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_ADAPTER_PERFDATA, D3DKMT_ADAPTERINFO, D3DKMT_ADAPTERREGISTRYINFO, D3DKMT_CLOSEADAPTER,
    D3DKMT_ENUMADAPTERS2, D3DKMT_QUERYADAPTERINFO, D3DKMTCloseAdapter, D3DKMTEnumAdapters2,
    D3DKMTQueryAdapterInfo, KMTQAITYPE_ADAPTERPERFDATA, KMTQAITYPE_ADAPTERREGISTRYINFO,
    KMTQAITYPE_ADAPTERTYPE, KMTQUERYADAPTERINFOTYPE,
};
use windows::Win32::Storage::FileSystem::{
    BusTypeAta, BusTypeNvme, BusTypeRAID, BusTypeSata, STORAGE_BUS_TYPE,
};
use windows::Win32::System::Ioctl::{
    IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_PROPERTY_ID,
    STORAGE_PROPERTY_QUERY, STORAGE_TEMPERATURE_INFO, StorageAdapterTemperatureProperty,
    StorageDeviceProperty, StorageDeviceTemperatureProperty,
};

const MOST_CARDS: usize = 16;
const MOST_DISKS: usize = 16;
const NOT_REAL: u32 = 1 << 2 | 1 << 6;
const LIKELY: std::ops::RangeInclusive<i32> = 1..=130;
const BUSES: [STORAGE_BUS_TYPE; 4] = [BusTypeAta, BusTypeNvme, BusTypeRAID, BusTypeSata];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Processor,
    Graphics,
    Disk,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Heat {
    pub part: Part,
    pub name: String,
    pub degrees: Option<f32>,
}

pub fn read_heat() -> Vec<Heat> {
    let processor = Heat { part: Part::Processor, name: String::new(), degrees: None };
    std::iter::once(processor).chain(graphics()).chain(disks()).collect()
}

fn graphics() -> Vec<Heat> {
    let mut cards = [D3DKMT_ADAPTERINFO::default(); MOST_CARDS];
    let mut list =
        D3DKMT_ENUMADAPTERS2 { NumAdapters: MOST_CARDS as u32, pAdapters: cards.as_mut_ptr() };
    if unsafe { D3DKMTEnumAdapters2(&mut list) }.is_err() {
        return Vec::new();
    }
    let mut found: Vec<Heat> = Vec::new();
    for card in cards.iter().take(list.NumAdapters as usize) {
        let heat = read_card(card.hAdapter);
        let _ = unsafe { D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: card.hAdapter }) };
        if let Some(heat) = heat.filter(|heat| found.iter().all(|known| known.name != heat.name)) {
            found.push(heat);
        }
    }
    found
}

fn read_card(card: u32) -> Option<Heat> {
    let kind: u32 = query(card, KMTQAITYPE_ADAPTERTYPE)?;
    if kind & NOT_REAL != 0 {
        return None;
    }
    let details: D3DKMT_ADAPTERREGISTRYINFO = query(card, KMTQAITYPE_ADAPTERREGISTRYINFO)?;
    let name = details.AdapterString;
    let length = name.iter().position(|letter| *letter == 0).unwrap_or(name.len());
    let state: Option<D3DKMT_ADAPTER_PERFDATA> = query(card, KMTQAITYPE_ADAPTERPERFDATA);
    Some(Heat {
        part: Part::Graphics,
        name: String::from_utf16_lossy(&name[..length]),
        degrees: state.and_then(|state| likely(state.Temperature as f32 / 10.)),
    })
}

fn query<T: Default>(card: u32, kind: KMTQUERYADAPTERINFOTYPE) -> Option<T> {
    let mut answer = T::default();
    let mut question = D3DKMT_QUERYADAPTERINFO {
        hAdapter: card,
        Type: kind,
        pPrivateDriverData: (&raw mut answer).cast::<c_void>(),
        PrivateDriverDataSize: size_of::<T>() as u32,
    };
    unsafe { D3DKMTQueryAdapterInfo(&mut question) }.is_ok().then_some(answer)
}

fn disks() -> Vec<Heat> {
    let drives = (0..MOST_DISKS).filter_map(|index| Drive::open(&format!("PhysicalDrive{index}")).ok());
    drives.filter_map(|drive| read_disk(&drive)).collect()
}

#[repr(C, align(8))]
struct Details([u8; 1024]);

#[repr(C)]
#[derive(Default)]
struct Temperatures {
    version: u32,
    size: u32,
    limits: [i16; 2],
    count: u16,
    unused: [u16; 5],
    values: [STORAGE_TEMPERATURE_INFO; 8],
}

fn read_disk(drive: &Drive) -> Option<Heat> {
    let mut details = Details([0; 1024]);
    let length = drive.ask(
        IOCTL_STORAGE_QUERY_PROPERTY,
        Some(&property(StorageDeviceProperty)),
        &mut details,
    );
    let (name, bus) = disk_name(details.0.get(..length.ok()?)?)?;
    if !BUSES.contains(&bus) {
        return None;
    }
    let kinds = [StorageDeviceTemperatureProperty, StorageAdapterTemperatureProperty];
    let degrees = kinds.into_iter().find_map(|kind| {
        let mut answer = Temperatures::default();
        drive.ask(IOCTL_STORAGE_QUERY_PROPERTY, Some(&property(kind)), &mut answer).ok()?;
        let values = answer.values.iter().take(usize::from(answer.count));
        values.filter_map(|value| likely(f32::from(value.Temperature))).reduce(f32::max)
    });
    Some(Heat { part: Part::Disk, name, degrees })
}

fn property(kind: STORAGE_PROPERTY_ID) -> STORAGE_PROPERTY_QUERY {
    STORAGE_PROPERTY_QUERY {
        PropertyId: kind,
        QueryType: PropertyStandardQuery,
        ..STORAGE_PROPERTY_QUERY::default()
    }
}

fn disk_name(details: &[u8]) -> Option<(String, STORAGE_BUS_TYPE)> {
    let number = |place: usize| {
        let bytes = details.get(place..place + 4)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?))
    };
    let start = number(16).filter(|start| *start > 0)? as usize;
    let name = details.get(start..)?.split(|byte| *byte == 0).next()?;
    let bus = STORAGE_BUS_TYPE(number(28)? as i32);
    Some((String::from_utf8_lossy(name).trim().to_owned(), bus))
}

fn likely(degrees: f32) -> Option<f32> {
    LIKELY.contains(&(degrees as i32)).then_some(degrees)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impossible_values_are_not_shown() {
        assert_eq!(likely(56.2), Some(56.2));
        assert_eq!([likely(0.), likely(-32768.), likely(400.)], [None; 3]);
    }

    #[test]
    fn the_name_and_the_bus_come_from_the_disk() {
        let mut details = vec![0; 60];
        details[16] = 40;
        details[28] = 17;
        details[40..50].copy_from_slice(b"Sample SSD");
        assert_eq!(disk_name(&details), Some(("Sample SSD".to_owned(), BusTypeNvme)));
        assert_eq!(disk_name(&details[..30]), None);
    }

    #[test]
    fn the_processor_is_never_guessed() {
        let heat = read_heat();
        assert_eq!(heat[0].part, Part::Processor);
        assert_eq!(heat[0].degrees, None);
    }
}

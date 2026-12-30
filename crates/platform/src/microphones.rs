use crate::Result;
use crate::com::ComSession;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoTaskMemFree, STGM_READ,
};
use windows::core::{GUID, PWSTR};

const FULL_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
    pid: 14,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Microphone {
    pub id: String,
    pub name: String,
}

pub fn microphones() -> Result<Vec<Microphone>> {
    let _com = ComSession::open(COINIT_MULTITHREADED);
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let found = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        (0..found.GetCount()?).map(|index| read(&found.Item(index)?)).collect()
    }
}

unsafe fn read(device: &IMMDevice) -> Result<Microphone> {
    unsafe {
        let value = device.OpenPropertyStore(STGM_READ)?.GetValue(&FULL_NAME)?;
        Ok(Microphone { id: text(device.GetId()?), name: text(PropVariantToStringAlloc(&value)?) })
    }
}

unsafe fn text(value: PWSTR) -> String {
    unsafe {
        let text = String::from_utf16_lossy(value.as_wide());
        CoTaskMemFree(Some(value.0.cast()));
        text
    }
}

#[cfg(test)]
mod tests {
    use super::microphones;

    #[test]
    fn every_microphone_has_a_name() {
        for microphone in microphones().unwrap_or_default() {
            assert!(!microphone.id.is_empty() && !microphone.name.is_empty());
        }
    }
}

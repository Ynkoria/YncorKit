use crate::Result;
use std::ffi::c_void;
use std::ptr::null_mut;
use windows::Win32::Foundation::{HANDLE, WIN32_ERROR};
use windows::Win32::NetworkManagement::WiFi::{
    WLAN_API_VERSION_2_0, WLAN_CONNECTION_ATTRIBUTES, WLAN_INTERFACE_INFO,
    WLAN_INTF_OPCODE, WlanCloseHandle,
    WlanEnumInterfaces, WlanFreeMemory, WlanOpenHandle, WlanQueryInterface,
    dot11_phy_type_he, wlan_interface_state_connected, wlan_intf_opcode_channel_number,
    wlan_intf_opcode_current_connection,
};
use windows::core::GUID;

const LAST_SLOW_CHANNEL: u32 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wifi {
    pub signal_percent: u32,
    pub slow_band: bool,
}

struct Client(HANDLE);

impl Client {
    fn open() -> Result<Self> {
        let (mut version, mut handle) = (0, HANDLE::default());
        check(unsafe { WlanOpenHandle(WLAN_API_VERSION_2_0, None, &mut version, &mut handle) })?;
        Ok(Self(handle))
    }

    fn connected_adapter(&self) -> Result<Option<GUID>> {
        let mut list = null_mut();
        check(unsafe { WlanEnumInterfaces(self.0, None, &mut list) })?;
        let adapters = unsafe {
            let first: *const WLAN_INTERFACE_INFO = (&raw const (*list).InterfaceInfo).cast();
            std::slice::from_raw_parts(first, (*list).dwNumberOfItems as usize)
        };
        let connected = adapters
            .iter()
            .find(|adapter| adapter.isState == wlan_interface_state_connected)
            .map(|adapter| adapter.InterfaceGuid);
        unsafe { WlanFreeMemory(list.cast()) };
        Ok(connected)
    }

    fn query<T: Copy>(&self, adapter: &GUID, name: WLAN_INTF_OPCODE) -> Result<T> {
        let mut size = 0;
        let mut data: *mut c_void = null_mut();
        check(unsafe {
            WlanQueryInterface(self.0, adapter, name, None, &mut size, &mut data, None)
        })?;
        let value = unsafe { data.cast::<T>().read_unaligned() };
        unsafe { WlanFreeMemory(data) };
        Ok(value)
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        unsafe { WlanCloseHandle(self.0, None) };
    }
}

pub fn wifi() -> Result<Option<Wifi>> {
    let client = Client::open()?;
    let Some(adapter) = client.connected_adapter()? else {
        return Ok(None);
    };
    let connection: WLAN_CONNECTION_ATTRIBUTES =
        client.query(&adapter, wlan_intf_opcode_current_connection)?;
    let channel: u32 = client.query(&adapter, wlan_intf_opcode_channel_number)?;
    let connection = connection.wlanAssociationAttributes;
    let may_use_6_ghz = connection.dot11PhyType.0 >= dot11_phy_type_he.0;
    Ok(Some(Wifi {
        signal_percent: connection.wlanSignalQuality,
        slow_band: uses_slow_band(channel, may_use_6_ghz),
    }))
}

fn uses_slow_band(channel: u32, may_use_6_ghz: bool) -> bool {
    let shared_with_6_ghz = channel % 4 == 1;
    (1..=LAST_SLOW_CHANNEL).contains(&channel) && !(may_use_6_ghz && shared_with_6_ghz)
}

fn check(code: u32) -> Result<()> {
    WIN32_ERROR(code).ok()
}

#[cfg(test)]
mod tests {
    use super::uses_slow_band;

    #[test]
    fn ambiguous_channels_are_not_reported() {
        assert!(uses_slow_band(6, true));
        assert!(uses_slow_band(1, false));
        assert!(!uses_slow_band(5, true));
        assert!(!uses_slow_band(36, false));
    }
}

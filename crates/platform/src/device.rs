use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_DEVNODE_STATUS_FLAGS, CM_DRP_DEVICEDESC, CM_DRP_FRIENDLYNAME, CM_GETIDLIST_FILTER_PRESENT,
    CM_Get_DevNode_Registry_PropertyW, CM_Get_DevNode_Status, CM_Get_Device_ID_List_SizeW,
    CM_Get_Device_ID_ListW, CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CM_PROB, CR_SUCCESS,
    DN_HAS_PROBLEM,
};
use windows::core::{HSTRING, PCWSTR};

const MAX_NAME: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceProblem {
    pub name: String,
    pub code: u32,
}

pub fn problems() -> Vec<DeviceProblem> {
    device_ids().iter().filter_map(|id| problem(id)).collect()
}

fn device_ids() -> Vec<String> {
    let mut length = 0;
    let filter = CM_GETIDLIST_FILTER_PRESENT;
    if unsafe { CM_Get_Device_ID_List_SizeW(&mut length, PCWSTR::null(), filter) } != CR_SUCCESS {
        return Vec::new();
    }
    let mut list = vec![0_u16; length as usize];
    if unsafe { CM_Get_Device_ID_ListW(PCWSTR::null(), &mut list, filter) } != CR_SUCCESS {
        return Vec::new();
    }
    let ids = list.split(|unit| *unit == 0).filter(|id| !id.is_empty());
    ids.map(String::from_utf16_lossy).collect()
}

fn problem(id: &str) -> Option<DeviceProblem> {
    let mut device = 0;
    let id = HSTRING::from(id);
    if unsafe { CM_Locate_DevNodeW(&mut device, &id, CM_LOCATE_DEVNODE_NORMAL) } != CR_SUCCESS {
        return None;
    }
    let (mut status, mut code) = (CM_DEVNODE_STATUS_FLAGS::default(), CM_PROB::default());
    let result = unsafe { CM_Get_DevNode_Status(&mut status, &mut code, device, 0) };
    if result != CR_SUCCESS || status.0 & DN_HAS_PROBLEM.0 == 0 {
        return None;
    }
    let name = [CM_DRP_FRIENDLYNAME, CM_DRP_DEVICEDESC].into_iter().find_map(|field| text(device, field));
    Some(DeviceProblem { name: name.unwrap_or_else(|| id.to_string()), code: code.0 })
}

fn text(device: u32, field: u32) -> Option<String> {
    let mut buffer = [0_u16; MAX_NAME];
    let mut length = size_of_val(&buffer) as u32;
    let target = Some(buffer.as_mut_ptr().cast());
    let result = unsafe { CM_Get_DevNode_Registry_PropertyW(device, field, None, target, &mut length, 0) };
    let units: Vec<_> = buffer.into_iter().take_while(|unit| *unit != 0).collect();
    (result == CR_SUCCESS && !units.is_empty()).then(|| String::from_utf16_lossy(&units))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices_are_listed_and_problems_are_named() {
        assert!(!device_ids().is_empty());
        assert!(problems().iter().all(|problem| problem.code > 0 && !problem.name.is_empty()));
    }
}

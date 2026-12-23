use crate::Result;
use windows::Win32::System::Services::{
    CloseServiceHandle, OpenSCManagerW, OpenServiceW, QUERY_SERVICE_CONFIGW, QueryServiceConfigW,
    QueryServiceStatus, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_AUTO_START, SERVICE_DISABLED, SERVICE_QUERY_CONFIG,
    SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START_TYPE,
    SERVICE_STATUS,
};
use windows::core::HSTRING;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ServiceStatus {
    pub running: bool,
    pub disabled: bool,
    pub automatic: bool,
}

impl ServiceStatus {
    pub fn can_start(self) -> bool {
        self.automatic && !self.running && !self.disabled
    }

    pub fn is_broken(self) -> bool {
        self.disabled || (self.automatic && !self.running)
    }
}

struct Handle(SC_HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

pub fn status(name: &str) -> Result<ServiceStatus> {
    let manager = Handle(unsafe { OpenSCManagerW(None, None, SC_MANAGER_CONNECT) }?);
    let access = SERVICE_QUERY_CONFIG | SERVICE_QUERY_STATUS;
    let service = Handle(unsafe { OpenServiceW(manager.0, &HSTRING::from(name), access) }?);
    let mut state = SERVICE_STATUS::default();
    unsafe { QueryServiceStatus(service.0, &mut state) }?;
    let start_type = query_start_type(&service)?;
    Ok(ServiceStatus {
        running: state.dwCurrentState == SERVICE_RUNNING,
        disabled: start_type == SERVICE_DISABLED,
        automatic: start_type == SERVICE_AUTO_START,
    })
}

fn query_start_type(service: &Handle) -> Result<SERVICE_START_TYPE> {
    let mut needed = 0;
    let _ = unsafe { QueryServiceConfigW(service.0, None, 0, &mut needed) };
    let mut buffer = vec![0u64; (needed as usize).div_ceil(size_of::<u64>())];
    let config = buffer.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
    unsafe { QueryServiceConfigW(service.0, Some(config), needed, &mut needed) }?;
    Ok(unsafe { (*config).dwStartType })
}

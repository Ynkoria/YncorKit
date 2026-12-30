use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThread, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
    PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
    PROCESS_POWER_THROTTLING_STATE, ProcessPowerThrottling, SetProcessInformation,
    SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};

const LIMITS: u32 = PROCESS_POWER_THROTTLING_EXECUTION_SPEED
    | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION;

pub struct Steady;

impl Steady {
    pub fn start() -> Self {
        hurry();
        control(LIMITS);
        Self
    }
}

impl Drop for Steady {
    fn drop(&mut self) {
        control(0);
    }
}

pub fn hurry() {
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
}

fn control(limits: u32) {
    let state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: limits,
        StateMask: 0,
    };
    let size = size_of_val(&state) as u32;
    let _ = unsafe {
        SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            std::ptr::from_ref(&state).cast(),
            size,
        )
    };
}

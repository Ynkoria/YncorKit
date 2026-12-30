use windows::UI::Notifications::{ToastNotificationManager, ToastNotificationMode};

pub fn is_quiet() -> bool {
    let mode = ToastNotificationManager::GetDefault().and_then(|manager| manager.NotificationMode());
    mode.is_ok_and(|mode| mode != ToastNotificationMode::Unrestricted)
}

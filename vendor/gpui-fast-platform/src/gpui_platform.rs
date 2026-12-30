// Modified by YNCOR for YncorKit.
//! Convenience crate that re-exports GPUI's platform traits and the
//! `current_platform` constructor so consumers don't need `#[cfg]` gating.

pub use gpui::Platform;

use std::rc::Rc;

/// Returns a background executor for the current platform.
pub fn background_executor() -> gpui::BackgroundExecutor {
    current_platform(true)
        .foreground_executor()
        .background_executor()
}

pub fn application() -> gpui::Application {
    gpui::Application::with_platform(current_platform(false))
}

pub fn headless() -> gpui::Application {
    gpui::Application::with_platform(current_platform(true))
}

/// Returns the default [`Platform`] for the current OS.
pub fn current_platform(headless: bool) -> Rc<dyn Platform> {
    cfg_select! {
        target_os = "ios" => gpui_platform_ios::current_platform(headless),
        target_os = "macos" => Rc::new(gpui_platform_macos::MacPlatform::new(headless)),
        target_os = "windows" => Rc::new(
            gpui_platform_windows::WindowsPlatform::new(headless)
                .expect("failed to initialize Windows platform"),
        ),
        all(
            any(target_os = "linux", target_os = "freebsd"),
            not(target_env = "ohos")
        ) => gpui_platform_linux::current_platform(headless),
        target_family = "wasm" => {
            let _ = headless;
            Rc::new(gpui_platform_web::WebPlatform::new_with_backend(
                true,
                gpui_platform_web::WebBackendPreference::Auto,
            ))
        },
    }
}

/// Returns a new instance of the current platform's real text system, built without a
/// [`Platform`].
///
/// Headless platforms may shape no text, and the macOS platform can only be created on the main
/// thread, so tests and benchmarks that exercise text shaping use this instead of
/// `current_platform(true).text_system()`.
#[cfg(feature = "text-system")]
pub fn current_text_system() -> std::sync::Arc<dyn gpui::PlatformTextSystem> {
    cfg_select! {
        target_os = "linux" => {
            std::sync::Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"))
        }
        target_os = "windows" => {
            gpui_platform_windows::text_system().expect("failed to create DirectWriteTextSystem")
        }
        target_os = "macos" => std::sync::Arc::new(gpui_platform_macos::AppleTextSystem::new()),
        _ => current_platform(true).text_system(),
    }
}


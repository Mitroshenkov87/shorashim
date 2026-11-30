//! Shorashim patch: hand the `AndroidApp` from `android_main` to the event
//! loop that [`crate::run`] builds.

use std::sync::OnceLock;

pub use winit::platform::android::activity::AndroidApp;

static APP: OnceLock<AndroidApp> = OnceLock::new();

/// Stores the `AndroidApp`; call it once in `android_main`, before `run`.
pub fn set_app(app: AndroidApp) {
    let _ = APP.set(app);
}

/// The stored `AndroidApp`.
///
/// # Panics
/// When [`set_app`] was not called first.
pub fn app() -> AndroidApp {
    APP.get().expect("iced_winit::android::set_app was not called").clone()
}

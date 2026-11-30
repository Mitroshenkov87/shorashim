//! Shorashim (Шорашим) on Android: the desktop app (`shorashim::gui`) run
//! by iced's own runtime inside a NativeActivity.
//!
//! The course files (`content/`) and the music ship as APK assets. On the
//! first start of each build they are copied to the app's private storage,
//! where the app reads them exactly as on the desktop. A `content/` folder
//! put into the app's external files folder
//! (`Android/data/io.github.mitroshenkov87.shorashim/files/content`)
//! replaces the shipped course files without a new APK.

#[cfg(target_os = "android")]
mod platform;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: iced_winit::android::AndroidApp) {
    platform::main(app);
}

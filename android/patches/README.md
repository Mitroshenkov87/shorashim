# Patched crates for the Android build

`iced_winit/` is iced_winit 0.14.1 from crates.io (MIT, © iced contributors)
with a small patch so iced's own runtime can start on Android:

- `src/android.rs` (new): `set_app` / `app` keep the `AndroidApp` given to
  `android_main`;
- `src/lib.rs`: on Android the winit event loop is built
  `with_android_app(android::app())`;
- `src/conversion.rs`: the desktop-only key helper is not used on Android;
- `Cargo.toml`: winit gets the `android-native-activity` feature on Android.

Only `android/Cargo.toml` uses it (`[patch.crates-io]`); the desktop build
uses the crates.io iced_winit unchanged.

Also in `src/lib.rs`: the window is opened on the first `resumed` (Android
has no native window before it), and on every later `resumed` the surfaces
are made again (the old native window is gone after the app was in the
background).

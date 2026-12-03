# Shorashim for Android

The Android build is the same iced application and the same Rust code as the
desktop app. It is compiled as a native library (a `cdylib`) that runs inside
a NativeActivity: `android/src/lib.rs` hands the activity to iced's runtime
and the desktop GUI starts unchanged.

## Building the test APK

Requirements:

- Android SDK with platform 36 (Android 16) and build-tools 36.1.0
  (`ANDROID_HOME` set),
- Android NDK 29 (`ANDROID_NDK_ROOT` set, e.g.
  `$ANDROID_HOME/ndk/29.0.14206865`),
- a Rust toolchain with the `aarch64-linux-android` target
  (`rustup target add aarch64-linux-android`),
- `cargo-apk` (`cargo install cargo-apk --locked`),
- a debug keystore at `~/.android/debug.keystore` (the standard public
  Android debug key; Android Studio creates it on first run, or `keytool`
  can).

Build:

    tools/make_apk.sh aarch64-linux-android apk-out

The script stages the course files, the music and the 3D models (`models/`, about
100 MB) as APK assets and runs
`cargo apk build`; the finished APK is copied to `apk-out/`. Use
`x86_64-linux-android` instead of the first argument for an emulator.

The app targets Android 16 (API 36) and runs from Android 8.0 (API 26)
upwards, so older phones are not dropped. The result is a test build
signed with the local debug key. It is not a store release and must not
be uploaded to an app store. On pull requests and on `main`, the
`android` CI job builds the same test APK and uploads it as the
`shorashim-android-test-apk` artifact. It is not attached to `v*`
releases.

## Building the official APK

    tools/make_apk.sh --release aarch64-linux-android apk-out

This uses the release profile and signs the APK with the official
release key (apksigner v1, v2 and v3). The file is written as
`apk-out/Shorashim-Android-arm64.apk`. The official keystore and its
passwords live on the build machine, not in this repository. The script
expects:

- `SHORASHIM_RELEASE_KEYSTORE` — path to the keystore,
- `SHORASHIM_RELEASE_STORE_PASS_FILE` — file containing the store password,
- `SHORASHIM_RELEASE_KEY_PASS_FILE` — file containing the key password,
- `SHORASHIM_RELEASE_KEY_ALIAS` — key alias (default: `shorashim`).

`versionName` is the package version in `android/Cargo.toml` (currently
1.1.0). `versionCode` is derived from that version by cargo-apk
(1.1.0 becomes 16843008). On `v*` tags, CI builds this APK and attaches
it to the GitHub release.

A phone that already has a debug-signed test APK cannot update to this
release APK in place: the two are signed with different keys. Uninstall
the test build first, then install the official APK. Installing the
official APK is a sideload (open the file on the phone; the system may
ask you to allow installs from this source). Losing the official
keystore means people who already installed this APK cannot update the
app in place later.

## Files on the device

- Course files: the APK's assets are copied to the app's private storage on
  the first start of each build and are read from there, exactly as the
  desktop app reads its `content/` folder. A `content/` folder placed in
  `Android/data/io.github.mitroshenkov87.shorashim/files/` replaces the
  shipped files without a new APK.
- Progress export and import: the settings screen exports to and imports
  from `Android/data/io.github.mitroshenkov87.shorashim/files/progress`;
  the newest `*.json` in that folder is imported.

## Patched iced_winit

`android/patches/iced_winit` is a small patch of iced_winit 0.14.1 that lets
iced's runtime start on Android; see `android/patches/README.md`. Only the
Android workspace uses it — the desktop build uses iced_winit from crates.io
unchanged.

## Known limits

- The phone layout is new and must be checked on real devices.
- The course content must be checked by a rabbi before use.

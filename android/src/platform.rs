//! Android start-up: logging, files, language, then the iced app.

use std::ffi::CString;
use std::io::Read;
use std::path::{Path, PathBuf};

use iced_winit::android::AndroidApp;

/// Written next to the copied assets: which build copied them.
const STAMP: &str = "assets.stamp";
/// The APK asset that lists every other asset (one relative path per line;
/// `tools/make_apk.sh` writes it, because Android cannot list folders).
const INDEX: &str = "files.txt";

pub fn main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("shorashim"),
    );
    std::panic::set_hook(Box::new(|info| {
        log::error!("panic: {info}");
    }));

    let internal = app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/local/tmp/shorashim"));
    let res = internal.join("res");
    if let Err(e) = unpack_assets(&app, &res) {
        log::error!("assets: {e}");
    }

    // The app's own content/ beside the APK's copy: a folder in external
    // app storage wins, so the course can be replaced without a rebuild.
    let content = app
        .external_data_path()
        .map(|d| d.join("content"))
        .filter(|d| d.join("ru").is_dir() || d.join("en").is_dir())
        .unwrap_or_else(|| res.join("content"));
    log::info!("content: {}", content.display());

    // First launch follows the phone's language, like on the desktop
    // (`i18n::detect_system` reads LANG on Unix).
    let lang = app.config().language().unwrap_or_default();
    let locale = if lang.eq_ignore_ascii_case("ru") {
        "ru_RU.UTF-8"
    } else {
        "en_US.UTF-8"
    };

    // SAFETY: only this thread runs yet, before the iced event loop starts.
    // dirs and the content loader read these variables later on this same
    // start-up path.
    unsafe {
        std::env::set_var("HOME", &internal);
        std::env::set_var("XDG_DATA_HOME", internal.join("data"));
        std::env::set_var("XDG_CONFIG_HOME", internal.join("config"));
        std::env::set_var("XDG_CACHE_HOME", internal.join("cache"));
        std::env::set_var("TMPDIR", internal.join("cache"));
        std::env::set_var("LANG", locale);
        std::env::set_var("SHORASHIM_CONTENT_DIR", &content);
        // Settings → export / import progress use this folder (no file dialog).
        if let Some(ext) = app.external_data_path() {
            std::env::set_var("SHORASHIM_EXPORT_DIR", ext.join("progress"));
        }
    }
    let _ = std::fs::create_dir_all(internal.join("cache"));
    // The music player looks for `music/` in the current folder.
    let _ = std::env::set_current_dir(&res);

    iced_winit::android::set_app(app);
    if let Err(e) = shorashim::gui::run() {
        log::error!("app: {e}");
    }
    // winit allows one event loop per process, and Android keeps the
    // process after the activity closes: end it, so the next start is clean.
    std::process::exit(0);
}

/// Copies the APK assets listed in [`INDEX`] into `dest` once per build.
fn unpack_assets(app: &AndroidApp, dest: &Path) -> std::io::Result<()> {
    let manager = app.asset_manager();
    let read = |name: &str| -> std::io::Result<Vec<u8>> {
        let c = CString::new(name).map_err(std::io::Error::other)?;
        let mut asset = manager
            .open(&c)
            .ok_or_else(|| std::io::Error::other(format!("no asset {name}")))?;
        let mut buf = Vec::new();
        asset.read_to_end(&mut buf)?;
        Ok(buf)
    };
    let index = read(INDEX)?;
    let stamp = dest.join(STAMP);
    if std::fs::read(&stamp).ok().as_deref() == Some(index.as_slice()) {
        return Ok(());
    }
    if dest.exists() {
        std::fs::remove_dir_all(dest)?;
    }
    let text = String::from_utf8_lossy(&index);
    for name in text
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        if name.contains("..") {
            continue;
        }
        let out = dest.join(name);
        if let Some(dir) = out.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&out, read(name)?)?;
    }
    std::fs::write(stamp, &index)?;
    log::info!("assets copied to {}", dest.display());
    Ok(())
}

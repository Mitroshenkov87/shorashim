//! Where the 3D models live at run time.
//!
//! The GLB files are not compiled into the program: the figures alone are
//! over a hundred megabytes. They sit in a `models/` folder next to the
//! executable (portable zip, installer), in `Contents/Resources/models`
//! (macOS), `usr/share/shorashim/models` (AppImage) or `models/` in the
//! working directory (Android unpacks its assets there). During
//! development the files are read from `assets/3d/` and
//! `assets/3d/figures/` and `assets/3d/scenes/` in the crate root.
//!
//! A missing file is not fatal: the model stays a still picture.

use std::path::PathBuf;
use std::sync::OnceLock;

/// Folders that may hold `<key>.glb`, most specific first.
fn candidates() -> Vec<PathBuf> {
    let mut c = Vec::new();
    if let Ok(dir) = std::env::var("SHORASHIM_MODELS")
        && !dir.is_empty()
    {
        c.push(PathBuf::from(dir));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(p) = exe.parent()
    {
        c.push(p.join("models"));
        c.push(p.join("assets").join("models"));
        if let Some(res) = crate::content_store::bundle_resources(p) {
            c.push(res.join("models"));
        }
        if let Some(share) = crate::content_store::share_dir(p) {
            c.push(share.join("models"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        c.push(cwd.join("models"));
        c.push(cwd.join("assets").join("models"));
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("3d");
    c.push(root.join("figures"));
    c.push(root.join("scenes"));
    c.push(root);
    c
}

/// Every folder worth looking in that exists (computed once).
fn dirs() -> &'static [PathBuf] {
    static D: OnceLock<Vec<PathBuf>> = OnceLock::new();
    D.get_or_init(|| candidates().into_iter().filter(|p| p.is_dir()).collect())
}

/// Path of `<key>.glb` in the first folder that has it.
pub fn find(key: &str) -> Option<PathBuf> {
    find_in(dirs(), key)
}

fn find_in(dirs: &[PathBuf], key: &str) -> Option<PathBuf> {
    let name = format!("{key}.glb");
    dirs.iter().map(|d| d.join(&name)).find(|p| p.is_file())
}

/// The bytes of `<key>.glb`, or why they are not there.
pub fn read(key: &str) -> Result<Vec<u8>, String> {
    let path = find(key).ok_or_else(|| format!("{key}.glb not found (folder models/)"))?;
    std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_first_folder_that_has_the_file() {
        let tmp = std::env::temp_dir().join(format!("shorashim-models-{}", std::process::id()));
        let (a, b) = (tmp.join("a"), tmp.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("x.glb"), b"b").unwrap();
        std::fs::write(a.join("y.glb"), b"a").unwrap();
        std::fs::write(b.join("y.glb"), b"b").unwrap();
        let dirs = [a.clone(), b.clone()];
        assert_eq!(find_in(&dirs, "x"), Some(b.join("x.glb")));
        assert_eq!(find_in(&dirs, "y"), Some(a.join("y.glb")));
        assert_eq!(find_in(&dirs, "z"), None);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn the_repository_has_every_model() {
        for m in crate::ui::model3d::Model::all() {
            assert!(find(m.key()).is_some(), "{}", m.key());
        }
        for k in crate::figures::KEYS
            .iter()
            .chain(crate::scenes::KEYS.iter())
        {
            assert!(find(k).is_some(), "{k}");
        }
    }
}

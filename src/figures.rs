//! «Одежда»: figures of Jews in the dress of different ages and
//! communities, from `content/<lang>/figures.json`. The texts are course
//! content (Russian and English files with the same ids); the 3D models and
//! stills are assets (`models/fig-<id>.glb`, `assets/3d/figures/`).
//!
//! Every caption ends with «Нужно проверить у раввина.» / "Must be checked
//! by a rabbi." (a test keeps it so).

use serde::Deserialize;

macro_rules! figures {
    ($($id:literal),* $(,)?) => {
        /// Figure ids in model order (the numbering of the files in
        /// `assets/3d/figures/`); `Model::Figure` holds an index into this
        /// list. The page order comes from the JSON groups.
        pub const IDS: [&str; [$($id),*].len()] = [$($id),*];
        /// Model keys (`fig-<id>`: the GLB is `<key>.glb`).
        pub const KEYS: [&str; [$($id),*].len()] = [$(concat!("fig-", $id)),*];
        /// Stills (512 px WebP with alpha): placeholder until the GPU has the mesh.
        pub static STILLS: [&[u8]; [$($id),*].len()] = [
            $(include_bytes!(concat!("../assets/3d/figures/fig-", $id, ".webp"))),*
        ];
    };
}

figures!(
    "exodus-man",
    "patriarch",
    "exodus-woman",
    "exodus-child",
    "kohen-gadol",
    "judean-elder",
    "second-temple-man",
    "second-temple-woman",
    "amora-babylonia",
    "sephardi-man",
    "sephardi-woman",
    "ashkenazi-man",
    "mizrahi-man",
    "yemenite-man",
    "yemenite-woman",
    "beta-israel-man",
    "bukharan-man",
    "georgian-woman",
    "mountain-jew-man",
    "bene-israel-man",
    "moroccan-woman",
    "ottoman-man",
    "kaifeng-man",
    "hasidic-man",
    "litvak-scholar",
    "yekke-man",
    "halutza",
    "idf-soldier",
    "modern-orthodox-man",
    "haredi-man",
    "masorti-woman",
    "reform-woman",
    "secular-israeli",
    "cochin-woman",
);

/// The closing line of every caption, per language.
pub const RABBI_NOTE_RU: &str = "Нужно проверить у раввина.";
pub const RABBI_NOTE_EN: &str = "Must be checked by a rabbi.";

/// Index of a figure id in [`IDS`].
pub fn index_of(id: &str) -> Option<usize> {
    IDS.iter().position(|i| *i == id)
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Figure {
    pub id: String,
    pub title: String,
    /// Where and when, one short line.
    pub place: String,
    /// Two or three sentences; ends with the rabbi note.
    pub caption: String,
}

/// An era or a group of communities, in chronological order.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Group {
    pub id: String,
    pub title: String,
    pub lead: String,
    pub figures: Vec<Figure>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Book {
    pub version: u32,
    pub review_status: String,
    /// Short intro under the page title.
    pub intro: String,
    /// The general caveat shown on the page.
    pub note: String,
    pub groups: Vec<Group>,
}

impl Book {
    /// Every figure in page order.
    pub fn all(&self) -> impl Iterator<Item = &Figure> {
        self.groups.iter().flat_map(|g| g.figures.iter())
    }

    pub fn find(&self, id: &str) -> Option<&Figure> {
        self.all().find(|f| f.id == id)
    }

    /// Group a figure belongs to.
    pub fn group_of(&self, id: &str) -> Option<&Group> {
        self.groups
            .iter()
            .find(|g| g.figures.iter().any(|f| f.id == id))
    }

    /// Previous and next figure in page order.
    pub fn neighbours(&self, id: &str) -> (Option<&Figure>, Option<&Figure>) {
        let all: Vec<&Figure> = self.all().collect();
        match all.iter().position(|f| f.id == id) {
            Some(i) => (
                i.checked_sub(1).and_then(|j| all.get(j).copied()),
                all.get(i + 1).copied(),
            ),
            None => (None, None),
        }
    }
}

/// The figures of the active content language.
pub fn book() -> &'static Book {
    &crate::content_store::get().figures
}

/// Problems with a book (empty = fine): every id is a known model, listed
/// once, and every caption closes with the rabbi note.
pub fn check(b: &Book, rabbi_note: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for f in b.all() {
        if index_of(&f.id).is_none() {
            out.push(format!("unknown figure id «{}»", f.id));
        }
        if !seen.insert(f.id.as_str()) {
            out.push(format!("figure «{}» is listed twice", f.id));
        }
        if f.title.trim().is_empty() || f.place.trim().is_empty() {
            out.push(format!("figure «{}» has no title or place", f.id));
        }
        if !f.caption.trim_end().ends_with(rabbi_note) {
            out.push(format!(
                "caption of «{}» must end with «{rabbi_note}»",
                f.id
            ));
        }
    }
    for id in IDS {
        if !seen.contains(id) {
            out.push(format!("figure «{id}» is missing from the groups"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(lang: &str) -> Book {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("content")
            .join(lang)
            .join("figures.json");
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    #[test]
    fn both_languages_list_every_figure_with_the_rabbi_note() {
        for (lang, note) in [("ru", RABBI_NOTE_RU), ("en", RABBI_NOTE_EN)] {
            let b = read(lang);
            assert_eq!(check(&b, note), Vec::<String>::new(), "{lang}");
            assert_eq!(b.all().count(), IDS.len(), "{lang}");
        }
    }

    #[test]
    fn languages_use_the_same_groups_and_order() {
        let (ru, en) = (read("ru"), read("en"));
        let ids = |b: &Book| {
            b.groups
                .iter()
                .map(|g| {
                    (
                        g.id.clone(),
                        g.figures.iter().map(|f| f.id.clone()).collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&ru), ids(&en));
    }

    #[test]
    fn texts_keep_to_the_content_rules() {
        let banned = [
            "библи",
            "ветхий завет",
            "bible",
            "old testament",
            "green line",
        ];
        for lang in ["ru", "en"] {
            let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("content")
                .join(lang)
                .join("figures.json");
            let all = std::fs::read_to_string(p).unwrap().to_lowercase();
            for w in banned {
                assert!(!all.contains(w), "{lang}: «{w}»");
            }
        }
    }

    #[test]
    fn neighbours_follow_page_order() {
        let b = read("ru");
        let first = b.all().next().unwrap().id.clone();
        assert_eq!(b.neighbours(&first).0, None);
        assert!(b.neighbours(&first).1.is_some());
        assert_eq!(b.group_of(&first).map(|g| g.id.as_str()), Some("torah-era"));
    }
}

//! «Чтение и Иудаизм на каждый день» (Reading & Everyday Judaism):
//!
//! 1. Daily Reading & Weekly Torah Portion (Parashat HaShavua) tied into the
//!    offline Hebrew calendar (`src/calendar/` and `content/{ru,en}/calendar/parashot.json`).
//! 2. Structured offline Everyday Judaism chapters (`content/{ru,en}/reading.json`)
//!    with equal depth for Orthodox, Conservative/Masorti, and Reform streams,
//!    strictly Jewish framing, and explicit «must be checked by a rabbi» notices.
//! 3. Long-form offline reader state (font size, line spacing, reading width,
//!    bookmarks, per-section personal notes, reading progress, and continue-where-you-left-off)
//!    persisted in `storage::State::reading` with `#[serde(default)]`.

use std::collections::{HashMap, HashSet};

use chrono::{Datelike, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

use crate::calendar::parasha::{self, PARASHOT, Reading as ShabbatReading};
use crate::calendar::texts::{ParashaText, Texts};

// ---------------------------------------------------------------------------
// Content model (content/{ru,en}/reading.json)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct HebrewExcerpt {
    pub he: String,
    pub translit: String,
    pub translation: String,
    #[serde(rename = "ref")]
    pub ref_: String,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Section {
    pub id: String,
    pub heading: String,
    pub paragraphs: Vec<String>,
    pub hebrew: Option<HebrewExcerpt>,
    pub reflection: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct StreamViews {
    pub orthodox: String,
    pub conservative: String,
    pub reform: String,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Chapter {
    pub id: String,
    pub category: String,
    pub title: String,
    pub he_title: String,
    pub subtitle: String,
    pub read_minutes: u32,
    pub summary: String,
    pub sections: Vec<Section>,
    pub streams: StreamViews,
    pub sources: Vec<String>,
    pub rabbi_note: String,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub title: String,
    pub hint: String,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Book {
    pub review_status: String,
    pub rabbi_note: String,
    pub categories: Vec<Category>,
    pub chapters: Vec<Chapter>,
}

impl Book {
    pub fn chapter(&self, id: &str) -> Option<&Chapter> {
        self.chapters.iter().find(|c| c.id == id)
    }

    pub fn category(&self, id: &str) -> Option<&Category> {
        self.categories.iter().find(|c| c.id == id)
    }

    pub fn chapters_in<'a>(&'a self, category_id: &str) -> Vec<&'a Chapter> {
        self.chapters
            .iter()
            .filter(|c| c.category == category_id)
            .collect()
    }
}

/// Active reading book for the loaded content language.
pub fn book() -> &'static Book {
    &crate::content_store::get().reading
}

/// Forbidden non-Jewish framing terms (checked case-insensitively).
const FORBIDDEN_TERMS: &[&str] = &[
    "библия",
    "библии",
    "библию",
    "библейск",
    "ветхий завет",
    "ветхого завета",
    "старый завет",
    "old testament",
    "the bible",
    "biblical",
];

/// Validate `reading.json` structure, uniqueness, stream parity, rabbi notices,
/// and strictly Jewish framing. Returns a list of problems (empty = valid).
pub fn check(book: &Book) -> Vec<String> {
    let mut issues = Vec::new();
    if book.review_status.trim().is_empty() {
        issues.push("reviewStatus is empty".into());
    }
    if book.rabbi_note.trim().is_empty() {
        issues.push("rabbiNote is empty".into());
    }
    if book.categories.is_empty() {
        issues.push("categories list is empty".into());
    }
    if book.chapters.is_empty() {
        issues.push("chapters list is empty".into());
    }

    let mut cat_ids = HashSet::new();
    for cat in &book.categories {
        if cat.id.trim().is_empty() {
            issues.push("category has empty id".into());
        } else if !cat_ids.insert(cat.id.as_str()) {
            issues.push(format!("duplicate category id «{}»", cat.id));
        }
    }

    let mut ch_ids = HashSet::new();
    for ch in &book.chapters {
        if ch.id.trim().is_empty() {
            issues.push("chapter has empty id".into());
            continue;
        }
        if !ch_ids.insert(ch.id.as_str()) {
            issues.push(format!("duplicate chapter id «{}»", ch.id));
        }
        if !cat_ids.contains(ch.category.as_str()) {
            issues.push(format!(
                "chapter «{}» references unknown category «{}»",
                ch.id, ch.category
            ));
        }
        if ch.sections.is_empty() {
            issues.push(format!("chapter «{}» has no sections", ch.id));
        }
        if ch.streams.orthodox.trim().is_empty()
            || ch.streams.conservative.trim().is_empty()
            || ch.streams.reform.trim().is_empty()
        {
            issues.push(format!(
                "chapter «{}» must have all three streams (orthodox, conservative, reform)",
                ch.id
            ));
        }
        if ch.rabbi_note.trim().is_empty() {
            issues.push(format!("chapter «{}» is missing rabbiNote", ch.id));
        }

        let mut sec_ids = HashSet::new();
        for s in &ch.sections {
            if s.id.trim().is_empty() {
                issues.push(format!("chapter «{}» has a section with empty id", ch.id));
            } else if !sec_ids.insert(s.id.as_str()) {
                issues.push(format!(
                    "chapter «{}» has duplicate section id «{}»",
                    ch.id, s.id
                ));
            }
            if s.paragraphs.is_empty() {
                issues.push(format!(
                    "chapter «{}» section «{}» has no paragraphs",
                    ch.id, s.id
                ));
            }
            for p in &s.paragraphs {
                check_framing(&format!("{}/{}", ch.id, s.id), p, &mut issues);
            }
            if let Some(ref r) = s.reflection {
                check_framing(&format!("{}/{}/reflection", ch.id, s.id), r, &mut issues);
            }
        }
        check_framing(&format!("{}/summary", ch.id), &ch.summary, &mut issues);
        check_framing(
            &format!("{}/orthodox", ch.id),
            &ch.streams.orthodox,
            &mut issues,
        );
        check_framing(
            &format!("{}/conservative", ch.id),
            &ch.streams.conservative,
            &mut issues,
        );
        check_framing(
            &format!("{}/reform", ch.id),
            &ch.streams.reform,
            &mut issues,
        );
    }

    issues
}

fn check_framing(where_in: &str, text: &str, issues: &mut Vec<String>) {
    let lower = text.to_lowercase();
    for term in FORBIDDEN_TERMS {
        if lower.contains(term) {
            issues.push(format!(
                "{where_in}: contains forbidden non-Jewish framing term «{term}»"
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// Reader targets (parasha:<id>, everyday:<id>, lesson:<id>)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Target {
    Parasha(String),
    Everyday(String),
    Lesson(String),
}

impl Target {
    pub fn to_id(&self) -> String {
        match self {
            Target::Parasha(id) => format!("parasha:{id}"),
            Target::Everyday(id) => format!("everyday:{id}"),
            Target::Lesson(id) => format!("lesson:{id}"),
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let s = raw.trim();
        if let Some(id) = s.strip_prefix("parasha:")
            && !id.is_empty()
        {
            return Some(Target::Parasha(id.to_string()));
        }
        if let Some(id) = s.strip_prefix("everyday:")
            && !id.is_empty()
        {
            return Some(Target::Everyday(id.to_string()));
        }
        if let Some(id) = s.strip_prefix("lesson:")
            && !id.is_empty()
        {
            return Some(Target::Lesson(id.to_string()));
        }
        None
    }
}

// ---------------------------------------------------------------------------
// Daily reading & weekly Torah portion resolution
// ---------------------------------------------------------------------------

/// Weekday index within the Jewish week: 0 = Sunday (1st aliyah) … 6 = Shabbat (7th aliyah).
pub fn jewish_weekday_index(date: NaiveDate) -> usize {
    match date.weekday() {
        Weekday::Sun => 0,
        Weekday::Mon => 1,
        Weekday::Tue => 2,
        Weekday::Wed => 3,
        Weekday::Thu => 4,
        Weekday::Fri => 5,
        Weekday::Sat => 6,
    }
}

/// Resolved daily reading + weekly Torah portion for a Gregorian date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyReading {
    pub date: NaiveDate,
    pub shabbat: NaiveDate,
    pub diaspora: bool,
    pub is_festival_shabbat: bool,
    /// Primary portion index (0..54) for this week (or next weekly portion if festival Shabbat).
    pub primary_index: Option<u8>,
    /// Secondary portion index if this week is a double portion.
    pub secondary_index: Option<u8>,
    /// 0 = Sunday … 6 = Shabbat (matches the 7 aliyot / 7 daily reflections).
    pub day_index: usize,
    /// Parasha ID suitable for `Target::Parasha(id)`.
    pub primary_id: Option<String>,
}

/// Resolve the weekly Torah portion and today's daily segment index for `date`.
pub fn resolve_daily_parasha(date: NaiveDate, diaspora: bool) -> DailyReading {
    let (sat, reading, next) = parasha::weekly(date, diaspora);
    let is_festival_shabbat = reading == ShabbatReading::Festival;
    let active = if is_festival_shabbat {
        next.map(|(_, r)| r).unwrap_or(ShabbatReading::Festival)
    } else {
        reading
    };
    let (primary_index, secondary_index) = match active {
        ShabbatReading::Parasha(n) => (Some(n), None),
        ShabbatReading::Double(a, b) => (Some(a), Some(b)),
        ShabbatReading::Festival => (None, None),
    };
    let primary_id = primary_index
        .and_then(|n| PARASHOT.get(n as usize))
        .map(|(id, _, _)| (*id).to_string());
    DailyReading {
        date,
        shabbat: sat,
        diaspora,
        is_festival_shabbat,
        primary_index,
        secondary_index,
        day_index: jewish_weekday_index(date),
        primary_id,
    }
}

/// Look up a parasha index (0..54) by its id string.
pub fn parasha_index_by_id(id: &str) -> Option<u8> {
    PARASHOT
        .iter()
        .position(|(pid, _, _)| *pid == id)
        .map(|i| i as u8)
}

/// Extract today's daily reflection text from a `ParashaText` for `day_index` (0..=6).
pub fn daily_segment(pt: &ParashaText, day_index: usize) -> Option<&str> {
    if pt.daily.is_empty() {
        return None;
    }
    let idx = day_index.min(pt.daily.len() - 1);
    pt.daily.get(idx).map(String::as_str)
}

/// Convenience lookup of `ParashaText` by string id from `Texts`.
pub fn parasha_text_by_id<'a>(texts: &'a Texts, id: &str) -> Option<&'a ParashaText> {
    texts.parashot.get(id)
}

// ---------------------------------------------------------------------------
// Persisted Reader State (stored in storage::State::reading with #[serde(default)])
// ---------------------------------------------------------------------------

pub const MIN_FONT_STEP: i8 = -2;
pub const MAX_FONT_STEP: i8 = 4;
pub const DEFAULT_LINE_SPACING: u8 = 1;
pub const DEFAULT_READING_WIDTH: u8 = 1;

fn default_line_spacing() -> u8 {
    DEFAULT_LINE_SPACING
}

fn default_reading_width() -> u8 {
    DEFAULT_READING_WIDTH
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ReadingBookmark {
    pub target_id: String,
    pub section_index: usize,
    pub title: String,
    pub section_title: String,
    pub created_day: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ReadingProgress {
    /// 0..=100
    pub percent: u8,
    pub completed: bool,
    pub last_section: usize,
    pub last_read_day: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ReadingState {
    /// Reader font size step (-2..=4, default 0).
    pub font_step: i8,
    /// Line spacing preset: 0 = compact, 1 = comfortable (default), 2 = airy.
    #[serde(default = "default_line_spacing")]
    pub line_spacing: u8,
    /// Reading width preset: 0 = narrow, 1 = medium (default), 2 = wide.
    #[serde(default = "default_reading_width")]
    pub reading_width: u8,
    /// Saved bookmarks across parashot, everyday chapters, and lessons.
    #[serde(default)]
    pub bookmarks: Vec<ReadingBookmark>,
    /// Personal notes keyed by `"<target_id>#<section_index>"` (or `"<target_id>"`).
    #[serde(default)]
    pub notes: HashMap<String, String>,
    /// Reading progress keyed by `target_id`.
    #[serde(default)]
    pub progress: HashMap<String, ReadingProgress>,
    /// Most recently opened reading target for «Continue reading».
    #[serde(default)]
    pub last_target: Option<String>,
}

impl Default for ReadingState {
    fn default() -> Self {
        Self {
            font_step: 0,
            line_spacing: DEFAULT_LINE_SPACING,
            reading_width: DEFAULT_READING_WIDTH,
            bookmarks: Vec::new(),
            notes: HashMap::new(),
            progress: HashMap::new(),
            last_target: None,
        }
    }
}

impl ReadingState {
    pub fn clamp_font_step(step: i8) -> i8 {
        step.clamp(MIN_FONT_STEP, MAX_FONT_STEP)
    }

    pub fn font_bigger(&mut self) {
        self.font_step = Self::clamp_font_step(self.font_step.saturating_add(1));
    }

    pub fn font_smaller(&mut self) {
        self.font_step = Self::clamp_font_step(self.font_step.saturating_sub(1));
    }

    /// Body font size in pixels for the long-form reader.
    pub fn body_font_size(&self) -> f32 {
        let step = Self::clamp_font_step(self.font_step) as f32;
        (16.0 + step * 2.0).clamp(12.0, 24.0)
    }

    /// Line-height multiplier for the long-form reader.
    pub fn line_height_multiplier(&self) -> f32 {
        match self.line_spacing {
            0 => 1.35,
            2 => 1.75,
            _ => 1.55,
        }
    }

    /// Max reading column width in pixels.
    pub fn max_column_width(&self) -> f32 {
        match self.reading_width {
            0 => 600.0,
            2 => 920.0,
            _ => 760.0,
        }
    }

    pub fn set_line_spacing(&mut self, preset: u8) {
        self.line_spacing = preset.min(2);
    }

    pub fn set_reading_width(&mut self, preset: u8) {
        self.reading_width = preset.min(2);
    }

    pub fn note_key(target_id: &str, section_index: usize) -> String {
        format!("{target_id}#{section_index}")
    }

    pub fn note(&self, target_id: &str, section_index: usize) -> Option<&str> {
        self.notes
            .get(&Self::note_key(target_id, section_index))
            .map(String::as_str)
    }

    /// Save or clear a personal note. Whitespace-only input removes the note.
    pub fn set_note(&mut self, target_id: &str, section_index: usize, text: &str) {
        let key = Self::note_key(target_id, section_index);
        let trimmed = text.trim();
        if trimmed.is_empty() {
            self.notes.remove(&key);
        } else {
            self.notes.insert(key, trimmed.to_string());
        }
    }

    pub fn is_bookmarked(&self, target_id: &str, section_index: usize) -> bool {
        self.bookmarks
            .iter()
            .any(|b| b.target_id == target_id && b.section_index == section_index)
    }

    /// Toggle a bookmark. Returns `true` if added, `false` if removed.
    pub fn toggle_bookmark(
        &mut self,
        target_id: &str,
        section_index: usize,
        title: &str,
        section_title: &str,
        day_key: &str,
    ) -> bool {
        if let Some(pos) = self
            .bookmarks
            .iter()
            .position(|b| b.target_id == target_id && b.section_index == section_index)
        {
            self.bookmarks.remove(pos);
            false
        } else {
            self.bookmarks.push(ReadingBookmark {
                target_id: target_id.to_string(),
                section_index,
                title: title.to_string(),
                section_title: section_title.to_string(),
                created_day: day_key.to_string(),
            });
            true
        }
    }

    pub fn remove_bookmark(&mut self, target_id: &str, section_index: usize) {
        self.bookmarks
            .retain(|b| !(b.target_id == target_id && b.section_index == section_index));
    }

    /// Record that the reader opened or moved to `section_index` of `total_sections`.
    pub fn record_visit(
        &mut self,
        target_id: &str,
        section_index: usize,
        total_sections: usize,
        day_key: &str,
    ) {
        self.last_target = Some(target_id.to_string());
        let entry = self.progress.entry(target_id.to_string()).or_default();
        entry.last_section = section_index;
        entry.last_read_day = day_key.to_string();
        let computed = if total_sections == 0 {
            100
        } else {
            let reached = (section_index + 1).min(total_sections);
            ((reached * 100) / total_sections).min(100) as u8
        };
        if computed > entry.percent {
            entry.percent = computed;
        }
        if entry.percent >= 100 {
            entry.completed = true;
        }
    }

    /// Toggle completed state for a reading target. Returns the new `completed` value.
    pub fn toggle_completed(&mut self, target_id: &str, day_key: &str) -> bool {
        self.last_target = Some(target_id.to_string());
        let entry = self.progress.entry(target_id.to_string()).or_default();
        entry.last_read_day = day_key.to_string();
        entry.completed = !entry.completed;
        if entry.completed {
            entry.percent = 100;
        } else if entry.percent >= 100 {
            entry.percent = 50;
        }
        entry.completed
    }

    pub fn progress_of(&self, target_id: &str) -> Option<&ReadingProgress> {
        self.progress.get(target_id)
    }

    pub fn percent_of(&self, target_id: &str) -> u8 {
        self.progress.get(target_id).map(|p| p.percent).unwrap_or(0)
    }

    pub fn is_completed(&self, target_id: &str) -> bool {
        self.progress
            .get(target_id)
            .map(|p| p.completed)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::State;

    #[test]
    fn target_roundtrip() {
        for t in [
            Target::Parasha("bereshit".into()),
            Target::Everyday("morning-awakening".into()),
            Target::Lesson("osnovy-1".into()),
        ] {
            let id = t.to_id();
            assert_eq!(Target::parse(&id), Some(t));
        }
        assert_eq!(Target::parse("unknown:foo"), None);
        assert_eq!(Target::parse("parasha:"), None);
    }

    #[test]
    fn font_step_clamping_and_presets() {
        let mut s = ReadingState::default();
        assert_eq!(s.font_step, 0);
        assert_eq!(s.body_font_size(), 16.0);
        assert_eq!(s.line_height_multiplier(), 1.55);
        assert_eq!(s.max_column_width(), 760.0);

        for _ in 0..10 {
            s.font_bigger();
        }
        assert_eq!(s.font_step, MAX_FONT_STEP);
        assert_eq!(s.body_font_size(), 24.0);

        for _ in 0..20 {
            s.font_smaller();
        }
        assert_eq!(s.font_step, MIN_FONT_STEP);
        assert_eq!(s.body_font_size(), 12.0);

        s.set_line_spacing(99);
        assert_eq!(s.line_spacing, 2);
        assert_eq!(s.line_height_multiplier(), 1.75);

        s.set_reading_width(0);
        assert_eq!(s.max_column_width(), 600.0);
    }

    #[test]
    fn bookmarks_notes_and_progress() {
        let mut s = ReadingState::default();
        let target = "everyday:morning-awakening";

        assert!(!s.is_bookmarked(target, 0));
        assert!(s.toggle_bookmark(target, 0, "Morning", "Modeh Ani", "2026-12-26"));
        assert!(s.is_bookmarked(target, 0));
        assert_eq!(s.bookmarks.len(), 1);
        assert!(!s.toggle_bookmark(target, 0, "Morning", "Modeh Ani", "2026-12-26"));
        assert!(!s.is_bookmarked(target, 0));

        s.set_note(target, 0, "  Ask rabbi about timing  ");
        assert_eq!(s.note(target, 0), Some("Ask rabbi about timing"));
        s.set_note(target, 0, "   ");
        assert_eq!(s.note(target, 0), None);

        s.record_visit(target, 0, 2, "2026-12-26");
        assert_eq!(s.percent_of(target), 50);
        assert!(!s.is_completed(target));
        assert_eq!(s.last_target.as_deref(), Some(target));

        s.record_visit(target, 1, 2, "2026-12-26");
        assert_eq!(s.percent_of(target), 100);
        assert!(s.is_completed(target));

        assert!(!s.toggle_completed(target, "2026-12-26"));
        assert!(!s.is_completed(target));
        assert!(s.toggle_completed(target, "2026-12-26"));
        assert!(s.is_completed(target));
    }

    #[test]
    fn old_state_json_without_reading_deserializes_cleanly() {
        let legacy_json = r#"{
            "app": "giyur-study",
            "schema": 1,
            "onboarded": true,
            "settings": { "theme": "dark" },
            "xpTotal": 42
        }"#;
        let state: State = serde_json::from_str(legacy_json).expect("legacy state loads");
        assert_eq!(state.app, "giyur-study");
        assert_eq!(state.xp_total, 42);
        assert_eq!(state.reading, ReadingState::default());
        assert_eq!(state.reading.line_spacing, DEFAULT_LINE_SPACING);
        assert_eq!(state.reading.reading_width, DEFAULT_READING_WIDTH);
    }

    #[test]
    fn resolve_daily_parasha_respects_weekday_and_diaspora() {
        // Saturday, Dec 26, 2026 -> 16 Tevet 5787 (Vayechi)
        let sat = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        let d = resolve_daily_parasha(sat, true);
        assert_eq!(d.day_index, 6);
        assert_eq!(d.shabbat, sat);
        assert!(d.primary_index.is_some());
        assert!(d.primary_id.is_some());

        // Sunday, Dec 27, 2026 -> day_index 0 (first aliyah of next week's portion)
        let sun = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        let d_sun = resolve_daily_parasha(sun, false);
        assert_eq!(d_sun.day_index, 0);
        assert!(d_sun.primary_index.is_some());
        assert!(!d_sun.diaspora);
    }

    #[test]
    fn content_reading_json_ru_and_en_valid() {
        for lang in ["ru", "en"] {
            let path = format!("{}/content/{lang}/reading.json", env!("CARGO_MANIFEST_DIR"));
            let raw = std::fs::read_to_string(&path).expect("reading.json exists");
            let book: Book = serde_json::from_str(&raw).expect("valid reading.json");
            let issues = check(&book);
            assert!(issues.is_empty(), "{lang}/reading.json issues: {issues:?}");
            assert!(book.chapters.len() >= 10);
        }
    }
}

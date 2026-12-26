//! The path of growing literacy in Judaism: one overall scale with named
//! stages. It is *derived* from what the user already has (lessons read,
//! section tests, the «Маалот» ladder, the beit din trainer, exams), so
//! saved progress carries over with no migration and nothing new is stored.
//!
//! «Готов к гиюру» is the high basic stage: enough Judaism learned to
//! stand calmly before a beit din. The path goes on beyond it.

use chrono::NaiveDate;

use crate::content::Library;
use crate::i18n::tr_or;
use crate::ladder;
use crate::storage::State;

/// Weights (sum 100): course sections, the ladder quiz, the beit din
/// trainer, taken exams.
const W_SECTIONS: f64 = 78.0;
const W_LADDER: f64 = 8.0;
const W_INTERVIEW: f64 = 8.0;
const W_EXAMS: f64 = 6.0;
/// Exams taken that give the full exam weight.
const EXAMS_FULL: f64 = 5.0;
/// XP total for the last stage.
pub const TALMID_XP: i64 = 3000;
/// The section id of the beit din course section.
pub const BEIT_DIN: &str = "beit-din";

/// A named stage of the path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage {
    pub key: &'static str,
    pub ru: &'static str,
    pub en: &'static str,
    /// Score (0–100) that opens the stage.
    pub from: i64,
    pub ru_hint: &'static str,
    pub en_hint: &'static str,
}

impl Stage {
    pub fn title(&self) -> &'static str {
        tr_or(self.ru, self.en)
    }
    pub fn hint(&self) -> &'static str {
        tr_or(self.ru_hint, self.en_hint)
    }
}

/// All stages, first to last.
pub const STAGES: [Stage; 7] = [
    Stage {
        key: "start",
        ru: "Начало",
        en: "Beginning",
        from: 0,
        ru_hint: "Первые уроки: что такое Тора, Шаббат и еврейский год.",
        en_hint: "The first lessons: what the Torah is, Shabbat, and the Jewish year.",
    },
    Stage {
        key: "basics",
        ru: "Основы",
        en: "Foundations",
        from: 15,
        ru_hint: "Вы знаете главные понятия и можете следовать за рассказом о празднике.",
        en_hint: "You know the main ideas and can follow an account of a holiday.",
    },
    Stage {
        key: "practice",
        ru: "Практика",
        en: "Practice",
        from: 35,
        ru_hint: "Знания входят в жизнь: Шаббат, кашрут, молитвы, календарь.",
        en_hint: "Knowledge enters daily life: Shabbat, kashrut, prayers, the calendar.",
    },
    Stage {
        key: "depth",
        ru: "Глубина",
        en: "Depth",
        from: 60,
        ru_hint: "Вы понимаете, почему и откуда: источники, история, этика.",
        en_hint: "You understand the why and the sources: history, ethics, text.",
    },
    Stage {
        key: "giyur",
        ru: "Готов к гиюру",
        en: "Ready for giyur",
        from: 80,
        ru_hint: "Вы знаете достаточно, чтобы спокойно стоять перед бейт-дином. Решение всегда за бейт-дином.",
        en_hint: "You know enough to stand calmly before a beit din. The decision always rests with the beit din.",
    },
    Stage {
        key: "beyond",
        ru: "Дальше",
        en: "Going further",
        from: 92,
        ru_hint: "Весь курс позади, учёба продолжается: повторение, источники, календарь.",
        en_hint: "The whole course is behind you and study goes on: review, sources, the calendar.",
    },
    Stage {
        key: "talmid",
        ru: "Талмид",
        en: "Talmid",
        from: 100,
        ru_hint: "Постоянная учёба: вы возвращаетесь к текстам и делитесь знанием.",
        en_hint: "Lifelong study: you return to the texts and share what you know.",
    },
];

/// Where the user stands on the path.
#[derive(Debug, Clone, PartialEq)]
pub struct Literacy {
    /// 0.0–100.0.
    pub score: f64,
    /// Index into [`STAGES`].
    pub stage: usize,
    /// Fraction 0–1 of the way from this stage to the next (1 at the top).
    pub to_next: f64,
    /// Score is high enough for «Готов к гиюру», but the beit din section
    /// is not read yet.
    pub needs_beit_din: bool,
}

impl Literacy {
    pub fn current(&self) -> &'static Stage {
        &STAGES[self.stage]
    }
    pub fn next(&self) -> Option<&'static Stage> {
        STAGES.get(self.stage + 1)
    }
    pub fn pct(&self) -> i64 {
        self.score.floor() as i64
    }
    /// «Готов к гиюру» or later.
    pub fn giyur_ready(&self) -> bool {
        STAGES[self.stage].from >= STAGES[4].from
    }
}

/// The user's place on the path.
pub fn compute(lib: &Library, state: &State, today: NaiveDate) -> Literacy {
    let user = Library::user_level(state);
    let mut sum = 0.0;
    let mut n = 0.0;
    let mut beit_din_read = true;
    for sec in lib.sections.iter().filter(|s| s.available) {
        let st = lib.section_stats(sec, user, state);
        sum += st.pct as f64 / 100.0;
        n += 1.0;
        if sec.id == BEIT_DIN {
            beit_din_read = st.all_read;
        }
    }
    let sections = if n > 0.0 { sum / n } else { 0.0 };
    let best = state.counters.get(ladder::BEST_KEY).copied().unwrap_or(0) as f64;
    let ladder_f = (best / ladder::STEPS as f64).clamp(0.0, 1.0);
    let ist = crate::interview::stats(state, today);
    let interview_f = if ist.total > 0 {
        (ist.practiced as f64 / ist.total as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // Self-checks and section rehearsals are practice, not exams
    // (same rule as the exam count on the Progress screen).
    let exams_taken = state
        .exams
        .iter()
        .filter(|e| !matches!(e["mode"].as_str(), Some("selfcheck" | "rehearsal")))
        .count();
    let exams_f = (exams_taken as f64 / EXAMS_FULL).clamp(0.0, 1.0);
    let score = (W_SECTIONS * sections
        + W_LADDER * ladder_f
        + W_INTERVIEW * interview_f
        + W_EXAMS * exams_f)
        .clamp(0.0, 100.0);
    from_score(score, state.xp_total, beit_din_read)
}

/// The stage for a score. `beit_din_read` gates «Готов к гиюру».
pub fn from_score(score: f64, xp_total: i64, beit_din_read: bool) -> Literacy {
    let mut stage = 0;
    for (i, s) in STAGES.iter().enumerate() {
        if score >= s.from as f64 {
            stage = i;
        }
    }
    // The last stage is earned by steady study, not by the score alone.
    if stage == 6 && xp_total < TALMID_XP {
        stage = 5;
    }
    let mut needs_beit_din = false;
    if stage >= 4 && !beit_din_read {
        stage = 3;
        needs_beit_din = true;
    }
    let to_next = match STAGES.get(stage + 1) {
        None => 1.0,
        Some(next) if next.key == "talmid" => (xp_total as f64 / TALMID_XP as f64).clamp(0.0, 1.0),
        Some(next) => {
            let a = STAGES[stage].from as f64;
            let b = next.from as f64;
            ((score - a) / (b - a)).clamp(0.0, 1.0)
        }
    };
    Literacy {
        score,
        stage,
        to_next,
        needs_beit_din,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_are_ordered() {
        assert_eq!(STAGES[4].key, "giyur");
        assert!(STAGES.windows(2).all(|w| w[0].from < w[1].from));
    }

    #[test]
    fn zero_is_the_beginning() {
        let l = from_score(0.0, 0, false);
        assert_eq!(l.stage, 0);
        assert_eq!(l.to_next, 0.0);
    }

    #[test]
    fn thresholds_open_stages() {
        assert_eq!(from_score(14.9, 0, true).stage, 0);
        assert_eq!(from_score(15.0, 0, true).stage, 1);
        assert_eq!(from_score(60.0, 0, true).stage, 3);
        assert_eq!(from_score(80.0, 0, true).stage, 4);
        assert!(from_score(80.0, 0, true).giyur_ready());
        assert_eq!(from_score(95.0, 0, true).stage, 5);
    }

    #[test]
    fn giyur_needs_the_beit_din_section() {
        let l = from_score(85.0, 0, false);
        assert_eq!(l.stage, 3);
        assert!(l.needs_beit_din);
        assert!(!l.giyur_ready());
    }

    #[test]
    fn talmid_needs_steady_study() {
        assert_eq!(from_score(100.0, 100, true).stage, 5);
        let top = from_score(100.0, TALMID_XP, true);
        assert_eq!(top.stage, 6);
        assert_eq!(top.to_next, 1.0);
    }

    #[test]
    fn practice_runs_do_not_count_as_taken_exams() {
        let lib = Library::current();
        let mut state = State::default();
        for _ in 0..5 {
            state.exams.push(serde_json::json!({"mode": "selfcheck"}));
            state.exams.push(serde_json::json!({"mode": "rehearsal"}));
        }
        let practice_only = compute(
            &lib,
            &state,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 22).unwrap(),
        );
        state.exams.clear();
        let none = compute(
            &lib,
            &state,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 22).unwrap(),
        );
        assert_eq!(practice_only.score, none.score);
        for _ in 0..5 {
            state.exams.push(serde_json::json!({"mode": "section"}));
        }
        let exams = compute(
            &lib,
            &state,
            chrono::NaiveDate::from_ymd_opt(2026, 11, 22).unwrap(),
        );
        assert!(exams.score > none.score);
    }

    #[test]
    fn progress_toward_next_stage() {
        let l = from_score(25.0, 0, true);
        assert_eq!(l.stage, 1);
        assert!((l.to_next - 0.5).abs() < 1e-9);
    }
}

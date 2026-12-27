//! «Чтение и Иудаизм на каждый день» (Reading & Everyday Judaism) screen.
//!
//! Combines:
//! 1. Daily Reading & Weekly Torah Portion (Parashat HaShavua) from the offline Hebrew calendar.
//! 2. Everyday Judaism chapters with equal depth for Orthodox, Conservative/Masorti, and Reform.
//! 3. Full offline long-form reader (font size, line spacing, reading width, bookmarks,
//!    personal notes, and persisted reading progress) for parashot, everyday chapters, and lessons.

use std::collections::HashMap;

use iced::alignment::Horizontal;
use iced::widget::text::{Shaping, Text};
use iced::widget::{Column, Row, button, column, container, row, text, text_input};
use iced::{Alignment, Background, Border, Element, Length, Subscription};

use crate::calendar::hebrew::HebrewDate;
use crate::calendar::parasha::PARASHOT;
use crate::calendar::prefs::CalendarPrefs;
use crate::calendar::texts::Texts;
use crate::content::Block;
use crate::i18n::{self, Lang, tr};
use crate::reading::{self, Chapter, MAX_FONT_STEP, MIN_FONT_STEP, Target};
use crate::storage::Level;
use crate::ui::app::{Action, Ctx, Route};
use crate::ui::fonts::{HEBREW, SANS_BOLD, SERIF_BOLD};
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{self, Btn, BtnSize, Pill};

fn txt<'a>(content: impl iced::widget::text::IntoFragment<'a>) -> Text<'a> {
    text(content).shaping(Shaping::Advanced)
}

fn palette() -> Palette {
    theme::current()
}

/// Top-level hub tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Today,
    Everyday,
    Library,
}

/// Stream filter for Everyday Judaism chapter view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamFilter {
    All,
    Orthodox,
    Conservative,
    Reform,
}

/// Normalized document model rendered by the offline long-form reader.
struct ReaderDoc {
    target_id: String,
    title: String,
    he_title: String,
    subtitle: String,
    sections: Vec<ReaderSection>,
    streams: Option<reading::StreamViews>,
    sources: Vec<String>,
    rabbi_note: Option<String>,
    related_lessons: Vec<String>,
}

struct ReaderSection {
    heading: String,
    paragraphs: Vec<String>,
    hebrew: Option<reading::HebrewExcerpt>,
    reflection: Option<String>,
    is_today_highlight: bool,
}

pub struct Screen {
    /// Currently open reading target (None = hub view).
    open: Option<String>,
    /// Active hub tab.
    tab: Tab,
    /// Category filter on the Everyday Judaism tab (None = All).
    category: Option<String>,
    /// Book filter (0..5) on the Parasha browser (None = all / current only).
    parasha_book: Option<usize>,
    /// Stream display filter inside the reader.
    stream_filter: StreamFilter,
    /// Focused section index inside the reader.
    active_section: usize,
    /// In-progress note drafts keyed by section index.
    note_drafts: HashMap<usize, String>,
    /// Which section's note editor is currently expanded.
    open_note: Option<usize>,
    /// Selected section filter on the Library tab for course lessons.
    library_section: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Msg {
    SelectTab(Tab),
    FilterCategory(Option<String>),
    FilterParashaBook(Option<usize>),
    FilterLibrarySection(Option<String>),
    OpenTarget(String),
    OpenTargetAt(String, usize),
    CloseReader,
    SelectSection(usize),
    PrevSection,
    NextSection,
    FontBigger,
    FontSmaller,
    SetLineSpacing(u8),
    SetReadingWidth(u8),
    SetStreamFilter(StreamFilter),
    ToggleBookmark {
        section_index: usize,
        title: String,
        section_title: String,
    },
    RemoveBookmark {
        target_id: String,
        section_index: usize,
    },
    ToggleNoteEditor(usize),
    EditNote(usize, String),
    SaveNote(usize),
    ClearNote(usize),
    ToggleCompleted,
    GoLesson(String),
    GoCalendar,
}

impl Screen {
    pub fn new(ctx: &mut Ctx, route: &Route) -> Self {
        let open = match route {
            Route::Reading(Some(id)) if Target::parse(id).is_some() => Some(id.clone()),
            _ => None,
        };
        let mut active_section = 0;
        let mut note_drafts = HashMap::new();

        if let Some(ref target_id) = open {
            if let Some(prog) = ctx.state.reading.progress_of(target_id) {
                active_section = prog.last_section;
            }
            let total = section_count(ctx, target_id);
            if total > 0 {
                active_section = active_section.min(total - 1);
            }
            let day = ctx.today_key();
            ctx.state
                .reading
                .record_visit(target_id, active_section, total, &day);
            ctx.save();
            for i in 0..total {
                if let Some(n) = ctx.state.reading.note(target_id, i) {
                    note_drafts.insert(i, n.to_string());
                }
            }
        }

        Screen {
            open,
            tab: Tab::Today,
            category: None,
            parasha_book: None,
            stream_filter: StreamFilter::All,
            active_section,
            note_drafts,
            open_note: None,
            library_section: None,
        }
    }

    pub fn subscription(&self) -> Subscription<Msg> {
        Subscription::none()
    }

    pub fn update(&mut self, ctx: &mut Ctx, msg: Msg) -> Action {
        match msg {
            Msg::SelectTab(t) => self.tab = t,
            Msg::FilterCategory(c) => self.category = c,
            Msg::FilterParashaBook(b) => self.parasha_book = b,
            Msg::FilterLibrarySection(s) => self.library_section = s,
            Msg::OpenTarget(id) => {
                if Target::parse(&id).is_some() {
                    return Action::Go(Route::Reading(Some(id)));
                }
            }
            Msg::OpenTargetAt(id, sec) => {
                if Target::parse(&id).is_some() {
                    let total = section_count(ctx, &id);
                    let clamped = if total > 0 { sec.min(total - 1) } else { 0 };
                    let day = ctx.today_key();
                    ctx.state.reading.record_visit(&id, clamped, total, &day);
                    ctx.save();
                    return Action::Go(Route::Reading(Some(id)));
                }
            }
            Msg::CloseReader => return Action::Go(Route::Reading(None)),
            Msg::SelectSection(idx) => {
                self.set_section(ctx, idx);
            }
            Msg::PrevSection => {
                if self.active_section > 0 {
                    self.set_section(ctx, self.active_section - 1);
                }
            }
            Msg::NextSection => {
                if let Some(ref id) = self.open {
                    let total = section_count(ctx, id);
                    if self.active_section + 1 < total {
                        self.set_section(ctx, self.active_section + 1);
                    }
                }
            }
            Msg::FontBigger => {
                ctx.state.reading.font_bigger();
                ctx.save();
            }
            Msg::FontSmaller => {
                ctx.state.reading.font_smaller();
                ctx.save();
            }
            Msg::SetLineSpacing(p) => {
                ctx.state.reading.set_line_spacing(p);
                ctx.save();
            }
            Msg::SetReadingWidth(w) => {
                ctx.state.reading.set_reading_width(w);
                ctx.save();
            }
            Msg::SetStreamFilter(sf) => self.stream_filter = sf,
            Msg::ToggleBookmark {
                section_index,
                title,
                section_title,
            } => {
                if let Some(ref target_id) = self.open {
                    let day = ctx.today_key();
                    let added = ctx.state.reading.toggle_bookmark(
                        target_id,
                        section_index,
                        &title,
                        &section_title,
                        &day,
                    );
                    ctx.save();
                    ctx.toast(
                        if added {
                            tr("Закладка сохранена")
                        } else {
                            tr("Закладка удалена")
                        },
                        "",
                        "★",
                    );
                }
            }
            Msg::RemoveBookmark {
                target_id,
                section_index,
            } => {
                ctx.state.reading.remove_bookmark(&target_id, section_index);
                ctx.save();
                ctx.toast(tr("Закладка удалена"), "", "★");
            }
            Msg::ToggleNoteEditor(idx) => {
                if self.open_note == Some(idx) {
                    self.open_note = None;
                } else {
                    if let Some(ref target_id) = self.open
                        && !self.note_drafts.contains_key(&idx)
                    {
                        let existing = ctx
                            .state
                            .reading
                            .note(target_id, idx)
                            .unwrap_or("")
                            .to_string();
                        self.note_drafts.insert(idx, existing);
                    }
                    self.open_note = Some(idx);
                }
            }
            Msg::EditNote(idx, val) => {
                self.note_drafts.insert(idx, val);
            }
            Msg::SaveNote(idx) => {
                if let Some(ref target_id) = self.open {
                    let text = self.note_drafts.get(&idx).cloned().unwrap_or_default();
                    ctx.state.reading.set_note(target_id, idx, &text);
                    ctx.save();
                    ctx.toast(tr("Заметка сохранена"), "", "✎");
                }
            }
            Msg::ClearNote(idx) => {
                if let Some(ref target_id) = self.open {
                    self.note_drafts.insert(idx, String::new());
                    ctx.state.reading.set_note(target_id, idx, "");
                    ctx.save();
                    ctx.toast(tr("Заметка удалена"), "", "✎");
                }
            }
            Msg::ToggleCompleted => {
                if let Some(ref target_id) = self.open {
                    let day = ctx.today_key();
                    let done = ctx.state.reading.toggle_completed(target_id, &day);
                    ctx.save();
                    ctx.toast(
                        if done {
                            tr("Отмечено как прочитанное")
                        } else {
                            tr("Отметка о прочтении снята")
                        },
                        "",
                        "✓",
                    );
                }
            }
            Msg::GoLesson(id) => return Action::Go(Route::Lesson(id)),
            Msg::GoCalendar => return Action::Go(Route::Calendar),
        }
        Action::None
    }

    fn set_section(&mut self, ctx: &mut Ctx, idx: usize) {
        if let Some(ref target_id) = self.open {
            let total = section_count(ctx, target_id);
            let clamped = if total > 0 { idx.min(total - 1) } else { 0 };
            self.active_section = clamped;
            let day = ctx.today_key();
            ctx.state
                .reading
                .record_visit(target_id, clamped, total, &day);
            ctx.save();
        }
    }

    pub fn view<'a>(&'a self, ctx: &'a Ctx) -> Element<'a, Msg> {
        if let Some(ref target_id) = self.open {
            if let Some(doc) = build_doc(ctx, target_id) {
                return self.view_reader(ctx, doc);
            }
            return self.view_not_found();
        }
        self.view_hub(ctx)
    }

    fn view_not_found(&self) -> Element<'_, Msg> {
        let p = palette();
        let mut col = Column::new()
            .spacing(theme::spacing::MD)
            .width(Length::Fill);
        col = col.push(widgets::back_button(tr("К чтению"), Msg::CloseReader));
        col = col.push(widgets::card(
            column![
                widgets::heading(tr("Текст не найден"), 2),
                txt(tr("Выбранный материал не найден в текущей библиотеке."))
                    .size(theme::text::BODY)
                    .color(p.muted),
            ]
            .spacing(theme::spacing::XS),
        ));
        col.into()
    }

    // -----------------------------------------------------------------------
    // Hub view (Today & Parasha | Everyday Judaism | Library & Bookmarks)
    // -----------------------------------------------------------------------

    fn view_hub<'a>(&'a self, ctx: &'a Ctx) -> Element<'a, Msg> {
        let p = palette();
        let book = reading::book();
        let mut page = Column::new()
            .spacing(theme::spacing::MD)
            .width(Length::Fill);

        page = page.push(widgets::heading(tr("Чтение и иудаизм на каждый день"), 1));
        page = page.push(
            txt(tr(
                "Чтение дня и недельная глава Торы по офлайн-календарю, главы о повседневной еврейской жизни в трёх направлениях и удобный ридер с закладками и заметками.",
            ))
            .size(theme::text::BODY)
            .color(p.muted)
            .width(Length::Fill),
        );

        // Rabbi review notice banner
        page = page.push(rabbi_banner(book.rabbi_note.as_str()));

        // Continue where you left off card
        if let Some(ref last_id) = ctx.state.reading.last_target
            && let Some(title) = target_title(ctx, last_id)
        {
            let pct = ctx.state.reading.percent_of(last_id);
            let done = ctx.state.reading.is_completed(last_id);
            let status = if done {
                tr("Прочитано ✓").to_string()
            } else {
                crate::trf!("Прогресс: {pct}%", "Progress: {pct}%")
            };
            page = page.push(widgets::card(
                row![
                    column![
                        widgets::kicker("Продолжить чтение"),
                        txt(title)
                            .size(theme::text::H3)
                            .font(SERIF_BOLD)
                            .color(p.text),
                        txt(status).size(theme::text::SMALL).color(p.muted),
                    ]
                    .spacing(theme::spacing::XXS)
                    .width(Length::Fill),
                    widgets::btn(
                        tr("Продолжить"),
                        Btn::Primary,
                        BtnSize::Md,
                        Some(Msg::OpenTarget(last_id.clone())),
                    ),
                ]
                .spacing(theme::spacing::SM)
                .align_y(Alignment::Center),
            ));
        }

        // Hub tabs
        let tab_idx = match self.tab {
            Tab::Today => Some(0),
            Tab::Everyday => Some(1),
            Tab::Library => Some(2),
        };
        let bm_count = ctx.state.reading.bookmarks.len();
        let lib_label = if bm_count > 0 {
            crate::trf!("Библиотека ({bm_count})", "Library ({bm_count})")
        } else {
            tr("Библиотека и закладки").to_string()
        };
        page = page.push(widgets::segmented(
            vec![
                (
                    tr("Сегодня и глава").to_string(),
                    Msg::SelectTab(Tab::Today),
                ),
                (
                    tr("На каждый день").to_string(),
                    Msg::SelectTab(Tab::Everyday),
                ),
                (lib_label, Msg::SelectTab(Tab::Library)),
            ],
            tab_idx,
        ));

        match self.tab {
            Tab::Today => page = page.push(self.view_today_tab(ctx)),
            Tab::Everyday => page = page.push(self.view_everyday_tab(ctx)),
            Tab::Library => page = page.push(self.view_library_tab(ctx)),
        }

        page.into()
    }

    fn view_today_tab<'a>(&'a self, ctx: &'a Ctx) -> Element<'a, Msg> {
        let p = palette();
        let today = ctx.today();
        let prefs = CalendarPrefs::load(&ctx.state.settings);
        let daily = reading::resolve_daily_parasha(today, prefs.diaspora);
        let texts = Texts::get();
        let hd = HebrewDate::from_gregorian(today);

        let mut col = Column::new()
            .spacing(theme::spacing::MD)
            .width(Length::Fill);

        // Today's Hebrew date & diaspora mode card
        let mode_label = if prefs.diaspora {
            tr("Диаспора")
        } else {
            tr("Израиль")
        };
        let aliyah_num = daily.day_index + 1;
        let date_line = format!(
            "{} · {} · {}",
            today.format("%d.%m.%Y"),
            hd.format_ru(),
            mode_label
        );

        if let Some(p_idx) = daily.primary_index {
            let (pid, p_ru, p_he) = PARASHOT[p_idx as usize];
            let title = if let Some(s_idx) = daily.secondary_index {
                let (_, s_ru, _) = PARASHOT[s_idx as usize];
                format!("{} — {}", tr(p_ru), tr(s_ru))
            } else {
                tr(p_ru).to_string()
            };
            let he_title = if let Some(s_idx) = daily.secondary_index {
                format!("{p_he} — {}", PARASHOT[s_idx as usize].2)
            } else {
                p_he.to_string()
            };

            let target_id = Target::Parasha(pid.to_string()).to_id();
            let pct = ctx.state.reading.percent_of(&target_id);
            let mut card_col = Column::new()
                .spacing(theme::spacing::XS)
                .width(Length::Fill);

            card_col = card_col.push(
                row![
                    widgets::kicker(if daily.is_festival_shabbat {
                        "Праздничный Шаббат · ближайшая глава"
                    } else {
                        "Недельная глава Торы"
                    }),
                    container(txt(date_line).size(theme::text::SMALL).color(p.muted))
                        .align_x(Horizontal::Right)
                        .width(Length::Fill),
                ]
                .align_y(Alignment::Center),
            );

            card_col = card_col.push(
                row![
                    txt(title)
                        .size(theme::text::H2)
                        .font(SERIF_BOLD)
                        .color(p.text)
                        .width(Length::Fill),
                    txt(he_title).size(22.0).font(HEBREW).color(p.hebrew),
                ]
                .spacing(theme::spacing::SM)
                .align_y(Alignment::Center),
            );

            if let Some(pt) = texts.parasha(p_idx) {
                card_col = card_col.push(
                    txt(format!("{} · {}", pt.book, pt.reference))
                        .size(theme::text::SMALL)
                        .color(p.gold2),
                );
                if !pt.theme.is_empty() {
                    card_col = card_col.push(
                        txt(pt.theme.as_str())
                            .size(theme::text::BODY)
                            .font(SANS_BOLD)
                            .color(p.text)
                            .width(Length::Fill),
                    );
                }
                if let Some(seg) = reading::daily_segment(pt, daily.day_index) {
                    let day_label = crate::trf!(
                        "Чтение дня (отрывок {aliyah_num} из 7)",
                        "Today's reading (segment {aliyah_num} of 7)"
                    );
                    card_col = card_col.push(highlight_box(day_label, seg));
                }
                if !pt.summary.is_empty() {
                    card_col = card_col.push(
                        txt(pt.summary.as_str())
                            .size(theme::text::BODY)
                            .line_height(1.55)
                            .color(p.muted)
                            .width(Length::Fill),
                    );
                }
            }

            let mut actions = Row::new()
                .spacing(theme::spacing::XS)
                .align_y(Alignment::Center);
            actions = actions.push(widgets::btn(
                tr("Открыть в ридере"),
                Btn::Primary,
                BtnSize::Md,
                Some(Msg::OpenTarget(target_id.clone())),
            ));
            actions = actions.push(widgets::btn(
                tr("Календарь"),
                Btn::Secondary,
                BtnSize::Md,
                Some(Msg::GoCalendar),
            ));
            if pct > 0 {
                let p_lbl = crate::trf!("Прочитано {pct}%", "Read {pct}%");
                actions = actions.push(widgets::pill(p_lbl, Pill::Chip));
            }
            card_col = card_col.push(actions.wrap().vertical_spacing(8));
            col = col.push(widgets::card(card_col));
        }

        // Browse all 54 Torah portions by book of the Torah (Chumash)
        let books: [(&str, usize, usize); 5] = [
            ("Берешит", 0, 12),
            ("Шмот", 12, 23),
            ("Ваикра", 23, 33),
            ("Бемидбар", 33, 43),
            ("Дварим", 43, 54),
        ];

        let mut browser = Column::new()
            .spacing(theme::spacing::XS)
            .width(Length::Fill);
        browser = browser.push(widgets::heading(tr("Все 54 недельные главы Торы"), 3));
        let mut book_chips = Row::new().spacing(theme::spacing::XS);
        book_chips = book_chips.push(filter_chip(
            tr("Свернуть"),
            self.parasha_book.is_none(),
            Msg::FilterParashaBook(None),
        ));
        for (i, (name, _, _)) in books.iter().enumerate() {
            book_chips = book_chips.push(filter_chip(
                tr(name),
                self.parasha_book == Some(i),
                Msg::FilterParashaBook(Some(i)),
            ));
        }
        browser = browser.push(book_chips.wrap().vertical_spacing(6));

        if let Some(bi) = self.parasha_book
            && let Some((_, start, end)) = books.get(bi)
        {
            let mut list = Column::new()
                .spacing(theme::spacing::XS)
                .width(Length::Fill);
            for (idx, (pid, p_ru, p_he)) in PARASHOT[*start..*end].iter().enumerate() {
                let abs_idx = *start + idx;
                let tid = Target::Parasha((*pid).to_string()).to_id();
                let done = ctx.state.reading.is_completed(&tid);
                let ref_text = texts
                    .parasha(abs_idx as u8)
                    .map(|pt| pt.reference.as_str())
                    .unwrap_or("");
                let row_btn = button(
                    row![
                        column![
                            txt(tr(p_ru))
                                .size(theme::text::BODY)
                                .font(SANS_BOLD)
                                .color(p.text),
                            txt(ref_text).size(theme::text::SMALL).color(p.muted),
                        ]
                        .spacing(theme::spacing::XXS)
                        .width(Length::Fill),
                        if done {
                            widgets::pill(tr("Прочитано"), Pill::Tint(p.ok))
                        } else {
                            txt(*p_he).size(18.0).font(HEBREW).color(p.hebrew).into()
                        },
                    ]
                    .spacing(theme::spacing::XS)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding([theme::spacing::XS, theme::spacing::XS])
                .style(move |_, s| theme::button_ghost(&theme::current(), s))
                .on_press(Msg::OpenTarget(tid));
                list = list.push(row_btn);
            }
            browser = browser.push(list);
        } else {
            browser = browser.push(
                txt(tr(
                    "Выберите книгу Торы выше, чтобы открыть любую из 54 глав в полном ридере.",
                ))
                .size(theme::text::SMALL)
                .color(p.muted),
            );
        }
        col = col.push(widgets::card(browser));

        col.into()
    }

    fn view_everyday_tab<'a>(&'a self, ctx: &'a Ctx) -> Element<'a, Msg> {
        let p = palette();
        let book = reading::book();
        let mut col = Column::new()
            .spacing(theme::spacing::MD)
            .width(Length::Fill);

        // Category chips
        let mut chips = Row::new().spacing(theme::spacing::XS);
        chips = chips.push(filter_chip(
            tr("Все"),
            self.category.is_none(),
            Msg::FilterCategory(None),
        ));
        for cat in &book.categories {
            let active = self.category.as_deref() == Some(cat.id.as_str());
            chips = chips.push(filter_chip(
                cat.title.as_str(),
                active,
                Msg::FilterCategory(Some(cat.id.clone())),
            ));
        }
        col = col.push(chips.wrap().vertical_spacing(6));

        for cat in &book.categories {
            if let Some(ref only) = self.category
                && only != &cat.id
            {
                continue;
            }
            let chapters = book.chapters_in(&cat.id);
            if chapters.is_empty() {
                continue;
            }
            let mut sec = Column::new()
                .spacing(theme::spacing::XS)
                .width(Length::Fill);
            sec = sec.push(
                txt(cat.title.as_str())
                    .size(theme::text::H3)
                    .font(SERIF_BOLD)
                    .color(p.text),
            );
            sec = sec.push(
                txt(cat.hint.as_str())
                    .size(theme::text::SMALL)
                    .color(p.muted),
            );
            for ch in chapters {
                sec = sec.push(chapter_row(ctx, ch));
            }
            col = col.push(widgets::card(sec));
        }

        col.into()
    }

    fn view_library_tab<'a>(&'a self, ctx: &'a Ctx) -> Element<'a, Msg> {
        let p = palette();
        let mut col = Column::new()
            .spacing(theme::spacing::MD)
            .width(Length::Fill);

        // 1. Saved Bookmarks
        let mut bm_col = Column::new()
            .spacing(theme::spacing::XS)
            .width(Length::Fill);
        bm_col = bm_col.push(widgets::heading(tr("Закладки"), 3));
        if ctx.state.reading.bookmarks.is_empty() {
            bm_col = bm_col.push(
                txt(tr(
                    "Закладок пока нет. Откройте любой текст в ридере и нажмите ☆ у нужного раздела.",
                ))
                .size(theme::text::SMALL)
                .color(p.muted),
            );
        } else {
            for b in &ctx.state.reading.bookmarks {
                let open_btn = button(
                    column![
                        txt(b.title.as_str())
                            .size(theme::text::BODY)
                            .font(SANS_BOLD)
                            .color(p.text),
                        txt(format!("{} · {}", b.section_title, b.created_day))
                            .size(theme::text::SMALL)
                            .color(p.muted),
                    ]
                    .spacing(theme::spacing::XXS)
                    .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding([theme::spacing::XS, theme::spacing::XS])
                .style(move |_, s| theme::button_ghost(&theme::current(), s))
                .on_press(Msg::OpenTargetAt(b.target_id.clone(), b.section_index));

                let del_btn = widgets::btn(
                    "✕",
                    Btn::Ghost,
                    BtnSize::Sm,
                    Some(Msg::RemoveBookmark {
                        target_id: b.target_id.clone(),
                        section_index: b.section_index,
                    }),
                );
                bm_col = bm_col.push(
                    row![open_btn, del_btn]
                        .spacing(theme::spacing::XS)
                        .align_y(Alignment::Center)
                        .width(Length::Fill),
                );
            }
        }
        col = col.push(widgets::card(bm_col));

        // 2. Personal Notes
        let mut notes_col = Column::new()
            .spacing(theme::spacing::XS)
            .width(Length::Fill);
        notes_col = notes_col.push(widgets::heading(tr("Личные заметки"), 3));
        if ctx.state.reading.notes.is_empty() {
            notes_col = notes_col.push(
                txt(tr(
                    "Личных заметок пока нет. Вы можете записать вопрос для раввина или мысль к любому разделу в ридере.",
                ))
                .size(theme::text::SMALL)
                .color(p.muted),
            );
        } else {
            let mut entries: Vec<(&String, &String)> = ctx.state.reading.notes.iter().collect();
            entries.sort_by(|a, b| a.0.cmp(b.0));
            for (key, body) in entries {
                let (tid, sec_idx) = match key.rsplit_once('#') {
                    Some((t, n)) => (t.to_string(), n.parse::<usize>().unwrap_or(0)),
                    None => (key.clone(), 0),
                };
                let title = target_title(ctx, &tid).unwrap_or_else(|| tid.clone());
                let row_btn = button(
                    column![
                        txt(title)
                            .size(theme::text::SMALL)
                            .font(SANS_BOLD)
                            .color(p.gold2),
                        txt(body.as_str()).size(theme::text::BODY).color(p.text),
                    ]
                    .spacing(theme::spacing::XXS)
                    .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding([theme::spacing::XS, theme::spacing::XS])
                .style(move |_, s| theme::button_ghost(&theme::current(), s))
                .on_press(Msg::OpenTargetAt(tid, sec_idx));
                notes_col = notes_col.push(row_btn);
            }
        }
        col = col.push(widgets::card(notes_col));

        // 3. Long-form Course Lessons in Reader (open to browse freely)
        let mut lib_col = Column::new()
            .spacing(theme::spacing::XS)
            .width(Length::Fill);
        lib_col = lib_col.push(widgets::heading(tr("Уроки курса в ридере"), 3));
        lib_col = lib_col.push(
            txt(tr(
                "Откройте любой урок курса в режиме длинного чтения — с настройкой шрифта, ширины, закладками и заметками.",
            ))
            .size(theme::text::SMALL)
            .color(p.muted),
        );

        let mut sec_chips = Row::new().spacing(theme::spacing::XS);
        sec_chips = sec_chips.push(filter_chip(
            tr("Все разделы"),
            self.library_section.is_none(),
            Msg::FilterLibrarySection(None),
        ));
        for s in &ctx.lib.sections {
            let active = self.library_section.as_deref() == Some(s.id.as_str());
            sec_chips = sec_chips.push(filter_chip(
                s.title.as_str(),
                active,
                Msg::FilterLibrarySection(Some(s.id.clone())),
            ));
        }
        lib_col = lib_col.push(sec_chips.wrap().vertical_spacing(6));

        for s in &ctx.lib.sections {
            if let Some(ref only) = self.library_section
                && only != &s.id
            {
                continue;
            }
            lib_col = lib_col.push(
                txt(s.title.as_str())
                    .size(theme::text::BODY)
                    .font(SANS_BOLD)
                    .color(p.gold2),
            );
            let Some(ref data) = s.data else {
                continue;
            };
            for l in &data.lessons {
                let tid = Target::Lesson(l.id.clone()).to_id();
                let pct = ctx.state.reading.percent_of(&tid);
                let done = ctx.state.reading.is_completed(&tid);
                let l_title = l.title.as_deref().unwrap_or(l.id.as_str());
                let l_min = l.minutes.unwrap_or(5);
                let row_btn = button(
                    row![
                        column![
                            txt(l_title).size(theme::text::BODY).color(p.text),
                            txt(crate::trf!("~{} мин", "~{} min", l_min))
                                .size(theme::text::SMALL)
                                .color(p.muted),
                        ]
                        .spacing(theme::spacing::XXS)
                        .width(Length::Fill),
                        if done {
                            widgets::pill(tr("Прочитано"), Pill::Tint(p.ok))
                        } else if pct > 0 {
                            widgets::pill(format!("{pct}%"), Pill::Chip)
                        } else {
                            txt("→").size(theme::text::BODY).color(p.muted).into()
                        },
                    ]
                    .spacing(theme::spacing::XS)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding([theme::spacing::XS, theme::spacing::XS])
                .style(move |_, s| theme::button_ghost(&theme::current(), s))
                .on_press(Msg::OpenTarget(tid));
                lib_col = lib_col.push(row_btn);
            }
        }
        col = col.push(widgets::card(lib_col));

        col.into()
    }

    // -----------------------------------------------------------------------
    // Full Offline Long-Form Reader
    // -----------------------------------------------------------------------

    fn view_reader<'a>(&'a self, ctx: &'a Ctx, doc: ReaderDoc) -> Element<'a, Msg> {
        let p = palette();
        let rs = &ctx.state.reading;
        let body_size = rs.body_font_size();
        let lh = rs.line_height_multiplier();
        let max_w = rs.max_column_width();
        let total = doc.sections.len();
        let pct = rs.percent_of(&doc.target_id);
        let completed = rs.is_completed(&doc.target_id);

        let mut outer = Column::new()
            .spacing(theme::spacing::MD)
            .width(Length::Fill);

        // Top navigation bar
        outer = outer.push(
            row![
                widgets::back_button(tr("К чтению"), Msg::CloseReader),
                container(
                    row![
                        widgets::pill(
                            if completed {
                                tr("Прочитано ✓").to_string()
                            } else {
                                format!("{pct}%")
                            },
                            if completed {
                                Pill::Tint(p.ok)
                            } else {
                                Pill::Chip
                            },
                        ),
                        widgets::btn(
                            if completed {
                                tr("Снять отметку")
                            } else {
                                tr("Отметить прочитанным")
                            },
                            if completed {
                                Btn::Secondary
                            } else {
                                Btn::Primary
                            },
                            BtnSize::Sm,
                            Some(Msg::ToggleCompleted),
                        ),
                    ]
                    .spacing(theme::spacing::XS)
                    .align_y(Alignment::Center),
                )
                .align_x(Horizontal::Right)
                .width(Length::Fill),
            ]
            .spacing(theme::spacing::XS)
            .align_y(Alignment::Center),
        );

        // Reader controls card (Font size, Line spacing, Reading width)
        let controls = self.reader_controls(ctx);
        outer = outer.push(widgets::card(controls));

        // Centered reading column obeying user's chosen max_width
        let mut reader_col = Column::new()
            .spacing(theme::spacing::MD)
            .width(Length::Fill);

        // Document title header
        let mut head = Column::new()
            .spacing(theme::spacing::XS)
            .width(Length::Fill);
        if !doc.he_title.is_empty() {
            head = head.push(
                txt(doc.he_title.clone())
                    .size(22.0)
                    .font(HEBREW)
                    .color(p.hebrew),
            );
        }
        head = head.push(
            txt(doc.title.clone())
                .size(theme::text::H1)
                .font(SERIF_BOLD)
                .color(p.text),
        );
        if !doc.subtitle.is_empty() {
            head = head.push(
                txt(doc.subtitle.clone())
                    .size(theme::text::BODY)
                    .color(p.muted),
            );
        }
        reader_col = reader_col.push(head);

        // Section navigator pills
        if total > 1 {
            let mut nav_row = Row::new().spacing(theme::spacing::XS);
            for (i, sec) in doc.sections.iter().enumerate() {
                let is_cur = i == self.active_section;
                let has_bm = rs.is_bookmarked(&doc.target_id, i);
                let label = if has_bm {
                    format!("★ {}. {}", i + 1, short_label(&sec.heading, 24))
                } else {
                    format!("{}. {}", i + 1, short_label(&sec.heading, 24))
                };
                nav_row = nav_row.push(filter_chip(label, is_cur, Msg::SelectSection(i)));
            }
            reader_col = reader_col.push(nav_row.wrap().vertical_spacing(6));
        }

        // Sections
        for (i, sec) in doc.sections.iter().enumerate() {
            let is_bm = rs.is_bookmarked(&doc.target_id, i);
            let saved_note = rs.note(&doc.target_id, i);
            let note_open = self.open_note == Some(i);
            let draft_val = self
                .note_drafts
                .get(&i)
                .map(String::as_str)
                .or(saved_note)
                .unwrap_or("");

            let mut sec_col = Column::new()
                .spacing(theme::spacing::XS)
                .width(Length::Fill);

            // Section header + Bookmark + Note toggle
            let bm_label = if is_bm {
                tr("★ В закладках")
            } else {
                tr("☆ Закладка")
            };
            let note_label = if saved_note.is_some() {
                tr("✎ Заметка ●")
            } else {
                tr("✎ Заметка")
            };

            let mut header_row = Row::new()
                .spacing(theme::spacing::XS)
                .align_y(Alignment::Center);
            header_row = header_row.push(
                txt(sec.heading.clone())
                    .size((body_size + 4.0).min(26.0))
                    .font(SERIF_BOLD)
                    .color(if sec.is_today_highlight {
                        p.gold2
                    } else {
                        p.text
                    })
                    .width(Length::Fill),
            );
            if sec.is_today_highlight {
                header_row = header_row.push(widgets::pill(tr("Сегодня"), Pill::Chip));
            }
            header_row = header_row.push(widgets::btn(
                bm_label,
                Btn::Ghost,
                BtnSize::Sm,
                Some(Msg::ToggleBookmark {
                    section_index: i,
                    title: doc.title.clone(),
                    section_title: sec.heading.clone(),
                }),
            ));
            header_row = header_row.push(widgets::btn(
                note_label,
                Btn::Ghost,
                BtnSize::Sm,
                Some(Msg::ToggleNoteEditor(i)),
            ));
            sec_col = sec_col.push(header_row);

            // Paragraphs
            for para in &sec.paragraphs {
                sec_col = sec_col.push(
                    txt(para.clone())
                        .size(body_size)
                        .line_height(lh)
                        .color(p.text)
                        .width(Length::Fill),
                );
            }

            // Optional Hebrew excerpt
            if let Some(ref heb) = sec.hebrew {
                sec_col = sec_col.push(hebrew_excerpt_box(heb, body_size, lh));
            }

            // Optional reflection question
            if let Some(ref refl) = sec.reflection {
                sec_col = sec_col.push(highlight_box(
                    tr("Вопрос для размышления").to_string(),
                    refl.clone(),
                ));
            }

            // Personal note display / editor
            if note_open {
                let draft_owned = draft_val.to_string();
                let mut editor = Column::new()
                    .spacing(theme::spacing::XS)
                    .width(Length::Fill);
                editor = editor.push(
                    txt(tr("Личная заметка к разделу"))
                        .size(theme::text::SMALL)
                        .font(SANS_BOLD)
                        .color(p.gold2),
                );
                editor = editor.push(
                    text_input(tr("Запишите мысль или вопрос для раввина…"), &draft_owned)
                        .on_input(move |v| Msg::EditNote(i, v))
                        .padding(theme::spacing::XS)
                        .style(move |_t, s| theme::text_input(&palette(), s)),
                );
                editor = editor.push(
                    row![
                        widgets::btn(
                            tr("Сохранить"),
                            Btn::Primary,
                            BtnSize::Sm,
                            Some(Msg::SaveNote(i)),
                        ),
                        widgets::btn(
                            tr("Очистить"),
                            Btn::Ghost,
                            BtnSize::Sm,
                            Some(Msg::ClearNote(i)),
                        ),
                    ]
                    .spacing(theme::spacing::XS),
                );
                sec_col = sec_col.push(subtle_box(editor));
            } else if let Some(note_text) = saved_note {
                sec_col = sec_col.push(subtle_box(
                    column![
                        txt(tr("Ваша заметка:"))
                            .size(theme::text::SMALL)
                            .font(SANS_BOLD)
                            .color(p.gold2),
                        txt(note_text)
                            .size(theme::text::SMALL + 1.0)
                            .line_height(1.45)
                            .color(p.text),
                    ]
                    .spacing(theme::spacing::XXS),
                ));
            }

            reader_col = reader_col.push(widgets::card(sec_col));
        }

        // Three streams comparison (equal depth & respect) for Everyday Judaism chapters
        if let Some(streams) = doc.streams {
            reader_col = reader_col.push(self.streams_card(ctx, streams, body_size, lh));
        }

        // Related lessons (for Parasha)
        if !doc.related_lessons.is_empty() {
            let mut rel_col = Column::new()
                .spacing(theme::spacing::XS)
                .width(Length::Fill);
            rel_col = rel_col.push(widgets::heading(tr("Связанные уроки курса"), 3));
            let mut rel_row = Row::new().spacing(theme::spacing::XS);
            for lid in &doc.related_lessons {
                if let Some((lesson, _)) = ctx.lib.lesson(lid) {
                    let l_title = lesson.title.as_deref().unwrap_or(lesson.id.as_str());
                    rel_row = rel_row.push(widgets::btn(
                        l_title,
                        Btn::Secondary,
                        BtnSize::Sm,
                        Some(Msg::GoLesson(lid.clone())),
                    ));
                }
            }
            rel_col = rel_col.push(rel_row.wrap().vertical_spacing(6));
            reader_col = reader_col.push(widgets::card(rel_col));
        }

        // Sources
        if !doc.sources.is_empty() {
            let mut src_col = Column::new()
                .spacing(theme::spacing::XS)
                .width(Length::Fill);
            src_col = src_col.push(widgets::kicker("Источники"));
            for s in &doc.sources {
                src_col = src_col.push(
                    txt(format!("• {s}"))
                        .size(theme::text::SMALL + 1.0)
                        .color(p.muted),
                );
            }
            reader_col = reader_col.push(widgets::card(src_col));
        }

        // Explicit rabbi-review notice
        if let Some(note) = doc.rabbi_note {
            reader_col = reader_col.push(rabbi_banner(note));
        }

        // Bottom reader navigation
        let mut foot = Row::new()
            .spacing(theme::spacing::XS)
            .align_y(Alignment::Center);
        if total > 1 {
            foot = foot.push(widgets::btn(
                tr("← Предыдущий раздел"),
                Btn::Secondary,
                BtnSize::Sm,
                (self.active_section > 0).then_some(Msg::PrevSection),
            ));
            foot = foot.push(widgets::btn(
                tr("Следующий раздел →"),
                Btn::Secondary,
                BtnSize::Sm,
                (self.active_section + 1 < total).then_some(Msg::NextSection),
            ));
        }
        foot = foot.push(widgets::btn(
            if completed {
                tr("Прочитано ✓")
            } else {
                tr("Отметить прочитанным")
            },
            Btn::Primary,
            BtnSize::Sm,
            Some(Msg::ToggleCompleted),
        ));
        reader_col = reader_col.push(foot.wrap().vertical_spacing(8));

        outer = outer.push(
            container(container(reader_col).max_width(max_w).width(Length::Fill))
                .width(Length::Fill)
                .align_x(Horizontal::Center),
        );

        outer.into()
    }

    fn reader_controls<'a>(&self, ctx: &'a Ctx) -> Element<'a, Msg> {
        let p = palette();
        let rs = &ctx.state.reading;
        let px = rs.body_font_size().round() as i32;

        let font_row = row![
            txt(tr("Шрифт")).size(theme::text::SMALL).color(p.muted),
            widgets::btn(
                "A−",
                Btn::Secondary,
                BtnSize::Sm,
                (rs.font_step > MIN_FONT_STEP).then_some(Msg::FontSmaller),
            ),
            txt(format!("{px} px"))
                .size(theme::text::SMALL)
                .font(SANS_BOLD)
                .color(p.text),
            widgets::btn(
                "A+",
                Btn::Secondary,
                BtnSize::Sm,
                (rs.font_step < MAX_FONT_STEP).then_some(Msg::FontBigger),
            ),
        ]
        .spacing(theme::spacing::XS)
        .align_y(Alignment::Center);

        let spacing_seg = row![
            txt(tr("Интервал")).size(theme::text::SMALL).color(p.muted),
            widgets::segmented(
                vec![
                    (tr("Плотно").to_string(), Msg::SetLineSpacing(0)),
                    (tr("Удобно").to_string(), Msg::SetLineSpacing(1)),
                    (tr("Свободно").to_string(), Msg::SetLineSpacing(2)),
                ],
                Some(rs.line_spacing.min(2) as usize),
            ),
        ]
        .spacing(theme::spacing::XS)
        .align_y(Alignment::Center);

        let width_seg = row![
            txt(tr("Ширина")).size(theme::text::SMALL).color(p.muted),
            widgets::segmented(
                vec![
                    (tr("Узкая").to_string(), Msg::SetReadingWidth(0)),
                    (tr("Средняя").to_string(), Msg::SetReadingWidth(1)),
                    (tr("Широкая").to_string(), Msg::SetReadingWidth(2)),
                ],
                Some(rs.reading_width.min(2) as usize),
            ),
        ]
        .spacing(theme::spacing::XS)
        .align_y(Alignment::Center);

        row![font_row, spacing_seg, width_seg]
            .spacing(theme::spacing::MD)
            .align_y(Alignment::Center)
            .wrap()
            .vertical_spacing(10)
            .into()
    }

    fn streams_card<'a>(
        &self,
        ctx: &'a Ctx,
        streams: reading::StreamViews,
        body_size: f32,
        lh: f32,
    ) -> Element<'a, Msg> {
        let p = palette();
        let user_level = ctx.state.settings.level;

        let mut col = Column::new()
            .spacing(theme::spacing::XS)
            .width(Length::Fill);
        col = col.push(widgets::heading(tr("Три направления иудаизма"), 3));
        col = col.push(
            txt(tr(
                "Все три течения представлены с равной глубиной и уважением.",
            ))
            .size(theme::text::SMALL)
            .color(p.muted),
        );

        let sel = match self.stream_filter {
            StreamFilter::All => Some(0),
            StreamFilter::Orthodox => Some(1),
            StreamFilter::Conservative => Some(2),
            StreamFilter::Reform => Some(3),
        };
        col = col.push(widgets::segmented(
            vec![
                (
                    tr("Все три").to_string(),
                    Msg::SetStreamFilter(StreamFilter::All),
                ),
                (
                    tr("Ортодоксальный").to_string(),
                    Msg::SetStreamFilter(StreamFilter::Orthodox),
                ),
                (
                    tr("Консервативный").to_string(),
                    Msg::SetStreamFilter(StreamFilter::Conservative),
                ),
                (
                    tr("Реформистский").to_string(),
                    Msg::SetStreamFilter(StreamFilter::Reform),
                ),
            ],
            sel,
        ));

        let items = [
            (
                StreamFilter::Orthodox,
                Level::Orthodox,
                tr("Ортодоксальный иудаизм"),
                streams.orthodox,
            ),
            (
                StreamFilter::Conservative,
                Level::Conservative,
                tr("Консервативный (Масорти) иудаизм"),
                streams.conservative,
            ),
            (
                StreamFilter::Reform,
                Level::Reform,
                tr("Реформистский иудаизм"),
                streams.reform,
            ),
        ];

        for (sf, lvl, heading, text_body) in items {
            if self.stream_filter != StreamFilter::All && self.stream_filter != sf {
                continue;
            }
            let is_mine = user_level == Some(lvl);
            let mut inner = Column::new()
                .spacing(theme::spacing::XXS)
                .width(Length::Fill);
            let mut top = Row::new()
                .spacing(theme::spacing::XS)
                .align_y(Alignment::Center);
            top = top.push(
                txt(heading)
                    .size(theme::text::BODY)
                    .font(SANS_BOLD)
                    .color(if is_mine { p.gold2 } else { p.text }),
            );
            if is_mine {
                top = top.push(widgets::pill(tr("Ваш выбор"), Pill::Chip));
            }
            inner = inner.push(top);
            inner = inner.push(
                txt(text_body)
                    .size((body_size - 0.5).max(13.0))
                    .line_height(lh)
                    .color(p.text)
                    .width(Length::Fill),
            );
            col = col.push(subtle_box(inner));
        }

        widgets::card(col)
    }
}

// ---------------------------------------------------------------------------
// Document construction helpers
// ---------------------------------------------------------------------------

fn section_count(ctx: &Ctx, target_id: &str) -> usize {
    build_doc(ctx, target_id)
        .map(|d| d.sections.len())
        .unwrap_or(0)
}

fn target_title(ctx: &Ctx, target_id: &str) -> Option<String> {
    match Target::parse(target_id)? {
        Target::Parasha(id) => {
            let idx = reading::parasha_index_by_id(&id)?;
            Some(tr(PARASHOT[idx as usize].1).to_string())
        }
        Target::Everyday(id) => reading::book().chapter(&id).map(|c| c.title.clone()),
        Target::Lesson(id) => ctx
            .lib
            .lesson(&id)
            .map(|(l, _)| l.title.clone().unwrap_or_else(|| l.id.clone())),
    }
}

fn build_doc(ctx: &Ctx, target_id: &str) -> Option<ReaderDoc> {
    match Target::parse(target_id)? {
        Target::Parasha(id) => build_parasha_doc(ctx, target_id, &id),
        Target::Everyday(id) => build_everyday_doc(target_id, &id),
        Target::Lesson(id) => build_lesson_doc(ctx, target_id, &id),
    }
}

fn build_parasha_doc(ctx: &Ctx, target_id: &str, id: &str) -> Option<ReaderDoc> {
    let idx = reading::parasha_index_by_id(id)?;
    let (_, ru_name, he_name) = PARASHOT[idx as usize];
    let texts = Texts::get();
    let pt = texts.parasha(idx)?;

    let prefs = CalendarPrefs::load(&ctx.state.settings);
    let daily = reading::resolve_daily_parasha(ctx.today(), prefs.diaspora);
    let is_this_week = daily.primary_index == Some(idx) || daily.secondary_index == Some(idx);

    let mut sections = Vec::new();
    sections.push(ReaderSection {
        heading: tr("Обзор и главная тема").to_string(),
        paragraphs: vec![pt.summary.clone()],
        hebrew: None,
        reflection: if pt.theme.is_empty() {
            None
        } else {
            Some(pt.theme.clone())
        },
        is_today_highlight: false,
    });

    let day_names_ru = [
        "Воскресенье · 1-й отрывок",
        "Понедельник · 2-й отрывок",
        "Вторник · 3-й отрывок",
        "Среда · 4-й отрывок",
        "Четверг · 5-й отрывок",
        "Пятница · 6-й отрывок",
        "Шаббат · 7-й отрывок",
    ];
    let day_names_en = [
        "Sunday · Segment 1",
        "Monday · Segment 2",
        "Tuesday · Segment 3",
        "Wednesday · Segment 4",
        "Thursday · Segment 5",
        "Friday · Segment 6",
        "Shabbat · Segment 7",
    ];
    let names = if i18n::lang() == Lang::En {
        &day_names_en
    } else {
        &day_names_ru
    };

    for (i, seg) in pt.daily.iter().enumerate() {
        let heading = names.get(i).copied().unwrap_or("Отрывок").to_string();
        sections.push(ReaderSection {
            heading,
            paragraphs: vec![seg.clone()],
            hebrew: None,
            reflection: None,
            is_today_highlight: is_this_week && daily.day_index == i,
        });
    }

    Some(ReaderDoc {
        target_id: target_id.to_string(),
        title: tr(ru_name).to_string(),
        he_title: he_name.to_string(),
        subtitle: format!("{} · {}", pt.book, pt.reference),
        sections,
        streams: None,
        sources: vec![format!("{} ({})", pt.book, pt.reference)],
        rabbi_note: Some(
            tr("Учебный обзор недельной главы Торы. Детали традиционного толкования и галахические выводы требуют проверки раввином.")
                .to_string(),
        ),
        related_lessons: pt.lessons.clone(),
    })
}

fn build_everyday_doc(target_id: &str, id: &str) -> Option<ReaderDoc> {
    let ch = reading::book().chapter(id)?;
    let sections = ch
        .sections
        .iter()
        .map(|s| ReaderSection {
            heading: s.heading.clone(),
            paragraphs: s.paragraphs.clone(),
            hebrew: s.hebrew.clone(),
            reflection: s.reflection.clone(),
            is_today_highlight: false,
        })
        .collect();
    Some(ReaderDoc {
        target_id: target_id.to_string(),
        title: ch.title.clone(),
        he_title: ch.he_title.clone(),
        subtitle: ch.subtitle.clone(),
        sections,
        streams: Some(ch.streams.clone()),
        sources: ch.sources.clone(),
        rabbi_note: Some(ch.rabbi_note.clone()),
        related_lessons: Vec::new(),
    })
}

fn build_lesson_doc(ctx: &Ctx, target_id: &str, id: &str) -> Option<ReaderDoc> {
    let (lesson, sec) = ctx.lib.lesson(id)?;
    let title = lesson.title.clone().unwrap_or_else(|| lesson.id.clone());
    let mut sections: Vec<ReaderSection> = Vec::new();
    let mut cur_heading = title.clone();
    let mut cur_paras: Vec<String> = Vec::new();
    let mut cur_heb: Option<reading::HebrewExcerpt> = None;

    let flush = |sections: &mut Vec<ReaderSection>,
                 heading: &mut String,
                 paras: &mut Vec<String>,
                 heb: &mut Option<reading::HebrewExcerpt>| {
        if !paras.is_empty() || heb.is_some() {
            sections.push(ReaderSection {
                heading: heading.clone(),
                paragraphs: std::mem::take(paras),
                hebrew: heb.take(),
                reflection: None,
                is_today_highlight: false,
            });
        }
    };

    for b in &lesson.blocks {
        match b {
            Block::H { text, .. } => {
                flush(
                    &mut sections,
                    &mut cur_heading,
                    &mut cur_paras,
                    &mut cur_heb,
                );
                cur_heading = text.clone();
            }
            Block::P { text, .. } => cur_paras.push(text.clone()),
            Block::List { items, ordered, .. } => {
                for (idx, it) in items.iter().enumerate() {
                    if *ordered {
                        cur_paras.push(format!("{}. {it}", idx + 1));
                    } else {
                        cur_paras.push(format!("• {it}"));
                    }
                }
            }
            Block::Quote { text, ref_, .. } => {
                if let Some(r) = ref_ {
                    cur_paras.push(format!("«{text}» — {r}"));
                } else {
                    cur_paras.push(format!("«{text}»"));
                }
            }
            Block::Note { text, .. } => {
                cur_paras.push(text.clone());
            }
            Block::Hebrew {
                he,
                translit,
                ru,
                ref_,
                ..
            } => {
                if cur_heb.is_some() {
                    flush(
                        &mut sections,
                        &mut cur_heading,
                        &mut cur_paras,
                        &mut cur_heb,
                    );
                }
                cur_heb = Some(reading::HebrewExcerpt {
                    he: he.clone(),
                    translit: translit.clone().unwrap_or_default(),
                    translation: ru.clone().unwrap_or_default(),
                    ref_: ref_.clone().unwrap_or_default(),
                });
            }
            Block::Term { term, he, text, .. } => {
                let mut line = term.clone();
                if let Some(h) = he {
                    line.push_str(&format!(" ({h})"));
                }
                if let Some(t) = text {
                    line.push_str(&format!(" — {t}"));
                }
                cur_paras.push(line);
            }
            Block::Unknown => {}
        }
    }
    flush(
        &mut sections,
        &mut cur_heading,
        &mut cur_paras,
        &mut cur_heb,
    );

    if sections.is_empty() {
        sections.push(ReaderSection {
            heading: title.clone(),
            paragraphs: lesson.key_ideas.clone(),
            hebrew: None,
            reflection: None,
            is_today_highlight: false,
        });
    }

    Some(ReaderDoc {
        target_id: target_id.to_string(),
        title,
        he_title: String::new(),
        subtitle: format!(
            "{} · {}",
            sec.title,
            crate::trf!("~{} мин", "~{} min", lesson.minutes.unwrap_or(5))
        ),
        sections,
        streams: None,
        sources: lesson.citations.clone(),
        rabbi_note: Some(
            tr("Учебный материал курса. Конкретные галахические вопросы требуют проверки раввином.")
                .to_string(),
        ),
        related_lessons: Vec::new(),
    })
}

// ---------------------------------------------------------------------------
// Small UI helper widgets
// ---------------------------------------------------------------------------

fn chapter_row<'a>(ctx: &'a Ctx, ch: &'a Chapter) -> Element<'a, Msg> {
    let p = palette();
    let tid = Target::Everyday(ch.id.clone()).to_id();
    let pct = ctx.state.reading.percent_of(&tid);
    let done = ctx.state.reading.is_completed(&tid);
    let bm_count = ctx
        .state
        .reading
        .bookmarks
        .iter()
        .filter(|b| b.target_id == tid)
        .count();

    let mut meta = crate::trf!("~{} мин", "~{} min", ch.read_minutes);
    if bm_count > 0 {
        meta.push_str(&format!(" · ★ {bm_count}"));
    }

    button(
        row![
            column![
                txt(ch.title.as_str())
                    .size(theme::text::BODY)
                    .font(SANS_BOLD)
                    .color(p.text),
                txt(ch.subtitle.as_str())
                    .size(theme::text::SMALL)
                    .color(p.muted),
                txt(meta).size(theme::text::SMALL).color(p.gold2),
            ]
            .spacing(theme::spacing::XXS)
            .width(Length::Fill),
            column![
                txt(ch.he_title.as_str())
                    .size(18.0)
                    .font(HEBREW)
                    .color(p.hebrew),
                if done {
                    widgets::pill(tr("Прочитано"), Pill::Tint(p.ok))
                } else if pct > 0 {
                    widgets::pill(format!("{pct}%"), Pill::Chip)
                } else {
                    widgets::pill(tr("Читать"), Pill::Tag)
                },
            ]
            .spacing(theme::spacing::XXS)
            .align_x(Horizontal::Right),
        ]
        .spacing(theme::spacing::SM)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([theme::spacing::XS, theme::spacing::SM])
    .style(move |_, s| theme::button_ghost(&theme::current(), s))
    .on_press(Msg::OpenTarget(tid))
    .into()
}

fn filter_chip<'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
    active: bool,
    msg: Msg,
) -> Element<'a, Msg> {
    let p = palette();
    button(
        txt(label)
            .size(theme::text::SMALL)
            .font(if active {
                SANS_BOLD
            } else {
                crate::ui::fonts::SANS
            })
            .color(if active { p.on_gold } else { p.text }),
    )
    .padding([theme::spacing::XS, theme::spacing::SM])
    .style(move |_, s| {
        if active {
            theme::button_primary(&theme::current(), s)
        } else {
            theme::button_secondary(&theme::current(), s)
        }
    })
    .on_press(msg)
    .into()
}

fn rabbi_banner<'a>(body: impl iced::widget::text::IntoFragment<'a>) -> Element<'a, Msg> {
    let p = palette();
    container(
        column![
            txt(tr("Должны быть проверены раввином"))
                .size(theme::text::SMALL)
                .font(SANS_BOLD)
                .color(p.gold2),
            txt(body)
                .size(theme::text::SMALL + 0.5)
                .line_height(1.45)
                .color(p.muted)
                .width(Length::Fill),
        ]
        .spacing(theme::spacing::XXS),
    )
    .padding([theme::spacing::XS, theme::spacing::MD])
    .width(Length::Fill)
    .style(move |_| {
        let p = theme::current();
        container::Style {
            background: Some(Background::Color(p.gold_soft)),
            border: Border {
                color: p.gold,
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    })
    .into()
}

fn highlight_box<'a>(
    title: String,
    body: impl iced::widget::text::IntoFragment<'a>,
) -> Element<'a, Msg> {
    let p = palette();
    container(
        column![
            txt(title)
                .size(theme::text::SMALL)
                .font(SANS_BOLD)
                .color(p.gold2),
            txt(body)
                .size(theme::text::BODY)
                .line_height(1.55)
                .color(p.text)
                .width(Length::Fill),
        ]
        .spacing(theme::spacing::XXS),
    )
    .padding([theme::spacing::XS, theme::spacing::MD])
    .width(Length::Fill)
    .style(move |_| {
        let p = theme::current();
        container::Style {
            background: Some(Background::Color(p.surface2)),
            border: Border {
                color: p.line2,
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    })
    .into()
}

fn hebrew_excerpt_box<'a>(
    heb: &reading::HebrewExcerpt,
    body_size: f32,
    lh: f32,
) -> Element<'a, Msg> {
    let p = palette();
    let mut c = Column::new()
        .spacing(theme::spacing::XS)
        .width(Length::Fill);
    if !heb.he.is_empty() {
        c = c.push(
            txt(heb.he.clone())
                .size((body_size + 7.0).min(30.0))
                .font(HEBREW)
                .color(p.hebrew)
                .width(Length::Fill),
        );
    }
    if !heb.translit.is_empty() {
        c = c.push(
            txt(heb.translit.clone())
                .size((body_size - 0.5).max(13.0))
                .line_height(lh)
                .color(p.muted)
                .width(Length::Fill),
        );
    }
    if !heb.translation.is_empty() {
        c = c.push(
            txt(heb.translation.clone())
                .size(body_size)
                .line_height(lh)
                .color(p.text)
                .width(Length::Fill),
        );
    }
    if !heb.ref_.is_empty() {
        c = c.push(
            txt(heb.ref_.clone())
                .size(theme::text::SMALL)
                .color(p.gold2),
        );
    }
    subtle_box(c)
}

fn subtle_box<'a>(content: impl Into<Element<'a, Msg>>) -> Element<'a, Msg> {
    container(content)
        .padding([theme::spacing::XS, theme::spacing::MD])
        .width(Length::Fill)
        .style(move |_| {
            let p = theme::current();
            container::Style {
                background: Some(Background::Color(p.surface2)),
                border: Border {
                    color: p.line,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}

fn short_label(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let taken: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{taken}…")
    } else {
        taken
    }
}

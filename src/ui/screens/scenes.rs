//! «Тора, места и предметы»: scenes from the Torah, places and objects of
//! customs. One live 3D model with its caption on top, the others below as
//! small pictures in groups (src/scenes.rs).

use iced::widget::{Column, Row, button, column, container, row};
use iced::{Alignment, Element, Length};

use crate::i18n::tr;
use crate::scenes::{self, Scene};
use crate::ui::app::{Action, Ctx, Route};
use crate::ui::model3d::{self, Model};
use crate::ui::screens::map::{heading_owned, txt};
use crate::ui::{fonts, theme, widgets};

/// Edge of a thumbnail picture (logical px).
const THUMB: f32 = 88.0;
/// Width of a thumbnail button's label.
const THUMB_W: f32 = 108.0;
/// Body text needs at least this much width beside the viewer.
const MIN_BODY: f32 = 280.0;

pub struct Screen {
    /// Id of the scene in the viewer.
    selected: String,
}

#[derive(Debug, Clone)]
pub enum Msg {
    Select(String),
    /// The viewer was drawn by the GPU (rebuild without the placeholder).
    Ready,
}

impl Screen {
    pub fn new(_ctx: &mut Ctx, route: &Route) -> Self {
        let book = scenes::book();
        let selected = match route {
            Route::Scenes(Some(id)) if book.find(id).is_some() => id.clone(),
            _ => book.all().next().map(|f| f.id.clone()).unwrap_or_default(),
        };
        Screen { selected }
    }

    pub fn update(&mut self, _ctx: &mut Ctx, msg: Msg) -> Action {
        match msg {
            Msg::Select(id) => {
                if scenes::book().find(&id).is_some() && id != self.selected {
                    self.selected = id;
                    // The viewer is at the top of the page.
                    return Action::ScrollTop;
                }
                Action::None
            }
            Msg::Ready => Action::None,
        }
    }

    pub fn subscription(&self) -> iced::Subscription<Msg> {
        iced::Subscription::none()
    }

    pub fn view<'a>(&'a self, ctx: &'a Ctx) -> Element<'a, Msg> {
        let p = theme::current();
        let book = scenes::book();
        let mut page = Column::new()
            .spacing(theme::spacing::MD)
            .width(Length::Fill);
        page = page.push(widgets::heading(tr("Тора, места и предметы"), 1));
        page = page.push(
            txt(book.intro.as_str())
                .size(theme::text::BODY)
                .color(p.muted)
                .width(Length::Fill),
        );
        page = page.push(widgets::card(
            txt(book.note.as_str())
                .size(theme::text::SMALL)
                .color(p.text)
                .width(Length::Fill),
        ));
        if let Some(sc) = book.find(&self.selected) {
            page = page.push(self.viewer_card(ctx, sc));
        }
        for g in &book.groups {
            let mut thumbs = Row::new().spacing(theme::spacing::XS);
            for f in &g.scenes {
                thumbs = thumbs.push(self.thumb(f));
            }
            page = page.push(widgets::card(
                column![
                    heading_owned(g.title.clone(), 3),
                    txt(g.lead.as_str())
                        .size(theme::text::SMALL + 1.0)
                        .color(p.muted)
                        .width(Length::Fill),
                    thumbs.wrap().vertical_spacing(8),
                ]
                .spacing(theme::spacing::XS)
                .width(Length::Fill),
            ));
        }
        page.into()
    }

    /// The selected scene: the viewer, its title, place and caption.
    fn viewer_card<'a>(&'a self, ctx: &'a Ctx, sc: &'a Scene) -> Element<'a, Msg> {
        let p = theme::current();
        let book = scenes::book();
        let model = Model::scene(&sc.id).unwrap_or(Model::Scene(0));
        let inner = crate::ui::layout::reading_width() - 2.0 * theme::spacing::CARD_PAD;
        let size = viewer_size(inner);
        let live = model3d::enabled(ctx);
        let view: Element<'a, Msg> = if live {
            model3d::view(model, size, p.texture == "bg-dark", Msg::Ready, None)
        } else {
            model3d::still(model, size)
        };
        let hint = if live && model3d::software_forced() {
            tr("Здесь объёмная модель не рисуется: показан снимок.")
        } else if live && cfg!(target_os = "android") {
            tr("Проведите вбок — повернуть, двойное касание — исходный вид.")
        } else if live {
            tr("Тяните — повернуть, колесо — приблизить, двойной щелчок — исходный вид.")
        } else {
            tr("Объёмные модели выключены в настройках.")
        };
        let (prev, next) = book.neighbours(&sc.id);
        let step = |label: &'static str, to: Option<&Scene>| {
            let b = button(
                txt(tr(label))
                    .size(theme::text::SMALL)
                    .font(fonts::SANS_BOLD),
            )
            .padding([theme::spacing::XS, theme::spacing::MD])
            .style(move |_, s| theme::button_secondary(&theme::current(), s));
            match to {
                Some(f) => b.on_press(Msg::Select(f.id.clone())),
                None => b,
            }
        };
        let mut body: Column<'a, Msg> = Column::new()
            .spacing(theme::spacing::XS)
            .width(Length::Fill);
        if let Some(g) = book.group_of(&sc.id) {
            body = body.push(widgets::kicker(g.title.as_str()));
        }
        body = body
            .push(heading_owned(sc.title.clone(), 3))
            .push(
                txt(sc.place.as_str())
                    .size(theme::text::SMALL + 1.0)
                    .color(p.gold2)
                    .width(Length::Fill),
            )
            .push(
                txt(sc.caption.as_str())
                    .size(theme::text::BODY)
                    .color(p.text)
                    .width(Length::Fill),
            )
            .push(txt(hint).size(theme::text::SMALL).color(p.muted))
            .push(row![step("← Раньше", prev), step("Позже →", next)].spacing(theme::spacing::XS));
        if inner - size - theme::spacing::XL < MIN_BODY {
            widgets::card(
                column![container(view).center_x(Length::Fill), body]
                    .spacing(theme::spacing::MD)
                    .width(Length::Fill),
            )
        } else {
            widgets::card(
                row![view, body]
                    .spacing(theme::spacing::XL)
                    .align_y(Alignment::Center),
            )
        }
    }

    /// A small picture with the scene's name; the selected one is marked.
    fn thumb<'a>(&'a self, f: &'a Scene) -> Element<'a, Msg> {
        let selected = f.id == self.selected;
        let model = Model::scene(&f.id).unwrap_or(Model::Scene(0));
        let font = if selected {
            fonts::SANS_BOLD
        } else {
            fonts::SANS
        };
        let content = column![
            iced::widget::image(model.still_image())
                .width(Length::Fixed(THUMB))
                .height(Length::Fixed(THUMB)),
            txt(f.title.as_str())
                .size(theme::text::SMALL - 1.0)
                .font(font)
                .width(Length::Fixed(THUMB_W))
                .align_x(iced::alignment::Horizontal::Center),
        ]
        .spacing(theme::spacing::XXS)
        .align_x(Alignment::Center);
        button(content)
            .padding([theme::spacing::XS, theme::spacing::XXS])
            .style(move |_, status| theme::choice(&theme::current(), selected, false, status))
            .on_press(Msg::Select(f.id.clone()))
            .into()
    }
}

/// Small linked pictures of the scenes that go with a course section (on
/// the section page and nowhere else); `None` when there are none.
pub fn related<'a, M: Clone + 'a>(
    section: &str,
    go: impl Fn(Route) -> M + 'a,
) -> Option<Element<'a, M>> {
    let ids = scenes::for_section(section);
    let book = scenes::book();
    let items: Vec<&Scene> = ids.iter().filter_map(|id| book.find(id)).collect();
    if items.is_empty() {
        return None;
    }
    let mut thumbs = Row::new().spacing(theme::spacing::XS);
    for f in items {
        let model = Model::scene(&f.id).unwrap_or(Model::Scene(0));
        let content = column![
            iced::widget::image(model.still_image())
                .width(Length::Fixed(THUMB))
                .height(Length::Fixed(THUMB)),
            txt(f.title.as_str())
                .size(theme::text::SMALL - 1.0)
                .width(Length::Fixed(THUMB_W))
                .align_x(iced::alignment::Horizontal::Center),
        ]
        .spacing(theme::spacing::XXS)
        .align_x(Alignment::Center);
        thumbs = thumbs.push(
            button(content)
                .padding([theme::spacing::XS, theme::spacing::XXS])
                .style(move |_, status| theme::choice(&theme::current(), false, false, status))
                .on_press(go(Route::Scenes(Some(f.id.clone())))),
        );
    }
    Some(widgets::card(
        column![
            heading_owned(tr("В 3D: к этой теме").to_string(), 3),
            thumbs.wrap().vertical_spacing(8),
        ]
        .spacing(theme::spacing::XS)
        .width(Length::Fill),
    ))
}

/// Viewer edge for a card interior `inner` px wide: a scene wants more room
/// than an object (260–380 px).
fn viewer_size(inner: f32) -> f32 {
    if let Some(s) = crate::util::env_hook("3D_SIZE").and_then(|v| v.parse::<f32>().ok()) {
        return s;
    }
    (inner * 0.46).clamp(240.0, 380.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_size_stays_in_bounds() {
        assert_eq!(viewer_size(100.0), 240.0);
        assert_eq!(viewer_size(2000.0), 380.0);
        assert!((240.0..=380.0).contains(&viewer_size(600.0)));
    }
}

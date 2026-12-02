//! Finger scrolling for touch screens (the Android build).
//!
//! iced's scrollable only starts a finger scroll when the finger lands on
//! empty space: a button under the finger (most of this app's cards are
//! buttons) takes the touch first, so the page could not be dragged. This
//! wrapper sits at the root of the window and watches every finger:
//! a press goes to the page as usual; once the finger has moved more than a
//! few pixels it becomes a drag, the pressed button is released without a
//! click (`FingerLost`), and the movement is fed to the scrollable under the
//! finger as pixel wheel steps, followed by a short fling after release.
//! A sideways drag is left to the widgets as a plain touch (it turns a 3D
//! model).

use std::time::Instant;

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, mouse, touch, window};

/// Movement (logical px) after which a touch is a drag, not a tap.
const DRAG_SLOP: f32 = 10.0;
/// Fling speed below which it stops (px per ms).
const FLING_MIN: f32 = 0.05;
/// Fling slow-down per millisecond.
const FLING_DECAY: f32 = 0.996;

/// Wraps `content` so a finger drag scrolls whatever is under it.
pub fn scroll_by_touch<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    Element::new(TouchScroll {
        content: content.into(),
    })
}

struct TouchScroll<'a, Message> {
    content: Element<'a, Message>,
}

#[derive(Default)]
struct State {
    /// The finger being followed, where it went down and where it was last.
    finger: Option<(touch::Finger, Point, Point, Instant)>,
    dragging: bool,
    /// A sideways drag: the touch goes to the widgets unchanged.
    sideways: bool,
    /// Recent speed (px per ms), for the fling.
    velocity: Vector,
    /// A fling in progress: speed, position it scrolls under, last frame.
    fling: Option<(Vector, Point, Instant)>,
}

impl<Message> TouchScroll<'_, Message> {
    #[allow(clippy::too_many_arguments)]
    fn wheel(
        &mut self,
        tree: &mut Tree,
        delta: Vector,
        at: Point,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels {
                x: delta.x,
                y: delta.y,
            },
        });
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            &event,
            layout,
            mouse::Cursor::Available(at),
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }
}

impl<Message> Widget<Message, iced::Theme, iced::Renderer> for TouchScroll<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        macro_rules! forward {
            ($event:expr) => {
                self.content.as_widget_mut().update(
                    &mut tree.children[0],
                    $event,
                    layout,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                )
            };
        }
        match event {
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                let state = tree.state.downcast_mut::<State>();
                state.fling = None;
                state.finger = Some((*id, *position, *position, Instant::now()));
                state.dragging = false;
                state.sideways = false;
                state.velocity = Vector::ZERO;
                forward!(event);
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                let state = tree.state.downcast_mut::<State>();
                let Some((finger, start, last, at)) = state.finger else {
                    forward!(event);
                    return;
                };
                if finger != *id {
                    forward!(event);
                    return;
                }
                if state.sideways {
                    forward!(event);
                    return;
                }
                if !state.dragging {
                    if start.distance(*position) < DRAG_SLOP {
                        return;
                    }
                    let moved = *position - start;
                    if moved.x.abs() > moved.y.abs() {
                        state.sideways = true;
                        forward!(event);
                        return;
                    }
                    // A drag: the press under the finger is not a tap.
                    state.dragging = true;
                    let lost = Event::Touch(touch::Event::FingerLost {
                        id: *id,
                        position: *position,
                    });
                    forward!(&lost);
                }
                let state = tree.state.downcast_mut::<State>();
                let now = Instant::now();
                let dt = now.duration_since(at).as_secs_f32() * 1000.0;
                let delta = *position - last;
                if dt > 0.0 {
                    let v = Vector::new(delta.x / dt, delta.y / dt);
                    state.velocity = state.velocity * 0.3 + v * 0.7;
                }
                state.finger = Some((finger, start, *position, now));
                self.wheel(
                    tree, delta, *position, layout, renderer, clipboard, shell, viewport,
                );
                shell.capture_event();
            }
            Event::Touch(
                touch::Event::FingerLifted { id, position }
                | touch::Event::FingerLost { id, position },
            ) => {
                let state = tree.state.downcast_mut::<State>();
                let ours = state.finger.is_some_and(|(f, ..)| f == *id);
                let dragged = ours && state.dragging && !state.sideways;
                if ours {
                    state.finger = None;
                    state.dragging = false;
                    state.sideways = false;
                }
                if dragged {
                    let v = state.velocity;
                    if v.x.hypot(v.y) > FLING_MIN * 4.0 {
                        state.fling = Some((v, *position, Instant::now()));
                        shell.request_redraw();
                    }
                    shell.capture_event();
                } else {
                    forward!(event);
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                forward!(event);
                let state = tree.state.downcast_mut::<State>();
                if let Some((v, at, last)) = state.fling {
                    let dt = now.saturating_duration_since(last).as_secs_f32() * 1000.0;
                    let dt = dt.min(50.0);
                    let v2 = v * FLING_DECAY.powf(dt);
                    state.fling = (v2.x.hypot(v2.y) > FLING_MIN).then_some((v2, at, *now));
                    let more = state.fling.is_some();
                    self.wheel(
                        tree,
                        v * dt,
                        at,
                        layout,
                        renderer,
                        clipboard,
                        shell,
                        viewport,
                    );
                    if more {
                        shell.request_redraw();
                    }
                }
            }
            _ => forward!(event),
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

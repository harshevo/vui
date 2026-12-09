//! Dragging inside a window: a handle that tells a click from a drag ([`drag_source`]), and an area
//! that follows a drag across itself and says what letting go there would mean ([`drag_area`]).
//!
//! ```text
//! drag_source()  ── press, move 5 pt ──▶  on_drag  ── … ──▶  on_drop
//!                                            │
//! drag_area(current, aim, send)  ◀── the pointer, on every move over it
//!                                  aim(pointer, area) ≠ current ──▶ send(it)
//! ```

use std::rc::Rc;

use vui_core::{CursorIcon, Event, Point, PointerButton, Rect, Size, size};
use vui_runtime::layout::{Avail, Pair};
use vui_runtime::{Base, Builder, Dirty, Element, Env, EventCx, PaintCx, Styled, Widget, WidgetEvent, builder};

/// How far the pointer must move with a handle held before it is a drag, not a click.
const DRAG_AFTER: f32 = 5.0;
/// Two clicks this close together are a double click.
const DOUBLE_CLICK: std::time::Duration = std::time::Duration::from_millis(400);

type Send<M> = Rc<dyn Fn() -> M>;
type Moved<M> = Rc<dyn Fn(f32, f32) -> M>;

/// The widget behind [`drag_source`]: invisible, laid over what can be dragged.
pub struct DragSourceWidget<M> {
    on_click: Option<Send<M>>,
    on_double: Option<Send<M>>,
    on_drag: Option<Send<M>>,
    on_drop: Option<Send<M>>,
    on_moved: Option<Moved<M>>,
}

#[derive(Default)]
pub struct DragSourceState {
    from: Option<Point>,
    /// Where the pointer was at the last move reported to `on_moved`.
    last: Option<Point>,
    dragging: bool,
    last_click: Option<std::time::Instant>,
}

impl<M: 'static> Widget<M> for DragSourceWidget<M> {
    type State = DragSourceState;

    fn create_state(&self) -> DragSourceState {
        DragSourceState::default()
    }

    fn update(&self, _old: &Self, _state: &mut DragSourceState) -> Dirty {
        Dirty::None
    }

    fn measure(&self, _state: &mut DragSourceState, _env: &Env, known: Pair<Option<f32>>, _avail: Pair<Avail>) -> Size {
        size(known.x.unwrap_or(0.0), known.y.unwrap_or(0.0))
    }

    fn paint(&self, _state: &DragSourceState, _cx: &mut PaintCx) {}

    fn event(&self, state: &mut DragSourceState, cx: &mut EventCx<M>, event: &WidgetEvent) -> bool {
        let fire = |cx: &mut EventCx<M>, f: &Option<Send<M>>| {
            if let Some(f) = f {
                cx.emit(f());
            }
        };
        match event {
            WidgetEvent::Input(Event::PointerDown { pos, button: PointerButton::Primary, .. }) => {
                state.from = Some(*pos);
                state.dragging = false;
                cx.capture_pointer();
                true
            }
            WidgetEvent::Input(Event::PointerMoved { pos, .. }) => {
                if let Some(from) = state.from
                    && !state.dragging
                    && ((pos.x - from.x).powi(2) + (pos.y - from.y).powi(2)).sqrt() > DRAG_AFTER
                {
                    state.dragging = true;
                    state.last = Some(from);
                    cx.start_drag();
                    fire(cx, &self.on_drag);
                }
                if state.dragging
                    && let (Some(last), Some(f)) = (state.last, &self.on_moved)
                {
                    let (dx, dy) = (pos.x - last.x, pos.y - last.y);
                    state.last = Some(*pos);
                    if dx != 0.0 || dy != 0.0 {
                        cx.emit(f(dx, dy));
                    }
                }
                state.from.is_some()
            }
            WidgetEvent::Input(Event::PointerUp { .. }) if state.from.is_some() => {
                let dragged = state.dragging;
                state.from = None;
                state.last = None;
                state.dragging = false;
                cx.release_pointer();
                if dragged {
                    state.last_click = None;
                    fire(cx, &self.on_drop);
                } else {
                    let now = std::time::Instant::now();
                    let double = state.last_click.is_some_and(|at| now.duration_since(at) < DOUBLE_CLICK) && self.on_double.is_some();
                    state.last_click = if double { None } else { Some(now) };
                    fire(cx, if double { &self.on_double } else { &self.on_click });
                }
                true
            }
            WidgetEvent::PointerCancelled => {
                *state = DragSourceState::default();
                true
            }
            _ => false,
        }
    }

    fn focusable(&self) -> vui_runtime::Focus {
        vui_runtime::Focus::Never
    }
}

/// A handle that tells a click from a drag. Lay it over what it moves (it fills its parent):
/// `on_click` for a press let go where it started, `on_drag` once it moves, `on_drop` when a drag
/// is let go. While it drags, hover follows the pointer, so drop targets light up with `hover_bg`,
/// hear `on_hover`, and a [`drag_area`] follows the pointer across itself.
pub struct DragSource<M: 'static> {
    base: Base<M>,
    widget: DragSourceWidget<M>,
}

builder!(DragSource<M> => DragSourceWidget<M>);

impl<M: Clone + 'static> DragSource<M> {
    pub fn on_click(mut self, msg: M) -> Self {
        self.widget.on_click = Some(Rc::new(move || msg.clone()));
        self
    }

    /// Sent instead of a second click when two come quickly.
    pub fn on_double_click(mut self, msg: M) -> Self {
        self.widget.on_double = Some(Rc::new(move || msg.clone()));
        self
    }

    pub fn on_drag(mut self, msg: M) -> Self {
        self.widget.on_drag = Some(Rc::new(move || msg.clone()));
        self
    }

    pub fn on_drop(mut self, msg: M) -> Self {
        self.widget.on_drop = Some(Rc::new(move || msg.clone()));
        self
    }

    /// Sent on every move of a drag, with how far the pointer went since the last one, in points:
    /// what moves a floating card by its header.
    pub fn on_moved(mut self, f: impl Fn(f32, f32) -> M + 'static) -> Self {
        self.widget.on_moved = Some(Rc::new(f));
        self
    }
}

pub fn drag_source<M: 'static>() -> DragSource<M> {
    let source = DragSource { base: Base::new(), widget: DragSourceWidget { on_click: None, on_double: None, on_drag: None, on_drop: None, on_moved: None } };
    source.absolute().top(0.0).left(0.0).right(0.0).bottom(0.0).cursor(CursorIcon::Pointer)
}

/// The widget behind [`drag_area`].
pub struct DragAreaWidget<T, M> {
    current: T,
    aim: Rc<dyn Fn(Point, Rect) -> T>,
    send: Rc<dyn Fn(T) -> M>,
}

impl<T: Clone + PartialEq + Default + 'static, M: 'static> DragAreaWidget<T, M> {
    /// Hands `now` to the app if it is not what the app already holds.
    fn tell(&self, cx: &mut EventCx<M>, now: T) {
        if now != self.current {
            cx.emit((self.send)(now));
        }
    }
}

impl<T: Clone + PartialEq + Default + 'static, M: 'static> Widget<M> for DragAreaWidget<T, M> {
    type State = ();

    fn create_state(&self) {}

    fn update(&self, _old: &Self, _state: &mut ()) -> Dirty {
        Dirty::None
    }

    fn measure(&self, _state: &mut (), _env: &Env, known: Pair<Option<f32>>, _avail: Pair<Avail>) -> Size {
        size(known.x.unwrap_or(0.0), known.y.unwrap_or(0.0))
    }

    fn event(&self, _state: &mut (), cx: &mut EventCx<M>, event: &WidgetEvent) -> bool {
        match event {
            WidgetEvent::DragMoved(at) => {
                let now = (self.aim)(*at, cx.rect);
                self.tell(cx, now);
                true
            }
            // The drag went off the area: nothing there any more.
            WidgetEvent::HoverChanged(false) => {
                self.tell(cx, T::default());
                false
            }
            _ => false,
        }
    }
}

/// An area that follows a drag across itself (one started by a [`drag_source`], or any widget that
/// calls `EventCx::start_drag`). On each move of the drag over it, `aim` turns the pointer and the
/// area's own border box, both in window coordinates, into what letting go there would mean; when
/// that differs from `current`, what the app holds now, `send` hands it to the app. When the drag
/// goes off the area, the default value goes the same way. It draws nothing of its own: its children
/// are what shows, such as a preview of where a drop lands. The dock lays one over itself while a
/// card is dragged.
///
/// ```
/// use vui_core::{Point, Rect};
/// use vui_runtime::{Parent, Styled};
/// use vui_widgets::drag_area;
///
/// #[derive(Clone, Debug, PartialEq)]
/// enum Msg { Half(Option<bool>) }
///
/// // Which half of the area a drag is over: true for the left.
/// let held: Option<bool> = None;
/// let area = drag_area(held, |p: Point, r: Rect| Some(p.x < r.x + r.w / 2.0), Msg::Half).width(200.0).height(100.0);
/// ```
pub struct DragArea<T: 'static, M: 'static> {
    base: Base<M>,
    widget: DragAreaWidget<T, M>,
    children: Vec<Element<M>>,
}

impl<T: 'static, M: 'static> Styled for DragArea<T, M> {
    fn style_mut(&mut self) -> &mut vui_runtime::Style {
        self.base.style_mut()
    }
}

impl<T: 'static, M: 'static> Builder<M> for DragArea<T, M> {
    fn base_mut(&mut self) -> &mut Base<M> {
        &mut self.base
    }
}

impl<T: 'static, M: 'static> vui_runtime::Parent<M> for DragArea<T, M> {
    fn child_list(&mut self) -> &mut Vec<Element<M>> {
        &mut self.children
    }
}

impl<T: Clone + PartialEq + Default + 'static, M: 'static> vui_runtime::IntoElement<M> for DragArea<T, M> {
    fn into_element(self) -> Element<M> {
        Element::new(self.widget, self.base, self.children)
    }
}

impl<T: Clone + PartialEq + Default + 'static, M: 'static> vui_runtime::IntoChildren<M> for DragArea<T, M> {
    fn append_to(self, out: &mut Vec<Element<M>>) {
        out.push(vui_runtime::IntoElement::into_element(self));
    }
}

pub fn drag_area<T, M>(current: T, aim: impl Fn(Point, Rect) -> T + 'static, send: impl Fn(T) -> M + 'static) -> DragArea<T, M>
where
    T: Clone + PartialEq + Default + 'static,
    M: 'static,
{
    DragArea { base: Base::new(), widget: DragAreaWidget { current, aim: Rc::new(aim), send: Rc::new(send) }, children: Vec::new() }
}

//! A card that floats next to the element that opened it.

use vui_core::{Edge, Shadow, Spring, Tone};
use vui_runtime::{Align, Builder, Div, Element, IntoChildren, IntoElement, Key, Parent, Radius, Styled, div, pct};

use super::menu::menu;

/// Space between the anchor and the card.
const GAP: f32 = 6.0;

/// Which side of its anchor a popover opens on.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Side {
    /// Under it, left edges lined up. The default.
    #[default]
    Below,
    /// Under it, right edges lined up: for a button at the right of a toolbar.
    BelowEnd,
    Above,
    AboveEnd,
    /// Beside it on the right, top edges lined up: for a flyout from a tool rail.
    Right,
    /// Beside it on the right, bottom edges lined up: for a flyout from the foot of a sidebar.
    RightEnd,
}

/// The floating card's look: the page colour, a hairline border, round corners and a deep shadow.
/// Popovers, menus and selects are drawn in one; use it for your own floating content too.
pub fn panel<M: 'static>() -> Div<M> {
    div()
        .bg(Tone::Bg)
        .border(1.0, Tone::Line)
        .rounded(Radius::Card)
        .shadow(Shadow::FLOATING)
        .floating_glass()
        .padding(4.0)
        .transition(Spring::SNAPPY)
        .appear()
}

/// A card next to `anchor`, shown while `open`. A press outside it or Escape sends `on_close`; so does
/// pressing the anchor again, which is how a button that opens it also closes it.
///
/// ```
/// # use vui_runtime::{Builder, Parent, Styled, column, label};
/// # use vui_widgets::{button, panel, popover};
/// # #[derive(Clone)] enum Msg { Toggle, Close }
/// # let open = true;
/// let filter = popover(
///     button("Filter").on_click(Msg::Toggle),
///     open,
///     Msg::Close,
///     panel().padding(12.0).child(label("Only unread")),
/// );
/// ```
pub fn popover<M: Clone + 'static>(anchor: impl IntoElement<M>, open: bool, on_close: M, content: impl IntoElement<M>) -> Popover<M> {
    Popover { anchor: anchor.into_element(), content: content.into_element(), open, on_close, side: Side::Below, match_width: false, keep_focus: false, key: None }
}

/// A button-like `trigger` that opens a [`menu`] of `items` under it.
pub fn dropdown<M: Clone + 'static>(trigger: impl IntoElement<M>, open: bool, on_close: M, items: impl IntoChildren<M>) -> Popover<M> {
    popover(trigger, open, on_close, menu(items))
}

/// See [`popover`].
pub struct Popover<M: 'static> {
    anchor: Element<M>,
    content: Element<M>,
    open: bool,
    on_close: M,
    side: Side,
    match_width: bool,
    keep_focus: bool,
    key: Option<Key>,
}

impl<M: Clone + 'static> Popover<M> {
    /// Keys the box that holds the anchor and the card, so tests and the app can find it.
    pub fn key(mut self, key: impl Into<Key>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Which side of the anchor it opens on.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Leaves focus where it is when the card opens, instead of moving it into the card: for a card
    /// under a field that is still being typed in, such as a combobox's suggestions.
    pub fn keep_focus(mut self) -> Self {
        self.keep_focus = true;
        self
    }

    /// Makes the card as wide as the anchor: a select under its field.
    pub fn match_width(mut self) -> Self {
        self.match_width = true;
        self
    }
}

/// In a form row, the trigger takes the row's name: a select reads as "Size", then what it shows.
impl<M: Clone + 'static> crate::Control<M> for Popover<M> {
    fn labelled(mut self, name: String, detail: Option<String>) -> Element<M> {
        self.anchor = self.anchor.name(name);
        if let Some(detail) = detail {
            self.anchor = self.anchor.describe(detail);
        }
        self.into_element()
    }
}

impl<M: Clone + 'static> IntoChildren<M> for Popover<M> {
    fn append_to(self, out: &mut Vec<Element<M>>) {
        out.push(self.into_element());
    }
}

impl<M: Clone + 'static> IntoElement<M> for Popover<M> {
    fn into_element(self) -> Element<M> {
        let Popover { anchor, content, open, on_close, side, match_width, keep_focus, key } = self;
        let card = open.then(|| {
            let layer = div::<M>().key("vui-popover").float().on_dismiss(on_close);
            let layer = if keep_focus { layer } else { layer.autofocus() };
            let layer = match side {
                Side::Below => layer.top(pct(100.0)).left(0.0).margin_y(GAP),
                Side::BelowEnd => layer.top(pct(100.0)).right(0.0).margin_y(GAP),
                Side::Above => layer.bottom(pct(100.0)).left(0.0).margin_y(GAP),
                Side::AboveEnd => layer.bottom(pct(100.0)).right(0.0).margin_y(GAP),
                Side::Right => layer.left(pct(100.0)).top(0.0).margin_x(GAP),
                Side::RightEnd => layer.left(pct(100.0)).bottom(0.0).margin_x(GAP),
            };
            let layer = if match_width { layer.width(pct(100.0)) } else { layer };
            // It comes out of its anchor: down from it when below, across from it when beside, and
            // up towards it (the plain rise) when above.
            let content = match side {
                Side::Below | Side::BelowEnd => content.appear_from(Edge::Top),
                Side::Right | Side::RightEnd => content.appear_beside(),
                Side::Above | Side::AboveEnd => content,
            };
            layer.child(content)
        });
        let holder = div().align_items(Align::Stretch).children((anchor, card));
        match key {
            Some(key) => holder.key(key).into_element(),
            None => holder.into_element(),
        }
    }
}

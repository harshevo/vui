//! Liquid glass: the pieces of a floating glass bar in the manner of a dock or a tab bar.
//!
//! Every glass element moves like a liquid on its own (the runtime stretches it along the way it
//! moves, wobbles it back to its shape when it stops, swells it while pressed and turns its light
//! toward the pointer, all as much as the theme's `glass.motion` says). These put that glass
//! together:
//!
//! - [`liquid_bar`]: a pill of glass that holds buttons, in a row or (upright) a column, floating
//!   over what is behind it.
//! - [`liquid_card`]: a card that pours out of a bar and drops back into it, one shape of glass
//!   with the bar while it is open, on whichever [`CardSide`] of it has room. Give it to the bar as
//!   a child.
//! - [`liquid_lens`]: a clear lens over the item that is on, which slides to the next one and
//!   swells what is under it.
//! - [`liquid_button`]: a round button of glass that swells when pressed.
//! - [`liquid_sheet`]: a large sheet of glass over a screen that springs out of the button that
//!   opened it to fill its place, and back into it.
//!
//! ```ignore
//! let lens = liquid_lens("tabs-lens", (on as f32 * (44.0 + 4.0), 0.0), 44.0);
//! liquid_bar(false).key("tabs").children((liquid_card(open, 300.0, 96.0, CardSide::Above, 10.0, 58.0), buttons, lens))
//! ```

use vui_core::{Fill, Rect, Shadow, Spring, Tone};
use vui_runtime::{Align, Builder, Div, FocusGroup, Justify, Overflow, Radius, Role, Styled, column, div, row};

/// Which side of its bar a [`liquid_card`] pours out on. Above and below, it stands on the bar's
/// left end; beside, level with its top.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CardSide {
    Above,
    Below,
    Left,
    Right,
}

/// How thick the bar's lens is against the theme's glass: a thicker rim and more bend, so the bar
/// shows where it ends over a light page.
pub const BAR_LENS: f32 = 1.4;
/// How far a card's glass reaches to join the bar's: the liquid neck between the two.
pub const POUR: f32 = 30.0;
/// How much a lens swells what is under it.
pub const LENS_MAGNIFY: f32 = 1.18;
/// How a [`liquid_sheet`] springs out and back: loose enough to overshoot its place a little and
/// settle, the way a drop spreads.
pub const SHEET_SPRING: Spring = Spring::new(230.0, 21.0, 1.0);
/// A [`liquid_sheet`]'s corners, open.
pub const SHEET_RADIUS: f32 = 26.0;
/// How far a [`liquid_sheet`] frosts what is behind it: a large sheet holds text across what is
/// under it, so it blurs it more than a bar or a menu does, keeping its colour and leaving its shapes.
pub const SHEET_BLUR: f32 = 36.0;

/// A pill of glass for buttons, in a row (upright: a column), with a soft shadow under it. Its
/// children are its buttons; give it a [`liquid_card`] to pour out of it.
pub fn liquid_bar<M: 'static>(upright: bool) -> Div<M> {
    let bar = if upright { column() } else { row() };
    bar.role(Role::Toolbar)
        .shrink(0.0)
        .padding(7.0)
        .gap(4.0)
        .align_items(Align::Center)
        .rounded(Radius::Pill)
        .glass_pour(POUR)
        .glass_lens(BAR_LENS)
        .shadow(Shadow::RAISED)
        .focus_group(if upright { FocusGroup::vertical() } else { FocusGroup::horizontal() })
}

/// A card that pours out of the bar it is given to, on `side` of it, `gap` points off a bar `bar`
/// points thick. Shut, it is a sliver `shut` points wide in the bar that the bar's glass leaves
/// out; open, it springs out to `width` and to its content's height, and the bar's glass runs into
/// it. Put its content in it while open.
pub fn liquid_card<M: 'static>(open: bool, width: f32, shut: f32, side: CardSide, gap: f32, bar: f32) -> Div<M> {
    let card = column()
        .role(Role::Menu)
        .absolute()
        .width(if open { width } else { shut })
        .padding(if open { 8.0 } else { 0.0 })
        .rounded(Radius::Px(22.0))
        .poured()
        .transition(Spring::SNAPPY)
        .ease_height()
        .focus_group(FocusGroup::vertical());
    let card = match side {
        CardSide::Above => card.left(0.0).bottom(bar + gap),
        CardSide::Below => card.left(0.0).top(bar + gap),
        CardSide::Right => card.top(0.0).left(bar + gap),
        CardSide::Left => card.top(0.0).right(bar + gap),
    };
    // A soft shadow cast away from the bar, so the card stands off a light page; little of it falls
    // on the neck, where it runs into the bar.
    let y = match side {
        CardSide::Above => -6.0,
        CardSide::Below => 6.0,
        _ => 2.0,
    };
    card.shadow(Shadow { blur: 28.0, y, spread: -6.0, alpha: 0.10 })
}

/// A clear lens of glass `side` points round over an item `at` (x, y) points into a bar's row or
/// column: give it to the row (it is placed against it) after the items, keyed for the item's place
/// among those on, so that moving to another slides it there, stretching like a drop as it goes. It
/// lets presses through to the item under it.
pub fn liquid_lens<M: 'static>(key: impl Into<vui_runtime::Key>, at: (f32, f32), side: f32) -> Div<M> {
    div()
        .key(key)
        .absolute()
        .left(at.0)
        .top(at.1)
        .size(side, side)
        .rounded(Radius::Pill)
        .glass()
        .glass_blur(0.0)
        .glass_opacity(0.16)
        .glass_lens(0.5)
        .glass_magnify(LENS_MAGNIFY)
        .bg(Fill::Tone(Tone::Accent, 0.08))
        .pointer_events(false)
        .transition(Spring::SNAPPY)
        .appear()
        .disappear()
}

/// A round button of glass `side` points across, for a control that floats on its own: it swells
/// and enlarges what is under it while pressed. Give it its icon and its click.
pub fn liquid_button<M: 'static>(side: f32) -> Div<M> {
    row()
        .role(Role::Button)
        .size(side, side)
        .shrink(0.0)
        .rounded(Radius::Pill)
        .justify(Justify::Center)
        .align_items(Align::Center)
        .glass()
        .glass_lens(BAR_LENS)
        .shadow(Shadow::RAISED)
        .cursor(vui_core::CursorIcon::Pointer)
}

/// A sheet of liquid glass over a screen, absolute in the box that holds the screen (`room`, where
/// that box is in the window). Open, it fills `to`; shut, it shrinks into `from`, the button that
/// opens it, and fades, letting presses through. Both are rects in the window, as `on_layout` hears
/// them. It springs between the two on [`SHEET_SPRING`], and since it is glass it stretches along
/// the way it goes and wobbles as it lands. Its content is held in its middle and clips to it: put
/// it in while open, at `to`'s size so nothing reflows while the sheet grows (the sheet uncovers it
/// from the middle out), keyed and marked `.appear().disappear()`, so it fades in as the sheet lands
/// and out as it shrinks.
pub fn liquid_sheet<M: 'static>(open: bool, room: Rect, from: Rect, to: Rect) -> Div<M> {
    let at = if open { to } else { from };
    // As insets from the box's edges, so the sheet follows the box as it resizes.
    let (left, top) = (at.x - room.x, at.y - room.y);
    let (right, bottom) = (room.x + room.w - (at.x + at.w), room.y + room.h - (at.y + at.h));
    column()
        .role(Role::Dialog)
        .absolute()
        .left(left)
        .top(top)
        .right(right)
        .bottom(bottom)
        .rounded(Radius::Px(if open { SHEET_RADIUS } else { from.w.min(from.h) / 2.0 }))
        .glass()
        .glass_blur(SHEET_BLUR)
        .justify(Justify::Center)
        .align_items(Align::Center)
        .opacity(if open { 1.0 } else { 0.0 })
        .pointer_events(open)
        .overflow(Overflow::Hidden)
        .transition(SHEET_SPRING)
        .shadow(Shadow { blur: 40.0, y: 10.0, spread: -8.0, alpha: 0.16 })
}

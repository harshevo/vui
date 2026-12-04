//! The icon rail: a dark pill of icon buttons down the edge of the window, one for each area of an
//! app, the open one lit. A [`sidebar`](crate::sidebar) beside it lists the open area's pages, and can
//! fold away while the rail stays.
//!
//! ```text
//!  ╭────╮
//!  │ ✳  │   the app's mark
//!  │ ── │
//!  │[⌂] │   the open area, lit
//!  │ ◎  │
//!  │ ✦  │
//!  ╰────╯
//!  ╭────╮
//!  │ ⚙  │   a second pill for what is not an area: settings
//!  ╰────╯
//! ```
//!
//! The rail is near black on every theme (the palette's Mist 900) with white icons: the frame the
//! pages sit in, as dark beside a light page as beside a dark one.

use vui_core::palette::{MIST, tone};
use vui_core::{Color, Fill, Shadow, Spring};
use vui_icons::Icon;
use vui_runtime::{Align, Builder, Div, FocusGroup, Justify, Parent, Radius, Role, Styled, column, div};

use crate::display::icon::icon;

/// The rail's width: a 40-point button and 8 either side.
pub const RAIL_WIDTH: f32 = 56.0;

/// A button's side.
const BUTTON: f32 = 40.0;

/// The rail's colour.
fn ground() -> Fill {
    Fill::Solid(tone(MIST, 900))
}

/// White at `alpha`: the icons and the lit button on the rail.
fn white(alpha: f32) -> Fill {
    Fill::Solid(Color::WHITE.with_alpha(alpha))
}

/// The rail: a rounded column of [`rail_item`]s, near black, one Tab stop that the arrow keys
/// move through.
pub fn rail<M: 'static>() -> Div<M> {
    column()
        .width(RAIL_WIDTH)
        .shrink(0.0)
        .padding(8.0)
        .gap(4.0)
        .align_items(Align::Center)
        .rounded(Radius::Card)
        .bg(ground())
        .shadow(Shadow::RAISED)
        .focus_group(FocusGroup::vertical())
        .role(Role::List)
}

/// One area's button on the [`rail`]: its icon, lit when `selected`, and its name as a tooltip beside
/// it and for assistive technology.
pub fn rail_item<M: Clone + 'static>(glyph: Icon, name: impl Into<String>, selected: bool, on_click: M) -> Div<M> {
    let name = name.into();
    let (fill, ink) = if selected { (white(0.20), white(1.0)) } else { (Fill::NONE, white(0.62)) };
    div()
        .width(BUTTON)
        .height(BUTTON)
        .shrink(0.0)
        .align_items(Align::Center)
        .justify(Justify::Center)
        .rounded(Radius::Control)
        .bg(fill)
        .hover_bg(if selected { fill } else { white(0.10) })
        .press_bg(white(0.16))
        .transition(Spring::SNAPPY)
        .role(Role::ListItem)
        .focusable(true)
        .name(name.clone())
        .tooltip(name)
        .tooltip_beside()
        .on_click(on_click)
        .child(icon(glyph).color(ink).square(20.0))
}

/// A short line across the rail, between the app's mark and its areas.
pub fn rail_divider<M: 'static>() -> Div<M> {
    div().width(24.0).height(1.0).shrink(0.0).margin_y(4.0).bg(white(0.16))
}

/// The app's mark at the top of the rail: its icon, not a button.
pub fn rail_mark<M: 'static>(glyph: Icon, name: impl Into<String>) -> Div<M> {
    div().width(BUTTON).height(BUTTON).shrink(0.0).align_items(Align::Center).justify(Justify::Center).name(name).role(Role::Image).child(icon(glyph).color(white(1.0)).square(22.0))
}

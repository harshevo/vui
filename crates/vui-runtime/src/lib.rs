//! The vui widget runtime: elements, reconciliation, layout, input routing, focus, scrolling,
//! animation and accessibility. It produces a [`vui_core::Scene`] and consumes
//! [`vui_core::Event`]s, so all of it runs headless in tests.

pub mod access;
mod access_tree;
mod app;
pub mod builtin;
mod conflate;
pub mod effects;
pub mod element;
pub mod key;
pub mod keymap;
pub mod platform;
pub mod layout;
mod node;
mod paint;
pub mod responsive;
pub mod style;
pub mod testing;
pub mod ui;
pub mod widget;

pub use app::{App, AppSender, Cx, Waker};
pub use access::{A11y, AccessAction, AccessActionKind, AccessInfo, AccessNode, AccessRange, AccessTree, Role};
pub use conflate::{Conflated, Putter};
pub use builtin::{Img, Label, img, label, small, title};
pub use effects::{Clipboard, Effect, MemoryClipboard};
pub use element::{
    Base, Builder, Click, Container, Decor, Div, Element, FocusGroup, IntoChildren, IntoElement, Parent, Pose, Radius, Transform, VirtualList, column, div, grid, row,
    spacer, virtual_list,
};
pub use key::Key;
pub use platform::{Answer, FileDialog, Menu, MenuItem, Notification, NotificationResponse, Shortcut, StatusItem};
pub use responsive::{Breakpoint, Restyle, Width};
pub use style::{
    AUTO, Align, Axis, Columns, Direction, Edges, Grid, Justify, Len, Overflow, Position, Sides, Style, Styled, Thumb, Track, fr, pct, px,
};
pub use ui::{Inspect, Ui};

/// The lane a kept scrollbar (`show_scrollbar`) runs in, at the side of its box: a scroll box that
/// keeps its bar pads that side at least this much, so nothing it holds is drawn under the bar. A
/// header over such a box pads its own side as much to stay lined up with it.
pub const SCROLLBAR_LANE: f32 = 2.0 * node::BAR_INSET + node::BAR_WIDTH;
pub use widget::{Dirty, Env, EventCx, Focus, FocusBy, PaintCx, TickCx, Widget, WidgetEvent};

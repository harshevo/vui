//! Showing data: list items, tables, trees, and lasso selection over a grid.

pub(crate) mod item;
mod lasso;
mod table;
mod tree;

pub use item::{Item, ItemWidget, item};
pub use lasso::{Lasso, LassoState, LassoWidget, bounds as lasso_bounds, lasso};
pub use table::{ColWidth, SortDir, TableColumn, TableRow, data_table, data_table_banded, table_column, table_row};
pub use tree::{TreeRow, tree, tree_row};

use vui_core::{CursorIcon, Tone};
use vui_runtime::{Align, Builder, Div, Focus, Radius, Role, Styled, row};

/// A flat, keyboard-reachable action with custom row content.
pub fn action_row<M: Clone + 'static>(name: impl Into<String>, action: M) -> Div<M> {
    row()
        .name(name.into())
        .role(Role::Button)
        .focus_mode(Focus::Keyboard)
        .min_height(28.0)
        .padding_x(8.0)
        .gap(8.0)
        .align_items(Align::Center)
        .rounded(Radius::Control)
        .hover_bg(Tone::Hover)
        .press_bg(Tone::Wash)
        .cursor(CursorIcon::Pointer)
        .on_click(action)
}

//! vui's stock widgets: buttons, switches, checkboxes, sliders, text fields, lists, the sidebar and the
//! rest of what a window is made of, all built on `vui-runtime`.
//!
//! Every widget is a function that returns a builder: `button("Save").primary().on_click(Msg::Save)`.
//! The builders have the whole element vocabulary of `vui-runtime` (size, padding, keys, handlers,
//! accessibility) as well as their own methods. They are controlled: a widget shows the state the app
//! gives it and sends messages for the state the user asks for.
//!
//! The widgets are grouped by what they are for, and every one is re-exported here:
//!
//! | Module | Widgets |
//! | --- | --- |
//! | `buttons` | `button`, `icon_button`, `segmented` |
//! | `controls` | `checkbox`, `radio`, `radio_group`, `toggle`, `slider`, `range_slider` |
//! | `inputs` | `text_field`, `search_field`, `password_field`, `text_area`, `number_input`, `combobox`, `tag_input`, `calendar`, `date_picker`, `time_field`, `color_picker` |
//! | `display` | `icon`, `card`, `badge`, `avatar`, `kbd`, `separator`, `chip`, `image_tile`, `markdown`, `rich_text`, `glow`, `shimmer`, `aurora`, `border_beam`, `spotlight` |
//! | `data` | `item`, `data_table`, `tree`, `lasso` |
//! | `feedback` | `progress`, `spinner`, `alert`, `skeleton`, `empty_state` |
//! | `layout` | `field`, `setting`, `splitter`, `disclosure`, `accordion` |
//! | `media` | `web_view`, `video`, `pdf_view`: native views placed by layout |
//! | `navigation` | `sidebar`, `nav_item`, `list`, `list_row`, `switcher`, `tabs`, `breadcrumbs`, `pagination`, `stepper`, `toolbar`, `carousel` |
//! | `kinetic` | `segments`, `slot`, `scrub`, `hold_button`, `split_button`, `radial_menu`, `tone_chip`, `shake` |
//! | `overlay` | `popover`, `dropdown`, `menu`, `select`, `context_menu`, `dialog`, `toasts`, `command_palette`, `drawer`, `sheet`, `hover_card` |
//! | `liquid` | `liquid_bar`, `liquid_card`, `liquid_lens`, `liquid_button`: floating liquid glass |

mod buttons;
mod controls;
mod data;
mod display;
mod feedback;
mod inputs;
mod kinetic;
mod layout;
pub mod liquid;
pub mod media;
mod navigation;
pub mod overlay;

pub use buttons::*;
pub use controls::*;
pub use data::*;
pub use display::*;
pub use feedback::*;
pub use inputs::*;
pub use kinetic::*;
pub use layout::*;
pub use liquid::{CardSide, SHEET_RADIUS, liquid_bar, liquid_button, liquid_card, liquid_lens, liquid_sheet};
pub use media::{PdfView, Video, WebView, pdf_view, video, web_view};
pub use navigation::*;
pub use overlay::{
    Command, Edge, Popover, Side, command, command_palette, context_menu, drawer, hover_card, sheet, dialog, dialog_actions, dropdown, menu, menu_check, menu_heading, menu_item, menu_separator, panel, popover,
    select, solid_dialog, toast, toasts,
};

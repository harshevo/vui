//! Arranging content: form fields and settings rows, splitters, docking, disclosures and accordions.

mod accordion;
mod dock;
mod drag;
mod form;
mod splitter;

pub use accordion::{accordion, disclosure};
pub use dock::{DockDrag, DockEvent, DockMsg, DockPanel, DockTarget, DockTree, Docking, MIN_PANE, Node as DockNode, Place as DockPlace, SplitAxis, Zone, dock, raised, raised_with_radius, raised_with_surface};
pub use drag::{DragArea, DragAreaWidget, DragSource, DragSourceWidget, drag_area, drag_source};
pub use form::{Control, field, setting};
pub use splitter::{Splitter, SplitterWidget, splitter};

//! Docking: panels arranged in a tree of splits and tab stacks, which the user rearranges by
//! dragging cards.
//!
//! ```text
//! Split(row) ─┬─ Stack [Watchlist]
//!             ├─ Split(column) ─┬─ Stack [Chart · Chart 2]
//!             │                 └─ Stack [Positions · Orders]
//!             └─ Stack [AI]
//! ```
//!
//! [`DockTree`] is the arrangement as data, with the operations a layout needs: activate, close,
//! land a panel at a [`Place`] or move it there, resize. [`Docking`] adds the drag in progress, the
//! lock, undo, the card menu open and the card filling the dock, and turns [`DockMsg`]s into
//! changes. [`dock`] draws it: each stack as a card with one quiet header over the active panel,
//! splitters between the children of a split.
//!
//! ```text
//! ╭ AI ⌄   Plan  History  Scores            ● ⋯ ╮   the title, the panel's own views, its tools,
//! │ …                                            │   and the card's menu: the other panels in the
//! ╰──────────────────────────────────────────────╯   card, the app's items, fill the dock, close
//! ```
//!
//! There are no tabs: a card with one panel shows its name, and one holding several makes its name a
//! menu of them. With [`Docking::titles`] off a card shows no name, only a faint grip to drag it by
//! (and with [`Docking::grip`] off too, nothing at all: the header is the handle), and
//! [`Docking::used`] says which card was pressed last, for the app to name elsewhere.
//! Double-clicking a header fills the dock with that card until it is asked back.
//!
//! A card dragged by its header lands the way a window snaps to the side of a screen, and a soft
//! highlight shows where before it is let go, gliding from one place to the next:
//!
//! ```text
//! ┌──────────────────────────── the dock ─────────────────────────────┐
//! │ ◤ corner ─────────── along the edge: a whole side ─────── corner ◥ │
//! │ ┌────────────────────┐ ┌───────────────────────────────────────┐ │
//! │ │ ╲      top       ╱ │ │                                       │ │
//! │ │   ╲ ┌────────┐ ╱   │ │  over a card, its diagonals cut it    │ │
//! │ │left │  join  │right│ │  into four: the side nearest takes    │ │
//! │ │   ╱ └────────┘ ╲   │ │  half of the card, and the middle     │ │
//! │ │ ╱     bottom     ╲ │ │  joins its panels                     │ │
//! │ └────────────────────┘ └───────────────────────────────────────┘ │
//! └───────────────────────────────────────────────────────────────────┘
//! ```
//!
//! Close to the dock's own edge the panel takes that whole side, a third of the dock; in a corner,
//! the half of the card there toward the corner. The card being dragged fades where it was, and let
//! go over itself it stays. Let go off the dock it is torn off, for the app to open in a window of
//! its own. A panel from outside the dock (a rail, say) is dragged in the same way: it lands where
//! the highlight shows, and let go off the dock it does nothing. Each place keeps to the panel's
//! most ([`DockPanel::max_width`]) and leaves the pane that takes the rest of a split its room.
//!
//! The highlight is exactly the room the panel will have once it lands: the drop is made on a copy
//! of the tree, which is laid out the way the dock lays it out, by vui's own layout, with nothing in
//! the cards. So it counts the cards closing up behind a panel lifted out of its own, a split that
//! gives way when there is too little room, and a panel kept to its most. A half or a third is of
//! the card or the dock as it will be once the panel is lifted out, not as it is under the drag.
//!
//! Like every widget here it is controlled: the app keeps the [`Docking`], passes its messages to
//! [`Docking::update`], and draws what the panels hold. The panel type is the app's own: an id, an
//! enum, anything `Clone + PartialEq`.

mod draw;
mod fit;
mod snap;
mod tree;

#[cfg(test)]
mod tests;

use vui_core::{Edge, Rect};
use vui_runtime::Radius;

pub use draw::{DockPanel, dock, raised, raised_with_radius, raised_with_surface};
pub use tree::{DockTree, Node, SplitAxis, Zone};

/// The smallest a pane may be dragged to, in points.
pub const MIN_PANE: f32 = 96.0;
/// A pane [`DockTree::insert`] puts on an edge starts this big.
const NEW_PANE: f32 = 320.0;
/// Layout changes kept for undo.
const UNDO_DEPTH: usize = 32;
/// A pane's size when it has none.
const DEFAULT_PANE: f32 = 240.0;
/// The space between two cards, which is also the splitter that resizes them.
const GAP: f32 = 8.0;
/// How small a sized pane gets when the dock is too small for it.
const MIN_SIZED: f32 = 160.0;
/// How small the pane that takes the rest gets before the sized ones give way. When those take less
/// than this together, as small as they are: the two halves of a split card stay halves.
const MIN_GROWER: f32 = 240.0;

/// The child of a split that takes what is left: the first sized 0 or without a size, else the last.
fn grower(sizes: &[f32], n: usize) -> usize {
    (0..n).find(|&i| sizes.get(i).is_none_or(|s| *s <= 0.0)).unwrap_or(n.saturating_sub(1))
}

/// The way a split runs that puts something on this side of something else.
fn axis_of(side: Edge) -> SplitAxis {
    match side {
        Edge::Left | Edge::Right => SplitAxis::Row,
        Edge::Top | Edge::Bottom => SplitAxis::Column,
    }
}

/// Whether what goes on this side comes first in its split.
fn leads(side: Edge) -> bool {
    matches!(side, Edge::Left | Edge::Top)
}

/// How long `r` is along a split that runs this way.
fn extent(r: Rect, axis: SplitAxis) -> f32 {
    if axis == SplitAxis::Row { r.w } else { r.h }
}

/// The most a pane may be across and down; `None` is as much as it is given.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
struct Limit {
    w: Option<f32>,
    h: Option<f32>,
}

impl Limit {
    fn along(self, axis: SplitAxis) -> Option<f32> {
        if axis == SplitAxis::Row { self.w } else { self.h }
    }

    /// The panes of a split put together. Along the split they add up, with the gaps, only when
    /// every one has a most (one without takes whatever is left). Across it each pane is as tall
    /// as the split, so the strictest of them holds.
    fn of_split(axis: SplitAxis, parts: &[Limit], gap: f32) -> Limit {
        let along: Option<f32> = parts.iter().map(|l| l.along(axis)).sum::<Option<f32>>().map(|s| s + gap * parts.len().saturating_sub(1) as f32);
        let across = parts.iter().filter_map(|l| if axis == SplitAxis::Row { l.h } else { l.w }).reduce(f32::min);
        if axis == SplitAxis::Row { Limit { w: along, h: across } } else { Limit { w: across, h: along } }
    }

    /// The panels of a card put together: the largest of their mosts, so that switching between
    /// them doesn't move the layout; none if any of them has none.
    fn of_stack(parts: &[Limit]) -> Limit {
        let most = |each: Option<Vec<f32>>| each.and_then(|v| v.into_iter().reduce(f32::max));
        Limit { w: most(parts.iter().map(|l| l.w).collect()), h: most(parts.iter().map(|l| l.h).collect()) }
    }
}

/// Where a dragged panel lands.
#[derive(Clone, Debug, PartialEq)]
pub enum Place<P> {
    /// Among the panels of the card showing this one, shown.
    Join(P),
    /// On `side` of the card showing `target`, `size` points across: the card gives up the room.
    Beside { target: P, side: Edge, size: f32 },
    /// Along the dock's whole `side`, `size` points across.
    Edge { side: Edge, size: f32 },
    /// Where it is: letting go changes nothing.
    Stay,
}

/// Where letting a drag go would land it, and the room it would take there, relative to the dock:
/// what the dock highlights.
#[derive(Clone, Debug, PartialEq)]
pub struct DockTarget<P> {
    pub place: Place<P>,
    pub rect: Rect,
}

/// A panel being dragged, and where it would land.
#[derive(Clone, Debug, PartialEq)]
pub struct DockDrag<P> {
    pub panel: P,
    /// Where letting go would put it; `None` off the dock, where a panel of the dock tears off.
    pub target: Option<DockTarget<P>>,
    /// Where each card is in the window while the drag is on, by the panel it shows: what the drag
    /// aims at. The cards report it themselves ([`DockMsg::Frame`]).
    pub frames: Vec<(P, Rect)>,
    /// Room the dock gains on one side once the panel lands, for an app that shows the dragged
    /// panel beside the dock (a side column) and takes that away when it lands: how many points,
    /// and on which side. The highlight is laid out in the dock as it will be, so it may reach into
    /// that room. The app sets it when the drag starts; none by default.
    pub room: Option<(Edge, f32)>,
}

/// What the dock's controls send.
#[derive(Clone, Debug, PartialEq)]
pub enum DockMsg<P> {
    Activate(P),
    Close(P),
    Resize {
        path: Vec<usize>,
        index: usize,
        by: f32,
    },
    /// A card started moving, or a panel from outside the dock did.
    Drag(P),
    /// The drag is over a place it would land, or (`None`) off the dock.
    Aim(Option<DockTarget<P>>),
    /// While a drag is on, the card showing this panel lies here in the window.
    Frame(P, Rect),
    /// The dragged card was let go.
    Drop,
    /// The card menu of the stack holding this panel opened, or (`None`) closed.
    Menu(Option<P>),
    /// The card holding this panel fills the dock, or (`None`) the layout comes back.
    Zoom(Option<P>),
    /// A press landed somewhere in the card showing this panel: it is the one last used. Sent
    /// beside whatever the press does, and changes nothing else (an open menu stays open).
    Used(P),
}

/// What a change means for the app, beyond the tree: a panel to open in a window of its own, or
/// one closed.
#[derive(Clone, Debug, PartialEq)]
pub enum DockEvent<P> {
    TearOff(P),
    Closed(P),
    /// A panel from outside the dock was dropped into it.
    Inserted(P),
}

/// A dock as an app keeps it: the tree, the drag in progress, the lock and undo.
#[derive(Clone, Debug, PartialEq)]
pub struct Docking<P> {
    pub tree: DockTree<P>,
    pub drag: Option<DockDrag<P>>,
    /// Nothing moves or closes while locked (⌘⇧L in a terminal); tabs still switch.
    pub locked: bool,
    /// The card whose menu is open, by any panel in it.
    pub menu: Option<P>,
    /// The card filling the dock, by any panel in it.
    pub zoom: Option<P>,
    /// The panel showing in the card last pressed: what an app names elsewhere, such as in the
    /// notch, when its cards carry no titles.
    pub used: Option<P>,
    /// Whether each card's header names its panel. Without, a faint grip is what is dragged, and
    /// its tooltip and accessible name say the panel.
    pub titles: bool,
    /// With [`titles`](Self::titles) off, whether the faint grip shows. Without it the header draws
    /// nothing of its own: all of it that holds no control is what is dragged (a double click fills
    /// the dock), named by its tooltip and accessible name, keyed `tab-{title}`; a card holding
    /// several panels keeps a chevron, keyed `panels-{title}`, that opens their menu. On by default.
    pub grip: bool,
    /// Explicit spacing between panes, retained when the layout is locked.
    pub panel_gap: Option<f32>,
    pub panel_radius: Radius,
    undo: Vec<DockTree<P>>,
}

impl<P: Clone + PartialEq> Docking<P> {
    pub fn new(tree: DockTree<P>) -> Docking<P> {
        Docking { tree, drag: None, locked: false, menu: None, zoom: None, used: None, titles: true, grip: true, panel_gap: None, panel_radius: Radius::Card, undo: Vec::new() }
    }

    pub fn gap(&self) -> f32 {
        self.panel_gap.unwrap_or(if self.locked { 0.0 } else { GAP })
    }

    /// Keeps the tree as it is now as one undo step: before the app changes it itself.
    pub fn remember(&mut self) {
        self.keep(self.tree.clone());
    }

    fn keep(&mut self, tree: DockTree<P>) {
        self.undo.push(tree);
        if self.undo.len() > UNDO_DEPTH {
            self.undo.remove(0);
        }
    }

    /// Puts the layout back as it was before the last move, close or resize run.
    pub fn undo(&mut self) -> bool {
        self.undo.pop().map(|t| self.tree = t).is_some()
    }

    /// The panel whose card fills the dock, if it is still in it.
    pub fn zoomed(&self) -> Option<&P> {
        self.zoom.as_ref().filter(|p| self.tree.contains(p))
    }

    pub fn update(&mut self, msg: DockMsg<P>) -> Option<DockEvent<P>> {
        if !matches!(msg, DockMsg::Menu(_) | DockMsg::Aim(_) | DockMsg::Frame(..) | DockMsg::Used(_)) {
            self.menu = None;
        }
        match msg {
            DockMsg::Activate(p) => {
                self.tree.activate(&p);
            }
            DockMsg::Menu(p) => self.menu = p,
            DockMsg::Used(p) => self.used = Some(p),
            DockMsg::Zoom(p) => self.zoom = p.filter(|p| self.tree.contains(p)),
            DockMsg::Close(p) if !self.locked => {
                self.remember();
                self.tree.close(&p);
                if self.zoom.as_ref().is_some_and(|z| !self.tree.contains(z)) {
                    self.zoom = None;
                }
                return Some(DockEvent::Closed(p));
            }
            DockMsg::Resize { path, index, by } if !self.locked => {
                // One undo step per drag: a run of resizes of the same edge replaces its own step.
                self.remember();
                self.tree.resize(&path, index, by);
            }
            DockMsg::Drag(p) if !self.locked => self.drag = Some(DockDrag { panel: p, target: None, frames: Vec::new(), room: None }),
            DockMsg::Aim(target) => {
                if let Some(drag) = &mut self.drag {
                    drag.target = target;
                }
            }
            DockMsg::Frame(p, rect) => {
                if let Some(drag) = &mut self.drag {
                    match drag.frames.iter_mut().find(|(q, _)| *q == p) {
                        Some(frame) => frame.1 = rect,
                        None => drag.frames.push((p, rect)),
                    }
                }
            }
            DockMsg::Drop => {
                let drag = self.drag.take()?;
                let place = drag.target.map(|t| t.place);
                let gap = self.gap();
                if !self.tree.contains(&drag.panel) {
                    // From outside: it lands where the highlight showed, and nowhere does nothing.
                    let place = place.filter(|p| *p != Place::Stay)?;
                    self.remember();
                    self.tree.land_with_gap(drag.panel.clone(), &place, gap);
                    return Some(DockEvent::Inserted(drag.panel));
                }
                let Some(place) = place else { return Some(DockEvent::TearOff(drag.panel)) };
                let before = self.tree.clone();
                if self.tree.relocate_with_gap(&drag.panel, &place, gap) {
                    self.keep(before);
                }
            }
            _ => {}
        }
        None
    }
}

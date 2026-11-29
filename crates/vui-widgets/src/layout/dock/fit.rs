//! Where each card of a tree would be, without drawing it: the tree laid out the way [`dock`] lays
//! it out, by vui's own layout, with nothing in the cards. A drag asks it where a panel would land,
//! so that the highlight is the room the panel has once it has landed.
//!
//! The boxes take their styles from the same functions the dock draws with ([`panes`],
//! [`size_pane`], [`gap`], [`split_box`], [`card_box`]), so the two cannot drift apart. What a card
//! holds never moves it: panes are sized by the split and keep no minimum of their content's.
//!
//! [`dock`]: super::dock

use vui_core::{Point, Rect, Size};
use vui_runtime::layout::{LayoutCache, LayoutNode, NodeLayout, layout_root};
use vui_runtime::{Style, Styled};

use super::draw::{card_box, gap, panes, size_pane, split_box};
use super::{DockTree, Limit, Node};

/// A box of a tree laid out dry: a split, a card, or the gap between two.
struct Dry<P> {
    style: Style,
    children: Vec<Dry<P>>,
    /// For a card, the panels in it, the one shown first.
    card: Option<Vec<P>>,
    cache: LayoutCache,
    layout: NodeLayout,
}

impl<P> Dry<P> {
    fn new(style: Style, children: Vec<Dry<P>>, card: Option<Vec<P>>) -> Dry<P> {
        Dry { style, children, card, cache: LayoutCache::default(), layout: NodeLayout::default() }
    }
}

impl<P> LayoutNode<()> for Dry<P> {
    fn style(&self) -> &Style {
        &self.style
    }

    fn children_mut(&mut self) -> &mut [Dry<P>] {
        &mut self.children
    }

    fn cache(&mut self) -> &mut LayoutCache {
        &mut self.cache
    }

    fn layout_mut(&mut self) -> &mut NodeLayout {
        &mut self.layout
    }
}

/// A style on its own, for the dock's sizing to be given to.
struct Bare(Style);

impl Styled for Bare {
    fn style_mut(&mut self) -> &mut Style {
        &mut self.0
    }
}

fn style_of(mut styled: impl Styled) -> Style {
    *styled.style_mut()
}

/// Where each card of `tree` would be in a dock `area` big, relative to the dock, with the panels
/// it holds (the one shown first). `most` is each panel's most; a `locked` dock draws no gaps.
pub(super) fn cards<P: Clone>(tree: &DockTree<P>, area: Size, locked: bool, most: &impl Fn(&P) -> Limit) -> Vec<(Vec<P>, Rect)> {
    let (inner, _) = dry(&tree.root, locked, most);
    // As the dock draws it: the tree grows to fill a column the size of the dock.
    let inner = Dry { style: style_of(Bare(inner.style).grow(1.0).min_width(0.0).min_height(0.0)), ..inner };
    let mut root = Dry::new(style_of(card_box::<()>()), vec![inner], None);
    layout_root(&mut root, &mut (), area);
    let mut out = Vec::new();
    place(&root, Point::ZERO, &mut out);
    out
}

/// The dry box for `node`, with the most of what it holds.
fn dry<P: Clone>(node: &Node<P>, locked: bool, most: &impl Fn(&P) -> Limit) -> (Dry<P>, Limit) {
    match node {
        Node::Stack { tabs, active } => {
            let limit = Limit::of_stack(&tabs.iter().map(most).collect::<Vec<_>>());
            let mut held = tabs.clone();
            if *active < held.len() {
                let shown = held.remove(*active);
                held.insert(0, shown);
            }
            (Dry::new(style_of(card_box::<()>()), Vec::new(), Some(held)), limit)
        }
        Node::Split { axis, sizes, children } => {
            let drawn: Vec<(Dry<P>, Limit)> = children.iter().map(|c| dry(c, locked, most)).collect();
            let limits: Vec<Limit> = drawn.iter().map(|(_, l)| *l).collect();
            let panes = panes(*axis, sizes, &limits);
            let last = drawn.len().saturating_sub(1);
            let mut parts = Vec::new();
            for (i, (pane, limit)) in drawn.into_iter().enumerate() {
                let style = style_of(size_pane(Bare(pane.style), *axis, &panes, i, limit));
                parts.push(Dry { style, ..pane });
                if i < last {
                    parts.push(Dry::new(style_of(gap::<()>(*axis, locked)), Vec::new(), None));
                }
            }
            (Dry::new(style_of(split_box::<()>(*axis)), parts, None), Limit::of_split(*axis, &limits))
        }
    }
}

/// Adds where each card in `d` lies, `d` lying in a parent at `origin`.
fn place<P: Clone>(d: &Dry<P>, origin: Point, out: &mut Vec<(Vec<P>, Rect)>) {
    if d.style.hidden {
        return;
    }
    let at = Point { x: origin.x + d.layout.origin.x, y: origin.y + d.layout.origin.y };
    if let Some(held) = &d.card {
        out.push((held.clone(), Rect::from_origin_size(at, d.layout.size)));
    }
    for child in &d.children {
        place(child, at, out);
    }
}

//! Where a dragged panel would land, from where the pointer is over the dock: the geometry of
//! snapping, apart from the drawing so that it can be tested on its own.
//!
//! The dock gathers an [`Aim`] as it draws, from the tree, the frames the cards reported and each
//! panel's most, and hands it to the drop area over itself, which asks it on every move of the drag.
//! Three steps answer: the pointer picks a card among the cards as they are now (what the eye
//! sees), and a side of it, its middle or the dock's edge; the room that gives (half the card, a
//! third of the dock) is measured with the panel lifted out of its own card, the cards around closed
//! up behind it; and the highlight is where the panel is in the tree with the drop made, laid out
//! as the dock lays it out ([`super::fit`]). So the highlight is exactly where the panel lands.

use vui_core::{Edge, Point, Rect, rect};

use super::{DockDrag, DockTarget, DockTree, Docking, Limit, MIN_GROWER, MIN_PANE, Node, Place, SplitAxis, axis_of, extent, fit, grower};

/// How far in from the dock's edge a drop lays the panel along the whole side: a strip narrow
/// enough that a card dragged by its header does not start in it.
pub(super) const BAND: f32 = 16.0;
/// How far along that strip from a corner a drop goes into the corner instead.
pub(super) const CORNER: f32 = 96.0;
/// Where the middle of a card starts, as a share of it from each side: a drop there joins it.
pub(super) const MIDDLE: f32 = 0.3;
/// The share of the dock a panel laid along a whole side takes.
const SIDE_SHARE: f32 = 1.0 / 3.0;

/// How a card sits in the split it is directly in.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Fit {
    pub axis: SplitAxis,
    /// It takes what is left of the split.
    pub grows: bool,
    /// What the sized panes beside it take together, along the split.
    pub others: f32,
}

/// A card as a drag sees it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Card<P> {
    /// The panel it shows, which names it.
    pub shown: P,
    /// Every panel in it.
    pub tabs: Vec<P>,
    /// Where it is, in the window.
    pub frame: Rect,
    /// It holds the dragged panel.
    pub own: bool,
    /// It holds the dragged panel and nothing else.
    pub alone: bool,
    pub fit: Option<Fit>,
}

/// The dock's outermost split, for a panel laid along a whole side.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Root {
    pub axis: SplitAxis,
    /// What its child that takes the rest takes.
    pub rest: f32,
    /// What its sized children take together.
    pub others: f32,
}

/// The cards once the dragged panel is lifted out of its own, closed up behind it, and the dock's
/// outermost split then.
struct Lifted<P> {
    cards: Vec<Card<P>>,
    root: Option<Root>,
}

/// What a drag over the dock needs to say where it would land, gathered as the dock is drawn.
#[derive(Clone, Debug)]
pub(super) struct Aim<P> {
    /// The cards as they are now, where the pointer finds them.
    pub cards: Vec<Card<P>>,
    /// The dragged panel's most across and down.
    pub most: Limit,
    /// The dragged panel.
    panel: P,
    /// The arrangement the drop would change.
    tree: DockTree<P>,
    /// Each panel's most, as the dock was drawn.
    mosts: Vec<(P, Limit)>,
    /// Room the dock gains on a side once the panel lands ([`DockDrag::room`]).
    room: Option<(Edge, f32)>,
    gap: f32,
    /// Nothing a drop here would change: one card fills the dock, or it holds only the dragged panel.
    pub still: bool,
    /// The dock holds nothing: the panel would fill it.
    pub empty: bool,
}

impl<P: Clone + PartialEq> Aim<P> {
    /// `most` is the dragged panel's; `mosts` every panel's in the dock.
    pub fn new(d: &Docking<P>, drag: &DockDrag<P>, most: Limit, mosts: Vec<(P, Limit)>) -> Aim<P> {
        let mut cards = Vec::new();
        gather(&d.tree.root, None, &drag.panel, &drag.frames, &mut cards);
        let panels = d.tree.panels();
        Aim { cards, most, panel: drag.panel.clone(), tree: d.tree.clone(), mosts, room: drag.room, gap: d.gap(), still: d.zoomed().is_some() || panels == [&drag.panel], empty: panels.is_empty() }
    }

    /// What letting go at `at` would do, the dock lying at `area`, both in the window; the target's
    /// rectangle is relative to the dock. `None` off the dock, or before the cards have said where
    /// they are.
    pub fn at(&self, at: Point, area: Rect) -> Option<DockTarget<P>> {
        if !area.contains(at) {
            return None;
        }
        let target = self.target(at, area)?;
        Some(DockTarget { rect: rect(target.rect.x - area.x, target.rect.y - area.y, target.rect.w, target.rect.h), ..target })
    }

    /// As [`at`](Self::at), the rectangle in the window.
    fn target(&self, at: Point, area: Rect) -> Option<DockTarget<P>> {
        let whole = self.grown(area);
        if self.empty {
            return Some(DockTarget { place: Place::Edge { side: Edge::Left, size: whole.w }, rect: whole });
        }
        if self.cards.is_empty() {
            return None;
        }
        if self.still {
            return Some(DockTarget { place: Place::Stay, rect: area });
        }
        let lifted = self.lifted(whole);
        let target = self.pick(at, area, whole, &lifted)?;
        if target.place == Place::Stay {
            return Some(target);
        }
        // Where it is once it has landed; if that cannot be laid out, the room the place promised.
        let rect = self.landed(&target.place, whole).unwrap_or(target.rect);
        Some(DockTarget { rect, ..target })
    }

    /// The place under `at`, with the room it promises: a card's side, its middle, or the dock's
    /// edge or corner.
    fn pick(&self, at: Point, area: Rect, whole: Rect, lifted: &Lifted<P>) -> Option<DockTarget<P>> {
        // How near the pointer is to the dock's sides, the nearer of each pair.
        let (left, right, top, bottom) = (at.x - area.x, area.right() - at.x, at.y - area.y, area.bottom() - at.y);
        let (h, dh) = if left <= right { (Edge::Left, left) } else { (Edge::Right, right) };
        let (v, dv) = if top <= bottom { (Edge::Top, top) } else { (Edge::Bottom, bottom) };
        if dh.min(dv) < BAND {
            if (dh < BAND && dv < CORNER) || (dv < BAND && dh < CORNER) {
                // A corner: the card in it gives up the half toward it, across the dock's main split
                // (a dock of columns splits that column, one of rows that row).
                let corner = Point { x: if h == Edge::Left { area.x } else { area.right() }, y: if v == Edge::Top { area.y } else { area.bottom() } };
                let card = self.nearest(corner)?;
                if card.alone {
                    return Some(stay(card));
                }
                let side = match lifted.root.map(|r| r.axis) {
                    Some(SplitAxis::Row) => v,
                    Some(SplitAxis::Column) => h,
                    None if whole.w >= whole.h => h,
                    None => v,
                };
                return Some(self.beside(card, side, lifted));
            }
            return Some(self.along(if dh <= dv { h } else { v }, whole, lifted));
        }
        let card = self.nearest(at)?;
        if card.alone {
            return Some(stay(card));
        }
        let f = card.frame;
        let (u, w) = ((at.x - f.x) / f.w.max(1.0), (at.y - f.y) / f.h.max(1.0));
        let middle = |t: f32| (MIDDLE..=1.0 - MIDDLE).contains(&t);
        if middle(u) && middle(w) {
            let place = if card.own { Place::Stay } else { Place::Join(card.shown.clone()) };
            return Some(DockTarget { place, rect: f });
        }
        // The card's diagonals cut it into four: the side the pointer is nearest, for its shape.
        let side = [(u, Edge::Left), (1.0 - u, Edge::Right), (w, Edge::Top), (1.0 - w, Edge::Bottom)].into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, s)| s)?;
        Some(self.beside(card, side, lifted))
    }

    /// The card under `p`, or the nearest across a gap.
    fn nearest(&self, p: Point) -> Option<&Card<P>> {
        let off = |r: Rect| p.distance(r.clamp_point(p));
        self.cards.iter().min_by(|a, b| off(a.frame).total_cmp(&off(b.frame)))
    }

    /// The panel on `side` of `card`, taking half of what the card is once the panel is lifted out:
    /// no more than its most, and leaving a card that takes the rest of its split the room that
    /// split promises it.
    fn beside(&self, card: &Card<P>, side: Edge, lifted: &Lifted<P>) -> DockTarget<P> {
        // The card as it will be: found by a panel in it other than the dragged one.
        let after = lifted.cards.iter().find(|l| card.tabs.iter().any(|t| *t != self.panel && l.tabs.contains(t))).unwrap_or(card);
        let axis = axis_of(side);
        let long = extent(after.frame, axis);
        let half = (long - self.gap) / 2.0;
        let mut size = half.min(self.most.along(axis).unwrap_or(f32::INFINITY));
        if let Some(fit) = after.fit.filter(|f| f.axis == axis && f.grows) {
            size = size.min(room(long, fit.others, self.gap));
        }
        let size = size.max(MIN_PANE.min(half)).max(1.0);
        DockTarget { place: Place::Beside { target: card.shown.clone(), side, size }, rect: part(after.frame, side, size, self.most) }
    }

    /// The panel along the whole of the dock's `side`, a third of the dock as it will be: no more
    /// than its most, and leaving the pane that takes the rest of the dock its room.
    fn along(&self, side: Edge, whole: Rect, lifted: &Lifted<P>) -> DockTarget<P> {
        let axis = axis_of(side);
        let third = extent(whole, axis) * SIDE_SHARE;
        let mut size = third.min(self.most.along(axis).unwrap_or(f32::INFINITY));
        if let Some(root) = lifted.root.filter(|r| r.axis == axis) {
            size = size.min(room(root.rest, root.others, self.gap));
        }
        let size = size.max(MIN_PANE.min(third)).max(1.0);
        DockTarget { place: Place::Edge { side, size }, rect: part(whole, side, size, self.most) }
    }

    /// The dock as it will be once the panel lands: `area` with the room it gains.
    fn grown(&self, area: Rect) -> Rect {
        match self.room {
            Some((Edge::Left, r)) => rect(area.x - r, area.y, area.w + r, area.h),
            Some((Edge::Right, r)) => rect(area.x, area.y, area.w + r, area.h),
            Some((Edge::Top, r)) => rect(area.x, area.y - r, area.w, area.h + r),
            Some((Edge::Bottom, r)) => rect(area.x, area.y, area.w, area.h + r),
            None => area,
        }
    }

    fn most_of(&self, p: &P) -> Limit {
        if *p == self.panel {
            return self.most;
        }
        self.mosts.iter().find(|(q, _)| q == p).map_or(Limit::default(), |(_, l)| *l)
    }

    /// Where `tree`'s cards lie in a dock at `whole`, in the window, by the panel each shows.
    fn frames(&self, tree: &DockTree<P>, whole: Rect) -> Vec<(Vec<P>, Rect)> {
        fit::cards(tree, whole.size(), self.gap, &|p| self.most_of(p)).into_iter().map(|(held, r)| (held, rect(r.x + whole.x, r.y + whole.y, r.w, r.h))).collect()
    }

    /// The cards with the dragged panel lifted out of its own, in a dock at `whole`.
    fn lifted(&self, whole: Rect) -> Lifted<P> {
        let mut tree = self.tree.clone();
        tree.close(&self.panel);
        let frames: Vec<(P, Rect)> = self.frames(&tree, whole).into_iter().filter_map(|(held, r)| Some((held.first()?.clone(), r))).collect();
        let mut cards = Vec::new();
        gather(&tree.root, None, &self.panel, &frames, &mut cards);
        Lifted { cards, root: root(&tree.root, &frames) }
    }

    /// Where the panel is once it has landed at `place`, in a dock at `whole`: `None` if the drop
    /// would change nothing.
    fn landed(&self, place: &Place<P>, whole: Rect) -> Option<Rect> {
        let mut tree = self.tree.clone();
        if tree.contains(&self.panel) {
            if !tree.relocate_with_gap(&self.panel, place, self.gap) {
                return None;
            }
        } else {
            tree.land_with_gap(self.panel.clone(), place, self.gap);
        }
        self.frames(&tree, whole).into_iter().find(|(held, _)| held.first() == Some(&self.panel)).map(|(_, r)| r)
    }
}

/// Letting go over its own card: it stays.
fn stay<P: Clone>(card: &Card<P>) -> DockTarget<P> {
    DockTarget { place: Place::Stay, rect: card.frame }
}

/// The most a new pane may take beside the pane `long` points along that takes the rest of its
/// split, the sized panes there taking `others`: what leaves that pane its minimum ([`MIN_GROWER`],
/// or as much as the sized panes take, with the new one, if that is less).
fn room(long: f32, others: f32, gap: f32) -> f32 {
    let wide = long - gap - MIN_GROWER;
    if others + wide >= MIN_GROWER { wide } else { (long - gap - others) / 2.0 }
}

/// The part of `r` a pane `size` points across on `side` takes, across no more than its most.
fn part(r: Rect, side: Edge, size: f32, most: Limit) -> Rect {
    let size = size.min(extent(r, axis_of(side)));
    let (w, h) = (most.w.map_or(r.w, |m| r.w.min(m)), most.h.map_or(r.h, |m| r.h.min(m)));
    match side {
        Edge::Left => rect(r.x, r.y, size, h),
        Edge::Right => rect(r.right() - size, r.y, size, h),
        Edge::Top => rect(r.x, r.y, w, size),
        Edge::Bottom => rect(r.x, r.bottom() - size, w, size),
    }
}

/// The cards of `node`, each with the frame `frames` gives the panel it shows, how it sits in its
/// split, and whether it holds `dragged`. A card without a frame is left out.
fn gather<P: Clone + PartialEq>(node: &Node<P>, fit: Option<Fit>, dragged: &P, frames: &[(P, Rect)], out: &mut Vec<Card<P>>) {
    match node {
        Node::Stack { tabs, active } => {
            let Some(shown) = tabs.get(*active) else { return };
            let Some(&(_, frame)) = frames.iter().find(|(p, _)| p == shown) else { return };
            let own = tabs.contains(dragged);
            out.push(Card { shown: shown.clone(), tabs: tabs.clone(), frame, own, alone: own && tabs.len() == 1, fit });
        }
        Node::Split { axis, sizes, children } => {
            let g = grower(sizes, children.len());
            let extents: Vec<f32> = children.iter().map(|c| bounds(c, frames).map_or(0.0, |r| extent(r, *axis))).collect();
            for (i, child) in children.iter().enumerate() {
                let others = extents.iter().enumerate().filter(|&(j, _)| j != g && j != i).map(|(_, e)| e).sum();
                gather(child, Some(Fit { axis: *axis, grows: i == g, others }), dragged, frames, out);
            }
        }
    }
}

/// The dock's outermost split, measured by `frames`.
fn root<P: PartialEq>(node: &Node<P>, frames: &[(P, Rect)]) -> Option<Root> {
    let Node::Split { axis, sizes, children } = node else { return None };
    let g = grower(sizes, children.len());
    let extents: Vec<f32> = children.iter().map(|c| bounds(c, frames).map_or(0.0, |r| extent(r, *axis))).collect();
    let others = extents.iter().enumerate().filter(|&(j, _)| j != g).map(|(_, e)| e).sum();
    Some(Root { axis: *axis, rest: extents.get(g).copied().unwrap_or(0.0), others })
}

/// Where the cards of `node` lie together.
fn bounds<P: PartialEq>(node: &Node<P>, frames: &[(P, Rect)]) -> Option<Rect> {
    match node {
        Node::Stack { tabs, active } => {
            let shown = tabs.get(*active)?;
            frames.iter().find(|(p, _)| p == shown).map(|(_, r)| *r)
        }
        Node::Split { children, .. } => children.iter().filter_map(|c| bounds(c, frames)).reduce(Rect::union),
    }
}

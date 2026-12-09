//! The arrangement as data: splits and stacks, and what can be done to them.

use vui_core::Edge;

use super::{DEFAULT_PANE, GAP, MIN_PANE, NEW_PANE, Place, axis_of, grower, leads};

/// Which way a split lays out its children.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SplitAxis {
    /// Side by side.
    Row,
    /// One above another.
    Column,
}

/// Where [`DockTree::insert`] and [`DockTree::move_panel`] put a panel on a stack.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Among the stack's tabs.
    Center,
    Left,
    Right,
    Top,
    Bottom,
}

/// One node of the tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Node<P> {
    /// Children side by side or stacked. `sizes` holds each child's size in points; one child takes
    /// what is left instead, so a window can grow without the layout knowing its size: the first whose
    /// size is 0 or missing, else the last.
    Split { axis: SplitAxis, sizes: Vec<f32>, children: Vec<Node<P>> },
    /// Tabs, one of them shown.
    Stack { tabs: Vec<P>, active: usize },
}

impl<P: Clone + PartialEq> Node<P> {
    pub fn stack(tabs: Vec<P>) -> Node<P> {
        Node::Stack { tabs, active: 0 }
    }

    /// Children side by side, `sizes` points wide; the one sized 0 (or the first without a size)
    /// takes the rest.
    pub fn row(children: Vec<Node<P>>, sizes: Vec<f32>) -> Node<P> {
        Node::Split { axis: SplitAxis::Row, sizes, children }
    }

    pub fn column(children: Vec<Node<P>>, sizes: Vec<f32>) -> Node<P> {
        Node::Split { axis: SplitAxis::Column, sizes, children }
    }

    fn panels<'a>(&'a self, out: &mut Vec<&'a P>) {
        match self {
            Node::Stack { tabs, .. } => out.extend(tabs.iter()),
            Node::Split { children, .. } => children.iter().for_each(|c| c.panels(out)),
        }
    }

    fn shown<'a>(&'a self, out: &mut Vec<&'a P>) {
        match self {
            Node::Stack { tabs, active } => out.extend(tabs.get(*active)),
            Node::Split { children, .. } => children.iter().for_each(|c| c.shown(out)),
        }
    }

    /// The path to the stack holding `p`.
    fn find(&self, p: &P, path: &mut Vec<usize>) -> bool {
        match self {
            Node::Stack { tabs, .. } => tabs.contains(p),
            Node::Split { children, .. } => children.iter().enumerate().any(|(i, c)| {
                path.push(i);
                let found = c.find(p, path);
                if !found {
                    path.pop();
                }
                found
            }),
        }
    }

    fn at_mut(&mut self, path: &[usize]) -> &mut Node<P> {
        match (path.split_first(), self) {
            (None, node) => node,
            (Some((i, rest)), Node::Split { children, .. }) => children[*i].at_mut(rest),
            (Some(_), node) => node,
        }
    }

    pub(super) fn at(&self, path: &[usize]) -> &Node<P> {
        match (path.split_first(), self) {
            (None, node) => node,
            (Some((i, rest)), Node::Split { children, .. }) => children[*i].at(rest),
            (Some(_), node) => node,
        }
    }

    /// Drops empty stacks and splits with one child, and joins a split into its parent when they
    /// lie the same way. Every split comes out with a size for each child and one grower, sized 0.
    fn tidy(&mut self) {
        if let Node::Split { axis, sizes, children } = self {
            children.iter_mut().for_each(Node::tidy);
            let g = grower(sizes, children.len());
            // Each child with its size, None for the one that grows.
            let mut kept: Vec<(Node<P>, Option<f32>)> = Vec::new();
            for (i, child) in std::mem::take(children).into_iter().enumerate() {
                let size = (i != g).then(|| sizes.get(i).copied().filter(|s| *s > 0.0).unwrap_or(DEFAULT_PANE));
                match child {
                    Node::Stack { tabs, .. } if tabs.is_empty() => {}
                    Node::Split { axis: a, sizes: inner, children: grand } if a == *axis => {
                        // The inner split's sizes stand. Its grower grows here too, or, if this
                        // child had a size, takes what of it the others leave.
                        let ig = grower(&inner, grand.len());
                        let used: f32 = inner.iter().enumerate().filter(|(j, _)| *j != ig).map(|(_, s)| *s).sum();
                        for (j, c) in grand.into_iter().enumerate() {
                            let s = if j == ig { size.map(|s| (s - used).max(MIN_PANE)) } else { Some(inner.get(j).copied().unwrap_or(DEFAULT_PANE)) };
                            kept.push((c, s));
                        }
                    }
                    other => kept.push((other, size)),
                }
            }
            // Exactly one grows: the first left without a size, or the last.
            let first = kept.iter().position(|(_, s)| s.is_none()).unwrap_or(kept.len().saturating_sub(1));
            *sizes = kept.iter().enumerate().map(|(i, (_, s))| if i == first { 0.0 } else { s.unwrap_or(DEFAULT_PANE) }).collect();
            *children = kept.into_iter().map(|(c, _)| c).collect();
            if children.len() == 1 {
                *self = children.pop().expect("one child");
            } else if children.is_empty() {
                *self = Node::stack(Vec::new());
            }
        }
    }
}

/// A split of a new pane `size` points across on `side` and an old one that takes the rest.
fn pair<P>(new: Node<P>, old: Node<P>, side: Edge, size: f32) -> Node<P> {
    let (children, sizes) = if leads(side) { (vec![new, old], vec![size, 0.0]) } else { (vec![old, new], vec![0.0, size]) };
    Node::Split { axis: axis_of(side), sizes, children }
}

/// An arrangement of panels.
#[derive(Clone, Debug, PartialEq)]
pub struct DockTree<P> {
    pub root: Node<P>,
}

impl<P: Clone + PartialEq> DockTree<P> {
    pub fn new(root: Node<P>) -> DockTree<P> {
        let mut tree = DockTree { root };
        tree.root.tidy();
        tree
    }

    /// Every panel in it, in order.
    pub fn panels(&self) -> Vec<&P> {
        let mut out = Vec::new();
        self.root.panels(&mut out);
        out
    }

    /// The panels on screen: each stack's active tab.
    pub fn shown(&self) -> Vec<&P> {
        let mut out = Vec::new();
        self.root.shown(&mut out);
        out
    }

    pub fn contains(&self, p: &P) -> bool {
        self.root.find(p, &mut Vec::new())
    }

    pub(super) fn path_of(&self, p: &P) -> Option<Vec<usize>> {
        let mut path = Vec::new();
        self.root.find(p, &mut path).then_some(path)
    }

    /// Shows `p` in its stack.
    pub fn activate(&mut self, p: &P) -> bool {
        let Some(path) = self.path_of(p) else { return false };
        if let Node::Stack { tabs, active } = self.root.at_mut(&path) {
            *active = tabs.iter().position(|t| t == p).unwrap_or(0);
        }
        true
    }

    /// Takes `p` out; an emptied stack goes, and the splits around it close up.
    pub fn close(&mut self, p: &P) -> bool {
        let Some(path) = self.path_of(p) else { return false };
        if let Node::Stack { tabs, active } = self.root.at_mut(&path) {
            let at = tabs.iter().position(|t| t == p).unwrap_or(0);
            tabs.remove(at);
            if *active >= tabs.len() || *active > at {
                *active = active.saturating_sub(1);
            }
        }
        self.root.tidy();
        true
    }

    /// Puts `p` (not in the tree yet) beside or among the tabs of the stack holding `target`, a new
    /// pane starting at a third of a typical window. A missing target puts it beside everything, at
    /// the right. For where a drag lands, see [`land`](Self::land).
    pub fn insert(&mut self, p: P, target: &P, zone: Zone) {
        let Some(path) = self.path_of(target) else {
            let root = std::mem::replace(&mut self.root, Node::stack(Vec::new()));
            self.root = Node::row(vec![root, Node::stack(vec![p])], vec![0.0, NEW_PANE]);
            self.root.tidy();
            return;
        };
        let node = self.root.at_mut(&path);
        match zone {
            Zone::Center => {
                if let Node::Stack { tabs, active } = node {
                    tabs.push(p);
                    *active = tabs.len() - 1;
                }
            }
            edge => {
                let side = match edge {
                    Zone::Left => Edge::Left,
                    Zone::Right => Edge::Right,
                    Zone::Top => Edge::Top,
                    _ => Edge::Bottom,
                };
                let old = std::mem::replace(node, Node::stack(Vec::new()));
                *node = pair(Node::stack(vec![p]), old, side, NEW_PANE);
            }
        }
        self.root.tidy();
    }

    /// Moves `p` beside or among the tabs of `target`'s stack. Nothing happens if either is missing
    /// or `p` is the only tab of the stack it would split.
    pub fn move_panel(&mut self, p: &P, target: &P, zone: Zone) -> bool {
        if !self.contains(p) || !self.contains(target) || (p == target && zone == Zone::Center) {
            return false;
        }
        if p == target {
            // Splitting a panel off its own stack: only if it has company there.
            let path = self.path_of(p).expect("contains");
            if matches!(self.root.at(&path), Node::Stack { tabs, .. } if tabs.len() < 2) {
                return false;
            }
            let other = match self.root.at(&path) {
                Node::Stack { tabs, .. } => tabs.iter().find(|t| *t != p).cloned(),
                Node::Split { .. } => None,
            };
            let Some(other) = other else { return false };
            self.close(p);
            self.insert(p.clone(), &other, zone);
            return true;
        }
        self.close(p);
        self.insert(p.clone(), target, zone);
        true
    }

    /// Puts `p`, not in the tree yet, where a drag would land it: among the panels of a card, on a
    /// side of one, or along a whole side of the dock. A card that is gone puts it along the right
    /// side; into an empty tree it goes alone, whatever the place; [`Place::Stay`] leaves it out.
    pub fn land(&mut self, p: P, place: &Place<P>) {
        self.land_with_gap(p, place, GAP);
    }

    pub(super) fn land_with_gap(&mut self, p: P, place: &Place<P>, gap: f32) {
        if matches!(place, Place::Stay) {
            return;
        }
        if self.panels().is_empty() {
            self.root = Node::stack(vec![p]);
            return;
        }
        match place {
            Place::Join(target) => match self.path_of(target) {
                Some(path) => {
                    if let Node::Stack { tabs, active } = self.root.at_mut(&path) {
                        tabs.push(p);
                        *active = tabs.len() - 1;
                    }
                }
                None => self.along(p, Edge::Right, NEW_PANE),
            },
            Place::Beside { target, side, size } => self.beside(p, target, *side, size.max(1.0), gap),
            Place::Edge { side, size } => self.along(p, *side, size.max(1.0)),
            Place::Stay => {}
        }
        self.root.tidy();
    }

    /// Moves `p` to `place`, as a drag that lands there does. A place on `p`'s own card leaves the
    /// card with its other panels and splits `p` off it. Nothing happens if `p` is missing, the place
    /// is where it already is ([`Place::Stay`], or joining its own card), or it would split a card
    /// it is alone in.
    pub fn relocate(&mut self, p: &P, place: &Place<P>) -> bool {
        self.relocate_with_gap(p, place, GAP)
    }

    pub(super) fn relocate_with_gap(&mut self, p: &P, place: &Place<P>, gap: f32) -> bool {
        let Some(path) = self.path_of(p) else { return false };
        let Node::Stack { tabs, .. } = self.root.at(&path) else { return false };
        let place = match place {
            Place::Stay => return false,
            Place::Join(t) if tabs.contains(t) => return false,
            // Its own card stays, with its other panels: name it by one of them.
            Place::Beside { target, side, size } if tabs.contains(target) => match tabs.iter().find(|t| *t != p) {
                Some(other) => Place::Beside { target: other.clone(), side: *side, size: *size },
                None => return false,
            },
            place => place.clone(),
        };
        self.close(p);
        self.land_with_gap(p.clone(), &place, gap);
        true
    }

    /// Puts `p` on `side` of the stack holding `target`, `size` points across. In a split that runs
    /// that way it becomes a sibling, and a sized stack gives up the room and the gap, so what is
    /// around stays where it was; otherwise the stack becomes a split of the two, the new pane
    /// sized and the old one taking the rest.
    fn beside(&mut self, p: P, target: &P, side: Edge, size: f32, gap: f32) {
        let Some(path) = self.path_of(target) else { return self.along(p, side, size) };
        let new = Node::stack(vec![p]);
        if let Some((&i, parent)) = path.split_last()
            && let Node::Split { axis, sizes, children } = self.root.at_mut(parent)
            && *axis == axis_of(side)
        {
            let g = grower(sizes, children.len());
            sizes.resize(children.len(), DEFAULT_PANE);
            sizes[g] = 0.0;
            if i != g {
                sizes[i] = (sizes[i] - size - gap).max(MIN_PANE);
            }
            let at = if leads(side) { i } else { i + 1 };
            children.insert(at, new);
            sizes.insert(at, size);
            return;
        }
        let node = self.root.at_mut(&path);
        let old = std::mem::replace(node, Node::stack(Vec::new()));
        *node = pair(new, old, side, size);
    }

    /// Lays `p` along the whole of the dock's `side`, `size` points across.
    fn along(&mut self, p: P, side: Edge, size: f32) {
        let new = Node::stack(vec![p]);
        match &mut self.root {
            Node::Split { axis, sizes, children } if *axis == axis_of(side) => {
                let g = grower(sizes, children.len());
                sizes.resize(children.len(), DEFAULT_PANE);
                sizes[g] = 0.0;
                let at = if leads(side) { 0 } else { children.len() };
                children.insert(at, new);
                sizes.insert(at, size);
            }
            root => {
                let old = std::mem::replace(root, Node::stack(Vec::new()));
                *root = pair(new, old, side, size);
            }
        }
    }

    /// Moves the edge after child `index` of the split at `path` by `by` points, keeping every pane
    /// at least [`MIN_PANE`].
    pub fn resize(&mut self, path: &[usize], index: usize, by: f32) {
        if let Node::Split { sizes, children, .. } = self.root.at_mut(path) {
            let n = children.len();
            let g = grower(sizes, n);
            sizes.resize(n, DEFAULT_PANE);
            sizes[g] = 0.0;
            // Before the grower the edge moves the pane before it; after, the pane after it.
            let (i, by) = if index < g { (index, by) } else { (index + 1, -by) };
            if let Some(size) = sizes.get_mut(i).filter(|_| i != g) {
                *size = (*size + by).max(MIN_PANE);
            }
        }
    }
}

//! Drawing a dock: the cards, the splitters between them, and, while a panel is dragged, the drop
//! area over them with its highlight.

use vui_core::{CursorIcon, Fill, Shadow, Spring, Tone};
use vui_icons::set as icon_set;
use vui_runtime::{Align, Builder, Div, Element, IntoElement, Overflow, Parent, Radius, Styled, column, div, row, small};

use super::snap::Aim;
use super::{DEFAULT_PANE, DockDrag, DockMsg, Docking, Limit, MIN_GROWER, MIN_PANE, MIN_SIZED, Node, Place, SplitAxis, grower};
use crate::layout::drag::{drag_area, drag_source};
use crate::layout::{Splitter, splitter};
use crate::{icon_button, lift};

/// What the app draws for one panel: its title and its content. The shown panel's title in its
/// card's header is keyed `tab-{title}`, the card `card-{title}` and its menu button
/// `menu-{title}`. While a drag is on, the area over the dock that follows it is keyed `dock-drop`,
/// and the highlight in it of where the panel would land `dock-preview`.
pub struct DockPanel<M: 'static> {
    pub title: String,
    pub body: Element<M>,
    /// Controls at the right of the header while the panel is shown: a picker of its own.
    pub tools: Option<Element<M>>,
    /// The panel's own views, beside its title in the header while it is shown.
    pub views: Option<Element<M>>,
    /// The app's items in the card's menu while the panel is shown, above fill and close.
    pub menu: Vec<Element<M>>,
    /// The widest and tallest the panel's card is drawn, past which it looks stretched. The card
    /// holding it, and the split around that card, are kept to it; dragging an edge stops there,
    /// and so does the room a drag gives it.
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
    /// Optional surface fills at rest and when focused.
    pub surface: Option<(Fill, Fill)>,
}

impl<M: 'static> DockPanel<M> {
    pub fn new(title: impl Into<String>, body: impl IntoElement<M>) -> DockPanel<M> {
        DockPanel { title: title.into(), body: body.into_element(), tools: None, views: None, menu: Vec::new(), max_width: None, max_height: None, surface: None }
    }

    /// The widest the panel's card gets.
    pub fn max_width(mut self, w: f32) -> Self {
        self.max_width = Some(w);
        self
    }

    /// The tallest the panel's card gets.
    pub fn max_height(mut self, h: f32) -> Self {
        self.max_height = Some(h);
        self
    }

    pub fn tools(mut self, tools: impl IntoElement<M>) -> Self {
        self.tools = Some(tools.into_element());
        self
    }

    pub fn views(mut self, views: impl IntoElement<M>) -> Self {
        self.views = Some(views.into_element());
        self
    }

    pub fn menu(mut self, items: Vec<Element<M>>) -> Self {
        self.menu = items;
        self
    }

    pub fn surface(mut self, rest: Fill, focused: Fill) -> Self {
        self.surface = Some((rest, focused));
        self
    }
}

/// How much of itself the card being dragged keeps where it was.
const LIFTED: f32 = 0.45;
/// How strongly the highlight of where a drag lands is tinted, and how strongly it is edged.
const PREVIEW_FILL: f32 = 0.16;
const PREVIEW_EDGE: f32 = 0.8;

/// Draws a dock. `panel` draws each panel on show (and names the hidden ones' tabs); `on` wraps
/// the dock's messages in the app's.
pub fn dock<P, M>(docking: &Docking<P>, panel: impl Fn(&P, bool) -> DockPanel<M>, on: impl Fn(DockMsg<P>) -> M + Clone + 'static) -> Div<M>
where
    P: Clone + PartialEq + 'static,
    M: Clone + 'static,
{
    let mut mosts = Vec::new();
    // A card filling the dock is drawn alone, as the stack it is in.
    let zoomed = docking.zoomed().and_then(|z| match docking.tree.root.at(&docking.tree.path_of(z)?) {
        Node::Stack { tabs, active } => Some(stack(tabs, *active, docking, &panel, &on, &mut mosts).0),
        Node::Split { .. } => None,
    });
    let layout = zoomed.unwrap_or_else(|| node(&docking.tree.root, docking, &panel, &on, &mut Vec::new(), &mut mosts).0);
    let drop = docking.drag.as_ref().map(|drag| drop_area(docking, drag, &panel, &on, mosts));
    card_box().children((layout.grow(1.0).min_width(0.0).min_height(0.0), drop))
}

/// Over the whole dock while a panel is dragged: it follows the pointer, tells the app where
/// letting go there would land the panel, and highlights it. The highlight is one element that
/// glides from place to place, fading in where there was none. `mosts` is each panel's most, as
/// the dock was drawn.
fn drop_area<P, M>(d: &Docking<P>, drag: &DockDrag<P>, panel: &impl Fn(&P, bool) -> DockPanel<M>, on: &(impl Fn(DockMsg<P>) -> M + Clone + 'static), mosts: Vec<(P, Limit)>) -> Element<M>
where
    P: Clone + PartialEq + 'static,
    M: Clone + 'static,
{
    let most = match mosts.iter().find(|(p, _)| *p == drag.panel) {
        Some((_, most)) => *most,
        None => {
            let dragged = panel(&drag.panel, false);
            Limit { w: dragged.max_width, h: dragged.max_height }
        }
    };
    let aim = Aim::new(d, drag, most, mosts);
    let preview = drag.target.as_ref().filter(|t| t.place != Place::Stay).map(|t| {
        let preview = div()
            .key("dock-preview")
            .absolute()
            .left(t.rect.x)
            .top(t.rect.y)
            .width(t.rect.w)
            .height(t.rect.h)
            .rounded(d.panel_radius)
            .bg(Fill::Tone(Tone::Accent, PREVIEW_FILL))
            .border(1.5, Fill::Tone(Tone::Accent, PREVIEW_EDGE))
            .pointer_events(false)
            .transition(Spring::SNAPPY)
            .appear()
            .disappear();
        // Reaching into room the dock is yet to get, it is drawn over what is there now.
        if drag.room.is_some() { preview.float() } else { preview }
    });
    let on = on.clone();
    drag_area(drag.target.clone(), move |at, area| aim.at(at, area), move |target| on(DockMsg::Aim(target)))
        .key("dock-drop")
        .absolute()
        .top(0.0)
        .left(0.0)
        .right(0.0)
        .bottom(0.0)
        .children(preview)
        .into_element()
}

/// Draws `n`, with the most of what it holds. Each panel's own most goes into `mosts` on the way,
/// for a drag to lay out trees the dock might become.
fn node<P, M>(
    n: &Node<P>,
    d: &Docking<P>,
    panel: &impl Fn(&P, bool) -> DockPanel<M>,
    on: &(impl Fn(DockMsg<P>) -> M + Clone + 'static),
    path: &mut Vec<usize>,
    mosts: &mut Vec<(P, Limit)>,
) -> (Div<M>, Limit)
where
    P: Clone + PartialEq + 'static,
    M: Clone + 'static,
{
    match n {
        Node::Stack { tabs, active } => stack(tabs, *active, d, panel, on, mosts),
        Node::Split { axis, sizes, children } => {
            let last = children.len().saturating_sub(1);
            let mut drawn: Vec<(Div<M>, Limit)> = Vec::new();
            for (i, child) in children.iter().enumerate() {
                path.push(i);
                drawn.push(node(child, d, panel, on, path, mosts));
                path.pop();
            }
            let limits: Vec<Limit> = drawn.iter().map(|(_, l)| *l).collect();
            let panes = panes(*axis, sizes, &limits);
            let g = panes.grower;
            let mut parts: Vec<Element<M>> = Vec::new();
            for (i, (pane, limit)) in drawn.into_iter().enumerate() {
                parts.push(size_pane(pane, *axis, &panes, i, limit).into_element());
                if i < last {
                    let (on, at) = (on.clone(), path.clone());
                    // The edge moves the sized pane beside it (see `DockTree::resize`); it stops
                    // where that pane reaches its most, and a pane saved larger snaps back to it.
                    let (j, sign) = if i < g { (i, 1.0) } else { (i + 1, -1.0) };
                    let (now, most) = (sizes.get(j).copied().filter(|s| *s > 0.0).unwrap_or(DEFAULT_PANE), limits.get(j).and_then(|l| l.along(*axis)));
                    let handle = gap(*axis, d.gap(), d.locked).name("Resize").on_drag(move |by: f32| {
                        let by = match most {
                            Some(m) if j != g => sign * ((now.min(m) + sign * by).min(m) - now),
                            _ => by,
                        };
                        on(DockMsg::Resize { path: at.clone(), index: i, by })
                    });
                    parts.push(handle.into_element());
                }
            }
            (split_box(*axis).children(parts), Limit::of_split(*axis, &limits, d.gap()))
        }
    }
}

/// How the panes of a split are sized, from the sizes the split keeps and the mosts of the cards in
/// them. The dock draws with it and a drag lays its trees out dry with it ([`super::fit`]), so the
/// two agree.
pub(super) struct Panes {
    /// The pane that takes what is left.
    pub grower: usize,
    /// Each pane's size along the split, kept to its most; the grower's is unused.
    pub sizes: Vec<f32>,
    /// The least the grower keeps: a usable minimum, but no more than the sized panes take together,
    /// so that a card split in two stays in halves.
    pub min_grower: f32,
}

pub(super) fn panes(axis: SplitAxis, sizes: &[f32], limits: &[Limit]) -> Panes {
    let n = limits.len();
    let grower = grower(sizes, n);
    let sizes: Vec<f32> = (0..n)
        .map(|i| {
            let size = sizes.get(i).copied().filter(|s| *s > 0.0).unwrap_or(DEFAULT_PANE);
            limits[i].along(axis).map_or(size, |m| size.min(m).max(MIN_PANE))
        })
        .collect();
    let min_grower = MIN_GROWER.min((0..n).filter(|&i| i != grower).map(|i| sizes[i]).sum());
    Panes { grower, sizes, min_grower }
}

/// `pane`, child `i` of a split along `axis`, sized as the split sizes it. When the dock is too small
/// for every pane's size, the sized panes give way first, in proportion, down to a floor; the
/// growing pane keeps a usable minimum, and stops at its most. Across the split, a pane with a
/// smaller most than the split stays at its most.
pub(super) fn size_pane<T: Styled>(pane: T, axis: SplitAxis, panes: &Panes, i: usize, limit: Limit) -> T {
    let pane = pane.min_width(0.0).min_height(0.0);
    let (size, least) = (panes.sizes[i], panes.min_grower);
    let pane = match (i == panes.grower, axis) {
        (false, SplitAxis::Row) => pane.width(size).grow(0.0).shrink(1.0).min_width(MIN_SIZED.min(size)),
        (false, SplitAxis::Column) => pane.height(size).grow(0.0).shrink(1.0).min_height(MIN_SIZED.min(size)),
        (true, SplitAxis::Row) => {
            let pane = pane.grow(1.0).basis(0.0).min_width(least);
            if let Some(m) = limit.w { pane.max_width(m.max(least)) } else { pane }
        }
        (true, SplitAxis::Column) => {
            let pane = pane.grow(1.0).basis(0.0).min_height(least);
            if let Some(m) = limit.h { pane.max_height(m.max(least)) } else { pane }
        }
    };
    match (axis, limit.h, limit.w) {
        (SplitAxis::Row, Some(m), _) => pane.max_height(m),
        (SplitAxis::Column, _, Some(m)) => pane.max_width(m),
        _ => pane,
    }
}

/// The gap between two panes of a split, which is the splitter that resizes them: narrower than a
/// lone splitter. Locking disables resizing and preserves any explicit spacing.
pub(super) fn gap<M: 'static>(axis: SplitAxis, width: f32, locked: bool) -> Splitter<M> {
    let handle = splitter();
    let handle = if axis == SplitAxis::Column { handle.vertical().height(width) } else { handle.width(width) };
    handle.hidden(width <= 0.0).disabled(locked).pointer_events(!locked)
}

/// The box a split's panes and gaps are laid in.
pub(super) fn split_box<M: 'static>(axis: SplitAxis) -> Div<M> {
    let base = if axis == SplitAxis::Row { row() } else { column() };
    base.grow(1.0).min_width(0.0).min_height(0.0)
}

/// What a card stands in, filling its pane; and the dock itself, around its tree.
pub(super) fn card_box<M: 'static>() -> Div<M> {
    column().grow(1.0).min_width(0.0).min_height(0.0)
}

fn stack<P, M>(tabs: &[P], active: usize, d: &Docking<P>, panel: &impl Fn(&P, bool) -> DockPanel<M>, on: &(impl Fn(DockMsg<P>) -> M + Clone + 'static), mosts: &mut Vec<(P, Limit)>) -> (Div<M>, Limit)
where
    P: Clone + PartialEq + 'static,
    M: Clone + 'static,
{
    let mut body = None;
    let mut shown = None;
    // Every panel's title, for the menu of a card holding several.
    let mut titles = Vec::new();
    let mut parts = Vec::new();
    for (i, p) in tabs.iter().enumerate() {
        let drawn = panel(p, i == active);
        titles.push((p.clone(), drawn.title.clone(), i == active));
        let own = Limit { w: drawn.max_width, h: drawn.max_height };
        parts.push(own);
        mosts.push((p.clone(), own));
        if i == active {
            let DockPanel { title, body: content, tools, views, menu, surface, .. } = drawn;
            body = Some(content);
            shown = Some((title, tools, views, menu, surface));
        }
    }
    let limit = Limit::of_stack(&parts);
    let (Some((shown_title, tools, views, own_items, surface)), Some(current)) = (shown, tabs.get(active).cloned()) else { return (column(), limit) };
    let several = tabs.len() > 1;
    let menu_open = d.menu.as_ref().is_some_and(|m| tabs.contains(m));
    let zoomed = d.zoomed().is_some_and(|z| tabs.contains(z));

    // The title: what is dragged, a double click fills the dock, and in a card of several it opens
    // the menu of them.
    let handle = |opens_menu: bool| {
        let handle = drag_source().on_double_click(on(DockMsg::Zoom((!zoomed).then(|| current.clone()))));
        let handle = if several && opens_menu { handle.on_click(on(DockMsg::Menu((!menu_open).then(|| current.clone())))) } else { handle };
        if d.locked { handle } else { handle.on_drag(on(DockMsg::Drag(current.clone()))).on_drop(on(DockMsg::Drop)) }
    };
    // No name and no grip: the header itself is dragged, wherever it holds no control.
    let bare = !d.titles && !d.grip;
    let title = row()
        .key(format!("tab-{shown_title}"))
        .name(shown_title.clone())
        .height(26.0)
        .padding_x(if d.titles { 6.0 } else { 4.0 })
        .gap(3.0)
        .shrink(0.0)
        .align_items(Align::Center)
        .rounded(Radius::Control)
        .hover_bg(Tone::Hover);
    let chevron = several.then(|| crate::icon(icon_set::CHEVRON_DOWN).square(11.0).color(Tone::Text3));
    let title = if d.titles {
        Some(title.children((small(shown_title.clone()).weight(600).color(Tone::Text).max_lines(1), chevron, handle(true))))
    } else if d.grip {
        // No name: a faint grip to drag the card by, which still names it to the pointer and to
        // assistive tools.
        Some(title.tooltip(shown_title.clone()).children((crate::icon(icon_set::GRIP_VERTICAL).square(12.0).color(Tone::Text3), chevron, handle(true))))
    } else {
        // Nothing to draw: a card of several panels keeps the chevron that opens their menu.
        several
            .then(|| {
                icon_button(icon_set::CHEVRON_DOWN, format!("Panels in {shown_title}"))
                    .key(format!("panels-{shown_title}"))
                    .ghost()
                    .small()
                    .on_click(on(DockMsg::Menu((!menu_open).then(|| current.clone()))))
                    .into_element()
            })
            .map(|button| row().shrink(0.0).align_items(Align::Center).child(button))
    };
    // Laid under everything else in the header, so a control takes its own press and the rest of the
    // header falls through to this.
    let overlay = bare.then(|| handle(false).key(format!("tab-{shown_title}")).name(shown_title.clone()).tooltip(shown_title.clone()).cursor(CursorIcon::Grab));

    // The card's menu: the other panels, the app's items, then fill and close.
    let mut items: Vec<Element<M>> = Vec::new();
    if several {
        items.extend(titles.iter().map(|(p, t, on_now)| crate::menu_check(t.clone(), *on_now).key(format!("card-tab-{t}")).on_click(on(DockMsg::Activate(p.clone()))).into_element()));
        items.push(crate::menu_separator().into_element());
    }
    let has_own = !own_items.is_empty();
    items.extend(own_items);
    if has_own {
        items.push(crate::menu_separator().into_element());
    }
    let fill = if zoomed { "Back to the layout" } else { "Fill the desk" };
    items.push(crate::menu_item(fill).key(format!("card-zoom-{shown_title}")).on_click(on(DockMsg::Zoom((!zoomed).then(|| current.clone())))).into_element());
    if !d.locked {
        items.push(crate::menu_item("Close").key(format!("card-close-{shown_title}")).on_click(on(DockMsg::Close(current.clone()))).into_element());
    }
    let more = icon_button(icon_set::MORE, "More").key(format!("menu-{shown_title}")).ghost().small().on_click(on(DockMsg::Menu((!menu_open).then(|| current.clone()))));
    let more = crate::dropdown(more, menu_open, on(DockMsg::Menu(None)), items).side(crate::Side::BelowEnd);

    // Bare, the controls sit where the card's content does: 4 points of the card's own padding in.
    let bar = row().height(26.0).gap(6.0).padding_x(if bare { 4.0 } else { 2.0 }).align_items(Align::Center).min_width(0.0).children((
        overlay,
        title,
        // The views take the room left, so they can ask how wide it is (`when_container`).
        match views {
            Some(v) => row().grow(1.0).basis(0.0).min_width(0.0).align_items(Align::Center).overflow(Overflow::Hidden).pointer_events(!bare).child(v),
            None => row().grow(1.0).pointer_events(!bare),
        },
        tools.map(|t| row().shrink(0.0).align_items(Align::Center).pointer_events(!bare).child(t)),
        more,
    ));
    // Each stack is a card on the canvas. The one in focus rises on a soft shadow inside a solid
    // accent line (the theme's `focus_border` wide); the others sink half-way into the canvas
    // colour, so panels read as separate pieces by depth and the gaps between them are the
    // splitters. The focus is the stack holding the card pressed last, whichever of its tabs shows;
    // before anything is pressed, the first on show. A card pressed outside the dock (one the app
    // draws beside it) leaves every stack at rest.
    let focused = zoomed
        || match &d.used {
            Some(u) => tabs.contains(u),
            None => d.tree.shown().first().copied() == Some(&current),
        };
    // The card being dragged fades where it was, until it lands.
    let lifted = d.drag.as_ref().is_some_and(|g| g.panel == current);
    let card = column()
        .key(format!("card-{shown_title}"))
        .grow(1.0)
        .min_width(0.0)
        .min_height(0.0)
        .gap(0.0)
        .padding(CARD_PADDING)
        .rounded(d.panel_radius)
        .overflow(Overflow::Hidden)
        .opacity(if lifted { LIFTED } else { 1.0 })
        .on_press_within(on(DockMsg::Used(current.clone())))
        .children((bar, column().grow(1.0).min_height(0.0).min_width(0.0).children(body)));
    // It fades as it is lifted, and is whole again the moment it is let go, as it glides to its place.
    let card = if lifted { card.transition(Spring::SNAPPY) } else { card };
    // When the tree changes, the card glides from where it was to its new place, as a window glides
    // into its tile: by the name of every panel in it, so a panel that joins it or leaves it takes
    // the nearest of the places it was drawn at. A card new to the dock pops in.
    // Keyed by its panel, so a card that closes is not taken for the one beside it: it pops out.
    let card = raised_with_radius(&shown_title, focused, card, surface, d.panel_radius).key(format!("pane-{shown_title}")).glide_as(titles.iter().map(|(_, t, _)| format!("card-{t}")));
    // While a drag is on, the card says where it is, for the drag to aim at.
    let card = match &d.drag {
        Some(_) => {
            let on = on.clone();
            card.on_layout(move |r| on(DockMsg::Frame(current.clone(), r)))
        }
        None => card,
    };
    (card, limit)
}

/// Space between a card's edge and what it holds.
const CARD_PADDING: f32 = 4.0;
/// How much of the sheet's colour a card keeps while it is not in focus: it fades into the canvas
/// around it rather than being outlined against it.
const FADED: f32 = 0.55;

/// A card that rises when `focused` and sinks into the canvas when not: its surface, the shadow it
/// casts and a solid accent line round it all move together, with a spring (see [`lift`]). `name`
/// keys the lift, `card` is what sits on it. For an app's own cards that sit beside the dock's, so
/// they all look alike.
pub fn raised<M: 'static>(name: &str, focused: bool, card: Div<M>) -> Div<M> {
    raised_with_surface(name, focused, card, None)
}

/// A raised card with optional fills at rest and when focused.
pub fn raised_with_surface<M: 'static>(name: &str, focused: bool, card: Div<M>, surface: Option<(Fill, Fill)>) -> Div<M> {
    raised_with_radius(name, focused, card, surface, Radius::Card)
}

/// A raised card with a custom radius for both the surface and its content clip.
pub fn raised_with_radius<M: 'static>(name: &str, focused: bool, card: Div<M>, surface: Option<(Fill, Fill)>, radius: Radius) -> Div<M> {
    let (rest, up) = surface.unwrap_or((Fill::Tone(Tone::Bg, FADED), Tone::Bg.into()));
    let surface = lift(focused)
        .key(format!("lift-{name}"))
        .grow(1.0)
        .min_width(0.0)
        .min_height(0.0)
        .rounded(radius)
        .surface(rest, up)
        .shadow(Shadow { blur: 30.0, y: 12.0, spread: -8.0, alpha: 0.2 })
        .ring(Tone::Accent)
        .child(card.rounded(radius));
    card_box().child(surface)
}

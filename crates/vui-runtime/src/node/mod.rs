//! The retained tree: one [`Node`] per element, kept between updates.
//!
//! The app builds a fresh [`Element`] tree after every change. Reconciling it against the nodes the
//! runtime already has keeps each node's widget state, springs, scroll position and layout cache, and
//! reports how much work the change needs: nothing, a repaint, or a new layout.

use std::any::Any;
use std::collections::HashMap;

use vui_core::{Color, Insets, Palette, Point, Rect, Size, Spring, SpringValue, Vec2, pt, rect, vec2};

use crate::access::{A11y, Role};
use crate::element::{Base, Decor, Element, Input, Lazy};
use crate::key::{Key, NodeId};
use crate::layout::{Avail, LayoutCache, LayoutInput, LayoutNode, Mode, NodeLayout, Pair, compute};
use crate::responsive::{self, Rule};
use crate::style::{Axis, Len, Overflow, Position, Style, Thumb};
use crate::widget::{Dirty, Env, Erased, Focus, TickCx};

mod exit;
mod motion;
mod reconcile;

use motion::*;

/// Hover, press, focus and drop fades: critically damped, so they never overshoot a 0 to 1 amount.
pub(crate) const FAST: Spring = Spring::new(2000.0, 89.44, 1.0);
/// Wheel scrolling.
const SCROLL: Spring = Spring::new(500.0, 45.0, 1.0);
/// Scrollbars fading in and out, and growing under the pointer.
const BARS: Spring = Spring::new(400.0, 40.0, 1.0);

pub(crate) const BAR_WIDTH: f32 = 6.0;
pub(crate) const BAR_WIDTH_HOT: f32 = 9.0;
pub(crate) const BAR_INSET: f32 = 2.0;
const BAR_MIN: f32 = 28.0;
/// The shortest a fixed thumb gets, so it can still be grabbed in a short view.
const BAR_FIXED_MIN: f32 = 16.0;
/// How near the end, in points, still counts as at the end for a container that follows it.
const FOLLOW_SLACK: f32 = 2.0;
/// Seconds a follower keeps the room that shrinking content left at the end, in case more content
/// arrives to fill it, before it settles down onto the new end.
const SETTLE_HOLD: f32 = 0.6;
/// Seconds the scrollbars stay up after the last scroll.
const BAR_HOLD: f32 = 0.9;
/// How visible a kept scrollbar is while nothing scrolls (`show_scrollbar`).
pub(crate) const BAR_REST: f32 = 0.5;

/// Hands out node ids.
#[derive(Default)]
pub(crate) struct Ids(u64);

impl Ids {
    pub fn next(&mut self) -> NodeId {
        self.0 += 1;
        NodeId(self.0)
    }
}

struct FillAnim {
    from: Color,
    t: SpringValue,
}

/// Everything about a node that is moving.
pub(crate) struct Anim {
    pub hover: SpringValue,
    pub press: SpringValue,
    pub focus: SpringValue,
    pub drop: SpringValue,
    pub opacity: SpringValue,
    width: Option<SpringValue>,
    height: Option<SpringValue>,
    /// Top, right, bottom and left insets of an absolute element that is sliding to a new place.
    inset: [Option<SpringValue>; 4],
    /// How far below its place an appearing element still is.
    pub rise: Option<SpringValue>,
    /// The side the rise comes from: below by default.
    pub from: vui_core::Edge,
    /// How far an elastic element has slid out across its side: 0 in place, 1 gone.
    pub slide: Option<SpringValue>,
    fill: Option<FillAnim>,
    /// The transform's scale, rotation and translation while they spring to new values.
    pub transform: Option<[SpringValue; 5]>,
    /// Seconds the keyframes have run.
    pub motion: f32,
    /// While an element glides to where layout put it (`glide`): how far its x, y, width and height
    /// are drawn from there, each running down to nothing.
    pub glide: Option<[SpringValue; 4]>,
    /// How far the glide set out to carry it: of elements gliding at once, the one going farthest is
    /// drawn over the others.
    pub glide_reach: f32,
    /// A glass element's liquid motion, while the theme's glass moves at all.
    pub liquid: Option<Liquid>,
}

/// How a glass element moves like a liquid: it stretches along the way it moves, thinning across,
/// and wobbles back to its shape when it stops; and its light turns toward the pointer.
pub(crate) struct Liquid {
    /// Where it was drawn at the last tick, to tell how fast it moves.
    pub last: Rect,
    /// How many points longer than laid out it is drawn across and down: below 0, squashed.
    pub stretch: [SpringValue; 2],
    /// Where its light comes from (`Glass::light`), turning toward the pointer.
    pub light: [SpringValue; 2],
}

/// The spring a liquid shape keeps its form on: loose, so it overshoots and wobbles as it settles.
pub(crate) const JELLY: Spring = Spring::new(320.0, 11.0, 1.0);
/// How the light turns.
const TURN: Spring = Spring::SMOOTH;
/// Points of stretch for each point a second it moves.
pub(crate) const STRETCH: f32 = 0.012;
/// The most it stretches, in points, and as a share of its length.
pub(crate) const STRETCH_MOST: f32 = 14.0;
const STRETCH_SHARE: f32 = 0.22;
/// How much it thins across for each point it stretches along: it keeps about its volume.
pub(crate) const SQUEEZE: f32 = 0.45;
/// How near the pointer must be, in points past its edge, to draw the light.
const REACH: f32 = 80.0;
/// How far a pressed glass swells, in points each side, and how much more it enlarges.
pub(crate) const SWELL: f32 = 3.0;
pub(crate) const SWELL_MAGNIFY: f32 = 0.06;

impl Liquid {
    fn new(rect: Rect, light: [f32; 2]) -> Liquid {
        let spring = |v: f32, s: Spring| {
            let mut sv = SpringValue::new(v, s);
            sv.rest_delta = 0.01;
            sv.rest_velocity = 0.05;
            sv
        };
        Liquid { last: rect, stretch: [spring(0.0, JELLY), spring(0.0, JELLY)], light: [spring(light[0], TURN), spring(light[1], TURN)] }
    }

    /// Whether it has frames to run: it moved since the last tick, or is still settling.
    pub fn busy(&self, rect: Rect) -> bool {
        self.last != rect || self.stretch.iter().chain(&self.light).any(|s| !s.is_settled())
    }

    /// A tick of `dt` seconds with the element drawn at `now`: how fast it moved stretches it, and
    /// the pointer, when near, turns its light. `motion` is the theme's (0–1).
    fn tick(&mut self, now: Rect, dt: f32, motion: f32, base: [f32; 2], pointer: Option<Point>, ts: &mut TickState) {
        let step = dt.max(1.0 / 240.0);
        let (c, was) = (now.center(), self.last.center());
        let v = [(c.x - was.x) / step, (c.y - was.y) / step];
        self.last = now;
        let along = |v: f32, size: f32| (v.abs() * STRETCH).min(STRETCH_MOST).min(size * STRETCH_SHARE);
        let (sx, sy) = (along(v[0], now.w), along(v[1], now.h));
        self.stretch[0].set_target((sx - SQUEEZE * sy) * motion);
        self.stretch[1].set_target((sy - SQUEEZE * sx) * motion);
        let toward = pointer.filter(|p| now.inflate(REACH, REACH).contains(*p)).and_then(|p| {
            let (dx, dy) = (p.x - c.x, p.y - c.y);
            let len = (dx * dx + dy * dy).sqrt();
            (len > 1.0).then(|| [dx / len, dy / len])
        });
        let aim = toward.map_or(base, |d| [base[0] + (d[0] - base[0]) * motion, base[1] + (d[1] - base[1]) * motion]);
        self.light[0].set_target(aim[0]);
        self.light[1].set_target(aim[1]);
        for s in self.stretch.iter_mut().chain(self.light.iter_mut()) {
            advance(s, dt, ts);
        }
        if v != [0.0, 0.0] {
            ts.moving = true;
        }
    }

    /// The light's direction now.
    pub fn light(&self) -> [f32; 2] {
        [self.light[0].value(), self.light[1].value()]
    }
}

impl Anim {
    fn new(opacity: f32) -> Anim {
        Anim {
            hover: SpringValue::new(0.0, FAST),
            press: SpringValue::new(0.0, FAST),
            focus: SpringValue::new(0.0, FAST),
            drop: SpringValue::new(0.0, FAST),
            opacity: SpringValue::new(opacity, FAST),
            width: None,
            height: None,
            inset: [None, None, None, None],
            rise: None,
            from: vui_core::Edge::Bottom,
            slide: None,
            fill: None,
            transform: None,
            motion: 0.0,
            glide: None,
            glide_reach: 0.0,
            liquid: None,
        }
    }

    /// Starts the entrance of an element that has just been built: from transparent and `RISE` below
    /// its place to where it belongs.
    fn appear(&mut self, opacity: f32, spring: Spring) {
        self.opacity = SpringValue::new(0.0, spring);
        self.opacity.set_target(opacity);
        let mut rise = SpringValue::new(RISE, spring);
        rise.set_target(0.0);
        self.rise = Some(rise);
    }
}

/// Points an appearing element starts below its place.
pub(crate) const RISE: f32 = 8.0;

/// How large an element that glides is when it pops in, as a share of its size.
pub(crate) const POP: f32 = 0.9;

/// A spring for how far a gliding element is drawn from where it is laid out, from `from` points
/// with `velocity`, running down to nothing. Closer than half a point and slower than a few points a
/// second, it is there: what is left cannot be seen, and it stops laying out what it holds.
pub(crate) fn glide(from: f32, velocity: f32) -> SpringValue {
    let mut s = SpringValue::new(from, Spring::TILE);
    s.rest_delta = 0.5;
    s.rest_velocity = 5.0;
    s.set_velocity(velocity);
    s.set_target(0.0);
    s
}

/// Where an element that glides was last drawn, and how fast its edges were moving then (x, y,
/// width and height, in points a second).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Seen {
    pub rect: Rect,
    pub velocity: [f32; 4],
}

/// What arranging the tree needs and finds out along the way.
pub(crate) struct Arrange<'a> {
    /// For laying out what a gliding element holds at the size it is drawn at.
    pub env: &'a mut Env,
    /// Where each name that glides was drawn last, when a new view has just been laid out: an
    /// element that glides starts from there. None otherwise.
    pub seen: Option<&'a HashMap<Key, Seen>>,
    /// Elements that glide and show up afresh pop in: others that glide were on screen already.
    pub pop: bool,
    /// Inside an element that is gliding, which carries what is in it.
    pub inside: bool,
    /// A glide or a pop began: frames are needed.
    pub began: bool,
    /// What a gliding element holds is back at the size it is laid out at, before layout could see
    /// it: lay the tree out again, so its rules match that size.
    pub relayout: bool,
    /// Some glass in the tree moves like a liquid, so the pointer moving turns its light.
    pub liquid: bool,
    /// Visible selections clipped by a smaller scroll viewport.
    pub reveal: Vec<NodeId>,
    /// Where each name that glides is drawn now.
    pub drawn: HashMap<Key, Seen>,
}

/// How far apart two boxes are, edge by edge.
fn apart(a: Rect, b: Rect) -> f32 {
    (a.x - b.x).abs() + (a.y - b.y).abs() + (a.w - b.w).abs() + (a.h - b.h).abs()
}

/// A spring for how far an elastic element has slid out, from `from` toward `to`. It settles finer
/// than a length does, since a share of a wide panel is many points.
pub(crate) fn slide(from: f32, to: f32, spring: Spring) -> SpringValue {
    let mut s = SpringValue::new(from, spring);
    s.rest_delta = 0.0005;
    s.rest_velocity = 0.005;
    s.set_target(to);
    s
}

/// A scroll container's position and scrollbars.
pub(crate) struct Scroll {
    pub x: SpringValue,
    pub y: SpringValue,
    /// How far each axis can scroll, as of the last arrange.
    pub max: Vec2,
    /// 0 to 1: how visible the scrollbars are.
    pub bars: SpringValue,
    /// 0 to 1: how fat the bar under the pointer has grown.
    pub thick: SpringValue,
    /// Seconds since the scrollbars were last wanted.
    pub idle: f32,
    /// Seconds left before a follower past the end, where shrinking content left it, settles down.
    pub hold: f32,
}

impl Scroll {
    fn new() -> Scroll {
        Scroll {
            x: SpringValue::new(0.0, SCROLL),
            y: SpringValue::new(0.0, SCROLL),
            max: Vec2::ZERO,
            bars: SpringValue::new(0.0, BARS),
            thick: SpringValue::new(0.0, BARS),
            idle: BAR_HOLD,
            hold: 0.0,
        }
    }

    /// Where the content is now.
    pub fn offset(&self) -> Vec2 {
        // Content that shrank under a follower settles down onto the end rather than jumping there,
        // so while it glides the position may be past the end for a moment.
        let settling = self.y.value() > self.max.y && self.y.target() <= self.max.y;
        let top = if settling { self.y.value() } else { self.max.y };
        vec2(self.x.value().clamp(0.0, self.max.x), self.y.value().clamp(0.0, top))
    }

    /// Where the content is heading.
    pub fn target(&self) -> Vec2 {
        vec2(self.x.target().clamp(0.0, self.max.x), self.y.target().clamp(0.0, self.max.y))
    }

    pub fn max_along(&self, axis: Axis) -> f32 {
        match axis {
            Axis::X => self.max.x,
            Axis::Y => self.max.y,
        }
    }

    pub fn spring_mut(&mut self, axis: Axis) -> &mut SpringValue {
        match axis {
            Axis::X => &mut self.x,
            Axis::Y => &mut self.y,
        }
    }

    /// Shows the scrollbars for a moment.
    pub fn poke(&mut self) {
        self.idle = 0.0;
    }

    /// Records how far the content can scroll, pulling the position back if the content shrank, and
    /// with `follow`, keeping a position that was at the end there. While it follows, a change of
    /// less than the `view`'s height (a reply streaming in, a block folding) glides to the new end;
    /// more than that jumps there. Returns true if the position started gliding.
    fn set_max(&mut self, max: Vec2, view: Vec2, follow: bool) -> bool {
        let mut glide = false;
        let at_end = self.y.target() >= self.max.y - FOLLOW_SLACK;
        if self.x.value() > max.x || self.x.target() > max.x {
            self.x.snap_to(self.x.value().min(max.x));
        }
        if follow && at_end {
            if max.y != self.max.y {
                if (max.y - self.max.y).abs() <= view.y {
                    self.y.set_target(max.y);
                    // Past the new end: hold the room a moment for content that is still coming
                    // (a reply after a block folds), so the view does not dip and rise again.
                    self.hold = if self.y.value() > max.y { SETTLE_HOLD } else { 0.0 };
                    glide = !self.y.is_settled();
                } else {
                    self.y.snap_to(max.y);
                    self.hold = 0.0;
                }
            }
            self.max = max;
            return glide;
        }
        self.max = max;
        if self.y.value() > max.y || self.y.target() > max.y {
            self.y.snap_to(self.y.value().min(max.y));
        }
        glide
    }
}

/// A scrollbar thumb and how far it can travel.
pub(crate) struct Bar {
    pub thumb: Rect,
    /// Pixels the thumb can move along its track.
    pub free: f32,
    /// Pixels the content can scroll.
    pub max: f32,
}

pub(crate) struct Node<M: 'static> {
    pub id: NodeId,
    pub key: Option<Key>,
    #[cfg(debug_assertions)]
    pub source: Option<&'static std::panic::Location<'static>>,
    pub widget: Box<dyn Erased<M>>,
    pub state: Box<dyn Any>,
    /// The element's own style, before its responsive rules.
    pub asked: Style,
    /// Restyles for ranges of window widths (see [`crate::responsive`]).
    pub rules: Vec<Rule>,
    /// What the element asked for at the window's current width: `asked` with the matching rules
    /// applied. `eff` follows it, one step behind while a size is animating.
    pub target: Style,
    /// What layout reads: `style`, with sizes that are mid-transition replaced by their current value.
    pub eff: Style,
    pub decor: Decor,
    pub input: Input<M>,
    pub a11y: A11y,
    pub transition: Option<Spring>,
    pub children: Vec<Node<M>>,
    pub cache: LayoutCache,
    pub layout: NodeLayout,
    /// Border box in window coordinates, as of the last arrange.
    pub rect: Rect,
    /// What ancestors cut away, in window coordinates.
    pub clip: Option<Rect>,
    pub scroll: Scroll,
    pub anim: Anim,
    /// For a focus group: the item inside it that had focus last.
    pub memory: Option<NodeId>,
    /// The width of the box the node was last laid out in, which container rules match against.
    pub room: Option<f32>,
    /// A virtual list's rows, and which of them are built as children.
    pub lazy: Option<(Lazy<M>, std::ops::Range<usize>)>,
    /// It fades out when the view drops it (`disappear`).
    pub disappear: bool,
    /// It slides in across this side when built and out across it when the view drops it.
    pub elastic: Option<vui_core::Edge>,
    /// The view has dropped it and it is fading out; it is removed once it has.
    pub leaving: bool,
    /// Its height springs to its content's (`ease_height`), and the width and height its content
    /// last had.
    pub ease: bool,
    pub eased: Option<(f32, f32)>,
    /// The border box last reported to `on_layout`, if it has a handler.
    pub placed: Option<Rect>,
    /// The names it glides by (`glide`); empty if it does not.
    pub glide: Vec<Key>,
    /// Where layout put it, in window coordinates, as of the last arrange: `rect` but for a glide.
    pub laid: Rect,
    /// The size what it holds was last laid out at for a glide, while that is not the size layout
    /// gave it.
    pub sized: Option<Size>,
}

impl<M: 'static> LayoutNode<Env> for Node<M> {
    fn style(&self) -> &Style {
        &self.eff
    }

    fn children_mut(&mut self) -> &mut [Node<M>] {
        &mut self.children
    }

    fn measure(&mut self, cx: &mut Env, known: Pair<Option<f32>>, avail: Pair<Avail>) -> Size {
        self.widget.measure(&mut *self.state, cx, known, avail)
    }

    fn baseline(&self) -> Option<f32> {
        self.widget.baseline(&*self.state)
    }

    fn cache(&mut self) -> &mut LayoutCache {
        &mut self.cache
    }

    fn layout_mut(&mut self) -> &mut NodeLayout {
        &mut self.layout
    }
}

/// What a tick found out, gathered over the whole tree.
pub(crate) struct TickState<'a> {
    pub env: &'a Env,
    pub time: f32,
    pub window_focused: bool,
    pub focus: Option<NodeId>,
    /// Soonest time anything asked to be woken, in seconds from now.
    pub wake: Option<f32>,
    /// Where the pointer is, for liquid glass to turn its light toward.
    pub pointer: Option<Point>,
    /// Something is still moving: tick again next frame.
    pub moving: bool,
    pub layout: bool,
    pub arrange: bool,
    pub paint: bool,
    /// Messages widgets sent from `tick`, boxed; the `Ui` unboxes them as its own message type.
    pub sent: Vec<Box<dyn Any>>,
}

impl<M: 'static> Node<M> {
    /// Whether this node draws glass of its own (a poured child is drawn by its parent's).
    pub(crate) fn draws_glass(&self, theme: &vui_core::Theme) -> bool {
        (self.decor.glass || (self.decor.floating_glass && theme.glass.floating)) && !self.decor.poured
    }

    /// Starts or ends its liquid motion, by whether it draws glass that moves; a move since the last
    /// tick asks for frames.
    fn track_liquid(&mut self, cx: &mut Arrange) {
        let theme = &cx.env.theme;
        let on = theme.glass.motion > 0.0 && !cx.env.prefs.reduce_motion && self.draws_glass(theme);
        if !on {
            self.anim.liquid = None;
            return;
        }
        cx.liquid = true;
        match &self.anim.liquid {
            None => self.anim.liquid = Some(Liquid::new(self.rect, theme.glass.light)),
            Some(l) if l.last != self.rect => cx.began = true,
            Some(_) => {}
        }
    }


    /// The fill as it is now, part way through a transition if one is running.
    pub fn base_fill(&self, palette: &Palette) -> Color {
        let to = self.decor.fill.resolve(palette);
        match &self.anim.fill {
            Some(a) => mix(a.from, to, a.t.value().clamp(0.0, 1.0)),
            None => to,
        }
    }

    /// The transform as drawn right now, part way through a transition or at rest.
    pub fn transform(&self) -> crate::element::Transform {
        self.own_transform().with_pose(self.pose())
    }

    /// The element's own transform right now, without its keyframes.
    pub(crate) fn own_transform(&self) -> crate::element::Transform {
        match &self.anim.transform {
            Some(springs) => self.decor.transform.with_values(springs.each_ref().map(SpringValue::value)),
            None => self.decor.transform,
        }
    }

    /// Where the keyframes are right now.
    pub fn pose(&self) -> crate::element::Pose {
        self.decor.motion.as_ref().map_or(crate::element::Pose::REST, |k| k.sample(self.anim.motion))
    }

    /// How the node takes focus: what the element asked for, else the widget's own answer. An element
    /// built as a button (a role of button, link, tab or menu item, and a click handler) is reached
    /// with Tab like a button widget, without taking focus from a text field on a click.
    pub fn focus_mode(&self) -> Focus {
        self.input.focus.unwrap_or_else(|| match self.widget.focusable() {
            Focus::Never if self.input.clickable() && matches!(self.a11y.role, Some(Role::Button | Role::Link | Role::Tab | Role::MenuItem)) => Focus::Keyboard,
            focus => focus,
        })
    }

    /// The content box of a border box, inside the padding.
    pub fn content_rect(&self, border_box: Rect) -> Rect {
        let p = self.eff.padding;
        border_box.deflate(Insets::new(p.top, p.right, p.bottom, p.left))
    }

    /// Tells each element with `on_layout` whose border box changed since it was last told, or that
    /// was never told, where it is now. A node without a handler forgets what it was told, so a handler
    /// given again later hears its place at once.
    pub(crate) fn report_places(&mut self, out: &mut Vec<M>) {
        if self.leaving {
            return;
        }
        match &self.input.layout {
            Some(h) if self.placed != Some(self.laid) => {
                self.placed = Some(self.laid);
                out.push(h(self.laid));
            }
            Some(_) => {}
            None => self.placed = None,
        }
        for child in &mut self.children {
            child.report_places(out);
        }
    }

    /// True when `p` is on the node and not cut away by an ancestor.
    pub fn hit_self(&self, p: Point) -> bool {
        self.rect.contains(p) && self.clip.is_none_or(|c| c.contains(p))
    }

    /// How visible the scrollbars are, 0 to 1: up while the content moves, and for a container that
    /// keeps its bar (`show_scrollbar`), never fainter than [`BAR_REST`] while there is more to scroll.
    pub fn bars_shown(&self) -> f32 {
        let moving = self.scroll.bars.value().clamp(0.0, 1.0);
        let kept = self.eff.show_scrollbar && (self.scroll.max.x > 0.0 || self.scroll.max.y > 0.0);
        if kept { moving.max(BAR_REST) } else { moving }
    }

    /// The scrollbar thumb on `axis`, if the node scrolls that way.
    pub fn bar(&self, axis: Axis) -> Option<Bar> {
        let max = self.scroll.max_along(axis);
        if self.eff.overflow != Overflow::Scroll || max <= 0.0 {
            return None;
        }
        let (view, offset) = match axis {
            Axis::X => (self.rect.w, self.scroll.offset().x),
            Axis::Y => (self.rect.h, self.scroll.offset().y),
        };
        let track = view - 2.0 * BAR_INSET;
        if track <= 0.0 {
            return None;
        }
        let len = match self.eff.thumb {
            Thumb::Proportional => (track * view / (view + max)).clamp(BAR_MIN.min(track), track),
            Thumb::Fixed(fraction) => (track * fraction).clamp(BAR_FIXED_MIN.min(track), track),
        };
        let free = track - len;
        let pos = if free > 0.0 { free * offset / max } else { 0.0 };
        let thick = self.scroll.thick.value().clamp(0.0, 1.0);
        let w = BAR_WIDTH + (BAR_WIDTH_HOT - BAR_WIDTH) * thick;
        let thumb = match axis {
            Axis::Y => rect(self.rect.right() - BAR_INSET - w, self.rect.y + BAR_INSET + pos, w, len),
            Axis::X => rect(self.rect.x + BAR_INSET + pos, self.rect.bottom() - BAR_INSET - w, len, w),
        };
        Some(Bar { thumb, free, max })
    }

    /// Turns the positions layout left behind (relative to each parent) into window coordinates, and
    /// works out what each node is clipped to and how far scroll containers can scroll. An element
    /// that glides is drawn where its glide has got to, with what it holds laid out at that size.
    /// Returns true if a scroll container started gliding to keep up with its content.
    pub fn arrange(&mut self, origin: Point, clip: Option<Rect>, cx: &mut Arrange) -> bool {
        if self.eff.hidden {
            self.collapse();
            return false;
        }
        let mut glide = false;
        let gliding = !self.glide.is_empty() && !self.leaving;
        if gliding {
            // Decided before the rise is read: a pop takes the place of a rise.
            self.aim_glide(origin, cx);
        }
        let rise = self.anim.rise.as_ref().map_or(0.0, SpringValue::value);
        let (dx, dy) = match self.anim.from {
            vui_core::Edge::Bottom => (0.0, rise),
            vui_core::Edge::Top => (0.0, -rise),
            vui_core::Edge::Left => (-rise, 0.0),
            vui_core::Edge::Right => (rise, 0.0),
        };
        let before = self.rect;
        let at = pt(origin.x + self.layout.origin.x + dx, origin.y + self.layout.origin.y + dy);
        self.laid = Rect::from_origin_size(at, self.layout.size);
        self.rect = match &self.anim.glide {
            Some(off) => {
                let [x, y, w, h] = off.each_ref().map(SpringValue::value);
                rect(at.x + x, at.y + y, (self.layout.size.w + w).max(0.0), (self.layout.size.h + h).max(0.0))
            }
            None => self.laid,
        };
        self.track_liquid(cx);
        let laid_out = self.layout;
        if self.rect.size() != self.laid.size() || self.sized.is_some() {
            self.lay_out_at(self.rect.size(), cx);
        }
        if gliding {
            let velocity = self.anim.glide.as_ref().map_or([0.0; 4], |off| off.each_ref().map(SpringValue::velocity));
            for name in &self.glide {
                cx.drawn.insert(name.clone(), Seen { rect: self.rect, velocity });
            }
        }
        // Leave a deliberate scroll away from the selection alone.
        if self.input.reveal_on_show
            && let (Some(old), Some(new)) = (self.clip, clip)
            && (new.w < old.w || new.h < old.h)
            && holds(old, before)
            && !holds(new, self.rect)
        {
            cx.reveal.push(self.id);
        }
        self.clip = clip;
        if self.eff.overflow == Overflow::Scroll {
            let (c, s) = (self.layout.content, self.layout.size);
            glide = self.scroll.set_max(vec2((c.w - s.w).max(0.0), (c.h - s.h).max(0.0)), vec2(s.w, s.h), self.eff.follow_end);
        } else if self.scroll.max != Vec2::ZERO {
            self.scroll.set_max(Vec2::ZERO, Vec2::ZERO, false);
        }
        // Layout keeps seeing the size it gave the element, whatever it is drawn at.
        self.layout = laid_out;
        let child_clip = if self.eff.overflow == Overflow::Visible {
            clip
        } else {
            let own = rect(at.x, at.y, 0.0, 0.0);
            Some(match clip {
                Some(c) => c.intersection(self.rect).unwrap_or(own),
                None => self.rect,
            })
        };
        let off = self.scroll.offset();
        let base = pt(self.rect.x - off.x, self.rect.y - off.y);
        let inside = cx.inside;
        cx.inside |= self.anim.glide.is_some();
        for child in &mut self.children {
            if child.eff.position == Position::Fixed {
                // Placed against the window, whatever it sits in.
                glide |= child.arrange(Point::ZERO, None, cx);
                continue;
            }
            // A floating element is above everything, so nothing it sits in cuts it off.
            let clip = if child.eff.float {
                None
            } else if self.eff.overflow == Overflow::Whole && !holds(self.rect, Rect::from_origin_size(pt(base.x + child.layout.origin.x, base.y + child.layout.origin.y), child.layout.size)) {
                // It would be cut: none of it shows.
                Some(rect(at.x, at.y, 0.0, 0.0))
            } else {
                child_clip
            };
            glide |= child.arrange(base, clip, cx);
        }
        cx.inside = inside;
        glide
    }

    /// True if anything in the subtree that glides was drawn last under one of its names.
    pub(crate) fn sees_any(&self, seen: &HashMap<Key, Seen>) -> bool {
        if self.eff.hidden || self.leaving {
            return false;
        }
        self.glide.iter().any(|name| seen.contains_key(name)) || self.children.iter().any(|c| c.sees_any(seen))
    }

    /// For an element that glides, after a new view: starts it gliding from where it was drawn last
    /// under any of its names, the nearest, toward where layout has put it; or pops it in if it was
    /// on screen under none of them. Inside an element that is gliding it does not glide: it moves
    /// with what holds it.
    fn aim_glide(&mut self, origin: Point, cx: &mut Arrange) {
        if cx.inside {
            self.anim.glide = None;
            return;
        }
        let Some(seen) = cx.seen else { return };
        let laid = Rect::from_origin_size(pt(origin.x + self.layout.origin.x, origin.y + self.layout.origin.y), self.layout.size);
        let from = self.glide.iter().filter_map(|name| seen.get(name)).min_by(|a, b| apart(a.rect, laid).total_cmp(&apart(b.rect, laid)));
        match from {
            Some(from) => {
                let off = [from.rect.x - laid.x, from.rect.y - laid.y, from.rect.w - laid.w, from.rect.h - laid.h];
                let springs = std::array::from_fn(|i| glide(off[i], from.velocity[i]));
                let moving = springs.iter().any(|s: &SpringValue| !s.is_settled());
                self.anim.glide = moving.then_some(springs);
                self.anim.glide_reach = off[0].hypot(off[1]);
                cx.began |= moving;
            }
            None if cx.pop => {
                // Grows from a little smaller as it fades in, as a window opens on a tiling desktop.
                let to = self.decor.transform.values();
                self.anim.transform = Some(std::array::from_fn(|i| {
                    let mut s = SpringValue::new(if i < 2 { to[i] * POP } else { to[i] }, Spring::TILE);
                    s.set_target(to[i]);
                    s
                }));
                self.anim.opacity = SpringValue::new(0.0, Spring::SMOOTH);
                self.anim.opacity.set_target(self.decor.opacity);
                self.anim.rise = None;
                self.anim.glide = None;
                cx.began = true;
            }
            None => self.anim.glide = None,
        }
    }

    /// Lays out what the element holds as if it were `size`, as it is drawn on its way to where
    /// layout put it, past the least and most it may be. Back at the size layout gave it, the tree is
    /// laid out again for its rules to match.
    fn lay_out_at(&mut self, size: Size, cx: &mut Arrange) {
        let style = self.eff;
        self.eff.min_width = Len::Auto;
        self.eff.min_height = Len::Auto;
        self.eff.max_width = Len::Auto;
        self.eff.max_height = Len::Auto;
        let known = Pair::new(Some(size.w), Some(size.h));
        let input = LayoutInput { known, parent: known, avail: Pair::new(Avail::Definite(size.w), Avail::Definite(size.h)), mode: Mode::Place };
        let out = compute(self, cx.env, input);
        self.eff = style;
        // What it holds is placed for this size, whether just now or by the same question before.
        (self.layout.size, self.layout.content, self.layout.baseline) = (out.size, out.content, out.baseline);
        if size == self.laid.size() {
            self.sized = None;
            cx.relayout = true;
        } else {
            self.sized = Some(size);
        }
    }

    fn collapse(&mut self) {
        self.rect = Rect::ZERO;
        self.laid = Rect::ZERO;
        self.clip = Some(Rect::ZERO);
        self.anim.glide = None;
        if self.sized.take().is_some() {
            self.cache.clear();
        }
        for child in &mut self.children {
            child.collapse();
        }
    }
}

pub(crate) fn node_at<'a, M: 'static>(root: &'a Node<M>, path: &[usize]) -> &'a Node<M> {
    path.iter().fold(root, |n, &i| &n.children[i])
}

pub(crate) fn node_at_mut<'a, M: 'static>(root: &'a mut Node<M>, path: &[usize]) -> &'a mut Node<M> {
    let mut node = root;
    for &i in path {
        node = &mut node.children[i];
    }
    node
}

/// The child indices from the root down to the node with this id.
pub(crate) fn path_of<M: 'static>(root: &Node<M>, id: NodeId) -> Option<Vec<usize>> {
    fn walk<M: 'static>(node: &Node<M>, id: NodeId, path: &mut Vec<usize>) -> bool {
        if node.id == id {
            return true;
        }
        for (i, child) in node.children.iter().enumerate() {
            path.push(i);
            if walk(child, id, path) {
                return true;
            }
            path.pop();
        }
        false
    }
    let mut path = Vec::new();
    walk(root, id, &mut path).then_some(path)
}

/// Every node on the way down `path`, root first.
pub(crate) fn chain<'a, M: 'static>(root: &'a Node<M>, path: &[usize]) -> Vec<&'a Node<M>> {
    let mut nodes = Vec::with_capacity(path.len() + 1);
    let mut node = root;
    nodes.push(node);
    for &i in path {
        node = &node.children[i];
        nodes.push(node);
    }
    nodes
}

/// Whether `inner` is inside `outer`, give or take half a point of rounding.
fn holds(outer: Rect, inner: Rect) -> bool {
    const SLACK: f32 = 0.5;
    inner.x >= outer.x - SLACK && inner.y >= outer.y - SLACK && inner.x + inner.w <= outer.x + outer.w + SLACK && inner.y + inner.h <= outer.y + outer.h + SLACK
}

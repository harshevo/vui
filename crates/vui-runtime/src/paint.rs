//! Painting the tree into a [`Scene`].
//!
//! Each node paints its own box first (fill, hover and press fades, border), then its widget, then its
//! children, then whatever the widget wants over them, and last the focus ring and scrollbars.

use vui_core::{Border, Command, Corners, Elastic, Insets, LayerCmd, Quad, Rect, Scene};

use crate::key::NodeId;
use crate::node::Node;
use crate::style::{Axis, Overflow};
use crate::widget::{Env, PaintCx};

/// Disabled elements are drawn at this fraction of their opacity.
const DISABLED_ALPHA: f32 = 0.45;
/// Space between an element's edge and its focus ring, and the ring's thickness.
const RING_GAP: f32 = 1.0;
const RING_WIDTH: f32 = 2.0;

/// What painting needs to know that is not in the tree.
pub(crate) struct PaintEnv<'a> {
    pub env: &'a Env,
    pub focus: Option<NodeId>,
    pub window_focused: bool,
    pub time: f32,
}

/// What a node looks like right now, shared by the calls into its widget.
struct Look {
    rect: Rect,
    content: Rect,
    exact: Rect,
    clip: Option<Rect>,
    radii: Corners,
    smooth: f32,
    alpha: f32,
    hover: f32,
    press: f32,
    focus: f32,
    focused: bool,
    disabled: bool,
}

impl Look {
    fn cx<'a>(&self, scene: &'a mut Scene, pe: &'a PaintEnv) -> PaintCx<'a> {
        PaintCx {
            scene,
            env: pe.env,
            rect: self.rect,
            content: self.content,
            exact: self.exact,
            clip: self.clip,
            radii: self.radii,
            smooth: self.smooth,
            alpha: self.alpha,
            hover: self.hover,
            press: self.press,
            focus: self.focus,
            focused: self.focused,
            window_focused: pe.window_focused,
            disabled: self.disabled,
            time: pe.time,
        }
    }
}

/// What is drawn after the rest of the tree, each with the opacity it inherits.
struct Later<'a, M: 'static> {
    /// Floating elements: above everything, in the order they come.
    floats: Vec<(&'a Node<M>, f32)>,
    /// Elements gliding to new places: over the ones they cross, below what floats.
    glides: Vec<(&'a Node<M>, f32)>,
}

/// Paints the tree; then what has left it popping out where it was (`exits`); then what is gliding
/// to a new place, the one going farthest last, so it passes over the others; then the floating
/// elements above it all in the order they come, each with what floats inside it above that.
pub(crate) fn paint<M: 'static>(root: &Node<M>, exits: &[Node<M>], scene: &mut Scene, pe: &PaintEnv, inherited: f32) {
    let mut later = Later { floats: Vec::new(), glides: Vec::new() };
    paint_node(root, scene, pe, inherited, &mut later, false);
    for node in exits {
        paint_node(node, scene, pe, inherited, &mut later, true);
    }
    loop {
        let mut glides = std::mem::take(&mut later.glides);
        glides.sort_by(|a, b| a.0.anim.glide_reach.total_cmp(&b.0.anim.glide_reach));
        for (node, alpha) in glides {
            paint_node(node, scene, pe, alpha, &mut later, true);
        }
        let floats = std::mem::take(&mut later.floats);
        if floats.is_empty() {
            break;
        }
        for (node, alpha) in floats {
            paint_node(node, scene, pe, alpha, &mut later, false);
        }
    }
}

/// Room around a transformed element's box that its layer keeps, for its shadow and focus ring.
const LAYER_MARGIN: f32 = 40.0;

/// Paints a node and what is in it; one that is gliding waits for the rest of the tree, unless `now`.
fn paint_node<'a, M: 'static>(node: &'a Node<M>, scene: &mut Scene, pe: &PaintEnv, inherited: f32, later: &mut Later<'a, M>, now: bool) {
    if node.eff.hidden {
        return;
    }
    if node.anim.glide.is_some() && !now {
        later.glides.push((node, inherited));
        return;
    }
    let mut transform = node.transform();
    let press = node.anim.press.value().clamp(0.0, 1.0);
    if node.decor.press_scale != 1.0 && press > 0.0 && !pe.env.prefs.reduce_motion {
        let s = 1.0 + (node.decor.press_scale - 1.0) * press;
        transform.scale = [transform.scale[0] * s, transform.scale[1] * s];
    }
    // Sliding in or out across its side: bent by its motion, and nothing at all when all the way out.
    let sliding = node.elastic.zip(node.anim.slide.as_ref());
    if sliding.is_some_and(|(_, s)| s.value() >= 1.0) {
        return;
    }
    if transform.is_identity() && sliding.is_none() {
        return paint_box(node, scene, pe, inherited, later);
    }
    // Drawn into a layer of its own and laid over the frame transformed. What floats inside it is
    // drawn later, above everything, and does not follow.
    let start = scene.commands.len();
    paint_box(node, scene, pe, inherited, later);
    let commands = scene.commands.split_off(start);
    if !commands.is_empty() {
        let rect = node.rect.snap(pe.env.scale);
        scene.push(Command::Layer(Box::new(LayerCmd {
            bounds: extent(node).inflate(LAYER_MARGIN, LAYER_MARGIN),
            transform: transform.affine(rect),
            opacity: 1.0,
            clip: node.clip,
            elastic: sliding.map(|(edge, s)| Elastic::new(rect, edge, s.value(), s.velocity())),
            fade: [0.0; 2],
            commands,
        })));
    }
}

/// How far a scroll box's content fades in from its top and bottom edges: where it can scroll on that
/// way, as far as it asks and no further than there is to scroll.
fn edge_fade<M: 'static>(node: &Node<M>) -> [f32; 2] {
    let want = node.decor.fade_edges;
    if want <= 0.0 || node.eff.overflow != Overflow::Scroll {
        return [0.0; 2];
    }
    let (at, max) = (node.scroll.offset().y, node.scroll.max.y);
    [want.min(at.max(0.0)), want.min((max - at).max(0.0))]
}

/// Where a node and what it draws inside can reach: its box, and its children's unless it clips
/// them.
fn extent<M: 'static>(node: &Node<M>) -> Rect {
    let mut r = node.rect;
    if node.eff.overflow == Overflow::Visible {
        for child in node.children.iter().filter(|c| !c.eff.hidden && !c.eff.float) {
            r = r.union(extent(child));
        }
    }
    r
}

fn paint_box<'a, M: 'static>(node: &'a Node<M>, scene: &mut Scene, pe: &PaintEnv, inherited: f32, later: &mut Later<'a, M>) {
    let env = pe.env;
    let theme = &*env.theme;
    let palette = &theme.palette;
    let disabled = node.input.disabled;
    let alpha = inherited * (node.anim.opacity.value() * node.pose().opacity).clamp(0.0, 1.0) * if disabled { DISABLED_ALPHA } else { 1.0 };
    if alpha <= 0.0 {
        return;
    }

    let rect = node.rect.snap(env.scale);
    let clips = node.eff.overflow != Overflow::Visible;
    if clips && (rect.is_empty() || node.clip.is_some_and(|c| !c.intersects(rect))) {
        return;
    }

    let radii = node.decor.radius.resolve(theme);
    let smooth = node.decor.radius.smooth(theme);
    // What the node paints inside itself is cut at its own edge too, if it clips.
    let inner_clip = if clips { Some(node.clip.map_or(rect, |c| c.intersection(rect).unwrap_or(Rect::ZERO))) } else { node.clip };
    let look = Look {
        rect,
        content: node.content_rect(rect),
        exact: node.content_rect(node.rect),
        clip: inner_clip,
        radii,
        smooth,
        alpha,
        hover: node.anim.hover.value().clamp(0.0, 1.0),
        press: node.anim.press.value().clamp(0.0, 1.0),
        focus: node.anim.focus.value().clamp(0.0, 1.0),
        focused: pe.focus == Some(node.id),
        disabled,
    };

    // The hover, press and drop tints, composed on their own so a gradient can sit between them and
    // the base fill.
    let glass_float = node.decor.floating_glass && theme.glass.floating;
    let base = if glass_float { vui_core::Color::TRANSPARENT } else { node.base_fill(palette) };
    let mut tint = vui_core::Color::TRANSPARENT;
    for (over, amount) in [
        (node.decor.hover_fill, look.hover),
        (node.decor.press_fill, look.press),
        (node.decor.drop_fill, node.anim.drop.value().clamp(0.0, 1.0)),
    ] {
        if amount > 0.0 && !over.is_none() {
            tint = over.resolve(palette).mul_alpha(amount).over(tint);
        }
    }
    let gradient = node.decor.gradient.as_ref();
    let fill = if gradient.is_some() { base } else { tint.over(base) };
    let border = node.decor.border.map(|(width, color)| Border { width, color: color.resolve(palette).mul_alpha(alpha) });
    let drawn = border.is_some_and(|b| b.width > 0.0 && b.color.a > 0.0);
    // A box that clips holds what is in it inside its edge, so its border goes over that rather than
    // under it: a grid that fills its frame must not hide the frame's left and top.
    let ring_over = clips && drawn;
    // Nothing of this node's own is on screen: skip its box and its widget, but its children may be.
    let on_screen = node.clip.is_none_or(|c| c.intersects(rect));
    if on_screen {
        let fill = fill.mul_alpha(alpha);
        if let Some(shadow) = node.decor.shadow {
            let k = if theme.mode == vui_core::Mode::Dark { 2.5 } else { 1.0 };
            let mut cmd = vui_core::effects::shadow(rect, radii.tl.max(radii.br), shadow.times(k));
            cmd.clip = node.clip;
            cmd.opacity = alpha;
            scene.push(Command::Custom(cmd));
        }
        // A poured box is drawn by its parent's glass.
        if (node.decor.glass || glass_float) && !node.decor.poured {
            let mut glass = node.decor.tuned_glass(&theme.glass);
            let radius = radii.tl.max(radii.br);
            let (rect, radius) = match &node.anim.liquid {
                Some(l) => liquid(node, l, rect, radius, &mut glass),
                None => (rect, radius),
            };
            // A child poured out of this glass is drawn with it, as one shape, while it has any size.
            let poured = (node.decor.glass_pour > 0.0)
                .then(|| node.children.iter().find(|c| c.decor.poured && !c.eff.hidden))
                .flatten()
                .map(|c| (c.rect.snap(env.scale), c.decor.radius.resolve(theme)))
                .filter(|(r, _)| r.w >= 1.0 && r.h >= 1.0);
            let mut cmd = match poured {
                Some((b, rb)) => vui_core::glass::pour(rect, radius, b, rb.tl.max(rb.br), node.decor.glass_pour, &glass),
                None => vui_core::glass::glass(rect, radius, &glass),
            };
            cmd.clip = node.clip;
            cmd.opacity = alpha;
            scene.push(Command::Custom(cmd));
        }
        if ring_over {
            // The fill stops at the border, as it does under a border drawn with it, so the border
            // can go on after the children without piling up on the fill.
            if fill.a > 0.0 {
                let w = border.map_or(0.0, |b| b.width);
                let inner = Corners::new((radii.tl - w).max(0.0), (radii.tr - w).max(0.0), (radii.br - w).max(0.0), (radii.bl - w).max(0.0));
                scene.quad(Quad { rect: rect.deflate(Insets::all(w)), radii: inner, smooth, fill, border: None, clip: node.clip });
            }
        } else if fill.a > 0.0 || drawn {
            scene.quad(Quad { rect, radii, smooth, fill, border, clip: node.clip });
        }
        let radius = radii.tl.max(radii.br);
        if let Some(gradient) = gradient {
            let mut cmd = vui_core::shading::fill(rect, radius, gradient, palette);
            cmd.clip = node.clip;
            cmd.opacity = alpha;
            scene.push(Command::Custom(cmd));
            let tint = tint.mul_alpha(alpha);
            if tint.a > 0.0 {
                scene.quad(Quad { rect, radii, smooth, fill: tint, border: None, clip: node.clip });
            }
        }
        if let Some((width, gradient)) = &node.decor.gradient_border {
            let mut cmd = vui_core::shading::border(rect, radius, *width, gradient, palette);
            cmd.clip = node.clip;
            cmd.opacity = alpha;
            scene.push(Command::Custom(cmd));
        }
        node.widget.paint(&*node.state, &mut look.cx(scene, pe));
    }
    // A scroll box that fades its edges draws what it holds into a layer faded where there is more.
    let fade = edge_fade(node);
    let start = scene.commands.len();
    for child in &node.children {
        if child.eff.float {
            later.floats.push((child, alpha));
        } else {
            paint_node(child, scene, pe, alpha, later, false);
        }
    }
    if fade != [0.0; 2] && scene.commands.len() > start {
        let commands = scene.commands.split_off(start);
        scene.push(Command::Layer(Box::new(LayerCmd { bounds: rect, transform: vui_core::Affine::IDENTITY, opacity: 1.0, clip: inner_clip, elastic: None, fade, commands })));
    }
    if !on_screen {
        return;
    }
    if ring_over {
        scene.quad(Quad { rect, radii, smooth, fill: vui_core::Color::TRANSPARENT, border, clip: node.clip });
    }
    node.widget.paint_over(&*node.state, &mut look.cx(scene, pe));

    if node.decor.focus_ring && look.focus > 0.01 {
        let grow = RING_GAP + RING_WIDTH;
        let ring = Corners::new(radii.tl + grow, radii.tr + grow, radii.br + grow, radii.bl + grow);
        let color = palette.accent.mul_alpha(look.focus * alpha);
        scene.quad(Quad::new(rect.inflate(grow, grow)).radii(ring).smooth(smooth).border(RING_WIDTH, color).clip(node.clip));
    }

    if node.eff.overflow == Overflow::Scroll {
        let visible = node.bars_shown();
        if visible > 0.01 {
            let color = palette.text_3.mul_alpha(0.8 * visible * alpha);
            for axis in [Axis::Y, Axis::X] {
                if let Some(bar) = node.bar(axis) {
                    let t = bar.thumb;
                    scene.quad(Quad::new(t).fill(color).radii(t.w.min(t.h) / 2.0).clip(node.clip));
                }
            }
        }
    }
}

/// The shape liquid glass is drawn in, and its light: stretched along the way it moves and thinned
/// across, swollen while pressed, a pill staying a pill.
fn liquid<M: 'static>(node: &Node<M>, l: &crate::node::Liquid, rect: Rect, radius: f32, glass: &mut vui_core::Glass) -> (Rect, f32) {
    use crate::node::{SWELL, SWELL_MAGNIFY};
    let press = node.anim.press.value().clamp(0.0, 1.0) * glass.motion.clamp(0.0, 1.0);
    let swell = press * SWELL.min(rect.w.min(rect.h) * 0.08);
    let (sx, sy) = (l.stretch[0].value(), l.stretch[1].value());
    let (w, h) = ((rect.w + sx + 2.0 * swell).max(1.0), (rect.h + sy + 2.0 * swell).max(1.0));
    let c = rect.center();
    let shape = Rect { x: c.x - w / 2.0, y: c.y - h / 2.0, w, h };
    let pill = radius >= rect.w.min(rect.h) / 2.0 - 0.5;
    glass.light = l.light();
    glass.magnify += press * SWELL_MAGNIFY;
    (shape, if pill { w.min(h) / 2.0 } else { radius })
}

//! Time passing for a node: hover, press and focus fades, style transitions, scrolling and the
//! scrollbars, stepped by springs.

use super::*;

impl<M: 'static> Node<M> {
    /// True if anything in the subtree has an animation to run: a transition that was just started,
    /// or a widget that says so. The ticks keep it going once they have begun.
    pub fn animating(&self) -> bool {
        let a = &self.anim;
        let springs = [&a.hover, &a.press, &a.focus, &a.drop, &a.opacity];
        springs.iter().any(|s| !s.is_settled())
            || a.width.is_some()
            || a.height.is_some()
            || a.inset.iter().any(Option::is_some)
            || a.rise.is_some()
            || a.slide.is_some()
            || a.fill.is_some()
            || a.transform.is_some()
            || a.glide.is_some()
            || a.liquid.as_ref().is_some_and(|l| l.busy(self.rect))
            || self.decor.motion.as_ref().is_some_and(|k| !k.finished(a.motion))
            || self.widget.animating(&*self.state)
            || self.children.iter().any(Node::animating)
    }

    /// Advances every spring and widget animation by `dt` seconds. Returns true if something in the
    /// subtree now needs a new layout.
    pub fn tick(&mut self, dt: f32, ts: &mut TickState) -> bool {
        let mut layout = false;

        // Fades keep running under Reduce Motion: they move nothing, and a cut is harsher than a fade.
        fade(&mut self.anim.hover, dt, ts);
        fade(&mut self.anim.press, dt, ts);
        fade(&mut self.anim.focus, dt, ts);
        fade(&mut self.anim.drop, dt, ts);
        fade(&mut self.anim.opacity, dt, ts);
        if let Some(l) = self.anim.liquid.as_mut() {
            let g = &ts.env.theme.glass;
            let (motion, base, pointer) = (g.motion.clamp(0.0, 1.0), g.light, ts.pointer);
            l.tick(self.rect, dt, motion, base, pointer, ts);
        }
        if let Some(fill) = self.anim.fill.as_mut() {
            fade(&mut fill.t, dt, ts);
            if fill.t.is_settled() {
                self.anim.fill = None;
            }
        }

        if ts.env.prefs.reduce_motion {
            self.anim.motion = 0.0;
        } else if let Some(k) = &self.decor.motion
            && !k.finished(self.anim.motion)
        {
            self.anim.motion += dt;
            ts.moving = true;
            ts.paint = true;
        }

        if let Some(springs) = self.anim.transform.as_mut() {
            for s in springs.iter_mut() {
                advance(s, dt, ts);
            }
            if springs.iter().all(SpringValue::is_settled) {
                self.anim.transform = None;
                ts.paint = true;
            }
        }

        if let Some(rise) = self.anim.rise.as_mut() {
            if advance(rise, dt, ts) {
                ts.arrange = true;
            }
            // A leaving element stays sunk until it has faded out and gone.
            if rise.is_settled() && !self.leaving {
                self.anim.rise = None;
                ts.arrange = true;
            }
        }

        if let Some(off) = self.anim.glide.as_mut() {
            let mut moved = false;
            for s in off.iter_mut() {
                moved |= advance(s, dt, ts);
            }
            ts.arrange |= moved;
            if off.iter().all(SpringValue::is_settled) {
                self.anim.glide = None;
                ts.arrange = true;
                // What it holds was laid out at the sizes it was drawn at: lay it out again where it
                // has landed, so that its rules match its size there too.
                if self.sized.take().is_some() {
                    layout = true;
                }
            }
        }

        if let Some(slide) = self.anim.slide.as_mut() {
            advance(slide, dt, ts);
            // A leaving element stays out until it is removed.
            if slide.is_settled() && !self.leaving {
                self.anim.slide = None;
                ts.paint = true;
            }
        }

        let mut sized = false;
        let [top, right, bottom, left] = &mut self.anim.inset;
        for slot in [&mut self.anim.width, &mut self.anim.height, top, right, bottom, left] {
            if let Some(a) = slot.as_mut() {
                sized |= advance(a, dt, ts);
                if a.is_settled() {
                    *slot = None;
                    sized = true;
                }
            }
        }
        if sized {
            self.refresh_eff();
            layout = true;
        }

        if self.eff.overflow == Overflow::Scroll {
            let moved_x = advance(&mut self.scroll.x, dt, ts);
            let holding = self.scroll.hold > 0.0 && self.scroll.y.value() > self.scroll.max.y && !ts.env.prefs.reduce_motion;
            let moved_y = if holding {
                self.scroll.hold -= dt;
                ts.moving = true;
                false
            } else {
                self.scroll.hold = 0.0;
                advance(&mut self.scroll.y, dt, ts)
            };
            if moved_x || moved_y {
                ts.arrange = true;
                self.scroll.poke();
            }
            self.scroll.idle += dt;
            let has_bars = self.scroll.max.x > 0.0 || self.scroll.max.y > 0.0;
            let show = has_bars && self.scroll.idle < BAR_HOLD;
            self.scroll.bars.set_target(if show { 1.0 } else { 0.0 });
            advance(&mut self.scroll.bars, dt, ts);
            advance(&mut self.scroll.thick, dt, ts);
            if show {
                ts.moving = true;
            }
        }

        let focused = ts.focus == Some(self.id);
        let mut cx = TickCx {
            env: ts.env,
            time: ts.time,
            window_focused: ts.window_focused,
            focused,
            layout: false,
            paint: false,
            wake: None,
            sent: Vec::new(),
        };
        if self.widget.tick(&mut *self.state, &mut cx, dt) {
            ts.moving = true;
            ts.paint = true;
        }
        layout |= cx.layout;
        ts.paint |= cx.paint;
        ts.sent.append(&mut cx.sent);
        if let Some(w) = cx.wake {
            ts.wake = Some(ts.wake.map_or(w, |old| old.min(w)));
        }

        for child in &mut self.children {
            layout |= child.tick(dt, ts);
        }
        let before = self.children.len();
        self.children.retain(|c| !c.left());
        layout |= self.children.len() != before;
        if layout {
            self.cache.clear();
            ts.layout = true;
        }
        layout
    }
}

impl<M: 'static> Node<M> {
    /// Starts or steers the springs of heights that follow their content (`ease_height`) from what the
    /// content measures now that the tree has been laid out. Says whether any changed, in which case
    /// the tree needs laying out again before it is drawn.
    pub(crate) fn ease_heights(&mut self, env: &mut Env) -> bool {
        let mut changed = false;
        for child in &mut self.children {
            changed |= child.ease_heights(env);
        }
        if self.ease && !self.eff.hidden && !self.leaving {
            changed |= self.ease_height(env);
        }
        if changed {
            self.cache.clear();
        }
        changed
    }

    fn ease_height(&mut self, env: &mut Env) -> bool {
        if self.target.height != Len::Auto {
            self.eased = None;
            return false;
        }
        let w = self.layout.size.w;
        let leaving: Vec<usize> = self.children.iter().enumerate().filter(|(_, c)| c.leaving && !c.eff.hidden).map(|(i, _)| i).collect();
        let h = if self.anim.height.is_none() && leaving.is_empty() {
            self.layout.size.h
        } else {
            // Mid-spring it is drawn at the spring's height, and content on its way out (a fold's
            // body fading as it shuts) keeps its place until it has gone: what the content wants is
            // measured as if it had neither, so the box shrinks while the body fades.
            let shown = self.eff;
            self.eff = self.target;
            for &i in &leaving {
                self.children[i].eff.hidden = true;
            }
            self.cache.clear();
            let input = LayoutInput { known: Pair::new(Some(w), None), parent: Pair::new(Some(w), None), avail: Pair::new(Avail::Definite(w), Avail::MaxContent), mode: Mode::Measure };
            let natural = compute(self, env, input).size.h;
            for &i in &leaving {
                self.children[i].eff.hidden = false;
            }
            self.eff = shown;
            self.cache.clear();
            natural
        };
        let Some((was_w, was_h)) = self.eased.replace((w, h)) else { return false };
        if (h - was_h).abs() <= 0.5 {
            return false;
        }
        // Reflowed to a new width, or motion held still: it is simply that tall now.
        if (w - was_w).abs() > 0.5 || env.prefs.reduce_motion {
            if self.anim.height.take().is_some() {
                self.refresh_eff();
                return true;
            }
            return false;
        }
        let spring = self.transition.unwrap_or(Spring::SMOOTH);
        match self.anim.height.as_mut() {
            Some(a) => a.set_target(h),
            None => {
                let mut a = SpringValue::new(was_h, spring);
                a.set_target(h);
                self.anim.height = Some(a);
            }
        }
        self.refresh_eff();
        true
    }
}

/// Steps a spring of opacity or colour, which only fades: it runs under Reduce Motion too, so an
/// element that would have moved in still fades in. Returns true if its value changed.
pub(crate) fn fade(spring: &mut SpringValue, dt: f32, ts: &mut TickState) -> bool {
    let before = spring.value();
    if spring.step(dt) {
        ts.moving = true;
    }
    let changed = spring.value() != before;
    if changed {
        ts.paint = true;
    }
    changed
}

/// Steps a spring of place, size or shape; under Reduce Motion it jumps to its end. Returns true if
/// its value changed.
pub(crate) fn advance(spring: &mut SpringValue, dt: f32, ts: &mut TickState) -> bool {
    let before = spring.value();
    if ts.env.prefs.reduce_motion {
        spring.snap_to(spring.target());
    } else if spring.step(dt) {
        ts.moving = true;
    }
    let changed = spring.value() != before;
    if changed {
        ts.paint = true;
    }
    changed
}

/// Blends two colours without the dark fringe that mixing straight-alpha colours gives next to
/// transparent ones.
pub(crate) fn mix(a: Color, b: Color, t: f32) -> Color {
    let (pa, pb) = (a.premultiplied(), b.premultiplied());
    let m = |i: usize| pa[i] + (pb[i] - pa[i]) * t;
    let alpha = m(3);
    if alpha <= 0.0 {
        return Color::TRANSPARENT;
    }
    Color::rgba(m(0) / alpha, m(1) / alpha, m(2) / alpha, alpha)
}

pub(crate) fn sides(s: &crate::style::Sides<Len>) -> [Len; 4] {
    [s.top, s.right, s.bottom, s.left]
}

/// Starts, steers or ends the animation of one length, given the old and new values.
pub(crate) fn retarget(current: Option<SpringValue>, old: Len, new: Len, spring: Option<Spring>) -> Option<SpringValue> {
    let (Some(spring), Len::Px(to)) = (spring, new) else {
        return None;
    };
    match (current, old) {
        (Some(mut a), _) => {
            a.spring = spring;
            a.set_target(to);
            Some(a)
        }
        (None, Len::Px(from)) if from != to => {
            let mut a = SpringValue::new(from, spring);
            a.set_target(to);
            Some(a)
        }
        _ => None,
    }
}

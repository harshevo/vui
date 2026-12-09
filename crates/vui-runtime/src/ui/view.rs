//! Taking the app's new element tree: matching it against the old, moving focus into what
//! appeared, and forgetting what left.

use super::*;

impl<M: 'static> Ui<M> {
    /// Installs the tree the app wants on screen. Nodes that match keep their state.
    pub fn set_view(&mut self, view: impl IntoElement<M>) {
        let el = view.into_element();
        self.set_view_inner(el);
        self.focus_arrivals();
    }

    /// Focus moves to an element marked `autofocus` that has just appeared, or into a focus trap
    /// that has just appeared and holds no focus yet.
    pub(crate) fn focus_arrivals(&mut self) {
        let Some(root) = self.root.as_ref() else { return };
        let mut showing = Vec::new();
        find_flagged(root, &mut showing);
        let before = std::mem::replace(&mut self.flagged, showing.iter().copied().collect());
        let arrived = showing.into_iter().filter(|flag| !before.contains(flag));
        let (mut auto, mut trap) = (None, None);
        let mut reveal = Vec::new();
        for (id, flag) in arrived {
            match flag {
                Arrival::Focus => auto = auto.or(Some(id)),
                Arrival::Trap => trap = Some(id),
                Arrival::Reveal => reveal.push(id),
            }
        }
        // Autofocus on a container lands on the first thing inside it that takes focus.
        let auto = auto.and_then(|id| {
            let node = find_id(root, id)?;
            if node.focus_mode() != Focus::Never { Some(id) } else { collect_stops(node).first().map(|s| s.entry) }
        });
        let target = auto.or_else(|| {
            let trap = trap?;
            let node = find_id(root, trap)?;
            if self.core.focus.is_some_and(|f| find_id(node, f).is_some()) {
                return None;
            }
            collect_stops(node).first().map(|s| s.entry)
        });
        if target.is_some() || !reveal.is_empty() {
            self.sync();
            let keyboard = self.core.keyboard;
            if let Some(root) = self.root.as_mut() {
                let mut run = Run { root, core: &mut self.core };
                if let Some(id) = target {
                    run.set_focus(Some(id), keyboard);
                }
                for id in reveal {
                    if let Some(path) = path_of(run.root, id) {
                        let rect = node_at(run.root, &path).rect;
                        run.reveal_now(&path, rect);
                    }
                }
            }
        }
    }

    pub(crate) fn set_view_inner(&mut self, el: crate::element::Element<M>) {
        let core = &mut self.core;
        let mut exits = Vec::new();
        let dirty = match self.root.as_mut() {
            Some(root) if root.widget.widget_type() == el.widget.widget_type() => root.update(el, &mut core.ids, &core.env, &mut exits),
            _ => {
                self.root = Some(Node::build(el, &mut core.ids, &core.env));
                crate::widget::Dirty::Layout
            }
        };
        // What glided and has left pops out where it was, unless it only moved: that is known once
        // the new view is laid out.
        if !core.env.prefs.reduce_motion {
            for mut node in exits {
                node.pop_out();
                core.exits.push(node);
            }
        }
        match dirty {
            crate::widget::Dirty::Layout => {
                core.layout_dirty = true;
                core.glide_check = true;
            }
            crate::widget::Dirty::Paint => core.paint_dirty = true,
            crate::widget::Dirty::None => {}
        }
        // A transition or a widget animation begun by this update needs frames from here on.
        core.animating |= self.root.as_ref().is_some_and(Node::animating);
        // Elements may have been given `on_layout`, which reports their place even if nothing moved,
        // and a drop target under a drag may now answer differently.
        core.places = true;
        core.aim = true;
        self.forget_missing();
    }

    /// Drops every reference to nodes that are no longer in the tree.
    pub(crate) fn forget_missing(&mut self) {
        let core = &mut self.core;
        let Some(root) = self.root.as_ref() else { return };
        let mut live = HashMap::new();
        collect_ids(root, false, &mut live);
        if core.focus.is_some_and(|f| !live.contains_key(&f)) {
            core.focus = None;
            core.focus_visible = false;
            core.out.effects.push(Effect::ImeArea(None));
        }
        core.hover.retain(|id| live.contains_key(id));
        if core.press.as_ref().is_some_and(|p| !live.contains_key(&p.id)) {
            core.press = None;
        }
        if core.bar_drag.as_ref().is_some_and(|d| live.get(&d.id) != Some(&false)) {
            core.bar_drag = None;
        }
        if core.drop_target.is_some_and(|d| !live.contains_key(&d)) {
            core.drop_target = None;
        }
        let blur = core.focus.is_some_and(|id| live.get(&id) == Some(&true));
        let press = core.press.as_ref().filter(|p| live.get(&p.id) == Some(&true))
            .and_then(|p| path_of(root, p.id).map(|path| (path, p.widget)));
        let hover_changed = core.hover.last().is_some_and(|id| live.get(id) == Some(&true));
        let Some(root) = self.root.as_mut() else { return };
        let mut run = Run { root, core };
        if let Some((path, widget)) = press {
            run.core.press = None;
            node_at_mut(run.root, &path).anim.press.set_target(0.0);
            run.core.animating = true;
            if widget {
                run.call(&path, &WidgetEvent::PointerCancelled);
            }
        }
        if blur {
            run.set_focus(None, false);
        }
        if hover_changed {
            run.update_hover(run.core.pointer);
        }
    }
}

/// The live ids and whether they belong to an inert subtree.
fn collect_ids<M: 'static>(node: &Node<M>, inert: bool, out: &mut HashMap<NodeId, bool>) {
    if node.leaving {
        return;
    }
    let inert = inert || node.input.inert;
    out.insert(node.id, inert);
    for child in &node.children {
        collect_ids(child, inert, out);
    }
}

pub(crate) fn clear_caches<M: 'static>(node: &mut Node<M>) {
    node.cache.clear();
    for child in &mut node.children {
        clear_caches(child);
    }
}

use vui_core::{Key as InputKey, pt, rect};

use super::*;

mod draft;
mod notes;
mod panel;

use draft::{Draft, DraftKind};
use notes::{Notes, Target};
use panel::Action;

#[derive(Default)]
pub(super) struct Feedback {
    /// Whether the picker can open at all: off unless the app turns it on
    /// ([`Ui::set_feedback`]) or `VUI_FEEDBACK=1` is set.
    pub enabled: bool,
    pub active: bool,
    window: String,
    pointer: Option<Point>,
    parents: usize,
    top: bool,
    previous_focus: Option<(NodeId, bool)>,
    draft: Option<Draft>,
    notes: Notes,
    review: bool,
    selected: usize,
    copied: bool,
    ime_area: Option<Rect>,
}

impl<M: 'static> Ui<M> {
    /// The window name included in developer feedback exported from this UI.
    pub fn set_feedback_window(&mut self, title: impl Into<String>) {
        self.devtools.feedback.window = title.into();
    }

    pub(super) fn feedback_enabled(&self) -> bool {
        self.devtools.feedback.enabled
    }

    pub(super) fn enable_feedback(&mut self, on: bool) {
        self.devtools.feedback.enabled = on;
        if !on && self.devtools.feedback.active {
            self.set_feedback_active(false);
        }
    }

    pub(super) fn toggle_feedback(&mut self) {
        if self.devtools.feedback.enabled {
            self.set_feedback_active(!self.devtools.feedback.active);
        }
    }

    pub(super) fn feedback_event(&mut self, event: &Event) -> bool {
        if !self.devtools.feedback.enabled {
            return false;
        }
        if let Event::Key(key) = event
            && key.key == InputKey::Character('f')
            && key.mods.cmd
            && key.mods.alt
            && !key.mods.ctrl
            && !key.mods.shift
        {
            if key.pressed && !key.repeat {
                self.toggle_feedback();
            }
            return true;
        }

        if !self.devtools.feedback.active || matches!(event, Event::WindowFocus(_)) {
            return false;
        }

        match event {
            Event::PointerMoved { pos, .. } => self.move_feedback_pointer(*pos),
            Event::PointerLeft => {
                self.devtools.feedback.pointer = None;
                self.devtools.feedback.parents = 0;
            }
            Event::PointerDown {
                pos,
                button: PointerButton::Primary,
                ..
            } => self.feedback_click(*pos),
            Event::Key(key) if key.pressed => self.feedback_key(key),
            Event::Ime(ime) => {
                if let Some(draft) = &mut self.devtools.feedback.draft {
                    draft.ime(ime);
                }
            }
            _ => {}
        }
        self.update_feedback_cursor();
        self.core.paint_dirty = true;
        true
    }

    fn set_feedback_active(&mut self, active: bool) {
        if active && (self.core.press.is_some() || self.core.bar_drag.is_some()) {
            return;
        }
        let feedback = &mut self.devtools.feedback;
        feedback.active = active;
        feedback.parents = 0;
        feedback.copied = false;
        feedback.draft = None;
        feedback.review = false;
        if active {
            feedback.pointer = self.core.pointer;
            feedback.previous_focus = self.core.focus.map(|id| (id, self.core.focus_visible));
            self.core.tip.block();
        } else {
            self.core.pointer = feedback.pointer;
        }
        if feedback.ime_area.take().is_some() {
            self.core.out.effects.push(Effect::ImeArea(None));
        }
        let restore = if active { None } else { feedback.previous_focus.take() };
        if let Some(root) = &mut self.root {
            let restore = restore.filter(|(id, _)| find_id(root, *id).is_some_and(|node| !node.gone()));
            let mut run = Run {
                root,
                core: &mut self.core,
            };
            if active {
                run.set_focus(None, false);
            } else if let Some((id, visible)) = restore {
                run.set_focus(Some(id), visible);
            }
            if !active {
                run.update_hover(run.core.pointer);
            }
        }
        self.core.aim = true;
        self.update_feedback_cursor();
        self.core.paint_dirty = true;
    }

    fn update_feedback_cursor(&mut self) {
        let feedback = &self.devtools.feedback;
        if !feedback.active {
            return;
        }
        let panel = feedback.panel(self.core.size);
        let cursor = match feedback.pointer {
            Some(p) if panel.field.is_some_and(|field| field.contains(p)) => CursorIcon::Text,
            Some(p) if panel.action_at(p).is_some() => CursorIcon::Pointer,
            Some(p) if feedback.picking() && !panel.outer.contains(p) => CursorIcon::Crosshair,
            _ => CursorIcon::Arrow,
        };
        if cursor != self.core.cursor {
            self.core.cursor = cursor;
            self.core.out.effects.push(Effect::Cursor(cursor));
        }
    }

    fn move_feedback_pointer(&mut self, pos: Point) {
        if self.devtools.feedback.parents > 0 {
            let last = self.feedback_hit(self.devtools.feedback.pointer, 0).map(|(_, node)| node.id);
            let current = self.feedback_hit(Some(pos), 0).map(|(_, node)| node.id);
            if last != current {
                self.devtools.feedback.parents = 0;
            }
        }
        self.devtools.feedback.pointer = Some(pos);
    }

    fn feedback_click(&mut self, pos: Point) {
        self.move_feedback_pointer(pos);
        let feedback = &mut self.devtools.feedback;
        let panel = feedback.panel(self.core.size);
        if let Some(action) = panel.action_at(pos) {
            self.feedback_action(action);
        } else if let (Some(draft), Some(field)) = (&mut feedback.draft, panel.field) {
            if field.contains(pos) {
                draft.click(pos, &self.core.env.res.fonts, panel.field_clip());
            }
        } else if feedback.picking() && !panel.outer.contains(pos) {
            self.pick_feedback(pos);
        }
    }

    fn feedback_key(&mut self, key: &KeyEvent) {
        let feedback = &mut self.devtools.feedback;
        if let Some(draft) = &mut feedback.draft {
            match key.key {
                InputKey::Named(NamedKey::Escape) => self.dismiss_feedback_draft(),
                InputKey::Named(NamedKey::Enter) if !key.repeat && !key.mods.shift => self.save_feedback(),
                _ => draft.key(key, &*self.core.clipboard),
            }
            return;
        }

        match key.key {
            InputKey::Character('c') if key.mods.shortcut() && !key.repeat => self.feedback_action(Action::Copy),
            InputKey::Character('z') if key.mods.shortcut() && !key.repeat => self.feedback_action(Action::Undo),
            InputKey::Named(NamedKey::Tab) if !key.repeat && !key.mods.any() => feedback.top = !feedback.top,
            InputKey::Named(NamedKey::Escape) if feedback.review => feedback.review = false,
            InputKey::Named(NamedKey::Escape) => self.set_feedback_active(false),
            _ if feedback.review => self.review_key(key),
            InputKey::Named(NamedKey::ArrowUp) => {
                let max = self
                    .feedback_hit(self.devtools.feedback.pointer, 0)
                    .map_or(0, |(path, _)| path.len());
                self.devtools.feedback.parents = (self.devtools.feedback.parents + 1).min(max);
            }
            InputKey::Named(NamedKey::ArrowDown) => feedback.parents = feedback.parents.saturating_sub(1),
            InputKey::Named(NamedKey::Enter) if !key.repeat => {
                let panel = feedback.panel(self.core.size);
                if let Some(pos) = feedback.pointer.filter(|p| !panel.outer.contains(*p)) {
                    self.pick_feedback(pos);
                }
            }
            _ => {}
        }
    }

    fn review_key(&mut self, key: &KeyEvent) {
        let selected = self.devtools.feedback.selected;
        match key.key {
            InputKey::Named(NamedKey::ArrowUp) => self.feedback_action(Action::Select(selected.saturating_sub(1))),
            InputKey::Named(NamedKey::ArrowDown) => self.feedback_action(Action::Select(selected + 1)),
            InputKey::Named(NamedKey::Enter) if !key.repeat => self.feedback_action(Action::Edit),
            InputKey::Named(NamedKey::Backspace | NamedKey::Delete) if !key.repeat => self.feedback_action(Action::Delete),
            _ => {}
        }
    }

    fn feedback_action(&mut self, action: Action) {
        let feedback = &mut self.devtools.feedback;
        match action {
            Action::Close => self.set_feedback_active(false),
            Action::Review => feedback.review = true,
            Action::Pick => feedback.review = false,
            Action::Select(index) => feedback.select(index),
            Action::Edit => {
                if let Some(note) = feedback.notes.entries.get(feedback.selected) {
                    feedback.draft = Some(Draft::new(DraftKind::Edit(feedback.selected), note.text.clone()));
                }
            }
            Action::Instructions => {
                feedback.draft = Some(Draft::new(DraftKind::Instructions, feedback.notes.instructions.clone()));
            }
            Action::Save => self.save_feedback(),
            Action::Cancel => self.dismiss_feedback_draft(),
            Action::Delete => {
                feedback.notes.delete(feedback.selected);
                feedback.select(feedback.selected);
                feedback.copied = false;
            }
            Action::Clear => {
                feedback.notes.clear();
                feedback.select(0);
                feedback.copied = false;
            }
            Action::Undo => {
                if let Some(index) = feedback.notes.undo() {
                    feedback.select(index);
                }
                feedback.copied = false;
            }
            Action::Copy => {
                if !feedback.notes.entries.is_empty() {
                    self.core.clipboard.set(&feedback.notes.prompt(&feedback.window));
                    feedback.copied = true;
                }
            }
        }
    }

    fn feedback_hit(&self, point: Option<Point>, parents: usize) -> Option<(Vec<usize>, &Node<M>)> {
        let root = self.root.as_ref()?;
        let mut path = hit(root, point?)?;
        path.truncate(path.len().saturating_sub(parents));
        let target = node_at(root, &path);
        Some((path, target))
    }

    fn pick_feedback(&mut self, point: Point) {
        let Some((path, node)) = self.feedback_hit(Some(point), self.devtools.feedback.parents) else {
            return;
        };
        let nodes = chain(self.root.as_ref().expect("hit a node"), &path);
        let mut access = crate::access::AccessInfo::default();
        node.widget.access(&*node.state, &mut access);
        let bounds = node.rect;
        let pad = node.eff.padding;
        let target = Target {
            id: node.id,
            path: nodes.into_iter().map(feedback_name).collect(),
            source: node.source,
            role: node.a11y.role.or(access.role),
            bounds,
            padding: [pad.top, pad.right, pad.bottom, pad.left],
            gap: node.eff.gap,
            point,
            viewport: self.core.size,
            scale: self.core.env.scale,
            mode: self.core.env.theme.mode,
        };
        let feedback = &mut self.devtools.feedback;
        feedback.draft = Some(Draft::new(DraftKind::Add(target), String::new()));
        feedback.copied = false;
    }

    fn dismiss_feedback_draft(&mut self) {
        self.devtools.feedback.draft = None;
        if self.devtools.feedback.ime_area.take().is_some() {
            self.core.out.effects.push(Effect::ImeArea(None));
        }
    }

    fn save_feedback(&mut self) {
        let feedback = &mut self.devtools.feedback;
        if !feedback.draft.as_ref().is_some_and(Draft::can_save) {
            return;
        }
        let draft = feedback.draft.take().expect("checked above");
        let text = draft.text.trim().to_owned();
        match draft.kind {
            DraftKind::Add(target) => {
                feedback.notes.add(target, text);
                feedback.select(feedback.notes.entries.len() - 1);
            }
            DraftKind::Edit(index) => feedback.notes.edit(index, text),
            DraftKind::Instructions => feedback.notes.instruct(text),
        }
        feedback.copied = false;
        self.dismiss_feedback_draft();
    }
}

impl Feedback {
    pub(super) fn new(enabled: bool) -> Feedback {
        Feedback { enabled, ..Feedback::default() }
    }

    fn picking(&self) -> bool {
        !self.review && self.draft.is_none()
    }

    fn select(&mut self, index: usize) {
        self.selected = index.min(self.notes.entries.len().saturating_sub(1));
    }

    fn selected_target(&self) -> Option<&Target> {
        if let Some(draft) = &self.draft {
            return draft.target(&self.notes);
        }
        if self.review {
            return self.notes.entries.get(self.selected).map(|note| &note.target);
        }
        None
    }
}

fn feedback_name<M: 'static>(node: &Node<M>) -> String {
    let name = node.widget.widget_name();
    match &node.key {
        Some(Key::Name(key)) => format!("{name} #{key}"),
        Some(Key::Num(key)) => format!("{name} #{key}"),
        None => name.to_owned(),
    }
}

use vui_core::{Quad, TextStyle};

use super::*;

const SURFACE: Color = Color::rgb8(32, 32, 34);
const FIELD: Color = Color::rgb8(47, 47, 49);
const INK: Color = Color::rgb8(244, 244, 244);
const MUTED: Color = Color::rgb8(181, 181, 184);
const DIM: Color = Color::rgb8(141, 141, 145);
const REMOVE: Color = Color::rgb8(255, 173, 166);
const ROW_STEP: f32 = 52.0;

#[derive(Clone, Copy)]
pub(super) enum Action {
    Close,
    Pick,
    Review,
    Select(usize),
    Edit,
    Instructions,
    Save,
    Cancel,
    Delete,
    Clear,
    Undo,
    Copy,
}

struct Button {
    action: Action,
    bounds: Rect,
    label: &'static str,
    enabled: bool,
}

pub(super) struct Panel {
    pub outer: Rect,
    pub field: Option<Rect>,
    buttons: Vec<Button>,
    rows: Vec<(usize, Rect)>,
    page: Option<(usize, usize)>,
}

impl Panel {
    fn new(size: Size, top: bool, width: f32, height: f32) -> Self {
        let w = (size.w - 24.0).clamp(0.0, width);
        let x = (size.w - w) / 2.0;
        let y = if top { 12.0 } else { (size.h - height - 12.0).max(0.0) };
        let mut panel = Self {
            outer: rect(x, y, w, height),
            field: None,
            buttons: Vec::new(),
            rows: Vec::new(),
            page: None,
        };
        panel.button(Action::Close, "×", rect(x + w - 38.0, y + 7.0, 28.0, 28.0), true);
        panel
    }

    fn button(&mut self, action: Action, label: &'static str, bounds: Rect, enabled: bool) {
        self.buttons.push(Button {
            action,
            bounds,
            label,
            enabled,
        });
    }

    fn footer(&mut self, controls: &[(Action, &'static str, f32, bool)]) -> f32 {
        let mut right = self.outer.x + self.outer.w - 12.0;
        let y = self.outer.y + self.outer.h - 41.0;
        for &(action, label, width, enabled) in controls {
            self.button(action, label, rect(right - width, y, width, 30.0), enabled);
            right -= width + 6.0;
        }
        right
    }

    pub fn action_at(&self, point: Point) -> Option<Action> {
        self.buttons
            .iter()
            .find(|button| button.enabled && button.bounds.contains(point))
            .map(|button| button.action)
            .or_else(|| {
                self.rows
                    .iter()
                    .find(|(_, bounds)| bounds.contains(point))
                    .map(|(i, _)| Action::Select(*i))
            })
    }

    pub fn field_clip(&self) -> Rect {
        let field = self.field.unwrap_or(Rect::ZERO);
        rect(field.x + 10.0, field.y + 7.0, (field.w - 20.0).max(0.0), (field.h - 14.0).max(0.0))
    }
}

impl Feedback {
    pub(super) fn panel(&self, size: Size) -> Panel {
        if let Some(draft) = &self.draft {
            let mut panel = Panel::new(size, self.top, 448.0, 146.0);
            if let Some(target) = draft.target(&self.notes)
                && panel.outer.intersects(target.bounds)
            {
                let alternate = Panel::new(size, !self.top, 448.0, 146.0);
                if !alternate.outer.intersects(target.bounds) {
                    panel = alternate;
                }
            }
            let r = panel.outer;
            panel.field = Some(rect(r.x + 12.0, r.y + 37.0, (r.w - 24.0).max(0.0), 61.0));
            let save = if matches!(draft.kind, DraftKind::Instructions) {
                "Save"
            } else {
                "Save note"
            };
            panel.footer(&[
                (Action::Save, save, 106.0, draft.can_save()),
                (Action::Cancel, "Cancel", 68.0, true),
            ]);
            return panel;
        }

        let n = self.notes.entries.len();
        let copy = if self.copied { "Copied" } else { "Copy all" };
        if !self.review {
            let mut panel = Panel::new(size, self.top, 448.0, 108.0);
            panel.footer(&[(Action::Copy, copy, 106.0, n > 0), (Action::Review, "Review", 72.0, true)]);
            return panel;
        }

        let per_page = (((size.h - 154.0) / ROW_STEP) as usize).clamp(1, 5);
        let page = self.selected.min(n.saturating_sub(1)) / per_page;
        let start = page * per_page;
        let end = (start + per_page).min(n);
        let row_count = (end - start).max(1);
        let mut panel = Panel::new(size, self.top, 504.0, 123.0 + row_count as f32 * ROW_STEP);
        let r = panel.outer;
        panel.button(Action::Pick, "Pick", rect(r.x + r.w - 95.0, r.y + 7.0, 50.0, 28.0), true);
        panel.button(Action::Instructions, "Instructions", rect(r.x + 12.0, r.y + 39.0, 94.0, 28.0), true);
        panel.button(Action::Clear, "Delete all", rect(r.x + r.w - 87.0, r.y + 39.0, 75.0, 28.0), n != 0);
        panel.button(
            Action::Undo,
            "Undo",
            rect(r.x + r.w - 146.0, r.y + 39.0, 53.0, 28.0),
            self.notes.can_undo(),
        );

        for (row, index) in (start..end).enumerate() {
            panel.rows.push((
                index,
                rect(r.x + 12.0, r.y + 76.0 + row as f32 * ROW_STEP, (r.w - 24.0).max(0.0), 46.0),
            ));
        }
        let right = panel.footer(&[
            (Action::Copy, copy, 88.0, n != 0),
            (Action::Delete, "Delete", 60.0, n != 0),
            (Action::Edit, "Edit", 44.0, n != 0),
        ]);
        if n > per_page {
            let y = r.y + r.h - 41.0;
            panel.button(
                Action::Select(start.saturating_sub(per_page)),
                "‹",
                rect(r.x + 12.0, y, 24.0, 30.0),
                start > 0,
            );
            panel.button(Action::Select(end), "›", rect(r.x + 42.0, y, 24.0, 30.0), end < n);
            if right - r.x > 136.0 {
                panel.page = Some((start + 1, end));
            }
        }
        panel
    }
}

impl<M: 'static> Ui<M> {
    pub(in crate::ui) fn paint_feedback(&mut self, scene: &mut Scene) {
        let feedback = &self.devtools.feedback;
        let panel = feedback.panel(self.core.size);
        let hovered = feedback.pointer.filter(|p| !panel.outer.contains(*p));
        let hit = if feedback.picking() {
            self.feedback_hit(hovered, feedback.parents)
        } else {
            None
        };
        let selected = feedback
            .selected_target()
            .and_then(|target| find_id(self.root.as_ref()?, target.id))
            .or_else(|| hit.as_ref().map(|(_, node)| *node))
            .filter(|node| !node.gone());
        if let Some(node) = selected {
            let clip = node.clip.unwrap_or(rect(0.0, 0.0, self.core.size.w, self.core.size.h));
            scene.quad(
                Quad::new(node.rect)
                    .border(2.0, self.core.env.theme.palette.accent)
                    .clip(Some(clip)),
            );
        }

        let r = panel.outer;
        scene.quad(Quad::new(r).fill(SURFACE).radii(12.0));
        let title = match &feedback.draft {
            Some(draft) => draft.target(&feedback.notes).map_or("Prompt instructions", Target::name).to_owned(),
            None if feedback.review => format!("Feedback · {}", feedback.notes.entries.len()),
            None => "UI Feedback".to_owned(),
        };
        let title_width = if feedback.review && feedback.draft.is_none() {
            r.w - 112.0
        } else {
            r.w - 60.0
        };
        label(
            self,
            scene,
            &title,
            rect(r.x + 14.0, r.y + 8.0, title_width.max(0.0), 24.0),
            INK,
            true,
            false,
        );

        let ime_area = if let Some(draft) = &feedback.draft {
            Some(self.paint_feedback_draft(scene, &panel, draft))
        } else if feedback.review {
            self.paint_feedback_review(scene, &panel);
            None
        } else {
            let hint = hit.map_or_else(
                || "Click a widget to add a note".to_owned(),
                |(_, node)| format!("{}  ·  ↑ Parent", feedback_name(node)),
            );
            label(
                self,
                scene,
                &hint,
                rect(r.x + 14.0, r.y + 35.0, (r.w - 28.0).max(0.0), 20.0),
                MUTED,
                false,
                false,
            );
            let n = feedback.notes.entries.len();
            let status = if n == 1 { "1 note".into() } else { format!("{n} notes") };
            label(
                self,
                scene,
                &status,
                rect(r.x + 14.0, r.y + 67.0, (r.w - 216.0).max(0.0), 30.0),
                MUTED,
                false,
                false,
            );
            None
        };

        for button in &panel.buttons {
            draw_button(self, scene, button);
        }
        if self.devtools.feedback.ime_area != ime_area {
            self.devtools.feedback.ime_area = ime_area;
            self.core.out.effects.push(Effect::ImeArea(ime_area));
        }
    }

    fn paint_feedback_review(&self, scene: &mut Scene, panel: &Panel) {
        let feedback = &self.devtools.feedback;
        let r = panel.outer;
        if panel.rows.is_empty() {
            label(
                self,
                scene,
                "Pick a widget to add feedback",
                rect(r.x + 12.0, r.y + 76.0, (r.w - 24.0).max(0.0), 46.0),
                MUTED,
                false,
                true,
            );
        }
        for &(i, bounds) in &panel.rows {
            let note = &feedback.notes.entries[i];
            let selected = i == feedback.selected;
            let hovered = feedback.pointer.is_some_and(|p| bounds.contains(p));
            let fill = if selected {
                Color::rgb8(64, 64, 68)
            } else if hovered {
                Color::rgb8(56, 56, 60)
            } else {
                FIELD
            };
            scene.quad(Quad::new(bounds).fill(fill).radii(7.0));
            let x = bounds.x + 10.0;
            let width = (bounds.w - 20.0).max(0.0);
            let name = format!("{}. {}", i + 1, note.target.name());
            let excerpt = note.text.lines().next().unwrap_or("");
            label(self, scene, &name, rect(x, bounds.y + 4.0, width, 18.0), INK, true, false);
            label(self, scene, excerpt, rect(x, bounds.y + 22.0, width, 18.0), MUTED, false, false);
        }
        if let Some((first, last)) = panel.page {
            label(
                self,
                scene,
                &format!("{first}–{last}"),
                rect(r.x + 73.0, r.y + r.h - 41.0, 52.0, 30.0),
                MUTED,
                false,
                false,
            );
        }
    }

    fn paint_feedback_draft(&self, scene: &mut Scene, panel: &Panel, draft: &Draft) -> Rect {
        let clip = panel.field_clip();
        scene.quad(Quad::new(panel.field.unwrap_or(Rect::ZERO)).fill(FIELD).radii(7.0));
        if draft.is_empty() {
            let placeholder = if matches!(draft.kind, DraftKind::Instructions) {
                "Optional instructions for all notes"
            } else {
                "What should change?"
            };
            label(self, scene, placeholder, rect(clip.x, clip.y, clip.w, 18.0), DIM, false, false);
        }
        let (layout, origin, caret) = draft.layout(&self.core.env.res.fonts, clip);
        if draft.all_selected {
            for selected in layout.selection_rects(0, layout.text().len()) {
                let r = rect(origin.x + selected.x, origin.y + selected.y, selected.w, selected.h);
                scene.quad(Quad::new(r).fill(Color::rgb8(92, 92, 96)).clip(Some(clip)));
            }
        }
        scene.text(layout, origin, INK, Some(clip));
        scene.quad(Quad::new(caret).fill(INK).clip(Some(clip)));
        caret
    }
}

fn draw_button<M: 'static>(ui: &Ui<M>, scene: &mut Scene, button: &Button) {
    let hovered = button.enabled && ui.devtools.feedback.pointer.is_some_and(|p| button.bounds.contains(p));
    let primary = matches!(button.action, Action::Save | Action::Copy) && button.enabled;
    let fill = match (primary, hovered) {
        (true, true) => Color::WHITE,
        (true, false) => INK,
        (false, true) => Color::rgb8(62, 62, 66),
        (false, false) if matches!(button.action, Action::Close) => Color::TRANSPARENT,
        (false, false) => FIELD,
    };
    let color = if !button.enabled {
        DIM
    } else if primary {
        SURFACE
    } else if matches!(button.action, Action::Delete | Action::Clear) {
        REMOVE
    } else {
        INK
    };
    scene.quad(Quad::new(button.bounds).fill(fill).radii(7.0));
    label(ui, scene, button.label, button.bounds, color, true, true);
}

fn label<M: 'static>(ui: &Ui<M>, scene: &mut Scene, text: &str, bounds: Rect, color: Color, emphasis: bool, center: bool) {
    let style = TextStyle::new(12.0, 16.0).weight(if emphasis { 600 } else { 400 }).max_lines(1);
    let layout = ui.core.env.res.fonts.layout_cached(text, &style, Some((bounds.w - 2.0).max(1.0)));
    let x = bounds.x
        + if center {
            ((bounds.w - layout.size().w) / 2.0).max(0.0)
        } else {
            0.0
        };
    let y = bounds.y + (bounds.h - 16.0) / 2.0;
    scene.text(layout, pt(x, y), color, Some(bounds));
}

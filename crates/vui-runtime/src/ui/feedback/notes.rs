use std::fmt::Write as _;

use super::*;

pub(super) struct Target {
    pub id: NodeId,
    pub path: Vec<String>,
    pub source: Option<&'static std::panic::Location<'static>>,
    pub role: Option<crate::access::Role>,
    pub bounds: Rect,
    pub padding: [f32; 4],
    pub gap: Vec2,
    pub point: Point,
    pub viewport: Size,
    pub scale: f32,
    pub mode: Mode,
}

impl Target {
    pub fn name(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }
}

pub(super) struct Note {
    pub target: Target,
    pub text: String,
}

#[derive(Default)]
pub(super) struct Notes {
    pub entries: Vec<Note>,
    pub instructions: String,
    history: Vec<Change>,
}

enum Change {
    Add,
    Edit(usize, String),
    Delete(usize, Note),
    Clear(Vec<Note>),
    Instructions(String),
}

impl Notes {
    pub fn add(&mut self, target: Target, text: String) {
        self.entries.push(Note { target, text });
        self.history.push(Change::Add);
    }

    pub fn edit(&mut self, index: usize, text: String) {
        if let Some(note) = self.entries.get_mut(index)
            && note.text != text
        {
            self.history.push(Change::Edit(index, std::mem::replace(&mut note.text, text)));
        }
    }

    pub fn instruct(&mut self, text: String) {
        if self.instructions != text {
            self.history
                .push(Change::Instructions(std::mem::replace(&mut self.instructions, text)));
        }
    }

    pub fn delete(&mut self, index: usize) {
        if index < self.entries.len() {
            self.history.push(Change::Delete(index, self.entries.remove(index)));
        }
    }

    pub fn clear(&mut self) {
        if !self.entries.is_empty() {
            self.history.push(Change::Clear(std::mem::take(&mut self.entries)));
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn undo(&mut self) -> Option<usize> {
        match self.history.pop()? {
            Change::Add => {
                self.entries.pop();
                self.entries.len().checked_sub(1)
            }
            Change::Edit(index, previous) => {
                self.entries[index].text = previous;
                Some(index)
            }
            Change::Delete(index, note) => {
                self.entries.insert(index, note);
                Some(index)
            }
            Change::Clear(entries) => {
                self.entries = entries;
                Some(0)
            }
            Change::Instructions(previous) => {
                self.instructions = previous;
                None
            }
        }
    }

    pub fn prompt(&self, window: &str) -> String {
        let mut out = String::from("# Implement VUI feedback\n\nApply the UI changes requested below in the current repository.\n");
        if !window.is_empty() {
            writeln!(out, "\nWindow: {}", code(window)).unwrap();
        }
        out.push_str(
            "\n## Instructions\n\n\
             1. Locate each target using its widget path, key, and Rust source. If the source is in a shared widget, trace the call to the application before choosing where to make the change.\n\
             2. Reuse existing VUI components and theme tokens. Keep each change scoped to the requested behavior or appearance.\n\
             3. Verify the result at the recorded viewport and theme when possible, run relevant checks, and report what changed and what you verified.\n"
        );
        if !self.instructions.is_empty() {
            out.push_str("\n## Additional instructions\n\n");
            quote(&mut out, &self.instructions);
        }
        out.push_str("\n## Feedback\n");
        for (i, Note { target, text }) in self.entries.iter().enumerate() {
            let path = target.path.iter().map(|name| code(name)).collect::<Vec<_>>().join(" › ");
            let Rect { x, y, w, h } = target.bounds;
            let [top, right, bottom, left] = target.padding;
            let gap = target.gap;
            let point = target.point;
            let viewport = target.viewport;
            writeln!(out, "\n### {}. {}\n\n**Requested change**\n", i + 1, code(target.name())).unwrap();
            quote(&mut out, text);
            writeln!(out, "\n**Target context**\n\n- Widget path: {path}").unwrap();
            if let Some(source) = target.source {
                writeln!(out, "- Rust source: {}", code(&source.to_string())).unwrap();
            }
            if let Some(role) = target.role {
                writeln!(out, "- Role: {role:?}").unwrap();
            }
            writeln!(
                out,
                "- Bounds: {w:.1} × {h:.1} at ({x:.1}, {y:.1}) logical px\n- Click: ({:.1}, {:.1}) logical px\n\
                 - Padding (top, right, bottom, left): {top:.1}, {right:.1}, {bottom:.1}, {left:.1} logical px\n\
                 - Gap: {:.1} × {:.1} logical px\n- Viewport: {:.1} × {:.1}, {}× scale, {:?} theme",
                point.x, point.y, gap.x, gap.y, viewport.w, viewport.h, target.scale, target.mode
            )
            .unwrap();
        }
        out
    }
}

fn quote(out: &mut String, text: &str) {
    for line in text.lines() {
        writeln!(out, "> {line}").unwrap();
    }
}

fn code(text: &str) -> String {
    let text = text.replace(char::is_control, " ");
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat(longest + 1);
    if longest == 0 {
        format!("{fence}{text}{fence}")
    } else {
        format!("{fence} {text} {fence}")
    }
}

use std::rc::Rc;

use vui_core::{Fonts, TextLayout, TextStyle, pt, rect};

use super::*;

const MAX_CHARS: usize = 2000;
const LINE: f32 = 18.0;

pub(super) enum DraftKind {
    Add(Target),
    Edit(usize),
    Instructions,
}

pub(super) struct Draft {
    pub kind: DraftKind,
    pub text: String,
    caret: usize,
    pub all_selected: bool,
    preedit: String,
}

impl Draft {
    pub fn new(kind: DraftKind, text: String) -> Self {
        Self {
            kind,
            caret: text.len(),
            text,
            all_selected: false,
            preedit: String::new(),
        }
    }

    pub fn target<'a>(&'a self, notes: &'a Notes) -> Option<&'a Target> {
        match &self.kind {
            DraftKind::Add(target) => Some(target),
            DraftKind::Edit(index) => notes.entries.get(*index).map(|note| &note.target),
            DraftKind::Instructions => None,
        }
    }

    pub fn can_save(&self) -> bool {
        self.preedit.is_empty() && (matches!(self.kind, DraftKind::Instructions) || !self.text.trim().is_empty())
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && self.preedit.is_empty()
    }

    fn replace(&mut self, text: &str) {
        if self.all_selected {
            self.text.clear();
            self.caret = 0;
            self.all_selected = false;
        }
        let room = MAX_CHARS.saturating_sub(self.text.chars().count());
        let insert: String = text
            .replace("\r\n", "\n")
            .chars()
            .filter_map(|c| match c {
                '\r' | '\n' => Some('\n'),
                '\t' => Some(' '),
                c if c.is_control() => None,
                c => Some(c),
            })
            .take(room)
            .collect();
        self.text.insert_str(self.caret, &insert);
        self.caret += insert.len();
        self.preedit.clear();
    }

    pub fn ime(&mut self, ime: &ImeEvent) {
        match ime {
            ImeEvent::Preedit { text, .. } => self.preedit = text.chars().take(MAX_CHARS).collect(),
            ImeEvent::Commit(text) => self.replace(text),
            ImeEvent::Cancel => self.preedit.clear(),
        }
    }

    pub fn key(&mut self, key: &KeyEvent, clipboard: &dyn Clipboard) {
        let back = self.text[..self.caret].char_indices().next_back().map_or(0, |(i, _)| i);
        let next = self.caret + self.text[self.caret..].chars().next().map_or(0, char::len_utf8);
        match key.key {
            InputKey::Character('v') if key.mods.shortcut() => {
                if let Some(text) = clipboard.get() {
                    self.replace(&text);
                }
            }
            InputKey::Character('a') if key.mods.shortcut() => self.all_selected = true,
            InputKey::Character(c @ ('c' | 'x')) if key.mods.shortcut() && self.all_selected && !self.text.is_empty() => {
                clipboard.set(&self.text);
                if c == 'x' {
                    self.replace("");
                }
            }
            InputKey::Named(NamedKey::Enter) if key.mods.shift && self.preedit.is_empty() => self.replace("\n"),
            InputKey::Named(NamedKey::Backspace | NamedKey::Delete) if self.all_selected => self.replace(""),
            InputKey::Named(NamedKey::Backspace) => {
                self.text.drain(back..self.caret);
                self.caret = back;
            }
            InputKey::Named(NamedKey::Delete) => {
                self.text.drain(self.caret..next);
            }
            InputKey::Named(named @ (NamedKey::ArrowLeft | NamedKey::ArrowRight | NamedKey::Home | NamedKey::End)) => {
                self.caret = match named {
                    NamedKey::ArrowLeft if !self.all_selected => back,
                    NamedKey::ArrowRight if !self.all_selected => next,
                    NamedKey::ArrowLeft | NamedKey::Home => 0,
                    _ => self.text.len(),
                };
                self.all_selected = false;
            }
            _ if !key.mods.shortcut() && !key.mods.ctrl => {
                if let Some(text) = &key.text {
                    self.replace(text);
                }
            }
            _ => {}
        }
    }

    pub fn click(&mut self, pos: Point, fonts: &Fonts, clip: Rect) {
        if self.preedit.is_empty() {
            let (layout, origin, _) = self.layout(fonts, clip);
            self.caret = layout.hit(pt(pos.x - origin.x, pos.y - origin.y));
            self.all_selected = false;
        }
    }

    pub fn layout(&self, fonts: &Fonts, clip: Rect) -> (Rc<TextLayout>, Point, Rect) {
        let mut text = self.text.clone();
        text.insert_str(self.caret, &self.preedit);
        let layout = fonts.layout_cached(&text, &TextStyle::new(13.0, LINE), Some(clip.w.max(1.0)));
        let caret = layout.caret_rect(self.caret + self.preedit.len());
        let offset = (caret.y + caret.h - clip.h).max(0.0);
        let origin = pt(clip.x, clip.y - offset);
        let caret = rect(origin.x + caret.x.min((clip.w - 1.0).max(0.0)), origin.y + caret.y, 1.0, caret.h);
        (layout, origin, caret)
    }
}

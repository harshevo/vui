//! A stat card: one figure, large and light, with its name over it and how it moved beside it.
//!
//! ```text
//!  ╭──────────────────────────╮
//!  │ FII net, today           │
//!  │                          │
//!  │ −2,410  ↓ 38%            │
//!  │ ₹ crore · 20 Nov         │
//!  ╰──────────────────────────╯
//! ```

use vui_core::{Fill, Shadow, Tone};
use vui_runtime::{Align, Builder, Div, Element, IntoElement, Parent, Radius, Styled, column, label, row, small};

/// Which way a figure moved, for its chip's colour: up is success, down danger.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Trend {
    Up,
    Down,
    Flat,
}

impl Trend {
    /// The trend of a signed number.
    pub fn of(v: f64) -> Trend {
        if v > 0.0 {
            Trend::Up
        } else if v < 0.0 {
            Trend::Down
        } else {
            Trend::Flat
        }
    }

    fn tone(self) -> Tone {
        match self {
            Trend::Up => Tone::Success,
            Trend::Down => Tone::Danger,
            Trend::Flat => Tone::Text2,
        }
    }

    fn arrow(self) -> &'static str {
        match self {
            Trend::Up => "↑ ",
            Trend::Down => "↓ ",
            Trend::Flat => "",
        }
    }
}

/// See [`stat_card`].
pub struct StatCard<M: 'static> {
    title: String,
    value: String,
    tone: Option<Tone>,
    delta: Option<(String, Trend)>,
    note: Option<String>,
    footer: Option<Element<M>>,
    key: Option<vui_runtime::Key>,
}

/// A card with one figure: `title` over `value`, which is drawn large and light.
pub fn stat_card<M: 'static>(title: impl Into<String>, value: impl Into<String>) -> StatCard<M> {
    StatCard { title: title.into(), value: value.into(), tone: None, delta: None, note: None, footer: None, key: None }
}

impl<M: 'static> StatCard<M> {
    /// How the figure moved, in a tinted chip beside it: `delta("204%", Trend::Up)`.
    pub fn delta(mut self, text: impl Into<String>, trend: Trend) -> Self {
        self.delta = Some((text.into(), trend));
        self
    }

    /// The figure in a colour of its own: a loss in the danger colour.
    pub fn value_tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// A line under the figure: its unit, its date.
    pub fn note(mut self, text: impl Into<String>) -> Self {
        self.note = Some(text.into());
        self
    }

    /// Something at the foot of the card: a link to more.
    pub fn footer(mut self, element: impl IntoElement<M>) -> Self {
        self.footer = Some(element.into_element());
        self
    }

    pub fn key(mut self, key: impl Into<vui_runtime::Key>) -> Self {
        self.key = Some(key.into());
        self
    }
}

/// A chip of tinted text: a change, a status.
pub fn trend_chip<M: 'static>(text: impl Into<String>, trend: Trend) -> Div<M> {
    let tone = trend.tone();
    row().shrink(0.0).padding_x(8.0).padding_y(2.0).rounded(Radius::Control).bg(Fill::Tone(tone, 0.12)).child(small(format!("{}{}", trend.arrow(), text.into())).color(tone).weight(500).max_lines(1))
}

impl<M: 'static> IntoElement<M> for StatCard<M> {
    fn into_element(self) -> Element<M> {
        let StatCard { title, value, tone, delta, note, footer, key } = self;
        let figure = row()
            .gap(12.0)
            .align_items(Align::Center)
            .min_width(0.0)
            .children((label(value).font_size(44.0).weight(300).color(tone.unwrap_or(Tone::Text)).max_lines(1).shrink(1.0).min_width(0.0), delta.map(|(text, trend)| trend_chip(text, trend))));
        let mut card = stat_frame().gap(8.0).children((label(title).color(Tone::Text2).max_lines(1), figure, note.map(|n| small(n).color(Tone::Text3).max_lines(1))));
        if let Some(footer) = footer {
            card = card.child(footer);
        }
        if let Some(key) = key {
            card = card.key(key);
        }
        card.into_element()
    }
}

/// The card a stat sits on: a raised, softly shadowed tile. Other cards of a dashboard can wear it
/// so they match.
pub fn stat_frame<M: 'static>() -> Div<M> {
    column().padding(16.0).min_width(0.0).rounded(Radius::Card).bg(Fill::Tone(Tone::Raised, 0.6)).shadow(Shadow::SOFT)
}

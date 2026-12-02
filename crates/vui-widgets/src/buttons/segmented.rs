//! A segmented control: a few choices side by side, exactly one of them chosen. Two looks: the
//! chosen one tinted in the accent ([`segmented`]), or lifted out of the track as a white key with a
//! soft shadow, its words in their own colour, every segment as wide as the others
//! ([`segmented_lifted`]), as macOS draws one.

use std::rc::Rc;

use vui_core::{Fill, Shadow, Spring, TextRole, Tone};
use vui_runtime::{Builder, Div, Focus, FocusGroup, Parent, Radius, Role, Styled, row};

use crate::data::item::{Height, Item, Place, Spec};

/// How tall a segment is: the track is 2 points bigger on every side.
const SEGMENT_HEIGHT: f32 = 28.0;
const TRACK_PAD: f32 = 2.0;

/// How a segmented control is drawn.
#[derive(Copy, Clone)]
struct Look {
    /// The chosen segment a white key above the track, not a tint of the accent.
    lifted: bool,
    /// How tall each segment is.
    height: f32,
}

/// A lifted segment's corner; the track's is this and its padding, so the two run together.
const LIFTED_RADIUS: f32 = 8.0;

const TINTED: Look = Look { lifted: false, height: SEGMENT_HEIGHT };

/// The choices as segments on a grey track. The chosen one is lifted out in the field colour. The
/// control is one Tab stop; the arrow keys move between segments and choose as they go.
pub fn segmented<M: 'static, T: PartialEq + Clone + 'static>(
    options: impl IntoIterator<Item = (T, String)>,
    selected: &T,
    on_select: impl Fn(T) -> M + 'static,
) -> Div<M> {
    build(options.into_iter().map(|(value, label)| (value, label, None, None)), selected, on_select, TINTED)
}

/// Like [`segmented`], with the track keyed `key` and each segment `{key}-{id}`, so tests and
/// assistive tools can find one choice: `(value, id, label)`.
pub fn segmented_keyed<M: 'static, T: PartialEq + Clone + 'static>(
    key: &str,
    options: impl IntoIterator<Item = (T, String, String)>,
    selected: &T,
    on_select: impl Fn(T) -> M + 'static,
) -> Div<M> {
    build(options.into_iter().map(|(value, id, label)| (value, label, Some(format!("{key}-{id}")), None)), selected, on_select, TINTED).key(key.to_string())
}

/// The lifted look: the chosen segment a key ([`Tone::Raised`]) standing out of the track with a
/// soft shadow, its words in its own tone (`(value, id, label, tone)`; none is the text colour) and
/// the others' in the secondary text colour. Every segment takes an equal share of the track, which
/// fills the width it is given; `height` is each segment's. Keyed as [`segmented_keyed`].
pub fn segmented_lifted<M: 'static, T: PartialEq + Clone + 'static>(
    key: &str,
    options: impl IntoIterator<Item = (T, String, String, Option<Tone>)>,
    selected: &T,
    height: f32,
    on_select: impl Fn(T) -> M + 'static,
) -> Div<M> {
    build(options.into_iter().map(|(value, id, label, tone)| (value, label, Some(format!("{key}-{id}")), tone)), selected, on_select, Look { lifted: true, height: height.max(20.0) })
        .key(key.to_string())
}

fn build<M: 'static, T: PartialEq + Clone + 'static>(
    options: impl IntoIterator<Item = (T, String, Option<String>, Option<Tone>)>,
    selected: &T,
    on_select: impl Fn(T) -> M + 'static,
    look: Look,
) -> Div<M> {
    let on_select = Rc::new(on_select);
    let mut track = row::<M>()
        .padding(TRACK_PAD)
        .gap(TRACK_PAD)
        .bg(Tone::Wash)
        .rounded(Radius::Control)
        .focus_group(FocusGroup::horizontal())
        .role(Role::Group)
        .align_self(vui_runtime::Align::Start);
    if look.lifted {
        track = track.align_self(vui_runtime::Align::Stretch).rounded(Radius::Px(LIFTED_RADIUS + TRACK_PAD));
    }
    for (value, label, key, tone) in options {
        let chosen = value == *selected;
        let mut spec = Spec::new(label, Role::RadioButton);
        spec.weight = 500;
        spec.text = TextRole::Body;
        spec.height = Height::Content;
        spec.place = Place::Center;
        spec.label_color = match (look.lifted, chosen) {
            (false, true) => Tone::Accent,
            (true, true) => tone.unwrap_or(Tone::Text),
            (_, false) => Tone::Text2,
        }
        .into();
        if look.lifted {
            spec.weight = 600;
        }
        spec.toggled = Some(chosen);
        spec.focus = Focus::Keyboard;
        let pick = {
            let on_select = on_select.clone();
            let value = value.clone();
            move || on_select(value.clone())
        };
        // Lifted segments share the track equally, so their words need little room either side.
        let segment = Item::from_spec(spec).height(look.height).padding_x(if look.lifted { 4.0 } else { 12.0 });
        let segment = if look.lifted {
            // A key standing out of the track: white in light, a step lighter than the sheet in dark,
            // a soft shadow, and corners that run with the track's.
            let segment = segment.grow(1.0).basis(0.0).min_width(0.0).rounded(Radius::Px(LIFTED_RADIUS));
            if chosen { segment.bg(Tone::Raised).shadow(Shadow::SOFT) } else { segment.bg(Fill::NONE) }
        } else {
            segment.rounded(Radius::Px(6.0)).bg(if chosen { Fill::Tone(Tone::Accent, 0.14) } else { Fill::NONE })
        };
        let segment = segment.hover_bg(if chosen { Fill::NONE } else { Fill::from(Tone::Hover) }).transition(Spring::SNAPPY).tab_default(chosen).select_on_arrow(pick.clone()).on_click_with(pick);
        let segment = match key {
            Some(key) => segment.key(key),
            None => segment,
        };
        track = track.child(segment);
    }
    track
}

//! The one colour palette every theme is made from: ramps of ten steps from 50
//! (palest) to 900 (deepest). Paper is the canvas, Stone the surface, Slate muted text, Graphite
//! ink, Mist a cool neutral grey, Indigo the primary colour, and Sky, Coral, Amber, Sage and Crimson
//! say info, accent, warning, success and danger. Pitch Black pairs a neutral black canvas with
//! orange. [`THEMES`] has six light and six dark themes. [`Theme::light`] is Paper and [`Theme::dark`] Graphite.

use crate::color::Color;
use crate::theme::{Mode, Theme};

/// A colour's ten steps, 50, 100, 200 … 900, as `0xRRGGBB`.
pub type Ramp = [u32; 10];

pub const PAPER: Ramp = [0xF3F1EC, 0xEDEBE6, 0xD9D7D2, 0xBFBDB9, 0xA3A19D, 0x888681, 0x6D6C67, 0x54524E, 0x3C3A36, 0x252420];
pub const STONE: Ramp = [0xFBF6ED, 0xEFEBE2, 0xDAD6CD, 0xC1BDB5, 0xA5A199, 0x89867E, 0x6F6B63, 0x56524B, 0x3D3A33, 0x27241D];
pub const SLATE: Ramp = [0xF3F7FE, 0xE7EBF3, 0xD3D8E0, 0xB9BEC6, 0x9DA2A9, 0x82868E, 0x6B6F76, 0x4F5359, 0x373B41, 0x21242A];
pub const GRAPHITE: Ramp = [0xF8F7F4, 0xECEBE8, 0xD9D7D4, 0xBFBDBB, 0xA3A19F, 0x878683, 0x6D6C69, 0x535250, 0x3B3A38, 0x1F1E1C];
/// A cool, barely green grey with near-black ink: soft grey cards on a darker grey canvas, as in a
/// desk of raised panels.
pub const MIST: Ramp = [0xF5F6F5, 0xECEDEC, 0xDCDEDD, 0xC3C5C4, 0xA6A8A7, 0x8A8C8B, 0x6F7170, 0x555756, 0x3B3C3C, 0x242526];
pub const INDIGO: Ramp = [0xF4F7FF, 0xE4EBFE, 0xC9D6FE, 0xA5BBFF, 0x7E9AFF, 0x5B7BFA, 0x3A4FD1, 0x3245AC, 0x202E84, 0x10175F];
pub const SKY: Ramp = [0xF0F8FE, 0xDBEEFE, 0xB5DDFF, 0x8EC4F1, 0x6BA8D9, 0x4C93C9, 0x3071A1, 0x1E5780, 0x153F5E, 0x0C2A40];
pub const CORAL: Ramp = [0xFFF4F1, 0xFFE4DE, 0xFEC9BD, 0xFFA28C, 0xEC7E65, 0xE2664B, 0xB1432C, 0x8D2E1A, 0x67200F, 0x441306];
pub const AMBER: Ramp = [0xFFF5E8, 0xFFE7C7, 0xFCD090, 0xE5B46C, 0xE0A23A, 0xB27901, 0x906102, 0x6F4A03, 0x4F3402, 0x332101];
pub const SAGE: Ramp = [0xEBFDE8, 0xDEF2DB, 0xCADFC6, 0xAEC5AB, 0x90AA8D, 0x6E8A6A, 0x5B7457, 0x445941, 0x2F3E2D, 0x1C261B];
pub const CRIMSON: Ramp = [0xFEF4F3, 0xFFE4E1, 0xFFC8C3, 0xFFA099, 0xF17771, 0xD95450, 0xC23B3B, 0x912727, 0x661A1A, 0x420F0F];
const PITCH: Ramp = [0xF5F5F5, 0xE6E6E6, 0xD4D4D4, 0xBBBBBB, 0x9D9D9D, 0x777777, 0x595959, 0x3A3A3A, 0x242424, 0x000000];
const ORANGE: Ramp = [0xFFF5EB, 0xFFE6CE, 0xFFCCA0, 0xFFAE6B, 0xFF9234, 0xE87317, 0xB6530B, 0x8C3C07, 0x622903, 0x3D1802];

/// The palette's colours by name, in their order.
pub const ALL: [(&str, Ramp); 13] = [
    ("paper", PAPER),
    ("stone", STONE),
    ("slate", SLATE),
    ("graphite", GRAPHITE),
    ("mist", MIST),
    ("indigo", INDIGO),
    ("sky", SKY),
    ("coral", CORAL),
    ("amber", AMBER),
    ("sage", SAGE),
    ("crimson", CRIMSON),
    ("pitch-black", PITCH),
    ("orange", ORANGE),
];

/// Step `step` (50, 100 … 900) of `ramp`.
pub fn tone(ramp: Ramp, step: u16) -> Color {
    let i = if step < 100 { 0 } else { (step / 100).min(9) as usize };
    Color::hex(ramp[i])
}

/// One of the palette's themes: a colour's ramp tints the sheet, the canvas and the text, and the
/// accent is the step that suits it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PaletteTheme {
    /// What a settings file says: lower case.
    pub id: &'static str,
    pub name: &'static str,
    pub mode: Mode,
    /// The ramp the surfaces and text are drawn from.
    pub tint: Ramp,
    /// The one accent: a ramp and its step.
    pub accent: (Ramp, u16),
}

const fn look(id: &'static str, name: &'static str, mode: Mode, tint: Ramp, accent: (Ramp, u16)) -> PaletteTheme {
    PaletteTheme { id, name, mode, tint, accent }
}

/// Every theme, the six light ones first. Paper is [`Theme::light`] and Graphite [`Theme::dark`].
pub const THEMES: [PaletteTheme; 12] = [
    look("paper", "Paper", Mode::Light, PAPER, (INDIGO, 600)),
    look("stone", "Stone", Mode::Light, STONE, (CORAL, 600)),
    look("sky", "Sky", Mode::Light, SKY, (SKY, 700)),
    look("coral", "Coral", Mode::Light, CORAL, (CORAL, 700)),
    look("amber", "Amber", Mode::Light, AMBER, (AMBER, 700)),
    // Mist's one accent is its own ink: what is picked is raised and dark, not coloured.
    look("mist", "Mist", Mode::Light, MIST, (MIST, 900)),
    look("slate", "Slate", Mode::Dark, SLATE, (SKY, 400)),
    look("graphite", "Graphite", Mode::Dark, GRAPHITE, (INDIGO, 400)),
    look("indigo", "Indigo", Mode::Dark, INDIGO, (INDIGO, 300)),
    look("sage", "Sage", Mode::Dark, SAGE, (SKY, 300)),
    look("crimson", "Crimson", Mode::Dark, CRIMSON, (AMBER, 400)),
    look("pitch-black", "Pitch Black", Mode::Dark, PITCH, (ORANGE, 400)),
];

/// The theme `id` names.
pub fn find(id: &str) -> Option<&'static PaletteTheme> {
    THEMES.iter().find(|t| t.id == id)
}

/// The theme `id` names, built.
pub fn theme(id: &str) -> Option<Theme> {
    find(id).map(PaletteTheme::theme)
}

impl PaletteTheme {
    /// The theme, built by the same rules for every colour:
    ///
    /// - Light: the sheet is the ramp's 50, the canvas a step down (between 100 and 300, just far
    ///   enough for a card to lift off it), ink the ramp's 900, secondary text 700, hints 600.
    /// - Dark: the canvas is the ramp's 900 (a colourful one a third of the way to Graphite 900, so
    ///   a whole window of it stays calm), the sheet a step up toward 800, text the ramp's 50,
    ///   secondary text 300, hints 400. A colourful theme's secondary text and hints lean grey.
    /// - Status keeps its meaning in every theme: success Sage, danger Crimson, warning Amber, and
    ///   Coral, Sky and Indigo for the colours beside the accent.
    ///
    /// Every colour is then moved only as far as it must to read at AA on both the sheet and the canvas.
    pub fn theme(&self) -> Theme {
        let r = |step: u16| tone(self.tint, step);
        let light = self.mode == Mode::Light;
        let mut t = Theme::base(self.mode, Theme::seed(self.mode));
        let p = &mut t.palette;
        let (bg, side) = if light {
            let bg = r(50);
            (bg, step_until(bg, &[r(100), r(200), r(300)], DEPTH))
        } else {
            let canvas = if neutral(self.tint) { r(900) } else { r(900).lerp(tone(GRAPHITE, 900), 0.35) };
            (step_until(canvas, &[canvas.lerp(r(800), 0.5), r(800)], DEPTH), canvas)
        };
        let (bg, side) = (snap(bg), snap(side));
        p.bg = bg;
        p.side = side;
        let on = [bg, side];
        // Secondary text and hints of a colourful theme are mostly grey, so they never read as the
        // accent or a status colour (Crimson's 400 is danger's own red).
        let quiet = |step: u16| if neutral(self.tint) { r(step) } else { r(step).lerp(tone(GRAPHITE, step), 0.65) };
        let (text, text_2, text_3) = if light { (r(900), quiet(700), quiet(600)) } else { (r(50), quiet(300), quiet(400)) };
        p.text = reads(text, &on, 12.0, light);
        p.text_2 = reads(text_2, &on, 7.0, light);
        p.text_3 = reads(text_3, &on, 4.6, light);
        if p.text_3.contrast_ratio(bg) >= p.text_2.contrast_ratio(bg) {
            p.text_2 = reads(p.text_2, &on, p.text_3.contrast_ratio(bg) + 1.5, light);
        }
        let ink = p.text;
        let (wash, hover) = if light { (0.06, 0.04) } else { (0.08, 0.05) };
        p.wash = ink.with_alpha(wash);
        p.hover = ink.with_alpha(hover);
        p.field = ink.with_alpha(hover);
        p.line = if light { side.lerp(ink, 0.08) } else { bg.lerp(ink, 0.10) };
        p.track_off = if light { side.lerp(ink, 0.18) } else { bg.lerp(ink, 0.24) };
        p.knob = if light { Color::WHITE } else { r(100) };
        p.raised = if light { Color::WHITE } else { bg.lerp(ink, 0.16) };
        p.ring = if light { Color::BLACK.with_alpha(0.08) } else { Color::WHITE.with_alpha(0.10) };

        let (ramp, step) = self.accent;
        p.accent = reads(tone(ramp, step), &on, 4.5, light);
        p.on_accent = label_on(p.accent, &[Color::WHITE, side, r(900), Color::BLACK]);
        let (good, bad, warn, more) = if light { (700, 700, 600, 600) } else { (400, 400, 400, 400) };
        p.success = reads(tone(SAGE, good), &on, 4.5, light);
        p.danger = reads(tone(CRIMSON, bad), &on, 4.5, light);
        p.on_danger = label_on(p.danger, &[Color::WHITE, side, Color::BLACK]);
        p.warning = reads(tone(AMBER, warn), &[bg], 3.0, light);
        p.orange = reads(tone(CORAL, more), &[bg], 3.0, light);
        p.blue = reads(tone(SKY, more), &[bg], 3.0, light);
        p.purple = reads(tone(INDIGO, if light { 500 } else { 300 }), &[bg], 3.0, light);
        // Every colour a real #RRGGBB, so what is drawn, faded or compared is exactly the theme's.
        for c in [&mut p.text, &mut p.text_2, &mut p.text_3, &mut p.line, &mut p.track_off, &mut p.knob, &mut p.accent, &mut p.on_accent, &mut p.success, &mut p.danger, &mut p.on_danger, &mut p.warning, &mut p.orange, &mut p.blue, &mut p.purple] {
            *c = snap(*c);
        }
        p.wash = p.text.with_alpha(wash);
        p.hover = p.text.with_alpha(hover);
        p.field = p.text.with_alpha(hover);
        t.glass.tint = bg;
        t.ext.set("surface", bg);
        t
    }
}

/// `c` rounded to the nearest 8-bit colour.
fn snap(c: Color) -> Color {
    let [r, g, b, _] = c.to_rgba8();
    Color::rgb8(r, g, b).with_alpha(c.a)
}

/// How far a card's sheet stands off the canvas, as a contrast ratio.
const DEPTH: f32 = 1.16;

fn neutral(ramp: Ramp) -> bool {
    [PAPER, STONE, SLATE, GRAPHITE, MIST, PITCH].contains(&ramp)
}

/// The first colour along `steps` (blending between them) that stands `depth`:1 off `from`.
fn step_until(from: Color, steps: &[Color], depth: f32) -> Color {
    let mut last = from;
    for &next in steps {
        for i in 1..=20 {
            let c = last.lerp(next, i as f32 / 20.0);
            if c.contrast_ratio(from) >= depth {
                return c;
            }
        }
        last = next;
    }
    last
}

/// `c` moved toward black (on a light page) or white (on a dark one) until it reads on every colour
/// in `on` at `min`:1; unmoved when it already does.
fn reads(c: Color, on: &[Color], min: f32, light: bool) -> Color {
    let end = if light { Color::BLACK } else { Color::WHITE };
    for i in 0..=40 {
        let moved = c.lerp(end, i as f32 / 40.0);
        if on.iter().all(|b| moved.contrast_ratio(*b) >= min) {
            return moved;
        }
    }
    end
}

/// The first of `labels` that reads on `fill` at AA, else the one that reads best.
fn label_on(fill: Color, labels: &[Color]) -> Color {
    labels.iter().copied().find(|l| l.contrast_ratio(fill) >= 4.5).unwrap_or_else(|| {
        labels.iter().copied().fold(Color::WHITE, |best, l| if l.contrast_ratio(fill) > best.contrast_ratio(fill) { l } else { best })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ramp_runs_from_pale_to_deep() {
        for (name, ramp) in ALL {
            for w in ramp.windows(2) {
                assert!(Color::hex(w[0]).luminance() > Color::hex(w[1]).luminance(), "{name}: {:06X} then {:06X}", w[0], w[1]);
            }
        }
        assert_eq!(tone(INDIGO, 600), Color::hex(0x3A4FD1));
        assert_eq!(tone(PAPER, 50), Color::hex(0xF3F1EC));
    }

    #[test]
    fn six_light_six_dark_every_one_at_aa_with_depth() {
        assert_eq!(THEMES.iter().filter(|t| t.mode == Mode::Light).count(), 6);
        assert_eq!(THEMES.iter().filter(|t| t.mode == Mode::Dark).count(), 6);
        for (i, t) in THEMES.iter().enumerate() {
            assert_eq!(THEMES.iter().position(|o| o.id == t.id), Some(i), "{} twice", t.id);
            let th = t.theme();
            let p = &th.palette;
            assert_eq!(th.mode, t.mode);
            for (name, ink, min) in [("text", p.text, 12.0), ("text_2", p.text_2, 7.0), ("text_3", p.text_3, 4.5), ("accent", p.accent, 4.5), ("success", p.success, 4.5), ("danger", p.danger, 4.5)] {
                for (page, on) in [("sheet", p.bg), ("canvas", p.side)] {
                    let r = ink.contrast_ratio(on);
                    assert!(r >= min, "{}: {name} on the {page} is {r:.2}", t.id);
                }
            }
            assert!(p.on_accent.contrast_ratio(p.accent) >= 4.5, "{}: label on the accent", t.id);
            assert!(p.on_danger.contrast_ratio(p.danger) >= 4.5, "{}: label on danger", t.id);
            for (name, c) in [("blue", p.blue), ("purple", p.purple), ("orange", p.orange), ("warning", p.warning)] {
                assert!(c.contrast_ratio(p.bg) >= 3.0, "{}: {name}", t.id);
            }
            assert!(p.bg.luminance() > p.side.luminance() && p.bg.contrast_ratio(p.side) >= 1.12, "{}: the sheet lifts off the canvas", t.id);
            assert!(p.text_3.contrast_ratio(p.bg) < p.text_2.contrast_ratio(p.bg), "{}: hints below secondary text", t.id);
        }
        assert_eq!(theme("paper").unwrap().palette, Theme::light().palette);
        assert_eq!(theme("graphite").unwrap().palette, Theme::dark().palette);
        assert_eq!(crate::look::named("crimson", Mode::Light).map(|t| t.mode), Some(Mode::Dark), "a palette theme keeps its own mode");
        assert!(THEMES.iter().all(|t| crate::look::THEMES.contains(&t.id)), "the look store knows every one");
    }
}

//! Design tokens.
//!
//! A `Theme` is plain data: change a value and every widget follows. The defaults are the vmac design
//! language: quiet neutral surfaces (a white sheet on a pale canvas, or a dark sheet on a darker one),
//! text in three greys, one soft indigo accent, red only for irreversible actions, soft fills instead of
//! outlines, pill-shaped buttons, Inter at three sizes, and an 8-point spacing scale.

use crate::anim::Spring;
use crate::color::Color;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Light,
    Dark,
}

/// The spacing scale in logical pixels. Gaps and padding come from here and nowhere else.
pub mod space {
    pub const S4: f32 = 4.0;
    pub const S8: f32 = 8.0;
    pub const S12: f32 = 12.0;
    pub const S16: f32 = 16.0;
    pub const S24: f32 = 24.0;
    pub const S32: f32 = 32.0;
    pub const S48: f32 = 48.0;
    pub const S64: f32 = 64.0;
    pub const SCALE: [f32; 8] = [S4, S8, S12, S16, S24, S32, S48, S64];
}

#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    /// The content sheet, and anything that sits on it.
    pub bg: Color,
    /// The canvas around the sheet: the window background and the sidebar.
    pub side: Color,
    /// 1 px dividers and control borders.
    pub line: Color,
    /// Selected and pressed fill.
    pub wash: Color,
    /// Fill under a hovered row or tile.
    pub hover: Color,
    /// Primary text.
    pub text: Color,
    /// Secondary text.
    pub text_2: Color,
    /// Hints, times and placeholders.
    pub text_3: Color,
    /// The one accent: primary buttons, focus rings, the live waveform.
    pub accent: Color,
    pub on_accent: Color,
    /// Irreversible actions only.
    pub danger: Color,
    pub on_danger: Color,
    /// Status: done, healthy, saved; and things that need a look before going on.
    pub success: Color,
    pub warning: Color,
    /// Colour accents beside the main one: tabs, chips, charts and status. Never backgrounds.
    pub orange: Color,
    pub blue: Color,
    pub purple: Color,
    /// Text field background.
    pub field: Color,
    /// Toggle track when off, and its knob.
    pub track_off: Color,
    pub knob: Color,
    /// A key lifted off a track or a well, under text: the chosen segment of a segmented control, a
    /// stepper. White in light; in dark a step lighter than the sheet, so the text on it still reads.
    pub raised: Color,
    /// Hairline ring drawn inside images so pale pictures do not bleed into the page.
    pub ring: Color,
    /// Dim layer over a thumbnail under a label.
    pub scrim: Color,
}

/// A palette entry by name. Widgets hold a `Tone`, not a colour, so switching between light and dark
/// repaints them without rebuilding anything.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    Bg,
    Side,
    Line,
    Wash,
    Hover,
    Text,
    Text2,
    Text3,
    Accent,
    OnAccent,
    Danger,
    OnDanger,
    Success,
    Warning,
    Orange,
    Blue,
    Purple,
    Field,
    TrackOff,
    Knob,
    Raised,
    Ring,
    Scrim,
}

impl Palette {
    pub fn get(&self, tone: Tone) -> Color {
        match tone {
            Tone::Bg => self.bg,
            Tone::Side => self.side,
            Tone::Line => self.line,
            Tone::Wash => self.wash,
            Tone::Hover => self.hover,
            Tone::Text => self.text,
            Tone::Text2 => self.text_2,
            Tone::Text3 => self.text_3,
            Tone::Accent => self.accent,
            Tone::OnAccent => self.on_accent,
            Tone::Danger => self.danger,
            Tone::OnDanger => self.on_danger,
            Tone::Success => self.success,
            Tone::Warning => self.warning,
            Tone::Orange => self.orange,
            Tone::Blue => self.blue,
            Tone::Purple => self.purple,
            Tone::Field => self.field,
            Tone::TrackOff => self.track_off,
            Tone::Knob => self.knob,
            Tone::Raised => self.raised,
            Tone::Ring => self.ring,
            Tone::Scrim => self.scrim,
        }
    }
}

/// A colour that is either fixed or taken from the theme when it is drawn.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Fill {
    Solid(Color),
    /// A palette entry, with its alpha multiplied by the second value.
    Tone(Tone, f32),
}

impl Fill {
    pub const NONE: Fill = Fill::Solid(Color::TRANSPARENT);

    pub fn resolve(self, palette: &Palette) -> Color {
        match self {
            Fill::Solid(c) => c,
            Fill::Tone(t, a) => {
                let c = palette.get(t);
                c.with_alpha(c.a * a)
            }
        }
    }

    /// The same fill at `alpha` times its own opacity.
    pub fn alpha(self, alpha: f32) -> Fill {
        match self {
            Fill::Solid(c) => Fill::Solid(c.with_alpha(c.a * alpha)),
            Fill::Tone(t, a) => Fill::Tone(t, a * alpha),
        }
    }

    /// True when nothing would be drawn whatever the theme: a fully transparent solid colour.
    pub fn is_none(self) -> bool {
        match self {
            Fill::Solid(c) => c.a <= 0.0,
            Fill::Tone(_, a) => a <= 0.0,
        }
    }
}

impl From<Color> for Fill {
    fn from(c: Color) -> Fill {
        Fill::Solid(c)
    }
}

impl From<Tone> for Fill {
    fn from(t: Tone) -> Fill {
        Fill::Tone(t, 1.0)
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Radii {
    pub control: f32,
    pub card: f32,
    pub panel: f32,
    /// How continuous the corners are, 0 (circular) to 1 (squircle).
    pub smooth: f32,
}

/// Larger than any real box, so the SDF clamps it to a full pill.
pub const PILL: f32 = 9999.0;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TextToken {
    pub size: f32,
    pub line_height: f32,
    pub weight: u16,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum TextRole {
    Small,
    Body,
    Title,
    Mono,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TypeScale {
    pub small: TextToken,
    pub body: TextToken,
    pub title: TextToken,
    pub mono: TextToken,
}

impl TypeScale {
    pub fn get(&self, role: TextRole) -> TextToken {
        match role {
            TextRole::Small => self.small,
            TextRole::Body => self.body,
            TextRole::Title => self.title,
            TextRole::Mono => self.mono,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Motion {
    /// Seconds for hover, press and selection fades.
    pub fast: f32,
    pub snappy: Spring,
    pub smooth: Spring,
    pub morph: Spring,
    /// The app has turned motion off, as the system's Reduce Motion does: springs and transitions
    /// jump to their ends, keyframes hold their first pose, and effects hold still.
    pub still: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub mode: Mode,
    pub palette: Palette,
    pub radii: Radii,
    pub types: TypeScale,
    pub motion: Motion,
    pub font_sans: &'static str,
    pub font_mono: &'static str,
    /// Height of a standard control; primary actions use `control_large`.
    pub control: f32,
    pub control_large: f32,
    /// Width of the solid accent line round the card in focus, in points; 0 draws none.
    pub focus_border: f32,
    /// The glass material for floating surfaces: menus, palettes, the notch's cards.
    pub glass: Glass,
    /// Named colours apps add (a market's up and down, an AI colour), kept without knowing what
    /// they mean.
    pub ext: Ext,
}

/// A see-through material: a tint over a blurred backdrop, with a bright rim.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Glass {
    pub tint: Color,
    /// How much of the tint covers the backdrop, 0–1.
    pub opacity: f32,
    /// Blur radius, in points.
    pub blur: f32,
    pub saturation: f32,
    /// Offset at the edge, in points.
    pub refraction: f32,
    /// Colour split at the edge, 0–1.
    pub dispersion: f32,
    pub rim: f32,
    pub specular: f32,
    pub grain: f32,
    /// How much the glass enlarges what is behind it, about the middle of its shape, as a lens
    /// does: 1 leaves it as it is, 1.2 a fifth larger. The edge still bends on top of it.
    pub magnify: f32,
    /// Floating surfaces (menus, popovers, dialogs, the command palette) are made of this glass.
    /// Off, they stay solid.
    pub floating: bool,
    /// Where the light comes from, as the outward direction of an edge that faces it (a unit
    /// vector, y down): the rim glints there, and more faintly opposite. Above and to the left
    /// unless the runtime turns it toward the pointer.
    pub light: [f32; 2],
    /// How liquid the glass moves, 0–1: how far it stretches as it moves and wobbles when it stops,
    /// swells when pressed, and turns its light toward the pointer. 0 holds it still.
    pub motion: f32,
}

/// The light from above and to the left.
pub const LIGHT: [f32; 2] = [-std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2];

impl Glass {
    /// Liquid glass: mostly clear and lightly frosted, so what is behind shows through and bends at
    /// its thick rounded rim, which catches the light.
    pub fn for_mode(mode: Mode) -> Glass {
        match mode {
            Mode::Light => Glass { tint: Color::hex(crate::palette::PAPER[0]), opacity: 0.32, blur: 14.0, saturation: 1.25, refraction: 9.5, dispersion: 0.3, rim: 0.75, specular: 0.44, grain: 0.02, magnify: 1.0, floating: false, light: LIGHT, motion: 1.0 },
            Mode::Dark => Glass { tint: Color::hex(crate::palette::PAPER[9]), opacity: 0.42, blur: 16.0, saturation: 1.25, refraction: 9.5, dispersion: 0.3, rim: 0.6, specular: 0.32, grain: 0.03, magnify: 1.0, floating: false, light: LIGHT, motion: 1.0 },
        }
    }

    /// The tint at its opacity: what the glass looks like where there is nothing to blur.
    pub fn solid(&self) -> Color {
        self.tint.with_alpha(self.tint.a * self.opacity)
    }
}

/// Named extension colours, in the order they were set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ext(Vec<(String, Color)>);

impl Ext {
    pub fn get(&self, name: &str) -> Option<Color> {
        self.0.iter().find(|(n, _)| n == name).map(|(_, c)| *c)
    }

    pub fn set(&mut self, name: &str, color: Color) {
        match self.0.iter_mut().find(|(n, _)| n == name) {
            Some(slot) => slot.1 = color,
            None => self.0.push((name.to_string(), color)),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, Color)> {
        self.0.iter().map(|(n, c)| (n.as_str(), *c))
    }
}

impl Theme {
    pub fn for_mode(mode: Mode) -> Theme {
        match mode {
            Mode::Light => Theme::light(),
            Mode::Dark => Theme::dark(),
        }
    }

    /// The palette's Paper theme: Paper sheets and ink, Indigo for the one accent (`crate::palette`).
    pub fn light() -> Theme {
        crate::palette::THEMES[0].theme()
    }

    /// The palette's Graphite theme: Graphite sheets, near-white text, Indigo 400 for the accent.
    pub fn dark() -> Theme {
        crate::palette::THEMES[7].theme()
    }

    /// The palette every theme starts from before its colours are picked: neutral and readable,
    /// so a field a theme leaves alone is still sound.
    pub(crate) fn seed(mode: Mode) -> Palette {
        use crate::palette::*;
        let light = mode == Mode::Light;
        let (bg, side, text) = if light { (PAPER[0], PAPER[2], GRAPHITE[9]) } else { (GRAPHITE[9], 0x171614, PAPER[0]) };
        let (bg, side, text) = (Color::hex(bg), Color::hex(side), Color::hex(text));
        Palette {
            bg,
            side,
            line: side,
            wash: text.with_alpha(0.06),
            hover: text.with_alpha(0.04),
            text,
            text_2: text,
            text_3: text,
            accent: tone(INDIGO, if light { 600 } else { 400 }),
            on_accent: if light { Color::WHITE } else { side },
            danger: tone(CRIMSON, if light { 700 } else { 400 }),
            on_danger: if light { Color::WHITE } else { side },
            success: tone(SAGE, if light { 700 } else { 400 }),
            warning: tone(AMBER, if light { 600 } else { 400 }),
            orange: tone(CORAL, if light { 600 } else { 400 }),
            blue: tone(SKY, if light { 600 } else { 400 }),
            purple: tone(INDIGO, if light { 500 } else { 300 }),
            field: text.with_alpha(0.04),
            track_off: side,
            knob: Color::WHITE,
            raised: if light { Color::WHITE } else { bg.lerp(text, 0.16) },
            ring: Color::BLACK.with_alpha(0.08),
            scrim: Color::BLACK.with_alpha(0.6),
        }
    }

    /// The black island: the notch and the ask panel grown from it. Always dark, whatever the system mode.
    pub fn island() -> Theme {
        let mut t = Theme::dark();
        t.palette.bg = Color::hex(0x000000);
        t.palette.side = Color::hex(0x000000);
        t.palette.field = Color::hex(0x171717);
        t.palette.wash = Color::hex(0x1f1f1f);
        t.palette.hover = Color::hex(0x171717);
        t.palette.text = Color::hex(0xffffff);
        t
    }

    pub(crate) fn base(mode: Mode, palette: Palette) -> Theme {
        Theme {
            mode,
            palette,
            radii: Radii { control: 12.0, card: 16.0, panel: 20.0, smooth: 0.6 },
            types: TypeScale {
                small: TextToken { size: 12.0, line_height: 18.0, weight: 400 },
                body: TextToken { size: 14.0, line_height: 21.0, weight: 400 },
                title: TextToken { size: 24.0, line_height: 32.0, weight: 600 },
                mono: TextToken { size: 12.0, line_height: 18.0, weight: 400 },
            },
            motion: Motion { fast: 0.12, snappy: Spring::SNAPPY, smooth: Spring::SMOOTH, morph: Spring::MORPH, still: false },
            font_sans: "Inter",
            font_mono: "JetBrains Mono",
            control: 32.0,
            control_large: 40.0,
            focus_border: 1.0,
            glass: Glass::for_mode(mode),
            ext: Ext::default(),
        }
    }
}

impl Default for Theme {
    fn default() -> Theme {
        Theme::light()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_meets_contrast_in_both_modes() {
        for t in [Theme::light(), Theme::dark(), Theme::island()] {
            let p = &t.palette;
            // Graphite 900 on Paper 50 is 14.8:1 and Paper 50 on Paper 900 13.8:1: AAA with room.
            assert!(p.text.contrast_ratio(p.bg) >= 13.0, "{:?} primary text", t.mode);
            assert!(p.text_2.contrast_ratio(p.bg) >= 7.0, "{:?} secondary text", t.mode);
            assert!(p.accent.contrast_ratio(p.bg) >= 4.5, "{:?} accent as text or ring", t.mode);
            assert!(p.on_accent.contrast_ratio(p.accent) >= 4.5, "{:?} label on a primary button", t.mode);
            assert!(p.on_danger.contrast_ratio(p.danger) >= 4.5, "{:?} label on a danger button", t.mode);
        }
    }

    #[test]
    fn danger_text_on_light_background_is_readable() {
        let t = Theme::light();
        assert!(t.palette.danger.contrast_ratio(t.palette.bg) >= 4.5);
    }

    #[test]
    fn every_text_tone_reads_at_aa_on_the_sheet_and_the_canvas() {
        // Tertiary text carries real figures (an exchange, a column of open interest), so it is held
        // to AA like body copy, and so are the market's up and down colours, small as prices are.
        for t in [Theme::light(), Theme::dark(), crate::look::porcelain(), crate::look::graphite()] {
            let p = &t.palette;
            for (name, ink) in [("text_3", p.text_3), ("success", p.success), ("danger", p.danger)] {
                for (page, on) in [("sheet", p.bg), ("canvas", p.side)] {
                    let r = ink.contrast_ratio(on);
                    assert!(r >= 4.5, "{:?} {name} on the {page}: {r}", t.mode);
                }
            }
            assert!(p.text_3.contrast_ratio(p.bg) < p.text_2.contrast_ratio(p.bg), "{:?} hints stay below secondary text", t.mode);
        }
    }

    #[test]
    fn spacing_scale_is_the_documented_one() {
        assert_eq!(space::SCALE, [4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0]);
        assert!(space::SCALE.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn type_scale_has_three_sizes_and_three_weights() {
        let t = Theme::light().types;
        let mut sizes = vec![t.small.size, t.body.size, t.title.size];
        sizes.dedup();
        assert_eq!(sizes, vec![12.0, 14.0, 24.0]);
        assert_eq!(t.get(TextRole::Title).weight, 600);
        assert_eq!(t.get(TextRole::Body).line_height / t.get(TextRole::Body).size, 1.5);
    }

    #[test]
    fn fills_follow_the_theme_and_scale_alpha() {
        let (light, dark) = (Theme::light().palette, Theme::dark().palette);
        let f = Fill::from(Tone::Accent);
        assert_eq!(f.resolve(&light), light.accent);
        assert_eq!(f.resolve(&dark), dark.accent);
        assert_ne!(f.resolve(&light), f.resolve(&dark));
        let faint = f.alpha(0.5).alpha(0.5);
        assert!((faint.resolve(&light).a - 0.25).abs() < 1e-6);
        assert!((Fill::from(Color::WHITE.with_alpha(0.5)).alpha(0.5).resolve(&light).a - 0.25).abs() < 1e-6);
        assert!(Fill::NONE.is_none() && !f.is_none() && f.alpha(0.0).is_none());
    }

    #[test]
    fn every_tone_reads_its_palette_entry() {
        let p = Theme::light().palette;
        assert_eq!(p.get(Tone::Bg), p.bg);
        assert_eq!(p.get(Tone::Text2), p.text_2);
        assert_eq!(p.get(Tone::Scrim), p.scrim);
        assert_eq!(p.get(Tone::Ring), p.ring);
    }

    #[test]
    fn island_is_pure_black() {
        let t = Theme::island();
        assert_eq!(t.palette.bg.to_rgba8(), [0, 0, 0, 255]);
        assert_eq!(t.mode, Mode::Dark);
    }

    #[test]
    fn controls_are_on_the_grid() {
        let t = Theme::light();
        for v in [t.control, t.control_large, t.radii.control, t.radii.card, t.radii.panel] {
            assert_eq!(v % 4.0, 0.0, "{v}");
        }
    }
}

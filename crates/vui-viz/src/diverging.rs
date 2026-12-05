//! Charts of signed and paired rows, for money that comes and goes:
//!
//! - [`Diverging`]: one row per item, a bar to the right of a zero line for a gain and to the left
//!   for a loss. Sector flows, a holding's change.
//! - [`Butterfly`]: one row per item with two bars back to back from a centre column of labels:
//!   calls against puts at each strike, buyers against sellers. One row can be marked (the strike
//!   nearest the price).
//!
//! ```text
//!  Diverging                              Butterfly
//!  Financials   ████████│        +1,204    CALLS        STRIKE        PUTS
//!  IT              ███  │          −310    ██████████    25,500   ███
//!  Metals               │███       +240       █████████  25,600   ██████
//!                                         ──────────── ▸ 25,700 ◂ ──────────
//! ```
//!
//! Each row brings its value's text, so the app formats money its own way (crores, lakhs).

use std::rc::Rc;

use vui_core::{Color, Event, Quad, Rect, Size, pt, rect, size};
use vui_runtime::layout::{Avail, Pair};
use vui_runtime::{AccessInfo, Base, Dirty, Env, EventCx, PaintCx, Role, TickCx, Widget, WidgetEvent, builder};

use crate::canvas::{Canvas, HAnchor, VAnchor, paint};
use crate::style::VizStyle;

const ROW: f32 = 28.0;
const BAR: f32 = 10.0;
const REVEAL_SECONDS: f32 = 0.6;

fn eased(reveal: f32) -> f32 {
    1.0 - (1.0 - reveal.clamp(0.0, 1.0)).powi(3)
}

/// A row: its label, its value and how the value reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Signed {
    pub label: String,
    pub value: f64,
    pub text: String,
}

/// Bars either side of a zero line. See the [module](self).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Diverging {
    pub rows: Vec<Signed>,
}

impl Diverging {
    pub fn new() -> Diverging {
        Diverging::default()
    }

    /// Adds a row; a value that is not a number counts as zero.
    pub fn row(mut self, label: impl Into<String>, value: f64, text: impl Into<String>) -> Diverging {
        self.rows.push(Signed { label: label.into(), value: if value.is_finite() { value } else { 0.0 }, text: text.into() });
        self
    }

    /// The largest gain first, the largest loss last.
    pub fn sorted(mut self) -> Diverging {
        self.rows.sort_by(|a, b| b.value.total_cmp(&a.value));
        self
    }

    fn extent(&self) -> (f64, f64) {
        let lo = self.rows.iter().map(|r| r.value).fold(0.0, f64::min);
        let hi = self.rows.iter().map(|r| r.value).fold(0.0, f64::max);
        (lo, hi)
    }
}

/// The rows that fit whole in `room` points, as a range of row numbers: all of them, or as many as fit
/// from the top, or (with a `mark`) as many as fit around it. A row is never drawn cut in half.
pub fn shown(len: usize, room: f32, mark: Option<usize>) -> std::ops::Range<usize> {
    let fit = ((room.max(0.0) / ROW) + 1e-3).floor() as usize;
    if fit >= len {
        return 0..len;
    }
    let from = mark.map_or(0, |m| m.saturating_sub(fit / 2).min(len - fit));
    from..from + fit
}

/// Draws a diverging chart in `area`, as many rows as fit whole. Returns each drawn row's rect.
pub fn draw_diverging(canvas: &mut Canvas, chart: &Diverging, area: Rect, style: &VizStyle, reveal: f32, hover: Option<usize>) -> Vec<Rect> {
    let label_w = chart.rows.iter().map(|r| canvas.measure(&r.label, &style.label).w).fold(0.0, f32::max).min(area.w * 0.36) + 12.0;
    let text_w = chart.rows.iter().map(|r| canvas.measure(&r.text, &style.label_mono).w).fold(0.0, f32::max) + 8.0;
    let (lo, hi) = chart.extent();
    let span = (hi - lo).max(f64::MIN_POSITIVE);
    // The plot leaves room for a value's text beside its bar on either side.
    let plot = rect(area.x + label_w + text_w, area.y, (area.w - label_w - 2.0 * text_w).max(16.0), area.h);
    let zero = plot.x + plot.w * ((0.0 - lo) / span) as f32;
    let grow = eased(reveal);
    let mut rows = Vec::with_capacity(chart.rows.len());
    let range = shown(chart.rows.len(), area.h, None);
    canvas.quad(Quad::new(rect(zero - 0.5, area.y, 1.0, range.len() as f32 * ROW)).fill(style.line));
    for (k, (i, r)) in chart.rows.iter().enumerate().skip(range.start).take(range.len()).enumerate() {
        let row = rect(area.x, area.y + k as f32 * ROW, area.w, ROW);
        let mid = row.y + ROW / 2.0;
        let lit = hover.is_none_or(|h| h == i);
        if hover == Some(i) {
            canvas.quad(Quad::new(row.inflate(4.0, 0.0)).fill(style.wash).radii(6.0));
        }
        canvas.text(&r.label, &style.label, pt(row.x, mid), HAnchor::Left, VAnchor::Middle, if lit { style.ink } else { style.ink_2 });
        let len = (plot.w * (r.value.abs() / span) as f32 * grow).max(if r.value != 0.0 { 2.0 } else { 0.0 });
        let color = if r.value >= 0.0 { style.up } else { style.down };
        let color = if lit { color } else { color.mul_alpha(0.55) };
        let (bar, text_at, anchor) =
            if r.value >= 0.0 { (rect(zero, mid - BAR / 2.0, len, BAR), zero + len + 6.0, HAnchor::Left) } else { (rect(zero - len, mid - BAR / 2.0, len, BAR), zero - len - 6.0, HAnchor::Right) };
        if len > 0.0 {
            canvas.quad(Quad::new(bar).fill(color).radii(3.0));
        }
        canvas.text(&r.text, &style.label_mono, pt(text_at, mid), anchor, VAnchor::Middle, style.ink_2);
        rows.push(row);
    }
    rows
}

/// A row of a butterfly: its label in the middle and a value either side.
#[derive(Clone, Debug, PartialEq)]
pub struct Paired {
    pub label: String,
    pub left: f64,
    pub right: f64,
    pub left_text: String,
    pub right_text: String,
}

/// Two bars back to back. See the [module](self).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Butterfly {
    pub rows: Vec<Paired>,
    /// The names over the two sides: "Calls", "Puts".
    pub sides: (String, String),
    /// The row drawn marked: the strike nearest the price.
    pub mark: Option<usize>,
    /// The two sides' colours; `None` is the style's up and down colours (puts are support, calls
    /// resistance, so the left is down's colour and the right up's).
    pub colors: Option<(Color, Color)>,
}

impl Butterfly {
    pub fn new(left: impl Into<String>, right: impl Into<String>) -> Butterfly {
        Butterfly { sides: (left.into(), right.into()), ..Butterfly::default() }
    }

    pub fn row(mut self, label: impl Into<String>, left: f64, right: f64, left_text: impl Into<String>, right_text: impl Into<String>) -> Butterfly {
        let clean = |v: f64| if v.is_finite() { v.max(0.0) } else { 0.0 };
        self.rows.push(Paired { label: label.into(), left: clean(left), right: clean(right), left_text: left_text.into(), right_text: right_text.into() });
        self
    }

    pub fn mark(mut self, row: Option<usize>) -> Butterfly {
        self.mark = row;
        self
    }

    pub fn colors(mut self, left: Color, right: Color) -> Butterfly {
        self.colors = Some((left, right));
        self
    }

    fn top(&self) -> f64 {
        self.rows.iter().map(|r| r.left.max(r.right)).fold(0.0, f64::max).max(f64::MIN_POSITIVE)
    }
}

/// The header row's height over a butterfly.
const HEAD: f32 = 24.0;

/// Draws a butterfly in `area`, as many rows as fit whole around the marked one. Returns each drawn
/// row's rect.
pub fn draw_butterfly(canvas: &mut Canvas, chart: &Butterfly, area: Rect, style: &VizStyle, reveal: f32, hover: Option<usize>) -> Vec<Rect> {
    let centre_w = chart.rows.iter().map(|r| canvas.measure(&r.label, &style.label_mono).w).fold(0.0, f32::max) + 28.0;
    let text_w = chart.rows.iter().flat_map(|r| [&r.left_text, &r.right_text]).map(|t| canvas.measure(t, &style.label_mono).w).fold(0.0, f32::max) + 8.0;
    let side = ((area.w - centre_w) / 2.0 - text_w).max(8.0);
    let mid_x = area.x + area.w / 2.0;
    let (lcol, rcol) = chart.colors.unwrap_or((style.down, style.up));
    let grow = eased(reveal);
    let top = chart.top();
    canvas.text(&chart.sides.0, &style.label, pt(area.x, area.y + HEAD / 2.0), HAnchor::Left, VAnchor::Middle, style.ink_2);
    canvas.text(&chart.sides.1, &style.label, pt(area.right(), area.y + HEAD / 2.0), HAnchor::Right, VAnchor::Middle, style.ink_2);
    let mut rows = Vec::with_capacity(chart.rows.len());
    let range = shown(chart.rows.len(), area.h - HEAD, chart.mark);
    for (k, (i, r)) in chart.rows.iter().enumerate().skip(range.start).take(range.len()).enumerate() {
        let row = rect(area.x, area.y + HEAD + k as f32 * ROW, area.w, ROW);
        let mid = row.y + ROW / 2.0;
        let lit = hover.is_none_or(|h| h == i);
        let marked = chart.mark == Some(i);
        if marked {
            canvas.quad(Quad::new(rect(mid_x - centre_w / 2.0, row.y + 2.0, centre_w, ROW - 4.0)).fill(style.wash).radii(6.0));
        } else if hover == Some(i) {
            canvas.quad(Quad::new(row.inflate(4.0, 0.0)).fill(style.wash).radii(6.0));
        }
        let ink = if marked || lit { style.ink } else { style.ink_2 };
        canvas.text(&r.label, &style.label_mono, pt(mid_x, mid), HAnchor::Center, VAnchor::Middle, ink);
        let fade = |c: Color| if lit { c } else { c.mul_alpha(0.55) };
        let lw = (side * (r.left / top) as f32 * grow).max(if r.left > 0.0 { 2.0 } else { 0.0 });
        let rw = (side * (r.right / top) as f32 * grow).max(if r.right > 0.0 { 2.0 } else { 0.0 });
        let lx = mid_x - centre_w / 2.0;
        let rx = mid_x + centre_w / 2.0;
        if lw > 0.0 {
            canvas.quad(Quad::new(rect(lx - lw, mid - BAR / 2.0, lw, BAR)).fill(fade(lcol)).radii(3.0));
        }
        if rw > 0.0 {
            canvas.quad(Quad::new(rect(rx, mid - BAR / 2.0, rw, BAR)).fill(fade(rcol)).radii(3.0));
        }
        canvas.text(&r.left_text, &style.label_mono, pt(lx - lw - 6.0, mid), HAnchor::Right, VAnchor::Middle, style.ink_2);
        canvas.text(&r.right_text, &style.label_mono, pt(rx + rw + 6.0, mid), HAnchor::Left, VAnchor::Middle, style.ink_2);
        rows.push(row);
    }
    rows
}

/// What a [`rows_chart`] draws.
#[derive(Clone, Debug, PartialEq)]
pub enum Rows {
    Diverging(Diverging),
    Butterfly(Butterfly),
}

impl Rows {
    fn len(&self) -> usize {
        match self {
            Rows::Diverging(d) => d.rows.len(),
            Rows::Butterfly(b) => b.rows.len(),
        }
    }

    fn head(&self) -> f32 {
        if matches!(self, Rows::Butterfly(_)) { HEAD } else { 0.0 }
    }

    /// The rows drawn in a box `height` tall.
    fn shown(&self, height: f32) -> std::ops::Range<usize> {
        let mark = match self {
            Rows::Diverging(_) => None,
            Rows::Butterfly(b) => b.mark,
        };
        shown(self.len(), height - self.head(), mark)
    }

    fn describe(&self) -> String {
        match self {
            Rows::Diverging(d) => d.rows.iter().map(|r| format!("{} {}", r.label, r.text)).collect::<Vec<_>>().join(", "),
            Rows::Butterfly(b) => b.rows.iter().map(|r| format!("{}: {} {}, {} {}", r.label, b.sides.0, r.left_text, b.sides.1, r.right_text)).collect::<Vec<_>>().join("; "),
        }
    }
}

pub struct RowsWidget<M> {
    data: Rc<Rows>,
    label: String,
    animate: bool,
    on_hover: Option<Rc<dyn Fn(Option<usize>) -> M>>,
}

pub struct RowsState {
    reveal: f32,
    hover: Option<usize>,
}

impl<M: 'static> Widget<M> for RowsWidget<M> {
    type State = RowsState;

    fn create_state(&self) -> RowsState {
        RowsState { reveal: if self.animate { 0.0 } else { 1.0 }, hover: None }
    }

    fn update(&self, old: &RowsWidget<M>, state: &mut RowsState) -> Dirty {
        state.hover = state.hover.filter(|i| *i < self.data.len());
        if self.data.len() != old.data.len() || self.data.head() != old.data.head() {
            Dirty::Layout
        } else if Rc::ptr_eq(&self.data, &old.data) || *self.data == *old.data {
            Dirty::None
        } else {
            Dirty::Paint
        }
    }

    fn measure(&self, _state: &mut RowsState, _env: &Env, known: Pair<Option<f32>>, avail: Pair<Avail>) -> Size {
        let width = known.x.unwrap_or(match avail.x {
            Avail::Definite(w) => w,
            Avail::MinContent => 200.0,
            Avail::MaxContent => 420.0,
        });
        size(width, known.y.unwrap_or(self.data.head() + self.data.len() as f32 * ROW))
    }

    fn paint(&self, state: &RowsState, cx: &mut PaintCx) {
        let style = VizStyle::from_palette(cx.palette());
        let mut canvas = Canvas::new(cx.fonts(), cx.env.scale);
        match &*self.data {
            Rows::Diverging(d) => draw_diverging(&mut canvas, d, cx.content, &style, state.reveal, state.hover),
            Rows::Butterfly(b) => draw_butterfly(&mut canvas, b, cx.content, &style, state.reveal, state.hover),
        };
        paint(cx.scene, canvas.finish(), cx.clip, cx.alpha);
    }

    fn event(&self, state: &mut RowsState, cx: &mut EventCx<M>, event: &WidgetEvent) -> bool {
        let head = self.data.head();
        let over = match event {
            WidgetEvent::Input(Event::PointerMoved { pos, .. }) if cx.content.contains(*pos) && pos.y >= cx.content.y + head => {
                let range = self.data.shown(cx.content.h);
                Some(range.start + ((pos.y - cx.content.y - head) / ROW) as usize).filter(|i| range.contains(i))
            }
            WidgetEvent::Input(Event::PointerMoved { .. }) | WidgetEvent::HoverChanged(false) | WidgetEvent::Input(Event::PointerLeft) => None,
            _ => return false,
        };
        if over != state.hover {
            state.hover = over;
            if let Some(f) = &self.on_hover {
                cx.emit(f(over));
            }
            cx.request_paint();
        }
        false
    }

    fn tick(&self, state: &mut RowsState, _cx: &mut TickCx, dt: f32) -> bool {
        state.reveal = (state.reveal + dt / REVEAL_SECONDS).min(1.0);
        state.reveal < 1.0
    }

    fn animating(&self, state: &RowsState) -> bool {
        state.reveal < 1.0
    }

    fn access(&self, _state: &RowsState, info: &mut AccessInfo) {
        info.role = Some(Role::Image);
        info.label = Some(if self.label.is_empty() { format!("Bar chart: {}", self.data.describe()) } else { self.label.clone() });
    }
}

pub struct RowsView<M: 'static> {
    base: Base<M>,
    widget: RowsWidget<M>,
}

builder!(RowsView<M> => RowsWidget<M>);

impl<M: 'static> RowsView<M> {
    /// What assistive technology reads out; by default every row.
    pub fn name(mut self, label: impl Into<String>) -> Self {
        self.widget.label = label.into();
        self
    }

    /// Skip the bars growing in.
    pub fn still(mut self) -> Self {
        self.widget.animate = false;
        self
    }

    /// Sends the index of the row under the pointer as it changes, and `None` when it leaves.
    pub fn on_hover(mut self, f: impl Fn(Option<usize>) -> M + 'static) -> Self {
        self.widget.on_hover = Some(Rc::new(f));
        self
    }
}

/// A diverging or butterfly chart, sized to its rows.
pub fn rows_chart<M: 'static>(data: Rc<Rows>) -> RowsView<M> {
    RowsView { base: Base::new(), widget: RowsWidget { data, label: String::new(), animate: true, on_hover: None } }
}

/// Bars either side of a zero line: `diverging(Diverging::new().row("IT", -310.0, "−310"))`.
pub fn diverging<M: 'static>(data: Diverging) -> RowsView<M> {
    rows_chart(Rc::new(Rows::Diverging(data)))
}

/// Two bars back to back: `butterfly(Butterfly::new("Calls", "Puts").row("25,500", 120.0, 40.0, "1.2L", "40K"))`.
pub fn butterfly<M: 'static>(data: Butterfly) -> RowsView<M> {
    rows_chart(Rc::new(Rows::Butterfly(data)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vui_core::{Command, Fonts, Theme};

    fn quads(canvas: Canvas, fill: Color) -> Vec<Rect> {
        canvas
            .finish()
            .iter()
            .filter_map(|c| match c {
                Command::Quad(q) if q.fill == fill => Some(q.rect),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn gains_grow_right_of_zero_and_losses_left() {
        let fonts = Fonts::bundled_only();
        let style = VizStyle::from_palette(&Theme::light().palette);
        let chart = Diverging::new().row("a", 100.0, "+100").row("b", -50.0, "−50").sorted();
        let mut canvas = Canvas::new(&fonts, 1.0);
        draw_diverging(&mut canvas, &chart, rect(0.0, 0.0, 400.0, 56.0), &style, 1.0, None);
        let (up, down) = (quads(canvas, style.up), {
            let mut c = Canvas::new(&fonts, 1.0);
            draw_diverging(&mut c, &chart, rect(0.0, 0.0, 400.0, 56.0), &style, 1.0, None);
            quads(c, style.down)
        });
        assert_eq!((up.len(), down.len()), (1, 1));
        assert!((up[0].x - down[0].right()).abs() < 0.01, "both bars meet at zero: {up:?} {down:?}");
        assert!((up[0].w / down[0].w - 2.0).abs() < 0.01, "100 is twice 50");
    }

    #[test]
    fn a_butterfly_puts_its_sides_back_to_back_at_the_same_scale() {
        let fonts = Fonts::bundled_only();
        let style = VizStyle::from_palette(&Theme::light().palette);
        let chart = Butterfly::new("Calls", "Puts").row("100", 40.0, 80.0, "40", "80").row("110", 20.0, 0.0, "20", "0").mark(Some(0));
        let mut canvas = Canvas::new(&fonts, 1.0);
        let rows = draw_butterfly(&mut canvas, &chart, rect(0.0, 0.0, 400.0, 100.0), &style, 1.0, None);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].y, HEAD);
        let left = {
            let mut c = Canvas::new(&fonts, 1.0);
            draw_butterfly(&mut c, &chart, rect(0.0, 0.0, 400.0, 100.0), &style, 1.0, None);
            quads(c, style.down)
        };
        let right = quads(canvas, style.up);
        assert_eq!((left.len(), right.len()), (2, 1));
        assert!((right[0].w / left[0].w - 2.0).abs() < 0.01, "80 is twice 40");
        assert!(left[0].right() < right[0].x, "the label column sits between them");
    }

    #[test]
    fn only_rows_that_fit_whole_are_drawn() {
        assert_eq!(shown(5, 5.0 * ROW, None), 0..5);
        assert_eq!(shown(5, 3.9 * ROW, None), 0..3, "the fourth would be cut");
        assert_eq!(shown(9, 3.0 * ROW, Some(6)), 5..8, "around the marked row");
        assert_eq!(shown(9, 3.0 * ROW, Some(8)), 6..9, "kept inside the rows");
        let fonts = Fonts::bundled_only();
        let style = VizStyle::from_palette(&Theme::light().palette);
        let chart = Diverging::new().row("a", 3.0, "3").row("b", 2.0, "2").row("c", 1.0, "1").sorted();
        let mut canvas = Canvas::new(&fonts, 1.0);
        let rows = draw_diverging(&mut canvas, &chart, rect(0.0, 0.0, 400.0, 2.5 * ROW), &style, 1.0, None);
        assert_eq!(rows.len(), 2);
        assert_eq!(quads(canvas, style.up).len(), 2, "no bar for the row left out");
    }
}

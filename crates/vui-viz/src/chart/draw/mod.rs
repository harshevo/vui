//! Turning a chart into drawing: where the axes go, then the gridlines, then each layer's marks.

use vui_core::vector::{Cap, Join, Stroke};
use vui_core::{Fonts, Point, Quad, Rect, pt, rect};

use super::bars::{Segment, draw_bars, per_unit};
use super::decimate::extremes;
use super::{Candle, Chart, Dot, Layer, Mark, Panel, Tag, Wash, Zone, within};
use crate::canvas::{Canvas, HAnchor, VAnchor};
use crate::format::Format;
use crate::scale::{Linear, nice_ticks, time_ticks};
use crate::style::VizStyle;

const TOP: f32 = 8.0;
/// Room for an axis title: the top of the plot is lowered, or the dates' row made taller.
const TITLE: f32 = 18.0;
const RIGHT: f32 = 20.0;
const X_LABELS: f32 = 24.0;
/// A strip needs at least this much of the chart's height to be worth showing.
const STRIP_SHARE: f32 = 0.2;
const STRIP_GAP: f32 = 18.0;

/// What a chart currently shows: the visible range on each axis. The strip has a range of its own.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct View {
    pub x: (f64, f64),
    pub y: (f64, f64),
    pub strip: (f64, f64),
}

impl Chart {
    /// The view that shows every mark inside `x` with round numbers on the vertical axes.
    pub fn fit(&self, x: (f64, f64)) -> View {
        View {
            x,
            y: self.y_extent(Panel::Main, x, 5),
            strip: self.y_extent(Panel::Strip, x, 2),
        }
    }
}

/// Where everything landed, for turning a pointer position back into data.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    /// Main and strip together.
    pub plot: Rect,
    pub main: Rect,
    pub strip: Option<Rect>,
    pub x: Linear,
    pub y: Linear,
    pub y_strip: Option<Linear>,
}

/// Works out the plot area inside `rect`: room on the left for the widest label, below for the dates.
pub fn layout(fonts: &Fonts, chart: &Chart, rect_: Rect, view: &View, style: &VizStyle) -> Drawn {
    let ticks = nice_ticks(view.y.0.min(view.y.1), view.y.0.max(view.y.1), 5);
    let widest = ticks
        .iter()
        .map(|t| {
            fonts
                .measure(&chart.y_format.apply(*t), &style.label, None)
                .w
        })
        .fold(0.0, f32::max);
    // Round up to a multiple of 8 so the plot does not shift as labels gain a digit while zooming.
    let left = ((widest + 12.0) / 8.0).ceil() * 8.0;
    let (above, below) = (
        if chart.y_title.is_empty() { 0.0 } else { TITLE },
        if chart.x_title.is_empty() { 0.0 } else { TITLE },
    );
    let plot = rect(
        rect_.x + left,
        rect_.y + TOP + above,
        (rect_.w - left - RIGHT).max(1.0),
        (rect_.h - TOP - above - X_LABELS - below).max(1.0),
    );
    let strip_h = if chart.has_strip() && plot.h > 120.0 {
        (plot.h * STRIP_SHARE).round()
    } else {
        0.0
    };
    let main = rect(
        plot.x,
        plot.y,
        plot.w,
        plot.h
            - if strip_h > 0.0 {
                strip_h + STRIP_GAP
            } else {
                0.0
            },
    );
    let strip = (strip_h > 0.0).then(|| rect(plot.x, plot.bottom() - strip_h, plot.w, strip_h));
    Drawn {
        plot,
        main,
        strip,
        x: Linear::new(view.x, (plot.x, plot.right())),
        y: Linear::new(view.y, (main.bottom(), main.y)),
        y_strip: strip.map(|s| Linear::new(view.strip, (s.bottom(), s.y))),
    }
}

/// Draws the axes and every layer. `reveal` runs 0 to 1 and uncovers the marks from left to right.
pub fn draw(
    canvas: &mut Canvas,
    chart: &Chart,
    area: Rect,
    view: &View,
    style: &VizStyle,
    reveal: f32,
) -> Drawn {
    let d = layout(canvas.fonts(), chart, area, view, style);
    axes(canvas, chart, &d, view, style);
    let shown = 1.0 - (1.0 - reveal.clamp(0.0, 1.0)).powi(3);
    let stacks = chart.stacks();
    for (i, layer) in chart.layers.iter().enumerate() {
        let (panel, y) = match (layer.panel, d.strip, d.y_strip) {
            (Panel::Strip, Some(s), Some(y)) => (s, y),
            (Panel::Strip, _, _) => continue,
            _ => (d.main, d.y),
        };
        canvas.set_clip(Some(rect(
            panel.x,
            panel.y - 3.0,
            panel.w * shown,
            panel.h + 6.0,
        )));
        let color = layer.ink.resolve(style, i).mul_alpha(layer.opacity);
        marks(canvas, chart, i, &stacks, &d.x, &y, color, style);
    }
    canvas.set_clip(None);
    d
}

fn axes(canvas: &mut Canvas, chart: &Chart, d: &Drawn, view: &View, style: &VizStyle) {
    let (lo, hi) = (view.y.0.min(view.y.1), view.y.0.max(view.y.1));
    let count = ((d.main.h / 44.0) as usize).clamp(2, 8);
    for t in nice_ticks(lo, hi, count) {
        let y = d.y.map(t);
        if y < d.main.y - 0.5 || y > d.main.bottom() + 0.5 {
            continue;
        }
        let zero = t == 0.0 && y < d.main.bottom() - 1.0;
        canvas.hairline(
            pt(d.main.x, y),
            pt(d.main.right(), y),
            if zero {
                style.ink_3.mul_alpha(0.6)
            } else {
                style.line.mul_alpha(0.55)
            },
        );
        canvas.text(
            &chart.y_format.apply(t),
            &style.label,
            pt(d.main.x - 8.0, y),
            HAnchor::Right,
            VAnchor::Middle,
            style.ink_3,
        );
    }
    if let (Some(strip), Some(y)) = (d.strip, d.y_strip) {
        let top = nice_ticks(
            view.strip.0.min(view.strip.1),
            view.strip.0.max(view.strip.1),
            2,
        )
        .last()
        .copied();
        let format = chart.layers.iter().find(|l| l.panel == Panel::Strip).and_then(|l| l.format).unwrap_or(Format::Si);
        if let Some(t) = top {
            canvas.text(
                &format.apply(t),
                &style.label,
                pt(strip.x - 8.0, y.map(t).max(strip.y)),
                HAnchor::Right,
                VAnchor::Top,
                style.ink_3,
            );
        }
        canvas.hairline(
            pt(strip.x, strip.bottom()),
            pt(strip.right(), strip.bottom()),
            style.line,
        );
    } else {
        canvas.hairline(
            pt(d.main.x, d.main.bottom()),
            pt(d.main.right(), d.main.bottom()),
            style.line,
        );
    }

    let want = ((d.plot.w / 96.0) as usize).clamp(2, 10);
    let ticks = if !chart.categories.is_empty() {
        let first = view.x.0.ceil().max(0.0) as usize;
        let last =
            (view.x.1.floor().max(0.0) as usize).min(chart.categories.len().saturating_sub(1));
        (first..=last)
            .map(|i| crate::scale::Tick {
                value: i as f64,
                label: chart.categories[i].clone(),
            })
            .collect()
    } else if chart.time {
        time_ticks(view.x.0, view.x.1, want)
    } else {
        nice_ticks(view.x.0, view.x.1, want)
            .into_iter()
            .map(|v| crate::scale::Tick {
                value: v,
                label: Format::Auto.apply(v),
            })
            .collect()
    };
    let y = d.plot.bottom() + 8.0;
    let mut edge = f32::NEG_INFINITY;
    for t in ticks {
        let x = d.x.map(t.value);
        if x < d.plot.x - 1.0 || x > d.plot.right() + 1.0 {
            continue;
        }
        let w = canvas.measure(&t.label, &style.label).w;
        if x - w / 2.0 < edge + 10.0 || x + w / 2.0 > d.plot.right() + RIGHT - 4.0 {
            continue;
        }
        canvas.text(
            &t.label,
            &style.label,
            pt(x, y),
            HAnchor::Center,
            VAnchor::Top,
            style.ink_3,
        );
        edge = x + w / 2.0;
    }
    if !chart.y_title.is_empty() {
        canvas.text(
            &chart.y_title,
            &style.label,
            pt(d.plot.x, d.plot.y - 8.0),
            HAnchor::Left,
            VAnchor::Bottom,
            style.ink_2,
        );
    }
    if !chart.x_title.is_empty() {
        canvas.text(
            &chart.x_title,
            &style.label,
            pt(d.plot.right(), d.plot.bottom() + X_LABELS + 2.0),
            HAnchor::Right,
            VAnchor::Top,
            style.ink_2,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn marks(
    canvas: &mut Canvas,
    chart: &Chart,
    index: usize,
    stacks: &[Vec<Segment>],
    x: &Linear,
    y: &Linear,
    color: vui_core::Color,
    style: &VizStyle,
) {
    let layer: &Layer = &chart.layers[index];
    let view = (x.domain.0.min(x.domain.1), x.domain.0.max(x.domain.1));
    match &layer.mark {
        Mark::Line {
            points,
            step,
            dashed,
        } => {
            let thin = extremes(within(points, |p| p.0, view), x);
            line(canvas, &screen(&thin, x, y), *step, *dashed, color, layer.weight);
        }
        Mark::Area { points, base } => {
            let thin = extremes(within(points, |p| p.0, view), x);
            let upper = screen(&thin, x, y);
            let floor = y.map(*base);
            let lower: Vec<Point> = upper.iter().map(|p| pt(p.x, floor)).collect();
            canvas.vector().band(&upper, &lower, color.mul_alpha(0.14));
            line(canvas, &upper, false, false, color, layer.weight);
        }
        Mark::Bars { points, base } => draw_bars(
            canvas,
            within(points, |p| p.0, view),
            points,
            layer.mark.spacing(),
            *base,
            &chart.place(index, stacks),
            x,
            y,
            color,
        ),
        Mark::Dots(dots) => scatter(canvas, within(dots, |d| d.x, view), dots, x, y, color),
        Mark::Tags(tags) => tagged(canvas, tags, x, y, color, style),
        Mark::Band { rows } => {
            let shown = within(rows, |r| r.0, view);
            let upper: Vec<Point> = shown.iter().map(|r| pt(x.map(r.0), y.map(r.2))).collect();
            let lower: Vec<Point> = shown.iter().map(|r| pt(x.map(r.0), y.map(r.1))).collect();
            canvas.vector().band(&upper, &lower, color.mul_alpha(0.16));
            line(canvas, &upper, false, false, color.mul_alpha(0.4), layer.weight);
            line(canvas, &lower, false, false, color.mul_alpha(0.4), layer.weight);
        }
        Mark::Zones(zones) => boxes(canvas, zones, view, x, y, color),
        Mark::Washes(washes) => washed(canvas, washes, view, x, y, style, layer.format.unwrap_or(Format::Auto)),
        Mark::Candles(rows) => candles(
            canvas,
            within(rows, |c| c.x, view),
            layer.mark.spacing(),
            x,
            y,
            color,
            style,
            chart.market,
        ),
    }
}

fn screen(points: &[(f64, f64)], x: &Linear, y: &Linear) -> Vec<Point> {
    points.iter().map(|p| pt(x.map(p.0), y.map(p.1))).collect()
}

fn line(canvas: &mut Canvas, points: &[Point], step: bool, dashed: bool, color: vui_core::Color, weight: f32) {
    if points.len() < 2 {
        return;
    }
    let mut stroke = Stroke::new(weight).join(Join::Round).cap(Cap::Round);
    if dashed {
        stroke = stroke.dashed(&[5.0, 4.0], 0.0);
    }
    if step {
        let mut stepped = Vec::with_capacity(points.len() * 2);
        for pair in points.windows(2) {
            stepped.push(pair[0]);
            stepped.push(pt(pair[1].x, pair[0].y));
        }
        stepped.push(points[points.len() - 1]);
        canvas.vector().polyline(&stepped, &stroke, color);
    } else {
        canvas.vector().polyline(points, &stroke, color);
    }
}

fn scatter(
    canvas: &mut Canvas,
    shown: &[Dot],
    all: &[Dot],
    x: &Linear,
    y: &Linear,
    color: vui_core::Color,
) {
    let biggest = all
        .iter()
        .map(|d| d.size)
        .fold(0.0, f64::max)
        .max(f64::EPSILON);
    for d in shown {
        let r = 3.0 + (d.size / biggest).sqrt() as f32 * 9.0;
        let at = pt(x.map(d.x), y.map(d.y));
        canvas.ring(at, r, 1.0, color.mul_alpha(0.28), color);
    }
}

/// Labelled points: the dots biggest first so a small one is never covered, then each label on the
/// first side of its dot where it fits (right, left, above, below) without covering a dot, another
/// label or the plot's edge. A label with nowhere to go is left off; the dot stays.
fn tagged(
    canvas: &mut Canvas,
    tags: &[Tag],
    x: &Linear,
    y: &Linear,
    color: vui_core::Color,
    style: &VizStyle,
) {
    let plot = rect(
        x.range.0.min(x.range.1),
        y.range.0.min(y.range.1),
        (x.range.1 - x.range.0).abs(),
        (y.range.1 - y.range.0).abs(),
    );
    let biggest = tags
        .iter()
        .filter(|t| t.dot)
        .map(|t| t.size)
        .fold(0.0, f64::max)
        .max(f64::EPSILON);
    let mut order: Vec<usize> = (0..tags.len()).filter(|i| tags[*i].dot).collect();
    order.sort_by(|a, b| tags[*b].size.total_cmp(&tags[*a].size).then(a.cmp(b)));
    let mut taken: Vec<Rect> = Vec::new();
    let mut spots: Vec<(usize, Point, f32)> = Vec::new();
    for &i in &order {
        let t = &tags[i];
        let r = 3.5 + (t.size / biggest).sqrt() as f32 * 6.0;
        let at = pt(x.map(t.x), y.map(t.y));
        if at.x < plot.x - r
            || at.x > plot.right() + r
            || at.y < plot.y - r
            || at.y > plot.bottom() + r
        {
            continue;
        }
        canvas.ring(at, r, 1.5, color.mul_alpha(0.35), color);
        taken.push(rect(at.x - r, at.y - r, r * 2.0, r * 2.0));
        spots.push((i, at, r));
    }
    for (i, at, r) in spots {
        let label = &tags[i].label;
        if label.is_empty() {
            continue;
        }
        let s = canvas.measure(label, &style.label);
        let gap = 4.0;
        let candidates = [
            rect(at.x + r + gap, at.y - s.h / 2.0, s.w, s.h),
            rect(at.x - r - gap - s.w, at.y - s.h / 2.0, s.w, s.h),
            rect(at.x - s.w / 2.0, at.y - r - gap - s.h, s.w, s.h),
            rect(at.x - s.w / 2.0, at.y + r + gap, s.w, s.h),
        ];
        let inside = |c: &Rect| {
            c.x >= plot.x
                && c.y >= plot.y
                && c.right() <= plot.right()
                && c.bottom() <= plot.bottom()
        };
        let free =
            |c: &Rect| inside(c) && !taken.iter().any(|t| t.inflate(2.0, 1.0).intersects(*c));
        if let Some(c) = candidates.iter().find(|c| free(c)) {
            canvas.text(
                label,
                &style.label,
                pt(c.x, c.y),
                HAnchor::Left,
                VAnchor::Top,
                style.ink_2,
            );
            taken.push(*c);
        }
    }
    // A caption leans into the corner it is nearest, kept inside the plot.
    for t in tags.iter().filter(|t| !t.dot && !t.label.is_empty()) {
        let s = canvas.measure(&t.label, &style.label);
        let at = pt(x.map(t.x), y.map(t.y));
        let mid = plot.x + plot.w / 2.0;
        let (anchor, px) = if (at.x - mid).abs() < 4.0 {
            (HAnchor::Center, at.x)
        } else if at.x < mid {
            (HAnchor::Left, at.x.max(plot.x + 8.0))
        } else {
            (HAnchor::Right, at.x.min(plot.right() - 8.0))
        };
        let py = at.y.clamp(
            plot.y + s.h / 2.0 + 6.0,
            (plot.bottom() - s.h / 2.0 - 6.0).max(plot.y + s.h / 2.0 + 6.0),
        );
        canvas.text(
            &t.label,
            &style.label,
            pt(px, py),
            anchor,
            VAnchor::Middle,
            color.mul_alpha(0.9),
        );
    }
}

/// Each zone in view as a washed box with an outline, cut to the view; a level as a dashed line.
/// Each wash the whole height of the panel, as strong as its share of the largest.
/// Each wash the panel's height, stronger the larger its value, with its value written at its top
/// in its own colour where the stretch is wide enough to hold it.
fn washed(canvas: &mut Canvas, washes: &[Wash], view: (f64, f64), x: &Linear, y: &Linear, style: &VizStyle, format: Format) {
    let most = washes.iter().map(|w| w.value.abs()).fold(0.0, f64::max);
    if most <= 0.0 {
        return;
    }
    let (top, bottom) = (y.range.0.min(y.range.1), y.range.0.max(y.range.1));
    for w in washes.iter().filter(|w| w.x0 <= view.1 && w.x1 >= view.0 && w.value != 0.0) {
        let (left, right) = (x.map(w.x0.max(view.0)), x.map(w.x1.min(view.1)));
        let (left, width) = (left.min(right), (right - left).abs().max(1.0));
        let strength = 0.05 + 0.15 * (w.value.abs() / most) as f32;
        let color = if w.value < 0.0 { style.down } else { style.up };
        canvas.quad(Quad::new(rect(left, top, width, bottom - top)).fill(color.mul_alpha(strength)));
        let text = format.apply(w.value);
        if canvas.measure(&text, &style.label).w + 12.0 <= width {
            canvas.text(&text, &style.label, pt(left + width / 2.0, top + 6.0), HAnchor::Center, VAnchor::Top, color);
        }
    }
}

fn boxes(
    canvas: &mut Canvas,
    zones: &[Zone],
    view: (f64, f64),
    x: &Linear,
    y: &Linear,
    color: vui_core::Color,
) {
    for z in zones.iter().filter(|z| z.x0 <= view.1 && z.x1 >= view.0) {
        let (left, right) = (x.map(z.x0.max(view.0)), x.map(z.x1.min(view.1)));
        let (top, bottom) = (y.map(z.high), y.map(z.low));
        if z.low == z.high {
            let stroke = Stroke::new(1.0).cap(Cap::Butt).dashed(&[6.0, 4.0], 0.0);
            canvas.vector().polyline(
                &[pt(left, top), pt(right, top)],
                &stroke,
                color.mul_alpha(0.9),
            );
            continue;
        }
        let area = rect(
            left.min(right),
            top.min(bottom),
            (right - left).abs().max(1.0),
            (bottom - top).abs().max(1.0),
        );
        canvas.quad(
            Quad::new(area)
                .fill(color.mul_alpha(0.12))
                .border(1.0, color.mul_alpha(0.5)),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn candles(
    canvas: &mut Canvas,
    rows: &[Candle],
    spacing: f64,
    x: &Linear,
    y: &Linear,
    ink: vui_core::Color,
    style: &VizStyle,
    market: bool,
) {
    let slot = spacing as f32 * per_unit(x);
    let width = (slot * 0.7).clamp(1.0, 16.0);
    let wick = 1.0;
    for c in rows {
        let rising = c.close >= c.open;
        let ink = match (market, rising) {
            (false, _) => ink,
            (true, true) => style.up,
            (true, false) => style.down,
        };
        let cx = x.map(c.x);
        let (high, low) = (y.map(c.high), y.map(c.low));
        canvas.quad(Quad::new(rect(cx - wick / 2.0, high, wick, (low - high).max(1.0))).fill(ink));
        if width < 2.5 {
            continue;
        }
        let (a, b) = (y.map(c.open), y.map(c.close));
        let body = rect(cx - width / 2.0, a.min(b), width, (a - b).abs().max(1.0));
        let quad = Quad::new(body).radii(1.0);
        // Without colour, up candles are hollow and down candles solid, readable either way.
        canvas.quad(if rising && !market {
            quad.fill(style.bg).border(1.0, ink)
        } else {
            quad.fill(ink)
        });
    }
}

#[cfg(test)]
mod tests;

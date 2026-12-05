use super::*;

fn ramp(n: usize) -> Vec<(f64, f64)> {
    (0..n).map(|i| (i as f64, 100.0 + i as f64)).collect()
}

#[test]
fn bad_numbers_are_dropped_and_points_come_out_in_order() {
    let c = Chart::new().line(
        "a",
        &[
            (2.0, 1.0),
            (f64::NAN, 3.0),
            (0.0, 5.0),
            (1.0, f64::INFINITY),
        ],
    );
    match &c.layers[0].mark {
        Mark::Line { points, .. } => assert_eq!(points, &[(0.0, 5.0), (2.0, 1.0)]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn x_extent_gives_bars_half_a_bar_at_each_end() {
    let line = Chart::new().line("a", &ramp(11));
    assert_eq!(line.x_extent(), (0.0, 10.0));
    let bars = Chart::new().bars("a", &ramp(11));
    assert_eq!(bars.x_extent(), (-0.5, 10.5));
    assert_eq!(Chart::new().x_extent(), (0.0, 1.0));
}

#[test]
fn y_extent_anchors_bars_at_zero_and_floats_lines() {
    let (lo, hi) = Chart::new()
        .bars("a", &ramp(10))
        .y_extent(Panel::Main, (0.0, 9.0), 5);
    assert_eq!(lo, 0.0);
    assert!(hi >= 109.0);
    let (lo, hi) = Chart::new()
        .line("a", &ramp(10))
        .y_extent(Panel::Main, (0.0, 9.0), 5);
    assert!(
        lo > 50.0 && lo <= 100.0,
        "a line far from zero is not stretched down to it: {lo}"
    );
    assert!(hi >= 109.0);
    let (lo, _) =
        Chart::new()
            .line("a", &ramp(10))
            .from_zero()
            .y_extent(Panel::Main, (0.0, 9.0), 5);
    assert_eq!(lo, 0.0);
}

#[test]
fn y_extent_follows_the_visible_window_and_a_flat_series_gets_room() {
    let mut pts = ramp(100);
    pts[90].1 = 1000.0;
    let c = Chart::new().line("a", &pts);
    let (_, hi_all) = c.y_extent(Panel::Main, (0.0, 99.0), 5);
    let (_, hi_early) = c.y_extent(Panel::Main, (0.0, 20.0), 5);
    assert!(hi_all >= 1000.0 && hi_early < 200.0, "{hi_all} {hi_early}");
    let (lo, hi) = Chart::new()
        .line("flat", &[(0.0, 5.0), (1.0, 5.0)])
        .y_extent(Panel::Main, (0.0, 1.0), 5);
    assert!(lo < 5.0 && hi > 5.0);
}

#[test]
fn panels_have_separate_ranges() {
    let c = Chart::new()
        .line("price", &ramp(10))
        .volume("vol", &[(0.0, 5_000_000.0), (9.0, 8_000_000.0)]);
    assert!(c.has_strip());
    let (_, main_hi) = c.y_extent(Panel::Main, (0.0, 9.0), 5);
    let (_, strip_hi) = c.y_extent(Panel::Strip, (0.0, 9.0), 3);
    assert!(main_hi < 200.0 && strip_hi >= 8_000_000.0);
}

#[test]
fn within_keeps_one_neighbour_either_side() {
    let pts = ramp(10);
    let seen = within(&pts, |p| p.0, (3.5, 5.5));
    assert_eq!(seen.first().unwrap().0, 3.0);
    assert_eq!(seen.last().unwrap().0, 6.0);
    assert_eq!(
        within(&pts, |p| p.0, (100.0, 200.0)).len(),
        1,
        "the last point, so a line can enter from the edge"
    );
    assert!(within::<(f64, f64)>(&[], |p| p.0, (0.0, 1.0)).is_empty());
}

#[test]
fn candles_span_high_to_low() {
    let rows = [
        Candle {
            x: 0.0,
            open: 10.0,
            high: 14.0,
            low: 8.0,
            close: 12.0,
        },
        Candle {
            x: 1.0,
            open: 12.0,
            high: 13.0,
            low: 5.0,
            close: 6.0,
        },
    ];
    let c = Chart::new().candles("px", &rows);
    let (lo, hi) = c.y_extent(Panel::Main, (0.0, 1.0), 5);
    assert!(lo <= 5.0 && hi >= 14.0);
    assert_eq!(c.x_extent(), (-0.5, 1.5));
}

#[test]
fn stacked_bars_sit_on_each_other_and_the_range_covers_the_totals() {
    let c = Chart::new()
        .bars("a", &indexed(&[3.0, 2.0, -1.0]))
        .bars("b", &indexed(&[4.0, -2.0, -3.0]))
        .stacked();
    let s = c.stacks();
    assert_eq!((s[1][0].base, s[1][0].top), (3.0, 7.0), "b starts where a ends");
    assert_eq!((s[1][1].base, s[1][1].top), (0.0, -2.0), "negatives grow down from zero on their own");
    assert_eq!((s[1][2].base, s[1][2].top), (-1.0, -4.0));
    assert!(s[1][0].outer && !s[0][0].outer, "only the outermost segment on a side is rounded");
    assert!(s[0][1].outer && s[1][1].outer, "a positive and a negative are each outermost on their side");
    let (lo, hi) = c.y_extent(Panel::Main, c.x_extent(), 5);
    assert!(lo <= -4.0 && hi >= 7.0, "{lo}..{hi}");
    assert!(Chart::new().bars("a", &ramp(3)).stacks().iter().all(Vec::is_empty), "only stacked charts stack");
}

#[test]
fn grouped_bars_take_a_slot_each_and_lines_are_left_out() {
    let c = Chart::new()
        .bars("a", &indexed(&[1.0, 2.0]))
        .line("trend", &indexed(&[1.0, 2.0]))
        .bars("b", &indexed(&[3.0, 4.0]))
        .volume("v", &indexed(&[1.0, 1.0]))
        .grouped();
    let stacks = c.stacks();
    let at = |i: usize| {
        let p = c.place(i, &stacks);
        (p.slot, p.of)
    };
    assert_eq!(at(0), (0, 2));
    assert_eq!(at(2), (1, 2));
    assert_eq!(at(3), (0, 1), "the volume strip keeps its own width");
}

#[test]
fn categories_name_whole_numbers_only() {
    let c = Chart::new().categories(["Q1", "Q2"]).bars("a", &indexed(&[1.0, 2.0]));
    assert_eq!(c.category(1.0), Some("Q2"));
    assert_eq!(c.category(0.5), None);
    assert_eq!(c.category(2.0), None);
    assert_eq!(c.category(-1.0), None);
}

#[test]
fn zones_widen_the_range_they_are_in_view_of_and_run_off_the_right() {
    let c = Chart::new()
        .line("a", &ramp(10))
        .zones("z", &[Zone { x0: 2.0, x1: f64::INFINITY, low: 150.0, high: 140.0 }, Zone { x0: 20.0, x1: 30.0, low: 0.0, high: 1.0 }]);
    match &c.layers[1].mark {
        Mark::Zones(z) => assert_eq!((z[0].low, z[0].high), (140.0, 150.0), "low and high put in order"),
        other => panic!("{other:?}"),
    }
    let (_, hi) = c.y_extent(Panel::Main, (0.0, 9.0), 5);
    assert!(hi >= 150.0, "the zone in view counts");
    let (lo, _) = c.y_extent(Panel::Main, (0.0, 9.0), 5);
    assert!(lo > 1.0, "the zone out of view doesn't");
    assert_eq!(c.min_span(), 4.0, "zones leave zooming to the line");
}

#[test]
fn washes_say_their_value_take_no_part_in_the_range_and_quiet_layers_stay_out_of_the_probe() {
    let style = crate::style::VizStyle::from_palette(&vui_core::Theme::light().palette);
    let chart = Chart::new()
        .washes("Holding added", &[Wash { x0: 0.0, x1: 5.0, value: 1.5 }, Wash { x0: 5.0, x1: 10.0, value: -0.5 }])
        .line("Crowd", &ramp(11))
        .opacity(0.3)
        .unprobed()
        .line("Price", &ramp(11))
        .step("Holding", &[(0.0, 20.0), (5.0, 21.5), (10.0, 21.0)])
        .strip();
    let (lo, hi) = chart.y_extent(Panel::Main, (0.0, 10.0), 5);
    assert!(lo >= 90.0 && hi <= 120.0, "the washes leave the range to the prices: {lo} {hi}");
    assert_eq!(chart.layers[3].panel, Panel::Strip);
    assert_eq!(chart.layers[1].opacity, 0.3);
    let p = probe(&chart, &style, 6.0).unwrap();
    let names: Vec<&str> = p.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Holding added", "Price", "Holding"], "the crowd is left out");
    assert_eq!((p.rows[0].value.as_str(), p.rows[0].color), ("-0.5", style.down), "the wash under the pointer, in red");
    assert_eq!(probe(&chart, &style, 1.0).unwrap().rows[0].color, style.up);
}

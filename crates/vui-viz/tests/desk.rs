//! The pieces of a desk of raised panels, drawn for real and compared with stored pictures: the icon
//! rail, a sidebar card whose open page is raised and whose pages carry counts, stat cards, diverging
//! bars and a butterfly of calls against puts. Drawn in Mist, the cool grey theme made for it, and in
//! Graphite.

use vui_core::palette;
use vui_core::{Fill, Shadow, Theme, Tone, size};
use vui_icons::set;
use vui_render::assert_golden;
use vui_render::testing::render_with;
use vui_runtime::testing::TestUi;
use vui_runtime::{Align, Builder, IntoElement, Parent, Radius, Styled, column, label, row, small};
use vui_viz::{Butterfly, Diverging, butterfly, diverging};
use vui_widgets::{Trend, list, nav_item, nav_section, rail, rail_divider, rail_item, rail_mark, stat_card, stat_frame};

fn frame(theme: Theme, w: f32, h: f32, view: impl IntoElement<()>) -> vui_render::Image {
    let mut t = TestUi::<()>::with_theme(size(w, h), theme, 2.0);
    t.view(view);
    let _ = t.scene();
    t.settle();
    let scene = t.scene();
    render_with(&scene, t.ui.resources())
}

fn side_card() -> impl IntoElement<()> {
    column().width(232.0).shrink(0.0).padding(12.0).gap(16.0).rounded(Radius::Card).bg(Tone::Bg).shadow(Shadow::SOFT).children((
        column().gap(2.0).padding_x(12.0).padding_y(4.0).children((label("Research").weight(600), small("NSE · prices to 20 Nov").color(Tone::Text3))),
        nav_section("Market").child(list().children((
            nav_item(set::HOME, "Overview").count(0).raised(true),
            nav_item(set::ARROW_UP_DOWN, "FII & DII").count(3).raised(false),
            nav_item(set::BAR_CHART, "Derivatives").raised(false),
        ))),
        nav_section("Screens").child(list().children((nav_item(set::STAR, "Rankings").count(12).raised(false), nav_item(set::TRENDING_UP, "Momentum").count(48).raised(false)))),
    ))
}

fn the_rail() -> impl IntoElement<()> {
    column().gap(8.0).children((
        rail().children((
            rail_mark(set::SPARKLES, "Research"),
            rail_divider(),
            rail_item(set::HOME, "Market", true, ()),
            rail_item(set::FILTER, "Screens", false, ()),
            rail_item(set::BAR_CHART, "Indices", false, ()),
            rail_item(set::BRIEFCASE, "IPOs", false, ()),
        )),
        rail().child(rail_item(set::SETTINGS, "Settings", false, ())),
    ))
}

fn flows() -> Diverging {
    Diverging::new()
        .row("Financial Services", 4210.0, "+4,210")
        .row("Information Technology", -1830.0, "−1,830")
        .row("Oil & Gas", 960.0, "+960")
        .row("Metals", -420.0, "−420")
        .row("FMCG", 150.0, "+150")
        .sorted()
}

fn chain() -> Butterfly {
    let strikes = [25300, 25400, 25500, 25600, 25700, 25800, 25900];
    let calls = [12.0, 18.0, 25.0, 41.0, 66.0, 92.0, 71.0];
    let puts = [64.0, 88.0, 70.0, 52.0, 30.0, 14.0, 8.0];
    let mut b = Butterfly::new("Calls", "Puts");
    for i in 0..strikes.len() {
        b = b.row(format!("{}", strikes[i]), calls[i], puts[i], format!("{}L", calls[i]), format!("{}L", puts[i]));
    }
    b.mark(Some(3))
}

fn desk() -> impl IntoElement<()> {
    let content = column().grow(1.0).min_width(0.0).gap(16.0).children((
        row().gap(16.0).children((
            stat_card("FII net, today", "−2,410").delta("38%", Trend::Down).note("₹ crore · 20 Nov").key("fii").into_element(),
            stat_card("DII net, today", "+3,120").delta("12%", Trend::Up).note("₹ crore · 20 Nov").key("dii").into_element(),
        )),
        stat_frame().gap(12.0).children((label("FPI flows by sector, fortnight").color(Tone::Text2), diverging(flows()).still())),
        stat_frame().gap(12.0).children((label("Open interest by strike · Nifty").color(Tone::Text2), butterfly(chain()).still())),
    ));
    row().fill().padding(16.0).gap(16.0).align_items(Align::Start).bg(Tone::Side).children((the_rail(), side_card(), content.bg(Fill::NONE)))
}

#[test]
fn the_desk_in_mist() {
    assert_golden!("desk_mist", frame(palette::theme("mist").unwrap(), 1080.0, 720.0, desk()));
}

#[test]
fn the_desk_in_dark() {
    assert_golden!("desk_dark", frame(Theme::dark(), 1080.0, 720.0, desk()));
}

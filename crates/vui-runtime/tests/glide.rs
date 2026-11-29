//! Glide: an element marked to glide springs from where it was drawn to where a new view lays it
//! out, as a window glides into its tile; one that shows up afresh beside others pops in.

mod common;

use common::*;
use vui_core::{Command, LayerCmd, Preferences, Rect, Scene, Tone, pt, rect, size};
use vui_runtime::testing::texts;
use vui_runtime::{Builder, IntoElement, Parent, Styled, column, div, label, row};

const GAP: f32 = 6.0;

/// Two tiles side by side, the first `first` wide, each holding a box that fills it.
fn tiles(first: f32) -> impl IntoElement<Msg> {
    let tile = |name: &'static str, inner: &'static str| div().key(name).glide().bg(Tone::Side).child(div().key(inner).grow(1.0).bg(Tone::Bg));
    row().gap(GAP).fill().children((tile("a", "a-in").width(first).shrink(0.0), tile("b", "b-in").grow(1.0).on_click(Msg::Click("b"))))
}

fn layers(scene: &Scene) -> Vec<&LayerCmd> {
    scene
        .commands
        .iter()
        .filter_map(|c| match c {
            Command::Layer(l) => Some(&**l),
            _ => None,
        })
        .collect()
}

fn between(v: f32, a: f32, b: f32) -> bool {
    v > a.min(b) + 0.5 && v < a.max(b) - 0.5
}

#[test]
fn a_tile_glides_from_where_it_was_drawn_to_where_it_is_laid_out() {
    let mut t = ui(600.0, 200.0);
    t.view(tiles(200.0));
    t.settle();
    let (a0, b0) = (t.rect("a"), t.rect("b"));
    t.view(tiles(400.0));
    assert_eq!((t.rect("a"), t.rect("b")), (a0, b0), "drawn where they were, at first");
    t.advance(1.0 / 60.0);
    let (a1, b1) = (t.rect("a"), t.rect("b"));
    assert!(between(a1.w, 200.0, 400.0) && between(b1.x, b0.x, 406.0), "on their way: {a1:?} {b1:?}");
    // The edge they share moves as one, so the gap between them holds all the way.
    for _ in 0..40 {
        let (a, b) = (t.rect("a"), t.rect("b"));
        assert!((b.x - a.right() - GAP).abs() < 0.01, "gap {}", b.x - a.right());
        t.advance(1.0 / 60.0);
    }
    t.settle();
    assert_eq!((t.rect("a"), t.rect("b")), (rect(0.0, 0.0, 400.0, 200.0), rect(406.0, 0.0, 194.0, 200.0)));
}

#[test]
fn it_passes_its_place_a_little_and_comes_back() {
    let mut t = ui(600.0, 200.0);
    t.view(tiles(100.0));
    t.settle();
    t.view(tiles(400.0));
    let mut most: f32 = 0.0;
    for _ in 0..60 {
        t.advance(1.0 / 60.0);
        most = most.max(t.rect("a").w);
    }
    assert!(most > 401.0 && most < 430.0, "a little past: {most}");
    t.settle();
    assert_eq!(t.rect("a").w, 400.0);
}

#[test]
fn what_it_holds_is_laid_out_at_the_size_it_is_drawn_at() {
    let mut t = ui(600.0, 200.0);
    t.view(tiles(200.0));
    t.settle();
    t.view(tiles(400.0));
    for _ in 0..20 {
        t.advance(1.0 / 60.0);
        let (a, inner) = (t.rect("a"), t.rect("a-in"));
        assert_eq!((inner.x, inner.w), (a.x, a.w), "it fills the tile as drawn");
    }
    t.settle();
    assert_eq!(t.rect("a-in").w, 400.0);
}

#[test]
fn built_again_elsewhere_it_glides_by_its_name() {
    let mut t = ui(600.0, 200.0);
    // The panel moves from the left column to the right one: a new element in a new parent.
    let view = |left: bool| {
        let panel = || div().key("panel").glide_as(["card-panel"]).height(80.0).bg(Tone::Side);
        row().fill().children((column().key("left").width(300.0).child(left.then(panel)), column().key("right").grow(1.0).justify(vui_runtime::Justify::End).child((!left).then(panel))))
    };
    t.view(view(true));
    t.settle();
    let was = t.rect("panel");
    t.view(view(false));
    assert_eq!(t.rect("panel"), was, "drawn where the old one was");
    t.settle();
    assert_eq!(t.rect("panel"), rect(300.0, 120.0, 300.0, 80.0));
}

#[test]
fn a_held_press_and_a_resized_window_move_it_at_once() {
    let mut t = ui(600.0, 200.0);
    t.view(tiles(200.0));
    t.settle();
    // A splitter being dragged: the tiles follow the pointer, not a spring.
    t.press(pt(590.0, 100.0));
    t.view(tiles(300.0));
    assert_eq!(t.rect("a").w, 300.0);
    t.release(pt(590.0, 100.0));
    t.settle();
    t.ui.set_size(size(800.0, 200.0));
    t.view(tiles(300.0));
    assert_eq!(t.rect("b"), rect(306.0, 0.0, 494.0, 200.0), "the window grew: no glide");
}

#[test]
fn with_reduced_motion_it_is_simply_there() {
    let mut t = ui(600.0, 200.0);
    t.ui.set_preferences(Preferences { reduce_motion: true, ..Preferences::DEFAULT });
    t.view(tiles(200.0));
    t.settle();
    t.view(tiles(400.0));
    assert_eq!(t.rect("a").w, 400.0);
}

#[test]
fn on_layout_hears_where_it_lands_once() {
    let mut t = ui(600.0, 200.0);
    let view = |first: f32| row().fill().children((div().key("a").width(first).shrink(0.0), div().key("b").glide().grow(1.0).on_layout(|r| Msg::Text(format!("{} {}", r.x, r.w)))));
    t.view(view(100.0));
    t.settle();
    t.messages();
    t.view(view(300.0));
    t.settle();
    assert_eq!(t.messages(), [Msg::Text("300 300".into())]);
}

#[test]
fn a_tile_that_shows_up_beside_others_pops_in_but_not_the_first_ones() {
    let mut t = ui(600.0, 200.0);
    let view = |both: bool| {
        let tile = |name: &'static str| div().key(name).glide().grow(1.0).bg(Tone::Side);
        row().gap(GAP).fill().child(tile("a")).child(both.then(|| tile("b")))
    };
    t.view(view(false));
    assert!(layers(&t.scene()).is_empty(), "the first view is simply drawn");
    t.settle();
    t.view(view(true));
    let b: Rect = t.rect("b");
    assert_eq!(b, rect(303.0, 0.0, 297.0, 200.0), "it takes its room at once");
    t.advance(1.0 / 60.0);
    let scene = t.scene();
    let grown = layers(&scene).iter().map(|l| l.transform.a).find(|a| *a < 1.0).expect("it grows into its place");
    assert!(grown > 0.88 && grown < 1.0, "from a little smaller: {grown}");
    t.settle();
    assert!(layers(&t.scene()).is_empty(), "at rest, drawn as it is");
}

#[test]
fn a_glide_that_meets_a_new_view_carries_on_from_where_it_is() {
    let mut t = ui(600.0, 200.0);
    t.view(tiles(100.0));
    t.settle();
    t.view(tiles(400.0));
    t.advance(0.05);
    let a = t.rect("a").w;
    // The same view again, as when new data comes in: the glide goes on undisturbed.
    t.view(tiles(400.0));
    assert_eq!(t.rect("a").w, a);
    t.advance(1.0 / 60.0);
    assert!(t.rect("a").w > a, "still growing");
}

/// Tiles side by side, each with its name written in it.
fn named(names: &[&'static str]) -> impl IntoElement<Msg> {
    row().gap(GAP).fill().children(names.iter().map(|n| div().key(*n).glide().grow(1.0).bg(Tone::Side).child(label(n.to_uppercase()))).collect::<Vec<_>>())
}

#[test]
fn a_tile_that_leaves_pops_out_where_it_was_as_the_others_take_its_room() {
    let mut t = ui(600.0, 200.0);
    t.view(named(&["a", "b"]));
    t.settle();
    let a = t.rect("a");
    t.view(named(&["a"]));
    assert!(t.ui.rect_of("b").is_none(), "out of the tree at once");
    t.advance(1.0 / 30.0);
    let scene = t.scene();
    assert!(texts(&scene).contains(&"B".to_string()), "still drawn while it goes");
    let shrinking = layers(&scene).iter().map(|l| l.transform.a).find(|a| *a < 1.0).expect("drawn smaller");
    assert!(shrinking > 0.89, "a little smaller: {shrinking}");
    assert!(t.rect("a").w > a.w + 1.0 && t.rect("a").w < 600.0, "the other glides into its room");
    t.settle();
    assert!(!texts(&t.scene()).contains(&"B".to_string()), "gone once faded");
    assert_eq!(t.rect("a").w, 600.0);
}

#[test]
fn a_tile_built_again_elsewhere_moves_and_does_not_pop_out() {
    let mut t = ui(600.0, 200.0);
    let view = |left: bool| {
        let tile = || div().key("x").glide().height(80.0).bg(Tone::Side).child(label("X"));
        row().fill().children((column().key("l").width(300.0).child(left.then(tile)), column().key("r").grow(1.0).child((!left).then(tile))))
    };
    t.view(view(true));
    t.settle();
    t.view(view(false));
    t.advance(1.0 / 60.0);
    let drawn = texts(&t.scene()).iter().filter(|s| *s == "X").count();
    assert_eq!(drawn, 1, "drawn once, on its way");
}

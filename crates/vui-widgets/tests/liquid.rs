//! Liquid glass: it stretches along the way it moves and wobbles back to its shape when it stops,
//! swells while pressed, and turns its light toward the pointer; all of it held still by the
//! theme's `glass.motion` of 0.

use vui_core::glass::Shape;
use vui_core::{Command, Spring, Theme, pt, size};
use vui_runtime::testing::TestUi;
use vui_runtime::{Builder, Parent, Styled, div};

fn glass(t: &mut TestUi<()>) -> Shape {
    let scene = t.scene();
    scene
        .commands
        .iter()
        .find_map(|c| match c {
            Command::Custom(c) if c.pass == vui_core::glass::PASS => Shape::read(c),
            _ => None,
        })
        .expect("glass is drawn")
}

/// A drop of glass 60 by 40 at `x` along a track, sliding there on a spring.
fn track(x: f32) -> vui_runtime::Div<()> {
    div().width(400.0).height(120.0).child(div().key("g").absolute().left(x).top(40.0).size(60.0, 40.0).rounded(20.0).glass().transition(Spring::SMOOTH))
}

fn open(theme: Theme) -> TestUi<()> {
    let mut t: TestUi<()> = TestUi::with_theme(size(480.0, 200.0), theme, 1.0);
    t.view(track(0.0));
    t.settle();
    t
}

/// Slides the drop across, a frame at a time: how much longer and thinner than laid out it was
/// drawn at most, and whether it was squashed shorter than laid out as it settled.
fn slide(t: &mut TestUi<()>) -> (f32, f32, bool) {
    t.view(track(300.0));
    let (mut longer, mut thinner, mut squashed) = (0.0f32, 0.0f32, false);
    for _ in 0..90 {
        t.advance(1.0 / 60.0);
        let (s, r) = (glass(t), t.rect("g"));
        longer = longer.max(s.a.w - r.w);
        thinner = thinner.max(r.h - s.a.h);
        squashed |= s.a.w < r.w - 0.3;
    }
    (longer, thinner, squashed)
}

#[test]
fn a_moving_drop_of_glass_stretches_along_its_way_and_wobbles_back_to_its_shape() {
    let mut t = open(Theme::light());
    assert_eq!(glass(&mut t).a, t.rect("g"), "at rest it is its own shape");
    let (longer, thinner, squashed) = slide(&mut t);
    assert!(longer > 3.0, "stretched along the slide: {longer}");
    assert!(thinner > 1.0, "and thinner across it: {thinner}");
    assert!(squashed, "stopping, it overshoots shorter before it settles");
    t.settle();
    let (s, r) = (glass(&mut t), t.rect("g"));
    assert!((s.a.w - r.w).abs() < 0.1 && (s.a.h - r.h).abs() < 0.1, "settled to its shape: {:?} {r:?}", s.a);
    assert_eq!(r.x, 300.0);
}

#[test]
fn still_glass_keeps_its_shape_however_it_moves() {
    let mut theme = Theme::light();
    theme.glass.motion = 0.0;
    let mut t = open(theme);
    assert_eq!(slide(&mut t), (0.0, 0.0, false));
}

#[test]
fn the_light_on_the_glass_turns_toward_the_pointer_and_back() {
    let mut t = open(Theme::light());
    assert_eq!(glass(&mut t).glass.light, vui_core::theme::LIGHT, "from above and to the left");
    // To its right, level with it.
    let r = t.rect("g");
    t.move_to(pt(r.right() + 30.0, r.center().y));
    t.advance(1.0);
    let [x, y] = glass(&mut t).glass.light;
    assert!(x > 0.9 && y.abs() < 0.3, "the light comes from the right: {x} {y}");
    // Far away, it goes back.
    t.move_to(pt(470.0, 190.0));
    t.advance(1.0);
    let [x, y] = glass(&mut t).glass.light;
    assert!((x - vui_core::theme::LIGHT[0]).abs() < 0.05 && (y - vui_core::theme::LIGHT[1]).abs() < 0.05, "{x} {y}");
}

#[test]
fn pressed_glass_swells_and_settles_back() {
    let mut t: TestUi<()> = TestUi::with_theme(size(240.0, 160.0), Theme::light(), 1.0);
    t.view(div().padding(40.0).child(div().key("b").size(80.0, 36.0).rounded(18.0).glass().on_click(())));
    t.settle();
    let c = t.center("b");
    t.press(c);
    t.advance(0.4);
    let (s, r) = (glass(&mut t), t.rect("b"));
    assert!(s.a.w > r.w + 2.0 && s.a.h > r.h + 2.0, "swollen: {:?} {r:?}", s.a);
    assert!(s.glass.magnify > 1.0, "and enlarging what is under it");
    t.release(c);
    t.settle();
    assert!((glass(&mut t).a.w - r.w).abs() < 0.1, "back to its shape");
}

/// A screen 600 by 400 with a sheet that opens out of a button 40 round at its foot's middle.
fn screen(open: bool) -> vui_runtime::Div<()> {
    let room = vui_core::rect(0.0, 0.0, 600.0, 400.0);
    let button = vui_core::rect(280.0, 350.0, 40.0, 40.0);
    let to = vui_core::rect(10.0, 10.0, 580.0, 330.0);
    div().size(600.0, 400.0).child(vui_widgets::liquid_sheet(open, room, button, to).key("sheet"))
}

#[test]
fn a_sheet_springs_out_of_its_button_to_fill_its_place_stretching_and_back_into_it() {
    let mut t: TestUi<()> = TestUi::with_theme(size(600.0, 400.0), Theme::light(), 1.0);
    t.view(screen(false));
    t.settle();
    assert_eq!(t.rect("sheet"), vui_core::rect(280.0, 350.0, 40.0, 40.0), "shut, it is the button");

    t.view(screen(true));
    let mut stretched = false;
    for i in 0..60 {
        t.advance(1.0 / 60.0);
        let (s, r) = (glass(&mut t), t.rect("sheet"));
        if i == 3 {
            assert!(r.w > 40.0 && r.w < 580.0 && r.y < 350.0, "on its way: {r:?}");
        }
        stretched |= (s.a.h - r.h).abs() > 1.0 || (s.a.w - r.w).abs() > 1.0;
    }
    assert!(stretched, "glass that moves stretches as it goes");
    t.settle();
    assert_eq!(t.rect("sheet"), vui_core::rect(10.0, 10.0, 580.0, 330.0), "open, it fills its place");

    t.view(screen(false));
    t.settle();
    assert_eq!(t.rect("sheet"), vui_core::rect(280.0, 350.0, 40.0, 40.0), "and shuts back into the button");
}

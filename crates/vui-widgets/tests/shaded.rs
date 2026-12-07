//! The shaded boxes: gradients from the element's style, the aurora, the border beam and the
//! spotlight. What they draw is checked as golden frames in vui-render; here, which commands they
//! send, where, and when they ask for frames.

use vui_core::shading::{self, Gradient};
use vui_core::{Command, CustomCmd, Scene, Tone, pt};
use vui_runtime::testing::TestUi;
use vui_runtime::{Align, Builder, IntoElement, Parent, Styled, column, div, label};
use vui_widgets::{aurora, border_beam, spotlight};

fn shaded(scene: &Scene) -> Vec<&CustomCmd> {
    scene
        .commands
        .iter()
        .filter_map(|c| match c {
            Command::Custom(c) if c.pass == shading::PASS => Some(c),
            _ => None,
        })
        .collect()
}

fn kind(c: &CustomCmd) -> f32 {
    c.data[0]
}

fn window(view: impl IntoElement<()>) -> TestUi<()> {
    let mut t = TestUi::new(320.0, 240.0);
    t.view(column().padding(20.0).align_items(Align::Start).child(view));
    t
}

#[test]
fn a_gradient_fills_the_element_under_its_children() {
    let mut t = window(div().key("g").width(100.0).height(40.0).rounded(8.0).gradient(Gradient::linear(90.0, [Tone::Accent, Tone::Purple])).child(label("Hi")));
    let scene = t.scene();
    let found = shaded(&scene);
    assert_eq!(found.len(), 1);
    assert_eq!(kind(found[0]), shading::LINEAR);
    assert_eq!(found[0].rect, t.rect("g"));
    let at = |pred: &dyn Fn(&Command) -> bool| scene.commands.iter().position(pred).unwrap();
    let text = at(&|c| matches!(c, Command::Text(_)));
    let fill = at(&|c| matches!(c, Command::Custom(_)));
    assert!(fill < text, "the label is drawn over the gradient");
}

#[test]
fn a_gradient_border_is_a_ring() {
    let mut t = window(div().width(100.0).height(40.0).gradient_border(2.0, Gradient::conic([Tone::Accent, Tone::Purple])));
    let scene = t.scene();
    let found = shaded(&scene);
    assert_eq!(found.len(), 1);
    assert_eq!(kind(found[0]), shading::CONIC);
    assert_eq!(*found[0].data.last().unwrap(), 2.0, "the ring width");
}

#[test]
fn an_aurora_moves_unless_held_still() {
    let mut t = window(aurora().key("a").width(200.0).height(100.0).child(label("Hello")));
    assert!(t.ui.needs_frame());
    let time = |t: &mut TestUi<()>| shaded(&t.scene())[0].data[31];
    let first = time(&mut t);
    t.advance(0.5);
    assert!(time(&mut t) > first);
    assert_eq!(kind(shaded(&t.scene())[0]), shading::AURORA);

    let mut t = window(aurora().still(3.0).width(200.0).height(100.0));
    t.settle();
    assert!(!t.ui.needs_frame());
    assert_eq!(time(&mut t), 3.0);
}

#[test]
fn a_border_beam_draws_over_its_children_and_fades_out_when_off() {
    let mut t = window(border_beam(true).width(200.0).height(60.0).child(label("Syncing")));
    let scene = t.scene();
    let beam = scene.commands.iter().position(|c| matches!(c, Command::Custom(c) if c.pass == shading::PASS)).unwrap();
    let text = scene.commands.iter().position(|c| matches!(c, Command::Text(_))).unwrap();
    assert!(beam > text, "the streak runs over the contents");
    assert!(t.ui.needs_frame());

    t.view(column().padding(20.0).align_items(Align::Start).child(border_beam(false).width(200.0).height(60.0).child(label("Syncing"))));
    t.settle();
    assert!(shaded(&t.scene()).is_empty());
    assert!(!t.ui.needs_frame());
}

#[test]
fn a_spotlight_follows_the_pointer_and_fades_when_it_leaves() {
    let mut t = window(spotlight().key("s").width(200.0).height(100.0).child(label("Team")));
    assert!(shaded(&t.scene()).is_empty(), "dark until the pointer comes");
    let r = t.rect("s");
    t.move_to(pt(r.x + 30.0, r.y + 40.0)).settle();
    let lit = shaded(&t.scene()).into_iter().find(|c| kind(c) == shading::SPOTLIGHT).cloned().expect("lit");
    assert_eq!((lit.data[6], lit.data[7]), (30.0, 40.0), "the light is where the pointer is");

    t.move_to(pt(r.x + 150.0, r.y + 10.0)).settle();
    let lit = shaded(&t.scene())[0].clone();
    assert_eq!((lit.data[6], lit.data[7]), (150.0, 10.0));

    t.leave().settle();
    assert!(shaded(&t.scene()).is_empty());
}

#[test]
fn a_pinned_spotlight_ignores_the_pointer() {
    let mut t = window(spotlight().at(10.0, 20.0).key("s").width(200.0).height(100.0));
    let r = t.rect("s");
    t.move_to(pt(r.x + 150.0, r.y + 80.0)).settle();
    let lit = shaded(&t.scene())[0].clone();
    assert_eq!((lit.data[6], lit.data[7]), (10.0, 20.0));
}

#[test]
fn hovering_a_gradient_button_tints_over_the_gradient() {
    let mut t = window(vui_widgets::button::<()>("Upgrade").key("b").primary().gradient(Gradient::linear(90.0, [Tone::Accent, Tone::Purple])));
    let order = |t: &mut TestUi<()>| {
        let scene = t.scene();
        let fill = scene.commands.iter().position(|c| matches!(c, Command::Custom(c) if c.pass == shading::PASS)).unwrap();
        scene.commands[fill + 1..].iter().filter(|c| matches!(c, Command::Quad(q) if q.fill.a > 0.0)).count()
    };
    let before = order(&mut t);
    let c = t.center("b");
    t.move_to(c).settle();
    assert_eq!(order(&mut t), before + 1, "the hover tint lands on top of the gradient");
}

#[test]
fn a_glass_box_sends_the_theme_glass_under_its_children() {
    let mut t = window(div().key("g").width(120.0).height(60.0).rounded(14.0).glass().child(label("Hi")));
    let scene = t.scene();
    let glass: Vec<&CustomCmd> = scene
        .commands
        .iter()
        .filter_map(|c| match c {
            Command::Custom(c) if c.pass == vui_core::glass::PASS => Some(c),
            _ => None,
        })
        .collect();
    assert_eq!(glass.len(), 1);
    let shape = vui_core::glass::Shape::read(glass[0]).unwrap();
    assert_eq!(shape.a, t.rect("g"));
    assert_eq!(shape.ra, 14.0);
    let at = |pred: &dyn Fn(&Command) -> bool| scene.commands.iter().position(pred).unwrap();
    assert!(at(&|c| matches!(c, Command::Custom(_))) < at(&|c| matches!(c, Command::Text(_))), "the label sits on the glass");
}

#[test]
fn a_poured_child_is_one_shape_of_glass_with_its_parent() {
    let glass_of = |t: &mut TestUi<()>| {
        let scene = t.scene();
        scene
            .commands
            .iter()
            .filter_map(|c| match c {
                Command::Custom(c) if c.pass == vui_core::glass::PASS => vui_core::glass::Shape::read(c),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let bar = |card_h: f32| {
        column().padding(40.0).child(
            div().key("bar").margin_top(120.0).width(200.0).height(44.0).rounded(22.0).glass_pour(24.0).child(
                div().key("card").absolute().left(0.0).bottom(54.0).width(160.0).height(card_h).rounded(18.0).poured().glass().child(label("Menu")),
            ),
        )
    };
    let mut t = window(bar(90.0));
    let shapes = glass_of(&mut t);
    assert_eq!(shapes.len(), 1, "one glass for the two, the card's own left out: {shapes:?}");
    assert_eq!((shapes[0].a, shapes[0].b), (t.rect("bar"), t.rect("card")));
    assert_eq!((shapes[0].ra, shapes[0].rb, shapes[0].k), (22.0, 18.0, 24.0));
    // Shut to nothing, the bar's glass is its own box again.
    let mut t = window(bar(0.0));
    let shapes = glass_of(&mut t);
    assert_eq!(shapes.len(), 1);
    assert_eq!((shapes[0].a, shapes[0].b, shapes[0].k), (t.rect("bar"), t.rect("bar"), 0.0));
}

#[test]
fn floating_surfaces_turn_to_glass_only_when_the_look_says_so() {
    let glass_count = |floating: bool| {
        let mut theme = vui_core::Theme::light();
        theme.glass.floating = floating;
        let mut t: TestUi<()> = TestUi::with_theme(vui_core::size(320.0, 240.0), theme, 1.0);
        t.view(column().padding(20.0).child(vui_widgets::dialog((), label("Hello"))));
        t.advance(1.0);
        fn count(commands: &[Command]) -> usize {
            commands
                .iter()
                .map(|c| match c {
                    Command::Custom(c) if c.pass == vui_core::glass::PASS => 1,
                    Command::Layer(l) => count(&l.commands),
                    _ => 0,
                })
                .sum()
        }
        count(&t.scene().commands)
    };
    assert_eq!(glass_count(false), 0, "solid by default");
    assert_eq!(glass_count(true), 1, "the dialog is glass when floating glass is on");
}

#[test]
fn a_toast_on_dark_glass_keeps_light_text() {
    // An inverted toast (light fill, dark text) loses its fill to floating glass and leaves dark
    // text on dark glass, so the toast is drawn as the other floating surfaces are.
    let mut theme = vui_core::Theme::dark();
    theme.glass.floating = true;
    let text = theme.palette.get(Tone::Text);
    let mut t: TestUi<()> = TestUi::with_theme(vui_core::size(420.0, 240.0), theme, 1.0);
    t.view(vui_widgets::toasts(vui_widgets::toast("Squaring off 1 position", None)));
    t.advance(1.0);
    fn colours(commands: &[Command], out: &mut Vec<vui_core::Color>) {
        for c in commands {
            match c {
                Command::Text(t) => out.push(t.color),
                Command::Layer(l) => colours(&l.commands, out),
                _ => {}
            }
        }
    }
    let mut found = Vec::new();
    colours(&t.scene().commands, &mut found);
    assert!(!found.is_empty(), "the toast's text is drawn");
    assert!(found.iter().all(|c| (c.r, c.g, c.b) == (text.r, text.g, text.b)), "text in the theme's text colour: {found:?}");
}

//! Elements that ask where they are (`on_layout`) and drop targets that follow a drag across
//! themselves (`WidgetEvent::DragMoved`).

mod common;

use common::*;
use vui_core::{Event, Point, Rect, pt, rect};
use vui_runtime::{Base, Builder, Dirty, EventCx, Parent, Styled, Widget, WidgetEvent, builder, column, div, row};

fn place(tag: &'static str, r: Rect) -> Msg {
    Msg::Text(format!("{tag} {} {} {} {}", r.x, r.y, r.w, r.h))
}

#[test]
fn an_element_hears_its_place_once_and_again_only_when_it_moves() {
    let mut t = ui(300.0, 200.0);
    let view = |first: f32| row().children((div().key("a").width(first), div().key("b").grow(1.0).on_layout(|r| place("b", r))));
    t.view(view(100.0));
    t.settle();
    assert_eq!(t.messages(), [place("b", rect(100.0, 0.0, 200.0, 200.0))], "told once, where layout put it");
    t.view(view(100.0));
    t.settle();
    assert!(t.messages().is_empty(), "the same view, the same place: nothing to say");
    t.view(view(140.0));
    t.settle();
    assert_eq!(t.messages(), [place("b", rect(140.0, 0.0, 160.0, 200.0))], "a sibling grew, so it moved");
    t.ui.set_size(vui_core::size(400.0, 100.0));
    t.settle();
    assert_eq!(t.messages(), [place("b", rect(140.0, 0.0, 260.0, 100.0))], "the window grew");
}

#[test]
fn a_handler_given_again_hears_the_place_at_once() {
    let mut t = ui(200.0, 100.0);
    let view = |ask: bool| {
        let b = div().key("b").grow(1.0);
        column().child(if ask { b.on_layout(|r| place("b", r)) } else { b })
    };
    t.view(view(true));
    t.settle();
    assert_eq!(t.messages().len(), 1);
    t.view(view(false));
    t.settle();
    assert!(t.messages().is_empty());
    t.view(view(true));
    t.settle();
    assert_eq!(t.messages(), [place("b", rect(0.0, 0.0, 200.0, 100.0))], "nothing moved, but it asked anew");
}

/// Takes the press and turns it into a drag on the first move with the button down.
struct Lifter;

/// Pressed, and dragging.
#[derive(Default)]
struct Lift(bool, bool);

impl<M: 'static> Widget<M> for Lifter {
    type State = Lift;

    fn create_state(&self) -> Lift {
        Lift::default()
    }

    fn update(&self, _old: &Lifter, _state: &mut Lift) -> Dirty {
        Dirty::None
    }

    fn event(&self, lift: &mut Lift, cx: &mut EventCx<M>, event: &WidgetEvent) -> bool {
        match event {
            WidgetEvent::Input(Event::PointerDown { .. }) => {
                *lift = Lift(true, false);
                cx.capture_pointer();
                true
            }
            WidgetEvent::Input(Event::PointerMoved { .. }) if lift.0 && !lift.1 => {
                lift.1 = true;
                cx.start_drag();
                true
            }
            WidgetEvent::Input(Event::PointerUp { .. }) => {
                *lift = Lift::default();
                cx.release_pointer();
                true
            }
            _ => false,
        }
    }
}

struct LifterEl<M: 'static> {
    base: Base<M>,
    widget: Lifter,
}

builder!(LifterEl<M> => Lifter);

fn lifter() -> LifterEl<Msg> {
    LifterEl { base: Base::new(), widget: Lifter }
}

/// Says where a drag is over it, from its own corner, and uses the event.
struct Target(&'static str);

impl Widget<Msg> for Target {
    type State = ();

    fn create_state(&self) {}

    fn update(&self, _old: &Target, _state: &mut ()) -> Dirty {
        Dirty::None
    }

    fn event(&self, _state: &mut (), cx: &mut EventCx<Msg>, event: &WidgetEvent) -> bool {
        let WidgetEvent::DragMoved(p) = event else { return false };
        let at = cx.to_local(*p);
        cx.emit(Msg::Text(format!("{} {} {}", self.0, at.x, at.y)));
        true
    }
}

struct TargetEl<M: 'static> {
    base: Base<M>,
    widget: Target,
    children: Vec<vui_runtime::Element<M>>,
}

builder!(TargetEl<M> => Target, children);

fn target(tag: &'static str) -> TargetEl<Msg> {
    TargetEl { base: Base::new(), widget: Target(tag), children: Vec::new() }
}

fn said(tag: &str, p: Point) -> Msg {
    Msg::Text(format!("{tag} {} {}", p.x, p.y))
}

#[test]
fn a_drop_target_hears_where_a_drag_is_over_it_and_others_do_not() {
    let mut t = ui(300.0, 100.0);
    // The lifter at the left, two targets beside it.
    t.view(row().children((lifter().key("lift").width(100.0), target("a").key("a").width(100.0), target("b").key("b").width(100.0))));
    t.settle();
    t.press(pt(50.0, 50.0));
    t.move_to(pt(60.0, 50.0));
    assert!(t.messages().is_empty(), "the lifter is under the pointer: no target to tell");
    t.move_to(pt(130.0, 40.0));
    assert_eq!(t.messages(), [said("a", pt(30.0, 40.0))]);
    t.move_to(pt(250.0, 10.0));
    assert_eq!(t.messages(), [said("b", pt(50.0, 10.0))]);
    t.release(pt(250.0, 10.0));
    t.move_to(pt(150.0, 10.0));
    assert!(t.messages().is_empty(), "the drag is over: a plain move says nothing");
}

#[test]
fn a_press_that_does_not_drag_tells_no_target() {
    let mut t = ui(300.0, 100.0);
    // A plain clickable box: its press is tracked, but it never drags.
    t.view(row().children((div().key("button").width(100.0).on_click(Msg::Click("button")), target("a").key("a").width(100.0))));
    t.settle();
    t.press(pt(50.0, 50.0));
    t.move_to(pt(150.0, 50.0));
    assert!(t.messages().is_empty());
}

#[test]
fn a_target_that_appears_under_a_still_drag_hears_where_it_is() {
    let mut t = ui(300.0, 100.0);
    t.view(row().children((lifter().key("lift").width(100.0), div().key("empty").width(200.0))));
    t.settle();
    t.press(pt(50.0, 50.0));
    t.move_to(pt(200.0, 50.0));
    assert!(t.messages().is_empty());
    // The app puts a drop target where the pointer already is.
    t.view(row().children((lifter().key("lift").width(100.0), target("late").key("late").width(200.0))));
    t.settle();
    assert_eq!(t.messages(), [said("late", pt(100.0, 50.0))]);
}

#[test]
fn a_target_that_ignores_the_drag_lets_its_parent_hear_it() {
    let mut t = ui(300.0, 100.0);
    // An inner box that does nothing with a drag, inside a target.
    t.view(row().children((lifter().key("lift").width(100.0), target("outer").key("outer").width(200.0).child(div().key("inner").square(50.0)))));
    t.settle();
    t.press(pt(50.0, 50.0));
    t.move_to(pt(60.0, 50.0));
    t.move_to(pt(120.0, 20.0));
    assert_eq!(t.messages(), [said("outer", pt(20.0, 20.0))], "over the inner box, the target around it answers");
}

#[test]
fn a_target_drawn_anew_under_a_still_drag_hears_where_it_is_again() {
    let mut t = ui(300.0, 100.0);
    let view = |tag: &'static str| row().children((lifter().key("lift").width(100.0), target(tag).key("t").width(200.0)));
    t.view(view("old"));
    t.settle();
    t.press(pt(50.0, 50.0));
    t.move_to(pt(60.0, 50.0));
    t.move_to(pt(150.0, 50.0));
    assert_eq!(t.messages(), [said("old", pt(50.0, 50.0))]);
    // The same box in the same place, built with new data, as an app does when its state changes.
    t.view(view("new"));
    t.settle();
    assert_eq!(t.messages(), [said("new", pt(50.0, 50.0))], "nothing moved, but it may answer differently now");
    t.release(pt(150.0, 50.0));
    t.view(view("after"));
    t.settle();
    assert!(t.messages().is_empty(), "no drag, nothing to hear");
}

//! A drag handle that reports how far it went: what moves a floating card by its header.

use vui_core::Point;
use vui_runtime::testing::TestUi;
use vui_runtime::{App, Builder, Cx, IntoElement, Parent, Styled, column};
use vui_widgets::drag_source;

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Moved(f32, f32),
}

#[derive(Default)]
struct Card {
    at: (f32, f32),
}

impl App for Card {
    type Msg = Msg;

    fn update(&mut self, Msg::Moved(dx, dy): Msg, _cx: &mut Cx<Msg>) {
        self.at.0 += dx;
        self.at.1 += dy;
    }

    fn view(&self) -> impl IntoElement<Msg> {
        column().key("head").width(200.0).height(40.0).child(drag_source().on_moved(Msg::Moved))
    }
}

#[test]
fn a_drag_moves_by_what_the_pointer_went_and_a_click_does_not() {
    let mut t = TestUi::with_app(400.0, 300.0, Card::default());
    let from = t.center("head");
    t.press(from);
    t.release(from);
    assert_eq!(t.app::<Card>().at, (0.0, 0.0), "a click moves nothing");

    t.press(from);
    t.move_to(Point { x: from.x + 3.0, y: from.y });
    assert_eq!(t.app::<Card>().at, (0.0, 0.0), "under the drag threshold nothing moves");
    t.move_to(Point { x: from.x + 20.0, y: from.y + 10.0 });
    t.move_to(Point { x: from.x + 50.0, y: from.y - 5.0 });
    t.release(Point { x: from.x + 50.0, y: from.y - 5.0 });
    assert_eq!(t.app::<Card>().at, (50.0, -5.0), "the whole way, counted from the press");
}

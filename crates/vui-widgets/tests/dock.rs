//! Docking driven by the pointer: a card dragged toward a side of another takes that half of it,
//! toward the dock's edge a whole side, into a corner the corner card's half, with a highlight
//! that shows where and glides between places; over itself it stays, and off the dock it is torn
//! off. A click on the title of a card holding several opens the menu of them, and a double click
//! fills the dock.

use vui_core::{Edge, Point, Rect};
use vui_runtime::testing::TestUi;
use vui_runtime::{App, Builder, Cx, IntoElement, Parent, Styled, column, label, row};
use vui_widgets::{DockEvent, DockMsg, DockNode, DockPanel, DockPlace, DockTree, Docking, dock, drag_source};

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Dock(DockMsg<&'static str>),
}

struct Desk {
    docking: Docking<&'static str>,
    torn: Vec<&'static str>,
}

impl App for Desk {
    type Msg = Msg;

    fn update(&mut self, Msg::Dock(m): Msg, _cx: &mut Cx<Msg>) {
        if let Some(DockEvent::TearOff(p)) = self.docking.update(m) {
            self.torn.push(p);
        }
    }

    fn view(&self) -> impl IntoElement<Msg> {
        dock(&self.docking, |p, _| DockPanel::new(p.to_string(), label(format!("{p} here"))), Msg::Dock)
    }
}

fn desk() -> TestUi<Msg> {
    let tree = DockTree::new(DockNode::row(vec![DockNode::stack(vec!["watch", "news"]), DockNode::stack(vec!["chart"])], vec![300.0]));
    TestUi::with_app(900.0, 600.0, Desk { docking: Docking::new(tree), torn: Vec::new() })
}

fn docking(t: &TestUi<Msg>) -> &Docking<&'static str> {
    &t.app::<Desk>().docking
}

/// Holds the tab, moves past the drag threshold, then to `to`, and lets go there.
fn drag(t: &mut TestUi<Msg>, tab: &str, to: Point) {
    let from = t.center(tab);
    t.press(from);
    t.move_to(Point { x: from.x + 20.0, y: from.y + 10.0 });
    t.move_to(to);
    t.release(to);
}

#[test]
fn the_title_of_a_card_of_several_lists_them_and_a_pick_shows_it() {
    let mut t = desk();
    assert!(t.ui.rect_of("tab-news").is_none(), "no tabs: only the shown panel's title");
    t.click_key("tab-watch");
    assert_eq!(docking(&t).menu, Some("watch"));
    t.click_key("card-tab-news");
    assert_eq!(docking(&t).tree.shown(), vec![&"news", &"chart"]);
    assert_eq!(docking(&t).menu, None, "a pick closes the menu");
}

#[test]
fn a_double_click_on_a_title_fills_the_dock_and_another_brings_the_layout_back() {
    let mut t = desk();
    t.click_key("tab-chart");
    t.click_key("tab-chart");
    assert_eq!(docking(&t).zoomed(), Some(&"chart"));
    assert!(t.ui.rect_of("tab-watch").is_none(), "only the filling card is drawn");
    t.click_key("menu-chart");
    t.click_key("card-zoom-chart");
    assert_eq!(docking(&t).zoomed(), None);
    assert!(t.ui.rect_of("tab-watch").is_some());
}

/// Holds the tab and moves past the drag threshold, so a drag is on.
fn lift(t: &mut TestUi<Msg>, tab: &str) {
    let from = t.center(tab);
    t.press(from);
    t.move_to(Point { x: from.x + 20.0, y: from.y + 10.0 });
}

fn aimed(t: &TestUi<Msg>) -> Option<DockPlace<&'static str>> {
    docking(t).drag.as_ref().and_then(|d| d.target.clone()).map(|t| t.place)
}

#[test]
fn a_card_dragged_toward_a_side_of_another_shows_where_and_lands_in_that_half() {
    let mut t = desk();
    lift(&mut t, "tab-watch");
    assert!(docking(&t).drag.is_some(), "moving past the threshold starts a drag");
    let chart = t.rect("card-chart");
    let low = Point { x: chart.x + chart.w / 2.0, y: chart.y + chart.h * 0.85 };
    t.move_to(low);
    t.settle();
    let half = (chart.h - 8.0) / 2.0;
    assert_eq!(aimed(&t), Some(DockPlace::Beside { target: "chart", side: Edge::Bottom, size: half }), "the side the pointer is nearest, by the card's diagonals");
    let preview = t.rect("dock-preview");
    assert_eq!(preview, Rect::new(chart.x, chart.bottom() - half, chart.w, half), "the highlight is the half it would take");
    t.release(low);
    assert!(docking(&t).drag.is_none());
    assert_eq!(docking(&t).tree.shown(), vec![&"news", &"chart", &"watch"]);
    t.settle();
    assert_eq!(t.rect("card-watch"), preview, "and it lands there");
    assert!(t.ui.rect_of("dock-preview").is_none(), "the highlight goes with the drag");
}

#[test]
fn the_highlight_glides_from_one_place_to_the_next() {
    let mut t = desk();
    lift(&mut t, "tab-watch");
    let chart = t.rect("card-chart");
    t.move_to(Point { x: chart.x + chart.w / 2.0, y: chart.y + chart.h * 0.85 });
    t.settle();
    let low = t.rect("dock-preview");
    t.move_to(Point { x: chart.x + chart.w * 0.15, y: chart.y + chart.h / 2.0 });
    assert_eq!(aimed(&t), Some(DockPlace::Beside { target: "chart", side: Edge::Left, size: (chart.w - 8.0) / 2.0 }));
    t.advance(0.05);
    let between = t.rect("dock-preview");
    t.settle();
    let left = t.rect("dock-preview");
    assert_eq!(left, Rect::new(chart.x, chart.y, (chart.w - 8.0) / 2.0, chart.h));
    assert!(between.y < low.y && between.y > left.y && between.w < low.w && between.w > left.w, "on its way from {low:?} to {left:?}: {between:?}");
}

#[test]
fn near_the_dock_edge_a_card_takes_the_whole_side_and_in_a_corner_the_corner_cards_half() {
    let mut t = desk();
    lift(&mut t, "tab-chart");
    // Along the left edge: a third of the 900 points, the whole height.
    let edge = Point { x: 5.0, y: 300.0 };
    t.move_to(edge);
    t.settle();
    assert_eq!(aimed(&t), Some(DockPlace::Edge { side: Edge::Left, size: 300.0 }));
    assert_eq!(t.rect("dock-preview"), Rect::new(0.0, 0.0, 300.0, 600.0));
    t.release(edge);
    t.settle();
    assert_eq!(t.rect("card-chart"), Rect::new(0.0, 0.0, 300.0, 600.0), "it lands where shown");
    assert_eq!(docking(&t).tree.shown(), vec![&"chart", &"watch"]);

    // The top right corner: the card there, the watchlist's own, gives up its top half, and the
    // news it held keeps the rest.
    lift(&mut t, "tab-watch");
    let card = t.rect("card-watch");
    let corner = Point { x: 895.0, y: 5.0 };
    t.move_to(corner);
    t.settle();
    assert_eq!(aimed(&t), Some(DockPlace::Beside { target: "watch", side: Edge::Top, size: 296.0 }));
    t.release(corner);
    t.settle();
    assert_eq!(t.rect("card-watch"), Rect::new(card.x, 0.0, card.w, 296.0));
    assert_eq!(t.rect("card-news"), Rect::new(card.x, 304.0, card.w, 296.0));
}

#[test]
fn a_card_let_go_over_itself_stays_and_shows_nothing() {
    let mut t = desk();
    let before = docking(&t).tree.clone();
    lift(&mut t, "tab-chart");
    let middle = t.center("card-chart");
    t.move_to(middle);
    t.settle();
    assert_eq!(aimed(&t), Some(DockPlace::Stay));
    assert!(t.ui.rect_of("dock-preview").is_none(), "no highlight where nothing would change");
    t.release(middle);
    assert_eq!(docking(&t).tree, before);
    assert!(t.app::<Desk>().torn.is_empty(), "not torn off either");
}

#[test]
fn a_card_let_go_off_the_dock_is_torn_off() {
    let mut t = desk();
    let from = t.center("tab-chart");
    // Off the dock altogether: above the window's content.
    drag(&mut t, "tab-chart", Point { x: from.x, y: -40.0 });
    assert_eq!(t.app::<Desk>().torn, vec!["chart"]);
    assert!(docking(&t).tree.contains(&"chart"), "the app decides what a tear-off does");
}

#[test]
fn without_titles_a_grip_drags_the_card_and_the_last_pressed_card_is_kept() {
    let mut t = desk();
    t.update_app(|d: &mut Desk| d.docking.titles = false);
    t.settle();
    let words = vui_runtime::testing::texts(&t.scene());
    assert!(!words.iter().any(|w| w == "chart" || w == "watch"), "no card names its panel: {words:?}");
    assert!(t.rect("tab-chart").w > 0.0, "the grip is still there to drag");
    assert_eq!(docking(&t).used, None);
    let inside = t.center("card-chart");
    t.click(inside);
    assert_eq!(docking(&t).used, Some("chart"), "a press anywhere in a card makes it the last used");
    t.click_key("menu-watch");
    assert_eq!(docking(&t).used, Some("watch"));
    assert_eq!(docking(&t).menu, Some("watch"), "being used leaves the card's menu open");
    t.click_key("menu-watch");
    let watch = t.rect("card-watch");
    let before = docking(&t).tree.clone();
    drag(&mut t, "tab-chart", Point { x: watch.x + watch.w / 2.0, y: watch.y + watch.h * 0.9 });
    assert_ne!(docking(&t).tree, before, "the grip drags like a title");
    assert!(t.app::<Desk>().torn.is_empty(), "dropped on a card, not torn off");
}

#[test]
fn without_a_grip_the_whole_free_header_drags_the_card() {
    let mut t = desk();
    t.update_app(|d: &mut Desk| {
        d.docking.titles = false;
        d.docking.grip = false;
    });
    t.settle();
    let words = vui_runtime::testing::texts(&t.scene());
    assert!(!words.iter().any(|w| w == "chart" || w == "watch"), "no card names its panel: {words:?}");
    let handle = t.rect("tab-chart");
    assert!(handle.w > 100.0, "the handle is the header, not a grip: {handle:?}");
    let watch = t.rect("card-watch");
    let before = docking(&t).tree.clone();
    drag(&mut t, "tab-chart", Point { x: watch.x + watch.w / 2.0, y: watch.y + watch.h * 0.9 });
    assert_ne!(docking(&t).tree, before, "the header drags like a title");
    assert!(t.app::<Desk>().torn.is_empty(), "dropped on a card, not torn off");
}

/// A desk whose watchlist is never drawn wider than 260 points, nor its book taller than 200.
struct Capped {
    docking: Docking<&'static str>,
}

impl App for Capped {
    type Msg = Msg;

    fn update(&mut self, Msg::Dock(m): Msg, _cx: &mut Cx<Msg>) {
        self.docking.update(m);
    }

    fn view(&self) -> impl IntoElement<Msg> {
        dock(
            &self.docking,
            |p, _| {
                let panel = DockPanel::new(p.to_string(), label(format!("{p} here")));
                match *p {
                    "watch" => panel.max_width(260.0),
                    "book" => panel.max_height(200.0),
                    _ => panel,
                }
            },
            Msg::Dock,
        )
    }
}

#[test]
fn a_panel_with_a_most_is_drawn_no_bigger_and_its_edge_stops_there() {
    // The watchlist was saved at 300 points, wider than its most.
    let right = DockNode::column(vec![DockNode::stack(vec!["chart"]), DockNode::stack(vec!["book"])], vec![0.0, 320.0]);
    let tree = DockTree::new(DockNode::row(vec![DockNode::stack(vec!["watch"]), right], vec![300.0]));
    let mut t = TestUi::with_app(900.0, 600.0, Capped { docking: Docking::new(tree) });
    let watch = t.ui.rect_of("card-watch").unwrap();
    assert_eq!(watch.w, 260.0, "drawn at its most, not the 300 saved");
    assert_eq!(t.ui.rect_of("card-book").unwrap().h, 200.0, "the book too, down the column");
    let chart = t.ui.rect_of("card-chart").unwrap();
    assert!(chart.h > 300.0, "the chart takes what the book leaves");

    // Dragging the edge wider stops at the most; the size kept is the most, so dragging back
    // narrows it at once.
    let edge = Point { x: watch.x + watch.w + 3.0, y: watch.y + watch.h / 2.0 };
    t.press(edge);
    t.move_to(Point { x: edge.x + 120.0, y: edge.y });
    t.release(Point { x: edge.x + 120.0, y: edge.y });
    let DockNode::Split { sizes, .. } = &t.app::<Capped>().docking.tree.root else { panic!() };
    assert_eq!(sizes[0], 260.0);
    t.press(edge);
    t.move_to(Point { x: edge.x - 40.0, y: edge.y });
    t.release(Point { x: edge.x - 40.0, y: edge.y });
    assert_eq!(t.ui.rect_of("card-watch").unwrap().w, 220.0);
}

/// A dock with a rail at its left, whose one entry is dragged into it.
struct Railed {
    docking: Docking<&'static str>,
    inserted: Vec<&'static str>,
}

impl App for Railed {
    type Msg = Msg;

    fn update(&mut self, Msg::Dock(m): Msg, _cx: &mut Cx<Msg>) {
        if let Some(DockEvent::Inserted(p)) = self.docking.update(m) {
            self.inserted.push(p);
        }
    }

    fn view(&self) -> impl IntoElement<Msg> {
        let entry = column().key("rail-tape").height(40.0).child(drag_source().on_drag(Msg::Dock(DockMsg::Drag("tape"))).on_drop(Msg::Dock(DockMsg::Drop)));
        row().children((column().width(60.0).child(entry), dock(&self.docking, |p, _| DockPanel::new(p.to_string(), label(format!("{p} here"))), Msg::Dock)))
    }
}

#[test]
fn a_panel_from_outside_lands_where_the_highlight_shows_and_off_the_dock_does_nothing() {
    let tree = DockTree::new(DockNode::row(vec![DockNode::stack(vec!["watch"]), DockNode::stack(vec!["chart"])], vec![300.0]));
    let mut t = TestUi::with_app(960.0, 600.0, Railed { docking: Docking::new(tree), inserted: Vec::new() });
    lift(&mut t, "rail-tape");
    let chart = t.rect("card-chart");
    t.move_to(chart.center());
    t.settle();
    let aimed = t.app::<Railed>().docking.drag.as_ref().and_then(|d| d.target.clone()).map(|t| t.place);
    assert_eq!(aimed, Some(DockPlace::Join("chart")), "the middle of a card joins it");
    assert_eq!(t.rect("dock-preview"), chart, "the whole card lights");
    t.release(chart.center());
    assert_eq!(t.app::<Railed>().inserted, vec!["tape"]);
    assert_eq!(t.app::<Railed>().docking.tree.shown(), vec![&"watch", &"tape"]);

    // Taken out again and let go back over the rail: nothing happens.
    t.update_app(|r: &mut Railed| r.docking.tree.close(&"tape"));
    lift(&mut t, "rail-tape");
    let rail = t.center("rail-tape");
    t.move_to(rail);
    t.release(rail);
    assert_eq!(t.app::<Railed>().inserted, vec!["tape"]);
    assert!(!t.app::<Railed>().docking.tree.contains(&"tape"));
}

/// A desk with a column in it, sized panes on both sides, and panels kept to a most: the ticket no
/// wider than 300, the tape no taller than 260.
struct Wide {
    docking: Docking<&'static str>,
    start: DockTree<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
enum WideMsg {
    Dock(DockMsg<&'static str>),
    Reset,
}

impl App for Wide {
    type Msg = WideMsg;

    fn update(&mut self, msg: WideMsg, _cx: &mut Cx<WideMsg>) {
        match msg {
            WideMsg::Dock(m) => {
                self.docking.update(m);
            }
            WideMsg::Reset => self.docking.tree = self.start.clone(),
        }
    }

    fn view(&self) -> impl IntoElement<WideMsg> {
        let panel = |p: &&'static str, _| {
            let panel = DockPanel::new(p.to_string(), label(format!("{p} here")));
            match *p {
                "ticket" => panel.max_width(300.0),
                "tape" => panel.max_height(260.0),
                _ => panel,
            }
        };
        dock(&self.docking, panel, WideMsg::Dock)
    }
}

fn wide() -> TestUi<WideMsg> {
    let column = DockNode::column(vec![DockNode::stack(vec!["chart"]), DockNode::stack(vec!["tape"])], vec![0.0, 200.0]);
    let tree = DockTree::new(DockNode::row(vec![DockNode::stack(vec!["watch", "news"]), column, DockNode::stack(vec!["ticket"])], vec![260.0, 0.0, 280.0]));
    TestUi::with_app(1100.0, 640.0, Wide { docking: Docking::new(tree.clone()), start: tree })
}

fn near(a: Rect, b: Rect) -> bool {
    (a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01 && (a.w - b.w).abs() < 0.01 && (a.h - b.h).abs() < 0.01
}

#[test]
fn wherever_a_card_is_let_go_it_lands_exactly_where_the_highlight_was() {
    let mut t = wide();
    let names = ["watch", "chart", "tape", "ticket"];
    let mut checked = 0;
    for dragged in names {
        let cards: Vec<Rect> = names.iter().map(|n| t.rect(format!("card-{n}"))).collect();
        let whole = cards.iter().copied().reduce(Rect::union).unwrap();
        let mut points = Vec::new();
        for c in &cards {
            for fx in [0.1, 0.5, 0.9] {
                for fy in [0.1, 0.5, 0.9] {
                    points.push(Point { x: c.x + c.w * fx, y: c.y + c.h * fy });
                }
            }
        }
        // Along each edge of the dock and into each corner.
        for (fx, fy) in [(0.0, 0.5), (1.0, 0.5), (0.5, 0.0), (0.5, 1.0), (0.0, 0.0), (1.0, 1.0), (0.0, 1.0), (1.0, 0.0)] {
            points.push(Point { x: whole.x + 4.0 + (whole.w - 8.0) * fx, y: whole.y + 4.0 + (whole.h - 8.0) * fy });
        }
        for at in points {
            let from = t.center(format!("tab-{dragged}"));
            t.press(from);
            t.move_to(Point { x: from.x + 20.0, y: from.y + 10.0 });
            t.move_to(at);
            t.settle();
            let target = t.app::<Wide>().docking.drag.as_ref().and_then(|d| d.target.clone());
            let shown = t.ui.rect_of("dock-preview");
            t.release(at);
            t.settle();
            if let Some(target) = target.filter(|t| t.place != DockPlace::Stay) {
                checked += 1;
                let landed = t.rect(format!("card-{dragged}"));
                assert!(shown.is_some_and(|s| near(s, landed)), "{dragged} let go at {at:?} for {:?}: shown {shown:?}, landed {landed:?}", target.place);
            }
            t.ui.send(WideMsg::Reset);
            t.settle();
        }
    }
    assert!(checked > 80, "only {checked} drops moved a card");
}

/// Let go, a card glides from where it was into its new tile, as a window does on a tiling
/// desktop, and the cards it moves glide out of its way; they all arrive where the highlight said.
#[test]
fn a_card_let_go_glides_into_its_tile_and_the_others_make_room() {
    let mut t = wide();
    let (ticket, watch) = (t.rect("card-ticket"), t.rect("card-watch"));
    let from = t.center("tab-ticket");
    t.press(from);
    t.move_to(Point { x: from.x - 20.0, y: from.y + 10.0 });
    // Along the dock's left edge: the whole left side.
    let at = Point { x: watch.x + 4.0, y: watch.y + watch.h / 2.0 };
    t.move_to(at);
    t.settle();
    let shown = t.rect("dock-preview");
    t.release(at);
    assert!(near(t.rect("card-ticket"), ticket) && near(t.rect("card-watch"), watch), "drawn where they were when let go");
    t.advance(1.0 / 30.0);
    let (moving, making_room) = (t.rect("card-ticket"), t.rect("card-watch"));
    assert!(moving.x < ticket.x - 1.0 && moving.x > shown.x + 1.0, "the ticket on its way left: {moving:?}");
    assert!(making_room.x > watch.x + 1.0, "the watchlist moving out of its way: {making_room:?}");
    t.settle();
    assert!(near(t.rect("card-ticket"), shown), "landed where the highlight was");
}

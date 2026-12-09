use vui_core::{Edge, Point, Rect, pt, rect};

use super::snap::{Aim, BAND, CORNER};
use super::*;

fn layout() -> DockTree<&'static str> {
    DockTree::new(Node::row(
        vec![Node::stack(vec!["watch"]), Node::column(vec![Node::stack(vec!["chart", "chart2"]), Node::stack(vec!["book"])], vec![400.0]), Node::stack(vec!["ai"])],
        vec![260.0, 700.0],
    ))
}

fn sizes(node: &Node<&'static str>) -> Vec<f32> {
    match node {
        Node::Split { sizes, .. } => sizes.clone(),
        Node::Stack { .. } => Vec::new(),
    }
}

fn aimed(place: Place<&'static str>) -> DockMsg<&'static str> {
    DockMsg::Aim(Some(DockTarget { place, rect: Rect::ZERO }))
}

#[test]
fn closing_the_last_tab_of_a_stack_closes_the_split_around_it() {
    let mut t = layout();
    assert!(t.close(&"book"));
    assert_eq!(t.root, Node::row(vec![Node::stack(vec!["watch"]), Node::stack(vec!["chart", "chart2"]), Node::stack(vec!["ai"])], vec![260.0, 700.0, 0.0]));
    assert_eq!(t.shown(), vec![&"watch", &"chart", &"ai"]);
}

#[test]
fn a_panel_dropped_on_an_edge_splits_that_stack_and_on_the_centre_joins_it() {
    let mut t = layout();
    assert!(t.move_panel(&"ai", &"book", Zone::Right));
    let Node::Split { children, .. } = &t.root else { panic!() };
    assert_eq!(children.len(), 2, "the AI's stack went, so the row has two children");
    assert_eq!(t.shown(), vec![&"watch", &"chart", &"book", &"ai"]);
    assert!(t.move_panel(&"ai", &"chart", Zone::Center));
    assert_eq!(t.shown(), vec![&"watch", &"ai", &"book"], "it joined the chart's tabs, shown");
    assert_eq!(t.panels().len(), 5);
}

#[test]
fn a_tab_split_off_its_own_stack_needs_company_there() {
    let mut t = layout();
    assert!(!t.move_panel(&"book", &"book", Zone::Bottom), "book is alone in its stack");
    assert!(t.move_panel(&"chart2", &"chart2", Zone::Bottom));
    assert_eq!(t.shown(), vec![&"watch", &"chart", &"chart2", &"book", &"ai"]);
}

#[test]
fn resizing_keeps_a_minimum_and_undo_puts_it_back() {
    let mut d = Docking::new(layout());
    d.update(DockMsg::Resize { path: vec![], index: 0, by: -500.0 });
    assert_eq!(sizes(&d.tree.root)[0], MIN_PANE);
    assert!(d.undo());
    assert_eq!(d.tree, layout());
}

#[test]
fn the_middle_pane_can_grow_and_the_edge_after_it_moves_the_one_after() {
    let mut t = DockTree::new(Node::row(vec![Node::stack(vec!["watch"]), Node::stack(vec!["chart"]), Node::stack(vec!["ai"])], vec![248.0, 0.0, 360.0]));
    t.resize(&[], 1, -40.0);
    assert_eq!(sizes(&t.root), vec![248.0, 0.0, 400.0], "dragging the AI's edge left widens it");
    assert!(t.close(&"watch"));
    assert_eq!(sizes(&t.root), vec![0.0, 400.0], "the chart still grows");
}

#[test]
fn beside_a_card_in_a_split_that_runs_the_same_way_it_is_a_sibling_and_the_card_gives_up_the_room() {
    let mut t = layout();
    // The watchlist is 260 wide in the row: the news takes 120 of it and the gap.
    t.land("news", &Place::Beside { target: "watch", side: Edge::Right, size: 120.0 });
    assert_eq!(t.shown(), vec![&"watch", &"news", &"chart", &"book", &"ai"]);
    assert_eq!(sizes(&t.root), vec![132.0, 120.0, 700.0, 0.0], "what is around stays where it was");
    // The AI's pane takes the rest of the row: it just takes less.
    t.land("tape", &Place::Beside { target: "ai", side: Edge::Left, size: 150.0 });
    assert_eq!(sizes(&t.root), vec![132.0, 120.0, 700.0, 150.0, 0.0]);
    assert_eq!(t.shown(), vec![&"watch", &"news", &"chart", &"book", &"tape", &"ai"]);
}

#[test]
fn beside_a_card_across_its_split_the_card_becomes_a_pair() {
    let mut t = layout();
    t.land("news", &Place::Beside { target: "watch", side: Edge::Bottom, size: 300.0 });
    let Node::Split { children, .. } = &t.root else { panic!() };
    assert_eq!(children[0], Node::column(vec![Node::stack(vec!["watch"]), Node::stack(vec!["news"])], vec![0.0, 300.0]), "the new pane sized, the card taking the rest");
    assert_eq!(sizes(&t.root), vec![260.0, 700.0, 0.0], "the row did not move");
}

#[test]
fn along_a_side_of_the_dock_a_panel_takes_the_whole_of_it() {
    let mut t = layout();
    t.land("news", &Place::Edge { side: Edge::Left, size: 300.0 });
    assert_eq!(sizes(&t.root), vec![300.0, 260.0, 700.0, 0.0], "a row gains a first column");
    t.land("tape", &Place::Edge { side: Edge::Bottom, size: 200.0 });
    let Node::Split { axis, children, sizes } = &t.root else { panic!() };
    assert_eq!((*axis, sizes.clone(), children[1].clone()), (SplitAxis::Column, vec![0.0, 200.0], Node::stack(vec!["tape"])), "the row goes above a full-width one");
    let mut empty = DockTree::new(Node::stack(Vec::new()));
    empty.land("news", &Place::Beside { target: "gone", side: Edge::Top, size: 100.0 });
    assert_eq!(empty.root, Node::stack(vec!["news"]), "into an empty dock it goes alone");
}

#[test]
fn a_panel_moved_by_its_own_card_splits_off_it_and_where_it_is_changes_nothing() {
    let mut t = layout();
    assert!(!t.relocate(&"book", &Place::Beside { target: "book", side: Edge::Left, size: 200.0 }), "alone in its card");
    assert!(!t.relocate(&"chart", &Place::Join("chart2")), "it is in that card already");
    assert!(!t.relocate(&"chart", &Place::Stay));
    assert_eq!(t, layout());
    // Beside its own card, which keeps its other panel.
    assert!(t.relocate(&"chart2", &Place::Beside { target: "chart2", side: Edge::Right, size: 200.0 }));
    assert_eq!(t.shown(), vec![&"watch", &"chart", &"chart2", &"book", &"ai"]);
    let Node::Split { children, .. } = &t.root else { panic!() };
    let Node::Split { children: column, .. } = &children[1] else { panic!() };
    assert_eq!(column[0], Node::row(vec![Node::stack(vec!["chart"]), Node::stack(vec!["chart2"])], vec![0.0, 200.0]));
    assert!(t.relocate(&"ai", &Place::Join("watch")));
    assert_eq!(t.shown(), vec![&"ai", &"chart", &"chart2", &"book"], "it joined the watchlist's card, shown");
}

#[test]
fn a_drag_lands_where_it_was_last_aimed_or_tears_off() {
    let mut d = Docking::new(layout());
    d.update(DockMsg::Drag("chart2"));
    d.update(aimed(Place::Beside { target: "ai", side: Edge::Left, size: 200.0 }));
    d.update(aimed(Place::Beside { target: "ai", side: Edge::Bottom, size: 200.0 }));
    assert_eq!(d.update(DockMsg::Drop), None);
    assert_eq!(d.tree.shown(), vec![&"watch", &"chart", &"book", &"ai", &"chart2"]);
    d.update(DockMsg::Drag("watch"));
    d.update(aimed(Place::Stay));
    let before = d.tree.clone();
    assert_eq!(d.update(DockMsg::Drop), None);
    assert_eq!(d.tree, before, "let go where it was");
    d.update(DockMsg::Drag("watch"));
    d.update(aimed(Place::Join("ai")));
    d.update(DockMsg::Aim(None));
    assert_eq!(d.update(DockMsg::Drop), Some(DockEvent::TearOff("watch")), "let go off the dock");
    assert!(d.undo() && d.tree == layout(), "the one move is one undo step; staying and tearing off are none");
    d.locked = true;
    d.update(DockMsg::Close("ai"));
    assert!(d.tree.contains(&"ai"), "nothing closes while locked");
    d.update(DockMsg::Drag("ai"));
    assert_eq!(d.drag, None, "nor moves");
}

#[test]
fn a_panel_from_outside_lands_where_aimed_and_nowhere_does_nothing() {
    let mut d = Docking::new(layout());
    d.update(DockMsg::Drag("news"));
    assert_eq!(d.update(DockMsg::Drop), None, "let go off the dock: not torn off, not added");
    assert!(!d.tree.contains(&"news"));
    d.update(DockMsg::Drag("news"));
    d.update(aimed(Place::Stay));
    assert_eq!(d.update(DockMsg::Drop), None);
    assert!(!d.tree.contains(&"news"));
    d.update(DockMsg::Drag("news"));
    d.update(aimed(Place::Beside { target: "book", side: Edge::Right, size: 200.0 }));
    assert_eq!(d.update(DockMsg::Drop), Some(DockEvent::Inserted("news")));
    assert_eq!(d.tree.shown(), vec![&"watch", &"chart", &"book", &"news", &"ai"]);
    assert!(d.undo() && !d.tree.contains(&"news"));
}

#[test]
fn cards_say_where_they_are_only_while_a_drag_is_on() {
    let mut d = Docking::new(layout());
    d.update(DockMsg::Frame("chart", rect(0.0, 0.0, 10.0, 10.0)));
    assert_eq!(d.drag, None);
    d.update(DockMsg::Menu(Some("chart")));
    d.update(DockMsg::Drag("ai"));
    d.update(DockMsg::Menu(Some("chart")));
    d.update(DockMsg::Frame("chart", rect(0.0, 0.0, 10.0, 10.0)));
    d.update(DockMsg::Frame("chart", rect(5.0, 0.0, 10.0, 10.0)));
    d.update(aimed(Place::Join("chart")));
    assert_eq!(d.drag.as_ref().map(|g| g.frames.clone()), Some(vec![("chart", rect(5.0, 0.0, 10.0, 10.0))]), "a frame replaces the card's last");
    assert_eq!(d.menu, Some("chart"), "following the drag leaves a menu alone");
}

#[test]
fn a_card_fills_the_dock_until_asked_back_and_its_menu_closes_on_any_change() {
    let mut d = Docking::new(layout());
    d.update(DockMsg::Menu(Some("chart2")));
    assert_eq!(d.menu, Some("chart2"));
    d.update(DockMsg::Zoom(Some("chart2")));
    assert_eq!((d.zoomed(), d.menu), (Some(&"chart2"), None));
    d.update(DockMsg::Zoom(Some("missing")));
    assert_eq!(d.zoomed(), None, "only a panel in the dock fills it");
    d.update(DockMsg::Zoom(Some("book")));
    d.update(DockMsg::Close("book"));
    assert_eq!(d.zoomed(), None, "closing the card brings the layout back");
}

// ── Snapping ─────────────────────────────────────────────────────────────────────────────────────

/// A dock 1000 × 600 at (100, 50) in the window: the watchlist 300 wide, the chart the rest.
const AREA: Rect = rect(100.0, 50.0, 1000.0, 600.0);
const WATCH: Rect = rect(100.0, 50.0, 300.0, 600.0);
const CHART: Rect = rect(408.0, 50.0, 692.0, 600.0);

fn two() -> DockTree<&'static str> {
    DockTree::new(Node::row(vec![Node::stack(vec!["watch"]), Node::stack(vec!["chart"])], vec![300.0]))
}

/// What dragging `panel`, no bigger than `most`, over `tree` aims at, the cards where `frames` say.
fn aim(tree: DockTree<&'static str>, panel: &'static str, frames: &[(&'static str, Rect)], most: Limit) -> Aim<&'static str> {
    Aim::new(&Docking::new(tree), &DockDrag { panel, target: None, frames: frames.to_vec(), room: None }, most, Vec::new())
}

/// Where a drop at `p` lands, and the room it takes in the window.
fn at(aim: &Aim<&'static str>, p: Point) -> Option<(Place<&'static str>, Rect)> {
    aim.at(p, AREA).map(|t| (t.place, rect(t.rect.x + AREA.x, t.rect.y + AREA.y, t.rect.w, t.rect.h)))
}

#[test]
fn over_a_card_the_middle_joins_it_and_each_side_takes_half() {
    let a = aim(two(), "news", &[("watch", WATCH), ("chart", CHART)], Limit::default());
    let c = CHART.center();
    assert_eq!(at(&a, c), Some((Place::Join("chart"), CHART)));
    // The halves: (692 - 8) / 2 across, (600 - 8) / 2 down.
    assert_eq!(at(&a, pt(CHART.x + 40.0, c.y)), Some((Place::Beside { target: "chart", side: Edge::Left, size: 342.0 }, rect(408.0, 50.0, 342.0, 600.0))));
    assert_eq!(at(&a, pt(CHART.right() - 40.0, c.y + 30.0)), Some((Place::Beside { target: "chart", side: Edge::Right, size: 342.0 }, rect(758.0, 50.0, 342.0, 600.0))));
    assert_eq!(at(&a, pt(c.x, CHART.y + 40.0)), Some((Place::Beside { target: "chart", side: Edge::Top, size: 296.0 }, rect(408.0, 50.0, 692.0, 296.0))));
    assert_eq!(at(&a, pt(c.x + 60.0, CHART.bottom() - 40.0)), Some((Place::Beside { target: "chart", side: Edge::Bottom, size: 296.0 }, rect(408.0, 354.0, 692.0, 296.0))));
    // The diagonals decide, for the card's shape: near the top-left corner but nearer the top.
    assert_eq!(at(&a, pt(CHART.x + 100.0, CHART.y + 40.0)).map(|t| t.0), Some(Place::Beside { target: "chart", side: Edge::Top, size: 296.0 }));
    // In the gap between two cards: the nearer.
    assert_eq!(at(&a, pt(402.0, c.y)).map(|t| t.0), Some(Place::Beside { target: "watch", side: Edge::Right, size: 146.0 }));
}

#[test]
fn along_the_dock_edge_a_panel_takes_a_side_and_in_a_corner_the_corner_card_gives_half() {
    let a = aim(two(), "news", &[("watch", WATCH), ("chart", CHART)], Limit::default());
    let third = 1000.0 * (1.0 / 3.0);
    assert_eq!(at(&a, pt(AREA.x + BAND / 2.0, 350.0)), Some((Place::Edge { side: Edge::Left, size: third }, rect(100.0, 50.0, third, 600.0))));
    assert_eq!(at(&a, pt(700.0, AREA.bottom() - 5.0)), Some((Place::Edge { side: Edge::Bottom, size: 200.0 }, rect(100.0, 450.0, 1000.0, 200.0))));
    // Corners: the dock is a row, so the card in the corner gives up its top or bottom half.
    assert_eq!(at(&a, pt(AREA.x + 5.0, AREA.y + CORNER - 10.0)), Some((Place::Beside { target: "watch", side: Edge::Top, size: 296.0 }, rect(100.0, 50.0, 300.0, 296.0))));
    assert_eq!(at(&a, pt(AREA.right() - CORNER + 10.0, AREA.bottom() - 5.0)), Some((Place::Beside { target: "chart", side: Edge::Bottom, size: 296.0 }, rect(408.0, 354.0, 692.0, 296.0))));
    // A dock of rows instead: the card in the corner gives up its left or right half.
    let rows = DockTree::new(Node::column(vec![Node::stack(vec!["watch"]), Node::stack(vec!["chart"])], vec![300.0]));
    let a = aim(rows, "news", &[("watch", rect(100.0, 50.0, 1000.0, 300.0)), ("chart", rect(100.0, 358.0, 1000.0, 292.0))], Limit::default());
    assert_eq!(at(&a, pt(AREA.right() - 5.0, AREA.y + 5.0)), Some((Place::Beside { target: "watch", side: Edge::Right, size: 496.0 }, rect(604.0, 50.0, 496.0, 300.0))));
}

#[test]
fn the_room_a_drop_gives_keeps_to_the_panels_most_and_leaves_the_growing_pane_its_own() {
    let most = Limit { w: Some(200.0), h: Some(400.0) };
    let a = aim(two(), "ticket", &[("watch", WATCH), ("chart", CHART)], most);
    assert_eq!(at(&a, pt(CHART.x + 40.0, 350.0)), Some((Place::Beside { target: "chart", side: Edge::Left, size: 200.0 }, rect(408.0, 50.0, 200.0, 400.0))));
    assert_eq!(at(&a, pt(AREA.right() - 5.0, 350.0)), Some((Place::Edge { side: Edge::Right, size: 200.0 }, rect(900.0, 50.0, 200.0, 400.0))));
    // A chart only 392 wide that takes the rest of the row keeps 240 of it.
    let a = aim(
        DockTree::new(Node::row(vec![Node::stack(vec!["watch"]), Node::stack(vec!["chart"])], vec![600.0])),
        "news",
        &[("watch", rect(100.0, 50.0, 600.0, 600.0)), ("chart", rect(708.0, 50.0, 392.0, 600.0))],
        Limit::default(),
    );
    assert_eq!(at(&a, pt(720.0, 350.0)).map(|t| t.0), Some(Place::Beside { target: "chart", side: Edge::Left, size: 144.0 }));
    // Down the chart nothing else shares its column: half of it.
    assert_eq!(at(&a, pt(900.0, 80.0)).map(|t| t.0), Some(Place::Beside { target: "chart", side: Edge::Top, size: 296.0 }));
}

#[test]
fn over_its_own_card_a_panel_stays_unless_it_has_company_there() {
    let frames = [("watch", WATCH), ("chart", CHART)];
    let a = aim(two(), "watch", &frames, Limit::default());
    assert_eq!(at(&a, WATCH.center()).map(|t| t.0), Some(Place::Stay));
    assert_eq!(at(&a, pt(WATCH.x + 30.0, 350.0)).map(|t| t.0), Some(Place::Stay), "a side of its own lone card too");
    assert_eq!(at(&a, pt(AREA.x + 5.0, AREA.y + 5.0)).map(|t| t.0), Some(Place::Stay), "and the corner that is its card's");
    assert_eq!(at(&a, CHART.center()).map(|t| t.0), Some(Place::Join("chart")));
    // With company, its card's sides split it off; the middle is where it is.
    let shared = DockTree::new(Node::row(vec![Node::stack(vec!["watch", "news"]), Node::stack(vec!["chart"])], vec![300.0]));
    let a = aim(shared, "watch", &frames, Limit::default());
    assert_eq!(at(&a, WATCH.center()).map(|t| t.0), Some(Place::Stay));
    assert_eq!(at(&a, pt(WATCH.center().x, WATCH.bottom() - 40.0)).map(|t| t.0), Some(Place::Beside { target: "watch", side: Edge::Bottom, size: 296.0 }));
}

#[test]
fn nothing_lands_off_the_dock_before_the_cards_report_or_in_a_dock_with_nowhere_else() {
    let a = aim(two(), "news", &[("watch", WATCH), ("chart", CHART)], Limit::default());
    assert_eq!(at(&a, pt(50.0, 300.0)), None, "off the dock");
    let a = aim(two(), "news", &[], Limit::default());
    assert_eq!(at(&a, CHART.center()), None, "the cards have not said where they are");
    let a = aim(DockTree::new(Node::stack(vec!["watch"])), "watch", &[("watch", AREA)], Limit::default());
    assert_eq!(at(&a, pt(AREA.x + 5.0, 300.0)).map(|t| t.0), Some(Place::Stay), "the dock holds only it");
    let a = aim(DockTree::new(Node::stack(Vec::new())), "news", &[], Limit::default());
    assert_eq!(at(&a, AREA.center()).map(|t| t.1), Some(AREA), "an empty dock: it fills it");
    let mut d = Docking::new(two());
    d.zoom = Some("chart");
    let a = Aim::new(&d, &DockDrag { panel: "news", target: None, frames: vec![("chart", AREA)], room: None }, Limit::default(), Vec::new());
    assert_eq!(a.at(pt(300.0, 300.0), AREA).map(|t| t.place), Some(Place::Stay), "one card fills the dock");
}

#[test]
fn a_panel_lands_in_the_room_the_drop_showed() {
    // The chart split in half: the new pane is given its half, and the chart, which takes the rest
    // of the row, keeps the other: 1000 - 300 - 342 - two gaps.
    let a = aim(two(), "news", &[("watch", WATCH), ("chart", CHART)], Limit::default());
    let (place, shown) = at(&a, pt(CHART.x + 40.0, 350.0)).unwrap();
    let mut t = two();
    t.land("news", &place);
    assert_eq!(sizes(&t.root), vec![300.0, 342.0, 0.0]);
    assert_eq!(1000.0 - 300.0 - 342.0 - 2.0 * GAP, shown.w);
    // Down the chart: a column whose sized half matches.
    let (place, shown) = at(&a, pt(CHART.center().x, CHART.bottom() - 40.0)).unwrap();
    let mut t = two();
    t.land("news", &place);
    let Node::Split { children, .. } = &t.root else { panic!() };
    assert_eq!(sizes(&children[1]), vec![0.0, shown.h]);
    assert_eq!(600.0 - shown.h - GAP, shown.h, "two halves");
}

#[test]
fn a_configured_gap_is_used_for_the_preview_and_a_drop_beside_a_sized_pane() {
    let mut d = Docking::new(two());
    d.panel_gap = Some(20.0);
    d.update(DockMsg::Drag("news"));
    d.update(DockMsg::Frame("watch", WATCH));
    d.update(DockMsg::Frame("chart", rect(WATCH.right() + 20.0, CHART.y, CHART.w - 12.0, CHART.h)));
    let aim = Aim::new(&d, d.drag.as_ref().unwrap(), Limit::default(), Vec::new());
    let target = aim.at(pt(WATCH.right() - 40.0, WATCH.center().y), AREA).unwrap();
    assert_eq!(target.place, Place::Beside { target: "watch", side: Edge::Right, size: 140.0 });
    assert_eq!(target.rect.x, 160.0);
    d.update(DockMsg::Aim(Some(target)));
    d.update(DockMsg::Drop);
    assert_eq!(sizes(&d.tree.root), vec![140.0, 140.0, 0.0]);
}

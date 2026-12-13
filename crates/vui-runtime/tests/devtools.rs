//! The dev tools: the inspector describes the element under the pointer, the stats count frames
//! and elements, and both switch from the keyboard without the app seeing the keys.

mod common;

use common::*;
use vui_core::{Key, KeyEvent, Modifiers, Tone, pt};
use vui_runtime::testing::texts;
use vui_runtime::{Builder, Parent, Styled, column, div, label};

fn view() -> impl vui_runtime::IntoElement<Msg> {
    column().padding(10.0).child(div().key("card").padding((4.0, 8.0)).width(120.0).height(40.0).bg(Tone::Side).child(label("Hi")))
}

fn chord(c: char) -> vui_core::Event {
    vui_core::Event::Key(KeyEvent::press(Key::Character(c), Modifiers { cmd: true, alt: true, ..Modifiers::NONE }))
}

#[test]
fn the_inspector_describes_what_is_under_the_pointer() {
    let mut t = ui(400.0, 300.0);
    t.view(view());
    t.ui.handle(chord('i'));
    assert!(t.ui.inspector());
    let card = t.rect("card");
    t.move_to(pt(card.x + 2.0, card.y + 2.0));
    let shown = texts(&t.scene()).join("\n");
    assert!(shown.contains("Container  \"card\""), "{shown}");
    assert!(shown.contains("120 × 40"), "{shown}");
    assert!(shown.contains("padding 4 8 4 8"), "{shown}");
    t.ui.handle(chord('i'));
    assert!(!texts(&t.scene()).iter().any(|s| s.contains("card")), "off again");
    assert!(t.messages().is_empty());
}

#[test]
fn frame_stats_show_in_the_corner() {
    let mut t = ui(400.0, 300.0);
    t.view(view());
    t.ui.handle(chord('s'));
    let shown = texts(&t.scene()).join("\n");
    assert!(shown.contains("idle") && shown.contains("3 elements"), "{shown}");
}

#[cfg(debug_assertions)]
#[test]
fn a_window_menu_can_toggle_feedback() {
    use vui_runtime::{App, Cx, IntoElement, Menu, MenuItem};

    struct FeedbackMenu;

    impl App for FeedbackMenu {
        type Msg = ();

        fn update(&mut self, (): (), cx: &mut Cx<()>) {
            cx.toggle_feedback();
        }

        fn view(&self) -> impl IntoElement<()> {
            label("Terminal")
        }

        fn menus(&self) -> Vec<Menu<()>> {
            vec![Menu::new("View", [MenuItem::new("UI Feedback", ())])]
        }
    }

    let mut t = vui_runtime::testing::TestUi::with_app(500.0, 360.0, FeedbackMenu);
    t.choose("View", "UI Feedback");
    assert!(!texts(&t.scene()).iter().any(|s| s == "Copy all"), "off until the window turns it on");
    t.ui.set_feedback(true);
    t.choose("View", "UI Feedback");
    assert!(texts(&t.scene()).iter().any(|s| s == "Copy all"));
    t.choose("View", "UI Feedback");
    assert!(!texts(&t.scene()).iter().any(|s| s == "Copy all"));
}

#[cfg(debug_assertions)]
#[test]
fn feedback_copies_notes_with_the_native_widget_path_and_source() {
    use std::rc::Rc;
    use vui_core::{ImeEvent, NamedKey};
    use vui_runtime::{Clipboard, IntoElement, MemoryClipboard};

    let mut t = ui(500.0, 360.0);

    t.ui.set_feedback(true);
    let clipboard = Rc::new(MemoryClipboard::default());
    t.ui.set_clipboard(clipboard.clone());
    t.ui.set_feedback_window("Trading Desk");

    let card = || {
        let button = label("Private account balance").key("order").on_click(Msg::Click("order"));
        let expected = line!() + 1;
        let card = div().key("card").padding(10.0).source_here().child(button);
        (card.into_element().map(std::convert::identity), expected)
    };
    let (view, line) = card();
    t.view(column().key("screen").child(view));
    let point = t.center("order");

    clipboard.set("existing clipboard");
    t.ui.handle(chord('f'));
    t.shortcut('c');
    assert_eq!(clipboard.get().as_deref(), Some("existing clipboard"));
    t.move_to(point).key(NamedKey::ArrowUp).click(point);
    assert!(texts(&t.scene()).iter().any(|s| s == "Container #card"));
    t.key(NamedKey::Enter);
    assert!(texts(&t.scene()).iter().any(|s| s == "What should change?"));

    t.type_text("Increase padding ").ime(ImeEvent::Commit("→ 16".into())).key(NamedKey::Enter);
    assert!(texts(&t.scene()).iter().any(|s| s == "1 note"));
    t.move_to(point).key(NamedKey::ArrowDown).click(point).type_text("Align this with the chart").key(NamedKey::Enter);
    t.click(pt(420.0, 322.0));
    assert!(texts(&t.scene()).iter().any(|s| s == "Copied"));
    let markdown = clipboard.get().unwrap();
    assert!(markdown.starts_with("# Implement VUI feedback"));
    assert!(markdown.contains("Window: `Trading Desk`"));
    assert!(markdown.contains("## Instructions"));
    assert!(markdown.contains("## Feedback"));
    assert_eq!(markdown.matches("**Requested change**").count(), 2);
    assert!(markdown.contains("Increase padding → 16"));
    assert!(markdown.contains("Align this with the chart"));
    assert!(markdown.contains("Container #screen` › `Container #card"));
    assert!(markdown.contains(&format!("tests/devtools.rs:{line}:")), "{markdown}");
    assert!(markdown.contains("LabelWidget #order"), "{markdown}");
    assert!(markdown.contains("Viewport: 500.0 × 360.0"));
    assert!(!markdown.contains("Private account balance"));
    assert!(t.messages().is_empty());

    t.shortcut('z').shortcut('c');
    assert!(!clipboard.get().unwrap().contains("Align this with the chart"));
    t.key(NamedKey::Escape).click(point);
    assert_eq!(t.messages(), [Msg::Click("order")]);
}

#[cfg(debug_assertions)]
#[test]
fn feedback_does_not_activate_a_widget_or_contaminate_its_focused_input() {
    use vui_core::NamedKey;

    let mut t = ui(360.0, 240.0);

    t.ui.set_feedback(true);
    t.view(column().child(div().key("control").width(180.0).height(40.0)
        .focusable(true).on_click(Msg::Click("control")).on_key(|_| Some(Msg::Key("control")))));
    assert!(t.ui.focus_key("control"));
    let point = t.center("control");
    t.press(point);
    t.ui.handle(chord('f'));
    t.release(point);
    assert_eq!(t.messages(), [Msg::Click("control")]);
    t.ui.handle(chord('f'));
    t.click(point).type_text("This draft is cancelled").key(NamedKey::Escape);
    assert!(texts(&t.scene()).iter().any(|s| s == "0 notes"));
    t.key(NamedKey::Escape);
    assert_eq!(t.ui.focused_key(), Some(vui_runtime::Key::from("control")));
    assert!(t.messages().is_empty());
}

#[cfg(debug_assertions)]
fn click_caption(t: &mut vui_runtime::testing::TestUi<Msg>, caption: &str) {
    let scene = t.scene();
    let point = scene.walk().find_map(|command| match command {
        vui_core::Command::Text(text) if text.layout.text() == caption => text.clip.map(|r| r.center()),
        _ => None,
    }).unwrap_or_else(|| panic!("could not find {caption:?} in {:?}", texts(&scene)));
    t.click(point);
}

#[cfg(debug_assertions)]
#[test]
fn review_edits_deletes_restores_and_copies_only_current_notes() {
    use std::rc::Rc;
    use vui_core::NamedKey;
    use vui_runtime::{Clipboard, MemoryClipboard};

    let mut t = ui(360.0, 340.0);

    t.ui.set_feedback(true);
    let clipboard = Rc::new(MemoryClipboard::default());
    t.ui.set_clipboard(clipboard.clone());
    t.view(column().gap(12.0).child(label("Header").key("header")).child(label("Footer").key("footer")));
    t.ui.handle(chord('f'));
    t.click_key("header").type_text("Tighten header padding").key(NamedKey::Enter);
    t.click_key("footer").type_text("Old footer note").key(NamedKey::Enter);

    click_caption(&mut t, "Review");
    click_caption(&mut t, "Edit");
    t.shortcut('a').type_text("Align footer with header")
        .key_with(NamedKey::Enter, Modifiers::SHIFT).type_text("Check at 360 px.")
        .key(NamedKey::Enter);
    click_caption(&mut t, "Instructions");
    t.ime(vui_core::ImeEvent::Commit("Use the existing palette.\r\nVerify the compact layout.".into()));
    click_caption(&mut t, "Save");
    click_caption(&mut t, "Copy all");
    let copied = clipboard.get().unwrap();
    assert!(copied.contains("## Additional instructions\n\n> Use the existing palette.\n> Verify the compact layout."));
    assert!(copied.contains("## Feedback\n\n### 1."));
    assert!(copied.contains("> Align footer with header\n> Check at 360 px."));
    assert!(!copied.contains("Old footer note"));

    click_caption(&mut t, "1. LabelWidget #header");
    click_caption(&mut t, "Delete");
    t.shortcut('c');
    let remaining = clipboard.get().unwrap();
    assert!(!remaining.contains("Tighten header padding"));
    assert!(remaining.contains("### 1. `LabelWidget #footer`"));
    click_caption(&mut t, "Undo");
    t.shortcut('c');
    assert_eq!(clipboard.get().as_deref(), Some(copied.as_str()));

    click_caption(&mut t, "Delete all");
    assert!(texts(&t.scene()).contains(&"Feedback · 0".into()));
    clipboard.set("unchanged on empty export");
    t.shortcut('c');
    assert_eq!(clipboard.get().as_deref(), Some("unchanged on empty export"));
    click_caption(&mut t, "Undo");
    t.shortcut('c');
    assert_eq!(clipboard.get().as_deref(), Some(copied.as_str()));
}

#[cfg(debug_assertions)]
#[test]
fn feedback_review_pages_reach_every_note_in_a_short_window() {
    use vui_core::NamedKey;

    let mut t = ui(320.0, 240.0);

    t.ui.set_feedback(true);
    t.view(column().child(label("Header").key("header")));
    t.ui.handle(chord('f'));
    for note in ["First", "Second", "Third"] {
        t.click_key("header").type_text(note).key(NamedKey::Enter);
    }
    click_caption(&mut t, "Review");
    assert!(texts(&t.scene()).contains(&"Third".into()));
    click_caption(&mut t, "‹");
    assert!(texts(&t.scene()).contains(&"Second".into()));
    click_caption(&mut t, "‹");
    assert!(texts(&t.scene()).contains(&"First".into()));
    click_caption(&mut t, "›");
    assert!(texts(&t.scene()).contains(&"Second".into()));
}

#[cfg(debug_assertions)]
#[test]
fn feedback_is_off_until_the_window_turns_it_on() {
    let mut t = ui(360.0, 240.0);
    t.view(view());
    assert!(!t.ui.feedback());
    t.ui.handle(chord('f'));
    assert!(!texts(&t.scene()).iter().any(|s| s == "Copy all"), "the chord does nothing while off");

    t.ui.set_feedback(true);
    assert!(t.ui.feedback());
    t.ui.handle(chord('f'));
    assert!(texts(&t.scene()).iter().any(|s| s == "Copy all"));

    t.ui.set_feedback(false);
    assert!(!texts(&t.scene()).iter().any(|s| s == "Copy all"), "turning it off closes the picker");
    t.ui.handle(chord('f'));
    assert!(!texts(&t.scene()).iter().any(|s| s == "Copy all"));
}

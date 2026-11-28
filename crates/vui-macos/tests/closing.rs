//! Closing a window opened beside the main one with `quit_on_close(false)`, as a panel torn off into
//! a window is, closes only that window: its app hears `App::closing`, the message it sends reaches
//! the main window's app, the window lets go of its app (its `Proxy` reports it gone), the app lets
//! go of the window, and the app runs on. Closing the main window still quits.
//!
//! The windows are real, so they open in a child process, whose own word is the only proof it ran
//! on: a window that quits the app ends the process with status 0. They are see-through and let
//! clicks through, and the app stays out of the Dock and never comes to the front.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    if std::env::var_os(mac::CHILD).is_some() {
        mac::child();
    } else {
        mac::parent();
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    use vui_core::size;
    use vui_macos::{Application, Proxy, WindowOptions, open_window};
    use vui_runtime::{App, AppSender, Cx, IntoElement, Menu, MenuItem, label};

    pub const CHILD: &str = "VUI_CLOSING_CHILD";
    /// Side windows opened and closed, one after another.
    const ROUNDS: usize = 20;
    const MAIN: &str = "closing: main";
    const SIDES_CLOSED: &str = "side windows closed: each heard, each let go, the app ran on";
    const CLOSING_MAIN: &str = "closing the main window";

    pub fn parent() {
        let mut child = Command::new(std::env::current_exe().expect("the test's own path")).env(CHILD, "1").stdout(Stdio::null()).stderr(Stdio::piped()).spawn().expect("the child starts");
        let mut stderr = child.stderr.take().expect("piped");
        let reader = std::thread::spawn(move || {
            let mut said = String::new();
            let _ = stderr.read_to_string(&mut said);
            said
        });
        let deadline = Instant::now() + Duration::from_secs(60);
        let status = loop {
            if let Some(status) = child.try_wait().expect("the child can be waited for") {
                break status;
            }
            if Instant::now() > deadline {
                let _ = child.kill();
                panic!("the child hung");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let said = reader.join().expect("the child's words");
        assert!(status.success(), "the child failed ({status}):\n{said}");
        assert!(said.contains(&format!("{ROUNDS} {SIDES_CLOSED}")), "the side windows didn't all close and let go:\n{said}");
        assert!(said.trim_end().ends_with(CLOSING_MAIN), "closing the main window didn't quit the app:\n{said}");
    }

    pub fn child() {
        let mtm = MainThreadMarker::new().expect("a test without the harness runs on the main thread");
        let mut app = Application::new("closing").expect("the app starts");
        // Out of the Dock and never in front: the person at the Mac keeps the app they are in.
        NSApplication::sharedApplication(mtm).setActivationPolicy(NSApplicationActivationPolicy::Prohibited);
        let options = WindowOptions::new(MAIN).size(size(240.0, 160.0)).min_size(size(120.0, 80.0));
        let main = app.window(options, Main::default()).expect("the main window opens");
        hide(mtm);
        // Heard once the app runs, which side windows need.
        main.send(MainMsg::Open);
        app.run();
    }

    #[derive(Clone, Debug)]
    enum MainMsg {
        Open,
        Close,
        Closed(usize),
        Check,
        Done,
        After,
    }

    #[derive(Default)]
    struct Main {
        round: usize,
        side: Option<Proxy<SideMsg>>,
    }

    impl App for Main {
        type Msg = MainMsg;

        /// Each step comes back through the app's queue, so the run loop turns between them, as it
        /// does between a person's clicks.
        fn update(&mut self, msg: MainMsg, cx: &mut Cx<MainMsg>) {
            let next = cx.sender();
            match msg {
                MainMsg::Open => {
                    let side = Side { round: self.round, main: cx.sender() };
                    let options = WindowOptions::new(side_title(self.round)).size(size(200.0, 120.0)).min_size(size(120.0, 80.0)).quit_on_close(false);
                    match open_window(options, side) {
                        Ok(proxy) => self.side = Some(proxy),
                        Err(e) => fail(&format!("side window {} didn't open: {e}", self.round)),
                    }
                    hide(main_thread());
                    next.send(MainMsg::Close);
                }
                MainMsg::Close => close(&side_title(self.round)),
                MainMsg::Closed(round) if round == self.round => {
                    next.send(MainMsg::Check);
                }
                MainMsg::Closed(round) => fail(&format!("side window {round} was heard closing while {} was open", self.round)),
                MainMsg::Check => {
                    if self.side.take().is_some_and(|side| side.send(SideMsg::Ping)) {
                        fail(&format!("side window {} still takes messages after closing", self.round));
                    }
                    self.round += 1;
                    if self.round < ROUNDS {
                        next.send(MainMsg::Open);
                    } else {
                        eprintln!("{ROUNDS} {SIDES_CLOSED}");
                        // A moment for the run loop to turn, and its autorelease pools to drain.
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_millis(300));
                            next.send(MainMsg::Done);
                        });
                    }
                }
                MainMsg::Done => {
                    // The app let go of the closed windows too, and their menus left the menu bar.
                    let app = NSApplication::sharedApplication(main_thread());
                    let kept: Vec<String> = app.windows().iter().map(|w| w.title().to_string()).filter(|t| t.starts_with(SIDE)).collect();
                    if !kept.is_empty() {
                        fail(&format!("closed side windows are still kept: {kept:?}"));
                    }
                    if app.mainMenu().is_some_and(|bar| bar.itemArray().iter().any(|item| item.title().to_string() == SIDE_MENU)) {
                        fail("a closed side window's menu is still in the menu bar");
                    }
                    // Closing the main window quits, so this never arrives.
                    next.send(MainMsg::After);
                    eprintln!("{CLOSING_MAIN}");
                    close(MAIN);
                }
                MainMsg::After => fail("the app ran on after its main window closed"),
            }
        }

        fn view(&self) -> impl IntoElement<MainMsg> {
            label("main")
        }
    }

    #[derive(Clone, Debug)]
    enum SideMsg {
        Closing,
        Ping,
    }

    /// A side window's app: tells the main window's app when it closes, as a torn-off panel does,
    /// and has a menu of its own, whose items point at its window's view.
    struct Side {
        round: usize,
        main: AppSender<MainMsg>,
    }

    impl App for Side {
        type Msg = SideMsg;

        fn update(&mut self, msg: SideMsg, _cx: &mut Cx<SideMsg>) {
            if let SideMsg::Closing = msg {
                self.main.send(MainMsg::Closed(self.round));
            }
        }

        fn view(&self) -> impl IntoElement<SideMsg> {
            label("side")
        }

        fn closing(&self) -> Option<SideMsg> {
            Some(SideMsg::Closing)
        }

        fn menus(&self) -> Vec<Menu<SideMsg>> {
            vec![Menu::new(SIDE_MENU, [MenuItem::new("Ping", SideMsg::Ping)])]
        }
    }

    const SIDE: &str = "closing: side";
    const SIDE_MENU: &str = "Side";

    fn side_title(round: usize) -> String {
        format!("{SIDE} {round}")
    }

    fn main_thread() -> MainThreadMarker {
        MainThreadMarker::new().expect("apps update on the main thread")
    }

    /// Every window see-through and letting clicks through.
    fn hide(mtm: MainThreadMarker) {
        for window in NSApplication::sharedApplication(mtm).windows().iter() {
            window.setAlphaValue(0.0);
            window.setIgnoresMouseEvents(true);
        }
    }

    /// Closes the window titled `title` as its close button does.
    fn close(title: &str) {
        let windows = NSApplication::sharedApplication(main_thread()).windows();
        match windows.iter().find(|w| w.title().to_string() == title) {
            Some(window) => window.performClose(None),
            None => fail(&format!("no window is titled {title:?}")),
        }
    }

    fn fail(why: &str) {
        eprintln!("FAIL: {why}");
        std::process::exit(1);
    }
}

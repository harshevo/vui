# Changelog

All notable changes to vui are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/) once 1.0 ships; until then a minor version may break
the API.

## [Unreleased]

### Added

- The feedback picker (Cmd-Option-F: click a widget, write a note, copy the notes as a Markdown
  prompt for a coding agent) is now switched per window: `WindowOptions::feedback(true)` or
  `Ui::set_feedback(true)`. `VUI_FEEDBACK=1` turns it on in every window and `0` off, whatever the
  app asks. It stays out of release builds. **Breaking:** it is off by default, so apps that used it
  add `.feedback(cfg!(debug_assertions))` to their window options.

- Motion that answers the hand: `.press_scale(f)` shrinks an element a little while it is pressed,
  eased with the press fade and drawn only (the layout does not move); every `button` now does it
  at 0.97. `.appear_from(Edge)` brings an element in from any side; a popover below its anchor now
  comes down out of it instead of rising towards it.

- For a sidebar: `.tooltip_beside()` shows an element's tooltip to its right, centred on it (to its
  left where the window has no room), instead of under it; `Side::RightEnd` opens a popover beside
  its anchor with their bottom edges lined up, for a button at a sidebar's foot; and
  `.appear_beside()` brings an element in from a little to its left instead of up from below.
  Popovers opening to the right (`Side::Right`, `Side::RightEnd`) now come in that way.

- Pieces for dense, data-first screens: `data_grid` (a painted, virtualised table for thousands of
  rows with a pinned header and columns, sorting, resizing, sparklines, 52-week ranges, bars and a
  flash for changed cells), `treemap` (squarified tiles, grouped, coloured by a second number,
  labels only where they fit), `histogram` (bars that line up with a `range_slider` under them),
  `legend`, and `timeline` (dated steps). Charts gain `tags` (labelled points), `band`,
  `percent()` stacking, pinned `x_range` and `y_range`, and axis titles. Text fields gain
  `.decorate(…)`: tones and wavy or straight underlines over stretches of the text. A histogram
  takes `.tone(…)` for its lit bars (the accent by default, since it sits over a slider; a spread
  shown only for reading takes a data tone), and a grid's `.surface(…)` may be translucent, so a
  grid on a tinted card has a header and pinned columns of exactly the card's colour.

- Glass on both renderers (`vui_core::glass`): a backdrop pass that blurs and tints what was drawn
  behind a rounded box, bends it at the edge, splits colour there and lights the rim. `pour` joins
  two boxes with a smooth union, so a card can pour out of a notch or pill; `pill` has round ends.
  Elements take `.glass()`, and menus, popovers, dialogs, drawers, toasts and the command palette
  are glass when the theme's `glass.floating` is on (porcelain and graphite, or `[glass] floating`
  in look.toml). Increase Contrast turns glass solid.

- Shading pass on both renderers: linear, radial and conic gradients as fills and borders; the
  `aurora`, `border_beam` and `spotlight` effects; film grain.
- Charts: grouped and stacked bars, category axes, market candles in up and down colours, pies and
  donuts with hover, bar lists.
- Sliders: `range_slider`, upright sliders, tick marks and a value bubble.
- High-density screens: windows follow display moves, and goldens are kept at 1x, 2x and 3x.
- Theme fonts: `Theme` chooses the interface and monospace families.
- Layout: `grid` with pixel, `fr`, auto and filling columns, spans and auto rows; `gap_x` and
  `gap_y`; container queries with `.when_container`; `virtual_list` for lists of any length.
- Widgets: `combobox` and `tag_input`; `command_palette`; `calendar`, `date_picker` and
  `time_field` over a new `Date`; `color_picker`; `drawer` and `sheet`; `hover_card`; `stepper`;
  `toolbar`; `carousel`. Fields gain `.pass_keys()` and `.bare()`, popovers `.keep_focus()`, and
  `Color` gains `to_hsv`, `from_hsv` and `to_hex`.
- Transforms: `.scale`, `.scale_xy`, `.rotate`, `.translate` and `.transform_origin`, sprung
  with `.animated()`. They are drawn as a new `Command::Layer` (an `Affine` and the commands
  inside it) that both renderers composite the same way. `Scene::walk` visits commands inside
  layers.
- Exit animations: `.disappear()` keeps a dropped keyed element in place, fading and sinking,
  without input or focus, until it has gone.
- Keyframes: `Keyframes<T>` with eased stops, repeats and alternation; `.animate(keyframes)` runs
  them over an element's `Pose` (opacity, scale, rotation, translation).
- Accessibility settings: `Preferences` (reduce motion, high contrast, text scale),
  `Ui::set_preferences`, and `Theme::adapted`. macOS windows follow Reduce Motion and Increase
  Contrast. Widgets get `TickCx::step`, `TickCx::still` and `PaintCx::effect_time`.
- Platform: `App::menus` and `App::status_item` with `Menu`, `MenuItem` and `Shortcut`;
  `cx.open_files`, `cx.save_file`, `cx.notify`, `cx.full_screen` and `cx.toggle_full_screen`.
  Answers arrive through `Ui::answer` and `Ui::choose_menu`, and `TestUi::choose` plays the user
  in tests. The macOS backend shows sheets, installs the menus and the status item, and goes full
  screen. New `notes` example.
- Notifications with buttons: `Notification::action`, `cx.notify_then` and
  `NotificationResponse` (clicked, an action, dismissed), answered through `Ui::answer`, which
  now takes an `Answer`. `TestUi::respond` and `TestUi::notification_action` play the person in
  tests. On macOS they go through `UNUserNotificationCenter` (`objc2-user-notifications`), in
  place of the deprecated `NSUserNotificationCenter`; `Effect::Notify` carries an id.
- Windows and Linux: `vui-winit`, a winit backend with the same `run` / `Application` / `Proxy`
  surface as `vui-macos`: windows and overlays, pointer, keyboard and IME input, the clipboard,
  cursors, vsync frames that stop when idle, and the CPU fallback shown on any adapter, software
  ones included (`Gpu::software_for_surface`). Ctrl is the shortcut modifier there. `vui` picks
  the backend by target, and the shared pieces (`WindowOptions`, `OverlayOptions`, `Proxy`,
  `Error`, the host) move to the new `vui-shell`, re-exported by both backends.
- Media: `web_view`, `video` (play, pause, loop, mute) and `pdf_view` (pages) take a place in
  layout and paint a placeholder. On macOS they are WKWebView, an AVPlayerLayer and PDFKit's
  `PDFView`, laid over the window where layout puts them and cut to scroll views; headless,
  golden and winit frames show the placeholder. `PaintCx::embed`, `Scene::embeds`, `Ui::embeds`
  and `Effect::Embeds` carry them. New `media` example.
- Dev tools: an inspector overlay (Cmd-Option-I) and frame stats (Cmd-Option-S) in every
  window, also through `VUI_INSPECT=1`, `VUI_STATS=1`, `Ui::set_inspector` and
  `Ui::set_frame_stats`.
- Project files: workspace metadata and lints, CI on macOS and Linux, a frame benchmark, this
  changelog and contributor notes.
- Licence: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE` and `license` in every crate).
  `vui-fonts` is `(MIT OR Apache-2.0) AND OFL-1.1` for its bundled fonts.

- Docking snaps a dragged card into place, as windows snap to the sides of a screen: toward a
  side of another card it takes that half (the card's diagonals pick the side), in a card's middle
  it joins its panels, along the dock's edge it takes a whole side, and in a corner the corner
  card's half. A highlight in the accent shows the room it will take, glides between places, and
  is exactly where the panel lands: the drop is laid out on a copy of the tree by the dock's own
  layout, with the panel gone from where it was, kept to its most and to the room the pane that
  takes the rest is promised. `DockDrag::room` is the room the dock gains when what a drag came
  from goes away as it lands (a side column). The dragged card fades; let go over itself it stays. `DockPlace`, `DockTarget`,
  `DockTree::land` and `DockTree::relocate` make the places data; `DockMsg::Aim` and
  `DockMsg::Frame` replace `DockMsg::Over`, and the five drop zones over every stack are gone.
- Gliding tiles: `.glide()` moves an element to where a new view lays it out the way a window
  moves into its tile on a tiling desktop, on the new `Spring::TILE`: drawn at first where it was,
  it springs there, moving and resizing, with what it holds laid out at each size on the way (its
  container rules wait until it lands). `.glide_as(names)` starts it from where an element was
  last drawn under any of those names, the nearest, so one built in another parent or under
  another key still glides. Beside others that glide, a new one pops in, growing from a little
  smaller as it fades in, and one the view drops pops out where it was while the rest glide into
  its room. Window resizes, a held press and sizes that spring by themselves move it at once;
  tiles crossing are drawn the one going farthest on top; `.on_layout` hears where it lands. The
  dock's cards glide, keyed `pane-{title}`, and the card let go is whole again at once.
- `drag_area(current, aim, send)`: a drop target that follows a drag across itself and says what
  letting go there would mean. `WidgetEvent::DragMoved` reaches what lies under the pointer while
  a press drags, and again after a new view or layout. `.on_layout(|rect| …)` reports where an
  element is laid out, once and whenever it moves. `drag_source` moved to its own module beside
  `drag_area`.

### Fixed

- Glass in a separate layer keeps its tint and transparency on the CPU renderer, matching the GPU.

- The command palette fits short windows and keeps the search field above the scrolling results.
  A visible selection marked with `.reveal_on_show(true)` stays in view as its viewport shrinks.

- The command palette opens at once, without an entrance: it is opened from the keyboard many
  times a day. Once a tooltip has shown, the next element's tooltip shows at once if the pointer
  reaches it within 0.4 s, so a toolbar can be read along. Under Reduce Motion, fades (hover,
  press, focus, opacity and colour) still run; only movement, size and scale jump to their end.

- An elastic panel slides in only when the view adds it to a box already on screen. One built
  along with its box, in a window's first view or a new screen, is simply there, so a panel open
  as the window opens no longer slides into the room already made for it.
- Closing a window opened with `quit_on_close(false)` closes only it. On macOS the window is then
  freed with its app, renderer, surface, Metal layer and menus, so opening and closing such
  windows no longer keeps each one's memory until the app quits; on Windows and Linux its app now
  hears `App::closing` too. `open_window`'s docs say a window opened beside the main one wants
  `quit_on_close(false)`. The `closing` test opens and closes real windows to check it.

## [0.1.0] - 2026-10-26

### Added

- The workspace: core, runtime, widgets, icons, charts and graphs, the GPU and CPU renderers, the
  macOS backend, bundled fonts and the gallery.

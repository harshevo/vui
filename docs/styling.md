# Styling and theming

vui's default look is calm and current:

- **Surfaces.** A white sheet on a pale canvas, dark on darker at night.
- **Colour.** One soft indigo accent.
- **Shapes.** Pill buttons, soft fills, and continuous ("squircle") corners.
- **Type and spacing.** Inter type on an 8-point spacing scale.
- **Motion.** Springs for every movement.

Every colour, radius, type size and spring comes from the **theme**, so restyling an app means
changing data, not code.

## Colour comes from tones

Widgets and your own elements name a **tone**: a role in the palette, not a colour. The same view
then works in light and dark, and with any theme.

| Tone | Use |
| --- | --- |
| `Tone::Bg`, `Tone::Side` | the sheet, and sidebars or bars |
| `Tone::Text`, `Tone::Text2`, `Tone::Text3` | primary, secondary and tertiary text |
| `Tone::Line` | hairlines and borders |
| `Tone::Wash`, `Tone::Hover`, `Tone::Field` | soft fills, hover fills, input backgrounds |
| `Tone::Accent`, `Tone::OnAccent` | the accent, and text on it |
| `Tone::Danger`, `Tone::Success`, `Tone::Warning` | status |
| `Tone::Orange`, `Tone::Blue`, `Tone::Purple` | extra hues for tags and charts |
| `Tone::Ring`, `Tone::Scrim` | the focus ring, and the dimming behind dialogs |

Anything that takes a `Fill` accepts a `Tone`, a `Color` (`Color::hex(0x5b5bd6)`), or either with
transparency (`Fill::from(Tone::Accent).alpha(0.12)`).

## Decoration

```rust
use vui::prelude::*;

let tile: Div<()> = column()
    .padding(16.0)
    .rounded(Radius::Card)          // or Radius::Px(12.0), Radius::Pill, Radius::Control
    .bg(Tone::Bg)
    .border(1.0, Tone::Line)
    .shadow(Shadow::SOFT)           // SOFT, RAISED, FLOATING
    .hover_bg(Tone::Hover)          // fades in under the pointer
    .press_bg(Tone::Wash)           // and while pressed
    .opacity(0.9)
    .child(label("Hello"));
```

`card()` and `panel()` are ready-made surfaces with the theme's radius, border and padding.

A border is drawn inside the box and takes no room, so padding starts at the box's edge. A box that
clips (`Overflow::Hidden` or `Scroll`) draws its border over what it holds, so a table or a picture
that fills the frame leaves the frame's edge showing; a box that doesn't clip draws its border with
its fill, under its children.

## Gradients and shaded effects

`.gradient(…)` fills any element with a linear, radial or conic gradient, drawn over its `bg` and
under its children; `.gradient_border(width, …)` draws one as a ring inside the edge. Stops are
theme tones or colours, up to four, and blend in Oklab, so the middle of blue to pink stays vivid
instead of going grey. Hover and press tints still land on top, so a gradient button feels like
any other.

Three containers use the same shader for things that move:

- **`aurora()`** fills a box with soft colour drifting behind its contents, for heroes, empty
  states and onboarding. `.colors([...])` picks up to four, the first being the ground.
- **`border_beam(on)`** runs a streak of light round the edge while `on`: something syncing,
  live or new.
- **`spotlight()`** lights the box from wherever the pointer is over it, and fades when the
  pointer leaves; `.at(x, y)` pins it.

Each takes `.still(seconds)` to hold its motion, for screenshots and people who asked for less of
it. All of them draw the same on the CPU renderer.

```rust
use vui::prelude::*;

fn hero() -> Element<()> {
    column().gap(24.0).children((
        aurora().rounded(16.0).padding(32.0).child(title("Welcome back")),
        row().gap(12.0).children((
            button("Upgrade").primary().gradient(Gradient::linear(135.0, [Tone::Accent, Tone::Purple])),
            border_beam(true).rounded(12.0).padding(16.0).child(label("Syncing")),
            spotlight().rounded(12.0).padding(16.0).bg(Tone::Side).child(label("Team plan")),
            div().padding(12.0).rounded(12.0).gradient_border(2.0, Gradient::conic([Tone::Accent, Tone::Purple, Tone::Accent])).child(label("Featured")),
        )),
    ))
    .into_element()
}
```

## Motion

vui animates with springs, so motion is interruptible and never ends abruptly.

- **`.animated()`** animates changes to an element's size, insets, fill, opacity and transform
  with the theme's spring. `.transition(spring)` uses another.
- **`.appear()`** fades an element in and lifts it into place when it first shows up. Key it by
  what it shows.
- **`.disappear()`** is its pair. When the view drops a keyed element, it fades out and sinks a
  little in place, then goes. While it fades it takes no clicks, focus or screen-reader attention.
  If the view brings it back in time, it fades back in.
- **`.elastic(edge)`** hangs a keyed element on one side, as a panel on a side of the window: added
  to a box already on screen, it slides in across that side on `Spring::ELASTIC`, a little past its
  place and back, and when the view drops it slides out on `Spring::ELASTIC_AWAY` and goes. In the
  first view, or with a new screen, it is simply there. It bends with its motion (below).
- **`.glide()`** moves an element to where a new view lays it out the way a window moves into its
  tile on a tiling desktop: drawn at first where it was, it springs there on `Spring::TILE`,
  moving and resizing, with what it holds laid out at the size it is drawn at (below).
- **`.ease_height()`** springs an element's height to its content's whenever that changes, clipping
  what doesn't fit on the way: a fold that opens and closes, a group that shrinks to its summary.
  A height reached by reflowing to a new width is taken at once. Put it on the box that changes,
  not on the boxes around it too.
- **`.animate(keyframes)`** runs keyframes over opacity, scale, rotation and translation: a
  pulsing dot, a swaying bell. Use `Repeat::Forever` for as long as it shows, and `.alternate()`
  to sway back and forth.
- **Built-in motion.** Controls animate on their own: switches slide, checkboxes draw their tick,
  focus rings fade, tabs and segmented controls move their marker, and menus scale in.
- **Effects.** `glow(on)` draws an animated ring around an element, `shimmer(on)` sweeps a sheen
  across it, `skeleton(…)` gives a loading placeholder, and the shaded effects above drift, run
  and follow the pointer.

### Transforms

`.scale(f)`, `.scale_xy(x, y)`, `.rotate(degrees)` and `.translate(x, y)` draw an element and
everything in it scaled, turned or moved, about its centre or about `.transform_origin(x, y)`
(fractions of its box). As with CSS `transform`, layout ignores them, so a card that grows on hover
does not push its neighbours. With `.animated()` the change springs.

```rust
use vui::prelude::*;

#[derive(Clone)]
enum Msg {
    Hover(bool),
}

fn card(hovered: bool) -> impl IntoElement<Msg> {
    column()
        .padding(16.0)
        .rounded(14.0)
        .bg(Tone::Bg)
        .shadow(Shadow::RAISED)
        .scale(if hovered { 1.04 } else { 1.0 })
        .rotate(if hovered { -1.5 } else { 0.0 })
        .animated()
        .on_hover(Msg::Hover)
        .child(label("Hover me"))
}
```

Keyframes describe a `Pose` at fractions of a run:

```rust
use vui::prelude::*;

fn live_dot() -> impl IntoElement<()> {
    let pulse = Keyframes::new(1.4, Pose::REST)
        .to(0.5, Pose::REST.scale(1.3).opacity(0.5), Easing::EaseInOut)
        .to(1.0, Pose::REST, Easing::EaseInOut)
        .repeat(Repeat::Forever);
    div().width(8.0).height(8.0).rounded(Radius::Pill).bg(Tone::Success).animate(pulse)
}

fn toast(id: u32, text: &str) -> impl IntoElement<()> {
    // Keyed, so when it is dropped from the view it fades out instead of vanishing.
    row().key(id).padding(12.0).rounded(10.0).bg(Tone::Side).appear().disappear().child(label(text))
}
```

### Elastic panels

An element marked `.elastic(edge)` is drawn bent while it moves, by the layer shader on the GPU and
the same sums on the CPU. Sliding out it moves across its side and is cut there, as if going under
it. Past its place, where the spring overshoots, it does not come loose: its far side reaches
further and what it holds stretches from the side it hangs on. And its far side bows with its
speed, the middle lagging the corners, so it flexes like jelly as it comes in and settles. Give the
room beside it the same spring and the room's edge keeps pace with the panel's far side. Keep the
room in the view while the panel is away, at no width, so the panel is added to a box on screen:

```rust
use vui::prelude::*;

fn desk(ai_open: bool) -> impl IntoElement<()> {
    let panel = column().key("ai").absolute().top(0.0).bottom(0.0).right(0.0).width(360.0).bg(Tone::Side).elastic(Edge::Right);
    row().fill().children((
        div().grow(1.0).fill_height(),
        // The room for the panel opens on the panel's spring and closes on its going-away one.
        div().fill_height().width(if ai_open { 360.0 } else { 0.0 })
            .transition(if ai_open { Spring::ELASTIC } else { Spring::ELASTIC_AWAY })
            .child(ai_open.then_some(panel)),
    ))
}
```

### Gliding tiles

Mark the tiles of a layout `.glide()` and every change to the layout animates: a tile that moves or
changes size glides there from where it was drawn, a tile that shows up beside them pops in (it
grows from a little smaller as it fades in), and one the view drops pops out where it was (it
shrinks a little as it fades) while the others glide into its room. The dock's cards glide this
way, so a panel dropped into a half, closed or filling the dock moves the way windows do on a tiling
desktop.

```rust
use vui::prelude::*;

fn tiles(wide: bool) -> impl IntoElement<()> {
    let tile = |name: &'static str| column().key(name).glide().grow(1.0).rounded(12.0).bg(Tone::Bg).child(label(name));
    row().gap(6.0).fill().children((tile("chart").width(if wide { 600.0 } else { 300.0 }).grow(0.0), tile("book")))
}
```

A tile goes by its key; `.glide_as(names)` gives it names instead, and it starts from where an
element was last drawn under any of them, the nearest if there are several. So a tile the next view
builds in another parent, or under another key, still glides from where it was, and a card holding
several panels, named by all of them, glides from wherever one of them was. Some things to know:

- Only a new view starts a glide. Following the window as it resizes, the pointer while a press is
  held (a splitter being dragged) or a size that is itself springing (a drawer's room opening), a
  tile is drawn where it is laid out.
- What a tile holds is laid out at each size it is drawn at, so text wraps and charts redraw as it
  goes. Container rules inside it stay as they were for where it is going until it lands.
- Tiles crossing each other are drawn the one going farthest on top.
- A tile is hit where it is drawn, and `.on_layout` hears where it is laid out, once.
- A tile inside another that glides moves with it.
- With Reduce Motion, tiles are simply where they are laid out.

A transformed element is drawn into a layer of its own and composited by the renderer, on the GPU
and the CPU alike. Some things to know:

- Pointer input still lands on the untransformed box.
- Children that float (menus, popovers) are drawn above everything and do not follow the
  transform.
- Opacity still applies element by element, as it does without a transform.

## The theme

`App::theme` returns the theme for each frame. The default follows the system's appearance:

```rust
use vui::prelude::*;

struct Settings { dark: Option<bool> }

impl App for Settings {
    type Msg = ();
    fn update(&mut self, _: (), _: &mut Cx<()>) {}
    fn view(&self) -> impl IntoElement<()> { label("…") }

    fn theme(&self, system: Mode) -> Theme {
        match self.dark {
            Some(true) => Theme::dark(),
            Some(false) => Theme::light(),
            None => Theme::for_mode(system), // follow the system
        }
    }
}
```

A theme is plain data. Start from one and change what you like:

```rust
use vui::prelude::*;
use vui::core::Color;

fn brand(mode: Mode) -> Theme {
    let mut theme = Theme::for_mode(mode);
    theme.palette.accent = Color::hex(0x0f766e);      // teal
    theme.radii.control = 8.0;                         // squarer buttons and fields
    theme.radii.card = 14.0;
    theme.radii.smooth = 0.6;                          // how continuous the corners are
    theme.types.body.size = 15.0;                      // a larger body size
    theme.control = 36.0;                              // control height
    theme
}
```

| Field | Holds |
| --- | --- |
| `palette` | every tone's colour |
| `radii` | `control`, `card`, `panel` and `smooth` (corner continuity) |
| `types` | the `small`, `body`, `title` and `mono` text styles: size, line height, weight |
| `motion` | the `snappy`, `smooth` and `morph` springs, and the `fast` duration |
| `control`, `control_large` | the heights of buttons, fields and segmented controls |
| `focus_border` | width of the solid accent line round the card in focus, 0–4 points (0 draws none) |

`Theme::island()` is a third built-in theme for dark, floating HUDs.

## Density

The defaults suit a desktop app. For denser tools, lower `control` and the type sizes. For touch,
raise them. Widgets read these values, so the whole app follows.

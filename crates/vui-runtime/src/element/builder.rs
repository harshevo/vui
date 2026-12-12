//! The builder vocabulary every element shares: decoration, input, identity, accessibility,
//! responsive rules and transitions.

use super::*;

/// The chainable vocabulary every element builder shares, on top of [`Styled`]: decoration, input
/// handlers, identity, accessibility and transitions. Implement `base_mut`, or use [`builder!`](crate::builder).
pub trait Builder<M: 'static>: Styled {
    fn base_mut(&mut self) -> &mut Base<M>;

    /// Names the element so it keeps its state when its siblings reorder, and so the app can find
    /// its rectangle with `Ui::rect_of`.
    fn key(mut self, key: impl Into<Key>) -> Self {
        self.base_mut().key = Some(key.into());
        self
    }

    /// Points developer feedback at this call site, for example where a custom component is used.
    #[cfg_attr(debug_assertions, track_caller)]
    fn source_here(self) -> Self {
        #[cfg(debug_assertions)]
        {
            let mut builder = self;
            builder.base_mut().source = Some(std::panic::Location::caller());
            builder
        }
        #[cfg(not(debug_assertions))]
        {
            self
        }
    }

    /// The fill behind the element.
    fn bg(mut self, fill: impl Into<Fill>) -> Self {
        self.base_mut().decor.fill = fill.into();
        self
    }

    /// Faded over the fill while the pointer is over the element.
    fn hover_bg(mut self, fill: impl Into<Fill>) -> Self {
        self.base_mut().decor.hover_fill = fill.into();
        self
    }

    /// Faded over the fill while the element is pressed.
    fn press_bg(mut self, fill: impl Into<Fill>) -> Self {
        self.base_mut().decor.press_fill = fill.into();
        self
    }

    /// Shrinks the element to `scale` (0.95 to 0.98 reads as a press) while it is pressed, easing in
    /// and out with the press fade, about its centre, so it answers the hand before the click lands.
    /// Drawn only: it does not move anything around it. Off under Reduce Motion.
    fn press_scale(mut self, scale: f32) -> Self {
        self.base_mut().decor.press_scale = scale;
        self
    }

    /// Faded over the fill while files are dragged over the element.
    fn drop_bg(mut self, fill: impl Into<Fill>) -> Self {
        self.base_mut().decor.drop_fill = fill.into();
        self
    }

    /// A line `width` thick drawn inside the element's edge. Layout ignores it: pad to make room.
    fn border(mut self, width: f32, fill: impl Into<Fill>) -> Self {
        self.base_mut().decor.border = Some((width, fill.into()));
        self
    }

    /// A soft shadow under the element, following its rounded corners: `.shadow(Shadow::RAISED)`.
    /// It is stronger in dark mode, where a faint one would not show.
    fn shadow(mut self, shadow: vui_core::Shadow) -> Self {
        self.base_mut().decor.shadow = Some(shadow);
        self
    }

    /// Makes the element's box the theme's glass: what was drawn behind it shows through blurred,
    /// tinted and lit on the rim. Its `bg`, if any, is drawn over the glass. With Increase Contrast
    /// on, the glass is solid.
    fn glass(mut self) -> Self {
        self.base_mut().decor.glass = true;
        self
    }

    /// Makes the element's box glass whose tint covers `opacity` (0.05–1) of what is behind it, in
    /// place of the theme's: lower is clearer. A setting the user picks, for one surface.
    fn glass_opacity(mut self, opacity: f32) -> Self {
        let decor = &mut self.base_mut().decor;
        decor.glass = true;
        decor.glass_opacity = Some(opacity.clamp(0.05, 1.0));
        self
    }

    /// How far the element's glass blurs what is behind it, in points, in place of the theme's:
    /// clear glass blurs little, frosted glass a lot.
    fn glass_blur(mut self, blur: f32) -> Self {
        self.base_mut().decor.glass_blur = Some(blur.clamp(0.0, 64.0));
        self
    }

    /// How much the element's glass enlarges what is behind it, about its middle, as a lens does: 1
    /// leaves it as it is, 1.25 a quarter larger. With little blur it is a magnifier over what it
    /// sits on, the way a selection droplet swells the icon under it.
    fn glass_magnify(mut self, magnify: f32) -> Self {
        self.base_mut().decor.glass_magnify = Some(magnify.clamp(1.0, 2.0));
        self
    }

    /// Joins the element's glass and its [`poured`](Builder::poured) child's into one shape, the two
    /// boxes run together by a liquid neck that reaches `k` points (20–40 reads as liquid): a menu
    /// that pours out of the bar that opened it, as one drop of glass. Spring the child's size from
    /// small, beside where it leaves the bar, to its full size, and it swells out of the bar and
    /// drops back in. The child's glass is this element's, with its own corners.
    fn glass_pour(mut self, k: f32) -> Self {
        let decor = &mut self.base_mut().decor;
        decor.glass = true;
        decor.glass_pour = k.max(0.0);
        self
    }

    /// Makes the element's box part of its parent's glass, poured out of it: see
    /// [`glass_pour`](Builder::glass_pour). It draws no glass of its own.
    fn poured(mut self) -> Self {
        self.base_mut().decor.poured = true;
        self
    }

    /// How strongly the element's glass bends and lights what is behind it, times the theme's: 1 is
    /// the theme's, 2 a thicker lens (twice the refraction at the edge, more colour split, a brighter
    /// rim and highlight).
    fn glass_lens(mut self, lens: f32) -> Self {
        self.base_mut().decor.glass_lens = lens.clamp(0.0, 4.0);
        self
    }

    /// Marks the element as a floating surface (a menu, popover, dialog or palette): when the theme
    /// makes floating surfaces glass (`[glass] floating = true` in look.toml) its box is glass and
    /// its `bg` is left out; otherwise it is drawn as it is.
    fn floating_glass(mut self) -> Self {
        self.base_mut().decor.floating_glass = true;
        self
    }

    /// Fills the element with a gradient, over its `bg`: `.gradient(Gradient::linear(135.0, [Tone::Accent, Tone::Purple]))`.
    /// Colours blend in Oklab, so the middle stays vivid.
    fn gradient(mut self, gradient: vui_core::shading::Gradient) -> Self {
        self.base_mut().decor.gradient = Some(gradient);
        self
    }

    /// A border `width` points wide inside the edge, coloured by a gradient: a conic one makes the
    /// ring that marks a featured card. Layout ignores it: pad to make room.
    fn gradient_border(mut self, width: f32, gradient: vui_core::shading::Gradient) -> Self {
        self.base_mut().decor.gradient_border = Some((width, gradient));
        self
    }

    fn rounded(mut self, radius: impl Into<Radius>) -> Self {
        self.base_mut().decor.radius = radius.into();
        self
    }

    /// Fades the element and everything inside it.
    fn opacity(mut self, opacity: f32) -> Self {
        self.base_mut().decor.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// Draws the element and everything in it `factor` times its size, about its centre (or the
    /// [`transform_origin`](Builder::transform_origin)). Layout is unchanged: a card that grows on
    /// hover does not push its neighbours.
    fn scale(self, factor: f32) -> Self {
        self.scale_xy(factor, factor)
    }

    fn scale_xy(mut self, x: f32, y: f32) -> Self {
        self.base_mut().decor.transform.scale = [x, y];
        self
    }

    /// Turns the element `degrees` clockwise about its centre (or the transform origin).
    fn rotate(mut self, degrees: f32) -> Self {
        self.base_mut().decor.transform.rotate = degrees;
        self
    }

    /// Draws the element moved by `(x, y)` points, without moving it in the layout.
    fn translate(mut self, x: f32, y: f32) -> Self {
        self.base_mut().decor.transform.translate = [x, y];
        self
    }

    /// The point scaling and turning happen about, as fractions of the box: `(0.0, 0.0)` is the top
    /// left corner, `(0.5, 0.5)` the centre (the default).
    fn transform_origin(mut self, x: f32, y: f32) -> Self {
        self.base_mut().decor.transform.origin = [x, y];
        self
    }

    /// Runs keyframes over the element's opacity, scale, rotation and translation, from when it is
    /// built: a pulsing dot, a swaying bell, a spinner. They lay over what `.opacity`, `.scale` and
    /// the rest set. Giving the element other keyframes starts them from the beginning.
    ///
    /// ```
    /// use vui_core::{Easing, Keyframes, Repeat};
    /// use vui_runtime::{Builder, Pose, div};
    ///
    /// let pulse = Keyframes::new(1.4, Pose::REST)
    ///     .to(0.5, Pose::REST.scale(1.25).opacity(0.6), Easing::EaseInOut)
    ///     .to(1.0, Pose::REST, Easing::EaseInOut)
    ///     .repeat(Repeat::Forever);
    /// let dot = div::<()>().animate(pulse);
    /// ```
    fn animate(mut self, keyframes: vui_core::Keyframes<Pose>) -> Self {
        self.base_mut().decor.motion = Some(keyframes);
        self
    }

    /// For a scroll box: its content fades out over `points` at the top or bottom edge while there is
    /// more of it that way, so what runs on past the edge reads as more to come rather than cut off.
    fn fade_edges(mut self, points: f32) -> Self {
        self.base_mut().decor.fade_edges = points.max(0.0);
        self
    }

    /// Turns the keyboard focus ring off, for widgets that show focus themselves.
    fn focus_ring(mut self, on: bool) -> Self {
        self.base_mut().decor.focus_ring = on;
        self
    }

    /// Animates changes to the element's size, insets, fill, opacity and transform with `spring`. Insets make an
    /// absolute element slide: a selection marker whose `top` follows the selected row.
    fn transition(mut self, spring: Spring) -> Self {
        self.base_mut().transition = Some(spring);
        self
    }

    /// Animates changes with the theme's usual spring.
    fn animated(self) -> Self {
        self.transition(Spring::SNAPPY)
    }

    /// Springs the element's height to its content's whenever that changes, on the `transition` spring
    /// or a smooth one, clipping what does not fit on the way: a fold that opens or closes, a group
    /// that shrinks to its summary. A child on its way out ([`disappear`](Builder::disappear))
    /// no longer counts, so a fold whose body is keyed and marked `.appear().disappear()` fades it
    /// out while it shuts. A height its content reaches by reflowing to a new width is taken at
    /// once. Use it on the box that changes, not on boxes around it as well.
    fn ease_height(mut self) -> Self {
        let base = self.base_mut();
        base.ease_height = true;
        base.style.overflow = crate::style::Overflow::Hidden;
        self
    }

    /// Fades the element in and lifts it into place when it first shows up, with the `transition`
    /// spring or a smooth one. Key it by what it shows, a page or a row, so that new content appears
    /// afresh instead of updating the old element in place.
    fn appear(mut self) -> Self {
        self.base_mut().appear = true;
        self
    }

    /// [`appear`](Builder::appear), moving in from a little to its left instead of rising from below,
    /// and leaving the same way: for a flyout that opens beside what opened it.
    fn appear_beside(self) -> Self {
        self.appear_from(vui_core::Edge::Left)
    }

    /// [`appear`](Builder::appear), coming in from a little way off on the `edge` side and leaving
    /// the same way. Point it at what opened the element: a menu under its button comes down from
    /// `Edge::Top`, so it grows out of the button instead of rising towards it.
    fn appear_from(mut self, edge: vui_core::Edge) -> Self {
        let base = self.base_mut();
        base.appear = true;
        base.appear_from = edge;
        self
    }

    /// Fades the element out and lets it sink a little when it leaves the view, before it is
    /// removed: the pair of [`appear`](Builder::appear). Only keyed elements can leave this way,
    /// since the key is what tells the element that left from one that changed. While it fades it
    /// keeps its place, takes no input or focus, and is hidden from assistive technology. If it comes
    /// back before it has gone, it fades back in.
    fn disappear(mut self) -> Self {
        self.base_mut().disappear = true;
        self
    }

    /// Hangs the element on one side of its box, as a panel on a side of the window: when the view
    /// adds it to a box already on screen it slides in across `edge` on [`Spring::ELASTIC`], a little
    /// past its place and back, and when it leaves it slides out across it on
    /// [`Spring::ELASTIC_AWAY`] before it is removed. Built along with its box (the first view, a new
    /// screen), it is simply there.
    /// It bends with its own motion ([`vui_core::elastic`]): its far side flexes as it moves, it
    /// stretches from `edge` rather than come loose past its place, and it is cut at `edge`, going as
    /// if under it. Only keyed elements can leave this way, as with [`disappear`](Builder::disappear);
    /// while leaving it takes no input or focus. Something growing beside it on `Spring::ELASTIC`, the
    /// room it is given, keeps pace with it, its edge on the panel's far side.
    ///
    /// ```
    /// use vui_runtime::{Builder, Styled, div};
    /// use vui_core::Edge;
    ///
    /// let drawer = div::<()>().key("ai").width(360.0).fill_height().elastic(Edge::Right);
    /// ```
    fn elastic(mut self, edge: vui_core::Edge) -> Self {
        self.base_mut().elastic = Some(edge);
        self
    }

    /// Glides to where layout puts it, as a window glides into its new tile: when the view changes
    /// and the element is laid out somewhere else, it is drawn from where it was and springs there
    /// on [`Spring::TILE`], moving and resizing, with what is inside laid out at the size it is drawn
    /// at on the way. Its neighbours take their new places at once, so they glide too if they are
    /// marked. It goes by its key; [`glide_as`](Builder::glide_as) names it otherwise.
    ///
    /// Only a new view starts a glide. Moving with the window as it resizes, with the pointer while a
    /// press is held (a splitter dragged), or with a size that is itself springing, it is drawn where
    /// it is laid out. It is hit where it is drawn, and [`on_layout`](Builder::on_layout) hears
    /// where it is laid out. An element that glides inside another that glides moves with it.
    ///
    /// An element marked to glide that shows up afresh, while others that glide were already on
    /// screen, pops in: it grows from a little smaller as it fades in.
    fn glide(mut self) -> Self {
        self.base_mut().glide = Some(Vec::new());
        self
    }

    /// Glides by `names` (see [`glide`](Builder::glide)): it starts from where an element was last
    /// drawn under any of them, the nearest if there are several, so an element that the next view
    /// builds somewhere else (another parent, another key) still glides from where it was. A card
    /// that holds several panels goes by all their names: whichever of them was drawn alone before
    /// it was joined, the card glides from the nearest.
    fn glide_as<K: Into<Key>>(mut self, names: impl IntoIterator<Item = K>) -> Self {
        self.base_mut().glide = Some(names.into_iter().map(Into::into).collect());
        self
    }

    /// Sent when the element is clicked: pressed and released while over it.
    fn on_click(self, message: M) -> Self
    where
        M: Clone,
    {
        self.on_click_at(move |_| message.clone())
    }

    fn on_click_with(self, f: impl Fn() -> M + 'static) -> Self {
        self.on_click_at(move |_| f())
    }

    fn on_click_at(mut self, f: impl Fn(&Click) -> M + 'static) -> Self {
        self.base_mut().input.click = Some(Box::new(f));
        self
    }

    /// Sent the moment the primary button goes down on the element.
    fn on_press(self, message: M) -> Self
    where
        M: Clone,
    {
        self.on_press_at(move |_| message.clone())
    }

    fn on_press_at(mut self, f: impl Fn(&Click) -> M + 'static) -> Self {
        self.base_mut().input.press = Some(Box::new(f));
        self
    }

    /// Sent when the primary button goes down on the element or anything inside it, whatever that
    /// press goes on to do: how a pane knows it was the last one used. It takes nothing from the
    /// press, and sends even where no handler answers it.
    fn on_press_within(mut self, message: M) -> Self
    where
        M: Clone,
    {
        self.base_mut().input.within = Some(Box::new(move || message.clone()));
        self
    }

    /// Sent after the second click of a double click. The first click still sends `on_click`.
    fn on_double_click(self, message: M) -> Self
    where
        M: Clone,
    {
        self.on_double_click_at(move |_| message.clone())
    }

    fn on_double_click_at(mut self, f: impl Fn(&Click) -> M + 'static) -> Self {
        self.base_mut().input.double_click = Some(Box::new(f));
        self
    }

    /// Sent on a right click or control-click: where a context menu opens.
    fn on_secondary(mut self, f: impl Fn(&Click) -> M + 'static) -> Self {
        self.base_mut().input.secondary = Some(Box::new(f));
        self
    }

    /// Sent when the pointer enters (`true`) or leaves (`false`) the element or anything inside it.
    fn on_hover(mut self, f: impl Fn(bool) -> M + 'static) -> Self {
        self.base_mut().input.hover = Some(Box::new(f));
        self
    }

    /// Sent with the element's border box, in window coordinates, after a layout that puts it
    /// somewhere new (a window resized, a sibling grown), and once when the handler is first given.
    /// For a view that must know where something was drawn: a drop target that needs its
    /// neighbours' places, an overlay pinned beside it. Give it only while the answer is needed,
    /// since every report is a message, and so an update.
    fn on_layout(mut self, f: impl Fn(Rect) -> M + 'static) -> Self {
        self.base_mut().input.layout = Some(Box::new(f));
        self
    }

    /// Sees key presses that reach the element, from itself or anything focused inside it. Return
    /// `None` to let the key carry on to the next handler.
    fn on_key(mut self, f: impl Fn(&KeyEvent) -> Option<M> + 'static) -> Self {
        self.base_mut().input.key = Some(Box::new(f));
        self
    }

    /// Accepts files dropped on the element.
    fn on_drop(mut self, f: impl Fn(Vec<PathBuf>) -> M + 'static) -> Self {
        self.base_mut().input.drop = Some(Box::new(f));
        self
    }

    /// Sends `message` when a press lands outside the element, or Escape is pressed and nothing
    /// focused answers it: how menus, popovers and dialogs close. The press that dismisses goes no
    /// further. With several open, Escape closes the topmost first.
    fn on_dismiss(mut self, message: M) -> Self
    where
        M: Clone,
    {
        self.base_mut().input.dismiss = Some(Box::new(move || message.clone()));
        self
    }

    /// A short line shown under the element after the pointer rests on it for a moment, and read out
    /// as its description: what an icon button does, the full text of something cut short.
    fn tooltip(mut self, text: impl Into<String>) -> Self {
        let text = text.into();
        let base = self.base_mut();
        if base.a11y.description.is_none() {
            base.a11y.description = Some(text.clone());
        }
        base.input.tooltip = Some(text);
        self
    }

    /// Shows the [`tooltip`](Builder::tooltip) beside the element, to its right and centred on it
    /// (to its left where the window has no room), instead of under it: for the buttons of a rail
    /// or sidebar, whose tip would otherwise cover the next button.
    fn tooltip_beside(mut self) -> Self {
        self.base_mut().input.tooltip_beside = true;
        self
    }

    /// Takes keyboard focus when the element first appears: the field of a dialog, a menu's first item.
    fn autofocus(mut self) -> Self {
        self.base_mut().input.autofocus = true;
        self
    }

    /// Immediately reveals the element in enclosing scroll views when this flag becomes true.
    /// A visible element stays in view when its scroll viewport shrinks. Scrolling away is
    /// respected. Keyboard focus stays where it is.
    fn reveal_on_show(mut self, on: bool) -> Self {
        self.base_mut().input.reveal_on_show = on;
        self
    }

    /// Keeps Tab going round the focusable elements inside this one while it shows, and moves focus
    /// into it when it appears: a dialog.
    fn trap_focus(mut self) -> Self {
        self.base_mut().input.trap_focus = true;
        self
    }

    /// Makes the element focusable by Tab and by click, or not focusable at all.
    fn focusable(self, on: bool) -> Self {
        self.focus_mode(if on { Focus::Click } else { Focus::Never })
    }

    fn focus_mode(mut self, focus: Focus) -> Self {
        self.base_mut().input.focus = Some(focus);
        self
    }

    /// Makes the element a focus group: Tab visits it once, and the arrow keys move between the
    /// focusable elements inside it.
    fn focus_group(mut self, group: FocusGroup) -> Self {
        self.base_mut().input.group = Some(group);
        self
    }

    /// Inside a focus group, the item Tab lands on when focus comes into the group: the selected radio
    /// button, the current page. Without one, Tab returns to the item that had focus last.
    fn tab_default(mut self, on: bool) -> Self {
        self.base_mut().input.tab_default = on;
        self
    }

    /// The pointer shape over the element.
    fn cursor(mut self, cursor: CursorIcon) -> Self {
        self.base_mut().input.cursor = Some(cursor);
        self
    }

    /// Dims the element and stops it, and everything inside it, from taking part in input.
    fn disabled(mut self, disabled: bool) -> Self {
        self.base_mut().input.disabled = disabled;
        self
    }

    /// Leaves this subtree painted while excluding it from input and accessibility.
    fn inert(mut self, inert: bool) -> Self {
        self.base_mut().input.inert = inert;
        self
    }

    /// `false` makes the element see through to what is behind it; its children still get input.
    fn pointer_events(mut self, on: bool) -> Self {
        self.base_mut().input.pointer_events = on;
        self
    }

    /// Dragging the element moves the window, as a title bar does, unless the press lands on something
    /// inside it that takes clicks or focus. For the empty canvas around a window's content.
    fn window_drag(mut self, on: bool) -> Self {
        self.base_mut().input.window_drag = on;
        self
    }

    /// Restyles the element while the window's width is in `when`: a [`Breakpoint`](crate::Breakpoint)
    /// or a [`Width`] range. `f` is given the style so far, and only the properties it changes are
    /// kept, so `.when(Breakpoint::Wide, |s| s.margin_x(pct(15.0)))` changes the side margins on a
    /// wide window and nothing else. The UI follows the window as it is resized.
    fn when(mut self, when: impl Into<Width>, f: impl FnOnce(Restyle) -> Restyle) -> Self {
        let base = self.base_mut();
        crate::responsive::record(&mut base.rules, &base.style, when.into(), f);
        self
    }

    /// Restyles the element while the width it is laid out in (its parent's content box) is in
    /// `when`: a container query. A component restyled this way fits wherever it is put, in a wide
    /// main pane or a narrow sidebar, whatever the window's width. The rules are matched after
    /// layout and the tree is laid out again in the same frame when one starts or stops matching.
    fn when_container(mut self, when: impl Into<Width>, f: impl FnOnce(Restyle) -> Restyle) -> Self {
        let base = self.base_mut();
        crate::responsive::record_container(&mut base.rules, &base.style, when.into(), f);
        self
    }

    /// What the element is, to assistive technology.
    fn role(mut self, role: Role) -> Self {
        self.base_mut().a11y.role = Some(role);
        self
    }

    /// The name assistive technology reads out, when the visible text is not enough.
    fn name(mut self, name: impl Into<String>) -> Self {
        self.base_mut().a11y.label = Some(name.into());
        self
    }

    /// A name for an element that has none yet: `name` called later or earlier still wins. Widgets
    /// that sit beside a visible label use it to name the control after that label.
    fn default_name(mut self, name: impl Into<String>) -> Self {
        self.base_mut().a11y.label.get_or_insert_with(|| name.into());
        self
    }

    fn describe(mut self, description: impl Into<String>) -> Self {
        self.base_mut().a11y.description = Some(description.into());
        self
    }

    /// Leaves the element and what is inside it out of the accessibility tree.
    fn a11y_hidden(mut self, hidden: bool) -> Self {
        self.base_mut().a11y.hidden = hidden;
        self
    }
}

impl<M: 'static> Styled for Element<M> {
    fn style_mut(&mut self) -> &mut Style {
        &mut self.base.style
    }
}

impl<M: 'static> Builder<M> for Element<M> {
    fn base_mut(&mut self) -> &mut Base<M> {
        &mut self.base
    }
}

impl<M: 'static> Parent<M> for Element<M> {
    fn child_list(&mut self) -> &mut Vec<Element<M>> {
        &mut self.children
    }
}

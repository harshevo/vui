//! Building a field: `text_field`, `text_area`, `search_field` and `password_field`, and the
//! methods that configure them.

use super::*;

/// A text field, single line or several.
pub struct TextField<M: 'static> {
    pub(crate) base: Base<M>,
    pub(crate) widget: TextFieldWidget<M>,
}

impl<M: 'static> TextField<M> {
    #[cfg_attr(debug_assertions, track_caller)]
    fn new(value: impl Into<String>, spec: Spec) -> TextField<M> {
        let field = TextField {
            base: Base::new(),
            widget: TextFieldWidget { value: value.into(), placeholder: String::new(), on_change: None, on_submit: None, on_paste_image: None, marks: Vec::new(), spec },
        };
        // The field shows its own focus, so the runtime's ring stays off.
        field.bg(Tone::Field).rounded(Radius::Control).focus_ring(false)
    }

    /// Hint shown while the field is empty. It also names the field for assistive technology unless
    /// the element has a name of its own.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.widget.placeholder = text.into();
        self
    }

    /// Sent with the whole new text after every edit. Without it the field edits freely and takes the
    /// value only at the start.
    pub fn on_change(mut self, f: impl Fn(String) -> M + 'static) -> Self {
        self.widget.on_change = Some(Rc::new(f));
        self
    }

    /// Sent with the text when Return is pressed in a single line, or Command-Return in several.
    pub fn on_submit(mut self, f: impl Fn(String) -> M + 'static) -> Self {
        self.widget.on_submit = Some(Rc::new(f));
        self
    }

    /// Sent with a picture pasted while the clipboard holds no text, as PNG bytes. Without it, a
    /// picture on the clipboard pastes nothing.
    pub fn on_paste_image(mut self, f: impl Fn(Vec<u8>) -> M + 'static) -> Self {
        self.widget.on_paste_image = Some(Rc::new(f));
        self
    }

    /// Draws stretches of the text in a tone of their own, or underlined: a formula's names, numbers and
    /// operators in different colours with a wavy line under the part that does not parse. `range`s are
    /// byte positions in the text the field shows. Later marks win where they overlap, and a mark that
    /// leaves the text is cut to it. They are ignored for a password and while text is being composed.
    pub fn decorate(mut self, marks: Vec<Decoration>) -> Self {
        self.widget.marks = marks;
        self
    }

    /// Shows bullets for the text and keeps it off the clipboard. One line only.
    pub fn password(mut self) -> Self {
        self.widget.spec.password = true;
        self.widget.spec.multiline = false;
        self
    }

    /// The text can be selected and copied but not changed.
    pub fn read_only(mut self, on: bool) -> Self {
        self.widget.spec.read_only = on;
        self
    }

    pub fn max_chars(mut self, max: usize) -> Self {
        self.widget.spec.max_chars = Some(max);
        self
    }

    /// An icon before the text.
    pub fn leading_icon(mut self, icon: Icon) -> Self {
        self.widget.spec.leading = Some(icon);
        self
    }

    /// A button after the text that empties the field, shown while there is text.
    pub fn clearable(mut self) -> Self {
        self.widget.spec.clearable = true;
        self
    }

    /// How many lines tall a multi-line field is at least.
    pub fn rows(mut self, rows: usize) -> Self {
        self.widget.spec.rows = rows.max(1);
        self
    }

    /// Lets a multi-line field grow with its text up to this many lines, and scroll beyond.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.widget.spec.max_rows = Some(rows.max(1));
        self
    }

    pub fn mono(mut self) -> Self {
        self.widget.spec.mono = true;
        self
    }

    /// The taller field for primary inputs.
    pub fn large(mut self) -> Self {
        self.widget.spec.large = true;
        self
    }

    /// Leaves Up, Down and Enter, and Backspace while the field is empty, to the elements around it,
    /// for a field that steers a list: a combobox, a command palette, a tag input.
    pub fn pass_keys(mut self) -> Self {
        self.widget.spec.pass_keys = true;
        self
    }

    /// Draws no background, outline or focus halo: for a field inside a box that draws its own, such
    /// as a tag input.
    pub fn bare(mut self) -> Self {
        self.widget.spec.bare = true;
        self.bg(Fill::NONE)
    }

    /// Draws nothing at rest: the field's fill comes under the pointer, and the fill with the outline
    /// and halo while it has focus. For a field in a card's header beside quiet icon buttons.
    pub fn quiet(mut self) -> Self {
        self.widget.spec.quiet = true;
        self.bg(Fill::NONE)
    }

    /// The room between the box's edge and the text, at each side (12 by default): a field in a
    /// tight header takes less so its text lines up with the rows below.
    pub fn inset(mut self, x: f32) -> Self {
        self.widget.spec.inset = x.max(0.0);
        self
    }

    /// Selects everything when focus arrives by anything but a click.
    pub fn select_on_focus(mut self) -> Self {
        self.widget.spec.select_on_focus = true;
        self
    }
}

pub(crate) const FIELD: Spec = Spec {
    multiline: false,
    rows: 1,
    max_rows: None,
    password: false,
    read_only: false,
    search: false,
    clearable: false,
    pass_keys: false,
    bare: false,
    quiet: false,
    inset: PAD_X,
    mono: false,
    large: false,
    select_on_focus: false,
    max_chars: None,
    leading: None,
};

/// A single-line field showing `value`.
#[cfg_attr(debug_assertions, track_caller)]
pub fn text_field<M: 'static>(value: impl Into<String>) -> TextField<M> {
    TextField::new(value, FIELD)
}

/// A field for several lines. Three tall until `rows` or `max_rows` say otherwise.
#[cfg_attr(debug_assertions, track_caller)]
pub fn text_area<M: 'static>(value: impl Into<String>) -> TextField<M> {
    TextField::new(value, Spec { multiline: true, rows: 3, ..FIELD })
}

/// A field for finding things: a magnifier, a button that clears it, and the search role.
#[cfg_attr(debug_assertions, track_caller)]
pub fn search_field<M: 'static>(value: impl Into<String>) -> TextField<M> {
    TextField::new(value, Spec { search: true, clearable: true, leading: Some(set::SEARCH), ..FIELD }).placeholder("Search")
}

#[cfg_attr(debug_assertions, track_caller)]
pub fn password_field<M: 'static>(value: impl Into<String>) -> TextField<M> {
    TextField::new(value, Spec { password: true, ..FIELD })
}

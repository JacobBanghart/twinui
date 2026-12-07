//! Checks a parsed screen against its own struct and impl and resolves every name the view
//! uses, so the emitters only ever see a valid tree. Every problem is reported, each at the
//! span that caused it, and all of them at once.

use std::path::Path;

use proc_macro2::Span;
use syn::{FnArg, Ident, ImplItem, ItemImpl, ItemStruct, LitStr, ReturnType, Type};

use crate::ast::{Node, RawScreen, Value};
use crate::attributes::{Attribute, Takes};

/// The types a view can bind to. Each maps to one Swift and one Kotlin type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ValueType {
    String,
    /// `Option<String>`: shown as nothing when None.
    OptString,
    Bool,
    Int,
    Double,
    /// `u32`: a Picker's or a Segmented's chosen index.
    UInt,
    /// `i64`: a DatePicker's moment, in ms since the Unix epoch.
    Long,
    /// `twinui::Date`: a day, in no time zone; days since 1970-01-01 to Kotlin and Swift.
    Date,
    /// `twinui::Time`: a time of day, in no time zone; minutes since midnight to Kotlin and Swift.
    Time,
    StringList,
    /// `Vec<R>` of the screen's record `R` (an index into [`Screen::records`]).
    RecordList(usize),
}

impl ValueType {
    /// Text and a canvas's value can show it.
    pub fn is_shown(self) -> bool {
        matches!(self, ValueType::String | ValueType::OptString) || self.is_formatted()
    }

    /// Rust writes it as text where a view shows it (decision D10c): a number, a day, a time.
    pub fn is_formatted(self) -> bool {
        matches!(self, ValueType::Int | ValueType::Double | ValueType::UInt | ValueType::Long | ValueType::Date | ValueType::Time)
    }

    /// A `Vec` the view lists; the stores get its changes as splices (twinui::list).
    pub fn is_list(self) -> bool {
        matches!(self, ValueType::StringList | ValueType::RecordList(_))
    }

    fn rust_name(self) -> &'static str {
        match self {
            ValueType::String => "String",
            ValueType::OptString => "Option<String>",
            ValueType::Bool => "bool",
            ValueType::Int => "i32",
            ValueType::Double => "f64",
            ValueType::UInt => "u32",
            ValueType::Long => "i64",
            ValueType::Date => "twinui::Date",
            ValueType::Time => "twinui::Time",
            ValueType::StringList => "Vec<String>",
            ValueType::RecordList(_) => "a Vec of records",
        }
    }
}

pub struct Screen {
    pub name: Ident,
    pub item_struct: ItemStruct,
    /// Records a List shows, declared after the state struct.
    pub records: Vec<Record>,
    pub item_impl: Option<ItemImpl>,
    /// Fields the view uses, in the order they are declared.
    pub fields: Vec<Field>,
    /// `&self` methods the view shows, in the order they are declared.
    pub getters: Vec<Getter>,
    /// `&mut self` methods the view calls, in the order they are declared.
    pub actions: Vec<Action>,
    pub canvases: Vec<Canvas>,
    /// The crate has a theme.toml (the proc macro makes cargo watch it).
    pub has_theme: bool,
    /// theme.toml has a `label` text style: the controls' (Material's buttons wear it; the
    /// SwiftUI Buttons are given it).
    pub control_label: bool,
    /// The crate has shared components in src/components.rs (watched the same way).
    pub has_components: bool,
    /// The screen's lifecycle actions (`view(on_enter: …, on_start: …)`).
    pub hooks: Hooks,
    /// Back (the button and the system gesture) calls this instead of leaving the screen.
    pub on_back: Option<Ident>,
    /// The view is `Tabs { … }`: the tab bar's tabs, each the root of a stack of its own (`root`
    /// is then nothing).
    pub tabs: Option<Vec<Tab>>,
    pub root: Element,
    /// The names the view uses, for the editor.
    pub refs: Vec<ViewRef>,
    /// The theme tokens it names, with what each is.
    pub tokens: Vec<TokenDoc>,
    /// The components the screen declares (in the macro's input).
    pub components: Vec<Ident>,
    /// The view's Rust expressions, each a method of the state struct (its getter is in
    /// `getters`): rustc checks them where they're written.
    pub exprs: Vec<proc_macro2::TokenStream>,
    /// The translation catalog's files (twinui.toml and its JSON) the keys were checked
    /// against: cargo rebuilds the screen when they change.
    pub catalog_files: Vec<std::path::PathBuf>,
}

/// One tab of a screen whose view is `Tabs`: the screen at the root of its stack, and how the
/// tab bar shows it.
pub struct Tab {
    pub screen: Ident,
    pub title: TextSource,
    pub icon: Chosen<Symbol>,
    /// Words on the tab's icon; none shows while they're empty or "0".
    pub badge: Option<TextSource>,
}

/// When a screen's actions run, with the same meaning on both platforms (the runtime's
/// TwinLifecycle.kt and TwinLifecycle.swift). They come in order and in pairs: enter, start,
/// resume … pause, stop, exit. Rotation (Android recreating its activity) calls none of them.
#[derive(Default)]
pub struct Hooks {
    /// The screen comes to the top of the navigation stack: pushed, uncovered by a pop, or the
    /// first screen at launch. Not the app coming back to the foreground. Load what it shows.
    pub on_enter: Option<Ident>,
    /// It leaves the top: popped, or covered by another screen.
    pub on_exit: Option<Ident>,
    /// It shows: on top with the app in the foreground (Android's ON_START; iOS: the scene out
    /// of the background). After on_enter, and each time the app comes back.
    pub on_start: Option<Ident>,
    /// It stops showing: covered, popped, or the app in the background.
    pub on_stop: Option<Ident>,
    /// Showing and interactive (Android's ON_RESUME; iOS: the scene active). Also after the
    /// shade, a permission dialog, a link opened: rarely what a screen means.
    pub on_resume: Option<Ident>,
    pub on_pause: Option<Ident>,
    /// Every second between on_start and on_stop (a countdown), the first at the start.
    pub every_second: Option<Ident>,
}

impl Hooks {
    pub const NAMES: [&str; 8] = ["on_enter", "on_exit", "on_start", "on_stop", "on_resume", "on_pause", "every_second", "on_back"];

    pub fn any(&self) -> bool {
        self.on_enter.is_some()
            || self.on_exit.is_some()
            || self.on_start.is_some()
            || self.on_stop.is_some()
            || self.on_resume.is_some()
            || self.on_pause.is_some()
            || self.every_second.is_some()
    }

    /// (the runtime's parameter name, the action), for the emitters.
    pub fn named(&self) -> Vec<(&'static str, &Ident)> {
        [
            ("onEnter", &self.on_enter),
            ("onExit", &self.on_exit),
            ("onStart", &self.on_start),
            ("onStop", &self.on_stop),
            ("onResume", &self.on_resume),
            ("onPause", &self.on_pause),
            ("onTick", &self.every_second),
        ]
        .into_iter()
        .filter_map(|(name, action)| action.as_ref().map(|a| (name, a)))
        .collect()
    }
}

pub struct Record {
    pub name: Ident,
    pub item: ItemStruct,
    pub fields: Vec<(Ident, ValueType)>,
    /// A field of the state holds one (a form, bound as `form.name`): it stays in Rust rather
    /// than being a UniFFI record, and derives Default.
    pub held: bool,
}

pub struct Field {
    /// The exported name: the field's, or `form_name` for `form.name`.
    pub name: Ident,
    pub ty: ValueType,
    /// Bound by an input (TextField, Toggle), so it gets a setter.
    pub writable: bool,
    /// Where it is in the state: `[name]`, or `[form, name]` for a field of a held record.
    pub path: Vec<Ident>,
    /// A list the view reads row expressions of: shown as this method of the state's rows, one
    /// generated record per row (the item's fields and each expression's value), not as the
    /// field itself (decision D10d).
    pub rows: Option<Ident>,
}

pub struct Getter {
    pub name: Ident,
    pub ty: ValueType,
    /// `role == "editor"` in the view: not a method, but this comparison of a String field (by
    /// its path in the state) with a value, made in Rust.
    pub equals: Option<(Vec<Ident>, String)>,
}

pub struct Action {
    pub name: Ident,
    /// Called from a List row with the row's index.
    pub with_index: bool,
    /// `fn …(&mut self, from: u32, to: u32)`: a `for … reorder:` row dropped somewhere else.
    pub moves: bool,
    /// `set(role, "editor")` in the view: not a method, but this value put in a String field
    /// (by its path in the state).
    pub assigns: Option<(Vec<Ident>, String)>,
}

pub struct Canvas {
    pub index: usize,
    /// The WGSL file, relative to the crate's manifest directory.
    pub shader: LitStr,
    /// `&self -> [f32; 4]`: read on every frame, passed to the shader as `twin.user`.
    pub uniforms: Ident,
    /// Whether it draws every frame. Without it, always; with it, only while it's true, and
    /// otherwise once whenever the uniforms or the size change.
    pub animate: Option<Animate>,
}

/// A bool the canvas reads each frame, in Rust: not exported.
pub enum Animate {
    Field(Ident),
    Method(Ident),
}

/// A name the view uses, as written there (its span): the macro emits a use of what it names
/// so the editor can show it, jump to it and rename it (see `rust::view_refs`). Every name is
/// noted whether it resolved or not, in the order the view writes it, so a half-typed name
/// expands to the same shape as a whole one: what completion needs.
pub enum ViewRef {
    /// A field of the state.
    StateField(Ident),
    /// A method of the screen's impl.
    Method(Ident),
    /// A name that's neither (a mistake, or half typed): used as a field, for completion.
    Unknown(Ident),
    /// A field of a record the state holds: `form.name`.
    Field(Ident, Ident),
    /// A field of a row's record: (the record, the field).
    RecordField(Ident, Ident),
    /// An element (or what's written where one goes): `twinui::view::Card`.
    Element(Ident),
    /// One of its attributes: (the element, the attribute).
    Attribute(Ident, Ident),
    /// A theme.toml token, or what's written where one goes.
    Token(TokenKind, Ident),
    /// A component the screen declares.
    Component(Ident),
    /// A component from the crate's `components` module (`crate::components::Name`).
    SharedComponent(Ident),
    /// A view expression, as an editor-only method of the state (see `Checker::editor_expr`).
    Expr(proc_macro2::TokenStream),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Color,
    Length,
    Text,
    /// A theme.toml `[look.name]`.
    Look,
}

/// Something shown as text, with its type (the emitters turn numbers and options into text).
#[derive(Clone, Debug)]
pub enum Binding {
    Field(Ident, ValueType),
    Getter(Ident, ValueType),
    /// A List row's String item.
    Item(Ident),
    /// `note.text`: a field of a List row's record. A row expression's value is one too: a
    /// field of the row record the list is shown as (see [`Field::rows`]).
    ItemField(Ident, Ident, ValueType),
}

#[derive(Clone, Debug)]
pub enum TextSource {
    Literal(String),
    Bound(Binding),
    /// A translation key: `t("ns:key")`.
    Translated(String),
}

#[derive(Clone, Debug)]
pub enum ActionRef {
    Plain(Ident),
    /// `remove(index)`: called with the enclosing List row's index, bound as `index`.
    WithIndex(Ident, Ident),
}

#[derive(Clone, Debug)]
pub enum TextStyle {
    Title,
    Headline,
    Body,
    Caption,
    /// A text style from theme.toml.
    Token(String),
}

#[derive(Clone, Copy, Debug)]
pub enum ButtonStyle {
    Prominent,
    Plain,
    Destructive,
}

/// What an `if`, or a value chosen by one, tests: a bool the store has (a field, a getter, a
/// comparison or an expression's method), or with `field`, that bool field of the row item
/// named `condition` (a row expression's value is one too). `negated`: `!`.
#[derive(Clone, PartialEq, Debug)]
pub struct Test {
    pub condition: Ident,
    pub field: Option<Ident>,
    pub negated: bool,
}

/// An attribute's value: as written, or chosen by the state (`background: if expired { error }
/// else { primary_700 }`); a number may also be a Rust expression's (`size: self.zoom() * 20.0`).
#[derive(Clone, PartialEq, Debug)]
pub enum Chosen<T> {
    Fixed(T),
    If(Test, Box<Chosen<T>>, Box<Chosen<T>>),
    /// A number computed in Rust: the store's f64 getter for it.
    Bound(Ident),
}

impl<T> Chosen<T> {
    /// Every value it can be, as written.
    pub fn values(&self) -> Vec<&T> {
        match self {
            Chosen::Fixed(value) => vec![value],
            Chosen::If(_, then, otherwise) => then.values().into_iter().chain(otherwise.values()).collect(),
            Chosen::Bound(_) => Vec::new(),
        }
    }

    /// What it depends on.
    pub fn tests(&self) -> Vec<&Test> {
        match self {
            Chosen::If(test, then, otherwise) => std::iter::once(test).chain(then.tests()).chain(otherwise.tests()).collect(),
            Chosen::Fixed(_) | Chosen::Bound(_) => Vec::new(),
        }
    }

    /// The value, when it doesn't depend on the state.
    pub fn fixed(&self) -> Option<&T> {
        match self {
            Chosen::Fixed(value) => Some(value),
            _ => None,
        }
    }

    pub fn map<U>(&self, f: &dyn Fn(&T) -> U) -> Chosen<U> {
        match self {
            Chosen::Fixed(value) => Chosen::Fixed(f(value)),
            Chosen::If(test, then, otherwise) => Chosen::If(test.clone(), Box::new(then.map(f)), Box::new(otherwise.map(f))),
            Chosen::Bound(getter) => Chosen::Bound(getter.clone()),
        }
    }
}

/// A number as written, or a [`Num`], for the emitters.
pub trait AsNum {
    fn as_num(&self) -> Num;
}

impl AsNum for f64 {
    fn as_num(&self) -> Num {
        Chosen::Fixed(*self)
    }
}

impl AsNum for Num {
    fn as_num(&self) -> Num {
        self.clone()
    }
}

/// A color: a theme.toml token, or one chosen by the state.
pub type Color = Chosen<String>;
/// A length or another number.
pub type Num = Chosen<f64>;

/// An Icon's symbol: its SF Symbols name and the Material icon Android shows for it.
#[derive(Clone, PartialEq, Debug)]
pub struct Symbol {
    pub name: String,
    pub material: &'static str,
}

/// The space on an element's four sides: `margin*` or `padding*`, as written, the most specific
/// name winning (`padding_top` over `padding_y` over `padding`).
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Edges {
    pub top: Option<Num>,
    pub bottom: Option<Num>,
    pub start: Option<Num>,
    pub end: Option<Num>,
}

impl Edges {
    /// Every side the same length.
    pub fn all(length: Num) -> Edges {
        Edges { top: Some(length.clone()), bottom: Some(length.clone()), start: Some(length.clone()), end: Some(length) }
    }

    /// No space on any side, whatever the state.
    pub fn is_zero(&self) -> bool {
        [&self.top, &self.bottom, &self.start, &self.end].into_iter().flatten().all(|n| n.fixed().is_some_and(|n| *n == 0.0))
    }

    /// (top, bottom, start, end), a side of no length as none.
    pub fn sides(&self) -> [Option<&Num>; 4] {
        [&self.top, &self.bottom, &self.start, &self.end].map(|side| side.as_ref().filter(|n| n.fixed() != Some(&0.0)))
    }
}

/// The shared attributes: one box model on every element, written once per emitter (decision
/// D9a). From the outside in: margin, size, shadow, clip, background, border (with one `radius`
/// for them all), padding, content.
#[derive(Clone, Default)]
pub struct Modifiers {
    /// A test ID (Compose testTag, iOS accessibilityIdentifier): a literal, or a String bound
    /// per row (`id: contact.name_id`).
    pub id: Option<TextSource>,
    pub margin: Edges,
    /// It takes the space it's given: across a Column or a Box, a share of what's free in a Row
    /// (decision D9d: it says so, or it's what it means, or it keeps its natural size).
    pub fill: bool,
    /// It said `fill: false`: a screen's root Column, the screen otherwise, keeps its natural size.
    pub hug: bool,
    /// A fixed square, its content centered.
    pub frame: Option<Num>,
    pub width: Option<Num>,
    pub height: Option<Num>,
    pub min_width: Option<Num>,
    /// At least this tall: a text area, which grows from it.
    pub min_height: Option<Num>,
    /// Elevation in points.
    pub shadow: Option<Num>,
    pub radius: Option<Num>,
    pub background: Option<Color>,
    /// That much of the width filled with this color from the leading edge, behind the content.
    pub progress: Option<(Ident, Color)>,
    pub border: Option<Color>,
    pub border_width: Option<Num>,
    /// The border in 6-point dashes, 6 apart.
    pub dashed: bool,
    /// Tappable only while this bool is true; dimmed to half otherwise.
    pub enabled: Option<Ident>,
    /// Dimmed to half while this is true, but still tappable (a tap can say what's missing).
    pub dimmed: Option<Ident>,
    /// Always drawn at this opacity (0 to 1).
    pub opacity: Option<Num>,
    /// Tappable as a whole, and read as one element.
    pub action: Option<ActionRef>,
    /// What TalkBack, VoiceOver and UI tests read for it, instead of its children's words.
    pub label: Option<TextSource>,
    /// What it's at, read after its words (Compose's state description, SwiftUI's value).
    pub value: Option<TextSource>,
    /// Actions screen readers offer by name: (what they're called, what they do).
    pub actions: Vec<(TextSource, ActionRef)>,
    /// Read as a heading.
    pub heading: bool,
    /// A checkbox, checked while this is true: its action toggles it.
    pub checked: Option<Test>,
    pub padding: Edges,
}

impl Modifiers {
    /// Whether it says nothing at all. Every field by name, so a new one doesn't compile until
    /// it's here.
    fn is_empty(&self) -> bool {
        let Modifiers { id, margin, fill, hug, frame, width, height, min_width, min_height, shadow, radius, background, progress, border, border_width, dashed, enabled, dimmed, opacity, action, label, value, actions, heading, checked, padding } = self;
        id.is_none()
            && !fill
            && !hug
            && *margin == Edges::default()
            && frame.is_none()
            && width.is_none()
            && height.is_none()
            && min_width.is_none()
            && min_height.is_none()
            && shadow.is_none()
            && radius.is_none()
            && background.is_none()
            && progress.is_none()
            && border.is_none()
            && border_width.is_none()
            && !dashed
            && enabled.is_none()
            && dimmed.is_none()
            && opacity.is_none()
            && action.is_none()
            && label.is_none()
            && value.is_none()
            && actions.is_empty()
            && !heading
            && checked.is_none()
            && *padding == Edges::default()
    }
}

/// A color no theme role gives: the platform's own, where the app has none.
pub const PLATFORM_SURFACE: &str = "__platform_surface";
pub const PLATFORM_EDGE: &str = "__platform_edge";
pub const PLATFORM_ACCENT: &str = "__platform_accent";

pub enum Element {
    /// `center`: the children centered across.
    Column { gap: Num, center: bool, children: Vec<Element> },
    /// With `center`, the children keep their natural widths and sit in the middle.
    /// `center`: the children centered across the row; `top`: lined up at the top, not the middle.
    /// `stacks`: a column when the children don't fit side by side.
    Row { gap: Num, center: bool, top: bool, stacks: bool, children: Vec<Element> },
    /// Children layered on each other (a badge over a picture), each at its natural size and
    /// placed by `align`; as big as the largest, or its own `frame:`. Without children, a shape:
    /// a dot, a knob.
    Box { align: BoxAlign, children: Vec<Element> },
    /// The app's own modal: its children on a dimmed window over the screen while `shown` is
    /// true; back (or a tap outside) calls `on_dismiss`.
    /// `scrim`: a theme color dimming the screen (the platform's own dimming without it);
    /// `max_width`: the most the content takes; `margin`: at least this much on each side;
    /// `dismiss_outside: false`: a tap outside does nothing (only back, or the content's own buttons).
    /// `sheet`: anchored to the bottom, dragged down to dismiss.
    Modal { shown: Ident, on_dismiss: Option<ActionRef>, scrim: Option<Color>, max_width: Option<Num>, margin: Edges, dismiss_outside: bool, sheet: bool, children: Vec<Element> },
    /// A bar filled to `value` (an f64 field or method, 0 to 1) of its width: a progress bar.
    Progress { value: Ident, color: Option<Color>, track: Option<Color> },
    /// Children in rows that wrap (chips), each at its natural size.
    Flow { gap: Num, children: Vec<Element> },
    /// `color`: its own, or what it gets where it sits (the checker's content color).
    /// `runs`: what it says when it says it in runs (`Text { Span(…) … }`), `source` empty.
    Text { source: TextSource, style: TextStyle, color: Option<Color>, options: TextOptions, runs: Vec<Run> },
    /// A run of a Text's words with a look of its own: only in a Text's block, where it's made a
    /// [`Run`].
    Span(Run),
    /// `if cond { … } else { … }` on a bool field or `&self -> bool` method, a row item's bool
    /// field, a comparison or a Rust expression.
    If { test: Test, then: Vec<Element>, otherwise: Vec<Element> },
    /// `for item in items { … }`: the children once per item, laid out by the parent (not lazy;
    /// for long lists use List).
    /// `reorder`: long-press a row and drag it; the action gets (from, to) when it's dropped.
    For { field: Ident, item: Ident, index: Option<Ident>, reorder: Option<Ident>, children: Vec<Element> },
    /// A symbol by its SF Symbols name; Android shows the mapped Material icon.
    /// With `bound`, the name comes from data at runtime (a row's icon); Android then looks it up
    /// among every mapped icon. Otherwise `symbol` is as written, or chosen by the state
    /// (`Icon(if open { "chevron.up" } else { "chevron.down" })`).
    Icon { symbol: Chosen<Symbol>, bound: Option<Binding>, size: Num, color: Option<Color>, label: Option<TextSource> },
    /// An element in its box model. An element that writes none of it isn't in one.
    Styled { style: Box<Modifiers>, inner: Box<Element> },
    /// With a `look`, drawn the app's way (its colors, border, radius, height); without, the
    /// platform's own outlined field.
    TextField { field: Ident, placeholder: TextSource, on_submit: Option<ActionRef>, look: Option<FieldLook> },
    Button { title: TextSource, action: ActionRef, style: ButtonStyle, label: Option<TextSource> },
    Toggle { title: TextSource, field: Ident },
    /// A Picker, Segmented, Slider or DatePicker.
    Input(Box<Input>),
    /// A vertically scrolling column; its padding is around the content, inside the scroll.
    /// `scrolled`: a bool field, true while the content is scrolled past its top (by more than
    /// 10 points; Android: pixels).
    Scroll { gap: Num, center: bool, scrolled: Option<Ident>, children: Vec<Element> },
    /// Rows for each item; the header scrolls with them, laid out as a column.
    List {
        field: Ident,
        item: Ident,
        index: Option<Ident>,
        header: Vec<Element>,
        header_gap: Num,
        /// Tapping a row calls this action with the row's index.
        on_select: Option<Ident>,
        /// `key: id`: a String or i32 field of the record that names each row for good (Compose
        /// `items(key =)`, SwiftUI `ForEach(id:)`); without it, rows are known by position.
        key: Option<Ident>,
        children: Vec<Element>,
    },
    Canvas { index: usize, label: String, value: Option<Binding> },
    /// `Native("Sparkline", values: points, on_tap: open)`: a view the app writes itself, a
    /// @Composable in its crate's android/kotlin/ and a SwiftUI View in its ios/, for what no
    /// element does. Each argument is passed by its name (camelCased), in the order written.
    Native { name: String, args: Vec<(Ident, NativeArg)> },
    Spacer,
    /// A fixed gap: its height in a column, its width in a row.
    Gap(Num),
    /// A hairline rule across a column (down a row); the platform's color without `color:`.
    Divider { color: Option<Color>, thickness: Num },
    /// A picture from the app crate's assets/ directory, or from the web.
    Image { source: Picture, label: Option<TextSource>, size: Num, shape: Shape },
    /// A picture from a file (a path or a file:// URI) named by a String: a photo the user
    /// took. Nothing shows while it's empty or doesn't load.
    Photo { source: Binding, label: Option<TextSource>, size: Num, shape: Shape },
    /// A use of a component that takes children: a call to a @Composable / View of its own,
    /// written once for every use alike (see [`Use`]).
    Use(Box<Use>),
    /// In a [`Use`]'s body: where its `index`th slot's children go.
    Slot(usize),
}

/// A component with children, as one function: its body with the parameters that differ from
/// use to use as the function's parameters (each a [`PARAM`]-named binding, action or bool in
/// `body`), and the children as content lambdas (Compose) / `@ViewBuilder` closures (SwiftUI).
/// Every use with the same `key` has the same body: the emitters write it once per screen.
pub struct Use {
    /// The component's name.
    pub component: Ident,
    /// What makes two uses the same function: the component, the values written into its body
    /// (theme tokens, numbers, icon names…), which slots are filled.
    pub key: String,
    /// The function's parameters, in the component's order.
    pub params: Vec<(Ident, ParamKind)>,
    /// What this use passes for each.
    pub args: Vec<Arg>,
    /// The filled slots (`children`, or a named one), in the component's order, with what this
    /// use puts in each: checked where the use is, so they read the screen's names and rows.
    pub slots: Vec<(Ident, Vec<Element>)>,
    pub body: Element,
}

/// What a component's parameter is, as a function's parameter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParamKind {
    /// Words shown (Text, a label): a String.
    Text,
    /// A test ID: a String.
    Id,
    /// A tap's action: a callback.
    Action,
    /// What an `if` or a Modal's `shown:` reads: a bool.
    Bool,
    /// An Icon's symbol: its SF Symbols name (Compose: the mapped ImageVector).
    Icon,
}

/// What a use passes a component's parameter, checked where the use is.
#[derive(Clone, Debug)]
pub enum Arg {
    Text(TextSource),
    Action(ActionRef),
    /// As an `if` reads it: a bool field or method; with `field`, that bool field of the row
    /// item named `condition`.
    Bool { condition: Ident, field: Option<Ident> },
    /// An SF Symbols name, and the Material icon Compose shows for it.
    Icon { name: String, material: &'static str },
}

/// The name a component's parameter goes by in a [`Use`]'s body (as a binding's field, an
/// action, an `if`'s condition): `__twinui_param_title` for `title`.
pub const PARAM: &str = "__twinui_param_";

/// Whether a binding is a component's parameter (in a [`Use`]'s body).
fn is_param(binding: &Binding) -> bool {
    matches!(binding, Binding::Field(name, _) if param_name(name).is_some())
}

/// The parameter `name` stands for in a [`Use`]'s body, if it's one: `title`.
pub fn param_name(name: &Ident) -> Option<String> {
    name.to_string().strip_prefix(PARAM).map(str::to_string)
}

thread_local! {
    static INLINE_COMPONENTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// For tests: every component use written in place (as before components had functions), so a
/// screen moved to components can be compared with what it was.
#[doc(hidden)]
pub fn inline_components(inline: bool) {
    INLINE_COMPONENTS.with(|c| c.set(inline));
}

/// A slot's place while a component's body is checked as a function.
const SLOT: &str = "__twinui_slot_";

/// Among what theme.toml gave an element: its `fill: true` is twinui's `card` look's.
const CARD_FILL: &str = "__twinui_card_fill";

/// A use's child in its component's body: `__twinui_fill_<components being expanded>_<rows>`
/// at the use, around the child.
const FILL: &str = "__twinui_fill_";

impl Binding {
    /// The type of what it binds (a String row's item is a String).
    pub fn ty(&self) -> ValueType {
        match self {
            Binding::Field(_, ty) | Binding::Getter(_, ty) | Binding::ItemField(_, _, ty) => *ty,
            Binding::Item(_) => ValueType::String,
        }
    }
}

/// What a Native view is passed for one argument.
#[derive(Clone, Debug)]
pub enum NativeArg {
    /// A field, a `&self` method or a row's item (or its record's field), of any type a view
    /// binds: its value, passed again whenever it changes.
    Value(Binding),
    /// `bind(field)`: the value and a way to change it (Compose: `name` and `onNameChange`;
    /// SwiftUI: a `Binding`).
    Bind(Ident, ValueType),
    /// An action: a callback (`() -> Unit`; with a row's index, the index bound in).
    Action(ActionRef),
    Str(String),
    Number(f64),
}

/// A TextField drawn the app's way (its box is its [`Modifiers`]).
#[derive(Clone)]
pub struct FieldLook {
    /// A text style from theme.toml, for the text and the placeholder.
    pub style: Option<String>,
    /// Colors from theme.toml.
    pub color: Option<Color>,
    pub placeholder_color: Option<Color>,
    /// `words` or `sentences`: the keyboard's capitalization.
    pub capitalize: Option<String>,
    /// `number`, `phone` or `email`: the keyboard.
    pub keyboard: Option<String>,
    /// Called after every change (to reformat what was typed).
    pub on_change: Option<ActionRef>,
    /// More than one: a text area that grows.
    pub lines: Num,
}

/// A platform control that edits a field of the state, as a Toggle does: Picker, Segmented,
/// Slider, DatePicker.
#[derive(Clone, Debug)]
pub struct Input {
    pub control: Control,
    /// The field it shows and sets, by its exported name.
    pub field: Ident,
    /// What it's read as: a Picker's and a DatePicker's title, which they show; a Segmented's
    /// and a Slider's `label:`, which only screen readers read.
    pub label: TextSource,
    /// `enabled:`: a bool's getter. It can be changed only while that's true.
    pub enabled: Option<Ident>,
    /// `color:`: its accent (Material's primary, iOS's tint); the theme's `primary` without it.
    pub color: Option<Color>,
}

#[derive(Clone, Debug)]
pub enum Control {
    /// One of the options, from a menu (Material's exposed dropdown, SwiftUI's `.menu`
    /// Picker); the field is a u32, the index of the one chosen.
    Picker(Options),
    /// One of the options, from a row of segments (Material's SegmentedButton, SwiftUI's
    /// `.segmented` Picker); the field is a u32 index.
    Segmented(Options),
    /// An f64 from `min` to `max`, in `step`s from `min` or to any value. `value`: what screen
    /// readers read as its value (by default the number, as Rust writes it).
    Slider { min: Num, max: Num, step: Option<Num>, value: TextSource },
    /// A day, a time of day or a moment, by the field's type.
    DatePicker(Pick),
}

#[derive(Clone, Debug)]
pub enum Options {
    /// Written in the view: `options: ["Small", t("sizes:large")]`.
    Listed(Vec<TextSource>),
    /// A `Vec<String>` field or `&self` method's getter.
    Bound(Ident),
}

/// What a DatePicker picks: what its field's type is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pick {
    /// `twinui::Date`: a day, in no time zone.
    Date,
    /// `twinui::Time`: a time of day, to the minute, in no time zone.
    Time,
    /// `i64`: ms since the Unix epoch, shown and picked as a day and a time in the phone's
    /// time zone (`zone: local`) or UTC (`zone: utc`).
    Moment { utc: bool },
}

/// Where a Box places its children.
#[derive(Clone, Copy, Debug)]
pub enum BoxAlign {
    Center,
    TopStart,
    TopEnd,
    BottomStart,
    BottomEnd,
}

/// Where an Image's picture comes from.
#[derive(Clone, Debug)]
pub enum Picture {
    /// The app crate's assets/, bundled.
    Asset(Asset),
    /// The web: a String holding an https: address, and what shows while it loads (or while the
    /// String is empty) and when it doesn't.
    Url { url: Binding, placeholder: Option<Stand>, failure: Option<Stand> },
}

/// What an Image(url:) shows in the picture's place.
#[derive(Clone, Debug)]
pub enum Stand {
    Asset(Asset),
    /// At half the Image's size, centered; `color` as an Icon's that names none.
    Icon { symbol: Symbol, color: Option<Color> },
}

/// A file in the app crate's assets/, bundled into both apps under `resource`.
#[derive(Clone, Debug)]
pub struct Asset {
    pub file: String,
    /// `twin_asset_<stem>`: an Android drawable and an iOS image set.
    pub resource: String,
}

#[derive(Clone, Default, Debug)]
pub struct TextOptions {
    pub weight: Option<Chosen<Weight>>,
    pub upper: bool,
    /// At most this many lines, ending in an ellipsis.
    pub lines: Option<Num>,
    /// Extra space between letters, in points.
    pub tracking: Option<Num>,
    /// Centered across the available width.
    pub center: bool,
    pub italic: bool,
    /// Struck through (a done step).
    pub strike: bool,
}

/// A piece of a Text's words with its own look, or the `for` and `if` around pieces: the Text
/// is one paragraph that wraps and is read as one (Compose's AnnotatedString, SwiftUI's Texts
/// joined).
#[derive(Clone, Debug)]
pub enum Run {
    /// `background`: behind the words only, as a highlighter's.
    Span { source: TextSource, color: Option<Color>, background: Option<Color>, weight: Option<Chosen<Weight>>, italic: bool, strike: bool },
    If { test: Test, then: Vec<Run>, otherwise: Vec<Run> },
    For { field: Ident, item: Ident, index: Option<Ident>, runs: Vec<Run> },
}

impl Run {
    /// Each `item` of a String list's rows as `item.value` (see [`Element::rows_of_strings`]).
    fn rows_of_strings(&mut self, lists: &[Ident], items: &[Ident]) {
        match self {
            Run::Span { source: TextSource::Bound(binding), .. } => {
                if let Binding::Item(item) = binding {
                    if items.last() == Some(item) {
                        let item = item.clone();
                        *binding = Binding::ItemField(item, Ident::new("value", Span::call_site()), ValueType::String);
                    }
                }
            }
            Run::Span { .. } => {}
            Run::If { then, otherwise, .. } => then.iter_mut().chain(otherwise).for_each(|r| r.rows_of_strings(lists, items)),
            Run::For { field, item, runs, .. } => {
                let mut inner = items.to_vec();
                if lists.contains(field) {
                    inner.push(item.clone());
                } else {
                    inner.retain(|i| i != item);
                }
                runs.iter_mut().for_each(|r| r.rows_of_strings(lists, &inner));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weight {
    Regular,
    Medium,
    Semibold,
    Bold,
}

impl Weight {
    /// `weight:`'s keyword (the table has checked it).
    fn of(word: &str) -> Weight {
        match word {
            "medium" => Weight::Medium,
            "semibold" => Weight::Semibold,
            "bold" => Weight::Bold,
            _ => Weight::Regular,
        }
    }
}

impl Element {
    /// The element itself, without its test ID.
    pub fn untagged(&self) -> &Element {
        match self {
            Element::Styled { inner, .. } => inner.untagged(),
            // What a component with children is laid out as: its body's root.
            Element::Use(used) => used.body.untagged(),
            other => other,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Square,
    Rounded,
    Circle,
}

impl Element {
    /// This element with a test ID, unless it has one: what's in an `if` or a `for` has it, and a
    /// use of a component has it on the root of its body.
    fn tagged(self, id: &TextSource) -> Element {
        let each = |children: Vec<Element>| children.into_iter().map(|child| child.tagged(id)).collect();
        match self {
            Element::Styled { mut style, inner } => {
                style.id = style.id.or(Some(id.clone()));
                Element::Styled { style, inner }
            }
            Element::If { test, then, otherwise } => Element::If { test, then: each(then), otherwise: each(otherwise) },
            Element::For { field, item, index, reorder, children } => Element::For { field, item, index, reorder, children: each(children) },
            Element::Use(mut used) => {
                if let TextSource::Literal(id) = id {
                    used.key.push_str(&format!(" id {id:?}"));
                }
                used.body = std::mem::replace(&mut used.body, Element::Spacer).tagged(id);
                Element::Use(used)
            }
            other => Element::Styled { style: Box::new(Modifiers { id: Some(id.clone()), ..Modifiers::default() }), inner: Box::new(other) },
        }
    }

    /// Inside a `for` or List over one of `lists` (String lists shown as row records), each
    /// use of the row's item as `item.value`. `items`: the String items in scope, innermost last.
    fn rows_of_strings(&mut self, lists: &[Ident], items: &[Ident]) {
        let value = || Ident::new("value", Span::call_site());
        let fix = |binding: &mut Binding| {
            if let Binding::Item(item) = binding {
                if items.last() == Some(item) {
                    *binding = Binding::ItemField(item.clone(), value(), ValueType::String);
                }
            }
        };
        let source = |s: &mut TextSource| {
            if let TextSource::Bound(b) = s {
                fix(b);
            }
        };
        match self {
            Element::For { field, item, children, .. } | Element::List { field, item, children, .. } => {
                let mut inner = items.to_vec();
                if lists.contains(field) {
                    inner.push(item.clone());
                } else {
                    // A row of another list: its item hides any outer one of the same name.
                    inner.retain(|i| i != item);
                }
                children.iter_mut().for_each(|c| c.rows_of_strings(lists, &inner));
                if let Element::List { header, .. } = self {
                    header.iter_mut().for_each(|c| c.rows_of_strings(lists, items));
                }
                return;
            }
            Element::Text { source: s, runs, .. } => {
                source(s);
                runs.iter_mut().for_each(|r| r.rows_of_strings(lists, items));
            }
            Element::Styled { style, inner } => {
                if let Some(id) = &mut style.id {
                    source(id);
                }
                style.actions.iter_mut().for_each(|(name, _)| source(name));
                if let Some(label) = &mut style.label {
                    source(label);
                }
                if let Some(value) = &mut style.value {
                    source(value);
                }
                inner.rows_of_strings(lists, items);
                return;
            }
            Element::Icon { bound, label, .. } => {
                if let Some(b) = bound {
                    fix(b);
                }
                if let Some(l) = label {
                    source(l);
                }
            }
            Element::Photo { source: b, label, .. } => {
                fix(b);
                if let Some(l) = label {
                    source(l);
                }
            }
            Element::Image { source: picture, label, .. } => {
                if let Picture::Url { url, .. } = picture {
                    fix(url);
                }
                if let Some(l) = label {
                    source(l);
                }
            }
            Element::Canvas { value, .. } => {
                if let Some(b) = value {
                    fix(b);
                }
            }
            Element::Button { title, label, .. } => {
                source(title);
                if let Some(l) = label {
                    source(l);
                }
            }
            Element::Toggle { title, .. } => source(title),
            Element::Input(input) => {
                source(&mut input.label);
                match &mut input.control {
                    Control::Picker(Options::Listed(options)) | Control::Segmented(Options::Listed(options)) => options.iter_mut().for_each(|o| source(o)),
                    Control::Slider { value, .. } => source(value),
                    Control::Picker(Options::Bound(_)) | Control::Segmented(Options::Bound(_)) | Control::DatePicker(_) => {}
                }
            }
            Element::TextField { placeholder, .. } => source(placeholder),
            Element::Native { args, .. } => {
                for (_, arg) in args {
                    if let NativeArg::Value(b) = arg {
                        fix(b);
                    }
                }
            }
            Element::Use(used) => {
                for arg in &mut used.args {
                    if let Arg::Text(text) = arg {
                        source(text);
                    }
                }
            }
            Element::Span(run) => run.rows_of_strings(lists, items),
            // Every other element by name, so a new one doesn't compile until it's thought about.
            Element::Column { .. }
            | Element::Row { .. }
            | Element::Box { .. }
            | Element::Modal { .. }
            | Element::Progress { .. }
            | Element::Flow { .. }
            | Element::If { .. }
            | Element::Scroll { .. }
            | Element::Spacer
            | Element::Gap(_)
            | Element::Divider { .. }
            | Element::Slot(_) => {}
        }
        match self {
            Element::Column { children, .. }
            | Element::Row { children, .. }
            | Element::Box { children, .. }
            | Element::Flow { children, .. }
            | Element::Modal { children, .. }
            | Element::Scroll { children, .. } => children.iter_mut().for_each(|c| c.rows_of_strings(lists, items)),
            Element::If { then, otherwise, .. } => then.iter_mut().chain(otherwise).for_each(|c| c.rows_of_strings(lists, items)),
            Element::Use(used) => {
                used.body.rows_of_strings(lists, items);
                used.slots.iter_mut().flat_map(|(_, children)| children).for_each(|c| c.rows_of_strings(lists, items));
            }
            Element::Progress { .. }
            | Element::Text { .. }
            | Element::Span(_)
            | Element::Icon { .. }
            | Element::TextField { .. }
            | Element::Button { .. }
            | Element::Toggle { .. }
            | Element::Input(_)
            | Element::Canvas { .. }
            | Element::Native { .. }
            | Element::Spacer
            | Element::Gap(_)
            | Element::Divider { .. }
            | Element::Image { .. }
            | Element::Photo { .. }
            | Element::Slot(_) => {}
            // Returned from above.
            Element::For { .. } | Element::List { .. } | Element::Styled { .. } => {}
        }
    }

    /// This element and everything inside it, depth first.
    pub fn visit(&self, f: &mut dyn FnMut(&Element)) {
        f(self);
        match self {
            Element::Column { children, .. }
            | Element::Row { children, .. }
            | Element::Box { children, .. }
            | Element::Flow { children, .. }
            | Element::Modal { children, .. }
            | Element::Scroll { children, .. }
            | Element::For { children, .. } => children.iter().for_each(|c| c.visit(f)),
            Element::Styled { inner, .. } => inner.visit(f),
            Element::If { then, otherwise, .. } => then.iter().chain(otherwise).for_each(|c| c.visit(f)),
            Element::List { header, children, .. } => header.iter().chain(children).for_each(|c| c.visit(f)),
            Element::Use(used) => {
                used.body.visit(f);
                used.slots.iter().flat_map(|(_, children)| children).for_each(|c| c.visit(f));
            }
            _ => {}
        }
    }
}

impl Screen {
    /// Every asset the screen shows, once each.
    pub fn assets(&self) -> Vec<Asset> {
        let mut out: Vec<Asset> = Vec::new();
        self.root.visit(&mut |element| {
            let assets = match element {
                Element::Image { source: Picture::Asset(asset), .. } => vec![asset],
                Element::Image { source: Picture::Url { placeholder, failure, .. }, .. } => placeholder
                    .iter()
                    .chain(failure)
                    .filter_map(|stand| match stand {
                        Stand::Asset(asset) => Some(asset),
                        Stand::Icon { .. } => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            for asset in assets {
                if !out.iter().any(|a| a.resource == asset.resource) {
                    out.push(asset.clone());
                }
            }
        });
        out
    }

    /// Whether an Icon's name is bound (data picks it at runtime).
    pub fn binds_icons(&self) -> bool {
        let mut binds = false;
        // A component's icon parameter is passed as a symbol, not looked up.
        self.root.visit(&mut |element| binds |= matches!(element, Element::Icon { bound: Some(bound), .. } if !is_param(bound)));
        binds
    }

    /// Whether an Image comes from the web (Android adds its loader, Coil, only then).
    pub fn uses_url_images(&self) -> bool {
        let mut uses = false;
        self.root.visit(&mut |element| uses |= matches!(element, Element::Image { source: Picture::Url { .. }, .. }));
        uses
    }

    /// Whether an Icon needs Material's extended set (a much larger library than the core one;
    /// R8 drops the icons a release build doesn't use).
    pub fn uses_extended_icons(&self) -> bool {
        let mut uses = false;
        self.root.visit(&mut |element| {
            if let Element::Icon { symbol, bound, .. } = element {
                // A bound icon can be any mapped one.
                uses |= bound.as_ref().is_some_and(|b| !is_param(b)) || symbol.values().iter().any(|s| EXTENDED_ICONS.iter().any(|(_, m)| *m == s.material));
            }
            if let Element::Use(used) = element {
                uses |= used.args.iter().any(|a| matches!(a, Arg::Icon { material, .. } if EXTENDED_ICONS.iter().any(|(_, m)| m == material)));
            }
            if let Element::Image { source: Picture::Url { placeholder, failure, .. }, .. } = element {
                uses |= placeholder.iter().chain(failure).any(|s| matches!(s, Stand::Icon { symbol, .. } if EXTENDED_ICONS.iter().any(|(_, m)| *m == symbol.material)));
            }
        });
        for tab in self.tabs.iter().flatten() {
            uses |= tab.icon.values().iter().any(|s| EXTENDED_ICONS.iter().any(|(_, m)| *m == s.material));
        }
        uses
    }
}

/// Icons by SF Symbols name, and the Material icon (core set) Android shows for each.
/// Icons from Material's extended set, added to the app only when one is used.
pub const EXTENDED_ICONS: &[(&str, &str)] = &[
    ("airplane", "Filled.Flight"),
    ("bookmark.fill", "Filled.Bookmark"),
    ("briefcase.fill", "Filled.Work"),
    ("bubble.left.fill", "Filled.ChatBubble"),
    ("building.columns.fill", "Filled.AccountBalance"),
    ("camera.fill", "Filled.CameraAlt"),
    ("clock.fill", "Filled.Schedule"),
    ("cloud.fill", "Filled.Cloud"),
    ("cross.fill", "Filled.LocalHospital"),
    ("cup.and.saucer.fill", "Filled.LocalCafe"),
    ("doc.on.clipboard.fill", "Filled.ContentPaste"),
    ("doc.text.fill", "Filled.Description"),
    ("drop.fill", "Filled.WaterDrop"),
    ("eye.fill", "Filled.Visibility"),
    ("figure.walk", "AutoMirrored.Filled.DirectionsWalk"),
    ("flag.fill", "Filled.Flag"),
    ("folder.fill", "Filled.Folder"),
    ("fork.knife", "Filled.Restaurant"),
    ("gift.fill", "Filled.CardGiftcard"),
    ("globe", "Filled.Language"),
    ("iphone", "Filled.PhoneIphone"),
    ("lightbulb.fill", "Filled.Lightbulb"),
    ("link", "Filled.Link"),
    ("mappin.and.ellipse", "Filled.PinDrop"),
    ("moon.fill", "Filled.DarkMode"),
    ("music.note", "Filled.MusicNote"),
    ("note.text", "AutoMirrored.Filled.Notes"),
    ("paintbrush.fill", "Filled.Brush"),
    ("person.2.fill", "Filled.People"),
    ("phone.connection.fill", "Filled.PhoneInTalk"),
    ("photo", "Filled.Image"),
    ("printer.fill", "Filled.Print"),
    ("questionmark.circle", "AutoMirrored.Filled.HelpOutline"),
    ("square.and.arrow.down", "Filled.Download"),
    ("sun.max.fill", "Filled.WbSunny"),
    ("tag.fill", "Filled.LocalOffer"),
    ("ticket.fill", "Filled.ConfirmationNumber"),
    ("timer", "Filled.Timer"),
    // Material has no shirt; its clothing icon is a hanger.
    ("tshirt.fill", "Filled.Checkroom"),
    ("wrench.fill", "Filled.Build"),
];

pub const ICONS: &[(&str, &str)] = &[
    ("info.circle.fill", "Filled.Info"),
    ("cart.fill", "Filled.ShoppingCart"),
    ("location", "Filled.LocationOn"),
    ("chevron.right", "AutoMirrored.Filled.KeyboardArrowRight"),
    ("chevron.left", "AutoMirrored.Filled.KeyboardArrowLeft"),
    ("chevron.down", "Filled.KeyboardArrowDown"),
    ("chevron.up", "Filled.KeyboardArrowUp"),
    ("gearshape", "Filled.Settings"),
    ("person.fill", "Filled.Person"),
    ("person.circle", "Filled.AccountCircle"),
    ("pencil", "Filled.Edit"),
    ("trash.fill", "Filled.Delete"),
    ("house.fill", "Filled.Home"),
    ("trash", "Filled.Delete"),
    ("plus", "Filled.Add"),
    ("plus.circle", "Filled.AddCircle"),
    ("xmark", "Filled.Close"),
    ("checkmark", "Filled.Check"),
    ("checkmark.circle.fill", "Filled.CheckCircle"),
    ("exclamationmark.triangle.fill", "Filled.Warning"),
    ("info.circle", "Filled.Info"),
    ("phone.fill", "Filled.Phone"),
    ("envelope", "Filled.Email"),
    ("mappin", "Filled.Place"),
    ("location.fill", "Filled.LocationOn"),
    ("bell", "Filled.Notifications"),
    ("bell.fill", "Filled.Notifications"),
    ("house", "Filled.Home"),
    ("magnifyingglass", "Filled.Search"),
    ("star.fill", "Filled.Star"),
    ("heart.fill", "Filled.Favorite"),
    ("square.and.arrow.up", "Filled.Share"),
    ("lock.fill", "Filled.Lock"),
    ("calendar", "Filled.DateRange"),
    ("arrow.clockwise", "Filled.Refresh"),
    ("ellipsis", "Filled.MoreVert"),
    ("line.3.horizontal", "Filled.Menu"),
];

/// The elements a view is built from.
pub const ELEMENTS: &[&str] = &[
    "Column", "Row", "Box", "Flow", "Scroll", "Card", "Modal", "Text", "Span", "TextField", "Button", "Toggle", "List", "Canvas", "Image",
    "Photo", "Icon", "Progress", "Spacer", "Divider", "Native", "Picker", "Segmented", "Slider", "DatePicker", "Tabs", "Tab",
];

/// Names the generated code already has: the model's own in Rust (`new`, `observe`, `update`,
/// `with_state`, `shared`: E0592 in the macro's expansion), those of UniFFI's Kotlin object
/// (`close`, `destroy`: AutoCloseable; `toString`, `hashCode`: Any; `notify`, `wait`, `getClass`:
/// java.lang.Object's, final), and the stores' (`model`, `pending`). A screen method with one of
/// them compiles in Rust and fails only in Gradle ("Conflicting overloads", "accidental
/// override"), which the gallery example found.
const RESERVED: &[&str] = &["new", "observe", "update", "with_state", "shared", "close", "destroy", "to_string", "hash_code", "notify", "notify_all", "wait", "get_class", "finalize", "model", "pending"];

pub fn check(raw: RawScreen, shader_root: Option<&Path>) -> syn::Result<Screen> {
    check_for_editor(raw, shader_root).map_err(|(error, _)| error)
}

/// What the editor needs from a screen that doesn't check: its own Rust as written, and the
/// names its view uses, so hover and completion keep working while it's being fixed.
pub struct Partial {
    pub name: Ident,
    pub item_struct: ItemStruct,
    pub records: Vec<ItemStruct>,
    pub item_impl: Option<ItemImpl>,
    pub refs: Vec<ViewRef>,
    pub tokens: Vec<TokenDoc>,
    pub components: Vec<Ident>,
    /// The view's expressions as methods, so the editor sees them while the screen is fixed.
    pub exprs: Vec<proc_macro2::TokenStream>,
}

/// A theme token the view names, with what it is (for the editor's hover).
pub struct TokenDoc {
    pub kind: TokenKind,
    pub name: String,
    pub doc: String,
}

/// [`check`], with a [`Partial`] alongside the errors.
pub fn check_for_editor(raw: RawScreen, shader_root: Option<&Path>) -> Result<Screen, (syn::Error, Box<Partial>)> {
    check_screen(raw, shader_root, Vec::new())
}

/// [`check_for_editor`], with some of the crate's shared components as the compiler gave them
/// (spans in src/components.rs) in place of those of the same name read from the file (spans
/// at the whole `screen!`): `screen_with_components!`.
pub fn check_with_shared(raw: RawScreen, shader_root: Option<&Path>, given: Vec<crate::ast::Component>) -> Result<Screen, (syn::Error, Box<Partial>)> {
    check_screen(raw, shader_root, given)
}

/// `t()` is held to the crate's catalog, and a crate without one is an error.
fn check_screen(raw: RawScreen, shader_root: Option<&Path>, given: Vec<crate::ast::Component>) -> Result<Screen, (syn::Error, Box<Partial>)> {
    let partial = |raw: &RawScreen, refs, tokens, components, exprs| {
        Box::new(Partial {
            name: raw.item_struct.ident.clone(),
            item_struct: raw.item_struct.clone(),
            records: raw.records.clone(),
            item_impl: raw.item_impl.clone(),
            refs,
            tokens,
            components,
            exprs,
        })
    };
    // Before the view is read, an error has only the screen's own Rust to keep.
    let early = |raw: &RawScreen| partial(raw, Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // Design tokens come with the crate's files, like Canvas shaders.
    let theme = match shader_root.map(crate::theme::Theme::load) {
        Some(Ok(theme)) => theme,
        Some(Err(message)) => return Err((syn::Error::new(raw.view_keyword, message), early(&raw))),
        None => crate::theme::Theme::default(),
    };
    // The crate's shared components (src/components.rs), then the screen's own.
    let mut shared = match shader_root {
        Some(root) => match crate::ast::shared_components(root) {
            Ok(shared) => shared,
            Err(e) => return Err((syn::Error::new(raw.view_keyword, e.to_string()), early(&raw))),
        },
        None => Vec::new(),
    };
    for component in &mut shared {
        if let Some(found) = given.iter().find(|g| g.name == component.name) {
            *component = found.clone();
        }
    }
    for local in &raw.components {
        if shared.iter().any(|c| c.name == local.name) {
            return Err((syn::Error::new(local.name.span(), format!("component {} is also in src/components.rs; rename one", local.name)), early(&raw)));
        }
    }
    // Translation keys are checked against the crate's catalog (twinui.toml [i18n]).
    let catalog = match shader_root.map(crate::i18n::cached) {
        Some(Ok(catalog)) => catalog,
        Some(Err(message)) => return Err((syn::Error::new(raw.view_keyword, message), early(&raw))),
        None => None,
    };
    // A loose src/components.rs: the macro and the CLI would read it, but the compiler and the
    // editor wouldn't (no analysis, no go to definition, no checking of its own).
    let loose = shader_root.and_then(loose_components);
    let has_components = !shared.is_empty();
    let shared_count = shared.len();
    let mut checker = Checker::new(theme, shared.into_iter().chain(raw.components.iter().cloned()).collect(), shared_count, shader_root);
    checker.no_catalog = shader_root.is_some() && catalog.is_none();
    checker.catalog = catalog;
    // Slots misused in the screen's own components (`components!` reports the shared ones').
    for component in &raw.components {
        for error in crate::ast::definition_errors(component) {
            checker.errors.push(error);
        }
    }
    // A component's parameters replace every use of their name in its body, so one named like
    // a theme token would also replace the token (`style: title` with a `title` parameter).
    for component in &raw.components {
        for param in &component.params {
            let name = param.to_string();
            let token = if checker.theme.text.contains_key(&name) {
                Some("text style")
            } else if checker.theme.colors.contains_key(&name) {
                Some("color")
            } else if checker.theme.length(&name).is_some() {
                Some("length")
            } else {
                None
            };
            if let Some(kind) = token {
                checker.error(param.span(), format!("parameter `{name}` is also theme.toml's {kind} `{name}`; inside {} it would replace both: rename the parameter", component.name));
            }
        }
    }
    if let Some(root) = loose {
        checker.error(
            raw.view_keyword,
            format!("src/components.rs isn't a module of the crate: add `mod components;` to {root}, so the compiler and the editor see the components it holds (screen! reads them either way)"),
        );
    }
    checker.read_records(&raw.records);
    checker.read_struct(&raw.item_struct);
    if let Some(item_impl) = &raw.item_impl {
        checker.read_impl(item_impl, &raw.item_struct.ident);
    }
    let mut hooks = Hooks::default();
    let mut on_back = None;
    for (name, value) in &raw.view_args {
        let slot = match name.to_string().as_str() {
            "on_enter" => &mut hooks.on_enter,
            "on_exit" => &mut hooks.on_exit,
            "on_start" => &mut hooks.on_start,
            "on_stop" => &mut hooks.on_stop,
            "on_resume" => &mut hooks.on_resume,
            "on_pause" => &mut hooks.on_pause,
            "every_second" => &mut hooks.every_second,
            "on_back" => &mut on_back,
            // The old pair meant Android's resume on one platform and onAppear on the other.
            "on_appear" => {
                checker.error(name.span(), "`on_appear` is gone: say which you mean. `on_enter`: each time the screen comes to the top of the navigation stack (load what it shows); `on_start`: that, and each time the app comes back to the foreground; `on_resume`: also after the shade, a dialog or a link (rarely what you want)");
                continue;
            }
            "on_leave" => {
                checker.error(name.span(), "`on_leave` is gone: `on_stop` (covered by another screen, popped, or the app in the background) or `on_exit` (covered or popped only)");
                continue;
            }
            _ => {
                checker.error(name.span(), format!("view has no argument `{name}` (it takes {})", Hooks::NAMES.join(", ")));
                continue;
            }
        };
        match checker.action(value) {
            Some(ActionRef::Plain(action)) => *slot = Some(action),
            Some(ActionRef::WithIndex(action, _)) => checker.error(action.span(), format!("`{name}:` takes an action without an index")),
            None => {}
        }
    }
    // A tab screen's view is its tabs alone.
    let (root, tabs) = if raw.root.kind == "Tabs" && raw.root.condition.is_none() {
        if let Some(back) = &on_back {
            checker.error(back.span(), "a Tabs screen's back is its tabs' screens': `on_back:` goes on those");
        }
        (Element::Spacer, Some(checker.tabs(&raw.root)))
    } else {
        (checker.element(&raw.root), None)
    };
    checker.check_exported_names(raw.view_keyword);

    let tokens = checker.token_docs();
    let local_components: Vec<Ident> = checker.components[checker.shared_components..].iter().map(|c| c.name.clone()).collect();
    if let Some(first) = checker.errors.first().cloned() {
        let mut all = first;
        for error in checker.errors.into_iter().skip(1) {
            all.combine(error);
        }
        let exprs = checker.exprs.iter().map(|e| e.method.clone()).collect();
        return Err((all, partial(&raw, checker.refs, tokens, local_components, exprs)));
    }

    // Declaration order, so the generated code doesn't depend on the view's layout order.
    let fields = checker
        .bindable()
        .into_iter()
        .filter_map(|(name, path)| {
            let uses: Vec<_> = checker.used_fields.iter().filter(|u| u.0 == name).collect();
            let first = uses.first()?;
            Some(Field { ty: first.1, writable: uses.iter().any(|u| u.2), name, path, rows: None })
        })
        .collect();
    let mut fields: Vec<Field> = fields;
    let mut root = root;
    let row_methods = checker.row_records(&mut fields, &mut root);
    // Then the comparisons and assignments the view wrote, in the order it first used them.
    let getters = checker
        .methods
        .iter()
        .filter_map(|m| match m.kind {
            MethodKind::Getter(ty) if checker.used_getters.contains(&m.name) => {
                Some(Getter { name: m.name.clone(), ty, equals: None })
            }
            _ => None,
        })
        .chain(checker.compares.iter().map(|c| Getter { name: c.name.clone(), ty: ValueType::Bool, equals: Some((c.path.clone(), c.value.clone())) }))
        .chain(checker.exprs.iter().filter(|e| e.list.is_none()).map(|e| Getter { name: e.name.clone(), ty: e.ty, equals: None }))
        .collect();
    let actions = checker
        .methods
        .iter()
        .filter_map(|m| match m.kind {
            MethodKind::Action { with_index } if checker.used_actions.contains(&m.name) => {
                Some(Action { name: m.name.clone(), with_index, moves: false, assigns: None })
            }
            MethodKind::Move if checker.used_actions.contains(&m.name) => {
                Some(Action { name: m.name.clone(), with_index: false, moves: true, assigns: None })
            }
            _ => None,
        })
        .chain(checker.assigns.iter().map(|a| Action { name: a.name.clone(), with_index: false, moves: false, assigns: Some((a.path.clone(), a.value.clone())) }))
        .collect();

    Ok(Screen {
        name: raw.item_struct.ident.clone(),
        item_struct: raw.item_struct,
        records: checker.records,
        item_impl: raw.item_impl,
        fields,
        getters,
        actions,
        canvases: checker.canvases,
        has_theme: shader_root.is_some_and(|root| root.join("theme.toml").is_file()),
        control_label: checker.theme.text.contains_key("label"),
        has_components,
        hooks,
        on_back,
        tabs,
        root,
        refs: checker.refs,
        tokens,
        components: local_components,
        exprs: checker.exprs.into_iter().map(|e| e.method).chain(row_methods).collect(),
        catalog_files: checker.catalog.as_ref().map(|c| c.files.clone()).unwrap_or_default(),
    })
}

struct Method {
    name: Ident,
    kind: MethodKind,
}

#[derive(Clone)]
enum MethodKind {
    Action { with_index: bool },
    /// `fn …(&mut self, from: u32, to: u32)`, for `for … reorder:`.
    Move,
    Getter(ValueType),
    Uniforms,
    /// Not callable from a view; the string says why, for the error message.
    Other(&'static str),
}

/// `role == "editor"` or `set(role, "editor")`: a method the model gets for a view's comparison
/// or assignment of a String field.
struct Choice {
    name: Ident,
    path: Vec<Ident>,
    value: String,
}

struct Scope {
    item: Ident,
    index: Option<Ident>,
    /// The record the item is, or None for a String item.
    record: Option<usize>,
    /// The field listed (`steps` in `for step in steps`): a row expression maps over it.
    list: Ident,
}

/// A Rust expression from the view, as a method of the state struct.
struct ExprMethod {
    name: Ident,
    /// What it's the same as: (the list for a row expression, what it's read as, the tokens).
    key: String,
    ty: ValueType,
    method: proc_macro2::TokenStream,
    /// A row expression's list: its value is a field of the list's row record, not a getter.
    list: Option<Ident>,
}

/// What a view expression is read as: the element decides, and the method's return type says
/// so to rustc.
#[derive(Clone, Copy, PartialEq)]
enum Want {
    Bool,
    Text,
    Number,
}

struct Checker<'a> {
    theme: crate::theme::Theme,
    components: Vec<crate::ast::Component>,
    /// The components being expanded, innermost last (to catch a component using itself).
    expanding: Vec<String>,
    records: Vec<Record>,
    fields: Vec<(Ident, Option<ValueType>)>,
    methods: Vec<Method>,
    errors: Vec<syn::Error>,
    /// (field, type, written by an input)
    used_fields: Vec<(Ident, ValueType, bool)>,
    used_getters: Vec<Ident>,
    used_actions: Vec<Ident>,
    /// Fields of the state that hold a record (`form: NoteForm`), with the record.
    held: Vec<(Ident, usize)>,
    /// Fields that are a `twinui::task::Loadable<T>`: bound as their value, with `.loading`
    /// and `.error` beside it.
    loadables: Vec<Ident>,
    compares: Vec<Choice>,
    assigns: Vec<Choice>,
    canvases: Vec<Canvas>,
    scopes: Vec<Scope>,
    /// How many Scrolls the element being checked is in.
    scrolls: usize,
    /// The element being checked is a Flow's child (an `if` or a `for` is no box of its own).
    in_flow: bool,
    /// In a Text's block, where Spans go.
    in_text: bool,
    shader_root: Option<&'a Path>,
    /// The names the view uses, as written (see [`ViewRef`]).
    refs: Vec<ViewRef>,
    /// How many of `components` come from src/components.rs (they come first).
    shared_components: usize,
    /// The attributes theme.toml gave the element about to be checked (not written in the view).
    from_theme: Vec<String>,
    /// The state struct's fields with their Rust types (an expression copies the Copy ones).
    field_types: Vec<(Ident, Type)>,
    /// The state struct's name.
    screen: Option<Ident>,
    exprs: Vec<ExprMethod>,
    /// The crate's translations (twinui.toml [i18n]); without one, keys aren't checked.
    catalog: Option<std::sync::Arc<crate::i18n::Catalog>>,
    /// The crate has no `[i18n]`, so a `t()` has nothing to be checked against: an error.
    no_catalog: bool,
    /// The content colors of the fills the element being checked is in (a role's `on`), the
    /// innermost last.
    content: Vec<Color>,
    /// While a component's body is checked as a function for every use (see [`Use`]): its
    /// parameters, each standing for itself.
    generic: Option<Vec<GenericParam>>,
    /// While a component's body is checked as a function: the fills around each slot it met.
    slot_content: Vec<(usize, Vec<Color>)>,
}

/// A component's parameter while its body is checked as a function.
struct GenericParam {
    name: Ident,
    /// What it's written as in the body (`__twinui_param_title`).
    placeholder: String,
    /// What the body uses it as; None while unused.
    kind: Option<ParamKind>,
    /// It can't be the function's parameter: the body uses it where a value has to be known
    /// when the code is written (a token, a number, an icon's name), as two kinds, or it's a
    /// literal shown as Text (SwiftUI reads a literal Text as a localized key, a String not).
    rejected: bool,
    /// The use gives it a string literal.
    literal: bool,
}

/// How much of the checker's findings there were, to put it back as it was.
struct Snapshot {
    errors: usize,
    refs: usize,
    used_fields: usize,
    used_getters: usize,
    used_actions: usize,
    compares: usize,
    assigns: usize,
    canvases: usize,
    exprs: usize,
}

/// An element and the attributes it takes, with what each takes where the checker knows.
pub type Vocabulary = (String, Vec<(String, Option<String>)>);

impl<'a> Checker<'a> {
    fn new(theme: crate::theme::Theme, components: Vec<crate::ast::Component>, shared_components: usize, shader_root: Option<&'a Path>) -> Self {
        Checker {
            theme,
            components,
            expanding: Vec::new(),
            records: Vec::new(),
            fields: Vec::new(),
            methods: Vec::new(),
            errors: Vec::new(),
            used_fields: Vec::new(),
            used_getters: Vec::new(),
            used_actions: Vec::new(),
            held: Vec::new(),
            loadables: Vec::new(),
            compares: Vec::new(),
            assigns: Vec::new(),
            canvases: Vec::new(),
            scopes: Vec::new(),
            scrolls: 0,
            in_flow: false,
            in_text: false,
            shader_root,
            refs: Vec::new(),
            shared_components,
            from_theme: Vec::new(),
            field_types: Vec::new(),
            screen: None,
            exprs: Vec::new(),
            catalog: None,
            no_catalog: false,
            content: Vec::new(),
            generic: None,
            slot_content: Vec::new(),
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            errors: self.errors.len(),
            refs: self.refs.len(),
            used_fields: self.used_fields.len(),
            used_getters: self.used_getters.len(),
            used_actions: self.used_actions.len(),
            compares: self.compares.len(),
            assigns: self.assigns.len(),
            canvases: self.canvases.len(),
            exprs: self.exprs.len(),
        }
    }

    fn rollback(&mut self, to: &Snapshot) {
        self.errors.truncate(to.errors);
        self.refs.truncate(to.refs);
        self.used_fields.truncate(to.used_fields);
        self.used_getters.truncate(to.used_getters);
        self.used_actions.truncate(to.used_actions);
        self.compares.truncate(to.compares);
        self.assigns.truncate(to.assigns);
        self.canvases.truncate(to.canvases);
        self.exprs.truncate(to.exprs);
    }

    /// While a component's body is checked as a function: `value` is its parameter, used as
    /// `kind` (noted). The parameter's name in the body, or None for anything else.
    fn param_ref(&mut self, value: &Value, kind: ParamKind) -> Option<Ident> {
        let Value::Ident(ident) = value else { return None };
        let param = self.generic.as_mut()?.iter_mut().find(|p| ident == &p.placeholder)?;
        match param.kind {
            None => param.kind = Some(kind),
            Some(k) if k == kind => {}
            Some(_) => param.rejected = true,
        }
        // SwiftUI reads a literal Text as a localized key and a String not; an icon is passed
        // only as a name known when the code is written (Compose passes its ImageVector).
        if (kind == ParamKind::Text && param.literal) || (kind == ParamKind::Icon && !param.literal) {
            param.rejected = true;
        }
        Some(ident.clone())
    }

    /// A component's parameter, checked as a function's, met where it can't be one.
    fn reject_param(&mut self, name: &Ident) {
        if let Some(param) = self.generic.as_mut().and_then(|g| g.iter_mut().find(|p| name == &p.placeholder)) {
            param.rejected = true;
        }
    }

    /// A core role (`surface`, `border`, `primary`…) when the theme has it.
    fn role(&self, role: &str) -> Option<Color> {
        self.theme.colors.contains_key(role).then(|| Chosen::Fixed(role.to_string()))
    }

    /// What text and icons that name no color get: the innermost fill's `on`, else `text`.
    fn content_color(&self) -> Option<Color> {
        self.content.last().cloned().or_else(|| self.role("text"))
    }

    /// The node's children, inside `fill`: what they name no color for is the fill's `on`.
    fn children_on(&mut self, node: &Node, fill: Option<&Color>) -> Vec<Element> {
        let on = self.enter_fill(fill);
        let children = self.children(node);
        if on {
            self.content.pop();
        }
        children
    }

    /// What's read from here on sits on `fill`, if it says what goes on it (then true: pop
    /// [`Self::content`] after). Where the state chooses the fill it chooses that too, and a choice
    /// with no `on` keeps what the fill sits on.
    fn enter_fill(&mut self, fill: Option<&Color>) -> bool {
        fn on(theme: &crate::theme::Theme, fill: &Color, outer: &Color) -> Color {
            match fill {
                Chosen::Fixed(fill) => theme.on(fill).map_or_else(|| outer.clone(), Chosen::Fixed),
                Chosen::If(test, then, otherwise) => Chosen::If(test.clone(), Box::new(on(theme, then, outer)), Box::new(on(theme, otherwise, outer))),
                Chosen::Bound(_) => outer.clone(),
            }
        }
        let Some(fill) = fill.filter(|f| f.values().iter().any(|f| self.theme.on(f).is_some())) else { return false };
        // With no `text` role there's nothing to name where a choice has no `on`.
        let outer = self.content_color().or_else(|| fill.values().iter().all(|f| self.theme.on(f).is_some()).then(|| Chosen::Fixed(String::new())));
        let Some(outer) = outer else { return false };
        self.content.push(on(&self.theme, fill, &outer));
        true
    }

    /// `"file.png"`: a picture in the app crate's assets/, checked to be there.
    fn asset(&mut self, lit: &syn::LitStr) -> Option<Asset> {
        let file = lit.value();
        let stem = file.rsplit_once('.').map_or(file.as_str(), |(stem, _)| stem);
        let resource = format!(
            "twin_asset_{}",
            stem.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect::<String>()
        );
        if !is_picture_file(&file) {
            self.error(lit.span(), "an asset is a .png, .jpg or .webp in the crate's assets/");
        } else if let Some(root) = self.shader_root {
            let path = root.join("assets").join(&file);
            if !path.is_file() {
                self.error(lit.span(), format!("no {}", path.display()));
            }
        }
        Some(Asset { file, resource })
    }

    /// An Image's `url:`: a String of the state (a field, a method, a row's), or an expression
    /// of one. A literal is an asset's job, and a number isn't an address.
    fn url(&mut self, value: &Value) -> Option<Binding> {
        const TAKES: &str = "`url:` takes a String: a field, a method, a row's field or an expression";
        let wrong = |ty: ValueType| ty != ValueType::String;
        let mistyped = match value {
            Value::Str(lit) => {
                self.error(lit.span(), "a picture fixed in the code is an `asset:` (in the crate's assets/); `url:` takes a String the state holds");
                return None;
            }
            Value::Ident(name) => match (self.fields.iter().find(|(f, _)| f == name).and_then(|(_, ty)| *ty), self.methods.iter().find(|m| m.name == *name)) {
                (Some(ty), _) if wrong(ty) => Some((name.span(), ty)),
                (None, Some(Method { kind: MethodKind::Getter(ty), .. })) if wrong(*ty) => Some((name.span(), *ty)),
                _ => None,
            },
            Value::Path(item, field) => self
                .scopes
                .iter()
                .rev()
                .find(|s| s.item == *item)
                .and_then(|scope| scope.record)
                .and_then(|record| self.records[record].fields.iter().find(|(f, _)| f == field))
                .and_then(|(_, ty)| wrong(*ty).then_some((field.span(), *ty))),
            _ => None,
        };
        if let Some((span, ty)) = mistyped {
            self.error(span, format!("this is {}; {TAKES}", ty.rust_name()));
            return None;
        }
        match self.text_binding(value)? {
            binding @ (Binding::Field(_, ValueType::String) | Binding::Getter(_, ValueType::String) | Binding::Item(_) | Binding::ItemField(_, _, ValueType::String)) => Some(binding),
            _ => {
                self.error(value.span(), TAKES);
                None
            }
        }
    }

    /// An Image(url:)'s `placeholder:` or `failure:`: an asset ("file.png") or an Icon's symbol.
    fn stand(&mut self, value: &Value, name: &str) -> Option<Stand> {
        let Value::Str(lit) = value else {
            self.error(value.span(), format!("`{name}:` takes \"file.png\" (from the crate's assets/) or an Icon's symbol name"));
            return None;
        };
        let text = lit.value();
        if is_picture_file(&text) {
            return self.asset(lit).map(Stand::Asset);
        }
        match ICONS.iter().chain(EXTENDED_ICONS).find(|(sf, _)| *sf == text) {
            Some((_, material)) => Some(Stand::Icon { symbol: Symbol { name: text, material }, color: None }),
            None => {
                let names: Vec<&str> = ICONS.iter().chain(EXTENDED_ICONS).map(|(sf, _)| *sf).collect();
                self.error(lit.span(), format!("`{name}:` is an asset (\"file.png\" in assets/) or an Icon's symbol, and there's no icon \"{text}\"; twinui has: {}", names.join(", ")));
                None
            }
        }
    }

    /// The color a leaf (a Text, an Icon) that names none gets, on `fill` if it has its own.
    fn leaf_color(&mut self, fill: Option<&Color>) -> Option<Color> {
        let on = self.enter_fill(fill);
        let color = self.content_color();
        if on {
            self.content.pop();
        }
        color
    }

    /// The shared attributes as written. Naming an edge's width or style gives it an edge, and
    /// naming its color gives it a width.
    fn modifiers(&mut self, a: &mut Read) -> Modifiers {
        let mut style = a.style();
        if a.shared("actions") {
            style.actions = a.own("actions").map(|value| self.custom_actions(value)).unwrap_or_default();
        }
        if style.border.is_some() || style.border_width.is_some() || style.dashed {
            style.border = style.border.or_else(|| Some(self.role("border").unwrap_or_else(|| Chosen::Fixed(PLATFORM_EDGE.into()))));
            style.border_width = style.border_width.or(Some(Chosen::Fixed(1.0)));
        }
        style
    }

    /// Whether it takes the space it's given (decision D9d): what `fill:` says, else `natural`.
    /// A fixed width is its width.
    fn fills(&mut self, node: &Node, args: &Args, a: &mut Read, style: &mut Modifiers, natural: bool) {
        let fill = a.fill();
        let fixed = style.frame.is_some() || style.width.is_some();
        // What a Card is: the app didn't say `fill:` by asking for one.
        let carded = args.from_theme.iter().any(|n| n == CARD_FILL);
        if self.in_flow && fill.is_some() && !carded {
            self.error(node.kind.span(), "a Flow's children keep their natural size: `fill:` means nothing there");
        }
        if fill == Some(true) && fixed && !carded {
            self.error(node.kind.span(), "`fill: true` and a fixed `width:` or `frame:` say opposite things");
        }
        style.fill = fill.unwrap_or(natural) && !fixed;
        style.hug = fill == Some(false);
    }

    /// Every theme token, with its values: the editor's hover, and its completion where a token
    /// goes.
    fn token_docs(&self) -> Vec<TokenDoc> {
        let theme = &self.theme;
        let card = (!theme.looks.contains_key("card")).then(|| TokenDoc { kind: TokenKind::Look, name: "card".into(), doc: "Look (twinui's own; [look.card] in theme.toml adds to it): a rounded, filling column on `surface`, edged in `border`, 16 inside.".into() });
        let colors = theme.colors.iter().filter(|(name, _)| !theme.private.contains(*name)).map(|(name, (light, dark))| {
            let mut doc = if light == dark { format!("Color role: #{light:08X} (theme.toml [colors]).") } else { format!("Color role: light #{light:08X}, dark #{dark:08X} (theme.toml [colors]).") };
            if let Some((_, what, _)) = crate::theme::COLOR_ROLES.iter().find(|(role, _, _)| role == name) {
                doc.push_str(&format!(" A core role: {what}"));
            }
            if let Some(on) = theme.on(name) {
                doc.push_str(&format!(" Content on it: `{on}`."));
            }
            TokenDoc { kind: TokenKind::Color, name: name.clone(), doc }
        });
        let lengths = theme.spacing.iter().map(|(n, v)| (n, v, "spacing")).chain(theme.radius.iter().map(|(n, v)| (n, v, "radius"))).map(|(name, value, section)| TokenDoc {
            kind: TokenKind::Length,
            name: name.clone(),
            doc: format!("{value} points (theme.toml [{section}])."),
        });
        let text = theme.text.iter().map(|(name, t)| {
            let mut parts = vec![format!("size {}", t.size)];
            parts.extend(t.line.map(|l| format!("line {l}")));
            parts.extend(t.tracking.map(|l| format!("tracking {l}")));
            parts.extend(t.weight.map(|w| format!("{w:?}").to_lowercase()));
            parts.extend(t.max_scale.map(|m| format!("max_scale {m}")));
            TokenDoc { kind: TokenKind::Text, name: name.clone(), doc: format!("Text style: {} (theme.toml [text]).", parts.join(", ")) }
        });
        let looks = theme.looks.iter().map(|(name, attributes)| {
            let written: Vec<String> = attributes.iter().map(|(k, v)| format!("{k}: {}", v.as_str().map_or_else(|| v.to_string(), String::from))).collect();
            TokenDoc { kind: TokenKind::Look, name: name.clone(), doc: format!("Look (theme.toml [look.{name}]): {}.", written.join(", ")) }
        });
        colors.chain(lengths).chain(text).chain(looks).chain(card).collect()
    }

    fn error(&mut self, span: Span, message: impl std::fmt::Display) {
        self.errors.push(syn::Error::new(span, message));
    }

    /// A name the app declares isn't one of the names twinui puts in a view.
    fn not_internal(&mut self, name: &Ident) {
        if let Err(error) = crate::ast::not_internal(name) {
            self.errors.push(error);
        }
    }

    fn read_records(&mut self, items: &[ItemStruct]) {
        let names: Vec<Ident> = items.iter().map(|r| r.ident.clone()).collect();
        for item in items {
            if !item.generics.params.is_empty() {
                self.error(item.generics.span(), "a record can't be generic");
            }
            let mut fields = Vec::new();
            match &item.fields {
                syn::Fields::Named(named) => {
                    for field in &named.named {
                        let name = field.ident.clone().expect("named field");
                        self.not_internal(&name);
                        match value_type(&field.ty, &names) {
                            Some(ty) if (ty.is_shown() || ty == ValueType::Bool) && !matches!(ty, ValueType::Date | ValueType::Time) => fields.push((name, ty)),
                            _ => self.error(field.ty_span(), "a record's fields are String, Option<String>, bool, i32, u32, i64 or f64"),
                        }
                    }
                }
                _ => self.error(item.ident.span(), "a record needs named fields"),
            }
            self.records.push(Record { name: item.ident.clone(), item: item.clone(), fields, held: false });
        }
    }

    fn record_names(&self) -> Vec<Ident> {
        self.records.iter().map(|r| r.name.clone()).collect()
    }

    fn read_struct(&mut self, item: &ItemStruct) {
        self.screen = Some(item.ident.clone());
        if !item.generics.params.is_empty() {
            self.error(item.generics.span(), "a screen's state struct can't be generic");
        }
        match &item.fields {
            syn::Fields::Named(named) => {
                for field in &named.named {
                    let name = field.ident.clone().expect("named field");
                    self.not_internal(&name);
                    let mut ty = value_type(&field.ty, &self.record_names());
                    // `items: Loadable<Vec<Item>>`: its value, bound as `items`.
                    if let Some(inner) = loadable(&field.ty) {
                        ty = value_type(inner, &self.record_names());
                        self.loadables.push(name.clone());
                    }
                    // `form: NoteForm`: a record held whole, its fields bound as `form.name`.
                    if let Type::Path(path) = &field.ty {
                        if let Some(record) = path.path.get_ident().and_then(|t| self.records.iter().position(|r| r.name == *t)) {
                            self.records[record].held = true;
                            self.held.push((name.clone(), record));
                        }
                    }
                    self.field_types.push((name.clone(), field.ty.clone()));
                    self.fields.push((name, ty));
                }
            }
            _ => self.error(item.ident.span(), "a screen's state struct needs named fields"),
        }
        // A held record stays in Rust, so the platforms can't be given a list of them.
        for (name, ty) in self.fields.clone() {
            if let Some(ValueType::RecordList(record)) = ty {
                if let Some((holder, _)) = self.held.iter().find(|(_, r)| *r == record) {
                    let message = format!("{} is held whole by `{holder}`, so it stays in Rust; `{name}` can't list it: declare another record", self.records[record].name);
                    self.error(name.span(), message);
                }
            }
        }
    }

    fn read_impl(&mut self, item: &ItemImpl, name: &Ident) {
        let self_name = match &*item.self_ty {
            Type::Path(path) => path.path.get_ident().cloned(),
            _ => None,
        };
        if self_name.as_ref() != Some(name) || item.trait_.is_some() {
            self.error(item.impl_token.span, format!("expected `impl {name} {{ … }}` with the screen's methods"));
            return;
        }
        for impl_item in &item.items {
            if let ImplItem::Fn(method) = impl_item {
                self.not_internal(&method.sig.ident);
                let kind = classify(&method.sig, &self.record_names());
                self.methods.push(Method { name: method.sig.ident.clone(), kind });
            }
        }
    }

    /// A method of the impl by the name the view wrote (noted for the editor).
    fn method(&mut self, name: &Ident) -> Option<MethodKind> {
        self.reject_param(name);
        let kind = self.methods.iter().find(|m| m.name == *name).map(|m| m.kind.clone());
        self.note_name(name, kind.is_some(), false);
        kind
    }

    /// A field of the state by the name the view wrote (noted for the editor).
    fn field(&mut self, name: &Ident) -> Option<Option<ValueType>> {
        self.reject_param(name);
        let ty = self.fields.iter().find(|(f, _)| f == name).map(|(_, ty)| *ty);
        self.note_name(name, ty.is_some(), true);
        ty
    }

    /// A name the view wrote, looked up as a field or a method (often both, one after the
    /// other): noted once, as what it turned out to be.
    fn note_name(&mut self, name: &Ident, found: bool, is_field: bool) {
        let noted = match (found, is_field) {
            (true, true) => ViewRef::StateField(name.clone()),
            (true, false) => ViewRef::Method(name.clone()),
            (false, _) => ViewRef::Unknown(name.clone()),
        };
        match self.refs.last() {
            Some(ViewRef::Unknown(n)) if n == name => *self.refs.last_mut().expect("just seen") = noted,
            Some(ViewRef::StateField(n) | ViewRef::Method(n)) if n == name => {}
            _ => self.refs.push(noted),
        }
    }

    /// A field bound by name: `want` is the type the element needs.
    fn bind_field(&mut self, name: &Ident, want: ValueType, writable: bool, element: &str) -> bool {
        match self.field(name) {
            Some(Some(ty)) if ty == want => {
                self.used_fields.push((name.clone(), ty, writable));
                true
            }
            Some(ty) => {
                let actual = ty.map_or("a type views can't bind", ValueType::rust_name);
                self.error(name.span(), format!("{element} binds a {} field, but `{name}` is {actual}", want.rust_name()));
                false
            }
            None => {
                let candidates = self.names_of_type(want);
                self.error(name.span(), format!("no field `{name}` on the screen's struct{}", hint(&candidates)));
                false
            }
        }
    }

    fn names_of_type(&self, want: ValueType) -> Vec<String> {
        self.fields.iter().filter(|(_, ty)| *ty == Some(want)).map(|(f, _)| f.to_string()).collect()
    }

    /// Every field the view can bind, by exported name, with its path in the state: the
    /// struct's own, each held record's after its holder (`form_name` for `form.name`).
    fn bindable(&self) -> Vec<(Ident, Vec<Ident>)> {
        let mut out = Vec::new();
        for (name, _) in &self.fields {
            if self.loadables.contains(name) {
                out.push((name.clone(), vec![name.clone(), Ident::new("value", name.span())]));
                for part in ["loading", "error"] {
                    let part = Ident::new(part, name.span());
                    out.push((held_name(name, &part), vec![name.clone(), part]));
                }
                continue;
            }
            out.push((name.clone(), vec![name.clone()]));
            if let Some((_, record)) = self.held.iter().find(|(h, _)| h == name) {
                for (field, _) in &self.records[*record].fields {
                    out.push((held_name(name, field), vec![name.clone(), field.clone()]));
                }
            }
        }
        out
    }

    /// `form.name`, where `form` is a field of the state holding a record (not a row's item):
    /// the exported name (`form_name`) and the field's type. None when `holder` is no such
    /// field; Some(None) when its record has no such field (reported).
    fn held_path(&mut self, holder: &Ident, field: &Ident) -> Option<Option<(Ident, ValueType)>> {
        if self.scopes.iter().any(|s| s.item == *holder) {
            return None;
        }
        if self.loadables.contains(holder) {
            return match field.to_string().as_str() {
                "loading" => Some(Some((held_name(holder, field), ValueType::Bool))),
                "error" => Some(Some((held_name(holder, field), ValueType::OptString))),
                _ => {
                    self.error(field.span(), format!("a Loadable has `{holder}.loading` and `{holder}.error`; its value is `{holder}`"));
                    Some(None)
                }
            };
        }
        let record = &self.records[self.held.iter().find(|(h, _)| h == holder)?.1];
        self.refs.push(ViewRef::Field(holder.clone(), field.clone()));
        match record.fields.iter().find(|(f, _)| f == field) {
            Some((_, ty)) => Some(Some((held_name(holder, field), *ty))),
            None => {
                let fields: Vec<String> = record.fields.iter().map(|(f, _)| f.to_string()).collect();
                let message = format!("{} has no field `{field}`{}", record.name, hint(&fields));
                self.error(field.span(), message);
                Some(None)
            }
        }
    }

    /// [`Self::bind_field`] for `form.name`, a field of a record the state holds.
    fn bind_held(&mut self, holder: &Ident, field: &Ident, want: ValueType, writable: bool, element: &str) -> Option<Ident> {
        match self.held_path(holder, field) {
            Some(Some((name, ty))) if ty == want => {
                self.used_fields.push((name.clone(), ty, writable));
                Some(name)
            }
            Some(Some((_, ty))) => {
                self.error(field.span(), format!("{element} binds a {} field, but `{holder}.{field}` is {}", want.rust_name(), ty.rust_name()));
                None
            }
            Some(None) => None,
            None => {
                self.error(holder.span(), format!("{element} binds a field of the screen's struct, or of a record it holds (`form.name`); `{holder}` is neither"));
                None
            }
        }
    }

    /// An input's `bind:`: a field of the state, or of a record it holds (`form.size`), of one of
    /// `types`. Its exported name, its type, and the path an expression reads it by.
    fn bind_input(&mut self, a: &mut Read, node: &Node, element: &str, types: &[ValueType], what: &str) -> (Ident, Option<ValueType>, Option<proc_macro2::TokenStream>) {
        let wrong = |ty: Option<ValueType>| ty.map_or("a type views can't bind", ValueType::rust_name);
        match a.own("bind") {
            Some(Value::Ident(field)) => match self.field(&field) {
                Some(Some(ty)) if types.contains(&ty) => {
                    self.used_fields.push((field.clone(), ty, true));
                    let path = if self.loadables.contains(&field) { quote::quote!(#field.value) } else { quote::quote!(#field) };
                    (field, Some(ty), Some(path))
                }
                Some(ty) => {
                    self.error(field.span(), format!("{element} binds {what}, but `{field}` is {}", wrong(ty)));
                    (field, None, None)
                }
                None => {
                    let candidates: Vec<String> = types.iter().flat_map(|ty| self.names_of_type(*ty)).collect();
                    self.error(field.span(), format!("no field `{field}` on the screen's struct{}", hint(&candidates)));
                    (field, None, None)
                }
            },
            Some(Value::Path(holder, field)) => match self.held_path(&holder, &field) {
                Some(Some((name, ty))) if types.contains(&ty) => {
                    self.used_fields.push((name.clone(), ty, true));
                    (name, Some(ty), Some(quote::quote!(#holder.#field)))
                }
                Some(Some((_, ty))) => {
                    self.error(field.span(), format!("{element} binds {what}, but `{holder}.{field}` is {}", ty.rust_name()));
                    (node.kind.clone(), None, None)
                }
                Some(None) => (node.kind.clone(), None, None),
                None => {
                    self.error(holder.span(), format!("{element} binds a field of the screen's struct, or of a record it holds (`form.name`); `{holder}` is neither"));
                    (node.kind.clone(), None, None)
                }
            },
            Some(other) => {
                self.error(other.span(), format!("`bind:` takes {what}"));
                (node.kind.clone(), None, None)
            }
            None => {
                self.error(node.kind.span(), format!("{element} needs `bind: field`, {what}"));
                (node.kind.clone(), None, None)
            }
        }
    }

    /// A Picker's or a Segmented's `options:`: words listed in the view, or a `Vec<String>` field
    /// or method.
    fn options(&mut self, a: &mut Read, node: &Node, element: &str) -> Options {
        let usage = "`options: [\"…\", t(\"ns:key\"), …]`, or a Vec<String> field or method";
        match a.own("options") {
            Some(Value::Expr(expr)) if matches!(*expr, syn::Expr::Array(_)) => {
                let syn::Expr::Array(array) = *expr else { unreachable!() };
                let mut listed = Vec::new();
                for option in array.elems {
                    let span = syn::spanned::Spanned::span(&option);
                    match syn::parse2::<Value>(quote::ToTokens::to_token_stream(&option)) {
                        Ok(Value::Str(lit)) => listed.push(TextSource::Literal(lit.value())),
                        Ok(Value::Translated(key, args)) => listed.extend(self.translated(&key, &args, "an option")),
                        _ => self.error(span, "an option is words: \"…\" or t(\"ns:key\")"),
                    }
                }
                if listed.is_empty() {
                    self.error(node.kind.span(), format!("{element} needs at least one option"));
                }
                Options::Listed(listed)
            }
            Some(Value::Ident(name)) => {
                match (self.field(&name), self.method(&name)) {
                    (Some(Some(ValueType::StringList)), _) => self.used_fields.push((name.clone(), ValueType::StringList, false)),
                    (_, Some(MethodKind::Getter(ValueType::StringList))) => self.used_getters.push(name.clone()),
                    _ => self.error(name.span(), format!("`options:` takes {usage}; `{name}` isn't a Vec<String>")),
                }
                Options::Bound(name)
            }
            Some(other) => {
                self.error(other.span(), format!("`options:` takes {usage}"));
                Options::Listed(Vec::new())
            }
            None => {
                self.error(node.kind.span(), format!("{element} needs {usage}: what it chooses between"));
                Options::Listed(Vec::new())
            }
        }
    }

    /// What a bool attribute (`if`, `shown:`, `enabled:`, `dimmed:`) reads: a bool field or
    /// method, a bool field of a held record (`form.notify`), or `role == "editor"`. Its
    /// exported name; with `rows`, `item.field` on a row's record too, as (item, field).
    fn condition(&mut self, value: &Value, what: &str, rows: bool) -> Option<(Ident, Option<Ident>)> {
        match value {
            Value::Expr(expr) => self.expression(expr, Want::Bool, what, rows),
            Value::Ident(name) => {
                match (self.field(name), self.method(name)) {
                    (Some(Some(ValueType::Bool)), _) => self.used_fields.push((name.clone(), ValueType::Bool, false)),
                    (_, Some(MethodKind::Getter(ValueType::Bool))) => self.used_getters.push(name.clone()),
                    (None, None) => {
                        let mut bools = self.names_of_type(ValueType::Bool);
                        bools.extend(self.methods.iter().filter(|m| matches!(m.kind, MethodKind::Getter(ValueType::Bool))).map(|m| m.name.to_string()));
                        let guess = guess(&bools, &name.to_string());
                        self.error(name.span(), format!("{what}: no bool field or method `{name}`{guess}{}", hint(&bools)));
                    }
                    _ => self.error(name.span(), format!("{what} takes a bool field or `fn {name}(&self) -> bool`")),
                }
                Some((name.clone(), None))
            }
            Value::Path(item, field) => match self.held_path(item, field) {
                Some(Some((name, ValueType::Bool))) => {
                    self.used_fields.push((name.clone(), ValueType::Bool, false));
                    Some((name, None))
                }
                Some(Some((_, ty))) => {
                    self.error(field.span(), format!("{what} takes a bool; `{item}.{field}` is {}", ty.rust_name()));
                    None
                }
                Some(None) => None,
                None if rows => {
                    self.bool_item_field(item, field);
                    Some((item.clone(), Some(field.clone())))
                }
                None => {
                    self.error(item.span(), format!("{what} takes a bool field or method"));
                    None
                }
            },
            Value::Equals(target, compared) => self.choice(target, compared, "==").map(|name| (name, None)),
            other => {
                self.error(other.span(), format!("{what} takes a bool field or method"));
                None
            }
        }
    }

    /// A Rust expression the view wrote, read as `want`: the name of the state's method that
    /// computes it, as (method, None); or for a row expression, which reads a row's item or
    /// index, (item, Some(method)): the method's value is that field of the row's record (the
    /// list's row record, built at the end of the check). The checker resolves the names it
    /// reads (fields of the state, the row's item and index) and reports the ones that aren't
    /// there; rustc checks the rest, at the expression's own tokens.
    fn expression(&mut self, expr: &syn::Expr, want: Want, what: &str, rows: bool) -> Option<(Ident, Option<Ident>)> {
        self.expression_named(expr, want, what, rows, None)
    }

    /// [`Self::expression`], its method named `base` (deduplicated) rather than after its words.
    fn expression_named(&mut self, expr: &syn::Expr, want: Want, what: &str, rows: bool, base: Option<String>) -> Option<(Ident, Option<Ident>)> {
        let screen = self.screen.clone()?;
        let mut ok = true;
        // Decision D10a: one expression, no blocks, closures or statements.
        for (span, found) in crate::expr::not_one_expression(expr) {
            self.error(
                span,
                format!("{found} can't go in a view expression: a view holds one Rust expression; move the logic into a `fn` on {screen}'s impl (`fn …(&self) -> T`) and call it here as `self.…()`"),
            );
            ok = false;
        }
        let mut known: Vec<String> = self.fields.iter().map(|(f, _)| f.to_string()).collect();
        known.extend(self.scopes.iter().flat_map(|s| std::iter::once(s.item.to_string()).chain(s.index.as_ref().map(Ident::to_string))));
        let mut fields: Vec<Ident> = Vec::new();
        let mut row: Option<usize> = None;
        for name in crate::expr::free_names(expr, &known) {
            let written = name.to_string();
            // `self.method()`, consts and enum variants (`SAVED`, `None`), `_`.
            if written == "self" || written.starts_with(|c: char| c.is_uppercase() || c == '_') {
                continue;
            }
            if let Some(at) = self.scopes.iter().rposition(|s| s.item == name || s.index.as_ref() == Some(&name)) {
                if row.is_some_and(|r| r != at) {
                    self.error(name.span(), format!("{what}: an expression reads one list's rows; `{name}` is another list's"));
                    ok = false;
                }
                row = Some(at);
                continue;
            }
            if self.fields.iter().any(|(f, _)| *f == name) {
                if !fields.contains(&name) {
                    fields.push(name);
                }
                continue;
            }
            if self.methods.iter().any(|m| m.name == name) {
                self.error(name.span(), format!("`{name}` is a method of {screen}: call it as `self.{name}()`"));
                ok = false;
                continue;
            }
            let mut names: Vec<String> = self.fields.iter().map(|(f, _)| f.to_string()).collect();
            names.extend(self.scopes.iter().flat_map(|s| std::iter::once(s.item.to_string()).chain(s.index.as_ref().map(Ident::to_string))));
            let guess = guess(&names, &written);
            self.error(
                name.span(),
                format!("no field `{name}` on {screen}{guess}{}; anything else an expression names needs its path (`crate::{name}`)", hint(&names)),
            );
            ok = false;
        }
        self.editor_expr(expr, &fields, row);
        if !ok {
            return None;
        }
        if row.is_some() && !rows {
            self.error(syn::spanned::Spanned::span(expr), format!("{what} can't read a row's item in an expression yet; give the row's record a field for it"));
            return None;
        }
        let binds: Vec<proc_macro2::TokenStream> = fields
            .iter()
            .map(|field| match self.field_types.iter().find(|(f, _)| f == field) {
                Some((_, ty)) if crate::expr::is_copy(ty) => quote::quote!(let #field = self.#field;),
                _ => quote::quote!(let #field = &self.#field;),
            })
            .collect();
        let (first, _) = crate::expr::ends(expr);
        let (ret, value, ty) = match want {
            Want::Bool => (quote::quote!(bool), crate::expr::as_bool(expr), ValueType::Bool),
            Want::Text => (quote::quote!(::std::string::String), crate::expr::as_text(expr), ValueType::String),
            Want::Number => (quote::quote!(f64), crate::expr::as_number(expr), ValueType::Double),
        };
        let tokens = quote::ToTokens::to_token_stream(expr).to_string();
        let list = row.map(|at| self.scopes[at].list.clone());
        let key = format!("{}/{}/{tokens}", list.as_ref().map(Ident::to_string).unwrap_or_default(), ty.rust_name());
        let read = |name: &Ident| match row {
            Some(at) => (self.scopes[at].item.clone(), Some(name.clone())),
            None => (name.clone(), None),
        };
        if let Some(existing) = self.exprs.iter().find(|e| e.key == key) {
            return Some(read(&existing.name));
        }
        let base = base.unwrap_or_else(|| format!("expr_{}", crate::expr::slug(expr)));
        let mut name = base.clone();
        let mut n = 1;
        while self.exprs.iter().any(|e| e.name == name) {
            n += 1;
            name = format!("{base}_{n}");
        }
        let name = Ident::new(&name, Span::call_site());
        // What a panic in it says (twinui's panic hook): the screen, the expression as written
        // and the view's line (file!() and line!() at the expression's first token).
        let (screen_name, code) = (screen.to_string(), crate::expr::written(expr));
        let site = quote::quote_spanned! {first=>
            let _running = ::twinui::__private::running(&::twinui::__private::Site {
                screen: #screen_name,
                kind: "view expression",
                code: #code,
                file: ::core::file!(),
                line: ::core::line!(),
                column: ::core::column!(),
            });
        };
        let attrs = quote::quote! {
            #[doc(hidden)]
            #[allow(unused_variables, unused_parens, clippy::all)]
        };
        let method = match row {
            Some(at) => {
                let scope = &self.scopes[at];
                let item = &scope.item;
                let item_ty = match scope.record {
                    Some(record) => {
                        let record = &self.records[record].name;
                        quote::quote!(#record)
                    }
                    None => quote::quote!(::std::string::String),
                };
                let index = scope.index.clone().map_or_else(|| quote::quote!(_), |i| quote::quote!(#i));
                quote::quote! {
                    #attrs
                    fn #name(&self, #item: &#item_ty, #index: usize) -> #ret {
                        #site
                        #(#binds)*
                        #value
                    }
                }
            }
            None => quote::quote! {
                #attrs
                fn #name(&self) -> #ret {
                    #site
                    #(#binds)*
                    #value
                }
            },
        };
        self.exprs.push(ExprMethod { name: name.clone(), key, ty, method, list });
        Some(read(&name))
    }

    /// What an `if` (or a value chosen by one) tests, `negated` for `!`: a bool field or method,
    /// a held record's bool, a row item's bool field, a comparison, or a Rust expression (one
    /// that reads a row is that row's).
    fn test(&mut self, value: &Value, negated: bool, what: &str) -> Option<Test> {
        if let Some(condition) = self.param_ref(value, ParamKind::Bool) {
            return Some(Test { condition, field: None, negated });
        }
        let (condition, field) = self.condition(value, what, true)?;
        Some(Test { condition, field, negated })
    }

    /// An attribute's value, or one chosen by the state: `if test { a } else { b }`, any number
    /// of `else if`s, with each branch a value the attribute takes (`fixed` reads one and
    /// reports what's wrong with it). With `number`, any other Rust expression is computed in
    /// Rust (an f64 getter).
    fn chosen<T>(&mut self, value: &Value, what: &str, number: bool, fixed: &mut dyn FnMut(&mut Self, &Value) -> Option<T>) -> Option<Chosen<T>> {
        let Value::Expr(expr) = value else { return fixed(self, value).map(Chosen::Fixed) };
        match &**expr {
            syn::Expr::If(choice) if crate::expr::is_choice(choice) => {
                let (negated, test) = crate::expr::test_value(&choice.cond);
                let test = self.test(&test, negated, what);
                let then = self.chosen(&crate::expr::branch_value(&choice.then_branch), what, number, fixed);
                let otherwise = match choice.else_branch.as_ref().map(|(_, e)| &**e) {
                    Some(syn::Expr::Block(block)) => self.chosen(&crate::expr::branch_value(&block.block), what, number, fixed),
                    Some(other) => self.chosen(&Value::Expr(Box::new(other.clone())), what, number, fixed),
                    None => None,
                };
                Some(Chosen::If(test?, Box::new(then?), Box::new(otherwise?)))
            }
            // `-4` is the view's number, not Rust's to compute.
            _ if number => match crate::expr::negative_number(expr) {
                Some(n) => fixed(self, &Value::Number(n, syn::spanned::Spanned::span(&**expr), false)).map(Chosen::Fixed),
                None => self.expression(expr, Want::Number, what, false).map(|(getter, _)| Chosen::Bound(getter)),
            },
            _ => fixed(self, value).map(Chosen::Fixed),
        }
    }

    /// Decision D10d: each list whose rows the view reads expressions of is shown as one
    /// generated record per row (`BoardTasksRow`: the item's fields, or a String item as
    /// `value`, then each expression's value), built by a method of the state; the stores get
    /// those instead of the items, so a row's values arrive together, with no index to read
    /// them at. Its fields replace the list's type in `fields`; the method's tokens are
    /// returned.
    fn row_records(&mut self, fields: &mut [Field], root: &mut Element) -> Vec<proc_macro2::TokenStream> {
        let Some(screen) = self.screen.clone() else { return Vec::new() };
        let mut lists: Vec<Ident> = Vec::new();
        for expr in &self.exprs {
            if let Some(list) = &expr.list {
                if !lists.contains(list) {
                    lists.push(list.clone());
                }
            }
        }
        let mut methods = Vec::new();
        let mut strings = Vec::new();
        for list in lists {
            let Some(field) = fields.iter_mut().find(|f| f.name == list) else { continue };
            let record_name = quote::format_ident!("{}{}Row", screen, crate::text::pascal(&list.to_string()));
            if self.records.iter().any(|r| r.name == record_name) {
                self.error(record_name.span(), format!("the record {record_name} is the generated row of `{list}` (its row expressions); rename yours"));
                continue;
            }
            let value = Ident::new("value", Span::call_site());
            let (base, item_fields): (Vec<(Ident, ValueType)>, bool) = match field.ty {
                ValueType::RecordList(record) => (self.records[record].fields.clone(), true),
                _ => (vec![(value.clone(), ValueType::String)], false),
            };
            let computed: Vec<(Ident, ValueType)> = self.exprs.iter().filter(|e| e.list.as_ref() == Some(&list)).map(|e| (e.name.clone(), e.ty)).collect();
            let all: Vec<(Ident, ValueType)> = base.iter().chain(&computed).cloned().collect();
            let decls = all.iter().map(|(name, ty)| {
                let ty = match ty {
                    ValueType::String => quote::quote!(::std::string::String),
                    ValueType::OptString => quote::quote!(::std::option::Option<::std::string::String>),
                    ValueType::Bool => quote::quote!(bool),
                    ValueType::Int => quote::quote!(i32),
                    _ => quote::quote!(f64),
                };
                quote::quote!(pub #name: #ty)
            });
            let doc = format!("A row of `{list}` as the view shows it: the item's fields and its row expressions' values (generated).");
            let item: ItemStruct = syn::parse_quote! {
                #[doc = #doc]
                pub struct #record_name { #(#decls,)* }
            };
            let copies = base.iter().map(|(name, _)| {
                if item_fields {
                    quote::quote!(#name: ::std::clone::Clone::clone(&item.#name))
                } else {
                    quote::quote!(#name: ::std::clone::Clone::clone(item))
                }
            });
            let values = computed.iter().map(|(name, _)| quote::quote!(#name: self.#name(item, index)));
            let method = quote::format_ident!("expr_rows_{}", list);
            let path = &field.path;
            methods.push(quote::quote! {
                #[doc(hidden)]
                #[allow(clippy::all)]
                fn #method(&self) -> ::std::vec::Vec<#record_name> {
                    self.#(#path).*.iter().enumerate().map(|(index, item)| #record_name { #(#copies,)* #(#values,)* }).collect()
                }
            });
            self.records.push(Record { name: record_name, item, fields: all, held: false });
            field.ty = ValueType::RecordList(self.records.len() - 1);
            field.rows = Some(method);
            if !item_fields {
                strings.push(list);
            }
        }
        // A String row's item is its record's `value` now.
        if !strings.is_empty() {
            root.rows_of_strings(&strings, &[]);
        }
        methods
    }

    /// `t("ns:key", name: value, …)`: the key and the argument names checked against the
    /// crate's catalog. Without arguments the platforms look it up; with them
    /// it's a method of the state that formats it, as a Text expression is (so it's re-read
    /// when what it names changes, and a row's reads the row).
    fn translated(&mut self, key: &LitStr, args: &[(Ident, Value)], what: &str) -> Option<TextSource> {
        let checked = self.check_key(key, args);
        if args.is_empty() {
            return checked.then(|| TextSource::Translated(key.value()));
        }
        let expr = self.format_call(key, args)?;
        if !checked {
            return None;
        }
        let base = format!("t_{}", snake_words(&key.value()));
        match self.expression_named(&expr, Want::Text, what, true, Some(base))? {
            (name, None) => Some(TextSource::Bound(Binding::Getter(name, ValueType::String))),
            (item, Some(field)) => Some(TextSource::Bound(Binding::ItemField(item, field, ValueType::String))),
        }
    }

    /// Reports what the catalog says is wrong with `key` and these arguments; true if nothing.
    fn check_key(&mut self, key: &LitStr, args: &[(Ident, Value)]) -> bool {
        let Some(catalog) = self.catalog.clone() else {
            if self.no_catalog {
                self.error(key.span(), crate::i18n::no_catalog(&key.value()));
            }
            return !self.no_catalog;
        };
        let names: Vec<String> = args.iter().map(|(n, _)| n.to_string()).collect();
        let problems = catalog.check(&key.value(), &names);
        for (at, message) in &problems {
            let span = at.map_or_else(|| key.span(), |i| args[i].0.span());
            self.error(span, message);
        }
        problems.is_empty()
    }

    /// `::twinui::i18n::format("ns:key", &[("name", arg(&(value))), …])`, each value as Rust:
    /// a field or row item by name, a getter called, a literal, a nested t(…), an expression.
    fn format_call(&mut self, key: &LitStr, args: &[(Ident, Value)]) -> Option<syn::Expr> {
        let mut pairs = Vec::new();
        for (name, value) in args {
            let value = match value {
                Value::Str(lit) => quote::quote!(#lit),
                Value::Number(n, span, _) => {
                    let mut lit = proc_macro2::Literal::f64_unsuffixed(*n);
                    lit.set_span(*span);
                    quote::quote!(#lit)
                }
                Value::Ident(ident) if !self.fields.iter().any(|(f, _)| f == ident) && self.methods.iter().any(|m| m.name == *ident) => {
                    self.note_name(ident, true, false);
                    quote::quote!(self.#ident())
                }
                Value::Ident(ident) => quote::quote!(#ident),
                Value::Path(item, field) => quote::quote!(#item.#field),
                Value::Translated(inner, inner_args) => {
                    if !self.check_key(inner, inner_args) {
                        return None;
                    }
                    let call = self.format_call(inner, inner_args)?;
                    quote::quote!(#call)
                }
                Value::Expr(expr) => quote::quote!(#expr),
                other => {
                    self.error(other.span(), "a t() argument is a value: a field, a getter, `item.field`, a literal, t(…), or a Rust expression");
                    return None;
                }
            };
            let label = name.to_string();
            pairs.push(quote::quote_spanned!(name.span()=> (#label, ::twinui::__private::arg(&(#value)))));
        }
        syn::parse2(quote::quote!(::twinui::i18n::format(#key, &[#(#pairs),*]))).ok()
    }

    /// For the editor alone: `expr` in a method where every field of the state is a local (the
    /// ones it names bound with its own tokens, so rename and go to definition reach the view),
    /// so completion inside it offers them. Noted with the view's names (a [`ViewRef`]), so it's
    /// emitted first in the expansion whether the screen checks or not, as completion needs.
    fn editor_expr(&mut self, expr: &syn::Expr, named: &[Ident], row: Option<usize>) {
        let Some(screen) = self.screen.clone() else { return };
        let name = quote::format_ident!("__twinui_editor_{}", self.refs.iter().filter(|r| matches!(r, ViewRef::Expr(_))).count());
        let binds = self.fields.iter().map(|(field, _)| {
            let local = named.iter().find(|n| *n == field).cloned().unwrap_or_else(|| {
                let mut local = field.clone();
                local.set_span(Span::call_site());
                local
            });
            // As the real method binds it (`expression`): a Copy field by value, so
            // `count >= 0` types the same in the editor as in the build.
            match self.field_types.iter().find(|(f, _)| f == field) {
                Some((_, ty)) if crate::expr::is_copy(ty) => quote::quote!(let #local = self.#local;),
                _ => quote::quote!(let #local = &self.#local;),
            }
        });
        let body = match row.map(|at| &self.scopes[at]) {
            Some(scope) => {
                let (list, item) = (&scope.list, &scope.item);
                let index = scope.index.clone().map_or_else(|| quote::quote!(_), |i| quote::quote!(#i));
                quote::quote!(for (#index, #item) in self.#list.iter().enumerate() { let _ = #expr; })
            }
            None => quote::quote!(let _ = #expr;),
        };
        self.refs.push(ViewRef::Expr(quote::quote! {
            impl #screen {
                fn #name(&self) {
                    #(#binds)*
                    #body
                }
            }
        }));
    }

    /// `role == "editor"` (`op` "==") or `set(role, "editor")` (`op` "set"): the method the
    /// model gets for it, `role_is_editor` or `set_role_to_editor`.
    fn choice(&mut self, target: &Value, value: &Value, op: &str) -> Option<Ident> {
        let shown = match target {
            Value::Path(item, field) => format!("{item}.{field}"),
            Value::Ident(name) => name.to_string(),
            _ => "…".to_string(),
        };
        let usage = if op == "==" { format!("`{shown} == \"…\"`") } else { format!("`set({shown}, \"…\")`") };
        let (name, path, ty) = match target {
            Value::Ident(name) if !self.scopes.iter().any(|s| s.item == *name || s.index.as_ref() == Some(name)) => match self.field(name) {
                Some(ty) => (name.clone(), vec![name.clone()], ty),
                None => {
                    let candidates = self.names_of_type(ValueType::String);
                    self.error(name.span(), format!("no field `{name}` on the screen's struct for {usage}{}", hint(&candidates)));
                    return None;
                }
            },
            Value::Path(holder, field) => match self.held_path(holder, field) {
                Some(Some((name, ty))) => (name, vec![holder.clone(), field.clone()], Some(ty)),
                Some(None) => return None,
                None => {
                    self.error(holder.span(), format!("{usage} takes a String field of the screen's struct, or of a record it holds (`form.role`)"));
                    return None;
                }
            },
            other => {
                self.error(other.span(), format!("{usage} takes a String field of the screen's struct, or of a record it holds (`form.role`)"));
                return None;
            }
        };
        if ty != Some(ValueType::String) {
            let actual = ty.map_or("a type views can't bind", ValueType::rust_name);
            self.error(target.span(), format!("{usage} takes a String field, but `{shown}` is {actual}"));
            return None;
        }
        let Value::Str(lit) = value else {
            self.error(value.span(), format!("{usage} takes a string literal"));
            return None;
        };
        let value = lit.value();
        let slug: String = value.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
        let slug = if slug.is_empty() { "empty".to_string() } else { slug };
        let name = name.to_string().replace("r#", "");
        let (method, list) = if op == "==" {
            (format!("{name}_is_{slug}"), &mut self.compares)
        } else {
            (format!("set_{name}_to_{slug}"), &mut self.assigns)
        };
        match list.iter().find(|c| c.name == method) {
            Some(c) if c.path == path && c.value == value => {}
            Some(c) => {
                let message = format!("{usage} with \"{value}\" and with \"{}\" would both be the model's `{method}`; use values that differ in letters or digits", c.value);
                self.error(lit.span(), message);
                return None;
            }
            None => list.push(Choice { name: Ident::new(&method, lit.span()), path, value }),
        }
        Some(Ident::new(&method, lit.span()))
    }

    /// What Text or a Canvas's value shows: a field or `&self` method of a shown type
    /// (String, Option<String>, i32, f64), a List row's String item, or a field of its record.
    /// A test ID: a string literal, or a String to bind (a field, getter, or row item field).
    fn test_id(&mut self, value: &Value) -> Option<TextSource> {
        if let Some(param) = self.param_ref(value, ParamKind::Id) {
            return Some(TextSource::Bound(Binding::Field(param, ValueType::String)));
        }
        match value {
            Value::Str(lit) => Some(TextSource::Literal(lit.value())),
            Value::Translated(key, args) => self.translated(key, args, "`id:`"),
            other => match self.text_binding(other)? {
                binding @ (Binding::Field(_, ValueType::String)
                | Binding::Getter(_, ValueType::String)
                | Binding::Item(_)
                | Binding::ItemField(_, _, ValueType::String)) => Some(TextSource::Bound(binding)),
                _ => {
                    self.error(other.span(), "`id:` takes a string literal or a String to bind");
                    None
                }
            },
        }
    }

    fn text_binding(&mut self, value: &Value) -> Option<Binding> {
        let name = match value {
            Value::Expr(expr) => return self.text_expression(expr),
            Value::Ident(name) => name,
            Value::Path(item, field) => {
                return match self.held_path(item, field) {
                    // Decision D10c: Rust writes the number, as it does an expression's.
                    Some(Some((_, ty))) if ty.is_formatted() => self.number_text(quote::quote!(#item.#field)),
                    Some(Some((name, ty))) if ty.is_shown() => {
                        self.used_fields.push((name.clone(), ty, false));
                        Some(Binding::Field(name, ty))
                    }
                    Some(Some((_, ty))) => {
                        self.error(field.span(), format!("`{item}.{field}` is {}; Text shows a String, Option<String>, a number, a twinui::Date or a twinui::Time", ty.rust_name()));
                        None
                    }
                    Some(None) => None,
                    None => self.item_field(item, field),
                };
            }
            other => {
                self.error(other.span(), "expected a string literal or something to show");
                return None;
            }
        };
        if let Some(scope) = self.scopes.iter().rev().find(|s| s.item == *name) {
            if let Some(record) = scope.record {
                let fields: Vec<String> = self.records[record].fields.iter().map(|(f, _)| format!("{name}.{f}")).collect();
                self.error(name.span(), format!("`{name}` is a {}: show one of its fields{}", self.records[record].name, hint(&fields)));
                return None;
            }
            return Some(Binding::Item(name.clone()));
        }
        if self.scopes.iter().any(|s| s.index.as_ref() == Some(name)) {
            self.error(name.span(), format!("`{name}` is a row index; show a String instead"));
            return None;
        }
        if let Some(ty) = self.field(name) {
            return match ty {
                Some(ty) if ty.is_formatted() => {
                    let path = if self.loadables.contains(name) { quote::quote!(#name.value) } else { quote::quote!(#name) };
                    self.number_text(path)
                }
                Some(ty) if ty.is_shown() => {
                    self.used_fields.push((name.clone(), ty, false));
                    Some(Binding::Field(name.clone(), ty))
                }
                _ => {
                    let actual = ty.map_or("a type views can't bind", ValueType::rust_name);
                    self.error(name.span(), format!("`{name}` is {actual}; Text shows a String, Option<String>, a number, a twinui::Date or a twinui::Time"));
                    None
                }
            };
        }
        match self.method(name) {
            Some(MethodKind::Getter(ty)) if ty.is_formatted() => self.number_text(quote::quote!(self.#name())),
            Some(MethodKind::Getter(ty)) if ty.is_shown() => {
                self.used_getters.push(name.clone());
                Some(Binding::Getter(name.clone(), ty))
            }
            Some(kind) => {
                let why = match kind {
                    MethodKind::Other(why) => why,
                    _ => "it doesn't return a String, Option<String>, i32 or f64",
                };
                self.error(name.span(), format!("`{name}` can't be shown: {why}; use `fn {name}(&self) -> String`"));
                None
            }
            // A constant (`SCHEMA_VERSION`): Rust's, as in an expression.
            None if name.to_string().starts_with(|c: char| c.is_uppercase()) => self.text_expression(&syn::parse_quote!(#name)),
            None => {
                let mut candidates: Vec<String> =
                    self.fields.iter().filter(|(_, ty)| ty.is_some_and(ValueType::is_shown)).map(|(f, _)| f.to_string()).collect();
                candidates.extend(
                    self.methods
                        .iter()
                        .filter(|m| matches!(m.kind, MethodKind::Getter(ty) if ty.is_shown()))
                        .map(|m| m.name.to_string()),
                );
                candidates.extend(self.scopes.iter().map(|s| s.item.to_string()));
                self.error(name.span(), format!("no field, method or list item named `{name}` to show{}", hint(&candidates)));
                None
            }
        }
    }

    /// A fraction (0 to 1) the view fills by (`progress:`, Progress): an f64 field or method, or
    /// a Rust expression of a number (`checked as f64 / total as f64`). The store's getter.
    fn fraction(&mut self, value: &Value, what: &str) -> Option<Ident> {
        match value {
            Value::Ident(name) => {
                match (self.field(name), self.method(name)) {
                    (Some(Some(ValueType::Double)), _) => self.used_fields.push((name.clone(), ValueType::Double, false)),
                    (_, Some(MethodKind::Getter(ValueType::Double))) => self.used_getters.push(name.clone()),
                    _ => self.error(name.span(), format!("{what} takes an f64 field, `fn {name}(&self) -> f64` or an expression (0 to 1)")),
                }
                Some(name.clone())
            }
            Value::Expr(expr) => self.expression(expr, Want::Number, what, false).map(|(getter, _)| getter),
            other => {
                self.error(other.span(), format!("{what} takes an f64 field or method, or an expression (0 to 1)"));
                None
            }
        }
    }

    /// A Rust expression shown as text: a getter of its String, or a row's (a field of the row
    /// record).
    fn text_expression(&mut self, expr: &syn::Expr) -> Option<Binding> {
        match self.expression(expr, Want::Text, "Text", true)? {
            (name, None) => Some(Binding::Getter(name, ValueType::String)),
            (item, Some(field)) => Some(Binding::ItemField(item, field, ValueType::String)),
        }
    }

    /// A number the view shows (a field, a method, a row's field), written by Rust as a view
    /// expression's would be: `1.0` shows `1` either way (decision D10c).
    fn number_text(&mut self, tokens: proc_macro2::TokenStream) -> Option<Binding> {
        let expr: syn::Expr = syn::parse2(tokens).ok()?;
        self.text_expression(&expr)
    }

    /// `note.text` in a List row whose items are records.
    /// `if item.field`: a bool field of a row's record.
    fn bool_item_field(&mut self, item: &Ident, field: &Ident) {
        let Some(scope) = self.scopes.iter().rev().find(|s| s.item == *item) else {
            self.error(item.span(), format!("`{item}` isn't a row's item"));
            return;
        };
        let Some(record) = scope.record else {
            self.error(field.span(), format!("`{item}` is a String; it has no fields"));
            return;
        };
        self.record_field_name(field);
        let record = &self.records[record];
        self.refs.push(ViewRef::RecordField(record.name.clone(), field.clone()));
        if !record.fields.iter().any(|(f, ty)| f == field && *ty == ValueType::Bool) {
            let bools: Vec<String> = record.fields.iter().filter(|(_, ty)| *ty == ValueType::Bool).map(|(f, _)| f.to_string()).collect();
            let message = format!("`if {item}.{field}` takes a bool field of {}{}", record.name, hint(&bools));
            self.error(field.span(), message);
        }
    }

    fn item_field(&mut self, item: &Ident, field: &Ident) -> Option<Binding> {
        let Some(scope) = self.scopes.iter().rev().find(|s| s.item == *item) else {
            self.error(item.span(), format!("`{item}` isn't a List row's item"));
            return None;
        };
        let Some(record) = scope.record else {
            self.error(field.span(), format!("`{item}` is a String; it has no fields"));
            return None;
        };
        self.record_field_name(field);
        let record = &self.records[record];
        self.refs.push(ViewRef::RecordField(record.name.clone(), field.clone()));
        match record.fields.iter().find(|(f, _)| f == field) {
            Some((_, ty)) if ty.is_formatted() => self.number_text(quote::quote!(#item.#field)),
            Some((_, ty)) if ty.is_shown() => Some(Binding::ItemField(item.clone(), field.clone(), *ty)),
            Some(_) => {
                self.error(field.span(), format!("`{item}.{field}` is a bool; Text shows a String, Option<String>, a number, a twinui::Date or a twinui::Time"));
                None
            }
            None => {
                let fields: Vec<String> = record.fields.iter().map(|(f, _)| f.to_string()).collect();
                let message = format!("{} has no field `{field}`{}", record.name, hint(&fields));
                self.error(field.span(), message);
                None
            }
        }
    }

    /// One argument of a Native view: state (any type), `bind(field)`, an action, or a literal.
    fn native_arg(&mut self, value: &Value) -> Option<NativeArg> {
        match value {
            Value::Str(lit) => Some(NativeArg::Str(lit.value())),
            Value::Number(n, span, _) if !n.is_finite() || n.abs() > MOST => {
                self.error(*span, format!("{n} is too big: at most {MOST}"));
                None
            }
            Value::Number(n, ..) => Some(NativeArg::Number(*n)),
            Value::Call(bind, args) if bind == "bind" => {
                let [field] = &args[..] else {
                    self.error(bind.span(), "`bind(field)` takes one field of the screen's struct");
                    return None;
                };
                match self.field(field) {
                    Some(Some(ty)) => {
                        self.used_fields.push((field.clone(), ty, true));
                        Some(NativeArg::Bind(field.clone(), ty))
                    }
                    _ => {
                        self.error(field.span(), format!("`bind({field})` takes a field of the screen's struct of a type views bind"));
                        None
                    }
                }
            }
            Value::Call(..) => self.action(value).map(NativeArg::Action),
            Value::Path(item, field) => {
                // `form.name`, or a Loadable's `loaded.error`: a field of the state.
                if let Some(found) = self.held_path(item, field) {
                    let (name, ty) = found?;
                    self.used_fields.push((name.clone(), ty, false));
                    return Some(NativeArg::Value(Binding::Field(name, ty)));
                }
                let Some(scope) = self.scopes.iter().rev().find(|s| s.item == *item) else {
                    self.error(item.span(), format!("`{item}` isn't a row's item, or a record the state holds"));
                    return None;
                };
                let Some(record) = scope.record else {
                    self.error(field.span(), format!("`{item}` is a String; it has no fields"));
                    return None;
                };
                self.record_field_name(field);
                let record = &self.records[record];
                match record.fields.iter().find(|(f, _)| f == field) {
                    Some((_, ty)) => Some(NativeArg::Value(Binding::ItemField(item.clone(), field.clone(), *ty))),
                    None => {
                        let message = format!("{} has no field `{field}`", record.name);
                        self.error(field.span(), message);
                        None
                    }
                }
            }
            Value::Ident(name) => {
                if self.scopes.iter().any(|s| s.item == *name && s.record.is_none()) {
                    return Some(NativeArg::Value(Binding::Item(name.clone())));
                }
                if let Some(ty) = self.field(name) {
                    let Some(ty) = ty else {
                        self.error(name.span(), format!("`{name}` is of a type views can't bind"));
                        return None;
                    };
                    self.used_fields.push((name.clone(), ty, false));
                    return Some(NativeArg::Value(Binding::Field(name.clone(), ty)));
                }
                match self.method(name) {
                    Some(MethodKind::Getter(ty)) => {
                        self.used_getters.push(name.clone());
                        Some(NativeArg::Value(Binding::Getter(name.clone(), ty)))
                    }
                    _ => self.action(value).map(NativeArg::Action),
                }
            }
            other => {
                self.error(other.span(), "a Native view takes state, `bind(field)`, an action, a string or a number");
                None
            }
        }
    }

    fn action(&mut self, value: &Value) -> Option<ActionRef> {
        if let Some(param) = self.param_ref(value, ParamKind::Action) {
            return Some(ActionRef::Plain(param));
        }
        let (name, args) = match value {
            Value::Ident(name) => (name, &[][..]),
            Value::Call(name, args) => (name, &args[..]),
            Value::Set(target, assigned) => return self.choice(target, assigned, "set").map(ActionRef::Plain),
            other => {
                self.error(other.span(), "expected an action: the name of a `fn …(&mut self)` method");
                return None;
            }
        };
        let kind = match self.method(name) {
            Some(kind) => kind,
            None => {
                let candidates: Vec<_> = self
                    .methods
                    .iter()
                    .filter(|m| matches!(m.kind, MethodKind::Action { .. }))
                    .map(|m| m.name.to_string())
                    .collect();
                self.error(name.span(), format!("no method `{name}` in the screen's impl{}", hint(&candidates)));
                return None;
            }
        };
        match (kind, args) {
            (MethodKind::Action { with_index: false }, []) => {
                self.used_actions.push(name.clone());
                Some(ActionRef::Plain(name.clone()))
            }
            (MethodKind::Action { with_index: true }, [arg]) => {
                if self.scopes.iter().any(|s| s.index.as_ref() == Some(arg)) {
                    self.used_actions.push(name.clone());
                    Some(ActionRef::WithIndex(name.clone(), arg.clone()))
                } else {
                    self.error(arg.span(), format!("`{arg}` isn't a List row index; bind one with `List(items) |item, {arg}| {{ … }}`"));
                    None
                }
            }
            (MethodKind::Action { with_index: true }, _) => {
                self.error(name.span(), format!("`{name}` takes a row index: call it as `{name}(index)` inside a List row"));
                None
            }
            (MethodKind::Action { with_index: false }, _) => {
                self.error(name.span(), format!("`{name}` takes no arguments"));
                None
            }
            (MethodKind::Move, _) => {
                self.error(name.span(), format!("`{name}` takes (from, to): give it to a `for` as `reorder: {name}`"));
                None
            }
            (MethodKind::Other(why), _) => {
                self.error(name.span(), format!("`{name}` can't be an action: {why}"));
                None
            }
            (_, _) => {
                self.error(name.span(), format!("`{name}` can't be an action: actions take `&mut self` (and optionally `index: u32`) and return nothing"));
                None
            }
        }
    }

    /// A tab screen's view: `Tabs { Tab(Screen, title: …, icon: "…", badge: …) … }`. Each tab is
    /// the root of a stack of its own; its screen is a screen of the crate without parameters
    /// (rustc says so: the model reads its `ROUTE`).
    fn tabs(&mut self, node: &Node) -> Vec<Tab> {
        self.refs.push(ViewRef::Element(node.kind.clone()));
        let mut args = Args::new(node);
        let _ = args.read(self);
        args.finish(self, "Tabs", &node.kind);
        let mut tabs = Vec::new();
        for child in &node.children {
            if child.kind != "Tab" || child.condition.is_some() {
                self.error(child.kind.span(), "Tabs holds Tabs only: `Tab(Screen, title: …, icon: \"…\")`, each the root of a stack of its own");
                continue;
            }
            self.refs.push(ViewRef::Element(child.kind.clone()));
            let mut args = Args::new(child);
            let screen = args.ident(self, "the tab's screen (a screen of the crate, by its name)");
            let mut a = args.read(self);
            let title = a.words("title");
            let icon = a.own("icon").and_then(|value| {
                self.chosen(&value, "`icon:`", false, &mut |checker, value| match value {
                    Value::Str(lit) => {
                        let name = lit.value();
                        match ICONS.iter().chain(EXTENDED_ICONS).find(|(sf, _)| *sf == name) {
                            Some((_, material)) => Some(Symbol { name, material }),
                            None => {
                                let names: Vec<&str> = ICONS.iter().chain(EXTENDED_ICONS).map(|(sf, _)| *sf).collect();
                                checker.error(lit.span(), format!("no icon \"{name}\"; twinui has: {}", names.join(", ")));
                                None
                            }
                        }
                    }
                    other => {
                        checker.error(other.span(), "`icon:` takes a symbol's name, or `if … { \"a\" } else { \"b\" }`");
                        None
                    }
                })
            });
            let badge = a.own("badge").and_then(|value| match value {
                Value::Str(lit) => Some(TextSource::Literal(lit.value())),
                Value::Translated(key, args) => self.translated(&key, &args, "`badge:`"),
                other => self.text_binding(&other).map(TextSource::Bound),
            });
            args.finish(self, "Tab", &child.kind);
            if !child.children.is_empty() {
                self.error(child.kind.span(), "a Tab has no children: its screen's view is what it shows");
            }
            if title.is_none() {
                self.error(child.kind.span(), "a Tab needs `title:`: the tab bar shows it, and it's what VoiceOver and TalkBack read");
            }
            if icon.is_none() && !args_has(child, "icon") {
                self.error(child.kind.span(), "a Tab needs `icon:` (an Icon's symbol name): Material's NavigationBar and iOS's tab bar show one");
            }
            if let (Some(screen), Some(title), Some(icon)) = (screen, title, icon) {
                if tabs.iter().any(|t: &Tab| t.screen == screen) {
                    self.error(screen.span(), format!("{screen} is a tab already: each tab is a stack of its own, rooted at a different screen"));
                }
                if self.screen.as_ref() == Some(&screen) {
                    self.error(screen.span(), "a tab screen can't be one of its own tabs");
                }
                tabs.push(Tab { screen, title, icon, badge });
            }
        }
        if tabs.len() < 2 && self.errors.is_empty() {
            self.error(node.kind.span(), "Tabs needs at least two Tabs (with one, show the screen itself)");
        }
        tabs
    }

    fn element(&mut self, node: &Node) -> Element {
        let kind = node.kind.to_string();
        if let Some(component) = self.components.iter().find(|c| c.name == kind).cloned() {
            return self.expand(node, &component);
        }
        if let Some(index) = kind.strip_prefix(SLOT).and_then(|i| i.parse().ok()) {
            // What's put here sits on the fills around it, but is written where the use is, where
            // the function's parameters aren't: a parameter that chooses a fill is written in.
            for test in self.content.iter().flat_map(Chosen::tests).cloned().collect::<Vec<_>>() {
                self.reject_param(&test.condition);
            }
            self.slot_content.push((index, self.content.clone()));
            return Element::Slot(index);
        }
        // A use's child, put in its component's body: checked as where the use is.
        if let Some((expanding, scopes)) = kind.strip_prefix(FILL).and_then(|at| at.split_once('_')) {
            let (expanding, scopes): (usize, usize) = (expanding.parse().expect("a depth"), scopes.parse().expect("a depth"));
            let inner_expanding = self.expanding.split_off(expanding.min(self.expanding.len()));
            let inner_scopes = self.scopes.split_off(scopes.min(self.scopes.len()));
            let element = self.element(&node.children[0]);
            self.expanding.extend(inner_expanding);
            self.scopes.extend(inner_scopes);
            return element;
        }
        if kind == crate::ast::CHILDREN {
            self.error(node.kind.span(), "`children` goes in a component's body, where the children of each use go");
            return Element::Spacer;
        }
        // One spelling per meaning (decision D9e); it's still read, for what else is wrong.
        if kind == "Stack" {
            self.error(node.kind.span(), "`Stack` is `Box` now");
            return self.element(&Node { kind: Ident::new("Box", node.kind.span()), ..node.clone() });
        }
        // What the view doesn't say comes from theme.toml: the element's `look:`, then
        // [defaults.<Element>].
        if let Some(node) = self.with_theme(node) {
            return self.element(&node);
        }
        if kind != "if" && kind != "for" {
            self.refs.push(ViewRef::Element(node.kind.clone()));
        }
        if self.in_text && kind != "if" && kind != "for" && kind != "Span" {
            self.error(node.kind.span(), format!("a Text's block holds Spans (and `for` and `if` around them), not {kind}"));
        }
        let mut args = Args::new(node);
        args.from_theme = std::mem::take(&mut self.from_theme);
        // Any element can carry a test ID, for UI tests (Maestro, Espresso, XCUITest).
        let id = args.named("id").and_then(|value| self.test_id(&value));
        let mut style = Modifiers::default();
        let mut element = match kind.as_str() {
            "if" => {
                let (negated, value) = node.condition.clone().expect("if has a condition");
                let test = self.test(&value, negated, "`if`").unwrap_or_else(|| Test { condition: node.kind.clone(), field: None, negated });
                let then = self.children(node);
                let otherwise = node.else_children.iter().map(|c| self.element(c)).collect();
                Element::If { test, then, otherwise }
            }
            "for" => {
                let field = match args.positional.next() {
                    Some(Value::Ident(field)) => field.clone(),
                    // A component's parameter, given something else.
                    other => {
                        let span = other.map_or(node.kind.span(), Value::span);
                        self.error(span, "`for` goes over a Vec<String> or Vec of records field of the state, by name");
                        return Element::Spacer;
                    }
                };
                let mut record = None;
                match self.field(&field) {
                    Some(Some(ty)) if ty.is_list() => {
                        self.used_fields.push((field.clone(), ty, false));
                        if let ValueType::RecordList(r) = ty {
                            record = Some(r);
                        }
                    }
                    _ => self.error(field.span(), format!("`for` goes over a Vec<String> or Vec of records field; `{field}` isn't one")),
                }
                let item = node.bindings[0].clone();
                let index = node.bindings.get(1).cloned();
                let mut a = args.read(self);
                let reorder = match a.own("reorder") {
                    Some(Value::Ident(name)) if matches!(self.method(&name), Some(MethodKind::Move)) => {
                        self.used_actions.push(name.clone());
                        Some(name)
                    }
                    Some(other) => {
                        self.error(other.span(), "`reorder:` takes the name of a `fn …(&mut self, from: u32, to: u32)` action: a row dragged from `from` to `to`");
                        None
                    }
                    None => None,
                };
                self.scopes.push(Scope { item: item.clone(), index: index.clone(), record, list: field.clone() });
                let children = self.children(node);
                self.scopes.pop();
                Element::For { field, item, index, reorder, children }
            }
            "Icon" => {
                let none = || Chosen::Fixed(Symbol { name: String::new(), material: "" });
                let mut symbol = |checker: &mut Self, value: &Value| match value {
                    Value::Str(lit) => {
                        let name = lit.value();
                        match ICONS.iter().chain(EXTENDED_ICONS).find(|(sf, _)| *sf == name) {
                            Some((_, material)) => Some(Symbol { name, material }),
                            None => {
                                let names: Vec<&str> = ICONS.iter().chain(EXTENDED_ICONS).map(|(sf, _)| *sf).collect();
                                checker.error(lit.span(), format!("no icon \"{name}\"; twinui has: {}", names.join(", ")));
                                None
                            }
                        }
                    }
                    other => {
                        checker.error(other.span(), "Icon takes a symbol name, or a String to bind");
                        None
                    }
                };
                let (symbol, bound) = match args.positional(self, "the symbol's name") {
                    // A component's parameter: the symbol, passed (Compose: its ImageVector).
                    Some(value) if self.param_ref(&value, ParamKind::Icon).is_some() => {
                        (none(), Some(Binding::Field(self.param_ref(&value, ParamKind::Icon).expect("a parameter"), ValueType::String)))
                    }
                    // A literal, or literals chosen by the state.
                    Some(value @ Value::Str(_)) => (self.chosen(&value, "Icon", false, &mut symbol).unwrap_or_else(none), None),
                    Some(Value::Expr(expr)) if matches!(&*expr, syn::Expr::If(choice) if crate::expr::is_choice(choice)) => {
                        (self.chosen(&Value::Expr(expr), "Icon", false, &mut symbol).unwrap_or_else(none), None)
                    }
                    Some(other) => match self.text_binding(&other) {
                        Some(binding @ (Binding::Field(_, ValueType::String) | Binding::Getter(_, ValueType::String) | Binding::Item(_) | Binding::ItemField(_, _, ValueType::String))) => (none(), Some(binding)),
                        _ => {
                            self.error(other.span(), "Icon takes a symbol name, or a String to bind");
                            (none(), None)
                        }
                    },
                    None => (none(), None),
                };
                let mut a = args.read(self);
                let label = a.words("label");
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, false);
                let size = a.number("size").unwrap_or(Chosen::Fixed(20.0));
                let color = a.color("color").or_else(|| self.leaf_color(style.background.as_ref()));
                let decorative = a.flag("decorative");
                if label.is_none() && !decorative {
                    self.error(node.kind.span(), "Icon needs `label: \"…\"` for VoiceOver and TalkBack, or `decorative: true`");
                }
                self.no_children(node);
                Element::Icon { symbol, bound, size, color, label }
            }
            // A Card is a Column with the `card` look, which with_theme gave it.
            "Column" | "Card" => {
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                let gap = a.number("gap").unwrap_or(Chosen::Fixed(8.0));
                let center = a.keyword("align").as_deref() == Some("center") || style.frame.is_some();
                let progress = a.fraction("progress");
                let progress_color = a.color("progress_color").or_else(|| self.role("primary")).unwrap_or_else(|| Chosen::Fixed(PLATFORM_ACCENT.into()));
                style.progress = progress.map(|p| (p, progress_color));
                self.fills(node, &args, &mut a, &mut style, false);
                let children = self.children_on(node, style.background.as_ref());
                Element::Column { gap, center, children }
            }
            "Scroll" => {
                if self.scrolls > 0 {
                    // Compose throws when a scroll is measured with no end (IllegalStateException).
                    self.error(node.kind.span(), "a Scroll can't be inside a Scroll or a List: it would have no end to scroll to; one scroll goes around all of it");
                }
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                let gap = a.number("gap").unwrap_or(Chosen::Fixed(8.0));
                let center = a.keyword("align").as_deref() == Some("center");
                let scrolled = match a.own("scrolled") {
                    Some(Value::Ident(field)) => {
                        self.bind_field(&field, ValueType::Bool, true, "Scroll");
                        Some(field)
                    }
                    Some(other) => {
                        self.error(other.span(), "`scrolled:` takes a bool field");
                        None
                    }
                    None => None,
                };
                self.scrolls += 1;
                let children = self.children_on(node, style.background.as_ref());
                self.scrolls -= 1;
                Element::Scroll { gap, center, scrolled, children }
            }
            "Row" => {
                // `align:` is across, as on every other element (a row's children: top, or the
                // middle by default); `justify:` is along the row.
                // `align: center` is an error, not a no-op (decisions D5: one spelling per
                // meaning), so the keyword takes only `top`.
                if let Some((_, value)) = node.named.iter().find(|(n, v)| n == "align" && matches!(v, Value::Ident(i) if i == "center")) {
                    self.error(value.span(), "a Row's `align:` places its children across it (top, or center: the default); to center them along the row, write `justify: center`");
                    args.named("align");
                }
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                let gap = a.number("gap").unwrap_or(Chosen::Fixed(8.0));
                let align = a.keyword("align");
                let justify = a.keyword("justify");
                let stacks = a.flag("stacks");
                let centered = justify.as_deref() == Some("center");
                let (center, top) = (centered || style.frame.is_some(), align.as_deref() == Some("top"));
                // What's centered along its own width needs a width to be centered in.
                self.fills(node, &args, &mut a, &mut style, centered);
                let children = self.children_on(node, style.background.as_ref());
                Element::Row { gap, center, top, stacks, children }
            }
            "Box" => {
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, false);
                let align = match a.keyword("align").as_deref() {
                    Some("top_start") => BoxAlign::TopStart,
                    Some("top_end") => BoxAlign::TopEnd,
                    Some("bottom_start") => BoxAlign::BottomStart,
                    Some("bottom_end") => BoxAlign::BottomEnd,
                    _ => BoxAlign::Center,
                };
                let children = self.children_on(node, style.background.as_ref());
                Element::Box { align, children }
            }
            "Modal" => {
                // One overlay holds a screen's Modals on iOS, outside what's laid out: a row's names
                // aren't there, and there'd be one Modal for every row.
                if !self.scopes.is_empty() {
                    self.error(node.kind.span(), "a Modal can't be in a `for` or a List row: it's over the whole screen, not in a row. Put it outside the list, `shown:` a bool the row's action sets, and let it read what's chosen from the state");
                }
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                let sheet = a.flag("sheet");
                // At least this far from the screen's sides, unless it says; a sheet's sides are
                // the screen's.
                let mut margin = std::mem::take(&mut style.margin);
                if margin == Edges::default() && !sheet {
                    margin = Edges { start: Some(Chosen::Fixed(20.0)), end: Some(Chosen::Fixed(20.0)), ..Edges::default() };
                }
                let shown = match a.own("shown") {
                    Some(value) if self.param_ref(&value, ParamKind::Bool).is_some() => self.param_ref(&value, ParamKind::Bool).expect("a parameter"),
                    Some(value) => self.condition(&value, "`shown:`", false).map_or_else(|| node.kind.clone(), |(name, _)| name),
                    None => {
                        self.error(node.kind.span(), "Modal needs `shown: bool_field_or_method`");
                        node.kind.clone()
                    }
                };
                let on_dismiss = a.action("on_dismiss");
                let scrim = a.color("scrim");
                let max_width = a.number("max_width");
                let dismiss_outside = a.flag_or("dismiss_outside", true);
                if sheet && scrim.is_some() {
                    self.error(node.kind.span(), "a sheet's dimming is the platform's: take `scrim:` off, or make it a Modal without `sheet:`");
                }
                if sheet && dismiss_outside && on_dismiss.is_none() {
                    self.error(node.kind.span(), "a sheet is dragged down to dismiss it: give it `on_dismiss:` to set `shown:` false, or `dismiss_outside: false` to keep it up");
                }
                // A window of its own: it doesn't scroll with what's under it.
                let scrolls = std::mem::take(&mut self.scrolls);
                let children = self.children(node);
                self.scrolls = scrolls;
                Element::Modal { shown, on_dismiss, scrim, max_width, margin, dismiss_outside, sheet, children }
            }
            "Progress" => {
                let value = match args.positional.next().cloned() {
                    Some(value) => self.fraction(&value, "Progress").unwrap_or_else(|| node.kind.clone()),
                    None => {
                        self.error(node.kind.span(), "Progress takes an f64 field or method, or an expression (0 to 1)");
                        node.kind.clone()
                    }
                };
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, true);
                let height = style.height.take().unwrap_or(Chosen::Fixed(6.0));
                style.radius = style.radius.or(Some(Chosen::Fixed(height.fixed().map_or(9999.0, |h| h / 2.0))));
                style.height = Some(height);
                let color = a.color("color").or_else(|| self.role("primary"));
                let track = a.color("track");
                self.no_children(node);
                Element::Progress { value, color, track }
            }
            "Flow" => {
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                // It lays its children out in the width it's given, so it takes it.
                self.fills(node, &args, &mut a, &mut style, true);
                let gap = a.number("gap").unwrap_or(Chosen::Fixed(8.0));
                let on = self.enter_fill(style.background.as_ref());
                let outer = std::mem::replace(&mut self.in_flow, true);
                let children = node.children.iter().map(|child| self.element(child)).collect();
                self.in_flow = outer;
                if on {
                    self.content.pop();
                }
                Element::Flow { gap, children }
            }
            "Text" => {
                let in_runs = node.positional.is_empty() && !node.children.is_empty();
                let source = match if in_runs { None } else { args.positional(self, "the text") } {
                    Some(value) if self.param_ref(&value, ParamKind::Text).is_some() => {
                        TextSource::Bound(Binding::Field(self.param_ref(&value, ParamKind::Text).expect("a parameter"), ValueType::String))
                    }
                    Some(Value::Str(lit)) => TextSource::Literal(lit.value()),
                    Some(Value::Translated(key, args)) => self.translated(&key, &args, "Text").unwrap_or(TextSource::Literal(String::new())),
                    Some(value) => match self.text_binding(&value) {
                        Some(binding) => TextSource::Bound(binding),
                        None => TextSource::Literal(String::new()),
                    },
                    None => TextSource::Literal(String::new()),
                };
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                let text_style = match a.own("style") {
                    // The app's body when it has one.
                    None if self.theme.text.contains_key("body") => TextStyle::Token("body".into()),
                    None => TextStyle::Body,
                    // The app's theme.toml styles come first: an app naming its own "headline" means
                    // that one, not the platform's.
                    Some(Value::Ident(name)) => match name.to_string().as_str() {
                        token if self.theme.text.contains_key(token) => {
                            self.refs.push(ViewRef::Token(TokenKind::Text, name.clone()));
                            TextStyle::Token(token.to_owned())
                        }
                        "title" => TextStyle::Title,
                        "headline" => TextStyle::Headline,
                        "body" => TextStyle::Body,
                        "caption" => TextStyle::Caption,
                        other => {
                            self.refs.push(ViewRef::Token(TokenKind::Text, name.clone()));
                            let platform: Vec<&str> = crate::theme::PLATFORM_TEXT_STYLES.iter().map(|(style, _, _)| *style).collect();
                            let mut styles: Vec<String> = platform.iter().map(|s| s.to_string()).collect();
                            styles.extend(self.theme.text.keys().cloned());
                            self.error(name.span(), format!("no text style `{other}` ({}, or theme.toml [text]: {})", platform.join(", "), styles[platform.len()..].join(", ")));
                            TextStyle::Body
                        }
                    },
                    Some(other) => {
                        self.error(other.span(), "`style:` names a text style");
                        TextStyle::Body
                    }
                };
                // Unnamed: the content color where it sits; a platform caption on no fill of the
                // app's is `text_secondary`.
                let color = match a.color("color") {
                    Some(color) => Some(color),
                    None if matches!(text_style, TextStyle::Caption) && self.content.is_empty() && style.background.is_none() => self.role("text_secondary"),
                    None => self.leaf_color(style.background.as_ref()),
                };
                let weight = a.chosen_keyword("weight").map(|w| w.map(&|w| Weight::of(w)));
                let upper = a.flag("upper");
                let lines = a.number("lines").map(|n| n.map(&|n| n.max(1.0)));
                let tracking = a.number("tracking");
                let center = a.keyword("align").as_deref() == Some("center");
                // What's centered along its own width needs a width to be centered in.
                self.fills(node, &args, &mut a, &mut style, center);
                let italic = a.flag("italic");
                let strike = a.flag("strike");
                let runs = if in_runs {
                    let outer = (std::mem::replace(&mut self.in_text, true), std::mem::take(&mut self.in_flow));
                    let elements = node.children.iter().map(|child| self.element(child)).collect();
                    (self.in_text, self.in_flow) = outer;
                    self.runs(elements)
                } else {
                    self.no_children(node);
                    Vec::new()
                };
                Element::Text { source, style: text_style, color, options: TextOptions { weight, upper, lines, tracking, center, italic, strike }, runs }
            }
            "Span" => {
                if !self.in_text {
                    self.error(node.kind.span(), "a Span goes in a Text's block: `Text { Span(\"Call \") Span(name, weight: bold) }`");
                }
                let source = match args.positional(self, "the words") {
                    Some(Value::Str(lit)) => TextSource::Literal(lit.value()),
                    Some(Value::Translated(key, args)) => self.translated(&key, &args, "Span").unwrap_or(TextSource::Literal(String::new())),
                    Some(value) => match self.param_ref(&value, ParamKind::Text) {
                        Some(param) => TextSource::Bound(Binding::Field(param, ValueType::String)),
                        None => self.text_binding(&value).map_or(TextSource::Literal(String::new()), TextSource::Bound),
                    },
                    None => TextSource::Literal(String::new()),
                };
                let mut a = args.read(self);
                let color = a.color("color");
                let background = a.color("background");
                let weight = a.chosen_keyword("weight").map(|w| w.map(&|w| Weight::of(w)));
                let italic = a.flag("italic");
                let strike = a.flag("strike");
                self.no_children(node);
                Element::Span(Run::Span { source, color, background, weight, italic, strike })
            }
            "TextField" => {
                let field = match args.positional(self, "the String field it edits") {
                    Some(Value::Ident(field)) => {
                        self.bind_field(&field, ValueType::String, true, "TextField");
                        Some(field)
                    }
                    Some(Value::Path(holder, field)) => self.bind_held(&holder, &field, ValueType::String, true, "TextField"),
                    Some(other) => {
                        self.error(other.span(), "expected the String field it edits");
                        None
                    }
                    None => None,
                };
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                let placeholder = a.words("placeholder").unwrap_or(TextSource::Literal(String::new()));
                let on_submit = a.action("on_submit");
                let text_style = match a.own("style") {
                    Some(Value::Ident(name)) if self.theme.text.contains_key(&name.to_string()) => {
                        self.refs.push(ViewRef::Token(TokenKind::Text, name.clone()));
                        Some(name.to_string())
                    }
                    Some(other) => {
                        self.error(other.span(), "`style:` names a text style from theme.toml");
                        None
                    }
                    None => None,
                };
                let color = a.color("color");
                let placeholder_color = a.color("placeholder_color");
                let capitalize = a.keyword("capitalize");
                let keyboard = a.keyword("keyboard");
                let on_change = a.action("on_change");
                let lines = a.number("lines").map_or(Chosen::Fixed(1.0), |n| n.map(&|n| n.max(1.0)));
                let area = lines.fixed().is_none_or(|n| *n > 1.0);
                let styled = text_style.is_some() || style.background.is_some() || style.border.is_some() || style.height.is_some();
                let drawn = color.is_some() || placeholder_color.is_some() || style.padding != Edges::default();
                if !styled && (drawn || keyboard.is_some() || on_change.is_some() || capitalize.is_some() || area) {
                    self.error(node.kind.span(), "`color:`, `placeholder_color:`, `padding:`, `keyboard:`, `on_change:`, `capitalize:` and `lines:` need a styled field: the platform's own draws them its way. Give it `style:` or `background:`, or the app a [defaults.TextField] in theme.toml");
                }
                let color = color.or_else(|| self.content_color().filter(|_| styled));
                self.fills(node, &args, &mut a, &mut style, true);
                let look = styled.then(|| FieldLook { style: text_style, color, placeholder_color, capitalize: capitalize.clone(), keyboard, on_change, lines });
                if styled {
                    style.radius = style.radius.or(Some(Chosen::Fixed(12.0)));
                    let padding = std::mem::take(&mut style.padding);
                    let (side, across) = (Chosen::Fixed(16.0), Chosen::Fixed(if area { 8.0 } else { 0.0 }));
                    style.padding = Edges { top: padding.top.or(Some(across.clone())), bottom: padding.bottom.or(Some(across)), start: padding.start.or(Some(side.clone())), end: padding.end.or(Some(side)) };
                    if area {
                        style.min_height = Some(style.height.take().unwrap_or(Chosen::Fixed(80.0)));
                    } else {
                        style.height = style.height.or(Some(Chosen::Fixed(48.0)));
                    }
                }
                self.no_children(node);
                Element::TextField { field: field.unwrap_or_else(|| node.kind.clone()), placeholder, on_submit, look }
            }
            "Button" => {
                let title = args.positional_words(self, "the button's title").unwrap_or(TextSource::Literal(String::new()));
                let mut a = args.read(self);
                if !a.given("action") {
                    self.error(node.kind.span(), "Button needs `action: method`");
                }
                let action = a.action("action");
                let label = a.words("label");
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, false);
                let button_style = match a.keyword("style").as_deref() {
                    Some("plain") => ButtonStyle::Plain,
                    Some("destructive") => ButtonStyle::Destructive,
                    _ => ButtonStyle::Prominent,
                };
                self.no_children(node);
                Element::Button {
                    title,
                    action: action.unwrap_or_else(|| ActionRef::Plain(node.kind.clone())),
                    style: button_style,
                    label,
                }
            }
            "Toggle" => {
                let title = args.positional_words(self, "the toggle's title").unwrap_or(TextSource::Literal(String::new()));
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, true);
                let field = match a.own("bind") {
                    Some(Value::Ident(field)) => {
                        self.bind_field(&field, ValueType::Bool, true, "Toggle");
                        field
                    }
                    Some(Value::Path(holder, field)) => {
                        self.bind_held(&holder, &field, ValueType::Bool, true, "Toggle").unwrap_or_else(|| node.kind.clone())
                    }
                    Some(other) => {
                        self.error(other.span(), "`bind:` takes a bool field");
                        node.kind.clone()
                    }
                    None => {
                        self.error(node.kind.span(), "Toggle needs `bind: bool_field`");
                        node.kind.clone()
                    }
                };
                self.no_children(node);
                Element::Toggle { title, field }
            }
            "Picker" | "Segmented" => {
                let picker = kind == "Picker";
                let title = if picker { args.positional_words(self, "the picker's title") } else { None };
                let mut a = args.read(self);
                let label = if picker { None } else { a.words("label") };
                let enabled = a.condition("enabled");
                let color = a.color("color");
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, true);
                let what = "a u32 field: the index of the option chosen";
                let (field, _, _) = self.bind_input(&mut a, node, &kind, &[ValueType::UInt], what);
                let options = self.options(&mut a, node, &kind);
                if !picker && label.is_none() {
                    self.error(node.kind.span(), "Segmented needs `label: \"…\"`: it shows no title, so it's what TalkBack and VoiceOver read before the chosen segment");
                }
                let label = title.or(label).unwrap_or(TextSource::Literal(String::new()));
                self.no_children(node);
                let control = if picker { Control::Picker(options) } else { Control::Segmented(options) };
                Element::Input(Box::new(Input { control, field, label, enabled, color }))
            }
            "Slider" => {
                let mut a = args.read(self);
                let label = a.words("label");
                let value = a.words("value");
                let enabled = a.condition("enabled");
                let color = a.color("color");
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, true);
                let (field, _, path) = self.bind_input(&mut a, node, "Slider", &[ValueType::Double], "an f64 field");
                if label.is_none() {
                    self.error(node.kind.span(), "Slider needs `label: \"…\"`: it shows no title, so it's what TalkBack and VoiceOver read before its value");
                }
                let min = a.number("min").unwrap_or(Chosen::Fixed(0.0));
                let max = a.number("max").unwrap_or(Chosen::Fixed(1.0));
                let step = a.number("step");
                if let (Some(low), Some(high)) = (min.fixed(), max.fixed()) {
                    if low >= high {
                        self.error(node.kind.span(), format!("a Slider's `min:` ({low}) is less than its `max:` ({high})"));
                    } else if let Some(step) = step.as_ref().and_then(Chosen::fixed) {
                        let steps = (high - low) / step;
                        if *step <= 0.0 || *step > high - low {
                            self.error(node.kind.span(), format!("a Slider's `step:` is more than 0 and at most `max:` less `min:` ({})", high - low));
                        } else if (steps - steps.round()).abs() > 1e-9 {
                            // Material spreads its ticks evenly from end to end; iOS steps from `min:`.
                            self.error(node.kind.span(), format!("a Slider's `step:` ({step}) goes evenly into `max:` less `min:` ({}), or Android and iOS stop at different values", high - low));
                        }
                    }
                }
                // What's read as its value: the number as a Text of it shows it (decision D10c).
                let value = value.or_else(|| path.and_then(|path| self.number_text(path)).map(TextSource::Bound)).unwrap_or(TextSource::Literal(String::new()));
                self.no_children(node);
                let control = Control::Slider { min, max, step, value };
                Element::Input(Box::new(Input { control, field, label: label.unwrap_or(TextSource::Literal(String::new())), enabled, color }))
            }
            "DatePicker" => {
                let title = args.positional_words(self, "the picker's title").unwrap_or(TextSource::Literal(String::new()));
                let mut a = args.read(self);
                let enabled = a.condition("enabled");
                let color = a.color("color");
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, true);
                let what = "a twinui::Date (a day), a twinui::Time (a time of day) or an i64 (a moment: ms since the Unix epoch)";
                let (field, ty, _) = self.bind_input(&mut a, node, "DatePicker", &[ValueType::Date, ValueType::Time, ValueType::Long], what);
                let zone = a.keyword("zone");
                let pick = match (ty, zone.as_deref()) {
                    (Some(ValueType::Long), None) => {
                        self.error(node.kind.span(), "a DatePicker of a moment (an i64) needs `zone: local` (the phone's time zone, as it changes) or `zone: utc`: the same moment is another day and time in each");
                        Pick::Moment { utc: false }
                    }
                    (Some(ValueType::Long), zone) => Pick::Moment { utc: zone == Some("utc") },
                    (Some(ty @ (ValueType::Date | ValueType::Time)), Some(_)) => {
                        self.error(node.kind.span(), format!("`zone:` is a moment's (an i64): a {} is in no time zone, so take `zone:` off", ty.rust_name()));
                        if ty == ValueType::Date { Pick::Date } else { Pick::Time }
                    }
                    (Some(ValueType::Time), None) => Pick::Time,
                    _ => Pick::Date,
                };
                self.no_children(node);
                Element::Input(Box::new(Input { control: Control::DatePicker(pick), field, label: title, enabled, color }))
            }
            "List" => {
                if self.scrolls > 0 {
                    // Compose can't nest a lazy list in a scroll going the same way.
                    self.error(node.kind.span(), "a List can't be inside a Scroll: it scrolls itself; put what's above it in its `header { … }`");
                }
                let in_flow = std::mem::take(&mut self.in_flow);
                let field = args.ident(self, "the Vec field it lists");
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                let on_select = match a.own("on_select") {
                    Some(Value::Ident(name)) => match self.method(&name) {
                        Some(MethodKind::Action { with_index: true }) => {
                            self.used_actions.push(name.clone());
                            Some(name)
                        }
                        _ => {
                            self.error(name.span(), format!("`on_select:` calls `fn {name}(&mut self, index: u32)` with the tapped row"));
                            None
                        }
                    },
                    Some(other) => {
                        self.error(other.span(), "`on_select:` takes the name of a `fn …(&mut self, index: u32)` action");
                        None
                    }
                    None => None,
                };
                let mut record = None;
                if let Some(field) = &field {
                    match self.field(field) {
                        Some(Some(ty)) if ty.is_list() => {
                            self.used_fields.push((field.clone(), ty, false));
                            if let ValueType::RecordList(r) = ty {
                                record = Some(r);
                            }
                        }
                        Some(ty) => {
                            let actual = ty.map_or("a type views can't bind", ValueType::rust_name);
                            self.error(field.span(), format!("List lists a Vec<String> or a Vec of a record declared in the screen, but `{field}` is {actual}"));
                        }
                        None => {
                            self.error(field.span(), format!("no field `{field}` on the screen's struct"));
                        }
                    }
                }
                let key = match a.own("key") {
                    Some(Value::Ident(key)) => {
                        let ty = record.and_then(|r| self.records[r].fields.iter().find(|(f, _)| *f == key).map(|(_, ty)| *ty));
                        match ty {
                            Some(ValueType::String | ValueType::Int) => Some(key),
                            _ => {
                                self.error(key.span(), format!("`key:` names a String or i32 field of the List's record, and `{key}` isn't one"));
                                None
                            }
                        }
                    }
                    Some(other) => {
                        self.error(other.span(), "`key:` takes a field of the row's record: `key: id`");
                        None
                    }
                    None => None,
                };
                let (item, index) = match &node.bindings[..] {
                    [item] => (item.clone(), None),
                    [item, index] => (item.clone(), Some(index.clone())),
                    _ => {
                        self.error(node.kind.span(), "List names its row: `List(items) |item| { … }` or `|item, index|`");
                        (node.kind.clone(), None)
                    }
                };
                // `header { … }` first: it scrolls with the rows, outside their scope.
                let (header_nodes, row_nodes): (Vec<&Node>, Vec<&Node>) = node.children.iter().partition(|c| c.kind == "header");
                let mut header = Vec::new();
                let mut header_gap = Chosen::Fixed(12.0);
                match &header_nodes[..] {
                    [] => {}
                    [h] => {
                        if !std::ptr::eq(*h, &node.children[0]) {
                            self.error(h.kind.span(), "a List's `header { … }` comes before its row");
                        }
                        let mut header_args = Args::new(h);
                        let mut header_read = header_args.read(self);
                        header_gap = header_read.number("gap").unwrap_or(Chosen::Fixed(12.0));
                        header_args.finish(self, "header", &h.kind);
                        self.scrolls += 1;
                        header = h.children.iter().map(|c| self.element(c)).collect();
                        self.scrolls -= 1;
                    }
                    [_, extra, ..] => self.error(extra.kind.span(), "a List has one `header { … }`"),
                }
                self.scopes.push(Scope { item: item.clone(), index: index.clone(), record, list: field.clone().unwrap_or_else(|| node.kind.clone()) });
                self.scrolls += 1;
                let children: Vec<Element> = row_nodes.iter().map(|c| self.element(c)).collect();
                self.scrolls -= 1;
                self.scopes.pop();
                self.in_flow = in_flow;
                if children.is_empty() {
                    self.error(node.kind.span(), "a List needs a row: `{ Text(item) }`");
                }
                Element::List {
                    field: field.unwrap_or_else(|| node.kind.clone()),
                    item,
                    index,
                    header,
                    header_gap,
                    on_select,
                    key,
                    children,
                }
            }
            "Canvas" => {
                let mut a = args.read(self);
                // A canvas is a picture to a screen reader: without a label it's invisible.
                let label = a.string("label");
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, true);
                style.height = style.height.or(Some(Chosen::Fixed(200.0)));
                style.radius = style.radius.or(Some(Chosen::Fixed(12.0)));
                let index = self.canvases.len();
                let shader = match a.own("shader") {
                    Some(Value::Str(lit)) => Some(lit),
                    Some(other) => {
                        self.error(other.span(), "`shader:` takes a path to a .wgsl file");
                        None
                    }
                    None => {
                        self.error(node.kind.span(), "Canvas needs `shader: \"path.wgsl\"`");
                        None
                    }
                };
                if let Some(shader) = &shader {
                    self.check_shader(shader);
                }
                let uniforms = match a.own("uniforms") {
                    Some(Value::Ident(name)) => match self.method(&name) {
                        Some(MethodKind::Uniforms) => Some(name),
                        Some(_) => {
                            self.error(name.span(), format!("`{name}` must be `fn {name}(&self) -> [f32; 4]`"));
                            None
                        }
                        None => {
                            self.error(name.span(), format!("no method `{name}` in the screen's impl"));
                            None
                        }
                    },
                    Some(other) => {
                        self.error(other.span(), "`uniforms:` takes a `&self -> [f32; 4]` method");
                        None
                    }
                    None => {
                        self.error(node.kind.span(), "Canvas needs `uniforms: method` (`fn …(&self) -> [f32; 4]`)");
                        None
                    }
                };
                let animate = match a.own("animate") {
                    Some(Value::Ident(name)) => match (self.field(&name), self.method(&name)) {
                        (Some(Some(ValueType::Bool)), _) => Some(Animate::Field(name)),
                        (_, Some(MethodKind::Getter(ValueType::Bool))) => Some(Animate::Method(name)),
                        _ => {
                            self.error(name.span(), format!("`animate:` takes a bool field or `fn {name}(&self) -> bool`"));
                            None
                        }
                    },
                    Some(other) => {
                        self.error(other.span(), "`animate:` takes a bool field or method");
                        None
                    }
                    None => None,
                };
                if label.is_none() {
                    self.error(node.kind.span(), "Canvas needs `label: \"…\"`: it's what VoiceOver and TalkBack read");
                }
                let value = match a.own("value") {
                    Some(Value::Str(lit)) => {
                        self.error(lit.span(), "`value:` is what changes; a fixed text belongs in `label:`");
                        None
                    }
                    Some(value) => self.text_binding(&value),
                    None => None,
                };
                self.no_children(node);
                if let (Some(shader), Some(uniforms)) = (shader, uniforms) {
                    self.canvases.push(Canvas { index, shader, uniforms, animate });
                }
                Element::Canvas { index, label: label.unwrap_or_default(), value }
            }
            "Image" => {
                let mut a = args.read(self);
                let asset = a.own("asset").map(|value| match value {
                    Value::Str(lit) => self.asset(&lit),
                    other => {
                        self.error(other.span(), "`asset:` takes \"file.png\" (from the crate's assets/)");
                        None
                    }
                });
                let url = a.own("url").map(|value| self.url(&value));
                let placeholder = a.own("placeholder").map(|value| (value.span(), self.stand(&value, "placeholder")));
                let failure = a.own("failure").map(|value| (value.span(), self.stand(&value, "failure")));
                // A picture says something to a screen reader, or is marked as decoration.
                let decorative = a.flag("decorative");
                let label = a.words("label");
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, false);
                if label.is_none() && !decorative {
                    self.error(node.kind.span(), "Image needs `label: \"…\"` for VoiceOver and TalkBack, or `decorative: true`");
                }
                let size = a.number("size").unwrap_or(Chosen::Fixed(48.0));
                let shape = match a.keyword("shape").as_deref() {
                    Some("rounded") => Shape::Rounded,
                    Some("circle") => Shape::Circle,
                    _ => Shape::Square,
                };
                self.no_children(node);
                // An icon in place of the picture takes an Icon's color: the fill's `on` role.
                let color = self.leaf_color(style.background.as_ref());
                let stand = |stand: Option<Stand>| stand.map(|stand| match stand {
                    Stand::Icon { symbol, .. } => Stand::Icon { symbol, color: color.clone() },
                    asset => asset,
                });
                // Checked to the end, so every mistake is reported; nothing shows for a bad source.
                let source = match (asset, url) {
                    (Some(_), Some(_)) => {
                        self.error(node.kind.span(), "an Image shows `asset:` (from the crate) or `url:` (from the web), not both");
                        None
                    }
                    (Some(asset), None) => {
                        for (span, _) in placeholder.iter().chain(&failure) {
                            self.error(*span, "`placeholder:` and `failure:` are for an Image with `url:`; an asset shows at once");
                        }
                        asset.map(Picture::Asset)
                    }
                    (None, Some(url)) => {
                        let placeholder = stand(placeholder.and_then(|(_, p)| p));
                        let failure = stand(failure.and_then(|(_, f)| f)).or_else(|| placeholder.clone());
                        url.map(|url| Picture::Url { url, placeholder, failure })
                    }
                    (None, None) => {
                        self.error(node.kind.span(), "Image needs `asset: \"file.png\"` (from the crate's assets/) or `url:` (a String with an https: address)");
                        None
                    }
                };
                match source {
                    Some(source) => Element::Image { source, label, size, shape },
                    None => Element::Gap(Chosen::Fixed(0.0)),
                }
            }
            "Photo" => {
                let source = match args.positional(self, "the photo's file") {
                    Some(value) => match self.text_binding(&value) {
                        Some(binding @ (Binding::Field(_, ValueType::String) | Binding::Getter(_, ValueType::String) | Binding::Item(_) | Binding::ItemField(_, _, ValueType::String))) => Some(binding),
                        _ => {
                            self.error(value.span(), "Photo takes a String with a file's path or file:// URI");
                            None
                        }
                    },
                    None => {
                        self.error(node.kind.span(), "Photo needs a String with a file's path or file:// URI");
                        None
                    }
                };
                let mut a = args.read(self);
                let decorative = a.flag("decorative");
                let label = a.words("label");
                style = self.modifiers(&mut a);
                self.fills(node, &args, &mut a, &mut style, false);
                if label.is_none() && !decorative {
                    self.error(node.kind.span(), "Photo needs `label: \"…\"` for VoiceOver and TalkBack, or `decorative: true`");
                }
                let size = a.number("size").unwrap_or(Chosen::Fixed(48.0));
                let shape = match a.keyword("shape").as_deref() {
                    Some("rounded") => Shape::Rounded,
                    Some("circle") => Shape::Circle,
                    _ => Shape::Square,
                };
                self.no_children(node);
                // Checked to the end, so every mistake is reported; nothing shows for a bad source.
                match source {
                    Some(source) => Element::Photo { source, label, size, shape },
                    None => Element::Gap(Chosen::Fixed(0.0)),
                }
            }
            "Divider" => {
                let mut a = args.read(self);
                style = self.modifiers(&mut a);
                let color = a.color("color");
                let thickness = a.number("thickness").unwrap_or(Chosen::Fixed(1.0));
                self.no_children(node);
                Element::Divider { color, thickness }
            }
            "Native" => {
                let name = match args.positional(self, "the native view's name") {
                    Some(Value::Str(lit)) if syn::parse_str::<Ident>(&lit.value()).is_ok() => lit.value(),
                    Some(other) => {
                        self.error(other.span(), "Native takes the view's name as a string: Native(\"Sparkline\", …)");
                        String::new()
                    }
                    None => String::new(),
                };
                let mut passed = Vec::new();
                let mut seen: Vec<String> = Vec::new();
                for (param, value) in std::mem::take(&mut args.named) {
                    // Passed by this name in Kotlin and Swift.
                    let written = crate::text::camel(&param.to_string());
                    if !written.starts_with(char::is_alphabetic) || crate::text::is_keyword(&written) || written == "modifier" {
                        self.error(param.span(), format!("`{param}` can't name a Native's argument: Kotlin and Swift pass it as `{written}`; rename it"));
                    } else if seen.contains(&written) {
                        self.error(param.span(), format!("`{written}` is given twice"));
                    }
                    seen.push(written);
                    if let Some(arg) = self.native_arg(value) {
                        passed.push((param.clone(), arg));
                    }
                }
                self.no_children(node);
                style.fill = true;
                Element::Native { name, args: passed }
            }
            "Tabs" | "Tab" => {
                let message = if kind == "Tabs" {
                    "Tabs is a screen's whole view: `view { Tabs { Tab(Inbox, title: \"Inbox\", icon: \"tray\") … } }`"
                } else {
                    "a Tab goes in Tabs, a screen's whole view"
                };
                self.error(node.kind.span(), message);
                Element::Spacer
            }
            "Spacer" => {
                let mut a = args.read(self);
                let size = a.number("size");
                self.no_children(node);
                match size {
                    Some(size) => Element::Gap(size),
                    None => Element::Spacer,
                }
            }
            _ => {
                let mut known: Vec<String> = ELEMENTS.iter().map(|e| e.to_string()).collect();
                known.extend(self.components.iter().map(|c| c.name.to_string()));
                let guess = guess(&known, &kind);
                let components = if known.len() > ELEMENTS.len() { format!("; components: {}", known[ELEMENTS.len()..].join(", ")) } else { String::new() };
                self.error(node.kind.span(), format!("unknown element `{kind}`{guess} (elements: {}{components})", ELEMENTS.join(", ")));
                // What's inside is still checked: every mistake at once.
                self.children(node);
                Element::Spacer
            }
        };
        if !node.bindings.is_empty() && kind != "List" && kind != "for" {
            self.error(node.kind.span(), format!("only a List binds names; {kind} doesn't"));
        }
        args.finish(self, &kind, &node.kind);
        // `.allowsHitTesting` stops all of it on iOS, Compose's `enabled` only the element's own tap.
        if style.enabled.is_some() {
            if style.action.is_none() {
                self.error(node.kind.span(), "`enabled:` says whether its own `action:` can be tapped, and it has none: give it one, or `if` what shouldn't be there");
            } else if has_control(&element) {
                self.error(node.kind.span(), "`enabled:` would stop what's inside it only on iOS: it says whether its own `action:` can be tapped. Choose what's inside with an `if`, or take `enabled:` off");
            }
        }
        if style.checked.is_some() && style.action.is_none() {
            self.error(node.kind.span(), "`checked:` makes it a checkbox that its `action:` toggles, and it has none: give it one");
        }
        // A `for` is no element of its own: its id goes on what it writes for each row.
        if let (Some(id), Element::For { children, .. }) = (&id, &mut element) {
            *children = std::mem::take(children).into_iter().map(|child| child.tagged(id)).collect();
            return element;
        }
        style.id = id;
        styled(style, element)
    }

    /// The node with what theme.toml gives it that the view doesn't say: its `look: name` or
    /// `look: [a, b]` (`[look.name]`; a later look wins over an earlier one), then
    /// `[defaults.<Element>]`. None when that's nothing. The attributes given are noted as the
    /// theme's (not the view's), and take the span of the `look:` that gave them, or the element's.
    /// `Card` is `Column` with the `card` look (decision D9f), and that look is twinui's own under
    /// the theme's `[look.card]`.
    fn with_theme(&mut self, node: &Node) -> Option<Node> {
        let card = node.kind == "Card";
        let kind = if card { "Column".to_string() } else { node.kind.to_string() };
        let mut node = node.clone();
        // (where from, what it gives, whether it's twinui's own `card` look)
        let mut sources: Vec<(Span, crate::theme::Attributes, bool)> = Vec::new();
        let had_look = node.named.iter().any(|(n, _)| n == "look");
        let mut names: Vec<Ident> = Vec::new();
        if let Some(at) = node.named.iter().position(|(n, _)| n == "look") {
            let (_, value) = node.named.remove(at);
            names = match value {
                Value::Ident(name) => vec![name],
                Value::Expr(expr) if matches!(*expr, syn::Expr::Array(_)) => {
                    let syn::Expr::Array(array) = *expr else { unreachable!() };
                    let mut names = Vec::new();
                    for element in array.elems {
                        match element {
                            syn::Expr::Path(path) if path.path.get_ident().is_some() => names.push(path.path.get_ident().unwrap().clone()),
                            other => self.error(syn::spanned::Spanned::span(&other), "`look: [a, b]` lists theme.toml [look.name]s"),
                        }
                    }
                    names
                }
                other => {
                    self.error(other.span(), "`look:` names a theme.toml [look.name], or several: `look: [tile, warning]`");
                    Vec::new()
                }
            };
        } else if !card && self.theme.defaults.get(&kind).is_none_or(|d| d.is_empty()) {
            return None;
        }
        for name in &names {
            self.refs.push(ViewRef::Token(TokenKind::Look, name.clone()));
        }
        if card {
            names.insert(0, Ident::new("card", node.kind.span()));
        }
        let carded = names.iter().any(|n| n == "card");
        // The last look first: what it gives is taken, and the earlier ones only fill in.
        for name in names.iter().rev() {
            match self.theme.looks.get(&name.to_string()) {
                Some(look) => sources.push((name.span(), look.clone(), false)),
                None if *name == "card" => {}
                None => {
                    let looks: Vec<String> = self.theme.looks.keys().cloned().collect();
                    self.error(name.span(), format!("no look `{name}` in theme.toml{}{}", guess(&looks, &name.to_string()), hint(&looks)));
                }
            }
            // What a leaf has no use for (a gap) stays out, so a Text can wear the look.
            if *name == "card" {
                let mut own = crate::theme::card_look();
                own.retain(|attribute, _| crate::attributes::of(&kind).any(|a| a.name == attribute));
                sources.push((name.span(), own, true));
            }
        }
        if let Some(defaults) = self.theme.defaults.get(&kind) {
            let mut defaults = defaults.clone();
            // A text area (`lines:`) keeps its own height: the theme's is a single line's.
            if kind == "TextField" && node.named.iter().any(|(n, _)| n == "lines") {
                defaults.remove("height");
            }
            sources.push((node.kind.span(), defaults, false));
        }
        let mut given = Vec::new();
        for (span, attributes, card) in sources {
            for (key, value) in attributes {
                if node.named.iter().any(|(n, _)| n == key.as_str()) {
                    continue;
                }
                if card && key == "fill" {
                    given.push(CARD_FILL.to_string());
                }
                let value = match value {
                    toml::Value::String(name) => Value::Ident(Ident::new(&name, span)),
                    toml::Value::Integer(n) => Value::Number(n as f64, span, true),
                    toml::Value::Float(n) => Value::Number(n, span, false),
                    toml::Value::Boolean(b) => Value::Ident(Ident::new(if b { "true" } else { "false" }, span)),
                    _ => continue,
                };
                given.push(key.clone());
                node.named.push((Ident::new(&key, span), value));
            }
        }
        // A card that names its fill has no edge unless it names one too (decisions D11f); one
        // that doesn't is the theme's `surface`, edged in its `border`.
        if carded {
            let named = |node: &Node, name: &str| node.named.iter().any(|(n, _)| n == name);
            let dashed = node.named.iter().any(|(n, v)| n == "border_style" && matches!(v, Value::Ident(i) if i == "dashed"));
            let edged = named(&node, "border") || named(&node, "border_width") || dashed || !named(&node, "background");
            let span = node.kind.span();
            let role = |checker: &Self, role: &str, platform: &str| Value::Ident(Ident::new(if checker.theme.colors.contains_key(role) { role } else { platform }, span));
            if !named(&node, "background") {
                let surface = role(self, "surface", PLATFORM_SURFACE);
                node.named.push((Ident::new("background", span), surface));
                given.push("background".to_string());
            }
            if edged && !named(&node, "border") {
                let border = role(self, "border", PLATFORM_EDGE);
                node.named.push((Ident::new("border", span), border));
                given.push("border".to_string());
            }
        }
        if given.is_empty() && !had_look {
            return None;
        }
        self.from_theme = given;
        Some(node)
    }

    /// A component used: its body with the parameters replaced by the arguments and its slots
    /// by the children given for them, checked as if written there (an `id:` wraps the whole of
    /// it). That's what the editor and the errors see; a component with children is then
    /// emitted as a function of its own (see [`Self::generic_use`]).
    fn expand(&mut self, node: &Node, component: &crate::ast::Component) -> Element {
        let name = component.name.to_string();
        if self.expanding.contains(&name) {
self.error(node.kind.span(), format!("component {name} uses itself"));
            return Element::Spacer;
        }
        // A shared attribute goes on the component's root (decision D9c).
        let mut args = Vec::new();
        let mut shared = Vec::new();
        for (param, value) in &node.named {
            if component.params.iter().any(|p| p == param) {
                args.push((param.to_string(), value.clone()));
            } else if component.slots.iter().any(|p| p == param) {
                self.error(param.span(), format!("`{param}` is {name}'s slot: give it as a block among the children, `{param} {{ … }}`"));
            } else if crate::attributes::SHARED.contains(&param.to_string().as_str()) {
                shared.push((param.clone(), value.clone()));
            } else {
                let params: Vec<String> = component.params.iter().map(|p| p.to_string()).collect();
                self.error(param.span(), format!("{name} has no parameter `{param}` (it takes {}, and the shared attributes)", params.join(", ")));
            }
        }
        for param in &component.params {
            if !args.iter().any(|(p, _)| param == p) {
                if component.optional.contains(param) {
                    args.push((param.to_string(), Value::Ident(Ident::new(crate::ast::OMITTED, node.kind.span()))));
                } else {
                    self.error(node.kind.span(), format!("{name} needs `{param}:`"));
                }
            }
        }
        if let Some(extra) = node.positional.first() {
            self.error(extra.span(), format!("{name} takes named arguments (`{}: …`)", component.params.first().map_or("…".to_string(), |p| p.to_string())));
        }
        let fills = self.slot_fills(node, component);
        // The screen's own components are in the macro's input: the editor can jump to them.
        let index = self.components.iter().position(|c| c.name == component.name).unwrap_or(0);
        if index >= self.shared_components {
            self.refs.push(ViewRef::Component(node.kind.clone()));
        } else {
            self.refs.push(ViewRef::SharedComponent(node.kind.clone()));
        }
        let before = self.errors.len();
        // Each child as the use's own: checked with the use's rows and components around it.
        let at = Ident::new(&format!("{FILL}{}_{}", self.expanding.len(), self.scopes.len()), node.kind.span());
        let filled: Vec<(String, Vec<Node>)> = fills
            .iter()
            .map(|(slot, nodes)| {
                let wrapped = nodes.iter().flatten().map(|n| Node { kind: at.clone(), condition: None, else_children: Vec::new(), positional: Vec::new(), named: Vec::new(), bindings: Vec::new(), children: vec![n.clone()] });
                (slot.to_string(), wrapped.collect())
            })
            .collect();
        self.expanding.push(name.clone());
        let mut failed = Vec::new();
        let body = component.body.substitute(&args, &mut failed);
        for (param, why) in failed.iter().enumerate().filter(|(at, f)| !failed[..*at].contains(f)).map(|(_, f)| f) {
            self.error(node.kind.span(), format!("{name}'s `{param}` {why}"));
        }
        if !failed.is_empty() {
            return Element::Spacer;
        }
        let mut element = self.element(&on_root(body.fill_slots(&filled), &shared));
        self.expanding.pop();
        // Checked as written; now, if it has children, as a function of its own.
        if !component.slots.is_empty() && self.errors.len() == before && self.generic.is_none() && !INLINE_COMPONENTS.with(|c| c.get()) {
            if let Some(used) = self.generic_use(component, &args, &shared, &fills) {
                element = Element::Use(Box::new(used));
            }
        }
        element
    }

    /// What a use gives each of the component's slots, in the component's order (None: not
    /// filled): `name { … }` blocks among its children for named slots, the rest for `children`.
    fn slot_fills(&mut self, node: &Node, component: &crate::ast::Component) -> Vec<(Ident, Option<Vec<Node>>)> {
        let name = &component.name;
        let mut fills: Vec<(Ident, Option<Vec<Node>>)> = component.slots.iter().map(|s| (s.clone(), None)).collect();
        let mut children = Vec::new();
        for child in &node.children {
            let kind = child.kind.to_string();
            let lowercase = kind.starts_with(|c: char| c.is_lowercase()) && kind != "if" && kind != "for";
            if !lowercase || kind == crate::ast::CHILDREN {
                children.push(child.clone());
                continue;
            }
            match fills.iter_mut().find(|(slot, _)| *slot == kind) {
                Some((_, given)) => {
                    if !(child.positional.is_empty() && child.named.is_empty() && child.bindings.is_empty()) {
                        self.error(child.kind.span(), format!("a slot is filled with a block alone: `{kind} {{ … }}`"));
                    }
                    if given.is_some() {
                        self.error(child.kind.span(), format!("`{kind} {{ … }}` is given twice; a slot is filled once"));
                    }
                    *given = Some(child.children.clone());
                }
                None if component.params.iter().any(|p| *p == kind) => {
                    self.error(child.kind.span(), format!("`{kind}` is a parameter of {name}, not a slot: pass it as `{kind}: …`"));
                }
                None => {
                    let named: Vec<String> = component.slots.iter().filter(|s| *s != crate::ast::CHILDREN).map(|s| s.to_string()).collect();
                    let slots = if named.is_empty() { format!("{name} has no named slots") } else { format!("its slots: {}", named.join(", ")) };
                    self.error(child.kind.span(), format!("{name} has no slot `{kind}`{} ({slots})", guess(&named, &kind)));
                }
            }
        }
        if let Some(first) = children.first() {
            match fills.iter_mut().find(|(slot, _)| slot == crate::ast::CHILDREN) {
                Some((_, given)) => *given = Some(children),
                None if component.slots.is_empty() => {
                    self.error(first.kind.span(), format!("{name} takes no children: its body has no `children` (write `children` in it where they go)"));
                }
                None => {
                    let named: Vec<String> = component.slots.iter().map(|s| format!("`{s} {{ … }}`")).collect();
                    self.error(first.kind.span(), format!("{name} has no `children`; its children go in its slots: {}", named.join(", ")));
                }
            }
        }
        for (slot, given) in &fills {
            if given.as_ref().is_none_or(Vec::is_empty) && !component.optional.contains(slot) {
                if slot == crate::ast::CHILDREN {
                    self.error(node.kind.span(), format!("{name} needs children (they go where its body says `children`); or make them optional: `children?` in its parameters"));
                } else {
                    self.error(node.kind.span(), format!("{name} needs `{slot} {{ … }}` among its children; or make the slot optional: `{slot}?` in its parameters"));
                }
            }
        }
        fills
    }

    /// A use of a component with children as one function: its body checked once more with the
    /// parameters standing for themselves wherever that can be a function's parameter (words,
    /// a test ID, an action, a bool), and the values written in everywhere else (those go in
    /// the `key`); then what this use passes and puts in each slot, checked where the use is.
    /// Nothing it notes stays (the use was checked as written already). None when the body
    /// can't be one (a slot in a Row, a Modal below the root…): the use is then inline.
    fn generic_use(&mut self, component: &crate::ast::Component, args: &[(String, Value)], shared: &[(Ident, Value)], fills: &[(Ident, Option<Vec<Node>>)]) -> Option<Use> {
        let name = component.name.to_string();
        // A function has no row to read: a fill chosen by one keeps what's on it in the row.
        if self.content.iter().flat_map(Chosen::tests).any(|t| t.field.is_some()) {
            return None;
        }
        let filled: Vec<(&Ident, &Vec<Node>)> = fills.iter().filter_map(|(slot, given)| given.as_ref().filter(|g| !g.is_empty()).map(|g| (slot, g))).collect();
        let slot_names: Vec<String> = filled.iter().map(|(slot, _)| slot_param(slot)).collect();
        // Parameters that stand for themselves, unless the body uses them where Rust reads them
        // (an expression, `x == "…"`, `x.field`) or their name is taken in Kotlin or Swift.
        let mut fixed: Vec<String> = Vec::new();
        let mut in_rust: Vec<String> = Vec::new();
        component.body.walk(&mut |node| {
            let mut values: Vec<&Value> = node.positional.iter().chain(node.named.iter().map(|(_, v)| v)).collect();
            if let Some((_, test)) = &node.condition {
                values.push(test);
            }
            for value in values {
                if !matches!(value, Value::Ident(_)) {
                    in_rust.extend(crate::ast::names(value));
                }
            }
        });
        for (param, value) in args {
            let taken = taken_param(&crate::text::camel(param)) || slot_names.contains(&crate::text::camel(param));
            if taken || in_rust.contains(param) || !self.passable(value) {
                fixed.push(param.clone());
            }
        }
        if slot_names.iter().any(|s| s != "content" && taken_param(s)) || (1..slot_names.len()).any(|i| slot_names[..i].contains(&slot_names[i])) {
            return None;
        }
        let snapshot = self.snapshot();
        for _ in 0..=args.len() {
            let params: Vec<GenericParam> = args
                .iter()
                .filter(|(p, _)| !fixed.contains(p))
                .map(|(p, v)| GenericParam { name: Ident::new(p, v.span()), placeholder: format!("{PARAM}{p}"), kind: None, rejected: false, literal: matches!(v, Value::Str(_)) })
                .collect();
            let substituted: Vec<(String, Value)> = args
                .iter()
                .map(|(p, v)| if fixed.contains(p) { (p.clone(), v.clone()) } else { (p.clone(), Value::Ident(Ident::new(&format!("{PARAM}{p}"), v.span()))) })
                .collect();
            // Each filled slot as a marker, an unfilled one as nothing.
            let markers: Vec<(String, Vec<Node>)> = fills
                .iter()
                .map(|(slot, _)| {
                    let at = filled.iter().position(|(s, _)| *s == slot);
                    let marker = at.map(|i| Node {
                        kind: Ident::new(&format!("{SLOT}{i}"), slot.span()),
                        condition: None,
                        else_children: Vec::new(),
                        positional: Vec::new(),
                        named: Vec::new(),
                        bindings: Vec::new(),
                        children: Vec::new(),
                    });
                    (slot.to_string(), marker.into_iter().collect())
                })
                .collect();
            // The body reads only its parameters: not the rows around the use.
            let scopes = std::mem::take(&mut self.scopes);
            self.slot_content.clear();
            self.generic = Some(params);
            self.expanding.push(name.clone());
            // What can't be replaced was reported where the use was checked as written.
            let body = self.element(&on_root(component.body.substitute(&substituted, &mut Vec::new()).fill_slots(&markers), shared));
            self.expanding.pop();
            self.scopes = scopes;
            let params = self.generic.take().expect("checking generically");
            let mut rejected: Vec<String> = params.iter().filter(|p| p.rejected).map(|p| p.name.to_string()).collect();
            for p in &params {
                let named = self.errors[snapshot.errors..].iter().any(|e| e.to_string().contains(&p.placeholder))
                    || self.refs[snapshot.refs..].iter().any(|r| view_ref_names(r).contains(&p.placeholder));
                if named && !rejected.contains(&p.name.to_string()) {
                    rejected.push(p.name.to_string());
                }
            }
            if !rejected.is_empty() {
                self.rollback(&snapshot);
                fixed.extend(rejected);
                continue;
            }
            let made = (self.exprs.len(), self.compares.len(), self.assigns.len(), self.canvases.len());
            if self.errors.len() > snapshot.errors || made != (snapshot.exprs, snapshot.compares, snapshot.assigns, snapshot.canvases) || !slots_in_place(&body, filled.len()) {
                self.rollback(&snapshot);
                return None;
            }
            // What this use passes, and its children, where the use is.
            let used: Vec<(Ident, ParamKind)> = params.iter().filter_map(|p| p.kind.map(|k| (p.name.clone(), k))).collect();
            let mut passed = Vec::new();
            for (param, kind) in &used {
                let value = &args.iter().find(|(p, _)| param == p).expect("an argument").1;
                passed.extend(self.call_arg(value, *kind));
            }
            // Each child on the fills around its slot, as it's checked written out.
            let mut slots: Vec<(Ident, Vec<Element>)> = Vec::new();
            let in_flow = std::mem::take(&mut self.in_flow);
            for (at, (slot, nodes)) in filled.iter().enumerate() {
                let content = self.slot_content.iter().find(|(index, _)| *index == at).map(|(_, content)| content.clone());
                let outer = content.map(|content| std::mem::replace(&mut self.content, content));
                slots.push(((*slot).clone(), nodes.iter().map(|n| self.element(n)).collect()));
                if let Some(outer) = outer {
                    self.content = outer;
                }
            }
            self.in_flow = in_flow;
            let made_now = (self.exprs.len(), self.compares.len(), self.assigns.len(), self.canvases.len());
            let ok = passed.len() == used.len() && self.errors.len() == snapshot.errors && made_now == made;
            self.rollback(&snapshot);
            if !ok {
                return None;
            }
            let mut key = format!("{name}(");
            for (param, value) in args {
                let given = if !fixed.contains(param) && used.iter().any(|(p, _)| p == param) {
                    "_".to_string()
                } else if fixed.contains(param) {
                    value_key(value)
                } else {
                    "unused".to_string()
                };
                key.push_str(&format!("{param}: {given}, "));
            }
            key.push_str(") ");
            for (attribute, value) in shared {
                key.push_str(&format!("{attribute}: {}, ", value_key(value)));
            }
            key.push_str(&format!("{{ {} }}", slot_names.join(", ")));
            // What's in its body reads the fill the use sits on.
            key.push_str(&format!(" on {}", self.content.last().map_or("nothing".to_string(), color_key)));
            return Some(Use { component: component.name.clone(), key, params: used, args: passed, slots, body });
        }
        self.rollback(&snapshot);
        None
    }

    /// Whether a use's value for a parameter can be passed to a function (rather than written
    /// into its body): a name of the state or a row, words, a call, a comparison, Rust.
    fn passable(&self, value: &Value) -> bool {
        match value {
            Value::Number(..) => false,
            Value::Ident(name) => {
                self.fields.iter().any(|(f, _)| f == name)
                    || self.methods.iter().any(|m| m.name == *name)
                    || self.scopes.iter().any(|s| s.item == *name || s.index.as_ref() == Some(name))
            }
            _ => true,
        }
    }

    /// What a use passes for a parameter used as `kind`, checked where the use is.
    fn call_arg(&mut self, value: &Value, kind: ParamKind) -> Option<Arg> {
        match kind {
            ParamKind::Text => Some(Arg::Text(match value {
                Value::Str(lit) => TextSource::Literal(lit.value()),
                Value::Translated(key, args) => self.translated(key, args, "words")?,
                other => TextSource::Bound(self.text_binding(other)?),
            })),
            ParamKind::Id => self.test_id(value).map(Arg::Text),
            ParamKind::Action => self.action(value).map(Arg::Action),
            ParamKind::Icon => match value {
                Value::Str(lit) => {
                    let name = lit.value();
                    ICONS.iter().chain(EXTENDED_ICONS).find(|(sf, _)| *sf == name).map(|(_, material)| Arg::Icon { name, material })
                }
                _ => None,
            },
            ParamKind::Bool => {
                let (condition, field) = self.condition(value, "`if`", true)?;
                Some(Arg::Bool { condition, field })
            }
        }
    }

    fn children(&mut self, node: &Node) -> Vec<Element> {
        let outer = (self.in_flow, self.in_text);
        let through = node.kind == "if" || node.kind == "for";
        self.in_flow = outer.0 && through;
        self.in_text = outer.1 && through;
        let children = node.children.iter().map(|child| self.element(child)).collect();
        (self.in_flow, self.in_text) = outer;
        children
    }

    /// `actions: [("Move up", up(index)), …]`: each a name for people and an action.
    fn custom_actions(&mut self, value: Value) -> Vec<(TextSource, ActionRef)> {
        let usage = "`actions:` takes `[(\"Name\", action), …]`: words a screen reader says, and the action it calls";
        let Value::Expr(expr) = value else {
            self.error(value.span(), usage);
            return Vec::new();
        };
        let syn::Expr::Array(array) = *expr else {
            self.error(syn::spanned::Spanned::span(&*expr), usage);
            return Vec::new();
        };
        let mut actions = Vec::new();
        for element in array.elems {
            let span = syn::spanned::Spanned::span(&element);
            let syn::Expr::Tuple(pair) = element else {
                self.error(span, usage);
                continue;
            };
            let parts: Vec<Value> = pair.elems.iter().filter_map(|e| syn::parse2::<Value>(quote::ToTokens::to_token_stream(e)).ok()).collect();
            let [name, action] = &parts[..] else {
                self.error(span, usage);
                continue;
            };
            let name = match name {
                Value::Str(lit) => Some(TextSource::Literal(lit.value())),
                Value::Translated(key, args) => self.translated(key, args, "an action's name"),
                other => self.text_binding(other).map(TextSource::Bound),
            };
            if let (Some(name), Some(action)) = (name, self.action(action)) {
                actions.push((name, action));
            }
        }
        actions
    }

    /// A Text's block as its runs: Spans, and `for` and `if` around them.
    fn runs(&mut self, elements: Vec<Element>) -> Vec<Run> {
        let mut runs = Vec::new();
        for element in elements {
            match element {
                Element::Span(run) => runs.push(run),
                Element::If { test, then, otherwise } => {
                    let (then, otherwise) = (self.runs(then), self.runs(otherwise));
                    runs.push(Run::If { test, then, otherwise });
                }
                Element::For { field, item, index, reorder: None, children } => {
                    let inner = self.runs(children);
                    runs.push(Run::For { field, item, index, runs: inner });
                }
                Element::For { field, .. } => self.error(field.span(), "a Text's rows can't be reordered: `reorder:` is for a `for` of elements"),
                // Reported where it was read ([`Checker::element`]).
                _ => {}
            }
        }
        runs
    }

    fn no_children(&mut self, node: &Node) {
        if let Some(child) = node.children.first() {
            self.error(child.kind.span(), format!("{} has no children", node.kind));
        }
    }

    fn check_shader(&mut self, shader: &LitStr) {
        let Some(root) = self.shader_root else { return };
        let path = root.join(shader.value());
        let source = match std::fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) => {
                self.error(shader.span(), format!("can't read {}: {error}", path.display()));
                return;
            }
        };
        if let Err(message) = validate_shader(&source) {
            self.error(shader.span(), format!("{}: {message}", shader.value()));
        }
    }

    /// The names the generated model object exports must not collide, in Kotlin and Swift: as
    /// UniFFI writes them (`item_1` and `item1` are both `item1`).
    fn check_exported_names(&mut self, span: Span) {
        let reserved: Vec<String> = RESERVED.iter().map(|name| crate::text::camel(name)).collect();
        let mut exported = reserved.clone();
        let mut collisions = Vec::new();
        let mut add = |name: String, exported: &mut Vec<String>| {
            let written = crate::text::camel(&name);
            if exported.contains(&written) {
                collisions.push((name, written));
            } else {
                exported.push(written);
            }
        };
        for (name, _) in self.bindable() {
            let uses: Vec<_> = self.used_fields.iter().filter(|u| u.0 == name).collect();
            if !uses.is_empty() {
                add(name.to_string(), &mut exported);
                if uses.iter().any(|u| u.2) {
                    add(format!("set_{name}"), &mut exported);
                }
                if uses[0].1.is_list() {
                    add(format!("{name}_patch"), &mut exported);
                    add(format!("{name}_version"), &mut exported);
                }
            }
        }
        // A method used in several places (a component used twice) is exported once.
        let mut methods: Vec<String> = Vec::new();
        for method in self.used_getters.iter().chain(&self.used_actions).map(|m| m.to_string()) {
            if !methods.contains(&method) {
                methods.push(method);
            }
        }
        for name in methods {
            add(name, &mut exported);
        }
        for choice in self.compares.iter().chain(&self.assigns) {
            add(choice.name.to_string(), &mut exported);
        }
        for canvas in 0..self.canvases.len() {
            add(format!("canvas_{canvas}"), &mut exported);
            add(format!("canvas_{canvas}_gate"), &mut exported);
        }
        for expr in self.exprs.iter().filter(|e| e.list.is_none()) {
            add(expr.name.to_string(), &mut exported);
        }
        // A store declares what it shows; an action is only called.
        let shown = self.bindable().into_iter().map(|(name, _)| name).filter(|name| self.used_fields.iter().any(|u| u.0 == *name)).chain(self.used_getters.iter().cloned());
        let mut keywords: Vec<String> = shown.map(|name| crate::text::camel(&name.to_string())).filter(|name| crate::text::is_keyword(name)).collect();
        keywords.extend(self.used_actions.iter().map(|name| crate::text::camel(&name.to_string())).filter(|name| crate::text::is_keyword_call(name)));
        keywords.dedup();
        for name in keywords {
            self.error(span, format!("`{name}` is a keyword in Kotlin or Swift, which the generated code can't name; rename the field or method"));
        }
        for (name, written) in collisions {
            if reserved.contains(&written) {
                self.error(span, format!("`{name}` is a method the generated model already has (the model itself, its store, or UniFFI's Kotlin object); rename the field or method"));
                continue;
            }
            let same = if written == crate::text::camel(&name) && written != name { format!(", as `{written}` in Kotlin and Swift") } else { String::new() };
            self.error(span, format!("the generated model would have two `{name}` methods{same}; rename the field or method"));
        }
        // A listed record's fields are a Kotlin data class's and a Swift struct's.
        for record in self.records.iter().filter(|r| !r.held) {
            let mut seen: Vec<String> = Vec::new();
            for (field, _) in &record.fields {
                let written = crate::text::camel(&field.to_string());
                if seen.contains(&written) {
                    self.errors.push(syn::Error::new(field.span(), format!("{} would have two fields `{written}`; rename one", record.name)));
                }
                seen.push(written);
            }
        }
    }

    /// A field of a row's record the view names: as `row.field` in Kotlin and Swift.
    fn record_field_name(&mut self, field: &Ident) {
        let written = crate::text::camel(&field.to_string());
        if crate::text::is_keyword(&written) {
            self.error(field.span(), format!("`{written}` is a keyword in Kotlin or Swift, which a row can't name; rename the field"));
        }
    }
}

/// Every element's vocabulary, from the attribute table: (element, [(attribute, what it takes)]).
pub fn vocabulary() -> Vec<Vocabulary> {
    ELEMENTS.iter().chain(&["header"]).map(|e| (e.to_string(), crate::attributes::of(e).map(|a| (a.name.to_string(), Some(a.takes.describe()))).collect())).collect()
}

/// Parses and validates a Canvas shader, with the prelude in front, the way the runtime will
/// compile it on the device.
pub fn validate_shader(source: &str) -> Result<(), String> {
    let full = format!("{}{}", crate::SHADER_PRELUDE, source);
    let module = naga::front::wgsl::parse_str(&full).map_err(|e| e.emit_to_string(&full))?;
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
        .validate(&module)
        .map_err(|e| e.emit_to_string(&full))?;
    let has_fragment = module
        .entry_points
        .iter()
        .any(|ep| ep.name == "fs_main" && ep.stage == naga::ShaderStage::Fragment);
    if !has_fragment {
        return Err("needs `@fragment fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32>`".into());
    }
    Ok(())
}

/// The arguments of one element: the positional ones taken one by one, the named ones read from
/// the attribute table ([`Args::read`]); whatever is left over is an error.
struct Args<'n> {
    span: Span,
    /// The element, for the table.
    kind: String,
    positional: std::vec::IntoIter<&'n Value>,
    named: Vec<(&'n Ident, &'n Value)>,
    /// The attributes as written, in order (for the editor: see [`ViewRef`]).
    written: Vec<Ident>,
    /// Attributes theme.toml supplied: not in the view, so not for the editor.
    from_theme: Vec<String>,
}

/// An attribute's value, as its [`Takes`] reads it.
enum Got {
    Number(Num),
    Color(Color),
    Keyword(String),
    ChosenKeyword(Chosen<String>),
    Words(TextSource),
    Str(String),
    Flag(bool),
    Action(ActionRef),
    Condition(Ident),
    Test(Test),
    Fraction(Ident),
    /// What only its element knows how to read: the value as written.
    Own(Value),
}

/// An element's attributes, read: each the table gives it, with whether the view (or the theme)
/// gave it and what it read as (None: not given, or reported as wrong).
struct Read {
    got: Vec<(&'static str, bool, Option<Got>)>,
}

impl Read {
    /// Asked for by the element's arm, so a name the table doesn't give the element is a bug here.
    fn take(&mut self, name: &str) -> Option<Got> {
        let (_, _, got) = self.got.iter_mut().find(|(n, _, _)| *n == name).unwrap_or_else(|| panic!("the attribute table doesn't give this element `{name}`"));
        got.take()
    }

    fn given(&self, name: &str) -> bool {
        self.got.iter().any(|(n, given, _)| *n == name && *given)
    }

    fn number(&mut self, name: &str) -> Option<Num> {
        match self.take(name)? {
            Got::Number(n) => Some(n),
            _ => panic!("`{name}` isn't a Number"),
        }
    }

    fn color(&mut self, name: &str) -> Option<Color> {
        match self.take(name)? {
            Got::Color(c) => Some(c),
            _ => panic!("`{name}` isn't a Color"),
        }
    }

    fn keyword(&mut self, name: &str) -> Option<String> {
        match self.take(name)? {
            Got::Keyword(k) => Some(k),
            _ => panic!("`{name}` isn't a Keyword"),
        }
    }

    fn chosen_keyword(&mut self, name: &str) -> Option<Chosen<String>> {
        match self.take(name)? {
            Got::ChosenKeyword(k) => Some(k),
            _ => panic!("`{name}` isn't a ChosenKeyword"),
        }
    }

    /// [`Takes::Words`] or [`Takes::Label`].
    fn words(&mut self, name: &str) -> Option<TextSource> {
        match self.take(name)? {
            Got::Words(w) => Some(w),
            _ => panic!("`{name}` isn't Words"),
        }
    }

    fn string(&mut self, name: &str) -> Option<String> {
        match self.take(name)? {
            Got::Str(s) => Some(s),
            _ => panic!("`{name}` isn't a Str"),
        }
    }

    /// `name: true` (not given or `false`: false).
    fn flag(&mut self, name: &str) -> bool {
        self.flag_or(name, false)
    }

    fn flag_or(&mut self, name: &str, otherwise: bool) -> bool {
        match self.take(name) {
            Some(Got::Flag(b)) => b,
            None => otherwise,
            _ => panic!("`{name}` isn't a Flag"),
        }
    }

    fn action(&mut self, name: &str) -> Option<ActionRef> {
        match self.take(name)? {
            Got::Action(a) => Some(a),
            _ => panic!("`{name}` isn't an Action"),
        }
    }

    fn condition(&mut self, name: &str) -> Option<Ident> {
        match self.take(name)? {
            Got::Condition(c) => Some(c),
            _ => panic!("`{name}` isn't a Condition"),
        }
    }

    fn test(&mut self, name: &str) -> Option<Test> {
        match self.take(name)? {
            Got::Test(t) => Some(t),
            _ => panic!("`{name}` isn't a Test"),
        }
    }

    fn fraction(&mut self, name: &str) -> Option<Ident> {
        match self.take(name)? {
            Got::Fraction(f) => Some(f),
            _ => panic!("`{name}` isn't a Fraction"),
        }
    }

    fn own(&mut self, name: &str) -> Option<Value> {
        match self.take(name)? {
            Got::Own(v) => Some(v),
            _ => panic!("`{name}` isn't Own"),
        }
    }

    /// `fill:`, where it was given and the element takes it.
    fn fill(&mut self) -> Option<bool> {
        match self.got.iter_mut().find(|(n, _, _)| *n == "fill")?.2.take() {
            Some(Got::Flag(fill)) => Some(fill),
            _ => None,
        }
    }

    /// `name`, if the table gives the element that: what [`Self::style`] looks for.
    fn shared(&self, name: &str) -> bool {
        self.got.iter().any(|(n, _, _)| *n == name)
    }

    /// `margin` or `padding`, and its `_x`, `_y`, `_top`, `_bottom`, `_start` and `_end`.
    fn edges(&mut self, stem: &str) -> Edges {
        let mut side = |suffix: &str| {
            let name = format!("{stem}{suffix}");
            if self.shared(&name) { self.number(&name) } else { None }
        };
        let (all, x, y) = (side(""), side("_x"), side("_y"));
        let (top, bottom, start, end) = (side("_top"), side("_bottom"), side("_start"), side("_end"));
        Edges {
            top: top.or_else(|| y.clone()).or_else(|| all.clone()),
            bottom: bottom.or_else(|| y.clone()).or_else(|| all.clone()),
            start: start.or_else(|| x.clone()).or_else(|| all.clone()),
            end: end.or_else(|| x.clone()).or_else(|| all.clone()),
        }
    }

    /// The shared attributes this element takes (its own `label` or `action`, if any, read first).
    fn style(&mut self) -> Modifiers {
        macro_rules! shared {
            ($name:literal, $read:ident) => {
                if self.shared($name) { self.$read($name) } else { None }
            };
        }
        Modifiers {
            id: None,
            fill: false,
            hug: false,
            margin: self.edges("margin"),
            frame: shared!("frame", number),
            width: shared!("width", number),
            height: shared!("height", number),
            min_width: shared!("min_width", number),
            min_height: None,
            shadow: shared!("shadow", number),
            radius: shared!("radius", number),
            background: shared!("background", color),
            progress: None,
            border: shared!("border", color),
            border_width: shared!("border_width", number),
            dashed: shared!("border_style", keyword).as_deref() == Some("dashed"),
            enabled: shared!("enabled", condition),
            dimmed: shared!("dimmed", condition),
            opacity: shared!("opacity", number),
            action: shared!("action", action),
            label: shared!("label", words),
            // Canvas's and Slider's `value:` are their own (a Canvas's a binding, a Slider's
            // read in its arm first): the shared one is the containers' and Text's words.
            value: if matches!(self.got.iter().find(|(n, _, _)| *n == "value"), Some((_, _, Some(Got::Words(_))))) { self.words("value") } else { None },
            // Read by the checker, which knows its actions ([`Checker::modifiers`]).
            actions: Vec::new(),
            heading: self.shared("heading") && self.flag("heading"),
            checked: shared!("checked", test),
            padding: self.edges("padding"),
        }
    }
}

impl<'n> Args<'n> {
    fn new(node: &'n Node) -> Self {
        Args {
            span: node.kind.span(),
            kind: node.kind.to_string(),
            positional: node.positional.iter().collect::<Vec<_>>().into_iter(),
            named: node.named.iter().map(|(n, v)| (n, v)).collect(),
            written: node.named.iter().map(|(n, _)| n.clone()).collect(),
            from_theme: Vec::new(),
        }
    }

    /// Reads every attribute the table gives the element, in the table's order. An element's arm
    /// calls this after its positional arguments, so its names are noted in the order written.
    fn read(&mut self, checker: &mut Checker) -> Read {
        let mut got = Vec::new();
        let kind = self.kind.clone();
        for attribute in crate::attributes::of(&kind).filter(|a| a.name != "id") {
            let given = self.named.iter().any(|(n, _)| *n == attribute.name);
            let value = self.read_one(checker, attribute);
            got.push((attribute.name, given, value));
        }
        Read { got }
    }

    fn read_one(&mut self, checker: &mut Checker, attribute: &Attribute) -> Option<Got> {
        let name = attribute.name;
        let value = self.named(name)?;
        let what = format!("`{name}:`");
        match attribute.takes {
            Takes::Number => checker.chosen(&value, &what, true, &mut |checker, value| number(checker, name, value)).map(Got::Number),
            Takes::Color => self.color(checker, name, &value).map(Got::Color),
            Takes::Keyword(allowed) => match &value {
                Value::Ident(ident) if allowed.iter().any(|a| ident == a) => Some(Got::Keyword(ident.to_string())),
                other => {
                    checker.error(other.span(), format!("`{name}:` is one of: {}", allowed.join(", ")));
                    None
                }
            },
            Takes::ChosenKeyword(allowed) => checker
                .chosen(&value, &what, false, &mut |checker, value| match value {
                    Value::Ident(ident) if allowed.iter().any(|a| ident == a) => Some(ident.to_string()),
                    other => {
                        checker.error(other.span(), format!("`{name}:` is one of: {}", allowed.join(", ")));
                        None
                    }
                })
                .map(Got::ChosenKeyword),
            Takes::Words => match value {
                Value::Str(lit) => Some(Got::Words(TextSource::Literal(lit.value()))),
                Value::Translated(key, args) => checker.translated(&key, &args, name).map(Got::Words),
                other => match checker.param_ref(&other, ParamKind::Text) {
                    Some(param) => Some(Got::Words(TextSource::Bound(Binding::Field(param, ValueType::String)))),
                    None => {
                        checker.error(other.span(), format!("`{name}:` takes a string literal or t(\"key\")"));
                        None
                    }
                },
            },
            Takes::Label => match value {
                Value::Str(lit) => Some(Got::Words(TextSource::Literal(lit.value()))),
                Value::Translated(key, args) => checker.translated(&key, &args, &what).map(Got::Words),
                other => checker.text_binding(&other).map(|b| Got::Words(TextSource::Bound(b))),
            },
            Takes::Str => match value {
                Value::Str(lit) => Some(Got::Str(lit.value())),
                other => {
                    checker.error(other.span(), format!("`{name}:` takes a string literal"));
                    None
                }
            },
            Takes::Flag => match value {
                Value::Ident(v) if v == "true" => Some(Got::Flag(true)),
                Value::Ident(v) if v == "false" => Some(Got::Flag(false)),
                other => {
                    checker.error(other.span(), format!("`{name}:` is true or false"));
                    None
                }
            },
            Takes::Action => checker.action(&value).map(Got::Action),
            Takes::Condition => checker.condition(&value, &what, false).map(|(name, _)| Got::Condition(name)),
            Takes::Test => checker.test(&value, false, &what).map(Got::Test),
            Takes::Fraction => checker.fraction(&value, &what).map(Got::Fraction),
            Takes::Own(_) => Some(Got::Own(value)),
        }
    }

    fn positional(&mut self, checker: &mut Checker, what: &str) -> Option<Value> {
        let value = self.positional.next().map(clone_value);
        if value.is_none() {
            checker.error(self.span, format!("expected {what} as the first argument"));
        }
        value
    }

    /// The next positional words: a string literal or `t("ns:key")`.
    fn positional_words(&mut self, checker: &mut Checker, what: &str) -> Option<TextSource> {
        match self.positional(checker, what)? {
            Value::Str(lit) => Some(TextSource::Literal(lit.value())),
            Value::Translated(key, args) => checker.translated(&key, &args, what),
            other => match checker.param_ref(&other, ParamKind::Text) {
                Some(param) => Some(TextSource::Bound(Binding::Field(param, ValueType::String))),
                None => {
                    checker.error(other.span(), format!("expected {what} as a string literal or t(\"key\")"));
                    None
                }
            },
        }
    }

    fn ident(&mut self, checker: &mut Checker, what: &str) -> Option<Ident> {
        match self.positional(checker, what)? {
            Value::Ident(ident) => Some(ident),
            other => {
                checker.error(other.span(), format!("expected {what}"));
                None
            }
        }
    }

    fn named(&mut self, name: &str) -> Option<Value> {
        let at = self.named.iter().position(|(n, _)| *n == name)?;
        Some(clone_value(self.named.remove(at).1))
    }

    /// A color role from theme.toml (a look or a default may also name the palette), or one
    /// chosen by the state.
    fn color(&self, checker: &mut Checker, name: &'static str, value: &Value) -> Option<Color> {
        let from_theme = self.from_theme.iter().any(|n| n == name);
        checker.chosen(value, &format!("`{name}:`"), false, &mut |checker, value| match value {
            Value::Ident(token) if from_theme && [PLATFORM_SURFACE, PLATFORM_EDGE].contains(&token.to_string().as_str()) => Some(token.to_string()),
            Value::Ident(token) if checker.theme.colors.contains_key(&token.to_string()) && (from_theme || !checker.theme.private.contains(&token.to_string())) => {
                checker.refs.push(ViewRef::Token(TokenKind::Color, token.clone()));
                Some(token.to_string())
            }
            other => {
                if let Value::Ident(token) = other {
                    checker.refs.push(ViewRef::Token(TokenKind::Color, token.clone()));
                    // A raw palette value: views name what a color is for (decisions D11g).
                    if let Some(palette) = checker.theme.palette_name(&token.to_string()) {
                        let roles = checker.theme.roles_of(checker.theme.palette[&palette]);
                        let fix = match roles.as_slice() {
                            [] => format!("add a role for what it's for to theme.toml [colors] (`name = \"{palette}\"`), or a [look.name] that names it"),
                            [role] => format!("the role `{role}` is that color"),
                            roles => format!("the roles {} are that color", roles.iter().map(|r| format!("`{r}`")).collect::<Vec<_>>().join(", ")),
                        };
                        checker.error(other.span(), format!("`{name}: {token}` names theme.toml's palette (`{palette}`); views name roles: {fix}"));
                        return None;
                    }
                }
                let colors = checker.theme.roles();
                let message = format!("`{name}:` takes a color role from theme.toml [colors]{}", hint(&colors));
                checker.error(other.span(), message);
                None
            }
        })
    }

    /// Reports what's left over, naming what the element does take, and notes the attributes
    /// written (for the editor).
    fn finish(self, checker: &mut Checker, kind: &str, element: &Ident) {
        for extra in self.positional {
            checker.error(extra.span(), format!("{kind} takes no more positional arguments"));
        }
        let names: Vec<&str> = crate::attributes::of(kind).map(|a| a.name).collect();
        for (name, _) in &self.named {
            let written = name.to_string();
            if names.contains(&written.as_str()) {
                checker.error(name.span(), format!("`{name}` is given twice"));
                continue;
            }
            let renamed = crate::attributes::RENAMED.iter().find(|(old, element, _)| *old == written && (element.is_empty() || *element == kind));
            let guess = match renamed {
                Some((_, _, now)) => format!("; {now}"),
                None if self.from_theme.contains(&written) => " (it comes from theme.toml)".to_string(),
                None => guess(&names, &written),
            };
            checker.error(name.span(), format!("{kind} has no argument `{name}`{guess} ({kind} takes: {})", names.join(", ")));
        }
        // In the order written (`for … reorder:` isn't an element: nothing in twinui::view). A
        // Native view's own parameters (`minutes:`) are the app's names, not twinui::view's.
        if kind != "for" {
            let ours = |n: &Ident| kind != "Native" || names.contains(&n.to_string().as_str());
            for name in self.written.into_iter().filter(|n| !self.from_theme.contains(&n.to_string()) && ours(n)) {
                checker.refs.push(ViewRef::Attribute(element.clone(), name));
            }
        }
    }
}

/// The most a number in a view can be: Compose's `.dp` takes an Int or a Double, and past this
/// a literal is a Long, or has no digits (`1e400` is infinite).
const MOST: f64 = 1_000_000.0;

/// `n`, if `name:` can take it: Compose throws on a negative padding, and a literal past what
/// Kotlin reads fails only in Gradle.
fn in_range(checker: &mut Checker, name: &str, n: f64, span: Span) -> Option<f64> {
    let problem = if !n.is_finite() || n.abs() > MOST {
        format!("`{name}: {n}` is too big: at most {MOST}")
    } else if name == "opacity" && !(0.0..=1.0).contains(&n) {
        format!("`{name}:` is 0 to 1")
    } else if name == "lines" && n < 1.0 {
        format!("`{name}:` is at least 1")
    } else if n < 0.0 && !["gap", "tracking", "min", "max"].contains(&name) {
        format!("`{name}:` can't be negative")
    } else {
        return Some(n);
    };
    checker.error(span, problem);
    None
}

/// A number, or a spacing or radius token from theme.toml, for `name:`.
/// A file name of a picture both platforms bundle: PNG, JPEG or WebP.
fn is_picture_file(file: &str) -> bool {
    ["png", "jpg", "jpeg", "webp"].iter().any(|e| file.to_ascii_lowercase().ends_with(&format!(".{e}")))
}

fn number(checker: &mut Checker, name: &str, value: &Value) -> Option<f64> {
    match value {
        Value::Number(n, span, _) => in_range(checker, name, *n, *span),
        Value::Ident(token) => match checker.theme.length(&token.to_string()) {
            Some(n) => {
                checker.refs.push(ViewRef::Token(TokenKind::Length, token.clone()));
                in_range(checker, name, n, token.span())
            }
            None => {
                checker.refs.push(ViewRef::Token(TokenKind::Length, token.clone()));
                let message = format!("`{name}:` takes a number or a theme.toml spacing/radius token; no `{token}`{}", hint(&checker.theme.lengths()));
                checker.error(token.span(), message);
                None
            }
        },
        other => {
            checker.error(other.span(), format!("`{name}:` takes a number"));
            None
        }
    }
}

/// The crate root (`src/lib.rs`, or `src/main.rs`) when the crate has a src/components.rs that
/// it doesn't declare as `mod components;`. None when there's nothing to say (or the root
/// doesn't parse: the compiler says why).
pub(crate) fn loose_components(crate_dir: &Path) -> Option<String> {
    if !crate_dir.join("src/components.rs").is_file() {
        return None;
    }
    let root = ["src/lib.rs", "src/main.rs"].into_iter().find(|r| crate_dir.join(r).is_file())?;
    let file = syn::parse_file(&std::fs::read_to_string(crate_dir.join(root)).ok()?).ok()?;
    let declared = file.items.iter().any(|item| matches!(item, syn::Item::Mod(m) if m.ident == "components" && m.content.is_none()));
    (!declared).then(|| root.to_string())
}

/// Whether a component's function can't give a parameter this name: its own (`store`, `content`,
/// the screen's `modifier`, SwiftUI's `body`), what the emitted code names in an element's body
/// (`window`, `inner`, `g`, `it`, `translated`), and Kotlin's and Swift's keywords.
fn taken_param(name: &str) -> bool {
    crate::text::LOCALS.contains(&name) || crate::text::is_keyword(name)
}

/// A slot's parameter in the generated function: `content` for `children`, else its name.
pub fn slot_param(slot: &Ident) -> String {
    if slot == crate::ast::CHILDREN { "content".to_string() } else { crate::text::camel(&slot.to_string()) }
}

/// Every name in a view ref, as written.
fn view_ref_names(r: &ViewRef) -> Vec<String> {
    match r {
        ViewRef::StateField(n) | ViewRef::Method(n) | ViewRef::Unknown(n) | ViewRef::Element(n) | ViewRef::Component(n) | ViewRef::SharedComponent(n) | ViewRef::Token(_, n) => vec![n.to_string()],
        ViewRef::Field(a, b) | ViewRef::RecordField(a, b) | ViewRef::Attribute(a, b) => vec![a.to_string(), b.to_string()],
        ViewRef::Expr(tokens) => vec![tokens.to_string()],
    }
}

/// Whether a component's body, checked as a function, has each of its `count` slots once,
/// each in a container of the view (a Column, Row, Flow, Scroll, Box or Modal, or an `if` in one),
/// and a Modal only at its root (SwiftUI draws a screen's Modals in its overlay).
fn slots_in_place(body: &Element, count: usize) -> bool {
    fn walk(element: &Element, column: bool, root: bool, seen: &mut Vec<usize>) -> bool {
        match element {
            Element::Slot(index) => {
                seen.push(*index);
                column
            }
            Element::Styled { inner, .. } => walk(inner, column, root, seen),
            Element::Modal { children, .. } => root && children.iter().all(|c| walk(c, true, false, seen)),
            Element::Column { children, .. } | Element::Scroll { children, .. } | Element::Box { children, .. } => children.iter().all(|c| walk(c, true, false, seen)),
            Element::If { then, otherwise, .. } => then.iter().chain(otherwise).all(|c| walk(c, column, false, seen)),
            Element::Row { children, .. } | Element::Flow { children, .. } => children.iter().all(|c| walk(c, true, false, seen)),
            Element::For { children, .. } => children.iter().all(|c| walk(c, false, false, seen)),
            Element::List { header, children, .. } => header.iter().chain(children).all(|c| walk(c, false, false, seen)),
            Element::Use(_) => false,
            _ => true,
        }
    }
    let mut seen = Vec::new();
    let ok = walk(body, false, true, &mut seen);
    seen.sort();
    ok && seen == (0..count).collect::<Vec<_>>()
}

/// Whether something in this element takes taps or typing of its own.
fn has_control(element: &Element) -> bool {
    let mut found = false;
    element.visit(&mut |e| {
        found |= match e {
            Element::Styled { style, .. } => style.action.is_some(),
            Element::Button { .. } | Element::Toggle { .. } | Element::Input(_) | Element::TextField { .. } | Element::Native { .. } => true,
            Element::List { on_select, .. } => on_select.is_some(),
            _ => false,
        }
    });
    found
}

/// A color as it's checked, to tell two uses apart.
fn color_key(color: &Color) -> String {
    match color {
        Chosen::Fixed(token) => token.clone(),
        Chosen::If(test, then, otherwise) => format!("if {}{} {{ {} }} else {{ {} }}", if test.negated { "!" } else { "" }, test.condition, color_key(then), color_key(otherwise)),
        Chosen::Bound(getter) => getter.to_string(),
    }
}

/// A value as it's written, to tell two uses apart.
fn value_key(value: &Value) -> String {
    match value {
        Value::Str(lit) => format!("{:?}", lit.value()),
        Value::Number(n, ..) => n.to_string(),
        Value::Ident(name) => name.to_string(),
        Value::Call(name, args) => format!("{name}({})", args.iter().map(Ident::to_string).collect::<Vec<_>>().join(", ")),
        Value::Path(item, field) => format!("{item}.{field}"),
        Value::Translated(key, args) => {
            let args: Vec<String> = args.iter().map(|(name, value)| format!("{name}: {}", value_key(value))).collect();
            format!("t({:?}, {})", key.value(), args.join(", "))
        }
        Value::Equals(a, b) => format!("{} == {}", value_key(a), value_key(b)),
        Value::Set(a, b) => format!("set({}, {})", value_key(a), value_key(b)),
        Value::Expr(expr) => quote::ToTokens::to_token_stream(&**expr).to_string(),
    }
}

/// A component's body with the shared attributes a use gave put on its root, over what the body
/// says: on each branch of an `if` at the root, and on each child of a `for`.
fn on_root(mut body: Node, shared: &[(Ident, Value)]) -> Node {
    if shared.is_empty() {
        return body;
    }
    if body.kind == "if" || body.kind == "for" || body.kind.to_string().starts_with(FILL) {
        body.children = std::mem::take(&mut body.children).into_iter().map(|child| on_root(child, shared)).collect();
        body.else_children = std::mem::take(&mut body.else_children).into_iter().map(|child| on_root(child, shared)).collect();
        return body;
    }
    body.named.retain(|(name, _)| !shared.iter().any(|(attribute, _)| attribute == name));
    body.named.extend(shared.iter().cloned());
    body
}

/// `element` in its box model, unless it writes none of it.
fn styled(style: Modifiers, element: Element) -> Element {
    if style.is_empty() { element } else { Element::Styled { style: Box::new(style), inner: Box::new(element) } }
}

fn clone_value(value: &Value) -> Value {
    match value {
        Value::Str(lit) => Value::Str(lit.clone()),
        Value::Number(n, span, whole) => Value::Number(*n, *span, *whole),
        Value::Ident(ident) => Value::Ident(ident.clone()),
        Value::Call(ident, args) => Value::Call(ident.clone(), args.clone()),
        Value::Path(item, field) => Value::Path(item.clone(), field.clone()),
        Value::Translated(..) => value.clone(),
        Value::Equals(..) | Value::Set(..) | Value::Expr(..) => value.clone(),
    }
}

/// The exported name of `holder.field`, a field of a record the state holds.
fn held_name(holder: &Ident, field: &Ident) -> Ident {
    Ident::new(&format!("{holder}_{field}").replace("r#", ""), field.span())
}

/// What `written` was probably meant to be, as "; did you mean `x`?": the names a typo or two
/// away, or failing those, the ones it's part of (or that are part of it).
/// `notes:deleteModal.message` → `notes_delete_modal_message` (a method's name).
fn snake_words(key: &str) -> String {
    let mut out = String::new();
    for c in key.chars() {
        if c.is_ascii_uppercase() {
            out.push('_');
            out.push(c.to_ascii_lowercase());
        } else if c.is_ascii_alphanumeric() {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    out.split('_').filter(|w| !w.is_empty()).collect::<Vec<_>>().join("_")
}

pub(crate) fn guess<S: AsRef<str>>(names: &[S], written: &str) -> String {
    let lower = written.to_lowercase();
    let typos: Vec<&str> = names.iter().map(AsRef::as_ref).filter(|n| distance(&n.to_lowercase(), &lower) <= (n.len() / 3).clamp(1, 2)).collect();
    let near = if typos.is_empty() {
        names.iter().map(AsRef::as_ref).filter(|n| n.len() > 3 && lower.len() > 3 && (n.to_lowercase().contains(&lower) || lower.contains(&n.to_lowercase()))).collect()
    } else {
        typos
    };
    match &near[..] {
        [] => String::new(),
        _ => format!("; did you mean {}?", near.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(" or ")),
    }
}

/// Edits (insert, delete, change a letter) from `a` to `b`.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let cur = row[j];
            row[j] = (prev + usize::from(a[i - 1] != b[j - 1])).min(row[j] + 1).min(row[j - 1] + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

pub(crate) fn hint(candidates: &[String]) -> String {
    if candidates.is_empty() { String::new() } else { format!(" (available: {})", candidates.join(", ")) }
}

/// `Loadable<T>` (twinui::task's): its `T`.
fn loadable(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else { return None };
    let segment = path.path.segments.last()?;
    if segment.ident != "Loadable" {
        return None;
    }
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else { return None };
    match args.args.first()? {
        syn::GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}

pub(crate) fn value_type(ty: &Type, records: &[Ident]) -> Option<ValueType> {
    let Type::Path(path) = ty else { return None };
    if path.qself.is_some() {
        return None;
    }
    let segment = path.path.segments.last()?;
    match segment.ident.to_string().as_str() {
        "String" => Some(ValueType::String),
        "Option" => {
            let syn::PathArguments::AngleBracketed(args) = &segment.arguments else { return None };
            match args.args.first()? {
                syn::GenericArgument::Type(inner) if value_type(inner, records) == Some(ValueType::String) => {
                    Some(ValueType::OptString)
                }
                _ => None,
            }
        }
        "bool" => Some(ValueType::Bool),
        "i32" => Some(ValueType::Int),
        "f64" => Some(ValueType::Double),
        "u32" => Some(ValueType::UInt),
        "i64" => Some(ValueType::Long),
        "Date" => Some(ValueType::Date),
        "Time" => Some(ValueType::Time),
        "Vec" => {
            let syn::PathArguments::AngleBracketed(args) = &segment.arguments else { return None };
            match args.args.first()? {
                syn::GenericArgument::Type(inner) if value_type(inner, records) == Some(ValueType::String) => {
                    Some(ValueType::StringList)
                }
                syn::GenericArgument::Type(Type::Path(inner)) => {
                    let name = inner.path.get_ident()?;
                    records.iter().position(|r| r == name).map(ValueType::RecordList)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn is_f32x4(ty: &Type) -> bool {
    let Type::Array(array) = ty else { return false };
    let elem_is_f32 = matches!(&*array.elem, Type::Path(p) if p.path.is_ident("f32"));
    let len_is_4 = matches!(&array.len, syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(n), .. }) if n.base10_digits() == "4");
    elem_is_f32 && len_is_4
}

fn is_u32(ty: &Type) -> bool {
    matches!(ty, Type::Path(p) if p.path.is_ident("u32"))
}

fn classify(sig: &syn::Signature, records: &[Ident]) -> MethodKind {
    if !sig.generics.params.is_empty() || sig.asyncness.is_some() {
        return MethodKind::Other("it's generic or async");
    }
    let Some(receiver) = sig.receiver() else {
        return MethodKind::Other("it has no `self`");
    };
    if receiver.reference.is_none() {
        return MethodKind::Other("it takes `self` by value");
    }
    let args: Vec<&Type> = sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            FnArg::Typed(typed) => Some(&*typed.ty),
            FnArg::Receiver(_) => None,
        })
        .collect();
    let returns = match &sig.output {
        ReturnType::Default => None,
        ReturnType::Type(_, ty) => Some(&**ty),
    };
    if receiver.mutability.is_some() {
        return match (&args[..], returns) {
            ([], None) => MethodKind::Action { with_index: false },
            ([arg], None) if is_u32(arg) => MethodKind::Action { with_index: true },
            ([from, to], None) if is_u32(from) && is_u32(to) => MethodKind::Move,
            (_, Some(_)) => MethodKind::Other("actions return nothing"),
            _ => MethodKind::Other("actions take no arguments, one `index: u32`, or `from: u32, to: u32` (reorder)"),
        };
    }
    match (&args[..], returns) {
        ([], Some(ty)) if is_f32x4(ty) => MethodKind::Uniforms,
        ([], Some(ty)) => match value_type(ty, records) {
            Some(value) => MethodKind::Getter(value),
            None => MethodKind::Other("its return type isn't one views can show"),
        },
        ([], None) => MethodKind::Other("it returns nothing and takes `&self`, so it can't change anything"),
        _ => MethodKind::Other("methods a view reads take no arguments"),
    }
}

trait FieldSpan {
    fn ty_span(&self) -> Span;
}

impl FieldSpan for syn::Field {
    fn ty_span(&self) -> Span {
        syn::spanned::Spanned::span(&self.ty)
    }
}

trait SpanOf {
    fn span(&self) -> Span;
}

impl SpanOf for syn::Generics {
    fn span(&self) -> Span {
        self.lt_token.map_or_else(Span::call_site, |t| t.span)
    }
}

/// Whether the node writes `name:`.
fn args_has(node: &Node, name: &str) -> bool {
    node.named.iter().any(|(n, _)| n == name)
}

//! Between the checker and the emitters: what a view means, with each decision made once. The
//! checker says what was written; kotlin.rs and swift.rs print what's here, so they can't come
//! to different answers.

use crate::check::{ActionRef, Arg, Binding, BoxAlign, ButtonStyle, Chosen, Color, Control, Edges, Element, Input, Modifiers, NativeArg, Num, Options, PLATFORM_ACCENT, ParamKind, Screen, Shape, ValueType, Symbol, Run, Test, TextOptions, TextSource, TextStyle, slot_param, Picture, Stand};
use crate::text::{comment, local, pascal};
use syn::Ident;

/// What an element sits in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parent {
    Root,
    Column,
    Row,
    /// In a Box: what fills takes its width, and nothing takes a share of it.
    Box,
    /// In a Flow: each child at its natural size.
    Flow,
}

/// What an element takes of the space it's given (decision D9d).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fill {
    /// Its natural size.
    Natural,
    /// All the width.
    Width,
    /// A share of what's free along a Row or a Column.
    Share,
    /// All the width, and a share of what's free of the height.
    Rest,
    /// The width and the height.
    All,
}

/// What an element that says `fill` (or doesn't) takes in `parent`.
fn fill(parent: Parent, style: &Modifiers) -> Fill {
    match parent {
        _ if !style.fill => Fill::Natural,
        Parent::Flow => Fill::Natural,
        Parent::Row => Fill::Share,
        Parent::Root | Parent::Column | Parent::Box => Fill::Width,
    }
}

/// Where a leaf's content sits in a box bigger than it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// In the middle: of a `frame:`.
    Center,
    /// At the top and the start: of a fixed width or height, or of what it fills.
    TopStart,
}

/// What a Scroll or a List takes in `parent`: it has no size of its own.
fn scroll_fill(parent: Parent) -> Fill {
    match parent {
        Parent::Root | Parent::Box => Fill::All,
        Parent::Column => Fill::Rest,
        Parent::Row => Fill::Share,
        Parent::Flow => Fill::Natural,
    }
}

/// What a Spacer takes in `parent`: what's free, where anything shares it out.
fn spacer_fill(parent: Parent) -> Fill {
    match parent {
        Parent::Column | Parent::Row => Fill::Share,
        Parent::Root | Parent::Box | Parent::Flow => Fill::Natural,
    }
}

/// From this many lines of what an emitter writes, a piece of the view (an element, or an `if`
/// branch) is a function of its own (a private composable, a private View) instead of inline in
/// the screen's. Compose's Column, Row and Box are inline functions, so a screen emitted whole is
/// one method: a production app's biggest was 20,177 instructions, past what ART compiles. A
/// function of its own is also a restart scope: a change recomposes only the pieces that read it.
/// SwiftUI's type checker works on smaller expressions, and with the @Observable store a change
/// re-renders only the views whose body read it.
///
/// The count is of the emitted lines, so Compose and SwiftUI cut a screen in different places
/// (and number its pieces differently). What may be cut is in the tree: [`Node::movable`]. What
/// many small pieces add up to is cut by weight: [`PART_BUDGET`].
pub const SPLIT_LINES: usize = 40;

/// The most dex code units of a method ART compiles: a bigger one runs in the interpreter for the
/// life of the app, JIT or ahead of time, Baseline Profile or not. Past 10,000 it's skipped
/// without a word (`--huge-method-max`'s default, `HGraphBuilder::SkipCompilation`, for every
/// compiler filter but `everything`); from 16,383 it's also logged, "Method exceeds compiler
/// instruction limit" (`Compiler::IsPathologicalCase`). As of Android 16's ART (API 36).
pub const ART_LIMIT: usize = 10_000;

/// The most a composable's own code may weigh (see [`Node::weight`]), in dex code units.
///
/// [`SPLIT_LINES`] moves big pieces out, but a long run of small ones stays where it is: the
/// gallery's Scroll held some 200 elements, none of them 40 lines, and its screen was 32,337
/// code units (15,888 after R8), never compiled. So a list of elements that would weigh more than
/// this where it's written, after its pieces moved, is cut into runs of consecutive elements that
/// each weigh at most this, and each run is a composable of its own ([`runs`]). An `if`'s two
/// branches share it. Whatever an element holds inline is then at most this, so no composable
/// weighs more than this and an element's own weight (at most some 1,000): 7,000, with room under
/// [`ART_LIMIT`] for the estimate being off. Under this the examples' other screens aren't cut:
/// the biggest, Notes' list header, is 4,938. Compose only: SwiftUI has no such limit.
pub const PART_BUDGET: usize = 6_000;

/// What a call to a piece or a run weighs where it's called.
pub const PART_CALL: usize = 12;

/// Between a List's rows' children.
pub const ROW_GAP: f64 = 8.0;
/// Above and below a List's rows.
pub const ROW_PADDING: f64 = 4.0;
/// Between a List's header and its first row.
pub const HEADER_BELOW: f64 = 8.0;
/// The corners of a `shape: rounded` picture.
pub const ROUNDED: f64 = 12.0;

/// Which way a rule or a fixed gap runs through what it sits in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axis {
    /// Across a Row or a Flow: it has a width.
    Horizontal,
    /// Down anything else: it has a height.
    Vertical,
}

impl Parent {
    fn axis(self) -> Axis {
        match self {
            Parent::Row | Parent::Flow => Axis::Horizontal,
            Parent::Root | Parent::Column | Parent::Box => Axis::Vertical,
        }
    }
}

/// A screen, as the emitters print it. They print this and nothing else: all that's left of the
/// checked [`Screen`] for them is the store, the state's fields and methods.
pub struct Lowered<'a> {
    pub screen: &'a Screen,
    pub root: Node,
    /// The Modals, in order, for a platform that draws them over the screen's root rather than
    /// where they're written (SwiftUI: in place they'd share the layout's height).
    pub overlay: Vec<Overlay>,
    /// The components with children, one for each use's key and parent.
    pub functions: Vec<Function>,
    /// Whether the screen ends at the bottom with a scroll, which then clears the navigation bar
    /// itself: the root, or the root column's last element, is one.
    pub bottom_scroll: bool,
    /// See [`SPLIT_LINES`]: tests split from elsewhere (`usize::MAX`: never).
    pub split_at: usize,
    /// See [`PART_BUDGET`]: tests cut runs from elsewhere (`usize::MAX`: never).
    pub budget: usize,
}

impl Lowered<'_> {
    /// Whether a piece of this many lines moves out of the screen's function.
    pub fn splits(&self, lines: usize) -> bool {
        lines >= self.split_at
    }
}

/// An element, where it sits.
#[derive(Debug)]
pub struct Node {
    pub parent: Parent,
    /// What it takes of the space `parent` gives it.
    pub fill: Fill,
    pub style: Style,
    pub piece: Piece,
    /// The names of rows it reads, its own or around it.
    reads: Vec<String>,
    pub kind: Kind,
}

impl Node {
    /// About how many dex code units its own code takes, as Compose compiles it, in the function
    /// it's written in: without what's in it (each a node of its own), with its box. What
    /// [`PART_BUDGET`] is counted in: an estimate made from the tree, the same for every build.
    /// Fitted to dexdump of the gallery's debug build with every element a function of its own;
    /// on each example's and a production app's biggest composable dexdump counts 0.85–1.15 of it in a debug
    /// build (GalleryScreen: 32,337 for 36,978), and R8 shrinks a release build's further.
    pub fn weight(&self) -> usize {
        let fill = match self.fill {
            Fill::Natural => 0,
            Fill::Width | Fill::Share | Fill::All => 10,
            Fill::Rest => 20,
        };
        let own = match &self.kind {
            // Column, Row and Box are inline functions: each brings its whole layout node along.
            Kind::Column { .. } | Kind::Row { .. } | Kind::Box { .. } => 300,
            // FlowRow isn't inline; its content is a lambda of its own.
            Kind::Flow { .. } => 120,
            Kind::Scroll { scrolled, .. } => 340 + if scrolled.is_some() { 80 } else { 0 },
            Kind::Modal { scrim, .. } => 260 + if scrim.is_some() { 120 } else { 0 },
            Kind::List { header, .. } => 260 + if header.is_empty() { 0 } else { 180 },
            Kind::Text { options, ink, .. } => {
                let TextOptions { weight, upper, lines, tracking, center, italic, strike } = options;
                let set = [weight.is_some(), *upper, lines.is_some(), tracking.is_some(), *center, *italic, *strike, *ink != Ink::Platform].iter().filter(|&&b| b).count();
                60 + 12 * set
            }
            Kind::If { test, .. } => 40 + if test.field.is_some() { 6 } else { 0 },
            Kind::For { reorder, .. } => 40 + if reorder.is_some() { 120 } else { 0 },
            Kind::Icon { bound, .. } => 60 + if bound.is_some() { 10 } else { 0 },
            Kind::TextField { look: Some(look), .. } => 300 + if look.on_change.is_some() { 140 } else { 0 },
            Kind::TextField { look: None, .. } => 200,
            Kind::Button { .. } => 90,
            // A Row with a Text and a Switch.
            Kind::Toggle { .. } => 330,
            // A call to the runtime's control (TwinInputs.kt) with its arguments.
            Kind::Input(input) => 160 + if input.enabled.is_some() { 10 } else { 0 } + if input.color.is_some() { 30 } else { 0 },
            Kind::Canvas { .. } => 120,
            Kind::Native { args, .. } => 40 + 12 * args.len(),
            Kind::Spacer | Kind::Gap { .. } => 20,
            Kind::Divider { .. } => 40,
            Kind::Image { .. } | Kind::Photo { .. } => 70,
            Kind::Use { args, slots, .. } => 40 + 8 * args.len() + 30 * slots.len(),
            Kind::Slot(_) => 12,
            // Two Boxes.
            Kind::Progress { .. } => 560,
        };
        own + fill + self.style.weight()
    }
}

impl Node {
    /// Where an Icon's symbol or a picture, drawn at its `size:`, sits in its box: as in a fixed
    /// one ([`Style::fixed_at`]), and at the top and the start of what it fills, as a Text's words
    /// do. `size:` is what's drawn; `fill:`, like `width:`, is the box around it. `None`: its box
    /// is its size.
    pub fn sized_at(&self) -> Option<Place> {
        self.style.fixed_at().or((self.fill != Fill::Natural).then_some(Place::TopStart))
    }
}

impl Style {
    /// Where a leaf sits in a fixed box: in the middle of a `frame:`, at the top and the start of
    /// a fixed width or height. `None`: no fixed box.
    pub fn fixed_at(&self) -> Option<Place> {
        match (&self.frame, &self.width, &self.height) {
            (Some(_), _, _) => Some(Place::Center),
            (None, None, None) => None,
            _ => Some(Place::TopStart),
        }
    }
}

impl Style {
    /// What its modifiers weigh: see [`Node::weight`].
    fn weight(&self) -> usize {
        let Style { id, margin, frame, width, height, min_width, min_height, shadow, radius, background, progress, edge, enabled, dimmed, opacity, action, label, value, actions, heading, checked, padding } = self;
        let sides = |edges: &Edges| if edges.sides().iter().any(Option::is_some) { 22 } else { 0 };
        let set = [frame.is_some(), width.is_some(), height.is_some(), min_width.is_some(), min_height.is_some(), id.is_some(), opacity.is_some(), enabled.is_some(), dimmed.is_some()].iter().filter(|&&b| b).count();
        let shaped = [shadow.is_some(), radius.is_some(), background.is_some(), progress.is_some(), edge.is_some()].iter().filter(|&&b| b).count();
        let tap = if action.is_some() { 64 } else { 0 } + if label.is_some() { 48 } else { 0 };
        let read = [value.is_some(), *heading, checked.is_some()].iter().filter(|&&b| b).count() * 32 + actions.len() * 64;
        sides(margin) + sides(padding) + 16 * set + 26 * shaped + tap + read
    }
}

/// What can be moved into a function of its own: an element, or a branch of an `if`.
#[derive(Debug)]
pub struct Piece {
    /// What it's called there: the first test ID in it, to find it by.
    pub what: String,
    /// Whether it can move. In a component's function, whose parameters a piece would need
    /// passed, nothing can, and the screen's root stays.
    pub movable: bool,
    /// The locals of the rows around it that it reads, outermost first: what it has to be passed.
    pub reads: Vec<RowLocal>,
}

impl Piece {
    /// A run of consecutive elements as one piece: named by the first test ID in it, passed what
    /// any of them reads of the rows around them.
    pub fn run(nodes: &[Node]) -> Piece {
        let what = nodes.iter().map(|n| &n.piece.what).find(|what| *what != "piece").cloned().unwrap_or_else(|| "piece".into());
        let mut reads: Vec<RowLocal> = Vec::new();
        for local in nodes.iter().flat_map(|n| &n.piece.reads) {
            if !reads.contains(local) {
                reads.push(local.clone());
            }
        }
        Piece { what, movable: true, reads }
    }
}

/// A row's item or index, as a local of the emitted code.
#[derive(Clone, PartialEq, Debug)]
pub struct RowLocal {
    pub name: String,
    pub ty: RowType,
}

/// What a row's local holds.
#[derive(Clone, PartialEq, Debug)]
pub enum RowType {
    /// A String list's item.
    Words,
    /// A record list's item: the record's type, as UniFFI names it.
    Record(String),
    /// The row's position.
    Index,
}

impl RowType {
    /// Its name: Kotlin and Swift spell these alike.
    pub fn name(&self) -> &str {
        match self {
            RowType::Words => "String",
            RowType::Record(name) => name,
            RowType::Index => "Int",
        }
    }
}

/// The box model (decision D9a), as [`Modifiers`] with `fill` gone into [`Node::fill`] and the
/// border into [`Style::edge`], so an emitter can't read them as written.
#[derive(Clone, Default, Debug)]
pub struct Style {
    pub id: Option<TextSource>,
    pub margin: Edges,
    pub frame: Option<Num>,
    pub width: Option<Num>,
    pub height: Option<Num>,
    pub min_width: Option<Num>,
    pub min_height: Option<Num>,
    pub shadow: Option<Num>,
    pub radius: Option<Num>,
    pub background: Option<Color>,
    pub progress: Option<(Ident, Color)>,
    pub edge: Option<Edge>,
    pub enabled: Option<Ident>,
    pub dimmed: Option<Ident>,
    pub opacity: Option<Num>,
    pub action: Option<ActionRef>,
    pub label: Option<TextSource>,
    pub value: Option<TextSource>,
    pub actions: Vec<(TextSource, ActionRef)>,
    pub heading: bool,
    pub checked: Option<Test>,
    pub padding: Edges,
}

impl Style {
    /// Every field by name, so a new one doesn't compile until it's here.
    fn of(modifiers: &Modifiers) -> Style {
        let Modifiers { id, margin, fill: _, hug: _, frame, width, height, min_width, min_height, shadow, radius, background, progress, border, border_width, dashed, enabled, dimmed, opacity, action, label, value, actions, heading, checked, padding } = modifiers.clone();
        let edge = border.and_then(|color| Edge::drawn(color, border_width, dashed));
        Style { id, margin, frame, width, height, min_width, min_height, shadow, radius, background, progress, edge, enabled, dimmed, opacity, action, label, value, actions, heading, checked, padding }
    }

    /// The same without its padding: what goes around a scroll's content, or into a field's.
    pub fn without_padding(&self) -> Style {
        Style { padding: Edges::default(), ..self.clone() }
    }
}

/// A border that's drawn.
#[derive(Clone, Debug)]
pub struct Edge {
    pub color: Color,
    pub width: Num,
    /// In 6-point dashes, 6 apart.
    pub dashed: bool,
}

impl Edge {
    /// An edge is a point wide unless it says; a solid one of no width isn't there.
    fn drawn(color: Color, width: Option<Num>, dashed: bool) -> Option<Edge> {
        let width = width.unwrap_or(Chosen::Fixed(1.0));
        (dashed || width.fixed().is_none_or(|w| *w > 0.0)).then_some(Edge { color, width, dashed })
    }
}

/// A TextField drawn the app's way (its box is its [`Style`]).
#[derive(Clone, Debug)]
pub struct FieldLook {
    pub style: Option<String>,
    pub color: Option<Color>,
    pub placeholder_color: Option<Color>,
    pub capitalize: Option<String>,
    pub keyboard: Option<String>,
    pub on_change: Option<ActionRef>,
    /// A text area that grows, rather than one line.
    pub multiline: bool,
}

impl FieldLook {
    fn of(look: &crate::check::FieldLook) -> FieldLook {
        let crate::check::FieldLook { style, color, placeholder_color, capitalize, keyboard, on_change, lines } = look.clone();
        FieldLook { style, color, placeholder_color, capitalize, keyboard, on_change, multiline: lines.fixed().is_none_or(|n| *n > 1.0) }
    }
}

/// One branch of an `if`, which is a piece as an element is.
#[derive(Debug)]
pub struct Branch {
    pub piece: Piece,
    pub nodes: Vec<Node>,
}

/// What an element is. As [`Element`], with each thing the emitters would otherwise decide
/// decided, and every child a [`Node`] that knows where it sits.
#[derive(Debug)]
pub enum Kind {
    Column { gap: Num, center: bool, children: Vec<Node> },
    /// `rule`: a Divider runs down it, stretching to the row's height.
    /// `stacked`: with `stacks: true`, the children again as a Column's, for when they don't fit.
    Row { gap: Num, center: bool, top: bool, rule: bool, children: Vec<Node>, stacked: Option<Vec<Node>> },
    Box { align: BoxAlign, children: Vec<Node> },
    Modal { shown: Ident, on_dismiss: Option<ActionRef>, scrim: Option<Color>, max_width: Option<Num>, margin: Edges, dismiss_outside: bool, sheet: bool, children: Vec<Node> },
    Progress { value: Ident, color: Color, track: Option<Color> },
    Flow { gap: Num, children: Vec<Node> },
    /// `runs`: its words in runs of their own looks, `source` empty.
    Text { source: TextSource, style: TextStyle, ink: Ink, options: TextOptions, runs: Vec<Run> },
    If { test: Test, then: Branch, otherwise: Branch },
    /// `item`, `index`: the row's locals (`_`: no index).
    For { field: Ident, item: String, index: String, reorder: Option<Ident>, children: Vec<Node> },
    Icon { symbol: Chosen<Symbol>, bound: Option<Binding>, size: Num, color: Option<Color>, label: Option<TextSource> },
    TextField { field: Ident, placeholder: TextSource, on_submit: Option<ActionRef>, look: Option<FieldLook> },
    Button { title: TextSource, action: ActionRef, style: ButtonStyle, label: Option<TextSource> },
    Toggle { title: TextSource, field: Ident },
    /// A Picker, Segmented, Slider or DatePicker: the runtime's control (TwinInputs.kt and
    /// TwinInputs.swift) for each.
    Input(Box<Input>),
    Scroll { gap: Num, center: bool, scrolled: Option<Ident>, children: Vec<Node> },
    /// `item`, `index`: the row's locals (`_`: no index; a row that's tapped has one).
    List { field: Ident, item: String, index: String, header: Vec<Node>, header_gap: Num, on_select: Option<Ident>, key: Option<Ident>, children: Vec<Node> },
    Canvas { index: usize, label: String, value: Option<Binding> },
    Native { name: String, args: Vec<(Ident, NativeArg)> },
    Spacer,
    Gap { size: Num, axis: Axis },
    Divider { color: Option<Color>, thickness: Num, axis: Axis },
    Image { source: Picture, label: Option<TextSource>, size: Num, shape: Shape },
    Photo { source: Binding, label: Option<TextSource>, size: Num, shape: Shape },
    /// A call to [`Lowered::functions`]' `function`: `args` beside its `params`, each of `slots`
    /// beside its slots. `modal`: its root is a Modal, so it's drawn as one is.
    Use { function: usize, args: Vec<Arg>, slots: Vec<Vec<Node>>, modal: bool },
    /// In a function's body: its slot of this name.
    Slot(String),
}

/// A component with children as a function of its own, for one key and parent.
#[derive(Debug)]
pub struct Function {
    /// The component's name.
    pub component: String,
    pub parent: Parent,
    pub params: Vec<(Ident, ParamKind)>,
    /// Each slot's parameter, with the parent its children have there.
    pub slots: Vec<(String, Parent)>,
    pub body: Node,
}

impl Kind {
    /// What's directly in it, in order: a List's header and rows, an `if`'s branches, a use's
    /// children (its body is in its [`Function`]).
    pub fn children(&self) -> Vec<&Node> {
        match self {
            Kind::Row { children, stacked, .. } => children.iter().chain(stacked.iter().flatten()).collect(),
            Kind::Column { children, .. } | Kind::Box { children, .. } | Kind::Modal { children, .. } | Kind::Flow { children, .. } | Kind::Scroll { children, .. } | Kind::For { children, .. } => children.iter().collect(),
            Kind::If { then, otherwise, .. } => then.nodes.iter().chain(&otherwise.nodes).collect(),
            Kind::List { header, children, .. } => header.iter().chain(children).collect(),
            Kind::Use { slots, .. } => slots.iter().flatten().collect(),
            Kind::Progress { .. }
            | Kind::Text { .. }
            | Kind::Icon { .. }
            | Kind::TextField { .. }
            | Kind::Button { .. }
            | Kind::Toggle { .. }
            | Kind::Input(_)
            | Kind::Canvas { .. }
            | Kind::Native { .. }
            | Kind::Spacer
            | Kind::Gap { .. }
            | Kind::Divider { .. }
            | Kind::Image { .. }
            | Kind::Photo { .. }
            | Kind::Slot(_) => Vec::new(),
        }
    }

    /// What's in it reads, and it doesn't bind itself.
    fn inside(&self) -> Vec<String> {
        let all = |nodes: &[Node]| nodes.iter().flat_map(|n| n.reads.iter().cloned()).collect::<Vec<_>>();
        match self {
            Kind::For { item, index, children, .. } => all(children).into_iter().filter(|name| name != item && name != index).collect(),
            Kind::List { item, index, header, children, .. } => {
                let rows = all(children).into_iter().filter(|name| name != item && name != index);
                all(header).into_iter().chain(rows).collect()
            }
            other => other.children().into_iter().flat_map(|n| n.reads.iter().cloned()).collect(),
        }
    }
}

/// The color of a Text.
///
/// The checker works out what a Text on a fill gets (the fill's `on` role, the theme's `text`),
/// because a component's use depends on it: what its body reads goes in the use's key, and a
/// parameter that chooses a fill can't be one. What it leaves open is decided here.
#[derive(Clone, PartialEq, Debug)]
pub enum Ink {
    /// A theme color, or one chosen by the state.
    Named(Color),
    /// The platform's text color for what's secondary: a caption in an app with no role for it.
    Secondary,
    /// The platform's text color.
    Platform,
}

impl Ink {
    fn of(color: Option<&Color>, style: &TextStyle) -> Ink {
        match (color, style) {
            (Some(color), _) => Ink::Named(color.clone()),
            (None, TextStyle::Caption) => Ink::Secondary,
            (None, _) => Ink::Platform,
        }
    }
}

/// A place in a screen's overlay.
#[derive(Debug)]
pub enum Overlay {
    /// A Modal, or a use of a component that's one, at the root.
    Drawn(Node),
    /// What's in a Modal: while it shows.
    Shown { shown: Ident, inner: Vec<Overlay> },
    /// What's in an `if`: where it's written, what it's in decides whether it shows.
    If { test: Test, then: Vec<Overlay>, otherwise: Vec<Overlay> },
}

/// A screen's view, with its decisions made.
pub fn lower(screen: &Screen) -> Lowered<'_> {
    let mut lowering = Lowering { screen, functions: Vec::new(), keys: Vec::new(), slots: Vec::new(), in_function: 0, rows: Vec::new() };
    let mut root = lowering.node(&screen.root, Parent::Root);
    root.piece.movable = false;
    let mut overlay = Vec::new();
    lowering.overlay(&screen.root, &mut overlay);
    Lowered { screen, root, overlay, functions: lowering.functions, bottom_scroll: bottom_scroll(&screen.root), split_at: SPLIT_LINES, budget: PART_BUDGET }
}

/// Every `Native("Name", …)` in a screen, in its components' bodies and children too.
pub fn natives(screen: &Screen) -> Vec<(String, Vec<(Ident, NativeArg)>)> {
    let mut found = Vec::new();
    screen.root.visit(&mut |e| {
        if let Element::Native { name, args } = e {
            found.push((name.clone(), args.clone()));
        }
    });
    found
}

/// What an emitter has moved out of a screen's function so far: pieces and components' functions.
#[derive(Default)]
pub struct Moved {
    /// Each one's source, in the order they were finished.
    pub sources: Vec<String>,
    /// The components' functions among them: their place in [`Lowered::functions`], their name.
    names: Vec<(usize, String)>,
}

impl Moved {
    /// The name of a piece that's about to be added.
    pub fn part(&self, screen: &str) -> String {
        format!("{screen}Part{}", self.sources.len() + 1)
    }

    /// The name of a component's function, once it's written.
    pub fn function(&self, function: usize) -> Option<String> {
        self.names.iter().find(|(f, _)| *f == function).map(|(_, name)| name.clone())
    }

    /// A name for a component's function: the screen's and the component's, numbered past what's
    /// written, and out of the way of the names a screen's own code has.
    pub fn name(&self, screen: &str, component: &str) -> String {
        let base = if ["Screen", "Store", "Model", "Observer"].contains(&component) { format!("{screen}{component}View") } else { format!("{screen}{component}") };
        let mut name = base.clone();
        let mut n = 1;
        while self.names.iter().any(|(_, taken)| *taken == name) {
            n += 1;
            name = format!("{base}{n}");
        }
        name
    }

    /// A component's function, written.
    pub fn add_function(&mut self, function: usize, name: String, source: String) {
        self.sources.push(source);
        self.names.push((function, name));
    }
}

/// Whether an element ends at the bottom with a scroll (or list): itself, or every branch of an
/// `if` (a screen that swaps a form for a list).
fn ends_in_scroll(element: &Element) -> bool {
    match element.untagged() {
        Element::Scroll { .. } | Element::List { .. } => true,
        Element::If { then, otherwise, .. } => then.last().is_some_and(ends_in_scroll) && otherwise.last().is_some_and(ends_in_scroll),
        _ => false,
    }
}

/// A scroll at the bottom of the screen (the root, or the root column's last element) clears the
/// navigation bar itself; anything else (a footer under the scroll) leaves it to the screen.
fn bottom_scroll(root: &Element) -> bool {
    match root.untagged() {
        // A modal overlays the screen; it isn't at the bottom of it.
        Element::Column { children, .. } => children.iter().rfind(|c| !matches!(c.untagged(), Element::Modal { .. })).is_some_and(ends_in_scroll),
        root => ends_in_scroll(root),
    }
}

/// Consecutive elements weighing these (each with what's still in it), cut into runs that each
/// weigh at most `budget`, or one element alone: none if they weigh no more than that together.
pub fn runs(weights: &[usize], budget: usize) -> Vec<std::ops::Range<usize>> {
    if weights.iter().sum::<usize>() <= budget {
        return Vec::new();
    }
    let mut runs: Vec<std::ops::Range<usize>> = Vec::new();
    let mut weight = 0;
    for (at, w) in weights.iter().enumerate() {
        match runs.last_mut() {
            Some(run) if weight + w <= budget => {
                run.end = at + 1;
                weight += w;
            }
            _ => {
                runs.push(at..at + 1);
                weight = *w;
            }
        }
    }
    runs
}

/// What a piece is called in its function's comment: the first test ID in it, to find it by.
fn landmark(elements: &[Element]) -> String {
    let mut id = None;
    for element in elements {
        element.visit(&mut |e| {
            if let (None, Element::Styled { style, .. }) = (&id, e) {
                if let Some(TextSource::Literal(tag)) = &style.id {
                    id = Some(tag.clone());
                }
            }
        });
    }
    id.map_or("piece".into(), |id: String| format!("piece with `{}`", comment(&id)))
}

/// Whether a Modal is in this element, as [`Lowering::overlay`] draws one: looked for in a use's
/// children, not its body, unless that's what it is.
fn has_modal(e: &Element) -> bool {
    match e {
        Element::Modal { .. } => true,
        Element::Column { children, .. } | Element::Row { children, .. } | Element::Box { children, .. } | Element::Flow { children, .. } | Element::Scroll { children, .. } => children.iter().any(has_modal),
        Element::Styled { inner, .. } => has_modal(inner),
        Element::If { then, otherwise, .. } => then.iter().chain(otherwise).any(has_modal),
        Element::List { header, .. } => header.iter().any(has_modal),
        Element::Use(used) => matches!(used.body.untagged(), Element::Modal { .. }) || used.slots.iter().flat_map(|(_, children)| children).any(has_modal),
        // The checker keeps a Modal out of rows, so it never needs a row's names here.
        Element::For { .. } | Element::Slot(_) | Element::Progress { .. } | Element::Text { .. } | Element::Span(_) | Element::Icon { .. } | Element::TextField { .. } | Element::Button { .. } | Element::Toggle { .. } | Element::Input(_) | Element::Canvas { .. } | Element::Native { .. } | Element::Spacer | Element::Gap(_) | Element::Divider { .. } | Element::Image { .. } | Element::Photo { .. } => false,
    }
}

/// A field (not a getter) the view lists: its store copy is patched, not replaced.
pub fn is_list_field(screen: &Screen, name: &str) -> bool {
    screen.fields.iter().any(|f| f.ty.is_list() && f.name == name)
}

/// The row locals a Text's runs read: whether a `for`'s index is.
pub fn run_reads(runs: &[Run]) -> Vec<String> {
    let mut reads = Reads::default();
    reads.runs(runs);
    reads.0
}

/// The row locals a piece of view reads: names of rows, whatever they're read for.
#[derive(Default)]
struct Reads(Vec<String>);

impl Reads {
    fn item(&mut self, name: &Ident) {
        self.0.push(local(name));
    }

    fn binding(&mut self, binding: &Binding) {
        match binding {
            Binding::Item(item) | Binding::ItemField(item, _, _) => self.item(item),
            Binding::Field(..) | Binding::Getter(..) => {}
        }
    }

    fn words(&mut self, source: &TextSource) {
        if let TextSource::Bound(bound) = source {
            self.binding(bound);
        }
    }

    fn action(&mut self, action: &ActionRef) {
        if let ActionRef::WithIndex(_, index) = action {
            self.item(index);
        }
    }

    /// What a Text's runs read; a `for`'s own row isn't read from outside it.
    fn runs(&mut self, runs: &[Run]) {
        for run in runs {
            match run {
                Run::Span { source, color, background, weight, .. } => {
                    self.words(source);
                    color.iter().chain(background).for_each(|c| self.chosen(c));
                    weight.iter().for_each(|w| self.chosen(w));
                }
                Run::If { test, then, otherwise } => {
                    self.test(test);
                    self.runs(then);
                    self.runs(otherwise);
                }
                Run::For { item, index, runs, .. } => {
                    let mut inside = Reads::default();
                    inside.runs(runs);
                    let own = [Some(local(item)), index.as_ref().map(local)];
                    self.0.extend(inside.0.into_iter().filter(|name| !own.contains(&Some(name.clone()))));
                }
            }
        }
    }

    fn test(&mut self, test: &Test) {
        if test.field.is_some() {
            self.item(&test.condition);
        }
    }

    fn chosen<T>(&mut self, value: &Chosen<T>) {
        value.tests().into_iter().for_each(|test| self.test(test));
    }

    fn edges(&mut self, edges: &Edges) {
        edges.sides().into_iter().flatten().for_each(|side| self.chosen(side));
    }

    /// Every field by name, so a new one doesn't compile until it's thought about.
    fn style(&mut self, style: &Style) {
        let Style { id, margin, frame, width, height, min_width, min_height, shadow, radius, background, progress, edge, enabled: _, dimmed: _, opacity, action, label, value, actions, heading: _, checked, padding } = style;
        id.iter().chain(label).chain(value).for_each(|words| self.words(words));
        checked.iter().for_each(|test| self.test(test));
        for (name, action) in actions {
            self.words(name);
            self.action(action);
        }
        self.edges(margin);
        self.edges(padding);
        [frame, width, height, min_width, min_height, shadow, radius, opacity].into_iter().flatten().for_each(|n| self.chosen(n));
        background.iter().chain(progress.iter().map(|(_, color)| color)).for_each(|color| self.chosen(color));
        if let Some(edge) = edge {
            self.chosen(&edge.color);
            self.chosen(&edge.width);
        }
        action.iter().for_each(|a| self.action(a));
    }

    /// What's written on it and what's in it. Every element by name, so a new one doesn't
    /// compile until it's thought about.
    fn node(&mut self, style: &Style, kind: &Kind, inside: &[String]) {
        self.style(style);
        self.0.extend_from_slice(inside);
        match kind {
            Kind::Column { gap, .. } | Kind::Row { gap, .. } | Kind::Flow { gap, .. } | Kind::Scroll { gap, .. } => self.chosen(gap),
            Kind::Modal { on_dismiss, scrim, max_width, margin, .. } => {
                on_dismiss.iter().for_each(|a| self.action(a));
                scrim.iter().for_each(|c| self.chosen(c));
                max_width.iter().for_each(|n| self.chosen(n));
                self.edges(margin);
            }
            Kind::Progress { color, track, .. } => {
                self.chosen(color);
                track.iter().for_each(|c| self.chosen(c));
            }
            Kind::Text { source, ink, options, runs, .. } => {
                self.words(source);
                self.runs(runs);
                if let Ink::Named(color) = ink {
                    self.chosen(color);
                }
                options.weight.iter().for_each(|w| self.chosen(w));
                options.lines.iter().chain(&options.tracking).for_each(|n| self.chosen(n));
            }
            Kind::If { test, .. } => self.test(test),
            Kind::Icon { symbol, bound, size, color, label } => {
                self.chosen(symbol);
                bound.iter().for_each(|b| self.binding(b));
                self.chosen(size);
                color.iter().for_each(|c| self.chosen(c));
                label.iter().for_each(|l| self.words(l));
            }
            Kind::TextField { placeholder, on_submit, look, .. } => {
                self.words(placeholder);
                on_submit.iter().for_each(|a| self.action(a));
                if let Some(look) = look {
                    look.color.iter().chain(&look.placeholder_color).for_each(|c| self.chosen(c));
                    look.on_change.iter().for_each(|a| self.action(a));
                }
            }
            Kind::Button { title, action, label, .. } => {
                self.words(title);
                self.action(action);
                label.iter().for_each(|l| self.words(l));
            }
            Kind::Toggle { title, .. } => self.words(title),
            Kind::Input(input) => {
                self.words(&input.label);
                input.color.iter().for_each(|c| self.chosen(c));
                match &input.control {
                    Control::Picker(Options::Listed(options)) | Control::Segmented(Options::Listed(options)) => options.iter().for_each(|o| self.words(o)),
                    Control::Slider { min, max, step, value } => {
                        [min, max].into_iter().chain(step).for_each(|n| self.chosen(n));
                        self.words(value);
                    }
                    Control::Picker(Options::Bound(_)) | Control::Segmented(Options::Bound(_)) | Control::DatePicker(_) => {}
                }
            }
            Kind::List { header_gap, .. } => self.chosen(header_gap),
            Kind::Canvas { value, .. } => value.iter().for_each(|b| self.binding(b)),
            Kind::Native { args, .. } => {
                for (_, arg) in args {
                    match arg {
                        NativeArg::Value(bound) => self.binding(bound),
                        NativeArg::Action(action) => self.action(action),
                        NativeArg::Bind(..) | NativeArg::Str(_) | NativeArg::Number(_) => {}
                    }
                }
            }
            Kind::Gap { size, .. } => self.chosen(size),
            Kind::Divider { color, thickness, .. } => {
                color.iter().for_each(|c| self.chosen(c));
                self.chosen(thickness);
            }
            Kind::Image { source, label, size, .. } => {
                if let Picture::Url { url, placeholder, failure } = source {
                    self.binding(url);
                    for stand in placeholder.iter().chain(failure) {
                        if let Stand::Icon { color: Some(color), .. } = stand {
                            self.chosen(color);
                        }
                    }
                }
                label.iter().for_each(|l| self.words(l));
                self.chosen(size);
            }
            Kind::Photo { source, label, size, .. } => {
                self.binding(source);
                label.iter().for_each(|l| self.words(l));
                self.chosen(size);
            }
            Kind::Use { args, .. } => {
                for arg in args {
                    match arg {
                        Arg::Text(source) => self.words(source),
                        Arg::Action(action) => self.action(action),
                        Arg::Bool { condition, field } => {
                            if field.is_some() {
                                self.item(condition);
                            }
                        }
                        Arg::Icon { .. } => {}
                    }
                }
            }
            Kind::Box { .. } | Kind::For { .. } | Kind::Spacer | Kind::Slot(_) => {}
        }
    }
}

struct Lowering<'s> {
    screen: &'s Screen,
    functions: Vec<Function>,
    /// What [`Self::functions`] are for: a use's key and parent.
    keys: Vec<String>,
    /// While a function's body is lowered: each slot's parameter, and where it went.
    slots: Vec<(String, Option<Parent>)>,
    /// How many functions' bodies are being lowered.
    in_function: usize,
    /// The locals of the rows around this point, outermost first.
    rows: Vec<RowLocal>,
}

impl Lowering<'_> {
    fn nodes(&mut self, elements: &[Element], parent: Parent) -> Vec<Node> {
        elements.iter().map(|e| self.node(e, parent)).collect()
    }

    /// `body`, in a row of the list `field` with this item and index (`_`: none).
    fn in_row<T>(&mut self, field: &Ident, item: &str, index: &str, body: impl FnOnce(&mut Self) -> T) -> T {
        let depth = self.rows.len();
        let list = self.screen.fields.iter().find(|f| f.name == *field).expect("a row's list is a field of the state");
        let ty = match list.ty {
            ValueType::StringList => RowType::Words,
            ValueType::RecordList(record) => RowType::Record(pascal(&self.screen.records[record].name.to_string())),
            _ => panic!("a row's list is a list"),
        };
        self.rows.push(RowLocal { name: item.to_string(), ty });
        if index != "_" {
            self.rows.push(RowLocal { name: index.to_string(), ty: RowType::Index });
        }
        let out = body(self);
        self.rows.truncate(depth);
        out
    }

    /// A piece here that reads `reads`: of the rows around it, the innermost of each name.
    fn piece(&self, what: String, reads: &[String]) -> Piece {
        let mut read: Vec<RowLocal> = Vec::new();
        for row in self.rows.iter().rev() {
            if reads.contains(&row.name) && !read.iter().any(|taken| taken.name == row.name) {
                read.push(row.clone());
            }
        }
        read.reverse();
        Piece { what, movable: self.in_function == 0, reads: read }
    }

    fn node(&mut self, element: &Element, parent: Parent) -> Node {
        let what = landmark(std::slice::from_ref(element));
        // What's written on it is its box, whatever's inside.
        let (modifiers, inner) = match element {
            Element::Styled { style, inner } => ((**style).clone(), &**inner),
            other => (Modifiers::default(), other),
        };
        let mut inner = inner;
        while let Element::Styled { inner: next, .. } = inner {
            inner = next;
        }
        let fill = match inner {
            Element::Scroll { .. } | Element::List { .. } => scroll_fill(parent),
            Element::Spacer => spacer_fill(parent),
            // The screen's root column is the screen, unless it says `fill: false`.
            Element::Column { .. } if parent == Parent::Root && !modifiers.hug => Fill::All,
            _ => fill(parent, &modifiers),
        };
        let kind = self.kind(inner, parent);
        let style = Style::of(&modifiers);
        let mut reads = Reads::default();
        reads.node(&style, &kind, &kind.inside());
        let piece = self.piece(what, &reads.0);
        Node { parent, fill, style, piece, reads: reads.0, kind }
    }

    fn kind(&mut self, element: &Element, parent: Parent) -> Kind {
        match element {
            // [`Self::node`] took it off.
            Element::Styled { inner, .. } => self.kind(inner, parent),
            Element::Column { gap, center, children } => Kind::Column { gap: gap.clone(), center: *center, children: self.nodes(children, Parent::Column) },
            Element::Row { gap, center, top, stacks, children } => {
                let rule = children.iter().any(|c| matches!(c.untagged(), Element::Divider { .. }));
                let row = self.nodes(children, Parent::Row);
                let stacked = stacks.then(|| self.nodes(children, Parent::Column));
                Kind::Row { gap: gap.clone(), center: *center, top: *top, rule, children: row, stacked }
            }
            Element::Box { align, children } => Kind::Box { align: *align, children: self.nodes(children, Parent::Box) },
            Element::Modal { shown, on_dismiss, scrim, max_width, margin, dismiss_outside, sheet, children } => Kind::Modal {
                shown: shown.clone(),
                on_dismiss: on_dismiss.clone(),
                scrim: scrim.clone(),
                max_width: max_width.clone(),
                margin: margin.clone(),
                dismiss_outside: *dismiss_outside,
                sheet: *sheet,
                children: self.nodes(children, Parent::Column),
            },
            Element::Progress { value, color, track } => Kind::Progress { value: value.clone(), color: color.clone().unwrap_or(Chosen::Fixed(PLATFORM_ACCENT.into())), track: track.clone() },
            Element::Flow { gap, children } => Kind::Flow { gap: gap.clone(), children: self.nodes(children, Parent::Flow) },
            Element::Text { source, style, color, options, runs } => {
                Kind::Text { source: source.clone(), style: style.clone(), ink: Ink::of(color.as_ref(), style), options: options.clone(), runs: runs.clone() }
            }
            Element::Span(_) => unreachable!("a Span is a Text's run"),
            Element::If { test, then, otherwise } => {
                let (not, condition) = (if test.negated { "!" } else { "" }, &test.condition);
                let mut branch = |elements: &[Element], what: String| {
                    let nodes = self.nodes(elements, parent);
                    let reads: Vec<String> = nodes.iter().flat_map(|n| n.reads.iter().cloned()).collect();
                    Branch { piece: self.piece(what, &reads), nodes }
                };
                let then = branch(then, format!("`if {not}{condition}`: {}", landmark(then)));
                let otherwise = branch(otherwise, format!("`if {not}{condition}`'s else: {}", landmark(otherwise)));
                Kind::If { test: test.clone(), then, otherwise }
            }
            Element::For { field, item, index, reorder, children } => {
                // A row that's dragged stacks its elements in a column of its own.
                let inside = if reorder.is_some() { Parent::Column } else { parent };
                let (item, index) = (local(item), index.as_ref().map_or("_".to_string(), local));
                let children = self.in_row(field, &item, &index, |this| this.nodes(children, inside));
                Kind::For { field: field.clone(), item, index, reorder: reorder.clone(), children }
            }
            Element::Icon { symbol, bound, size, color, label } => Kind::Icon { symbol: symbol.clone(), bound: bound.clone(), size: size.clone(), color: color.clone(), label: label.clone() },
            Element::TextField { field, placeholder, on_submit, look } => Kind::TextField { field: field.clone(), placeholder: placeholder.clone(), on_submit: on_submit.clone(), look: look.as_ref().map(FieldLook::of) },
            Element::Button { title, action, style, label } => Kind::Button { title: title.clone(), action: action.clone(), style: *style, label: label.clone() },
            Element::Toggle { title, field } => Kind::Toggle { title: title.clone(), field: field.clone() },
            Element::Input(input) => Kind::Input(input.clone()),
            Element::Scroll { gap, center, scrolled, children } => Kind::Scroll { gap: gap.clone(), center: *center, scrolled: scrolled.clone(), children: self.nodes(children, Parent::Column) },
            Element::List { field, item, index, header, header_gap, on_select, key, children } => {
                let (item, index) = (local(item), index.as_ref().map_or(if on_select.is_some() { "rowIndex" } else { "_" }.to_string(), local));
                let header = self.nodes(header, Parent::Column);
                let children = self.in_row(field, &item, &index, |this| this.nodes(children, Parent::Row));
                Kind::List { field: field.clone(), item, index, header, header_gap: header_gap.clone(), on_select: on_select.clone(), key: key.clone(), children }
            }
            Element::Canvas { index, label, value } => Kind::Canvas { index: *index, label: label.clone(), value: value.clone() },
            Element::Native { name, args } => Kind::Native { name: name.clone(), args: args.clone() },
            Element::Spacer => Kind::Spacer,
            Element::Gap(size) => Kind::Gap { size: size.clone(), axis: parent.axis() },
            Element::Divider { color, thickness } => Kind::Divider { color: color.clone(), thickness: thickness.clone(), axis: parent.axis() },
            Element::Image { source, label, size, shape } => Kind::Image { source: source.clone(), label: label.clone(), size: size.clone(), shape: *shape },
            Element::Photo { source, label, size, shape } => Kind::Photo { source: source.clone(), label: label.clone(), size: size.clone(), shape: *shape },
            Element::Use(used) => {
                let key = format!("{}|{parent:?}", used.key);
                let function = match self.keys.iter().position(|k| *k == key) {
                    Some(function) => function,
                    None => {
                        let outer = std::mem::replace(&mut self.slots, used.slots.iter().map(|(slot, _)| (slot_param(slot), None)).collect());
                        self.in_function += 1;
                        let body = self.node(&used.body, parent);
                        self.in_function -= 1;
                        let places = std::mem::replace(&mut self.slots, outer);
                        // A slot's children are written where the use is, and sit where it's put.
                        let slots = places.into_iter().map(|(name, place)| (name, place.unwrap_or(Parent::Column))).collect();
                        self.keys.push(key);
                        self.functions.push(Function { component: used.component.to_string(), parent, params: used.params.clone(), slots, body });
                        self.functions.len() - 1
                    }
                };
                let places: Vec<Parent> = self.functions[function].slots.iter().map(|(_, place)| *place).collect();
                let slots = places.into_iter().zip(&used.slots).map(|(place, (_, children))| self.nodes(children, place)).collect();
                Kind::Use { function, args: used.args.clone(), slots, modal: matches!(used.body.untagged(), Element::Modal { .. }) }
            }
            Element::Slot(index) => {
                let (name, place) = &mut self.slots[*index];
                *place = Some(parent);
                Kind::Slot(name.clone())
            }
        }
    }

    /// The Modals in `e`, in order, inside the `if`s around them where they're written: what a
    /// Modal's in decides whether it shows, as on Android. One in a Modal is drawn beside it while
    /// it shows. A component whose root is one is drawn there whole (its View); the children it's
    /// given are looked into, its body isn't.
    fn overlay(&mut self, e: &Element, out: &mut Vec<Overlay>) {
        if !has_modal(e) {
            return;
        }
        match e {
            Element::Modal { .. } => self.modal(e, e, out),
            Element::Styled { inner, .. } if matches!(**inner, Element::Modal { .. }) => self.modal(e, inner, out),
            Element::Styled { inner, .. } => self.overlay(inner, out),
            Element::If { test, then, otherwise } => {
                let (mut in_then, mut in_otherwise) = (Vec::new(), Vec::new());
                then.iter().for_each(|c| self.overlay(c, &mut in_then));
                otherwise.iter().for_each(|c| self.overlay(c, &mut in_otherwise));
                out.push(Overlay::If { test: test.clone(), then: in_then, otherwise: in_otherwise });
            }
            Element::Column { children, .. } | Element::Row { children, .. } | Element::Box { children, .. } | Element::Flow { children, .. } | Element::Scroll { children, .. } => children.iter().for_each(|c| self.overlay(c, out)),
            Element::List { header, .. } => header.iter().for_each(|c| self.overlay(c, out)),
            Element::Use(used) => {
                if matches!(used.body.untagged(), Element::Modal { .. }) {
                    out.push(Overlay::Drawn(self.node(e, Parent::Root)));
                }
                used.slots.iter().flat_map(|(_, children)| children).for_each(|c| self.overlay(c, out));
            }
            _ => {}
        }
    }

    /// A Modal (`styled`, with what's written on it), then what's in it, while it shows.
    fn modal(&mut self, styled: &Element, modal: &Element, out: &mut Vec<Overlay>) {
        out.push(Overlay::Drawn(self.node(styled, Parent::Root)));
        let Element::Modal { shown, children, .. } = modal else { return };
        if children.iter().any(has_modal) {
            let mut inner = Vec::new();
            children.iter().for_each(|c| self.overlay(c, &mut inner));
            out.push(Overlay::Shown { shown: shown.clone(), inner });
        }
    }
}

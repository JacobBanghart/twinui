//! SwiftUI for a screen: an `@Observable` store that mirrors the Rust model, and the view.
//! Compiled into the app next to the UniFFI Swift bindings, so it uses their names directly.

use crate::check::{ActionRef, Arg, AsNum, Binding, ButtonStyle, Chosen, Color, Element, NativeArg, ParamKind, Screen, StackAlign, Test, TextSource, TextStyle, Use, ValueType, param_name, slot_param};
use crate::text::{Code, camel, num, reindent, swift_str};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Parent {
    Root,
    Column,
    /// In a row, filling what's left: the row's first Text or TextField.
    Row,
    /// In a row, at its natural width: every other Text and TextField.
    RowRigid,
    /// Inside a container at its natural size (a rigid Card): nothing fills.
    Wrap,
}

/// Each child's parent in a row: the first Text or TextField fills it, the rest keep their
/// natural width (a caption next to a title shouldn't take half the row).
fn row_parents(children: &[Element]) -> Vec<Parent> {
    let mut filled = false;
    children
        .iter()
        .map(|child| match child.untagged() {
            Element::Text { .. } | Element::TextField { .. } if filled => Parent::RowRigid,
            Element::Text { .. } | Element::TextField { .. } => {
                filled = true;
                Parent::Row
            }
            _ => Parent::Row,
        })
        .collect()
}

thread_local! {
    /// The screen's Modals are drawn over its root (an overlay), not where they sit in the layout.
    static IN_OVERLAY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// While a screen's view is emitted: the pieces of it moved into views of their own.
    static SPLIT: std::cell::RefCell<Option<Split>> = const { std::cell::RefCell::new(None) };
}

/// From this many lines of Swift, a piece of the view (an element, or an `if` branch) is a
/// private View of its own instead of inline in the screen's body: the type checker works on
/// smaller expressions, and with the @Observable store, a change re-renders only the views
/// whose body read it. As Compose's (kotlin.rs).
const SPLIT_LINES: usize = 40;

thread_local! {
    static SPLIT_AT: std::cell::Cell<usize> = const { std::cell::Cell::new(SPLIT_LINES) };
}

/// For tests: split from `lines` lines instead (`usize::MAX`: never).
#[doc(hidden)]
pub fn split_at(lines: usize) {
    SPLIT_AT.with(|c| c.set(lines));
}

struct Split {
    screen: String,
    /// Inside a `for` or a List row, whose names a piece would need passed: nothing moves out.
    in_row: usize,
    views: Vec<String>,
    /// The components with children written so far (see [`component`]).
    components: Vec<Component>,
}

/// A component with children, written as a View of its own.
#[derive(Clone)]
struct Component {
    /// The use's key and its parent: what has to match to use it again.
    key: String,
    name: String,
    /// Each slot's parameter, with the parent its children have there.
    slots: Vec<(String, Parent)>,
}

thread_local! {
    /// While a component's View is written: each slot's parameter, and where it went.
    static SLOTS: std::cell::RefCell<Vec<(String, Option<Parent>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A use of a component with children: its View, written once per screen for each key and
/// parent (`private struct ProfileSection<Content: View>: View`, the children a
/// `@ViewBuilder` closure), and constructed where the use is.
fn component(code: &mut Code, used: &Use, parent: Parent) {
    let key = format!("{}|{parent:?}", used.key);
    let existing = SPLIT.with(|s| s.borrow().as_ref().and_then(|s| s.components.iter().find(|c| c.key == key).cloned()));
    let function = match existing {
        Some(function) => function,
        None => {
            let screen = SPLIT.with(|s| s.borrow().as_ref().map(|s| s.screen.clone())).unwrap_or_default();
            let taken = |name: &str| SPLIT.with(|s| s.borrow().as_ref().is_some_and(|s| s.components.iter().any(|c| c.name == name)));
            let component = used.component.to_string();
            let base = if ["Screen", "Store", "Model", "Observer"].contains(&component.as_str()) { format!("{screen}{component}View") } else { format!("{screen}{component}") };
            let mut name = base.clone();
            let mut n = 1;
            while taken(&name) {
                n += 1;
                name = format!("{base}{n}");
            }
            // The body, inline throughout (a piece moved out would need the parameters).
            let outer = SLOTS.with(|s| s.replace(used.slots.iter().map(|(slot, _)| (slot_param(slot), None)).collect()));
            let mut body = code.nested();
            in_row(|| inline(&mut body, &used.body, parent));
            let places = SLOTS.with(|s| s.replace(outer));
            let slots: Vec<(String, Parent)> = places.into_iter().map(|(name, place)| (name, place.unwrap_or(Parent::Column))).collect();
            // `content` is `Content`; `top` is `TopContent`.
            let generic = |slot: &str| if slot == "content" { "Content".to_string() } else { format!("{}Content", crate::text::pascal(slot)) };
            let mut fields: Vec<(String, String)> = vec![("store".into(), format!("{screen}Store"))];
            for (param, kind) in &used.params {
                let ty = match kind {
                    ParamKind::Text | ParamKind::Id => "String",
                    ParamKind::Action => "() -> Void",
                    ParamKind::Bool => "Bool",
                    ParamKind::Icon => "String",
                };
                fields.push((camel(&param.to_string()), ty.to_string()));
            }
            let mut v = Code::default();
            v.line(format!("/// The `{component}` component, as {screen}Screen uses it."));
            let generics: Vec<String> = slots.iter().map(|(slot, _)| format!("{}: View", generic(slot))).collect();
            v.block(format!("private struct {name}<{}>: View", generics.join(", ")), "", |v| {
                for (field, ty) in &fields {
                    v.line(format!("var {field}: {ty}"));
                }
                for (slot, _) in &slots {
                    v.line(format!("var {slot}: {}", generic(slot)));
                }
                v.line("");
                let mut params: Vec<String> = fields
                    .iter()
                    .map(|(field, ty)| if ty.contains("->") { format!("{field}: @escaping {ty}") } else { format!("{field}: {ty}") })
                    .collect();
                params.extend(slots.iter().map(|(slot, _)| format!("@ViewBuilder {slot}: () -> {}", generic(slot))));
                v.block(format!("init({})", params.join(", ")), "", |v| {
                    for (field, _) in &fields {
                        v.line(format!("self.{field} = {field}"));
                    }
                    for (slot, _) in &slots {
                        v.line(format!("self.{slot} = {slot}()"));
                    }
                });
                v.line("");
                v.block("var body: some View", "", |v| v.raw(&reindent(&body.finish(), code.depth(), 2)));
            });
            let function = Component { key, name, slots };
            SPLIT.with(|s| {
                if let Some(s) = s.borrow_mut().as_mut() {
                    s.views.push(v.finish());
                    s.components.push(function.clone());
                }
            });
            function
        }
    };
    let mut args: Vec<String> = vec!["store: store".into()];
    for ((param, _), arg) in used.params.iter().zip(&used.args) {
        let value = match arg {
            Arg::Text(source) => words(source),
            Arg::Action(on) => format!("{{ {} }}", action(on)),
            Arg::Bool { condition, field } => test(&Test { condition: condition.clone(), field: field.clone(), negated: false }),
            Arg::Icon { name, .. } => swift_str(name),
        };
        args.push(format!("{}: {value}", camel(&param.to_string())));
    }
    code.line(format!("{}(", function.name));
    code.indent(|code| {
        let last = function.slots.len();
        for (i, arg) in args.iter().enumerate() {
            code.line(format!("{arg}{}", if i + 1 < args.len() || last > 0 { "," } else { "" }));
        }
        for (i, ((slot, parent), (_, children))) in function.slots.iter().zip(&used.slots).enumerate() {
            code.lambda(format!("{slot}: {{"), if i + 1 < last { "," } else { "" }, |code| children.iter().for_each(|c| element(code, c, *parent)));
        }
    });
    code.line(")");
}

/// A value of the state as the view reads it (`store.title`), or, in a component's View, its
/// parameter (`title`).
fn state(name: &syn::Ident) -> String {
    match param_name(name) {
        Some(param) => camel(&param),
        None => format!("store.{}", camel(&name.to_string())),
    }
}

/// Emits a row's body (`for`, a List row), where nothing moves out.
fn in_row(body: impl FnOnce()) {
    SPLIT.with(|s| s.borrow_mut().as_mut().map(|s| s.in_row += 1));
    body();
    SPLIT.with(|s| s.borrow_mut().as_mut().map(|s| s.in_row -= 1));
}

/// What a piece is called in its view's comment: the first test ID in it, to find it by.
fn landmark(elements: &[Element]) -> String {
    let mut id = None;
    for element in elements {
        element.visit(&mut |e| {
            if let (None, Element::Tagged { id: TextSource::Literal(tag), .. }) = (&id, e) {
                id = Some(tag.clone());
            }
        });
    }
    id.map_or("piece".into(), |id| format!("piece with `{id}`"))
}

/// Emits a piece of view in place, or, if it's big (see [`SPLIT_LINES`]), as a private View of
/// its own over the same store.
fn piece(code: &mut Code, what: &str, emit: impl FnOnce(&mut Code)) {
    if !SPLIT.with(|s| s.borrow().as_ref().is_some_and(|s| s.in_row == 0)) {
        return emit(code);
    }
    let mut body = code.nested();
    emit(&mut body);
    if body.line_count() < SPLIT_AT.with(|c| c.get()) {
        code.raw(&body.finish());
        return;
    }
    let call = SPLIT.with(|s| {
        let mut s = s.borrow_mut();
        let s = s.as_mut().expect("splitting");
        let name = format!("{}Part{}", s.screen, s.views.len() + 1);
        let mut v = Code::default();
        v.line(format!("/// {}Screen's {what}.", s.screen));
        v.line(format!("private struct {name}: View {{"));
        v.line(format!("    var store: {}Store", s.screen));
        v.line("");
        v.line("    var body: some View {");
        v.raw(&reindent(&body.finish(), code.depth(), 2));
        v.line("    }");
        v.line("}");
        s.views.push(v.finish());
        format!("{name}(store: store)")
    });
    code.line(call);
}

pub fn emit(screen: &Screen) -> String {
    let name = screen.name.to_string();
    let model = format!("{name}Model");
    let store = format!("{name}Store");
    let mut code = Code::default();
    code.line(format!("// Generated by twinui-gen from the `screen!` for {name}. Do not edit."));
    code.line("");
    code.line("import SwiftUI");
    code.line("");

    let values: Vec<(String, ValueType)> = screen
        .fields
        .iter()
        .map(|f| (f.name.to_string(), f.ty))
        .chain(screen.getters.iter().map(|g| (g.name.to_string(), g.ty)))
        .collect();

    code.line(format!("/// The {name} screen's state for SwiftUI. Rust owns it ({model}); this re-reads it on every change."));
    code.line("@MainActor");
    code.line("@Observable");
    code.block(format!("final class {store}"), "", |code| {
        code.line(format!("static let shared = {store}()"));
        code.line("");
        code.line(format!("let model: {model}"));
        for canvas in &screen.canvases {
            code.line(format!("let canvas{0}: {name}Canvas{0}", canvas.index));
            code.line(format!("let canvas{0}Gate = TwinFrameGate()", canvas.index));
        }
        for (value, ty) in &values {
            if is_list_field(screen, value) {
                // Changed in place, splice by splice (apply…): only the rows that changed cross.
                code.line(format!("private(set) var {}: {} = []", camel(value), swift_type(*ty, screen)));
                code.line(format!("private var {}Version: UInt64 = 0", camel(value)));
                continue;
            }
            code.line(format!("private(set) var {}: {}", camel(value), swift_type(*ty, screen)));
        }
        code.line("");
        code.block(format!("init(model: {model} = {model}.shared())"), "", |code| {
            code.line("self.model = model");
            for canvas in &screen.canvases {
                code.line(format!("canvas{0} = model.canvas{0}()", canvas.index));
            }
            for (value, _) in &values {
                if !is_list_field(screen, value) {
                    code.line(format!("{0} = model.{0}()", camel(value)));
                }
            }
            for (value, _) in values.iter().filter(|(v, _)| is_list_field(screen, v)) {
                code.line(format!("apply{}()", crate::text::pascal(value)));
            }
            code.line(format!("model.observe(observer: {name}ObserverRelay {{ [weak self] names in self?.refresh(names) }})"));
        });
        code.line("");
        code.block("func refresh(_ names: [String])", "", |code| {
            for canvas in &screen.canvases {
                code.line(format!("canvas{}Gate.open()", canvas.index));
            }
            if !values.is_empty() {
                code.block("for name in names", "", |code| {
                    code.line("switch name {");
                    for (value, _) in &values {
                        let swift = camel(value);
                        code.line(format!("case {}:", swift_str(value)));
                        if is_list_field(screen, value) {
                            code.indent(|code| code.line(format!("apply{}()", crate::text::pascal(value))));
                            continue;
                        }
                        code.indent(|code| {
                            // Only assign what changed: a TextField would otherwise redraw on
                            // every keystroke's round trip through Rust.
                            code.line(format!("let {swift} = model.{swift}()"));
                            code.line(format!("if {swift} != self.{swift} {{ self.{swift} = {swift} }}"));
                        });
                    }
                    code.line("default:");
                    code.indent(|code| code.line("break"));
                    code.line("}");
                });
            }
        });
        for (value, _) in values.iter().filter(|(v, _)| is_list_field(screen, v)) {
            let (field, pascal) = (camel(value), crate::text::pascal(value));
            code.line("");
            code.line(format!("/// Brings `{field}` up to Rust's: only the rows that changed cross over."));
            code.block(format!("private func apply{pascal}()"), "", |code| {
                code.line(format!("let patch = model.{field}Patch(have: {field}Version)"));
                code.line("if patch.reset {");
                code.indent(|code| code.line(format!("self.{field} = patch.items")));
                code.line("} else {");
                code.indent(|code| {
                    code.line("var next = 0");
                    code.block("for splice in patch.splices", "", |code| {
                        code.line("let at = Int(splice.at), insert = Int(splice.insert)");
                        code.line(format!("self.{field}.replaceSubrange(at..<at + Int(splice.remove), with: patch.items[next..<next + insert])"));
                        code.line("next += insert");
                    });
                });
                code.line("}");
                code.line(format!("{field}Version = patch.version"));
            });
        }
    });
    code.line("");
    code.block(format!("private final class {name}ObserverRelay: {name}Observer, @unchecked Sendable"), "", |code| {
        code.line("private let onChange: @MainActor ([String]) -> Void");
        code.line("");
        code.block("init(_ onChange: @escaping @MainActor ([String]) -> Void)", "", |code| {
            code.line("self.onChange = onChange");
        });
        code.line("");
        code.block("func changed(names: [String])", "", |code| {
            code.block("if Thread.isMainThread", "", |code| {
                code.line("MainActor.assumeIsolated { onChange(names) }");
            });
            code.block(" else", "", |code| {
                code.line("Task { @MainActor in self.onChange(names) }");
            });
        });
    });
    for canvas in &screen.canvases {
        code.line("");
        code.line(format!("extension {name}Canvas{}: TwinSurfaceTarget {{}}", canvas.index));
    }
    code.line("");
    code.block(format!("struct {name}Screen: View"), "", |code| {
        code.line(format!("var store: {store} = .shared"));
        code.line("");
        code.block("var body: some View", "", |code| {
            SPLIT.with(|s| *s.borrow_mut() = Some(Split { screen: name.clone(), in_row: 0, views: vec![], components: vec![] }));
            // The root in place (a piece of it may not be); a big modal in the overlay is a view of its own.
            inline(code, &screen.root, Parent::Root);
            // Modals over the whole screen, as Compose's Dialog window (in place they'd sit in
            // the layout, sharing its height).
            let mut modals = false;
            screen.root.visit(&mut |e| modals |= matches!(e, Element::Modal { .. }));
            if modals {
                code.indent(|code| {
                    code.block(".overlay", "", |code| {
                        IN_OVERLAY.with(|c| c.set(true));
                        overlay(code, &screen.root);
                        IN_OVERLAY.with(|c| c.set(false));
                    });
                });
            }
            if screen.hooks.any() {
                // When each action runs is the runtime's (TwinLifecycle.swift), the same as on Android.
                code.indent(|code| {
                    code.line(".twinLifecycle(");
                    code.indent(|code| {
                        let hooks = screen.hooks.named();
                        code.line(format!("route: {}{}", swift_str(&name), if hooks.is_empty() { "" } else { "," }));
                        for (i, (param, action)) in hooks.iter().enumerate() {
                            let comma = if i + 1 < hooks.len() { "," } else { "" };
                            code.line(format!("{param}: {{ store.model.{}() }}{comma}", camel(&action.to_string())));
                        }
                    });
                    code.line(")");
                });
            }
            if let Some(action) = &screen.on_back {
                // The screen handles back itself: its own back button, no swipe.
                code.indent(|code| code.line(format!(".navigationBarBackButtonHidden(true) // back: store.model.{}()", camel(&action.to_string()))));
            }
        });
    });
    for view in SPLIT.with(|s| s.borrow_mut().take()).map(|s| s.views).unwrap_or_default() {
        code.line("");
        code.raw(&view);
    }
    fix_else(code.finish())
}

/// Each of the screen's Modals, in order, for its overlay: a component whose root is one is
/// drawn there whole (its View); the children it's given are looked into, its body isn't.
fn overlay(code: &mut Code, root: &Element) {
    fn walk(code: &mut Code, e: &Element) {
        match e {
            Element::Modal { .. } => element(code, e, Parent::Root),
            Element::Use(used) if matches!(used.body.untagged(), Element::Modal { .. }) => element(code, e, Parent::Root),
            _ => {}
        }
        match e {
            Element::Column { children, .. }
            | Element::Row { children, .. }
            | Element::Stack { children, .. }
            | Element::Flow { children, .. }
            | Element::Modal { children, .. }
            | Element::Scroll { children, .. }
            | Element::Card { children, .. }
            | Element::For { children, .. } => children.iter().for_each(|c| walk(code, c)),
            Element::Tagged { inner, .. } => walk(code, inner),
            Element::If { then, otherwise, .. } => then.iter().chain(otherwise).for_each(|c| walk(code, c)),
            Element::List { header, children, .. } => header.iter().chain(children).for_each(|c| walk(code, c)),
            Element::Use(used) => {
                // A Modal-rooted component's View has drawn its Modal; one inside isn't allowed.
                if !matches!(used.body.untagged(), Element::Modal { .. }) {
                    walk(code, &used.body);
                }
                used.slots.iter().flat_map(|(_, children)| children).for_each(|c| walk(code, c));
            }
            _ => {}
        }
    }
    walk(code, root);
}

/// `Code::block` puts `else` on its own line; Swift wants `} else {`.
fn fix_else(source: String) -> String {
    let mut out = String::new();
    let mut lines = source.lines().peekable();
    while let Some(line) = lines.next() {
        if line.trim() == "}" && lines.peek().is_some_and(|next| next.trim() == "else {") {
            lines.next();
            out.push_str(&line.replace('}', "} else {"));
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// The View each `Native("Name", …)` in the screen makes, as a stub to start from: (name, Swift).
pub fn native_stubs(screen: &Screen) -> Vec<(String, String)> {
    let mut stubs = Vec::new();
    screen.root.visit(&mut |e| {
        let Element::Native { name, args } = e else { return };
        let props: Vec<String> = args
            .iter()
            .map(|(param, arg)| {
                let param = camel(&param.to_string());
                match arg {
                    NativeArg::Value(bound) => format!("let {param}: {}", swift_type(bound.ty(), screen)),
                    NativeArg::Bind(_, ty) => format!("@Binding var {param}: {}", swift_type(*ty, screen)),
                    NativeArg::Action(_) => format!("let {param}: () -> Void"),
                    NativeArg::Str(_) => format!("let {param}: String"),
                    NativeArg::Number(_) => format!("let {param}: Double"),
                }
            })
            .collect();
        stubs.push((name.clone(), format!("struct {name}: View {{\n    {}\n    var body: some View {{ … }}\n}}", props.join("\n    "))));
    });
    stubs
}

/// A field (not a getter) the view lists: its store copy is patched, not replaced.
fn is_list_field(screen: &Screen, name: &str) -> bool {
    screen.fields.iter().any(|f| f.ty.is_list() && f.name == name)
}

fn swift_type(ty: ValueType, screen: &Screen) -> String {
    match ty {
        ValueType::String => "String".into(),
        ValueType::OptString => "String?".into(),
        ValueType::Bool => "Bool".into(),
        ValueType::Int => "Int32".into(),
        ValueType::Double => "Double".into(),
        ValueType::StringList => "[String]".into(),
        ValueType::RecordList(record) => format!("[{}]", screen.records[record].name),
    }
}

/// The text a binding shows: numbers as their digits, a missing string as nothing.
/// Words for people as an expression: a literal, a binding, or the app's translation of a key.
fn words(source: &TextSource) -> String {
    match source {
        TextSource::Literal(text) => swift_str(text),
        TextSource::Bound(bound) => binding(bound),
        // Through the runtime, which re-reads it when the language changes.
        TextSource::Translated(key) => format!("translated({})", swift_str(key)),
    }
}

fn binding(binding: &Binding) -> String {
    let (expr, ty) = match binding {
        Binding::Field(name, ty) | Binding::Getter(name, ty) => (state(name), *ty),
        Binding::Item(name) => (name.to_string(), ValueType::String),
        Binding::ItemField(item, field, ty) => (format!("{item}.{}", camel(&field.to_string())), *ty),
        // A row expression's values arrive as their own list: read this row's.
    };
    match ty {
        ValueType::OptString => format!("{expr} ?? \"\""),
        ValueType::Int | ValueType::Double => format!("String({expr})"),
        _ => expr,
    }
}

/// A binding's value as it is (not as text): what a Native view is passed.
fn value(binding: &Binding) -> String {
    match binding {
        Binding::Field(name, _) | Binding::Getter(name, _) => state(name),
        Binding::Item(name) => name.to_string(),
        Binding::ItemField(item, field, _) => format!("{item}.{}", camel(&field.to_string())),
    }
}

fn action(action: &ActionRef) -> String {
    match action {
        ActionRef::Plain(name) => match param_name(name) {
            Some(param) => format!("{}()", camel(&param)),
            None => format!("store.model.{}()", camel(&name.to_string())),
        },
        ActionRef::WithIndex(name, arg) => format!("store.model.{}(index: UInt32({arg}))", camel(&name.to_string())),
    }
}

fn setter(field: &syn::Ident) -> String {
    let field = field.to_string();
    format!(
        "Binding(get: {{ store.{} }}, set: {{ store.model.{}(value: $0) }})",
        camel(&field),
        camel(&format!("set_{field}"))
    )
}

/// What an `if` (or a value chosen by one) tests: the store's bool, or a row item's field.
fn test(test: &Test) -> String {
    let not = if test.negated { "!" } else { "" };
    match &test.field {
        Some(field) => format!("{not}{}.{}", test.condition, camel(&field.to_string())),
        None => format!("{not}{}", state(&test.condition)),
    }
}

/// A value chosen by the state, as Swift conditionals between its values; a Rust
/// expression's number is the store's getter.
fn chosen<T>(value: &Chosen<T>, fixed: &dyn Fn(&T) -> String) -> String {
    match value {
        Chosen::Fixed(value) => fixed(value),
        Chosen::If(t, then, otherwise) => format!("({} ? {} : {})", test(t), chosen(then, fixed), chosen(otherwise, fixed)),
        Chosen::Bound(getter) => format!("store.{}", camel(&getter.to_string())),
    }
}

/// A theme color.
fn paint(color: &Color) -> String {
    chosen(color, &|token| format!("Tokens.{}", camel(token)))
}

/// A number (a length, an opacity), or one chosen by the state.
fn number(n: &impl AsNum) -> String {
    chosen(&n.as_num(), &|n| num(*n))
}

/// Half a number (a shadow's offset).
fn half(n: &impl AsNum) -> String {
    match n.as_num() {
        Chosen::Fixed(n) => num(n / 2.0),
        other => format!("{} / 2", number(&other)),
    }
}

fn element(code: &mut Code, element: &Element, parent: Parent) {
    piece(code, &landmark(std::slice::from_ref(element)), |code| inline(code, element, parent));
}

fn inline(code: &mut Code, element: &Element, parent: Parent) {
    match element {
        // A Modal-rooted component is drawn in the screen's overlay, as a Modal is.
        Element::Use(used) if matches!(used.body.untagged(), Element::Modal { .. }) && !IN_OVERLAY.with(|c| c.get()) => {}
        Element::Use(used) => component(code, used, parent),
        Element::Slot(index) => {
            let slot = SLOTS.with(|s| {
                let mut s = s.borrow_mut();
                let (name, place) = &mut s[*index];
                *place = Some(parent);
                name.clone()
            });
            code.line(slot);
        }
        Element::If { test: t, then, otherwise } => {
            let value = test(t);
            let (not, condition) = (if t.negated { "!" } else { "" }, &t.condition);
            // Each branch is a piece: a big one is a view of its own.
            let branch = |code: &mut Code, children: &[Element], what: String| {
                code.indent(|code| piece(code, &what, |code| children.iter().for_each(|c| self::element(code, c, parent))));
            };
            code.line(format!("if {value} {{"));
            branch(code, then, format!("`if {not}{condition}`: {}", landmark(then)));
            if !otherwise.is_empty() {
                code.line("} else {");
                branch(code, otherwise, format!("`if {not}{condition}`'s else: {}", landmark(otherwise)));
            }
            code.line("}");
        }
        Element::For { field, item, index, reorder: Some(reorder), children } => {
            // Long-press and drag a row; each row's elements stack in a column of their own.
            let index = index.as_ref().map_or("_".to_string(), |i| i.to_string());
            let moved = format!("store.model.{}(from: UInt32(from), to: UInt32(to))", camel(&reorder.to_string()));
            code.lambda(format!("TwinReorderable(items: store.{}, onMove: {{ from, to in {moved} }}) {{ {index}, {item} in", camel(&field.to_string())), "", |code| {
                code.lambda("VStack(alignment: .leading, spacing: 0) {", "", |code| in_row(|| children.iter().for_each(|c| self::element(code, c, Parent::Column))));
            });
        }
        Element::For { field, item, index, reorder: None, children } => {
            let index = index.as_ref().map_or("_".to_string(), |i| i.to_string());
            code.lambda(format!("ForEach(Array(store.{}.enumerated()), id: \\.offset) {{ {index}, {item} in", camel(&field.to_string())), "", |code| {
                in_row(|| children.iter().for_each(|c| self::element(code, c, parent)));
            });
        }
        Element::Icon { symbol, bound, size, color, label } => {
            match bound {
                Some(bound) => code.line(format!("Image(systemName: {})", binding(bound))),
                None => code.line(format!("Image(systemName: {})", chosen(symbol, &|s| swift_str(&s.name)))),
            }
            code.indent(|code| {
                code.line(format!(".font(.system(size: {}))", number(size)));
                if let Some(color) = color {
                    code.line(format!(".foregroundStyle({})", paint(color)));
                }
                match label {
                    Some(label) => code.line(format!(".accessibilityLabel({})", words(label))),
                    None => code.line(".accessibilityHidden(true)"),
                }
            });
        }
        Element::Tagged { id, inner } => {
            inline(code, inner, parent);
            let id = words(id);
            code.indent(|code| code.line(format!(".accessibilityIdentifier({id})")));
        }
        Element::Card { spacing, radius, action: on_tap, background, border, border_width, dashed, progress, progress_color, shadow, rigid, center, padding_x, padding_y, size, width, min_width, height, enabled, dimmed, opacity, label, children, .. } => {
            let fill = background.as_ref().map_or("Color(.secondarySystemBackground)".into(), paint);
            let line = border.as_ref().map_or("Color(.separator)".into(), paint);
            let shape = format!("RoundedRectangle(cornerRadius: {})", num(*radius));
            let across = if *center { ".center" } else { ".leading" };
            let inside = if *rigid { Parent::Wrap } else { Parent::Column };
            code.block(format!("VStack(alignment: {across}, spacing: {})", num(*spacing)), "", |code| {
                for child in children {
                    self::element(code, child, inside);
                }
            });
            code.indent(|code| {
                if padding_x == padding_y {
                    code.line(format!(".padding({})", number(padding_x)));
                } else {
                    code.line(format!(".padding(.horizontal, {}).padding(.vertical, {})", number(padding_x), number(padding_y)));
                }
                if let Some(size) = size {
                    code.line(format!(".frame(width: {0}, height: {0})", number(size)));
                } else if let Some(min) = min_width {
                    code.line(format!(".frame(minWidth: {})", number(min)));
                } else if width.is_some() || height.is_some() {
                    let w = width.as_ref().map_or("nil".into(), number);
                    let h = height.as_ref().map_or("nil".into(), number);
                    code.line(format!(".frame(width: {w}, height: {h})"));
                } else if !*rigid {
                    code.line(format!(".frame(maxWidth: .infinity, alignment: {across})"));
                }
                match progress {
                    // The fill, and over it `progress` of the width from the leading edge.
                    Some(progress) => {
                        let color = progress_color.as_ref().map_or("Color.accentColor".into(), paint);
                        let fraction = format!("min(max(store.{}, 0), 1)", camel(&progress.to_string()));
                        code.block(".background", "", |code| {
                            code.block("ZStack(alignment: .leading)", "", |code| {
                                code.line(format!("{shape}.fill({fill})"));
                                code.line(format!("GeometryReader {{ g in {color}.frame(width: g.size.width * {fraction}) }}"));
                            });
                            code.indent(|code| code.line(format!(".clipShape({shape})")));
                        });
                    }
                    None => code.line(format!(".background({shape}.fill({fill}))")),
                }
                if *dashed {
                    code.line(format!(".overlay({shape}.strokeBorder({line}, style: StrokeStyle(lineWidth: {}, dash: [6, 6])))", number(border_width)));
                } else if border_width.fixed().is_none_or(|w| *w > 0.0) {
                    code.line(format!(".overlay({shape}.strokeBorder({line}, lineWidth: {}))", number(border_width)));
                }
                if let Some(shadow) = shadow {
                    // A shadow chosen by the state may be none: no color then, as no shadow at all.
                    let opacity = if shadow.fixed().is_some() { "0.12".to_string() } else { format!("{} > 0 ? 0.12 : 0", number(shadow)) };
                    code.line(format!(".shadow(color: .black.opacity({opacity}), radius: {}, y: {})", number(shadow), half(shadow)));
                }
                if let Some(dimmed) = dimmed {
                    code.line(format!(".opacity(store.{} ? 0.5 : 1)", camel(&dimmed.to_string())));
                }
                if let Some(opacity) = opacity {
                    code.line(format!(".opacity({})", number(opacity)));
                }
                if let Some(enabled) = enabled {
                    let enabled = camel(&enabled.to_string());
                    code.line(format!(".opacity(store.{enabled} ? 1 : 0.5)"));
                    code.line(format!(".allowsHitTesting(store.{enabled})"));
                }
                if let Some(on_tap) = on_tap {
                    // Tappable as a whole, and one element for VoiceOver.
                    code.line(format!(".contentShape({shape})"));
                    code.line(format!(".onTapGesture {{ {} }}", action(on_tap)));
                    match label {
                        Some(label) => {
                            code.line(".accessibilityElement(children: .ignore)");
                            code.line(format!(".accessibilityLabel({})", words(label)));
                        }
                        None => code.line(".accessibilityElement(children: .combine)"),
                    }
                    code.line(".accessibilityAddTraits(.isButton)");
                }
            });
        }
        Element::Column { spacing, padding, look, children } => {
            let across = if look.center { "center" } else { "leading" };
            code.block(format!("VStack(alignment: .{across}, spacing: {})", num(*spacing)), "", |code| {
                for child in children {
                    self::element(code, child, Parent::Column);
                }
            });
            code.indent(|code| {
                if *padding > 0.0 {
                    code.line(format!(".padding({})", num(*padding)));
                }
                match parent {
                    Parent::Root => code.line(format!(".frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top{})", if look.center { "" } else { "Leading" })),
                    Parent::Wrap => {}
                    _ => code.line(format!(".frame(maxWidth: .infinity, alignment: .{across})")),
                }
                if let Some(color) = &look.background {
                    code.line(format!(".background({})", paint(color)));
                }
            });
        }
        Element::Row { spacing, center, top, children } => {
            let alignment = if *top { "alignment: .top, " } else { "" };
            code.block(format!("HStack({alignment}spacing: {})", num(*spacing)), "", |code| {
                // Inside a container at its natural size, or centered, nothing in the row fills.
                let rigid = parent == Parent::Wrap || *center;
                for (child, child_parent) in children.iter().zip(row_parents(children)) {
                    self::element(code, child, if rigid { Parent::RowRigid } else { child_parent });
                }
            });
            if *center {
                code.indent(|code| code.line(".frame(maxWidth: .infinity)"));
            }
        }
        // In the layout, nothing: the screen draws it in its overlay.
        Element::Modal { .. } if !IN_OVERLAY.with(|c| c.get()) => {}
        Element::Modal { shown, on_dismiss, scrim, max_width, padding, dismiss_outside, children } => {
            // Over the screen, dimmed, as RN's transparent Modal.
            let shown = state(shown);
            let dismiss = on_dismiss.as_ref().map_or(String::new(), action);
            let dim = scrim.as_ref().map_or("Color.black.opacity(0.5)".to_string(), paint);
            // The dimming takes the taps outside either way: they dismiss, or stop there.
            let dismiss = if *dismiss_outside { dismiss } else { String::new() };
            code.block(format!("if {shown}"), "", |code| {
                code.block("ZStack", "", |code| {
                    code.line(format!("{dim}.ignoresSafeArea().onTapGesture {{ {dismiss} }}"));
                    code.block("VStack(spacing: 0)", "", |code| {
                        children.iter().for_each(|c| self::element(code, c, Parent::Column));
                    });
                    code.indent(|code| {
                        if let Some(width) = max_width {
                            code.line(format!(".frame(maxWidth: {})", num(*width)));
                        }
                        code.line(format!(".padding(.horizontal, {})", num(*padding)));
                    });
                });
            });
        }
        Element::Progress { value, height, radius, color, track } => {
            let color = color.as_ref().map_or("Color.accentColor".into(), paint);
            let track = track.as_ref().map_or("Color(.systemFill)".into(), paint);
            let fraction = format!("min(max(store.{}, 0), 1)", camel(&value.to_string()));
            code.line(format!("RoundedRectangle(cornerRadius: {}).fill({track})", num(*radius)));
            code.indent(|code| {
                code.line(format!(".frame(maxWidth: .infinity).frame(height: {})", num(*height)));
                code.line(format!(".overlay(alignment: .leading) {{ GeometryReader {{ g in RoundedRectangle(cornerRadius: {}).fill({color}).frame(width: g.size.width * {fraction}) }} }}", num(*radius)));
            });
        }
        Element::Flow { spacing, children } => {
            code.block(format!("TwinFlow(spacing: {})", num(*spacing)), "", |code| {
                children.iter().for_each(|c| self::element(code, c, Parent::RowRigid));
            });
        }
        Element::Stack { align, fill, children } => {
            let align = match align {
                StackAlign::Center => "center",
                StackAlign::TopStart => "topLeading",
                StackAlign::TopEnd => "topTrailing",
                StackAlign::BottomStart => "bottomLeading",
                StackAlign::BottomEnd => "bottomTrailing",
            };
            let inside = if *fill { Parent::Column } else { Parent::Wrap };
            code.block(format!("ZStack(alignment: .{align})"), "", |code| {
                children.iter().for_each(|c| self::element(code, c, inside));
            });
            if *fill {
                code.indent(|code| code.line(format!(".frame(maxWidth: .infinity, alignment: .{align})")));
            }
        }
        Element::Text { source, style, options } => {
            match source {
                TextSource::Literal(text) => code.line(format!("Text({})", swift_str(text))),
                source => code.line(format!("Text({})", words(source))),
            }
            code.indent(|code| {
                match style {
                    TextStyle::Title => code.line(".font(.title.bold())"),
                    TextStyle::Headline => code.line(".font(.headline)"),
                    TextStyle::Body => {}
                    TextStyle::Caption => {
                        code.line(".font(.caption)");
                        if options.color.is_none() {
                            code.line(".foregroundStyle(.secondary)");
                        }
                    }
                    // A theme style: after the Text's own modifiers, as it's a view's.
                    TextStyle::Token(_) => {}
                }
                if let Some(color) = &options.color {
                    code.line(format!(".foregroundStyle({})", paint(color)));
                }
                let weight = options.weight.as_ref().map(|weight| {
                    let weight = chosen(weight, &|w| {
                        let w = match w {
                            crate::check::Weight::Regular => "regular",
                            crate::check::Weight::Medium => "medium",
                            crate::check::Weight::Semibold => "semibold",
                            crate::check::Weight::Bold => "bold",
                        };
                        format!("Font.Weight.{w}")
                    });
                    // `.semibold` alone, as before, when it doesn't depend on the state.
                    weight.strip_prefix("Font.Weight").map_or(weight.clone(), String::from)
                });
                if !matches!(style, TextStyle::Token(_)) {
                    if let Some(weight) = &weight {
                        code.line(format!(".fontWeight({weight})"));
                    }
                    if let Some(tracking) = options.tracking {
                        code.line(format!(".tracking({})", num(tracking)));
                    }
                }
                if options.italic {
                    code.line(".italic()");
                }
                if options.strike {
                    code.line(".strikethrough()");
                }
                if let TextStyle::Token(token) = style {
                    // Dynamic Type and the style's line height; the Text's weight and tracking
                    // in place of the style's.
                    let mut args = vec![format!("Tokens.{}", camel(token))];
                    args.extend(weight.map(|w| format!("weight: {w}")));
                    args.extend(options.tracking.map(|t| format!("tracking: {}", num(t))));
                    code.line(format!(".twinFont({})", args.join(", ")));
                }
                if options.upper {
                    code.line(".textCase(.uppercase)");
                }
                if let Some(lines) = options.lines {
                    code.line(format!(".lineLimit({lines})"));
                }
                if options.center {
                    code.line(".multilineTextAlignment(.center)");
                    code.line(".frame(maxWidth: .infinity)");
                } else if parent == Parent::Row {
                    code.line(".frame(maxWidth: .infinity, alignment: .leading)");
                }
            });
        }
        Element::TextField { field, placeholder, on_submit, look: Some(look) } => {
            let shape = format!("RoundedRectangle(cornerRadius: {})", num(look.radius));
            let prompt = match &look.placeholder_color {
                Some(color) => format!("Text({}).foregroundStyle({})", words(placeholder), paint(color)),
                None => format!("Text({})", words(placeholder)),
            };
            let axis = if look.lines > 1 { ", axis: .vertical" } else { "" };
            code.line(format!("TextField(\"\", text: {}, prompt: {prompt}{axis})", setter(field)));
            code.indent(|code| {
                code.line(".textFieldStyle(.plain)");
                if let Some(style) = &look.style {
                    code.line(format!(".twinFont(Tokens.{})", camel(style)));
                }
                if let Some(color) = &look.color {
                    code.line(format!(".foregroundStyle({})", paint(color)));
                }
                match look.capitalize.as_deref() {
                    Some("words") => code.line(".textInputAutocapitalization(.words)"),
                    Some("sentences") => code.line(".textInputAutocapitalization(.sentences)"),
                    _ => {}
                }
                match look.keyboard.as_deref() {
                    Some("number") => code.line(".keyboardType(.numberPad)"),
                    Some("phone") => code.line(".keyboardType(.phonePad)"),
                    Some("email") => code.line(".keyboardType(.emailAddress)"),
                    _ => {}
                }
                if let Some(changed) = &look.on_change {
                    code.line(format!(".onChange(of: store.{}) {{ {} }}", camel(&field.to_string()), action(changed)));
                }
                code.line(format!(".padding(.horizontal, {})", num(look.padding_x)));
                if look.lines > 1 {
                    code.line(".padding(.vertical, 8)");
                    code.line(format!(".frame(minHeight: {}, alignment: .topLeading)", num(look.area_height)));
                } else {
                    code.line(format!(".frame(height: {})", num(look.height)));
                }
                if let Some(background) = &look.background {
                    code.line(format!(".background({shape}.fill({}))", paint(background)));
                }
                if let Some(border) = &look.border {
                    code.line(format!(".overlay({shape}.strokeBorder({}, lineWidth: 1))", paint(border)));
                }
                if let Some(submit) = on_submit {
                    code.line(".submitLabel(.done)");
                    code.line(format!(".onSubmit {{ {} }}", action(submit)));
                }
            });
        }
        Element::TextField { field, placeholder, on_submit, look: None } => {
            code.line(format!("TextField({}, text: {})", words(placeholder), setter(field)));
            code.indent(|code| {
                code.line(".textFieldStyle(.roundedBorder)");
                if let Some(submit) = on_submit {
                    code.line(".submitLabel(.done)");
                    code.line(format!(".onSubmit {{ {} }}", action(submit)));
                }
            });
        }
        Element::Button { title, action: on_tap, style, label } => {
            let role = if matches!(style, ButtonStyle::Destructive) { ", role: .destructive" } else { "" };
            code.block(format!("Button({}{role})", words(title)), "", |code| {
                code.line(action(on_tap));
            });
            code.indent(|code| {
                match style {
                    ButtonStyle::Prominent => code.line(".buttonStyle(.borderedProminent)"),
                    ButtonStyle::Plain | ButtonStyle::Destructive => code.line(".buttonStyle(.borderless)"),
                }
                if let Some(label) = label {
                    code.line(format!(".accessibilityLabel({})", words(label)));
                }
            });
        }
        Element::Toggle { title, field } => {
            code.line(format!("Toggle({}, isOn: {})", words(title), setter(field)));
        }
        Element::Scroll { spacing, padding_x, padding_y, look, scrolled, children, .. } => {
            let across = if look.center { "center" } else { "leading" };
            code.block("ScrollView", "", |code| {
                code.block(format!("VStack(alignment: .{across}, spacing: {})", num(*spacing)), "", |code| {
                    for child in children {
                        self::element(code, child, Parent::Column);
                    }
                });
                code.indent(|code| {
                    if padding_x == padding_y {
                        if *padding_x > 0.0 {
                            code.line(format!(".padding({})", num(*padding_x)));
                        }
                    } else {
                        code.line(format!(".padding(.horizontal, {}).padding(.vertical, {})", num(*padding_x), num(*padding_y)));
                    }
                    code.line(format!(".frame(maxWidth: .infinity, alignment: .{across})"));
                    if let Some(field) = scrolled {
                        code.line(format!(".twinScrolled({}, in: \"{field}\")", setter(field)));
                    }
                });
            });
            if let Some(field) = scrolled {
                code.indent(|code| code.line(format!(".coordinateSpace(name: \"{field}\")")));
            }
            if let Some(color) = &look.background {
                code.indent(|code| code.line(format!(".background({})", paint(color))));
            }
        }
        Element::List { field, item, index, padding, header, header_spacing, on_select, key, children } => {
            let index = index.as_ref().map_or(if on_select.is_some() { "rowIndex" } else { "_" }.to_string(), |i| i.to_string());
            let insets = |code: &mut Code, top: f64, bottom: f64| {
                if *padding > 0.0 {
                    code.line(format!(
                        ".listRowInsets(EdgeInsets(top: {}, leading: {p}, bottom: {}, trailing: {p}))",
                        num(top),
                        num(bottom),
                        p = num(*padding)
                    ));
                }
            };
            code.block("List", "", |code| {
                if !header.is_empty() {
                    // The header is the list's first row, so it scrolls with the others.
                    code.block(format!("VStack(alignment: .leading, spacing: {})", num(*header_spacing)), "", |code| {
                        for child in header {
                            self::element(code, child, Parent::Column);
                        }
                    });
                    code.indent(|code| {
                        code.line(".listRowSeparator(.hidden)");
                        insets(code, *padding, 8.0);
                    });
                }
                let source = format!("store.{}", camel(&field.to_string()));
                let id = key.as_ref().map_or("offset".to_string(), |key| format!("element.{}", camel(&key.to_string())));
                code.lambda(format!("ForEach(Array({source}.enumerated()), id: \\.{id}) {{ {index}, {item} in"), "", |code| {
                    code.block("HStack(spacing: 8)", "", |code| {
                        in_row(|| children.iter().zip(row_parents(children)).for_each(|(child, parent)| self::element(code, child, parent)));
                    });
                    code.indent(|code| {
                        insets(code, 4.0, 4.0);
                        if let Some(action) = on_select {
                            // The whole row; its own buttons (borderless) still get their taps.
                            code.line(".contentShape(Rectangle())");
                            code.line(format!(".onTapGesture {{ store.model.{}(index: UInt32({index})) }}", camel(&action.to_string())));
                            code.line(".accessibilityAddTraits(.isButton)");
                        }
                    });
                });
            });
            code.indent(|code| code.line(".listStyle(.plain)"));
        }
        Element::Native { name, args } => {
            // The app's own View (its crate's ios/): each argument by label, in the order
            // written (a memberwise init takes them in the order the View declares them).
            let args: Vec<String> = args
                .iter()
                .map(|(param, arg)| {
                    let value = match arg {
                        NativeArg::Value(bound) => value(bound),
                        // For a `@Binding var`.
                        NativeArg::Bind(field, _) => setter(field),
                        NativeArg::Action(on) => format!("{{ {} }}", action(on)),
                        NativeArg::Str(text) => swift_str(text),
                        NativeArg::Number(n) => num(*n),
                    };
                    format!("{}: {value}", camel(&param.to_string()))
                })
                .collect();
            code.line(format!("{name}({})", args.join(", ")));
        }
        Element::Canvas { index, height, label, value } => {
            code.line(format!("TwinCanvas(target: store.canvas{index}, gate: store.canvas{index}Gate)"));
            code.indent(|code| {
                code.line(format!(".frame(height: {})", num(*height)));
                code.line(".clipShape(RoundedRectangle(cornerRadius: 12))");
                // One accessibility element for the whole GPU surface: what it shows, and its
                // current state, from Rust.
                code.line(".accessibilityElement()");
                code.line(format!(".accessibilityLabel({})", swift_str(label)));
                if let Some(value) = value {
                    code.line(format!(".accessibilityValue({})", binding(value)));
                }
                code.line(".accessibilityAddTraits(.updatesFrequently)");
            });
        }
        Element::Image { asset, label, size, shape } => {
            code.line(format!("Image({})", swift_str(&asset.resource)));
            code.indent(|code| {
                code.line(".resizable()");
                code.line(".scaledToFill()");
                code.line(format!(".frame(width: {0}, height: {0})", number(size)));
                match shape {
                    crate::check::Shape::Square => code.line(".clipped()"),
                    crate::check::Shape::Rounded => code.line(".clipShape(RoundedRectangle(cornerRadius: 12))"),
                    crate::check::Shape::Circle => code.line(".clipShape(Circle())"),
                }
                match label {
                    Some(label) => code.line(format!(".accessibilityLabel({})", words(label))),
                    None => code.line(".accessibilityHidden(true)"),
                }
            });
        }
        Element::Photo { source, label, size, shape } => {
            let shape = match shape {
                crate::check::Shape::Square => "Rectangle()",
                crate::check::Shape::Rounded => "RoundedRectangle(cornerRadius: 12)",
                crate::check::Shape::Circle => "Circle()",
            };
            let label = label.as_ref().map_or("nil".into(), words);
            code.line(format!("TwinPhoto(path: {}, size: {}, shape: {shape}, label: {label})", binding(source), number(size)));
        }
        Element::Gap(size) => match parent {
            Parent::Row | Parent::RowRigid => code.line(format!("Color.clear.frame(width: {})", number(size))),
            _ => code.line(format!("Color.clear.frame(height: {})", number(size))),
        },
        Element::Spacer => code.line("Spacer()"),
        Element::Divider { color, thickness } => {
            let color = color.as_ref().map_or("Color(.separator)".into(), paint);
            match parent {
                Parent::Row | Parent::RowRigid => code.line(format!("Rectangle().fill({color}).frame(width: {})", num(*thickness))),
                _ => code.line(format!("Rectangle().fill({color}).frame(height: {})", num(*thickness))),
            }
        }
    }
}

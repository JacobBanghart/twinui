//! SwiftUI for a screen: an `@Observable` store that mirrors the Rust model, and the view.
//! Compiled into the app next to the UniFFI Swift bindings, so it uses their names directly.

use crate::check::{ActionRef, Arg, AsNum, Binding, ButtonStyle, Chosen, Color, Edges, Element, Modifiers, NativeArg, Num, PLATFORM_ACCENT, PLATFORM_EDGE, PLATFORM_SURFACE, ParamKind, Screen, BoxAlign, Test, TextSource, TextStyle, Use, ValueType, param_name, slot_param};
use crate::text::{Code, camel, comment, local, num, pascal, reindent, row_locals, swift_str};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Parent {
    Root,
    Column,
    Row,
    /// In a Box: what fills takes its width.
    Box,
    /// In a Flow: each child at its natural size.
    Flow,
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
    /// In a component's View, whose parameters a piece would need passed: nothing moves out.
    in_component: usize,
    /// The locals of the rows around this point, outermost first, by name and type.
    rows: Vec<(String, String)>,
    /// The type of each list's items, by the list's field.
    items: Vec<(String, String)>,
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
            in_component(|| inline(&mut body, &used.body, parent));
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

/// Emits a component's body, where nothing moves out.
fn in_component(body: impl FnOnce()) {
    SPLIT.with(|s| s.borrow_mut().as_mut().map(|s| s.in_component += 1));
    body();
    SPLIT.with(|s| s.borrow_mut().as_mut().map(|s| s.in_component -= 1));
}

/// Emits the body of a row of the list `field` (`for`, a List row), with its item and index (`_`:
/// none) in scope for the pieces in it.
fn in_row(field: &syn::Ident, item: &str, index: &str, body: impl FnOnce()) {
    let depth = SPLIT.with(|s| {
        let mut s = s.borrow_mut();
        let s = s.as_mut()?;
        let depth = s.rows.len();
        let ty = s.items.iter().find(|(list, _)| field == list).map(|(_, ty)| ty.clone()).expect("a row's list is a field of the state");
        s.rows.push((item.to_string(), ty));
        if index != "_" {
            s.rows.push((index.to_string(), "Int".to_string()));
        }
        Some(depth)
    });
    body();
    SPLIT.with(|s| s.borrow_mut().as_mut().map(|s| s.rows.truncate(depth.unwrap_or_default())));
}

/// What a piece is called in its view's comment: the first test ID in it, to find it by.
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

/// Emits a piece of view in place, or, if it's big (see [`SPLIT_LINES`]), as a private View of
/// its own over the same store, passed the row locals it reads.
fn piece(code: &mut Code, what: &str, emit: impl FnOnce(&mut Code)) {
    if !SPLIT.with(|s| s.borrow().as_ref().is_some_and(|s| s.in_component == 0)) {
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
        let body = body.finish();
        let locals = row_locals(&s.rows, &body);
        let mut v = Code::default();
        v.line(format!("/// {}Screen's {what}.", s.screen));
        v.line(format!("private struct {name}: View {{"));
        v.line(format!("    var store: {}Store", s.screen));
        for (local, ty) in &locals {
            v.line(format!("    var {local}: {ty}"));
        }
        v.line("");
        v.line("    var body: some View {");
        v.raw(&reindent(&body, code.depth(), 2));
        v.line("    }");
        v.line("}");
        s.views.push(v.finish());
        let args: String = locals.iter().map(|(local, _)| format!(", {local}: {local}")).collect();
        format!("{name}(store: store{args})")
    });
    code.line(call);
}

pub fn emit(screen: &Screen) -> String {
    let name = screen.name.to_string();
    // What's in UniFFI's bindings goes by its name there; the store and the screen are ours.
    let model = pascal(&format!("{name}Model"));
    let observer = pascal(&format!("{name}Observer"));
    let canvas = pascal(&format!("{name}Canvas"));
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
        for index in screen.canvases.iter().map(|c| c.index) {
            code.line(format!("let canvas{index}: {canvas}{index}"));
            code.line(format!("let canvas{index}Gate = TwinFrameGate()"));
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
    code.block(format!("private final class {name}ObserverRelay: {observer}, @unchecked Sendable"), "", |code| {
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
    for index in screen.canvases.iter().map(|c| c.index) {
        code.line("");
        code.line(format!("extension {canvas}{index}: TwinSurfaceTarget {{}}"));
    }
    code.line("");
    code.block(format!("struct {name}Screen: View"), "", |code| {
        code.line(format!("var store: {store} = .shared"));
        code.line("");
        code.block("var body: some View", "", |code| {
            let items = screen.fields.iter().filter_map(|field| Some((field.name.to_string(), item_type(field.ty, screen)?))).collect();
            SPLIT.with(|s| *s.borrow_mut() = Some(Split { screen: name.clone(), in_component: 0, rows: vec![], items, views: vec![], components: vec![] }));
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

/// Whether a Modal is in this element, as [`overlay`] draws one: looked for in a use's children,
/// not its body, unless that's what it is.
fn has_modal(e: &Element) -> bool {
    match e {
        Element::Modal { .. } => true,
        Element::Column { children, .. } | Element::Row { children, .. } | Element::Box { children, .. } | Element::Flow { children, .. } | Element::Scroll { children, .. } => children.iter().any(has_modal),
        Element::Styled { inner, .. } => has_modal(inner),
        Element::If { then, otherwise, .. } => then.iter().chain(otherwise).any(has_modal),
        Element::List { header, .. } => header.iter().any(has_modal),
        Element::Use(used) => matches!(used.body.untagged(), Element::Modal { .. }) || used.slots.iter().flat_map(|(_, children)| children).any(has_modal),
        // The checker keeps a Modal out of rows, so it never needs a row's names here.
        Element::For { .. } | Element::Slot(_) | Element::Progress { .. } | Element::Text { .. } | Element::Icon { .. } | Element::TextField { .. } | Element::Button { .. } | Element::Toggle { .. } | Element::Canvas { .. } | Element::Native { .. } | Element::Spacer | Element::Gap(_) | Element::Divider { .. } | Element::Image { .. } | Element::Photo { .. } => false,
    }
}

/// Each of the screen's Modals, in order, for its overlay, inside the `if`s around it where it's
/// written: what it's in decides whether it shows, as on Android. One in a Modal is drawn beside
/// it while it shows. A component whose root is one is drawn there whole (its View); the children
/// it's given are looked into, its body isn't.
fn overlay(code: &mut Code, root: &Element) {
    fn walk(code: &mut Code, e: &Element) {
        if !has_modal(e) {
            return;
        }
        match e {
            Element::Modal { .. } => modal(code, e, e),
            Element::Styled { inner, .. } if matches!(**inner, Element::Modal { .. }) => modal(code, e, inner),
            Element::Styled { inner, .. } => walk(code, inner),
            Element::If { test: t, then, otherwise } => {
                code.line(format!("if {} {{", test(t)));
                code.indent(|code| then.iter().for_each(|c| walk(code, c)));
                if otherwise.iter().any(has_modal) {
                    code.line("} else {");
                    code.indent(|code| otherwise.iter().for_each(|c| walk(code, c)));
                }
                code.line("}");
            }
            Element::Column { children, .. } | Element::Row { children, .. } | Element::Box { children, .. } | Element::Flow { children, .. } | Element::Scroll { children, .. } => children.iter().for_each(|c| walk(code, c)),
            Element::List { header, .. } => header.iter().for_each(|c| walk(code, c)),
            Element::Use(used) => {
                if matches!(used.body.untagged(), Element::Modal { .. }) {
                    element(code, e, Parent::Root);
                }
                used.slots.iter().flat_map(|(_, children)| children).for_each(|c| walk(code, c));
            }
            _ => {}
        }
    }
    /// A Modal (`styled`, with what's written on it), then what's in it, while it shows.
    fn modal(code: &mut Code, styled: &Element, modal: &Element) {
        element(code, styled, Parent::Root);
        let Element::Modal { shown, children, .. } = modal else { return };
        if children.iter().any(has_modal) {
            code.block(format!("if {}", state(shown)), "", |code| children.iter().for_each(|c| walk(code, c)));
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
        ValueType::RecordList(record) => format!("[{}]", pascal(&screen.records[record].name.to_string())),
    }
}

/// What a list's rows hold.
fn item_type(ty: ValueType, screen: &Screen) -> Option<String> {
    match ty {
        ValueType::StringList => Some("String".into()),
        ValueType::RecordList(record) => Some(pascal(&screen.records[record].name.to_string())),
        _ => None,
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
        Binding::Item(name) => (local(name), ValueType::String),
        Binding::ItemField(item, field, ty) => (format!("{}.{}", local(item), camel(&field.to_string())), *ty),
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
        Binding::Item(name) => local(name),
        Binding::ItemField(item, field, _) => format!("{}.{}", local(item), camel(&field.to_string())),
    }
}

fn action(action: &ActionRef) -> String {
    match action {
        ActionRef::Plain(name) => match param_name(name) {
            Some(param) => format!("{}()", camel(&param)),
            None => format!("store.model.{}()", camel(&name.to_string())),
        },
        ActionRef::WithIndex(name, arg) => format!("store.model.{}(index: UInt32({}))", camel(&name.to_string()), local(arg)),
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
        Some(field) => format!("{not}{}.{}", local(&test.condition), camel(&field.to_string())),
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

/// A theme color, or the platform's where the app has none.
fn paint(color: &Color) -> String {
    let token = |token: &String| match token.as_str() {
        PLATFORM_SURFACE => "Color(.secondarySystemBackground)".to_string(),
        PLATFORM_EDGE => "Color(.separator)".to_string(),
        PLATFORM_ACCENT => "Color.accentColor".to_string(),
        token => format!("Tokens.{}", camel(token)),
    };
    chosen(color, &token)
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

/// A whole number (lines), at least one.
fn whole(n: &Num) -> String {
    match n {
        Chosen::Fixed(n) => num(n.trunc()),
        Chosen::If(t, then, otherwise) => format!("({} ? {} : {})", test(t), whole(then), whole(otherwise)),
        Chosen::Bound(getter) => format!("max(Int(store.{}), 1)", camel(&getter.to_string())),
    }
}

/// `.padding(…)` for `edges`, or nothing for none.
fn padding(code: &mut Code, edges: &Edges) {
    let [top, bottom, start, end] = edges.sides();
    let side = |side: Option<&Num>| side.map_or("0".to_string(), number);
    if top == bottom && start == end {
        match (start, top) {
            (Some(x), Some(y)) if x == y => code.line(format!(".padding({})", number(x))),
            (Some(x), Some(y)) => code.line(format!(".padding(.horizontal, {}).padding(.vertical, {})", number(x), number(y))),
            (Some(x), None) => code.line(format!(".padding(.horizontal, {})", number(x))),
            (None, Some(y)) => code.line(format!(".padding(.vertical, {})", number(y))),
            (None, None) => {}
        }
    } else if let [(name, length)] = [(".top", top), (".bottom", bottom), (".leading", start), (".trailing", end)].into_iter().filter_map(|(name, length)| length.map(|l| (name, l))).collect::<Vec<_>>()[..] {
        code.line(format!(".padding({name}, {})", number(length)));
    } else {
        code.line(format!(".padding(EdgeInsets(top: {}, leading: {}, bottom: {}, trailing: {}))", side(top), side(start), side(bottom), side(end)));
    }
}

/// Where a fixed width or height puts the content: `alignment`, unless a square centers it.
fn fixed_at<'a>(style: &Modifiers, alignment: &'a str) -> Option<&'a str> {
    style.frame.is_none().then_some(alignment)
}

/// Where a `fill` element's content sits, if it fills here (a Flow's children don't).
fn fills<'a>(style: &Modifiers, parent: Parent, alignment: &'a str) -> Option<&'a str> {
    (style.fill && parent != Parent::Flow).then_some(alignment)
}

/// A TextField or a Toggle takes all the width it's offered: where one doesn't fill, this keeps it
/// to its natural size, as Compose's does.
fn natural_size(code: &mut Code, style: &Modifiers, parent: Parent) {
    if fills(style, parent, "").is_none() && style.width.is_none() {
        code.indent(|code| code.line(".fixedSize(horizontal: true, vertical: false)"));
    }
}

/// How the box model sizes an element, past what it writes.
#[derive(Clone, Copy, Default)]
struct Frame<'a> {
    /// It fills the space across, what's in it placed here: `.leading`.
    fill: Option<&'a str>,
    /// It fills the space down too.
    tall: bool,
    /// Where its content sits in a fixed width or height, when that's not the middle.
    fixed: Option<&'a str>,
}

/// The box model as SwiftUI modifiers (each wraps what's before it, so inside out): padding, size,
/// background, border, clip, shadow, opacity, the tap, which takes the whole box, the test ID, and
/// the margin outside it all, so a test's bounds are the box's. The one place the shared attributes
/// turn into SwiftUI (decision D9a).
fn dress(code: &mut Code, style: &Modifiers, frame: Frame) {
    code.indent(|code| {
        padding(code, &style.padding);
        let shape = style.radius.as_ref().map(|radius| format!("RoundedRectangle(cornerRadius: {})", number(radius)));
        let outline = shape.clone().unwrap_or("Rectangle()".to_string());
        let fill = frame.fill.map(|alignment| format!("maxWidth: .infinity, {}alignment: {alignment}", if frame.tall { "maxHeight: .infinity, " } else { "" }));
        if let Some(square) = &style.frame {
            code.line(format!(".frame(width: {0}, height: {0})", number(square)));
        } else if style.width.is_some() || style.height.is_some() || style.min_height.is_some() {
            let mut sizes = Vec::new();
            if let Some(width) = &style.width {
                sizes.push(format!("width: {}", number(width)));
            }
            if let Some(height) = &style.height {
                sizes.push(format!("height: {}", number(height)));
            }
            if let Some(min) = &style.min_height {
                sizes.push(format!("minHeight: {}", number(min)));
            }
            sizes.extend(frame.fixed.map(|alignment| format!("alignment: {alignment}")));
            code.line(format!(".frame({})", sizes.join(", ")));
        }
        match (&style.min_width, fill) {
            (Some(min), Some(fill)) => code.line(format!(".frame(minWidth: {}, {fill})", number(min))),
            (Some(min), None) => code.line(format!(".frame(minWidth: {})", number(min))),
            (None, Some(fill)) => code.line(format!(".frame({fill})")),
            (None, None) => {}
        }
        let drawn = |fill: &Color| match &shape {
            Some(shape) => format!("{shape}.fill({})", paint(fill)),
            None => paint(fill),
        };
        match (&style.background, &style.progress) {
            // The fill, and over it `progress` of the width from the leading edge.
            (background, Some((progress, color))) => {
                let fraction = format!("min(max({}, 0), 1)", state(progress));
                code.block(".background", "", |code| {
                    code.block("ZStack(alignment: .leading)", "", |code| {
                        if let Some(background) = background {
                            code.line(drawn(background));
                        }
                        code.line(format!("GeometryReader {{ g in {}.frame(width: g.size.width * {fraction}) }}", paint(color)));
                    });
                    code.indent(|code| code.line(format!(".clipShape({outline})")));
                });
            }
            (Some(background), None) => code.line(format!(".background({})", drawn(background))),
            (None, None) => {}
        }
        if let Some(border) = &style.border {
            let width = style.border_width.clone().unwrap_or(Chosen::Fixed(1.0));
            if style.dashed {
                code.line(format!(".overlay({outline}.strokeBorder({}, style: StrokeStyle(lineWidth: {}, dash: [6, 6])))", paint(border), number(&width)));
            } else if width.fixed().is_none_or(|w| *w > 0.0) {
                code.line(format!(".overlay({outline}.strokeBorder({}, lineWidth: {}))", paint(border), number(&width)));
            }
        }
        if let Some(shape) = &shape {
            code.line(format!(".clipShape({shape})"));
        }
        if let Some(shadow) = &style.shadow {
            // A shadow chosen by the state may be none: no color then, as no shadow at all.
            let opacity = if shadow.fixed().is_some() { "0.12".to_string() } else { format!("{} > 0 ? 0.12 : 0", number(shadow)) };
            code.line(format!(".shadow(color: .black.opacity({opacity}), radius: {}, y: {})", number(shadow), half(shadow)));
        }
        if let Some(dimmed) = &style.dimmed {
            code.line(format!(".opacity({} ? 0.5 : 1)", state(dimmed)));
        }
        if let Some(opacity) = &style.opacity {
            code.line(format!(".opacity({})", number(opacity)));
        }
        if let Some(enabled) = &style.enabled {
            code.line(format!(".opacity({} ? 1 : 0.5)", state(enabled)));
            code.line(format!(".allowsHitTesting({})", state(enabled)));
        }
        if let Some(on_tap) = &style.action {
            // Tappable as a whole, with a pressed state (decision D9i); a Button is one element
            // for VoiceOver, its label's words read as the button's.
            code.line(format!(".twinTappable(in: {outline}) {{ {} }}", action(on_tap)));
            if let Some(label) = &style.label {
                code.line(format!(".accessibilityLabel({})", words(label)));
            }
        } else if let Some(label) = &style.label {
            code.line(".accessibilityElement(children: .ignore)");
            code.line(format!(".accessibilityLabel({})", words(label)));
        }
        if let Some(id) = &style.id {
            code.line(format!(".accessibilityIdentifier({})", words(id)));
        }
        padding(code, &style.margin);
    });
}

fn element(code: &mut Code, element: &Element, parent: Parent) {
    piece(code, &landmark(std::slice::from_ref(element)), |code| match element {
        Element::Styled { style, inner } => styled(code, inner, parent, style),
        other => styled(code, other, parent, &Modifiers::default()),
    });
}

fn inline(code: &mut Code, element: &Element, parent: Parent) {
    match element {
        Element::Styled { style, inner } => styled(code, inner, parent, style),
        other => styled(code, other, parent, &Modifiers::default()),
    }
}

fn styled(code: &mut Code, element: &Element, parent: Parent, style: &Modifiers) {
    match element {
        Element::Styled { inner, .. } => styled(code, inner, parent, style),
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
            let (item, index) = (local(item), index.as_ref().map_or("_".to_string(), local));
            let moved = format!("store.model.{}(from: UInt32(from), to: UInt32(to))", camel(&reorder.to_string()));
            code.lambda(format!("TwinReorderable(items: store.{}, onMove: {{ from, to in {moved} }}) {{ {index}, {item} in", camel(&field.to_string())), "", |code| {
                code.lambda("VStack(alignment: .leading, spacing: 0) {", "", |code| in_row(field, &item, &index, || children.iter().for_each(|c| self::element(code, c, Parent::Column))));
            });
            dress(code, style, Frame::default());
        }
        Element::For { field, item, index, reorder: None, children } => {
            let (item, index) = (local(item), index.as_ref().map_or("_".to_string(), local));
            code.lambda(format!("ForEach(Array(store.{}.enumerated()), id: \\.offset) {{ {index}, {item} in", camel(&field.to_string())), "", |code| {
                in_row(field, &item, &index, || children.iter().for_each(|c| self::element(code, c, parent)));
            });
            dress(code, style, Frame::default());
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
            dress(code, style, Frame { fill: fills(style, parent, ".leading"), fixed: fixed_at(style, ".topLeading"), ..Frame::default() });
        }
        Element::Column { gap, center, children } => {
            let across = if *center { ".center" } else { ".leading" };
            code.block(format!("VStack(alignment: {across}, spacing: {})", number(gap)), "", |code| {
                for child in children {
                    self::element(code, child, Parent::Column);
                }
            });
            let fixed = fixed_at(style, ".topLeading");
            if parent == Parent::Root {
                dress(code, style, Frame { fill: Some(if *center { ".top" } else { ".topLeading" }), tall: true, fixed });
            } else {
                dress(code, style, Frame { fill: fills(style, parent, across), fixed, ..Frame::default() });
            }
        }
        Element::Row { gap, center, top, children } => {
            let alignment = if *top { "alignment: .top, " } else { "" };
            code.block(format!("HStack({alignment}spacing: {})", number(gap)), "", |code| {
                for child in children {
                    self::element(code, child, Parent::Row);
                }
            });
            dress(code, style, Frame { fill: fills(style, parent, if *center { ".center" } else { ".leading" }), fixed: fixed_at(style, ".leading"), ..Frame::default() });
        }
        // In the layout, nothing: the screen draws it in its overlay.
        Element::Modal { .. } if !IN_OVERLAY.with(|c| c.get()) => {}
        Element::Modal { shown, on_dismiss, scrim, max_width, margin, dismiss_outside, children } => {
            // Over the screen, dimmed, as RN's transparent Modal.
            let shown = state(shown);
            let dismiss = on_dismiss.as_ref().map_or(String::new(), action);
            let dim = scrim.as_ref().map_or("Color.black.opacity(0.5)".to_string(), paint);
            // The dimming takes the taps outside either way: they dismiss, or stop there.
            let dismiss = if *dismiss_outside { dismiss } else { String::new() };
            code.block(format!("if {shown}"), "", |code| {
                code.block("ZStack", "", |code| {
                    code.line(format!("{dim}.ignoresSafeArea().onTapGesture {{ {dismiss} }}"));
                    // A Modal in it isn't drawn in it: [`overlay`] puts it beside this one.
                    IN_OVERLAY.with(|c| c.set(false));
                    code.block("VStack(spacing: 0)", "", |code| {
                        children.iter().for_each(|c| self::element(code, c, Parent::Column));
                    });
                    IN_OVERLAY.with(|c| c.set(true));
                    code.indent(|code| {
                        if let Some(width) = max_width {
                            code.line(format!(".frame(maxWidth: {})", number(width)));
                        }
                        if let Some(id) = &style.id {
                            code.line(format!(".accessibilityIdentifier({})", words(id)));
                        }
                        padding(code, margin);
                    });
                });
            });
        }
        Element::Progress { value, color, track } => {
            let color = color.as_ref().map_or("Color.accentColor".into(), paint);
            let track = track.as_ref().map_or("Color(.systemFill)".into(), paint);
            let fraction = format!("min(max({}, 0), 1)", state(value));
            let radius = style.radius.as_ref().map_or("0".to_string(), number);
            code.line(format!("RoundedRectangle(cornerRadius: {radius}).fill({track})"));
            code.indent(|code| {
                code.line(format!(".overlay(alignment: .leading) {{ GeometryReader {{ g in RoundedRectangle(cornerRadius: {radius}).fill({color}).frame(width: g.size.width * {fraction}) }} }}"));
            });
            dress(code, style, Frame { fill: fills(style, parent, ".leading"), ..Frame::default() });
        }
        Element::Flow { gap, children } => {
            code.block(format!("TwinFlow(spacing: {})", number(gap)), "", |code| {
                children.iter().for_each(|c| self::element(code, c, Parent::Flow));
            });
            dress(code, style, Frame::default());
        }
        Element::Box { align, children } => {
            let align = match align {
                BoxAlign::Center => ".center",
                BoxAlign::TopStart => ".topLeading",
                BoxAlign::TopEnd => ".topTrailing",
                BoxAlign::BottomStart => ".bottomLeading",
                BoxAlign::BottomEnd => ".bottomTrailing",
            };
            code.block(format!("ZStack(alignment: {align})"), "", |code| {
                children.iter().for_each(|c| self::element(code, c, Parent::Box));
            });
            dress(code, style, Frame { fill: fills(style, parent, align), fixed: fixed_at(style, align), ..Frame::default() });
        }
        Element::Text { source, style: text_style, options } => {
            match source {
                TextSource::Literal(text) => code.line(format!("Text({})", swift_str(text))),
                source => code.line(format!("Text({})", words(source))),
            }
            code.indent(|code| {
                match text_style {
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
                if !matches!(text_style, TextStyle::Token(_)) {
                    if let Some(weight) = &weight {
                        code.line(format!(".fontWeight({weight})"));
                    }
                    if let Some(tracking) = &options.tracking {
                        code.line(format!(".tracking({})", number(tracking)));
                    }
                }
                if options.italic {
                    code.line(".italic()");
                }
                if options.strike {
                    code.line(".strikethrough()");
                }
                if let TextStyle::Token(token) = text_style {
                    // Dynamic Type and the style's line height; the Text's weight and tracking
                    // in place of the style's.
                    let mut args = vec![format!("Tokens.{}", camel(token))];
                    args.extend(weight.map(|w| format!("weight: {w}")));
                    args.extend(options.tracking.as_ref().map(|t| format!("tracking: {}", number(t))));
                    code.line(format!(".twinFont({})", args.join(", ")));
                }
                if options.upper {
                    code.line(".textCase(.uppercase)");
                }
                if let Some(lines) = &options.lines {
                    code.line(format!(".lineLimit({})", whole(lines)));
                }
                if options.center {
                    code.line(".multilineTextAlignment(.center)");
                }
            });
            let fill = fills(style, parent, if options.center { ".center" } else { ".leading" });
            dress(code, style, Frame { fill, fixed: fixed_at(style, ".topLeading"), ..Frame::default() });
        }
        Element::TextField { field, placeholder, on_submit, look: Some(look) } => {
            let prompt = match &look.placeholder_color {
                Some(color) => format!("Text({}).foregroundStyle({})", words(placeholder), paint(color)),
                None => format!("Text({})", words(placeholder)),
            };
            let multiline = look.lines.fixed().is_none_or(|n| *n > 1.0);
            let axis = if multiline { ", axis: .vertical" } else { "" };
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
                if let Some(submit) = on_submit {
                    code.line(".submitLabel(.done)");
                    code.line(format!(".onSubmit {{ {} }}", action(submit)));
                }
            });
            natural_size(code, style, parent);
            dress(code, style, Frame { fixed: multiline.then_some(".topLeading"), ..Frame::default() });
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
            natural_size(code, style, parent);
            dress(code, style, Frame::default());
        }
        Element::Button { title, action: on_tap, style: button_style, label } => {
            let role = if matches!(button_style, ButtonStyle::Destructive) { ", role: .destructive" } else { "" };
            code.block(format!("Button({}{role})", words(title)), "", |code| {
                code.line(action(on_tap));
            });
            code.indent(|code| {
                match button_style {
                    ButtonStyle::Prominent => code.line(".buttonStyle(.borderedProminent)"),
                    ButtonStyle::Plain | ButtonStyle::Destructive => code.line(".buttonStyle(.borderless)"),
                }
                if let Some(label) = label {
                    code.line(format!(".accessibilityLabel({})", words(label)));
                }
            });
            dress(code, style, Frame { fill: fills(style, parent, ".leading"), ..Frame::default() });
        }
        Element::Toggle { title, field } => {
            code.line(format!("Toggle({}, isOn: {})", words(title), setter(field)));
            natural_size(code, style, parent);
            dress(code, style, Frame::default());
        }
        Element::Scroll { gap, center, scrolled, children } => {
            let across = if *center { "center" } else { "leading" };
            code.block("ScrollView", "", |code| {
                code.block(format!("VStack(alignment: .{across}, spacing: {})", number(gap)), "", |code| {
                    for child in children {
                        self::element(code, child, Parent::Column);
                    }
                });
                code.indent(|code| {
                    padding(code, &style.padding);
                    code.line(format!(".frame(maxWidth: .infinity, alignment: .{across})"));
                    if let Some(field) = scrolled {
                        code.line(format!(".twinScrolled({}, in: \"{field}\")", setter(field)));
                    }
                });
            });
            if let Some(field) = scrolled {
                code.indent(|code| code.line(format!(".coordinateSpace(name: \"{field}\")")));
            }
            dress(code, &style.without_padding(), Frame::default());
        }
        Element::List { field, item, index, header, header_gap, on_select, key, children } => {
            let index = index.as_ref().map_or(if on_select.is_some() { "rowIndex" } else { "_" }.to_string(), local);
            let item = local(item);
            let side = |side: &Option<Num>| side.as_ref().map_or("0".to_string(), number);
            let (leading, trailing) = (side(&style.padding.start), side(&style.padding.end));
            let insets = |code: &mut Code, top: String, bottom: String| {
                if !style.padding.is_zero() {
                    code.line(format!(".listRowInsets(EdgeInsets(top: {top}, leading: {leading}, bottom: {bottom}, trailing: {trailing}))"));
                }
            };
            code.block("List", "", |code| {
                if !header.is_empty() {
                    // The header is the list's first row, so it scrolls with the others.
                    code.block(format!("VStack(alignment: .leading, spacing: {})", number(header_gap)), "", |code| {
                        for child in header {
                            self::element(code, child, Parent::Column);
                        }
                    });
                    code.indent(|code| {
                        code.line(".listRowSeparator(.hidden)");
                        insets(code, side(&style.padding.top), "8".to_string());
                    });
                }
                let source = format!("store.{}", camel(&field.to_string()));
                let id = key.as_ref().map_or("offset".to_string(), |key| format!("element.{}", camel(&key.to_string())));
                code.lambda(format!("ForEach(Array({source}.enumerated()), id: \\.{id}) {{ {index}, {item} in"), "", |code| {
                    code.block("HStack(spacing: 8)", "", |code| {
                        in_row(field, &item, &index, || children.iter().for_each(|child| self::element(code, child, Parent::Row)));
                    });
                    code.indent(|code| {
                        insets(code, "4".to_string(), "4".to_string());
                        if let Some(action) = on_select {
                            // The whole row; its own buttons (borderless) still get their taps.
                            code.line(format!(".twinTappable(in: Rectangle()) {{ store.model.{}(index: UInt32({index})) }}", camel(&action.to_string())));
                        }
                    });
                });
            });
            code.indent(|code| code.line(".listStyle(.plain)"));
            dress(code, &style.without_padding(), Frame::default());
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
            dress(code, style, Frame::default());
        }
        Element::Canvas { index, label, value } => {
            code.line(format!("TwinCanvas(target: store.canvas{index}, gate: store.canvas{index}Gate)"));
            code.indent(|code| {
                // One accessibility element for the whole GPU surface: what it shows, and its
                // current state, from Rust.
                code.line(".accessibilityElement()");
                code.line(format!(".accessibilityLabel({})", swift_str(label)));
                if let Some(value) = value {
                    code.line(format!(".accessibilityValue({})", binding(value)));
                }
                code.line(".accessibilityAddTraits(.updatesFrequently)");
            });
            dress(code, style, Frame::default());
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
            dress(code, style, Frame { fill: fills(style, parent, ".leading"), fixed: fixed_at(style, ".topLeading"), ..Frame::default() });
        }
        Element::Photo { source, label, size, shape } => {
            let shape = match shape {
                crate::check::Shape::Square => "Rectangle()",
                crate::check::Shape::Rounded => "RoundedRectangle(cornerRadius: 12)",
                crate::check::Shape::Circle => "Circle()",
            };
            let label = label.as_ref().map_or("nil".into(), words);
            code.line(format!("TwinPhoto(path: {}, size: {}, shape: {shape}, label: {label})", binding(source), number(size)));
            dress(code, style, Frame { fill: fills(style, parent, ".leading"), fixed: fixed_at(style, ".topLeading"), ..Frame::default() });
        }
        Element::Gap(size) => {
            match parent {
                Parent::Row | Parent::Flow => code.line(format!("Color.clear.frame(width: {})", number(size))),
                _ => code.line(format!("Color.clear.frame(height: {})", number(size))),
            }
            dress(code, style, Frame::default());
        }
        Element::Spacer => {
            code.line("Spacer()");
            dress(code, style, Frame::default());
        }
        Element::Divider { color, thickness } => {
            let color = color.as_ref().map_or("Color(.separator)".into(), paint);
            match parent {
                Parent::Row | Parent::Flow => code.line(format!("Rectangle().fill({color}).frame(width: {})", number(thickness))),
                _ => code.line(format!("Rectangle().fill({color}).frame(height: {})", number(thickness))),
            }
            dress(code, style, Frame::default());
        }
    }
}

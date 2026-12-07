//! SwiftUI for a screen: an `@Observable` store that mirrors the Rust model, and the view.
//! Compiled into the app next to the UniFFI Swift bindings, so it uses their names directly.

use crate::check::{ActionRef, Arg, AsNum, Binding, ButtonStyle, Chosen, Color, Control, Edges, NativeArg, Options, Pick, Num, PLATFORM_ACCENT, PLATFORM_EDGE, PLATFORM_SURFACE, ParamKind, Run, Screen, BoxAlign, Test, TextSource, TextStyle, ValueType, Weight, param_name, Picture, Stand};
use crate::lower::{self, Axis, Branch, Fill, Ink, Kind, Lowered, Moved, Node, Overlay, Parent, Piece, Place, Style};
use crate::text::{Code, camel, local, num, pascal, reindent, state, swift_str, test, value};

/// A screen's view as it's written.
struct Emitter<'a> {
    lowered: &'a Lowered<'a>,
    /// Whether this is the overlay: the screen's Modals are drawn over its root, not where they
    /// sit in the layout.
    in_overlay: bool,
    /// What's been moved into views of their own.
    moved: Moved,
}

/// A use of a component with children: its View, written once per screen for each key and
/// parent (`private struct ProfileSection<Content: View>: View`, the children a
/// `@ViewBuilder` closure), and constructed where the use is.
fn component(e: &mut Emitter, code: &mut Code, index: usize, args: &[Arg], children: &[Vec<Node>]) {
    let lowered = e.lowered;
    let function = &lowered.functions[index];
    let name = match e.moved.function(index) {
        Some(name) => name,
        None => {
            let screen = lowered.screen.name.to_string();
            let component = &function.component;
            let name = e.moved.name(&screen, component);
            // The body, inline throughout (a piece moved out would need the parameters).
            let mut body = code.nested();
            element(e, &mut body, &function.body);
            let slots = &function.slots;
            // `content` is `Content`; `top` is `TopContent`.
            let generic = |slot: &str| if slot == "content" { "Content".to_string() } else { format!("{}Content", crate::text::pascal(slot)) };
            let mut fields: Vec<(String, String)> = vec![("store".into(), format!("{screen}Store"))];
            for (param, kind) in &function.params {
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
                for (slot, _) in slots {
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
                    for (slot, _) in slots {
                        v.line(format!("self.{slot} = {slot}()"));
                    }
                });
                v.line("");
                v.block("var body: some View", "", |v| v.raw(&reindent(&body.finish(), code.depth(), 2)));
            });
            e.moved.add_function(index, name.clone(), v.finish());
            name
        }
    };
    let mut passed: Vec<String> = vec!["store: store".into()];
    for ((param, _), arg) in function.params.iter().zip(args) {
        let value = match arg {
            Arg::Text(source) => words(source),
            Arg::Action(on) => format!("{{ {} }}", action(on)),
            Arg::Bool { condition, field } => test(&Test { condition: condition.clone(), field: field.clone(), negated: false }),
            Arg::Icon { name, .. } => swift_str(name),
        };
        passed.push(format!("{}: {value}", camel(&param.to_string())));
    }
    code.line(format!("{name}("));
    code.indent(|code| {
        let last = function.slots.len();
        for (i, arg) in passed.iter().enumerate() {
            code.line(format!("{arg}{}", if i + 1 < passed.len() || last > 0 { "," } else { "" }));
        }
        for (i, ((slot, place), children)) in function.slots.iter().zip(children).enumerate() {
            // A Modal in the children of a Modal-rooted use: [`overlay`] puts it beside this one.
            code.lambda(format!("{slot}: {{"), if i + 1 < last { "," } else { "" }, |code| {
                let in_overlay = std::mem::replace(&mut e.in_overlay, false);
                // A slot in a Row: its children are that Row's, beside what the body puts there.
                let fills = *place == lower::Parent::Row
                    && (slot_beside_fill(e.lowered, &function.body, slot) || children.iter().any(|child| fills_row(e.lowered, child)));
                for child in children {
                    element(e, code, child);
                    if fills && natural_first(e.lowered, child) {
                        code.indent(|code| code.line(".layoutPriority(1)"));
                    }
                }
                e.in_overlay = in_overlay;
            });
        }
    });
    code.line(")");
}

/// Emits a piece of view in place, or, if it's big (see [`lower::SPLIT_LINES`]), as a private
/// View of its own over the same store, passed the row locals it reads.
fn piece(e: &mut Emitter, code: &mut Code, piece: &Piece, emit: impl FnOnce(&mut Emitter, &mut Code)) {
    if !piece.movable {
        return emit(e, code);
    }
    let mut body = code.nested();
    emit(e, &mut body);
    if !e.lowered.splits(body.line_count()) {
        code.raw(&body.finish());
        return;
    }
    let screen = e.lowered.screen.name.to_string();
    let name = e.moved.part(&screen);
    let body = body.finish();
    let mut v = Code::default();
    v.line(format!("/// {screen}Screen's {}.", piece.what));
    v.line(format!("private struct {name}: View {{"));
    v.line(format!("    var store: {screen}Store"));
    for local in &piece.reads {
        v.line(format!("    var {}: {}", local.name, local.ty.name()));
    }
    v.line("");
    v.line("    var body: some View {");
    v.raw(&reindent(&body, code.depth(), 2));
    v.line("    }");
    v.line("}");
    e.moved.sources.push(v.finish());
    let args: String = piece.reads.iter().map(|local| format!(", {0}: {0}", local.name)).collect();
    code.line(format!("{name}(store: store{args})"));
}

pub fn emit(screen: &Screen) -> String {
    print(&lower::lower(screen))
}

/// A lowered screen as SwiftUI.
pub fn print(lowered: &Lowered) -> String {
    let screen = lowered.screen;
    let name = screen.name.to_string();
    // What's in UniFFI's bindings goes by its name there; the store and the screen are ours.
    let model = pascal(&format!("{name}Model"));
    let observer = pascal(&format!("{name}Observer"));
    let canvas = pascal(&format!("{name}Canvas"));
    let store = format!("{name}Store");
    let mut emitter = Emitter { lowered, in_overlay: false, moved: Moved::default() };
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
            if lower::is_list_field(screen, value) {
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
                if !lower::is_list_field(screen, value) {
                    code.line(format!("{0} = model.{0}()", camel(value)));
                }
            }
            for (value, _) in values.iter().filter(|(v, _)| lower::is_list_field(screen, v)) {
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
                        if lower::is_list_field(screen, value) {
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
        for (value, _) in values.iter().filter(|(v, _)| lower::is_list_field(screen, v)) {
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
            // A big modal in the overlay is a view of its own.
            match &screen.tabs {
                Some(tabs) => tab_bar(code, &name, tabs),
                None => element(&mut emitter, code, &lowered.root),
            }
            // Modals over the whole screen, as Compose's Dialog window (in place they'd sit in
            // the layout, sharing its height).
            if !lowered.overlay.is_empty() {
                code.indent(|code| {
                    code.block(".overlay", "", |code| {
                        emitter.in_overlay = true;
                        overlay(&mut emitter, code, &lowered.overlay);
                        emitter.in_overlay = false;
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
    for view in emitter.moved.sources {
        code.line("");
        code.raw(&view);
    }
    fix_else(code.finish())
}

/// A screen's overlay, as [`lower`] has it.
fn overlay(e: &mut Emitter, code: &mut Code, places: &[Overlay]) {
    for place in places {
        match place {
            Overlay::Drawn(node) => element(e, code, node),
            Overlay::Shown { shown, inner } => code.block(format!("if {}", state(shown)), "", |code| overlay(e, code, inner)),
            Overlay::If { test: t, then, otherwise } => {
                code.line(format!("if {} {{", test(t)));
                code.indent(|code| overlay(e, code, then));
                if !otherwise.is_empty() {
                    code.line("} else {");
                    code.indent(|code| overlay(e, code, otherwise));
                }
                code.line("}");
            }
        }
    }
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
    for (name, args) in lower::natives(screen) {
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
    }
    stubs
}

fn swift_type(ty: ValueType, screen: &Screen) -> String {
    match ty {
        ValueType::String => "String".into(),
        ValueType::OptString => "String?".into(),
        ValueType::Bool => "Bool".into(),
        ValueType::Int => "Int32".into(),
        ValueType::Double => "Double".into(),
        ValueType::UInt => "UInt32".into(),
        ValueType::Long => "Int64".into(),
        ValueType::Date | ValueType::Time => "Int32".into(),
        ValueType::StringList => "[String]".into(),
        ValueType::RecordList(record) => format!("[{}]", pascal(&screen.records[record].name.to_string())),
    }
}

/// The text a binding shows: numbers as their digits, a missing string as nothing.
/// Words for people as an expression: a literal, a binding, or the app's translation of a key.
/// Words a view shows. A string literal is a LocalizedStringKey to SwiftUI, which reads markdown
/// in it (`code`, *emphasis*, links): words with what markdown would read go as a String, drawn
/// as written.
fn words(source: &TextSource) -> String {
    match source {
        TextSource::Literal(text) if text.contains(['*', '_', '~', '`', '[', '\\', '<', '&']) => format!("String({})", swift_str(text)),
        source => string(source),
    }
}

/// A String: a test ID, or words.
fn string(source: &TextSource) -> String {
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

/// A Text's runs, each joined to `text`: a Span is a Text of its own look.
fn spans(code: &mut Code, runs: &[Run]) {
    for run in runs {
        match run {
            Run::Span { source, color, background, weight, italic, strike } => {
                let mut span = match background {
                    // Behind the words only, as Compose's span background: an AttributedString's.
                    Some(background) => format!("twinHighlighted({}, {})", string(source), paint(background)),
                    None => format!("Text(verbatim: {})", string(source)),
                };
                if let Some(color) = color {
                    span.push_str(&format!(".foregroundStyle({})", paint(color)));
                }
                if let Some(weight) = weight {
                    let weight = chosen(weight, &|w| {
                        let w = match w {
                            Weight::Regular => "regular",
                            Weight::Medium => "medium",
                            Weight::Semibold => "semibold",
                            Weight::Bold => "bold",
                        };
                        format!("Font.Weight.{w}")
                    });
                    // `.bold` alone when it doesn't depend on the state, as a Text's.
                    let weight = weight.strip_prefix("Font.Weight").map_or(weight.clone(), String::from);
                    span.push_str(&format!(".fontWeight({weight})"));
                }
                if *italic {
                    span.push_str(".italic()");
                }
                if *strike {
                    span.push_str(".strikethrough()");
                }
                // Interpolated, as `+` between Texts is deprecated.
                code.line(format!("text = Text(\"\\(text)\\({span})\")"));
            }
            Run::If { test: t, then, otherwise } => {
                code.line(format!("if {} {{", test(t)));
                code.indent(|code| spans(code, then));
                if !otherwise.is_empty() {
                    code.line("} else {");
                    code.indent(|code| spans(code, otherwise));
                }
                code.line("}");
            }
            Run::For { field, item, index, runs } => {
                let index = index.as_ref().filter(|index| lower::run_reads(runs).contains(&local(index)));
                let over = match index {
                    Some(index) => format!("for ({}, {}) in store.{}.enumerated() {{", local(index), local(item), camel(&field.to_string())),
                    None => format!("for {} in store.{} {{", local(item), camel(&field.to_string())),
                };
                code.lambda(over, "", |code| spans(code, runs));
            }
        }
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
fn fixed_at<'a>(style: &Style, alignment: &'a str) -> Option<&'a str> {
    style.frame.is_none().then_some(alignment)
}

/// Where an element's content sits, if it fills here.
fn fills<'a>(node: &Node, alignment: &'a str) -> Option<&'a str> {
    (node.fill != Fill::Natural).then_some(alignment)
}

/// The box of an Icon or a picture, drawn at its size and placed in a bigger box as
/// [`Node::sized_at`] says.
fn sized(node: &Node, hidden: bool) -> Frame<'static> {
    let at = node.sized_at().map(|place| match place {
        Place::Center => ".center",
        Place::TopStart => ".topLeading",
    });
    Frame { fill: at.filter(|_| node.fill != Fill::Natural), fixed: at, hidden, ..Frame::default() }
}

/// A TextField or a Toggle takes all the width it's offered: where one doesn't fill, this keeps it
/// to its natural size, as Compose's does.
fn natural_size(code: &mut Code, node: &Node) {
    if node.fill == Fill::Natural && node.style.width.is_none() {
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
    /// It holds other elements.
    container: bool,
    /// VoiceOver skips it (decorative). Hidden, it's gone for XCTest too, ID and all, so an ID
    /// goes on a container around it, as on a container's.
    hidden: bool,
}

/// The box model as SwiftUI modifiers (each wraps what's before it, so inside out): padding, size,
/// background, border, clip, shadow, opacity, the tap, which takes the whole box, the test ID, and
/// the margin outside it all, so a test's bounds are the box's. The one place the shared attributes
/// turn into SwiftUI (decision D9a).
fn dress(code: &mut Code, style: &Style, frame: Frame) {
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
        if let Some(edge) = &style.edge {
            if edge.dashed {
                code.line(format!(".overlay({outline}.strokeBorder({}, style: StrokeStyle(lineWidth: {}, dash: [6, 6])))", paint(&edge.color), number(&edge.width)));
            } else {
                code.line(format!(".overlay({outline}.strokeBorder({}, lineWidth: {}))", paint(&edge.color), number(&edge.width)));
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
            // Inside a tap's Button this wouldn't stop it: the Button takes its label's shape.
            if style.action.is_none() {
                code.line(format!(".allowsHitTesting({})", state(enabled)));
            }
        }
        if let Some(on_tap) = &style.action {
            // Tappable as a whole, with a pressed state (decision D9i); a Button is one element
            // for VoiceOver, its label's words read as the button's.
            code.line(format!(".twinTappable(in: {outline}) {{ {} }}", action(on_tap)));
            // What's off is off for VoiceOver too, which reads it dimmed.
            if let Some(enabled) = &style.enabled {
                code.line(format!(".disabled(!{})", state(enabled)));
            }
            if let Some(label) = &style.label {
                code.line(format!(".accessibilityLabel({})", words(label)));
            }
            if let Some(checked) = &style.checked {
                // VoiceOver's word for a checked row, as UIKit's own lists say it.
                code.line(format!(".accessibilityAddTraits({} ? .isSelected : [])", test(checked)));
            }
        } else if let Some(label) = &style.label {
            code.line(".accessibilityElement(children: .ignore)");
            code.line(format!(".accessibilityLabel({})", words(label)));
        } else if frame.container && (style.value.is_some() || style.heading || !style.actions.is_empty()) {
            // One element, as a Text is, to carry them: its children's words are its label.
            code.line(".accessibilityElement(children: .combine)");
        }
        if let Some(value) = &style.value {
            code.line(format!(".accessibilityValue({})", words(value)));
        }
        if style.heading {
            code.line(".accessibilityAddTraits(.isHeader)");
        }
        for (name, on) in &style.actions {
            code.line(format!(".accessibilityAction(named: {}) {{ {} }}", string(name), action(on)));
        }
        if let Some(id) = &style.id {
            // A container that isn't an element gives its ID to everything in it, over their own.
            if (frame.container || frame.hidden) && style.action.is_none() && style.label.is_none() {
                code.line(".accessibilityElement(children: .contain)");
            }
            code.line(format!(".accessibilityIdentifier({})", string(id)));
        }
        padding(code, &style.margin);
    });
}

fn each(e: &mut Emitter, code: &mut Code, nodes: &[Node]) {
    nodes.iter().for_each(|node| element(e, code, node));
}

/// A row's children. What fills takes what the rest leave, as a Compose Row measures them; an
/// HStack otherwise shares the width out, and a natural Text beside a `fill` wraps.
fn row(e: &mut Emitter, code: &mut Code, nodes: &[Node]) {
    let fills = nodes.iter().any(|node| fills_row(e.lowered, node));
    for node in nodes {
        element(e, code, node);
        if fills && natural_first(e.lowered, node) {
            code.indent(|code| code.line(".layoutPriority(1)"));
        }
    }
}

/// Whether `node` takes a Row's free width: a component's call as its body's root does, as it
/// would written in place.
fn fills_row(lowered: &Lowered, node: &Node) -> bool {
    match &node.kind {
        Kind::Use { function, modal: false, .. } => fills_row(lowered, &lowered.functions[*function].body),
        Kind::Spacer => true,
        _ => node.fill != Fill::Natural,
    }
}

/// Whether `node`, beside what fills a Row, keeps its natural width first (see [`row`]).
fn natural_first(lowered: &Lowered, node: &Node) -> bool {
    match &node.kind {
        Kind::Use { function, modal: false, .. } => natural_first(lowered, &lowered.functions[*function].body),
        Kind::Text { .. } | Kind::Button { .. } | Kind::Row { .. } | Kind::Column { .. } | Kind::Box { .. } => node.fill == Fill::Natural,
        _ => false,
    }
}

/// Whether the Row a function's body puts `slot` in has something else that fills it.
fn slot_beside_fill(lowered: &Lowered, node: &Node, slot: &str) -> bool {
    if let Kind::Row { children, .. } = &node.kind
        && children.iter().any(|child| matches!(&child.kind, Kind::Slot(name) if name == slot))
    {
        return children.iter().any(|child| fills_row(lowered, child));
    }
    node.kind.children().into_iter().any(|child| slot_beside_fill(lowered, child, slot))
}

fn element(e: &mut Emitter, code: &mut Code, node: &Node) {
    piece(e, code, &node.piece, |e, code| styled(e, code, node));
    // A root of its natural size at the top and the start, as on Android: the screen would
    // center it.
    let placed = !matches!(node.kind, Kind::Use { .. } | Kind::Slot(_) | Kind::If { .. } | Kind::For { .. } | Kind::Modal { .. });
    if node.parent == Parent::Root && node.fill == Fill::Natural && placed {
        code.indent(|code| code.line(".frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)"));
    }
}

fn styled(e: &mut Emitter, code: &mut Code, node: &Node) {
    let style = &node.style;
    match &node.kind {
        // A Modal-rooted component is drawn in the screen's overlay, as a Modal is.
        Kind::Use { modal: true, .. } if !e.in_overlay => {}
        Kind::Use { function, args, slots, .. } => component(e, code, *function, args, slots),
        Kind::Slot(slot) => code.line(slot),
        Kind::If { test: t, then, otherwise } => {
            // Each branch is a piece: a big one is a view of its own.
            let mut branch = |code: &mut Code, branch: &Branch| {
                code.indent(|code| piece(e, code, &branch.piece, |e, code| each(e, code, &branch.nodes)));
            };
            code.line(format!("if {} {{", test(t)));
            branch(code, then);
            if !otherwise.nodes.is_empty() {
                code.line("} else {");
                branch(code, otherwise);
            }
            code.line("}");
        }
        Kind::For { field, item, index, reorder: Some(reorder), children } => {
            // Long-press and drag a row; each row's elements stack in a column of their own.
            let moved = format!("store.model.{}(from: UInt32(from), to: UInt32(to))", camel(&reorder.to_string()));
            code.lambda(format!("TwinReorderable(items: store.{}, onMove: {{ from, to in {moved} }}) {{ {index}, {item} in", camel(&field.to_string())), "", |code| {
                code.lambda("VStack(alignment: .leading, spacing: 0) {", "", |code| each(e, code, children));
            });
            dress(code, style, Frame::default());
        }
        Kind::For { field, item, index, reorder: None, children } => {
            code.lambda(format!("ForEach(Array(store.{}.enumerated()), id: \\.offset) {{ {index}, {item} in", camel(&field.to_string())), "", |code| {
                each(e, code, children);
            });
            dress(code, style, Frame::default());
        }
        Kind::Icon { symbol, bound, size, color, label } => {
            match bound {
                Some(bound) => code.line(format!("Image(systemName: {})", binding(bound))),
                None => code.line(format!("Image(systemName: {})", chosen(symbol, &|s| swift_str(&s.name)))),
            }
            code.indent(|code| {
                // `size` is the box the symbol fits, as Compose's Icon: a font of that size draws
                // it bigger and overflows.
                code.line(".resizable()");
                code.line(".scaledToFit()");
                code.line(format!(".frame(width: {0}, height: {0})", number(size)));
                if let Some(color) = color {
                    code.line(format!(".foregroundStyle({})", paint(color)));
                }
                match label {
                    Some(label) => code.line(format!(".accessibilityLabel({})", words(label))),
                    None => code.line(".accessibilityHidden(true)"),
                }
            });
            dress(code, style, sized(node, label.is_none()));
        }
        Kind::Column { gap, center, children } => {
            let across = if *center { ".center" } else { ".leading" };
            code.block(format!("VStack(alignment: {across}, spacing: {})", number(gap)), "", |code| {
                each(e, code, children);
            });
            let fixed = fixed_at(style, ".topLeading");
            if node.fill == Fill::All {
                dress(code, style, Frame { fill: Some(if *center { ".top" } else { ".topLeading" }), tall: true, fixed, container: true, ..Frame::default() });
            } else {
                dress(code, style, Frame { fill: fills(node, across), fixed, container: true, ..Frame::default() });
            }
        }
        Kind::Row { gap, center, top, children, stacked, .. } => {
            let alignment = if *top { "alignment: .top, " } else { "" };
            match stacked {
                None => code.block(format!("HStack({alignment}spacing: {})", number(gap)), "", |code| row(e, code, children)),
                // `stacks: true`: the row if it fits at its ideal width, else the children in a column.
                Some(stacked) => code.block("ViewThatFits(in: .horizontal)", "", |code| {
                    code.block(format!("HStack({alignment}spacing: {})", number(gap)), "", |code| row(e, code, children));
                    let across = if *center { ".center" } else { ".leading" };
                    code.block(format!("VStack(alignment: {across}, spacing: {})", number(gap)), "", |code| each(e, code, stacked));
                }),
            }
            dress(code, style, Frame { fill: fills(node, if *center { ".center" } else { ".leading" }), fixed: fixed_at(style, ".leading"), container: true, ..Frame::default() });
        }
        // In the layout, nothing: the screen draws it in its overlay.
        Kind::Modal { .. } if !e.in_overlay => {}
        Kind::Modal { shown, on_dismiss, max_width, margin, dismiss_outside, sheet: true, children, .. } => {
            // SwiftUI's sheet at its content's height (TwinSheet.swift), from a view of no size:
            // dragged down, it calls the dismissal, which sets `shown` false.
            let dismiss = on_dismiss.as_ref().map_or(String::new(), action);
            code.line("Color.clear.frame(width: 0, height: 0)");
            code.indent(|code| {
                code.lambda(format!(".twinSheet(isPresented: {}, dismissOutside: {dismiss_outside}, onDismiss: {{ {dismiss} }}) {{", state(shown)), "", |code| {
                    e.in_overlay = false;
                    code.block("VStack(spacing: 0)", "", |code| each(e, code, children));
                    e.in_overlay = true;
                    code.indent(|code| {
                        if let Some(width) = max_width {
                            code.line(format!(".frame(maxWidth: {})", number(width)));
                        }
                        padding(code, margin);
                        if let Some(id) = &style.id {
                            code.line(".accessibilityElement(children: .contain)");
                            code.line(format!(".accessibilityIdentifier({})", string(id)));
                        }
                    });
                });
            });
        }
        Kind::Modal { shown, on_dismiss, scrim, max_width, margin, dismiss_outside, children, .. } => {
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
                    e.in_overlay = false;
                    code.block("VStack(spacing: 0)", "", |code| {
                        each(e, code, children);
                    });
                    e.in_overlay = true;
                    code.indent(|code| {
                        if let Some(width) = max_width {
                            code.line(format!(".frame(maxWidth: {})", number(width)));
                        }
                        if let Some(id) = &style.id {
                            // Its own, not its children's (as `dress` gives a container's).
                            code.line(".accessibilityElement(children: .contain)");
                            code.line(format!(".accessibilityIdentifier({})", string(id)));
                        }
                        padding(code, margin);
                    });
                });
                // Centered on the screen, not on what's left of it under the status bar; and
                // VoiceOver stays in it, as a Dialog keeps TalkBack. The trait on a stack that
                // isn't an element goes to each element in it, and then only the last is read
                // (and found by XCTest): one container is the modal.
                code.indent(|code| {
                    code.line(".ignoresSafeArea(.container)");
                    code.line(".accessibilityElement(children: .contain)");
                    code.line(".accessibilityAddTraits(.isModal)");
                });
            });
        }
        Kind::Progress { value, color, track } => {
            let color = paint(color);
            let track = track.as_ref().map_or("Color(.systemFill)".into(), paint);
            let fraction = format!("min(max({}, 0), 1)", state(value));
            let radius = style.radius.as_ref().map_or("0".to_string(), number);
            code.line(format!("RoundedRectangle(cornerRadius: {radius}).fill({track})"));
            code.indent(|code| {
                code.line(format!(".overlay(alignment: .leading) {{ GeometryReader {{ g in RoundedRectangle(cornerRadius: {radius}).fill({color}).frame(width: g.size.width * {fraction}) }} }}"));
            });
            dress(code, style, Frame { fill: fills(node, ".leading"), ..Frame::default() });
        }
        Kind::Flow { gap, children } => {
            code.block(format!("TwinFlow(spacing: {})", number(gap)), "", |code| {
                each(e, code, children);
            });
            dress(code, style, Frame { container: true, ..Frame::default() });
        }
        Kind::Box { align, children } => {
            let align = match align {
                BoxAlign::Center => ".center",
                BoxAlign::TopStart => ".topLeading",
                BoxAlign::TopEnd => ".topTrailing",
                BoxAlign::BottomStart => ".bottomLeading",
                BoxAlign::BottomEnd => ".bottomTrailing",
            };
            code.block(format!("ZStack(alignment: {align})"), "", |code| {
                each(e, code, children);
            });
            dress(code, style, Frame { fill: fills(node, align), fixed: fixed_at(style, align), container: true, ..Frame::default() });
        }
        Kind::Text { source, style: text_style, ink, options, runs } => {
            if runs.is_empty() {
                code.line(format!("Text({})", words(source)));
            } else {
                // One Text of Texts joined: it wraps as one, and VoiceOver reads it as one.
                code.lambda("({ () -> Text in", "())", |code| {
                    code.line("var text = Text(verbatim: \"\")");
                    spans(code, runs);
                    code.line("return text");
                });
            }
            code.indent(|code| {
                match text_style {
                    TextStyle::Title => code.line(".font(.title.bold())"),
                    TextStyle::Headline => code.line(".font(.headline)"),
                    TextStyle::Body => {}
                    TextStyle::Caption => code.line(".font(.caption)"),
                    // A theme style: after the Text's own modifiers, as it's a view's.
                    TextStyle::Token(_) => {}
                }
                match ink {
                    Ink::Named(color) => code.line(format!(".foregroundStyle({})", paint(color))),
                    Ink::Secondary => code.line(".foregroundStyle(.secondary)"),
                    Ink::Platform => {}
                }
                // SwiftUI's weight, or UIKit's for a theme style's font.
                let token = matches!(text_style, TextStyle::Token(_));
                let weight = options.weight.as_ref().map(|weight| {
                    let weight = chosen(weight, &|w| {
                        let w = match w {
                            crate::check::Weight::Regular => "regular",
                            crate::check::Weight::Medium => "medium",
                            crate::check::Weight::Semibold => "semibold",
                            crate::check::Weight::Bold => "bold",
                        };
                        format!("{}.{w}", if token { "UIFont.Weight" } else { "Font.Weight" })
                    });
                    // `.semibold` alone, as before, when it doesn't depend on the state.
                    weight.strip_prefix(if token { "UIFont.Weight" } else { "Font.Weight" }).map_or(weight.clone(), String::from)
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
            let fill = fills(node, if options.center { ".center" } else { ".leading" });
            dress(code, style, Frame { fill, fixed: fixed_at(style, ".topLeading"), ..Frame::default() });
        }
        Kind::TextField { field, placeholder, on_submit, look: Some(look) } => {
            let prompt = match &look.placeholder_color {
                Some(color) => format!("Text({}).foregroundStyle({})", words(placeholder), paint(color)),
                None => format!("Text({})", words(placeholder)),
            };
            let multiline = look.multiline;
            if multiline {
                code.line(format!("TextField(\"\", text: {}, axis: .vertical)", setter(field)));
            } else {
                code.line(format!("TextField(\"\", text: {}, prompt: {prompt})", setter(field)));
            }
            code.indent(|code| {
                code.line(".textFieldStyle(.plain)");
                // A prompt stays on one line, cut short, so it's drawn over the empty field.
                if multiline {
                    code.line(".lineLimit(2...)");
                    code.block(".overlay(alignment: .topLeading)", "", |code| {
                        code.block(format!("if store.{}.isEmpty", camel(&field.to_string())), "", |code| {
                            code.line(format!("{prompt}.allowsHitTesting(false).accessibilityHidden(true)"));
                        });
                    });
                    code.line(format!(".accessibilityLabel({})", words(placeholder)));
                }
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
            natural_size(code, node);
            dress(code, style, Frame { fixed: multiline.then_some(".topLeading"), ..Frame::default() });
        }
        Kind::TextField { field, placeholder, on_submit, look: None } => {
            code.line(format!("TextField({}, text: {})", words(placeholder), setter(field)));
            code.indent(|code| {
                code.line(".textFieldStyle(.roundedBorder)");
                if let Some(submit) = on_submit {
                    code.line(".submitLabel(.done)");
                    code.line(format!(".onSubmit {{ {} }}", action(submit)));
                }
                // At its natural width, as wide as Material's field at least (280 dp), not just
                // its words: the same share of a row on both.
                if node.fill == Fill::Natural && style.width.is_none() {
                    code.line(".frame(minWidth: 280)");
                }
            });
            natural_size(code, node);
            dress(code, style, Frame::default());
        }
        Kind::Button { title, action: on_tap, style: button_style, label } => {
            let destructive = matches!(button_style, ButtonStyle::Destructive);
            // A text button has Material's TextButton box (12 at the sides, 8 above and below, at
            // least 58 by 40) inside its label, so it takes taps: without it, buttons in a row
            // with no gap ran together ("Remind in 10 sFocusStopCall").
            let text_button = !matches!(button_style, ButtonStyle::Prominent);
            if e.lowered.screen.control_label || text_button {
                code.block(if destructive { "Button(role: .destructive)" } else { "Button" }, " label: {", |code| {
                    code.line(action(on_tap));
                });
                code.indent(|code| {
                    code.line(format!("Text({})", words(title)));
                    code.indent(|code| {
                        if e.lowered.screen.control_label {
                            // The theme's `label` style, which Material's buttons take from the typography.
                            code.line(".twinFont(Tokens.label)");
                        }
                        if text_button {
                            code.line(".padding(EdgeInsets(top: 8, leading: 12, bottom: 8, trailing: 12))");
                            code.line(".frame(minWidth: 58, minHeight: 40)");
                        }
                    });
                });
                code.line("}");
            } else {
                code.block(format!("Button({})", words(title)), "", |code| {
                    code.line(action(on_tap));
                });
            }
            code.indent(|code| {
                match button_style {
                    ButtonStyle::Prominent => code.line(".buttonStyle(.borderedProminent)"),
                    ButtonStyle::Plain | ButtonStyle::Destructive => code.line(".buttonStyle(.borderless)"),
                }
                if let Some(label) = label {
                    code.line(format!(".accessibilityLabel({})", words(label)));
                }
            });
            dress(code, style, Frame { fill: fills(node, ".leading"), ..Frame::default() });
        }
        Kind::Toggle { title, field } => {
            code.line(format!("Toggle({}, isOn: {})", words(title), setter(field)));
            // The whole row toggles, as on Android (the runtime's TwinToggle.swift).
            code.indent(|code| code.line(".toggleStyle(TwinToggleStyle())"));
            natural_size(code, node);
            dress(code, style, Frame::default());
        }
        Kind::Input(input) => {
            // The runtime's control (TwinInputs.swift).
            let label = string(&input.label);
            let bound = setter(&input.field);
            let options = |options: &Options| match options {
                Options::Listed(listed) => format!("[{}]", listed.iter().map(string).collect::<Vec<_>>().join(", ")),
                Options::Bound(name) => state(name),
            };
            let mut call = match &input.control {
                Control::Picker(listed) => format!("TwinPicker(title: {label}, options: {}, selection: {bound}", options(listed)),
                Control::Segmented(listed) => format!("TwinSegmented(label: {label}, options: {}, selection: {bound}", options(listed)),
                Control::Slider { min, max, step, value } => {
                    let double = |n: &Num| chosen(n, &|n| format!("{n:?}"));
                    let step = step.as_ref().map_or("nil".into(), double);
                    format!("TwinSlider(label: {label}, value: {bound}, min: {}, max: {}, step: {step}, valueText: {}", double(min), double(max), string(value))
                }
                Control::DatePicker(Pick::Date) => format!("TwinDatePicker(title: {label}, days: {bound}"),
                Control::DatePicker(Pick::Time) => format!("TwinTimePicker(title: {label}, minutes: {bound}"),
                Control::DatePicker(Pick::Moment { utc }) => format!("TwinMomentPicker(title: {label}, ms: {bound}, utc: {utc}"),
            };
            if let Some(enabled) = &input.enabled {
                call.push_str(&format!(", enabled: {}", state(enabled)));
            }
            code.line(format!("{call})"));
            if let Some(color) = &input.color {
                code.indent(|code| code.line(format!(".tint({})", paint(color))));
            }
            natural_size(code, node);
            dress(code, style, Frame::default());
        }
        Kind::Scroll { gap, center, scrolled, children } => {
            let across = if *center { "center" } else { "leading" };
            code.block("ScrollView", "", |code| {
                code.block(format!("VStack(alignment: .{across}, spacing: {})", number(gap)), "", |code| {
                    each(e, code, children);
                });
                code.indent(|code| {
                    padding(code, &style.padding);
                    // The viewport's width, not the widest row's: a row too wide overflows where
                    // it is, as in Compose, and doesn't shift the whole page.
                    code.line(format!(".containerRelativeFrame(.horizontal, alignment: .{across})"));
                    if let Some(field) = scrolled {
                        code.line(format!(".twinScrolled({}, in: \"{field}\")", setter(field)));
                    }
                });
            });
            code.indent(|code| {
                // A number or phone keypad has no Return key: dragging the page closes it.
                code.line(".scrollDismissesKeyboard(.interactively)");
                if let Some(field) = scrolled {
                    code.line(format!(".coordinateSpace(name: \"{field}\")"));
                }
            });
            dress(code, &style.without_padding(), Frame { container: true, ..Frame::default() });
        }
        Kind::List { field, item, index, header, header_gap, on_select, key, children } => {
            let side = |side: &Option<Num>| side.as_ref().map_or("0".to_string(), number);
            let (leading, trailing) = (side(&style.padding.start), side(&style.padding.end));
            // A row as Compose's LazyColumn has it: the List's own padding at its sides (none is
            // none, not the system's inset), on the List's fill, with no separator line.
            let insets = |code: &mut Code, top: String, bottom: String| {
                code.line(format!(".listRowInsets(EdgeInsets(top: {top}, leading: {leading}, bottom: {bottom}, trailing: {trailing}))"));
                code.line(".listRowBackground(Color.clear)");
            };
            code.block("List", "", |code| {
                if !header.is_empty() {
                    // The header is the list's first row, so it scrolls with the others.
                    code.block(format!("VStack(alignment: .leading, spacing: {})", number(header_gap)), "", |code| {
                        each(e, code, header);
                    });
                    code.indent(|code| {
                        code.line(".listRowSeparator(.hidden)");
                        insets(code, side(&style.padding.top), number(&lower::HEADER_BELOW));
                    });
                }
                let source = format!("store.{}", camel(&field.to_string()));
                let id = key.as_ref().map_or("offset".to_string(), |key| format!("element.{}", camel(&key.to_string())));
                code.lambda(format!("ForEach(Array({source}.enumerated()), id: \\.{id}) {{ {index}, {item} in"), "", |code| {
                    code.block(format!("HStack(spacing: {})", number(&lower::ROW_GAP)), "", |code| row(e, code, children));
                    code.indent(|code| {
                        if let Some(action) = on_select {
                            // The whole row; its own buttons (borderless) still get their taps.
                            code.line(format!(".twinTappable(in: Rectangle()) {{ store.model.{}(index: UInt32({index})) }}", camel(&action.to_string())));
                        }
                        // Outside the tap: the List reads these off the row's outermost view.
                        code.line(".listRowSeparator(.hidden)");
                        insets(code, number(&lower::ROW_PADDING), number(&lower::ROW_PADDING));
                    });
                });
            });
            code.indent(|code| {
                code.line(".listStyle(.plain)");
                // Transparent, as a LazyColumn: what's behind it shows (the screen's background,
                // a Card's fill), not the system's background a plain List paints.
                code.line(".scrollContentBackground(.hidden)");
            });
            dress(code, &style.without_padding(), Frame { container: true, ..Frame::default() });
        }
        Kind::Native { name, args } => {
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
        Kind::Canvas { index, label, value } => {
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
        Kind::Image { source: Picture::Asset(asset), label, size, shape } => {
            // An asset catalog drops a WebP (actool: "not a valid extension"), so one ships beside
            // it in the bundle (the CLI's ios.rs), and UIKit, which reads WebP, loads it.
            if is_webp(asset) {
                code.line(format!("Image(uiImage: UIImage(named: {}) ?? UIImage())", swift_str(&format!("{}.webp", asset.resource))));
            } else {
                code.line(format!("Image({})", swift_str(&asset.resource)));
            }
            code.indent(|code| {
                code.line(".resizable()");
                code.line(".scaledToFill()");
                code.line(format!(".frame(width: {0}, height: {0})", number(size)));
                match shape {
                    crate::check::Shape::Square => code.line(".clipped()"),
                    crate::check::Shape::Rounded => code.line(format!(".clipShape(RoundedRectangle(cornerRadius: {}))", number(&lower::ROUNDED))),
                    crate::check::Shape::Circle => code.line(".clipShape(Circle())"),
                }
                match label {
                    Some(label) => code.line(format!(".accessibilityLabel({})", words(label))),
                    None => code.line(".accessibilityHidden(true)"),
                }
            });
            dress(code, style, sized(node, label.is_none()));
        }
        Kind::Image { source: Picture::Url { url, placeholder, failure }, label, size, shape } => {
            let shape = match shape {
                crate::check::Shape::Square => "Rectangle()".to_string(),
                crate::check::Shape::Rounded => format!("RoundedRectangle(cornerRadius: {})", number(&lower::ROUNDED)),
                crate::check::Shape::Circle => "Circle()".to_string(),
            };
            let stand = |stand: &Stand| match stand {
                // A WebP isn't in the asset catalog but beside it (see Image), which UIImage reads.
                Stand::Asset(asset) if is_webp(asset) => format!(".asset({})", swift_str(&format!("{}.webp", asset.resource))),
                Stand::Asset(asset) => format!(".asset({})", swift_str(&asset.resource)),
                Stand::Icon { symbol, color: Some(color) } => format!(".symbol({}, {})", swift_str(&symbol.name), paint(color)),
                Stand::Icon { symbol, color: None } => format!(".symbol({}, nil)", swift_str(&symbol.name)),
            };
            let hidden = label.is_none();
            let mut args = vec![
                format!("url: {}", binding(url)),
                format!("size: {}", number(size)),
                format!("shape: {shape}"),
                format!("label: {}", label.as_ref().map_or("nil".into(), words)),
            ];
            if let Some(placeholder) = placeholder {
                args.push(format!("placeholder: {}", stand(placeholder)));
            }
            // The failure is the placeholder unless it's another.
            if failure.is_some() && placeholder.as_ref().map(stand) != failure.as_ref().map(stand) {
                args.push(format!("failure: {}", failure.as_ref().map_or("nil".into(), stand)));
            }
            // TwinRemoteImage.swift: URLSession, a cache in memory and on disk, ImageIO's thumbnails.
            code.line(format!("TwinRemoteImage({})", args.join(", ")));
            dress(code, style, sized(node, hidden));
        }
        Kind::Photo { source, label, size, shape } => {
            let shape = match shape {
                crate::check::Shape::Square => "Rectangle()".to_string(),
                crate::check::Shape::Rounded => format!("RoundedRectangle(cornerRadius: {})", number(&lower::ROUNDED)),
                crate::check::Shape::Circle => "Circle()".to_string(),
            };
            let hidden = label.is_none();
            let label = label.as_ref().map_or("nil".into(), words);
            code.line(format!("TwinPhoto(path: {}, size: {}, shape: {shape}, label: {label})", binding(source), number(size)));
            dress(code, style, sized(node, hidden));
        }
        Kind::Gap { size, axis } => {
            match axis {
                // Nothing across, as Compose's Spacer: Color.clear alone takes all it's offered
                // (a Row's gap stretched a settings screen's header to 365 pt).
                Axis::Horizontal => code.line(format!("Color.clear.frame(width: {}, height: 0)", number(size))),
                Axis::Vertical => code.line(format!("Color.clear.frame(width: 0, height: {})", number(size))),
            }
            dress(code, style, Frame::default());
        }
        Kind::Spacer => {
            code.line("Spacer()");
            dress(code, style, Frame::default());
        }
        Kind::Divider { color, thickness, axis } => {
            let color = color.as_ref().map_or("Color(.separator)".into(), paint);
            match axis {
                Axis::Horizontal => code.line(format!("Rectangle().fill({color}).frame(width: {})", number(thickness))),
                Axis::Vertical => code.line(format!("Rectangle().fill({color}).frame(height: {})", number(thickness))),
            }
            dress(code, style, Frame::default());
        }
    }
}

/// An asset the catalog can't hold (actool drops a WebP), so it ships beside it.
fn is_webp(asset: &crate::check::Asset) -> bool {
    asset.file.to_ascii_lowercase().ends_with(".webp")
}

/// A tab screen's view: the runtime's TabView (TwinTabs.swift), each tab a NavigationStack of
/// its own, each screen in it shown by the app's generated `TwinRoute`.
fn tab_bar(code: &mut Code, name: &str, tabs: &[crate::check::Tab]) {
    code.line(format!("TwinTabs(route: {}, tabs: [", swift_str(name)));
    code.indent(|code| {
        for tab in tabs {
            let icon = chosen(&tab.icon, &|s| swift_str(&s.name));
            let badge = tab.badge.as_ref().map_or("nil".into(), string);
            code.line(format!("TwinTab(screen: {}, title: {}, icon: {icon}, badge: {badge}),", swift_str(&tab.screen.to_string()), string(&tab.title)));
        }
    });
    code.line("]) { TwinRoute(key: $0) }");
}

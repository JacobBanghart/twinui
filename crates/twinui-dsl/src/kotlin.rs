//! Jetpack Compose for a screen: a store backed by snapshot state that mirrors the Rust model,
//! and the composable. Compiled into the app next to the UniFFI Kotlin bindings.

use crate::check::{ActionRef, Arg, AsNum, Binding, ButtonStyle, Chosen, Color, Edges, Element, Modifiers, NativeArg, Num, PLATFORM_ACCENT, PLATFORM_EDGE, PLATFORM_SURFACE, ParamKind, Screen, BoxAlign, Test, TextSource, TextStyle, Use, ValueType, param_name, slot_param};
use crate::text::{Code, camel, comment, kotlin_str, local, num, pascal, reindent, row_locals};

/// Where the generated Kotlin lives and what it links to.
pub struct KotlinOptions {
    /// The package of the generated screens.
    pub package: String,
    /// The package of the UniFFI Kotlin bindings (uniffi.toml's `package_name`).
    pub bindings_package: String,
    /// The Rust library's name, for `System.loadLibrary` (`notes_core` for libnotes_core.so).
    pub library: String,
}

thread_local! {
    /// While a screen is emitted: whether its scroll is at the bottom of the screen (and so
    /// clears the navigation bar itself).
    static SCROLL_CLEARS_BAR: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// While a screen's composable is emitted: the pieces of it moved into composables of their own.
    static SPLIT: std::cell::RefCell<Option<Split>> = const { std::cell::RefCell::new(None) };
}

/// From this many lines of Kotlin, a piece of the view (an element, or an `if` branch) is a
/// private composable of its own instead of inline in the screen's. Compose's Column, Row and Box
/// are inline functions, so a screen emitted whole is one method: Emergency's was 20,177
/// instructions, past what ART compiles. A function of its own is also a restart scope: a
/// change recomposes only the pieces that read it.
const SPLIT_LINES: usize = 40;

thread_local! {
    static SPLIT_AT: std::cell::Cell<usize> = const { std::cell::Cell::new(SPLIT_LINES) };
}

/// For tests: split from `lines` lines instead (`usize::MAX`: never).
#[doc(hidden)]
pub fn split_at(lines: usize) {
    SPLIT_AT.with(|c| c.set(lines));
}

/// The pieces a screen's composable is split into (see [`SPLIT_LINES`]).
struct Split {
    screen: String,
    /// The receiver each enclosing layout gives its content (`ColumnScope`…), innermost last:
    /// a piece is an extension of it, so `Modifier.weight` still works there.
    scopes: Vec<&'static str>,
    /// In a component's function, whose parameters a piece would need passed: nothing moves out.
    in_component: usize,
    /// The locals of the rows around this point, outermost first, by name and type.
    rows: Vec<(String, String)>,
    /// The type of each list's items, by the list's field.
    items: Vec<(String, String)>,
    functions: Vec<String>,
    /// The components with children written so far (see [`component`]).
    components: Vec<Component>,
    /// The names [`once`] has given.
    locals: Vec<String>,
}

/// A local's name, once in a screen: two fields on one binding each have theirs.
fn once(name: String) -> String {
    SPLIT.with(|s| {
        let mut s = s.borrow_mut();
        let Some(s) = s.as_mut() else { return name.clone() };
        let mut unique = name.clone();
        let mut n = 1;
        while s.locals.contains(&unique) {
            n += 1;
            unique = format!("{name}{n}");
        }
        s.locals.push(unique.clone());
        unique
    })
}

/// A component with children, written as a composable of its own.
#[derive(Clone)]
struct Component {
    /// The use's key, its parent and its scope: what has to match to call it again.
    key: String,
    name: String,
    /// Each slot's parameter, with the parent and scope its children have there.
    slots: Vec<(String, Parent, Option<&'static str>)>,
}

thread_local! {
    /// While a component's composable is written: each slot's parameter, and where it went.
    static SLOTS: std::cell::RefCell<Vec<(String, Option<(Parent, Option<&'static str>)>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The receiver the innermost layout gives its content (`ColumnScope`…), if any.
fn scope() -> Option<&'static str> {
    SPLIT.with(|s| s.borrow().as_ref().and_then(|s| s.scopes.last().copied()))
}

/// A use of a component with children: a call to its composable, written once per screen for
/// each key, parent and scope (`private fun ColumnScope.ProfileSection(store, …, content)`).
/// The children go in content lambdas, written where the use is, so they read its rows.
fn component(code: &mut Code, used: &Use, parent: Parent) {
    let scope = scope();
    let key = format!("{}|{parent:?}|{scope:?}", used.key);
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
            in_component(|| element(&mut body, &used.body, parent));
            let places = SLOTS.with(|s| s.replace(outer));
            let slots: Vec<(String, Parent, Option<&'static str>)> =
                places.into_iter().map(|(name, place)| { let (parent, scope) = place.unwrap_or((Parent::Column, None)); (name, parent, scope) }).collect();
            let mut f = Code::default();
            f.line(format!("/** The `{component}` component, as {screen}Screen uses it. */"));
            f.line("@OptIn(ExperimentalLayoutApi::class, ExperimentalComposeUiApi::class)");
            f.line("@Composable");
            let receiver = scope.map_or(String::new(), |scope| format!("{scope}."));
            f.line(format!("private fun {receiver}{name}("));
            f.indent(|f| {
                f.line(format!("store: {screen}Store,"));
                if parent == Parent::Root {
                    f.line("modifier: Modifier,");
                }
                for (param, kind) in &used.params {
                    let ty = match kind {
                        ParamKind::Text | ParamKind::Id => "String",
                        ParamKind::Action => "() -> Unit",
                        ParamKind::Bool => "Boolean",
                        ParamKind::Icon => "androidx.compose.ui.graphics.vector.ImageVector",
                    };
                    f.line(format!("{}: {ty},", camel(&param.to_string())));
                }
                for (slot, _, scope) in &slots {
                    f.line(format!("{slot}: @Composable {}() -> Unit,", scope.map_or(String::new(), |s| format!("{s}."))));
                }
            });
            f.line(") {");
            f.raw(&reindent(&body.finish(), code.depth(), 1));
            f.line("}");
            let function = Component { key, name, slots };
            SPLIT.with(|s| {
                if let Some(s) = s.borrow_mut().as_mut() {
                    s.functions.push(f.finish());
                    s.components.push(function.clone());
                }
            });
            function
        }
    };
    code.line(format!("{}(", function.name));
    code.indent(|code| {
        code.line("store = store,");
        if parent == Parent::Root {
            code.line("modifier = modifier,");
        }
        for ((param, _), arg) in used.params.iter().zip(&used.args) {
            let value = match arg {
                Arg::Text(source) => words(source),
                Arg::Action(on) => format!("{{ {} }}", action(on)),
                Arg::Bool { condition, field } => test(&Test { condition: condition.clone(), field: field.clone(), negated: false }),
                Arg::Icon { material, .. } => format!("Icons.{material}"),
            };
            code.line(format!("{} = {value},", camel(&param.to_string())));
        }
        for ((slot, parent, scope), (_, children)) in function.slots.iter().zip(&used.slots) {
            code.lambda(format!("{slot} = {{"), ",", |code| {
                let each = |code: &mut Code| children.iter().for_each(|c| element(code, c, *parent));
                match scope {
                    Some(scope) => within(scope, || each(code)),
                    None => each(code),
                }
            });
        }
    });
    code.line(")");
}

/// A value of the state as the view reads it (`store.title`), or, in a component's composable,
/// its parameter (`title`).
fn state(name: &syn::Ident) -> String {
    match param_name(name) {
        Some(param) => camel(&param),
        None => format!("store.{}", camel(&name.to_string())),
    }
}

/// Emits `body` (children whose enclosing layout gives them `scope`) with the scope known.
fn within(scope: &'static str, body: impl FnOnce()) {
    SPLIT.with(|s| s.borrow_mut().as_mut().map(|s| s.scopes.push(scope)));
    body();
    SPLIT.with(|s| s.borrow_mut().as_mut().map(|s| s.scopes.pop()));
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

/// Emits a piece of view in place, or, if it's big (see [`SPLIT_LINES`]), as a call to a
/// private composable of its own, passed the row locals it reads. At the root it stays (it uses
/// the screen's `modifier`).
fn piece(code: &mut Code, parent: Parent, what: &str, emit: impl FnOnce(&mut Code)) {
    let scope = SPLIT.with(|s| s.borrow().as_ref().filter(|s| s.in_component == 0).map(|s| s.scopes.last().copied()));
    let (Some(scope), false) = (scope, parent == Parent::Root) else {
        return emit(code);
    };
    let mut body = code.nested();
    emit(&mut body);
    if body.line_count() < SPLIT_AT.with(|c| c.get()) {
        code.raw(&body.finish());
        return;
    }
    let call = SPLIT.with(|s| {
        let mut s = s.borrow_mut();
        let s = s.as_mut().expect("splitting");
        let name = format!("{}Part{}", s.screen, s.functions.len() + 1);
        let receiver = scope.map_or(String::new(), |scope| format!("{scope}."));
        let body = body.finish();
        let locals = row_locals(&s.rows, &body);
        let params: String = locals.iter().map(|(local, ty)| format!(", {local}: {ty}")).collect();
        let mut f = Code::default();
        f.line(format!("/** {}Screen's {}. */", s.screen, what));
        f.line("@OptIn(ExperimentalLayoutApi::class, ExperimentalComposeUiApi::class)");
        f.line("@Composable");
        f.line(format!("private fun {receiver}{name}(store: {}Store{params}) {{", s.screen));
        f.raw(&reindent(&body, code.depth(), 1));
        f.line("}");
        s.functions.push(f.finish());
        let args: String = locals.iter().map(|(local, _)| format!(", {local}")).collect();
        format!("{name}(store{args})")
    });
    code.line(call);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Parent {
    Root,
    Column,
    Row,
    /// In a Box: what fills takes its width, and nothing takes a share of it.
    Box,
    /// In a Flow: each child at its natural size.
    Flow,
}

/// Whether an element ends at the bottom with a scroll (or list): itself, or every branch of an
/// `if` (a screen that swaps a form for a list).
fn ends_in_scroll(element: &Element) -> bool {
    match element.untagged() {
        Element::Scroll { .. } | Element::List { .. } => true,
        Element::If { then, otherwise, .. } => {
            then.last().is_some_and(ends_in_scroll) && otherwise.last().is_some_and(ends_in_scroll)
        }
        _ => false,
    }
}

const IMPORTS: &[&str] = &[
    "androidx.compose.foundation.Image",
    "androidx.compose.material.icons.Icons",
    "androidx.compose.material.icons.automirrored.filled.*",
    "androidx.compose.material.icons.filled.*",
    "androidx.compose.material3.Icon",
    "androidx.compose.foundation.background",
    "androidx.compose.foundation.border",
    "androidx.compose.ui.platform.testTag",
    "androidx.compose.ui.draw.shadow",
    "androidx.compose.ui.text.font.FontWeight",
    "androidx.compose.ui.text.style.TextOverflow",
    "androidx.compose.foundation.clickable",
    "androidx.compose.foundation.layout.size",
    "androidx.compose.foundation.layout.width",
    "androidx.compose.foundation.layout.wrapContentSize",
    "androidx.compose.foundation.shape.CircleShape",
    "androidx.compose.ui.layout.ContentScale",
    "androidx.compose.ui.res.painterResource",
    "androidx.compose.foundation.layout.Arrangement",
    "androidx.compose.foundation.layout.Column",
    "androidx.compose.foundation.layout.Box",
    "androidx.compose.foundation.layout.imePadding",
    "androidx.compose.foundation.layout.navigationBars",
    "androidx.compose.ui.semantics.clearAndSetSemantics",
    "androidx.compose.ui.semantics.role",
    "androidx.compose.ui.ExperimentalComposeUiApi",
    "androidx.compose.ui.semantics.testTagsAsResourceId",
    "androidx.activity.compose.BackHandler",
    "androidx.compose.ui.text.style.TextDecoration",
    "androidx.compose.foundation.layout.fillMaxHeight",
    "androidx.compose.runtime.LaunchedEffect",
    "androidx.compose.ui.window.Dialog",
    "androidx.compose.ui.window.DialogProperties",
    "androidx.compose.ui.window.DialogWindowProvider",
    "androidx.compose.foundation.gestures.detectTapGestures",
    "androidx.compose.ui.input.pointer.pointerInput",
    "androidx.compose.ui.platform.LocalView",
    "androidx.compose.runtime.SideEffect",
    "androidx.compose.foundation.layout.widthIn",
    "androidx.compose.foundation.layout.ExperimentalLayoutApi",
    "androidx.compose.foundation.layout.FlowRow",
    "androidx.compose.foundation.layout.FlowRowScope",
    "androidx.compose.foundation.layout.ColumnScope",
    "androidx.compose.foundation.layout.RowScope",
    "androidx.compose.foundation.layout.BoxScope",
    "androidx.compose.runtime.remember",
    "androidx.compose.ui.text.TextRange",
    "androidx.compose.ui.text.input.TextFieldValue",
    "androidx.compose.foundation.layout.IntrinsicSize",
    "androidx.compose.foundation.layout.heightIn",
    "androidx.compose.ui.text.font.FontStyle",
    "androidx.compose.ui.text.input.KeyboardType",
    "androidx.compose.foundation.text.BasicTextField",
    "androidx.compose.material3.LocalTextStyle",
    "androidx.compose.ui.draw.alpha",
    "androidx.compose.ui.graphics.SolidColor",
    "androidx.compose.ui.text.input.KeyboardCapitalization",
    "dev.twinui.runtime.translated",
    "androidx.compose.foundation.layout.WindowInsets",
    "androidx.compose.foundation.layout.WindowInsetsSides",
    "androidx.compose.foundation.layout.asPaddingValues",
    "androidx.compose.foundation.layout.only",
    "androidx.compose.foundation.layout.safeDrawing",
    "androidx.compose.foundation.layout.windowInsetsPadding",
    "androidx.compose.ui.text.style.TextAlign",
    "androidx.compose.material3.DividerDefaults",
    "androidx.compose.material3.HorizontalDivider",
    "androidx.compose.material3.VerticalDivider",
    "androidx.compose.foundation.layout.Row",
    "androidx.compose.foundation.layout.Spacer",
    "androidx.compose.foundation.layout.fillMaxSize",
    "androidx.compose.foundation.layout.fillMaxWidth",
    "androidx.compose.foundation.layout.height",
    "androidx.compose.foundation.layout.padding",
    "androidx.compose.foundation.layout.PaddingValues",
    "androidx.compose.foundation.lazy.LazyColumn",
    "androidx.compose.foundation.lazy.itemsIndexed",
    "androidx.compose.foundation.selection.toggleable",
    "androidx.compose.foundation.shape.RoundedCornerShape",
    "androidx.compose.foundation.rememberScrollState",
    "androidx.compose.foundation.text.KeyboardActions",
    "androidx.compose.foundation.verticalScroll",
    "androidx.compose.foundation.text.KeyboardOptions",
    "androidx.compose.material3.Button",
    "androidx.compose.material3.ButtonDefaults",
    "androidx.compose.material3.MaterialTheme",
    "androidx.compose.material3.OutlinedTextField",
    "androidx.compose.material3.Switch",
    "androidx.compose.material3.Text",
    "androidx.compose.material3.TextButton",
    "androidx.compose.runtime.Composable",
    "androidx.compose.runtime.getValue",
    "androidx.compose.runtime.mutableStateOf",
    "androidx.compose.runtime.setValue",
    "androidx.compose.ui.Alignment",
    "androidx.compose.ui.Modifier",
    "androidx.compose.ui.draw.clip",
    "androidx.compose.ui.draw.clipToBounds",
    "androidx.compose.ui.semantics.Role",
    "androidx.compose.ui.semantics.clearAndSetSemantics",
    "androidx.compose.ui.semantics.contentDescription",
    "androidx.compose.ui.semantics.semantics",
    "androidx.compose.ui.semantics.stateDescription",
    "androidx.compose.ui.text.input.ImeAction",
    "androidx.compose.ui.unit.dp",
    "androidx.compose.ui.unit.sp",
    "dev.twinui.runtime.TwinCanvas",
    "dev.twinui.runtime.TwinFrameGate",
    "dev.twinui.runtime.TwinMain",
    "dev.twinui.runtime.TwinNative",
    "dev.twinui.runtime.TwinPhoto",
    "dev.twinui.runtime.TwinReorderable",
    "dev.twinui.runtime.TwinScreenLifecycle",
    "dev.twinui.runtime.TwinSurfaceTarget",
];

pub fn emit(screen: &Screen, options: &KotlinOptions) -> String {
    let name = screen.name.to_string();
    // What's in UniFFI's bindings goes by its name there; the store and the screen are ours.
    let model = pascal(&format!("{name}Model"));
    let observer = pascal(&format!("{name}Observer"));
    let store = format!("{name}Store");
    let mut code = Code::default();
    code.line(format!("// Generated by twinui-gen from the `screen!` for {name}. Do not edit."));
    code.line("@file:Suppress(\"ktlint\", \"unused\", \"RedundantVisibilityModifier\")");
    code.line("");
    code.line(format!("package {}", options.package));
    code.line("");
    for import in IMPORTS {
        code.line(format!("import {import}"));
    }
    code.line(format!("import {}.{model}", options.bindings_package));
    code.line(format!("import {}.{observer}", options.bindings_package));
    // A record the state holds (a form) stays in Rust.
    for record in screen.records.iter().filter(|r| !r.held) {
        code.line(format!("import {}.{}", options.bindings_package, pascal(&record.name.to_string())));
    }
    code.line("");

    let values: Vec<(String, ValueType)> = screen
        .fields
        .iter()
        .map(|f| (f.name.to_string(), f.ty))
        .chain(screen.getters.iter().map(|g| (g.name.to_string(), g.ty)))
        .collect();

    code.line(format!("/** The {name} screen's state for Compose. Rust owns it ([{model}]); this re-reads it on every change. */"));
    code.block(format!("class {store}(val model: {model}) : {observer}"), "", |code| {
        code.block("init", "", |code| {
            code.line(format!("TwinNative.load({})", kotlin_str(&options.library)));
        });
        code.line("");
        for canvas in &screen.canvases {
            code.lambda(format!("internal val canvas{}: TwinSurfaceTarget = model.canvas{}().let {{ canvas ->", canvas.index, canvas.index), "", |code| {
                code.block("object : TwinSurfaceTarget", "", |code| {
                    code.line("override fun attachAndroid(window: ULong, width: UInt, height: UInt) = canvas.attachAndroid(window, width, height)");
                    code.line("override fun resize(width: UInt, height: UInt) = canvas.resize(width, height)");
                    code.line("override fun render(time: Double) = canvas.render(time)");
                    code.line("override fun detach() = canvas.detach()");
                });
            });
            code.line(format!("/** Wakes canvas {} when the state changes, if it stopped drawing. */", canvas.index));
            code.line(format!("internal val canvas{}Gate = TwinFrameGate()", canvas.index));
            code.line("");
        }
        for (value, ty) in &values {
            if is_list_field(screen, value) {
                // Filled and patched by apply…: unchanged rows stay the same objects, so
                // Compose skips them.
                code.line(format!("var {}: {} by mutableStateOf(emptyList())", camel(value), kotlin_type(*ty, screen)));
                code.indent(|code| code.line("private set"));
                code.line(format!("private var {}Version: ULong = 0uL", camel(value)));
                continue;
            }
            code.line(format!("var {0}: {1} by mutableStateOf(model.{0}())", camel(value), kotlin_type(*ty, screen)));
            code.indent(|code| code.line("private set"));
        }
        code.line("");
        // Before observing: a change can come from another thread as soon as it does.
        code.line("/** What changed off the main thread since the last refresh posted. */");
        code.line("private val pending = mutableSetOf<String>()");
        code.line("");
        code.block("init", "", |code| {
            for (value, _) in values.iter().filter(|(v, _)| is_list_field(screen, v)) {
                code.line(format!("apply{}()", crate::text::pascal(value)));
            }
            code.line("model.observe(this)");
        });
        for (value, _) in values.iter().filter(|(v, _)| is_list_field(screen, v)) {
            let (field, pascal) = (camel(value), crate::text::pascal(value));
            code.line("");
            // `this.`: the list may be named like a local here.
            code.line(format!("/** Brings [{field}] up to Rust's: only the rows that changed cross over. */"));
            code.line("@Synchronized");
            code.block(format!("private fun apply{pascal}()"), "", |code| {
                code.line(format!("val patch = model.{field}Patch({field}Version)"));
                code.line("if (patch.reset) {");
                code.indent(|code| code.line(format!("this.{field} = patch.items")));
                code.line("} else if (patch.splices.isNotEmpty()) {");
                code.indent(|code| {
                    // A copy of the references (not the rows), changed, then shown at once: one
                    // state write, however many rows changed.
                    code.line(format!("val list = ArrayList(this.{field})"));
                    code.line("var next = 0");
                    code.block("for (splice in patch.splices)", "", |code| {
                        code.line("val at = splice.at.toInt()");
                        code.line("val remove = splice.remove.toInt()");
                        code.line("val items = patch.items.subList(next, next + splice.insert.toInt())");
                        code.line("next += items.size");
                        code.line("if (remove == items.size) {");
                        code.indent(|code| code.line("items.forEachIndexed { i, item -> list[at + i] = item }"));
                        code.line("} else {");
                        code.indent(|code| {
                            code.line("list.subList(at, at + remove).clear()");
                            code.line("list.addAll(at, items)");
                        });
                        code.line("}");
                    });
                    code.line(format!("this.{field} = list"));
                });
                code.line("}");
                code.line(format!("{field}Version = patch.version"));
            });
        }
        code.line("");
        // Snapshot state is written on the main thread. A change made there (an action, typing)
        // is read back at once, so a TextField keeps its composition; one from another thread
        // (finished work) waits its turn there, and reads back what's current by then.
        code.block("override fun changed(names: List<String>)", "", |code| {
            code.line("if (TwinMain.isMain()) refresh(names) else TwinMain.post(pending, names, ::refresh)");
        });
        code.line("");
        // Only what changed is read back, and only what reads it recomposes.
        code.block("private fun refresh(names: Collection<String>)", "", |code| {
            if !values.is_empty() {
                code.block("for (name in names)", "", |code| {
                    code.block("when (name)", "", |code| {
                        for (value, _) in &values {
                            if is_list_field(screen, value) {
                                code.line(format!("{} -> apply{}()", kotlin_str(value), crate::text::pascal(value)));
                                continue;
                            }
                            // `this.`: a field named `name` would otherwise be the loop's variable.
                            code.line(format!("{} -> this.{} = model.{}()", kotlin_str(value), camel(value), camel(value)));
                        }
                    });
                });
            }
            for canvas in &screen.canvases {
                code.line(format!("canvas{}Gate.open()", canvas.index));
            }
        });
        code.line("");
        code.block("companion object", "", |code| {
            code.line("/** One store for the process: the state lives in Rust, so it outlives activities. */");
            code.line(format!("val shared: {store} by lazy {{ {store}({model}.shared()) }}"));
        });
    });
    code.line("");
    if screen.binds_icons() {
        // Icons named by data: every mapped symbol, looked up at runtime.
        code.line("");
        code.block("private fun twinIcon(name: String): androidx.compose.ui.graphics.vector.ImageVector = when (name)", "", |code| {
            for (sf, material) in crate::check::ICONS.iter().chain(crate::check::EXTENDED_ICONS) {
                code.line(format!("{} -> Icons.{material}", kotlin_str(sf)));
            }
            code.line("else -> Icons.Filled.Info");
        });
    }
    code.line("@OptIn(ExperimentalLayoutApi::class, ExperimentalComposeUiApi::class)");
    code.line("@Composable");
    code.block(format!("fun {name}Screen(modifier: Modifier = Modifier, store: {store} = {store}.shared)"), "", |code| {
        if screen.hooks.any() {
            // When each action runs is the runtime's (TwinLifecycle.kt), the same as on iOS.
            code.line("TwinScreenLifecycle(");
            code.indent(|code| {
                code.line(format!("route = {},", kotlin_str(&name)));
                for (param, action) in screen.hooks.named() {
                    code.line(format!("{param} = {{ store.model.{}() }},", camel(&action.to_string())));
                }
            });
            code.line(")");
        }
        if let Some(action) = &screen.on_back {
            // Deeper than the host's, so it wins: back asks the screen first.
            code.line(format!("BackHandler {{ store.model.{}() }}", camel(&action.to_string())));
        }
        // Edge to edge: the host pads the top and sides. Scrolling content runs on under the
        // navigation bar and pads its end above it; a screen that doesn't scroll pads its bottom.
        // A scroll at the bottom of the screen (the root, or the root column's last element)
        // clears the bar itself; anything else (a footer under the scroll) leaves it to the screen.
        let bottom_scroll = match screen.root.untagged() {
            // A modal overlays the screen; it isn't at the bottom of it.
            Element::Column { children, .. } => {
                children.iter().rfind(|c| !matches!(c.untagged(), Element::Modal { .. })).is_some_and(ends_in_scroll)
            }
            root => ends_in_scroll(root),
        };
        SCROLL_CLEARS_BAR.with(|c| c.set(bottom_scroll));
        if !bottom_scroll {
            code.line("@Suppress(\"NAME_SHADOWING\")");
            code.line("val modifier = modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom))");
        }
        let items = screen.fields.iter().filter_map(|field| Some((field.name.to_string(), item_type(field.ty, screen)?))).collect();
        SPLIT.with(|s| *s.borrow_mut() = Some(Split { screen: name.clone(), scopes: vec![], in_component: 0, rows: vec![], items, functions: vec![], components: vec![], locals: vec![] }));
        element(code, &screen.root, Parent::Root);
    });
    for function in SPLIT.with(|s| s.borrow_mut().take()).map(|s| s.functions).unwrap_or_default() {
        code.line("");
        code.raw(&function);
    }
    code.finish()
}

/// The @Composable each `Native("Name", …)` in the screen calls, as a stub to start from:
/// (name, Kotlin).
pub fn native_stubs(screen: &Screen) -> Vec<(String, String)> {
    let mut stubs = Vec::new();
    screen.root.visit(&mut |e| {
        let Element::Native { name, args } = e else { return };
        let mut params = Vec::new();
        for (param, arg) in args {
            let param = camel(&param.to_string());
            match arg {
                NativeArg::Value(bound) => params.push(format!("{param}: {}", kotlin_type(bound.ty(), screen))),
                NativeArg::Bind(_, ty) => {
                    let ty = kotlin_type(*ty, screen);
                    let mut change = param.clone();
                    change[..1].make_ascii_uppercase();
                    params.push(format!("{param}: {ty}"));
                    params.push(format!("on{change}Change: ({ty}) -> Unit"));
                }
                NativeArg::Action(_) => params.push(format!("{param}: () -> Unit")),
                NativeArg::Str(_) => params.push(format!("{param}: String")),
                NativeArg::Number(_) => params.push(format!("{param}: Double")),
            }
        }
        params.push("modifier: Modifier = Modifier".into());
        stubs.push((name.clone(), format!("@Composable\nfun {name}({}) {{ … }}", params.join(", "))));
    });
    stubs
}

/// A field (not a getter) the view lists: its store copy is patched, not replaced.
fn is_list_field(screen: &Screen, name: &str) -> bool {
    screen.fields.iter().any(|f| f.ty.is_list() && f.name == name)
}

fn kotlin_type(ty: ValueType, screen: &Screen) -> String {
    match ty {
        ValueType::String => "String".into(),
        ValueType::OptString => "String?".into(),
        ValueType::Bool => "Boolean".into(),
        ValueType::Int => "Int".into(),
        ValueType::Double => "Double".into(),
        ValueType::StringList => "List<String>".into(),
        ValueType::RecordList(record) => format!("List<{}>", pascal(&screen.records[record].name.to_string())),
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
        TextSource::Literal(text) => kotlin_str(text),
        TextSource::Bound(bound) => binding(bound),
        // Through the runtime, which re-reads it when the language changes.
        TextSource::Translated(key) => format!("translated({})", kotlin_str(key)),
    }
}

fn binding(binding: &Binding) -> String {
    let (expr, ty) = match binding {
        Binding::Field(name, ty) | Binding::Getter(name, ty) => (state(name), *ty),
        Binding::Item(name) => (local(name), ValueType::String),
        Binding::ItemField(item, field, ty) => (format!("{}.{}", local(item), camel(&field.to_string())), *ty),
    };
    match ty {
        ValueType::OptString => format!("({expr} ?: \"\")"),
        ValueType::Int | ValueType::Double => format!("{expr}.toString()"),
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
        ActionRef::WithIndex(name, arg) => format!("store.model.{}({}.toUInt())", camel(&name.to_string()), local(arg)),
    }
}

fn setter(field: &syn::Ident) -> String {
    camel(&format!("set_{field}"))
}

/// What an `if` (or a value chosen by one) tests: the store's bool, or a row item's field.
fn test(test: &Test) -> String {
    let not = if test.negated { "!" } else { "" };
    match &test.field {
        Some(field) => format!("{not}{}.{}", local(&test.condition), camel(&field.to_string())),
        None => format!("{not}{}", state(&test.condition)),
    }
}

/// A value chosen by the state, as Kotlin `if`s between its values; `bound`: what a Rust
/// expression's number (the store's getter) becomes.
fn chosen<T>(value: &Chosen<T>, fixed: &dyn Fn(&T) -> String, bound: &dyn Fn(String) -> String) -> String {
    match value {
        Chosen::Fixed(value) => fixed(value),
        Chosen::If(t, then, otherwise) => format!("(if ({}) {} else {})", test(t), chosen(then, fixed, bound), chosen(otherwise, fixed, bound)),
        Chosen::Bound(getter) => bound(format!("store.{}", camel(&getter.to_string()))),
    }
}

/// A theme color, or the platform's where the app has none.
fn paint(color: &Color) -> String {
    let token = |token: &String| match token.as_str() {
        PLATFORM_SURFACE => "MaterialTheme.colorScheme.surfaceContainerLow".to_string(),
        PLATFORM_EDGE => "MaterialTheme.colorScheme.outlineVariant".to_string(),
        PLATFORM_ACCENT => "MaterialTheme.colorScheme.primary".to_string(),
        token => format!("Tokens.{}", camel(token)),
    };
    chosen(color, &token, &|s| s)
}

/// A length (a number, or one chosen by the state).
fn dp(length: &impl AsNum) -> String {
    chosen(&length.as_num(), &|n| format!("{}.dp", num(*n)), &|s| format!("{s}.dp"))
}

/// A Float (an alpha).
fn float(n: &impl AsNum) -> String {
    chosen(&n.as_num(), &|n| format!("{}f", num(*n)), &|s| format!("{s}.toFloat()"))
}

/// A whole number (lines): Compose throws on less than one.
fn whole(n: &Num) -> String {
    chosen(n, &|n| num(n.trunc()), &|s| format!("{s}.toInt().coerceAtLeast(1)"))
}

/// A padding's length: Compose throws on a negative one, which only Rust's numbers can be (the
/// checker has seen the rest).
fn side(length: &Num) -> String {
    chosen(length, &|n| format!("{}.dp", num(*n)), &|s| format!("{s}.coerceAtLeast(0.0).dp"))
}

/// `.padding(…)` for `edges`, or nothing for none.
fn padding(edges: &Edges) -> String {
    let [top, bottom, start, end] = edges.sides();
    if top == bottom && start == end {
        return match (start, top) {
            (Some(x), Some(y)) if x == y => format!(".padding({})", side(x)),
            (Some(x), Some(y)) => format!(".padding(horizontal = {}, vertical = {})", side(x), side(y)),
            (Some(x), None) => format!(".padding(horizontal = {})", side(x)),
            (None, Some(y)) => format!(".padding(vertical = {})", side(y)),
            (None, None) => String::new(),
        };
    }
    let sides = [("start", start), ("top", top), ("end", end), ("bottom", bottom)];
    let sides: Vec<String> = sides.iter().filter_map(|(name, length)| length.map(|length| format!("{name} = {}", side(length)))).collect();
    format!(".padding({})", sides.join(", "))
}

/// The box model, outside its padding, as a modifier chain (Compose's first modifier is the
/// outermost, so outside in): margin, size, test ID, opacity, shadow, clip, background, border,
/// and the tap, which takes the whole box. The ID is inside the margin, so a test's bounds are the
/// box's. The one place the shared attributes turn into Compose (decision D9a).
fn around(style: &Modifiers) -> String {
    let mut out = padding(&style.margin);
    let shape = style.radius.as_ref().map(|radius| format!("RoundedCornerShape({})", dp(radius)));
    if let Some(frame) = &style.frame {
        out.push_str(&format!(".size({})", dp(frame)));
    }
    if let Some(width) = &style.width {
        out.push_str(&format!(".width({})", dp(width)));
    }
    if let Some(height) = &style.height {
        out.push_str(&format!(".height({})", dp(height)));
    }
    if let Some(min) = &style.min_width {
        out.push_str(&format!(".widthIn(min = {})", dp(min)));
    }
    if let Some(min) = &style.min_height {
        out.push_str(&format!(".heightIn(min = {})", dp(min)));
    }
    if let Some(id) = &style.id {
        out.push_str(&format!(".testTag({})", words(id)));
    }
    if let Some(enabled) = &style.enabled {
        out.push_str(&format!(".alpha(if ({}) 1f else 0.5f)", state(enabled)));
    }
    if let Some(dimmed) = &style.dimmed {
        out.push_str(&format!(".alpha(if ({}) 0.5f else 1f)", state(dimmed)));
    }
    if let Some(opacity) = &style.opacity {
        out.push_str(&format!(".alpha({})", float(opacity)));
    }
    if let Some(shadow) = &style.shadow {
        match &shape {
            Some(shape) => out.push_str(&format!(".shadow({}, {shape})", dp(shadow))),
            None => out.push_str(&format!(".shadow({})", dp(shadow))),
        }
    }
    if let Some(shape) = &shape {
        out.push_str(&format!(".clip({shape})"));
    }
    if let Some(background) = &style.background {
        out.push_str(&format!(".background({})", paint(background)));
    }
    if let Some((progress, color)) = &style.progress {
        out.push_str(&format!(".then(dev.twinui.runtime.TwinDraw.sweep({}.toFloat(), {}))", state(progress), paint(color)));
    }
    if let Some(border) = &style.border {
        let width = style.border_width.as_ref().cloned().unwrap_or(Chosen::Fixed(1.0));
        let edge = shape.clone().unwrap_or("androidx.compose.ui.graphics.RectangleShape".into());
        if style.dashed {
            out.push_str(&format!(".then(dev.twinui.runtime.TwinDraw.dashedBorder({}, {}, {edge}))", dp(&width), paint(border)));
        } else if width.fixed().is_none_or(|w| *w > 0.0) {
            out.push_str(&format!(".border({}, {}, {edge})", dp(&width), paint(border)));
        }
    }
    match (&style.action, &style.label) {
        (Some(on_tap), label) => {
            // Clickable merges the content: TalkBack reads it as one button.
            if let Some(label) = label {
                // One description for the whole of it (and UI tests find it there).
                out.push_str(&format!(".clearAndSetSemantics {{ contentDescription = {}; role = Role.Button }}", words(label)));
            }
            let enabled = style.enabled.as_ref().map_or(String::new(), |e| format!("enabled = {}, ", state(e)));
            out.push_str(&format!(".clickable({enabled}role = Role.Button) {{ {} }}", action(on_tap)));
        }
        (None, Some(label)) => out.push_str(&format!(".clearAndSetSemantics {{ contentDescription = {} }}", words(label))),
        (None, None) => {}
    }
    out
}

/// The whole box model: [`around`] and the padding.
fn boxed(style: &Modifiers) -> String {
    format!("{}{}", around(style), padding(&style.padding))
}

/// [`boxed`] for a leaf with a size of its own (an Icon, a picture) or of no fixed size (Text):
/// in a fixed box it's centered, or at the start of a fixed width or height.
fn leaf(style: &Modifiers) -> String {
    let wrap = match (&style.frame, &style.width, &style.height) {
        (Some(_), _, _) => ".wrapContentSize()",
        (None, None, None) => "",
        _ => ".wrapContentSize(Alignment.TopStart)",
    };
    format!("{}{wrap}", boxed(style))
}

/// The modifier an element starts from: the screen's own at the root (`root`: how it fills that),
/// and where it says `fill`, a share of a Row or all of a Column's width.
fn base(parent: Parent, style: &Modifiers, root: &str) -> String {
    match parent {
        Parent::Root => format!("modifier{root}"),
        Parent::Row if style.fill => "Modifier.weight(1f)".to_string(),
        Parent::Column | Parent::Box if style.fill => "Modifier.fillMaxWidth()".to_string(),
        _ => "Modifier".to_string(),
    }
}

/// [`base`] for what scrolls: it takes what's left of a Column's height too.
fn scrolling(parent: Parent) -> String {
    match parent {
        Parent::Root => "modifier.fillMaxSize()".to_string(),
        Parent::Column => "Modifier.fillMaxWidth().weight(1f)".to_string(),
        Parent::Row => "Modifier.weight(1f)".to_string(),
        Parent::Box => "Modifier.fillMaxSize()".to_string(),
        Parent::Flow => "Modifier".to_string(),
    }
}

fn element(code: &mut Code, element: &Element, parent: Parent) {
    piece(code, parent, &landmark(std::slice::from_ref(element)), |code| match element {
        // The box model goes into the element's own modifier chain (a wrapping Box would change
        // its layout in a Row).
        Element::Styled { style, inner } => styled(code, inner, parent, style),
        other => styled(code, other, parent, &Modifiers::default()),
    })
}

fn styled(code: &mut Code, element: &Element, parent: Parent, style: &Modifiers) {
    match element {
        Element::Styled { inner, .. } => styled(code, inner, parent, style),
        Element::Use(used) => component(code, used, parent),
        Element::Slot(index) => {
            let scope = scope();
            let slot = SLOTS.with(|s| {
                let mut s = s.borrow_mut();
                let (name, place) = &mut s[*index];
                *place = Some((parent, scope));
                name.clone()
            });
            code.line(format!("{slot}()"));
        }
        Element::For { field, item, index, reorder: Some(reorder), children } => {
            // Long-press and drag a row; each row's elements stack in a column of their own.
            let (item, index) = (local(item), index.as_ref().map_or("_".to_string(), local));
            let moved = format!("store.model.{}(from.toUInt(), to.toUInt())", camel(&reorder.to_string()));
            code.lambda(format!("TwinReorderable(store.{}, onMove = {{ from, to -> {moved} }}) {{ {index}, {item} ->", camel(&field.to_string())), "", |code| {
                code.lambda("Column(Modifier.fillMaxWidth()) {", "", |code| {
                    in_row(field, &item, &index, || within("ColumnScope", || children.iter().for_each(|c| self::element(code, c, Parent::Column))));
                });
            });
        }
        Element::For { field, item, index, reorder: None, children } => {
            let (item, index) = (local(item), index.as_ref().map_or("_".to_string(), local));
            let each = if index == "_" { format!("forEach {{ {item} ->") } else { format!("forEachIndexed {{ {index}, {item} ->") };
            code.lambda(format!("store.{}.{each}", camel(&field.to_string())), "", |code| {
                in_row(field, &item, &index, || children.iter().for_each(|c| self::element(code, c, parent)));
            });
        }
        Element::Icon { symbol, bound, size, color, label } => {
            code.line("Icon(");
            code.indent(|code| {
                match bound {
                    // A component's parameter: the ImageVector itself.
                    Some(Binding::Field(name, _)) if param_name(name).is_some() => code.line(format!("imageVector = {},", state(name))),
                    Some(bound) => code.line(format!("imageVector = twinIcon({}),", binding(bound))),
                    None => code.line(format!("imageVector = {},", chosen(symbol, &|s| format!("Icons.{}", s.material), &|s| s))),
                }
                code.line(format!("contentDescription = {},", label.as_ref().map_or("null".into(), words)));
                if let Some(color) = color {
                    code.line(format!("tint = {},", paint(color)));
                }
                code.line(format!("modifier = {}{}.size({}),", base(parent, style, ""), leaf(style), dp(size)));
            });
            code.line(")");
        }
        Element::If { test: t, then, otherwise } => {
            let value = test(t);
            let (not, condition) = (if t.negated { "!" } else { "" }, &t.condition);
            // Each branch is a piece: a big one is a composable of its own.
            let branch = |code: &mut Code, children: &[Element], what: String| {
                code.indent(|code| piece(code, parent, &what, |code| children.iter().for_each(|c| self::element(code, c, parent))));
            };
            code.line(format!("if ({value}) {{"));
            branch(code, then, format!("`if {not}{condition}`: {}", landmark(then)));
            if !otherwise.is_empty() {
                code.line("} else {");
                branch(code, otherwise, format!("`if {not}{condition}`'s else: {}", landmark(otherwise)));
            }
            code.line("}");
        }
        Element::Column { gap, center, children } => {
            code.line("Column(");
            code.indent(|code| {
                code.line(format!("modifier = {}{},", base(parent, style, ".fillMaxSize()"), boxed(style)));
                if style.frame.is_some() {
                    code.line(format!("verticalArrangement = Arrangement.spacedBy({}, Alignment.CenterVertically),", dp(gap)));
                } else {
                    code.line(format!("verticalArrangement = Arrangement.spacedBy({}),", dp(gap)));
                }
                if *center {
                    code.line("horizontalAlignment = Alignment.CenterHorizontally,");
                }
            });
            code.block(")", "", |code| {
                within("ColumnScope", || children.iter().for_each(|child| self::element(code, child, Parent::Column)));
            });
        }
        Element::Row { gap, center, top, children } => {
            code.line("Row(");
            code.indent(|code| {
                // A rule down the row stretches to the row's height (its tallest neighbour).
                let rule = children.iter().any(|c| matches!(c.untagged(), Element::Divider { .. }));
                let intrinsic = if rule { ".height(IntrinsicSize.Min)" } else { "" };
                code.line(format!("modifier = {}{intrinsic}{},", base(parent, style, ".fillMaxWidth()"), boxed(style)));
                if *center {
                    code.line(format!("horizontalArrangement = Arrangement.spacedBy({}, Alignment.CenterHorizontally),", dp(gap)));
                } else {
                    code.line(format!("horizontalArrangement = Arrangement.spacedBy({}),", dp(gap)));
                }
                code.line(if *top { "verticalAlignment = Alignment.Top," } else { "verticalAlignment = Alignment.CenterVertically," });
            });
            code.block(")", "", |code| {
                within("RowScope", || children.iter().for_each(|child| self::element(code, child, Parent::Row)));
            });
        }
        Element::Modal { shown, on_dismiss, scrim: Some(scrim), max_width, margin, dismiss_outside, children } => {
            let dismiss = on_dismiss.as_ref().map_or(String::new(), action);
            // A tap on the scrim dismisses, or (dismiss_outside: false) stops there.
            let outside = if *dismiss_outside {
                format!("clickable(interactionSource = null, indication = null) {{ {dismiss} }}")
            } else {
                "pointerInput(Unit) { detectTapGestures { } }".to_string()
            };
            code.block(format!("if ({})", state(shown)), "", |code| {
                code.lambda(format!("Dialog(onDismissRequest = {{ {dismiss} }}, properties = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false)) {{"), "", |code| {
                    // The app's own dimming over the whole screen: the window's is off, and
                    // the window fills the screen.
                    code.line("val window = (LocalView.current.parent as? DialogWindowProvider)?.window");
                    code.line("SideEffect { window?.setDimAmount(0f); window?.setLayout(android.view.ViewGroup.LayoutParams.MATCH_PARENT, android.view.ViewGroup.LayoutParams.MATCH_PARENT) }");
                    code.block(format!(
                        "Box(Modifier.fillMaxSize().background({}).{outside}{}, contentAlignment = Alignment.Center)",
                        paint(scrim), padding(margin)
                    ), "", |code| {
                        let width = max_width.as_ref().map_or(String::new(), |w| format!(".widthIn(max = {})", dp(w)));
                        let tag = around(style);
                        // A dialog is a window of its own: its test tags need exposing as
                        // resource ids again (the activity's root does it for the screen).
                        // Taps on the content stay there; only the scrim around it dismisses.
                        code.block(format!("Column(Modifier{width}.fillMaxWidth(){tag}.pointerInput(Unit) {{ detectTapGestures {{ }} }}.semantics {{ testTagsAsResourceId = true }})"), "", |code| {
                            within("ColumnScope", || children.iter().for_each(|c| self::element(code, c, Parent::Column)));
                        });
                    });
                });
            });
        }
        Element::Modal { shown, on_dismiss, margin, max_width, dismiss_outside, children, .. } => {
            let dismiss = on_dismiss.as_ref().map_or(String::new(), action);
            let width = max_width.as_ref().map_or(String::new(), |w| format!(".widthIn(max = {})", dp(w)));
            let tag = around(style);
            let outside = if *dismiss_outside { "" } else { ", dismissOnClickOutside = false" };
            code.block(format!("if ({})", state(shown)), "", |code| {
                // A window of its own (as RN's Modal), so TalkBack and UI tests see only it.
                code.lambda(format!("Dialog(onDismissRequest = {{ {dismiss} }}, properties = DialogProperties(usePlatformDefaultWidth = false{outside})) {{"), "", |code| {
                    // A dialog is a window of its own: its test tags need exposing as resource ids
                    // again (the activity's root does it for the screen).
                    code.block(format!("Column(Modifier{width}.fillMaxWidth(){}{tag}.semantics {{ testTagsAsResourceId = true }})", padding(margin)), "", |code| {
                        within("ColumnScope", || children.iter().for_each(|c| self::element(code, c, Parent::Column)));
                    });
                });
            });
        }
        Element::Progress { value, color, track } => {
            let shape = style.radius.as_ref().map_or("RoundedCornerShape(0.dp)".to_string(), |r| format!("RoundedCornerShape({})", dp(r)));
            let color = color.as_ref().map_or("MaterialTheme.colorScheme.primary".into(), paint);
            let track = track.as_ref().map_or("MaterialTheme.colorScheme.surfaceVariant".into(), paint);
            let fraction = format!("store.{}.toFloat().coerceIn(0f, 1f)", camel(&value.to_string()));
            code.block(format!("Box({}{}.background({track}))", base(parent, style, ".fillMaxWidth()"), boxed(style)), "", |code| {
                code.line(format!("Box(Modifier.fillMaxWidth({fraction}).fillMaxHeight().clip({shape}).background({color}))"));
            });
        }
        Element::Flow { gap, children } => {
            code.line("FlowRow(");
            code.indent(|code| {
                code.line(format!("modifier = {}{},", base(parent, style, ".fillMaxWidth()"), boxed(style)));
                code.line(format!("horizontalArrangement = Arrangement.spacedBy({}),", dp(gap)));
                code.line(format!("verticalArrangement = Arrangement.spacedBy({}),", dp(gap)));
            });
            code.block(")", "", |code| within("FlowRowScope", || children.iter().for_each(|c| self::element(code, c, Parent::Flow))));
        }
        Element::Box { align, children } => {
            let align = match align {
                BoxAlign::Center => "Center",
                BoxAlign::TopStart => "TopStart",
                BoxAlign::TopEnd => "TopEnd",
                BoxAlign::BottomStart => "BottomStart",
                BoxAlign::BottomEnd => "BottomEnd",
            };
            code.line(format!("Box(modifier = {}{}, contentAlignment = Alignment.{align}) {{", base(parent, style, ""), boxed(style)));
            code.indent(|code| within("BoxScope", || children.iter().for_each(|c| self::element(code, c, Parent::Box))));
            code.line("}");
        }
        Element::Text { source, style: text_style, options } => {
            let text = match (source, options.upper) {
                (TextSource::Literal(text), true) => kotlin_str(&text.to_uppercase()),
                (source, true) => format!("{}.uppercase()", words(source)),
                (source, false) => words(source),
            };
            code.line("Text(");
            code.indent(|code| {
                code.line(format!("text = {text},"));
                match text_style {
                    TextStyle::Title => code.line("style = MaterialTheme.typography.headlineMedium,"),
                    TextStyle::Headline => code.line("style = MaterialTheme.typography.titleMedium,"),
                    TextStyle::Body => code.line("style = MaterialTheme.typography.bodyLarge,"),
                    TextStyle::Caption => {
                        code.line("style = MaterialTheme.typography.bodySmall,");
                        if options.color.is_none() {
                            code.line("color = MaterialTheme.colorScheme.onSurfaceVariant,");
                        }
                    }
                    TextStyle::Token(token) => code.line(format!("style = Tokens.{},", camel(token))),
                }
                if let Some(color) = &options.color {
                    code.line(format!("color = {},", paint(color)));
                }
                if let Some(weight) = &options.weight {
                    let weight = chosen(weight, &|w| {
                        let w = match w {
                            crate::check::Weight::Regular => "Normal",
                            crate::check::Weight::Medium => "Medium",
                            crate::check::Weight::Semibold => "SemiBold",
                            crate::check::Weight::Bold => "Bold",
                        };
                        format!("FontWeight.{w}")
                    }, &|s| s);
                    code.line(format!("fontWeight = {weight},"));
                }
                if let Some(tracking) = &options.tracking {
                    code.line(format!("letterSpacing = {},", chosen(tracking, &|n| format!("{}.sp", num(*n)), &|s| format!("{s}.sp"))));
                }
                if let Some(lines) = &options.lines {
                    code.line(format!("maxLines = {},", whole(lines)));
                    code.line("overflow = TextOverflow.Ellipsis,");
                }
                if options.center {
                    code.line("textAlign = TextAlign.Center,");
                }
                if options.italic {
                    code.line("fontStyle = FontStyle.Italic,");
                }
                if options.strike {
                    code.line("textDecoration = TextDecoration.LineThrough,");
                }
                let modifier = format!("{}{}", base(parent, style, ""), leaf(style));
                if modifier != "Modifier" {
                    code.line(format!("modifier = {modifier},"));
                }
            });
            code.line(")");
        }
        Element::TextField { field, placeholder, on_submit, look: Some(look) } => {
            let value = format!("store.{}", camel(&field.to_string()));
            let text_style = look.style.as_ref().map_or("LocalTextStyle.current".into(), |s| format!("Tokens.{}", camel(s)));
            let color = look.color.as_ref().map_or("MaterialTheme.colorScheme.onSurface".into(), paint);
            let multiline = look.lines.fixed().is_none_or(|n| *n > 1.0);
            // Its padding is inside the decoration box: all of it takes a tap, and clips nothing.
            let modifier = format!("{}{}", base(parent, style, ".fillMaxWidth()"), around(style));
            let mut keyboard = Vec::new();
            match look.capitalize.as_deref() {
                Some("words") => keyboard.push("capitalization = KeyboardCapitalization.Words"),
                Some("sentences") => keyboard.push("capitalization = KeyboardCapitalization.Sentences"),
                _ => {}
            }
            match look.keyboard.as_deref() {
                Some("number") => keyboard.push("keyboardType = KeyboardType.Number"),
                Some("phone") => keyboard.push("keyboardType = KeyboardType.Phone"),
                Some("email") => keyboard.push("keyboardType = KeyboardType.Email"),
                _ => {}
            }
            if on_submit.is_some() {
                keyboard.push("imeAction = ImeAction.Done");
            }
            let changed = look.on_change.as_ref().map_or(String::new(), |a| format!("; {}", action(a)));
            // A field Rust reformats as it's typed: the text comes back different, and the cursor
            // must go to its end (or the next keystroke lands mid-number), so the field keeps its
            // own selection and follows Rust's text.
            let tracked = if look.on_change.is_some() { once(format!("{}Field", camel(&field.to_string()))) } else { String::new() };
            if look.on_change.is_some() {
                code.line(format!("var {tracked} by remember {{ mutableStateOf(TextFieldValue({value}, TextRange({value}.length))) }}"));
                code.line(format!("if ({tracked}.text != {value}) {tracked} = TextFieldValue({value}, TextRange({value}.length))"));
            }
            code.line("BasicTextField(");
            code.indent(|code| {
                if look.on_change.is_some() {
                    code.line(format!("value = {tracked},"));
                    code.line(format!("onValueChange = {{ {tracked} = it; store.model.{}(it.text){changed} }},", setter(field)));
                } else {
                    code.line(format!("value = {value},"));
                    code.line(format!("onValueChange = {{ store.model.{}(it) }},", setter(field)));
                }
                code.line(format!("singleLine = {},", !multiline));
                code.line(format!("textStyle = {text_style}.copy(color = {color}),"));
                code.line(format!("cursorBrush = SolidColor({color}),"));
                if !keyboard.is_empty() {
                    code.line(format!("keyboardOptions = KeyboardOptions({}),", keyboard.join(", ")));
                }
                if let Some(submit) = on_submit {
                    code.line(format!("keyboardActions = KeyboardActions(onDone = {{ {} }}),", action(submit)));
                }
                code.line(format!("modifier = {modifier},"));
                // The placeholder shows inside the field until something's typed.
                let placeholder_color = look.placeholder_color.as_ref().map_or("MaterialTheme.colorScheme.onSurfaceVariant".into(), paint);
                code.lambda("decorationBox = { inner ->", "", |code| {
                    let align = if multiline { "TopStart" } else { "CenterStart" };
                    code.block(format!("Box(Modifier{}, contentAlignment = Alignment.{align})", padding(&style.padding)), "", |code| {
                        code.line(format!("if ({value}.isEmpty()) Text({}, style = {text_style}, color = {placeholder_color})", words(placeholder)));
                        code.line("inner()");
                    });
                });
            });
            code.line(")");
        }
        Element::TextField { field, placeholder, on_submit, look: None } => {
            code.line("OutlinedTextField(");
            code.indent(|code| {
                code.line(format!("value = store.{},", camel(&field.to_string())));
                code.line(format!("onValueChange = {{ store.model.{}(it) }},", setter(field)));
                code.line(format!("placeholder = {{ Text({}) }},", words(placeholder)));
                code.line("singleLine = true,");
                if let Some(submit) = on_submit {
                    code.line("keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),");
                    code.line(format!("keyboardActions = KeyboardActions(onDone = {{ {} }}),", action(submit)));
                }
                code.line(format!("modifier = {}{},", base(parent, style, ".fillMaxWidth()"), around(style)));
            });
            code.line(")");
        }
        Element::Button { title, action: on_tap, style: button_style, label } => {
            let (button, colors) = match button_style {
                ButtonStyle::Prominent => ("Button", None),
                ButtonStyle::Plain => ("TextButton", None),
                ButtonStyle::Destructive => {
                    ("TextButton", Some("ButtonDefaults.textButtonColors(contentColor = MaterialTheme.colorScheme.error)"))
                }
            };
            code.line(format!("{button}("));
            code.indent(|code| {
                code.line(format!("onClick = {{ {} }},", action(on_tap)));
                if let Some(colors) = colors {
                    code.line(format!("colors = {colors},"));
                }
                let modifier = format!("{}{}", base(parent, style, ""), around(style));
                if modifier != "Modifier" {
                    code.line(format!("modifier = {modifier},"));
                }
            });
            code.block(")", "", |code| {
                if let Some(label) = label {
                    // The label replaces the title for TalkBack ("✕" reads badly). It goes on
                    // the content, inside the button's merged node: on the Button's own
                    // modifier it lands on a separate node TalkBack doesn't focus.
                    code.line(format!(
                        "Text({}, modifier = Modifier.clearAndSetSemantics {{ contentDescription = {} }})",
                        words(title),
                        words(label)
                    ));
                } else {
                    code.line(format!("Text({})", words(title)));
                }
            });
        }
        Element::Toggle { title, field } => {
            let value = format!("store.{}", camel(&field.to_string()));
            // The whole row toggles, and TalkBack reads it as one switch.
            code.line("Row(");
            code.indent(|code| {
                code.line(format!(
                    "modifier = {}{}.toggleable(value = {value}, role = Role.Switch, onValueChange = {{ store.model.{}(it) }}),",
                    base(parent, style, ".fillMaxWidth()"),
                    around(style),
                    setter(field)
                ));
                code.line("verticalAlignment = Alignment.CenterVertically,");
            });
            code.block(")", "", |code| {
                code.line(format!("Text({}, modifier = Modifier.weight(1f))", words(title)));
                code.line(format!("Switch(checked = {value}, onCheckedChange = null)"));
            });
        }
        Element::Scroll { gap, center, scrolled, children } => {
            let mut modifier = scrolling(parent);
            modifier.push_str(&around(style));
            // At the bottom of the screen: the keyboard shrinks the scroll (so a focused field
            // scrolls into view above it), and inside, the end of the content clears the
            // navigation bar (the content runs on under it). Compose doesn't clip a node's
            // reported bounds to the scroll, so a scroll that ended above the bar would report a
            // field cut off by it as on screen, and a test's tap would land under the scroll.
            let clears = SCROLL_CLEARS_BAR.with(|c| c.get());
            if clears {
                modifier.push_str(".imePadding()");
            }
            match scrolled {
                // The bool field follows the scroll: true past 10 px.
                Some(field) => {
                    let state = once(format!("{}Scroll", camel(&field.to_string())));
                    code.line(format!("val {state} = rememberScrollState()"));
                    code.line(format!(
                        "LaunchedEffect({state}) {{ androidx.compose.runtime.snapshotFlow {{ {state}.value > 10 }}.collect {{ store.model.{}(it) }} }}",
                        setter(field)
                    ));
                    modifier.push_str(&format!(".verticalScroll({state})"));
                }
                None => modifier.push_str(".verticalScroll(rememberScrollState())"),
            }
            if clears {
                modifier.push_str(".windowInsetsPadding(WindowInsets.navigationBars.only(WindowInsetsSides.Bottom))");
            }
            modifier.push_str(&padding(&style.padding));
            code.line("Column(");
            code.indent(|code| {
                code.line(format!("modifier = {modifier},"));
                code.line(format!("verticalArrangement = Arrangement.spacedBy({}),", dp(gap)));
                if *center {
                    code.line("horizontalAlignment = Alignment.CenterHorizontally,");
                }
            });
            code.block(")", "", |code| {
                within("ColumnScope", || children.iter().for_each(|child| self::element(code, child, Parent::Column)));
            });
        }
        Element::List { field, item, index, header, header_gap, on_select, key, children } => {
            let modifier = format!("{}{}", scrolling(parent), around(style));
            let index = index.as_ref().map_or(if on_select.is_some() { "rowIndex" } else { "_" }.to_string(), local);
            let item = local(item);
            let select = on_select.as_ref().map(|action| {
                format!(".clickable {{ store.model.{}({index}.toUInt()) }}", camel(&action.to_string()))
            });
            // The last row clears the navigation bar (when nothing's below the list).
            let side = |side: &Option<Num>| side.as_ref().map_or("0.dp".to_string(), dp);
            let (start, top, end, bottom) = (side(&style.padding.start), side(&style.padding.top), side(&style.padding.end), side(&style.padding.bottom));
            let clears = SCROLL_CLEARS_BAR.with(|c| c.get());
            let modifier = if clears { format!("{modifier}.imePadding()") } else { modifier };
            let content = if clears {
                format!(
                    ", contentPadding = PaddingValues(start = {start}, top = {top}, end = {end}, bottom = {bottom} + WindowInsets.navigationBars.only(WindowInsetsSides.Bottom).asPaddingValues().calculateBottomPadding())"
                )
            } else {
                format!(", contentPadding = PaddingValues(start = {start}, top = {top}, end = {end}, bottom = {bottom})")
            };
            code.block(format!("LazyColumn(modifier = {modifier}{content})"), "", |code| {
                if !header.is_empty() {
                    // The header is the list's first item, so it scrolls with the rows.
                    code.block("item", "", |code| {
                        code.line("Column(");
                        code.indent(|code| {
                            code.line("modifier = Modifier.fillMaxWidth().padding(bottom = 8.dp),");
                            code.line(format!("verticalArrangement = Arrangement.spacedBy({}),", dp(header_gap)));
                        });
                        code.block(")", "", |code| {
                            within("ColumnScope", || header.iter().for_each(|child| self::element(code, child, Parent::Column)));
                        });
                    });
                }
                let key = key.as_ref().map_or(String::new(), |key| format!(", key = {{ _, {item} -> {item}.{} }}", camel(&key.to_string())));
                code.lambda(format!("itemsIndexed(store.{}{key}) {{ {index}, {item} ->", camel(&field.to_string())), "", |code| {
                    code.line("Row(");
                    code.indent(|code| {
                        code.line(format!("modifier = Modifier.fillMaxWidth(){}.padding(vertical = 4.dp),", select.clone().unwrap_or_default()));
                        code.line("horizontalArrangement = Arrangement.spacedBy(8.dp),");
                        code.line("verticalAlignment = Alignment.CenterVertically,");
                    });
                    code.block(")", "", |code| {
                        in_row(field, &item, &index, || within("RowScope", || children.iter().for_each(|child| self::element(code, child, Parent::Row))));
                    });
                });
            });
        }
        Element::Native { name, args } => {
            // The app's own @Composable (its crate's android/kotlin/, in the screens' package):
            // each argument by name, and the modifier the element's place gives it.
            code.line(format!("{name}("));
            code.indent(|code| {
                for (param, arg) in args {
                    let param = camel(&param.to_string());
                    match arg {
                        NativeArg::Value(bound) => code.line(format!("{param} = {},", value(bound))),
                        NativeArg::Bind(field, _) => {
                            code.line(format!("{param} = store.{},", camel(&field.to_string())));
                            let mut change = param.clone();
                            change[..1].make_ascii_uppercase();
                            code.line(format!("on{change}Change = {{ store.model.{}(it) }},", setter(field)));
                        }
                        NativeArg::Action(on) => code.line(format!("{param} = {{ {} }},", action(on))),
                        NativeArg::Str(text) => code.line(format!("{param} = {},", kotlin_str(text))),
                        NativeArg::Number(n) => code.line(format!("{param} = {}{},", num(*n), if n.fract() == 0.0 { ".0" } else { "" })),
                    }
                }
                code.line(format!("modifier = {}{},", base(parent, style, ".fillMaxWidth()"), around(style)));
            });
            code.line(")");
        }
        Element::Canvas { index, label, value } => {
            code.line("TwinCanvas(");
            code.indent(|code| {
                code.line(format!("target = store.canvas{index},"));
                code.line(format!("gate = store.canvas{index}Gate,"));
                code.line(format!(
                    "modifier = {}{}.semantics {{",
                    base(parent, style, ".fillMaxWidth()"),
                    boxed(style)
                ));
                code.indent(|code| {
                    code.line(format!("contentDescription = {}", kotlin_str(label)));
                    if let Some(value) = value {
                        code.line(format!("stateDescription = {}", binding(value)));
                    }
                });
                code.line("},");
            });
            code.line(")");
        }
        Element::Image { asset, label, size, shape } => {
            let clip = match shape {
                crate::check::Shape::Square => String::new(),
                crate::check::Shape::Rounded => ".clip(RoundedCornerShape(12.dp))".into(),
                crate::check::Shape::Circle => ".clip(CircleShape)".into(),
            };
            code.line("Image(");
            code.indent(|code| {
                // The app's R: the screens are in the app's package.
                code.line(format!("painter = painterResource(R.drawable.{}),", asset.resource));
                code.line(format!("contentDescription = {},", label.as_ref().map_or("null".into(), words)));
                code.line(format!("modifier = {}{}.size({}){clip},", base(parent, style, ""), leaf(style), dp(size)));
                code.line("contentScale = ContentScale.Crop,");
            });
            code.line(")");
        }
        Element::Photo { source, label, size, shape } => {
            let clip = match shape {
                crate::check::Shape::Square => ".clipToBounds()".to_string(),
                crate::check::Shape::Rounded => ".clip(RoundedCornerShape(12.dp))".into(),
                crate::check::Shape::Circle => ".clip(CircleShape)".into(),
            };
            code.line("TwinPhoto(");
            code.indent(|code| {
                code.line(format!("path = {},", binding(source)));
                code.line(format!("contentDescription = {},", label.as_ref().map_or("null".into(), words)));
                code.line(format!("modifier = {}{}.size({}){clip},", base(parent, style, ""), leaf(style), dp(size)));
            });
            code.line(")");
        }
        Element::Gap(size) => {
            let tag = around(style);
            match parent {
                Parent::Row | Parent::Flow => code.line(format!("Spacer(Modifier.width({}){tag})", dp(size))),
                _ => code.line(format!("Spacer(Modifier.height({}){tag})", dp(size))),
            }
        }
        Element::Divider { color, thickness } => {
            let color = color.as_ref().map_or("DividerDefaults.color".into(), paint);
            let (t, tag) = (dp(thickness), around(style));
            match parent {
                Parent::Row | Parent::Flow => code.line(format!("VerticalDivider(Modifier{tag}, thickness = {t}, color = {color})")),
                _ => code.line(format!("HorizontalDivider(Modifier{tag}, thickness = {t}, color = {color})")),
            }
        }
        Element::Spacer => {
            let tag = around(style);
            match parent {
                Parent::Root => code.line(format!("Spacer(modifier{tag})")),
                Parent::Column | Parent::Row => code.line(format!("Spacer(Modifier.weight(1f){tag})")),
                // Nothing there shares its space out.
                Parent::Box | Parent::Flow => code.line(format!("Spacer(Modifier{tag})")),
            }
        }
    }
}

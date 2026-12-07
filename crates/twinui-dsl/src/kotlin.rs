//! Jetpack Compose for a screen: a store backed by snapshot state that mirrors the Rust model,
//! and the composable. Compiled into the app next to the UniFFI Kotlin bindings.

use crate::check::{ActionRef, Arg, AsNum, Binding, ButtonStyle, Chosen, Color, Control, Edges, NativeArg, Options, Pick, Num, PLATFORM_ACCENT, PLATFORM_EDGE, PLATFORM_SURFACE, ParamKind, Run, Screen, BoxAlign, Test, TextSource, TextStyle, ValueType, Weight, param_name, Picture, Stand};
use crate::lower::{self, Axis, Branch, Fill, Ink, Kind, Lowered, Moved, Node, Parent, Piece, Place, Style};
use crate::text::{Code, camel, kotlin_str, local, num, pascal, reindent, state, test, value};

/// Where the generated Kotlin lives and what it links to.
pub struct KotlinOptions {
    /// The package of the generated screens.
    pub package: String,
    /// The package of the UniFFI Kotlin bindings (uniffi.toml's `package_name`).
    pub bindings_package: String,
    /// The Rust library's name, for `System.loadLibrary` (`notes_core` for libnotes_core.so).
    pub library: String,
}

/// A screen's composable as it's written.
struct Emitter<'a> {
    lowered: &'a Lowered<'a>,
    /// What's been moved into composables of their own.
    moved: Moved,
    /// The names [`once`] has given.
    locals: Vec<String>,
    /// What's written so far into the function being written weighs ([`Node::weight`]).
    weight: usize,
    /// The component's function being written, if it's one: a run cut out of it takes its
    /// parameters.
    function: Option<usize>,
    /// Each composable written, and what it weighs.
    weights: Vec<(String, usize)>,
}

/// What `write` writes, weighed apart from the function around it: it's a lambda Compose
/// compiles into a method of its own (a Dialog's content, a lazy list's items, a slot).
fn apart<T>(e: &mut Emitter, write: impl FnOnce(&mut Emitter) -> T) -> T {
    let outer = std::mem::take(&mut e.weight);
    let out = write(e);
    e.weight = outer + lower::PART_CALL;
    out
}

/// A local's name, once in a screen: two fields on one binding each have theirs.
fn once(e: &mut Emitter, name: String) -> String {
    let mut unique = name.clone();
    let mut n = 1;
    while e.locals.contains(&unique) {
        n += 1;
        unique = format!("{name}{n}");
    }
    e.locals.push(unique.clone());
    unique
}

/// The receiver a layout gives its content (`ColumnScope`…), if any: a piece is an extension of
/// it, so `Modifier.weight` still works there.
fn scope(parent: Parent) -> Option<&'static str> {
    match parent {
        Parent::Root => None,
        Parent::Column => Some("ColumnScope"),
        Parent::Row => Some("RowScope"),
        Parent::Box => Some("BoxScope"),
        Parent::Flow => Some("FlowRowScope"),
    }
}

/// A use of a component with children: a call to its composable, written once per screen for
/// each key and parent (`private fun ColumnScope.ProfileSection(store, …, content)`). The children
/// go in content lambdas, written where the use is, so they read its rows.
fn component(e: &mut Emitter, code: &mut Code, index: usize, args: &[Arg], children: &[Vec<Node>]) {
    let lowered = e.lowered;
    let function = &lowered.functions[index];
    let parent = function.parent;
    let name = match e.moved.function(index) {
        Some(name) => name,
        None => {
            let screen = lowered.screen.name.to_string();
            let component = &function.component;
            let name = e.moved.name(&screen, component);
            // The body, inline (a piece moved out would need the parameters), but for runs,
            // which take them.
            let mut body = code.nested();
            let outer = std::mem::replace(&mut e.function, Some(index));
            let weight = apart(e, |e| {
                element(e, &mut body, &function.body);
                e.weight
            });
            e.function = outer;
            e.weights.push((name.clone(), weight));
            let mut f = Code::default();
            f.line(format!("/** The `{component}` component, as {screen}Screen uses it. */"));
            f.line("@OptIn(ExperimentalLayoutApi::class, ExperimentalComposeUiApi::class)");
            f.line("@Composable");
            let receiver = scope(parent).map_or(String::new(), |scope| format!("{scope}."));
            f.line(format!("private fun {receiver}{name}("));
            f.indent(|f| {
                f.line(format!("store: {screen}Store,"));
                if parent == Parent::Root {
                    f.line("modifier: Modifier,");
                }
                for (param, kind) in &function.params {
                    f.line(format!("{}: {},", camel(&param.to_string()), param_type(*kind)));
                }
                for (slot, parent) in &function.slots {
                    f.line(format!("{slot}: @Composable {}() -> Unit,", scope(*parent).map_or(String::new(), |s| format!("{s}."))));
                }
            });
            f.line(") {");
            f.raw(&reindent(&body.finish(), code.depth(), 1));
            f.line("}");
            e.moved.add_function(index, name.clone(), f.finish());
            name
        }
    };
    code.line(format!("{name}("));
    code.indent(|code| {
        code.line("store = store,");
        if parent == Parent::Root {
            code.line("modifier = modifier,");
        }
        for ((param, _), arg) in function.params.iter().zip(args) {
            let value = match arg {
                Arg::Text(source) => words(source),
                Arg::Action(on) => format!("{{ {} }}", action(on)),
                Arg::Bool { condition, field } => test(&Test { condition: condition.clone(), field: field.clone(), negated: false }),
                Arg::Icon { material, .. } => format!("Icons.{material}"),
            };
            code.line(format!("{} = {value},", camel(&param.to_string())));
        }
        for ((slot, _), children) in function.slots.iter().zip(children) {
            code.lambda(format!("{slot} = {{"), ",", |code| apart(e, |e| each(e, code, children)));
        }
    });
    code.line(")");
}

/// Emits a piece of view in place, or, if it's big (see [`lower::SPLIT_LINES`]), as a call to a
/// private composable of its own, passed the row locals it reads. At the root it stays (it uses
/// the screen's `modifier`).
fn piece(e: &mut Emitter, code: &mut Code, parent: Parent, piece: &Piece, emit: impl FnOnce(&mut Emitter, &mut Code)) {
    if parent == Parent::Root || !piece.movable {
        return emit(e, code);
    }
    let mut body = code.nested();
    let outer = std::mem::take(&mut e.weight);
    emit(e, &mut body);
    let weight = std::mem::replace(&mut e.weight, outer);
    if !e.lowered.splits(body.line_count()) {
        e.weight += weight;
        code.raw(&body.finish());
        return;
    }
    e.weight += lower::PART_CALL;
    let name = move_out(e, code, parent, piece, &body.finish());
    e.weights.push((name, weight));
}

/// `body`, written at `code`'s depth, moved into a private composable of its own (an extension
/// of `parent`'s scope), and a call to it in its place. In a component's function it takes the
/// function's parameters too. Its name.
fn move_out(e: &mut Emitter, code: &mut Code, parent: Parent, piece: &Piece, body: &str) -> String {
    let screen = e.lowered.screen.name.to_string();
    let name = e.moved.part(&screen);
    let receiver = scope(parent).map_or(String::new(), |scope| format!("{scope}."));
    let mut params: Vec<(String, String)> = Vec::new();
    if let Some(function) = e.function.map(|f| &e.lowered.functions[f]) {
        for (param, kind) in &function.params {
            params.push((camel(&param.to_string()), param_type(*kind).to_string()));
        }
        for (slot, parent) in &function.slots {
            params.push((slot.clone(), format!("@Composable {}() -> Unit", scope(*parent).map_or(String::new(), |s| format!("{s}.")))));
        }
    }
    params.extend(piece.reads.iter().map(|local| (local.name.clone(), local.ty.name().to_string())));
    let declared: String = params.iter().map(|(name, ty)| format!(", {name}: {ty}")).collect();
    let mut f = Code::default();
    f.line(format!("/** {screen}Screen's {}. */", piece.what));
    f.line("@OptIn(ExperimentalLayoutApi::class, ExperimentalComposeUiApi::class)");
    f.line("@Composable");
    f.line(format!("private fun {receiver}{name}(store: {screen}Store{declared}) {{"));
    f.raw(&reindent(body, code.depth(), 1));
    f.line("}");
    e.moved.sources.push(f.finish());
    let args: String = params.iter().map(|(name, _)| format!(", {name}")).collect();
    code.line(format!("{name}(store{args})"));
    name
}

/// A component parameter's Kotlin type.
fn param_type(kind: ParamKind) -> &'static str {
    match kind {
        ParamKind::Text | ParamKind::Id => "String",
        ParamKind::Action => "() -> Unit",
        ParamKind::Bool => "Boolean",
        ParamKind::Icon => "androidx.compose.ui.graphics.vector.ImageVector",
    }
}

const IMPORTS: &[&str] = &[
    "androidx.compose.foundation.Image",
    "androidx.compose.material.icons.Icons",
    "androidx.compose.material.icons.automirrored.filled.*",
    "androidx.compose.material.icons.filled.*",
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
    "androidx.compose.ui.semantics.CustomAccessibilityAction",
    "androidx.compose.ui.semantics.customActions",
    "androidx.compose.ui.semantics.heading",
    "androidx.compose.ui.semantics.semantics",
    "androidx.compose.ui.semantics.stateDescription",
    "androidx.compose.ui.text.input.ImeAction",
    "androidx.compose.ui.unit.dp",
    "androidx.compose.ui.unit.sp",
    "dev.twinui.runtime.TwinCanvas",
    "dev.twinui.runtime.TwinFrameGate",
    "dev.twinui.runtime.TwinIcon",
    "dev.twinui.runtime.TwinMain",
    "dev.twinui.runtime.TwinNative",
    "dev.twinui.runtime.TwinPhoto",
    "dev.twinui.runtime.TwinReorderable",
    "dev.twinui.runtime.TwinScreenLifecycle",
    "dev.twinui.runtime.TwinSurfaceTarget",
];

pub fn emit(screen: &Screen, options: &KotlinOptions) -> String {
    print(&lower::lower(screen), options)
}

/// A lowered screen as Compose.
pub fn print(lowered: &Lowered, options: &KotlinOptions) -> String {
    print_weighed(lowered, options).0
}

/// [`print`], and what each composable written weighs ([`Node::weight`]): the screen's, each
/// piece's and run's, each component's function's.
pub fn print_weighed(lowered: &Lowered, options: &KotlinOptions) -> (String, Vec<(String, usize)>) {
    let screen = lowered.screen;
    let name = screen.name.to_string();
    // What's in UniFFI's bindings goes by its name there; the store and the screen are ours.
    let model = pascal(&format!("{name}Model"));
    let observer = pascal(&format!("{name}Observer"));
    let store = format!("{name}Store");
    let mut emitter = Emitter { lowered, moved: Moved::default(), locals: vec![], weight: 0, function: None, weights: vec![] };
    let mut code = Code::default();
    code.line(format!("// Generated by twinui-gen from the `screen!` for {name}. Do not edit."));
    code.line("@file:Suppress(\"ktlint\", \"unused\", \"RedundantVisibilityModifier\")");
    code.line("");
    code.line(format!("package {}", options.package));
    code.line("");
    for import in IMPORTS {
        code.line(format!("import {import}"));
    }
    // Only an app that shows pictures from the web has the loader.
    if screen.uses_url_images() {
        code.line("import dev.twinui.runtime.TwinRemoteImage");
        code.line("import dev.twinui.runtime.TwinStand");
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
            if lower::is_list_field(screen, value) {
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
            for (value, _) in values.iter().filter(|(v, _)| lower::is_list_field(screen, v)) {
                code.line(format!("apply{}()", crate::text::pascal(value)));
            }
            code.line("model.observe(this)");
        });
        for (value, _) in values.iter().filter(|(v, _)| lower::is_list_field(screen, v)) {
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
                            if lower::is_list_field(screen, value) {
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
        if let Some(tabs) = &screen.tabs {
            tab_bar(code, &name, tabs);
            return;
        }
        // Edge to edge: the host pads the top and sides. Scrolling content runs on under the
        // navigation bar and pads its end above it; a screen that doesn't scroll pads its bottom.
        if !lowered.bottom_scroll {
            code.line("@Suppress(\"NAME_SHADOWING\")");
            code.line("val modifier = modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom))");
        }
        element(&mut emitter, code, &lowered.root);
    });
    emitter.weights.push((format!("{name}Screen"), emitter.weight));
    for function in emitter.moved.sources {
        code.line("");
        code.raw(&function);
    }
    (code.finish(), emitter.weights)
}

/// The @Composable each `Native("Name", …)` in the screen calls, as a stub to start from:
/// (name, Kotlin).
pub fn native_stubs(screen: &Screen) -> Vec<(String, String)> {
    let mut stubs = Vec::new();
    for (name, args) in lower::natives(screen) {
        let mut params = Vec::new();
        for (param, arg) in &args {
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
    }
    stubs
}

fn kotlin_type(ty: ValueType, screen: &Screen) -> String {
    match ty {
        ValueType::String => "String".into(),
        ValueType::OptString => "String?".into(),
        ValueType::Bool => "Boolean".into(),
        ValueType::Int => "Int".into(),
        ValueType::Double => "Double".into(),
        ValueType::UInt => "UInt".into(),
        ValueType::Long => "Long".into(),
        ValueType::Date | ValueType::Time => "Int".into(),
        ValueType::StringList => "List<String>".into(),
        ValueType::RecordList(record) => format!("List<{}>", pascal(&screen.records[record].name.to_string())),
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

/// A Text's words, upper-cased if it says so.
fn shown(source: &TextSource, upper: bool) -> String {
    match (source, upper) {
        (TextSource::Literal(text), true) => kotlin_str(&text.to_uppercase()),
        (source, true) => format!("{}.uppercase()", words(source)),
        (source, false) => words(source),
    }
}

fn font_weight(weight: &Chosen<Weight>) -> String {
    chosen(weight, &|w| {
        let w = match w {
            Weight::Regular => "Normal",
            Weight::Medium => "Medium",
            Weight::Semibold => "SemiBold",
            Weight::Bold => "Bold",
        };
        format!("FontWeight.{w}")
    }, &|s| s)
}

/// A Text's runs, appended to an AnnotatedString's builder: each Span with its own SpanStyle.
fn spans(code: &mut Code, runs: &[Run], upper: bool) {
    for run in runs {
        match run {
            Run::Span { source, color, background, weight, italic, strike } => {
                let mut look = Vec::new();
                look.extend(color.iter().map(|c| format!("color = {}", paint(c))));
                look.extend(background.iter().map(|c| format!("background = {}", paint(c))));
                look.extend(weight.iter().map(|w| format!("fontWeight = {}", font_weight(w))));
                if *italic {
                    look.push("fontStyle = FontStyle.Italic".into());
                }
                if *strike {
                    look.push("textDecoration = TextDecoration.LineThrough".into());
                }
                if look.is_empty() {
                    code.line(format!("append({})", shown(source, upper)));
                } else {
                    code.line(format!("pushStyle(androidx.compose.ui.text.SpanStyle({}))", look.join(", ")));
                    code.line(format!("append({})", shown(source, upper)));
                    code.line("pop()");
                }
            }
            Run::If { test: t, then, otherwise } => {
                code.line(format!("if ({}) {{", test(t)));
                code.indent(|code| spans(code, then, upper));
                if !otherwise.is_empty() {
                    code.line("} else {");
                    code.indent(|code| spans(code, otherwise, upper));
                }
                code.line("}");
            }
            Run::For { field, item, index, runs } => {
                let index = index.as_ref().filter(|index| lower::run_reads(runs).contains(&local(index)));
                let lambda = match index {
                    Some(index) => format!("forEachIndexed {{ {}, {} ->", local(index), local(item)),
                    None => format!("forEach {{ {} ->", local(item)),
                };
                code.lambda(format!("store.{}.{lambda}", camel(&field.to_string())), "", |code| spans(code, runs, upper));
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
        ActionRef::WithIndex(name, arg) => format!("store.model.{}({}.toUInt())", camel(&name.to_string()), local(arg)),
    }
}

fn setter(field: &syn::Ident) -> String {
    camel(&format!("set_{field}"))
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
/// outermost, so outside in): margin, size, test ID, shadow, opacity, clip, background, border,
/// and the tap, which takes the whole box. The ID is inside the margin, so a test's bounds are the
/// box's. The shadow is outside the opacity: below 1, `alpha` draws offscreen in a layer the size
/// of the box, which cut off the shadow under it. The one place the shared attributes turn into
/// Compose (decision D9a).
fn around(style: &Style) -> String {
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
    if let Some(shadow) = &style.shadow {
        match &shape {
            Some(shape) => out.push_str(&format!(".shadow({}, {shape})", dp(shadow))),
            None => out.push_str(&format!(".shadow({})", dp(shadow))),
        }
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
    if let Some(shape) = &shape {
        out.push_str(&format!(".clip({shape})"));
    }
    if let Some(background) = &style.background {
        out.push_str(&format!(".background({})", paint(background)));
    }
    if let Some((progress, color)) = &style.progress {
        out.push_str(&format!(".then(dev.twinui.runtime.TwinDraw.sweep({}.toFloat(), {}))", state(progress), paint(color)));
    }
    if let Some(edge) = &style.edge {
        let shape = shape.clone().unwrap_or("androidx.compose.ui.graphics.RectangleShape".into());
        if edge.dashed {
            out.push_str(&format!(".then(dev.twinui.runtime.TwinDraw.dashedBorder({}, {}, {shape}))", dp(&edge.width), paint(&edge.color)));
        } else {
            out.push_str(&format!(".border({}, {}, {shape})", dp(&edge.width), paint(&edge.color)));
        }
    }
    if let Some(on_tap) = &style.action {
        // Clickable merges the content: TalkBack reads it as one button (or, checked, one
        // checkbox, which a toggleable is).
        let enabled = style.enabled.as_ref().map_or(String::new(), |e| format!("enabled = {}, ", state(e)));
        match &style.checked {
            Some(checked) => out.push_str(&format!(".toggleable(value = {}, {enabled}role = Role.Checkbox) {{ {} }}", test(checked), action(on_tap))),
            None => out.push_str(&format!(".clickable({enabled}role = Role.Button) {{ {} }}", action(on_tap))),
        }
    }
    let mut read = Vec::new();
    if let Some(label) = &style.label {
        read.push(format!("contentDescription = {}", words(label)));
    }
    if let Some(value) = &style.value {
        read.push(format!("stateDescription = {}", words(value)));
    }
    if !style.actions.is_empty() {
        let named: Vec<String> = style.actions.iter().map(|(name, on)| format!("CustomAccessibilityAction({}) {{ {}; true }}", words(name), action(on))).collect();
        read.push(format!("customActions = listOf({})", named.join(", ")));
    }
    if style.heading {
        read.push("heading()".to_string());
    }
    if !read.is_empty() {
        // A label is one description for the whole of it (and UI tests find it there). After
        // the clickable: a node's semantics are gathered from the end of the chain, and a clear
        // drops what came after it, which here would be the click action.
        // Without one, its children's words are its own, as a Text's are, so a heading reads them.
        let clear = if style.label.is_some() { "clearAndSetSemantics" } else { "semantics(mergeDescendants = true)" };
        out.push_str(&format!(".{clear} {{ {} }}", read.join("; ")));
    }
    out
}

/// The whole box model: [`around`] and the padding.
fn boxed(style: &Style) -> String {
    format!("{}{}", around(style), padding(&style.padding))
}

/// [`boxed`] for a leaf, its content placed `at` in a box bigger than it: a Text in a fixed box
/// ([`Style::fixed_at`]), an Icon or a picture in that or what it fills ([`Node::sized_at`]).
fn leaf(style: &Style, at: Option<Place>) -> String {
    let wrap = match at {
        Some(Place::Center) => ".wrapContentSize()",
        Some(Place::TopStart) => ".wrapContentSize(Alignment.TopStart)",
        None => "",
    };
    format!("{}{wrap}", boxed(style))
}

/// [`Fill`] as modifiers.
fn filling(fill: Fill) -> &'static str {
    match fill {
        Fill::Natural => "",
        Fill::Width => ".fillMaxWidth()",
        Fill::Share => ".weight(1f)",
        Fill::Rest => ".fillMaxWidth().weight(1f)",
        Fill::All => ".fillMaxSize()",
    }
}

/// The modifier an element starts from: the screen's own at the root, and what it takes there.
/// The host gives the root the whole screen as the least it takes, so one of its natural size
/// lets go of that, at the top and the start.
fn base(node: &Node) -> String {
    match (node.parent, node.fill) {
        (Parent::Root, Fill::Natural) => "modifier.wrapContentSize(Alignment.TopStart)".into(),
        (Parent::Root, fill) => format!("modifier{}", filling(fill)),
        (_, fill) => format!("Modifier{}", filling(fill)),
    }
}

/// Elements in order, in what holds them. If they'd weigh too much there, even with their big
/// pieces moved out, they're cut into runs, each a composable of its own (see
/// [`lower::PART_BUDGET`]).
fn each(e: &mut Emitter, code: &mut Code, nodes: &[Node]) {
    each_within(e, code, nodes, e.lowered.budget);
}

/// [`each`], cut into runs of at most `budget`.
fn each_within(e: &mut Emitter, code: &mut Code, nodes: &[Node], budget: usize) {
    let mut written = Vec::new();
    for node in nodes {
        let mut each = code.nested();
        let outer = std::mem::take(&mut e.weight);
        element(e, &mut each, node);
        written.push((each.finish(), std::mem::replace(&mut e.weight, outer)));
    }
    let weights: Vec<usize> = written.iter().map(|(_, weight)| *weight).collect();
    let runs = lower::runs(&weights, budget);
    if runs.is_empty() {
        for (each, weight) in written {
            e.weight += weight;
            code.raw(&each);
        }
        return;
    }
    for run in runs {
        let weight: usize = weights[run.clone()].iter().sum();
        let body: String = written[run.clone()].iter().map(|(each, _)| each.as_str()).collect();
        // A run that's only a call already stays one.
        if weight <= lower::PART_CALL {
            e.weight += weight;
            code.raw(&body);
            continue;
        }
        e.weight += lower::PART_CALL;
        let name = move_out(e, code, nodes[run.start].parent, &Piece::run(&nodes[run]), &body);
        e.weights.push((name, weight));
    }
}

fn element(e: &mut Emitter, code: &mut Code, node: &Node) {
    // The box model goes into the element's own modifier chain (a wrapping Box would change its
    // layout in a Row).
    piece(e, code, node.parent, &node.piece, |e, code| {
        e.weight += node.weight();
        styled(e, code, node)
    });
}

fn styled(e: &mut Emitter, code: &mut Code, node: &Node) {
    let (parent, style) = (node.parent, &node.style);
    match &node.kind {
        Kind::Use { function, args, slots, .. } => component(e, code, *function, args, slots),
        Kind::Slot(slot) => code.line(format!("{slot}()")),
        Kind::For { field, item, index, reorder: Some(reorder), children } => {
            // Long-press and drag a row; each row's elements stack in a column of their own.
            let moved = format!("store.model.{}(from.toUInt(), to.toUInt())", camel(&reorder.to_string()));
            code.lambda(format!("TwinReorderable(store.{}, onMove = {{ from, to -> {moved} }}) {{ {index}, {item} ->", camel(&field.to_string())), "", |code| {
                code.lambda("Column(Modifier.fillMaxWidth()) {", "", |code| {
                    apart(e, |e| each(e, code, children));
                });
            });
        }
        Kind::For { field, item, index, reorder: None, children } => {
            let lambda = if index == "_" { format!("forEach {{ {item} ->") } else { format!("forEachIndexed {{ {index}, {item} ->") };
            code.lambda(format!("store.{}.{lambda}", camel(&field.to_string())), "", |code| {
                each(e, code, children);
            });
        }
        Kind::Icon { symbol, bound, size, color, label } => {
            // Material's Icon, with one bitmap per vector and size (TwinIcon.kt).
            code.line("TwinIcon(");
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
                code.line(format!("modifier = {}{}.size({}),", base(node), leaf(style, node.sized_at()), dp(size)));
            });
            code.line(")");
        }
        Kind::If { test: t, then, otherwise } => {
            // Each branch is a piece: a big one is a composable of its own. Two branches share
            // the budget, so the `if` weighs no more than a run.
            let budget = if otherwise.nodes.is_empty() { e.lowered.budget } else { e.lowered.budget / 2 };
            let mut branch = |code: &mut Code, branch: &Branch| {
                code.indent(|code| piece(e, code, parent, &branch.piece, |e, code| each_within(e, code, &branch.nodes, budget)));
            };
            code.line(format!("if ({}) {{", test(t)));
            branch(code, then);
            if !otherwise.nodes.is_empty() {
                code.line("} else {");
                branch(code, otherwise);
            }
            code.line("}");
        }
        Kind::Column { gap, center, children } => {
            code.line("Column(");
            code.indent(|code| {
                code.line(format!("modifier = {}{},", base(node), boxed(style)));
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
                each(e, code, children);
            });
        }
        Kind::Row { gap, center, top, rule, children, stacked } => {
            // A rule down the row stretches to the row's height (its tallest neighbour).
            let intrinsic = if *rule { ".height(IntrinsicSize.Min)" } else { "" };
            let row = |e: &mut Emitter, code: &mut Code, modifier: String| {
                code.line("Row(");
                code.indent(|code| {
                    code.line(format!("modifier = {modifier},"));
                    if *center {
                        code.line(format!("horizontalArrangement = Arrangement.spacedBy({}, Alignment.CenterHorizontally),", dp(gap)));
                    } else {
                        code.line(format!("horizontalArrangement = Arrangement.spacedBy({}),", dp(gap)));
                    }
                    code.line(if *top { "verticalAlignment = Alignment.Top," } else { "verticalAlignment = Alignment.CenterVertically," });
                });
                code.block(")", "", |code| {
                    each(e, code, children);
                });
            };
            match stacked {
                None => row(e, code, format!("{}{intrinsic}{}", base(node), boxed(style))),
                // `stacks: true`: the row at its natural width if that fits, else the children
                // in a column (TwinFitsOrStacks.kt).
                Some(stacked) => {
                    code.line("dev.twinui.runtime.TwinFitsOrStacks(");
                    code.indent(|code| {
                        code.line(format!("modifier = {}{},", base(node), boxed(style)));
                        code.lambda("row = {", ",", |code| row(e, code, format!("Modifier{intrinsic}")));
                        code.lambda("column = {", ",", |code| {
                            code.line("Column(");
                            code.indent(|code| {
                                code.line(format!("verticalArrangement = Arrangement.spacedBy({}),", dp(gap)));
                                if *center {
                                    code.line("horizontalAlignment = Alignment.CenterHorizontally,");
                                }
                            });
                            code.block(")", "", |code| each(e, code, stacked));
                        });
                    });
                    code.line(")");
                }
            }
        }
        Kind::Modal { shown, on_dismiss, max_width, margin, dismiss_outside, sheet: true, children, .. } => {
            let dismiss = on_dismiss.as_ref().map_or(String::new(), action);
            let width = max_width.as_ref().map_or(String::new(), |w| format!(", maxWidth = {}", dp(w)));
            let tag = around(style);
            code.block(format!("if ({})", state(shown)), "", |code| {
                // Material's ModalBottomSheet (TwinSheet.kt): a window of its own, dragged down
                // to dismiss.
                code.lambda(format!("dev.twinui.runtime.TwinSheet(onDismiss = {{ {dismiss} }}, dismissOutside = {dismiss_outside}{width}) {{"), "", |code| {
                    code.block(format!("Column(Modifier.fillMaxWidth(){}{tag}.semantics {{ testTagsAsResourceId = true }})", padding(margin)), "", |code| {
                        apart(e, |e| each(e, code, children));
                    });
                });
            });
        }
        Kind::Modal { shown, on_dismiss, scrim: Some(scrim), max_width, margin, dismiss_outside, children, .. } => {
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
                            apart(e, |e| each(e, code, children));
                        });
                    });
                });
            });
        }
        Kind::Modal { shown, on_dismiss, margin, max_width, dismiss_outside, children, .. } => {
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
                        apart(e, |e| each(e, code, children));
                    });
                });
            });
        }
        Kind::Progress { value, color, track } => {
            let shape = style.radius.as_ref().map_or("RoundedCornerShape(0.dp)".to_string(), |r| format!("RoundedCornerShape({})", dp(r)));
            let color = paint(color);
            let track = track.as_ref().map_or("MaterialTheme.colorScheme.surfaceVariant".into(), paint);
            let fraction = format!("{}.toFloat().coerceIn(0f, 1f)", state(value));
            code.block(format!("Box({}{}.background({track}))", base(node), boxed(style)), "", |code| {
                code.line(format!("Box(Modifier.fillMaxWidth({fraction}).fillMaxHeight().clip({shape}).background({color}))"));
            });
        }
        Kind::Flow { gap, children } => {
            code.line("FlowRow(");
            code.indent(|code| {
                code.line(format!("modifier = {}{},", base(node), boxed(style)));
                code.line(format!("horizontalArrangement = Arrangement.spacedBy({}),", dp(gap)));
                code.line(format!("verticalArrangement = Arrangement.spacedBy({}),", dp(gap)));
            });
            code.block(")", "", |code| apart(e, |e| each(e, code, children)));
        }
        Kind::Box { align, children } => {
            let align = match align {
                BoxAlign::Center => "Center",
                BoxAlign::TopStart => "TopStart",
                BoxAlign::TopEnd => "TopEnd",
                BoxAlign::BottomStart => "BottomStart",
                BoxAlign::BottomEnd => "BottomEnd",
            };
            code.line(format!("Box(modifier = {}{}, contentAlignment = Alignment.{align}) {{", base(node), boxed(style)));
            code.indent(|code| each(e, code, children));
            code.line("}");
        }
        Kind::Text { source, style: text_style, ink, options, runs } => {
            code.line("Text(");
            code.indent(|code| {
                if runs.is_empty() {
                    code.line(format!("text = {},", shown(source, options.upper)));
                } else {
                    // One paragraph: it wraps as one, and TalkBack reads it as one.
                    code.lambda("text = androidx.compose.ui.text.buildAnnotatedString {", ",", |code| spans(code, runs, options.upper));
                }
                match text_style {
                    TextStyle::Title => code.line("style = MaterialTheme.typography.headlineMedium,"),
                    TextStyle::Headline => code.line("style = MaterialTheme.typography.titleMedium,"),
                    TextStyle::Body => code.line("style = MaterialTheme.typography.bodyLarge,"),
                    TextStyle::Caption => code.line("style = MaterialTheme.typography.bodySmall,"),
                    TextStyle::Token(token) => code.line(format!("style = Tokens.{},", camel(token))),
                }
                match ink {
                    Ink::Named(color) => code.line(format!("color = {},", paint(color))),
                    Ink::Secondary => code.line("color = MaterialTheme.colorScheme.onSurfaceVariant,"),
                    Ink::Platform => {}
                }
                if let Some(weight) = &options.weight {
                    code.line(format!("fontWeight = {},", font_weight(weight)));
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
                let modifier = format!("{}{}", base(node), leaf(style, style.fixed_at()));
                if modifier != "Modifier" {
                    code.line(format!("modifier = {modifier},"));
                }
            });
            code.line(")");
        }
        Kind::TextField { field, placeholder, on_submit, look: Some(look) } => {
            let value = format!("store.{}", camel(&field.to_string()));
            let text_style = look.style.as_ref().map_or("LocalTextStyle.current".into(), |s| format!("Tokens.{}", camel(s)));
            let color = look.color.as_ref().map_or("MaterialTheme.colorScheme.onSurface".into(), paint);
            let multiline = look.multiline;
            // Its padding is inside the decoration box: all of it takes a tap, and clips nothing.
            let modifier = format!("{}{}", base(node), around(style));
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
            let tracked = if look.on_change.is_some() { once(e, format!("{}Field", camel(&field.to_string()))) } else { String::new() };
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
                    code.line(format!("keyboardActions = KeyboardActions(onDone = {{ {}; defaultKeyboardAction(ImeAction.Done) }}),", action(submit)));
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
        Kind::TextField { field, placeholder, on_submit, look: None } => {
            code.line("OutlinedTextField(");
            code.indent(|code| {
                code.line(format!("value = store.{},", camel(&field.to_string())));
                code.line(format!("onValueChange = {{ store.model.{}(it) }},", setter(field)));
                code.line(format!("placeholder = {{ Text({}) }},", words(placeholder)));
                code.line("singleLine = true,");
                if let Some(submit) = on_submit {
                    code.line("keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),");
                    // And then what Done does by default, as iOS's submit: the keyboard goes.
                    code.line(format!("keyboardActions = KeyboardActions(onDone = {{ {}; defaultKeyboardAction(ImeAction.Done) }}),", action(submit)));
                }
                code.line(format!("modifier = {}{},", base(node), around(style)));
            });
            code.line(")");
        }
        Kind::Button { title, action: on_tap, style: button_style, label } => {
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
                let modifier = format!("{}{}", base(node), around(style));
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
        Kind::Toggle { title, field } => {
            let value = format!("store.{}", camel(&field.to_string()));
            // The whole row toggles, and TalkBack reads it as one switch.
            code.line("Row(");
            code.indent(|code| {
                code.line(format!(
                    "modifier = {}{}.toggleable(value = {value}, role = Role.Switch, onValueChange = {{ store.model.{}(it) }}),",
                    base(node),
                    around(style),
                    setter(field)
                ));
                code.line("verticalAlignment = Alignment.CenterVertically,");
            });
            code.block(")", "", |code| {
                // A weighted label makes the Row as wide as it's offered: at its natural width the
                // switch sits after the words, as on iOS, and leaves a row's siblings their room.
                if node.fill == Fill::Natural {
                    code.line(format!("Text({})", words(title)));
                } else {
                    code.line(format!("Text({}, modifier = Modifier.weight(1f))", words(title)));
                }
                code.line(format!("Switch(checked = {value}, onCheckedChange = null)"));
            });
        }
        Kind::Input(input) => {
            // The runtime's control (TwinInputs.kt), named in full so a screen without one
            // imports nothing more.
            let value = format!("store.{}", camel(&input.field.to_string()));
            let set = format!("{{ store.model.{}(it) }}", setter(&input.field));
            let options = |options: &Options| match options {
                Options::Listed(listed) => format!("listOf({})", listed.iter().map(words).collect::<Vec<_>>().join(", ")),
                Options::Bound(name) => state(name),
            };
            let (control, mut args) = match &input.control {
                Control::Picker(listed) => ("TwinPicker", vec![format!("title = {}", words(&input.label)), format!("options = {}", options(listed)), format!("selected = {value}"), format!("onSelect = {set}")]),
                Control::Segmented(listed) => ("TwinSegmented", vec![format!("label = {}", words(&input.label)), format!("options = {}", options(listed)), format!("selected = {value}"), format!("onSelect = {set}")]),
                Control::Slider { min, max, step, value: read } => {
                    let double = |n: &Num| chosen(n, &|n| format!("{n:?}"), &|s| s);
                    let step = step.as_ref().map_or("null".into(), double);
                    let args = vec![format!("label = {}", words(&input.label)), format!("value = {value}"), format!("onChange = {set}"), format!("min = {}", double(min)), format!("max = {}", double(max)), format!("step = {step}"), format!("valueText = {}", words(read))];
                    ("TwinSlider", args)
                }
                Control::DatePicker(pick) => {
                    let (control, given) = match pick {
                        Pick::Date => ("TwinDatePicker", format!("days = {value}")),
                        Pick::Time => ("TwinTimePicker", format!("minutes = {value}")),
                        Pick::Moment { utc } => ("TwinMomentPicker", format!("ms = {value}, utc = {utc}")),
                    };
                    (control, vec![format!("title = {}", words(&input.label)), given, format!("onChange = {set}")])
                }
            };
            if let Some(enabled) = &input.enabled {
                args.push(format!("enabled = {}", state(enabled)));
            }
            let modifier = format!("{}{}", base(node), around(style));
            if modifier != "Modifier" {
                args.push(format!("modifier = {modifier}"));
            }
            let call = |code: &mut Code| {
                code.line(format!("dev.twinui.runtime.{control}("));
                code.indent(|code| args.iter().for_each(|arg| code.line(format!("{arg},"))));
                code.line(")");
            };
            match &input.color {
                // Material's controls take their accent from the scheme's primary.
                Some(color) => code.block(format!("dev.twinui.runtime.TwinAccent({})", paint(color)), "", call),
                None => call(code),
            }
        }
        Kind::Scroll { gap, center, scrolled, children } => {
            let mut modifier = base(node);
            modifier.push_str(&around(style));
            // At the bottom of the screen: the keyboard shrinks the scroll (so a focused field
            // scrolls into view above it), and inside, the end of the content clears the
            // navigation bar (the content runs on under it). Compose doesn't clip a node's
            // reported bounds to the scroll, so a scroll that ended above the bar would report a
            // field cut off by it as on screen, and a test's tap would land under the scroll.
            let clears = e.lowered.bottom_scroll;
            if clears {
                modifier.push_str(".imePadding()");
            }
            match scrolled {
                // The bool field follows the scroll: true past 10 px.
                Some(field) => {
                    let state = once(e, format!("{}Scroll", camel(&field.to_string())));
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
                each(e, code, children);
            });
        }
        Kind::List { field, item, index, header, header_gap, on_select, key, children } => {
            let modifier = format!("{}{}", base(node), around(style));
            let select = on_select.as_ref().map(|action| {
                format!(".clickable {{ store.model.{}({index}.toUInt()) }}", camel(&action.to_string()))
            });
            // The last row clears the navigation bar (when nothing's below the list).
            let side = |side: &Option<Num>| side.as_ref().map_or("0.dp".to_string(), dp);
            let (start, top, end, bottom) = (side(&style.padding.start), side(&style.padding.top), side(&style.padding.end), side(&style.padding.bottom));
            let clears = e.lowered.bottom_scroll;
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
                            code.line(format!("modifier = Modifier.fillMaxWidth().padding(bottom = {}),", dp(&lower::HEADER_BELOW)));
                            code.line(format!("verticalArrangement = Arrangement.spacedBy({}),", dp(header_gap)));
                        });
                        code.block(")", "", |code| {
                            apart(e, |e| each(e, code, header));
                        });
                    });
                }
                let key = key.as_ref().map_or(String::new(), |key| format!(", key = {{ _, {item} -> {item}.{} }}", camel(&key.to_string())));
                code.lambda(format!("itemsIndexed(store.{}{key}) {{ {index}, {item} ->", camel(&field.to_string())), "", |code| {
                    code.line("Row(");
                    code.indent(|code| {
                        code.line(format!("modifier = Modifier.fillMaxWidth(){}.padding(vertical = {}),", select.clone().unwrap_or_default(), dp(&lower::ROW_PADDING)));
                        code.line(format!("horizontalArrangement = Arrangement.spacedBy({}),", dp(&lower::ROW_GAP)));
                        code.line("verticalAlignment = Alignment.CenterVertically,");
                    });
                    code.block(")", "", |code| {
                        apart(e, |e| each(e, code, children));
                    });
                });
            });
        }
        Kind::Native { name, args } => {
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
                code.line(format!("modifier = {}{},", base(node), around(style)));
            });
            code.line(")");
        }
        Kind::Canvas { index, label, value } => {
            code.line("TwinCanvas(");
            code.indent(|code| {
                code.line(format!("target = store.canvas{index},"));
                code.line(format!("gate = store.canvas{index}Gate,"));
                code.line(format!(
                    "modifier = {}{}.semantics {{",
                    base(node),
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
        Kind::Image { source: Picture::Asset(asset), label, size, shape } => {
            let clip = match shape {
                crate::check::Shape::Square => String::new(),
                crate::check::Shape::Rounded => format!(".clip(RoundedCornerShape({}))", dp(&lower::ROUNDED)),
                crate::check::Shape::Circle => ".clip(CircleShape)".into(),
            };
            code.line("Image(");
            code.indent(|code| {
                // The app's R: the screens are in the app's package.
                code.line(format!("painter = painterResource(R.drawable.{}),", asset.resource));
                code.line(format!("contentDescription = {},", label.as_ref().map_or("null".into(), words)));
                code.line(format!("modifier = {}{}.size({}){clip},", base(node), leaf(style, node.sized_at()), dp(size)));
                code.line("contentScale = ContentScale.Crop,");
            });
            code.line(")");
        }
        Kind::Image { source: Picture::Url { url, placeholder, failure }, label, size, shape } => {
            let clip = match shape {
                crate::check::Shape::Square => ".clipToBounds()".to_string(),
                crate::check::Shape::Rounded => format!(".clip(RoundedCornerShape({}))", dp(&lower::ROUNDED)),
                crate::check::Shape::Circle => ".clip(CircleShape)".into(),
            };
            let stand = |stand: &Stand| match stand {
                Stand::Asset(asset) => format!("TwinStand.Drawable(R.drawable.{})", asset.resource),
                Stand::Icon { symbol, color: Some(color) } => format!("TwinStand.Icon(Icons.{}, {})", symbol.material, paint(color)),
                Stand::Icon { symbol, color: None } => format!("TwinStand.Icon(Icons.{})", symbol.material),
            };
            // Coil, through the runtime's loader (TwinRemoteImage.kt, added to an app that uses it).
            code.line("TwinRemoteImage(");
            code.indent(|code| {
                code.line(format!("url = {},", binding(url)));
                code.line(format!("contentDescription = {},", label.as_ref().map_or("null".into(), words)));
                code.line(format!("size = {},", dp(size)));
                if let Some(placeholder) = placeholder {
                    code.line(format!("placeholder = {},", stand(placeholder)));
                }
                // The failure is the placeholder unless it's another.
                if failure.is_some() && placeholder.as_ref().map(stand) != failure.as_ref().map(stand) {
                    code.line(format!("failure = {},", failure.as_ref().map_or("null".into(), stand)));
                }
                code.line(format!("modifier = {}{}.size({}){clip},", base(node), leaf(style, node.sized_at()), dp(size)));
            });
            code.line(")");
        }
        Kind::Photo { source, label, size, shape } => {
            let clip = match shape {
                crate::check::Shape::Square => ".clipToBounds()".to_string(),
                crate::check::Shape::Rounded => format!(".clip(RoundedCornerShape({}))", dp(&lower::ROUNDED)),
                crate::check::Shape::Circle => ".clip(CircleShape)".into(),
            };
            code.line("TwinPhoto(");
            code.indent(|code| {
                code.line(format!("path = {},", binding(source)));
                code.line(format!("contentDescription = {},", label.as_ref().map_or("null".into(), words)));
                code.line(format!("modifier = {}{}.size({}){clip},", base(node), leaf(style, node.sized_at()), dp(size)));
            });
            code.line(")");
        }
        Kind::Gap { size, axis } => {
            let tag = around(style);
            match axis {
                Axis::Horizontal => code.line(format!("Spacer(Modifier.width({}){tag})", dp(size))),
                Axis::Vertical => code.line(format!("Spacer(Modifier.height({}){tag})", dp(size))),
            }
        }
        Kind::Divider { color, thickness, axis } => {
            let color = color.as_ref().map_or("DividerDefaults.color".into(), paint);
            let (t, tag) = (dp(thickness), around(style));
            match axis {
                Axis::Horizontal => code.line(format!("VerticalDivider(Modifier{tag}, thickness = {t}, color = {color})")),
                Axis::Vertical => code.line(format!("HorizontalDivider(Modifier{tag}, thickness = {t}, color = {color})")),
            }
        }
        Kind::Spacer => {
            let tag = around(style);
            code.line(format!("Spacer({}{tag})", base(node)));
        }
    }
}

/// A tab screen's view: the runtime's tab bar (TwinTabs.kt) over each tab's stack, each screen
/// in it shown by the app's generated `TwinRoute`. The tab bar clears the navigation bar.
fn tab_bar(code: &mut Code, name: &str, tabs: &[crate::check::Tab]) {
    code.line("dev.twinui.runtime.TwinTabs(");
    code.indent(|code| {
        code.line(format!("route = {},", kotlin_str(name)));
        code.line("tabs = listOf(");
        code.indent(|code| {
            for tab in tabs {
                let icon = chosen(&tab.icon, &|s| format!("Icons.{}", s.material), &|s| s);
                let badge = tab.badge.as_ref().map_or("null".into(), words);
                code.line(format!(
                    "dev.twinui.runtime.TwinTab(screen = {}, title = {}, icon = {icon}, badge = {badge}),",
                    kotlin_str(&tab.screen.to_string()),
                    words(&tab.title),
                ));
            }
        });
        code.line("),");
        code.line("modifier = modifier,");
    });
    code.line(") { key, modifier -> TwinRoute(key, modifier) }");
}

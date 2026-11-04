//! What a mistake in a screen! says at compile time. Each case is a whole screen with one
//! error; the message must name the problem.

use quote::quote;

fn errors(tokens: proc_macro2::TokenStream) -> String {
    match twinui_dsl::parse_screen(tokens, None) {
        Ok(_) => panic!("expected an error"),
        Err(error) => error.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    }
}

#[test]
fn unknown_field() {
    let message = errors(quote! {
        struct S { draft: String }
        view { TextField(drfat) }
    });
    assert!(message.contains("no field `drfat`") && message.contains("available: draft"), "{message}");
}

#[test]
fn wrong_field_type() {
    let message = errors(quote! {
        struct S { count: i32 }
        view { TextField(count) }
    });
    assert!(message.contains("TextField binds a String field, but `count` is i32"), "{message}");
}

#[test]
fn action_must_mutate() {
    let message = errors(quote! {
        struct S { n: i32 }
        impl S { fn look(&self) -> String { String::new() } }
        view { Button("Go", action: look) }
    });
    assert!(message.contains("`look` can't be an action"), "{message}");
}

#[test]
fn indexed_action_outside_a_list() {
    let message = errors(quote! {
        struct S { items: Vec<String> }
        impl S { fn remove(&mut self, index: u32) {} }
        view { Button("Remove", action: remove) }
    });
    assert!(message.contains("takes a row index"), "{message}");
}

#[test]
fn canvas_needs_an_accessibility_label() {
    let message = errors(quote! {
        struct S { n: i32 }
        impl S { fn u(&self) -> [f32; 4] { [0.0; 4] } }
        view { Canvas(shader: "a.wgsl", uniforms: u) }
    });
    assert!(message.contains("Canvas needs `label:"), "{message}");
}

#[test]
fn unknown_element_and_argument_are_both_reported() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Column(gap: 4) { Video("x") } }
    });
    assert!(message.contains("Column has no argument `gap`"), "{message}");
    assert!(message.contains("unknown element `Video`"), "{message}");
}

#[test]
fn generated_names_must_not_collide() {
    let message = errors(quote! {
        struct S { draft: String }
        impl S { fn set_draft(&mut self) {} }
        view { Column { TextField(draft) Button("x", action: set_draft) } }
    });
    assert!(message.contains("two `set_draft` methods"), "{message}");
}

#[test]
fn shader_errors_are_compile_errors() {
    assert!(twinui_dsl::validate_shader("@fragment fn fs_main(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> { return twin.user; }").is_ok());
    let missing = twinui_dsl::validate_shader("fn helper() {}").unwrap_err();
    assert!(missing.contains("fs_main"), "{missing}");
    let typo = twinui_dsl::validate_shader("@fragment fn fs_main() -> @location(0) vec4<f32> { return twin.usr; }").unwrap_err();
    assert!(typo.contains("usr"), "{typo}");
}

#[test]
fn a_list_cant_scroll_inside_a_scroll() {
    let message = errors(quote! {
        struct S { items: Vec<String> }
        view { Scroll { Text("Above") List(items) |item| { Text(item) } } }
    });
    assert!(message.contains("a List can't be inside a Scroll"), "{message}");
}

#[test]
fn list_headers_come_first_and_once() {
    let message = errors(quote! {
        struct S { items: Vec<String> }
        view { List(items) |item| { Text(item) header { Text("Top") } } }
    });
    assert!(message.contains("`header { … }` comes before its row"), "{message}");
    let message = errors(quote! {
        struct S { items: Vec<String>, other: Vec<String> }
        view { List(items) |item| { header { List(other) |o| { Text(o) } } Text(item) } }
    });
    assert!(message.contains("a List can't be inside a Scroll"), "{message}");
}

#[test]
fn the_header_cant_see_the_row_item() {
    let message = errors(quote! {
        struct S { items: Vec<String> }
        view { List(items) |item| { header { Text(item) } Text(item) } }
    });
    assert!(message.contains("no field, method or list item named `item` to show"), "{message}");
}

#[test]
fn canvas_animate_takes_a_bool() {
    let message = errors(quote! {
        struct S { count: i32 }
        impl S { fn u(&self) -> [f32; 4] { [0.0; 4] } }
        view { Canvas(shader: "a.wgsl", uniforms: u, animate: count, label: "x") }
    });
    assert!(message.contains("`animate:` takes a bool field or `fn count(&self) -> bool`"), "{message}");
}

#[test]
fn record_rows_show_fields() {
    let message = errors(quote! {
        struct S { notes: Vec<Note> }
        struct Note { text: String, done: bool }
        view { List(notes) |note| { Text(note) } }
    });
    assert!(message.contains("`note` is a Note: show one of its fields") && message.contains("note.text"), "{message}");
    let message = errors(quote! {
        struct S { notes: Vec<Note> }
        struct Note { text: String, done: bool }
        view { List(notes) |note| { Text(note.title) Text(note.done) } }
    });
    assert!(message.contains("Note has no field `title` (available: text, done)"), "{message}");
    assert!(message.contains("`note.done` is a bool"), "{message}");
}

#[test]
fn record_fields_are_simple() {
    let message = errors(quote! {
        struct S { notes: Vec<Note> }
        struct Note { tags: Vec<String> }
        view { Text("x") }
    });
    assert!(message.contains("a record's fields are String, Option<String>, bool, i32 or f64"), "{message}");
}

#[test]
fn images_need_a_label_or_decorative() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Column { Image(asset: "a.png") Image(asset: "b.gif", decorative: true) } }
    });
    assert!(message.contains("Image needs `label:"), "{message}");
    assert!(message.contains("an asset is a .png, .jpg or .webp"), "{message}");
}

#[test]
fn conditions_are_bools() {
    let message = errors(quote! {
        struct S { count: i32, shown: bool }
        view { Column { if count { Text("x") } if !shown { Text("y") } else { Text("z", upper: yes) } } }
    });
    assert!(message.contains("`if` takes a bool field or `fn count(&self) -> bool`"), "{message}");
    assert!(message.contains("`upper:` is true or false"), "{message}");
    assert!(!message.contains("shown"), "a negated bool field is fine: {message}");
}

#[test]
fn tokens_come_from_theme_toml() {
    // A crate directory with a theme, as the proc macro sees CARGO_MANIFEST_DIR.
    let dir = std::env::temp_dir().join(format!("twinui-theme-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.toml"), "[spacing]\nlg = 16\n[colors]\nink = \"#112233\"\n[text]\nlabel = { size = 12 }\n").unwrap();
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { n: i32 }
            view { Column(padding: lg) { Text("x", style: label, color: ink) } }
        },
        Some(&dir),
    );
    assert!(screen.is_ok(), "known tokens check");
    let message = match twinui_dsl::parse_screen(
        quote! {
            struct S { n: i32 }
            view { Column(padding: xl) { Text("x", style: heading, color: red) } }
        },
        Some(&dir),
    ) {
        Ok(_) => panic!("expected errors"),
        Err(e) => e.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    };
    assert!(message.contains("no `xl` (available: lg)"), "{message}");
    assert!(message.contains("no text style `heading`"), "{message}");
    assert!(message.contains("takes a color from theme.toml [colors] (available: ink)"), "{message}");
    let kotlin = twinui_dsl::theme::emit_kotlin(&twinui_dsl::theme::Theme::load(&dir).unwrap(), "p");
    assert!(kotlin.contains("val ink: Color @Composable get() = if (isSystemInDarkTheme()) Color(0xFF112233) else Color(0xFF112233)"), "{kotlin}");
    assert!(kotlin.contains("val label = TextStyle(fontSize = 12.sp)"), "{kotlin}");
    // A component parameter named like a token would replace the token too.
    let message = match twinui_dsl::parse_screen(
        quote! {
            struct S { n: i32 }
            component Tag(label) { Text(label, style: label) }
            view { Column { Tag(label: "x") } }
        },
        Some(&dir),
    ) {
        Ok(_) => panic!("expected errors"),
        Err(e) => e.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    };
    assert!(message.contains("parameter `label` is also theme.toml's text style `label`"), "{message}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn icons_and_for_loops() {
    let message = errors(quote! {
        struct S { count: i32, names: Vec<String> }
        view { Column { Icon("gear") Icon("plus", label: "Add") for n in count { Text("x") } for n in names { Text(n) } } }
    });
    assert!(message.contains("no icon \"gear\"; twinui has: ") && message.contains("chevron.right"), "{message}");
    assert!(message.contains("`for` goes over a Vec<String> or Vec of records field; `count` isn't one"), "{message}");
    assert!(!message.contains("`n`"), "the loop's item is in scope: {message}");
}

#[test]
fn components_expand_where_used() {
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { title: String, items: Vec<String> }
            impl S { fn open(&mut self) {} fn pick(&mut self, index: u32) {} }
            component Tile(heading, body, tap) {
                Card(action: tap) { Text(heading, style: headline) Text(body) }
            }
            component Pair(left, right) {
                Row { Tile(heading: left, body: right, tap: open) Tile(heading: "B", body: right, tap: open) }
            }
            view {
                Column {
                    Tile(heading: "Hello", body: title, tap: open, id: "tile")
                    Pair(left: title, right: "x")
                    List(items) |item, index| { Tile(heading: item, body: "row", tap: pick(index)) }
                }
            }
        },
        None,
    )
    .expect("components check");
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert!(kotlin.contains(".testTag(\"tile\")"), "{kotlin}");
    assert!(kotlin.contains("text = store.title,"), "the parameter became the binding: {kotlin}");
    assert!(kotlin.contains("store.model.pick(index.toUInt())"), "an indexed action through a parameter: {kotlin}");
    assert_eq!(kotlin.matches("Column(").count(), 1 + 4 + 1, "the column, a card per tile (4), the list's header-less rows don't add one");
}

#[test]
fn component_arguments_are_checked() {
    let message = errors(quote! {
        struct S { title: String }
        impl S { fn open(&mut self) {} }
        component Tile(heading, tap) { Card(action: tap) { Text(heading) } }
        component Loop(x) { Loop(x: x) }
        view { Column { Tile(heading: title, colour: "red") Tile(heading: missing, tap: open) Loop(x: "a") } }
    });
    assert!(message.contains("Tile has no parameter `colour` (it takes heading, tap)"), "{message}");
    assert!(message.contains("Tile needs `tap:`"), "{message}");
    assert!(message.contains("no field, method or list item named `missing`"), "errors inside point at the argument: {message}");
    assert!(message.contains("component Loop uses itself"), "{message}");
}

#[test]
fn a_method_used_twice_is_exported_once() {
    // Not adjacent in use order: title, other, title.
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { on: bool }
            impl S { fn title(&self) -> String { String::new() } fn other(&self) -> String { String::new() } }
            view { Column { if on { Text(title) Text(other) } else { Text(title) } } }
        },
        None,
    );
    assert!(screen.is_ok(), "no false collision");
}

#[test]
fn shared_components_and_translations() {
    // src/components.rs: components every screen in the crate can use.
    let dir = std::env::temp_dir().join(format!("twinui-shared-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src/components.rs"),
        "twinui::components! {\n    component Heading(words) { Text(words, weight: bold) }\n}\n",
    )
    .unwrap();
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { n: i32 }
            impl S { fn go(&mut self) {} }
            view { Column { Heading(words: t("home:title")) Button(t("common:ok"), action: go, label: t("common:okLabel")) } }
        },
        Some(&dir),
    );
    let screen = match screen {
        Ok(screen) => screen,
        Err(e) => panic!("{e}"),
    };
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert!(kotlin.contains("text = translated(\"home:title\"),"), "{kotlin}");
    assert!(kotlin.contains("translated(\"common:ok\")"), "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    assert!(swift.contains("Text(translated(\"home:title\"))"), "{swift}");
    // A screen's own component may not reuse a shared one's name.
    let message = match twinui_dsl::parse_screen(
        quote! {
            struct S { n: i32 }
            component Heading(words) { Text(words) }
            view { Column { Heading(words: "x") } }
        },
        Some(&dir),
    ) {
        Ok(_) => panic!("expected an error"),
        Err(e) => e.to_string(),
    };
    assert!(message.contains("component Heading is also in src/components.rs"), "{message}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn fields_take_the_themes_look_and_unstyled_ones_say_what_they_drop() {
    let dir = std::env::temp_dir().join(format!("twinui-field-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("theme.toml"),
        "[colors]\nink = \"#112233\"\npaper = \"#FFFFFF\"\n[text]\nfield = { size = 16 }\n[radius]\nround_md = 8\n\
         [field]\nstyle = \"field\"\ncolor = \"ink\"\nbackground = \"paper\"\nborder = \"ink\"\nradius = \"round_md\"\nheight = 44\n",
    )
    .unwrap();
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { name: String, phone: String }
            view { Column { TextField(name, placeholder: "Name") TextField(phone, placeholder: "Phone", keyboard: phone, height: 50) } }
        },
        Some(&dir),
    )
    .unwrap_or_else(|e| panic!("{}", e.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert_eq!(kotlin.matches("KeyboardType.Phone").count(), 1, "{kotlin}");
    assert!(kotlin.contains("44.dp") && kotlin.contains("50.dp"), "the theme's height, and the field's own: {kotlin}");
    std::fs::remove_dir_all(&dir).ok();
    // Without a theme, a keyboard on an unstyled field would be dropped: an error says so.
    let message = errors(quote! {
        struct S { phone: String }
        view { Column { TextField(phone, placeholder: "Phone", keyboard: phone) } }
    });
    assert!(message.contains("need a styled field"), "{message}");
}

#[test]
fn a_cards_border_style_and_progress_are_checked() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Card(border_style: dotted) { Text("x") } }
    });
    assert!(message.contains("`border_style:` is one of: solid, dashed"), "{message}");
    let message = errors(quote! {
        struct S { n: i32 }
        view { Card(progress: n) { Text("x") } }
    });
    assert!(message.contains("`progress:` takes an f64 field or `fn n(&self) -> f64`"), "{message}");
}

#[test]
fn a_scrolls_scrolled_binds_a_bool() {
    let message = errors(quote! {
        struct S { offset: i32 }
        view { Scroll(scrolled: offset) { Text("x") } }
    });
    assert!(message.contains("Scroll binds a bool field, but `offset` is i32"), "{message}");
}

#[test]
fn set_names_a_field_that_exists() {
    let message = errors(quote! {
        struct S { role: String }
        view { Button("Family", action: set(rol, "family")) }
    });
    assert!(message.contains("no field `rol` on the screen's struct for `set(rol, \"…\")`") && message.contains("available: role"), "{message}");
}

#[test]
fn set_and_compare_take_a_string_field_and_literal() {
    let message = errors(quote! {
        struct S { count: i32, role: String, other: String }
        view {
            Column {
                Button("A", action: set(count, "1"))
                Button("B", action: set(role, other))
                if count == "1" { Text("One") }
            }
        }
    });
    assert!(message.contains("`set(count, \"…\")` takes a String field, but `count` is i32"), "{message}");
    assert!(message.contains("`set(role, \"…\")` takes a string literal"), "{message}");
    assert!(message.contains("`count == \"…\"` takes a String field, but `count` is i32"), "{message}");
}

#[test]
fn compare_is_on_the_state_not_a_row() {
    let message = errors(quote! {
        struct S { roles: Vec<String> }
        view { List(roles) |role| { if role == "family" { Text("Family") } } }
    });
    assert!(message.contains("`role == \"…\"` takes a String field of the screen's struct"), "{message}");
}

#[test]
fn values_that_name_the_same_method_are_refused() {
    let message = errors(quote! {
        struct S { role: String }
        view {
            Column {
                Button("A", action: set(role, "a-b"))
                Button("B", action: set(role, "a b"))
            }
        }
    });
    assert!(message.contains("would both be the model's `set_role_to_a_b`"), "{message}");
}

#[test]
fn a_negated_comparison_is_refused() {
    let message = match twinui_dsl::parse_screen(
        quote! {
            struct S { role: String }
            view { if !role == "family" { Text("Not family") } }
        },
        None,
    ) {
        Ok(_) => panic!("expected an error"),
        Err(error) => error.to_string(),
    };
    assert!(message.contains("`if !` can't negate a comparison"), "{message}");
}

#[test]
fn a_held_record_field_must_exist_and_fit() {
    let message = errors(quote! {
        struct S { form: Form }
        struct Form { name: String, notify: bool }
        view {
            Column {
                TextField(form.nmae)
                TextField(form.notify)
                if form.name { Text("Named") }
            }
        }
    });
    assert!(message.contains("Form has no field `nmae`") && message.contains("available: name, notify"), "{message}");
    assert!(message.contains("TextField binds a String field, but `form.notify` is bool"), "{message}");
    assert!(message.contains("`if` takes a bool; `form.name` is String"), "{message}");
}

#[test]
fn a_held_record_cant_be_listed() {
    let message = errors(quote! {
        struct S { form: Form, forms: Vec<Form> }
        struct Form { name: String }
        view { List(forms) |f| { Text(f.name) } }
    });
    assert!(message.contains("Form is held whole by `form`, so it stays in Rust; `forms` can't list it"), "{message}");
}

#[test]
fn a_method_named_like_the_kotlin_objects_own() {
    // UniFFI's Kotlin model is AutoCloseable: a `close` action compiled in Rust and broke only the
    // Gradle build (found by examples/gallery).
    let message = errors(quote! {
        struct S { open: bool }
        impl S { fn close(&mut self) { self.open = false; } }
        view { Button("Close", action: close) }
    });
    assert!(message.contains("`close` is a method the generated model already has"), "{message}");
}

#[test]
fn the_old_lifecycle_hooks_say_what_replaced_them() {
    let message = errors(quote! {
        struct S { n: i32 }
        impl S { fn go(&mut self) {} }
        view(on_appear: go, on_leave: go, on_show: go) { Text(n) }
    });
    assert!(message.contains("`on_appear` is gone") && message.contains("`on_enter`") && message.contains("`on_start`"), "{message}");
    assert!(message.contains("`on_leave` is gone") && message.contains("`on_stop`"), "{message}");
    assert!(message.contains("view has no argument `on_show` (it takes on_enter, on_exit, on_start, on_stop, on_resume, on_pause, every_second, on_back)"), "{message}");
}

#[test]
fn native_views_take_a_name_and_state_actions_or_literals() {
    let message = errors(quote! {
        struct S { n: f64 }
        impl S { fn go(&mut self) {} }
        view { Column { Native(n) Native("Chart", value: bind(m), on_tap: gone, scale: t("k")) } }
    });
    assert!(message.contains("Native takes the view's name as a string"), "{message}");
    assert!(message.contains("`bind(m)` takes a field of the screen's struct"), "{message}");
    assert!(message.contains("no method `gone`"), "{message}");
    assert!(message.contains("a Native view takes state, `bind(field)`, an action, a string or a number"), "{message}");
}

#[test]
fn list_key_must_be_a_string_or_int_field_of_the_row() {
    let message = errors(quote! {
        struct S { rows: Vec<Row> }
        struct Row { id: String, done: bool }
        view { List(rows, key: done) |row| { Text(row.id) } }
    });
    assert!(message.contains("`key:` names a String or i32 field of the List's record, and `done` isn't one"), "{message}");
}

#[test]
fn loadable_has_loading_and_error() {
    let message = errors(quote! {
        struct S { items: Loadable<Vec<String>> }
        view { if items.busy { Text("…") } }
    });
    assert!(message.contains("a Loadable has `items.loading` and `items.error`; its value is `items`"), "{message}");
}

#[test]
fn loadable_binds_its_value_and_state() {
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { items: Loadable<Vec<String>> }
            view { Column { if items.loading { Text("…") } Text(items.error) for item in items { Text(item) } } }
        },
        None,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let fields: Vec<_> = screen.fields.iter().map(|f| (f.name.to_string(), f.path.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("."))).collect();
    assert_eq!(fields, [("items".into(), "items.value".into()), ("items_loading".into(), "items.loading".into()), ("items_error".into(), "items.error".into())]);
}

#[test]
fn unknown_names_say_what_there_is() {
    let message = errors(quote! {
        struct S { shown: bool }
        view { Colum { Card(paddin: 4) { Text("x") } if shwn { Text("y") } } }
    });
    assert!(message.contains("unknown element `Colum`; did you mean `Column`?"), "{message}");
    assert!(message.contains("Card has no argument `paddin`; did you mean `padding`? (Card takes: id, spacing, padding,"), "{message}");
    assert!(message.contains("`if`: no bool field or method `shwn`; did you mean `shown`? (available: shown)"), "{message}");
}

#[test]
fn looks_and_defaults_fill_in_what_the_view_doesnt_say() {
    let dir = std::env::temp_dir().join(format!("twinui-looks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("theme.toml"),
        "[colors]\nink = \"#112233\"\npaper = \"#FFFFFF\"\n[spacing]\nlg = 16\n\
         [defaults.Card]\nbackground = \"paper\"\nborder = \"ink\"\n\
         [look.dialog]\nscrim = \"ink\"\nmax_width = 340\ndismiss_outside = false\n\
         [look.panel]\npadding = \"lg\"\nradius = 4\nbackground = \"ink\"\n",
    )
    .unwrap();
    let kotlin = |view: proc_macro2::TokenStream| {
        let screen = twinui_dsl::parse_screen(quote! { struct S { shown: bool } impl S { fn shut(&mut self) {} } view { #view } }, Some(&dir))
            .unwrap_or_else(|e| panic!("{}", e.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")));
        twinui_dsl::kotlin::emit(&screen, &twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() })
    };
    // A look is the same as writing its attributes; what the view writes wins; defaults come last.
    let written = kotlin(quote! {
        Modal(shown: shown, on_dismiss: shut, scrim: ink, max_width: 340, dismiss_outside: false) {
            Card(padding: lg, radius: 4, background: paper, border: ink) { Text("x") }
        }
    });
    let looked = kotlin(quote! {
        Modal(shown: shown, on_dismiss: shut, look: dialog) { Card(look: panel, background: paper) { Text("x") } }
    });
    assert_eq!(written, looked);
    let message = match twinui_dsl::parse_screen(
        quote! { struct S { n: i32 } view { Column { Card(look: dialg) { Text("x") } Text("y", look: dialog) } } },
        Some(&dir),
    ) {
        Ok(_) => panic!("expected errors"),
        Err(e) => e.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    };
    assert!(message.contains("no look `dialg` in theme.toml; did you mean `dialog`?"), "{message}");
    assert!(message.contains("Text has no argument `scrim` (it comes from theme.toml)"), "{message}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_rows_align_is_across_and_justify_along() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Row(align: center) { Text("x") } }
    });
    assert!(message.contains("to center them along the row, write `justify: center`"), "{message}");
}

/// A crate with twinui.toml's [i18n] and a small catalog (en and es), for the translation checks.
fn catalog_crate(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("twinui-i18n-{name}-{}", std::process::id()));
    for (locale, ns, json) in [
        ("en", "home", r#"{ "caringFor": "Caring for", "greeting": "Hi {{name}}", "call": "Call {{emergencyNumber}}", "friend_male": "his friend", "friend_female": "her friend" }"#),
        ("en", "common", r#"{ "nContacts_one": "{{count}} contact", "nContacts_other": "{{count}} contacts", "steps": "{{checked}}/{{total}} done" }"#),
        ("es", "home", r#"{ "caringFor": "Cuidando a" }"#),
        ("es", "common", r#"{}"#),
    ] {
        std::fs::create_dir_all(dir.join("locales").join(locale)).unwrap();
        std::fs::write(dir.join("locales").join(locale).join(format!("{ns}.json")), json).unwrap();
    }
    std::fs::write(dir.join("twinui.toml"), "[i18n]\ncatalog = \"locales\"\nshipped = [\"en\"]\ndefaults = [\"emergencyNumber\"]\n").unwrap();
    dir
}

fn errors_in(dir: &std::path::Path, tokens: proc_macro2::TokenStream) -> String {
    match twinui_dsl::parse_screen(tokens, Some(dir)) {
        Ok(screen) => panic!("expected an error in {}", screen.name),
        Err(error) => error.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    }
}

#[test]
fn translation_keys_are_checked_against_the_catalog() {
    let dir = catalog_crate("keys");
    // A key that isn't there, with the near one.
    let message = errors_in(&dir, quote! { struct S { n: i32 } view { Text(t("home:caringFr")) } });
    assert!(message.contains("no `home:caringFr` in the catalog (en); did you mean `home:caringFor`?"), "{message}");
    // A namespace that isn't there.
    let message = errors_in(&dir, quote! { struct S { n: i32 } view { Text(t("hom:caringFor")) } });
    assert!(message.contains("no namespace `hom` in the catalog (en: common.json, home.json)"), "{message}");
    // A key without its namespace.
    let message = errors_in(&dir, quote! { struct S { n: i32 } view { Text(t("caringFor")) } });
    assert!(message.contains("a translation key is `namespace:key` (`common:ok`), not `caringFor`"), "{message}");
    // The same in an attribute that takes words, and inside a component.
    let message = errors_in(&dir, quote! {
        struct S { n: i32 }
        impl S { fn go(&mut self) {} }
        component Labeled(words) { Text(words) }
        view { Column { Button(t("home:nope"), action: go) Labeled(words: t("home:greting", name: "x")) } }
    });
    assert!(message.contains("no `home:nope` in the catalog (en)"), "{message}");
    assert!(message.contains("no `home:greting` in the catalog (en); did you mean `home:greeting`?"), "{message}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn translation_arguments_match_the_placeholders() {
    let dir = catalog_crate("args");
    // A placeholder left out.
    let message = errors_in(&dir, quote! { struct S { name: String } view { Text(t("home:greeting")) } });
    assert!(message.contains("`home:greeting` needs `name: …`: its text has {{name}} (\"Hi {{name}}\")"), "{message}");
    // A misspelled argument: at the argument, with the right name.
    let message = errors_in(&dir, quote! { struct S { name: String } view { Text(t("home:greeting", nme: name)) } });
    assert!(message.contains("`home:greeting` has no {{nme}}; did you mean `name`? (it takes name)"), "{message}");
    // An argument a message without placeholders doesn't take.
    let message = errors_in(&dir, quote! { struct S { name: String } view { Text(t("home:caringFor", name: name)) } });
    assert!(message.contains("`home:caringFor` has no {{name}} (it takes no arguments)"), "{message}");
    // A plural without its count.
    let message = errors_in(&dir, quote! { struct S { contacts: Vec<String> } view { Text(t("common:nContacts")) } });
    assert!(message.contains("`common:nContacts` is a plural (_one, _other): give it `count: …`"), "{message}");
    // A message said only with a context.
    let message = errors_in(&dir, quote! { struct S { n: i32 } view { Text(t("home:friend")) } });
    assert!(message.contains("`home:friend` is only said with a context (female, male): give it `context: …`"), "{message}");
    // An argument's expression names a field that isn't there: the expression's own check.
    let message = errors_in(&dir, quote! { struct S { contacts: Vec<String> } view { Text(t("common:nContacts", count: contact.len())) } });
    assert!(message.contains("no field `contact` on S; did you mean `contacts`?"), "{message}");
    // Rust's `=` in a view.
    let message = errors_in(&dir, quote! { struct S { name: String } view { Text(t("home:greeting", name = name)) } });
    assert!(message.contains("a view's t() takes `name: value` (`t!` in Rust takes `name = value`)"), "{message}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn translations_with_arguments_are_methods_of_the_state() {
    let dir = catalog_crate("methods");
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { contacts: Vec<String>, name: String, steps: Vec<Step> }
            struct Step { label: String, done: bool }
            impl S { fn total(&self) -> i32 { 3 } }
            view {
                Column {
                    // A default argument may be left out; a key alone stays the platforms' lookup.
                    Text(t("home:call"))
                    Text(t("home:caringFor"))
                    Text(t("common:nContacts", count: contacts.len()))
                    Text(t("home:greeting", name: name))
                    Text(t("home:friend", context: "male"))
                    Text(t("common:steps", checked: steps.iter().filter(|s| s.done).count(), total: total))
                    for step in steps { Text(t("home:greeting", name: step.label)) }
                }
            }
        },
        Some(&dir),
    );
    let screen = match screen {
        Ok(screen) => screen,
        Err(e) => panic!("{e}"),
    };
    let names: Vec<String> = screen.getters.iter().map(|g| g.name.to_string()).collect();
    assert_eq!(names, ["t_common_n_contacts", "t_home_greeting", "t_home_friend", "t_common_steps", "t_home_greeting_2"], "{names:?}");
    let rust = twinui_dsl::rust::emit(&screen).to_string();
    assert!(rust.contains("fn t_common_n_contacts (& self) -> :: std :: string :: String"), "{rust}");
    assert!(rust.contains(":: twinui :: i18n :: format (\"common:nContacts\" , & [(\"count\" , :: twinui :: __private :: arg (& (contacts . len ())))])"), "{rust}");
    // A getter named bare is called.
    assert!(rust.contains("(\"total\" , :: twinui :: __private :: arg (& (self . total ())))"), "{rust}");
    // The row's is a list, read at the row's index.
    assert!(rust.contains("fn t_home_greeting_2 (& self) -> :: std :: vec :: Vec < :: std :: string :: String >"), "{rust}");
    // The catalog's files are watched.
    assert!(rust.contains("home.json"), "{rust}");
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert!(kotlin.contains("translated(\"home:call\")") && kotlin.contains("store.tCommonNContacts"), "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    assert!(swift.contains("translated(\"home:caringFor\")") && swift.contains("store.tHomeGreeting"), "{swift}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn t_in_rust_has_the_same_checks() {
    let dir = catalog_crate("macro");
    let expand = |tokens| twinui_dsl::i18n::expand_t(tokens, Some(&dir)).to_string();
    assert_eq!(expand(quote!("home:greeting", name = user.name)), ":: twinui :: i18n :: format (\"home:greeting\" , & [(\"name\" , :: twinui :: __private :: arg (& (user . name)))])");
    assert!(expand(quote!("home:greeting", name)).contains("arg (& (name))"), "`name` alone is `name = name`");
    assert!(expand(quote!("home:call")).contains("format (\"home:call\" , & [])"), "a default argument");
    let error = expand(quote!("home:caringFr"));
    assert!(error.contains("compile_error") && error.contains("no `home:caringFr` in the catalog (en); did you mean `home:caringFor`?"), "{error}");
    let error = expand(quote!("home:greeting", nme = x));
    assert!(error.contains("`home:greeting` has no {{nme}}; did you mean `name`?") && error.contains("`home:greeting` needs `name: …`"), "{error}");
    let error = expand(quote!("common:nContacts"));
    assert!(error.contains("`common:nContacts` is a plural (_one, _other): give it `count: …`"), "{error}");
    let error = expand(quote!("home:greeting", name: x));
    assert!(error.contains("t! takes `name = value` (a view's t() takes `name: value`)"), "{error}");
    // The catalog, compiled in: every locale, flattened and sorted, the files watched.
    let catalog = twinui_dsl::i18n::expand_catalog(quote!(), Some(&dir)).to_string();
    assert!(catalog.contains("keys : \"common:nContacts_onecommon:nContacts_othercommon:stepshome:callhome:caringForhome:friend_femalehome:friend_malehome:greeting\""), "{catalog}");
    assert!(catalog.contains("tag : \"es\" , text : \"Cuidando a\" , ends : & [0u32 , 0u32 , 0u32 , 0u32 , 10u32 , 10u32 , 10u32 , 10u32]"), "{catalog}");
    assert!(catalog.contains("shipped : & [\"en\"]") && catalog.contains("include_str !"), "{catalog}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn catalog_mistakes_in_twinui_toml() {
    let dir = std::env::temp_dir().join(format!("twinui-i18n-toml-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("locales/en")).unwrap();
    std::fs::write(dir.join("locales/en/a.json"), "{}").unwrap();
    let message = |toml: &str| {
        std::fs::write(dir.join("twinui.toml"), toml).unwrap();
        errors_in(&dir, quote! { struct S { n: i32 } view { Text("x") } })
    };
    assert!(message("[i18n]\nsource = \"en\"\n").contains("[i18n] needs `catalog = \"…\"`"));
    assert!(message("[i18n]\ncatalog = \"locales\"\nshipped = [\"en\", \"fr\"]\n").contains("[i18n] shipped has `fr`, but"));
    assert!(message("[i18n]\ncatalog = \"locales\"\nsource = \"de\"\n").contains("no de/ (the source language)"));
    assert!(message("[i18n]\ncatalog = \"locales\"\nshiped = [\"en\"]\n").contains("[i18n] has no `shiped`"));
    std::fs::remove_dir_all(&dir).ok();
}

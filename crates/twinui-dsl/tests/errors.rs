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
        view { Column(gape: 4) { Video("x") } }
    });
    assert!(message.contains("Column has no argument `gape`; did you mean `gap`?"), "{message}");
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
    assert!(message.contains("a record's fields are String, Option<String>, bool, i32, u32, i64 or f64"), "{message}");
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
fn an_images_url_is_a_string_of_the_state() {
    let message = errors(quote! {
        struct S { count: i32, avatar: String, rows: Vec<R> }
        pub struct R { pub id: i32 }
        impl S { fn size(&self) -> f64 { 1.0 } }
        view {
            Column {
                Image(url: count, decorative: true)
                Image(url: size, decorative: true)
                Image(url: "https://example.com/a.png", decorative: true)
                for row in rows { Image(url: row.id, decorative: true) }
                Image(url: avatar, label: "Avatar")
            }
        }
    });
    assert!(message.contains("this is i32; `url:` takes a String"), "{message}");
    assert!(message.contains("this is f64; `url:` takes a String"), "{message}");
    assert!(message.contains("a picture fixed in the code is an `asset:`"), "{message}");
    assert_eq!(message.matches("this is i32; `url:` takes a String").count(), 2, "a field and a row's field: {message}");
}

#[test]
fn an_image_is_an_asset_or_a_url() {
    let message = errors(quote! {
        struct S { avatar: String }
        view {
            Column {
                Image(asset: "a.png", url: avatar, decorative: true)
                Image(decorative: true)
                Image(asset: "a.png", placeholder: "person.fill", decorative: true)
                Image(url: avatar, placeholder: "no.such.icon", failure: 3, decorative: true)
                Image(url: avatar, placeholder: "person.fill")
            }
        }
    });
    assert!(message.contains("an Image shows `asset:` (from the crate) or `url:` (from the web), not both"), "{message}");
    assert!(message.contains("Image needs `asset: \"file.png\"` (from the crate's assets/) or `url:`"), "{message}");
    assert!(message.contains("`placeholder:` and `failure:` are for an Image with `url:`"), "{message}");
    assert!(message.contains("there's no icon \"no.such.icon\"; twinui has:"), "{message}");
    assert!(message.contains("`failure:` takes \"file.png\""), "{message}");
    assert!(message.contains("Image needs `label:"), "{message}");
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
    assert!(message.contains("takes a color role from theme.toml [colors] (available: ink)"), "{message}");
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
    assert!(message.contains("Tile has no parameter `colour` (it takes heading, tap, and the shared attributes)"), "{message}");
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
    std::fs::create_dir_all(dir.join("locales/en")).unwrap();
    std::fs::write(dir.join("twinui.toml"), "[i18n]\ncatalog = \"locales\"\n").unwrap();
    std::fs::write(dir.join("locales/en/home.json"), r#"{ "title": "Home" }"#).unwrap();
    std::fs::write(dir.join("locales/en/common.json"), r#"{ "ok": "OK", "okLabel": "Accept" }"#).unwrap();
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
         [defaults.TextField]\nstyle = \"field\"\ncolor = \"ink\"\nbackground = \"paper\"\nborder = \"ink\"\nradius = \"round_md\"\nheight = 44\n",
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
    assert!(message.contains("`progress:` takes an f64 field, `fn n(&self) -> f64` or an expression (0 to 1)"), "{message}");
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
        view { Button("Editor", action: set(rol, "editor")) }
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
        view { List(roles) |role| { if role == "editor" { Text("Editor") } } }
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
            view { if !role == "editor" { Text("Not editor") } }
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
fn a_renamed_attribute_says_what_it_is_now() {
    let message = errors(quote! {
        struct S { shown: bool }
        view { Column(spacing: 4) { Modal(shown: shown, padding: 8) { Text("x") } } }
    });
    assert!(message.contains("Column has no argument `spacing`; it's `gap:` now"), "{message}");
    assert!(message.contains("Modal has no argument `padding`; a Modal's distance from the screen's edges is `margin:` now"), "{message}");
}

#[test]
fn stack_is_box_and_card_sizes_are_frames() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Column { Stack(align: center) { Text(n) } Card(size: 4, rigid: true) { Text("x") } } }
    });
    assert!(message.contains("`Stack` is `Box` now"), "{message}");
    assert!(message.contains("Card has no argument `size`; a fixed box is `frame:` now"), "{message}");
    assert!(message.contains("Card has no argument `rigid`; everything keeps its natural size unless it says `fill: true`"), "{message}");
}

#[test]
fn old_defaults_say_what_they_are_now() {
    let dir = std::env::temp_dir().join(format!("twinui-old-defaults-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let load = |theme: &str| {
        std::fs::write(dir.join("theme.toml"), theme).unwrap();
        match twinui_dsl::parse_screen(quote! { struct S {} view { Text("x") } }, Some(&dir)) {
            Ok(_) => panic!("expected an error"),
            Err(e) => e.to_string(),
        }
    };
    assert!(load("[defaults.Card]\nradius = 4\n").contains("[defaults.Card] is [look.card] now"));
    assert!(load("[defaults.Stack]\nalign = \"center\"\n").contains("[defaults.Stack] is [defaults.Box] now"));
    std::fs::remove_dir_all(&dir).ok();
}

/// Shared names are reserved: `label:` at a use goes on the root, so it can't be a parameter too.
#[test]
fn a_parameter_cant_be_called_what_a_shared_attribute_is() {
    let message = errors(quote! {
        struct S { n: i32 }
        component Detail(label, value) { Text(value) }
        view { Text(n) }
    });
    assert!(message.contains("Detail's parameter `label` is a shared attribute's name, and those are reserved"), "{message}");
}

#[test]
fn what_says_two_things_about_its_width_is_an_error() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Column { Text("x", fill: true, width: 4) Flow { Text("y", fill: true) } } }
    });
    assert!(message.contains("`fill: true` and a fixed `width:` or `frame:` say opposite things"), "{message}");
    assert!(message.contains("a Flow's children keep their natural size"), "{message}");
}

/// What the platform draws doesn't take chrome: a Button with its own look is a tappable Text.
#[test]
fn the_platforms_controls_take_no_chrome() {
    let message = errors(quote! {
        struct S { on: bool }
        impl S { fn go(&mut self) {} }
        view { Column { Button("x", action: go, background: red) Toggle("y", bind: on, padding: 4) } }
    });
    assert!(message.contains("Button has no argument `background`"), "{message}");
    assert!(message.contains("Toggle has no argument `padding`"), "{message}");
}

#[test]
fn unknown_names_say_what_there_is() {
    let message = errors(quote! {
        struct S { shown: bool }
        view { Colum { Card(paddin: 4) { Text("x") } if shwn { Text("y") } } }
    });
    assert!(message.contains("unknown element `Colum`; did you mean `Column`?"), "{message}");
    assert!(message.contains("Card has no argument `paddin`; did you mean `padding`? (Card takes: id, gap, align,"), "{message}");
    assert!(message.contains("`if`: no bool field or method `shwn`; did you mean `shown`? (available: shown)"), "{message}");
}

#[test]
fn looks_and_defaults_fill_in_what_the_view_doesnt_say() {
    let dir = std::env::temp_dir().join(format!("twinui-looks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("theme.toml"),
        "[colors]\nink = \"#112233\"\npaper = \"#FFFFFF\"\n[spacing]\nlg = 16\n\
         [look.card]\nbackground = \"paper\"\nborder = \"ink\"\n\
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
        ("en", "home", r#"{ "welcome": "Welcome", "greeting": "Hi {{name}}", "friend_male": "his friend", "friend_female": "her friend" }"#),
        ("en", "common", r#"{ "nItems_one": "{{count}} item", "nItems_other": "{{count}} items", "progress": "{{done}} of {{total}} finished" }"#),
        ("en", "support", r#"{ "call": "Call {{phone}}" }"#),
        ("es", "home", r#"{ "welcome": "Bienvenida" }"#),
        ("es", "common", r#"{}"#),
    ] {
        std::fs::create_dir_all(dir.join("locales").join(locale)).unwrap();
        std::fs::write(dir.join("locales").join(locale).join(format!("{ns}.json")), json).unwrap();
    }
    std::fs::write(dir.join("twinui.toml"), "[i18n]\ncatalog = \"locales\"\nshipped = [\"en\"]\ndefaults = [\"phone\"]\n").unwrap();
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
    let message = errors_in(&dir, quote! { struct S { n: i32 } view { Text(t("home:welcom")) } });
    assert!(message.contains("no `home:welcom` in the catalog (en); did you mean `home:welcome`?"), "{message}");
    // A namespace that isn't there.
    let message = errors_in(&dir, quote! { struct S { n: i32 } view { Text(t("hom:welcome")) } });
    assert!(message.contains("no namespace `hom` in the catalog (en: common.json, home.json, support.json)"), "{message}");
    // A key without its namespace.
    let message = errors_in(&dir, quote! { struct S { n: i32 } view { Text(t("welcome")) } });
    assert!(message.contains("a translation key is `namespace:key` (`common:ok`), not `welcome`"), "{message}");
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

/// With nothing to check it against, a key would show as itself: `t()` says to add `[i18n]`, in a
/// view, in a component and in Rust, and however the crate lacks one. (A test's screen with no
/// crate at all has nothing to look in.)
#[test]
fn a_translation_needs_a_catalog() {
    let dir = std::env::temp_dir().join(format!("twinui-no-catalog-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for toml in [None, Some("[app]\nid = \"dev.twinui.x\"\nname = \"X\"\nversion = \"1\"\nbuild = 1\nroot = \"S\"\n")] {
        if let Some(toml) = toml {
            std::fs::write(dir.join("twinui.toml"), toml).unwrap();
        }
        let message = errors_in(&dir, quote! { struct S { n: i32 } view { Text(t("nope:missing")) } });
        assert!(message.contains("`nope:missing` can't be checked: this crate has no translations. Add `[i18n]` to its twinui.toml"), "{message}");
        let message = errors_in(&dir, quote! {
            struct S { n: i32 }
            component Labeled(words) { Text(words) }
            view { Column { Labeled(words: t("home:a")) Text(t("home:b", n: n)) } }
        });
        assert!(message.contains("`home:a` can't be checked") && message.contains("`home:b` can't be checked"), "{message}");
        let expanded = twinui_dsl::i18n::expand_t(quote!("nope:missing"), Some(&dir)).to_string();
        assert!(expanded.contains("compile_error") && expanded.contains("Add `[i18n]`"), "{expanded}");
    }
    // A crate that says no t() needs no catalog.
    assert!(twinui_dsl::parse_screen(quote! { struct S { n: i32 } view { Text(n) } }, Some(&dir)).is_ok());
    assert!(twinui_dsl::parse_screen(quote! { struct S { n: i32 } view { Text(t("a:b")) } }, None).is_ok());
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
    let message = errors_in(&dir, quote! { struct S { name: String } view { Text(t("home:welcome", name: name)) } });
    assert!(message.contains("`home:welcome` has no {{name}} (it takes no arguments)"), "{message}");
    // A plural without its count.
    let message = errors_in(&dir, quote! { struct S { items: Vec<String> } view { Text(t("common:nItems")) } });
    assert!(message.contains("`common:nItems` is a plural (_one, _other): give it `count: …`"), "{message}");
    // A message said only with a context.
    let message = errors_in(&dir, quote! { struct S { n: i32 } view { Text(t("home:friend")) } });
    assert!(message.contains("`home:friend` is only said with a context (female, male): give it `context: …`"), "{message}");
    // An argument's expression names a field that isn't there: the expression's own check.
    let message = errors_in(&dir, quote! { struct S { items: Vec<String> } view { Text(t("common:nItems", count: item.len())) } });
    assert!(message.contains("no field `item` on S; did you mean `items`?"), "{message}");
    // Rust's `=` in a view.
    let message = errors_in(&dir, quote! { struct S { name: String } view { Text(t("home:greeting", name = name)) } });
    assert!(message.contains("a view's t() takes `name: value` (`t!` in Rust takes `name = value`)"), "{message}");
    // Decision D10a holds inside an argument too.
    let message = errors_in(&dir, quote! {
        struct S { tasks: Vec<Task> }
        struct Task { label: String, done: bool }
        view { Text(t("common:progress", done: tasks.iter().filter(|t| t.done).count(), total: tasks.len())) }
    });
    assert!(message.contains("can't go in a view expression"), "{message}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn translations_with_arguments_are_methods_of_the_state() {
    let dir = catalog_crate("methods");
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { items: Vec<String>, name: String, tasks: Vec<Task> }
            struct Task { label: String, done: bool }
            impl S { fn total(&self) -> i32 { 3 } fn done(&self) -> usize { 2 } }
            view {
                Column {
                    // A default argument may be left out; a key alone stays the platforms' lookup.
                    Text(t("support:call"))
                    Text(t("home:welcome"))
                    Text(t("common:nItems", count: items.len()))
                    Text(t("home:greeting", name: name))
                    Text(t("home:friend", context: "male"))
                    Text(t("common:progress", done: self.done(), total: total))
                    for task in tasks { Text(t("home:greeting", name: task.label)) }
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
    assert_eq!(names, ["t_common_n_items", "t_home_greeting", "t_home_friend", "t_common_progress"], "{names:?}");
    let rust = twinui_dsl::rust::emit(&screen).to_string();
    assert!(rust.contains("fn t_common_n_items (& self) -> :: std :: string :: String"), "{rust}");
    assert!(rust.contains(":: twinui :: i18n :: format (\"common:nItems\" , & [(\"count\" , :: twinui :: __private :: arg (& (items . len ())))])"), "{rust}");
    // A getter named bare is called.
    assert!(rust.contains("(\"total\" , :: twinui :: __private :: arg (& (self . total ())))"), "{rust}");
    // The row's is a field of the row record the list is shown as (decision D10d).
    assert!(rust.contains("fn expr_rows_tasks (& self)") && rust.contains("t_home_greeting_2 : self . t_home_greeting_2 (item , index)"), "{rust}");
    // The catalog's files are watched.
    assert!(rust.contains("home.json"), "{rust}");
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert!(kotlin.contains("translated(\"support:call\")") && kotlin.contains("store.tCommonNItems"), "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    assert!(swift.contains("translated(\"home:welcome\")") && swift.contains("store.tHomeGreeting"), "{swift}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn t_in_rust_has_the_same_checks() {
    let dir = catalog_crate("macro");
    let expand = |tokens| twinui_dsl::i18n::expand_t(tokens, Some(&dir)).to_string();
    assert_eq!(expand(quote!("home:greeting", name = user.name)), ":: twinui :: i18n :: format (\"home:greeting\" , & [(\"name\" , :: twinui :: __private :: arg (& (user . name)))])");
    assert!(expand(quote!("home:greeting", name)).contains("arg (& (name))"), "`name` alone is `name = name`");
    assert!(expand(quote!("support:call")).contains("format (\"support:call\" , & [])"), "a default argument");
    let error = expand(quote!("home:welcom"));
    assert!(error.contains("compile_error") && error.contains("no `home:welcom` in the catalog (en); did you mean `home:welcome`?"), "{error}");
    let error = expand(quote!("home:greeting", nme = x));
    assert!(error.contains("`home:greeting` has no {{nme}}; did you mean `name`?") && error.contains("`home:greeting` needs `name: …`"), "{error}");
    let error = expand(quote!("common:nItems"));
    assert!(error.contains("`common:nItems` is a plural (_one, _other): give it `count: …`"), "{error}");
    let error = expand(quote!("home:greeting", name: x));
    assert!(error.contains("t! takes `name = value` (a view's t() takes `name: value`)"), "{error}");
    // The catalog, compiled in: every locale, flattened and sorted, the files watched.
    let catalog = twinui_dsl::i18n::expand_catalog(quote!(), Some(&dir)).to_string();
    assert!(catalog.contains("keys : \"common:nItems_onecommon:nItems_othercommon:progresshome:friend_femalehome:friend_malehome:greetinghome:welcomesupport:call\""), "{catalog}");
    assert!(catalog.contains("tag : \"es\" , text : \"Bienvenida\" , ends : & [0u32 , 0u32 , 0u32 , 0u32 , 0u32 , 0u32 , 10u32 , 10u32]"), "{catalog}");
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

/// A theme dir with `theme`, as the proc macro sees CARGO_MANIFEST_DIR; the screen's errors, or
/// its Compose and SwiftUI.
fn themed(name: &str, theme: &str, tokens: proc_macro2::TokenStream) -> Result<(String, String), String> {
    let dir = std::env::temp_dir().join(format!("twinui-roles-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.toml"), theme).unwrap();
    let screen = twinui_dsl::parse_screen(tokens, Some(&dir));
    std::fs::remove_dir_all(&dir).ok();
    let screen = screen.map_err(|e| e.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    Ok((twinui_dsl::kotlin::emit(&screen, &options), twinui_dsl::swift::emit(&screen)))
}

fn theme_at(name: &str, theme: &str) -> Result<twinui_dsl::theme::Theme, String> {
    let dir = std::env::temp_dir().join(format!("twinui-roles-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.toml"), theme).unwrap();
    let theme = twinui_dsl::theme::Theme::load(&dir);
    std::fs::remove_dir_all(&dir).ok();
    theme
}

const ROLES: &str = "[palette]\nwhite = \"#FFFFFF\"\nindigo = { 50 = \"#EEF0FB\", 300 = \"#9AA5E8\", 700 = \"#4A55B8\", 900 = \"#262C6E\" }\nteal = { 500 = \"#1F9E8F\" }\n\
    [colors]\nprimary = { light = \"indigo.900\", dark = \"indigo.300\" }\non_primary = \"white\"\ntext = \"#1C1E26\"\n\
    surface = \"white\"\nborder = \"#DDE1EA\"\naccent = { light = \"teal.500\", on = \"on_primary\" }\nwash = \"white@40%\"\n\
    [look.compact]\npadding = 6\nradius = 4\n[look.tinted]\nradius = 8\nbackground = \"indigo.300@20%\"\n";

#[test]
fn views_name_roles_not_the_palette() {
    // `white` is the palette's; the roles that are white are named (decisions D11g).
    let message = themed("palette-white", ROLES, quote! {
        struct S { n: i32 }
        view { Column { Text("x", color: white) } }
    })
    .unwrap_err();
    assert!(message.contains("`color: white` names theme.toml's palette (`white`); views name roles: the roles `on_primary`, `surface` are that color"), "{message}");
    // `indigo_50` for `indigo.50`: no role is only that color, so add one.
    let message = themed("palette-scale", ROLES, quote! {
        struct S { n: i32 }
        view { Column { Card(background: indigo_50) { Text("x") } } }
    })
    .unwrap_err();
    assert!(message.contains("names theme.toml's palette (`indigo.50`); views name roles: add a role"), "{message}");
    // A look's palette color is the look's, not a name a view can use.
    let message = themed("palette-private", ROLES, quote! {
        struct S { n: i32 }
        view { Column { Card(background: palette_indigo_300_a20) { Text("x") } } }
    })
    .unwrap_err();
    assert!(message.contains("takes a color role from theme.toml [colors]") && !message.contains("available: border, on_primary, palette"), "{message}");
    // Roles resolve the palette, alphas of it included.
    let theme = theme_at("palette-values", ROLES).unwrap();
    assert_eq!(theme.colors["primary"], (0xFF262C6E, 0xFF9AA5E8));
    assert_eq!(theme.colors["wash"], (0x66FFFFFF, 0x66FFFFFF));
    assert_eq!(theme.colors["palette_indigo_300_a20"], (0x339AA5E8, 0x339AA5E8));
    assert!(!theme.dynamic_color, "a theme with colors keeps the wallpaper's out");
    for (bad, says) in [
        ("[colors]\nink = \"indigo.950\"\n", "is \"#RRGGBB\", \"#AARRGGBB\" or a [palette] name"),
        ("[palette]\nink = \"#000000\"\n[colors]\nink = \"ink\"\n", "both a [palette] color and a role"),
        ("[colors]\nink = { light = \"#000000\", on = \"paper\" }\n", "`on` names a role in [colors]"),
        ("[look.x]\nbackground = \"indigo.1\"\n", "not a [palette] color"),
        ("[field]\nstyle = \"body\"\n", "[field] is now [defaults.TextField]"),
        ("[text]\nbig = { size = 60, max_scale = 0.5 }\n", "max_scale is more than 1"),
        ("[platform]\nwallpaper = true\n", "the platform section has dynamic_color"),
    ] {
        let message = theme_at("bad-theme", bad).err().unwrap_or_default();
        assert!(message.contains(says), "{bad}: {message}");
    }
}

#[test]
fn looks_stack_and_the_element_wins() {
    let (kotlin, _) = themed("looks", ROLES, quote! {
        struct S { n: i32 }
        view { Column {
            Card(look: [compact, tinted], id: "both") { Text("x") }
            Card(look: [tinted, compact], radius: 2, id: "own") { Text("x") }
        } }
    })
    .unwrap();
    // The later look's radius, the earlier's padding; the element's radius over both.
    assert!(kotlin.contains("testTag(\"both\").clip(RoundedCornerShape(8.dp)).background(Tokens.paletteIndigo300A20).padding(6.dp)"), "{kotlin}");
    assert!(kotlin.contains("testTag(\"own\").clip(RoundedCornerShape(2.dp)).background(Tokens.paletteIndigo300A20).padding(6.dp)"), "{kotlin}");
    let message = themed("looks-bad", ROLES, quote! {
        struct S { n: i32 }
        view { Column { Card(look: [compact, nope]) { Text("x") } } }
    })
    .unwrap_err();
    assert!(message.contains("no look `nope` in theme.toml"), "{message}");
}

#[test]
fn defaults_read_the_roles() {
    let (kotlin, swift) = themed("roles", ROLES, quote! {
        struct S { progress: f64 }
        view { Column {
            Card(id: "plain") { Text("on surface") }
            Card(background: accent, id: "filled") { Text("on accent") Icon("star.fill", decorative: true) }
            Card(background: accent, border: border, id: "edged") { Text("x", color: primary) }
            Progress(progress)
        } }
    })
    .unwrap();
    // A Card that names no fill is the surface, edged in border; one that names a fill has no
    // edge unless it names one (D11f); spacing 0 (D3).
    assert!(kotlin.contains("testTag(\"plain\").clip(RoundedCornerShape(12.dp)).background(Tokens.surface).border(1.dp, Tokens.border, RoundedCornerShape(12.dp))"), "{kotlin}");
    assert!(kotlin.contains("testTag(\"filled\").clip(RoundedCornerShape(12.dp)).background(Tokens.accent).padding(16.dp)"), "{kotlin}");
    assert!(kotlin.contains("testTag(\"edged\").clip(RoundedCornerShape(12.dp)).background(Tokens.accent).border(1.dp, Tokens.border"), "{kotlin}");
    assert!(kotlin.contains("verticalArrangement = Arrangement.spacedBy(0.dp)"), "{kotlin}");
    // Content: `text` on the surface, the fill's `on` inside a filled card, the view's own over both.
    let text = |what: &str| kotlin.split(&format!("text = \"{what}\",")).nth(1).unwrap().lines().find(|l| l.contains("color =")).unwrap().trim().to_string();
    assert_eq!(text("on surface"), "color = Tokens.text,", "{kotlin}");
    assert_eq!(text("on accent"), "color = Tokens.onPrimary,", "{kotlin}");
    assert_eq!(text("x"), "color = Tokens.primary,", "{kotlin}");
    assert!(kotlin.contains("tint = Tokens.onPrimary,"), "the icon on the fill: {kotlin}");
    assert!(kotlin.contains(".background(Tokens.primary))"), "Progress in primary: {kotlin}");
    assert!(swift.contains(".foregroundStyle(Tokens.onPrimary)"), "{swift}");
}

#[test]
fn roles_reach_the_platform() {
    let theme = theme_at("platform", &format!("{ROLES}[text]\nbody = {{ size = 16, line = 24 }}\nhighlight = {{ size = 40, line = 48, weight = \"bold\", max_scale = 1.5 }}\n")).unwrap();
    let kotlin = twinui_dsl::theme::emit_kotlin(&theme, "p");
    for line in ["primary = primary,", "onPrimary = onPrimary,", "surfaceContainerHigh = surface,", "onSurface = text,", "outline = border,", "bodyLarge = body,", "bodyMedium = body,", "const val DYNAMIC_COLOR = false"] {
        assert!(kotlin.contains(line), "{line}: {kotlin}");
    }
    // The highlight stops growing at 1.5 times.
    assert!(kotlin.contains("val highlight: TextStyle @Composable get() = dev.twinui.runtime.cappedTextStyle(TextStyle(fontSize = 40.sp"), "{kotlin}");
    assert!(kotlin.contains(", 1.5f)"), "{kotlin}");
    let swift = twinui_dsl::theme::emit_swift(&theme);
    assert!(swift.contains("static let body = TwinFont(size: 16, line: 24, weight: .regular, tracking: 0, relativeTo: .callout, maxScale: nil)"), "{swift}");
    assert!(swift.contains("static let highlight = TwinFont(size: 40, line: 48, weight: .bold, tracking: 0, relativeTo: .largeTitle, maxScale: 1.5)"), "{swift}");
    assert!(swift.contains("static let tint: Color? = Tokens.primary"), "{swift}");
    // A theme without colors keeps the platform's (and the wallpaper's).
    let bare = twinui_dsl::theme::emit_kotlin(&theme_at("platform-bare", "[spacing]\nsm = 8\n").unwrap(), "p");
    assert!(bare.contains("const val DYNAMIC_COLOR = true") && bare.contains("fun colorScheme(base: ColorScheme): ColorScheme = base\n"), "{bare}");
}

/// A component that takes children, a named slot and an optional one, for the slot errors.
fn with_slots(view: proc_macro2::TokenStream) -> String {
    errors(quote! {
        struct S { name: String, shown: bool }
        impl S { fn close(&mut self) {} }
        component Heading(words) { Text(words) }
        component Section(title) { Column { Text(title) children } }
        component Dialog(title, top, foot?) {
            Column { top Text(title) children foot }
        }
        view { Column { #view } }
    })
}

#[test]
fn children_for_a_component_without_a_slot() {
    let message = with_slots(quote! { Heading(words: "Hi") { Text(name) } });
    assert!(message.contains("Heading takes no children: its body has no `children`"), "{message}");
}

#[test]
fn a_component_needs_its_children() {
    let message = with_slots(quote! { Section(title: "A") });
    assert!(message.contains("Section needs children") && message.contains("`children?`"), "{message}");
}

#[test]
fn a_named_slot_left_empty() {
    let message = with_slots(quote! { Dialog(title: "A") { Text(name) } });
    assert!(message.contains("Dialog needs `top { … }`") && message.contains("`top?`"), "{message}");
    assert!(!message.contains("foot"), "foot is optional: {message}");
}

#[test]
fn a_slot_that_isnt_there() {
    let message = with_slots(quote! { Dialog(title: "A") { topp { Text(name) } Text(name) } });
    assert!(message.contains("Dialog has no slot `topp`; did you mean `top`?") && message.contains("its slots: top, foot"), "{message}");
}

#[test]
fn a_parameter_given_as_a_block_or_a_slot_as_an_argument() {
    let message = with_slots(quote! { Dialog(title: "A", top: name) { title { Text(name) } } });
    assert!(message.contains("`top` is Dialog's slot: give it as a block"), "{message}");
    assert!(message.contains("`title` is a parameter of Dialog, not a slot: pass it as `title: …`"), "{message}");
}

#[test]
fn a_slot_filled_twice() {
    let message = with_slots(quote! { Dialog(title: "A") { top { Text(name) } top { Text(name) } Text(name) } });
    assert!(message.contains("`top { … }` is given twice"), "{message}");
}

#[test]
fn children_outside_a_component() {
    let message = with_slots(quote! { children });
    assert!(message.contains("`children` goes in a component's body"), "{message}");
}

#[test]
fn a_component_with_children_given_no_children_slot() {
    let message = errors(quote! {
        struct S { name: String }
        component Frame(top) { Column { top } }
        view { Frame { top { Text(name) } Text(name) } }
    });
    assert!(message.contains("Frame has no `children`; its children go in its slots: `top { … }`"), "{message}");
}

#[test]
fn slots_misused_in_the_definition() {
    let message = errors(quote! {
        struct S { name: String }
        component Twice(title) { Column { children Text(title) children } }
        component Valued(top) { Column { top Text(top) } }
        component Dressed() { Column { children(gap: 4) } }
        component Bare() { children }
        view { Text(name) }
    });
    assert!(message.contains("`children` is in Twice twice: a slot's children go in one place"), "{message}");
    assert!(message.contains("`top` is Valued's slot (it's written as an element in the body), so it can't be a value too"), "{message}");
    assert!(message.contains("`children` is Dressed's slot: write it alone (`children`)"), "{message}");
    assert!(message.contains("Bare's root can't be its slot `children`"), "{message}");
}

#[test]
fn shared_components_report_their_slot_mistakes() {
    let error = twinui_dsl::parse_components(quote! {
        component Twice() { Column { children children } }
    })
    .unwrap_err();
    assert!(error.to_string().contains("`children` is in Twice twice"), "{error}");
}

#[test]
fn components_rs_is_a_module_of_the_crate() {
    let dir = std::env::temp_dir().join(format!("twinui-loose-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/components.rs"), "twinui::components! {\n    component Heading(words) { Text(words) }\n}\n").unwrap();
    std::fs::write(dir.join("src/lib.rs"), "mod screens;\n").unwrap();
    let screen = || twinui_dsl::parse_screen(quote! { struct S { n: i32 } view { Heading(words: "x") } }, Some(&dir));
    let message = match screen() {
        Ok(_) => panic!("expected an error"),
        Err(e) => e.to_string(),
    };
    assert!(message.contains("src/components.rs isn't a module of the crate: add `mod components;` to src/lib.rs"), "{message}");
    std::fs::write(dir.join("src/lib.rs"), "mod screens;\npub(crate) mod components;\n").unwrap();
    assert!(screen().is_ok());
    std::fs::remove_dir_all(&dir).ok();
}

/// A Modal is over the whole screen: not in a row, written there or as a component's root.
#[test]
fn a_modal_in_a_row_is_an_error() {
    let message = errors(quote! {
        struct S { names: Vec<String>, open: bool }
        view { Column { List(names) |name, index| { Text(name) Modal(shown: open) { Text("x") } } } }
    });
    assert!(message.contains("a Modal can't be in a `for` or a List row"), "{message}");

    let message = errors(quote! {
        struct S { names: Vec<String>, open: bool }
        component Sheet(shown) { Modal(shown: shown) { children } }
        view { Column { for name, index in names { Sheet(shown: open) { Text(name) } } } }
    });
    assert!(message.contains("a Modal can't be in a `for` or a List row"), "{message}");
}

#[test]
fn tabs_are_a_whole_view() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Column { Tabs { Tab(A, title: "A", icon: "house") Tab(B, title: "B", icon: "house") } } }
    });
    assert!(message.contains("Tabs is a screen's whole view"), "{message}");
    let message = errors(quote! {
        struct S { n: i32 }
        view { Column { Tab(A, title: "A", icon: "house") } }
    });
    assert!(message.contains("a Tab goes in Tabs"), "{message}");
}

#[test]
fn tabs_hold_tabs_with_a_title_and_an_icon() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Tabs { Text("x") Tab(A, icon: "house") Tab(B, title: "B") Tab(C, title: "C", icon: "nope") } }
    });
    assert!(message.contains("Tabs holds Tabs only"), "{message}");
    assert!(message.contains("a Tab needs `title:`"), "{message}");
    assert!(message.contains("a Tab needs `icon:`"), "{message}");
    assert!(message.contains("no icon \"nope\""), "{message}");
}

#[test]
fn a_tab_is_one_screen_once() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Tabs { Tab(A, title: "A", icon: "house") Tab(A, title: "B", icon: "house") Tab(S, title: "S", icon: "house") } }
    });
    assert!(message.contains("A is a tab already"), "{message}");
    assert!(message.contains("a tab screen can't be one of its own tabs"), "{message}");
    let message = errors(quote! {
        struct S { n: i32 }
        view { Tabs { Tab(A, title: "A", icon: "house") } }
    });
    assert!(message.contains("Tabs needs at least two Tabs"), "{message}");
}

#[test]
fn a_tab_has_no_children_id_or_back() {
    let message = errors(quote! {
        struct S { n: i32 }
        impl S { fn back(&mut self) {} }
        view(on_back: back) { Tabs { Tab(A, title: "A", icon: "house", id: "a") { Text("x") } Tab(B, title: "B", icon: "house") } }
    });
    assert!(message.contains("a Tab has no children"), "{message}");
    assert!(message.contains("Tab has no argument `id`"), "{message}");
    assert!(message.contains("`on_back:` goes on those"), "{message}");
}

#[test]
fn a_badge_shows_what_a_text_shows() {
    let message = errors(quote! {
        struct S { flags: Vec<String> }
        view { Tabs { Tab(A, title: "A", icon: "house", badge: flags) Tab(B, title: "B", icon: "house") } }
    });
    assert!(!message.is_empty(), "{message}");
}

#[test]
fn a_checked_row_needs_the_action_that_toggles_it() {
    let message = errors(quote! {
        struct S { done: bool }
        view { Row(checked: done) { Text("Step") } }
    });
    assert!(message.contains("`checked:` makes it a checkbox that its `action:` toggles, and it has none"), "{message}");
}

#[test]
fn checked_takes_a_bool() {
    let message = errors(quote! {
        struct S { done: i32 }
        impl S { fn flip(&mut self) {} }
        view { Row(checked: done, action: flip) { Text("Step") } }
    });
    assert!(message.contains("`checked:`") && message.contains("bool"), "{message}");
}

#[test]
fn a_span_goes_only_in_a_text() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Column { Span("Alone") } }
    });
    assert!(message.contains("a Span goes in a Text's block"), "{message}");
}

#[test]
fn a_text_block_holds_only_spans() {
    let message = errors(quote! {
        struct S { n: i32 }
        view { Text { Span("Words") Icon("star.fill", decorative: true) } }
    });
    assert!(message.contains("a Text's block holds Spans (and `for` and `if` around them), not Icon"), "{message}");
}

#[test]
fn custom_actions_are_named_pairs() {
    let message = errors(quote! {
        struct S { n: i32 }
        impl S { fn go(&mut self) {} }
        view { Row(actions: [go]) { Text("x") } }
    });
    assert!(message.contains("`actions:` takes `[(\"Name\", action), …]`"), "{message}");
}

#[test]
fn a_sheet_needs_its_dismissal() {
    let message = errors(quote! {
        struct S { up: bool }
        view { Column { Modal(shown: up, sheet: true) { Text("x") } } }
    });
    assert!(message.contains("a sheet is dragged down to dismiss it: give it `on_dismiss:`"), "{message}");
}

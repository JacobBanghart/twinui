//! The Rust side of a screen: the state struct and its impl as written, plus a UniFFI object
//! (`<Name>Model`) that owns the state, exposes what the view reads and calls, and tells the
//! native stores when anything changed. The SwiftUI and Compose code from `swift`/`kotlin`
//! call exactly these methods.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::spanned::Spanned;

use crate::check::{Getter, Partial, Screen, TokenDoc, TokenKind, ValueType, ViewRef};

pub fn emit(screen: &Screen) -> TokenStream {
    let name = &screen.name;
    let (item_struct, params) = route_params(&screen.item_struct);
    let item_struct = &item_struct;
    let item_impl = &screen.item_impl;
    let model = format_ident!("{}Model", name);
    let observer = format_ident!("{}Observer", name);
    let shared = format_ident!("__TWINUI_SHARED_{}", name.to_string().to_uppercase());
    let route_name = name.to_string();
    let reentry = format!("{name}Model::update called while one of {name}'s own actions runs; change `self` there instead");
    let read_reentry = format!("{name}Model read while one of {name}'s own actions or reads runs; use `self` there instead");
    let private = quote!(::twinui::__private);

    let derive_default = if derives_default(item_struct) { quote!() } else { quote!(#[derive(Default)]) };

    // Records: UniFFI records (Kotlin data classes, Swift structs); compared and cloned for
    // change notification. One the state holds (a form) stays in Rust, compared with `==` to
    // tell whether it was edited.
    let records = screen.records.iter().map(|record| {
        let item = &record.item;
        let wanted: &[&str] = if record.held { &["Clone", "PartialEq", "Debug", "Default"] } else { &["Clone", "PartialEq", "Debug"] };
        let missing: Vec<TokenStream> = wanted
            .iter()
            .filter(|d| !derives(item, d))
            .map(|d| {
                let d = format_ident!("{}", d);
                quote!(#d)
            })
            .collect();
        let uniffi = (!record.held).then(|| quote!(::uniffi::Record,));
        quote! {
            #[derive(#uniffi #(#missing),*)]
            #item
        }
    });

    // Every value the native stores show, taken before and after an action, so they're told
    // exactly which changed. Lists aren't in it: each has a shadow (twinui::list) that finds
    // the rows that changed without cloning the whole list.
    let snapshot = format_ident!("{}Snapshot", name);
    let lists = format_ident!("{}Lists", name);
    let list_fields: Vec<_> = screen.fields.iter().filter(|f| f.ty.is_list()).collect();
    let snapshot_fields = screen
        .fields
        .iter()
        .filter(|f| !f.ty.is_list())
        .map(|f| (f.name.clone(), f.ty))
        .chain(screen.getters.iter().map(|g| (g.name.clone(), g.ty)));
    let snapshot_decls = snapshot_fields.clone().map(|(field, ty)| {
        let ty = state_type(ty, screen);
        quote!(#field: #ty,)
    });
    let snapshot_takes = screen
        .fields
        .iter()
        .filter(|f| !f.ty.is_list())
        .map(|f| {
            let (field, path) = (&f.name, &f.path);
            quote!(#field: ::std::clone::Clone::clone(&state.#(#path).*),)
        })
        .chain(screen.getters.iter().map(|g| {
            let getter = &g.name;
            let value = read_getter(g);
            let site = site(name, "getter", getter);
            quote!(#getter: { #site #value },)
        }));
    // What a change of language re-sends: every shown value, and each list whose rows it changed
    // (a row expression's value is in its row, so the shadow finds it).
    let all_names: Vec<String> = snapshot_fields.clone().map(|(field, _)| field.to_string()).collect();
    // In the order they're declared, fields then getters, as the stores are told.
    let snapshot_diffs = screen
        .fields
        .iter()
        .map(|f| (f.name.clone(), Some(&f.path), f.ty))
        .chain(screen.getters.iter().map(|g| (g.name.clone(), None, g.ty)))
        .map(|(field, path, ty)| {
            let label = field.to_string();
            let differs = match path {
                Some(path) if ty.is_list() => {
                    let rows = rows_of(screen, &field, path);
                    quote!(lists.#field.sync(&#rows))
                }
                _ => quote!(self.#field != before.#field),
            };
            quote! {
                if #differs {
                    changed.push(::std::string::String::from(#label));
                }
            }
        });
    let list_refreshes = list_fields.iter().map(|f| {
        let (field, label) = (&f.name, f.name.to_string());
        let rows = rows_of(screen, field, &f.path);
        quote! {
            if lists.#field.sync(&#rows) {
                names.push(::std::string::String::from(#label));
            }
        }
    });
    let list_decls = list_fields.iter().map(|f| {
        let (field, ty) = (&f.name, list_item_type(f.ty, screen));
        quote!(#field: ::twinui::list::Shadow<#ty>,)
    });
    let list_inits = list_fields.iter().map(|f| {
        let rows = rows_of(screen, &f.name, &f.path);
        let field = &f.name;
        quote!(#field: ::twinui::list::Shadow::new(&#rows),)
    });
    // A list's changes as UniFFI records: the splices and the rows they insert.
    let splice = format_ident!("{}Splice", name);
    let splice_record = (!list_fields.is_empty()).then(|| {
        quote! {
            /// Replace `remove` items at `at` with the patch's next `insert` items.
            #[derive(::uniffi::Record)]
            pub struct #splice {
                pub at: u32,
                pub remove: u32,
                pub insert: u32,
            }
        }
    });
    let patch_records = list_fields.iter().map(|f| {
        let patch = patch_type(name, &f.name);
        let ty = list_item_type(f.ty, screen);
        quote! {
            /// What takes a store's copy of the list to the current version; `reset`: replace
            /// it all with `items`.
            #[derive(::uniffi::Record)]
            pub struct #patch {
                pub version: u64,
                pub reset: bool,
                pub splices: ::std::vec::Vec<#splice>,
                pub items: ::std::vec::Vec<#ty>,
            }
        }
    });
    let patch_methods = list_fields.iter().map(|f| {
        let field = &f.name;
        let method = format_ident!("{}_patch", field);
        let patch = patch_type(name, field);
        quote! {
            /// The rows that changed since the store's `have` (0: everything).
            pub fn #method(&self, have: u64) -> #patch {
                let patch = self.lists.lock().unwrap_or_else(#private::PoisonError::into_inner).#field.patch(have);
                #patch {
                    version: patch.version,
                    reset: patch.reset,
                    splices: patch.splices.into_iter().map(|s| #splice { at: s.at, remove: s.remove, insert: s.insert }).collect(),
                    items: patch.items,
                }
            }
        }
    });

    let field_methods = screen.fields.iter().map(|field| {
        let (field_name, path) = (&field.name, &field.path);
        let ty = rust_type(field.ty, screen);
        let setter = format_ident!("set_{}", field_name);
        let set = field.writable.then(|| {
            let value = lift(field.ty, quote!(value));
            quote! {
                pub fn #setter(&self, value: #ty) {
                    self.__twinui_write(|state| state.#(#path).* = #value);
                }
            }
        });
        let value = match &field.rows {
            Some(rows) => quote!(state.#rows()),
            None => lower(field.ty, quote!(::std::clone::Clone::clone(&state.#(#path).*))),
        };
        quote! {
            pub fn #field_name(&self) -> #ty {
                self.__twinui_read(|state| #value)
            }
            #set
        }
    });
    let getter_methods = screen.getters.iter().map(|getter| {
        let getter_name = &getter.name;
        let ty = rust_type(getter.ty, screen);
        let value = lower(getter.ty, read_getter(getter));
        let site = site(name, "getter", getter_name);
        quote! {
            pub fn #getter_name(&self) -> #ty {
                #site
                self.__twinui_read(|state| #value)
            }
        }
    });
    let action_methods = screen.actions.iter().map(|action| {
        let action_name = &action.name;
        let site = site(name, "action", action_name);
        let method = action_method(action);
        quote! {
            #method
        }
        .into_iter()
        .map(|tree| match tree {
            // The body's braces: the site goes first inside them.
            proc_macro2::TokenTree::Group(group) if group.delimiter() == proc_macro2::Delimiter::Brace => {
                let body = group.stream();
                proc_macro2::TokenTree::Group(proc_macro2::Group::new(proc_macro2::Delimiter::Brace, quote!(#site #body)))
            }
            other => other,
        })
        .collect::<TokenStream>()
    });
    fn action_method(action: &crate::check::Action) -> TokenStream {
        let action_name = &action.name;
        if let Some((path, value)) = &action.assigns {
            quote! {
                pub fn #action_name(&self) {
                    self.__twinui_write(|state| state.#(#path).* = ::std::string::String::from(#value));
                }
            }
        } else if action.moves {
            quote! {
                pub fn #action_name(&self, from: u32, to: u32) {
                    self.__twinui_write(|state| state.#action_name(from, to));
                }
            }
        } else if action.with_index {
            quote! {
                pub fn #action_name(&self, index: u32) {
                    self.__twinui_write(|state| state.#action_name(index));
                }
            }
        } else {
            quote! {
                pub fn #action_name(&self) {
                    self.__twinui_write(|state| state.#action_name());
                }
            }
        }
    }

    let canvas_fields = screen.canvases.iter().map(|canvas| {
        let field = format_ident!("canvas_{}", canvas.index);
        let ty = format_ident!("{}Canvas{}", name, canvas.index);
        quote!(#field: #private::Arc<#ty>,)
    });
    let canvas_inits = screen.canvases.iter().map(|canvas| {
        let field = format_ident!("canvas_{}", canvas.index);
        let ty = format_ident!("{}Canvas{}", name, canvas.index);
        quote!(#field: #private::Arc::new(#ty::new(#private::Arc::clone(&state))),)
    });
    let canvas_accessors = screen.canvases.iter().map(|canvas| {
        let field = format_ident!("canvas_{}", canvas.index);
        let ty = format_ident!("{}Canvas{}", name, canvas.index);
        quote! {
            pub fn #field(&self) -> #private::Arc<#ty> {
                #private::Arc::clone(&self.#field)
            }
        }
    });
    let prelude = crate::SHADER_PRELUDE;
    let canvas_objects = screen.canvases.iter().map(|canvas| {
        let ty = format_ident!("{}Canvas{}", name, canvas.index);
        let uniforms = &canvas.uniforms;
        let animate = match &canvas.animate {
            None => quote!(true),
            Some(crate::check::Animate::Field(field)) => quote!(state.#field),
            Some(crate::check::Animate::Method(method)) => quote!(state.#method()),
        };
        let shader_path = &canvas.shader;
        let label = format!("{name} canvas {}", canvas.index);
        quote! {
            /// A GPU surface the native host embeds (SurfaceView on Android, CAMetalLayer on
            /// iOS); every frame it draws the shader with the screen's current uniforms.
            #[derive(::uniffi::Object)]
            pub struct #ty {
                state: #private::Arc<#private::Mutex<#name>>,
                canvas: ::twinui::canvas::ShaderCanvas,
            }

            impl #ty {
                const SHADER: &'static str = concat!(
                    #prelude,
                    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", #shader_path)),
                );

                fn new(state: #private::Arc<#private::Mutex<#name>>) -> Self {
                    Self { state, canvas: ::twinui::canvas::ShaderCanvas::new(#label, Self::SHADER) }
                }
            }

            #[::uniffi::export]
            impl #ty {
                /// Takes ownership of an `ANativeWindow*` (from `TwinNative.windowFromSurface`).
                pub fn attach_android(&self, window: u64, width: u32, height: u32) -> bool {
                    self.canvas.attach_android(window, width, height)
                }

                /// Draws into a `CAMetalLayer*` the caller keeps alive until `detach`.
                pub fn attach_apple(&self, layer: u64, width: u32, height: u32) -> bool {
                    self.canvas.attach_apple(layer, width, height)
                }

                pub fn resize(&self, width: u32, height: u32) {
                    self.canvas.resize(width, height);
                }

                /// Draws a frame if anything changed or it animates; returns whether to keep
                /// asking for frames (false: wait until the screen's state changes).
                pub fn render(&self, time: f64) -> bool {
                    let (user, animate) = {
                        let state = self.state.lock().unwrap_or_else(#private::PoisonError::into_inner);
                        (state.#uniforms(), #animate)
                    };
                    self.canvas.render(time, user, animate)
                }

                pub fn detach(&self) {
                    self.canvas.detach();
                }
            }
        }
    });

    // Files the checks read: cargo rebuilds the screen when they change.
    let theme_watch = screen.has_theme.then(|| quote! {
        const _: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/theme.toml"));
    });
    let components_watch = screen.has_components.then(|| quote! {
        const _: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/components.rs"));
    });
    let catalog_watch = screen.catalog_files.iter().map(|file| {
        let path = file.display().to_string();
        quote! { const _: &str = include_str!(#path); }
    });
    let asset_watch = screen.assets().into_iter().map(|asset| {
        let path = format!("/assets/{}", asset.file);
        quote! { const _: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), #path)); }
    });

    let editor = view_refs(name, &screen.refs, &screen.tokens, &screen.components);
    // The view's Rust expressions, as methods of the state: rustc checks them in place.
    let exprs = &screen.exprs;
    let expr_impl = (!exprs.is_empty()).then(|| quote!(impl #name { #(#exprs)* }));

    let route = route(screen, &params, &model);
    let arrive_after = (!params.is_empty()).then(|| quote! {
        // Parameters that came while this was running (its own action pushed the screen again).
        self.__twinui_arrive();
    });
    let receive = (!params.is_empty()).then(|| quote! {
        ::twinui::navigation::__receive(#route_name, || {
            #model::shared();
        });
    });
    let arrive_shared = (!params.is_empty()).then(|| quote!(model.__twinui_arrive();));
    let saved_register = saved(&screen.item_struct, &route_name);

    quote! {
        #editor
        #theme_watch
        #components_watch
        #(#asset_watch)*
        #(#catalog_watch)*

        #derive_default
        #item_struct

        #(#records)*
        #splice_record
        #(#patch_records)*

        #item_impl
        #expr_impl

        /// Told after every change to the screen's state; the generated SwiftUI and Compose
        /// stores implement it and re-read what they show.
        #[::uniffi::export(with_foreign)]
        pub trait #observer: Send + Sync {
            /// `names`: the values that changed (fields and methods the view shows, by their
            /// Rust names). Empty when only unshown state changed; a canvas may still need it.
            fn changed(&self, names: ::std::vec::Vec<::std::string::String>);
        }

        #[allow(dead_code)]
        struct #snapshot {
            #(#snapshot_decls)*
        }

        impl #snapshot {
            #[allow(unused_variables)]
            fn take(state: &#name) -> Self {
                Self { #(#snapshot_takes)* }
            }

            #[allow(unused_mut, unused_variables)]
            fn changed_since(&self, before: &Self, state: &#name, lists: &mut #lists) -> ::std::vec::Vec<::std::string::String> {
                let mut changed = ::std::vec::Vec::new();
                #(#snapshot_diffs)*
                changed
            }
        }

        /// Each list the view shows, as the native stores last saw it.
        struct #lists {
            #(#list_decls)*
        }

        impl #lists {
            #[allow(unused_variables)]
            fn new(state: &#name) -> Self {
                Self { #(#list_inits)* }
            }
        }

        /// The screen's state, owned by Rust and shared with the native UI.
        #[derive(::uniffi::Object)]
        pub struct #model {
            state: #private::Arc<#private::Mutex<#name>>,
            lists: #private::Mutex<#lists>,
            observers: #private::Mutex<::std::vec::Vec<#private::Arc<dyn #observer>>>,
            #(#canvas_fields)*
        }

        // Named so they can't clash with what the view exports (a field `read`, an action `write`).
        impl #model {
            /// The state; a panic that left it half-changed stops here, with that panic's line,
            /// rather than every later read and action panicking again.
            fn __twinui_lock(&self) -> ::std::sync::MutexGuard<'_, #name> {
                self.state.lock().unwrap_or_else(|_| #private::poisoned(#route_name))
            }

            fn __twinui_read<R>(&self, f: impl FnOnce(&#name) -> R) -> R {
                // Inside one of its own actions or reads, this thread holds the lock already:
                // say so, rather than deadlock.
                if #private::is_writing(self as *const Self as usize) {
                    panic!(#read_reentry);
                }
                let _reading = #private::writing(self as *const Self as usize);
                f(&self.__twinui_lock())
            }

            fn __twinui_write(&self, f: impl FnOnce(&mut #name)) {
                let changed = {
                    let _writing = #private::writing(self as *const Self as usize);
                    let mut state = self.__twinui_lock();
                    let before = #snapshot::take(&state);
                    f(&mut state);
                    let mut lists = self.lists.lock().unwrap_or_else(#private::PoisonError::into_inner);
                    #snapshot::take(&state).changed_since(&before, &state, &mut lists)
                };
                // Outside the state lock: observers read the state back.
                let observers = self.observers.lock().unwrap_or_else(#private::PoisonError::into_inner).clone();
                for observer in observers {
                    observer.changed(changed.clone());
                }
                #arrive_after
            }

            /// The state, for Rust callers (tests, other Rust code).
            pub fn with_state<R>(&self, f: impl FnOnce(&#name) -> R) -> R {
                self.__twinui_read(f)
            }

            /// Changes the state from outside the screen's own actions (another screen's
            /// action, background work); the screen updates as after an action. From another
            /// thread it waits for an action running on the UI thread to finish.
            pub fn update(&self, f: impl FnOnce(&mut #name)) {
                // From one of its own actions, this thread holds the lock already: say so,
                // rather than deadlock.
                if #private::is_writing(self as *const Self as usize) {
                    panic!(#reentry);
                }
                self.__twinui_write(f);
            }
        }

        impl #private::Refresh for #model {
            #[allow(unused_mut, unused_variables)]
            fn refresh(&self) {
                // In one of its own actions (one that chose a language) this thread is changing
                // the state: that action's own change tells the stores.
                if #private::is_writing(self as *const Self as usize) {
                    return;
                }
                let mut names: ::std::vec::Vec<::std::string::String> = ::std::vec![#(::std::string::String::from(#all_names)),*];
                {
                    let _writing = #private::writing(self as *const Self as usize);
                    let state = self.__twinui_lock();
                    let mut lists = self.lists.lock().unwrap_or_else(#private::PoisonError::into_inner);
                    #(#list_refreshes)*
                }
                let observers = self.observers.lock().unwrap_or_else(#private::PoisonError::into_inner).clone();
                for observer in observers {
                    observer.changed(names.clone());
                }
            }
        }

        static #shared: #private::OnceLock<#private::Arc<#model>> = #private::OnceLock::new();

        /// Finished work (twinui::task) updates the screen's one model.
        impl ::twinui::task::Screen for #name {
            fn update(f: impl FnOnce(&mut Self)) {
                #model::shared().update(f);
            }
        }

        #route


        #[::uniffi::export]
        impl #model {
            /// The process's one model for this screen: what the native screen shows, and what
            /// other screens' actions update.
            #[uniffi::constructor]
            pub fn shared() -> #private::Arc<Self> {
                let model = #private::Arc::clone(#shared.get_or_init(|| {
                    let model = Self::new();
                    // A new language re-reads everything the screen shows.
                    #private::refresh_on_language(model.clone());
                    #saved_register
                    #receive
                    model
                }));
                #arrive_shared
                model
            }

            /// A model of its own (tests); the app's screens use [`Self::shared`].
            #[uniffi::constructor]
            pub fn new() -> #private::Arc<Self> {
                // A panic in the screen's code: one line saying where, then a crash.
                #private::install_panic_hook();
                let initial = <#name as ::std::default::Default>::default();
                let lists = #private::Mutex::new(#lists::new(&initial));
                let state = #private::Arc::new(#private::Mutex::new(initial));
                #private::Arc::new(Self {
                    lists,
                    #(#canvas_inits)*
                    state,
                    observers: #private::Mutex::new(::std::vec::Vec::new()),
                })
            }

            pub fn observe(&self, observer: #private::Arc<dyn #observer>) {
                self.observers.lock().unwrap_or_else(#private::PoisonError::into_inner).push(observer);
            }

            #(#field_methods)*
            #(#patch_methods)*
            #(#getter_methods)*
            #(#action_methods)*
            #(#canvas_accessors)*
        }

        #(#canvas_objects)*
    }
}

/// For the editor alone (`cfg(rust_analyzer)`; the compiler never sees it): a use of
/// everything the view names, each spanned where the view wrote it, so rust-analyzer can hover
/// it (a field's type and docs, an element's or attribute's docs from `twinui::view`, a token's
/// values), jump to it and rename it with the Rust around it. A name that doesn't resolve is
/// still used where it's written (`state.tim`, `Card::rad`), so completion at a half-typed name
/// has a place to complete. It comes first in the expansion, the same whether the screen checks
/// or not, which completion also relies on (it compares the two expansions).
pub fn view_refs(name: &syn::Ident, refs: &[ViewRef], tokens: &[TokenDoc], components: &[syn::Ident]) -> TokenStream {
    let view = quote!(::twinui::view);
    let uses = refs.iter().map(|r| match r {
        ViewRef::StateField(field) => quote!(let _ = &state.#field;),
        ViewRef::Method(method) => quote!(let _ = #name::#method;),
        ViewRef::Unknown(n) => quote!(let _ = &state.#n;),
        ViewRef::Field(holder, field) => quote!(let _ = &state.#holder.#field;),
        ViewRef::RecordField(record, field) => quote!(let _ = |row: &#record| { let _ = &row.#field; };),
        ViewRef::Element(element) => quote!(let _ = #view::#element;),
        ViewRef::Attribute(element, attribute) => quote!(let _ = #view::#element::#attribute;),
        ViewRef::Token(kind, token) => {
            let section = token_section(*kind);
            quote!(let _ = tokens::#section::#token;)
        }
        ViewRef::Component(used) => quote!(let _ = #used;),
        // Declared by `components!` in the crate's components module (see `components_editor`).
        ViewRef::SharedComponent(used) => quote!(let _ = crate::components::#used;),
        ViewRef::Expr(method) => method.clone(),
    });
    let sections = [TokenKind::Color, TokenKind::Length, TokenKind::Text, TokenKind::Look].map(|kind| {
        let section = token_section(kind);
        let items = tokens.iter().filter(|t| t.kind == kind).map(|t| {
            let (token, doc) = (format_ident!("{}", t.name), &t.doc);
            quote!(#[doc = #doc] pub const #token: () = ();)
        });
        quote!(pub mod #section { #(#items)* })
    });
    // A component's name, declared where the screen declares it: go to definition lands there.
    let declared = components.iter().map(|c| quote!(fn #c() {}));
    quote! {
        #[cfg(rust_analyzer)]
        #[allow(dead_code, unused, non_snake_case, non_upper_case_globals, clippy::all)]
        const _: () = {
            fn view(state: &#name) {
                #(#uses)*
            }
            mod tokens { #(#sections)* }
            #(#declared)*
        };
    }
}

fn token_section(kind: TokenKind) -> syn::Ident {
    format_ident!("{}", match kind {
        TokenKind::Color => "colors",
        TokenKind::Length => "lengths",
        TokenKind::Text => "text",
        TokenKind::Look => "looks",
    })
}

/// What a screen that doesn't check expands to besides its errors: for the editor alone, its
/// struct, records and impl as written and the view's names, so the screen's Rust keeps its
/// hover and completion while the view is fixed. The compiler sees only the errors, as before.
pub fn editor(partial: &Partial) -> TokenStream {
    let Partial { name, item_struct, records, item_impl, refs, tokens, components, exprs } = partial;
    let (item_struct, _) = route_params(item_struct);
    let refs = view_refs(name, refs, tokens, components);
    let expr_impl = (!exprs.is_empty()).then(|| quote!(#[cfg(rust_analyzer)] impl #name { #(#exprs)* }));
    // Without an impl, a bare `#[cfg(rust_analyzer)]` would hide the first error after it.
    let item_impl = item_impl.as_ref().map(|item| quote!(#[cfg(rust_analyzer)] #item));
    quote! {
        #refs
        #[cfg(rust_analyzer)]
        #item_struct
        #(#[cfg(rust_analyzer)] #records)*
        #item_impl
        #expr_impl
    }
}

/// A getter's value from `state`: its method, or the view's comparison (`role == "editor"`).
fn read_getter(getter: &Getter) -> TokenStream {
    match &getter.equals {
        Some((path, value)) => quote!(state.#(#path).* == #value),
        None => {
            let name = &getter.name;
            quote!(state.#name())
        }
    }
}

/// What the state holds: its type to the native stores ([`rust_type`]), but for a day and a time.
fn state_type(ty: ValueType, screen: &Screen) -> TokenStream {
    match ty {
        ValueType::Date => quote!(::twinui::Date),
        ValueType::Time => quote!(::twinui::Time),
        _ => rust_type(ty, screen),
    }
}

/// A value of the state as the native stores get it: a day as its days since 1970-01-01, a time
/// as its minutes since midnight (Kotlin's and Swift's dates are made of those).
fn lower(ty: ValueType, value: TokenStream) -> TokenStream {
    match ty {
        ValueType::Date => quote!(::twinui::Date::days_since_epoch(#value)),
        ValueType::Time => quote!(::twinui::Time::minutes_since_midnight(#value) as i32),
        _ => value,
    }
}

/// And back, from a setter: held to what the type can be.
fn lift(ty: ValueType, value: TokenStream) -> TokenStream {
    match ty {
        ValueType::Date => quote!(::twinui::Date::from_days_since_epoch(#value)),
        ValueType::Time => quote!(::twinui::Time::from_minutes_since_midnight(#value.max(0) as u32)),
        _ => value,
    }
}

/// A value's type to UniFFI, and so to the native stores.
fn rust_type(ty: ValueType, screen: &Screen) -> TokenStream {
    match ty {
        ValueType::UInt => quote!(u32),
        ValueType::Long => quote!(i64),
        ValueType::Date | ValueType::Time => quote!(i32),
        ValueType::String => quote!(::std::string::String),
        ValueType::OptString => quote!(::std::option::Option<::std::string::String>),
        ValueType::RecordList(record) => {
            let name = &screen.records[record].name;
            quote!(::std::vec::Vec<#name>)
        }
        ValueType::Bool => quote!(bool),
        ValueType::Int => quote!(i32),
        ValueType::Double => quote!(f64),
        ValueType::StringList => quote!(::std::vec::Vec<::std::string::String>),
    }
}

/// The type of a list's items.
fn list_item_type(ty: ValueType, screen: &Screen) -> TokenStream {
    match ty {
        ValueType::RecordList(record) => {
            let name = &screen.records[record].name;
            quote!(#name)
        }
        _ => quote!(::std::string::String),
    }
}

/// `NotesNotesPatch`: the screen's name and the field's, in Pascal case.
fn patch_type(screen: &syn::Ident, field: &syn::Ident) -> syn::Ident {
    format_ident!("{}{}Patch", screen, crate::text::pascal(&field.to_string()))
}

fn derives_default(item: &syn::ItemStruct) -> bool {
    derives(item, "Default")
}

fn derives(item: &syn::ItemStruct, name: &str) -> bool {
    item.attrs.iter().any(|attr| {
        attr.path().is_ident("derive") && attr.meta.to_token_stream_string().split(|c: char| !c.is_alphanumeric()).any(|w| w == name)
    })
}

trait MetaString {
    fn to_token_stream_string(&self) -> String;
}

impl MetaString for syn::Meta {
    fn to_token_stream_string(&self) -> String {
        quote::ToTokens::to_token_stream(self).to_string()
    }
}

/// A list's value as the stores get it: the field, or its row records when the view reads
/// row expressions of it.
fn rows_of(screen: &Screen, field: &syn::Ident, path: &[syn::Ident]) -> TokenStream {
    match screen.fields.iter().find(|f| f.name == *field).and_then(|f| f.rows.as_ref()) {
        Some(rows) => quote!(state.#rows()),
        None => quote!(state.#(#path).*),
    }
}

/// Notes, for twinui's panic hook, that the code after it is `kind` `method` of the screen.
fn site(screen: &syn::Ident, kind: &str, method: &syn::Ident) -> TokenStream {
    let (screen, code) = (screen.to_string(), method.to_string());
    quote::quote_spanned! {method.span()=>
        let _running = ::twinui::__private::running(&::twinui::__private::Site {
            screen: #screen,
            kind: #kind,
            code: #code,
            file: ::core::file!(),
            line: ::core::line!(),
            column: ::core::column!(),
        });
    }
}

/// What `components!` gives the editor (`cfg(rust_analyzer)`; the compiler sees nothing): each
/// component's name as an item where it's declared, so go to definition from a screen's use
/// (`crate::components::Name`) lands there; and in each body, a use of every element and
/// attribute, spanned where it's written, so hovering them shows their docs.
pub fn components_editor(components: &[crate::ast::Component]) -> TokenStream {
    let view = quote!(::twinui::view);
    let items = components.iter().map(|component| {
        let name = &component.name;
        let mut uses = Vec::new();
        component.body.walk(&mut |node| {
            let kind = &node.kind;
            if !crate::check::ELEMENTS.contains(&kind.to_string().as_str()) {
                return;
            }
            uses.push(quote!(let _ = #view::#kind;));
            for (attribute, _) in &node.named {
                uses.push(quote!(let _ = #view::#kind::#attribute;));
            }
        });
        quote! {
            #[cfg(rust_analyzer)]
            #[allow(dead_code, non_snake_case, unused, clippy::all)]
            pub(crate) fn #name() {
                #(#uses)*
            }
        }
    });
    quote!(#(#items)*)
}

/// The model's `#[saved]` fields, as it's made: twinui::saved reads them for the platform to
/// keep, and gives them back in a new process (at once, if they were waiting for it).
fn saved(item: &syn::ItemStruct, screen: &str) -> Option<TokenStream> {
    let syn::Fields::Named(named) = &item.fields else { return None };
    let fields: Vec<&syn::Field> = named.named.iter().filter(|f| f.attrs.iter().any(|a| a.path().is_ident("saved"))).collect();
    if fields.is_empty() {
        return None;
    }
    let saves = fields.iter().map(|field| {
        let ident = field.ident.as_ref().expect("named");
        let key = ident.to_string();
        // At the field's type: rustc's error for a type that isn't Saved points there.
        quote::quote_spanned!(field.ty.span()=> (::std::string::String::from(#key), ::twinui::saved::Saved::save(&state.#ident)))
    });
    let restores = fields.iter().map(|field| {
        let ident = field.ident.as_ref().expect("named");
        let key = ident.to_string();
        quote! {
            #key => if let ::std::option::Option::Some(value) = ::twinui::saved::__value(#screen, #key, text) {
                state.#ident = value;
            },
        }
    });
    Some(quote! {
        {
            let saving = model.clone();
            let restoring = model.clone();
            ::twinui::saved::__register(
                #screen,
                move || saving.with_state(|state| ::std::vec![#(#saves),*]),
                move |fields| restoring.update(|state| {
                    for (field, text) in fields {
                        match field.as_str() {
                            #(#restores)*
                            // A field the app no longer saves.
                            _ => {}
                        }
                    }
                }),
            );
        }
    })
}

/// The state struct without its `#[param]` and `#[saved]` attributes, and the fields that had a
/// `#[param]`: the screen's route parameters.
fn route_params(item: &syn::ItemStruct) -> (syn::ItemStruct, Vec<syn::Field>) {
    let mut item = item.clone();
    let mut params = Vec::new();
    if let syn::Fields::Named(named) = &mut item.fields {
        for field in &mut named.named {
            field.attrs.retain(|attr| !attr.path().is_ident("saved"));
            let before = field.attrs.len();
            field.attrs.retain(|attr| !attr.path().is_ident("param"));
            if field.attrs.len() != before {
                params.push(field.clone());
            }
        }
    }
    (item, params)
}

/// How a screen is opened. Without parameters, its `ROUTE` (its name); a tab screen's `ROUTE`
/// also names each tab's screen. With `#[param]` fields, a `<Name>Route` struct of them (a
/// struct literal: rustc checks each one), and the model's arrival: it takes the parameters
/// that are waiting for it (see `twinui::navigation`), at once or after its own action.
fn route(screen: &Screen, params: &[syn::Field], model: &syn::Ident) -> TokenStream {
    let name = &screen.name;
    let route_name = name.to_string();
    if let Some(tabs) = &screen.tabs {
        let roots: Vec<String> = tabs.iter().map(|tab| tab.screen.to_string()).collect();
        // Each tab's screen takes no parameters: it has a plain ROUTE.
        let checks = tabs.iter().map(|tab| {
            let screen = &tab.screen;
            quote::quote_spanned!(screen.span()=> const _: &str = #screen::ROUTE;)
        });
        return quote! {
            #(#checks)*
            impl #name {
                /// This screen's route: `twinui::navigation::push(…::ROUTE)` (or `reset`). Its view
                /// is `Tabs`: each tab's screen, in order.
                pub const ROUTE: ::twinui::navigation::Tabs = ::twinui::navigation::Tabs { screen: #route_name, tabs: &[#(#roots),*] };
            }
        };
    }
    if params.is_empty() {
        return quote! {
            impl #name {
                /// This screen's route: `twinui::navigation::push(…::ROUTE)`.
                pub const ROUTE: &'static str = #route_name;
            }
        };
    }
    let vis = &screen.item_struct.vis;
    let route = format_ident!("{}Route", name);
    let doc = format!(" What opens {name}: `twinui::navigation::push({route} {{ … }})`. Its fields are {name}'s `#[param]`s, which its model gets each time the screen comes to the top, before `on_enter`.");
    let fields = params.iter().map(|field| {
        let (ident, ty) = (&field.ident, &field.ty);
        let docs = field.attrs.iter().filter(|a| a.path().is_ident("doc"));
        quote!(#(#docs)* pub #ident: #ty,)
    });
    let encode = params.iter().map(|field| {
        let ident = field.ident.as_ref().expect("named field");
        let (label, ty) = (ident.to_string(), &field.ty);
        quote::quote_spanned!(ty.span()=> (#label, <#ty as ::twinui::navigation::Param>::to_param(&route.#ident)),)
    });
    let decode = params.iter().map(|field| {
        let ident = field.ident.as_ref().expect("named field");
        let label = ident.to_string();
        quote!(state.#ident = ::twinui::navigation::__param(&args, #route_name, #label);)
    });
    quote! {
        #[doc = #doc]
        #[derive(Clone, Debug, PartialEq)]
        #vis struct #route {
            #(#fields)*
        }

        impl #route {
            /// The screen's name, as `twinui::navigation::current()` says it.
            pub const SCREEN: &'static str = #route_name;
        }

        impl ::std::convert::From<#route> for ::twinui::navigation::Route {
            fn from(route: #route) -> Self {
                ::twinui::navigation::Route::__with_args(#route_name, &[#(#encode)*])
            }
        }

        impl #model {
            /// The parameters waiting for this screen, into its state. Inside one of its own
            /// actions the state is that action's: they come when it ends.
            fn __twinui_arrive(&self) {
                if ::twinui::__private::is_writing(self as *const Self as usize) {
                    return;
                }
                if let ::std::option::Option::Some(args) = ::twinui::navigation::__arrival(#route_name) {
                    self.__twinui_write(|state| {
                        #(#decode)*
                    });
                }
            }
        }
    }
}

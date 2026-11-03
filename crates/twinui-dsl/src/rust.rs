//! The Rust side of a screen: the state struct and its impl as written, plus a UniFFI object
//! (`<Name>Model`) that owns the state, exposes what the view reads and calls, and tells the
//! native stores when anything changed. The SwiftUI and Compose code from `swift`/`kotlin`
//! call exactly these methods.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::check::{Getter, Partial, Screen, TokenDoc, TokenKind, ValueType, ViewRef};

pub fn emit(screen: &Screen) -> TokenStream {
    let name = &screen.name;
    let item_struct = &screen.item_struct;
    let item_impl = &screen.item_impl;
    let model = format_ident!("{}Model", name);
    let observer = format_ident!("{}Observer", name);
    let shared = format_ident!("__TWINUI_SHARED_{}", name.to_string().to_uppercase());
    let route_name = name.to_string();
    let reentry = format!("{name}Model::update called while one of {name}'s own actions runs; change `self` there instead");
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
    // exactly which changed.
    let snapshot = format_ident!("{}Snapshot", name);
    let snapshot_fields = screen.fields.iter().map(|f| (f.name.clone(), f.ty)).chain(screen.getters.iter().map(|g| (g.name.clone(), g.ty)));
    let snapshot_decls = snapshot_fields.clone().map(|(field, ty)| {
        let ty = rust_type(ty, screen);
        quote!(#field: #ty,)
    });
    let snapshot_takes = screen
        .fields
        .iter()
        .map(|f| {
            let (field, path) = (&f.name, &f.path);
            quote!(#field: ::std::clone::Clone::clone(&state.#(#path).*),)
        })
        .chain(screen.getters.iter().map(|g| {
            let getter = &g.name;
            let value = read_getter(g);
            quote!(#getter: #value,)
        }));
    let all_names: Vec<String> = snapshot_fields.clone().map(|(field, _)| field.to_string()).collect();
    let snapshot_diffs = snapshot_fields.map(|(field, _)| {
        let label = field.to_string();
        quote! {
            if self.#field != before.#field {
                changed.push(::std::string::String::from(#label));
            }
        }
    });

    let field_methods = screen.fields.iter().map(|field| {
        let (field_name, path) = (&field.name, &field.path);
        let ty = rust_type(field.ty, screen);
        let setter = format_ident!("set_{}", field_name);
        let set = field.writable.then(|| {
            quote! {
                pub fn #setter(&self, value: #ty) {
                    self.write(|state| state.#(#path).* = value);
                }
            }
        });
        quote! {
            pub fn #field_name(&self) -> #ty {
                self.read(|state| ::std::clone::Clone::clone(&state.#(#path).*))
            }
            #set
        }
    });
    let getter_methods = screen.getters.iter().map(|getter| {
        let getter_name = &getter.name;
        let ty = rust_type(getter.ty, screen);
        let value = read_getter(getter);
        quote! {
            pub fn #getter_name(&self) -> #ty {
                self.read(|state| #value)
            }
        }
    });
    let action_methods = screen.actions.iter().map(|action| {
        let action_name = &action.name;
        if let Some((path, value)) = &action.assigns {
            quote! {
                pub fn #action_name(&self) {
                    self.write(|state| state.#(#path).* = ::std::string::String::from(#value));
                }
            }
        } else if action.moves {
            quote! {
                pub fn #action_name(&self, from: u32, to: u32) {
                    self.write(|state| state.#action_name(from, to));
                }
            }
        } else if action.with_index {
            quote! {
                pub fn #action_name(&self, index: u32) {
                    self.write(|state| state.#action_name(index));
                }
            }
        } else {
            quote! {
                pub fn #action_name(&self) {
                    self.write(|state| state.#action_name());
                }
            }
        }
    });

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

    quote! {
        #editor
        #theme_watch
        #components_watch
        #(#asset_watch)*
        #(#catalog_watch)*

        #derive_default
        #item_struct

        #(#records)*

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

            #[allow(unused_mut)]
            fn changed_since(&self, before: &Self) -> ::std::vec::Vec<::std::string::String> {
                let mut changed = ::std::vec::Vec::new();
                #(#snapshot_diffs)*
                changed
            }
        }

        /// The screen's state, owned by Rust and shared with the native UI.
        #[derive(::uniffi::Object)]
        pub struct #model {
            state: #private::Arc<#private::Mutex<#name>>,
            observers: #private::Mutex<::std::vec::Vec<#private::Arc<dyn #observer>>>,
            #(#canvas_fields)*
        }

        impl #model {
            fn read<R>(&self, f: impl FnOnce(&#name) -> R) -> R {
                f(&self.state.lock().unwrap_or_else(#private::PoisonError::into_inner))
            }

            fn write(&self, f: impl FnOnce(&mut #name)) {
                let changed = {
                    let mut state = self.state.lock().unwrap_or_else(#private::PoisonError::into_inner);
                    let before = #snapshot::take(&state);
                    f(&mut state);
                    #snapshot::take(&state).changed_since(&before)
                };
                // Outside the state lock: observers read the state back.
                let observers = self.observers.lock().unwrap_or_else(#private::PoisonError::into_inner).clone();
                for observer in observers {
                    observer.changed(changed.clone());
                }
            }

            /// The state, for Rust callers (tests, other Rust code).
            pub fn with_state<R>(&self, f: impl FnOnce(&#name) -> R) -> R {
                self.read(f)
            }

            /// Changes the state from outside the screen's own actions (another screen's
            /// action, background work); the screen updates as after an action.
            pub fn update(&self, f: impl FnOnce(&mut #name)) {
                // From one of its own actions the state is locked already: say so, rather than
                // deadlock.
                if let ::std::result::Result::Err(#private::TryLockError::WouldBlock) = self.state.try_lock() {
                    panic!(#reentry);
                }
                self.write(f);
            }
        }

        impl #private::Refresh for #model {
            fn refresh(&self) {
                // In one of its own actions (one that chose a language) the state is locked:
                // that action's own change tells the stores.
                if let ::std::result::Result::Err(#private::TryLockError::WouldBlock) = self.state.try_lock() {
                    return;
                }
                let names: ::std::vec::Vec<::std::string::String> = ::std::vec![#(::std::string::String::from(#all_names)),*];
                let observers = self.observers.lock().unwrap_or_else(#private::PoisonError::into_inner).clone();
                for observer in observers {
                    observer.changed(names.clone());
                }
            }
        }

        static #shared: #private::OnceLock<#private::Arc<#model>> = #private::OnceLock::new(); 
        impl #name {
            /// This screen's route: `twinui::navigation::push(…::ROUTE)`.
            pub const ROUTE: &'static str = #route_name;
        }


        #[::uniffi::export]
        impl #model {
            /// The process's one model for this screen: what the native screen shows, and what
            /// other screens' actions update.
            #[uniffi::constructor]
            pub fn shared() -> #private::Arc<Self> {
                #private::Arc::clone(#shared.get_or_init(|| {
                    let model = Self::new();
                    // A new language re-reads everything the screen shows.
                    #private::refresh_on_language(model.clone());
                    model
                }))
            }

            /// A model of its own (tests); the app's screens use [`Self::shared`].
            #[uniffi::constructor]
            pub fn new() -> #private::Arc<Self> {
                let state = #private::Arc::new(#private::Mutex::new(<#name as ::std::default::Default>::default()));
                #private::Arc::new(Self {
                    #(#canvas_inits)*
                    state,
                    observers: #private::Mutex::new(::std::vec::Vec::new()),
                })
            }

            pub fn observe(&self, observer: #private::Arc<dyn #observer>) {
                self.observers.lock().unwrap_or_else(#private::PoisonError::into_inner).push(observer);
            }

            #(#field_methods)*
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
    let refs = view_refs(name, refs, tokens, components);
    let expr_impl = (!exprs.is_empty()).then(|| quote!(#[cfg(rust_analyzer)] impl #name { #(#exprs)* }));
    quote! {
        #refs
        #[cfg(rust_analyzer)]
        #item_struct
        #(#[cfg(rust_analyzer)] #records)*
        #[cfg(rust_analyzer)]
        #item_impl
        #expr_impl
    }
}

/// A getter's value from `state`: its method, or the view's comparison (`role == "family"`).
fn read_getter(getter: &Getter) -> TokenStream {
    match &getter.equals {
        Some((path, value)) => quote!(state.#(#path).* == #value),
        None => {
            let name = &getter.name;
            quote!(state.#name())
        }
    }
}

fn rust_type(ty: ValueType, screen: &Screen) -> TokenStream {
    match ty {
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
        ValueType::BoolList => quote!(::std::vec::Vec<bool>),
    }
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

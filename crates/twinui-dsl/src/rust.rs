//! The Rust side of a screen: the state struct and its impl as written, plus a UniFFI object
//! (`<Name>Model`) that owns the state, exposes what the view reads and calls, and tells the
//! native stores when anything changed. The SwiftUI and Compose code from `swift`/`kotlin`
//! call exactly these methods.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::check::{Screen, ValueType};

pub fn emit(screen: &Screen) -> TokenStream {
    let name = &screen.name;
    let item_struct = &screen.item_struct;
    let item_impl = &screen.item_impl;
    let model = format_ident!("{}Model", name);
    let observer = format_ident!("{}Observer", name);
    let private = quote!(::twinui::__private);

    let derive_default = if derives_default(item_struct) { quote!() } else { quote!(#[derive(Default)]) };

    let field_methods = screen.fields.iter().map(|field| {
        let field_name = &field.name;
        let ty = rust_type(field.ty);
        let setter = format_ident!("set_{}", field_name);
        let set = field.writable.then(|| {
            quote! {
                pub fn #setter(&self, value: #ty) {
                    self.write(|state| state.#field_name = value);
                }
            }
        });
        quote! {
            pub fn #field_name(&self) -> #ty {
                self.read(|state| ::std::clone::Clone::clone(&state.#field_name))
            }
            #set
        }
    });
    let getter_methods = screen.getters.iter().map(|getter| {
        let getter_name = &getter.name;
        let ty = rust_type(getter.ty);
        quote! {
            pub fn #getter_name(&self) -> #ty {
                self.read(|state| state.#getter_name())
            }
        }
    });
    let action_methods = screen.actions.iter().map(|action| {
        let action_name = &action.name;
        if action.with_index {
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

    quote! {
        #derive_default
        #item_struct

        #item_impl

        /// Told after every change to the screen's state; the generated SwiftUI and Compose
        /// stores implement it and re-read what they show.
        #[::uniffi::export(with_foreign)]
        pub trait #observer: Send + Sync {
            fn changed(&self);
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
                f(&mut self.state.lock().unwrap_or_else(#private::PoisonError::into_inner));
                // Outside the state lock: observers read the state back.
                let observers = self.observers.lock().unwrap_or_else(#private::PoisonError::into_inner).clone();
                for observer in observers {
                    observer.changed();
                }
            }

            /// The state, for Rust callers (tests, other Rust code).
            pub fn with_state<R>(&self, f: impl FnOnce(&#name) -> R) -> R {
                self.read(f)
            }
        }

        #[::uniffi::export]
        impl #model {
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

fn rust_type(ty: ValueType) -> TokenStream {
    match ty {
        ValueType::String => quote!(::std::string::String),
        ValueType::Bool => quote!(bool),
        ValueType::Int => quote!(i32),
        ValueType::Double => quote!(f64),
        ValueType::StringList => quote!(::std::vec::Vec<::std::string::String>),
    }
}

fn derives_default(item: &syn::ItemStruct) -> bool {
    item.attrs.iter().any(|attr| {
        attr.path().is_ident("derive") && attr.meta.to_token_stream_string().split(|c: char| !c.is_alphanumeric()).any(|w| w == "Default")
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

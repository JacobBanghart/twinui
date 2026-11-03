//! Rust expressions in the view (`if !contacts.is_empty()`, `Text(format!("{}/{}", a, b))`):
//! which names they read, and the method of the state each becomes. rustc checks the method;
//! the checker only resolves the names, so a typo still gets the view's own error.

use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote_spanned};
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Expr, Ident, Token};

/// The names `expr` reads that it doesn't bind itself (a closure's parameter, a `let`, a
/// `match` arm's), in the order written, each where it's written. A function called by name
/// (`tr(…)`) isn't one; neither is anything with a path (`crate::x`, `Self::X`). `known`: names
/// to look for in a macro whose arguments aren't expressions (`matches!(x, …)`).
pub fn free_names(expr: &Expr, known: &[String]) -> Vec<Ident> {
    let mut free = Free { bound: Vec::new(), names: Vec::new(), known };
    free.visit_expr(expr);
    free.names
}

struct Free<'k> {
    bound: Vec<String>,
    names: Vec<Ident>,
    known: &'k [String],
}

impl Free<'_> {
    fn bind(&mut self, pat: &syn::Pat) {
        struct Binds<'b>(&'b mut Vec<String>);
        impl<'a> Visit<'a> for Binds<'_> {
            fn visit_pat_ident(&mut self, pat: &'a syn::PatIdent) {
                self.0.push(pat.ident.to_string());
                visit::visit_pat_ident(self, pat);
            }
        }
        Binds(&mut self.bound).visit_pat(pat);
    }

    fn name(&mut self, ident: &Ident) {
        if !self.bound.iter().any(|b| ident == b) {
            self.names.push(ident.clone());
        }
    }

    /// `{name}` and `{name:…}` in a format string: names it captures.
    fn captures(&mut self, lit: &syn::LitStr) {
        let text = lit.value();
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '{' {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    continue;
                }
                let name: String = chars.by_ref().take_while(|c| *c != '}' && *c != ':').collect();
                if name.starts_with(|c: char| c.is_alphabetic() || c == '_') && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    self.name(&Ident::new(&name, lit.span()));
                }
            }
        }
    }
}

impl<'a> Visit<'a> for Free<'_> {
    fn visit_expr_closure(&mut self, closure: &'a syn::ExprClosure) {
        let outer = self.bound.len();
        for input in &closure.inputs {
            self.bind(input);
        }
        self.visit_expr(&closure.body);
        self.bound.truncate(outer);
    }

    fn visit_block(&mut self, block: &'a syn::Block) {
        let outer = self.bound.len();
        for stmt in &block.stmts {
            match stmt {
                syn::Stmt::Local(local) => {
                    if let Some(init) = &local.init {
                        self.visit_expr(&init.expr);
                        if let Some((_, diverge)) = &init.diverge {
                            self.visit_expr(diverge);
                        }
                    }
                    self.bind(&local.pat);
                }
                other => self.visit_stmt(other),
            }
        }
        self.bound.truncate(outer);
    }

    fn visit_arm(&mut self, arm: &'a syn::Arm) {
        let outer = self.bound.len();
        self.bind(&arm.pat);
        if let Some((_, guard)) = &arm.guard {
            self.visit_expr(guard);
        }
        self.visit_expr(&arm.body);
        self.bound.truncate(outer);
    }

    fn visit_expr_for_loop(&mut self, each: &'a syn::ExprForLoop) {
        self.visit_expr(&each.expr);
        let outer = self.bound.len();
        self.bind(&each.pat);
        self.visit_block(&each.body);
        self.bound.truncate(outer);
    }

    // `if let Some(x) = …`: `x` is bound for the rest (generously: the else too).
    fn visit_expr_let(&mut self, binding: &'a syn::ExprLet) {
        self.visit_expr(&binding.expr);
        self.bind(&binding.pat);
    }

    fn visit_expr_path(&mut self, path: &'a syn::ExprPath) {
        if path.qself.is_none() && path.path.leading_colon.is_none() && path.path.segments.len() == 1 && path.path.segments[0].arguments.is_none() {
            self.name(&path.path.segments[0].ident);
        }
    }

    fn visit_expr_call(&mut self, call: &'a syn::ExprCall) {
        match &*call.func {
            Expr::Path(_) => {}
            other => self.visit_expr(other),
        }
        for arg in &call.args {
            self.visit_expr(arg);
        }
    }

    fn visit_macro(&mut self, mac: &'a syn::Macro) {
        // format!, vec![…], assert!: comma-separated expressions, the first maybe a format string.
        if let Ok(args) = mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
            for (i, arg) in args.iter().enumerate() {
                match arg {
                    Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(lit), .. }) if i == 0 => self.captures(lit),
                    other => self.visit_expr(other),
                }
            }
            return;
        }
        // Anything else: the screen's names in it, by sight.
        fn walk(tokens: TokenStream, free: &mut Free) {
            let mut after_dot = false;
            for tree in tokens {
                match &tree {
                    TokenTree::Ident(ident) if !after_dot && free.known.iter().any(|k| ident == k) => free.name(ident),
                    TokenTree::Group(group) => walk(group.stream(), free),
                    _ => {}
                }
                after_dot = matches!(&tree, TokenTree::Punct(p) if p.as_char() == '.');
            }
        }
        walk(mac.tokens.clone(), self);
    }
}

/// `expr` as the String a Text shows, through `twinui::__private::view_text`, spanned so that
/// rustc's "can't show" error covers the whole expression as written.
pub fn as_text(expr: &Expr) -> TokenStream {
    let (first, last) = ends(expr);
    let mut group = Group::new(Delimiter::Parenthesis, expr.to_token_stream());
    group.set_span(last);
    let amp = quote_spanned!(first=> &);
    quote_spanned!(first=> ::twinui::__private::view_text(#amp #group))
}

/// The spans of an expression's first and last tokens (stable Rust can't join spans).
pub fn ends(expr: &Expr) -> (Span, Span) {
    let tokens: Vec<TokenTree> = expr.to_token_stream().into_iter().collect();
    let first = tokens.first().map_or_else(Span::call_site, |t| match t {
        TokenTree::Group(g) => g.span_open(),
        t => t.span(),
    });
    let last = tokens.last().map_or(first, |t| match t {
        TokenTree::Group(g) => g.span_close(),
        t => t.span(),
    });
    (first, last)
}

/// A readable name for an expression's method, from its words: `contacts.is_empty()` →
/// `contacts_is_empty`.
pub fn slug(expr: &Expr) -> String {
    let text = expr.to_token_stream().to_string();
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty() && !w.starts_with(|c: char| c.is_ascii_digit()))
        .map(|w| w.trim_matches('_').to_lowercase())
        .filter(|w| !w.is_empty())
        .collect();
    let mut out = String::new();
    for word in words {
        if out.len() + word.len() > 40 {
            break;
        }
        if !out.is_empty() {
            out.push('_');
        }
        out.push_str(&word);
    }
    if out.is_empty() { "value".into() } else { out }
}

/// A field type an expression gets by value rather than by reference (`seconds_left <= 0`).
pub fn is_copy(ty: &syn::Type) -> bool {
    const COPY: &[&str] = &["bool", "char", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64"];
    match ty {
        syn::Type::Path(path) => path.qself.is_none() && path.path.get_ident().is_some_and(|i| COPY.iter().any(|c| i == c)),
        _ => false,
    }
}

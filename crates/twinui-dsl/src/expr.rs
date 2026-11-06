//! Rust expressions in the view (`if !contacts.is_empty()`, `Text(format!("{}/{}", a, b))`):
//! which names they read, and the method of the state each becomes. rustc checks the method;
//! the checker only resolves the names, so a typo still gets the view's own error.

use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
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

    /// What a format string captures, but for what the macro names itself (`x = count`).
    fn captures(&mut self, lit: &syn::LitStr, named: &[String]) {
        for name in format_captures(&lit.value()).iter().filter(|n| !named.contains(n)) {
            self.name(&Ident::new(name, lit.span()));
        }
    }
}

/// The names a format string captures, in order: `{name}`, `{name:…}`, and a width or precision
/// `{:name$}`.
pub fn format_captures(text: &str) -> Vec<String> {
    let is_name = |name: &str| name.starts_with(|c: char| c.is_alphabetic() || c == '_') && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '{' {
            continue;
        }
        if chars.peek() == Some(&'{') {
            chars.next();
            continue;
        }
        let inside: String = chars.by_ref().take_while(|c| *c != '}').collect();
        let (name, spec) = inside.split_once(':').unwrap_or((&inside, ""));
        if is_name(name.trim()) {
            out.push(name.trim().to_string());
        }
        out.extend(spec.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '$').filter_map(|word| word.strip_suffix('$')).filter(|w| is_name(w)).map(String::from));
    }
    out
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
            // `format!("{x}", x = count)`: `x` is the macro's, `count` is read.
            let named: Vec<String> = args.iter().filter_map(named_argument).map(|(name, _)| name).collect();
            for (i, arg) in args.iter().enumerate() {
                match (arg, named_argument(arg)) {
                    (Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(lit), .. }), _) if i == 0 => self.captures(lit, &named),
                    (_, Some((_, value))) => self.visit_expr(value),
                    (other, None) => self.visit_expr(other),
                }
            }
            return;
        }
        // Anything else: the screen's names in it, by sight.
        fn walk(tokens: TokenStream, free: &mut Free) {
            // `x.name` is a field or method called `name`; `0..name` reads it.
            let (mut after_dot, mut after_range) = (false, false);
            for tree in tokens {
                match &tree {
                    TokenTree::Ident(ident) if !after_dot && free.known.iter().any(|k| ident == k) => free.name(ident),
                    TokenTree::Group(group) => walk(group.stream(), free),
                    _ => {}
                }
                let dot = matches!(&tree, TokenTree::Punct(p) if p.as_char() == '.');
                (after_dot, after_range) = (dot && !after_dot && !after_range, dot && after_dot);
            }
        }
        walk(mac.tokens.clone(), self);
    }
}

/// `name = value` among a macro's arguments.
fn named_argument(arg: &Expr) -> Option<(String, &Expr)> {
    let Expr::Assign(assign) = arg else { return None };
    let Expr::Path(path) = &*assign.left else { return None };
    Some((path.path.get_ident()?.to_string(), &assign.right))
}

/// `expr` as the String a Text shows, through `twinui::__private::ViewText`, spanned so that
/// rustc's "can't show" error covers the whole expression as written.
pub fn as_text(expr: &Expr) -> TokenStream {
    through(expr, quote::quote!(ViewText::view_text))
}

/// `expr` as the f64 a number attribute takes (`size:`, `progress:`), through
/// `twinui::__private::ViewNumber`.
pub fn as_number(expr: &Expr) -> TokenStream {
    through(expr, quote::quote!(ViewNumber::view_number))
}

/// `expr` as an `if`'s test: rustc's own "expected `bool`" at the expression, and nothing else
/// (a return type or a typed `let` would add a label pointing at code the author never wrote).
pub fn as_bool(expr: &Expr) -> TokenStream {
    let (first, _) = ends(expr);
    // A struct literal can't stand bare in a condition.
    let value = if has_struct_literal(expr) {
        let mut group = Group::new(Delimiter::Parenthesis, expr.to_token_stream());
        group.set_span(first);
        quote::quote!(#group)
    } else {
        expr.to_token_stream()
    };
    quote_spanned!(first=> if #value { true } else { false })
}

fn through(expr: &Expr, method: TokenStream) -> TokenStream {
    let (first, last) = ends(expr);
    let mut group = Group::new(Delimiter::Parenthesis, expr.to_token_stream());
    group.set_span(last);
    let amp = quote_spanned!(first=> &);
    let mut outer = Group::new(Delimiter::Parenthesis, quote!(#amp #group));
    outer.set_span(last);
    quote_spanned!(first=> ::twinui::__private::#method #outer)
}

fn has_struct_literal(expr: &Expr) -> bool {
    struct Find(bool);
    impl<'a> Visit<'a> for Find {
        fn visit_expr_struct(&mut self, _: &'a syn::ExprStruct) {
            self.0 = true;
        }
    }
    let mut find = Find(false);
    find.visit_expr(expr);
    find.0
}

/// Decision D10a: a view expression is one Rust expression, without blocks, closures or
/// statements; logic that needs them belongs in a `fn` on the screen's impl. Each one found, at
/// its own tokens, with what it is. An `if`/`else` or `match` choosing between expressions is
/// one expression (`if editing { "update" } else { "add" }`), so its branches may be braced, as
/// long as each holds just an expression. Every expression the view compiles goes through
/// this, wherever it's written (an attribute, an `if`, a `t()` argument).
pub fn not_one_expression(expr: &Expr) -> Vec<(Span, &'static str)> {
    let mut found = NotOne(Vec::new());
    found.visit_expr(expr);
    found.0
}

struct NotOne(Vec<(Span, &'static str)>);

impl NotOne {
    /// An `if`'s or a `match` arm's braces: fine around one expression.
    fn branch(&mut self, block: &syn::Block) {
        match &block.stmts[..] {
            [syn::Stmt::Expr(expr, None)] => self.visit_expr(expr),
            _ => self.0.push((block.brace_token.span.open(), "a block with statements (`{ let …; … }`)")),
        }
    }
}

impl<'a> Visit<'a> for NotOne {
    fn visit_expr(&mut self, expr: &'a Expr) {
        let what = match expr {
            Expr::Closure(_) => "a closure (`|x| …`)",
            Expr::Block(_) | Expr::Unsafe(_) | Expr::Async(_) | Expr::TryBlock(_) | Expr::Const(_) => "a block (`{ … }`)",
            Expr::Loop(_) | Expr::While(_) | Expr::ForLoop(_) => "a loop",
            Expr::Assign(_) => "an assignment",
            Expr::Binary(binary) if is_assign_op(&binary.op) => "an assignment",
            Expr::Return(_) | Expr::Break(_) | Expr::Continue(_) | Expr::Yield(_) => "a statement (`return`, `break`)",
            Expr::If(each) => {
                self.visit_expr(&each.cond);
                self.branch(&each.then_branch);
                match each.else_branch.as_ref().map(|(_, e)| &**e) {
                    Some(Expr::Block(block)) if block.attrs.is_empty() && block.label.is_none() => self.branch(&block.block),
                    Some(other) => self.visit_expr(other),
                    None => {}
                }
                return;
            }
            Expr::Match(each) => {
                self.visit_expr(&each.expr);
                for arm in &each.arms {
                    if let Some((_, guard)) = &arm.guard {
                        self.visit_expr(guard);
                    }
                    match &*arm.body {
                        Expr::Block(block) if block.attrs.is_empty() && block.label.is_none() => self.branch(&block.block),
                        other => self.visit_expr(other),
                    }
                }
                return;
            }
            _ => {
                visit::visit_expr(self, expr);
                return;
            }
        };
        self.0.push((ends(expr).0, what));
    }

    // format!(…), vec![…; n], matches!(x, p if guard): what a macro holds, piece by piece.
    fn visit_macro(&mut self, mac: &'a syn::Macro) {
        // Whole first: a closure's own commas aren't the macro's.
        if let Ok(args) = mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
            for arg in &args {
                match named_argument(arg) {
                    Some((_, value)) => self.visit_expr(&value.clone()),
                    None => self.visit_expr(&arg.clone()),
                }
            }
            return;
        }
        for piece in pieces(mac.tokens.clone()) {
            self.piece(piece);
        }
    }
}

impl NotOne {
    /// A piece of a macro's body: an expression, `name = value`, a pattern with a guard, or
    /// something only that macro reads, which holds no blocks of statements either.
    fn piece(&mut self, piece: TokenStream) {
        match syn::parse2::<Expr>(piece.clone()) {
            // `format!("{x}", x = count)`: a named argument, not an assignment.
            Ok(arg) => match named_argument(&arg) {
                Some((_, value)) => self.visit_expr(&value.clone()),
                None => self.visit_expr(&arg.clone()),
            },
            Err(_) => {
                let trees: Vec<TokenTree> = piece.into_iter().collect();
                match trees.iter().position(|t| matches!(t, TokenTree::Ident(i) if i == "if")) {
                    Some(at) => self.piece(trees[at + 1..].iter().cloned().collect()),
                    None => trees.iter().for_each(|tree| self.tree(tree)),
                }
            }
        }
    }

    fn tree(&mut self, tree: &TokenTree) {
        let TokenTree::Group(group) = tree else { return };
        let inside: Vec<TokenTree> = group.stream().into_iter().collect();
        if group.delimiter() == Delimiter::Brace && inside.iter().any(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ';') || matches!(t, TokenTree::Ident(i) if i == "let")) {
            self.0.push((group.span_open(), "a block with statements (`{ let …; … }`)"));
            return;
        }
        inside.iter().for_each(|tree| self.tree(tree));
    }
}

/// A macro's body split at the `,` and `;` between its arguments.
fn pieces(tokens: TokenStream) -> Vec<TokenStream> {
    let mut out = vec![TokenStream::new()];
    for tree in tokens {
        match &tree {
            TokenTree::Punct(p) if matches!(p.as_char(), ',' | ';') => out.push(TokenStream::new()),
            _ => out.last_mut().expect("never empty").extend(std::iter::once(tree)),
        }
    }
    out.retain(|piece| !piece.is_empty());
    out
}

fn is_assign_op(op: &syn::BinOp) -> bool {
    use syn::BinOp::*;
    matches!(op, AddAssign(_) | SubAssign(_) | MulAssign(_) | DivAssign(_) | RemAssign(_) | BitXorAssign(_) | BitAndAssign(_) | BitOrAssign(_) | ShlAssign(_) | ShrAssign(_))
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

/// A readable name for an expression's method, from its words, with operators as words too:
/// `contacts.is_empty()` → `contacts_is_empty`, `seconds_left <= 0` → `seconds_left_le_0`.
pub fn slug(expr: &Expr) -> String {
    fn words(tokens: TokenStream, out: &mut Vec<String>) {
        let mut tokens = tokens.into_iter().peekable();
        let mut after_ident = false;
        while let Some(tree) = tokens.next() {
            let ident = matches!(tree, TokenTree::Ident(_));
            match tree {
                TokenTree::Ident(ident) => out.push(ident.to_string().trim_start_matches("r#").to_lowercase()),
                TokenTree::Group(group) => words(group.stream(), out),
                TokenTree::Literal(lit) => {
                    let text = lit.to_string();
                    // A number as one word: `1.5` → `1p5`, `900.0` → `900`.
                    if text.starts_with(|c: char| c.is_ascii_digit()) {
                        let number = text.trim_end_matches(|c: char| c.is_alphabetic() || c == '_');
                        let number = number.strip_suffix(".0").unwrap_or(number).replace('.', "p");
                        out.push(number);
                    } else {
                        out.extend(text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase));
                    }
                }
                TokenTree::Punct(punct) => {
                    let joint = punct.spacing() == proc_macro2::Spacing::Joint;
                    let next = tokens.peek().and_then(|t| match t {
                        TokenTree::Punct(p) if joint => Some(p.as_char()),
                        _ => None,
                    });
                    // `format!(…)`: a macro's `!` isn't a word.
                    let macro_call = punct.as_char() == '!' && after_ident && matches!(tokens.peek(), Some(TokenTree::Group(_)));
                    let word = match (punct.as_char(), next) {
                        _ if macro_call => "",
                        ('=', Some('=')) => "eq",
                        ('!', Some('=')) => "ne",
                        ('<', Some('=')) => "le",
                        ('>', Some('=')) => "ge",
                        ('&', Some('&')) => "and",
                        ('|', Some('|')) => "or",
                        ('<', _) => "lt",
                        ('>', _) => "gt",
                        ('!', _) => "not",
                        ('+', _) => "plus",
                        ('-', _) => "minus",
                        ('*', _) => "times",
                        ('/', _) => "over",
                        ('%', _) => "rem",
                        _ => "",
                    };
                    if next.is_some() && !word.is_empty() && !matches!(word, "lt" | "gt" | "not" | "plus" | "minus" | "times" | "over" | "rem") {
                        tokens.next();
                    }
                    if !word.is_empty() {
                        out.push(word.into());
                    }
                }
            }
            after_ident = ident;
        }
    }
    let mut all = Vec::new();
    words(expr.to_token_stream(), &mut all);
    let mut out = String::new();
    for word in all.iter().map(|w| w.trim_matches('_')).filter(|w| !w.is_empty()) {
        if out.len() + word.len() > 40 {
            break;
        }
        if !out.is_empty() {
            out.push('_');
        }
        out.push_str(word);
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

/// The expression as the author wrote it, near enough (rustc's tokens without the spaces
/// `quote` puts between them), for a panic's line.
pub fn written(expr: &Expr) -> String {
    let text = expr.to_token_stream().to_string();
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, c) in chars.iter().enumerate() {
        if *c == ' ' {
            let before = out.chars().last().unwrap_or(' ');
            let after = chars.get(i + 1).copied().unwrap_or(' ');
            // `!`, `&`, `-`, `*` as prefixes (after an operator or an opening), not between operands.
            let unary = !macro_bang_after(&out) && matches!(before, '!' | '&' | '-' | '*') && {
                let rest = out.trim_end_matches(before).trim_end();
                rest.chars().last().is_none_or(|p| "([{,=<>!&|+-*/%".contains(p))
            };
            let opens = |at: usize| matches!(chars.get(at), Some('(' | '[' | '{')) || (chars.get(at) == Some(&' ') && matches!(chars.get(at + 1), Some('(' | '[' | '{')));
            // `format ! (`: a macro's name, its `!` and its arguments, together.
            let macro_bang = (after == '!' && (before.is_alphanumeric() || before == '_') && opens(i + 2))
                || (before == '!' && out.trim_end_matches('!').ends_with(|p: char| p.is_alphanumeric() || p == '_') && opens(i + 1));
            if unary || macro_bang || matches!(before, '.' | '(' | '[') || matches!(after, '.' | '(' | ')' | '[' | ']' | ',' | '?') {
                continue;
            }
        }
        out.push(*c);
    }
    out
}

/// Whether `out` ends in a macro's `name!`.
fn macro_bang_after(out: &str) -> bool {
    out.ends_with('!') && out.trim_end_matches('!').ends_with(|p: char| p.is_alphanumeric() || p == '_')
}

/// `if test { a } else { b }` (with any `else if`s) where every branch is a value the view
/// writes itself (a name such as a theme token or a keyword, a number, a string): the view
/// chooses between them, natively, as the test changes. Anything else is a Rust expression.
pub fn is_choice(choice: &syn::ExprIf) -> bool {
    let simple = |block: &syn::Block| matches!(&block.stmts[..], [syn::Stmt::Expr(e, None)] if is_written_value(e));
    simple(&choice.then_branch)
        && match choice.else_branch.as_ref().map(|(_, e)| &**e) {
            Some(Expr::Block(block)) => simple(&block.block),
            Some(Expr::If(next)) => is_choice(next),
            _ => false,
        }
}

/// `-4` or `-0.5`: a literal, negated.
pub fn negative_number(expr: &Expr) -> Option<f64> {
    let Expr::Unary(syn::ExprUnary { op: syn::UnOp::Neg(_), expr, .. }) = expr else { return None };
    let Expr::Lit(lit) = &**expr else { return None };
    match &lit.lit {
        syn::Lit::Int(n) => n.base10_parse::<f64>().ok().map(|n| -n),
        syn::Lit::Float(n) => n.base10_parse::<f64>().ok().map(|n| -n),
        _ => None,
    }
}

fn is_written_value(expr: &Expr) -> bool {
    match expr {
        Expr::Path(path) => path.qself.is_none() && path.path.get_ident().is_some(),
        Expr::Lit(lit) => matches!(lit.lit, syn::Lit::Int(_) | syn::Lit::Float(_) | syn::Lit::Str(_) | syn::Lit::Bool(_)),
        _ => false,
    }
}

/// A branch of a [`is_choice`] `if`, as the view's own value.
pub fn branch_value(block: &syn::Block) -> crate::ast::Value {
    use crate::ast::Value;
    let [syn::Stmt::Expr(expr, None)] = &block.stmts[..] else { unreachable!("is_choice checked it") };
    match expr {
        Expr::Path(path) => Value::Ident(path.path.get_ident().expect("is_choice checked it").clone()),
        Expr::Lit(lit) => match &lit.lit {
            syn::Lit::Str(s) => Value::Str(s.clone()),
            syn::Lit::Int(n) => Value::Number(n.base10_parse().unwrap_or(0.0), n.span(), true),
            syn::Lit::Float(n) => Value::Number(n.base10_parse().unwrap_or(0.0), n.span(), false),
            syn::Lit::Bool(b) => Value::Ident(Ident::new(if b.value { "true" } else { "false" }, b.span)),
            _ => unreachable!("is_choice checked it"),
        },
        _ => unreachable!("is_choice checked it"),
    }
}

/// An `if`'s test as the view reads it, with whether it's negated: `name`, `item.field` and
/// `field == "value"` are the view's own; anything else is a Rust expression.
pub fn test_value(expr: &Expr) -> (bool, crate::ast::Value) {
    use crate::ast::Value;
    match expr {
        Expr::Paren(paren) => test_value(&paren.expr),
        Expr::Unary(syn::ExprUnary { op: syn::UnOp::Not(_), expr, .. }) => {
            let (negated, value) = test_value(expr);
            (!negated, value)
        }
        Expr::Binary(syn::ExprBinary { left, op: syn::BinOp::Eq(_), right, .. }) => match (own_name(left), &**right) {
            (Some(target), Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(lit), .. })) => (false, Value::Equals(Box::new(target), Box::new(Value::Str(lit.clone())))),
            _ => (false, Value::Expr(Box::new(expr.clone()))),
        },
        other => match own_name(other) {
            Some(value) => (false, value),
            None => (false, Value::Expr(Box::new(other.clone()))),
        },
    }
}

/// `name` or `item.field`, as the view's own value.
fn own_name(expr: &Expr) -> Option<crate::ast::Value> {
    use crate::ast::Value;
    match expr {
        Expr::Paren(paren) => own_name(&paren.expr),
        Expr::Path(path) if path.qself.is_none() => path.path.get_ident().map(|i| Value::Ident(i.clone())),
        Expr::Field(field) => match (&*field.base, &field.member) {
            (Expr::Path(base), syn::Member::Named(member)) if base.qself.is_none() => base.path.get_ident().map(|b| Value::Path(b.clone(), member.clone())),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn written_reads_as_the_author_wrote_it() {
        let cases = [
            ("format!(\"{}/{}\", done, total)", "format!(\"{}/{}\", done, total)"),
            ("&name[..name.len().min(1)]", "&name[..name.len().min(1)]"),
            ("a && !b.c()", "a && !b.c()"),
            ("a - b * -c", "a - b * -c"),
            ("modal == FOUND || x.is_some()", "modal == FOUND || x.is_some()"),
            ("vec![1, 2]", "vec![1, 2]"),
        ];
        for (source, expected) in cases {
            let expr: syn::Expr = syn::parse_str(source).unwrap();
            assert_eq!(super::written(&expr), expected);
        }
    }
}

#[cfg(test)]
mod slug_tests {
    #[test]
    fn slugs_read_as_words() {
        for (source, expected) in [
            ("contacts.is_empty()", "contacts_is_empty"),
            ("seconds_left <= 0", "seconds_left_le_0"),
            ("step.urgent && !step.checked", "step_urgent_and_not_step_checked"),
            ("modal == CATCH_UP_WARNING || modal == CATCH_UP_EXPIRED", "modal_eq_catch_up_warning_or_modal_eq"),
            ("format!(\"{}/{}\", done, total)", "format_done_total"),
            ("a != b", "a_ne_b"),
        ] {
            let expr: syn::Expr = syn::parse_str(source).unwrap();
            assert_eq!(super::slug(&expr), expected, "{source}");
        }
    }
}

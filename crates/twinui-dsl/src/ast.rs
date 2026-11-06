//! The raw syntax of `screen! { struct … impl … view { … } }`, before any checking.

use proc_macro2::Span;
use syn::parse::{Parse, ParseStream};
use syn::{Ident, ItemImpl, ItemStruct, LitStr, Token, braced, parenthesized, token};

syn::custom_keyword!(view);
syn::custom_keyword!(component);

/// `component Name(param, …) { node }`: a piece of view, expanded where it's used with the
/// parameters replaced by the values given there. A parameter written `param?` may be left out:
/// then every `attribute: param` in the body is left out too (the element's default applies).
///
/// A component can take children: its body writes `children` alone where a use's children go
/// (`Section(title: …) { … }`). A parameter written alone as an element is a named slot, filled
/// at the use by a block of that name among the children (`Dialog(…) { top { … } … }`, as a
/// List's `header { … }`). `children?` or `top?` in the parameters: the slot may stay empty.
#[derive(Clone)]
pub struct Component {
    pub name: Ident,
    /// The value parameters (not the slots).
    pub params: Vec<Ident>,
    /// The parameters and slots written with `?`.
    pub optional: Vec<Ident>,
    /// Where children go, in the order of the parameters, with `children` (the unnamed slot)
    /// last: the parameters written alone as an element in the body, and `children`.
    pub slots: Vec<Ident>,
    pub body: Node,
}

/// The unnamed slot: where a use's children go in a component's body.
pub const CHILDREN: &str = "children";


impl Node {
    /// A node with nothing after its kind: `children`, or a named slot, in a component's body.
    pub fn is_bare(&self) -> bool {
        self.condition.is_none()
            && self.positional.is_empty()
            && self.named.is_empty()
            && self.bindings.is_empty()
            && self.children.is_empty()
            && self.else_children.is_empty()
    }

    /// Every node in this one, depth first (an `if`'s else branch after its then branch).
    pub fn walk<'n>(&'n self, f: &mut dyn FnMut(&'n Node)) {
        f(self);
        for child in self.children.iter().chain(&self.else_children) {
            child.walk(f);
        }
    }

    /// This node with each bare node named in `fills` (a component's slot) replaced by the
    /// nodes given for it (none: the slot is left empty). What's put in isn't looked into: a
    /// use's children are the screen's, not the component's.
    pub fn fill_slots(&self, fills: &[(String, Vec<Node>)]) -> Node {
        let fill = |nodes: &[Node]| -> Vec<Node> {
            let mut out = Vec::new();
            for node in nodes {
                match fills.iter().find(|(slot, _)| node.is_bare() && node.kind == slot) {
                    Some((_, given)) => out.extend(given.iter().cloned()),
                    None => out.push(node.fill_slots(fills)),
                }
            }
            out
        };
        Node {
            kind: self.kind.clone(),
            condition: self.condition.clone(),
            else_children: fill(&self.else_children),
            positional: self.positional.clone(),
            named: self.named.clone(),
            bindings: self.bindings.clone(),
            children: fill(&self.children),
        }
    }
}

/// What an optional component parameter that wasn't given is replaced by: its attributes go.
pub const OMITTED: &str = "__twinui_omitted";

pub struct RawScreen {
    pub item_struct: ItemStruct,
    /// Structs after the state: records a List can show (`Vec<Note>`).
    pub records: Vec<ItemStruct>,
    pub item_impl: Option<ItemImpl>,
    pub components: Vec<Component>,
    pub view_keyword: Span,
    /// `view(on_enter: method, …) { … }`
    pub view_args: Vec<(Ident, Value)>,
    pub root: Node,
}

/// `Kind(positional, name: value) |binding, binding| { children }`; every part after the kind
/// is optional.
#[derive(Clone)]
pub struct Node {
    /// `if` for a conditional (see `condition`).
    pub kind: Ident,
    /// `if !name { … } else { … }`: (negated, what's tested): `name`, `item.field` on a row's
    /// record, or `role == "family"`.
    pub condition: Option<(bool, Value)>,
    pub else_children: Vec<Node>,
    pub positional: Vec<Value>,
    pub named: Vec<(Ident, Value)>,
    pub bindings: Vec<Ident>,
    pub children: Vec<Node>,
}

#[derive(Clone)]
pub enum Value {
    Str(LitStr),
    Number(f64, Span),
    Ident(Ident),
    /// `remove(index)`: an action called with names bound in scope.
    Call(Ident, Vec<Ident>),
    /// `note.text`: a field of a List row's record.
    Path(Ident, Ident),
    /// `t("home:caringFor")`: words in the user's language, from the app's catalog. With
    /// arguments (`t("contacts:deleteModal.message", name: contact.name)`), each a value or an
    /// expression, it's compiled into a method of the state as an expression is.
    Translated(LitStr, Vec<(Ident, Value)>),
    /// `role == "family"`: whether a String field (or `form.role`) holds a value; compared in
    /// Rust, read as a bool.
    Equals(Box<Value>, Box<Value>),
    /// `set(role, "family")`: an action that puts a value in a String field (or `form.role`).
    Set(Box<Value>, Box<Value>),
    /// Any other Rust expression: `!contacts.is_empty()`, `format!("{}/{}", done, total)`,
    /// `step.urgent && !step.checked`. The macro compiles it into a method of the state, so
    /// rustc checks it; the view reads its value like a field's.
    Expr(Box<syn::Expr>),
}

impl Value {
    pub fn span(&self) -> Span {
        match self {
            Value::Str(lit) => lit.span(),
            Value::Number(_, span) => *span,
            Value::Ident(ident) | Value::Call(ident, _) | Value::Path(ident, _) => ident.span(),
            Value::Translated(lit, _) => lit.span(),
            Value::Equals(target, _) | Value::Set(target, _) => target.span(),
            Value::Expr(expr) => syn::spanned::Spanned::span(&**expr),
        }
    }
}

impl Parse for RawScreen {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let item_struct: ItemStruct = input.parse()?;
        let mut records = Vec::new();
        while !input.peek(Token![impl]) && !input.peek(view) && !input.peek(component) && !input.is_empty() {
            records.push(input.parse()?);
        }
        let item_impl = if input.peek(Token![impl]) { Some(input.parse()?) } else { None };
        let components = parse_components(input)?;
        let keyword: view = input.parse()?;
        let mut view_args = Vec::new();
        if input.peek(token::Paren) {
            let args;
            parenthesized!(args in input);
            while !args.is_empty() {
                let name: Ident = args.parse()?;
                args.parse::<Token![:]>()?;
                view_args.push((name, args.parse()?));
                if !args.is_empty() {
                    args.parse::<Token![,]>()?;
                }
            }
        }
        let content;
        braced!(content in input);
        let root: Node = content.parse()?;
        if !content.is_empty() {
            return Err(content.error("a view has one root element; wrap siblings in a Column or Row"));
        }
        if !input.is_empty() {
            return Err(input.error("unexpected tokens after the view"));
        }
        Ok(RawScreen { item_struct, records, item_impl, components, view_keyword: keyword.span, view_args, root })
    }
}

fn nodes(input: ParseStream) -> syn::Result<Vec<Node>> {
    let body;
    braced!(body in input);
    let mut nodes = Vec::new();
    while !body.is_empty() {
        nodes.push(body.parse()?);
    }
    Ok(nodes)
}

impl Parse for Node {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(Token![for]) {
            // `for item in items { … }`: a `for` node listing `items`, binding `item` (and, with
            // `for item, index in items`, the row's index, for actions like `edit(index)`).
            let keyword: Token![for] = input.parse()?;
            let item: Ident = input.parse()?;
            let mut bindings = vec![item];
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
                bindings.push(input.parse()?);
            }
            input.parse::<Token![in]>()?;
            let list: Ident = input.parse()?;
            // `for item, index in items, reorder: moved { … }`: long-press and drag to reorder.
            let mut named = Vec::new();
            while input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
                let name: Ident = input.parse()?;
                input.parse::<Token![:]>()?;
                named.push((name, input.parse()?));
            }
            let children = nodes(input)?;
            return Ok(Node {
                kind: Ident::new("for", keyword.span),
                condition: None,
                else_children: Vec::new(),
                positional: vec![Value::Ident(list)],
                named,
                bindings,
                children,
            });
        }
        if input.peek(Token![if]) {
            let keyword: Token![if] = input.parse()?;
            // Anything but `name`, `!name`, `item.field` or `field == "value"` is a Rust
            // expression; an outer `!` stays the view's, so `x` and `!x` share one method.
            let (negated, test) = match if_expression(input)? {
                Some(syn::Expr::Unary(syn::ExprUnary { op: syn::UnOp::Not(_), expr, .. })) => (true, Value::Expr(Box::new(unparen(*expr)))),
                Some(other) => (false, Value::Expr(Box::new(other))),
                None => {
                    let negated = input.peek(Token![!]);
                    if negated {
                        input.parse::<Token![!]>()?;
                    }
                    (negated, input.parse()?)
                }
            };
            match &test {
                Value::Expr(..) => {}
                Value::Ident(_) | Value::Path(..) => {}
                // `!a == "x"` reads as `(!a) == "x"` in Rust: say it with `else` instead.
                Value::Equals(..) if negated => {
                    return Err(syn::Error::new(test.span(), "`if !` can't negate a comparison; use `if a == \"x\" { } else { … }`"));
                }
                Value::Equals(..) => {}
                other => return Err(syn::Error::new(other.span(), "`if` tests a bool field or method, `item.field`, or `field == \"value\"`")),
            }
            let children = nodes(input)?;
            let mut else_children = Vec::new();
            if input.peek(Token![else]) {
                input.parse::<Token![else]>()?;
                else_children = nodes(input)?;
            }
            return Ok(Node {
                kind: Ident::new("if", keyword.span),
                condition: Some((negated, test)),
                else_children,
                positional: Vec::new(),
                named: Vec::new(),
                bindings: Vec::new(),
                children,
            });
        }
        let kind: Ident = input.parse()?;
        let mut positional = Vec::new();
        let mut named = Vec::new();
        if input.peek(token::Paren) {
            let args;
            parenthesized!(args in input);
            while !args.is_empty() {
                if args.peek(syn::Ident) && args.peek2(Token![:]) && !args.peek2(Token![::]) {
                    let name: Ident = args.parse()?;
                    args.parse::<Token![:]>()?;
                    named.push((name, value_or_expr(&args)?));
                } else if named.is_empty() {
                    positional.push(value_or_expr(&args)?);
                } else {
                    return Err(args.error("positional arguments come before named ones"));
                }
                if !args.is_empty() {
                    args.parse::<Token![,]>()?;
                }
            }
        }
        let mut bindings = Vec::new();
        if input.peek(Token![|]) {
            input.parse::<Token![|]>()?;
            loop {
                bindings.push(input.parse()?);
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                } else {
                    break;
                }
            }
            input.parse::<Token![|]>()?;
        }
        let mut children = Vec::new();
        if input.peek(token::Brace) {
            let body;
            braced!(body in input);
            while !body.is_empty() {
                children.push(body.parse()?);
            }
        }
        Ok(Node { kind, condition: None, else_children: Vec::new(), positional, named, bindings, children })
    }
}

impl Parse for Value {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(LitStr) {
            return Ok(Value::Str(input.parse()?));
        }
        if input.peek(syn::LitInt) {
            let lit: syn::LitInt = input.parse()?;
            return Ok(Value::Number(lit.base10_parse()?, lit.span()));
        }
        if input.peek(syn::LitFloat) {
            let lit: syn::LitFloat = input.parse()?;
            return Ok(Value::Number(lit.base10_parse()?, lit.span()));
        }
        // `true` / `false` (decorative: true) read as names.
        if input.peek(syn::LitBool) {
            let lit: syn::LitBool = input.parse()?;
            return Ok(Value::Ident(Ident::new(if lit.value { "true" } else { "false" }, lit.span)));
        }
        // `[tile, warning]`: several names (`look:` takes them), as a Rust array.
        if input.peek(token::Bracket) {
            let array: syn::ExprArray = input.parse()?;
            return Ok(Value::Expr(Box::new(syn::Expr::Array(array))));
        }
        let ident: Ident = input.parse()?;
        if ident == "t" && input.peek(token::Paren) {
            let fork = input.fork();
            let args;
            parenthesized!(args in fork);
            if args.peek(LitStr) {
                let args;
                parenthesized!(args in input);
                let key: LitStr = args.parse()?;
                let mut named = Vec::new();
                while args.peek(Token![,]) {
                    args.parse::<Token![,]>()?;
                    if args.is_empty() {
                        break;
                    }
                    let name: Ident = args.parse()?;
                    if args.peek(Token![=]) && !args.peek(Token![==]) {
                        return Err(args.error("a view's t() takes `name: value` (`t!` in Rust takes `name = value`)"));
                    }
                    args.parse::<Token![:]>()?;
                    named.push((name, value_or_expr(&args)?));
                }
                if !args.is_empty() {
                    return Err(args.error("t() takes a key, then `name: value` arguments"));
                }
                return Ok(Value::Translated(key, named));
            }
        }
        // `set(field, value)`; `set(index)` is an action named `set`.
        if ident == "set" && input.peek(token::Paren) {
            let fork = input.fork();
            let args;
            parenthesized!(args in fork);
            if args.parse::<Value>().is_ok() && args.peek(Token![,]) {
                let args;
                parenthesized!(args in input);
                let target: Value = args.parse()?;
                args.parse::<Token![,]>()?;
                let value: Value = args.parse()?;
                if args.peek(Token![,]) {
                    args.parse::<Token![,]>()?;
                }
                if !args.is_empty() {
                    return Err(args.error("`set(field, value)` takes two arguments"));
                }
                return Ok(Value::Set(Box::new(target), Box::new(value)));
            }
        }
        let value = if input.peek(Token![.]) {
            input.parse::<Token![.]>()?;
            Value::Path(ident, input.parse()?)
        } else if input.peek(token::Paren) {
            let args;
            parenthesized!(args in input);
            let names = args.parse_terminated(Ident::parse, Token![,])?;
            return Ok(Value::Call(ident, names.into_iter().collect()));
        } else {
            Value::Ident(ident)
        };
        if input.peek(Token![==]) {
            input.parse::<Token![==]>()?;
            return Ok(Value::Equals(Box::new(value), Box::new(input.parse()?)));
        }
        Ok(value)
    }
}

impl Node {
    /// This node with each `params` name (as a value, a condition, a loop's list, or the item
    /// of a path) replaced by its argument.
    pub fn substitute(&self, args: &[(String, Value)]) -> Node {
        Node {
            kind: self.kind.clone(),
            // A component's condition parameter may be given a row's field (`chosen: item.selected`)
            // or a comparison (`chosen: role == "family"`).
            condition: self.condition.as_ref().map(|(negated, test)| (*negated, substitute_value(test, args))),
            else_children: self.else_children.iter().map(|c| c.substitute(args)).collect(),
            positional: self.positional.iter().map(|v| substitute_value(v, args)).collect(),
            // An attribute given an optional parameter that wasn't passed isn't there at all.
            named: self
                .named
                .iter()
                .map(|(n, v)| (n.clone(), substitute_value(v, args)))
                .filter(|(_, v)| !matches!(v, Value::Ident(i) if i == OMITTED))
                .collect(),
            bindings: self.bindings.clone(),
            children: self.children.iter().map(|c| c.substitute(args)).collect(),
        }
    }
}

/// A value with each parameter name replaced by its argument.
fn substitute_value(v: &Value, args: &[(String, Value)]) -> Value {
    let arg = |name: &Ident| args.iter().find(|(p, _)| name == p).map(|(_, v)| v.clone());
    match v {
        Value::Ident(name) => arg(name).unwrap_or_else(|| v.clone()),
        Value::Call(name, call_args) => match arg(name) {
            Some(Value::Ident(action)) => Value::Call(action, call_args.clone()),
            _ => v.clone(),
        },
        Value::Path(item, field) => match arg(item) {
            Some(Value::Ident(bound)) => Value::Path(bound, field.clone()),
            _ => v.clone(),
        },
        Value::Equals(target, value) => Value::Equals(Box::new(substitute_value(target, args)), Box::new(substitute_value(value, args))),
        Value::Set(target, value) => Value::Set(Box::new(substitute_value(target, args)), Box::new(substitute_value(value, args))),
        Value::Translated(key, named) => Value::Translated(key.clone(), named.iter().map(|(n, v)| (n.clone(), substitute_value(v, args))).collect()),
        // A parameter named inside an expression is replaced by its argument's tokens.
        Value::Expr(expr) => match syn::parse2::<syn::Expr>(substitute_tokens(quote::ToTokens::to_token_stream(&**expr), args)) {
            Ok(expr) => Value::Expr(Box::new(expr)),
            Err(_) => v.clone(),
        },
        other => other.clone(),
    }
}

/// `tokens` with each identifier that's a parameter replaced by its argument, as Rust: a name,
/// `item.field`, a literal, or (in parentheses) an expression.
fn substitute_tokens(tokens: proc_macro2::TokenStream, args: &[(String, Value)]) -> proc_macro2::TokenStream {
    use proc_macro2::{Group, TokenTree};
    use quote::{ToTokens, quote};
    let mut out = proc_macro2::TokenStream::new();
    let mut after_dot = false;
    for tree in tokens {
        match &tree {
            // `x.name` is a field or method called `name`, not the parameter.
            TokenTree::Ident(ident) if !after_dot => match args.iter().find(|(p, _)| ident == p).map(|(_, v)| v) {
                Some(Value::Ident(name)) => out.extend(quote!(#name)),
                Some(Value::Path(item, field)) => out.extend(quote!(#item.#field)),
                Some(Value::Str(lit)) => out.extend(quote!(#lit)),
                Some(Value::Number(n, span)) => out.extend(std::iter::once(TokenTree::Literal({
                    let mut lit = proc_macro2::Literal::f64_unsuffixed(*n);
                    lit.set_span(*span);
                    lit
                }))),
                Some(Value::Expr(expr)) => out.extend(quote!((#expr))),
                // `chosen: role == "family"` given to `if chosen { a } else { b }`.
                Some(Value::Equals(target, compared)) => match (&**target, &**compared) {
                    (Value::Ident(name), Value::Str(lit)) => out.extend(quote!((#name == #lit))),
                    (Value::Path(item, field), Value::Str(lit)) => out.extend(quote!((#item.#field == #lit))),
                    _ => out.extend(tree.to_token_stream()),
                },
                _ => out.extend(tree.to_token_stream()),
            },
            TokenTree::Group(group) => {
                let mut inner = Group::new(group.delimiter(), substitute_tokens(group.stream(), args));
                inner.set_span(group.span());
                out.extend(std::iter::once(TokenTree::Group(inner)));
            }
            _ => out.extend(tree.to_token_stream()),
        }
        after_dot = matches!(&tree, TokenTree::Punct(p) if p.as_char() == '.');
    }
    out
}

/// A value where the view's own forms end (at `,` or the end of the arguments, or the `{` of
/// an `if`); anything longer is parsed as a Rust expression. `role == "family"` stays the
/// view's comparison; `modal == FOUND` (not a string literal) is an expression.
fn value_or_expr(input: ParseStream) -> syn::Result<Value> {
    use syn::parse::discouraged::Speculative;
    let fork = input.fork();
    match fork.parse::<Value>() {
        Ok(value) => {
            if (fork.is_empty() || fork.peek(Token![,])) && is_views_own(&value) {
                input.advance_to(&fork);
                return Ok(value);
            }
        }
        // `t("key", …)` is the view's own, so its mistakes are said as such (not left to rustc
        // as a call of a function `t`).
        Err(error) if is_translation(input) => return Err(error),
        Err(_) => {}
    }
    Ok(Value::Expr(Box::new(unparen(input.parse()?))))
}

/// `t("…"` comes next.
fn is_translation(input: ParseStream) -> bool {
    let fork = input.fork();
    let Ok(ident) = fork.parse::<Ident>() else { return false };
    if ident != "t" || !fork.peek(token::Paren) {
        return false;
    }
    let inside = |fork: ParseStream| -> syn::Result<bool> {
        let args;
        parenthesized!(args in fork);
        Ok(args.peek(LitStr))
    };
    inside(&fork).unwrap_or(false)
}

/// An `if`'s test when it's a Rust expression (None: the view's own `name`, `!name`,
/// `item.field` or `field == "value"`, parsed by the `if`).
fn if_expression(input: ParseStream) -> syn::Result<Option<syn::Expr>> {
    let fork = input.fork();
    if fork.peek(Token![!]) {
        fork.parse::<Token![!]>()?;
    }
    if let Ok(value) = fork.parse::<Value>() {
        // `if ready(x)` calls a function: Rust's, not an action.
        if fork.peek(token::Brace) && is_views_own(&value) && !matches!(value, Value::Call(..)) {
            return Ok(None);
        }
    }
    Ok(Some(unparen(syn::Expr::parse_without_eager_brace(input)?)))
}

/// `role == "family"` is the view's comparison; `modal == FOUND` is Rust's.
fn is_views_own(value: &Value) -> bool {
    match value {
        Value::Equals(_, compared) => matches!(**compared, Value::Str(_)),
        _ => true,
    }
}

/// `(a && b)` as `a && b`: the method's body needs no parentheses.
fn unparen(expr: syn::Expr) -> syn::Expr {
    match expr {
        syn::Expr::Paren(paren) => unparen(*paren.expr),
        other => other,
    }
}

/// `component …` definitions, as many as come next.
fn parse_components(input: ParseStream) -> syn::Result<Vec<Component>> {
    let mut components = Vec::new();
    while input.peek(component) {
        input.parse::<component>()?;
        let name: Ident = input.parse()?;
        let list;
        parenthesized!(list in input);
        let (mut params, mut optional) = (Vec::new(), Vec::new());
        while !list.is_empty() {
            let param: Ident = list.parse()?;
            if list.peek(Token![?]) {
                list.parse::<Token![?]>()?;
                optional.push(param.clone());
            }
            params.push(param);
            if !list.is_empty() {
                list.parse::<Token![,]>()?;
            }
        }
        let body;
        braced!(body in input);
        let root: Node = body.parse()?;
        if !body.is_empty() {
            return Err(body.error("a component has one root element; wrap siblings in a Column or Row"));
        }
        // The slots: parameters written alone as an element, and `children`.
        let mut bare: Vec<String> = Vec::new();
        root.walk(&mut |node| {
            if node.is_bare() && !bare.contains(&node.kind.to_string()) {
                bare.push(node.kind.to_string());
            }
        });
        let mut slots: Vec<Ident> = params.iter().filter(|p| *p != CHILDREN && bare.contains(&p.to_string())).cloned().collect();
        if bare.iter().any(|b| b == CHILDREN) || params.iter().any(|p| p == CHILDREN) {
            let span = params.iter().find(|p| *p == CHILDREN).map_or(name.span(), Ident::span);
            slots.push(Ident::new(CHILDREN, span));
        }
        params.retain(|p| !slots.contains(p));
        components.push(Component { name, params, optional, slots, body: root });
    }
    Ok(components)
}

/// What's wrong with a component's definition as written: the misuses of its slots.
pub fn definition_errors(component: &Component) -> Vec<syn::Error> {
    let mut errors = Vec::new();
    let name = &component.name;
    if component.body.is_bare() && component.slots.iter().any(|s| *s == component.body.kind) {
        errors.push(syn::Error::new(component.body.kind.span(), format!("{name}'s root can't be its slot `{}`: wrap it in a Column (or a Card…)", component.body.kind)));
    }
    // A use's `label:` goes on the component's root, so a parameter can't be called that.
    for param in component.params.iter().filter(|p| crate::attributes::SHARED.contains(&p.to_string().as_str())) {
        errors.push(syn::Error::new(param.span(), format!("{name}'s parameter `{param}` is a shared attribute's name, and those are reserved: `{param}:` at a use goes on the component's root. Rename the parameter")));
    }
    // `children` is always the slot's word, used alone or not.
    let mut slots = component.slots.clone();
    if !slots.iter().any(|s| s == CHILDREN) {
        slots.push(Ident::new(CHILDREN, component.name.span()));
    }
    for slot in &slots {
        let mut seen = 0;
        component.body.walk(&mut |node| {
            if node.kind != *slot || node.kind == "if" || node.kind == "for" {
                return;
            }
            if !node.is_bare() {
                errors.push(syn::Error::new(node.kind.span(), format!("`{slot}` is {name}'s slot: write it alone (`{slot}`) where what's given for it goes")));
            } else {
                seen += 1;
                if seen == 2 {
                    errors.push(syn::Error::new(node.kind.span(), format!("`{slot}` is in {name} twice: a slot's children go in one place")));
                }
            }
        });
        let mut values = Vec::new();
        component.body.walk(&mut |node| {
            let mut all: Vec<&Value> = node.positional.iter().chain(node.named.iter().map(|(_, v)| v)).collect();
            if let Some((_, test)) = &node.condition {
                all.push(test);
            }
            for value in all {
                if names(value).iter().any(|n| slot == n) {
                    values.push(value.span());
                }
            }
        });
        if let Some(span) = values.first() {
            errors.push(syn::Error::new(*span, format!("`{slot}` is {name}'s slot (it's written as an element in the body), so it can't be a value too")));
        }
    }
    errors
}

/// The names a value is made of (for an expression, every identifier in it).
pub fn names(value: &Value) -> Vec<String> {
    fn tokens(stream: proc_macro2::TokenStream, out: &mut Vec<String>) {
        for tree in stream {
            match tree {
                proc_macro2::TokenTree::Ident(ident) => out.push(ident.to_string()),
                proc_macro2::TokenTree::Group(group) => tokens(group.stream(), out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    match value {
        Value::Ident(name) => out.push(name.to_string()),
        Value::Call(name, args) => {
            out.push(name.to_string());
            out.extend(args.iter().map(Ident::to_string));
        }
        Value::Path(item, _) => out.push(item.to_string()),
        Value::Equals(a, b) | Value::Set(a, b) => {
            out.extend(names(a));
            out.extend(names(b));
        }
        Value::Expr(expr) => tokens(quote::ToTokens::to_token_stream(&**expr), &mut out),
        Value::Translated(_, args) => out.extend(args.iter().flat_map(|(_, value)| names(value))),
        Value::Str(_) | Value::Number(..) => {}
    }
    out
}

/// The body of `twinui::components! { … }`: components every screen in the crate can use.
pub struct SharedComponents(pub Vec<Component>);

impl Parse for SharedComponents {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let components = parse_components(input)?;
        if !input.is_empty() {
            return Err(input.error("components! holds only `component Name(param, …) { … }` definitions"));
        }
        Ok(SharedComponents(components))
    }
}

/// The components in a crate's `src/components.rs` (a `twinui::components! { … }`), if it has one.
pub fn shared_components(crate_dir: &std::path::Path) -> syn::Result<Vec<Component>> {
    let path = crate_dir.join("src/components.rs");
    let Ok(text) = std::fs::read_to_string(&path) else { return Ok(Vec::new()) };
    let file = syn::parse_file(&text).map_err(|e| syn::Error::new(proc_macro2::Span::call_site(), format!("{}: {e}", path.display())))?;
    let mut components = Vec::new();
    for item in file.items {
        if let syn::Item::Macro(m) = item {
            if m.mac.path.segments.last().is_some_and(|s| s.ident == "components") {
                let shared: SharedComponents = syn::parse2(m.mac.tokens)
                    .map_err(|e| syn::Error::new(proc_macro2::Span::call_site(), format!("{}: {e}", path.display())))?;
                components.extend(shared.0);
            }
        }
    }
    Ok(components)
}

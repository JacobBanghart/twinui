//! The raw syntax of `screen! { struct … impl … view { … } }`, before any checking.

use proc_macro2::Span;
use syn::parse::{Parse, ParseStream};
use syn::{Ident, ItemImpl, ItemStruct, LitStr, Token, braced, parenthesized, token};

syn::custom_keyword!(view);

pub struct RawScreen {
    pub item_struct: ItemStruct,
    /// Structs after the state: records a List can show (`Vec<Note>`).
    pub records: Vec<ItemStruct>,
    pub item_impl: Option<ItemImpl>,
    pub view_keyword: Span,
    /// `view(on_appear: method) { … }`
    pub view_args: Vec<(Ident, Value)>,
    pub root: Node,
}

/// `Kind(positional, name: value) |binding, binding| { children }`; every part after the kind
/// is optional.
pub struct Node {
    /// `if` for a conditional (see `condition`).
    pub kind: Ident,
    /// `if !name { … } else { … }`: (negated, name).
    pub condition: Option<(bool, Ident)>,
    pub else_children: Vec<Node>,
    pub positional: Vec<Value>,
    pub named: Vec<(Ident, Value)>,
    pub bindings: Vec<Ident>,
    pub children: Vec<Node>,
}

pub enum Value {
    Str(LitStr),
    Number(f64, Span),
    Ident(Ident),
    /// `remove(index)`: an action called with names bound in scope.
    Call(Ident, Vec<Ident>),
    /// `note.text`: a field of a List row's record.
    Path(Ident, Ident),
}

impl Value {
    pub fn span(&self) -> Span {
        match self {
            Value::Str(lit) => lit.span(),
            Value::Number(_, span) => *span,
            Value::Ident(ident) | Value::Call(ident, _) | Value::Path(ident, _) => ident.span(),
        }
    }
}

impl Parse for RawScreen {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let item_struct: ItemStruct = input.parse()?;
        let mut records = Vec::new();
        while !input.peek(Token![impl]) && !input.peek(view) && !input.is_empty() {
            records.push(input.parse()?);
        }
        let item_impl = if input.peek(Token![impl]) { Some(input.parse()?) } else { None };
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
        Ok(RawScreen { item_struct, records, item_impl, view_keyword: keyword.span, view_args, root })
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
            // `for item in items { … }`: a `for` node listing `items`, binding `item`.
            let keyword: Token![for] = input.parse()?;
            let item: Ident = input.parse()?;
            input.parse::<Token![in]>()?;
            let list: Ident = input.parse()?;
            let children = nodes(input)?;
            return Ok(Node {
                kind: Ident::new("for", keyword.span),
                condition: None,
                else_children: Vec::new(),
                positional: vec![Value::Ident(list)],
                named: Vec::new(),
                bindings: vec![item],
                children,
            });
        }
        if input.peek(Token![if]) {
            let keyword: Token![if] = input.parse()?;
            let negated = input.peek(Token![!]);
            if negated {
                input.parse::<Token![!]>()?;
            }
            let name: Ident = input.parse()?;
            let children = nodes(input)?;
            let mut else_children = Vec::new();
            if input.peek(Token![else]) {
                input.parse::<Token![else]>()?;
                else_children = nodes(input)?;
            }
            return Ok(Node {
                kind: Ident::new("if", keyword.span),
                condition: Some((negated, name)),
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
                    named.push((name, args.parse()?));
                } else if named.is_empty() {
                    positional.push(args.parse()?);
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
        let ident: Ident = input.parse()?;
        if input.peek(Token![.]) {
            input.parse::<Token![.]>()?;
            return Ok(Value::Path(ident, input.parse()?));
        }
        if input.peek(token::Paren) {
            let args;
            parenthesized!(args in input);
            let names = args.parse_terminated(Ident::parse, Token![,])?;
            return Ok(Value::Call(ident, names.into_iter().collect()));
        }
        Ok(Value::Ident(ident))
    }
}

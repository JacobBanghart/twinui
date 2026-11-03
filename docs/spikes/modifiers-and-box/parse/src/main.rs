//! The view grammar of crates/twinui-dsl/src/ast.rs (Node, Value), cut down, with the two
//! candidate extensions:
//!
//! - A: `Kind(args).modifier(args).modifier …` before the bindings and children;
//! - C: `Kind(args) [look, name: value, …]` before the bindings and children.
//!
//! B (attributes) is today's grammar unchanged. `cargo run -- FILE…` parses each file as a
//! sequence of nodes and prints what it found; `cargo run -- --probe` shows half-typed input.

use proc_macro2::{Span, TokenStream};
use syn::parse::{Parse, ParseStream};
use syn::{Ident, LitStr, Token, braced, bracketed, parenthesized, token};

#[derive(Debug)]
#[allow(dead_code)]
enum Value {
    Str(String),
    Number(f64),
    Ident(String),
    Path(String, String),
    Call(String, Vec<String>),
    Translated(String),
    Equals(Box<Value>, Box<Value>),
    Set(Box<Value>, Box<Value>),
}

#[derive(Debug, Default)]
struct Args {
    positional: Vec<Value>,
    named: Vec<(String, Value)>,
}

#[derive(Debug)]
#[allow(dead_code)]
struct Modifier {
    name: Ident,
    args: Args,
}

#[derive(Debug)]
#[allow(dead_code)]
struct Node {
    kind: String,
    args: Args,
    /// A's chain, in the order written.
    chain: Vec<Modifier>,
    /// C's block: bare names (looks, flags) and `name: value`.
    block: Vec<(String, Option<Value>)>,
    children: Vec<Node>,
    else_children: Vec<Node>,
    /// Problems the parser recovered from (a dangling `.`): reported, but the tree is whole, so
    /// the editor's expansion keeps its shape.
    recovered: Vec<(Span, String)>,
}

impl Parse for Value {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(LitStr) {
            return Ok(Value::Str(input.parse::<LitStr>()?.value()));
        }
        if input.peek(syn::LitInt) {
            return Ok(Value::Number(input.parse::<syn::LitInt>()?.base10_parse()?));
        }
        if input.peek(syn::LitFloat) {
            return Ok(Value::Number(input.parse::<syn::LitFloat>()?.base10_parse()?));
        }
        if input.peek(syn::LitBool) {
            return Ok(Value::Ident(input.parse::<syn::LitBool>()?.value.to_string()));
        }
        let ident: Ident = input.parse()?;
        if ident == "t" && input.peek(token::Paren) {
            let args;
            parenthesized!(args in input);
            return Ok(Value::Translated(args.parse::<LitStr>()?.value()));
        }
        if ident == "set" && input.peek(token::Paren) {
            let args;
            parenthesized!(args in input);
            let target: Value = args.parse()?;
            args.parse::<Token![,]>()?;
            return Ok(Value::Set(Box::new(target), Box::new(args.parse()?)));
        }
        let value = if input.peek(Token![.]) && input.peek2(Ident) && !input.peek3(token::Paren) {
            // `place.tag`; but `x.padding(…)` is a chain on the element, not a path.
            input.parse::<Token![.]>()?;
            Value::Path(ident.to_string(), input.parse::<Ident>()?.to_string())
        } else if input.peek(token::Paren) {
            let args;
            parenthesized!(args in input);
            let names = args.parse_terminated(Ident::parse, Token![,])?;
            return Ok(Value::Call(ident.to_string(), names.iter().map(|n| n.to_string()).collect()));
        } else {
            Value::Ident(ident.to_string())
        };
        if input.peek(Token![==]) {
            input.parse::<Token![==]>()?;
            return Ok(Value::Equals(Box::new(value), Box::new(input.parse()?)));
        }
        Ok(value)
    }
}

/// `(positional…, name: value…)`, as today.
fn args(input: ParseStream) -> syn::Result<Args> {
    let mut out = Args::default();
    let args;
    parenthesized!(args in input);
    while !args.is_empty() {
        if args.peek(Ident) && args.peek2(Token![:]) && !args.peek2(Token![::]) {
            let name: Ident = args.parse()?;
            args.parse::<Token![:]>()?;
            out.named.push((name.to_string(), args.parse()?));
        } else if out.named.is_empty() {
            out.positional.push(args.parse()?);
        } else {
            return Err(args.error("positional arguments come before named ones"));
        }
        if !args.is_empty() {
            args.parse::<Token![,]>()?;
        }
    }
    Ok(out)
}

fn nodes(input: ParseStream) -> syn::Result<Vec<Node>> {
    let body;
    braced!(body in input);
    let mut out = Vec::new();
    while !body.is_empty() {
        out.push(body.parse()?);
    }
    Ok(out)
}

impl Parse for Node {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let blank = |kind: &str| Node {
            kind: kind.into(),
            args: Args::default(),
            chain: Vec::new(),
            block: Vec::new(),
            children: Vec::new(),
            else_children: Vec::new(),
            recovered: Vec::new(),
        };
        if input.peek(Token![if]) {
            input.parse::<Token![if]>()?;
            if input.peek(Token![!]) {
                input.parse::<Token![!]>()?;
            }
            let _test: Value = input.parse()?;
            let mut node = blank("if");
            node.children = nodes(input)?;
            if input.peek(Token![else]) {
                input.parse::<Token![else]>()?;
                node.else_children = nodes(input)?;
            }
            return Ok(node);
        }
        let kind: Ident = input.parse()?;
        let mut node = blank(&kind.to_string());
        if input.peek(token::Paren) {
            node.args = args(input)?;
        }
        // A: `.name(args)` steps. A modifier is snake_case; an UpperCamel name after a `.` is the
        // next element, and the `.` before it was left dangling while typing: noted, and the
        // element parsed as the next sibling, so the tree (and the editor's expansion) keeps
        // the shape it will have once the name is typed.
        while input.peek(Token![.]) {
            let dot: Token![.] = input.parse()?;
            let next_is_modifier = input.fork().parse::<Ident>().is_ok_and(|i| i.to_string().starts_with(|c: char| c.is_ascii_lowercase()));
            if !next_is_modifier {
                node.recovered.push((dot.span, "a `.` with no modifier after it".into()));
                break;
            }
            let name: Ident = input.parse()?;
            let args = if input.peek(token::Paren) { args(input)? } else { Args::default() };
            node.chain.push(Modifier { name, args });
        }
        // C: `[look, name: value, …]`.
        if input.peek(token::Bracket) {
            let block;
            bracketed!(block in input);
            while !block.is_empty() {
                let name: Ident = block.parse()?;
                let value = if block.peek(Token![:]) {
                    block.parse::<Token![:]>()?;
                    Some(block.parse()?)
                } else {
                    None
                };
                node.block.push((name.to_string(), value));
                if !block.is_empty() {
                    block.parse::<Token![,]>()?;
                }
            }
        }
        if input.peek(Token![|]) {
            input.parse::<Token![|]>()?;
            while !input.peek(Token![|]) {
                input.parse::<Ident>()?;
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                }
            }
            input.parse::<Token![|]>()?;
        }
        if input.peek(token::Brace) {
            node.children = nodes(input)?;
        }
        Ok(node)
    }
}

struct Nodes(Vec<Node>);

impl Parse for Nodes {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut out = Vec::new();
        while !input.is_empty() {
            out.push(input.parse()?);
        }
        Ok(Nodes(out))
    }
}

#[derive(Default, Debug)]
struct Stats {
    nodes: usize,
    chain_steps: usize,
    longest_chain: usize,
    block_items: usize,
    recovered: usize,
    /// The same modifier twice in one chain: only meaningful if order is kept.
    repeated: usize,
}

fn stats(nodes: &[Node], s: &mut Stats) {
    for n in nodes {
        s.nodes += 1;
        s.chain_steps += n.chain.len();
        s.longest_chain = s.longest_chain.max(n.chain.len());
        s.block_items += n.block.len();
        s.recovered += n.recovered.len();
        let mut seen = std::collections::HashSet::new();
        s.repeated += n.chain.iter().filter(|m| !seen.insert(m.name.to_string())).count();
        stats(&n.children, s);
        stats(&n.else_children, s);
    }
}

fn parse(text: &str) -> syn::Result<Vec<Node>> {
    let tokens: TokenStream = text.parse().map_err(|e| syn::Error::new(Span::call_site(), format!("{e:?}")))?;
    syn::parse2::<Nodes>(tokens).map(|n| n.0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--probe") {
        // What the parser sees while a chain is half typed, and with rust-analyzer's
        // completion placeholder at the cursor.
        for (what, text) in [
            ("typed `Text(x).` then the next line", "Column { Text(x).\n Spacer(size: 4) }"),
            ("rust-analyzer's placeholder at the cursor", "Column { Text(x).intellijRulezz\n Spacer(size: 4) }"),
            ("half-typed modifier name", "Column { Text(x).padd\n Spacer(size: 4) }"),
            ("modifier with an empty argument list", "Column { Text(x).padding()\n Spacer(size: 4) }"),
            ("half-typed value", "Column { Text(x).padding(\n Spacer(size: 4) }"),
            ("C: block half typed", "Column { Text(x) [padd]\n Spacer(size: 4) }"),
            ("B: attribute half typed", "Column { Text(x, padd)\n Spacer(size: 4) }"),
            ("B: attribute with no value yet", "Column { Text(x, padding: )\n Spacer(size: 4) }"),
            ("a value that is a path, then a chain", "Column { Text(place.name).id(place.tag) }"),
        ] {
            match parse(text) {
                Ok(nodes) => {
                    let col = &nodes[0];
                    let kids: Vec<String> = col
                        .children
                        .iter()
                        .map(|n| {
                            let chain: Vec<String> = n.chain.iter().map(|m| m.name.to_string()).collect();
                            let block: Vec<String> = n.block.iter().map(|(b, _)| b.clone()).collect();
                            let rec = if n.recovered.is_empty() { String::new() } else { format!(" (recovered: {})", n.recovered[0].1) };
                            format!("{}{}{}{rec}", n.kind, if chain.is_empty() { String::new() } else { format!(" .{}", chain.join(" .")) }, if block.is_empty() { String::new() } else { format!(" [{}]", block.join(", ")) })
                        })
                        .collect();
                    println!("{what}: ok: {}", kids.join(" | "));
                }
                Err(e) => println!("{what}: parse error: {e}"),
            }
        }
        return;
    }
    for path in args {
        let text = std::fs::read_to_string(&path).unwrap();
        match parse(&text) {
            Ok(nodes) => {
                let mut s = Stats::default();
                stats(&nodes, &mut s);
                println!("{path}: ok: {s:?}");
            }
            Err(e) => println!("{path}: parse error: {e}"),
        }
    }
}

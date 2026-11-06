//! Helpers shared by the Swift and Kotlin emitters.

/// UniFFI's name for a Rust identifier in Swift and Kotlin: `orbit_summary` → `orbitSummary`,
/// `r#type` → `type`, `myURL` → `myUrl` (heck's, as UniFFI's bindings use).
pub fn camel(name: &str) -> String {
    heck::ToLowerCamelCase::to_lower_camel_case(name.replace("r#", "").as_str())
}

/// UniFFI's name for a Rust type in Swift and Kotlin, and a Rust identifier as part of a type
/// name: `rows` → `Rows`, `mobility_options` → `MobilityOptions`, `FAQModel` → `FaqModel`.
pub fn pascal(name: &str) -> String {
    heck::ToUpperCamelCase::to_upper_camel_case(name.replace("r#", "").as_str())
}

/// Kotlin's hard keywords: not a name anywhere without quoting it, not even after a `.`.
pub const KOTLIN_KEYWORDS: &[&str] = &[
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in", "interface", "is", "null", "object", "package", "return", "super", "this", "throw", "true", "try",
    "typealias", "typeof", "val", "var", "when", "while",
];

/// Swift's keywords: what can't be declared without quoting it, as a store's property or a row's
/// name is. A method called after a `.` can be most of them.
pub const SWIFT_KEYWORDS: &[&str] = &[
    "associatedtype", "case", "catch", "default", "defer", "deinit", "enum", "extension", "fallthrough", "fileprivate", "func", "guard", "import", "init", "inout", "internal", "let", "nil",
    "operator", "private", "protocol", "public", "repeat", "rethrows", "self", "static", "struct", "subscript", "switch", "throws", "where", "some", "any",
];

/// Whether the emitters can't declare a field, a theme token or a local with this camelCase
/// name (the checker says so for the first two; a row's item is written around it, [`local`]).
pub fn is_keyword(name: &str) -> bool {
    KOTLIN_KEYWORDS.contains(&name) || SWIFT_KEYWORDS.contains(&name)
}

/// Whether the emitters can't call an action with this camelCase name (`.self` and `.init`
/// mean something else to Swift).
pub fn is_keyword_call(name: &str) -> bool {
    KOTLIN_KEYWORDS.contains(&name) || name == "self" || name == "init"
}

/// Names the emitted code gives its own locals and parameters (a screen's `store`, its
/// `modifier`, SwiftUI's `body`, what an element's body names): a row's item or index can't
/// shadow them.
pub const LOCALS: &[&str] = &["store", "content", "modifier", "body", "window", "inner", "g", "it", "translated", "rowIndex"];

/// A row's item or index as a local of the emitted code: as written, unless that's taken
/// ([`LOCALS`], [`is_keyword`]); then with `_` after it, which camelCase never ends in.
pub fn local(name: &syn::Ident) -> String {
    let name = name.to_string().replace("r#", "");
    if LOCALS.contains(&name.as_str()) || is_keyword(&name) { format!("{name}_") } else { name }
}

/// What of a row's locals in scope (outermost first, as name and type) a piece of generated code
/// reads: what it has to be passed. An inner row's name hides an outer one. Read from the code, so
/// nothing a piece reads is missed; a word that only looks like a local (in a literal, a named
/// argument) is an argument too many, which is harmless.
pub fn row_locals(rows: &[(String, String)], code: &str) -> Vec<(String, String)> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let reads = |name: &str| {
        code.match_indices(name).any(|(at, _)| {
            let before = code[..at].chars().next_back().is_some_and(|c| word(c) || c == '.');
            let after = code[at + name.len()..].chars().next().is_some_and(word);
            !before && !after
        })
    };
    let mut read: Vec<(String, String)> = Vec::new();
    for (name, ty) in rows.iter().rev() {
        if !read.iter().any(|(taken, _)| taken == name) && reads(name) {
            read.push((name.clone(), ty.clone()));
        }
    }
    read.reverse();
    read
}

/// Words of a generated comment: nothing in them can end it, or open another (Kotlin's nest).
pub fn comment(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().replace("/*", "/ *").replace("*/", "* /")
}

/// A Swift string literal.
pub fn swift_str(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            c if is_unprintable(c) => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A control character or line separator, which a string literal can't hold as it is.
fn is_unprintable(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}

/// A Kotlin string literal (`$` would start a template).
pub fn kotlin_str(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '$' => out.push_str("\\$"),
            '\n' => out.push_str("\\n"),
            c if is_unprintable(c) => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `12` rather than `12.0`, so `12.dp` and `spacing: 12` read naturally.
pub fn num(value: f64) -> String {
    if value.fract() == 0.0 { format!("{}", value as i64) } else { format!("{value}") }
}

/// Indented source lines.
#[derive(Default)]
pub struct Code {
    out: String,
    depth: usize,
}

impl Code {
    pub fn line(&mut self, text: impl AsRef<str>) {
        let text = text.as_ref();
        if text.is_empty() {
            self.out.push('\n');
        } else {
            for _ in 0..self.depth {
                self.out.push_str("    ");
            }
            self.out.push_str(text);
            self.out.push('\n');
        }
    }

    /// A line ending in `{`, the block's lines, and `}` + `close` (`)`, `.padding(16)`, …).
    pub fn block(&mut self, open: impl AsRef<str>, close: &str, body: impl FnOnce(&mut Code)) {
        self.line(format!("{} {{", open.as_ref()));
        self.depth += 1;
        body(self);
        self.depth -= 1;
        self.line(format!("}}{close}"));
    }

    /// Like [`block`](Self::block) for openers that end in their own `{ params ->` / `{ params in`.
    pub fn lambda(&mut self, open: impl AsRef<str>, close: &str, body: impl FnOnce(&mut Code)) {
        self.line(open);
        self.depth += 1;
        body(self);
        self.depth -= 1;
        self.line(format!("}}{close}"));
    }

    pub fn indent(&mut self, body: impl FnOnce(&mut Code)) {
        self.depth += 1;
        body(self);
        self.depth -= 1;
    }

    /// An empty buffer at this one's indentation: for a piece that may go in place or elsewhere.
    pub fn nested(&self) -> Code {
        Code { out: String::new(), depth: self.depth }
    }

    /// Another buffer's lines, as they are.
    pub fn raw(&mut self, text: &str) {
        self.out.push_str(text);
    }

    pub fn line_count(&self) -> usize {
        self.out.lines().count()
    }

    pub fn depth(&self) -> usize {
        self.depth
    }

    pub fn finish(self) -> String {
        self.out
    }
}

/// Lines moved from one indentation to another (`from` and `to` in levels of four spaces).
pub fn reindent(text: &str, from: usize, to: usize) -> String {
    let (cut, pad) = ("    ".repeat(from), "    ".repeat(to));
    let mut out = String::new();
    for line in text.lines() {
        if !line.is_empty() {
            out.push_str(&pad);
            out.push_str(line.strip_prefix(cut.as_str()).unwrap_or(line));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camel_matches_uniffi() {
        assert_eq!(camel("orbit_summary"), "orbitSummary");
        assert_eq!(camel("canvas_0"), "canvas0");
        assert_eq!(camel("set_draft"), "setDraft");
        assert_eq!(camel("add"), "add");
        assert_eq!(camel("myURL"), "myUrl");
        assert_eq!(camel("r#type"), "type");
        assert_eq!(pascal("FAQModel"), "FaqModel");
        assert_eq!(pascal("K02ARow"), "K02aRow");
    }

    #[test]
    fn a_piece_takes_the_row_locals_it_reads() {
        let rows: Vec<(String, String)> = [("note", "Note"), ("index", "Int"), ("row", "Row"), ("index", "Int32")].map(|(n, t)| (n.into(), t.into())).to_vec();
        let names = |code: &str| row_locals(&rows, code).into_iter().map(|(n, t)| format!("{n}: {t}")).collect::<Vec<_>>();
        assert_eq!(names("Text(note.text)"), ["note: Note"]);
        assert_eq!(names("store.note; notes; rowIndex; index_"), Vec::<String>::new());
        assert_eq!(names("remove(index.toUInt()); row.a; note.b"), ["note: Note", "row: Row", "index: Int32"], "the inner `index`");
    }

    #[test]
    fn literals_escape() {
        assert_eq!(swift_str("a \"b\" \\"), r#""a \"b\" \\""#);
        assert_eq!(kotlin_str("$5"), r#""\$5""#);
        assert_eq!(kotlin_str("a\rb\u{7}"), r#""a\u000db\u0007""#);
        assert_eq!(swift_str("a\rb"), r#""a\u{d}b""#);
    }
}

//! Helpers shared by the Swift and Kotlin emitters.

/// UniFFI's name for a Rust identifier in Swift and Kotlin: `orbit_summary` → `orbitSummary`.
pub fn camel(name: &str) -> String {
    let mut out = String::new();
    for (i, part) in name.split('_').filter(|p| !p.is_empty()).enumerate() {
        if i == 0 {
            out.push_str(&part.to_lowercase());
        } else {
            let mut chars = part.chars();
            if let Some(first) = chars.next() {
                out.extend(first.to_uppercase());
                out.push_str(chars.as_str());
            }
        }
    }
    out
}

/// A Rust identifier as part of a type name: `rows` → `Rows`, `mobility_options` → `MobilityOptions`.
pub fn pascal(name: &str) -> String {
    let camel = camel(name);
    let mut chars = camel.chars();
    chars.next().map_or(String::new(), |first| first.to_uppercase().chain(chars).collect())
}

/// A Swift string literal.
pub fn swift_str(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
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
    }

    #[test]
    fn literals_escape() {
        assert_eq!(swift_str("a \"b\" \\"), r#""a \"b\" \\""#);
        assert_eq!(kotlin_str("$5"), r#""\$5""#);
    }
}

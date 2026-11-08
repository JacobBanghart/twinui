//! Just enough XML for `xctrace export`: elements, attributes and text, and its tables' rows with
//! their `id`/`ref` cells resolved.

use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Element>,
    pub text: String,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    pub fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }

    /// Every element below this one named `name`, depth first.
    pub fn descendants<'a>(&'a self, name: &'a str, out: &mut Vec<&'a Element>) {
        for c in &self.children {
            if c.name == name {
                out.push(c);
            }
            c.descendants(name, out);
        }
    }
}

fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find(';').unwrap_or(rest.len() - 1);
        let entity = &rest[1..end];
        match entity {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            _ => match entity.strip_prefix("#x").map(|h| u32::from_str_radix(h, 16)).or_else(|| entity.strip_prefix('#').map(|d| d.parse())) {
                Some(Ok(c)) => out.extend(char::from_u32(c)),
                _ => out.push_str(&rest[..=end]),
            },
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

/// The document's root element.
pub fn parse(text: &str) -> Result<Element, String> {
    let mut stack = vec![Element::default()];
    let mut rest = text;
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            stack.last_mut().unwrap().text.push_str(&unescape(rest));
            break;
        };
        if lt > 0 {
            stack.last_mut().unwrap().text.push_str(&unescape(&rest[..lt]));
        }
        rest = &rest[lt..];
        if let Some(r) = rest.strip_prefix("<!--") {
            rest = &r[r.find("-->").ok_or("an unclosed comment")? + 3..];
            continue;
        }
        if rest.starts_with("<?") || rest.starts_with("<!") {
            rest = &rest[rest.find('>').ok_or("an unclosed declaration")? + 1..];
            continue;
        }
        let gt = tag_end(rest).ok_or("an unclosed tag")?;
        let tag = &rest[1..gt];
        rest = &rest[gt + 1..];
        if let Some(name) = tag.strip_prefix('/') {
            let done = stack.pop().ok_or("a close without an open")?;
            if done.name != name.trim() || stack.is_empty() {
                return Err(format!("</{}> closes <{}>", name.trim(), done.name));
            }
            stack.last_mut().unwrap().children.push(done);
            continue;
        }
        let (tag, empty) = match tag.strip_suffix('/') {
            Some(t) => (t, true),
            None => (tag, false),
        };
        let name_end = tag.find(|c: char| c.is_whitespace()).unwrap_or(tag.len());
        let mut element = Element { name: tag[..name_end].to_string(), ..Default::default() };
        let mut attrs = &tag[name_end..];
        while let Some(eq) = attrs.find('=') {
            let key = attrs[..eq].trim().to_string();
            let after = attrs[eq + 1..].trim_start();
            let quote = after.chars().next().ok_or("an attribute without a value")?;
            let close = after[1..].find(quote).ok_or("an unclosed attribute")? + 1;
            element.attrs.push((key, unescape(&after[1..close])));
            attrs = &after[close + 1..];
        }
        if empty {
            stack.last_mut().unwrap().children.push(element);
        } else {
            stack.push(element);
        }
    }
    if stack.len() != 1 {
        return Err(format!("<{}> isn't closed", stack.last().unwrap().name));
    }
    let mut root = stack.pop().unwrap();
    root.children.pop().ok_or_else(|| "no element".to_string())
}

/// Where a tag ends: its `>`, outside attribute quotes.
fn tag_end(s: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), c) if c == q => quote = None,
            (None, '>') => return Some(i),
            _ => {}
        }
    }
    None
}

/// An `xctrace export --xpath …` table's rows, as cells by column mnemonic, with each `ref` cell
/// (anywhere below) replaced by the element it refers to.
pub fn rows(node: &Element) -> Vec<HashMap<String, Element>> {
    let Some(schema) = node.child("schema") else { return Vec::new() };
    let columns: Vec<String> = schema.children.iter().filter(|c| c.name == "col").map(|c| c.child("mnemonic").map_or(String::new(), |m| m.text.clone())).collect();
    let mut ids: HashMap<String, Element> = HashMap::new();
    fn resolve(e: &Element, ids: &mut HashMap<String, Element>) -> Element {
        if let Some(r) = e.attr("ref") {
            if let Some(found) = ids.get(r) {
                return found.clone();
            }
        }
        let mut out = Element { name: e.name.clone(), attrs: e.attrs.clone(), text: e.text.clone(), children: Vec::new() };
        out.children = e.children.iter().map(|c| resolve(c, ids)).collect();
        if let Some(id) = e.attr("id") {
            ids.insert(id.to_string(), out.clone());
        }
        out
    }
    let mut out = Vec::new();
    for row in node.children.iter().filter(|c| c.name == "row") {
        let mut cells = HashMap::new();
        for (cell, column) in row.children.iter().zip(&columns) {
            cells.insert(column.clone(), resolve(cell, &mut ids));
        }
        out.push(cells);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements_attributes_and_text() {
        let doc = parse("<?xml version=\"1.0\"?>\n<!-- c --><a x='1' y=\"a&gt;b\"><b>t &amp; u</b><c/></a>").unwrap();
        assert_eq!(doc.name, "a");
        assert_eq!((doc.attr("x"), doc.attr("y")), (Some("1"), Some("a>b")));
        assert_eq!(doc.child("b").unwrap().text, "t & u");
        assert!(doc.child("c").is_some());
        assert!(parse("<a><b></a>").is_err());
        assert!(parse("<a>").is_err());
    }

    /// A row's cells by column, a `ref` resolved to its element with that element's children.
    #[test]
    fn rows_resolve_refs() {
        let doc = parse(
            "<trace-query-result><node><schema name=\"s\"><col><mnemonic>start</mnemonic></col><col><mnemonic>process</mnemonic></col></schema>\
             <row><start-time id=\"1\" fmt=\"00:00.1\">100</start-time><process id=\"2\" fmt=\"App (42)\"><pid id=\"3\">42</pid></process></row>\
             <row><start-time id=\"4\">200</start-time><process ref=\"2\"/></row></node></trace-query-result>",
        )
        .unwrap();
        let rows = rows(doc.child("node").unwrap());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1]["start"].text, "200");
        assert_eq!(rows[1]["process"].attr("fmt"), Some("App (42)"));
        assert_eq!(rows[1]["process"].child("pid").unwrap().text, "42");
    }
}

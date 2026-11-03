//! Design tokens: an app's theme.toml (next to its Cargo.toml), read when a screen is checked
//! and turned into a `Tokens` object for each platform. Views name tokens instead of numbers
//! and colors: `padding: lg`, `color: text_secondary`, `style: caption`.
//!
//! ```toml
//! [spacing]
//! sm = 8
//! lg = 16
//! [radius]
//! card = 12
//! [colors]
//! tint = { light = "#2563EB", dark = "#60A5FA" }
//! [text]
//! caption = { size = 13, line = 18, weight = "medium" }
//!
//! # What an element gets when the view doesn't say (any element):
//! [defaults.Card]
//! background = "card"
//! border = "border"
//!
//! # A named look, given with `look: dialog_card` (what the view writes wins):
//! [look.dialog_card]
//! radius = "radius_xl"
//! padding = "xl"
//! align = "center"
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use crate::check::Weight;
use crate::text::{Code, camel};

#[derive(Default, Clone)]
pub struct Theme {
    pub spacing: BTreeMap<String, f64>,
    pub radius: BTreeMap<String, f64>,
    /// (light, dark), as 0xAARRGGBB.
    pub colors: BTreeMap<String, (u32, u32)>,
    pub text: BTreeMap<String, TextToken>,
    /// `[field]`: what a TextField that doesn't say gets (`style = "field"`, `background =
    /// "card"`, `radius = "radius_md"`, `height = 44`…), so an app's fields look alike.
    pub field: BTreeMap<String, toml::Value>,
    /// `[defaults.Card]`: attributes every element of a kind gets unless the view gives them.
    pub defaults: BTreeMap<String, Attributes>,
    /// `[look.name]`: attributes an element gets with `look: name`, unless the view gives them.
    pub looks: BTreeMap<String, Attributes>,
}

/// Attributes as theme.toml writes them: names (a token, a keyword, `true`) and numbers.
pub type Attributes = BTreeMap<String, toml::Value>;

#[derive(Clone)]
pub struct TextToken {
    pub size: f64,
    pub line: Option<f64>,
    pub weight: Option<Weight>,
    /// Extra space between letters, in points.
    pub tracking: Option<f64>,
    /// Android: the font's extra padding above and below (TextView's default; Compose's is off).
    pub font_padding: bool,
}

impl Theme {
    /// The theme in `dir`/theme.toml; none there is an empty theme.
    pub fn load(dir: &Path) -> Result<Theme, String> {
        let path = dir.join("theme.toml");
        let Ok(text) = std::fs::read_to_string(&path) else { return Ok(Theme::default()) };
        let table: toml::Table = text.parse().map_err(|e| format!("{}: {e}", path.display()))?;
        let mut theme = Theme::default();
        let number = |section: &str, key: &str, value: &toml::Value| -> Result<f64, String> {
            value
                .as_float()
                .or_else(|| value.as_integer().map(|i| i as f64))
                .ok_or_else(|| format!("{}: [{section}] {key} is a number", path.display()))
        };
        for (section, value) in &table {
            let entries = value.as_table().ok_or_else(|| format!("{}: [{section}] is a table", path.display()))?;
            for (key, value) in entries {
                match section.as_str() {
                    "spacing" => {
                        theme.spacing.insert(key.clone(), number(section, key, value)?);
                    }
                    "radius" => {
                        theme.radius.insert(key.clone(), number(section, key, value)?);
                    }
                    "colors" => {
                        let (light, dark) = match value {
                            toml::Value::String(both) => (both.as_str(), both.as_str()),
                            toml::Value::Table(t) => {
                                let get = |k: &str| t.get(k).and_then(|v| v.as_str());
                                let light = get("light").ok_or_else(|| format!("{}: colors.{key} needs light", path.display()))?;
                                (light, get("dark").unwrap_or(light))
                            }
                            _ => return Err(format!("{}: colors.{key} is \"#RRGGBB\" or {{ light, dark }}", path.display())),
                        };
                        let parse = |hex: &str| parse_color(hex).ok_or_else(|| format!("{}: colors.{key}: \"{hex}\" isn't #RRGGBB or #AARRGGBB", path.display()));
                        theme.colors.insert(key.clone(), (parse(light)?, parse(dark)?));
                    }
                    "text" => {
                        let t = value.as_table().ok_or_else(|| format!("{}: text.{key} is {{ size, line, weight, tracking, font_padding }}", path.display()))?;
                        let size = number("text", key, t.get("size").ok_or_else(|| format!("{}: text.{key} needs size", path.display()))?)?;
                        let line = t.get("line").map(|v| number("text", key, v)).transpose()?;
                        let weight = match t.get("weight").and_then(|v| v.as_str()) {
                            None => None,
                            Some("regular") => Some(Weight::Regular),
                            Some("medium") => Some(Weight::Medium),
                            Some("semibold") => Some(Weight::Semibold),
                            Some("bold") => Some(Weight::Bold),
                            Some(other) => return Err(format!("{}: text.{key}.weight \"{other}\" isn't regular, medium, semibold or bold", path.display())),
                        };
                        let tracking = t.get("tracking").map(|v| number("text", key, v)).transpose()?;
                        let font_padding = t.get("font_padding").and_then(|v| v.as_bool()).unwrap_or(false);
                        theme.text.insert(key.clone(), TextToken { size, line, weight, tracking, font_padding });
                    }
                    "field" => {
                        const KEYS: [&str; 8] = ["style", "color", "placeholder_color", "background", "border", "radius", "height", "padding_x"];
                        if !KEYS.contains(&key.as_str()) {
                            return Err(format!("{}: [field] {key}: a field's look is {}", path.display(), KEYS.join(", ")));
                        }
                        // Names (a style, a color, a token) and numbers; anything else can't be a look.
                        let ok = match value {
                            toml::Value::String(token) => syn::parse_str::<syn::Ident>(token).is_ok(),
                            toml::Value::Integer(_) | toml::Value::Float(_) => true,
                            _ => false,
                        };
                        if !ok {
                            return Err(format!("{}: [field] {key} = {value}: a theme name (\"card\") or a number", path.display()));
                        }
                        theme.field.insert(key.clone(), value.clone());
                    }
                    "defaults" | "look" => {
                        let table = value.as_table().ok_or_else(|| format!("{}: [{section}.{key}] is a table of attributes", path.display()))?;
                        if section == "defaults" && !crate::check::ELEMENTS.contains(&key.as_str()) {
                            return Err(format!("{}: [defaults.{key}]: no element `{key}` (elements: {})", path.display(), crate::check::ELEMENTS.join(", ")));
                        }
                        if section == "look" && syn::parse_str::<syn::Ident>(key).is_err() {
                            return Err(format!("{}: [look.{key}]: a look's name is a Rust-style name", path.display()));
                        }
                        let mut attributes = Attributes::new();
                        for (attribute, value) in table {
                            let ok = match value {
                                toml::Value::String(name) => syn::parse_str::<syn::Ident>(name).is_ok(),
                                toml::Value::Integer(_) | toml::Value::Float(_) | toml::Value::Boolean(_) => true,
                                _ => false,
                            };
                            if !ok || attribute == "id" || attribute == "look" {
                                return Err(format!("{}: [{section}.{key}] {attribute} = {value}: an attribute (not id or look) and a theme name (\"card\"), a number or true/false", path.display()));
                            }
                            attributes.insert(attribute.clone(), value.clone());
                        }
                        if section == "defaults" { &mut theme.defaults } else { &mut theme.looks }.insert(key.clone(), attributes);
                    }
                    other => return Err(format!("{}: unknown section [{other}] (spacing, radius, colors, text, field, defaults, look)", path.display())),
                }
            }
        }
        Ok(theme)
    }

    /// A spacing or radius token's value.
    pub fn length(&self, name: &str) -> Option<f64> {
        self.spacing.get(name).or_else(|| self.radius.get(name)).copied()
    }

    pub fn lengths(&self) -> Vec<String> {
        self.spacing.keys().chain(self.radius.keys()).cloned().collect()
    }
}

fn parse_color(hex: &str) -> Option<u32> {
    let digits = hex.strip_prefix('#')?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    match digits.len() {
        6 => Some(0xFF00_0000 | value),
        8 => Some(value),
        _ => None,
    }
}

fn kotlin_weight(weight: Weight) -> &'static str {
    match weight {
        Weight::Regular => "Normal",
        Weight::Medium => "Medium",
        Weight::Semibold => "SemiBold",
        Weight::Bold => "Bold",
    }
}

fn swift_weight(weight: Weight) -> &'static str {
    match weight {
        Weight::Regular => "regular",
        Weight::Medium => "medium",
        Weight::Semibold => "semibold",
        Weight::Bold => "bold",
    }
}

/// `Tokens` for Compose, in the app's package.
pub fn emit_kotlin(theme: &Theme, package: &str) -> String {
    let mut code = Code::default();
    code.line("// Generated by twinui from theme.toml. Do not edit.");
    code.line("@file:Suppress(\"ktlint\", \"unused\")");
    code.line("");
    code.line(format!("package {package}"));
    code.line("");
    for import in [
        "androidx.compose.foundation.isSystemInDarkTheme",
        "androidx.compose.runtime.Composable",
        "androidx.compose.ui.graphics.Color",
        "androidx.compose.ui.text.PlatformTextStyle",
        "androidx.compose.ui.text.TextStyle",
        "androidx.compose.ui.text.style.LineHeightStyle",
        "androidx.compose.ui.text.font.FontWeight",
        "androidx.compose.ui.unit.sp",
    ] {
        code.line(format!("import {import}"));
    }
    code.line("");
    code.line("/** The app's theme.toml: colors follow the system's light or dark mode. */");
    code.block("object Tokens", "", |code| {
        for (name, (light, dark)) in &theme.colors {
            code.line(format!(
                "val {}: Color @Composable get() = if (isSystemInDarkTheme()) Color(0x{dark:08X}) else Color(0x{light:08X})",
                camel(name)
            ));
        }
        for (name, token) in &theme.text {
            let mut args = vec![format!("fontSize = {}.sp", crate::text::num(token.size))];
            if let Some(line) = token.line {
                args.push(format!("lineHeight = {}.sp", crate::text::num(line)));
                // The whole line box, as on iOS: Compose's default trims the space above the
                // first line and below the last, so one line would measure only its glyphs.
                args.push("lineHeightStyle = LineHeightStyle(LineHeightStyle.Alignment.Center, LineHeightStyle.Trim.None)".into());
            }
            if let Some(weight) = token.weight {
                args.push(format!("fontWeight = FontWeight.{}", kotlin_weight(weight)));
            }
            if let Some(tracking) = token.tracking {
                args.push(format!("letterSpacing = {}.sp", crate::text::num(tracking)));
            }
            if token.font_padding {
                args.push("platformStyle = PlatformTextStyle(includeFontPadding = true)".into());
            }
            code.line(format!("val {} = TextStyle({})", camel(name), args.join(", ")));
        }
    });
    code.finish()
}

/// `Tokens` for SwiftUI.
pub fn emit_swift(theme: &Theme) -> String {
    let mut code = Code::default();
    code.line("// Generated by twinui from theme.toml. Do not edit.");
    code.line("");
    code.line("import SwiftUI");
    code.line("import UIKit");
    code.line("");
    code.line("/// The app's theme.toml: colors follow the system's light or dark mode.");
    code.block("enum Tokens", "", |code| {
        for (name, (light, dark)) in &theme.colors {
            code.line(format!("static let {} = Color(UIColor {{ $0.userInterfaceStyle == .dark ? {} : {} }})", camel(name), ui_color(*dark), ui_color(*light)));
        }
        for (name, token) in &theme.text {
            let weight = token.weight.map_or(String::new(), |w| format!(", weight: .{}", swift_weight(w)));
            code.line(format!("static let {} = Font.system(size: {}{weight})", camel(name), crate::text::num(token.size)));
            // A Font can't carry letter spacing; Text applies it with .tracking.
            code.line(format!("static let {}Tracking: CGFloat = {}", camel(name), crate::text::num(token.tracking.unwrap_or(0.0))));
        }
    });
    code.finish()
}

fn ui_color(argb: u32) -> String {
    let channel = |shift: u32| format!("{:.3}", ((argb >> shift) & 0xFF) as f64 / 255.0);
    format!("UIColor(red: {}, green: {}, blue: {}, alpha: {})", channel(16), channel(8), channel(0), channel(24))
}

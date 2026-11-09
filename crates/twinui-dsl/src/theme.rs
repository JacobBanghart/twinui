//! Design tokens: an app's theme.toml (next to its Cargo.toml), read when a screen is checked
//! and turned into a `Tokens` object for each platform. Views name tokens instead of numbers
//! and colors: `padding: lg`, `color: text_secondary`, `style: caption`.
//!
//! ```toml
//! [spacing]
//! sm = 8
//! lg = 16
//! [radius]
//! card = 10
//!
//! # The raw values, the brand. theme.toml names them; a view doesn't (it names roles).
//! [palette]
//! white = "#FFFFFF"
//! indigo = { 300 = "#9AA5E8", 900 = "#262C6E" }
//! teal = { 500 = "#1F9E8F" }
//!
//! # Roles: what each color is for. A role is a palette name ("indigo.900"), one at an alpha
//! # ("white@40%"), or "#RRGGBB", once or { light, dark }; `on` names the role for content on it.
//! # twinui's own defaults read the core roles (COLOR_ROLES), and they become Material's color
//! # scheme and iOS's tint. The app adds its own.
//! [colors]
//! primary = { light = "indigo.900", dark = "indigo.300", on = "on_primary" }
//! on_primary = "white"
//! accent = { light = "teal.500", on = "on_primary" }
//!
//! # Type styles; the core names (TEXT_ROLES) become Material's typography.
//! [text]
//! caption = { size = 12, line = 16, weight = "medium" }
//! highlight = { size = 40, line = 48, weight = "bold", max_scale = 1.5 }
//!
//! # What an element gets when the view doesn't say (any element):
//! [defaults.Text]
//! color = "text"
//!
//! # A named look, given with `look: callout` (what the view writes wins). Looks and defaults
//! # may name the palette as well as roles:
//! [look.callout]
//! radius = "card"
//! padding = "lg"
//! background = "indigo.300@20%"
//!
//! # The wallpaper's colors (Android 12+) for what the theme doesn't set: off once it sets colors.
//! [platform]
//! dynamic_color = false
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::check::Weight;
use crate::text::{Code, camel};

/// The color roles twinui knows: (role, what reads it, the Material color-scheme roles made
/// from it). An app's theme names any of them it has; each one it has becomes these Material
/// roles, so Material's own components (Button, Switch, TextField, dialogs) wear the app's
/// colors. `primary` is iOS's tint as well.
pub const COLOR_ROLES: &[(&str, &str, &[&str])] = &[
    ("background", "Behind the screen; content on it is `text`.", &["background"]),
    (
        "surface",
        "A Card's fill when it names none; content on it is `text`.",
        &["surface", "surfaceContainerLowest", "surfaceContainerLow", "surfaceContainer", "surfaceContainerHigh", "surfaceContainerHighest"],
    ),
    ("text", "A Text's and an Icon's color when they name none and sit on no fill with its own `on`.", &["onBackground", "onSurface"]),
    ("text_secondary", "A `caption`'s color when the app has no caption style of its own.", &["onSurfaceVariant"]),
    ("border", "A Card's edge when it names no fill.", &["outline", "outlineVariant"]),
    ("primary", "The accent: Progress and a Card's progress, Material's filled controls, iOS's tint.", &["primary"]),
    ("on_primary", "Content on `primary` (unless `primary` names its own `on`).", &["onPrimary"]),
    ("error", "Errors; a destructive Button.", &["error"]),
    ("on_error", "Content on `error` (unless `error` names its own `on`).", &["onError"]),
];

/// The type roles twinui knows: (role, what it's for, the Material typography styles made from
/// it). `style: title` and the others name the app's style when it has one, the platform's when
/// not; a Text with no `style:` is `body`.
pub const TEXT_ROLES: &[(&str, &str, &[&str])] = &[
    ("display", "Big numbers and splash titles.", &["displayLarge", "displayMedium", "displaySmall"]),
    ("title", "A screen's title; a dialog's.", &["headlineLarge", "headlineMedium", "headlineSmall"]),
    ("headline", "A section's heading.", &["titleLarge", "titleMedium", "titleSmall"]),
    ("body", "Text's default; a dialog's message, a field's text.", &["bodyLarge", "bodyMedium"]),
    ("label", "A control's label (Material's buttons).", &["labelLarge", "labelMedium"]),
    ("caption", "Secondary text, smaller.", &["bodySmall"]),
    ("small", "The smallest text.", &["labelSmall"]),
];

/// The type roles a view may name without the app's own style of that name: (role, SwiftUI's,
/// Material's). The rest of [`TEXT_ROLES`] (`display`, `label`, `small`) are styles an app
/// defines in theme.toml's `[text]` to name them; the checker's list and the reference's are this.
pub const PLATFORM_TEXT_STYLES: &[(&str, &str, &str)] = &[
    ("title", "`.title`, bold", "headlineMedium"),
    ("headline", "`.headline`", "titleMedium"),
    ("body", "`.body`", "bodyLarge"),
    ("caption", "`.caption`", "bodySmall"),
];

#[derive(Default, Clone)]
pub struct Theme {
    pub spacing: BTreeMap<String, f64>,
    pub radius: BTreeMap<String, f64>,
    /// `[palette]`: the raw values, by the name theme.toml gives them (`white`, `indigo.700`),
    /// as 0xAARRGGBB. Views can't name them.
    pub palette: BTreeMap<String, u32>,
    /// The colors views name: `[colors]`'s roles, and (in [`Self::private`]) the palette colors
    /// looks and defaults name. (light, dark), as 0xAARRGGBB.
    pub colors: BTreeMap<String, (u32, u32)>,
    /// A role's content color: its `on = "role"`.
    pub on: BTreeMap<String, String>,
    /// Colors made for a look's or a default's palette name (`palette_indigo_300_a20`): theme.toml's
    /// to use, not a view's.
    pub private: BTreeSet<String>,
    pub text: BTreeMap<String, TextToken>,
    /// `[defaults.Card]`: attributes every element of a kind gets unless the view gives them.
    pub defaults: BTreeMap<String, Attributes>,
    /// `[look.name]`: attributes an element gets with `look: name`, unless the view gives them.
    pub looks: BTreeMap<String, Attributes>,
    /// `[platform] dynamic_color`: Material You's wallpaper colors (Android 12+) under the
    /// theme's. Defaults to on only for a theme without colors.
    pub dynamic_color: bool,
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
    /// The most the user's text size scales it (1.5: at most half as big again), on both
    /// platforms. None: as far as the system goes.
    pub max_scale: Option<f64>,
}

impl Theme {
    /// The theme in `dir`/theme.toml; none there is an empty theme.
    pub fn load(dir: &Path) -> Result<Theme, String> {
        let path = dir.join("theme.toml");
        let Ok(text) = std::fs::read_to_string(&path) else { return Ok(Theme::default()) };
        let file = path.display().to_string();
        let table: toml::Table = text.parse().map_err(|e| format!("{file}: {e}"))?;
        let mut theme = Theme::default();
        let number = |section: &str, key: &str, value: &toml::Value| -> Result<f64, String> {
            value
                .as_float()
                .or_else(|| value.as_integer().map(|i| i as f64))
                .filter(|n| n.is_finite() && n.abs() <= 1_000_000.0)
                .ok_or_else(|| format!("{file}: [{section}] {key} is a number, at most 1000000"))
        };
        // The palette first: the roles name it.
        let mut palette = BTreeMap::new();
        if let Some(entries) = table.get("palette") {
            let entries = entries.as_table().ok_or_else(|| format!("{file}: [palette] is a table"))?;
            for (key, value) in entries {
                let hex = |name: &str, value: &toml::Value| -> Result<u32, String> {
                    value.as_str().and_then(parse_color).ok_or_else(|| format!("{file}: palette {name} is \"#RRGGBB\" or \"#AARRGGBB\""))
                };
                match value {
                    // A family: indigo = { 50 = "#…", 900 = "#…" }, named "indigo.900".
                    toml::Value::Table(shades) => {
                        for (shade, value) in shades {
                            palette.insert(format!("{key}.{shade}"), hex(&format!("{key}.{shade}"), value)?);
                        }
                    }
                    other => {
                        palette.insert(key.clone(), hex(key, other)?);
                    }
                }
            }
        }
        let mut dynamic_color = None;
        for (section, value) in &table {
            if section == "palette" {
                continue;
            }
            if section == "field" {
                return Err(format!("{file}: [field] is now [defaults.TextField] (the same attributes)"));
            }
            let entries = value.as_table().ok_or_else(|| format!("{file}: [{section}] is a table"))?;
            for (key, value) in entries {
                match section.as_str() {
                    "spacing" => {
                        theme.spacing.insert(key.clone(), number(section, key, value)?);
                    }
                    "radius" => {
                        theme.radius.insert(key.clone(), number(section, key, value)?);
                    }
                    "colors" => {
                        let resolve = |written: &str| {
                            resolve_in(&palette, written).ok_or_else(|| {
                                format!("{file}: colors.{key}: \"{written}\" is \"#RRGGBB\", \"#AARRGGBB\" or a [palette] name (\"white\", \"indigo.700\"), with an alpha if wanted (\"white@40%\"){}", palette_hint(&palette))
                            })
                        };
                        let (light, dark) = match value {
                            toml::Value::String(both) => {
                                let both = resolve(both)?;
                                (both, both)
                            }
                            toml::Value::Table(t) => {
                                if let Some(extra) = t.keys().find(|k| !["light", "dark", "on"].contains(&k.as_str())) {
                                    return Err(format!("{file}: colors.{key}.{extra}: a color is {{ light, dark, on }}"));
                                }
                                let get = |k: &str| t.get(k).and_then(|v| v.as_str());
                                let light = resolve(get("light").ok_or_else(|| format!("{file}: colors.{key} needs light"))?)?;
                                let dark = get("dark").map(resolve).transpose()?.unwrap_or(light);
                                if let Some(on) = t.get("on") {
                                    let on = on.as_str().ok_or_else(|| format!("{file}: colors.{key}.on names a role (\"text\")"))?;
                                    theme.on.insert(key.clone(), on.to_string());
                                }
                                (light, dark)
                            }
                            _ => return Err(format!("{file}: colors.{key} is a color (\"#RRGGBB\", \"white\", \"indigo.700\") or {{ light, dark, on }}")),
                        };
                        if palette.contains_key(key) {
                            return Err(format!("{file}: `{key}` is both a [palette] color and a role in [colors]: name the role for what it's for"));
                        }
                        theme.colors.insert(key.clone(), (light, dark));
                    }
                    "text" => {
                        let t = value.as_table().ok_or_else(|| format!("{file}: text.{key} is {{ size, line, weight, tracking, font_padding, max_scale }}"))?;
                        let size = number("text", key, t.get("size").ok_or_else(|| format!("{file}: text.{key} needs size"))?)?;
                        let line = t.get("line").map(|v| number("text", key, v)).transpose()?;
                        let weight = match t.get("weight").and_then(|v| v.as_str()) {
                            None => None,
                            Some("regular") => Some(Weight::Regular),
                            Some("medium") => Some(Weight::Medium),
                            Some("semibold") => Some(Weight::Semibold),
                            Some("bold") => Some(Weight::Bold),
                            Some(other) => return Err(format!("{file}: text.{key}.weight \"{other}\" isn't regular, medium, semibold or bold")),
                        };
                        let tracking = t.get("tracking").map(|v| number("text", key, v)).transpose()?;
                        let font_padding = t.get("font_padding").and_then(|v| v.as_bool()).unwrap_or(false);
                        let max_scale = t.get("max_scale").map(|v| number("text", key, v)).transpose()?;
                        if max_scale.is_some_and(|m| m <= 1.0) {
                            return Err(format!("{file}: text.{key}.max_scale is more than 1: a style caps how far text grows with the user's text size, and can't turn that off"));
                        }
                        if let Some(extra) = t.keys().find(|k| !["size", "line", "weight", "tracking", "font_padding", "max_scale"].contains(&k.as_str())) {
                            return Err(format!("{file}: text.{key}.{extra}: a text style is {{ size, line, weight, tracking, font_padding, max_scale }}"));
                        }
                        theme.text.insert(key.clone(), TextToken { size, line, weight, tracking, font_padding, max_scale });
                    }
                    "platform" => match key.as_str() {
                        "dynamic_color" => {
                            dynamic_color = Some(value.as_bool().ok_or_else(|| format!("{file}: [platform] dynamic_color is true or false"))?);
                        }
                        other => return Err(format!("{file}: [platform] {other}: the platform section has dynamic_color")),
                    },
                    "defaults" | "look" => {
                        let table = value.as_table().ok_or_else(|| format!("{file}: [{section}.{key}] is a table of attributes"))?;
                        if section == "defaults" && key == "Card" {
                            return Err(format!("{file}: [defaults.Card] is [look.card] now: a Card is a Column with that look"));
                        }
                        if section == "defaults" && key == "Stack" {
                            return Err(format!("{file}: [defaults.Stack] is [defaults.Box] now"));
                        }
                        if section == "defaults" && !crate::check::ELEMENTS.contains(&key.as_str()) {
                            return Err(format!("{file}: [defaults.{key}]: no element `{key}` (elements: {})", crate::check::ELEMENTS.join(", ")));
                        }
                        if section == "look" && syn::parse_str::<syn::Ident>(key).is_err() {
                            return Err(format!("{file}: [look.{key}]: a look's name is a Rust-style name"));
                        }
                        let mut attributes = Attributes::new();
                        for (attribute, value) in table {
                            // A palette color (checked once the roles are all read).
                            let ok = match value {
                                toml::Value::String(name) => syn::parse_str::<syn::Ident>(name).is_ok() || name.contains(['.', '@']),
                                toml::Value::Integer(_) | toml::Value::Float(_) | toml::Value::Boolean(_) => true,
                                _ => false,
                            };
                            if !ok || attribute == "id" || attribute == "look" {
                                return Err(format!("{file}: [{section}.{key}] {attribute} = {value}: an attribute (not id or look) and a theme name (\"surface\", \"indigo.700\"), a number or true/false"));
                            }
                            attributes.insert(attribute.clone(), value.clone());
                        }
                        if section == "defaults" { &mut theme.defaults } else { &mut theme.looks }.insert(key.clone(), attributes);
                    }
                    other => return Err(format!("{file}: unknown section [{other}] (spacing, radius, palette, colors, text, defaults, look, platform)")),
                }
            }
        }
        theme.palette = palette;
        for (role, on) in &theme.on {
            if !theme.colors.contains_key(on) {
                let roles: Vec<String> = theme.colors.keys().cloned().collect();
                return Err(format!("{file}: colors.{role}.on = \"{on}\": `on` names a role in [colors]{}", crate::check::hint(&roles)));
            }
        }
        // A look's or a default's palette name becomes a color of its own, for that look only.
        let mut private = Vec::new();
        for (section, attributes) in theme.defaults.iter_mut().map(|(k, a)| (format!("defaults.{k}"), a)).chain(theme.looks.iter_mut().map(|(k, a)| (format!("look.{k}"), a))) {
            for (attribute, value) in attributes.iter_mut() {
                let toml::Value::String(name) = value else { continue };
                if theme.colors.contains_key(name.as_str()) {
                    continue;
                }
                let is_palette = theme.palette.contains_key(name.split('@').next().unwrap_or_default());
                if !is_palette && !name.contains(['.', '@']) {
                    continue;
                }
                let palette = &theme.palette;
                let Some(argb) = resolve_in(palette, name).filter(|_| !name.starts_with('#')) else {
                    return Err(format!("{file}: [{section}] {attribute} = \"{name}\": not a [palette] color (\"white\", \"indigo.700\", \"white@40%\"){}", palette_hint(palette)));
                };
                let token = private_name(name);
                private.push((token.clone(), argb));
                *value = toml::Value::String(token);
            }
        }
        for (token, argb) in private {
            theme.colors.insert(token.clone(), (argb, argb));
            theme.private.insert(token);
        }
        theme.dynamic_color = dynamic_color.unwrap_or(theme.colors.is_empty());
        // Tokens.kt and Tokens.swift hold each as a name of its own.
        let mut names: BTreeMap<String, String> = BTreeMap::new();
        for (section, name) in theme.colors.keys().map(|n| ("colors", n)).chain(theme.text.keys().map(|n| ("text", n))) {
            let written = camel(name);
            if crate::text::is_keyword(&written) {
                return Err(format!("{file}: {section}.{name}: `{written}` is a keyword in Kotlin or Swift, which the theme's generated code can't name; rename it"));
            }
            if let Some(other) = names.insert(written.clone(), format!("{section}.{name}")) {
                return Err(format!("{file}: {other} and {section}.{name} are both `{written}` in the theme's generated code; rename one"));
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

    /// The colors a view can name: the roles.
    pub fn roles(&self) -> Vec<String> {
        self.colors.keys().filter(|c| !self.private.contains(*c)).cloned().collect()
    }

    /// The role for content on `fill`: its `on`, else the role `on_<fill>`, else `text` on the
    /// background and surface roles. None: content keeps the color it had (a fill like `clear`).
    pub fn on(&self, fill: &str) -> Option<String> {
        if let Some(on) = self.on.get(fill) {
            return Some(on.clone());
        }
        let named = format!("on_{fill}");
        if self.colors.contains_key(&named) {
            return Some(named);
        }
        (matches!(fill, "background" | "surface") && self.colors.contains_key("text")).then(|| "text".to_string())
    }

    /// The palette entry a view wrote by mistake (`white`, or `indigo_700` for `indigo.700`).
    pub fn palette_name(&self, written: &str) -> Option<String> {
        if self.palette.contains_key(written) {
            return Some(written.to_string());
        }
        let (family, shade) = written.rsplit_once('_')?;
        let dotted = format!("{family}.{shade}");
        self.palette.contains_key(&dotted).then_some(dotted)
    }

    /// The roles that are this color (in light mode or dark).
    pub fn roles_of(&self, argb: u32) -> Vec<String> {
        self.colors.iter().filter(|(name, (light, dark))| !self.private.contains(*name) && (*light == argb || *dark == argb)).map(|(name, _)| name.clone()).collect()
    }
}

fn resolve_in(palette: &BTreeMap<String, u32>, written: &str) -> Option<u32> {
    let (name, alpha) = match written.split_once('@') {
        Some((name, alpha)) => {
            let percent: f64 = alpha.strip_suffix('%')?.trim().parse().ok()?;
            if !(0.0..=100.0).contains(&percent) {
                return None;
            }
            (name.trim(), Some(percent))
        }
        None => (written, None),
    };
    let argb = if name.starts_with('#') { parse_color(name)? } else { *palette.get(name)? };
    Some(match alpha {
        // Of the color's own alpha: "white@40%" is 0x66 on white's 0xFF.
        Some(percent) => {
            let a = ((argb >> 24) as f64 * percent / 100.0).round() as u32;
            (a << 24) | (argb & 0x00FF_FFFF)
        }
        None => argb,
    })
}

/// The color a look's `"indigo.300@20%"` becomes: `palette_indigo_300_a20`.
fn private_name(written: &str) -> String {
    let mut name = String::from("palette_");
    for c in written.chars() {
        match c {
            '@' => name.push_str("_a"),
            '%' => {}
            c if c.is_ascii_alphanumeric() => name.push(c.to_ascii_lowercase()),
            _ => name.push('_'),
        }
    }
    name
}

fn palette_hint(palette: &BTreeMap<String, u32>) -> String {
    if palette.is_empty() { String::new() } else { format!(" (palette: {})", palette.keys().cloned().collect::<Vec<_>>().join(", ")) }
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

/// The Material color-scheme roles the theme sets, each with the app's role it comes from.
fn material_colors(theme: &Theme) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for (role, _, material) in COLOR_ROLES {
        // Content colors follow the fill's `on` where it names one.
        let source = match *role {
            "on_primary" => theme.on.get("primary").cloned().or_else(|| theme.colors.contains_key("on_primary").then(|| "on_primary".into())),
            "on_error" => theme.on.get("error").cloned().or_else(|| theme.colors.contains_key("on_error").then(|| "on_error".into())),
            role => theme.colors.contains_key(role).then(|| role.to_string()),
        };
        let Some(source) = source else { continue };
        for slot in *material {
            // onSurface and onBackground: what's on each (its `on`), `text` otherwise.
            let source = match *slot {
                "onSurface" => theme.on.get("surface").cloned().unwrap_or_else(|| source.clone()),
                "onBackground" => theme.on.get("background").cloned().unwrap_or_else(|| source.clone()),
                _ => source.clone(),
            };
            out.push((*slot, source));
        }
    }
    out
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
        "androidx.compose.material3.ColorScheme",
        "androidx.compose.material3.Typography",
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
            match token.max_scale {
                // The cap reads the font scale, so the style is read in a composable.
                Some(max) => code.line(format!(
                    "val {}: TextStyle @Composable get() = dev.twinui.runtime.cappedTextStyle(TextStyle({}), {}f)",
                    camel(name),
                    args.join(", "),
                    crate::text::num(max)
                )),
                None => code.line(format!("val {} = TextStyle({})", camel(name), args.join(", "))),
            }
        }
        code.line("");
        code.line("/** Material You's wallpaper colors under the theme's ([platform] dynamic_color). */");
        code.line(format!("const val DYNAMIC_COLOR = {}", theme.dynamic_color));
        code.line("");
        code.line("/** The theme's roles as Material's color scheme, over [base] (Material's own, or the wallpaper's). */");
        code.line("@Composable");
        let colors = material_colors(theme);
        if colors.is_empty() {
            code.line("fun colorScheme(base: ColorScheme): ColorScheme = base");
        } else {
            code.line("fun colorScheme(base: ColorScheme): ColorScheme = base.copy(");
            code.indent(|code| {
                for (slot, role) in &colors {
                    code.line(format!("{slot} = {},", camel(role)));
                }
            });
            code.line(")");
        }
        code.line("");
        code.line("/** The theme's type roles as Material's typography, over [base]. */");
        code.line("@Composable");
        let styles: Vec<(&str, &str)> = TEXT_ROLES.iter().filter(|(role, _, _)| theme.text.contains_key(*role)).flat_map(|(role, _, slots)| slots.iter().map(move |slot| (*slot, *role))).collect();
        if styles.is_empty() {
            code.line("fun typography(base: Typography): Typography = base");
        } else {
            code.line("fun typography(base: Typography): Typography = base.copy(");
            code.indent(|code| {
                for (slot, role) in &styles {
                    code.line(format!("{slot} = {},", camel(role)));
                }
            });
            code.line(")");
        }
    });
    code.finish()
}

/// The UIKit text style a theme style scales with: the one nearest its size at the default
/// text size.
fn relative_to(size: f64) -> &'static str {
    const STYLES: [(&str, f64); 10] = [
        ("largeTitle", 34.0),
        ("title1", 28.0),
        ("title2", 22.0),
        ("title3", 20.0),
        ("body", 17.0),
        ("callout", 16.0),
        ("subheadline", 15.0),
        ("footnote", 13.0),
        ("caption1", 12.0),
        ("caption2", 11.0),
    ];
    STYLES.iter().min_by(|a, b| (a.1 - size).abs().total_cmp(&(b.1 - size).abs())).map_or("body", |s| s.0)
}

/// `Tokens` for SwiftUI.
pub fn emit_swift(theme: &Theme) -> String {
    let mut code = Code::default();
    code.line("// Generated by twinui from theme.toml. Do not edit.");
    code.line("");
    code.line("import SwiftUI");
    code.line("import UIKit");
    code.line("");
    code.line("/// The app's theme.toml: colors follow the system's light or dark mode; text styles follow");
    code.line("/// Dynamic Type (each relative to the UIKit style nearest its size), up to their max_scale.");
    code.block("enum Tokens", "", |code| {
        for (name, (light, dark)) in &theme.colors {
            code.line(format!("static let {} = Color(UIColor {{ $0.userInterfaceStyle == .dark ? {} : {} }})", camel(name), ui_color(*dark), ui_color(*light)));
        }
        for (name, token) in &theme.text {
            let line = token.line.map_or("nil".into(), crate::text::num);
            let weight = swift_weight(token.weight.unwrap_or(Weight::Regular));
            let tracking = crate::text::num(token.tracking.unwrap_or(0.0));
            let max = token.max_scale.map_or("nil".into(), crate::text::num);
            code.line(format!(
                "static let {} = TwinFont(size: {}, line: {line}, weight: .{weight}, tracking: {tracking}, relativeTo: .{}, maxScale: {max})",
                camel(name),
                crate::text::num(token.size),
                relative_to(token.size)
            ));
        }
        // A type, so no role's name (lower camel case) can clash with it.
        code.block("enum Platform", "", |code| {
            code.line("/// The accent: native controls, alerts and links wear the theme's primary.");
            match theme.colors.contains_key("primary") {
                true => code.line("static let tint: Color? = Tokens.primary"),
                false => code.line("static let tint: Color? = nil"),
            }
        });
    });
    code.finish()
}

fn ui_color(argb: u32) -> String {
    let channel = |shift: u32| format!("{:.3}", ((argb >> shift) & 0xFF) as f64 / 255.0);
    format!("UIColor(red: {}, green: {}, blue: {}, alpha: {})", channel(16), channel(8), channel(0), channel(24))
}

/// twinui's own `card` look, under the theme's `[look.card]`: flush children, 16 inside, radius 12,
/// filling across. (Its fill and edge are the theme's roles: `Checker::with_theme`.)
pub fn card_look() -> Attributes {
    let number = |n: i64| toml::Value::Integer(n);
    [("gap", number(0)), ("padding", number(16)), ("radius", number(12)), ("fill", toml::Value::Boolean(true))].into_iter().map(|(name, value)| (name.to_string(), value)).collect()
}

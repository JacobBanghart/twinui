//! The coverage app: every element, attribute and keyword value `screen!` accepts, used at least
//! once, in the parents that change what the emitters write (a Column, a Row, a Card that keeps its natural size, a
//! List row, a Modal). It's not a demo: it exists so that `twinui build android` (Gradle) and
//! `twinui build ios` (xcodebuild) compile every construct the Kotlin and Swift emitters can
//! produce. crates/twinui-dsl/tests/coverage.rs fails when the checker learns an attribute this
//! file doesn't use yet.

uniffi::setup_scaffolding!();

// Components every screen here can use: a module of the crate, so the editor sees them.
mod components;

use twinui::task::{Loadable, blocking};

/// twinui.toml `start`: the catalog of its `[i18n]`.
#[uniffi::export]
pub fn start() {
    twinui::i18n::install(twinui::catalog!());
}

twinui::screen! {
    /// Every element but List (a List can't be inside a Scroll; Rows has it).
    pub struct Gallery {
        /// `#[saved]`: what was typed and counted comes back after the OS ends the app in the
        /// background (twinui::saved).
        #[saved]
        name: String,
        #[saved]
        nickname: Option<String>,
        #[saved]
        count: i32,
        ratio: f64,
        on: bool,
        scrolled: bool,
        open: bool,
        strict: bool,
        /// The bottom sheet's up.
        sheet_up: bool,
        role: String,
        photo: String,
        /// An https: address, for Image(url:).
        avatar: String,
        symbol: String,
        tag: String,
        // A raw identifier: `type` to UniFFI, Kotlin and Swift.
        r#type: String,
        tiles: Vec<Tile>,
        words: Vec<String>,
        form: Form,
        ticks: i32,
        /// twinui::task's convention: the value, `loaded.loading` and `loaded.error` bind.
        loaded: Loadable<Vec<String>>,
    }

    /// A listed record: every field type a record can have.
    pub struct Tile {
        pub title: String,
        pub note: Option<String>,
        pub done: bool,
        pub score: i32,
        pub weight: f64,
    }

    /// A held record: bound field by field, compared in Rust.
    pub struct Form {
        pub email: String,
        pub agree: bool,
        pub plan: String,
        pub r#type: String,
    }

    impl Gallery {
        fn appeared(&mut self) {
            // In a new process the #[saved] fields are back before this runs: keep them.
            if self.name.is_empty() {
                self.name = "Gallery".into();
            }
            if self.tiles.is_empty() {
                self.symbol = "star.fill".into();
                self.avatar = "https://avatars.githubusercontent.com/u/1?s=112".into();
                self.tag = "gallery-bound-id".into();
                self.words = vec!["one".into(), "two".into()];
                self.tiles = vec![
                    Tile { title: "First".into(), note: Some("a note".into()), done: true, score: 3, weight: 0.5 },
                    Tile { title: "Second".into(), note: None, done: false, score: 7, weight: 1.5 },
                ];
            }
        }
        fn left(&mut self) {}
        fn started(&mut self) {}
        fn stopped(&mut self) {}
        fn resumed(&mut self) {}
        fn paused(&mut self) {}
        fn tick(&mut self) {
            self.ticks += 1;
        }
        fn back(&mut self) {
            twinui::navigation::back();
        }
        fn submit(&mut self) {}
        fn reformat(&mut self) {
            self.name = self.name.trim_start().to_owned();
        }
        fn show(&mut self) {
            self.open = true;
        }
        fn show_sheet(&mut self) {
            self.sheet_up = true;
        }
        fn dismiss(&mut self) {
            self.open = false;
            self.sheet_up = false;
        }
        /// A row one place up: a reorderable row's action for screen readers, which can't drag.
        fn raise(&mut self, index: u32) {
            if index > 0 {
                self.moved(index, index - 1);
            }
        }
        fn check(&mut self, index: u32) {
            if let Some(tile) = self.tiles.get_mut(index as usize) {
                tile.done = !tile.done;
            }
        }
        fn remove(&mut self, index: u32) {
            if (index as usize) < self.tiles.len() {
                self.tiles.remove(index as usize);
            }
        }
        fn moved(&mut self, from: u32, to: u32) {
            let (from, to) = (from as usize, to as usize);
            if from < self.tiles.len() && to < self.tiles.len() {
                let tile = self.tiles.remove(from);
                self.tiles.insert(to, tile);
            }
        }
        fn load(&mut self) {
            self.loaded.load(blocking(|| Ok::<_, String>(vec!["loaded".to_owned()])), |gallery: &mut Gallery| &mut gallery.loaded);
        }
        fn rows(&mut self) {
            twinui::navigation::push(Rows::ROUTE);
        }
        fn inputs(&mut self) {
            twinui::navigation::push(Inputs::ROUTE);
        }
        fn has_tiles(&self) -> bool {
            !self.tiles.is_empty()
        }
        fn progress(&self) -> f64 {
            (self.ticks % 10) as f64 / 10.0
        }
        fn summary(&self) -> String {
            format!("{} tiles", self.tiles.len())
        }
        fn label(&self) -> String {
            format!("{} ticks", self.ticks)
        }
        fn animating(&self) -> bool {
            self.on
        }
        pub fn uniforms(&self) -> [f32; 4] {
            [self.ticks as f32, 0.0, 0.0, 0.0]
        }
    }

    // A screen-local component, with an optional parameter.
    component Pill(words, tap, chosen, tint?) {
        if chosen {
            Button(words, action: tap, style: prominent)
        } else {
            Button(words, action: tap, style: plain, label: tint)
        }
    }

    // A dialog as a component: drawn in SwiftUI's overlay as a Modal is.
    component Sheet(shown, heading) {
        Modal(shown: shown, on_dismiss: dismiss) {
            Card { Text(heading) children }
        }
    }

    // A fill around a slot: what's put there sits on it.
    component Filled() {
        Column(background: accent) { Text("Its own words") children }
    }

    // No fill of its own: what's in its body takes the one the use sits on.
    component Plain() {
        Column { Text("Its own words") children }
    }

    view(on_enter: appeared, on_exit: left, on_start: started, on_stop: stopped, on_resume: resumed,
         on_pause: paused, every_second: tick, on_back: back) {
        Scroll(gap: md, padding: 0, padding_x: lg, padding_y: sm, align: start, background: card,
               scrolled: scrolled, id: "gallery-scroll") {
            Caption(words: "Text")
            Text("Literal", style: title, color: accent, weight: regular, id: "gallery-text")
            Text(t("gallery:translated"), style: headline, weight: medium)
            Text(name, style: body, weight: semibold, upper: true, lines: 1, tracking: 1.5, align: center)
            Text(nickname, style: caption, weight: bold, italic: true, strike: true)
            Text(count, style: label)
            Text(ratio, align: start)
            // Runs: one paragraph, each Span with a look of its own, `for` and `if` around them.
            Text(style: body, upper: true, id: "gallery-runs") {
                Span("Runs: ")
                Span(name, weight: bold, color: accent)
                Span(" highlighted", background: card, weight: semibold)
                Span(" medium", weight: medium)
                Span(t("gallery:translated"), italic: true, weight: regular)
                Span(" struck", strike: true)
                for word, index in words {
                    if index == 0 { Span(word, weight: bold) } else { Span(format!(", {word}")) }
                }
                for tile in tiles {
                    if !tile.done { Span(tile.title) } else { Span(tile.title, strike: true, color: if tile.score > 5 { accent } else { muted }, weight: if on { bold } else { regular }) }
                }
            }
            Text(summary)
            if !scrolled { Caption(words: "Scroll for more", lines: 2) }

            Caption(words: "Rows, stacks and flows")
            // What fills takes what the rest leave: a field at its natural width is Material's 280
            // wide, and that beside the rest leaves a phone's row nothing to fill.
            Row(gap: sm, justify: start, id: "gallery-row", fill: true) {
                Text("Fills the row", fill: true)
                Text("Natural width", style: caption)
                TextField(name, placeholder: "In a row", width: 120)
                Divider(color: muted, thickness: 2, id: "gallery-vertical-rule")
            }
            Row(gap: 0, justify: center) { Text("Centered") }
            // `stacks`: side by side when that fits at natural widths, else a column.
            Row(gap: sm, stacks: true, id: "gallery-fits") {
                Text("Fits", id: "gallery-fits-first")
                Text("beside", id: "gallery-fits-second")
            }
            Row(gap: md, stacks: true, justify: center, id: "gallery-stacks") {
                Text("A label far too long to share a phone's row with what comes after it", id: "gallery-stacks-first")
                Divider()
                Button("Its action, also long", action: submit, style: plain, id: "gallery-stacks-second")
            }
            // A Spacer takes a share only where space is shared out.
            Box { Spacer() }
            Flow(width: 120) { Text("A fixed width") Spacer() }
            Row(align: top) {
                Text("Top", fill: true)
                Column(gap: 2, padding: 4, align: center, background: card, id: "gallery-column", fill: true) {
                    Text("A")
                    Text("B")
                }
                Column(align: start, fill: true) { Text("C") }
            }
            Box(align: center, id: "gallery-stack") { Image(asset: "swatch.png", decorative: true) Text("Center") }
            Box(align: top_start) { Text("Top start") }
            Box(align: top_end) { Text("Top end") }
            Box(align: bottom_start) { Text("Bottom start") }
            Box(align: bottom_end, fill: true) { Text("Bottom end, filling") }
            Flow(gap: sm, id: "gallery-flow") {
                for word, index in words {
                    Pill(words: "Chip", tap: set(role, "chip"), chosen: role == "chip", id: "gallery-chip")
                    Text(word)
                }
            }

            Caption(words: "Cards")
            Card(gap: sm, padding: md, radius: card, action: show, background: card, border: card_border,
                 border_width: 2, border_style: solid, progress: ratio, progress_color: accent, shadow: 4,
                 align: start, padding_x: lg, padding_y: sm, min_width: 120, height: 80, opacity: 0.9,
                 label: summary, dimmed: strict, enabled: on, id: "gallery-card") {
                Text("Card")
            }
            Row {
                Card(frame: 64, radius: 32, border_style: dashed, padding: 0, label: "Dashed",
                     progress: progress) {
                    Icon("camera.fill", size: 24, color: muted, decorative: true)
                }
                Card(width: 100, align: center) { Text("Fixed width") }
                Card(label: t("gallery:card"), fill: false) { Text("Rigid") }
            }

            Caption(words: "Inputs")
            TextField(name, placeholder: "Plain", on_submit: submit, id: "gallery-plain-field")
            TextField(form.email, placeholder: t("gallery:email"), style: field, color: accent,
                      placeholder_color: muted, background: card, border: card_border, radius: card,
                      height: 48, padding_x: md, capitalize: words, keyboard: email, on_change: reformat,
                      on_submit: submit, id: "gallery-styled-field")
            TextField(name, placeholder: "Number", background: card, keyboard: number, capitalize: sentences)
            TextField(name, placeholder: "Phone", border: card_border, keyboard: phone)
            TextField(name, placeholder: "Area", style: field, lines: 4, height: 120)
            // Two on one binding: each keeps its own cursor.
            TextField(form.email, placeholder: "The same field", border: card_border, on_change: reformat)
            TextField(form.r#type, placeholder: "A raw identifier", style: field)
            Toggle("Plain toggle", bind: on, id: "gallery-toggle")
            Toggle(t("gallery:agree"), bind: form.agree)
            if form.agree { Text("Agreed") } else { Text("Not yet") }
            Pill(words: "Monthly", tap: set(form.plan, "monthly"), chosen: form.plan == "monthly", tint: "Monthly plan")
            Pill(words: "Yearly", tap: set(form.plan, ""), chosen: form.plan == "")
            Button("Prominent", action: show, style: prominent, id: "gallery-button")
            Button(t("gallery:plain"), action: rows, style: plain, label: t("gallery:open-rows"), id: "gallery-rows")
            Button("Destructive", action: dismiss, style: destructive, label: "Close")
            Button("Pickers and sliders", action: inputs, style: plain, id: "gallery-inputs")
            Button("Bottom sheet", action: show_sheet, style: plain, id: "gallery-show-sheet")

            Caption(words: "Pictures")
            Row {
                Icon("info.circle.fill", label: "Info", id: "gallery-icon")
                Icon("paintbrush.fill", size: 28, color: accent, label: t("gallery:brush"))
                Icon(symbol, decorative: true)
                Image(asset: "swatch.png", label: "Swatch", size: 40, shape: square, id: "gallery-image")
                Image(asset: "swatch.png", label: t("gallery:swatch"), shape: rounded)
                Image(asset: "swatch.png", decorative: true, shape: circle)
            }
            Row(gap: sm) {
                Icon("lightbulb.fill", decorative: true)
                Icon("tshirt.fill", decorative: true)
                Icon("doc.text.fill", decorative: true)
                Icon("bell.fill", decorative: true)
                Icon("mappin.and.ellipse", decorative: true)
                Icon("timer", decorative: true)
                Icon("iphone", decorative: true)
                Icon("plus.circle", decorative: true)
            }
            Row {
                Image(url: avatar, placeholder: "person.circle", failure: "exclamationmark.triangle.fill", label: "Avatar", size: 56, shape: circle, id: "gallery-url-image")
                Image(url: avatar, placeholder: "swatch.png", label: t("gallery:avatar"), shape: rounded, background: card_border)
                Image(url: photo, placeholder: "person.fill", decorative: true, background: accent)
            }
            Row {
                Photo(photo, label: "Photo", size: 56, shape: circle, id: "gallery-photo")
                Photo(photo, label: t("gallery:photo"), shape: rounded)
                Photo(photo, decorative: true, shape: square)
            }
            Canvas(shader: "shaders/flat.wgsl", uniforms: uniforms, animate: animating, height: 120,
                   label: "Pulse", value: label, id: "gallery-canvas")
            Canvas(shader: "shaders/flat.wgsl", uniforms: uniforms, animate: on, label: "Pulse, on")
            Progress(ratio, height: 8, radius: 4, color: accent, track: card_border, id: "gallery-progress")
            Progress(progress)
            // The app's own view (android/kotlin/GalleryBadge.kt, ios/GalleryBadge.swift): a field,
            // a getter, a bound field, an action, a string and a number.
            Native("GalleryBadge", value: ratio, caption: summary, on: bind(on), tap: show, words: "Badge",
                   size: 24, id: "gallery-native")
            Divider()
            Spacer(size: lg, id: "gallery-gap")

            Caption(words: "Expressions and looks")
            // Rust expressions where a bool or words go: each becomes a hidden method of the state.
            if !tiles.is_empty() && count >= 0 { Text("Has tiles", look: note) }
            Text(format!("{} of {}", count, tiles.len()), id: format!("gallery-count-{}", words.len()))
            Card(look: [tile, warm], enabled: !strict, dimmed: ratio > 0.5, action: show, label: "Looked") {
                Text(name.to_uppercase())
            }

            Caption(words: "Values chosen by the state")
            // A color, a number, a keyword and an Icon's symbol, each picked natively by a test.
            Card(background: if on { accent } else { card }, border: if role == "admin" { accent } else if strict { muted } else { card_border },
                 border_width: if open { 2 } else { 1 }, padding: if strict { lg } else { sm }, shadow: if on { 2 } else { 0 },
                 opacity: if count > 3 { 0.5 } else { 1 }, id: "gallery-chosen") {
                Text("Chosen", weight: if on { bold } else { regular }, color: if !on { muted } else { accent })
                Icon(if open { "chevron.up" } else { "chevron.down" }, size: if open { 16 } else { 14 }, decorative: true)
                Spacer(size: if open { lg } else { 0 })
            }
            // Numbers from Rust expressions.
            Card(width: self.progress() * 200.0, height: 4.0 + ratio) { Spacer(size: 0) }
            Progress(ratio * 0.5)
            Caption(words: "The box model: one set of attributes, on every element")
            // From the outside in: margin, size, shadow, clip, background, border, padding, content.
            Text("Chrome on a leaf", margin: 2, margin_x: 4, margin_y: 6, padding: 2, padding_x: sm, padding_y: 4, background: accent,
                 border: card_border, border_width: 2, border_style: dashed, radius: card, shadow: 2, opacity: 0.9, id: "gallery-boxed-text")
            Text("Each side", margin_top: 1, margin_bottom: 2, margin_start: 3, margin_end: 4, padding_top: 1, padding_bottom: 2,
                 padding_start: 3, padding_end: 4, min_width: 80, height: 40, background: card)
            Text("A tappable leaf", action: show, label: summary, enabled: on, dimmed: strict, padding: sm, border: accent)
            Text("Words of a label", label: "Grouped")
            Column(heading: true, value: summary) { Text("A heading with a value") }
            Icon("star.fill", label: "Star", action: show, width: 48, height: 40, radius: 8, background: card, padding: 2,
                 margin_start: sm, id: "gallery-boxed-icon")
            Image(asset: "swatch.png", decorative: true, margin: 2, padding: 2, border: accent, action: show, id: "gallery-boxed-image")
            Photo(photo, decorative: true, margin_y: 2, opacity: 0.5, action: show, shadow: 1)
            Row(gap: if open { lg } else { sm }, padding: sm, margin_bottom: 4, radius: if strict { 16 } else { 8 }, background: accent,
                action: show, label: "A tappable row", id: "gallery-boxed-row", fill: true) {
                Text("On its fill's color", lines: if open { 1 } else { 2 }, tracking: if strict { 1.5 } else { 0 }, fill: true)
                Icon("chevron.right", decorative: true)
            }
            Column(gap: self.progress() * 8.0, padding: 2, border_width: 1, radius: ratio * 8.0, height: 60.0 + ratio, min_width: 50, opacity: 0.9, fill: true) {
                Text("A")
                Text("B")
            }
            Box(align: bottom_end, width: 120, height: 48, background: card, radius: 8, margin_x: sm, padding: 2, action: show) { Text("Boxed") }
            Flow(gap: if open { 2 } else { 4 }, background: card, radius: 8, padding: sm, margin_y: 2, action: show) { Text("Flow") }
            TextField(name, placeholder: "Boxed", margin_y: 4, shadow: 1, opacity: 0.9, padding: 8, padding_x: 12, border_width: 2, height: 40, id: "gallery-boxed-field")
            Toggle("Boxed toggle", bind: on, margin_top: 4, min_width: 120, opacity: 0.9)
            Button("Boxed button", action: show, style: plain, margin_top: 4, width: 160, height: 44, min_width: 120, opacity: 0.9)
            Canvas(shader: "shaders/flat.wgsl", uniforms: uniforms, label: "Boxed canvas", radius: 4, margin_y: 4, width: 200, border: accent, background: card)
            Progress(ratio, margin_y: 4, opacity: 0.9, width: 120)
            Divider(color: muted, thickness: if open { 2 } else { 1 }, margin_y: 4)
            Card(gap: ratio * 4.0, radius: if on { 8 } else { 12 }, margin: 2, padding: 4) { Text("Numbers from the state") }
            Modal(shown: strict && count > 3, max_width: self.progress() * 400.0, margin_x: 4) { Text("A narrow modal") }

            Caption(words: "What fills, and what's in a fixed box")
            // Rows a phone has room for: what keeps its natural width leaves the fills a share.
            Row {
                Text("Natural")
                Text("Takes what's free", fill: true)
                Column(fill: true) { Text("A share too") }
                Box(fill: true, align: top_end) { Text("A share") }
            }
            Row {
                Icon("star.fill", decorative: true, fill: true)
                Image(asset: "swatch.png", decorative: true, size: 24, fill: true)
                Photo(photo, decorative: true, size: 24, fill: true)
                Button("Share", action: show, style: plain, fill: true)
            }
            Row {
                TextField(name, placeholder: "Natural width", fill: false)
                Canvas(shader: "shaders/flat.wgsl", uniforms: uniforms, label: "Natural", fill: false, width: 40)
            }
            Row {
                Toggle("Natural", bind: on, fill: false)
                Progress(ratio, fill: false, width: 40)
            }
            Row(justify: center, fill: false) { Text("Centered in what it holds") }
            Text("Centered text, natural width", align: center, fill: false)
            Column(fill: true, id: "gallery-fills") { Text("As wide as its Column") }
            Box(fill: true, background: card) { Text("As wide", fill: true) }
            Box(frame: 8, radius: 4, background: accent, id: "gallery-dot")
            Column(frame: 56, gap: 2, background: card) { Text("A") Text("B") }
            Row(frame: 56, gap: 2, background: card) { Text("A") Text("B") }
            Text("Square", frame: 56, background: card)
            Icon("star.fill", size: 18, frame: 44, decorative: true, action: show, label: "A star")
            Image(asset: "swatch.png", decorative: true, size: 24, frame: 44)
            Photo(photo, decorative: true, size: 24, frame: 44)
            Button("Natural", action: show, style: prominent, fill: false)

            Caption(words: "The card look: what a Card is, on anything")
            Column(look: card, gap: 4) { Text("A Column in the look") }
            Row(look: card, gap: 4, action: show) { Text("A Row in it", fill: true) Icon("chevron.right", decorative: true) }
            Text("A Text in it", look: card, action: show)
            Icon("star.fill", look: card, decorative: true)
            Box(look: card, height: 8)
            Flow(look: card) { Text("A Flow in it") }
            Card(background: accent) { Text("Names a fill: no edge, its `on` color") }
            Card(background: accent, border: card_border) { Text("Names a fill and an edge") }
            Card(fill: false) { Text("Keeps its natural size") }
            Caption(words: "Shared attributes at a component's use", margin_top: 8, id: "gallery-caption")

            Caption(words: "Components with children")
            Panel(heading: t("gallery:panel"), symbol: "star.fill", tag: "gallery-panel", tap: show, open: on, tint: accent) {
                aside { Text(summary, style: label) }
                Text(name)
                Pill(words: "In a panel", tap: show, chosen: on)
            }
            Panel(heading: summary, symbol: "heart.fill", tag: "gallery-panel-plain", tap: dismiss, open: !on, tint: accent) {
                Text("Without an aside")
            }
            for word, index in words {
                Panel(heading: word, symbol: "globe", tag: word, tap: remove(index), open: index == 0, tint: muted) {
                    Text(word, id: format!("gallery-panel-{index}"))
                }
            }

            Caption(words: "Rows of records")
            if has_tiles {
                for tile, index in tiles, reorder: moved {
                    Row(id: tile.title, fill: true, actions: [("Move up", raise(index)), (t("gallery:remove"), remove(index))]) {
                        Text(tile.title, fill: true)
                        Text(tile.note)
                        Text(tile.score)
                        Text(tile.weight)
                        if tile.done { Icon("checkmark", label: "Done") }
                        Button("✕", action: remove(index), style: plain, label: "Remove")
                        Native("GalleryRowMark", text: tile.title, tap: remove(index))
                        if tile.score > 5 && index > 0 { Text("High", fill: true) }
                        Text(format!("{}. {}", index + 1, tile.title), id: format!("gallery-tile-{index}"))
                        Text(t("gallery:row", title: tile.title))
                        Text("Done?", color: if tile.done { accent } else if tile.score > 5 { muted } else { accent })
                    }
                    // A checkbox row, its state worded by the app: its words are the row's.
                    Row(action: check(index), checked: tile.done, value: tile.note, id: format!("gallery-check-{index}"), gap: sm) {
                        Icon(if tile.done { "checkmark.circle.fill" } else { "info.circle" }, decorative: true)
                        Text(tile.title)
                    }
                }
            }
            for word in words { Text(word, id: word) }
            for word in words { Text(word.len()) }

            Caption(words: "Loading")
            Button("Load", action: load, style: plain, id: "gallery-load")
            if loaded.loading { Text("Loading…") }
            Text(loaded.error)
            for item in loaded { Text(item) }
            Text(ticks, id: tag)
            Text(r#type)

            Caption(words: "Names and literals the emitters write around")
            // A row named like what the generated code names, or like a keyword.
            for store in words { Text(store, id: "gallery-store-row") }
            for object, when in tiles {
                if object.done { Button("Remove", action: remove(when), style: plain, id: object.title) }
            }
            for word in words, id: "gallery-word" { Text(word) if on { Text("Beside it") } }
            Text("A\rcarriage return and a \u{7} bell")
            Text("Tighter", tracking: -0.5)
            // What Rust computes is kept in the range Compose takes.
            Text("Computed", lines: self.progress() + 1.0, margin_top: ratio * 4.0, margin_bottom: 2)
            Native("GalleryRowMark", text: form.email, tap: show)
            Column(id: "gallery/*a*/comment") {
                Text("1") Text("2") Text("3") Text("4") Text("5") Text("6") Text("7") Text("8") Text("9") Text("10")
                Text("11") Text("12") Text("13") Text("14") Text("15")
            }

            Caption(words: "Fills, around a slot and under a use")
            Filled() { Text("On its fill") }
            Column(background: accent) { Filled() { Text("Twice over") } }
            Plain() { Text("Takes the fill it's under") }
            Column(background: accent) { Plain() { Text("So does this") } }

            // One Modal at a time, each with its Close: a Modal shown over another takes its taps.
            Modal(shown: open && !on, on_dismiss: dismiss, scrim: scrim, max_width: 340, margin: lg,
                  dismiss_outside: false, id: "gallery-modal") {
                Text("A modal that keeps taps outside", id: "gallery-modal-text")
                Button("Close", action: dismiss)
            }
            Sheet(shown: strict && on, heading: t("gallery:sheet")) {
                Button("Close", action: dismiss, id: "gallery-sheet-close")
            }
            Modal(shown: sheet_up, sheet: true, on_dismiss: dismiss, max_width: 640, margin: lg, id: "gallery-bottom-sheet") {
                Text("A bottom sheet, dragged down to dismiss")
                Button("Close", action: dismiss, id: "gallery-bottom-sheet-close")
            }
            Modal(shown: strict && !open, dismiss_outside: true) {
                // A dialog is its own window, so a scroll in it doesn't nest in the screen's.
                Scroll(align: center, scrolled: scrolled) { Text("A plain modal") }
            }
            // On iOS the overlay keeps the `if` around a Modal, and draws one in a Modal beside it.
            if on {
                Modal(shown: open, id: "gallery-modal-in-if") {
                    Text("Shown under an if")
                    Button("Close", action: dismiss, id: "gallery-modal-in-if-close")
                    Modal(shown: strict) { Text("In a modal") }
                }
            } else {
                Modal(shown: open && strict) { Text("Shown under its else") }
            }
        }
    }
}

twinui::screen! {
    /// List, its header and its rows: the one element that can't go in Gallery's Scroll.
    pub struct Rows {
        items: Vec<String>,
        picked: i32,
    }

    impl Rows {
        fn appeared(&mut self) {
            if self.items.is_empty() {
                self.items = vec!["alpha".into(), "beta".into()];
            }
        }
        fn pick(&mut self, index: u32) {
            self.picked = index as i32;
        }
        fn back(&mut self) {
            twinui::navigation::back();
        }
        fn keyed(&mut self) {
            twinui::navigation::push(Keyed::ROUTE);
        }
        fn sections(&mut self) {
            twinui::navigation::push(Sections::ROUTE);
        }
    }

    view(on_enter: appeared) {
        List(items, padding: lg, padding_top: 2, on_select: pick, margin_top: 2, background: card, radius: 8, id: "rows-list") |item, index| {
            header(gap: if picked > 0 { sm } else { md }) {
                Button("‹ Back", action: back, style: plain)
                Text(picked)
                Button("Keyed rows", action: keyed, style: plain, id: "rows-keyed")
                Button("Tabs", action: sections, style: plain, id: "rows-tabs")
            }
            Text(item, id: item, fill: true)
            Button("Pick", action: pick(index), style: plain)
            Native("GalleryRowMark", text: item, tap: pick(index))
            if index % 2 == 0 { Text(item.to_uppercase(), id: format!("rows-even-{index}"), fill: true) }
        }
    }
}

twinui::screen! {
    /// A tab screen: a tab bar over a stack per tab, its badges and icons from its state.
    pub struct Sections {
        added: i32,
        busy: bool,
    }

    view {
        Tabs {
            Tab(Rows, title: t("gallery:row", title: "list"), icon: if busy { "clock.fill" } else { "house" }, badge: added)
            Tab(Keyed, title: "Keyed", icon: "star.fill", badge: "new")
        }
    }
}

twinui::screen! {
    /// A List of records with `key:` (an i32 field here; a String field works too): rows keep
    /// their identity across inserts above them.
    pub struct Keyed {
        entries: Vec<Entry>,
    }

    pub struct Entry {
        pub id: i32,
        pub title: String,
        /// Image(url:) in a row: empty, so its placeholder.
        pub picture: String,
    }

    impl Keyed {
        fn appeared(&mut self) {
            if self.entries.is_empty() {
                self.entries = (1..=3).map(|id| Entry { id, title: format!("Entry {id}"), picture: String::new() }).collect();
            }
        }
        fn prepend(&mut self) {
            let id = self.entries.iter().map(|e| e.id).max().unwrap_or(0) + 1;
            self.entries.insert(0, Entry { id, title: format!("Entry {id}"), picture: String::new() });
        }
        fn back(&mut self) {
            twinui::navigation::back();
        }
    }

    view(on_enter: appeared) {
        List(entries, key: id, id: "keyed-list") |entry| {
            header {
                Button("‹ Back", action: back, style: plain)
                Button("Add above", action: prepend, style: plain)
            }
            Image(url: entry.picture, placeholder: "person.fill", decorative: true, size: 32, shape: circle)
            Text(entry.title, id: entry.title, fill: true)
            Text(entry.id)
        }
    }
}

twinui::screen! {
    /// Names UniFFI writes its own way: `FaqModel`, `UrlItem`, and a one-letter list's row record,
    /// `FaqaRow`. The model's own helpers don't clash with `read` and `write`.
    pub struct FAQ {
        questions: Vec<URLItem>,
        a: Vec<String>,
        read: bool,
        write: bool,
    }

    pub struct URLItem {
        pub title: String,
        pub r#type: String,
    }

    impl FAQ {
        fn lock(&mut self) {}
    }

    view {
        Column {
            for question in questions { Text(question.title) Text(question.r#type) }
            for item in a { Text(item.len()) }
            if read && write { Text("Both") }
            Button("Lock", action: lock)
        }
    }
}

twinui::screen! {
    /// The inputs bound to fields: Picker, Segmented, Slider and DatePicker, each with what Rust
    /// holds written beside it (flows/inputs.yaml sets each and reads that).
    pub struct Inputs {
        size: u32,
        sizes: Vec<String>,
        unit: u32,
        volume: f64,
        level: f64,
        birthday: twinui::Date,
        alarm: twinui::Time,
        /// A moment: ms since the Unix epoch.
        remind_at: i64,
        locked: bool,
        settings: Settings,
    }

    /// A held record: an input binds its fields as it does the state's.
    pub struct Settings {
        pub tone: u32,
        pub gain: f64,
    }

    impl Inputs {
        fn appeared(&mut self) {
            if self.sizes.is_empty() {
                self.sizes = vec!["S".into(), "M".into(), "L".into()];
                // The middle, where a flow's swipe from the slider's center finds the thumb (iOS drags only that).
                self.volume = 5.0;
                self.level = 0.25;
                self.birthday = twinui::Date::new(1990, 7, 14).unwrap_or_default();
                self.alarm = twinui::Time::new(7, 30).unwrap_or_default();
                // 2027-01-15 08:00 UTC.
                self.remind_at = 1_800_000_000_000;
            }
        }
        fn back(&mut self) {
            twinui::navigation::back();
        }
        fn tones(&self) -> Vec<String> {
            vec!["Chime".into(), "Bell".into()]
        }
        fn gain_words(&self) -> String {
            format!("{:+.1} decibels", self.settings.gain * 6.0)
        }
        /// The moment in UTC: "2027-01-15 08:00 UTC".
        fn remind_utc(&self) -> String {
            let day = twinui::Date::from_days_since_epoch(self.remind_at.div_euclid(86_400_000) as i32);
            let time = twinui::Time::from_minutes_since_midnight((self.remind_at.rem_euclid(86_400_000) / 60_000) as u32);
            format!("{day} {time} UTC")
        }
        fn top(&self) -> f64 {
            if self.locked { 0.5 } else { 1.0 }
        }
    }

    view(on_enter: appeared) {
        Scroll(gap: sm, padding: lg) {
            Button("‹ Back", action: back, style: plain)
            Picker("Size", bind: size, options: ["Small", "Medium", "Large"], id: "inputs-size")
            Text(format!("size {size}"), id: "inputs-size-value")
            Picker(t("gallery:tone"), bind: settings.tone, options: tones, enabled: !locked, color: accent, id: "inputs-tone",
                   margin_top: 4, width: 280, min_width: 200, height: 64, opacity: 0.9)
            Segmented(bind: unit, options: ["°C", "°F", t("gallery:kelvin")], label: "Units", id: "inputs-unit")
            Text(format!("unit {unit}"), id: "inputs-unit-value")
            Segmented(bind: size, options: sizes, label: t("gallery:size"), enabled: !locked, color: accent, margin_y: 4)
            Slider(bind: volume, max: 10, step: 1, label: "Volume", id: "inputs-volume")
            Text(format!("volume {volume}"), id: "inputs-volume-value")
            Slider(bind: settings.gain, min: -1, max: 1, label: t("gallery:gain"), value: gain_words, enabled: !locked, color: accent)
            Slider(bind: level, min: 0, max: self.top(), label: "Level", fill: false, width: 200)
            // In a Column of their own: what's in it is the screen's too.
            Column(gap: sm, fill: true) {
                DatePicker("Birthday", bind: birthday, id: "inputs-birthday")
                Text(birthday, id: "inputs-birthday-value")
                DatePicker("Alarm", bind: alarm, id: "inputs-alarm")
                Text(alarm, id: "inputs-alarm-value")
                DatePicker("Remind at", bind: remind_at, zone: utc, id: "inputs-remind")
                Text(remind_utc, id: "inputs-remind-value")
                Text(remind_at)
                DatePicker(t("gallery:local"), bind: remind_at, zone: local, enabled: !locked, color: accent, margin_bottom: 4)
            }
            Toggle("Locked", bind: locked, id: "inputs-locked")
            Row(gap: sm) {
                Picker("In a row", bind: unit, options: ["°C", "°F"], fill: false)
                Slider(bind: level, label: "Level in a row", fill: true)
            }
        }
    }
}

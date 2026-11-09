//! The components every screen of the test-only app uses: the shapes an app's own come in, with
//! children in a Column, a Row, a Box and a Modal, named slots and an optional one.

twinui::components! {
    // A header: back on the left, the title centered over the whole width.
    component Header(heading, tag) {
        Row(gap: 0, padding_end: 44, margin: md) {
            Row(gap: 0, padding_end: 22, action: back, id: "header-back") {
                Icon("chevron.left", size: 22, color: primary, label: "Back")
            }
            Row(gap: 0, justify: center) {
                Text(heading, style: title, color: text, lines: 1, id: tag)
            }
        }
    }

    // A section that opens: its title is the button, what's in it shows while `open`.
    component Section(symbol, heading, tag, tap, open) {
        Card(padding: 0, gap: 0, background: surface, border: border, radius: radius_lg) {
            Row(gap: sm, action: tap, id: tag, padding: md) {
                Icon(symbol, size: 18, color: primary, decorative: true)
                Text(heading, style: subtitle, color: text, fill: true)
                Icon(if open { "chevron.up" } else { "chevron.down" }, size: 14, color: text_secondary, decorative: true)
            }
            if open {
                Divider(color: border)
                Column(gap: sm, padding: md) { children }
            }
        }
    }

    // A step of a setup flow: where it is and its heading scroll with what's in it; its footer stays.
    component Step(heading, top, footer) {
        Column(background: background) {
            Scroll(gap: 0, padding_x: xl, padding_y: 0, background: background, padding_top: 20) {
                top
                Text(heading, style: title, color: text, margin_bottom: sm)
                children
            }
            Column(gap: md, padding: lg) { footer }
        }
    }

    // A dialog: a Modal with an optional picture on top.
    component Dialog(shown, heading, message, top?) {
        Modal(shown: shown, on_dismiss: dismiss, scrim: scrim, max_width: 340, margin: lg) {
            Column(gap: md, padding: xl, background: background, radius: radius_lg, align: center) {
                top
                Text(heading, style: subtitle, color: text, align: center)
                Text(message, color: text_secondary, align: center)
                Column(gap: sm, fill: true) { children }
            }
        }
    }

    // A count over the corner of what's in it.
    component Badge(count) {
        Box(align: top_end) {
            children
            Text(count, style: caption, color: on_primary, background: danger, radius: radius_md, padding_x: xs)
        }
    }

    // A line: its heading takes what's free, what's in it sits on the right.
    component Line(heading) {
        Row(gap: sm, padding_y: xs) {
            Text(heading, color: text, fill: true)
            children
        }
    }

    // A labelled field.
    component Field(heading, value, hint, tag) {
        Column(padding_bottom: md) {
            Text(heading, style: caption, color: text_secondary, margin_bottom: xs)
            TextField(value, placeholder: hint, id: tag, background: surface, border: border, height: 44, capitalize: sentences)
        }
    }

    // A choice in a row of them, filled when chosen.
    component Chip(words, tag, chosen, tap) {
        Row(gap: xs, action: tap, id: tag, radius: radius_md,
            background: if chosen { primary } else { surface },
            border: if chosen { primary } else { border }, padding_x: md, padding_y: sm) {
            Text(words, style: caption, color: if chosen { on_primary } else { text })
        }
    }

    // The main button.
    component Primary(words, tag, tap) {
        Text(words, look: card, style: button, color: on_primary, action: tap, id: tag, background: primary,
             padding_y: md, align: center)
    }
}

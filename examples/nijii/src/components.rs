//! Pieces of view every nijii screen uses (nijii's android/app/.../ui/: ScreenHeader, AppCard,
//! ListItem). Read by `screen!` and the twinui CLI; this expands to nothing.

twinui::components! {
    // ScreenHeader: md around a 44-wide back chevron, the title centered over the whole width.
    // The screen has a `back` action.
    component ScreenHeader(heading, tag, back_tag) {
        Column(spacing: 0, padding: md) {
            Row(spacing: 0) {
                Card(action: back, id: back_tag, background: clear, border: clear, padding: 0, radius: 0, rigid: true) {
                    Row(spacing: 0) {
                        Icon("chevron.left", size: 22, color: tint, label: t("common:back"))
                        Spacer(size: 22)
                    }
                }
                Row(spacing: 0, align: center) {
                    Text(heading, style: title, color: text, lines: 1, id: tag)
                }
                Spacer(size: 44)
            }
        }
    }

    // A section title with its icon (SectionHeader in Settings).
    component SectionHeader(symbol, symbol_color, heading) {
        Column(spacing: 0) {
            Row(spacing: sm) {
                Icon(symbol, size: 20, color: symbol_color, decorative: true)
                Text(heading, style: subtitle, color: text)
            }
            Spacer(size: sm)
        }
    }

    // ListItem: a caption over a body value, sm above and below, a 1 dp rule under it.
    component ListItem(label, value) {
        Column(spacing: 0) {
            Spacer(size: sm)
            Text(label, style: caption, color: text_secondary)
            Spacer(size: xxs)
            Text(value, style: body, color: text)
            Spacer(size: sm)
            Divider(color: border)
        }
    }

    // A tappable ListItem, with test IDs on the row and its value.
    component TappableListItem(label, value, tag, value_tag, tap) {
        Card(action: tap, id: tag, background: clear, border: clear, padding: 0, radius: 0, spacing: 0) {
            Spacer(size: sm)
            Text(label, style: caption, color: text_secondary)
            Spacer(size: xxs)
            Text(value, style: body, color: text, id: value_tag)
            Spacer(size: sm)
            Divider(color: border)
        }
    }

    // The 44 dp colored circles with a white icon (Contacts' call and edit).
    component CircleAction(symbol, fill, tap, tag, label) {
        Card(action: tap, id: tag, size: 44, radius: round, background: fill, border: fill, padding: 0) {
            Icon(symbol, size: 16, color: on_primary, label: label)
        }
    }
}

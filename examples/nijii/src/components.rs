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

    // OnboardingStepHeader: back, the step dots (the current one 24 wide; done and current in
    // primary), a balancing 44. Each dot is a width and a color, as the step needs them.
    component StepHeader(w1, c1, w2, c2, w3, c3, w4, c4) {
        Column(spacing: 0) {
            Row(spacing: 0) {
                Card(action: back, size: 44, background: clear, border: clear, padding: 0, radius: 0) {
                    Icon("chevron.left", size: 20, color: tint, label: t("common:back"))
                }
                Row(spacing: sm, align: center) {
                    Card(width: w1, height: 8, radius: radius_sm, background: c1, border: c1, padding: 0) { Spacer(size: 0) }
                    Card(width: w2, height: 8, radius: radius_sm, background: c2, border: c2, padding: 0) { Spacer(size: 0) }
                    Card(width: w3, height: 8, radius: radius_sm, background: c3, border: c3, padding: 0) { Spacer(size: 0) }
                    Card(width: w4, height: 8, radius: radius_sm, background: c4, border: c4, padding: 0) { Spacer(size: 0) }
                }
                Spacer(size: 44)
            }
            Spacer(size: xxl)
        }
    }

    // The onboarding text input: 48 tall, 1 dp border, radius lg, 18/22 text.
    component Input(value, hint, tag) {
        TextField(value, placeholder: hint, id: tag, style: input, color: text, placeholder_color: input_placeholder,
                  background: input_background, border: input_border, radius: radius_lg, height: 48, padding_x: lg,
                  capitalize: words)
    }

    // The smaller onboarding input (Appearance, Contact): 16/20 text.
    component SmallInput(value, hint, tag) {
        TextField(value, placeholder: hint, id: tag, style: input_small, color: text, placeholder_color: input_placeholder,
                  background: input_background, border: input_border, radius: radius_lg, height: 48, padding_x: lg)
    }

    // PrimaryButton (after Name): 18/24 semibold on primary, md above and below.
    component PrimaryButton(words, tag, tap) {
        Card(action: tap, id: tag, radius: radius_lg, background: primary, border: primary, padding_x: 0, padding_y: md,
             spacing: 0, align: center) {
            Text(words, style: button, color: on_primary)
        }
    }

    // SkipButton: a quiet text button, sm above and below.
    component SkipButton(words, tag, tap) {
        Card(action: tap, id: tag, background: clear, border: clear, radius: 0, padding_x: 0, padding_y: sm, spacing: 0,
             align: center) {
            Text(words, style: body, color: text_disabled)
        }
    }
}

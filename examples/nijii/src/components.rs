//! Pieces of view every nijii screen uses (nijii's android/app/.../ui/: ScreenHeader, AppCard,
//! ListItem). Read by `screen!` and the twinui CLI; this expands to nothing.

twinui::components! {
    // ScreenHeader: md around a 44-wide back chevron, the title centered over the whole width.
    // The screen has a `back` action.
    component ScreenHeader(heading, tag, back_tag) {
        Row(gap: 0, padding_end: 44, margin: md) {
            Row(gap: 0, padding_end: 22, action: back, id: back_tag) {
                Icon("chevron.left", size: 22, color: tint, label: t("common:back"))
            }
            Row(gap: 0, justify: center) {
                Text(heading, style: title, color: text, lines: 1, id: tag)
            }
        }
    }

    // A section title with its icon (SectionHeader in Settings).
    component SectionHeader(symbol, symbol_color, heading) {
        Row(gap: sm, margin_bottom: sm) {
            Icon(symbol, size: 20, color: symbol_color, decorative: true)
            Text(heading, style: subtitle, color: text)
        }
    }

    // ListItem: a caption over a body value, sm above and below, a 1 dp rule under it.
    component ListItem(heading, value) {
        Column(padding_top: sm) {
            Text(heading, style: caption, color: text_secondary, margin_bottom: xxs)
            Text(value, color: text, margin_bottom: sm)
            Divider(color: border)
        }
    }

    // A tappable ListItem, with test IDs on the row and its value.
    component TappableListItem(heading, value, tag, value_tag, tap) {
        Column(action: tap, id: tag, padding_top: sm, fill: true) {
            Text(heading, style: caption, color: text_secondary, margin_bottom: xxs)
            Text(value, color: text, id: value_tag, margin_bottom: sm)
            Divider(color: border)
        }
    }

    // The 44 dp colored circles with a white icon (Contacts' call and edit).
    component CircleAction(symbol, tone, tap, tag, heading) {
        Icon(symbol, size: 16, color: on_primary, label: heading, action: tap, id: tag, frame: 44, radius: round,
             background: tone)
    }

    // OnboardingStepHeader: back, the step dots (the current one 24 wide; done and current in
    // primary), a balancing 44. Each dot is a width and a color, as the step needs them.
    component StepHeader(w1, c1, w2, c2, w3, c3, w4, c4) {
        Row(gap: 0, padding_end: 44, margin_bottom: xxl) {
            Icon("chevron.left", size: 20, color: tint, label: t("common:back"), action: back, frame: 44)
            Row(gap: sm, justify: center) {
                Box(width: w1, height: 8, radius: radius_sm, background: c1)
                Box(width: w2, height: 8, radius: radius_sm, background: c2)
                Box(width: w3, height: 8, radius: radius_sm, background: c3)
                Box(width: w4, height: 8, radius: radius_sm, background: c4)
            }
        }
    }

    // OnboardingScaffold: a step scrolls (xl at the sides, 20 on top) under its dots and heading;
    // its footer stays put under it.
    component OnboardingStep(heading, dots, footer) {
        Column(background: background) {
            Scroll(gap: 0, padding_x: xl, padding_y: 0, background: background, padding_top: 20) {
                dots
                Text(heading, style: title, color: text, margin_bottom: sm)
                children
            }
            Column(gap: md, padding: lg) { footer }
        }
    }

    // The onboarding text input: 48 tall, 1 dp border, radius lg, 18/22 text.
    component Input(value, hint, tag) {
        TextField(value, placeholder: hint, id: tag, style: input, background: input_background,
                  border: input_border, radius: radius_lg, height: 48, padding_x: lg, capitalize: words)
    }

    // The smaller onboarding input (Appearance, Contact): 16/20 text.
    component SmallInput(value, hint, tag) {
        TextField(value, placeholder: hint, id: tag, style: input_small, background: input_background,
                  border: input_border, radius: radius_lg, height: 48, padding_x: lg)
    }

    // PrimaryButton (after Name): 18/24 semibold on primary, md above and below.
    component PrimaryButton(words, tag, tap) {
        Text(words, look: card, style: button, color: on_primary, action: tap, id: tag, background: primary,
             padding_x: 0, padding_y: md, align: center)
    }

    // SkipButton: a quiet text button, sm above and below.
    component SkipButton(words, tag, tap) {
        Text(words, color: text_disabled, action: tap, id: tag, padding_y: sm, align: center)
    }

    // A form's header (ScreenHeader with headerSaveButton): back, the title centered over the
    // whole width, Save on the right.
    component SaveHeader(heading, tag, back_tag, save_words, save_tag, save) {
        Box(align: center, fill: true, margin: md) {
            Row(gap: 0, justify: center) {
                Text(heading, style: title, color: text, lines: 1, id: tag)
            }
            Row(gap: 0, fill: true) {
                Row(gap: 0, padding_end: 22, action: back, id: back_tag) {
                    Icon("chevron.left", size: 22, color: tint, label: t("common:back"))
                }
                Spacer()
                Row(gap: 0, justify: center, action: save, id: save_tag, radius: radius_md, background: tint, padding_x: md,
                    padding_y: xs, min_width: 72, fill: false) {
                    Text(save_words, style: body_bold, color: on_primary, lines: 1)
                }
            }
        }
    }

    // FormTextInput: a bold label, xs, a 44 field (radius md, 1 dp border), md below.
    component FormField(heading, value, hint, tag) {
        Column(padding_bottom: md) {
            Text(heading, style: body_bold, color: text, margin_bottom: xs)
            TextField(value, placeholder: hint, id: tag, background: input_background, border: input_border,
                      height: 44, capitalize: sentences)
        }
    }

    // A FormTextInput text area (80 tall at least).
    component FormArea(heading, value, hint, tag) {
        Column(padding_bottom: md) {
            Text(heading, style: body_bold, color: text, margin_bottom: xs)
            TextField(value, placeholder: hint, id: tag, background: input_background, border: input_border,
                      lines: 4, capitalize: sentences)
        }
    }

    // OptionChip: an icon and a caption (500) in a bordered pill; filled with `fill` when chosen.
    component Chip(symbol, words, tag, chosen, tap) {
        Row(gap: 6, action: tap, id: tag, radius: radius_md,
            background: if chosen { primary } else { input_background },
            border: if chosen { primary } else { input_border }, padding_x: md, padding_y: sm) {
            Icon(symbol, size: 14, color: if chosen { on_primary } else { icon }, decorative: true)
            Text(words, style: caption, weight: medium, color: if chosen { on_primary } else { text })
        }
    }

    // The form's on/off switch: 50x30, a 24 knob at either end.
    component Switch(on) {
        Row(gap: 0, width: 50, height: 30, radius: 15, background: if on { success } else { border }, padding: 3) {
            Box(look: [card, knob], margin_start: if on { 20 } else { 0 })
        }
    }

    // FormDeleteButton: the outlined destructive button at the end of an edit form.
    component DeleteButton(words, tag, tap) {
        Row(gap: xs, justify: center, action: tap, id: tag, radius: radius_md, background: clear, border: error,
            padding_x: md, padding_y: 10, margin_top: md) {
            Icon("trash", size: 14, color: error, decorative: true)
            Text(words, style: body_bold, color: error)
        }
    }
}

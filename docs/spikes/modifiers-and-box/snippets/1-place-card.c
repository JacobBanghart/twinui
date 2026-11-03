Card(gap: sm) [padding: lg, margin_bottom: md, action: view(index), id: place.tag] {
    Row(gap: sm) {
        Icon(place.icon, size: 16, color: primary_600, decorative: true)
            [frame: 28, radius: radius_md, background: category_tile, border: category_tile]
        Text(place.name, style: body_large, weight: semibold, color: text, lines: 1) [id: place.name_tag]
        Icon("pencil", size: 18, color: primary_600, label: t("common:edit"))
            [frame: 40, radius: radius_md, action: edit(index), id: place.edit_tag]
    }
    Row(gap: xs) {
        if place.high {
            Text(place.risk, style: small, weight: semibold, color: error) [rigid, radius: radius_sm,
                background: risk_high_wash, border: risk_high_border, padding_x: sm, padding_y: xxs]
        }
        if place.medium {
            Text(place.risk, style: small, weight: semibold, color: warning) [rigid, radius: radius_sm,
                background: risk_medium_wash, border: risk_medium_border, padding_x: sm, padding_y: xxs]
        }
        if place.low {
            Text(place.risk, style: small, weight: semibold, color: success) [rigid, radius: radius_sm,
                background: risk_low_wash, border: risk_low_border, padding_x: sm, padding_y: xxs]
        }
        Text(place.category, style: small, weight: medium, color: text_secondary) [rigid, radius: radius_sm,
            background: surface, border: border, padding_x: sm, padding_y: xxs]
    }
    if place.has_address {
        Row(gap: sm) [action: maps(index), id: place.maps_tag] {
            Icon("location", size: 14, color: primary_600, decorative: true)
            Text(place.address, style: caption, color: primary_700, lines: 1)
        }
    }
}

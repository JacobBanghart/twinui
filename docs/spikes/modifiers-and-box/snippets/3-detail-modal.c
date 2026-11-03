Modal(shown: has_detail, on_dismiss: close_detail) {
    Card(gap: md) [radius: radius_xl, padding: lg] {
        Row(gap: md) {
            Icon(detail_icon, size: 18, color: primary_600, decorative: true)
                [frame: 28, radius: radius_md, background: category_tile, border: category_tile]
            Column(gap: xs) {
                Text(detail_name, style: headline, color: text)
                Text(detail_category, style: small, weight: medium, color: text_secondary)
            }
        }
        if has_detail_address {
            Detail(symbol: "location", label: t("destinations:detail.address"), value: detail_address)
                [action: maps_viewed, id: "destinations-detail-maps"]
        }
        if has_detail_distance {
            Detail(symbol: "figure.walk", label: t("destinations:detail.distance"), value: detail_distance)
        }
        if has_detail_reason {
            Detail(symbol: "questionmark.circle", label: t("destinations:detail.why"), value: detail_reason)
        }
        if has_detail_notes {
            Detail(symbol: "note.text", label: t("destinations:detail.notes"), value: detail_notes)
        }
        Row(gap: md) {
            Text(t("common:close"), style: body_bold, color: text_secondary, align: center)
                [radius: radius_md, border: border, padding_y: 10, action: close_detail, id: "destinations-detail-close"]
            Row(gap: xs, justify: center) [radius: radius_md, background: tint, border: tint, padding_y: 10,
                                           action: edit_viewed, id: "destinations-detail-edit"] {
                Icon("pencil", size: 14, color: on_primary, decorative: true)
                Text(t("common:edit"), style: body_bold, color: on_primary)
            }
        }
    }
}

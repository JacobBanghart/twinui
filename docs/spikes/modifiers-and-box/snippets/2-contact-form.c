Scroll(gap: 0, padding: lg, padding_bottom: 56) [background: background] {
    Text(form_title, style: headline, color: text) [margin_bottom: xl]
    FormField(label: t("contacts:form.nameLabel"), value: form.name, hint: t("contacts:form.namePlaceholder"),
              tag: "contacts-form-name")
    Column(gap: xs) [margin_bottom: md] {
        Text(t("contacts:form.phoneLabel"), style: body_bold, color: text)
        TextField(form.phone, placeholder: t("contacts:form.phonePlaceholder"), id: "contacts-form-phone",
                  background: input_background, border: input_border, height: 44, keyboard: phone,
                  on_change: format_phone)
    }
    FormField(label: t("contacts:form.relationshipLabel"), value: form.relationship,
              hint: t("contacts:form.relationshipPlaceholder"), tag: "contacts-form-relationship")
    FormArea(label: t("contacts:form.addressLabel"), value: form.address, hint: t("contacts:form.addressPlaceholder"),
             tag: "contacts-form-address")
    Text(t("contacts:form.roleLabel"), style: body_bold, color: text) [margin_bottom: xs]
    Flow(gap: sm) [margin_bottom: lg] {
        Chip(symbol: "star.fill", words: t("contacts:roles.primary_caregiver"),
             tag: "contacts-form-role-primary_caregiver", chosen: form.role == "primary_caregiver",
             tap: set(form.role, "primary_caregiver"))
        Chip(symbol: "heart.fill", words: t("contacts:roles.caregiver"), tag: "contacts-form-role-caregiver",
             chosen: form.role == "caregiver", tap: set(form.role, "caregiver"))
        Chip(symbol: "person.2.fill", words: t("contacts:roles.family"), tag: "contacts-form-role-family",
             chosen: form.role == "family", tap: set(form.role, "family"))
        Chip(symbol: "house.fill", words: t("contacts:roles.neighbor"), tag: "contacts-form-role-neighbor",
             chosen: form.role == "neighbor", tap: set(form.role, "neighbor"))
        Chip(symbol: "person.fill", words: t("contacts:roles.friend"), tag: "contacts-form-role-friend",
             chosen: form.role == "friend", tap: set(form.role, "friend"))
        Chip(symbol: "ellipsis", words: t("contacts:roles.other"), tag: "contacts-form-role-other",
             chosen: form.role == "other", tap: set(form.role, "other"))
    }
    Row(gap: md) [card, background: input_background, border: input_border, padding: md, margin_bottom: lg,
                  action: toggle_notify, id: "contacts-form-notify"] {
        Column(gap: xxs) {
            Text(t("contacts:notifyInEmergency"), style: body_large, weight: medium, color: text)
            Text(t("contacts:notifyHint"), style: caption, color: text_secondary)
        }
        Switch(on: form.notify)
    }
    FormArea(label: t("contacts:form.notesLabel"), value: form.notes, hint: t("contacts:form.notesPlaceholder"),
             tag: "contacts-form-notes")
    if is_editing {
        DeleteButton(words: t("contacts:deleteModal.title"), tag: "contacts-form-delete", tap: delete)
    }
}

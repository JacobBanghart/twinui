//! Places to check (android/app/.../destinations/DestinationsScreen.kt): where they might go,
//! riskiest first, with a detail sheet and the add/edit form. An "other" place keeps its own
//! type as a "[Type: …]" first line of its notes, as nijii stores it.
//! Long-press and drag to reorder. gap: the detail is a centered modal, not a bottom sheet.

use nijii_core::store::DestinationEntity;
use serde_json::json;

use crate::analytics::{self, Event};
use crate::{store, tr, trv};

/// nijii's categories, with their icons.
const CATEGORIES: [(&str, &str); 8] = [
    ("water", "drop.fill"),
    ("former_workplace", "briefcase.fill"),
    ("church", "building.columns.fill"),
    ("store", "cart.fill"),
    ("restaurant", "fork.knife"),
    ("friend_family", "person.2.fill"),
    ("walking_route", "figure.walk"),
    ("other", "mappin"),
];
const RISKS: [&str; 3] = ["high", "medium", "low"];

twinui::screen! {
    pub struct Places {
        places: Vec<Place>,
        rows: Vec<DestinationEntity>,
        person: Option<String>,
        show_form: bool,
        editing: Option<DestinationEntity>,
        viewing: Option<usize>,
        name: String,
        address: String,
        category: String,
        risk: String,
        other_label: String,
        reason: String,
        distance: String,
        notes: String,
        categories: Vec<Category>,
        opened_as: String,
    }

    /// A row: what it shows, and its test IDs.
    pub struct Place {
        pub name: String,
        pub icon: String,
        pub category: String,
        pub risk: String,
        pub high: bool,
        pub medium: bool,
        pub low: bool,
        pub address: String,
        pub has_address: bool,
        pub tag: String,
        pub name_tag: String,
        pub edit_tag: String,
        pub maps_tag: String,
    }

    /// A category chip in the form.
    pub struct Category {
        pub words: String,
        pub icon: String,
        pub tag: String,
        pub chosen: bool,
        pub water: bool,
    }

    impl Places {
        fn appeared(&mut self) {
            self.person = store().profile().ok().flatten().map(|p| p.name);
            self.reload();
        }

        /// A place dragged to a new place in the order.
        fn move_place(&mut self, from: u32, to: u32) {
            let (from, to) = (from as usize, to as usize);
            if from >= self.rows.len() || to >= self.rows.len() {
                return;
            }
            let mut ordered = self.rows.clone();
            let moved = ordered.remove(from);
            ordered.insert(to, moved);
            if let Err(e) = store().reorder_destinations(&ordered) {
                analytics::save_failed("destinations", "reorder", &e);
                twinui::dialog::alert(&tr("common", "error"), &tr("destinations", "errors.reorderFailed"), &tr("common", "ok"));
            }
            self.reload();
        }

        fn reload(&mut self) {
            self.rows = store().destinations().unwrap_or_default();
            self.places = self.rows.iter().enumerate().map(|(i, d)| place(i, d)).collect();
        }

        fn empty(&self) -> bool { self.places.is_empty() }
        fn count(&self) -> String { trv("common", "nLocations", &[("count", json!(self.places.len()))]) }
        fn empty_body(&self) -> String {
            let name = self.person.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| tr("destinations", "noDestinations.nameFallback"));
            trv("destinations", "noDestinations.body", &[("name", json!(name))])
        }

        fn heading(&self) -> String {
            match (self.show_form, self.editing.is_some()) {
                (false, _) => tr("destinations", "screenTitle"),
                (true, true) => tr("destinations", "form.editTitle"),
                (true, false) => tr("destinations", "addDestination"),
            }
        }
        fn form_title(&self) -> String {
            tr("destinations", if self.editing.is_some() { "form.editTitle" } else { "form.newTitle" })
        }
        fn save_words(&self) -> String { tr("common", if self.editing.is_some() { "update" } else { "add" }) }
        fn is_editing(&self) -> bool { self.editing.is_some() }

        fn back(&mut self) {
            if self.viewing.is_some() {
                self.viewing = None;
            } else if !self.show_form {
                twinui::navigation::back();
            } else if self.snapshot() == self.opened_as {
                self.close();
            } else {
                twinui::dialog::confirm(
                    &tr("common", "discardChanges"),
                    &tr("common", "unsavedChanges"),
                    &tr("common", "keepEditing"),
                    &tr("common", "discard"),
                    true,
                    || PlacesModel::shared().update(|p| p.close()),
                );
            }
        }

        fn add(&mut self) {
            analytics::event(Event::DestinationAddTapped);
            self.open(None);
        }

        fn edit(&mut self, index: u32) {
            let d = self.rows.get(index as usize).cloned();
            if d.is_some() {
                analytics::event(Event::DestinationEditTapped);
                self.open(d);
            }
        }

        fn view(&mut self, index: u32) { self.viewing = Some(index as usize); }
        fn close_detail(&mut self) { self.viewing = None; }
        fn edit_viewed(&mut self) {
            if let Some(i) = self.viewing.take() { self.edit(i as u32); }
        }
        fn has_detail(&self) -> bool { self.viewing.is_some() }

        fn open(&mut self, d: Option<DestinationEntity>) {
            let e = d.clone().unwrap_or_default();
            let (label, notes) = parse_other_label(e.category.as_deref(), e.notes.as_deref().unwrap_or(""));
            self.name = e.name.clone();
            self.address = e.address.clone().unwrap_or_default();
            self.category = e.category.clone().filter(|c| CATEGORIES.iter().any(|(k, _)| k == c)).unwrap_or_else(|| "other".into());
            self.risk = e.risk_level.clone().filter(|r| RISKS.contains(&r.as_str())).unwrap_or_else(|| "medium".into());
            self.other_label = label;
            self.reason = e.reason.clone().unwrap_or_default();
            self.distance = e.distance_from_home.clone().unwrap_or_default();
            self.notes = notes;
            self.editing = d;
            self.viewing = None;
            self.rebuild_categories();
            self.opened_as = self.snapshot();
            self.show_form = true;
        }

        fn close(&mut self) {
            self.show_form = false;
            self.editing = None;
        }

        fn snapshot(&self) -> String {
            [&self.name, &self.address, &self.category, &self.risk, &self.other_label, &self.reason, &self.distance, &self.notes]
                .map(|s| s.as_str())
                .join("\n")
        }

        fn rebuild_categories(&mut self) {
            self.categories = CATEGORIES
                .iter()
                .map(|(key, icon)| Category {
                    words: tr("destinations", &format!("categories.{key}")),
                    icon: (*icon).into(),
                    tag: format!("destinations-form-category-{key}"),
                    chosen: self.category == *key,
                    water: *key == "water",
                })
                .collect();
        }

        fn choose_category(&mut self, index: u32) {
            if let Some((key, _)) = CATEGORIES.get(index as usize) {
                self.category = (*key).into();
                self.rebuild_categories();
            }
        }

        fn is_water(&self) -> bool { self.category == "water" }
        fn is_other(&self) -> bool { self.category == "other" }
        fn risk_high(&self) -> bool { self.risk == "high" }
        fn risk_medium(&self) -> bool { self.risk == "medium" }
        fn risk_low(&self) -> bool { self.risk == "low" }
        fn choose_high(&mut self) { self.risk = "high".into(); }
        fn choose_medium(&mut self) { self.risk = "medium".into(); }
        fn choose_low(&mut self) { self.risk = "low".into(); }

        fn save(&mut self) {
            if self.name.trim().is_empty() {
                twinui::dialog::alert(&tr("common", "required"), &tr("destinations", "errors.nameRequired"), &tr("common", "ok"));
                return;
            }
            let notes = if self.category == "other" { notes_with_other_label(&self.other_label, &self.notes) } else { self.notes.clone() };
            let some = |s: &str| Some(s.to_owned()).filter(|s| !s.is_empty());
            let base = self.editing.clone().unwrap_or_default();
            let d = DestinationEntity {
                name: self.name.clone(),
                address: some(&self.address),
                category: Some(self.category.clone()),
                risk_level: Some(self.risk.clone()),
                reason: some(&self.reason),
                distance_from_home: some(&self.distance),
                notes: some(&notes),
                ..base
            };
            let store = store();
            let saved = if self.editing.is_some() {
                store.update_destination(&d)
            } else {
                let next = self.rows.iter().map(|r| r.sort_order).max().map_or(0, |m| m + 1);
                store.add_destination(d, Some(next)).map(|_| ())
            };
            match saved {
                Ok(()) => {
                    analytics::track(Event::DestinationSaved, json!({
                        "is_edit": self.editing.is_some(), "category": self.category, "risk_level": self.risk,
                    }));
                    self.reload();
                    self.close();
                }
                Err(e) => {
                    analytics::save_failed("destinations", "save", &e);
                    twinui::dialog::alert(&tr("common", "error"), &tr("destinations", "errors.saveFailed"), &tr("common", "ok"));
                }
            }
        }

        fn delete(&mut self) {
            let Some(d) = self.editing.clone() else { return };
            twinui::dialog::confirm(
                &tr("destinations", "deleteModal.title"),
                &trv("destinations", "deleteModal.message", &[("name", json!(d.name))]),
                &tr("destinations", "deleteModal.cancel"),
                &tr("destinations", "deleteModal.confirm"),
                true,
                move || {
                    let deleted = store().delete_destination(d.id);
                    match &deleted {
                        Ok(()) => analytics::track(Event::DestinationDeleted, json!({ "category": d.category, "risk_level": d.risk_level })),
                        Err(e) => {
                            analytics::save_failed("destinations", "delete", e);
                            twinui::dialog::alert(&tr("common", "error"), &tr("destinations", "errors.deleteFailed"), &tr("common", "ok"));
                        }
                    }
                    PlacesModel::shared().update(|p| {
                        if deleted.is_ok() {
                            p.reload();
                            p.close();
                        }
                    });
                },
            );
        }

        /// The address in the phone's maps app.
        fn maps(&mut self, index: u32) {
            if let Some(address) = self.rows.get(index as usize).and_then(|d| d.address.clone()) {
                analytics::event(Event::DestinationOpenInMaps);
                twinui_links::open(&format!("geo:0,0?q={}", encode(&address)));
            }
        }

        fn maps_viewed(&mut self) {
            if let Some(i) = self.viewing { self.maps(i as u32); }
        }

        fn viewed(&self) -> Option<&DestinationEntity> { self.viewing.and_then(|i| self.rows.get(i)) }
        fn detail_name(&self) -> String { self.viewed().map(|d| d.name.clone()).unwrap_or_default() }
        fn detail_icon(&self) -> String { self.viewing.and_then(|i| self.places.get(i)).map(|p| p.icon.clone()).unwrap_or_default() }
        fn detail_category(&self) -> String {
            let Some(d) = self.viewed() else { return String::new() };
            let (label, _) = parse_other_label(d.category.as_deref(), d.notes.as_deref().unwrap_or(""));
            let key = d.category.clone().filter(|c| CATEGORIES.iter().any(|(k, _)| k == c)).unwrap_or_else(|| "other".into());
            let words = tr("destinations", &format!("categories.{key}"));
            if label.is_empty() { words } else { format!("{words}: {label}") }
        }
        fn has_detail_address(&self) -> bool { self.viewed().is_some_and(|d| d.address.as_deref().is_some_and(|a| !a.is_empty())) }
        fn detail_address(&self) -> String { self.viewed().and_then(|d| d.address.clone()).unwrap_or_default() }
        fn has_detail_distance(&self) -> bool { self.viewed().is_some_and(|d| d.distance_from_home.as_deref().is_some_and(|a| !a.is_empty())) }
        fn detail_distance(&self) -> String { self.viewed().and_then(|d| d.distance_from_home.clone()).unwrap_or_default() }
        fn has_detail_reason(&self) -> bool { self.viewed().is_some_and(|d| d.reason.as_deref().is_some_and(|a| !a.is_empty())) }
        fn detail_reason(&self) -> String { self.viewed().and_then(|d| d.reason.clone()).unwrap_or_default() }
        fn detail_notes(&self) -> String {
            self.viewed().map(|d| parse_other_label(d.category.as_deref(), d.notes.as_deref().unwrap_or("")).1).unwrap_or_default()
        }
        fn has_detail_notes(&self) -> bool { !self.detail_notes().is_empty() }
    }

    component Field(label, value, hint, tag) {
        Column(spacing: 0) {
            Text(label, style: body_bold, color: text)
            Spacer(size: xs)
            TextField(value, placeholder: hint, id: tag, background: input_background, border: input_border,
                      height: 44, capitalize: sentences)
            Spacer(size: md)
        }
    }

    component Area(label, value, hint, tag) {
        Column(spacing: 0) {
            Text(label, style: body_bold, color: text)
            Spacer(size: xs)
            TextField(value, placeholder: hint, id: tag, background: input_background, border: input_border,
                      lines: 4, capitalize: sentences)
            Spacer(size: md)
        }
    }

    component RiskChoice(words, tag, chosen, tap, fill) {
        if chosen {
            Card(action: tap, id: tag, radius: radius_md, background: fill, border: fill, border_width: 2, padding_x: 0,
                 padding_y: md, spacing: 0, align: center) {
                Text(words, style: body, weight: semibold, color: on_primary)
            }
        } else {
            Card(action: tap, id: tag, radius: radius_md, background: clear, border: fill, border_width: 2, padding_x: 0,
                 padding_y: md, spacing: 0, align: center) {
                Text(words, style: body, weight: semibold, color: fill)
            }
        }
    }

    component Detail(symbol, label, value) {
        Row(spacing: sm) {
            Icon(symbol, size: 14, color: text_secondary, decorative: true)
            Text(label, style: caption, color: text_secondary)
            Text(value, style: body, color: text)
        }
    }

    view(on_appear: appeared, on_back: back) {
        Column(spacing: 0, background: background) {
            if show_form {
                SaveHeader(heading: heading, tag: "destinations-title", back_tag: "destinations-back", save_words: save_words,
                           save_tag: "destinations-save", save: save)
                Scroll(spacing: 0, padding: lg, background: background) {
                    Text(form_title, style: headline, color: text)
                    Spacer(size: sm)
                    Text(t("destinations:form.hint"), style: body, color: text_secondary)
                    Spacer(size: xl)
                    Field(label: t("destinations:form.nameLabel"), value: name, hint: t("destinations:form.namePlaceholder"),
                          tag: "destinations-form-name")
                    Text(t("destinations:form.categoryLabel"), style: body_bold, color: text)
                    Spacer(size: xs)
                    Flow(spacing: sm) {
                        for category, index in categories {
                            if category.chosen {
                                if category.water {
                                    Card(action: choose_category(index), id: category.tag, radius: radius_md, background: warning,
                                         border: warning, padding_x: md, padding_y: sm, rigid: true, spacing: 0) {
                                        Row(spacing: 6) {
                                            Icon(category.icon, size: 14, color: on_primary, decorative: true)
                                            Text(category.words, style: caption, weight: medium, color: on_primary)
                                        }
                                    }
                                } else {
                                    Card(action: choose_category(index), id: category.tag, radius: radius_md, background: primary_600,
                                         border: primary_600, padding_x: md, padding_y: sm, rigid: true, spacing: 0) {
                                        Row(spacing: 6) {
                                            Icon(category.icon, size: 14, color: on_primary, decorative: true)
                                            Text(category.words, style: caption, weight: medium, color: on_primary)
                                        }
                                    }
                                }
                            } else {
                                Card(action: choose_category(index), id: category.tag, radius: radius_md, background: input_background,
                                     border: input_border, padding_x: md, padding_y: sm, rigid: true, spacing: 0) {
                                    Row(spacing: 6) {
                                        Icon(category.icon, size: 14, color: icon, decorative: true)
                                        Text(category.words, style: caption, weight: medium, color: text)
                                    }
                                }
                            }
                        }
                    }
                    if is_water {
                        Spacer(size: sm)
                        Card(radius: radius_md, background: warning_wash, border: warning_wash, padding: 10, spacing: 0) {
                            Row(spacing: sm) {
                                Icon("exclamationmark.triangle.fill", size: 16, color: warning, decorative: true)
                                Text(t("destinations:waterWarning"), style: caption, color: warning)
                            }
                        }
                    }
                    if is_other {
                        Spacer(size: sm)
                        Field(label: t("destinations:form.otherCategoryLabel"), value: other_label,
                              hint: t("destinations:form.otherCategoryPlaceholder"), tag: "destinations-form-other-category")
                    }
                    Spacer(size: lg)
                    Text(t("destinations:form.riskLabel"), style: body_bold, color: text)
                    Spacer(size: xs)
                    Row(spacing: md) {
                        RiskChoice(words: t("destinations:riskLevels.high"), tag: "destinations-form-risk-high", chosen: risk_high,
                                   tap: choose_high, fill: error)
                        RiskChoice(words: t("destinations:riskLevels.medium"), tag: "destinations-form-risk-medium",
                                   chosen: risk_medium, tap: choose_medium, fill: warning)
                        RiskChoice(words: t("destinations:riskLevels.low"), tag: "destinations-form-risk-low", chosen: risk_low,
                                   tap: choose_low, fill: success)
                    }
                    Spacer(size: lg)
                    Area(label: t("destinations:form.addressLabel"), value: address, hint: t("destinations:form.addressPlaceholder"),
                         tag: "destinations-form-address")
                    Field(label: t("destinations:form.distanceLabel"), value: distance,
                          hint: t("destinations:form.distancePlaceholder"), tag: "destinations-form-distance")
                    Area(label: t("destinations:form.whyLabel"), value: reason, hint: t("destinations:form.whyPlaceholder"),
                         tag: "destinations-form-reason")
                    Area(label: t("destinations:form.notesLabel"), value: notes, hint: t("destinations:form.notesPlaceholder"),
                         tag: "destinations-form-notes")
                    if is_editing {
                        DeleteButton(words: t("destinations:deleteModal.title"), tag: "destinations-form-delete", tap: delete)
                    }
                    Spacer(size: 40)
                }
            } else {
                ScreenHeader(heading: heading, tag: "destinations-title", back_tag: "destinations-back")
                Scroll(spacing: 0, padding: lg, background: background) {
                    Card(radius: radius_lg, background: primary_light, border: primary_light, padding: md, spacing: 0) {
                        Row(spacing: md) {
                            Icon("info.circle.fill", size: 18, color: primary_600, decorative: true)
                            Text(t("destinations:searchTip"), style: caption, color: text)
                        }
                    }
                    Spacer(size: lg)
                    if empty {
                        Column(spacing: md, padding: xxl, align: center) {
                            Card(size: 88, radius: round, background: primary_light, border: primary_light, padding: 0) {
                                Icon("mappin.and.ellipse", size: 40, color: primary, decorative: true)
                            }
                            Text(t("destinations:noDestinations.title"), style: title, color: text, align: center)
                            Text(empty_body, style: body, color: text_secondary, align: center)
                            Card(action: add, id: "destinations-empty-add", radius: radius_lg, background: primary, border: primary,
                                 padding_x: lg, padding_y: md, rigid: true, spacing: 0) {
                                Row(spacing: sm) {
                                    Icon("plus", size: 18, color: on_primary, decorative: true)
                                    Text(t("destinations:noDestinations.button"), style: body_bold, color: on_primary)
                                }
                            }
                        }
                    } else {
                        Text(count, style: body, color: text_secondary)
                        Spacer(size: xxs)
                        Text(t("destinations:reorderHint"), style: caption, color: text_secondary)
                        Spacer(size: md)
                        for place, index in places, reorder: move_place {
                            Card(action: view(index), id: place.tag, radius: radius_lg, background: card, border: border,
                                 padding: lg, spacing: sm) {
                                Row(spacing: sm) {
                                    Card(size: 28, radius: radius_md, background: category_tile, border: category_tile, padding: 0) {
                                        Icon(place.icon, size: 16, color: primary_600, decorative: true)
                                    }
                                    Text(place.name, style: body_large, weight: semibold, color: text, lines: 1, id: place.name_tag)
                                    Card(action: edit(index), id: place.edit_tag, size: 40, radius: radius_md, background: clear,
                                         border: clear, padding: 0) {
                                        Icon("pencil", size: 18, color: primary_600, label: t("common:edit"))
                                    }
                                }
                                Row(spacing: xs) {
                                    if place.high {
                                        Card(radius: radius_sm, background: risk_high_wash, border: risk_high_border, padding_x: sm,
                                             padding_y: xxs, rigid: true, spacing: 0) {
                                            Text(place.risk, style: small, weight: semibold, color: error)
                                        }
                                    }
                                    if place.medium {
                                        Card(radius: radius_sm, background: risk_medium_wash, border: risk_medium_border, padding_x: sm,
                                             padding_y: xxs, rigid: true, spacing: 0) {
                                            Text(place.risk, style: small, weight: semibold, color: warning)
                                        }
                                    }
                                    if place.low {
                                        Card(radius: radius_sm, background: risk_low_wash, border: risk_low_border, padding_x: sm,
                                             padding_y: xxs, rigid: true, spacing: 0) {
                                            Text(place.risk, style: small, weight: semibold, color: success)
                                        }
                                    }
                                    Card(radius: radius_sm, background: surface, border: border, padding_x: sm, padding_y: xxs,
                                         rigid: true, spacing: 0) {
                                        Text(place.category, style: small, weight: medium, color: text_secondary)
                                    }
                                }
                                if place.has_address {
                                    Card(action: maps(index), id: place.maps_tag, background: clear, border: clear, radius: 0,
                                         padding: 0, spacing: 0) {
                                        Row(spacing: sm) {
                                            Icon("location", size: 14, color: primary_600, decorative: true)
                                            Text(place.address, style: caption, color: primary_700, lines: 1)
                                        }
                                    }
                                }
                            }
                            Spacer(size: md)
                        }
                        Card(action: add, id: "destinations-add", radius: radius_lg, background: primary, border: primary,
                             padding: lg, spacing: 0) {
                            Row(spacing: sm, align: center) {
                                Icon("plus", size: 20, color: on_primary, decorative: true)
                                Text(t("destinations:addDestination"), style: body_bold, color: on_primary)
                            }
                        }
                    }
                    Spacer(size: 40)
                }
            }
            Modal(shown: has_detail, on_dismiss: close_detail) {
                Card(radius: radius_xl, background: card, border: border, padding: lg, spacing: md) {
                    Row(spacing: md) {
                        Card(size: 28, radius: radius_md, background: category_tile, border: category_tile, padding: 0) {
                            Icon(detail_icon, size: 18, color: primary_600, decorative: true)
                        }
                        Column(spacing: xs) {
                            Text(detail_name, style: headline, color: text)
                            Text(detail_category, style: small, weight: medium, color: text_secondary)
                        }
                    }
                    if has_detail_address {
                        Card(action: maps_viewed, id: "destinations-detail-maps", background: clear, border: clear, radius: 0,
                             padding: 0, spacing: 0) {
                            Detail(symbol: "location", label: t("destinations:detail.address"), value: detail_address)
                        }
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
                    Row(spacing: md) {
                        Card(action: close_detail, id: "destinations-detail-close", radius: radius_md, background: clear,
                             border: border, padding_x: 0, padding_y: 10, spacing: 0, align: center) {
                            Text(t("common:close"), style: body_bold, color: text_secondary)
                        }
                        Card(action: edit_viewed, id: "destinations-detail-edit", radius: radius_md, background: tint, border: tint,
                             padding_x: 0, padding_y: 10, spacing: 0) {
                            Row(spacing: xs, align: center) {
                                Icon("pencil", size: 14, color: on_primary, decorative: true)
                                Text(t("common:edit"), style: body_bold, color: on_primary)
                            }
                        }
                    }
                }
            }
        }
    }
}

fn place(index: usize, d: &DestinationEntity) -> Place {
    let (key, icon) = CATEGORIES.iter().find(|(k, _)| d.category.as_deref() == Some(*k)).copied().unwrap_or(CATEGORIES[7]);
    let risk = d.risk_level.clone().filter(|r| RISKS.contains(&r.as_str())).unwrap_or_else(|| "medium".into());
    let (label, _) = parse_other_label(d.category.as_deref(), d.notes.as_deref().unwrap_or(""));
    let category = tr("destinations", &format!("categories.{key}"));
    Place {
        name: d.name.clone(),
        icon: icon.into(),
        category: if label.is_empty() { category } else { format!("{category}: {label}") },
        risk: tr("destinations", &format!("riskLevels.{risk}")),
        high: risk == "high",
        medium: risk == "medium",
        low: risk == "low",
        address: d.address.clone().unwrap_or_default(),
        has_address: d.address.as_deref().is_some_and(|a| !a.is_empty()),
        tag: format!("destinations-item-{index}"),
        name_tag: format!("destinations-item-{index}-name"),
        edit_tag: format!("destinations-item-{index}-edit"),
        maps_tag: format!("destinations-item-{index}-maps"),
    }
}

/// An "other" place's own type, from the "[Type: …]" first line of its notes; and the rest.
fn parse_other_label(category: Option<&str>, notes: &str) -> (String, String) {
    if category != Some("other") || !notes.starts_with("[Type:") {
        return (String::new(), notes.to_owned());
    }
    match notes.find(']') {
        Some(close) => (notes[7..close].trim().to_owned(), notes[close + 1..].trim_start_matches('\n').to_owned()),
        None => (String::new(), notes.to_owned()),
    }
}

fn notes_with_other_label(label: &str, notes: &str) -> String {
    if label.trim().is_empty() {
        return notes.to_owned();
    }
    let prefix = format!("[Type: {}]", label.trim());
    if notes.trim().is_empty() { prefix } else { format!("{prefix}\n{notes}") }
}

/// A query string's value, percent-encoded.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

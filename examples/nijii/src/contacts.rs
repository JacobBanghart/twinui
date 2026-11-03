//! Contacts (android/app/.../contacts/ContactsScreen.kt): the emergency contacts in priority
//! order (long-press and drag to reorder), the add/edit form, and import from the address book.

use nijii_core::store::ContactEntity;
use serde_json::json;

use nijii_core::alerts::DialTarget;

use crate::analytics::{self, Event};
use crate::{store, tr, trv};

/// The roles a contact can have (nijii's ROLES, in its order).
const ROLES: [&str; 6] = ["primary_caregiver", "caregiver", "family", "neighbor", "friend", "other"];

twinui::screen! {
    pub struct Contacts {
        contacts: Vec<ContactItem>,
        /// The stored rows behind `contacts`, in the same order.
        rows: Vec<ContactEntity>,
        show_form: bool,
        /// The contact being edited; none for a new one.
        editing: Option<ContactEntity>,
        name: String,
        phone: String,
        relationship: String,
        address: String,
        role: String,
        notify: bool,
        notes: String,
        /// The form as opened, to tell whether leaving loses edits.
        opened_as: String,
    }

    /// One row, with its test IDs (contacts-item-<index>-…), as nijii's Maestro flows find them.
    pub struct ContactItem {
        pub name: String,
        pub detail: String,
        pub alert: bool,
        pub name_id: String,
        pub call_id: String,
        pub edit_id: String,
    }

    impl Contacts {
        fn appeared(&mut self) {
            self.reload();
        }

        fn reload(&mut self) {
            self.rows = store().contacts().unwrap_or_default();
            self.contacts = self.rows.iter().enumerate().map(|(i, c)| item(i, c)).collect();
        }

        fn empty(&self) -> bool {
            self.contacts.is_empty()
        }

        fn count(&self) -> String {
            trv("common", "nContacts", &[("count", json!(self.contacts.len()))])
        }

        fn heading(&self) -> String {
            match (self.show_form, self.editing.is_some()) {
                (false, _) => tr("contacts", "screenTitle"),
                (true, true) => tr("contacts", "form.editTitle"),
                (true, false) => tr("contacts", "addContact"),
            }
        }

        fn form_title(&self) -> String {
            tr("contacts", if self.editing.is_some() { "form.editTitle" } else { "form.newTitle" })
        }

        fn save_words(&self) -> String {
            tr("common", if self.editing.is_some() { "update" } else { "add" })
        }

        fn is_editing(&self) -> bool {
            self.editing.is_some()
        }

        /// Back: out of the form (asking first if there are edits), or off the screen.
        fn back(&mut self) {
            if !self.show_form {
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
                    || ContactsModel::shared().update(|c| c.close()),
                );
            }
        }

        fn add(&mut self) {
            analytics::event(Event::ContactAddTapped);
            self.open(None);
        }

        fn edit(&mut self, index: u32) {
            let contact = self.rows.get(index as usize).cloned();
            if contact.is_some() {
                analytics::event(Event::ContactEditTapped);
                self.open(contact);
            }
        }

        /// A contact dragged to a new place in the priority order.
        fn move_contact(&mut self, from: u32, to: u32) {
            let (from, to) = (from as usize, to as usize);
            if from >= self.rows.len() || to >= self.rows.len() {
                return;
            }
            let mut ordered = self.rows.clone();
            let moved = ordered.remove(from);
            ordered.insert(to, moved);
            if let Err(e) = store().reorder_contacts(&ordered) {
                analytics::save_failed("contacts", "reorder", &e);
                twinui::dialog::alert(&tr("common", "error"), &tr("contacts", "errors.reorderFailed"), &tr("common", "ok"));
            }
            self.reload();
        }

        fn call(&mut self, index: u32) {
            if let Some(contact) = self.rows.get(index as usize) {
                analytics::event(Event::ContactCallTapped);
                analytics::dial(&contact.phone, DialTarget::Contact, "contacts");
            }
        }

        /// A person from the address book fills a new contact's form (twinui-contacts).
        fn import(&mut self) {
            twinui_contacts::pick(|pick| {
                let alert = |validation: bool, key: &str| {
                    let title = tr("common", if validation { "required" } else { "error" });
                    twinui::dialog::alert(&title, &tr("contacts", key), &tr("common", "ok"));
                };
                match pick {
                    twinui_contacts::Pick::Picked { name, phone } => {
                        let taken = |rows: &[ContactEntity]| {
                            let key = phone_key(&phone);
                            rows.iter().any(|c| !key.is_empty() && phone_key(&c.phone) == key)
                        };
                        if phone.is_empty() {
                            alert(true, "errors.noPhoneToImport");
                        } else if name.is_empty() {
                            alert(true, "errors.noNameToImport");
                        } else if taken(&store().contacts().unwrap_or_default()) {
                            alert(true, "errors.duplicatePhone");
                        } else {
                            analytics::event(Event::ContactImported);
                            ContactsModel::shared().update(|c| {
                                c.open(None);
                                c.name = name.clone();
                                c.phone = nijii_core::phone::format_phone_input(&phone);
                                c.opened_as = c.snapshot();
                            });
                        }
                    }
                    // gap: nijii offers to open the app's settings here.
                    twinui_contacts::Pick::Denied => twinui::dialog::alert(
                        &tr("contacts", "permission.title"),
                        &tr("contacts", "permission.message"),
                        &tr("common", "ok"),
                    ),
                    twinui_contacts::Pick::Failed => alert(false, "errors.importFailed"),
                    twinui_contacts::Pick::Cancelled => {}
                }
            });
        }

        fn open(&mut self, contact: Option<ContactEntity>) {
            let c = contact.clone().unwrap_or_else(|| ContactEntity { role: Some("family".into()), notify_on_emergency: true, ..Default::default() });
            self.name = c.name.clone();
            self.phone = c.phone.clone();
            self.relationship = c.relationship.clone().unwrap_or_default();
            self.address = c.address.clone().unwrap_or_default();
            self.role = c.role.clone().filter(|r| ROLES.contains(&r.as_str())).unwrap_or_else(|| "other".into());
            self.notify = c.notify_on_emergency;
            self.notes = c.notes.clone().unwrap_or_default();
            self.editing = contact;
            self.opened_as = self.snapshot();
            self.show_form = true;
        }

        fn close(&mut self) {
            self.show_form = false;
            self.editing = None;
        }

        fn snapshot(&self) -> String {
            format!("{}\n{}\n{}\n{}\n{}\n{}\n{}", self.name, self.phone, self.relationship, self.address, self.role, self.notify, self.notes)
        }

        fn format_phone(&mut self) {
            self.phone = nijii_core::phone::format_phone_input(&self.phone);
        }

        fn save(&mut self) {
            let required = |key: &str| {
                twinui::dialog::alert(&tr("common", "required"), &tr("contacts", key), &tr("common", "ok"));
            };
            if self.name.trim().is_empty() {
                return required("errors.nameRequired");
            }
            if self.phone.trim().is_empty() {
                return required("errors.phoneRequired");
            }
            let some = |s: &str| Some(s.to_owned()).filter(|s| !s.is_empty());
            let base = self.editing.clone().unwrap_or_default();
            let contact = ContactEntity {
                name: self.name.clone(),
                phone: self.phone.clone(),
                relationship: some(&self.relationship),
                role: Some(self.role.clone()),
                address: some(&self.address),
                notify_on_emergency: self.notify,
                notes: some(&self.notes),
                ..base
            };
            let store = store();
            let saved = if self.editing.is_some() {
                store.update_contact(&contact)
            } else {
                let next = self.rows.iter().map(|c| c.sort_order).max().map_or(0, |m| m + 1);
                store.add_contact(contact, Some(next)).map(|_| ())
            };
            drop(store);
            match saved {
                Ok(()) => {
                    analytics::track(Event::ContactSaved, json!({
                        "is_edit": self.editing.is_some(), "role": self.role, "notify_on_emergency": self.notify,
                    }));
                    self.reload();
                    self.close();
                }
                Err(e) => {
                    analytics::save_failed("contacts", "save", &e);
                    twinui::dialog::alert(&tr("common", "error"), &tr("contacts", "errors.saveFailed"), &tr("common", "ok"));
                }
            }
        }

        fn delete(&mut self) {
            let Some(contact) = self.editing.clone() else { return };
            let message = trv("contacts", "deleteModal.message", &[("name", json!(contact.name))]);
            twinui::dialog::confirm(
                &tr("contacts", "deleteModal.title"),
                &message,
                &tr("contacts", "deleteModal.cancel"),
                &tr("contacts", "deleteModal.confirm"),
                true,
                move || {
                    let deleted = store().delete_contact(contact.id);
                    match &deleted {
                        Ok(()) => analytics::event(Event::ContactDeleted),
                        Err(e) => analytics::save_failed("contacts", "delete", e),
                    }
                    ContactsModel::shared().update(|c| {
                        if deleted.is_ok() {
                            c.reload();
                            c.close();
                        }
                    });
                    if deleted.is_err() {
                        twinui::dialog::alert(&tr("common", "error"), &tr("contacts", "errors.deleteFailed"), &tr("common", "ok"));
                    }
                },
            );
        }

        fn toggle_notify(&mut self) {
            self.notify = !self.notify;
        }

        fn role_primary(&self) -> bool { self.role == "primary_caregiver" }
        fn role_caregiver(&self) -> bool { self.role == "caregiver" }
        fn role_family(&self) -> bool { self.role == "family" }
        fn role_neighbor(&self) -> bool { self.role == "neighbor" }
        fn role_friend(&self) -> bool { self.role == "friend" }
        fn role_other(&self) -> bool { self.role == "other" }
        fn choose_primary(&mut self) { self.role = "primary_caregiver".into(); }
        fn choose_caregiver(&mut self) { self.role = "caregiver".into(); }
        fn choose_family(&mut self) { self.role = "family".into(); }
        fn choose_neighbor(&mut self) { self.role = "neighbor".into(); }
        fn choose_friend(&mut self) { self.role = "friend".into(); }
        fn choose_other(&mut self) { self.role = "other".into(); }
    }

    component AddButtons(add_tag, import_tag) {
        Row(spacing: sm) {
            Card(action: add, id: add_tag, radius: radius_lg, background: primary, border: primary, padding: lg, spacing: 0) {
                Row(spacing: sm, align: center) {
                    Icon("plus", size: 20, color: on_primary, decorative: true)
                    Text(t("contacts:addContact"), style: body_bold, color: on_primary, lines: 1)
                }
            }
            Card(action: import, id: import_tag, radius: radius_lg, background: card, border: border, padding: 17, spacing: 0) {
                Row(spacing: sm, align: center) {
                    Icon("square.and.arrow.down", size: 18, color: tint, decorative: true)
                    Text(t("contacts:importContact"), style: body_bold, color: text, lines: 1)
                }
            }
        }
    }

    view(on_appear: appeared, on_back: back) {
        Column(spacing: 0, background: background) {
            if show_form {
                SaveHeader(heading: heading, tag: "contacts-title", back_tag: "contacts-back", save_words: save_words,
                           save_tag: "contacts-save", save: save)
                Scroll(spacing: 0, padding: lg, background: background) {
                    Text(form_title, style: headline, color: text)
                    Spacer(size: xl)
                    FormField(label: t("contacts:form.nameLabel"), value: name, hint: t("contacts:form.namePlaceholder"),
                              tag: "contacts-form-name")
                    Column(spacing: 0) {
                        Text(t("contacts:form.phoneLabel"), style: body_bold, color: text)
                        Spacer(size: xs)
                        TextField(phone, placeholder: t("contacts:form.phonePlaceholder"), id: "contacts-form-phone",
                                  background: input_background, border: input_border, height: 44, keyboard: phone,
                                  on_change: format_phone)
                        Spacer(size: md)
                    }
                    FormField(label: t("contacts:form.relationshipLabel"), value: relationship,
                              hint: t("contacts:form.relationshipPlaceholder"), tag: "contacts-form-relationship")
                    FormArea(label: t("contacts:form.addressLabel"), value: address, hint: t("contacts:form.addressPlaceholder"),
                             tag: "contacts-form-address")
                    Text(t("contacts:form.roleLabel"), style: body_bold, color: text)
                    Spacer(size: xs)
                    Flow(spacing: sm) {
                        Chip(symbol: "star.fill", words: t("contacts:roles.primary_caregiver"),
                             tag: "contacts-form-role-primary_caregiver", chosen: role_primary, tap: choose_primary)
                        Chip(symbol: "heart.fill", words: t("contacts:roles.caregiver"), tag: "contacts-form-role-caregiver",
                             chosen: role_caregiver, tap: choose_caregiver)
                        Chip(symbol: "person.2.fill", words: t("contacts:roles.family"), tag: "contacts-form-role-family",
                             chosen: role_family, tap: choose_family)
                        Chip(symbol: "house.fill", words: t("contacts:roles.neighbor"), tag: "contacts-form-role-neighbor",
                             chosen: role_neighbor, tap: choose_neighbor)
                        Chip(symbol: "person.fill", words: t("contacts:roles.friend"), tag: "contacts-form-role-friend",
                             chosen: role_friend, tap: choose_friend)
                        Chip(symbol: "ellipsis", words: t("contacts:roles.other"), tag: "contacts-form-role-other",
                             chosen: role_other, tap: choose_other)
                    }
                    Spacer(size: lg)
                    Card(action: toggle_notify, id: "contacts-form-notify", radius: radius_lg, background: input_background,
                         border: input_border, padding: md, spacing: 0) {
                        Row(spacing: md) {
                            Column(spacing: xxs) {
                                Text(t("contacts:notifyInEmergency"), style: body_large, weight: medium, color: text)
                                Text(t("contacts:notifyHint"), style: caption, color: text_secondary)
                            }
                            Switch(on: notify)
                        }
                    }
                    Spacer(size: lg)
                    FormArea(label: t("contacts:form.notesLabel"), value: notes, hint: t("contacts:form.notesPlaceholder"),
                             tag: "contacts-form-notes")
                    if is_editing {
                        DeleteButton(words: t("contacts:deleteModal.title"), tag: "contacts-form-delete", tap: delete)
                    }
                    Spacer(size: 40)
                }
            } else {
                ScreenHeader(heading: heading, tag: "contacts-title", back_tag: "contacts-back")
                Scroll(spacing: 0, padding: lg, background: background) {
                    if empty {
                        // 60 above and below (xxl here + 28), md between, sm more under the circle
                        // and above the buttons.
                        Column(spacing: 0, padding: xxl, align: center) {
                            Spacer(size: 28)
                            Card(size: 88, radius: round, background: primary_light, border: primary_light, padding: 0) {
                                Icon("person.2.fill", size: 40, color: primary, decorative: true)
                            }
                            Spacer(size: 20)
                            Text(t("contacts:noContacts.title"), style: title, color: text, align: center)
                            Spacer(size: md)
                            Text(t("contacts:noContacts.body"), style: body, color: text_secondary, align: center)
                            Spacer(size: 20)
                            AddButtons(add_tag: "contacts-empty-add", import_tag: "contacts-empty-import")
                        }
                    } else {
                        Text(count, style: body, color: text_secondary)
                        Spacer(size: xxs)
                        Text(t("contacts:reorderHint"), style: caption, color: text_secondary)
                        // md to the first card, less the 10 its badge rises above it.
                        Spacer(size: xxs)
                        for contact, index in contacts, reorder: move_contact {
                            Stack(align: top_end) {
                                Column(spacing: 0) {
                                    Spacer(size: 10)
                                    Card(radius: radius_lg, background: card, border: border, padding: 17, spacing: 0) {
                                        Row(spacing: 0) {
                                            Column(spacing: 0) {
                                                Text(contact.name, style: body_large, weight: semibold, color: text, lines: 1,
                                                     id: contact.name_id)
                                                Spacer(size: xs)
                                                Text(contact.detail, style: caption, color: text_secondary, lines: 1)
                                            }
                                            Spacer(size: md)
                                            CircleAction(symbol: "phone.fill", fill: success, tap: call(index),
                                                         tag: contact.call_id, label: t("contacts:actions.call"))
                                            Spacer(size: sm)
                                            CircleAction(symbol: "pencil", fill: primary, tap: edit(index),
                                                         tag: contact.edit_id, label: t("common:edit"))
                                        }
                                        Spacer(size: sm)
                                    }
                                }
                                if contact.alert {
                                    Row(spacing: 0) {
                                        Card(radius: radius_md, background: primary_light, border: primary, padding_x: sm,
                                             padding_y: 3, rigid: true) {
                                            Row(spacing: xs) {
                                                Icon("checkmark.circle.fill", size: 11, color: primary, decorative: true)
                                                Text(t("contacts:alertCircleBadge"), style: badge, color: primary)
                                            }
                                        }
                                        Spacer(size: md)
                                    }
                                }
                            }
                            Spacer(size: 2)
                        }
                        // The last card's md, then sm above the buttons (less the 2 already below it).
                        Spacer(size: 18)
                        AddButtons(add_tag: "contacts-add", import_tag: "contacts-import")
                    }
                    Spacer(size: 40)
                }
            }
        }
    }
}

/// The key two numbers share when they're the same person (nijii's phoneKey).
fn phone_key(phone: &str) -> String {
    nijii_core::phone::normalize_sms_recipient(phone).trim_start_matches('+').to_owned()
}

fn item(index: usize, c: &ContactEntity) -> ContactItem {
    let role = ROLES.iter().find(|r| c.role.as_deref() == Some(**r)).copied().unwrap_or("other");
    let role = tr("contacts", &format!("roles.{role}"));
    let detail = match c.relationship.as_deref().filter(|r| !r.is_empty()) {
        Some(relationship) => format!("{role} • {relationship}"),
        None => role,
    };
    ContactItem {
        name: c.name.clone(),
        detail,
        alert: c.notify_on_emergency,
        name_id: format!("contacts-item-{index}-name"),
        call_id: format!("contacts-item-{index}-call"),
        edit_id: format!("contacts-item-{index}-edit"),
    }
}

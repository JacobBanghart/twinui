//! Contacts (android/app/.../contacts/ContactsScreen.kt): the emergency contacts, in priority
//! order. gap (item 18): the add/edit form, delete, import, dialing, drag to reorder.

use nijii_core::store::ContactEntity;
use serde_json::json;

use crate::{store, tr, trv};

/// The roles a contact can have, with their translation keys (nijii's ROLES).
const ROLES: [&str; 6] = ["primary_caregiver", "caregiver", "family", "neighbor", "friend", "other"];

twinui::screen! {
    pub struct Contacts {
        contacts: Vec<ContactItem>,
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
            let rows = store().contacts().unwrap_or_default();
            self.contacts = rows.iter().enumerate().map(|(i, c)| item(i, c)).collect();
        }

        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn empty(&self) -> bool {
            self.contacts.is_empty()
        }

        fn count(&self) -> String {
            trv("common", "nContacts", &[("count", json!(self.contacts.len()))])
        }

        // gap: the form, dialing (twinui-links) and import from the address book (item 18).
        fn add(&mut self) {}
        fn import(&mut self) {}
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

    view(on_appear: appeared) {
        Column(spacing: 0, background: background) {
            ScreenHeader(heading: t("contacts:screenTitle"), tag: "contacts-title", back_tag: "contacts-back")
            Scroll(spacing: 0, padding: lg, background: background) {
                if empty {
                    // 60 above and below (xxl here + 28), md between, sm more under the circle and
                    // above the buttons.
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
                    for contact in contacts {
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
                                        // gap: call and edit per row (item 18: indexed actions in `for`).
                                        CircleAction(symbol: "phone.fill", fill: success, tap: add, tag: contact.call_id,
                                                     label: t("contacts:actions.call"))
                                        Spacer(size: sm)
                                        CircleAction(symbol: "pencil", fill: primary, tap: add, tag: contact.edit_id,
                                                     label: t("common:edit"))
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

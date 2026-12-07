//! The Notes example: an app written only in Rust. Its state, behaviour and layout are here,
//! its name and id in twinui.toml; `twinui run android` generates and runs the rest.

use twinui_notifications::{Alert, Channel, Importance, Ongoing};

uniffi::setup_scaffolding!();

const REMINDER: u32 = 1;

/// At launch (twinui.toml `start`), before any screen: a tapped reminder shows on the status line,
/// whether Notes was in front, in the background or started by the tap.
#[uniffi::export]
pub fn start() {
    twinui_notifications::on_opened(|id| {
        if id == REMINDER {
            NotesModel::shared().update(|notes| notes.status = "Opened from the reminder".into());
        }
    });
    // A reminder an earlier Notes posted itself, before it was on twinui: its intent carried
    // `open_note` (Android), or it's any notification that isn't twinui's (iOS).
    twinui_notifications::on_legacy_opened(&[LEGACY_EXTRA], |tap| {
        let from = tap.identifier.or(tap.extras.get(LEGACY_EXTRA).map(|v| format!("{LEGACY_EXTRA}={v}"))).unwrap_or_default();
        NotesModel::shared().update(|notes| notes.status = format!("Opened from an older reminder ({from})"));
    });
}

/// What the earlier Notes' reminders opened it with.
pub const LEGACY_EXTRA: &str = "open_note";

twinui::screen! {
    /// Notes you type, and a GPU canvas where each one orbits.
    pub struct Notes {
        draft: String,
        notes: Vec<Note>,
        paused: bool,
        /// How long Focus runs, set with the slider; a minute at the least.
        focus_minutes: f64,
        /// What the last reminder, focus or call button did.
        status: String,
        /// The phone holds exact alarms back (Android 12 and up lets the user, and from 14 they
        /// start off), so a reminder may come late with the phone locked.
        alarms_off: bool,
    }

    /// One note: what was typed, and when.
    pub struct Note {
        pub text: String,
        /// The time it was added, in UTC ("09:41 UTC").
        pub added: String,
    }

    impl Notes {
        fn add(&mut self) {
            let text = self.draft.trim().to_owned();
            if !text.is_empty() {
                self.notes.push(Note { text, added: utc_time(twinui_notifications::now_ms()) });
            }
            self.draft.clear();
        }

        fn remove(&mut self, index: u32) {
            if (index as usize) < self.notes.len() {
                self.notes.remove(index as usize);
            }
        }

        fn has_notes(&self) -> bool {
            !self.notes.is_empty()
        }

        /// The newest note's card tapped: that note's screen.
        fn open_latest(&mut self) {
            if let Some(last) = self.notes.len().checked_sub(1) {
                self.open(last as u32);
            }
        }

        /// A row tapped: its note on a screen of its own.
        fn open(&mut self, index: u32) {
            let Some(note) = self.notes.get(index as usize).cloned() else { return };
            let others = self.notes.iter().filter(|n| n.text != note.text).map(|n| n.text.clone()).collect();
            NoteDetailModel::shared().update(|detail| {
                detail.index = index;
                detail.text = note.text;
                detail.added = note.added;
                detail.others = others;
            });
            twinui::navigation::push(NoteDetail::ROUTE);
        }

        fn clear(&mut self) {
            self.notes.clear();
        }

        fn summary(&self) -> String {
            match self.notes.len() {
                0 => "No notes in orbit".to_owned(),
                1 => "1 note in orbit".to_owned(),
                n => format!("{n} notes in orbit"),
            }
        }

        /// The newest note, if there is one.
        fn latest(&self) -> Option<String> {
            self.notes.last().map(|n| n.text.clone())
        }

        /// The status if a button set one, otherwise the summary.
        fn status_line(&self) -> String {
            if self.status.is_empty() { self.summary() } else { self.status.clone() }
        }

        /// Each time the app comes back, from the system's page too: no restart needed.
        fn check_alarms(&mut self) {
            self.alarms_off = twinui_notifications::exact_alarms() == Some(false);
        }

        fn allow_alarms(&mut self) {
            twinui_notifications::open_exact_alarm_settings();
        }

        /// The system's page for Notes' notifications, where they're turned back on.
        fn notification_settings(&mut self) {
            if !twinui_notifications::open_settings() {
                self.status = "No notification settings on this phone".into();
            }
        }

        /// A notification in 10 seconds with the newest note, also with the app closed.
        fn remind(&mut self) {
            twinui_notifications::request_permission(|_| {});
            twinui_notifications::channel(Channel::new("reminders", "Reminders", Importance::High));
            twinui_notifications::schedule(Alert {
                id: REMINDER,
                channel: "reminders".into(),
                title: "Notes reminder".into(),
                body: self.notes.last().map_or_else(|| "Nothing noted yet".into(), |n| n.text.clone()),
                at_ms: twinui_notifications::now_ms() + 10_000,
                time_sensitive: true,
            });
            self.status = "Reminder in 10 seconds".into();
        }

        /// A countdown in an ongoing notification (Android), as long as the slider says.
        fn focus(&mut self) {
            let minutes = self.focus_minutes.max(1.0).round();
            twinui_notifications::request_permission(|_| {});
            twinui_notifications::channel(Channel::new("focus", "Focus timer", Importance::Low));
            let shown = twinui_notifications::show_ongoing(Ongoing {
                channel: "focus".into(),
                title: "Focusing".into(),
                body: format!("{} to work through", self.summary().to_lowercase()),
                ends_at_ms: Some(twinui_notifications::now_ms() + minutes as i64 * 60_000),
                ended_title: "Focus session done".into(),
                ended_body: "Time for a break.".into(),
            });
            self.status = if shown { format!("Focusing for {minutes} min") } else { "No focus timer on this phone".into() };
        }

        /// The focus length as the slider's label shows it and screen readers read it.
        fn focus_words(&self) -> String {
            format!("{} min", self.focus_minutes.max(1.0))
        }

        fn stop_focus(&mut self) {
            twinui_notifications::hide_ongoing();
            self.status = "Focus stopped".into();
        }

        /// A number from the phone's contacts, picked in the system's picker, with no permission.
        fn pick_number(&mut self) {
            twinui_contacts::pick_phone(|pick| {
                NotesModel::shared().update(|notes| {
                    notes.status = match pick {
                        twinui_contacts::Pick::Picked { name, phone } => format!("Picked {name}, {phone}"),
                        twinui_contacts::Pick::Cancelled => "No number picked".into(),
                        twinui_contacts::Pick::Denied | twinui_contacts::Pick::Failed => "The number picker failed".into(),
                    }
                });
            });
        }

        fn call(&mut self) {
            twinui_links::dial("+1 555 0100", |opened| {
                NotesModel::shared().update(|notes| notes.status = if opened { "Dialing support" } else { "No dialer on this phone" }.into());
            });
        }

        /// The orbits move only while there are notes and they aren't paused; otherwise the
        /// canvas draws once per change and the GPU rests.
        fn orbiting(&self) -> bool {
            !self.paused && !self.notes.is_empty()
        }

        /// The canvas shader's `twin.user`: how many orbits, and whether they're paused.
        pub fn orbit_uniforms(&self) -> [f32; 4] {
            [self.notes.len() as f32, if self.paused { 1.0 } else { 0.0 }, 0.0, 0.0]
        }
    }

    view(on_resume: check_alarms) {
        // One scrolling list: everything above the notes is its header, so nothing is cut
        // off in landscape.
        List(notes, padding: lg, on_select: open) |note, index| {
            header(gap: md) {
                Row(gap: 12) {
                    Image(asset: "icon.png", label: "Notes icon", size: 40, shape: rounded)
                    Text("Notes", style: title)
                }
                Row(gap: 8) {
                    TextField(draft, placeholder: "New note", on_submit: add, id: "notes-draft")
                    Button("Add", action: add, id: "notes-add")
                }
                Canvas(shader: "shaders/orbits.wgsl", uniforms: orbit_uniforms, animate: orbiting,
                       height: 140, label: "Orbit visualization", value: summary)
                Toggle("Pause orbits", bind: paused)
                Row(gap: 8) {
                    Text("Focus length", fill: true)
                    Text(focus_words)
                }
                Slider(bind: focus_minutes, min: 1, max: 30, step: 1, label: "Focus length", value: focus_words,
                       id: "notes-focus-length")
                Row(gap: 0) {
                    Button("Remind in 10 s", action: remind, style: plain)
                    Button("Focus", action: focus, style: plain)
                    Button("Stop", action: stop_focus, style: plain)
                    Button("Call", action: call, style: plain)
                }
                Row(gap: 0) {
                    Button("Notification settings", action: notification_settings, style: plain, id: "notes-notification-settings")
                    Button("Pick a number", action: pick_number, style: plain, id: "notes-pick-number")
                }
                Row(gap: 8) {
                    Text(status_line, style: caption, upper: true, id: "notes-status", fill: true)
                    Button("Clear", action: clear, style: destructive, id: "notes-clear")
                }
                if alarms_off {
                    Row(gap: 8) {
                        Text("Reminders may come late with the phone locked", style: caption, fill: true, id: "notes-alarms-off")
                        Button("Allow", action: allow_alarms, style: plain, id: "notes-allow-alarms")
                    }
                }
                if has_notes {
                    Card(action: open_latest, id: "notes-latest", radius: card, gap: sm, shadow: 4) {
                        Row(gap: sm) {
                            Text("Newest note", style: overline, color: primary, upper: true, fill: true)
                            Icon("chevron.right", size: 16, color: primary, decorative: true)
                        }
                        Text(latest, style: headline, lines: 1)
                    }
                }
            }
            Text(note.text, fill: true)
            Text(note.added, style: caption)
            Button("✕", action: remove(index), style: plain, label: "Delete note")
        }
    }
}

/// "HH:MM UTC" for a time in ms since the Unix epoch.
fn utc_time(ms: i64) -> String {
    let minutes = ms / 60_000;
    format!("{:02}:{:02} UTC", (minutes / 60) % 24, minutes % 60)
}

twinui::screen! {
    /// One note, opened from the list. Notes fills it in before showing it.
    pub struct NoteDetail {
        index: u32,
        text: String,
        added: String,
        others: Vec<String>,
    }

    impl NoteDetail {
        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn has_others(&self) -> bool {
            !self.others.is_empty()
        }

        /// Deletes the note from the list, and goes back to it.
        fn delete(&mut self) {
            let index = self.index;
            NotesModel::shared().update(|notes| notes.remove(index));
            twinui::navigation::back();
        }
    }

    view {
        Column(gap: 16, padding: 16) {
            Button("‹ Notes", action: back, style: plain)
            Text(text, style: title)
            Text(added, style: caption)
            Button("Delete note", action: delete, style: destructive)
            if has_others {
                Text("Other notes", style: overline, color: text_secondary, upper: true)
                for other in others {
                    Text(other)
                }
            }
            Spacer()
        }
    }
}

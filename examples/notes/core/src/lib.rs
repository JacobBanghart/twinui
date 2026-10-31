//! The Notes example: state, behaviour and layout in Rust. `screen!` makes the UniFFI model;
//! twinui-gen makes the SwiftUI (ios/) and Compose (android/) that show it.

uniffi::setup_scaffolding!();

twinui::screen! {
    /// Notes you type, and a GPU canvas where each one orbits.
    pub struct Notes {
        draft: String,
        notes: Vec<String>,
        paused: bool,
    }

    impl Notes {
        fn add(&mut self) {
            let note = self.draft.trim().to_owned();
            if !note.is_empty() {
                self.notes.push(note);
            }
            self.draft.clear();
        }

        fn remove(&mut self, index: u32) {
            if (index as usize) < self.notes.len() {
                self.notes.remove(index as usize);
            }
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

        /// The canvas shader's `twin.user`: how many orbits, and whether they're paused.
        pub fn orbit_uniforms(&self) -> [f32; 4] {
            [self.notes.len() as f32, if self.paused { 1.0 } else { 0.0 }, 0.0, 0.0]
        }
    }

    view {
        Column(spacing: 12, padding: 16) {
            Text("Notes", style: title)
            Row(spacing: 8) {
                TextField(draft, placeholder: "New note", on_submit: add)
                Button("Add", action: add)
            }
            Canvas(shader: "shaders/orbits.wgsl", uniforms: orbit_uniforms, height: 200,
                   label: "Orbit visualization", value: summary)
            Toggle("Pause orbits", bind: paused)
            Row(spacing: 8) {
                Text(summary, style: caption)
                Button("Clear", action: clear, style: destructive)
            }
            List(notes) |note, index| {
                Text(note)
                Button("✕", action: remove(index), style: plain, label: "Delete note")
            }
        }
    }
}

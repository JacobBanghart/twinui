//! Image(url:) against a server the tests start (flows/pictures/server.py): one picture that
//! loads, one that takes 5 s, one that isn't there, one at an http: address (never loaded: https:
//! only), and a list of 200, each at an address of its own. The server counts what's asked for, so a flow can tell a picture loaded once from one
//! loaded again as its row came back.

/// How many pictures the list has.
pub const ROWS: u32 = 200;

twinui::screen! {
    /// Pictures from the address typed (the tests' server: https://10.0.2.2:8443 from Android's
    /// emulator, https://127.0.0.1:8443 from iOS's simulator).
    pub struct Pictures {
        server: String,
        status: String,
        ready: String,
        slow: String,
        missing: String,
        /// The ready picture's address with http: (Image(url:) loads https: only).
        insecure: String,
        rows: Vec<Picture>,
    }

    pub struct Picture {
        pub title: String,
        pub url: String,
    }

    impl Pictures {
        /// The pictures at the server typed: their addresses, which the Images load.
        fn load(&mut self) {
            let base = self.server.trim().trim_end_matches('/').to_owned();
            *self = Pictures { server: self.server.clone(), ..pictures(&base) };
        }

        fn back(&mut self) {
            twinui::navigation::back();
        }
    }

    view {
        List(rows, padding: 16) |row| {
            header(gap: 12) {
                Button("‹ Feed", action: back, style: plain, id: "pictures-back")
                Text("Pictures", style: title)
                TextField(server, placeholder: "https://10.0.2.2:8443", on_submit: load, id: "pictures-server")
                Button("Load", action: load, id: "pictures-load")
                Text(status, style: caption, id: "pictures-status")
                Row(gap: 12) {
                    Image(url: ready, placeholder: "placeholder.png", failure: "exclamationmark.triangle.fill", label: "Ready", size: 72, id: "pictures-ready")
                    Image(url: slow, placeholder: "placeholder.png", failure: "exclamationmark.triangle.fill", label: "Slow", size: 72, id: "pictures-slow")
                    Image(url: missing, placeholder: "placeholder.png", failure: "exclamationmark.triangle.fill", label: "Missing", size: 72, id: "pictures-missing")
                    Image(url: insecure, placeholder: "placeholder.png", failure: "exclamationmark.triangle.fill", label: "Not https", size: 72, id: "pictures-insecure")
                }
            }
            Image(url: row.url, placeholder: "person.circle", label: "Picture", size: 48, shape: circle, id: row.title)
            Text(row.title, fill: true)
        }
    }
}

/// The screen for a server at `base` (nothing to load without one).
pub fn pictures(base: &str) -> Pictures {
    if base.is_empty() {
        return Pictures { status: "Type the server's address".into(), ..Default::default() };
    }
    Pictures {
        server: base.into(),
        status: format!("{ROWS} pictures from {base}"),
        ready: format!("{base}/ready.png"),
        slow: format!("{base}/slow.png"),
        missing: format!("{base}/missing.png"),
        insecure: format!("{}/ready.png", base.replacen("https://", "http://", 1)),
        rows: (1..=ROWS).map(|i| Picture { title: format!("picture-{i}"), url: format!("{base}/list/{i}.png") }).collect(),
    }
}

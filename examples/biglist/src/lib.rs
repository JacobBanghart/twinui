//! A benchmark app: a List of 100 to 10,000 records (an API feed's worth of strings), replaced,
//! toggled, appended to and ticked, to measure what a big list costs as it changes
//! (docs/spikes/lists.md). `bench` runs the Rust side alone; the probes time each change on the
//! device, around the native store's re-read.

uniffi::setup_scaffolding!();

pub mod bench;
pub mod ffi;

twinui::screen! {
    /// A feed of rows, and a few buttons that change it.
    pub struct BigList {
        rows: Vec<Row>,
        /// A value that isn't the list: what changing something else costs.
        status: String,
        /// While on, row 0's time changes every second.
        ticking: bool,
        /// Rows made so far, so appended rows have new ids.
        made: u32,
        ticks: u32,
    }

    /// One row of the feed: five strings and a flag.
    pub struct Row {
        pub id: String,
        pub title: String,
        pub subtitle: String,
        pub author: String,
        pub stamp: String,
        pub done: bool,
    }

    impl BigList {
        fn load_100(&mut self) {
            self.load(100);
        }

        fn load_1k(&mut self) {
            self.load(1_000);
        }

        fn load_10k(&mut self) {
            self.load(10_000);
        }

        fn load(&mut self, n: u32) {
            bench::begin("replace", n);
            self.rows = bench::rows(self.made, n);
            self.made += n;
            bench::mutated();
        }

        /// A row's ✓ tapped.
        fn toggle(&mut self, index: u32) {
            bench::begin("toggle", self.rows.len() as u32);
            if let Some(row) = self.rows.get_mut(index as usize) {
                row.done = !row.done;
            }
            bench::mutated();
        }

        /// The header's Toggle: the third row (on screen).
        fn toggle_third(&mut self) {
            self.toggle(2);
        }

        fn append(&mut self) {
            bench::begin("append", self.rows.len() as u32);
            self.rows.push(bench::row(self.made));
            self.made += 1;
            bench::mutated();
        }

        /// Changes the status line, not the list.
        fn other(&mut self) {
            bench::begin("other", self.rows.len() as u32);
            self.ticks += 1;
            self.status = format!("Changed something else {} times", self.ticks);
            bench::mutated();
        }

        /// Every second: row 0's time, while ticking.
        fn tick(&mut self) {
            if !self.ticking || self.rows.is_empty() {
                return;
            }
            bench::begin("tick", self.rows.len() as u32);
            self.ticks += 1;
            self.rows[0].stamp = bench::stamp(self.ticks);
            bench::mutated();
        }

        /// Times the Rust side alone (no observers) on a background thread; see the log.
        fn bench(&mut self) {
            self.status = "Benchmark running; see logcat (twinui-bench)".into();
            std::thread::spawn(|| {
                let report = bench::suite();
                BigListModel::shared().update(|s| s.status = report);
            });
        }

        fn summary(&self) -> String {
            format!("{} rows", self.rows.len())
        }
    }

    view(every_second: tick) {
        List(rows, padding: 12, key: id) |row, index| {
            header(gap: 8) {
                Row(gap: 4) {
                    Button("100", action: load_100, style: plain, id: "load-100")
                    Button("1k", action: load_1k, style: plain, id: "load-1k")
                    Button("10k", action: load_10k, style: plain, id: "load-10k")
                    Button("Bench", action: bench, style: plain, id: "bench")
                }
                Row(gap: 4) {
                    Button("Toggle", action: toggle_third, style: plain, id: "toggle")
                    Button("Append", action: append, style: plain, id: "append")
                    Button("Other", action: other, style: plain, id: "other")
                }
                Toggle("Tick row 0 every second", bind: ticking)
                Text(summary, style: headline, id: "summary")
                Text(status, style: caption, id: "status")
                Native("FfiBench")
            }
            Column(gap: 2, fill: true) {
                Text(row.title, style: headline)
                Text(row.subtitle, style: caption)
                Text(row.author, style: caption)
            }
            Text(row.stamp, style: caption, fill: true)
            if row.done {
                Text("✓", fill: true)
            }
            Button("Done", action: toggle(index), style: plain, label: "Toggle done")
        }
    }
}

/// At launch, before any screen: the first probe, so it's told of a change before the native
/// store is (bench::Probe).
#[uniffi::export]
pub fn start() {
    bench::install();
}

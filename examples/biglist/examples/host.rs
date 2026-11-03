//! The Rust side of the benchmark on the host: `cargo run --release -p biglist --example host`.

fn main() {
    print!("{}", biglist::bench::suite());
}

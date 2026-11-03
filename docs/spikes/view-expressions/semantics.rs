fn main() {
    for s in ["Ada", "José", "Zoë", "👍🏽", "👨‍👩‍👧", "日本"] {
        println!("{s}: len={} chars={}", s.len(), s.chars().count());
    }
    for d in [1.0f64, 0.1 + 0.2, 1e21, 1.5e-7, f64::NAN] { println!("f64 {}", d); }
    let x: i32 = i32::MAX; println!("wrapping {}", x.wrapping_add(1));
    println!("checked {:?}", x.checked_add(1));
}

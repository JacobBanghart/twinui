use std::time::Instant;

use probe::exprs::ExpressionsModel;
use probe::fields::PrecomputedModel;
use probe::panics::InitialsModel;

fn per_action(rows: usize) -> (f64, f64) {
    let pre = PrecomputedModel::new();
    pre.update(|s| s.fill(rows));
    let ex = ExpressionsModel::new();
    ex.update(|s| s.fill(rows));
    let n = 2000;
    let t = Instant::now();
    for _ in 0..n { pre.tap(); }
    let a = t.elapsed().as_secs_f64() * 1e6 / n as f64;
    let t = Instant::now();
    for _ in 0..n { ex.tap(); }
    let b = t.elapsed().as_secs_f64() * 1e6 / n as f64;
    (a, b)
}

#[test]
fn cost_per_action() {
    for rows in [10, 100, 1000] {
        let (pre, ex) = per_action(rows);
        println!("rows {rows:>5}: precomputed fields {pre:>8.1} us/action, row expressions {ex:>8.1} us/action ({:.1}x)", ex / pre);
    }
}

#[test]
fn a_panicking_expression() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let model = InitialsModel::new();
    println!("1. first read of the Default state: {:?}", model.expr_name_name_len_min());
    model.update(|s| s.name = "Ada".into());
    println!("2. after update to Ada: {:?}", model.expr_name_name_len_min());
    println!("3. the action (name becomes \"Émile\") panics: {}", catch_unwind(AssertUnwindSafe(|| model.rename())).is_err());
    println!("   state after: {:?}; the stores were never told (they still show \"A\")", model.with_state(|s| s.name.clone()));
    println!("4. a store re-reading it panics: {}", catch_unwind(AssertUnwindSafe(|| model.expr_name_name_len_min())).is_err());
    println!("5. every later action panics too (the snapshot before it): {}", catch_unwind(AssertUnwindSafe(|| model.rename())).is_err());
}

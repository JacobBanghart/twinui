//! The screens without a phone: their models are what the native screens call, so a test drives
//! them the same way. The navigation is the process's, so one test runs at a time.

use std::sync::{Mutex, MutexGuard, PoisonError};

use __LIB__::{DetailModel, DetailRoute, Home, HomeModel};
use twinui::navigation::{back, push, reset, stack};

fn one() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    let guard = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    reset(Home::ROUTE);
    guard
}

#[test]
fn a_row_opens_its_place() {
    let _one = one();
    HomeModel::shared().load();
    HomeModel::shared().open(1);
    assert_eq!(stack(), ["Home", "Detail"]);
    // The host would now show Detail and call its on_enter; the id is there for it.
    DetailModel::shared().load();
    assert_eq!(DetailModel::shared().name(), "Old harbour");
}

#[test]
fn a_visit_is_kept_when_detail_leaves() {
    let _one = one();
    push(DetailRoute { id: 3 });
    DetailModel::shared().load();
    assert!(!DetailModel::shared().visited());
    // The Toggle sets the field; on_exit keeps it.
    DetailModel::shared().set_visited(true);
    DetailModel::shared().save();
    assert!(back());
    assert!(__LIB__::visited(3));
}

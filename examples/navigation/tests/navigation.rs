//! The navigation, without a phone: route parameters reach each screen's model before it
//! enters (the host calls `on_enter` after it shows the screen), tabs keep their stacks, and
//! links land on their tab. The navigation is the process's, so one test runs at a time.

use std::sync::{Mutex, MutexGuard, PoisonError};

use navigation::{Main, MainModel, MessageModel, MessageRoute, PersonModel, PersonRoute};
use twinui::navigation::{back, push, reset, select_tab, stack};

fn one() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    let guard = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    reset(Main::ROUTE);
    guard
}

fn person() -> (u32, String) {
    PersonModel::shared().with_state(|p| (p.id_for_tests(), p.name_for_tests()))
}

#[test]
fn a_screen_gets_its_parameters_before_it_enters() {
    let _one = one();
    select_tab(navigation::PEOPLE_TAB);
    push(PersonRoute { id: 3 });
    assert_eq!(stack(), ["Main", "People", "Person"]);
    // The host would now show Person, and call its on_enter: the id is there for it.
    assert_eq!(person().0, 3);
    PersonModel::shared().load();
    assert_eq!(person().1, "Alan Turing");
}

#[test]
fn its_own_action_opens_it_again_with_other_parameters() {
    let _one = one();
    select_tab(navigation::PEOPLE_TAB);
    push(PersonRoute { id: 3 });
    // Next person: Person pushes Person from inside its own action; the new id comes as it ends.
    PersonModel::shared().next();
    assert_eq!(person().0, 4);
    assert_eq!(stack(), ["Main", "People", "Person", "Person"]);
    // Back: the visit before, with its id again.
    assert!(back());
    assert_eq!(person().0, 3);
}

#[test]
fn each_tab_keeps_its_stack_and_its_parameters() {
    let _one = one();
    push(MessageRoute { id: 2 });
    select_tab(navigation::PEOPLE_TAB);
    push(PersonRoute { id: 1 });
    // The message's sender, from the Inbox tab: Person's model now has 3.
    select_tab(navigation::INBOX_TAB);
    assert_eq!(stack(), ["Main", "Inbox", "Message"]);
    MessageModel::shared().load();
    MessageModel::shared().open_sender();
    assert_eq!(person().0, 3);
    assert_eq!(stack(), ["Main", "Inbox", "Message", "Person"]);
    // People's Person comes back with its own id.
    select_tab(navigation::PEOPLE_TAB);
    assert_eq!(stack(), ["Main", "People", "Person"]);
    assert_eq!(person().0, 1);
    // The tab chosen again: its root.
    select_tab(navigation::PEOPLE_TAB);
    assert_eq!(stack(), ["Main", "People"]);
}

#[test]
fn opening_a_message_takes_it_off_the_badge() {
    let _one = one();
    MainModel::shared().count();
    let before = MainModel::shared().with_state(|m| m.unread_for_tests());
    push(MessageRoute { id: 1 });
    MessageModel::shared().load();
    let after = MainModel::shared().with_state(|m| m.unread_for_tests());
    assert!(after < before || before == 0, "{before} → {after}");
}

#[test]
fn links_open_their_screen_on_its_tab() {
    let _one = one();
    assert!(navigation::open_link("twinnav://person/2"));
    assert_eq!(stack(), ["Main", "People", "Person"]);
    assert_eq!(person().0, 2);
    assert!(navigation::open_link("twinnav://message/3"));
    assert_eq!(stack(), ["Main", "Inbox", "Message"]);
    assert_eq!(MessageModel::shared().with_state(|m| m.id_for_tests()), 3);
    assert!(!navigation::open_link("twinnav://person/99"));
    assert!(!navigation::open_link("https://example.com/person/2"));
}

//! The example's own logic: links, and finding the chat's box and Send in a tree.

use driver::{decode, message_box, parse, send_button};
use twinui_accessibility::{A11yBounds, A11yNode, A11yTree};

#[test]
fn links_parse() {
    assert_eq!(parse("driver://a11y?delay=3000&text=test:+hi%21"), Some(("a11y".into(), vec![("delay".into(), "3000".into()), ("text".into(), "test: hi!".into())])));
    assert_eq!(parse("driver://back/"), Some(("back".into(), vec![])));
    assert_eq!(parse("other://x"), None);
    assert_eq!(decode("100%"), "100%");
    assert_eq!(decode("%E2%80%A6"), "…");
}

fn node(index: u32, f: impl FnOnce(&mut A11yNode)) -> A11yNode {
    let mut n = A11yNode { index, enabled: true, visible: true, shown: true, ..Default::default() };
    f(&mut n);
    n
}

#[test]
fn the_box_and_send_are_found_and_a_password_never_is() {
    let tree = A11yTree {
        id: 1,
        window_id: 1,
        package_name: driver::CHAT.into(),
        nodes: vec![
            node(0, |n| n.bounds = A11yBounds { left: 0, top: 0, right: 100, bottom: 100 }),
            node(1, |n| {
                n.editable = true;
                n.bounds = A11yBounds { left: 0, top: 0, right: 100, bottom: 10 };
            }),
            node(2, |n| {
                n.editable = true;
                n.password = true;
                n.bounds = A11yBounds { left: 0, top: 90, right: 100, bottom: 100 };
            }),
            node(3, |n| {
                n.editable = true;
                n.shown = true;
                n.visible = false;
                n.bounds = A11yBounds { left: 0, top: 80, right: 80, bottom: 90 };
            }),
            node(4, |n| {
                n.clickable = true;
                n.description = Some("Send a gift".into());
            }),
            node(5, |n| {
                n.clickable = true;
                n.description = Some("Send".into());
            }),
        ],
        own_windows: vec![],
        truncated: false,
    };
    assert_eq!(message_box(&tree).map(|n| n.index), Some(3), "the bottom-most, shown under the card, not the password");
    assert_eq!(send_button(&tree).map(|n| n.index), Some(5), "exactly Send, not Send a gift");
}

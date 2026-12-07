use super::*;
use std::sync::Mutex;

/// The platform and the UI thread's queue are global: one test at a time.
static SERIAL: Mutex<()> = Mutex::new(());

fn node(index: u32, parent: Option<u32>, depth: u32) -> A11yNode {
    A11yNode { index, parent, depth, enabled: true, visible: true, ..Default::default() }
}

fn bounds(left: i32, top: i32, right: i32, bottom: i32) -> A11yBounds {
    A11yBounds { left, top, right, bottom }
}

fn window(id: i32, layer: i32, kind: A11yWindowKind, package: &str, own: bool) -> A11yWindow {
    A11yWindow {
        id,
        kind,
        layer,
        package_name: Some(package.into()),
        title: None,
        bounds: bounds(0, 0, 1080, 2400),
        focused: false,
        active: false,
        own,
        readable: true,
    }
}

/// A chat: a root, its list with two rows, the message box and Send; the voice card covers the
/// bottom of the screen.
fn chat() -> A11yTree {
    let mut list = node(1, Some(0), 1);
    list.scrollable = true;
    list.bounds = bounds(0, 200, 1080, 1800);
    let mut row = node(2, Some(1), 2);
    row.text = Some("hello".into());
    let mut row2 = node(3, Some(1), 2);
    row2.text = Some("there".into());
    let mut input = node(4, Some(0), 1);
    input.editable = true;
    input.visible = false;
    input.bounds = bounds(0, 2000, 900, 2100);
    let mut send = node(5, Some(0), 1);
    send.clickable = true;
    send.description = Some("Send".into());
    send.view_id = Some("com.example.chat:id/send".into());
    send.visible = false;
    send.bounds = bounds(900, 2000, 1080, 2100);
    let mut icon = node(6, Some(5), 2);
    icon.bounds = bounds(950, 2010, 1030, 2090);
    let mut password = node(7, Some(0), 1);
    password.password = true;
    password.text = Some("hunter2".into());
    password.bounds = bounds(0, 100, 10, 110);
    let mut root = node(0, None, 0);
    root.bounds = bounds(0, 0, 1080, 2400);
    A11yTree {
        id: 9,
        window_id: 3,
        package_name: "com.example.chat".into(),
        nodes: vec![root, list, row, row2, input, send, icon, password],
        own_windows: vec![bounds(0, 1900, 1080, 2400)],
        truncated: false,
    }
}

#[test]
fn a_node_under_the_apps_own_window_counts_as_shown() {
    let mut tree = chat();
    tree.mark_shown();
    assert!(tree.nodes[4].shown, "the message box under the card");
    assert!(!tree.nodes[4].visible);
    // Under someone else's window (no own window over it): not shown.
    let mut tree = chat();
    tree.own_windows = vec![bounds(0, 0, 1080, 150)];
    tree.mark_shown();
    assert!(!tree.nodes[4].shown);
    assert!(tree.nodes[2].shown, "visible is shown");
    // A node with no area is never shown, whatever covers the screen.
    let mut empty = node(0, None, 0);
    empty.visible = false;
    assert!(!shown(&empty, &[bounds(0, 0, 1080, 2400)]));
}

#[test]
fn a_password_fields_text_never_survives_a_read() {
    let mut tree = chat();
    tree.mark_shown();
    assert_eq!(tree.nodes[7].text, None);
}

#[test]
fn tree_helpers() {
    let tree = chat();
    assert_eq!(tree.children(1).map(|n| n.index).collect::<Vec<_>>(), [2, 3]);
    assert_eq!(tree.subtree(1).iter().map(|n| n.index).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(tree.subtree(5).iter().map(|n| n.index).collect::<Vec<_>>(), [5, 6]);
    assert_eq!(tree.subtree(0).len(), 8);
    assert!(tree.subtree(99).is_empty());
    assert_eq!(tree.largest_scrollable().map(|n| n.index), Some(1));
    assert_eq!(tree.by_view_id("send").map(|n| n.index), Some(5));
    assert_eq!(tree.by_view_id("com.example.chat:id/send").map(|n| n.index), Some(5));
    assert_eq!(tree.pressable(6).map(|n| n.index), Some(5), "the icon's clickable parent");
    assert_eq!(tree.pressable(2).map(|n| n.index), None);
}

#[test]
fn the_top_app_window_skips_the_apps_own_and_system_windows() {
    let windows = vec![
        window(1, 1, A11yWindowKind::Application, "com.example.chat", false),
        window(2, 5, A11yWindowKind::Application, "dev.twinui.driver", true),
        window(3, 9, A11yWindowKind::System, "com.android.systemui", false),
        window(4, 3, A11yWindowKind::InputMethod, "com.google.android.inputmethod", false),
    ];
    assert_eq!(top_app_window(&windows, true).map(|w| w.id), Some(1));
    assert_eq!(top_app_window(&windows, false).map(|w| w.id), Some(2));
}

#[test]
fn a_scroll_drag_moves_a_third_of_the_list_and_holds() {
    let list = bounds(0, 200, 1080, 1800);
    let A11yGesture::Drag { from_x, from_y, to_x, to_y, duration_ms, hold_ms } = scroll_drag(list, true) else { panic!() };
    assert_eq!((from_x, to_x), (540.0, 540.0));
    assert_eq!((from_y, to_y), (520.0, 1048.0), "toward the start: the finger moves down");
    assert_eq!((duration_ms, hold_ms), (450, 150));
    let A11yGesture::Drag { from_y, to_y, .. } = scroll_drag(list, false) else { panic!() };
    assert_eq!((from_y, to_y), (1048.0, 520.0));
}

#[test]
fn bounds_intersect_only_with_area() {
    let a = bounds(0, 0, 10, 10);
    assert!(a.intersects(&bounds(5, 5, 15, 15)));
    assert!(!a.intersects(&bounds(10, 0, 20, 10)), "touching edges share no area");
    assert!(!a.intersects(&bounds(5, 5, 5, 15)), "an empty one");
}

/// Records what reached the platform; answers gestures from another thread, after returning, as
/// Android's callback does.
#[derive(Default)]
struct Fake {
    connected: Mutex<bool>,
    dynamic: Mutex<bool>,
    readable: Mutex<Vec<String>>,
    performed: Mutex<Vec<(u64, u32, A11yAction)>>,
    gestures: Mutex<Vec<A11yGesture>>,
    cancel_gestures: Mutex<bool>,
    /// What the next screenshots answer, in order (an image of window 3 when empty).
    shots: Mutex<Vec<A11yShot>>,
    /// When each screenshot reached the platform.
    shot_times: Mutex<Vec<std::time::Instant>>,
}

fn shot(window_id: i32) -> A11yShot {
    A11yShot::Image {
        shot: A11yScreenshot {
            window_id,
            package_name: "com.example.chat".into(),
            bytes: vec![0xff, 0xd8, 0xff],
            format: A11yImageFormat::Jpeg { quality: 85 },
            width: 720,
            height: 1600,
            bounds: bounds(0, 0, 1080, 2400),
            from_display: false,
        },
    }
}

impl AccessibilityPlatform for Fake {
    fn connected(&self) -> bool {
        *self.connected.lock().unwrap()
    }
    fn open_settings(&self) -> bool {
        true
    }
    fn declared_packages(&self) -> Vec<String> {
        vec!["com.example.chat".into(), "com.example.mail".into()]
    }
    fn dynamic(&self) -> bool {
        *self.dynamic.lock().unwrap()
    }
    fn set_readable(&self, packages: Vec<String>) {
        *self.readable.lock().unwrap() = packages;
    }
    fn windows(&self) -> Vec<A11yWindow> {
        vec![
            window(3, 1, A11yWindowKind::Application, "com.example.chat", false),
            window(8, 4, A11yWindowKind::Application, "dev.twinui.driver", true),
        ]
    }
    fn tree(&self, window_id: i32) -> A11yRead {
        if window_id == 3 { A11yRead::Tree { tree: chat() } } else { A11yRead::Error { error: A11yError::Gone } }
    }
    fn refresh(&self, tree: u64, node: u32) -> A11yRead {
        match chat().nodes.into_iter().nth(node as usize) {
            Some(n) if tree == 9 => A11yRead::Node { node: n },
            _ => A11yRead::Error { error: A11yError::Gone },
        }
    }
    fn perform(&self, tree: u64, node: u32, action: A11yAction) -> Option<A11yError> {
        self.performed.lock().unwrap().push((tree, node, action));
        if tree == 9 { None } else { Some(A11yError::Gone) }
    }
    fn gesture(&self, id: u64, gesture: A11yGesture) {
        self.gestures.lock().unwrap().push(gesture);
        let completed = !*self.cancel_gestures.lock().unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(5));
            accessibility_gesture_finished(id, completed);
        });
    }
    fn global_action(&self, action: A11yGlobalAction) -> bool {
        action == A11yGlobalAction::Back
    }
    fn device_state(&self) -> A11yDeviceState {
        A11yDeviceState { screen_on: true, locked: true }
    }
    fn change_count(&self) -> u64 {
        4
    }
    fn screenshot(&self, id: u64, window_id: i32, max_long_edge: u32, _format: A11yImageFormat) {
        self.shot_times.lock().unwrap().push(std::time::Instant::now());
        let next = {
            let mut shots = self.shots.lock().unwrap();
            if shots.is_empty() { None } else { Some(shots.remove(0)) }
        };
        let answer = next.unwrap_or_else(|| if window_id == 3 && max_long_edge == 1600 { shot(3) } else { A11yShot::Error { error: A11yError::Gone } });
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(5));
            accessibility_screenshot_finished(id, answer);
        });
    }
}

fn install() -> Arc<Fake> {
    let fake = Arc::new(Fake::default());
    install_accessibility_platform(fake.clone());
    *READABLE.lock().unwrap() = None;
    fake
}

#[test]
fn off_until_the_user_turns_it_on() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let fake = install();
    assert!(!enabled());
    assert_eq!(top_tree(), Err(A11yError::NotEnabled));
    assert_eq!(perform(9, 4, A11yAction::Click), Err(A11yError::NotEnabled));
    assert!(!global_action(A11yGlobalAction::Back));
    assert!(fake.performed.lock().unwrap().is_empty());
    // The screen and the lock need no service.
    assert_eq!(device_state(), A11yDeviceState { screen_on: true, locked: true });
}

#[test]
fn reads_the_other_apps_window_and_acts_on_it() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let fake = install();
    *fake.connected.lock().unwrap() = true;
    assert_eq!(windows().iter().map(|w| w.id).collect::<Vec<_>>(), [8, 3], "topmost first");
    let tree = top_tree().unwrap();
    assert_eq!(tree.window_id, 3, "past the app's own window");
    assert!(tree.nodes[4].shown);
    assert_eq!(tree.nodes[7].text, None);
    perform(tree.id, 4, A11yAction::SetText { text: "test: hi".into() }).unwrap();
    perform(tree.id, 5, A11yAction::Click).unwrap();
    assert_eq!(perform(1, 5, A11yAction::Click), Err(A11yError::Gone));
    assert_eq!(
        fake.performed.lock().unwrap()[..2],
        [(9, 4, A11yAction::SetText { text: "test: hi".into() }), (9, 5, A11yAction::Click)]
    );
    let input = refresh(&tree, 4).unwrap();
    assert!(input.shown && !input.visible, "a refreshed node keeps the own-window rule");
    assert_eq!(refresh(&tree, 7).unwrap().text, None);
    assert_eq!(super::tree(4), Err(A11yError::Gone));
    assert!(global_action(A11yGlobalAction::Back));
    assert_eq!(change_count(), 4);
}

#[test]
fn the_readable_apps_never_go_past_the_declared_ones() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let fake = install();
    assert_eq!(readable_packages(), ["com.example.chat", "com.example.mail"]);
    set_readable(vec!["com.example.mail".into(), "com.other.bank".into()]);
    assert_eq!(*fake.readable.lock().unwrap(), ["com.example.mail"]);
    assert_eq!(readable_packages(), ["com.example.mail"]);
    assert!(!dynamic());
}

#[test]
fn dynamic_readable_apps_are_the_apps_chosen() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let fake = install();
    *fake.dynamic.lock().unwrap() = true;
    assert!(dynamic());
    // Before the app chooses: the declared ones.
    assert_eq!(readable_packages(), ["com.example.chat", "com.example.mail"]);
    // Past the declared ones, without repeats or blanks.
    set_readable(vec!["com.example.mail".into(), "com.android.settings".into(), "com.android.settings".into(), " ".into()]);
    assert_eq!(*fake.readable.lock().unwrap(), ["com.example.mail", "com.android.settings"]);
    assert_eq!(readable_packages(), ["com.example.mail", "com.android.settings"]);
    // Removing one takes it away; none at all leaves only the app's own (the adapter's rule).
    set_readable(vec!["com.example.chat".into()]);
    assert_eq!(*fake.readable.lock().unwrap(), ["com.example.chat"]);
    set_readable(Vec::new());
    assert!(fake.readable.lock().unwrap().is_empty());
    assert!(readable_packages().is_empty());
}

#[test]
fn gestures_answer_on_the_ui_thread_after_returning() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let fake = install();
    *fake.connected.lock().unwrap() = true;
    let got = Arc::new(Mutex::new(Vec::new()));
    let seen = got.clone();
    gesture(scroll_drag(bounds(0, 0, 100, 100), true), move |r| seen.lock().unwrap().push((r, std::thread::current().id())));
    assert!(got.lock().unwrap().is_empty(), "never before gesture returns");
    std::thread::sleep(Duration::from_millis(50));
    twinui::task::settle();
    assert_eq!(*got.lock().unwrap(), [(Ok(()), std::thread::current().id())]);

    // On a worker thread, waiting: done, then cancelled.
    assert_eq!(gesture_wait(A11yGesture::Tap { x: 1.0, y: 2.0, duration_ms: 50 }, Duration::from_secs(2)), Ok(()));
    *fake.cancel_gestures.lock().unwrap() = true;
    assert_eq!(gesture_wait(A11yGesture::Tap { x: 1.0, y: 2.0, duration_ms: 50 }, Duration::from_secs(2)), Err(A11yError::Refused));
    assert_eq!(fake.gestures.lock().unwrap().len(), 3);

    // Off: answered at once with the reason, still never before returning.
    *fake.connected.lock().unwrap() = false;
    let seen = got.clone();
    gesture(A11yGesture::Tap { x: 0.0, y: 0.0, duration_ms: 50 }, move |r| seen.lock().unwrap().push((r, std::thread::current().id())));
    assert_eq!(got.lock().unwrap().len(), 1);
    twinui::task::settle();
    assert_eq!(got.lock().unwrap()[1].0, Err(A11yError::NotEnabled));
}

#[test]
fn events_wait_for_a_handler_and_come_on_the_ui_thread() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let _fake = install();
    static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
    // Bound at boot and pressed before the app said who hears of it.
    accessibility_connected(true);
    accessibility_button_pressed();
    twinui::task::settle();
    assert!(SEEN.lock().unwrap().is_empty());
    on_connected(|up| SEEN.lock().unwrap().push(format!("connected {up}")));
    on_button(|| SEEN.lock().unwrap().push("button".into()));
    assert!(SEEN.lock().unwrap().is_empty(), "never before the handler is set");
    std::thread::spawn(|| {
        accessibility_button_pressed();
        accessibility_connected(false);
    })
    .join()
    .unwrap();
    twinui::task::settle();
    assert_eq!(*SEEN.lock().unwrap(), ["connected true", "button", "button", "connected false"]);
}

#[test]
fn without_a_platform_it_answers_unavailable() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let saved = PLATFORM.write().unwrap().take();
    assert!(!enabled());
    assert_eq!(top_tree(), Err(A11yError::Unavailable));
    assert_eq!(gesture_wait(A11yGesture::Tap { x: 0.0, y: 0.0, duration_ms: 1 }, Duration::from_millis(10)), Err(A11yError::Unavailable));
    assert!(windows().is_empty());
    assert_eq!(device_state(), A11yDeviceState { screen_on: true, locked: false });
    *PLATFORM.write().unwrap() = saved;
}

#[test]
fn a_screenshot_comes_back_from_the_adapter_and_is_paced() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let fake = install();
    let wait = Duration::from_secs(2);
    let jpeg = A11yImageFormat::Jpeg { quality: 85 };
    assert_eq!(screenshot(3, 1600, jpeg, wait), Err(A11yError::NotEnabled), "off until turned on");
    *fake.connected.lock().unwrap() = true;
    let first = screenshot(3, 1600, jpeg, wait).unwrap();
    assert_eq!((first.width, first.height, first.window_id), (720, 1600, 3));
    assert_eq!(screenshot(4, 1600, jpeg, wait), Err(A11yError::Gone));
    let times = fake.shot_times.lock().unwrap().clone();
    assert_eq!(times.len(), 2, "the call while off never reached the platform");
    // Android's own 333 ms, at the platform: SCREENSHOT_INTERVAL's clock starts a little before
    // the platform is called, by more for the first call than the second on a busy machine.
    assert!(times[1] - times[0] >= Duration::from_millis(333), "Android's 333 ms between screenshots: {:?}", times[1] - times[0]);
}

#[test]
fn too_soon_is_tried_once_more_and_secure_windows_are_refused() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let fake = install();
    *fake.connected.lock().unwrap() = true;
    let wait = Duration::from_secs(2);
    let png = A11yImageFormat::Png;
    *fake.shots.lock().unwrap() = vec![A11yShot::TooSoon, shot(3)];
    assert_eq!(screenshot(3, 1600, png, wait).map(|s| s.window_id), Ok(3));
    let times = fake.shot_times.lock().unwrap().clone();
    assert!(times[1] - times[0] >= Duration::from_millis(333), "the retry waits out Android's interval");
    *fake.shots.lock().unwrap() = vec![A11yShot::TooSoon, A11yShot::TooSoon];
    assert!(matches!(screenshot(3, 1600, png, wait), Err(A11yError::Failed { .. })), "only one retry");
    *fake.shots.lock().unwrap() = vec![A11yShot::Error { error: A11yError::SecureWindow }];
    assert_eq!(screenshot(3, 1600, png, wait), Err(A11yError::SecureWindow));
    *fake.shots.lock().unwrap() = vec![A11yShot::Error { error: A11yError::NotReadable { package_name: "com.other.bank".into() } }];
    assert_eq!(screenshot(3, 1600, png, wait), Err(A11yError::NotReadable { package_name: "com.other.bank".into() }));
}

#[test]
fn a_screenshot_that_never_comes_back_times_out() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    struct Silent;
    impl AccessibilityPlatform for Silent {
        fn connected(&self) -> bool {
            true
        }
        fn open_settings(&self) -> bool {
            false
        }
        fn declared_packages(&self) -> Vec<String> {
            Vec::new()
        }
        fn dynamic(&self) -> bool {
            false
        }
        fn set_readable(&self, _: Vec<String>) {}
        fn windows(&self) -> Vec<A11yWindow> {
            Vec::new()
        }
        fn tree(&self, _: i32) -> A11yRead {
            A11yRead::Error { error: A11yError::Gone }
        }
        fn refresh(&self, _: u64, _: u32) -> A11yRead {
            A11yRead::Error { error: A11yError::Gone }
        }
        fn perform(&self, _: u64, _: u32, _: A11yAction) -> Option<A11yError> {
            None
        }
        fn gesture(&self, _: u64, _: A11yGesture) {}
        fn global_action(&self, _: A11yGlobalAction) -> bool {
            false
        }
        fn device_state(&self) -> A11yDeviceState {
            A11yDeviceState::default()
        }
        fn change_count(&self) -> u64 {
            0
        }
        fn screenshot(&self, _: u64, _: i32, _: u32, _: A11yImageFormat) {}
    }
    install_accessibility_platform(Arc::new(Silent));
    let result = screenshot(3, 1600, A11yImageFormat::Png, Duration::from_millis(50));
    assert!(matches!(result, Err(A11yError::Failed { .. })), "{result:?}");
    assert!(SHOTS.lock().unwrap().is_empty(), "the waiting answer is dropped");
}

#[test]
fn a_tap_gesture_is_a_short_press() {
    assert_eq!(tap_gesture(10.0, 20.0), A11yGesture::Tap { x: 10.0, y: 20.0, duration_ms: TAP_MILLIS });
    const { assert!(TAP_MILLIS < 500, "not a long press") };
}

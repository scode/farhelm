//! Exercise the real rail, layer and download store together. File-link tests cover getting here from a click
//! in a terminal or chat. Here the fake holds the transfer at exactly the state the panel should show.

use farhelm_helm_client::fake::transfers::{FakeTransfer, FakeTransfers};
use farhelm_helm_client::{OpenOutcome, SavedDownload};
use gpui::{App, Modifiers, TestAppContext, VisualTestContext};

use super::{BUTTON, PANEL, STOP, progress};
use crate::host_text::HostText;
use crate::session_list::host_rail::tests::{label, node};
use crate::session_list::tests::{listing, open_main, painted};
use crate::test_support::{self, advance, click, focused_handle, focused_id, frame, keys, settle};
use crate::{render_count, session, ticker};

/// Seed the first sample before the store takes it, so even the screenshot scene needs no real-time wait.
/// Keep the returned request alive for as long as the row should be there.
pub(crate) fn start(
    file: &str,
    title: &str,
    received: u64,
    total: Option<u64>,
    publishing: bool,
    cx: &mut App,
) -> FakeTransfer {
    let (mut fake, transfers) = FakeTransfers::new();
    let mut pending = None;
    session::current_downloads(cx)
        .unwrap()
        .update(cx, |store, cx| {
            store
                .start(
                    HostText::from_host(file),
                    Some(HostText::from_host(title)),
                    || {
                        let request = transfers.download("s", file, false);
                        let transfer = fake.take().pop().unwrap();
                        let FakeTransfer::Download { progress, .. } = &transfer else {
                            panic!("expected a download");
                        };
                        progress.update(received, total);
                        if publishing {
                            progress.publishing();
                        }
                        pending = Some(transfer);
                        request
                    },
                    |_, _, _| {},
                    cx,
                )
                .unwrap();
        });
    pending.unwrap()
}

/// Use the real id even when two transfers have identical names. Production ids survive a window reset.
fn key(cx: &mut VisualTestContext, index: usize) -> u64 {
    cx.update(|_, cx| {
        session::current_downloads(cx).unwrap().read(cx).rows()[index]
            .id
            .0
    })
}

/// A growing file can pass its reported size. The bar must stay inside its track even for a reported
/// zero, while the byte counts always tell the user how much actually arrived.
#[test]
fn only_the_bar_is_clamped_to_the_reported_size() {
    assert_eq!(progress(300, None), ("300 B received".into(), None));
    assert_eq!(progress(0, Some(0)), ("0 B of 0 B".into(), Some(0.)));
    assert_eq!(progress(1, Some(0)), ("1 B of 0 B".into(), Some(1.)));
    assert_eq!(
        progress(1200, Some(1000)),
        ("1.2 KB of 1 KB".into(), Some(1.))
    );
    assert_eq!(
        progress(500, Some(1000)),
        ("500 B of 1 KB".into(), Some(0.5))
    );
}

/// Hidden characters could make the user cancel the wrong file. Both the row and its Cancel must name
/// the escaped file, and the session name has the same constraint.
#[gpui::test]
fn the_row_and_cancel_name_the_escaped_file(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let _request = cx.update(|_, cx| start("a\u{202e}b", "t\u{200b}x", 7, None, false, cx));
    settle(cx);
    click(cx, BUTTON);
    let id = key(cx, 0);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, &format!("download-file-{id}")), "a<U+202E>b");
    assert_eq!(
        label(&nodes, &format!("download-session-{id}")),
        "t<U+200B>x"
    );
    assert_eq!(
        label(&nodes, &format!("download-progress-{id}")),
        "7 B received"
    );
    assert_eq!(
        label(&nodes, &format!("download-cancel-{id}")),
        "Cancel download of a<U+202E>b"
    );
    assert!(
        !painted(&nodes)
            .iter()
            .any(|s| s.chars().any(farhelm_proto::text::is_presentation_unsafe))
    );
}

/// Enter on opening must do nothing. Once a file enters publication its Cancel goes, and Enter must
/// again do nothing until the user chooses another row. Tab can walk right out through Close.
#[gpui::test]
fn a_focused_cancel_disappearing_returns_focus_to_the_panel(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    let FakeTransfer::Download {
        progress, answer, ..
    } = cx.update(|_, cx| start("one", "", 0, Some(0), false, cx))
    else {
        unreachable!()
    };
    let FakeTransfer::Download { answer: other, .. } =
        cx.update(|_, cx| start("two", "", 0, None, false, cx))
    else {
        unreachable!()
    };
    settle(cx);
    let first = key(cx, 0);
    let second = key(cx, 1);
    click(cx, BUTTON);
    assert!(test_support::drawn(cx, PANEL));
    let panel = focused_handle(cx);
    keys(cx, "enter");
    assert!(!answer.abandoned());
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(STOP));
    keys(cx, "tab");
    assert_eq!(focused_id(cx), Some(format!("download-cancel-{first}")));
    progress.publishing();
    advance(cx, ticker::TICK);
    assert!(test_support::focused(cx, &panel));
    let nodes = frame(cx);
    assert!(node(&nodes, &format!("download-cancel-{first}")).is_none());
    assert_eq!(
        label(&nodes, &format!("download-saving-{first}")),
        "Saving…"
    );
    keys(cx, "enter");
    assert!(!answer.abandoned() && !other.abandoned());
    keys(cx, "tab tab");
    assert_eq!(focused_id(cx), Some(format!("download-cancel-{second}")));
    keys(cx, "enter");
    assert!(other.abandoned() && !answer.abandoned());
    assert!(test_support::focused(cx, &panel));
    keys(cx, "escape");
    assert_eq!(focused_id(cx).as_deref(), Some(BUTTON));
    keys(cx, "enter");
    assert!(test_support::drawn(cx, PANEL));
    keys(cx, "tab tab");
    assert_eq!(focused_id(cx).as_deref(), Some("downloads-close"));
    keys(cx, "tab");
    assert!(!test_support::any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("hosts-panel-toggle"));
}

/// A completion can move a button under the pointer even before the first click. Discard a click
/// meant for the finished download. Once the new order is shown, byte updates alone must leave
/// Cancel usable or a download making steady progress could keep beating the user's press.
#[gpui::test]
fn a_cancel_that_moved_under_the_pointer_waits_until_shown(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let FakeTransfer::Download { answer: first, .. } =
        cx.update(|_, cx| start("one", "session", 0, Some(100), false, cx))
    else {
        unreachable!()
    };
    let FakeTransfer::Download {
        progress, answer, ..
    } = cx.update(|_, cx| start("two", "session", 0, Some(100), false, cx))
    else {
        unreachable!()
    };
    settle(cx);
    let one = format!("download-cancel-{}", key(cx, 0));
    let second = key(cx, 1);
    let two = format!("download-cancel-{second}");
    click(cx, BUTTON);
    test_support::show_next_frame(cx);
    let nodes = frame(cx);
    let at = node(&nodes, &one).unwrap().bounds.center();
    assert!(!node(&nodes, &two).unwrap().bounds.contains(&at));

    first.answer(Ok(SavedDownload {
        path: "/downloads/one".into(),
        open: OpenOutcome::NotAsked,
    }));
    settle(cx);
    let nodes = frame(cx);
    assert!(node(&nodes, &one).is_none());
    assert!(node(&nodes, &two).unwrap().bounds.contains(&at));
    // Raw clicks use the new handlers without presenting the redraw.
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
    assert!(!answer.abandoned());

    test_support::show_next_frame(cx);
    progress.update(50, Some(100));
    advance(cx, ticker::TICK);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, &format!("download-progress-{second}")),
        "50 B of 100 B"
    );
    assert!(node(&nodes, &two).unwrap().bounds.contains(&at));
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
    assert!(answer.abandoned());
}

/// With enough rows to keep the panel at its height cap, the next Cancel takes the first one's
/// place. The second press must leave that download alone.
#[gpui::test]
fn a_double_click_cancels_only_one_download(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    let _pending: Vec<_> = cx.update(|_, cx| {
        (0..16)
            .map(|_| start("file", "session", 0, None, false, cx))
            .collect()
    });
    settle(cx);
    let first = key(cx, 0);
    let second = key(cx, 1);
    click(cx, BUTTON);
    let center = |cx: &mut VisualTestContext, id| {
        node(&frame(cx), &format!("download-cancel-{id}"))
            .unwrap()
            .bounds
            .center()
    };
    let at = center(cx, first);
    test_support::show_next_frame(cx);
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
    assert_eq!(key(cx, 0), second);
    assert_eq!(center(cx, second), at);
    test_support::click_again(cx, at);
    assert_eq!(key(cx, 0), second);
    assert_eq!(label(&frame(cx), BUTTON), "Downloads (15 running)");
}

/// Three rows fit without scrolling but push the panel against the bottom of the window. If it
/// shrinks by a row, a double-click near the top of the first Cancel can reach the session below.
/// Both presses must stay in Downloads, even with a frame showing the cancellation in between.
#[gpui::test]
fn a_double_click_on_cancel_stays_in_the_short_panel(cx: &mut TestAppContext) {
    use crate::session_list::tests::{preferences_state, selected, session};
    use farhelm_proto::ui_channel::Preferences;
    use gpui::{point, px, size};

    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
    let prefs = preferences_state(Preferences {
        sidebar_width: Some(520),
        visit_history: vec!["a".into()],
        ..Preferences::default()
    });
    let (_fake, cx) = open_main(cx, vec![listing(&names, &names.map(session)), prefs]);
    cx.simulate_resize(size(px(960.), px(560.)));
    let _pending = cx.update(|_, cx| {
        ["one", "two", "three"].map(|file| start(file, "session", 0, Some(100), false, cx))
    });
    settle(cx);
    let first = key(cx, 0);
    let second = key(cx, 1);
    click(cx, BUTTON);
    let nodes = frame(cx);
    let cancel = node(&nodes, &format!("download-cancel-{first}"))
        .unwrap()
        .bounds;
    assert_eq!(selected(cx).as_deref(), Some("a"));
    // Stay near the top edge but avoid the gaps between session rows on either platform.
    let at = (1..=8)
        .map(|dy| point(cancel.center().x, cancel.top() + px(dy as f32)))
        .find(|at| {
            names[1..].iter().any(|name| {
                node(&nodes, &format!("session-row-{name}"))
                    .is_some_and(|row| row.bounds.contains(at))
            })
        })
        .expect("first Cancel overlaps an unopened session");
    test_support::show_next_frame(cx);
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
    assert_eq!(key(cx, 0), second);
    test_support::click_again(cx, at);
    assert!(test_support::drawn(cx, PANEL));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert_eq!(key(cx, 0), second);
}

/// A row in publication has no control to Tab to. The list itself must take the scroll keys so the
/// keyboard user can still inspect the last file and get back to the first.
#[gpui::test]
fn a_keyboard_user_can_scroll_past_rows_without_buttons(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    let _pending: Vec<_> = cx.update(|_, cx| {
        (0..16)
            .map(|_| start("file", "session", 0, None, true, cx))
            .collect()
    });
    settle(cx);
    let last = format!("download-row-{}", key(cx, 15));
    click(cx, BUTTON);
    let last_bottom = |cx: &mut VisualTestContext| node(&frame(cx), &last).unwrap().bounds.bottom();
    let bottom = test_support::bounds(cx, STOP).bottom();
    assert!(last_bottom(cx) > bottom);
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(STOP));
    assert_eq!(label(&frame(cx), STOP), "Downloads list");
    keys(cx, "end");
    assert!(last_bottom(cx) <= bottom);
    keys(cx, "pageup");
    assert!(last_bottom(cx) > bottom);
}

/// A press on macOS can leave focus on an unrelated control. Escape must preserve that choice even
/// though the toggle itself goes away. When the toggle held focus the fallback is the window's home.
/// A press elsewhere decides for itself where focus goes.
#[gpui::test]
fn the_last_row_leaves_the_panel_and_its_anchor_until_close(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let home = focused_handle(cx);
    for (focuses, outside) in [(true, false), (false, false), (true, true)] {
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
        click(cx, "host-rail-all");
        assert_eq!(focused_id(cx).as_deref(), Some("host-rail-all"));
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(focuses, cx));
        let FakeTransfer::Download { answer, .. } =
            cx.update(|_, cx| start("file", "", 1, Some(1), false, cx))
        else {
            unreachable!()
        };
        settle(cx);
        click(cx, BUTTON);
        assert!(test_support::drawn(cx, PANEL));
        let panel = focused_handle(cx);
        keys(cx, "tab tab");
        assert_eq!(
            focused_id(cx),
            Some(format!("download-cancel-{}", key(cx, 0)))
        );
        answer.answer(Ok(SavedDownload {
            path: "/downloads/file".into(),
            open: OpenOutcome::NotAsked,
        }));
        settle(cx);
        assert!(test_support::focused(cx, &panel));
        let nodes = frame(cx);
        assert_eq!(label(&nodes, BUTTON), "Downloads (0 running)");
        assert_eq!(label(&nodes, "downloads-empty"), "No active downloads");
        if outside {
            click(cx, "host-rail-all");
        } else {
            keys(cx, "escape");
        }
        assert!(!test_support::any_open(cx));
        assert!(!test_support::drawn(cx, BUTTON));
        if focuses && !outside {
            assert!(test_support::focused(cx, &home));
        } else {
            assert_eq!(focused_id(cx).as_deref(), Some("host-rail-all"));
        }
    }
}

/// A transfer can run for a long time while the panel is closed. Prove that real progress reached
/// the store without invalidating the session list, including under the new store after a reset.
#[gpui::test]
fn progress_with_the_panel_closed_does_not_redraw_the_rail(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    for reset in [false, true] {
        if reset {
            fake.break_channel();
            cx.run_until_parked();
            fake.connect(vec![listing(&[], &[])]);
            settle(cx);
        }
        assert!(!test_support::drawn(cx, BUTTON));
        let FakeTransfer::Download {
            progress, answer, ..
        } = cx.update(|_, cx| start("file", "", 0, None, false, cx))
        else {
            unreachable!()
        };
        settle(cx);
        assert!(test_support::drawn(cx, BUTTON));
        click(cx, BUTTON);
        keys(cx, "escape");
        assert!(!test_support::any_open(cx));
        assert!(!answer.abandoned());
        cx.update(|_, cx| render_count::reset(cx));
        progress.update(123, None);
        advance(cx, ticker::TICK);
        cx.update(|_, cx| {
            assert_eq!(
                session::current_downloads(cx).unwrap().read(cx).rows()[0].received,
                123
            );
            assert_eq!(render_count::count("session-list", cx), 0);
        });
    }
}

//! Exercise the real rail, layer and download store together. File-link tests cover getting here from a click
//! in a terminal or chat. Here the fake holds the transfer at exactly the state the panel should show.

use std::rc::Rc;

use farhelm_helm_client::fake::transfers::{FakeTransfer, FakeTransfers};
use farhelm_helm_client::{OpenOutcome, SavedDownload};
use gpui::{App, Modifiers, TestAppContext, VisualTestContext};

use super::{BUTTON, PANEL, STOP, progress};
use crate::host_text::HostText;
use crate::notices::{DownloadEnd, EndedDownload, Opening};
use crate::session_list::host_rail::tests::{hover_help, label, node};
use crate::session_list::tests::{listing, open_main, painted, texts_within, within};
use crate::store::downloads::waiting;
use crate::test_support::{self, advance, click, focused_handle, focused_id, frame, keys, settle};
use crate::{render_count, session, theme, ticker};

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
    assert_eq!(
        label(&frame(cx), BUTTON),
        "Downloads (15 running, 0 saved, 0 failed)"
    );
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
        assert_eq!(
            label(&nodes, BUTTON),
            "Downloads (0 running, 0 saved, 0 failed)"
        );
        assert_eq!(label(&nodes, "downloads-empty"), "No downloads");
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

// ---- Results that wait for the user --------------------------------------------------------------------------------

/// Hold the names constant. Only the occurrence id can distinguish a late result from an earlier one.
fn keep(end: DownloadEnd, cx: &mut App) -> u64 {
    let result = Rc::new(EndedDownload::new(
        HostText::from_host("report.pdf"),
        Some(HostText::from_host("Build")),
        end,
    ));
    let id = result.key();
    waiting(cx)
        .unwrap()
        .update(cx, |results, cx| results.keep(result, cx));
    id
}

/// The same pair the golden draws. The first file made it into Downloads under a new name even
/// though it didn't open. The second didn't get saved at all.
pub(crate) fn saved_and_failed(cx: &mut App) -> [u64; 2] {
    [
        keep(
            DownloadEnd::Saved {
                path: HostText::from_host("/Downloads/report (1).pdf"),
                opening: Some(Opening::Refused(HostText::from_host(
                    "No application available",
                ))),
            },
            cx,
        ),
        keep(
            DownloadEnd::Failed(HostText::from_host("No space left")),
            cx,
        ),
    ]
}

/// Read the full collection including anything the scroll viewport clips.
fn pending(cx: &mut VisualTestContext) -> Vec<u64> {
    cx.update(|_, cx| {
        waiting(cx)
            .unwrap()
            .read(cx)
            .rows()
            .iter()
            .map(|row| row.key())
            .collect()
    })
}

/// Nothing else need change when a result starts waiting. Count renders before inspecting the
/// frame so a redraw forced by the test can't mask a missing notification (R-NY4Y2).
#[gpui::test]
fn waiting_results_redraw_the_button_and_open_list(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let _request = cx.update(|_, cx| start("one", "", 0, None, false, cx));
    settle(cx);
    click(cx, BUTTON);
    assert!(test_support::drawn(cx, PANEL));
    assert!(pending(cx).is_empty());
    settle(cx);
    let ids = cx.update(|_, cx| {
        render_count::reset(cx);
        saved_and_failed(cx)
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        for view in [BUTTON, PANEL] {
            assert!(render_count::count(view, cx) > 0, "{view} didn't redraw");
        }
    });
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, BUTTON),
        "Downloads (1 running, 1 saved, 1 failed)"
    );
    for id in ids {
        assert!(node(&nodes, &format!("download-result-{id}")).is_some());
    }
}

/// Moving the last failure to a banner takes the scroll stop away even though no running download
/// changed. Recover to the panel so that an unintentional Enter can't close the list.
#[gpui::test]
fn the_last_waiting_failure_leaving_returns_focus_to_the_panel(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let id = cx.update(|_, cx| {
        keep(
            DownloadEnd::Failed(HostText::from_host("No space left")),
            cx,
        )
    });
    settle(cx);
    click(cx, BUTTON);
    assert!(test_support::drawn(cx, PANEL));
    let panel = focused_handle(cx);
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(STOP));
    cx.update(|_, cx| {
        waiting(cx)
            .unwrap()
            .update(cx, |rows, cx| rows.seen(&[id].into(), cx));
    });
    settle(cx);
    assert_eq!(label(&frame(cx), "downloads-empty"), "No downloads");
    assert!(test_support::focused(cx, &panel));
}

/// A list left open when switching apps can draw a result without showing it. Only a later
/// visit in an active window counts. The agent build supplies that activity through the ticker.
#[gpui::test]
fn results_drawn_in_an_inactive_window_wait(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let _request = cx.update(|_, cx| start("one", "", 0, None, false, cx));
    settle(cx);
    for agent in [false, true] {
        click(cx, BUTTON);
        assert!(test_support::drawn(cx, PANEL));
        cx.deactivate_window();
        assert!(!cx.update(|window, cx| ticker::is_active(window, cx)));
        let ids = cx.update(|_, cx| saved_and_failed(cx));
        settle(cx);
        assert!(node(&frame(cx), &format!("download-result-{}", ids[0])).is_some());
        click(cx, "downloads-close");
        assert!(!test_support::any_open(cx));
        assert_eq!(pending(cx), ids);
        if agent {
            cx.update(|_, cx| ticker::set_active_override(Some(true), cx));
        } else {
            cx.update(|window, _| window.activate_window());
        }
        settle(cx);
        assert!(cx.update(|window, cx| ticker::is_active(window, cx)));
        click(cx, BUTTON);
        assert!(test_support::drawn(cx, PANEL));
        click(cx, "downloads-close");
        assert!(pending(cx).is_empty());
    }
}

/// The dialog takes the keyboard while the panel underneath it keeps drawing. Close the panel
/// before the first uncovered frame reaches the screen. Both results should still wait.
#[gpui::test]
fn results_drawn_under_a_dialog_wait(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let _request = cx.update(|_, cx| start("one", "", 0, None, false, cx));
    settle(cx);
    click(cx, BUTTON);
    assert!(test_support::drawn(cx, PANEL));
    let start = test_support::handle(cx);
    let (dialog, _, _) = test_support::open_dialog(cx, vec![("answer", start.clone())], &start);
    assert!(test_support::focused(cx, &start));
    let ids = cx.update(|_, cx| saved_and_failed(cx));
    settle(cx);
    assert!(node(&frame(cx), &format!("download-result-{}", ids[0])).is_some());
    assert!(test_support::is_open(cx, dialog));
    test_support::show_next_frame(cx);
    cx.update(|window, cx| crate::layers::close(dialog, window, cx));
    settle(cx);
    assert!(test_support::drawn(cx, PANEL));
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(!test_support::any_open(cx));
    assert_eq!(pending(cx), ids);
}

/// The rail must call attention to a failed save, even beside running downloads and even in a narrow rail.
/// An error opening a saved file doesn't count. The list names the numbered path and marks only the failed save.
#[gpui::test]
fn only_failed_saves_have_a_badge_and_red_edge(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let (_requests, [saved, failed]) = cx.update(|_, cx| {
        (
            [
                start("one", "", 0, None, false, cx),
                start("two", "", 0, None, false, cx),
            ],
            saved_and_failed(cx),
        )
    });
    settle(cx);
    for expanded in [false, true] {
        if expanded {
            click(cx, crate::session_list::host_rail::TOGGLE_ID);
        }
        let nodes = frame(cx);
        let words = "Downloads (2 running, 1 saved, 1 failed)";
        assert_eq!(label(&nodes, BUTTON), words);
        assert!(hover_help(cx, BUTTON).unwrap().contains(words));
        let texts = texts_within(&nodes, BUTTON);
        assert_eq!(texts.iter().any(|t| t.text.as_ref() == "2"), expanded);
        let badge = if expanded { "1 failed" } else { "1" };
        assert!(texts.iter().any(|t| t.text.as_ref() == badge));
        let badge = node(&nodes, "downloads-failed").unwrap().bounds;
        cx.update(|window, cx| {
            assert!(
                test_support::painted_boxes(window)
                    .iter()
                    .any(|paint| paint.fill
                        == Some(theme::color(theme::palette(cx).danger_bg).into())
                        && paint.bounds == badge.scale(window.scale_factor()))
            );
        });
    }
    click(cx, BUTTON);
    let nodes = frame(cx);
    for (id, red, words) in [
        (
            saved,
            false,
            "Saved report.pdf from Build to /Downloads/report (1).pdf · not opened: No application available",
        ),
        (
            failed,
            true,
            "Downloading report.pdf from Build failed: No space left",
        ),
    ] {
        let row = format!("download-result-{id}");
        assert!(
            within(&nodes, &row)
                .iter()
                .any(|n| test_support::spoken(n) == Some(words))
        );
        let bounds = node(&nodes, &row).unwrap().bounds;
        cx.update(|window, cx| {
            let scaled = bounds.scale(window.scale_factor());
            let edge = test_support::painted_boxes(window).iter().any(|paint| {
                paint.fill == Some(theme::color(theme::palette(cx).danger_strong).into())
                    && paint.bounds.origin == scaled.origin
                    && paint.bounds.size.height == scaled.size.height
            });
            assert_eq!(edge, red, "{words}");
        });
    }
}

/// Fit several pages of identical results into the same window on either platform. Only the
/// occurrence ids distinguish rows at the different scroll positions.
fn many_results(cx: &mut VisualTestContext) -> Vec<u64> {
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    let ids: Vec<_> = cx.update(|_, cx| {
        (0..64)
            .map(|_| {
                keep(
                    DownloadEnd::Failed(HostText::from_host("No space left")),
                    cx,
                )
            })
            .collect()
    });
    settle(cx);
    click(cx, BUTTON);
    ids
}

/// Approval cards can obscure part of the list without taking focus. Only the result actually
/// behind the card should wait for the next opening.
#[gpui::test]
fn a_card_over_one_result_does_not_hide_its_neighbor(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let [first, second] = cx.update(|_, cx| saved_and_failed(cx));
    settle(cx);
    click(cx, BUTTON);
    // Place the card after layout but before the panel's first presentation.
    let nodes = frame(cx);
    let at = node(&nodes, &format!("download-result-{second}"))
        .unwrap()
        .bounds
        .center();
    let _card = crate::layers_tests::install_card(cx, Rc::new(move |_| Some(at)));
    let nodes = frame(cx);
    let card = test_support::bounds(cx, "card");
    let viewport = test_support::bounds(cx, STOP);
    for (id, covered) in [(first, false), (second, true)] {
        let bounds = node(&nodes, &format!("download-result-{id}"))
            .unwrap()
            .bounds;
        assert_eq!(bounds.intersect(&viewport), bounds);
        assert_eq!(card.intersects(&bounds), covered);
    }
    keys(cx, "escape");
    assert!(!test_support::any_open(cx));
    assert_eq!(pending(cx), [second]);
}

/// A card can arrive after GPUI draws for a key but before it presents anything. Only the
/// replacement frame counts, including the neighbor that actually was in view on that frame.
#[gpui::test]
fn a_card_arriving_before_presentation_keeps_the_covered_result(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let position = Rc::new(std::cell::Cell::new(None));
    let place = position.clone();
    let _card = crate::layers_tests::install_card(cx, Rc::new(move |_| place.get()));
    let [first, second] = cx.update(|_, cx| saved_and_failed(cx));
    settle(cx);
    click(cx, BUTTON);
    let row = |cx: &mut VisualTestContext, id| {
        node(&frame(cx), &format!("download-result-{id}"))
            .unwrap()
            .bounds
    };
    let at = row(cx, second).center();
    assert!(!test_support::drawn(cx, "card"));
    cx.update(|window, cx| {
        position.set(Some(at));
        window.refresh();
        assert!(window.driver_frame_pending());
        assert!(window.simulate_next_frame(cx) > 0);
    });
    settle(cx);
    let card = test_support::bounds(cx, "card");
    assert!(!card.intersects(&row(cx, first)));
    assert!(card.intersects(&row(cx, second)));
    // The usual keys helper would give the panel a second presentation.
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(!test_support::any_open(cx));
    assert_eq!(pending(cx), [second]);
}

/// End can skip a long failure entirely and leave a few pixels of its padding on screen.
/// Only after Up exposes the last line should closing acknowledge that result.
#[test]
fn the_padding_of_a_tall_result_does_not_count_as_seeing_it() {
    use gpui::px;

    for read_end in [false, true] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
            let mut size = crate::bootstrap::MIN_WINDOW_SIZE;
            cx.simulate_resize(size);
            let (tall, last) = cx.update(|_, cx| {
                let tall = keep(
                    DownloadEnd::Failed(HostText::from_host("Permission denied. ".repeat(500))),
                    cx,
                );
                let tail: [u64; 20] = std::array::from_fn(|_| {
                    keep(
                        DownloadEnd::Failed(HostText::from_host("No space left")),
                        cx,
                    )
                });
                (tall, *tail.last().unwrap())
            });
            settle(cx);
            click(cx, BUTTON);
            let row = |cx: &mut VisualTestContext, id| {
                node(&frame(cx), &format!("download-result-{id}"))
                    .unwrap()
                    .bounds
            };
            // Size the viewport to the following rows plus three pixels. Measuring the actual
            // wrapping and window chrome keeps the test independent of the platform.
            let tail = row(cx, last).bottom() - row(cx, tall).bottom();
            let height = test_support::bounds(cx, STOP).size.height;
            assert!(tail > height);
            size.height += tail + px(3.) - height;
            cx.simulate_resize(size);
            settle(cx);
            keys(cx, "tab");
            assert_eq!(focused_id(cx).as_deref(), Some(STOP));
            let viewport = test_support::bounds(cx, STOP);
            let before = row(cx, tall);
            assert!(
                before.size.height > viewport.size.height && before.bottom() > viewport.bottom()
            );
            keys(cx, "end");
            let visible = row(cx, tall).intersect(&viewport).size.height;
            assert!(
                visible > px(0.) && visible <= px(super::ENTRY_PADDING_Y),
                "{visible:?}"
            );
            if read_end {
                keys(cx, "up");
                let visible = row(cx, tall).intersect(&viewport).size.height;
                assert!(visible >= px(super::ENTRY_PADDING_Y + super::LINE_HEIGHT));
            }
            keys(cx, "escape");
            assert_eq!(pending(cx).contains(&tall), !read_end);
        });
    }
}

/// A row can fit the viewport but still never fit between keyboard stops. Down must count
/// reaching its end even when it scrolls the first few pixels off the top at the same time.
#[test]
fn down_can_reach_a_result_almost_as_tall_as_the_viewport() {
    use gpui::px;

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
        let mut size = crate::bootstrap::MIN_WINDOW_SIZE;
        cx.simulate_resize(size);
        let id = cx.update(|_, cx| {
            keep(
                DownloadEnd::Failed(HostText::from_host("No space left")),
                cx,
            );
            let id = keep(
                DownloadEnd::Failed(HostText::from_host("Permission denied. ".repeat(130))),
                cx,
            );
            saved_and_failed(cx);
            id
        });
        settle(cx);
        click(cx, BUTTON);
        let row = |cx: &mut VisualTestContext| {
            node(&frame(cx), &format!("download-result-{id}"))
                .unwrap()
                .bounds
        };
        let height = test_support::bounds(cx, STOP).size.height;
        assert!(row(cx).size.height > height);
        size.height += row(cx).size.height + px(1.) - height;
        cx.simulate_resize(size);
        settle(cx);
        keys(cx, "tab");
        assert_eq!(focused_id(cx).as_deref(), Some(STOP));
        let viewport = test_support::bounds(cx, STOP);
        assert!(row(cx).size.height <= viewport.size.height);
        assert!(row(cx).bottom() > viewport.bottom());
        for _ in 0..4 {
            keys(cx, "down");
            if row(cx).bottom() <= viewport.bottom() {
                break;
            }
        }
        let after = row(cx);
        assert!(after.top() < viewport.top() && after.bottom() <= viewport.bottom());
        keys(cx, "escape");
        assert!(!pending(cx).contains(&id));
    });
}

/// End jumps to the last page. Closing must acknowledge both pages the user saw, leaving those in
/// the middle. Merely drawing the offscreen rows, or checking just the last frame, would lose results.
#[gpui::test]
fn closing_clears_only_results_brought_into_view(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let ids = many_results(cx);
    let viewport = test_support::bounds(cx, STOP);
    let row = |cx: &mut VisualTestContext, index: usize| {
        node(&frame(cx), &format!("download-result-{}", ids[index]))
            .unwrap()
            .bounds
    };
    assert!(viewport.contains(&row(cx, 0).center()));
    assert!(row(cx, 32).top() > viewport.bottom());
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(STOP));
    keys(cx, "end");
    assert!(viewport.contains(&row(cx, 63).center()));
    assert!(row(cx, 32).bottom() < viewport.top());
    keys(cx, "escape");
    let left = pending(cx);
    assert!(!left.contains(&ids[0]) && !left.contains(&ids[63]));
    assert!(left.contains(&ids[32]));
    assert!(test_support::drawn(cx, BUTTON));
}

/// GPUI can draw the last page to dispatch Home, then present only the first page. Even the
/// callback for the skipped draw runs (R-TS3VJ). Closing must leave the last result waiting.
#[gpui::test]
fn a_page_skipped_between_frames_waits(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let ids = many_results(cx);
    let viewport = test_support::bounds(cx, STOP);
    let last = format!("download-result-{}", ids.last().unwrap());
    assert!(node(&frame(cx), &last).unwrap().bounds.top() > viewport.bottom());
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(STOP));
    keys(cx, "end");
    assert!(viewport.contains(&node(&frame(cx), &last).unwrap().bounds.center()));
    // The usual helpers settle the redraw before running the callbacks. Run them in the
    // key's own update to exercise the opposite order used by the platform frame request.
    cx.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                native_key: None,
                keystroke: gpui::Keystroke::parse("home").unwrap(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        window.simulate_next_frame(cx);
    });
    settle(cx);
    assert!(node(&frame(cx), &last).unwrap().bounds.top() > viewport.bottom());
    keys(cx, "escape");
    let left = pending(cx);
    assert!(!left.contains(&ids[0]));
    assert!(left.contains(ids.last().unwrap()));
}

/// A response can arrive between presentation and the user's press of Close. Identical wording doesn't
/// make the new result one the user saw.
#[gpui::test]
fn a_result_arriving_after_the_last_frame_waits_for_next_time(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let save = |cx: &mut App| {
        keep(
            DownloadEnd::Saved {
                path: HostText::from_host("/Downloads/report.pdf"),
                opening: None,
            },
            cx,
        )
    };
    let first = cx.update(|_, cx| save(cx));
    settle(cx);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, BUTTON),
        "Downloads (0 running, 1 saved, 0 failed)"
    );
    assert!(texts_within(&nodes, BUTTON).is_empty());
    click(cx, BUTTON);
    assert!(node(&frame(cx), &format!("download-result-{first}")).is_some());
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, "downloads-close");
    let late = cx.update(|window, cx| {
        let late = save(cx);
        test_support::click_before_redraw(at, window, cx);
        late
    });
    settle(cx);
    assert!(!test_support::any_open(cx));
    assert_eq!(pending(cx), [late]);
    click(cx, BUTTON);
    assert!(node(&frame(cx), &format!("download-result-{late}")).is_some());
    click(cx, BUTTON);
    assert!(pending(cx).is_empty());
    assert!(!test_support::drawn(cx, BUTTON));
}

/// A reconnect closes the list without the user's consent. The same results must still be available
/// when the new UI session opens the list, until the user leaves it.
#[gpui::test]
fn a_reset_keeps_even_presented_results(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, vec![listing(&[], &[])]);
    let ids = cx.update(|_, cx| saved_and_failed(cx));
    settle(cx);
    click(cx, BUTTON);
    assert!(test_support::drawn(cx, PANEL));
    test_support::show_next_frame(cx);
    fake.break_channel();
    cx.run_until_parked();
    fake.connect(vec![listing(&[], &[])]);
    settle(cx);
    assert!(!test_support::drawn(cx, PANEL));
    assert_eq!(pending(cx), ids);
    click(cx, BUTTON);
    assert!(test_support::drawn(cx, PANEL));
    click(cx, "host-rail-all");
    assert!(!test_support::drawn(cx, PANEL));
    assert!(pending(cx).is_empty());
}

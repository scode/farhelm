//! Exercise the menu at a painted transcript hit. A right press may be the first
//! event at the label, so don't move the pointer there as part of the fixture.
//! GPUI delivers Mac Control-click as a secondary click too.

use super::*;
use crate::launcher::view_tests::with_real_text_system;
use crate::test_support::{drawn, focused_id, press, release, show_next_frame};
use gpui::{Pixels, Point};

const MENU: &str = "web-menu";
const COPY: &str = "web-menu-copy";
const LOCAL: &str = "web-menu-local";
const TUNNEL: &str = "web-menu-tunnel";
const WARNING: &str = "web-menu-warning";
const DOCS: &str = "[Docs](https://example.org/docs)";
const ADDRESS: &str = "https://example.org/docs";

impl Harness<'_> {
    /// Draw the menu but leave its first presentation to the caller. Even the
    /// opening press and release together authorize no clipboard write.
    pub(super) fn right_press_label(&mut self, at: Point<Pixels>) {
        let writes = self.web_writes();
        self.cx
            .simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        self.cx
            .simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        settle(self.cx);
        assert!(drawn(self.cx, MENU));
        assert_eq!(focused_id(self.cx).as_deref(), Some(COPY));
        assert_eq!(self.web_writes(), writes);
        assert_eq!(self.cx.opened_url(), None);
        assert!(!drawn(self.cx, "prompt"));
    }

    /// A duplicate copy leaves the same bytes behind. Check the counter that
    /// tells pending file copies whether they may still write.
    pub(super) fn web_writes(&mut self) -> u64 {
        self.cx
            .update(|_, cx| crate::components::clipboard_writes(cx))
    }

    /// Check every command in order, including whether the user can see the whole row.
    fn web_commands(&mut self, expected: &[&str]) {
        let nodes = test_support::frame(self.cx);
        let commands: Vec<_> = nodes
            .iter()
            .filter(|node| node.role == Some(gpui::Role::MenuItem))
            .map(|node| {
                assert_eq!(node.bounds, node.visible_bounds);
                assert!(!node.disabled);
                test_support::spoken(node).unwrap()
            })
            .collect();
        assert_eq!(commands, expected);
    }

    /// Leave a sendable prompt under the menu so a stray Enter has an observable effect.
    fn draft_under_menu(&mut self) {
        self.choose();
        assert!(self.editor_focused());
        self.cx.simulate_input("unfinished");
        self.present();
        self.assert_web_draft();
    }

    /// Checking only the editor would miss a send followed by a prompt put back.
    fn assert_web_draft(&mut self) {
        assert!(self.editor_focused());
        assert_eq!(
            self.read(|view, cx| view.draft(cx)).as_deref(),
            Some("unfinished")
        );
        assert!(self.sent().is_empty());
    }
}

/// Copy belongs to the visible menu even if a correction above the label
/// changes its row number between pressing the command and releasing it.
#[gpui::test]
fn copy_survives_a_renumbered_label_before_repaint(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![web_reply("one".into(), false), other_reply("second", false)],
        None,
        vec![],
    ));
    h.choose();
    let on = h.link_points()[0];
    h.right_press_label(on);
    h.present();
    let copy = test_support::center(h.cx, COPY);
    let before = h.web_writes();
    h.cx.simulate_mouse_down(copy, MouseButton::Left, Modifiers::none());
    let view = h.view.clone();
    h.cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.output_now(web_reply("one\ntwo".into(), true), cx)
        });
        window.dispatch_event(
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                position: copy,
                modifiers: Modifiers::none(),
                button: MouseButton::Left,
                click_count: 1,
            }),
            cx,
        );
    });
    settle(h.cx);
    assert_eq!(h.web_writes(), before + 1);
    assert_eq!(h.clipboard_text().as_deref(), Some("https://example.org/a"));
    h.assert_no_navigation();
}

/// A user can hit Down and Enter before seeing the menu. Keep that order, wait for
/// the first presentation and open locally, without sending Enter to the draft.
#[gpui::test]
fn early_enter_opens_once(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.reply_printing(&[DOCS]);
    h.draft_under_menu();
    let on = h.link_point(0, 0);
    assert!(!drawn(h.cx, WEB_DISCLOSURE));
    let before = h.web_writes();
    h.right_press_label(on);
    h.web_commands(&["Copy link", "Open in browser"]);
    // keys() presents a frame first. Use raw input all the way through Enter.
    press(h.cx, "down", false);
    release(h.cx, "down");
    assert_eq!(focused_id(h.cx).as_deref(), Some(LOCAL));
    press(h.cx, "enter", false);
    press(h.cx, "enter", true);
    h.assert_no_navigation();
    assert!(drawn(h.cx, MENU));
    show_next_frame(h.cx);
    assert_eq!(h.cx.opened_url().as_deref(), Some(ADDRESS));
    assert!(!drawn(h.cx, MENU));
    release(h.cx, "enter");
    h.present();
    h.assert_web_draft();
    assert_eq!(h.web_writes(), before);
    assert_eq!(h.helm.commands(), []);
}

/// A repeat by itself chooses nothing. Escape before presentation cancels even
/// a fresh Enter, including when the same menu opens again at the same point.
#[gpui::test]
fn escape_cancels_early_copy(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.reply_printing(&[DOCS]);
    h.draft_under_menu();
    let on = h.link_point(0, 0);
    let before = h.web_writes();
    h.right_press_label(on);
    press(h.cx, "enter", false);
    release(h.cx, "enter");
    assert_eq!(h.web_writes(), before);
    press(h.cx, "escape", false);
    release(h.cx, "escape");
    assert!(!drawn(h.cx, MENU));
    h.assert_web_draft();
    h.right_press_label(on);
    press(h.cx, "enter", true);
    release(h.cx, "enter");
    h.present();
    assert_eq!(h.web_writes(), before);
    assert!(drawn(h.cx, MENU));
    keys(h.cx, "enter");
    assert_eq!(h.web_writes(), before + 1);
    assert_eq!(h.clipboard_text().as_deref(), Some(ADDRESS));
    h.assert_web_draft();
    h.assert_no_navigation();
}

/// A remote menu replaces hover without expanding the reply. Only the explicit
/// tunnel command can raise consent, and the dialog must return to the editor
/// even though the menu that asked for it has already gone.
#[gpui::test]
fn menu_tunnel_asks_for_consent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.disclosed_picker();
    h.choose();
    assert!(h.editor_focused());
    let compact = h.transcript_ink();
    h.right_press_label(on);
    h.present();
    h.web_commands(&[
        "Copy link",
        "Open in browser on this Mac",
        "Tunnel and open",
    ]);
    assert_eq!(h.transcript_ink(), compact);
    assert_eq!(
        h.hint(),
        Some(format!("Clicking the link in chat\n{LOOPBACK_HINT}"))
    );
    h.assert_no_navigation();
    click(h.cx, TUNNEL);
    assert!(!drawn(h.cx, MENU));
    assert!(drawn(h.cx, "prompt"));
    assert_eq!(h.helm.commands(), []);
    assert_eq!(h.cx.opened_url(), None);
    click(h.cx, "prompt-confirm");
    let (save, body) = test_support::one_command(
        &mut h.helm,
        farhelm_helm_client::Method::Put,
        "/api/preferences",
    );
    assert_eq!(body, serde_json::json!({"tunnel_consent": true}));
    let open = h.store_consent(save);
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].path, "/api/sessions/s1/tunnels/open");
    assert_eq!(open[0].body, Some(serde_json::json!({"url": PICKER_URL})));
    assert_eq!(h.cx.opened_url(), None);
    assert!(h.editor_focused());
}

/// The available commands belong to the menu that opened. A late answer can't
/// put an Open command under a Down key intended for a copy-only menu.
#[gpui::test]
fn pending_locality_keeps_only_copy(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    let on = h.reply_printing(&[PICKER])[0];
    assert_eq!(h.helm.commands(), []);
    h.right_press_label(on);
    h.web_commands(&["Copy link"]);
    press(h.cx, "down", false);
    release(h.cx, "down");
    h.answer_tunnel_read(true);
    h.present();
    h.web_commands(&["Copy link"]);
    keys(h.cx, "enter");
    assert_eq!(h.clipboard_text().as_deref(), Some(PICKER_URL));
    h.assert_no_navigation();
    h.right_press_label(on);
    h.present();
    h.web_commands(&[
        "Copy link",
        "Open in browser on this Mac",
        "Tunnel and open",
    ]);
    click(h.cx, LOCAL);
    assert_eq!(h.cx.opened_url().as_deref(), Some(PICKER_URL));
    assert_eq!(h.helm.commands(), []);
    assert!(!drawn(h.cx, "prompt"));
}

/// A press on a command before disclosure isn't authorized by presenting it
/// during the click. Use a misleading label to require the warning as well.
#[gpui::test]
fn only_a_new_press_on_a_shown_command_opens(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.reply_printing(&["[https://example.net](https://example.org/docs)"])[0];
    h.right_press_label(on);
    assert!(drawn(h.cx, "terminal-link-disclosure-warning"));
    h.assert_displayed_url(ADDRESS);
    let at = test_support::center(h.cx, LOCAL);
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    show_next_frame(h.cx);
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.assert_no_navigation();
    assert!(drawn(h.cx, MENU));
    click(h.cx, LOCAL);
    assert_eq!(h.cx.opened_url().as_deref(), Some(ADDRESS));
}

/// Output moves a short transcript up. Keep the menu where it opened while
/// the link moves, and consume a click on the label at its new position.
#[test]
fn menu_stays_at_opening_point() {
    for width in [960., 420.] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.cx.simulate_resize(gpui::size(px(width), px(960.)));
            h.pane_width(width.min(PANE.0));
            h.reply_printing(&[DOCS]);
            h.choose();
            assert!(h.editor_focused());
            let on = h.link_point(0, 0);
            let compact = h.transcript_ink();
            h.disclose_web_label(on, ADDRESS);
            assert_eq!(h.transcript_ink(), compact);
            h.right_press_label(on);
            h.present();
            assert_eq!(h.transcript_ink(), compact);
            assert_eq!(h.link_point(0, 0), on);
            let bounds = test_support::bounds(h.cx, MENU);
            assert!((bounds.top() - on.y).abs() < px(1.));
            assert!(bounds.left() >= px(0.) && bounds.right() <= px(width));
            h.send(web_reply("\nnew output".into(), false));
            h.present();
            let moved = h.link_point(0, 0);
            assert!(moved.y < on.y);
            assert_eq!(test_support::bounds(h.cx, MENU), bounds);
            assert!(!bounds.contains(&moved));
            h.click_at(moved);
            h.present();
            assert!(!drawn(h.cx, MENU));
            assert!(!h.transcript_ink().contains(ADDRESS));
            assert!(h.editor_focused());
            h.assert_no_navigation();
        });
    }
}

/// A user can rest on a command long enough to see its help and then choose it. The help
/// beside a menu points at it with a notch that touches the border, which must not count as
/// cover. A long address makes the menu almost as wide as the window, which leaves the help
/// nowhere to go but over the menu, so there it must stay hidden. Either mistake refuses
/// the click, and Enter would never work since nothing puts the help away.
#[test]
fn command_help_never_covers_the_menu() {
    for long in [true, false] {
        for keyboard in [false, true] {
            with_real_text_system(|cx| {
                let mut h = harness(cx);
                h.cx.simulate_resize(gpui::size(px(900.), px(500.)));
                h.resize(500.);
                h.pane_width(900.);
                let path = if long {
                    "a".repeat(1200)
                } else {
                    "docs".into()
                };
                let url = format!("https://example.org/{path}");
                h.reply_printing(&[&format!("[Docs]({url})")]);
                h.choose();
                let on = h.link_point(0, 0);
                h.right_press_label(on);
                h.present();
                assert!(!drawn(h.cx, WARNING), "the premise: the address fits");
                let width = test_support::bounds(h.cx, MENU).size.width;
                assert_eq!(width > px(400.), long, "the premise: {width:?}");
                if keyboard {
                    keys(h.cx, "down");
                } else {
                    let command = test_support::center(h.cx, LOCAL);
                    h.rest_on(command);
                }
                assert_eq!(h.cx.opened_url(), None);
                advance(h.cx, crate::layers::HOVER_DELAY);
                show_next_frame(h.cx);
                assert!(h.tooltip_shown(), "the premise: the help is up");
                assert_eq!(drawn(h.cx, "tooltip-card"), !long);
                // The first choice after the help must count, so use raw input with no
                // frame or movement that could clear a cover in between.
                if keyboard {
                    assert_eq!(focused_id(h.cx).as_deref(), Some(LOCAL));
                    press(h.cx, "enter", false);
                    release(h.cx, "enter");
                } else {
                    let command = test_support::center(h.cx, LOCAL);
                    h.cx.simulate_mouse_down(command, MouseButton::Left, Modifiers::none());
                    h.cx.simulate_mouse_up(command, MouseButton::Left, Modifiers::none());
                    settle(h.cx);
                }
                assert_eq!(h.cx.opened_url().as_deref(), Some(url.as_str()));
                assert!(!drawn(h.cx, MENU));
            });
        }
    }
}

/// A second press can land on another actionable link in the same anchor row or in
/// a different row. It must only dismiss, even if it could open another menu.
#[gpui::test]
fn outside_press_only_dismisses(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let printed = "https://example.com/";
    h.reply_printing(&[printed, DOCS]);
    h.send(web_reply(format!("\n{printed}"), false));
    h.present();
    let on = h.link_point(0, 1);
    let before = h.transcript_ink();
    for (row, link, button) in [
        (0, 0, MouseButton::Left),
        (1, 0, MouseButton::Left),
        (0, 1, MouseButton::Right),
    ] {
        let at = h.link_point(row, link);
        h.right_press_label(on);
        h.present();
        if button == MouseButton::Right {
            // The original point is on the edge of the menu. Move the row clear of it.
            h.send(web_reply("\nmore".into(), false));
            h.present();
        }
        let at = if button == MouseButton::Right {
            h.link_point(row, link)
        } else {
            at
        };
        assert!(!test_support::bounds(h.cx, MENU).contains(&at));
        h.cx.simulate_mouse_down(at, button, Modifiers::none());
        h.cx.simulate_mouse_up(at, button, Modifiers::none());
        h.present();
        assert!(!drawn(h.cx, MENU));
        assert!(h.transcript_ink().starts_with(&before));
        h.assert_no_navigation();
    }
}

/// Prose takes a click on the visible part of a line. Keep its menu while that
/// part remains, but never let a fully scrolled-away label authorize a command.
#[gpui::test]
fn partly_visible_prose_keeps_its_menu(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.reply_at_the_top(DOCS);
    let top = h.place(super::super::view::TRANSCRIPT_STOP_LABEL).top();
    h.scroll_link_to(f32::from(top) + 2.);
    let at = h.link_point(0, 0);
    h.right_press_label(at);
    h.present();
    click(h.cx, COPY);
    assert_eq!(h.clipboard_text().as_deref(), Some(ADDRESS));
    h.right_press_label(at);
    h.present();
    h.cx.simulate_event(wheel_at(at - gpui::point(px(12.), px(0.)), -100.));
    h.present();
    assert!(!drawn(h.cx, MENU));
    h.assert_no_navigation();
}

/// An early choice on the first reply still owns the same link when a later
/// reply changes. No intervening pointer move should be needed to restore it.
#[gpui::test]
fn a_different_reply_can_change_before_menu_activation(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![
            other_reply("first", false),
            web_reply("second".into(), false),
        ],
        None,
        vec![],
    ));
    let on = h.link_point(0, 0);
    h.right_press_label(on);
    press(h.cx, "enter", false);
    release(h.cx, "enter");
    h.view.update(h.cx, |view, cx| {
        view.output_now(web_reply("edited".into(), true), cx)
    });
    h.present();
    assert_eq!(h.clipboard_text().as_deref(), Some("https://example.org/a"));
    assert!(!drawn(h.cx, MENU));
    h.assert_no_navigation();
}

/// Losing the anchor at paint is too late for a withdrawn answer. Even the
/// first draw after delivery must have no menu to supply a spoken address.
#[gpui::test]
fn withdrawal_retires_the_menu_before_redraw(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.reply_printing(&[DOCS])[0];
    h.right_press_label(on);
    h.present();
    let layer =
        h.cx.update(|window, cx| crate::layers::top_layer(window, cx))
            .unwrap();
    h.view.update(h.cx, |view, cx| {
        view.output_now(web_reply(String::new(), true), cx)
    });
    assert!(
        !h.cx
            .update(|window, cx| crate::layers::is_open(layer, window, cx))
    );
    h.present();
    assert!(!drawn(h.cx, MENU));
    h.assert_no_navigation();
}

/// A menu can disappear without the user noticing. A replacement with the same
/// label must cancel a pending Open and keep the next Enter out of the editor.
/// A later deliberate press must still be able to send the draft.
#[gpui::test]
fn lost_menu_protects_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.reply_printing(&[DOCS]);
    h.draft_under_menu();
    let on = h.link_point(0, 0);
    h.right_press_label(on);
    press(h.cx, "down", false);
    release(h.cx, "down");
    assert_eq!(focused_id(h.cx).as_deref(), Some(LOCAL));
    press(h.cx, "enter", false);
    release(h.cx, "enter");
    h.send(web_reply(
        "serving [Docs](https://example.org/new)".into(),
        true,
    ));
    h.present();
    assert!(!drawn(h.cx, MENU));
    assert_eq!(h.link_point(0, 0), on);
    h.assert_web_draft();
    keys(h.cx, "enter");
    h.assert_web_draft();
    h.assert_no_navigation();
    advance(h.cx, Duration::from_millis(501));
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("unfinished")]);
}

/// Pressing a command and releasing it under a different host name would
/// borrow another disclosure, even for a URL that didn't change.
#[gpui::test]
fn changed_tunnel_hint_cancels_menu_press(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.disclosed_picker();
    h.right_press_label(on);
    h.present();
    assert_eq!(
        h.hint(),
        Some(format!("Clicking the link in chat\n{LOOPBACK_HINT}"))
    );
    let at = test_support::center(h.cx, TUNNEL);
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    let view = h.view.clone();
    h.cx.update(|_, cx| {
        let tunnels = view.read(cx).tunnels().clone();
        tunnels.update(cx, |tunnels, cx| tunnels.refresh(cx));
    });
    settle(h.cx);
    h.answer_tunnel_read_naming(true, "other-box");
    h.present();
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.assert_no_navigation();
}

/// Exercise Mac Control-click as a modified primary event too. Its release
/// on Copy must leave the command alone, and even an explicit Copy link
/// must preserve the selection for the next ordinary copy.
#[gpui::test]
fn control_click_keeps_the_selection(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach(snapshot(
        vec![web_reply(format!("{DOCS}\nnext"), false)],
        None,
        vec![],
    ));
    h.choose();
    let on = h.link_point(0, 0);
    let to = h.row_bounds("next").center();
    let before = drag_rows(&mut h, on, to);
    assert_eq!(h.clipboard_text().as_deref(), Some("Docs\nnext"));
    let control = Modifiers {
        control: true,
        ..Modifiers::none()
    };
    h.cx.simulate_mouse_down(on, MouseButton::Left, control);
    h.present();
    let copy = test_support::center(h.cx, COPY);
    h.cx.simulate_mouse_up(copy, MouseButton::Left, control);
    settle(h.cx);
    assert!(drawn(h.cx, MENU));
    assert_eq!(h.web_writes(), before);
    assert!(!h.transcript_ink().contains(ADDRESS));
    h.assert_no_navigation();
    click(h.cx, COPY);
    assert_eq!(h.clipboard_text().as_deref(), Some(ADDRESS));
    h.copy_key();
    assert_eq!(h.clipboard_text().as_deref(), Some("Docs\nnext"));
}

/// Force the copy-only layout even at the menu's widest setting. A query
/// and fragment at the very end catch a copy of a truncated address.
fn oversized_url() -> String {
    format!("https://example.org/{}?q=one#two", "x".repeat(4000))
}

/// An explicit copy can still take the whole address when only a warning
/// fits. It wins over a file read started before the menu appeared.
#[test]
fn warned_copy_supersedes_file_copy() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.cx.simulate_resize(gpui::size(px(520.), px(400.)));
        h.resize(400.);
        h.pane_width(520.);
        let answer = h.start_a_copy();
        let url = oversized_url();
        let raw = url.replacen("example.org", "EXAMPLE.ORG:443", 1);
        h.send(web_reply(format!("\n[Read]({raw})"), false));
        h.present();
        let on = h.link_point(1, 0);
        let before = h.web_writes();
        h.right_press_label(on);
        h.cx.simulate_accessibility_activation();
        h.present();
        h.web_commands(&["Copy link"]);
        assert!(drawn(h.cx, WARNING));
        let tree = test_support::accessibility_tree(h.cx);
        let warning = &tree
            .iter()
            .find(|node| node["element_id"] == WARNING)
            .unwrap()["aria"];
        assert!(warning["value"].as_str().unwrap().contains("full address"));
        assert!(warning["description"].as_str().unwrap().contains(&url));
        assert_eq!(h.file_status().as_deref(), Some("Copying…"));
        keys(h.cx, "enter");
        assert_eq!(h.web_writes(), before + 1);
        assert_eq!(h.clipboard_text().as_deref(), Some(url.as_str()));
        answer.answer(Ok(b"file".to_vec()));
        settle(h.cx);
        h.present();
        assert_eq!(
            h.file_status().as_deref(),
            Some("Copy skipped: a newer copy was started")
        );
        assert_eq!(h.web_writes(), before + 1);
        assert_eq!(h.clipboard_text().as_deref(), Some(url.as_str()));
        h.assert_no_navigation();
    });
}

/// The warning itself is required even if the command still holds focus.
/// Cover it with a real approval card before the first frame goes up.
#[test]
fn covered_warning_cancels_early_copy() {
    with_real_text_system(|cx| {
        let mut h = harness_with(cx, vec![crate::approvals::region_tests::waiting(&[])]);
        h.cx.simulate_resize(gpui::size(px(520.), px(400.)));
        h.resize(400.);
        h.pane_width(520.);
        h.cx.update(crate::approvals::region::install);
        let on = h.reply_at_the_top(&format!("[Read]({})", oversized_url()));
        let before = h.web_writes();
        h.right_press_label(on);
        let warning = test_support::bounds(h.cx, WARNING);
        press(h.cx, "enter", false);
        release(h.cx, "enter");
        assert_eq!(h.web_writes(), before);
        h.approvals(&["cover-fixture"], &[]);
        h.present();
        assert!(warning.intersects(&test_support::bounds(h.cx, "approval-region")));
        assert_eq!(h.web_writes(), before);
        h.approvals(&[], &["cover-fixture"]);
        h.present();
        assert_eq!(h.web_writes(), before);
        h.assert_no_navigation();
    });
}

/// GPUI records just the last URL it opened. Use the helm's ordered request
/// list to distinguish one activation from two, with consent already saved.
#[gpui::test]
fn early_tunnel_with_held_enter_sends_one_request(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let on = h.disclosed_picker();
    h.right_press_label(on);
    for _ in 0..2 {
        press(h.cx, "down", false);
        release(h.cx, "down");
    }
    assert_eq!(focused_id(h.cx).as_deref(), Some(TUNNEL));
    press(h.cx, "enter", false);
    press(h.cx, "enter", true);
    release(h.cx, "enter");
    h.assert_no_navigation();
    show_next_frame(h.cx);
    let (_, body) = test_support::one_command(
        &mut h.helm,
        farhelm_helm_client::Method::Post,
        "/api/sessions/s1/tunnels/open",
    );
    assert_eq!(body, serde_json::json!({"url": PICKER_URL}));
    h.present();
    h.assert_no_navigation();
}

/// Locality alone never authorizes a tunnel. The Linux app and a local Mac
/// session don't offer it, nor does a remote service on port zero.
#[gpui::test]
fn loopback_without_a_tunnel_offers_only_local_open(cx: &mut TestAppContext) {
    use farhelm_input_mapping::Platform;
    for (platform, remote, label) in [
        (Platform::Linux, false, PICKER),
        (Platform::Mac, false, PICKER),
        (Platform::Mac, true, "[Read](http://localhost:0/example/)"),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.on(platform);
        let on = h.reply_printing(&[label])[0];
        h.rest_on(on);
        if platform == Platform::Mac {
            h.answer_tunnel_read(remote);
        }
        h.right_press_label(on);
        h.present();
        let local = if remote {
            "Open in browser on this Mac"
        } else {
            "Open in browser"
        };
        h.web_commands(&["Copy link", local]);
        h.assert_no_navigation();
        app.quit();
    }
}

/// A menu belongs to the surface that opened it. The same session's other
/// tabs can't keep a pending clipboard write alive after the chat disappears.
#[gpui::test]
fn hiding_the_surface_cancels_early_copy(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.reply_printing(&[DOCS])[0];
    let before = h.web_writes();
    h.right_press_label(on);
    press(h.cx, "enter", false);
    release(h.cx, "enter");
    assert_eq!(h.web_writes(), before);
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, DirectAgentView::tab_hidden));
    h.show(false);
    h.present();
    assert!(!drawn(h.cx, MENU));
    assert_eq!(h.web_writes(), before);
    h.assert_no_navigation();
}

/// A small window can leave room for the label but not for the warning
/// and Copy together. A clipped command must never be offered.
#[test]
fn no_command_when_even_the_warning_cannot_fit() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.pane_width(520.);
        h.reply_at_the_top(&format!("[Read]({})", oversized_url()));
        // Keep the pane's height. The fixture scrolls to the first row, so the
        // visible strip at the top still contains the hit after the resize.
        h.cx.simulate_resize(gpui::size(px(520.), px(80.)));
        h.present();
        let on = h.link_point(0, 0);
        assert!(on.y < px(80.));
        h.rest_on(on);
        assert!(h.points_at(0));
        let before = h.web_writes();
        h.cx.simulate_mouse_down(on, MouseButton::Right, Modifiers::none());
        h.cx.simulate_mouse_up(on, MouseButton::Right, Modifiers::none());
        h.present();
        assert!(!drawn(h.cx, MENU));
        assert!(!drawn(h.cx, COPY));
        assert_eq!(h.web_writes(), before);
        h.assert_no_navigation();
    });
}

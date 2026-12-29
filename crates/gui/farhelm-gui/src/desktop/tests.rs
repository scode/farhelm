//! Tests of the desktop module: the Mac menu bar's description and its commands, the main window's close quitting the
//! app, the main window's frame, the macOS title band and the Open-Source Notices window.
//!
//! They run on GPUI's fake platform, under Linux too: the menu bar is installed with `mac` set, which records the menus
//! exactly as macOS would receive them. What only a real macOS window shows (the bar itself, AppKit's handling of the
//! window list, a real quit) is checked on the test Mac, recorded in the parity file.

use std::cell::Cell;
use std::rc::Rc;

use farhelm_input_mapping::Platform;
use gpui::{Action as _, Keystroke, OsAction, OwnedMenuItem, TestAppContext, div};

use super::{
    FrameFacts, FrameHost, FrameRect, Observed, Placement, follow_frame, menu, restore_frame,
    title_band, when_closed,
};
use crate::actions::{
    CopyTerminalSelection, DIRECT_AGENT_CONTEXT, DeleteSession, HideApp, HideOtherApps,
    MinimizeWindow, OpenSettings, OpenSourceNotices, Paste, PasteViaFileUpload, Quit,
    SelectAllInTerminal, ShowAllApps, TERMINAL_CONTEXT, TERMINAL_KEYS, TEXT_INPUT_CONTEXT,
    ToggleFullScreen, ZoomWindow,
};
use crate::test_support;

/// One item as the platform received it: a separator, or an item's name, its action's name and its OS action.
#[derive(Debug, PartialEq)]
enum Item {
    Separator,
    Action(String, &'static str, Option<&'static str>),
}

/// An OS action by name, for comparing and printing (GPUI's type has neither `Debug` nor a name of its own).
fn os_name(os: Option<OsAction>) -> Option<&'static str> {
    os.map(|os| match os {
        OsAction::Cut => "cut",
        OsAction::Copy => "copy",
        OsAction::Paste => "paste",
        OsAction::SelectAll => "select all",
        OsAction::Undo => "undo",
        OsAction::Redo => "redo",
    })
}

/// The menus the fake platform recorded, as `(title, items)`.
fn installed_menus(cx: &mut TestAppContext) -> Vec<(String, Vec<Item>)> {
    let Some(menus) = cx.update(|cx| cx.get_menus()) else {
        panic!("the fake platform keeps the menus it was given");
    };
    menus
        .into_iter()
        .map(|menu| {
            let items = menu
                .items
                .into_iter()
                .map(|item| match item {
                    OwnedMenuItem::Separator => Item::Separator,
                    OwnedMenuItem::Action {
                        name,
                        action,
                        os_action,
                        ..
                    } => Item::Action(name, action.name(), os_name(os_action)),
                    _ => panic!("a submenu or system menu, which the description never makes"),
                })
                .collect();
            (menu.name.to_string(), items)
        })
        .collect()
}

/// An expected item: its name, its action and its OS action.
fn item(name: &str, action: &'static str, os: Option<OsAction>) -> Item {
    Item::Action(name.to_string(), action, os_name(os))
}

/// Cmd+W must stay the open session's Delete and never become Close Window (R-X3S14, R-W8J6F). Settings must
/// dispatch the main window's action. Restoring a close item, or binding Cmd+W to anything but Delete, would let
/// Cmd+W close the only window, which quits the app. Check the whole bar in order, each item's action, no Close,
/// and every binding of Cmd+W in the app's keymap (Kit's and Farhelm's, as at startup) runs Delete.
///
/// The Edit items' actions are pinned too, because they decide what each item reaches and which chord it shows. Undo,
/// Redo and Cut dispatch the text field's own actions, which a focused field binds in its own key context. Copy, Paste
/// and Select All dispatch the terminal's, so they reach a focused terminal as well as a field, and Paste via File
/// Upload (R-Q3Z6C) dispatches the terminal's own action, which no field handles. Beside an item GPUI
/// shows the first binding of its action that has no context (or matches Zed's default editor context), and failing
/// that the first binding of all. The terminal's chords are bound in the terminal's context, so they show only as that
/// fallback: a context-free binding of one of these actions would win over them. So each of the four must have exactly
/// one Mac chord, its row of the terminal's key table (Cmd+C, Cmd+V, Shift+Cmd+V, Cmd+A), and no binding outside the
/// terminal's context; otherwise the menu could show a chord that does something else, or none. The one exception is
/// Paste via File Upload's binding on a direct agent's surface, which may exist only on the terminal's own chord, so
/// whichever binding the menu shows, it shows the same chord. The Mac chords are checked from the table rather than
/// the keymap, since this test does not run on a Mac.
#[gpui::test]
fn the_mac_menu_is_the_old_apps_with_no_close_window(cx: &mut TestAppContext) {
    test_support::install(cx);
    cx.update(|cx| menu::install(cx, true));
    let edit = |name: &str, action: &'static str, os| item(name, action, Some(os));
    assert_eq!(
        installed_menus(cx),
        [
            (
                "Window".to_string(),
                vec![
                    item("Settings…", OpenSettings.name(), None),
                    Item::Separator,
                    item("Toggle Full Screen", ToggleFullScreen.name(), None),
                    Item::Separator,
                    item("Hide Farhelm", HideApp.name(), None),
                    item("Hide Others", HideOtherApps.name(), None),
                    item("Show All", ShowAllApps.name(), None),
                    item("Zoom", ZoomWindow.name(), None),
                    item("Minimize", MinimizeWindow.name(), None),
                    Item::Separator,
                    item("Open-Source Notices", OpenSourceNotices.name(), None),
                    Item::Separator,
                    item("Quit Farhelm", Quit.name(), None),
                ],
            ),
            (
                "Edit".to_string(),
                vec![
                    edit("Undo", "input::Undo", OsAction::Undo),
                    edit("Redo", "input::Redo", OsAction::Redo),
                    Item::Separator,
                    edit("Cut", "input::Cut", OsAction::Cut),
                    edit("Copy", CopyTerminalSelection.name(), OsAction::Copy),
                    edit("Paste", Paste.name(), OsAction::Paste),
                    item("Paste via File Upload", PasteViaFileUpload.name(), None),
                    Item::Separator,
                    edit(
                        "Select All",
                        SelectAllInTerminal.name(),
                        OsAction::SelectAll
                    ),
                ],
            ),
        ]
    );
    let menus = installed_menus(cx);
    let cmd_w = match Keystroke::parse("cmd-w") {
        Ok(keystroke) => keystroke,
        Err(error) => panic!("cmd-w does not parse: {error}"),
    };
    let edit_actions: Vec<&'static str> = menus[1]
        .1
        .iter()
        .filter_map(|found| match found {
            Item::Action(_, action, _) => Some(*action),
            Item::Separator => None,
        })
        .collect();
    cx.update(|cx| {
        let keymap = cx.key_bindings();
        let keymap = keymap.borrow();
        let mut cmd_w_bindings = 0;
        for binding in keymap.bindings() {
            let keys = binding.keystrokes();
            if keys.len() == 1 && keys[0].inner() == &cmd_w {
                cmd_w_bindings += 1;
                assert_eq!(
                    binding.action().name(),
                    DeleteSession.name(),
                    "Cmd+W must reach the open session's Delete, not another action"
                );
            }
        }
        // Cmd+W is bound only on macOS (Linux's Delete chord is Ctrl+Shift+Backspace); there the loop must have seen
        // it, or it proved nothing. On Linux the Mac chord table's own test covers the chords the menu shows.
        if cfg!(target_os = "macos") {
            assert!(cmd_w_bindings > 0, "the premise: Delete is bound to Cmd+W");
        }
        let terminals = [
            (CopyTerminalSelection.name(), "cmd-c"),
            (Paste.name(), "cmd-v"),
            (PasteViaFileUpload.name(), "cmd-shift-v"),
            (SelectAllInTerminal.name(), "cmd-a"),
        ];
        for (action, shown) in terminals {
            let mac: Vec<&str> = TERMINAL_KEYS
                .iter()
                .filter_map(|key| Some((key.chord(Platform::Mac)?, key.bind?)))
                .filter(|(chord, bind)| bind(chord).action().name() == action)
                .map(|(chord, _)| chord)
                .collect();
            assert_eq!(mac, [shown], "the Edit item for {action} shows {shown}");
            let terminal_chords: Vec<_> = keymap
                .bindings()
                .filter(|binding| binding.action().name() == action)
                .filter(|binding| {
                    binding.predicate().map(|predicate| predicate.to_string())
                        == Some(TERMINAL_CONTEXT.to_string())
                })
                .map(|binding| binding.keystrokes().to_vec())
                .collect();
            for binding in keymap.bindings() {
                if binding.action().name() != action {
                    continue;
                }
                let context = binding.predicate().map(|predicate| predicate.to_string());
                // A direct agent's surface takes Paste via file upload on the terminal's own chord (R-MV5XQ): a second
                // context, but never a second chord beside the menu item.
                if action == PasteViaFileUpload.name()
                    && context == Some(DIRECT_AGENT_CONTEXT.to_string())
                {
                    assert!(
                        terminal_chords.contains(&binding.keystrokes().to_vec()),
                        "{action} is bound on a direct agent's surface only on the terminal's chord"
                    );
                    continue;
                }
                assert_eq!(
                    context,
                    Some(TERMINAL_CONTEXT.to_string()),
                    "{action} is bound only in a focused terminal (or, on its chord, a direct agent's surface), so \
                     no other chord shows beside it"
                );
            }
        }
        let fields = edit_actions
            .iter()
            .filter(|action| !terminals.iter().any(|(terminal, _)| terminal == *action));
        for action in fields {
            assert!(
                keymap.bindings().any(|binding| {
                    binding.action().name() == *action
                        && binding
                            .predicate()
                            .is_some_and(|predicate| predicate.to_string() == TEXT_INPUT_CONTEXT)
                }),
                "a focused text field handles {action} itself, so the Edit item acts on it"
            );
        }
    });
}

/// The app and window commands except Settings have app-wide handlers. A window without the main view must
/// leave Settings disabled. The Edit items are enabled exactly where their action is handled, which is
/// what GPUI asks before macOS enables an item: in a focused text field every item but Paste via File Upload (Copy,
/// Paste and Select All included, although they dispatch the terminal's actions, since the field hands them on to its
/// own), while Paste via File Upload stays disabled there, since it uploads to a session's host and only a terminal or
/// a directly integrated agent's surface has one; and none with a control focused, where nothing could be edited or
/// copied. Asked in a real window wrapped in Kit's root, with the field focused and then a control. A focused
/// terminal's Edit items are the terminal tests' (`the_edit_menus_copy_paste_and_select_all_reach_a_focused_terminal`).
#[gpui::test]
fn the_menus_commands_are_handled_app_wide_and_the_edit_items_by_a_focused_field(
    cx: &mut TestAppContext,
) {
    use crate::components::{Button, HoverHelp, Role, TextInput, TextInputState};
    use gpui::{InteractiveElement as _, IntoElement as _, ParentElement as _, Styled as _, px};
    let field: Rc<std::cell::RefCell<Option<TextInputState>>> = Rc::default();
    let button = Rc::new(std::cell::RefCell::new(None));
    let (kept, kept_button) = (field.clone(), button.clone());
    let cx = test_support::open(cx, move |window, cx| {
        let state = kept
            .borrow_mut()
            .get_or_insert_with(|| TextInputState::new(window, cx))
            .clone();
        let handle = kept_button
            .borrow_mut()
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone();
        div()
            .child(
                div()
                    .debug_selector(|| "field-box".into())
                    .w(px(120.))
                    .child(TextInput::new(
                        "field",
                        &state,
                        "Filter",
                        HoverHelp::tooltip("A test field"),
                    )),
            )
            .child(
                Button::new(
                    "control",
                    "Control",
                    HoverHelp::tooltip("A control"),
                    Role::Button,
                )
                .focus(&handle),
            )
            .into_any_element()
    });
    let available = |cx: &mut gpui::VisualTestContext| -> Vec<(String, bool)> {
        menu::menus()
            .into_iter()
            .flat_map(|menu| {
                menu.items
                    .into_iter()
                    .filter_map(move |item| match item {
                        gpui::MenuItem::Action { name, action, .. } => {
                            Some((format!("{} > {name}", menu.name), action))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .map(|(name, action)| {
                // The app's question, not the window's: it counts the app-wide handlers too, as macOS's does. Asked
                // from the app rather than inside the window's own update, which it enters itself.
                let on = cx.cx.update(|cx| cx.is_action_available(action.as_ref()));
                (name, on)
            })
            .collect()
    };
    test_support::click(cx, "field-box");
    let Some(state) = field.borrow().clone() else {
        panic!("the field was drawn");
    };
    assert!(
        cx.update(|window, cx| state.focus_handle(cx).is_focused(window)),
        "the premise: the text field holds focus"
    );
    for (name, on) in available(cx) {
        // Paste via File Upload belongs to a terminal or a directly integrated agent's surface: a text field has no
        // host to upload to.
        let expected = name != "Edit > Paste via File Upload" && name != "Window > Settings…";
        assert_eq!(on, expected, "{name} in a focused text field");
    }
    let Some(handle) = button.borrow().clone() else {
        panic!("the control was drawn");
    };
    cx.update(|window, cx| {
        crate::focus::focus_control(&handle, &crate::focus::Mark::take(cx), window, cx)
    });
    test_support::settle(cx);
    assert!(
        cx.update(|window, _| handle.is_focused(window)),
        "the premise: the control, not the field, holds focus"
    );
    for (name, on) in available(cx) {
        let expected = !name.starts_with("Edit") && name != "Window > Settings…";
        assert_eq!(on, expected, "{name} with a control focused");
    }
}

/// The Settings menu command and its key must both open the gear's Sessions page. Neither route focuses
/// the gear, so one Escape must leave no dialog and return to the same terminal. Exercise the Mac binding
/// on Linux too, and check menu availability the same way AppKit does while the dialog holds the keyboard.
#[gpui::test]
fn settings_menu_and_key_restore_page_focus(cx: &mut TestAppContext) {
    use crate::session_list::{menu_tests::snapshot, tests::session};
    use test_support::{any_open, focused_handle, focused_id, keys, settle};

    let mut main = test_support::open_main(cx, snapshot(&[(session("a"), 1)], false));
    main.terminal_live();
    let command = main.cx.cx.update(|cx| {
        if !cfg!(target_os = "macos") {
            cx.bind_keys([crate::actions::open_settings_binding()]);
            cx.set_menus(menu::menus());
        }
        cx.get_menus()
            .expect("the Mac menus")
            .into_iter()
            .flat_map(|menu| menu.items)
            .find_map(|item| match item {
                OwnedMenuItem::Action { name, action, .. } if name == "Settings…" => Some(action),
                _ => None,
            })
            .expect("the Settings command")
    });
    let terminal = focused_handle(main.cx);
    for keyboard in [false, true] {
        assert!(test_support::focused(main.cx, &terminal));
        assert!(
            main.cx
                .cx
                .update(|cx| cx.is_action_available(command.as_ref()))
        );
        if keyboard {
            keys(main.cx, "cmd-,");
        } else {
            main.cx.cx.update(|cx| cx.dispatch_action(command.as_ref()));
            settle(main.cx);
        }
        assert_eq!(
            focused_id(main.cx).as_deref(),
            Some("settings-skip-session-confirmations")
        );
        assert!(
            !main
                .cx
                .cx
                .update(|cx| cx.is_action_available(command.as_ref()))
        );
        keys(main.cx, "cmd-, escape");
        assert!(!any_open(main.cx));
        assert!(test_support::focused(main.cx, &terminal));
        assert_eq!(main.program_input(), 0);
    }
}

/// R-W8J6F: the window's close button quits the app. On macOS GPUI would otherwise keep the
/// app running with no window, and on Linux an open second window (the Open-Source Notices window) would. So closing
/// the main window asks for one quit, and closing any other window asks for none. The quit is passed in because GPUI's
/// test platform ignores a real one.
#[gpui::test]
fn closing_the_main_window_quits_and_closing_another_does_not(cx: &mut TestAppContext) {
    test_support::install(cx);
    let (_, main) = test_support::open_view(cx, |_, _| Blank);
    let (_, mut other) = test_support::another_window(main, |_, _| Blank);
    let quits = Rc::new(Cell::new(0));
    let counted = quits.clone();
    main.update(|window, cx| {
        when_closed(
            window.window_handle(),
            move |_| counted.set(counted.get() + 1),
            cx,
        )
    });
    assert_eq!(
        main.update(|_, cx| cx.windows().len()),
        2,
        "the premise: two windows"
    );
    other.update(|window, _| window.remove_window());
    other.run_until_parked();
    assert_eq!(
        main.update(|_, cx| cx.windows().len()),
        1,
        "the other window closed"
    );
    assert_eq!(quits.get(), 0, "another window's close does not quit");
    main.update(|window, _| window.remove_window());
    main.run_until_parked();
    assert_eq!(quits.get(), 1, "the main window's close quits, once");
}

/// An empty root view for the window tests.
struct Blank;

impl gpui::Render for Blank {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        div()
    }
}

/// The window commands must act when they arrive the way a menu click or a key does: GPUI dispatches those from inside
/// the active window's own update, and a handler that updated that window directly did nothing at all (Zoom, Minimize
/// and Toggle Full Screen were dead in the real menu bar). Specified: Toggle Full Screen dispatched through the focused
/// window puts it in full screen, and again takes it out. (Full screen is the one window command GPUI's test platform
/// carries out; the others share the same path.)
#[gpui::test]
fn a_window_command_dispatched_in_the_window_acts_on_it(cx: &mut TestAppContext) {
    test_support::install(cx);
    let (_, window) = test_support::open_view(cx, |_, _| Blank);
    let fullscreen =
        |window: &mut gpui::VisualTestContext| window.update(|window, _| window.is_fullscreen());
    assert!(
        !fullscreen(window),
        "the premise: the window starts windowed"
    );
    assert!(
        window.update(|window, cx| cx.active_window() == Some(window.window_handle())),
        "the premise: it is the active window, which the command acts on"
    );
    window.dispatch_action(ToggleFullScreen);
    test_support::settle(window);
    assert!(fullscreen(window), "Toggle Full Screen entered full screen");
    window.dispatch_action(ToggleFullScreen);
    test_support::settle(window);
    assert!(!fullscreen(window), "and left it again");
}

// ---- The window's frame --------------------------------------------------------------------------------------------

/// What a frame host saw: the facts each call carried and every observation, in order.
#[derive(Default)]
struct HostLog {
    restored_with: Vec<FrameFacts>,
    observed: Vec<Observed>,
    /// How many times the host heard that the window settled.
    settled: usize,
}

/// A frame host that answers `placement` and records everything it is told.
fn recording_host(placement: Option<Placement>) -> (FrameHost, Rc<std::cell::RefCell<HostLog>>) {
    let log = Rc::new(std::cell::RefCell::new(HostLog::default()));
    let (restored, observed, settled) = (log.clone(), log.clone(), log.clone());
    let host = FrameHost {
        restore: Box::new(move |facts| {
            restored.borrow_mut().restored_with.push(facts);
            placement
        }),
        observe: Box::new(move |_, seen| observed.borrow_mut().observed.push(seen)),
        settled: Box::new(move || settled.borrow_mut().settled += 1),
    };
    (host, log)
}

/// R-PQG7D: a launch restores the saved frame, and its maximized state. The host's answer is
/// what the window opens at: its frame as GPUI bounds, maximized or not as it says, and no answer means the window's
/// own default. The host is asked once, before the window opens, with the connected displays (the test platform's one,
/// the one display) and the default size; on Linux, whose app runs only on Wayland, positions are reported untrusted.
#[gpui::test]
fn the_hosts_placement_is_where_the_window_opens(cx: &mut TestAppContext) {
    test_support::install(cx);
    let frame = FrameRect {
        x: 40,
        y: 30,
        width: 900,
        height: 650,
    };
    for maximized in [false, true] {
        let (host, log) = recording_host(Some(Placement {
            frame,
            maximized,
            display: None,
        }));
        let (bounds, _) = cx.update(|cx| restore_frame(Some(host), cx));
        let expected = gpui::Bounds {
            origin: gpui::point(gpui::px(40.), gpui::px(30.)),
            size: gpui::size(gpui::px(900.), gpui::px(650.)),
        };
        assert_eq!(
            bounds,
            Some((
                if maximized {
                    gpui::WindowBounds::Maximized(expected)
                } else {
                    gpui::WindowBounds::Windowed(expected)
                },
                None
            ))
        );
        let log = log.borrow();
        assert_eq!(log.restored_with.len(), 1, "asked once");
        let facts = &log.restored_with[0];
        let primary = cx.update(|cx| cx.primary_display().map(|display| display.bounds()));
        assert_eq!(
            facts
                .displays
                .first()
                .map(|display| (display.bounds.width, display.bounds.height)),
            primary.map(|bounds| {
                (
                    f32::from(bounds.size.width) as u32,
                    f32::from(bounds.size.height) as u32,
                )
            }),
            "the display comes first"
        );
        assert_eq!(facts.default_size, (1100, 760));
        assert_eq!(facts.positions_trusted, !cfg!(target_os = "linux"));
    }
    let (host, _) = recording_host(None);
    assert_eq!(cx.update(|cx| restore_frame(Some(host), cx)).0, None);
    assert_eq!(
        cx.update(|cx| restore_frame(None, cx)).0,
        None,
        "no host, no restore"
    );
}

/// GPUI's test window always opens on the primary screen. Check the ID passed to
/// the opener directly so two displays with identical bounds cannot hide a mix-up.
#[gpui::test]
fn restore_names_the_secondary_display_by_uuid(cx: &mut TestAppContext) {
    test_support::install(cx);
    let id = gpui::DisplayId::new(2);
    cx.simulate_display_added(id, None);
    cx.update(|cx| {
        let uuid = cx
            .displays()
            .iter()
            .find(|d| d.id() == id)
            .unwrap()
            .uuid()
            .unwrap()
            .to_string();
        let frame = FrameRect {
            x: 10,
            y: 20,
            width: 900,
            height: 700,
        };
        let (host, log) = recording_host(Some(Placement {
            frame,
            display: Some(uuid.clone()),
            maximized: false,
        }));
        let (opening, _) = super::restore_frame_with(Some(host), true, cx);
        assert_eq!(opening.unwrap().1, Some(id));
        let log = log.borrow();
        let facts = &log.restored_with[0];
        assert!(facts.positions_trusted);
        assert_eq!(facts.displays.len(), 2);
        assert_eq!(facts.displays[1].id.as_ref(), Some(&uuid));
    });
}

/// Before opening, the keeper can restore a position. Once open it needs a UUID
/// even on the primary display. The test platform cannot simulate a UUID failure.
#[test]
fn mac_positions_require_an_identified_display_only_after_opening() {
    use super::{DisplayFrame, facts_from_displays};
    let frame = FrameRect {
        x: 0,
        y: 0,
        width: 900,
        height: 700,
    };
    let screen = |n, name: &str| {
        (
            gpui::DisplayId::new(n),
            DisplayFrame {
                id: Some(name.into()),
                bounds: frame,
            },
        )
    };
    let one = screen(1, "one");
    let two = screen(2, "two");
    let mut window = Observed {
        frame,
        display: Some("two".into()),
        maximized: false,
        fullscreen: false,
    };
    for all in [vec![two.clone()], vec![two.clone(), one.clone()]] {
        let (facts, _) = facts_from_displays(all, Some(one.clone()), Some(&window), true);
        assert!(facts.positions_trusted);
        assert_eq!(facts.displays, [one.1.clone(), two.1.clone()]);
    }
    window.display = None;
    let trusted = |window| {
        facts_from_displays(vec![two.clone()], Some(one.clone()), window, true)
            .0
            .positions_trusted
    };
    assert!(trusted(None));
    assert!(!trusted(Some(&window)));
}

/// The host remembers the frame only if it hears about every change: following the main window reports its frame at
/// once (so the host starts from where the window really opened) and again on every resize, as the window's frame
/// (origin and content size) in whole logical pixels, not maximized and not fullscreen here. The host's observer
/// outlives the call that set it up: it is still called on a display notification and a later resize.
#[gpui::test]
fn following_the_window_reports_its_frame_at_once_and_on_every_change(cx: &mut TestAppContext) {
    test_support::install(cx);
    let (host, log) = recording_host(None);
    let (_, follow) = cx.update(|cx| restore_frame(Some(host), cx));
    let (_, window) = test_support::open_view(cx, |_, _| Blank);
    // The test platform opens a window the size of its display, which on macOS counts as zoomed (`super::fills`), so
    // it is made smaller first: this test is about an ordinary window.
    window.simulate_resize(gpui::size(gpui::px(1100.), gpui::px(760.)));
    test_support::settle(window);
    // From the app, not from inside the window's own update, as the bootstrap calls it once the window is open.
    let handle = window.update(|window, _| window.window_handle());
    window.cx.update(|cx| follow_frame(handle, follow, cx));
    test_support::settle(window);
    let first = log.borrow().observed.first().cloned();
    let uuid = window.update(|w, cx| {
        let uuid = w.display(cx).unwrap().uuid().unwrap().to_string();
        assert_eq!(super::observed(w, true, cx).display.as_ref(), Some(&uuid));
        assert_eq!(super::observed(w, false, cx).display, None);
        uuid
    });
    assert_eq!(
        first.as_ref().unwrap().display,
        cfg!(target_os = "macos").then_some(uuid)
    );
    let opened = window.update(|window, _| window.bounds());
    assert_eq!(
        first.map(|seen| (
            seen.frame.width,
            seen.frame.height,
            seen.maximized,
            seen.fullscreen
        )),
        Some((
            f32::from(opened.size.width).round() as u32,
            f32::from(opened.size.height).round() as u32,
            false,
            false
        )),
        "reported at once"
    );
    // Refresh interval changes use the same display notification as crossing screens,
    // without a resize that would let the bounds subscription mask a missed event.
    let before = log.borrow().observed.len();
    window.cx.simulate_display_refresh_interval_change(
        gpui::DisplayId::new(1),
        Some(std::time::Duration::from_millis(8)),
    );
    test_support::settle(window);
    assert!(log.borrow().observed.len() > before);
    window.simulate_resize(gpui::size(gpui::px(901.4), gpui::px(700.6)));
    test_support::settle(window);
    let last = log.borrow().observed.last().cloned();
    assert_eq!(
        last.map(|seen| (seen.frame.width, seen.frame.height)),
        Some((901, 701)),
        "a resize is reported, rounded to whole pixels"
    );
}

/// The host saves the frame when the window has settled, not on every report: a drag reports on every pixel, and GPUI
/// leaves the quit no time to wait on a disk. So once the window has stopped changing for [`super::SETTLE`], the host
/// hears that it settled; a change before that moves the moment later (a drag is one change), and after it nothing more
/// comes until the window changes again: it is one call, not a loop. The window's first report, when it is followed,
/// counts as a change.
#[gpui::test]
fn the_host_hears_once_that_the_window_settled_after_it_stops_changing(cx: &mut TestAppContext) {
    let settle = super::SETTLE;
    test_support::install(cx);
    let (host, log) = recording_host(None);
    let (_, follow) = cx.update(|cx| restore_frame(Some(host), cx));
    let (_, window) = test_support::open_view(cx, |_, _| Blank);
    let handle = window.update(|window, _| window.window_handle());
    window.cx.update(|cx| follow_frame(handle, follow, cx));
    test_support::settle(window);
    let settled = || log.borrow().settled;
    assert_eq!(settled(), 0, "not before the interval");
    test_support::advance(window, settle);
    assert_eq!(settled(), 1, "the opened window settles once");
    let half = settle / 2;
    window.simulate_resize(gpui::size(gpui::px(800.), gpui::px(600.)));
    test_support::advance(window, half);
    window.simulate_resize(gpui::size(gpui::px(810.), gpui::px(600.)));
    test_support::advance(window, half);
    assert_eq!(
        settled(),
        1,
        "a change before the interval is up moves the moment later"
    );
    test_support::advance(window, half);
    assert_eq!(
        settled(),
        2,
        "once still for the interval after the last change"
    );
    assert_eq!(
        log.borrow().observed.last().map(|seen| seen.frame.width),
        Some(810),
        "after the host was told the last frame"
    );
    test_support::advance(window, settle * 3);
    assert_eq!(settled(), 2, "and nothing more while it stays still");
}

/// The slack that makes a macOS window GPUI zoomed at open count as zoomed ([`super::maximized`]): GPUI's own check
/// wants the window's size to equal the display's visible area exactly, and such a window came out a point short (1024
/// by 681 on a 1024 by 682 area, on the test Mac), so it read as unzoomed and was saved so. Within two points each way
/// fills the area; three points short does not.
#[test]
fn a_window_within_two_points_of_the_visible_area_fills_it() {
    let size = |w: f32, h: f32| gpui::size(gpui::px(w), gpui::px(h));
    let area = size(1024., 682.);
    assert!(super::fills(size(1024., 681.), area));
    assert!(super::fills(size(1022., 684.), area));
    assert!(!super::fills(size(1024., 679.), area));
    assert!(!super::fills(size(760., 580.), area));
}

// ---- The title band ------------------------------------------------------------------------------------------------

/// The press decision is the band's whole gesture contract (the old `decide_press` table at reference commit
/// `24bc0580`): a primary press on empty background drags, a repeat zooms only with a paired predecessor and never
/// drags, a repeat without one does nothing at all, and presses on what the row's contents claimed, presses with
/// another button and anything in fullscreen do nothing. A wrong row here either moves the window from under a button
/// or leaves the band dead.
#[test]
fn the_press_decision_drags_zooms_or_leaves_the_press_alone() {
    use title_band::{PressAction, decide};
    // Presses with another button never reach `decide`: a row listens for the primary button only, which the scene
    // test below shows.
    for (count, paired) in [(0, false), (1, false), (1, true)] {
        assert_eq!(decide(true, count, paired, false), PressAction::Drag);
    }
    for count in [2, 3, 7] {
        assert_eq!(decide(true, count, true, false), PressAction::Zoom);
        assert_eq!(
            decide(true, count, false, false),
            PressAction::None,
            "a repeat whose partner was elsewhere starts nothing"
        );
    }
    for (count, paired) in [(1, false), (1, true), (2, true), (2, false)] {
        assert_eq!(
            decide(false, count, paired, false),
            PressAction::None,
            "a claimed press keeps its own interaction"
        );
    }
    for (count, paired) in [(1, false), (2, true)] {
        assert_eq!(decide(true, count, paired, true), PressAction::None);
    }
}

use title_band::{PressAction, Row};

/// A window with two band rows side by side (as the app bar and the session top row are), a stand-in for the page
/// outside the band below them, and the window-wide press watcher, wired through the focus coordinator's root as the
/// main view is. The app bar holds a control, a text claiming its presses and an image standing in for the wordmark,
/// with gaps between them.
struct Band {
    drops: Rc<Cell<usize>>,
    root: crate::root::Attachment,
    button: gpui::FocusHandle,
    /// Where a test hangs a menu, well below the band.
    anchor: Rc<std::cell::RefCell<Option<crate::layers::Anchor>>>,
    /// Every decision a band row made, in order.
    decided: Rc<std::cell::RefCell<Vec<(Row, PressAction)>>>,
    /// How many times the control's own click ran.
    clicks: Rc<Cell<usize>>,
}

impl gpui::Render for Band {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use crate::components::{Button, HoverHelp, Role};
        use gpui::{InteractiveElement as _, ParentElement as _, Styled as _, px};
        let row = |id: &'static str, which: Row, decided: Rc<std::cell::RefCell<Vec<_>>>| {
            title_band::band(
                div()
                    .id(id)
                    .debug_selector(move || id.into())
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(40.))
                    .px(px(40.))
                    .h(px(48.))
                    .w(px(400.)),
                which,
                move |action, _, _| decided.borrow_mut().push((which, action)),
            )
        };
        let clicks = self.clicks.clone();
        let app_bar = row("band-app-bar", Row::AppBar, self.decided.clone())
            .child(
                div()
                    .debug_selector(|| "band-wordmark".into())
                    .w(px(60.))
                    .h(px(18.)),
            )
            .child(
                Button::new(
                    "band-button",
                    "Control",
                    HoverHelp::tooltip("A control"),
                    Role::Button,
                )
                .focus(&self.button)
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            )
            .child(title_band::claims_presses(
                div()
                    .id("band-text")
                    .debug_selector(|| "band-text".into())
                    .child("text"),
            ));
        let top_row = row("band-top-row", Row::SessionTop, self.decided.clone());
        let drops = self.drops.clone();
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex().flex_row().child(app_bar).child(top_row))
            .child(
                div()
                    .id("drop-target")
                    .on_drop(move |_: &gpui::ExternalPaths, _, _| drops.set(drops.get() + 1))
                    .debug_selector(|| "outside".into())
                    .w(px(400.))
                    .h(px(200.)),
            )
            .child(test_support::anchor_element(
                "band-menu-anchor",
                &self.anchor,
                window,
                cx,
            ))
            .child(title_band::watch_presses());
        crate::root::wrap(content, &self.root, window, cx)
    }
}

/// What a band test holds on to.
struct OpenBand<'a> {
    drops: Rc<Cell<usize>>,
    cx: &'a mut gpui::VisualTestContext,
    button: gpui::FocusHandle,
    anchor: Rc<std::cell::RefCell<Option<crate::layers::Anchor>>>,
    decided: Rc<std::cell::RefCell<Vec<(Row, PressAction)>>>,
    clicks: Rc<Cell<usize>>,
}

/// Open the band scene through the shared harness.
fn open_band(cx: &mut TestAppContext) -> OpenBand<'_> {
    test_support::install(cx);
    let decided = Rc::new(std::cell::RefCell::new(Vec::new()));
    let clicks = Rc::new(Cell::new(0));
    let (recorded, counted) = (decided.clone(), clicks.clone());
    let drops = Rc::new(Cell::new(0));
    let received = drops.clone();
    let (scene, cx) = test_support::open_view(cx, move |window, cx| Band {
        drops: received,
        root: crate::root::attach(window, cx),
        button: cx.focus_handle().tab_stop(true),
        anchor: Rc::default(),
        decided: recorded,
        clicks: counted,
    });
    let (button, anchor) = cx.update(|_, cx| {
        let scene = scene.read(cx);
        (scene.button.clone(), scene.anchor.clone())
    });
    OpenBand {
        drops,
        cx,
        button,
        anchor,
        decided,
        clicks,
    }
}

/// A dialog hides page hitboxes, including the controls that would normally claim a press.
/// Only row background may still move the window, even on activation or above a split veil.
#[gpui::test]
fn a_veiled_title_band_keeps_window_gestures_and_leaves_focus_in_the_dialog(
    cx: &mut TestAppContext,
) {
    let mut band = open_band(cx);
    band.cx
        .update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let inside = test_support::handle(band.cx);
    let (id, _, _) = test_support::open_dialog(band.cx, vec![("inside", inside.clone())], &inside);
    for raised in [false, true] {
        if raised {
            band.cx
                .update(|window, cx| crate::layers::above_approval_region(id, window, cx));
        }
        test_support::settle(band.cx);
        for control in ["band-button", "band-text"] {
            assert_eq!(band.press(control, 1), None);
            let at = test_support::center(band.cx, control);
            band.cx.simulate_click(at, gpui::Modifiers::none());
        }
        assert_eq!(band.clicks.get(), 0);
        test_support::keys(band.cx, "tab");
        let mark = band.cx.update(|window, cx| {
            assert!(crate::focus::last_input_was_keyboard(window, cx));
            crate::focus::Mark::take(cx)
        });
        assert_eq!(
            band.press("band-wordmark", 1),
            Some((Row::AppBar, PressAction::Drag))
        );
        band.cx.update(|window, cx| {
            assert!(crate::focus::has_moved_on(&mark, cx));
            assert!(!crate::focus::last_input_was_keyboard(window, cx));
        });
        assert_eq!(
            band.press("band-top-row", 2),
            Some((Row::SessionTop, PressAction::None))
        );
        assert_eq!(
            band.press("band-top-row", 2),
            Some((Row::SessionTop, PressAction::Zoom))
        );
        let at = test_support::center(band.cx, "band-wordmark");
        let to = test_support::center(band.cx, "outside");
        band.decided.borrow_mut().clear();
        test_support::activation_click(band.cx, at, to);
        assert_eq!(&*band.decided.borrow(), &[(Row::AppBar, PressAction::Drag)]);
        assert!(test_support::is_open(band.cx, id));
        assert!(band.cx.update(|window, _| inside.is_focused(window)));
    }
    // A card over the split backdrop owns its press even where the title band would drag.
    let card = crate::layers_tests::install_card(
        band.cx,
        Rc::new(|_| Some(gpui::point(gpui::px(420.), gpui::px(0.)))),
    );
    let allow = test_support::center(band.cx, "card-allow");
    assert!(test_support::bounds(band.cx, "band-top-row").contains(&allow));
    test_support::click(band.cx, "card-allow");
    assert_eq!(card.answers.get(), 1);
    assert!(test_support::is_open(band.cx, id));
}

/// Moving the window must not leave a menu open over the dialog. The press lies outside the menu, so the
/// menu closes and gives focus back to the dialog, and the same press still starts the window's move
/// (R-H223C). The dialog itself stays.
#[gpui::test]
fn a_veiled_title_band_press_closes_a_menu_over_the_dialog(cx: &mut TestAppContext) {
    let mut band = open_band(cx);
    band.cx
        .update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let inside = test_support::handle(band.cx);
    let item = test_support::handle(band.cx);
    let (dialog, _, _) =
        test_support::open_dialog(band.cx, vec![("inside", inside.clone())], &inside);
    let anchor = band.anchor.borrow().clone().unwrap();
    let menu = test_support::open_menu(band.cx, anchor, vec![("item", item.clone())]);
    test_support::settle(band.cx);
    assert!(test_support::is_open(band.cx, menu));
    assert!(band.cx.update(|window, _| item.is_focused(window)));
    assert_eq!(
        band.press("band-wordmark", 1),
        Some((Row::AppBar, PressAction::Drag))
    );
    test_support::settle(band.cx);
    assert!(!test_support::is_open(band.cx, menu));
    assert!(test_support::is_open(band.cx, dialog));
    assert!(band.cx.update(|window, _| inside.is_focused(window)));
}

/// Keyboard shortcuts opts into backdrop dismissal. A Mac window gesture must leave that
/// hook untouched, and the next press on the actual backdrop must still reach it.
#[gpui::test]
fn veiled_band_presses_leave_shortcuts_open_until_a_backdrop_press(cx: &mut TestAppContext) {
    let mut band = open_band(cx);
    let id = band.cx.update(|window, cx| {
        crate::focus::set_click_focuses_controls(false, cx);
        crate::shortcuts::open_from_menu(&band.button, &crate::focus::Mark::take(cx), window, cx)
            .unwrap()
    });
    test_support::settle(band.cx);
    let focus = band.cx.update(|window, cx| window.focused(cx).unwrap());
    let title = test_support::center(band.cx, "band-wordmark");
    for button in [gpui::MouseButton::Right, gpui::MouseButton::Middle] {
        assert_eq!(band.press_at(title, button, 1), None);
        assert!(test_support::is_open(band.cx, id));
        assert!(band.cx.update(|window, _| focus.is_focused(window)));
    }
    assert_eq!(
        band.press("band-wordmark", 1),
        Some((Row::AppBar, PressAction::Drag))
    );
    assert!(test_support::is_open(band.cx, id));
    assert!(band.cx.update(|window, _| focus.is_focused(window)));
    let outside = gpui::point(gpui::px(4.), gpui::px(80.));
    assert!(!test_support::bounds(band.cx, "keyboard-shortcuts").contains(&outside));
    assert_eq!(band.press_at(outside, gpui::MouseButton::Right, 1), None);
    assert!(!test_support::is_open(band.cx, id));
}

/// A Mac window can be moved while raising it. Neither text nor a button is a drag
/// handle. On Linux the same GPUI mark must still deliver an ordinary click.
#[gpui::test]
fn activation_click_preserves_title_drags_and_linux_buttons(cx: &mut TestAppContext) {
    let band = open_band(cx);
    let cx = band.cx;
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    for selector in ["band-button", "band-text", "band-wordmark"] {
        let at = test_support::center(cx, selector);
        let to = test_support::center(cx, "outside");
        test_support::activation_click(cx, at, to);
        assert_eq!(
            band.decided.borrow().len(),
            usize::from(selector == "band-wordmark"),
            "{selector}"
        );
    }
    assert_eq!(&*band.decided.borrow(), &[(Row::AppBar, PressAction::Drag)]);
    assert_eq!(band.clicks.get(), 0);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    let at = test_support::center(cx, "band-button");
    test_support::activation_click(cx, at, at);
    assert_eq!(band.clicks.get(), 1);
}

/// AppKit keeps the release after a native move. Finder then enters with a held
/// button and no fresh press in this window. Its first drop must reach the target.
#[gpui::test]
fn activation_click_leaves_the_next_file_drop_alone(cx: &mut TestAppContext) {
    let band = open_band(cx);
    let cx = band.cx;
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let at = test_support::center(cx, "band-wordmark");
    let position = test_support::center(cx, "outside");
    cx.simulate_event(gpui::MouseDownEvent {
        position: at,
        button: gpui::MouseButton::Left,
        click_count: 1,
        modifiers: gpui::Modifiers::none(),
        first_mouse: true,
    });
    cx.simulate_mouse_move(position, gpui::MouseButton::Left, gpui::Modifiers::none());
    assert_eq!(&*band.decided.borrow(), &[(Row::AppBar, PressAction::Drag)]);
    cx.simulate_event(gpui::FileDropEvent::Entered {
        position,
        paths: gpui::ExternalPaths(vec![std::path::PathBuf::from("note.txt")].into()),
    });
    cx.simulate_event(gpui::FileDropEvent::Submit { position });
    test_support::settle(cx);
    assert_eq!(band.drops.get(), 1);
}

impl OpenBand<'_> {
    /// Press `button` at `at` as the `count`th click of a series, move the pointer a few pixels with the button held
    /// (where a drag starts), release it, and return what the band decided for that press (nothing when no row saw
    /// it, or when nothing started).
    fn press_at(
        &mut self,
        at: gpui::Point<gpui::Pixels>,
        button: gpui::MouseButton,
        count: usize,
    ) -> Option<(Row, PressAction)> {
        self.press_moving(at, button, count, true)
    }

    /// [`Self::press_at`], with the pointer moved between press and release only when `moving`.
    fn press_moving(
        &mut self,
        at: gpui::Point<gpui::Pixels>,
        button: gpui::MouseButton,
        count: usize,
        moving: bool,
    ) -> Option<(Row, PressAction)> {
        let before = self.decided.borrow().len();
        self.cx.simulate_event(gpui::MouseDownEvent {
            button,
            position: at,
            modifiers: gpui::Modifiers::none(),
            click_count: count,
            first_mouse: false,
        });
        if moving {
            self.cx.simulate_event(gpui::MouseMoveEvent {
                position: at + gpui::point(gpui::px(3.), gpui::px(2.)),
                pressed_button: Some(button),
                modifiers: gpui::Modifiers::none(),
            });
        }
        self.cx.simulate_event(gpui::MouseUpEvent {
            button,
            position: at,
            modifiers: gpui::Modifiers::none(),
            click_count: count,
        });
        test_support::settle(self.cx);
        let decided = self.decided.borrow();
        assert!(decided.len() <= before + 1, "one decision per press");
        decided.get(before).copied()
    }

    /// A primary press on the center of what was drawn under `selector`.
    fn press(&mut self, selector: &'static str, count: usize) -> Option<(Row, PressAction)> {
        let at = test_support::center(self.cx, selector);
        self.press_at(at, gpui::MouseButton::Left, count)
    }
}

/// R-N25GD: empty background is everything in the band but its controls and its text; the
/// wordmark, the gaps and the band's edges count as background. The old acceptance list (`window-chrome.spec.ts` and
/// `click-detail.test.js` at reference commit `24bc0580`): a press on the wordmark, in a gap, on the row's top and
/// bottom edge and at its far end drags; a press on a control keeps the control's own click and does not drag; a press
/// on text does neither. And a press on empty band background is still an empty-space press for the focus rules
/// (CONTRACT/keyboard-focus.md): the band leaves its default alone, so focus leaves the control that held it.
#[gpui::test]
fn presses_on_empty_band_background_drag_and_controls_and_text_keep_theirs(
    cx: &mut TestAppContext,
) {
    let mut band = open_band(cx);
    let drag = Some((Row::AppBar, PressAction::Drag));
    let bar = test_support::bounds(band.cx, "band-app-bar");
    let wordmark = test_support::bounds(band.cx, "band-wordmark");
    let gap = gpui::point(wordmark.right() + gpui::px(20.), bar.center().y);
    assert_eq!(band.press("band-wordmark", 1), drag, "the wordmark");
    assert_eq!(
        band.press_at(gap, gpui::MouseButton::Left, 1),
        drag,
        "a gap"
    );
    for (name, at) in [
        ("the top edge", gpui::point(gap.x, bar.top() + gpui::px(1.))),
        (
            "the bottom edge",
            gpui::point(gap.x, bar.bottom() - gpui::px(1.)),
        ),
        (
            "the far end",
            gpui::point(bar.right() - gpui::px(2.), bar.center().y),
        ),
    ] {
        assert_eq!(
            band.press_at(at, gpui::MouseButton::Left, 1),
            drag,
            "{name}"
        );
    }
    assert_eq!(
        band.press("band-top-row", 1),
        Some((Row::SessionTop, PressAction::Drag)),
        "the other row's empty background"
    );
    assert_eq!(
        band.press("band-button", 1),
        Some((Row::AppBar, PressAction::None))
    );
    assert_eq!(band.clicks.get(), 1, "the control kept its click");
    assert_eq!(
        band.press("band-text", 1),
        Some((Row::AppBar, PressAction::None))
    );
    assert_eq!(
        band.press("outside", 1),
        None,
        "outside the band no row acts"
    );
    band.cx.update(|window, cx| {
        crate::focus::focus_control(&band.button, &crate::focus::Mark::take(cx), window, cx)
    });
    test_support::settle(band.cx);
    assert!(
        band.cx.update(|window, _| band.button.is_focused(window)),
        "the premise: the control holds focus"
    );
    band.press_at(gap, gpui::MouseButton::Left, 1);
    assert!(
        !band.cx.update(|window, _| band.button.is_focused(window)),
        "a press on empty band background is an empty-space press: focus left the control"
    );
}

/// R-N25GD: "a single click without movement never zooms", and a click is not a drag either: the window's move starts
/// only once the pointer moves with the button held, so a plain click on empty band background decides nothing that
/// runs. Starting the move on the press itself was what kept AppKit from ever counting a double-click there (the move
/// took the release). The click still counts as the first click of a pair: a double-click made of two motionless
/// clicks zooms.
#[gpui::test]
fn a_click_without_movement_starts_nothing_and_still_pairs_for_a_zoom(cx: &mut TestAppContext) {
    let mut band = open_band(cx);
    let at = test_support::center(band.cx, "band-wordmark");
    assert_eq!(
        band.press_moving(at, gpui::MouseButton::Left, 1, false),
        None,
        "a click starts nothing"
    );
    assert_eq!(
        band.press_moving(at, gpui::MouseButton::Left, 2, false),
        Some((Row::AppBar, PressAction::Zoom)),
        "its second click zooms"
    );
}

/// A click that wobbles by a pixel with the button held is still a click, not a drag: the move starts only past a
/// small threshold, because once AppKit's window move starts it takes the release and the next press no longer counts
/// as a double-click's second click. Specified: a press moved by one pixel starts nothing, and a second click right
/// after it zooms; a press that leaves its row with its first move (at the row's bottom edge, moving down) still starts
/// the drag, since the move is watched across the whole window, not on the row.
#[gpui::test]
fn a_wobble_is_still_a_click_and_a_drag_that_leaves_the_row_still_starts(cx: &mut TestAppContext) {
    let mut band = open_band(cx);
    let at = test_support::center(band.cx, "band-wordmark");
    let before = band.decided.borrow().len();
    band.cx.simulate_event(gpui::MouseDownEvent {
        button: gpui::MouseButton::Left,
        position: at,
        modifiers: gpui::Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    band.cx.simulate_event(gpui::MouseMoveEvent {
        position: at + gpui::point(gpui::px(1.), gpui::px(0.)),
        pressed_button: Some(gpui::MouseButton::Left),
        modifiers: gpui::Modifiers::none(),
    });
    band.cx.simulate_event(gpui::MouseUpEvent {
        button: gpui::MouseButton::Left,
        position: at,
        modifiers: gpui::Modifiers::none(),
        click_count: 1,
    });
    test_support::settle(band.cx);
    assert_eq!(
        band.decided.borrow().len(),
        before,
        "a one-pixel wobble started nothing"
    );
    assert_eq!(
        band.press_moving(at, gpui::MouseButton::Left, 2, false),
        Some((Row::AppBar, PressAction::Zoom)),
        "and it still pairs for a zoom"
    );
    let bar = test_support::bounds(band.cx, "band-app-bar");
    let edge = gpui::point(at.x, bar.bottom() - gpui::px(1.));
    band.cx.simulate_event(gpui::MouseDownEvent {
        button: gpui::MouseButton::Left,
        position: edge,
        modifiers: gpui::Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    band.cx.simulate_event(gpui::MouseMoveEvent {
        position: edge + gpui::point(gpui::px(0.), gpui::px(10.)),
        pressed_button: Some(gpui::MouseButton::Left),
        modifiers: gpui::Modifiers::none(),
    });
    test_support::settle(band.cx);
    assert_eq!(
        band.decided.borrow().last().copied(),
        Some((Row::AppBar, PressAction::Drag)),
        "a drag whose first move leaves the row starts"
    );
}

/// A double-click on empty band background zooms the window, and repeating it zooms again (restoring the prior frame);
/// no repeat drags, so a triple-click cannot fling the window. A repeat counts only when the press before it was also a
/// primary press on the same row's empty background: after a press on a control or text, outside the band, with another
/// button, or on the other row, the repeat does nothing at all (the old "eligibility", `click-detail.test.js`). That
/// repeat still pairs with the next one, so two background presses in a row always zoom whatever came before them.
#[gpui::test]
fn a_double_click_zooms_only_when_both_presses_were_on_the_same_rows_background(
    cx: &mut TestAppContext,
) {
    let mut band = open_band(cx);
    let (drag, zoom, none) = (
        Some((Row::AppBar, PressAction::Drag)),
        Some((Row::AppBar, PressAction::Zoom)),
        Some((Row::AppBar, PressAction::None)),
    );
    assert_eq!(band.press("band-wordmark", 1), drag);
    assert_eq!(band.press("band-wordmark", 2), zoom);
    assert_eq!(
        band.press("band-wordmark", 3),
        zoom,
        "a triple-click zooms again, never drags"
    );

    assert_eq!(band.press("band-button", 1), none);
    assert_eq!(band.press("band-wordmark", 2), none, "after a control");
    assert_eq!(
        band.press("band-wordmark", 3),
        zoom,
        "the ineligible repeat pairs with the next"
    );

    for (name, interrupt) in [("text", "band-text"), ("outside the band", "outside")] {
        band.press("band-wordmark", 1);
        band.press(interrupt, 1);
        assert_eq!(
            band.press("band-wordmark", 2),
            none,
            "after a press on {name}"
        );
    }
    band.press("band-wordmark", 1);
    let wordmark = test_support::center(band.cx, "band-wordmark");
    band.press_at(wordmark, gpui::MouseButton::Right, 1);
    assert_eq!(
        band.press("band-wordmark", 2),
        none,
        "after a press with another button"
    );
    band.press("band-top-row", 1);
    assert_eq!(
        band.press("band-wordmark", 2),
        none,
        "after a press on the other row"
    );
}

/// The band needs the window to give it the title bar: on macOS the window opens with a transparent title bar, the
/// traffic lights at 12 by 16 points (vertically centered in the 48-point band, where the old app put them) and the
/// app owning the drag, since the band's rows do the dragging. Elsewhere the title bar options keep GPUI's defaults
/// (the Linux window's own decorations and minimum are `linux_title_bar`'s tests), and in every build inactive windows
/// still draw at full rate (decided by the maintainer on 2026-11-13), which dressing the
/// window must not undo.
#[gpui::test]
fn the_window_options_give_the_band_the_title_bar_only_on_macos(cx: &mut TestAppContext) {
    test_support::install(cx);
    let options = cx.update(|cx| crate::bootstrap::window_options(cx));
    let Some(titlebar) = options.titlebar else {
        panic!("the main window has title bar options");
    };
    assert_eq!(titlebar.appears_transparent, title_band::ON);
    assert_eq!(
        titlebar.traffic_light_position,
        title_band::ON.then_some(title_band::TRAFFIC_LIGHTS)
    );
    assert_eq!(options.app_owns_titlebar_drag, title_band::ON);
    assert_eq!(options.inactive_frame_interval, None);
}

// ---- The band's rows in the macOS window ---------------------------------------------------------------------------

/// The layout half of the band, in the real main view over the helm client's fake. macOS only, because the band
/// exists only there (`title_band::ON`); these run on the test Mac. A press on the real rows starts a native move,
/// which GPUI's test platform cannot make, so presses are the scene tests' above.
#[cfg(target_os = "macos")]
mod mac {
    use farhelm_helm_client::fake::FakeHelm;
    use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};

    use super::title_band::{self, PressAction, Row};

    use crate::main_view::MainView;
    use crate::session_list::tests::{listing, session};
    use crate::test_support::{self, frame, started};

    /// The real main view over the fake helm, connected with `sessions` listed (the first one open), in an active
    /// window of the default size. The fake is returned so the test keeps it, and with it the channel, alive.
    fn open<'a>(
        cx: &'a mut TestAppContext,
        sessions: &[&'static str],
    ) -> (FakeHelm, &'a mut VisualTestContext) {
        let (mut fake, _connection) = started(cx);
        let rows: Vec<_> = sessions.iter().map(|key| session(key)).collect();
        fake.connect(vec![listing(sessions, &rows)]);
        cx.run_until_parked();
        let (_, window) = test_support::open_view(cx, MainView::new);
        (fake, window)
    }

    /// Where the element with id `id` was drawn in a fresh frame (GPUI's driver record, which names elements by id).
    fn drawn(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
        match frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id))
        {
            Some(node) => node.bounds,
            None => panic!("{id} was not drawn"),
        }
    }

    /// R-TWR1P, R-SJJ3S: the traffic lights sit in the sidebar's top row, and the sidebar's app bar
    /// and the session pane's top row, both 48 pixels, form the title band across the window's top. The old
    /// `window-chrome.spec.ts` checked the same: both rows at the top, both 48 high. The app bar keeps 88 pixels clear
    /// on its left for the lights, so the wordmark starts after them, and gives the room back in native fullscreen,
    /// which hides them.
    #[gpui::test]
    fn the_band_rows_are_48_high_at_the_top_and_the_app_bar_keeps_the_lights_clear(
        cx: &mut TestAppContext,
    ) {
        let (_fake, cx) = open(cx, &["s1"]);
        test_support::settle(cx);
        let bar = test_support::bounds(cx, "app-bar");
        let top = test_support::bounds(cx, "session-header");
        assert_eq!((bar.top(), bar.size.height), (px(0.), px(48.)));
        assert_eq!((top.top(), top.size.height), (px(0.), px(48.)));
        let wordmark = drawn(cx, "app-wordmark");
        assert!(
            wordmark.left() >= px(88.),
            "the wordmark starts after the lights: {wordmark:?}"
        );
        cx.update(|window, _| window.toggle_fullscreen());
        test_support::redraw(cx);
        let wordmark = drawn(cx, "app-wordmark");
        assert!(
            wordmark.left() < px(88.),
            "fullscreen gives the room back: {wordmark:?}"
        );
    }

    /// R-N25GD: "With no session open, the main pane's half of the band is empty background too." The old app laid a
    /// 48-pixel strip over the empty pane's top (`.main-empty-titlebar`), as wide as the pane, and checked that a press
    /// there hits the strip rather than the pane's text behind it.
    #[gpui::test]
    fn with_no_session_open_a_band_strip_covers_the_panes_top(cx: &mut TestAppContext) {
        let (_fake, cx) = open(cx, &[]);
        test_support::settle(cx);
        let strip = drawn(cx, "main-empty-titlebar");
        let pane = drawn(cx, "main-pane");
        assert_eq!(strip.top(), px(0.));
        assert_eq!(strip.size.height, px(48.));
        assert_eq!(
            (strip.left(), strip.size.width),
            (pane.left(), pane.size.width)
        );
    }

    /// The app bar floats clear of the scrolling row to protect the traffic lights (R-M3ANW). At 617 pixels
    /// both panes still fit, but the narrowed sidebar already puts the window at the floating cutoff.
    #[gpui::test]
    fn in_a_narrow_window_the_app_bar_runs_above_both_panes(cx: &mut TestAppContext) {
        let (_fake, cx) = open(cx, &["s1"]);
        test_support::settle(cx);
        let wide = test_support::bounds(cx, "app-bar");
        let sidebar = drawn(cx, "sidebar");
        assert!(
            wide.right() <= sidebar.right(),
            "the premise: a wide window keeps it in the sidebar's column: {wide:?} in {sidebar:?}"
        );
        let narrow = px(617.);
        cx.simulate_resize(size(narrow, px(600.)));
        test_support::redraw(cx);
        let bar = test_support::bounds(cx, "app-bar");
        assert_eq!(
            (bar.left(), bar.top(), bar.size.width),
            (px(0.), px(0.), narrow)
        );
        let sidebar = drawn(cx, "sidebar");
        assert_eq!(sidebar.size.width, px(296.));
        assert_eq!(drawn(cx, "main-pane").right(), narrow);
        let top = test_support::bounds(cx, "session-header");
        assert!(
            sidebar.top() >= px(48.) && top.top() >= px(48.),
            "both panes start below it"
        );
    }

    /// What the band decided for a primary press at `at` that then moves a few points, with the window's real rows (the
    /// decisions are recorded instead of performed: GPUI's test platform cannot move or zoom a window).
    fn press_at(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) -> Option<(Row, PressAction)> {
        cx.update(|_, cx| cx.set_global(title_band::Decisions::default()));
        cx.simulate_event(gpui::MouseDownEvent {
            button: gpui::MouseButton::Left,
            position: at,
            modifiers: gpui::Modifiers::none(),
            click_count: 1,
            first_mouse: false,
        });
        cx.simulate_event(gpui::MouseMoveEvent {
            position: at + gpui::point(px(3.), px(2.)),
            pressed_button: Some(gpui::MouseButton::Left),
            modifiers: gpui::Modifiers::none(),
        });
        cx.simulate_event(gpui::MouseUpEvent {
            button: gpui::MouseButton::Left,
            position: at,
            modifiers: gpui::Modifiers::none(),
            click_count: 1,
        });
        test_support::settle(cx);
        let decided = cx.update(|_, cx| cx.default_global::<title_band::Decisions>().0.clone());
        assert!(decided.len() <= 1, "one decision per press: {decided:?}");
        decided.first().copied()
    }

    /// The band is wired into the real rows, not only the stand-in scene's: in the main view with a session open, a
    /// press on the app bar's wordmark and on the session top row's empty left region drags; a press on the version
    /// text and on a session action keeps theirs; and a press at the band's height on the sidebar's resize edge, which
    /// overlaps both rows, decides nothing. A dialog must preserve those window gestures while keeping focus.
    #[gpui::test]
    fn the_real_rows_drag_from_their_background_and_leave_their_controls_and_text_alone(
        cx: &mut TestAppContext,
    ) {
        let (_fake, cx) = open(cx, &["s1"]);
        test_support::settle(cx);
        let drag = |row| Some((row, PressAction::Drag));
        let center = |cx: &mut VisualTestContext, id| drawn(cx, id).center();
        let at = center(cx, "app-wordmark");
        assert_eq!(press_at(cx, at), drag(Row::AppBar), "the wordmark");
        let at = test_support::center(cx, crate::session_pane::header::TABS_SLOT);
        assert_eq!(
            press_at(cx, at),
            drag(Row::SessionTop),
            "the top row's empty left region"
        );
        let at = test_support::center(cx, "app-version");
        assert_eq!(
            press_at(cx, at),
            Some((Row::AppBar, PressAction::None)),
            "the version text"
        );
        let at = center(cx, "session-header-stop");
        assert_eq!(
            press_at(cx, at),
            Some((Row::SessionTop, PressAction::None)),
            "a session action"
        );
        let resize_edge = |cx: &mut VisualTestContext| {
            gpui::point(test_support::center(cx, "sidebar-divider").x, px(24.))
        };
        let at = resize_edge(cx);
        assert_eq!(press_at(cx, at), None, "the sidebar's resize edge");

        // The veil hides the ordinary hitboxes. The grip still owns even the part that
        // overlaps the row, and controls and labels must stay out of the draggable area.
        let inside = test_support::handle(cx);
        test_support::open_dialog(cx, vec![("inside", inside.clone())], &inside);
        test_support::settle(cx);
        // The earlier press_at on the grip moved it three pixels to the right. Its old center
        // is now draggable app-bar background, so aim at the grip in the current frame.
        let at = resize_edge(cx);
        assert_eq!(press_at(cx, at), None, "the resize edge behind the dialog");
        let at = test_support::center(cx, "app-version");
        assert_eq!(press_at(cx, at), None, "the version text");
        let at = center(cx, "session-header-stop");
        assert_eq!(press_at(cx, at), None, "a session action");
        let at = center(cx, "app-wordmark");
        assert_eq!(press_at(cx, at), drag(Row::AppBar));
        assert!(cx.update(|window, _| inside.is_focused(window)));
    }

    /// R-N25GD: a tab is one of the band's controls, so a press on it keeps the tab's own
    /// interaction, while the strip's empty part around the tabs is background. A stale session's tabs are inert
    /// beneath the unavailable card, and an inert tab must not turn into background because it no longer answers: the
    /// old `click-detail.test.js`'s "press over an inert descendant" (at reference commit `24bc0580`), which pressed
    /// exactly that. A shell tab's × is drawn over the start of its tab, not beside it, so the gaps between shell tabs
    /// are empty background too, and a press on the × is the ×'s alone: it stops the press before the row sees it, so
    /// the row decides nothing, the tab under it is not chosen, and the × asks its question. Specified: with session a
    /// open listing two shell tabs, a press on Terminal 2 decides no drag and chooses that tab; a press in the gap
    /// between the Agent tab and Terminal 1, one in the gap between Terminal 1 and Terminal 2, one in the open strip
    /// after New terminal (R-VH1YW), and one above Terminal 1 inside the row, drag. A press on Terminal 1's × leaves
    /// Terminal 1 unchosen and opens its close question. Where New terminal just opened Terminal 3, the still-hidden
    /// × must keep the press too, or moving the pointer with the button down would drag the window (R-Z8SP5).
    /// Once a is listed stale, a press on Terminal 2 still decides no drag.
    #[gpui::test]
    fn the_top_rows_tabs_keep_their_presses_live_or_inert_and_the_strip_around_them_drags(
        cx: &mut TestAppContext,
    ) {
        use crate::session_list::menu_tests::{push, snapshot};
        use crate::terminal::set::{
            ADD_ID, AGENT_TAB_ID, STRIP_ID, close_element_id, tab_element_id,
        };
        let mut main = test_support::open_main(cx, snapshot(&[(session("a"), 2)], false));
        main.cx.simulate_resize(size(px(1600.), px(800.)));
        test_support::settle(main.cx);
        let (first, second) = (tab_element_id("tab-0"), tab_element_id("tab-1"));
        let node = |cx: &mut VisualTestContext, id: &str| {
            frame(cx)
                .into_iter()
                .find(|node| node.element_id.as_deref() == Some(id))
                .unwrap_or_else(|| panic!("{id} was not drawn"))
        };
        let (none, drag) = (
            Some((Row::SessionTop, PressAction::None)),
            Some((Row::SessionTop, PressAction::Drag)),
        );
        let chosen = Some(gpui::Toggled::True);
        let live = node(main.cx, &second);
        assert!(
            live.flags.focusable && live.toggled != chosen,
            "the premise: a live tab, not chosen"
        );
        let at = drawn(main.cx, &second).center();
        assert_eq!(press_at(main.cx, at), none, "a live tab");
        assert_eq!(node(main.cx, &second).toggled, chosen, "the press chose it");
        let (agent, tab) = (drawn(main.cx, AGENT_TAB_ID), drawn(main.cx, &first));
        let gap = px((f32::from(agent.right()) + f32::from(tab.left())) / 2.);
        let beside = gpui::point(gap, tab.center().y);
        assert_eq!(press_at(main.cx, beside), drag, "between two tabs");
        let row = test_support::bounds(main.cx, "session-header");
        assert!(row.top() + px(4.) < tab.top(), "the premise: room above");
        let above = gpui::point(tab.center().x, tab.top() - px(2.));
        assert_eq!(press_at(main.cx, above), drag, "above a tab");
        let next = drawn(main.cx, &second);
        let gap = px((f32::from(tab.right()) + f32::from(next.left())) / 2.);
        let between = gpui::point(gap, tab.center().y);
        assert_eq!(press_at(main.cx, between), drag, "between two shell tabs");
        let add = drawn(main.cx, ADD_ID);
        let strip = drawn(main.cx, STRIP_ID);
        assert!(
            next.right() <= add.left() && add.right() + px(24.) < strip.right(),
            "the premise: room after New terminal inside the strip: {next:?}, {add:?}, {strip:?}"
        );
        let open = gpui::point(add.right() + px(12.), add.center().y);
        assert_eq!(press_at(main.cx, open), drag, "after New terminal");
        let at = drawn(main.cx, &close_element_id("tab-0")).center();
        assert_eq!(press_at(main.cx, at), None, "a shell tab's ×");
        assert_ne!(
            node(main.cx, &first).toggled,
            chosen,
            "the × did not choose its tab"
        );
        // Confirmations are on in this fixture, so the open question is what shows the × took the press. Closed
        // again so that no question sits over the rest of the test.
        assert!(
            test_support::drawn(main.cx, "prompt"),
            "the × took the press and asked"
        );
        test_support::keys(main.cx, "escape");

        // Leave the pointer where the new tab's × will appear. Moving onto the slot after the tab appears would
        // exercise an ordinary hover instead of the disarmed close.
        let at = drawn(main.cx, ADD_ID).center();
        main.cx
            .simulate_mouse_move(at, None, gpui::Modifiers::none());
        test_support::settle(main.cx);
        main.cx.simulate_click(at, gpui::Modifiers::none());
        test_support::settle(main.cx);
        let mut opened = false;
        for command in main.helm.commands() {
            if command.method == farhelm_helm_client::Method::Post
                && command.path == "/api/sessions/a/tabs"
            {
                opened = true;
                main.helm.reply(
                    command.id,
                    200,
                    Some(serde_json::json!({ "tab": { "id": "tab-2" } })),
                );
            } else {
                // The fake enforces reply order. Opening the session can
                // queue a seen mark and a tunnel read ahead of New terminal.
                main.helm.reply(command.id, 200, None);
            }
        }
        assert!(opened, "New terminal sent its request");
        test_support::settle(main.cx);
        push(&mut main.helm, &["a"], &[(session("a"), 3)], main.cx);
        let close = drawn(main.cx, &close_element_id("tab-2"));
        assert!(
            close.contains(&at)
                && test_support::drawn(main.cx, "session-terminal-close-tab-2:hidden"),
            "the premise: the disarmed × is under the pointer: {close:?}, {at:?}"
        );
        assert_eq!(
            press_at(main.cx, at),
            None,
            "the disarmed × keeps its press"
        );
        assert!(!test_support::drawn(main.cx, "prompt"));

        push(
            &mut main.helm,
            &["a"],
            &[(session("a").stale(), 3)],
            main.cx,
        );
        let inert = node(main.cx, &second);
        assert!(!inert.flags.focusable, "the premise: an inert tab");
        drawn(main.cx, crate::session_pane::unavailable::CARD_ID);
        let at = drawn(main.cx, &second).center();
        assert_eq!(press_at(main.cx, at), none, "a stale session's inert tab");
    }

    /// See the test above: with no session open, the strip over the empty pane is the band's other half.
    #[gpui::test]
    fn with_no_session_open_the_empty_panes_strip_drags(cx: &mut TestAppContext) {
        let (_fake, cx) = open(cx, &[]);
        test_support::settle(cx);
        let at = drawn(cx, "main-empty-titlebar").center();
        assert_eq!(press_at(cx, at), Some((Row::EmptyPane, PressAction::Drag)));
    }

    /// The terminal text size group sits in the session top row, and its point-size number is text in the band
    /// (R-N25GD: text keeps its own interactions). The number is no control, so nothing
    /// claimed its presses until it opted in, and a press and move on it dragged the window. Specified: a press on the
    /// number, on Smaller and on Larger reaches the top row, which leaves it alone, and a press on the row's empty
    /// background just beside the group still drags.
    #[gpui::test]
    fn the_text_size_number_and_buttons_keep_their_presses_and_the_band_beside_them_drags(
        cx: &mut TestAppContext,
    ) {
        use crate::terminal::text_size::{GROUP_ID, LARGER_ID, READOUT_ID, SMALLER_ID};
        let (_fake, cx) = open(cx, &["s1"]);
        test_support::settle(cx);
        let kept = Some((Row::SessionTop, PressAction::None));
        for (name, id) in [
            ("the number", READOUT_ID),
            ("Smaller", SMALLER_ID),
            ("Larger", LARGER_ID),
        ] {
            let at = test_support::center(cx, id);
            assert_eq!(press_at(cx, at), kept, "{name}");
        }
        let group = test_support::bounds(cx, GROUP_ID);
        let row = test_support::bounds(cx, "session-header");
        let beside = gpui::point(group.left() - px(2.), group.center().y);
        assert!(
            row.contains(&beside) && !group.contains(&beside),
            "the premise: the point is in the top row, outside the group: {beside:?} {group:?} {row:?}"
        );
        assert_eq!(
            press_at(cx, beside),
            Some((Row::SessionTop, PressAction::Drag)),
            "the band beside the group"
        );
    }

    /// R-7V291: startup screens keep their content clear of the native controls, and with the app owning the title
    /// bar's drag the window must still be movable there: while the window is not connected (here it never connects),
    /// a strip of the band runs across its top, 48 points tall, and a press on it drags.
    #[gpui::test]
    fn the_connection_screens_strip_keeps_the_lights_clear_and_drags(cx: &mut TestAppContext) {
        test_support::install(cx);
        let (_, cx) = test_support::open_view(cx, MainView::new);
        test_support::settle(cx);
        let strip = drawn(cx, "connection-titlebar");
        assert_eq!((strip.top(), strip.size.height), (px(0.), px(48.)));
        assert_eq!(
            press_at(cx, strip.center()),
            Some((Row::EmptyPane, PressAction::Drag))
        );
    }
}

// ---- The Open-Source Notices window --------------------------------------------------------------------------------

/// The window draws lines of one fixed height that cannot wrap, so the notices are wrapped before they are drawn, and
/// the notices are legal text: a wrap that dropped or reordered a character would misquote a license. Specified: a line
/// of at most [`licenses::COLUMNS`] characters (an empty one included) stays as it is; a longer one is cut into lines
/// of at most that many, after the last space that fits, or at the column where there is no space, and its parts
/// joined give it back; a tab becomes the spaces that reach the next stop eight columns on.
#[test]
fn the_notices_are_wrapped_at_the_column_and_keep_every_character() {
    use super::licenses::{COLUMNS, wrap};
    assert_eq!(wrap("short\n\nlines"), ["short", "", "lines"]);
    let words = "word ".repeat(50);
    let cut = wrap(&words);
    assert!(cut.len() > 1, "the premise: a line over the column");
    assert!(cut.iter().all(|line| line.chars().count() <= COLUMNS));
    assert!(
        cut[..cut.len() - 1].iter().all(|line| line.ends_with(' ')),
        "cut after a space, never inside a word"
    );
    assert_eq!(cut.concat(), words);
    let run = "x".repeat(COLUMNS * 2 + 5);
    let cut = wrap(&run);
    assert_eq!(
        cut.iter().map(|line| line.len()).collect::<Vec<_>>(),
        [COLUMNS, COLUMNS, 5]
    );
    assert_eq!(cut.concat(), run);
    let space_at_the_column = format!("{} {}", "a".repeat(COLUMNS - 1), "bbbbb");
    assert_eq!(
        wrap(&space_at_the_column),
        [format!("{} ", "a".repeat(COLUMNS - 1)), "bbbbb".to_string()],
        "a space that ends the column stays within it"
    );
    let word_to_the_column = format!("{} y", "x".repeat(COLUMNS));
    let cut = wrap(&word_to_the_column);
    assert!(
        cut.iter().all(|line| line.chars().count() <= COLUMNS),
        "a space just past the column never makes a part longer than it"
    );
    assert_eq!(cut.concat(), word_to_the_column);
    assert_eq!(wrap("a\tb\n\tc"), ["a       b", "        c"]);
}

/// Cmd+W can close a shell tab in the main window. With that tab selected, closing Notices must leave the
/// tab selected, ask no question and send no deletion. Bringing the main window forward reverses the routing:
/// the tab shortcut asks for confirmation and Escape cancels it while Notices stays open.
#[gpui::test]
fn the_notices_close_keys_stay_in_the_active_window(cx: &mut TestAppContext) {
    use crate::session_list::{menu_tests::snapshot, tests::session};
    use test_support::{any_open, click, frame, keys, press, settle};

    let mut main = test_support::open_main(cx, snapshot(&[(session("a"), 1)], false));
    let quits = Rc::new(Cell::new(0));
    let counted = quits.clone();
    main.cx.update(|window, cx| {
        super::keep_licenses(many_notices, cx);
        when_closed(
            window.window_handle(),
            move |_| counted.set(counted.get() + 1),
            cx,
        );
    });
    let tab = "session-terminal-tab-tab-0";
    let selected = |cx: &mut gpui::VisualTestContext| {
        frame(cx).iter().any(|node| {
            node.element_id.as_deref() == Some(tab) && node.toggled == Some(gpui::Toggled::True)
        })
    };
    click(main.cx, tab);
    settle(main.cx);
    assert!(selected(main.cx) && !any_open(main.cx));
    let open = |main: &mut gpui::VisualTestContext| {
        main.dispatch_action(OpenSourceNotices);
        settle(main);
        let handle = main
            .update(|_, cx| super::licenses::window(cx))
            .expect("Notices opened");
        let mut notices = gpui::VisualTestContext::from_window(handle, &main.cx);
        notices.update(|window, _| window.activate_window());
        settle(&mut notices);
        assert_eq!(main.update(|_, cx| cx.active_window()), Some(handle));
        assert!(test_support::focus_in(&mut notices, "open-source-notices"));
        notices
    };
    let mac = cfg!(target_os = "macos");
    let chords: &[&str] = if mac {
        &["escape", "cmd-w"]
    } else {
        &["escape"]
    };
    for &chord in chords {
        let mut notices = open(main.cx);
        keys(&mut notices, "shift-escape cmd-shift-w");
        if !mac {
            keys(&mut notices, "cmd-w ctrl-shift-backspace");
        }
        press(&mut notices, chord, true);
        assert_eq!(main.cx.update(|_, cx| cx.windows().len()), 2);
        // A successful press destroys the dispatch window. Settle and check through the surviving window.
        notices.simulate_keystrokes(chord);
        settle(main.cx);
        assert_eq!(main.cx.update(|_, cx| cx.windows().len()), 1);
        main.cx.update(|window, _| window.activate_window());
        settle(main.cx);
        press(main.cx, chord, true);
        assert!(selected(main.cx) && !any_open(main.cx));
        assert_eq!(quits.get(), 0);
        assert!(
            main.helm
                .commands()
                .iter()
                .all(|cmd| cmd.method != farhelm_helm_client::Method::Delete)
        );
    }
    let mut notices = open(main.cx);
    main.cx.update(|window, _| window.activate_window());
    settle(main.cx);
    assert!(main.cx.update(|window, _| window.is_window_active()));
    press(&mut notices, "escape", false);
    assert_eq!(main.cx.update(|_, cx| cx.windows().len()), 2);
    keys(main.cx, if mac { "cmd-w" } else { "ctrl-shift-w" });
    assert!(test_support::drawn(main.cx, "prompt-confirm"));
    keys(main.cx, "escape");
    assert!(selected(main.cx) && !any_open(main.cx));
    assert_eq!(main.cx.update(|_, cx| cx.windows().len()), 2);
}

/// A handler on the scrolling text alone would miss Escape after Tab reaches the Linux title bar. Closing
/// there must also keep the rest of the press out of the program that regains the keyboard.
#[cfg(target_os = "linux")]
#[gpui::test]
fn escape_from_the_notices_title_bar_does_not_repeat_into_the_terminal(cx: &mut TestAppContext) {
    use crate::session_list::{menu_tests::snapshot, tests::session};
    use test_support::{keys, press, settle, terminal_focused};

    let mut main = test_support::open_main(cx, snapshot(&[(session("a"), 0)], false));
    main.terminal_live();
    main.cx
        .update(|_, cx| super::keep_licenses(many_notices, cx));
    main.cx.dispatch_action(OpenSourceNotices);
    settle(main.cx);
    let handle = main
        .cx
        .update(|_, cx| super::licenses::window(cx))
        .expect("Notices opened");
    let mut notices = gpui::VisualTestContext::from_window(handle, &main.cx.cx);
    notices.update(|window, _| window.activate_window());
    notices.cx.simulate_window_decorations_change(
        handle,
        gpui::Decorations::Client {
            tiling: Default::default(),
        },
    );
    settle(&mut notices);
    assert_eq!(main.cx.update(|_, cx| cx.active_window()), Some(handle));
    keys(&mut notices, "tab");
    assert!(test_support::focused_id(&mut notices).is_some_and(|id| id.starts_with("title-bar-")));
    notices.simulate_keystrokes("escape");
    settle(main.cx);
    assert_eq!(main.cx.update(|_, cx| cx.windows().len()), 1);
    main.cx.update(|window, _| window.activate_window());
    settle(main.cx);
    assert!(terminal_focused(main.cx));
    press(main.cx, "escape", true);
    assert_eq!(main.program_input(), 0);
    press(main.cx, "escape", false);
    assert_eq!(
        main.program_input(),
        1,
        "a fresh Escape reaches the program"
    );
}

/// Stand-in notices for the window tests: far more lines than a window shows, each numbered, so a test can tell which
/// part of the text is drawn.
fn many_notices() -> String {
    (0..3000)
        .map(|line| format!("notice line {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The notices window as the maintainer decided it (2026-11-13), on GPUI's fake platform: the menu item's action opens
/// one plain window showing the host's notices, drawn as a virtualized list (the first lines are drawn, the last of
/// 3,000 is not), so the near-megabyte real text never lays out whole; choosing it again brings that same window
/// forward rather than opening a second, also when the choice comes from the notices window itself (on a Mac, the menu
/// acts on the key window, and the action is then dispatched from inside that window's own update, where GPUI cannot
/// update it); and once it has closed, choosing it opens a new one. A second window per choice, or one that never came
/// back after its close, are the failures this guards.
#[gpui::test]
fn the_notices_item_opens_one_window_and_brings_it_forward(cx: &mut TestAppContext) {
    use super::licenses;
    test_support::install(cx);
    cx.update(|cx| super::keep_licenses(many_notices, cx));
    let (_, main) = test_support::open_view(cx, |_, _| Blank);
    let windows = |main: &mut gpui::VisualTestContext| main.update(|_, cx| cx.windows().len());
    let main_handle = main.update(|window, _| window.window_handle());
    main.dispatch_action(OpenSourceNotices);
    main.run_until_parked();
    assert_eq!(windows(main), 2, "the notices window opened");
    let opened = main.update(|_, cx| licenses::window(cx));
    let Some(handle) = opened else {
        panic!("the notices window was not kept");
    };
    let mut notices = gpui::VisualTestContext::from_window(handle, &main.cx);
    test_support::settle(&mut notices);
    let nodes = test_support::frame(&mut notices);
    assert!(
        nodes
            .iter()
            .any(|node| node.label.as_deref() == Some(licenses::TITLE)),
        "the text is one region named for the window"
    );
    let painted = crate::session_list::tests::painted(&nodes);
    assert!(painted.iter().any(|text| text == "notice line 0"));
    assert!(painted.iter().any(|text| text == "notice line 10"));
    assert!(
        !painted.iter().any(|text| text == "notice line 2999"),
        "only the lines in view are drawn"
    );

    notices.update(|window, _| window.activate_window());
    notices.run_until_parked();
    assert_eq!(
        main.update(|_, cx| cx.active_window()),
        Some(handle),
        "the premise: the notices window is the key window"
    );
    notices.dispatch_action(OpenSourceNotices);
    notices.run_until_parked();
    assert_eq!(
        windows(main),
        2,
        "a choice made in the notices window opens no second one"
    );

    main.update(|window, _| window.activate_window());
    main.run_until_parked();
    assert_eq!(
        main.update(|_, cx| cx.active_window()),
        Some(main_handle),
        "the premise: the main window is in front"
    );
    main.dispatch_action(OpenSourceNotices);
    main.run_until_parked();
    assert_eq!(windows(main), 2, "a second choice opens no second window");
    assert_eq!(main.update(|_, cx| licenses::window(cx)), Some(handle));
    assert_eq!(
        main.update(|_, cx| cx.active_window()),
        Some(handle),
        "it brings the open one forward"
    );

    notices.update(|window, _| window.remove_window());
    main.run_until_parked();
    assert_eq!(windows(main), 1, "the premise: it closed");
    main.dispatch_action(OpenSourceNotices);
    main.run_until_parked();
    assert_eq!(
        windows(main),
        2,
        "after its close, a choice opens a new one"
    );
    assert_ne!(main.update(|_, cx| licenses::window(cx)), Some(handle));
}

/// Why this matters: the window holds 16,600 lines and nothing else, so without a stop a keyboard user could read only
/// its first page (R-W4PPP); and with nothing else to focus, having to press Tab first would only be a riddle
/// (R-C6Q1P).
///
/// Specified: once the window has opened, with no Tab before, Page Down moves the first line out of view, End draws the
/// last one, and Home the first again.
#[gpui::test]
fn the_notices_scroll_from_the_keyboard_as_soon_as_they_open(cx: &mut TestAppContext) {
    use super::licenses;
    test_support::install(cx);
    cx.update(|cx| super::keep_licenses(many_notices, cx));
    cx.update(licenses::open);
    cx.run_until_parked();
    let handle = cx.update(|cx| licenses::window(cx)).expect("it opened");
    let mut notices = gpui::VisualTestContext::from_window(handle, cx);
    test_support::settle(&mut notices);
    let shows = |notices: &mut gpui::VisualTestContext, line: &str| {
        crate::session_list::tests::painted(&test_support::frame(notices))
            .iter()
            .any(|text| text == line)
    };
    assert!(shows(&mut notices, "notice line 0"), "the premise");
    test_support::keys(&mut notices, "pagedown");
    assert!(!shows(&mut notices, "notice line 0"), "Page Down moved on");
    test_support::keys(&mut notices, "end");
    assert!(shows(&mut notices, "notice line 2999"), "End");
    test_support::keys(&mut notices, "home");
    assert!(shows(&mut notices, "notice line 0"), "Home");
}

/// Why this matters: GPUI opens a window from a task, so between a choice and its window there is a moment with nothing
/// to bring forward. A second choice in that moment (a double press of a menu item) used to be impossible; one that
/// only looked for an open window would open a second copy, and only the last could ever be brought forward again.
///
/// Specified: two choices made before the notices window has opened open one window, which is kept, and a choice after
/// that brings that same one forward.
#[gpui::test]
fn a_second_choice_while_the_notices_window_opens_opens_no_second_one(cx: &mut TestAppContext) {
    use super::licenses;
    test_support::install(cx);
    cx.update(|cx| super::keep_licenses(many_notices, cx));
    cx.update(|cx| {
        licenses::open(cx);
        assert!(cx.windows().is_empty(), "the premise: still opening");
        licenses::open(cx);
    });
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1, "both choices got one window");
    let kept = cx.update(|cx| licenses::window(cx));
    assert_eq!(
        kept,
        cx.windows().first().copied(),
        "and it is the one kept"
    );
    cx.update(licenses::open);
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1, "a later choice opens none either");
}

/// The window is an ordinary one, titled for what it shows (macOS lists it by that title under the app menu's open
/// windows), and never narrower than the wrapped text, which a fixed-height line cannot reflow: its options carry the
/// title and the platform's own title bar (not the main window's transparent one), and its minimum width fits
/// [`licenses::COLUMNS`] characters of the bundled terminal font at the window's text size, as the real text system
/// measures them. A font whose advance grew past the width the window assumes would cut every wrapped line short.
#[test]
fn the_notices_window_is_titled_and_fits_its_column() {
    use super::licenses;
    use crate::{assets, theme::metrics};
    let mut cx = match test_support::headless() {
        Ok(cx) => cx,
        Err(error) => panic!("no headless app: {error:#}"),
    };
    cx.update(|cx| {
        let text_system = cx.text_system();
        let id = text_system.resolve_font(&gpui::font(assets::TERMINAL_FONT));
        let advance = text_system
            .advance(id, metrics::TEXT_SM, 'W')
            .map(|advance| f32::from(advance.width))
            .ok();
        assert!(
            advance.is_some_and(|advance| advance <= licenses::CHAR_WIDTH + 1e-3),
            "the bundled font's advance is {advance:?}, wider than the {} the window assumes",
            licenses::CHAR_WIDTH
        );
        let options = licenses::options(cx);
        let titlebar = options.titlebar.unwrap_or_default();
        assert_eq!(titlebar.title.as_deref(), Some(licenses::TITLE));
        assert!(!titlebar.appears_transparent);
        let min = options.window_min_size.map(|min| f32::from(min.width));
        assert!(min.is_some_and(|width| width >= licenses::COLUMNS as f32 * licenses::CHAR_WIDTH));
        // On Linux GPUI Kit's frame and the window's own title bar take room inside the window, so its minimum allows
        // for both; elsewhere it is the text's own.
        let text_min = gpui::size(
            gpui::px(licenses::COLUMNS as f32 * licenses::CHAR_WIDTH + 32.),
            gpui::px(240.),
        );
        let expected = if cfg!(target_os = "linux") {
            text_min + crate::desktop::linux_title_bar::minimum_allowance()
        } else {
            text_min
        };
        assert_eq!(options.window_min_size, Some(expected));
    });
}

// ---- Bringing the window forward at startup on a Mac ---------------------------------------------------------------

/// `follow_activations_with`'s startup choice, named for the tests: what Linux does, and what a Mac does. (Leaving
/// startup alone is pinned by the second-launch test below, which records every activation.)
const LEAVE_STARTUP: bool = false;
const ACTIVATE_STARTUP: bool = true;

/// A program macOS did not open through Launch Services (a devbuild's binary run from a terminal) is not made the
/// active app, so without its own request the main window opened behind the app in front and stayed there until the
/// user clicked the Dock icon. Specified: on the platform that asks at startup, following activations brings the main
/// window forward at once, before and without any second launch, over another window that was in front.
///
/// NOTE: The other window is the app's own, and this sees only the window's half of the request. The half that fixes
/// the Mac bug, asking macOS to make the app the active one (`App::activate`), does nothing on GPUI's test platform, so
/// no in-process test can tell it is there. It was checked on a test Mac instead: launched from a shell with Finder in
/// front, the app was frontmost after startup, where without the change Finder stayed in front.
#[gpui::test]
fn the_mac_brings_the_main_window_forward_at_startup(cx: &mut TestAppContext) {
    test_support::install(cx);
    let (_, main) = test_support::open_view(cx, |_, _| Blank);
    let handle = main.update(|window, _| window.window_handle());
    let (_, mut other) = test_support::another_window(main, |_, _| Blank);
    other.run_until_parked();
    let other_handle = other.update(|window, _| window.window_handle());
    let in_front = |main: &mut gpui::VisualTestContext| main.update(|_, cx| cx.active_window());
    assert_eq!(
        in_front(main),
        Some(other_handle),
        "the premise: another window is in front"
    );

    main.cx.update(|cx| {
        super::follow_activations_with(handle, None, ACTIVATE_STARTUP, super::activate, cx)
    });
    main.run_until_parked();
    assert_eq!(
        in_front(main),
        Some(handle),
        "a Mac brings the main window forward with no second launch"
    );
}

// ---- A second launch -----------------------------------------------------------------------------------------------

/// On Linux a second launch hands its activation token to the app already open, and a compositor raises the window only
/// for that token, so the token must reach the main window intact and each launch must activate it once; a launch with
/// no token still activates it. Specified twice. With the activation passed in, the reported launches activate the main
/// window in order with their tokens, and the end of the feed ends it. With the real activation, a second launch
/// brings the main window forward over another window that was in front (GPUI's test platform activates windows).
#[gpui::test]
fn each_second_launch_activates_the_main_window_with_its_token(cx: &mut TestAppContext) {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    test_support::install(cx);
    let (_, main) = test_support::open_view(cx, |_, _| Blank);
    let handle = main.update(|window, _| window.window_handle());
    let launches = Rc::new(RefCell::new(VecDeque::from([
        Some(Some("token-1".to_string())),
        Some(None),
        None,
    ])));
    let reported = launches.clone();
    let activations = super::Activations {
        next: Box::new(move || {
            let launch = reported.borrow_mut().pop_front().flatten();
            Box::pin(async move { launch })
        }),
    };
    /// Each activation as the window saw it: which window, with which token.
    type Seen = Vec<(gpui::WindowId, Option<String>)>;
    let seen: Rc<RefCell<Seen>> = Rc::default();
    let recorded = seen.clone();
    main.cx.update(|cx| {
        super::follow_activations_with(
            handle,
            Some(activations),
            LEAVE_STARTUP,
            move |window, token| {
                recorded
                    .borrow_mut()
                    .push((window.window_handle().window_id(), token))
            },
            cx,
        )
    });
    main.run_until_parked();
    assert_eq!(
        *seen.borrow(),
        [
            (handle.window_id(), Some("token-1".to_string())),
            (handle.window_id(), None)
        ]
    );
    assert!(launches.borrow().is_empty(), "the feed was read to its end");

    let (_, other) = test_support::another_window(main, |_, _| Blank);
    other.run_until_parked();
    assert_ne!(
        main.update(|_, cx| cx.active_window()),
        Some(handle),
        "the premise: another window is in front"
    );
    let once = Rc::new(RefCell::new(Some(Some(None))));
    let activations = super::Activations {
        next: Box::new(move || {
            let launch = once.borrow_mut().take().flatten();
            Box::pin(async move { launch })
        }),
    };
    // Startup is left alone here, so that only the second launch can bring the window forward, on every platform.
    main.cx.update(|cx| {
        super::follow_activations_with(
            handle,
            Some(activations),
            LEAVE_STARTUP,
            super::activate,
            cx,
        )
    });
    main.run_until_parked();
    assert_eq!(main.update(|_, cx| cx.active_window()), Some(handle));
}

/// Session drafts live outside the view. A blank main window suffices to test their exit warning.
fn exit_window(
    cx: &mut TestAppContext,
    restart_starts: bool,
) -> (
    &mut gpui::VisualTestContext,
    Rc<Cell<u32>>,
    Rc<super::updates::fake::Feed>,
    Rc<super::updates::fake::Seen>,
) {
    use gpui::IntoElement as _;
    let cx = test_support::open(cx, |_, _| div().into_any_element());
    let (quits, feed, seen) = count_exits(cx, restart_starts);
    (cx, quits, feed, seen)
}

/// Count both the request to quit and the irreversible handoff to the relaunch helper.
/// The fake platform ignores a real quit, so the same window can exercise each route.
fn count_exits(
    cx: &mut gpui::VisualTestContext,
    restart_starts: bool,
) -> (
    Rc<Cell<u32>>,
    Rc<super::updates::fake::Feed>,
    Rc<super::updates::fake::Seen>,
) {
    use super::updates::fake::{Feed, Seen, fake_host};
    let main = cx.update(|window, _| window.window_handle());
    let quits = Rc::new(Cell::new(0));
    let counted = quits.clone();
    let feed = Rc::new(Feed::default());
    let seen = Rc::new(Seen::default());
    cx.cx.update(|cx| {
        super::quit_when_closed(main, cx);
        cx.global_mut::<super::QuitWhenClosed>().quit =
            Rc::new(move |_| counted.set(counted.get() + 1));
        let mut host = fake_host(&feed, &seen, restart_starts);
        host.first_readout.update_ready = true;
        super::updates::keep(Some(host), cx);
    });
    (quits, feed, seen)
}

/// Seed the same session draft that opening chat would restore. A retained first
/// message on its own would say nothing about whether that launch failed.
fn exit_draft(session: &str, text: &str, cx: &mut gpui::App) {
    let mut draft = crate::drafts::PromptDraft::default();
    draft.draft.text = text.into();
    crate::drafts::keep_prompt(session, draft, cx);
}

/// Check what the question actually offers to discard, independently of the loss
/// predicate. A session without a known title or host has just its key.
fn exit_sessions(cx: &mut gpui::VisualTestContext) -> Vec<String> {
    test_support::frame(cx)
        .iter()
        .filter(|node| {
            node.element_id
                .as_deref()
                .is_some_and(|id| id.starts_with("unfinished-session-"))
        })
        .map(|node| test_support::spoken(node).expect("session name").to_owned())
        .collect()
}

/// Feed the exit warning real store updates without a sidebar selecting a
/// session or asking the helm to carry it outside the filter.
fn exit_listing(
    cx: &mut gpui::VisualTestContext,
    snapshot: Vec<farhelm_proto::ui_channel::CollectionState>,
) -> farhelm_helm_client::fake::FakeHelm {
    let (mut helm, handle, events) = farhelm_helm_client::fake::FakeHelm::new();
    cx.update(|_, cx| crate::session::start(handle, events, None, cx));
    helm.connect(snapshot);
    test_support::settle(cx);
    helm
}

/// Two entries can have the same bare id. Hide both before opening Quit, then
/// change one host alias and one session title independently. Both names must
/// follow their own entry without displacing the full, escaped id or moving focus.
#[gpui::test]
fn quit_names_filtered_sessions_and_follows_renames(cx: &mut TestAppContext) {
    use crate::hosts::tests::{aliased, connected, host, hosts};
    use crate::session_list::tests::{carrying, change, listing, listing_meta, session};
    use farhelm_proto::ui_channel::CollectionChanges;
    use test_support::{focused_id, settle};

    let first = "a:s 1";
    let second = "b:s 1";
    let registry = |alias| hosts(&[aliased(host(1, "ssh", connected()), alias, "one.invalid")]);
    let rows = listing(
        &[first, second],
        &[
            session(first).title("old").host(1).host_name("one"),
            session(second)
                .title("two\u{202e}")
                .host(2)
                .host_name("build\u{200b}"),
        ],
    );
    let (cx, quits, _feed, _seen) = exit_window(cx, true);
    let mut helm = exit_listing(cx, vec![rows, registry("one")]);
    cx.update(|_, cx| {
        exit_draft(first, "private", cx);
        exit_draft(second, "private", cx);
        assert_eq!(crate::drafts::unfinished(cx), [first, second]);
    });
    let mut filtered = listing_meta(&[], 2, false);
    filtered.counts.as_mut().unwrap().matching = Some(0);
    helm.push(change(filtered.clone(), &[], &[first, second]));
    settle(cx);
    cx.dispatch_action(Quit);
    settle(cx);
    let other = "two<U+202E> · build<U+200B> · b:s<U+0020>1";
    assert_eq!(exit_sessions(cx), ["old · one · a:s<U+0020>1", other]);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));

    let renamed = registry("new");
    helm.push(CollectionChanges {
        collection: renamed.collection,
        meta: renamed.meta,
        upsert: renamed.entries,
        remove: vec![],
    });
    settle(cx);
    assert_eq!(exit_sessions(cx), ["old · new · a:s<U+0020>1", other]);
    helm.push(CollectionChanges {
        collection: renamed.collection,
        meta: hosts(&[]).meta,
        upsert: vec![],
        remove: vec!["1".into()],
    });
    settle(cx);
    assert_eq!(exit_sessions(cx), ["old · new · a:s<U+0020>1", other]);
    helm.push(change(
        carrying(filtered.clone(), first),
        &[session(first).title("renamed").host(1).host_name("new")],
        &[],
    ));
    settle(cx);
    assert_eq!(exit_sessions(cx), ["renamed · new · a:s<U+0020>1", other]);
    helm.push(change(filtered.clone(), &[], &[first]));
    settle(cx);
    assert_eq!(exit_sessions(cx), ["renamed · new · a:s<U+0020>1", other]);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));

    cx.update(|_, cx| {
        exit_draft(second, "", cx);
        assert!(crate::drafts::hidden_label(second, cx).is_none());
        assert!(crate::drafts::hidden_label(first, cx).is_some());
    });

    // Only a complete listing can settle both absences here. A later filter
    // mustn't revive the names, even though this UI session still has the first draft.
    helm.push(change(listing_meta(&[], 0, false), &[], &[]));
    helm.push(change(filtered, &[], &[]));
    settle(cx);
    assert!(exit_sessions(cx).is_empty());
    assert!(cx.update(|_, cx| crate::drafts::hidden_label(first, cx).is_none()));
    assert_eq!(quits.get(), 0);
}

/// Unknown names stay absent. A new UI session can have the same key as a
/// filtered draft from the old one and mustn't inherit either of its labels.
#[gpui::test]
fn a_reset_forgets_filtered_exit_labels(cx: &mut TestAppContext) {
    use crate::session_list::tests::{change, listing, listing_meta, session};
    use test_support::settle;

    let rows = listing(&["a"], &[session("a").title("old").host_name("build")]);
    let (cx, _quits, _feed, _seen) = exit_window(cx, true);
    let mut helm = exit_listing(cx, vec![rows]);
    cx.update(|_, cx| exit_draft("a", "before", cx));
    let cut = listing_meta(&[], 1, true);
    helm.push(change(cut.clone(), &[], &["a"]));
    settle(cx);
    cx.dispatch_action(Quit);
    settle(cx);
    assert_eq!(exit_sessions(cx), ["old · build · a"]);
    helm.break_channel();
    settle(cx);
    let mut empty = listing(&[], &[]);
    empty.meta = cut;
    helm.connect(vec![empty]);
    settle(cx);
    assert!(exit_sessions(cx).is_empty());
    cx.update(|_, cx| {
        assert!(crate::drafts::unfinished(cx).is_empty());
        exit_draft("a", "after", cx);
    });
    cx.dispatch_action(Quit);
    settle(cx);
    assert_eq!(exit_sessions(cx), ["a"]);
}

/// Each exit must protect a lone file, minimized answer or pending return.
/// A session with only whitespace and an old message under Up stays off the list.
/// Repeating Quit cannot stack a second dialog.
#[gpui::test]
fn unfinished_input_guards_each_user_exit(cx: &mut TestAppContext) {
    use crate::drafts::{self, PromptDraft, QuestionDraft};
    use test_support::{click, drawn, focused_id, settle};
    let (cx, quits, _feed, seen) = exit_window(cx, true);
    assert!(cx.update(|_, cx| drafts::unfinished(cx).is_empty()));
    cx.update(|_, cx| {
        exit_draft("clean", " \t\n", cx);
        let mut old = PromptDraft::default();
        old.draft.text = "old message".into();
        drafts::prompt_history_mut("clean", cx).push(old);
        assert_eq!(drafts::prompt_text("clean", cx), Some(" \t\n"));
        assert_eq!(
            drafts::prompt_history("clean", cx)[0].draft.text,
            "old message"
        );
    });
    assert!(
        cx.simulate_close(),
        "whitespace and history alone allow closing"
    );
    cx.dispatch_action(Quit);
    settle(cx);
    assert_eq!(quits.get(), 1);
    cx.update(super::updates::restart_to_update);
    assert_eq!((seen.restarts.get(), quits.get()), (1, 2));

    for input in ["text", "file", "form", "return"] {
        cx.update(|_, cx| {
            drafts::keep_prompt("one", PromptDraft::default(), cx);
            drafts::retain_questions("one", &[], cx);
            if input == "return" {
                drafts::outbox("one", cx).refuse_before_draw();
            } else if input == "form" {
                drafts::keep_question(
                    "one",
                    QuestionDraft {
                        form: crate::direct_agent::question::partial_answer(),
                        open: false,
                        said: None,
                    },
                    cx,
                );
            } else if input == "file" {
                let mut draft = PromptDraft::default();
                draft.attachments.push((
                    crate::host_text::HostText::from_host("photo"),
                    "/srv/photo".into(),
                ));
                drafts::keep_prompt("one", draft, cx);
            } else {
                exit_draft("one", "private draft", cx);
            }
        });
        for route in ["menu", "close", "update"] {
            let before = (seen.restarts.get(), quits.get());
            let request = |cx: &mut gpui::VisualTestContext| {
                match route {
                    "menu" => cx.dispatch_action(Quit),
                    "close" => assert!(!cx.simulate_close()),
                    _ => cx.update(super::updates::restart_to_update),
                }
                settle(cx);
                assert!(drawn(cx, "prompt-confirm"));
                assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
                assert_eq!(exit_sessions(cx), ["one"], "{route} with {input}");
            };
            request(cx);
            assert!(!cx.simulate_close());
            click(cx, "prompt-cancel");
            settle(cx);
            assert!(!drawn(cx, "prompt-confirm"));
            assert_eq!((seen.restarts.get(), quits.get()), before);
            assert_eq!(cx.update(|_, cx| drafts::unfinished(cx)), ["one"]);
            request(cx);
            click(cx, "prompt-confirm");
            settle(cx);
            assert_eq!(quits.get(), before.1 + 1);
            assert_eq!(seen.restarts.get(), before.0 + u32::from(route == "update"));
        }
    }
}

/// Inspect only the question. The launcher behind it can still be painting the very words
/// that must stay out of the warning.
fn first_message_warning(cx: &mut gpui::VisualTestContext) -> String {
    use crate::host_text::tests::painted_words;
    let nodes = test_support::frame(cx);
    let words = crate::session_list::tests::texts_within(&nodes, "prompt")
        .into_iter()
        .map(|text| painted_words(&text.text))
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        words.contains("The session launcher holds 1 first message."),
        "{words}"
    );
    assert!(!words.contains("private"), "{words}");
    words
}

/// The exit question itself covers the launcher. A refresh that looked only at the top dialog
/// would forget the draft just as the question opened. Each exit must still warn and Cancel
/// must give back the same edit. A session draft belongs in that same question.
#[gpui::test]
fn edited_first_message_guards_each_user_exit(cx: &mut TestAppContext) {
    use crate::launcher::launch_tests::{agent_draft, creates, type_prompt};
    use crate::launcher::view_tests::{launcher_on, shown_draft};
    use crate::session_list::tests::{change, listing_meta, session};
    use test_support::{click, drawn, focused_id, settle};
    let (mut helm, cx) = launcher_on(cx, agent_draft());
    let (quits, _feed, seen) = count_exits(cx, true);
    type_prompt(cx, "private launch");
    assert!(creates(&mut helm, cx).is_empty());
    assert!(cx.update(|_, cx| crate::drafts::unfinished(cx).is_empty()));
    for route in ["menu", "close", "update"] {
        match route {
            "menu" => cx.dispatch_action(Quit),
            "close" => assert!(!cx.simulate_close()),
            _ => cx.update(super::updates::restart_to_update),
        }
        settle(cx);
        let words = first_message_warning(cx);
        assert!(words.contains("Initial prompt"), "{words}");
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        click(cx, "prompt-cancel");
        settle(cx);
        assert!(!drawn(cx, "prompt-confirm"));
        assert_eq!(shown_draft(cx).prompt, "private launch");
        assert!(creates(&mut helm, cx).is_empty());
        assert_eq!((seen.restarts.get(), quits.get()), (0, 0));
    }

    helm.push(change(
        listing_meta(&["a"], 1, false),
        &[session("a").title("Other work")],
        &[],
    ));
    settle(cx);
    cx.update(|_, cx| {
        let mut draft = crate::drafts::PromptDraft::default();
        draft.draft.text = "private session".into();
        crate::drafts::keep_prompt("a", draft, cx);
        assert_eq!(crate::drafts::unfinished(cx), ["a"]);
    });
    cx.dispatch_action(Quit);
    settle(cx);
    let words = first_message_warning(cx);
    assert!(words.contains("Other work"), "{words}");
    click(cx, "prompt-confirm");
    settle(cx);
    assert_eq!((seen.restarts.get(), quits.get()), (0, 1));
    assert!(!drawn(cx, "prompt-confirm"));
}

/// A native close can ask about an outstanding submission without a key or mouse event
/// reaching the app. Its reply must leave the exit question usable, with the new recovery route.
#[gpui::test]
fn native_close_during_a_pending_launch_keeps_the_warning_in_front(cx: &mut TestAppContext) {
    use crate::launcher::launch_tests::{agent_draft, press, type_prompt};
    use crate::launcher::view_tests::launcher_on;
    use test_support::{focused_id, settle};
    let (mut helm, cx) = launcher_on(cx, agent_draft());
    let (quits, _feed, seen) = count_exits(cx, true);
    type_prompt(cx, "private launch");
    let create = press(&mut helm, cx, "/api/sessions");
    assert!(!cx.simulate_close());
    settle(cx);
    assert!(first_message_warning(cx).contains("waiting for the launch result"));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    helm.reply(
        create.id,
        409,
        Some(serde_json::json!("host1 is not connected")),
    );
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(first_message_warning(cx).contains("Reopen New session"));
    test_support::click(cx, "prompt-cancel");
    settle(cx);
    assert!(cx.update(crate::launcher::entry::open_new));
    settle(cx);
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).prompt,
        "private launch"
    );
    assert_eq!((seen.restarts.get(), quits.get()), (0, 0));
}

/// Success after a native close must leave the prior selection alone too. Returning a refusal
/// by notice alone would still let the success path switch sessions underneath the question.
#[gpui::test]
fn native_close_during_a_pending_launch_preserves_selection(cx: &mut TestAppContext) {
    use crate::launcher::launch_tests::{agent_draft, press, type_prompt};
    use crate::launcher::view_tests::launcher_on;
    use crate::session_list::tests::{change, listing_meta, session};
    use test_support::{focused_id, settle};
    let (mut helm, cx) = launcher_on(cx, agent_draft());
    let (quits, _feed, seen) = count_exits(cx, true);
    type_prompt(cx, "private launch");
    let create = press(&mut helm, cx, "/api/sessions");
    assert!(!cx.simulate_close());
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    let made = session("b");
    helm.push(change(
        listing_meta(&["a", "b"], 2, false),
        std::slice::from_ref(&made),
        &[],
    ));
    settle(cx);
    let prior = cx.update(|_, cx| crate::local_state::selected(cx));
    assert_ne!(prior.as_deref(), Some("b"));
    helm.reply(create.id, 200, Some(made.entry().value));
    settle(cx);
    assert_eq!(cx.update(|_, cx| crate::local_state::selected(cx)), prior);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!((seen.restarts.get(), quits.get()), (0, 0));
}

/// A launch can wait for an answer (here, whether the agent's setup is on) and go out while the exit warning is open,
/// which hides the launcher with no key or click. Taking the warning along would leave the user's quit unanswered
/// without a word. Specified: the warning stays, with Cancel focused, now describes the message as waiting for its
/// result, and still quits when confirmed.
#[gpui::test]
fn the_exit_warning_outlives_a_launcher_that_hides_under_it(cx: &mut TestAppContext) {
    use crate::launcher::launch_tests::{agent_draft, creates, type_prompt};
    use crate::launcher::view_tests::{GROK, answer_read, enter_on_grok, launcher_on};
    use test_support::{click, drawn, focused_id, settle};
    let (mut helm, cx) = launcher_on(cx, agent_draft());
    assert!(creates(&mut helm, cx).is_empty());
    let (quits, _feed, seen) = count_exits(cx, true);
    type_prompt(cx, "private launch");
    let read = enter_on_grok(&mut helm, cx);
    assert!(!cx.simulate_close());
    settle(cx);
    assert!(!first_message_warning(cx).contains("waiting for the launch result"));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(
        drawn(cx, GROK),
        "the premise: the launcher is under the warning"
    );

    answer_read(&mut helm, cx, read, Some(true));
    assert_eq!(creates(&mut helm, cx).len(), 1);
    assert!(!drawn(cx, GROK), "the premise: the launch hid the launcher");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(first_message_warning(cx).contains("waiting for the launch result"));
    assert_eq!((seen.restarts.get(), quits.get()), (0, 0));
    click(cx, "prompt-confirm");
    settle(cx);
    assert_eq!((seen.restarts.get(), quits.get()), (0, 1));
}

/// The create reply alone can move a pending message behind a notice. The count stays at one,
/// but the user must see where to recover it before Enter can discard it and start the update.
#[gpui::test]
fn restart_needs_fresh_consent_after_a_launch_refusal(cx: &mut TestAppContext) {
    use crate::launcher::launch_tests::{agent_draft, creates, press, type_prompt};
    use crate::launcher::view_tests::launcher_on;
    use test_support::{drawn, focused_id, keys, settle};
    let (mut helm, cx) = launcher_on(cx, agent_draft());
    let (quits, _feed, seen) = count_exits(cx, true);
    type_prompt(cx, "private launch");
    let create = press(&mut helm, cx, "/api/sessions");
    assert_eq!(create.body.as_ref().unwrap()["prompt"], "private launch");
    cx.update(super::updates::restart_to_update);
    settle(cx);
    let words = first_message_warning(cx);
    assert!(words.contains("waiting for the launch result"), "{words}");
    assert!(!words.contains("Copy"), "{words}");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));

    // No store push or answer to trigger a refresh. Inspect the new frame before presenting it.
    helm.reply(
        create.id,
        409,
        Some(serde_json::json!("host1 is not connected")),
    );
    settle(cx);
    let words = first_message_warning(cx);
    assert!(words.contains("Reopen New session"), "{words}");
    assert!(!words.contains("waiting for the launch result"), "{words}");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!((seen.restarts.get(), quits.get()), (0, 0));
    assert!(drawn(cx, "prompt-confirm"));

    keys(cx, "enter");
    settle(cx);
    assert_eq!((seen.restarts.get(), quits.get()), (1, 1));
    assert!(creates(&mut helm, cx).is_empty());
}

/// Starting the update can fail even after a final readiness check. Keep the warning open
/// with a way back to the draft so the failed restart cannot look like a successful discard.
#[gpui::test]
fn a_failed_restart_keeps_the_warning_and_draft(cx: &mut TestAppContext) {
    use test_support::{click, drawn, frame, settle};
    let (cx, quits, _feed, seen) = exit_window(cx, false);
    cx.update(|_, cx| exit_draft("one", "keep this", cx));
    cx.update(super::updates::restart_to_update);
    settle(cx);
    click(cx, "prompt-confirm");
    settle(cx);
    assert_eq!((seen.restarts.get(), quits.get()), (1, 0));
    assert!(drawn(cx, "prompt-confirm"));
    let words = crate::session_list::tests::painted(&frame(cx)).join(" ");
    assert!(
        words.contains("check the version at the top of the sidebar"),
        "{words}"
    );
    click(cx, "prompt-cancel");
    settle(cx);
    assert!(!drawn(cx, "prompt-confirm"));
    assert!(cx.update(|_, cx| crate::drafts::prompt_text("one", cx) == Some("keep this")));
}

/// A new session at risk invalidates a press, even when the store observer hasn't run. Once
/// the update itself is withdrawn, consent can neither launch the helper nor fall back to Quit.
#[gpui::test]
fn restart_rechecks_sessions_and_update_before_relaunch(cx: &mut TestAppContext) {
    use test_support::{click, drawn, frame, settle};
    let (cx, quits, feed, seen) = exit_window(cx, true);
    cx.update(|_, cx| {
        exit_draft("host-one", "private message", cx);
        exit_draft("host-two", "  ", cx);
    });
    cx.update(super::updates::restart_to_update);
    settle(cx);
    assert!(drawn(cx, "prompt-confirm"));
    assert_eq!(exit_sessions(cx), ["host-one"]);
    cx.update(|_, cx| exit_draft("host-two", "private message", cx));
    click(cx, "prompt-confirm");
    settle(cx);
    assert_eq!((seen.restarts.get(), quits.get()), (0, 0));
    assert_eq!(exit_sessions(cx), ["host-one", "host-two"]);
    let words = crate::session_list::tests::painted(&frame(cx)).join(" ");
    assert!(
        words.contains("host-one") && words.contains("host-two"),
        "{words}"
    );
    assert!(!words.contains("private message"));
    feed.publish(Some(super::updates::fake::readout_saying(
        "no longer ready",
    )));
    settle(cx);
    assert!(!cx.update(|_, cx| super::updates::readout(cx).unwrap().update_ready));
    click(cx, "prompt-confirm");
    assert_eq!((seen.restarts.get(), quits.get()), (0, 0));
    click(cx, "prompt-cancel");
}

/// Quit applies to the app even from a second window. The main window owns both the draft
/// and the confirmation, and must be brought forward so Cancel is reachable.
#[gpui::test]
fn quit_from_another_window_asks_in_the_main_window(cx: &mut TestAppContext) {
    let (main, quits, _, _) = exit_window(cx, true);
    main.update(|_, cx| exit_draft("one", "private message", cx));
    let (_, mut other) = test_support::another_window(main, |_, _| Blank);
    assert!(other.update(|window, _| window.is_window_active()));
    other.dispatch_action(Quit);
    main.run_until_parked();
    assert_eq!(quits.get(), 0);
    assert!(test_support::drawn(main, "prompt-confirm"));
    assert!(main.update(|window, _| window.is_window_active()));
    test_support::click(main, "prompt-cancel");
    assert_eq!(quits.get(), 0);
}

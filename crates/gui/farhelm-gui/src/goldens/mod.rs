//! Headless screenshot goldens: one per component, per dialog frame and per overlay kind (tooltip, once more with help
//! in paragraphs, once more beside a sidebar with its notch and ring, popover, the prompt over its veil, once more with
//! a summary that names a host value, once more with a feature-drawn body, a header tile and a footer note, and the
//! prompt anchored to a row's menu button), the keyboard focus ring, host-supplied text over its spoofing corpus, the
//! notice banner, the terminal's styles and cursor shapes, an attached terminal's exit line and status line, a terminal
//! file link's hover display in three downloadable size tiers, a web link's hover display (ordinary, and warning with
//! the differing part of a long destination marked, and about a disguised address), a refused click's explanation over
//! an approval card, the scrim a pending Delete puts over the open session's terminal,
//! the interrupted card in its place (with Restart and Replace, and with Replace alone), the unavailable card with the
//! stale band above it (a host that does not answer, and one that needs an update), the open session's details bar
//! (every status and host it draws differently, and a narrow one, and once more with a copy confirmed and its
//! hidden-characters warning), the session list (a fleet of every status a row draws, the open row on a host the helm
//! cannot reach, an empty fleet, two rows marked under the marked bar, a row's open menu, a row's notification list, a
//! row's Delete question, and a pending and a refused Delete), the Rename editor, the Send feedback dialog (as it
//! opens, and with a remembered contact), the select closed and open, the YOLO confirmation drawn inline in a
//! launcher's body with its outlined permanent answer, the Settings dialog at Sessions, at Appearance, at Hosts, at
//! Recipes (empty, with recipes in each build state, with a recipe's per-place lines, and with a new recipe's editor
//! open), at Tensorlake (with no key saved, and with a key saved and its list of sandboxes not on this helm), at
//! Credentials, at Export & import (with the credentials banner, and under the configuration import question), at
//! Terminal and at agent pages, the Hosts panel (closed, with Details, with a host failing to connect,
//! with a sandbox whose credentials were not delivered, with a host's setup running and failed, with outdated hosts'
//! inline Update, and with a host's Update running), a host's progress card (whole, and previewed in a short window),
//! the Add host dialog (on SSH, and on the Tensorlake sandbox kind with a key saved, also with a new recipe's editor
//! open in it) and the setup confirmation and the sandbox's creation question it leads to, a host's actions menu, the
//! host settings dialog at its top and scrolled to its end, the host refusal dialog for a refused Update, the version
//! readout while an updater runs (the check button at rest, lit, warned and focused; work in progress; a check's
//! outcomes; the update-menu toggle; its open menu; and the reinstall hover), the title bar the Linux window draws for
//! itself (ordinary and maximized), the Open-Source Notices window over a short fixture, and the Trash button empty,
//! full and freeing space, and the Trash dialog, alone and asking to delete everything or one host's archives, in both
//! appearances, compared pixel for pixel. (The terminal stays dark in both appearances, so it draws identically in both
//! pictures; only the scene's ground around it differs.)
//!
//! The direct-agent pane shows typed and voice prompts, listening, upload, a prompt on its way and a turn from thinking
//! through approval, failure, edit, reply and reattachment, a turn of long commands with one failure, and a form the agent
//! waits on from its first frame to the row it leaves, at normal and minimum sizes. It also shows the lines that say what
//! a message waits for and that a hook blocked one.
//!
//! The agent approval card has scenes of its own, among them one whose text doesn't fit, and the Add host dialog as an
//! agent's host add request opens it one more, in both appearances. A dialog's notices made a stop of their own have
//! one too, focused with the keyboard's ring, and so has the sidebar's divider. The Custom permission flags block has
//! one with its words and with the error that replaces them.
//!
//! These are test references, not documentation media: they pin what each component draws, so a change to a token, a
//! padding or a font shows up as a failing test that names the new picture and its reference.
//! They render with the bundled fonts only and the platform's headless renderer (software Vulkan on Linux), so the same
//! tree gives the same pixels from run to run; a different renderer version can still move antialiased edges, which is
//! why references are per platform and rewritten deliberately. They are ignored in ordinary test runs because they
//! need that renderer selected; run them with `scripts/check-gui-goldens.py`.
//!
//! The reference pictures are not in this repository (`scripts/gui-goldens.py` says why and where they are). Main
//! keeps the manifest `tests/goldens.txt`, one line per picture with its git blob id, and that script fetches the
//! pictures it names and publishes new ones. The test itself knows nothing of that: it reads the references from the
//! directory `FARHELM_GOLDENS_DIR` names, and fails rather than skips when the variable is unset or a picture is
//! missing. Only failures write a capture under `FARHELM_GOLDEN_CAPTURE_DIR`, a directory of the comparison run's own.
//! A different reference also leaves pixel evidence there for the runner's review page.
//! After an intended visual change, `scripts/check-gui-goldens.py --update` runs it with `FARHELM_UPDATE_GOLDENS`
//! naming a directory for all the captures. The script marks the full successful run complete so
//! `scripts/gui-goldens.py publish` can push its pictures and rewrite the manifest ([`GoldenRun`]).
//!
//! The scene functions live in one file per area beside this one (`foundations.rs`, `session_list.rs` and so on), which
//! marks the ones `SCENES` names `pub(super)` for this file's glob imports; this file keeps the shared harness, the
//! helpers more than one area's scenes use, and the one `SCENES` list, whole and still one entry per line (`SCENES`
//! says why). A new scene adds its functions to its area's file and its entry to `SCENES`.

mod approvals;
mod changes;
mod desktop;
mod direct_agent;
mod foundations;
mod hosts;
mod launcher;
mod other_dialogs;
mod pickup;
mod render_budget_tests;
mod session_list;
mod session_pane;
mod settings;
mod sign_in;
mod templates;
mod terminal;

use crate::components::TextInputState;
use crate::layers::{self, Anchor, TooltipOwner};
use crate::session_list::SessionList;
use crate::session_list::host_rail::tests::{hosts, local, remote};
use crate::session_list::tests::{Fixture, TEST_NOW, listing, preferences, session};
use crate::terminal::TerminalView;
use crate::terminal::attached::AttachedTerminal;
use crate::theme::{self, Preference};
use crate::{root, session, test_support};
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{Collection, CollectionState};
use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Pixels, Render, Styled, Window, WindowAppearance, div, point, px, size,
};
use gpui_component::Root;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

// The scene functions `SCENES` names, the only items the area files make `pub(super)`.
use approvals::*;
use desktop::*;
use foundations::*;
use hosts::*;
use launcher::*;
use other_dialogs::*;
use session_list::*;
use session_pane::*;
use settings::*;
use sign_in::*;
use templates::*;
use terminal::*;

/// A scenario can need several draws to open its dialog, complete fake helm reads and press an action on the drawn
/// control. Bound that staging separately from the pixel comparison, which begins only on a ready frame.
const MAX_STAGING_FRAMES: usize = 24;

/// Once a scene is ready, its icons may still be decoding on the background executor. Allow several captures to
/// get two consecutive identical ones. Unstable pixels fail here before any comparison with a reference.
const MAX_SETTLE_FRAMES: usize = 6;

/// The most times one appearance's [`SceneView`] may render before the harness gives up on it as a fixture that never
/// settles. Past it, [`SceneView::render`] panics with the scene's name, which fails that appearance like any other
/// render panic, and the batch goes on with the next one.
///
/// NOTE: [`MAX_STAGING_FRAMES`] does not cover this case, and raising it would not help. `settle` spends a staging frame
/// once per pass of its loop, but GPUI's test mode redraws a dirty window inside its own effect flush and keeps going
/// (`App::flush_effects` in `vendor/gpui/src/app.rs`). A fixture whose draw defers work that dirties the window
/// again (a notify, a dispatched event, a second button press) therefore loops inside one `run_until_parked` or
/// `update_window` call, and the staging check is never reached. On 2026-11-25 two such fixtures each held a
/// renderer at full CPU for hours before someone killed it. Counting renders catches that loop wherever it spins,
/// because every turn of it draws the scene.
///
/// The bound is about nine times the measured need. On 2026-11-25, a full Linux comparison of all 556 appearances
/// rendered each one between 5 and 22 times (the most: `launcher-template-save-after-undo`). The re-arming fixtures in
/// `render_budget_tests` reach it in under a second. If a new scene legitimately needs more, raise the bound and
/// record the new measurement here; do not raise it to quiet a scene that never settles.
const MAX_SCENE_RENDERS: u32 = 200;

/// Both views show the same registration to pin the identity and controls on either side of a launch.
fn custom_agent() -> farhelm_proto::custom_agents::CustomAgent {
    farhelm_proto::custom_agents::CustomAgent {
        id: "acme-code".into(),
        display_name: "Acme Code".into(),
        command: "~/bin/acme-code".into(),
        supports_resumption: true,
        supports_reporting: true,
    }
}

fn custom_agent_state() -> farhelm_proto::ui_channel::CollectionState {
    use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
    let agent = custom_agent();
    CollectionState {
        collection: Collection::CustomAgents,
        meta: crate::test_support::meta(&[agent.id.as_str()]),
        entries: vec![KeyedEntry {
            key: agent.id.clone(),
            value: serde_json::to_value(agent).expect("the fixture registration serializes"),
        }],
    }
}

/// One scene: a name, its size in logical pixels, what it draws, and what it sets up once its window exists.
struct Scene {
    name: &'static str,
    size: (f32, f32),
    draw: fn(&SceneState, &mut Window, &mut App) -> AnyElement,
    setup: fn(&SceneState, &mut Window, &mut App),
}

/// State a scene keeps across frames: a text input's editable state, two of the kind that keeps line breaks and two
/// growing boxes, the owner token a tooltip scene shows its tooltip for (it must stay alive, or the layer manager takes
/// the tooltip down), the anchor a popover scene opens its menu below (recorded when the scene draws), the focus handle
/// the focus-ring scene's button takes, and the terminal views a terminal scene's setup makes (they need the real text
/// system to measure their cells, so they are built after the window exists), the attached terminals a scene shows, and
/// whatever those must keep alive (the fake helm and terminal streams behind them, and the subscription that makes
/// them), and what a session list scene does once its list has drawn ([`AfterDrawn`]).
#[derive(Clone)]
struct SceneState {
    input: TextInputState,
    kept: [TextInputState; 2],
    growing: [TextInputState; 2],
    tooltip_owner: Entity<TooltipOwner>,
    anchor: Rc<RefCell<Option<Anchor>>>,
    ring: FocusHandle,
    terminals: Rc<RefCell<Vec<Entity<TerminalView>>>>,
    attached: Rc<RefCell<Vec<Entity<AttachedTerminal>>>>,
    lists: Rc<RefCell<Vec<Entity<SessionList>>>>,
    keep: Rc<RefCell<Vec<Box<dyn std::any::Any>>>>,
    after: Rc<Cell<Option<AfterDrawn>>>,
    /// Some controls only draw after a dialog opens. Keep settling until this hover can use its real bounds.
    hover: Rc<Cell<Option<&'static str>>>,
    /// Advancing the clock can run tasks that borrow the app. Request this from staging and advance outside its draw.
    advance_clock: Rc<Cell<Option<std::time::Duration>>>,
    /// Ends deliberately pending fixture work after its frame has been captured.
    after_capture: Rc<Cell<Option<AfterCapture>>>,
    /// How many times [`SceneView::render`] has run for this appearance, checked against [`MAX_SCENE_RENDERS`]. Each
    /// appearance gets a new `SceneState` and a new headless app in `render_capture`, so the count never needs a reset.
    renders: Rc<Cell<u32>>,
}

/// The view a scene is drawn in: the window's ground, then the scene, centered, with the layer manager's overlay.
struct SceneView {
    scene: &'static Scene,
    state: SceneState,
    root: root::Attachment,
}

impl Render for SceneView {
    /// Draws the scene, and first enforces [`MAX_SCENE_RENDERS`].
    ///
    /// The first render past the bound panics, naming the scene. From what the vendored GPUI code shows, that panic
    /// also ends the appearance's view and window (GPUI drops both while unwinding and never puts them back), so no
    /// later render of this appearance should happen; any that did would get the same check.
    ///
    /// It never panics while the thread is already unwinding: Rust aborts the whole process on a panic during a
    /// panic, which would end the hang but also lose every scene left in the batch. A render past the bound in that
    /// state draws nothing rather than the scene, so the scene's draw cannot re-arm itself any further.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let renders = self.state.renders.get().saturating_add(1);
        self.state.renders.set(renders);
        let over_budget = renders > MAX_SCENE_RENDERS;
        if over_budget && !std::thread::panicking() {
            panic!(
                "scene {} redrew {renders} times without settling; a fixture step is probably re-arming itself \
                 every frame (see Pending)",
                self.scene.name
            );
        }
        let content = if over_budget {
            div().into_any_element()
        } else {
            (self.scene.draw)(&self.state, window, cx)
        };
        let palette = theme::palette(cx);
        let ground = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(12.))
            .bg(theme::color(palette.bg_0))
            .font_family(crate::assets::UI_FONT)
            .child(content);
        root::wrap(ground, &self.root, window, cx)
    }
}

/// Scenes with nothing to set up.
fn no_setup(_: &SceneState, _: &mut Window, _: &mut App) {}

// ---- Helpers the scenes of more than one area use -------------------------------------------------------------------

/// Run a scene's setup once the connection installs its UI session. The store receives the snapshot after the
/// scene's setup returns, so opening a dialog inline could read an empty store. Keep the fake helm, connection and
/// subscription for the scene's lifetime, including while its dialog answers further reads.
fn once_ui_session(
    state: &SceneState,
    helm: impl std::any::Any,
    connection: Entity<session::Connection>,
    cx: &mut App,
    mut setup: impl FnMut(&mut App) + 'static,
) {
    let mut opened = false;
    let watch = cx.observe(&connection, move |connection, cx| {
        if opened || connection.read(cx).session().is_none() {
            return;
        }
        opened = true;
        setup(cx);
    });
    let mut keep = state.keep.borrow_mut();
    keep.push(Box::new(helm));
    keep.push(Box::new(connection));
    keep.push(Box::new(watch));
}

/// Give a golden session the same last activity and last seen time on the frozen scene clock. A scene pinning unread
/// output can override the seen time after setting the age.
fn session_at_age(key: &'static str, title: &str, ago: i64) -> Fixture {
    let at = TEST_NOW - ago;
    session(key).title(title).activity(at).seen(Some(at))
}

/// One press of Tab, dispatched as the platform would: the focus coordinator moves focus to the next tab stop, and the
/// keyboard becomes the window's last input, which is what makes a focused control draw its ring.
fn press_tab(window: &mut Window, cx: &mut App) {
    press_tab_in_order(true, window, cx);
}

/// Reverse traversal starts at the last action when the dialog itself holds focus.
fn press_tab_in_order(forward: bool, window: &mut Window, cx: &mut App) {
    window.dispatch_event(
        gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
            native_key: None,
            keystroke: gpui::Keystroke {
                key: "tab".into(),
                modifiers: gpui::Modifiers {
                    shift: !forward,
                    ..Default::default()
                },
                ..Default::default()
            },
            is_held: false,
            prefer_character_input: false,
        }),
        cx,
    );
}

/// Move the pointer to `at`, as a pointer coming to rest there, so the hover help under it shows through the control's
/// own wiring, placed against the control as a real hover's is, rather than a copy of its words shown at a fixed point.
/// A scene's frames do not wait out the hover delay, so a tooltip of the scene's own is shown first: help shows at once
/// while another shows, and the control's then replaces it.
fn rest_pointer_at(state: &SceneState, at: gpui::Point<Pixels>, window: &mut Window, cx: &mut App) {
    layers::show_tooltip_at(
        &state.tooltip_owner,
        "Warming".into(),
        point(px(0.), px(0.)),
        window,
        cx,
    );
    window.dispatch_event(
        gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: at,
            pressed_button: None,
            modifiers: gpui::Modifiers::default(),
        }),
        cx,
    );
}

/// [`rest_pointer_at`] the center of the control drawn under the element id `id`, for a scene whose setup runs once its
/// first frame is drawn: it turns on GPUI's driver record and draws a frame to find the control. Nothing happens when
/// no such control was drawn, and the scene's picture then shows no tooltip, which its comparison catches.
fn rest_pointer_on_control(state: &SceneState, id: &str, window: &mut Window, cx: &mut App) {
    window.set_driver_enabled(true);
    window.draw(cx).clear(cx);
    let center = window
        .driver_nodes()
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.bounds.center());
    if let Some(center) = center {
        rest_pointer_at(state, center, window, cx);
    }
}

/// Nothing on the page: the prompt scene draws everything through the layer manager.
fn empty(_: &SceneState, _: &mut Window, _: &mut App) -> AnyElement {
    div().into_any_element()
}

/// Connect a fake helm with the sessions `rows` in that order (and a visit history that opens the first one) and make
/// the session list over it, with a registry of the local host, the remote one the rows run on and a remote the helm
/// cannot reach (which the fleet's stale row runs on, so its cause reads `Host unreachable, retrying`), so the host rail
/// beside the list draws All and three avatars. The fake, the connection and the list are kept for the scene's life; the
/// list's own commands (remembering the selection, marking it seen) go to the fake unanswered, so the pictures show the
/// snapshot as the helm sent it.
fn session_list_scene(state: &SceneState, rows: &[Fixture], cx: &mut App) {
    let first = rows.first().map(|row| row.key);
    session_list_scene_opening(state, rows, first, cx);
}

/// [`session_list_scene`], with the visit history opening `open` instead of the first row (none for `None`).
fn session_list_scene_opening(
    state: &SceneState,
    rows: &[Fixture],
    open: Option<&str>,
    cx: &mut App,
) {
    session_list_scene_holding(state, rows, open, Vec::new(), cx);
}

/// [`session_list_scene_opening`], with `extra` collections in the helm's snapshot too (the notices, say).
fn session_list_scene_holding(
    state: &SceneState,
    rows: &[Fixture],
    open: Option<&str>,
    extra: Vec<CollectionState>,
    cx: &mut App,
) {
    let history: Vec<&str> = open.into_iter().collect();
    session_list_scene_preferring(state, rows, preferences(&history, None), extra, cx);
}

/// [`session_list_scene`], with the helm's preference row `preferences` (which names the open session through its
/// visit history) in place of the plain one, and `extra` collections in the helm's snapshot too.
fn session_list_scene_preferring(
    state: &SceneState,
    rows: &[Fixture],
    preferences: CollectionState,
    extra: Vec<CollectionState>,
    cx: &mut App,
) {
    let order: Vec<&str> = rows.iter().map(|row| row.key).collect();
    session_list_scene_with_listing(state, listing(&order, rows), preferences, extra, cx);
}

/// Draw the sidebar with a prepared listing when its collection metadata is part of the scene, as with a group roster.
/// A supplied host registry replaces the default fixture so each snapshot carries one authoritative host collection.
fn session_list_scene_with_listing(
    state: &SceneState,
    sessions: CollectionState,
    preferences: CollectionState,
    extra: Vec<CollectionState>,
    cx: &mut App,
) {
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = session::start(handle, events, None, cx);
    let mut snapshot = vec![sessions, preferences];
    if !extra
        .iter()
        .any(|state| state.collection == Collection::Hosts)
    {
        snapshot.push(scene_host_registry());
    }
    snapshot.extend(extra);
    helm.connect(snapshot);
    state.lists.borrow_mut().push(cx.new(SessionList::new));
    let mut keep = state.keep.borrow_mut();
    keep.push(Box::new(helm));
    keep.push(Box::new(connection));
}

/// Keep the fleet's rail and host identities when a scene needs to specialize just one host in the snapshot.
fn scene_host_registry() -> CollectionState {
    let mut registry = hosts(&[
        local(),
        remote(2, "deploy@buildbox.example.invalid"),
        remote(3, "bench@bench.example.invalid"),
    ]);
    registry.entries[2].value["state"] = serde_json::json!({
        "phase": "unreachable-reprobing",
        "cause": "transport-failure",
        "last_error": "timed out",
    });
    registry
}

/// The fleet of [`session_list_setup`], which the row menu and Delete scenes draw too. Each row lists the helm
/// fixture's managed checkout, and the waiting row one terminal tab, which its Delete question names. The rows run on
/// the local host (the red laptop, inverted on the selected row) and on remotes (the cloud), with one launch of each
/// kind and shield: a guarded Claude launch (an identity color and the green shield), the fixture's Codex YOLO launch
/// (a grey mark and the amber slashed shield), a command with no agent asserted not YOLO (the Terminal mark), an older
/// Cursor launch with no recorded mode (the YOLO shield), a guarded Muse launch, and a session from before launch kinds
/// (the amber question mark).
fn fleet() -> [Fixture; 6] {
    let status = |state: &str| serde_json::json!({ "state": state });
    let agent = |harness: &str, permissions: serde_json::Value, program: &str| {
        serde_json::json!({
            "kind": "agent",
            "selection": { "harness": harness, "permissions": permissions },
            "start": [program, "{farhelm_args}"],
            "resume": null,
        })
    };
    let row = |key, title, state, ago| session_at_age(key, title, ago).status(status(state));
    const MINUTE: i64 = 60;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;
    [
        row("a", "Refactor the API client", "running", 5)
            .cwd("/home/user/src/api")
            .host(1)
            .launch(agent("claude", serde_json::json!("guarded"), "claude")),
        row("b", "Review the install docs", "waiting", 2 * MINUTE)
            .cwd("/home/user/src/docs")
            .tabs(1),
        row("c", "Fix the flaky upload test", "idle", 14 * MINUTE)
            .seen(Some(TEST_NOW - DAY))
            .cwd("/srv/ci/uploads")
            .launch(serde_json::json!({
                "kind": "command", "command": "./run-tests.sh", "yolo": false, "agent": null, "resume": null,
            })),
        row("d", "Update dependencies", "idle", 3 * HOUR)
            .cwd("/home/user/src/farhelm")
            .host(1)
            .launch(agent("cursor", serde_json::Value::Null, "cursor-agent")),
        row("f", "Benchmark on the build box", "running", DAY)
            .host(3)
            .stale()
            .cwd("/home/user/bench")
            .launch(agent("muse", serde_json::json!("guarded"), "muse")),
        row("e", "Release notes for 0.40", "exited", 26 * DAY)
            .status(serde_json::json!({ "state": "exited", "exit_code": null }))
            .annotation("stopped by user")
            .cwd("/home/user/src/farhelm")
            .launch(serde_json::json!({
                "kind": "legacy", "invocation": "codex", "agent_kind": "codex", "resume_template": null,
            })),
    ]
}

/// What a session list scene does once its list has drawn a frame: open a menu or ask a question, which need the
/// anchors that frame recorded, or start work. Taken by the first frame that finds it, which runs it once that frame
/// is done.
type AfterDrawn = fn(&Entity<SessionList>, &SceneState, &mut Window, &mut App);

/// What a scene does once its frame has been captured: end fixture work it left pending on purpose, so the capture
/// shows the pending state and the scene still finishes cleanly.
type AfterCapture = fn(&SceneState);

/// Make the fleet's list, and run `after` on it once it has drawn.
fn session_list_then(state: &SceneState, after: AfterDrawn, cx: &mut App) {
    session_list_scene(state, &fleet(), cx);
    state.after.set(Some(after));
}

/// [`session_lists`], and the scene's [`AfterDrawn`] once the list has rows to anchor to.
fn session_lists_then(state: &SceneState, window: &mut Window, cx: &mut App) -> AnyElement {
    defer_after(state, window, cx);
    session_lists(state, window, cx)
}

/// Run the scene's [`AfterDrawn`], if it has one left, after this frame: by then the list has drawn under its UI
/// session, with rows to anchor to.
fn defer_after(state: &SceneState, window: &mut Window, cx: &mut App) {
    let list = state.lists.borrow().first().cloned();
    if let (Some(list), Some(after)) = (list, state.after.take()) {
        let staged = state.clone();
        window.defer(cx, move |window, cx| after(&list, &staged, window, cx));
    }
}

/// A scene's one remaining step (opening a menu, scrolling a dialog), kept among the scene's kept values until
/// a frame makes it possible. It runs once: run on every frame, its own redraw would ask for the next frame forever.
/// A step that checks its result on the next frame belongs behind this guard too; retrying the action until the result
/// shows is the same loop. [`MAX_SCENE_RENDERS`] turns such a loop into a failed scene rather than a hung renderer.
struct Pending(Cell<bool>);

/// Whether the scene's [`Pending`] step is still to run, marking it run.
fn take_pending(state: &SceneState) -> bool {
    state
        .keep
        .borrow()
        .iter()
        .find_map(|kept| kept.downcast_ref::<Pending>())
        .is_some_and(|pending| pending.0.replace(false))
}

/// The session list a scene's setup made, in a column of the sidebar's width and surface.
fn session_lists(state: &SceneState, _: &mut Window, cx: &mut App) -> AnyElement {
    session_lists_at(state, px(394.), cx)
}

/// Give both group headers and the loose row below them room in the sidebar's viewport.
fn session_list_groups(state: &SceneState, _: &mut Window, cx: &mut App) -> AnyElement {
    session_lists_at(state, px(496.), cx)
}

/// The session list a scene's setup made, in a column of the sidebar's width and surface, `height` tall.
fn session_lists_at(state: &SceneState, height: Pixels, cx: &mut App) -> AnyElement {
    let palette = theme::palette(cx);
    div()
        .w(theme::metrics::SIDEBAR_WIDTH)
        .h(height)
        .bg(theme::color(palette.bg_1))
        .text_color(theme::color(palette.fg_0))
        .children(state.lists.borrow().iter().cloned())
        .into_any_element()
}

/// Every golden scene. A slice, one scene per entry, so that a new scene only adds lines (the shape
/// `docs/gpui/foundation-ownership.md` asks of the lists areas append to). A length in the type changed with every
/// addition, and during two rebases jj's automatic merge left that length wrong without a conflict marker; both were
/// caught and fixed by hand before building.
static SCENES: &[Scene] = &[
    Scene {
        name: "direct-agent-idle",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Idle, cx),
    },
    Scene {
        name: "direct-agent-idle-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Idle, cx),
    },
    Scene {
        name: "direct-agent-listening",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Listening, cx),
    },
    Scene {
        name: "direct-agent-listening-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Listening, cx),
    },
    Scene {
        name: "direct-agent-upload",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Upload, cx),
    },
    Scene {
        name: "direct-agent-upload-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Upload, cx),
    },
    Scene {
        name: "direct-agent-typed",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Typed, cx),
    },
    Scene {
        name: "direct-agent-typed-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Typed, cx),
    },
    Scene {
        name: "direct-agent-voice",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Voice, cx),
    },
    Scene {
        name: "direct-agent-voice-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Voice, cx),
    },
    Scene {
        name: "direct-agent-voice-expanded",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceExpanded, cx),
    },
    Scene {
        name: "direct-agent-voice-expanded-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceExpanded, cx),
    },
    Scene {
        name: "direct-agent-voice-closed",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceClosed, cx),
    },
    Scene {
        name: "direct-agent-voice-closed-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceClosed, cx),
    },
    Scene {
        name: "direct-agent-voice-open",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceOpen, cx),
    },
    Scene {
        name: "direct-agent-voice-open-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceOpen, cx),
    },
    Scene {
        name: "direct-agent-voice-mixed",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceMixed, cx),
    },
    Scene {
        name: "direct-agent-voice-mixed-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceMixed, cx),
    },
    Scene {
        name: "direct-agent-voice-edited",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceEdited, cx),
    },
    Scene {
        name: "direct-agent-voice-edited-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceEdited, cx),
    },
    Scene {
        name: "direct-agent-voice-queued",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceQueued, cx),
    },
    Scene {
        name: "direct-agent-voice-queued-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceQueued, cx),
    },
    Scene {
        name: "direct-agent-voice-reconnected",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceReconnected, cx),
    },
    Scene {
        name: "direct-agent-voice-reconnected-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceReconnected, cx),
    },
    Scene {
        name: "direct-agent-sending",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Sending, cx),
    },
    Scene {
        name: "direct-agent-sending-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Sending, cx),
    },
    Scene {
        name: "direct-agent-prompt",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Prompt, cx),
    },
    Scene {
        name: "direct-agent-prompt-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Prompt, cx),
    },
    Scene {
        name: "direct-agent-thinking",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Thinking, cx),
    },
    Scene {
        name: "direct-agent-thinking-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Thinking, cx),
    },
    Scene {
        name: "direct-agent-parallel",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Parallel, cx),
    },
    Scene {
        name: "direct-agent-parallel-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Parallel, cx),
    },
    Scene {
        name: "direct-agent-reads",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Reads, cx),
    },
    Scene {
        name: "direct-agent-reads-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Reads, cx),
    },
    Scene {
        name: "direct-agent-approval",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Approval, cx),
    },
    Scene {
        name: "direct-agent-approval-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Approval, cx),
    },
    Scene {
        name: "direct-agent-voice-approval",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceApproval, cx),
    },
    Scene {
        name: "direct-agent-voice-approval-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::VoiceApproval, cx),
    },
    Scene {
        name: "direct-agent-running",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Running, cx),
    },
    Scene {
        name: "direct-agent-running-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Running, cx),
    },
    Scene {
        name: "direct-agent-failure",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Failure, cx),
    },
    Scene {
        name: "direct-agent-failure-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Failure, cx),
    },
    Scene {
        name: "direct-agent-edit",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Edit, cx),
    },
    Scene {
        name: "direct-agent-edit-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Edit, cx),
    },
    Scene {
        name: "direct-agent-reply",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Reply, cx),
    },
    Scene {
        name: "direct-agent-reply-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Reply, cx),
    },
    Scene {
        name: "direct-agent-reconnected",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Reconnected, cx),
    },
    Scene {
        name: "direct-agent-reconnected-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Reconnected, cx),
    },
    Scene {
        name: "direct-agent-aged",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Aged, cx),
    },
    Scene {
        name: "direct-agent-aged-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Aged, cx),
    },
    Scene {
        name: "direct-agent-commands",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Commands, cx),
    },
    Scene {
        name: "direct-agent-commands-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Commands, cx),
    },
    Scene {
        name: "direct-agent-table",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Plans, cx),
    },
    Scene {
        name: "direct-agent-table-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Plans, cx),
    },
    Scene {
        name: "direct-agent-work-live",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkLive, cx),
    },
    Scene {
        name: "direct-agent-work-live-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkLive, cx),
    },
    Scene {
        name: "direct-agent-work-retry",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkRetry, cx),
    },
    Scene {
        name: "direct-agent-work-retry-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkRetry, cx),
    },
    Scene {
        name: "direct-agent-work-done",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkDone, cx),
    },
    Scene {
        name: "direct-agent-work-done-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkDone, cx),
    },
    Scene {
        name: "direct-agent-work-open",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkOpen, cx),
    },
    Scene {
        name: "direct-agent-work-open-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkOpen, cx),
    },
    Scene {
        name: "direct-agent-work-split",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkSplit, cx),
    },
    Scene {
        name: "direct-agent-work-split-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkSplit, cx),
    },
    Scene {
        name: "direct-agent-work-failure",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkFailure, cx),
    },
    Scene {
        name: "direct-agent-work-failure-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkFailure, cx),
    },
    Scene {
        name: "direct-agent-work-clean",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkClean, cx),
    },
    Scene {
        name: "direct-agent-work-clean-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkClean, cx),
    },
    Scene {
        name: "direct-agent-work-chat",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkChat, cx),
    },
    Scene {
        name: "direct-agent-work-chat-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::WorkChat, cx),
    },
    Scene {
        name: "direct-agent-claude-question",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::ClaudeQuestion, cx),
    },
    Scene {
        name: "direct-agent-claude-question-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::ClaudeQuestion, cx),
    },
    Scene {
        name: "direct-agent-question",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Question, cx),
    },
    Scene {
        name: "direct-agent-question-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::Question, cx),
    },
    Scene {
        name: "direct-agent-question-both",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionBoth, cx),
    },
    Scene {
        name: "direct-agent-question-both-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionBoth, cx),
    },
    Scene {
        name: "direct-agent-question-draft",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionDraft, cx),
    },
    Scene {
        name: "direct-agent-question-draft-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionDraft, cx),
    },
    Scene {
        name: "direct-agent-question-batch",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionBatch, cx),
    },
    Scene {
        name: "direct-agent-question-batch-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionBatch, cx),
    },
    Scene {
        name: "direct-agent-question-review",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionReview, cx),
    },
    Scene {
        name: "direct-agent-question-review-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionReview, cx),
    },
    Scene {
        name: "direct-agent-question-answered",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionAnswered, cx),
    },
    Scene {
        name: "direct-agent-question-answered-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionAnswered, cx),
    },
    Scene {
        name: "direct-agent-question-opened",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionOpened, cx),
    },
    Scene {
        name: "direct-agent-question-opened-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionOpened, cx),
    },
    Scene {
        name: "direct-agent-question-withdrawn",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            direct_agent::setup(state, direct_agent::Frame::QuestionWithdrawn, cx)
        },
    },
    Scene {
        name: "direct-agent-question-withdrawn-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            direct_agent::setup(state, direct_agent::Frame::QuestionWithdrawn, cx)
        },
    },
    Scene {
        name: "direct-agent-question-large",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionLarge, cx),
    },
    Scene {
        name: "direct-agent-question-large-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::QuestionLarge, cx),
    },
    Scene {
        name: "direct-agent-prompt-opening",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::PromptOpening, cx),
    },
    Scene {
        name: "direct-agent-prompt-opening-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::PromptOpening, cx),
    },
    Scene {
        name: "direct-agent-prompt-working",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::PromptWorking, cx),
    },
    Scene {
        name: "direct-agent-prompt-working-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::PromptWorking, cx),
    },
    Scene {
        name: "direct-agent-wait-current-step",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::CurrentStep,
                at: 24_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-wait-current-step-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::CurrentStep,
                at: 24_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-wait-turn-end",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::TurnEnd,
                at: 24_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-wait-turn-end-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::TurnEnd,
                at: 24_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-wait-not-picked-up",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::NotPickedUp,
                at: 14_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-wait-not-picked-up-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::NotPickedUp,
                at: 14_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-wait-blocked",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::Blocked,
                at: 12_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-wait-blocked-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::Blocked,
                at: 12_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-wait-unconfirmed",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::Unconfirmed,
                at: 24_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-wait-unconfirmed-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            let moment = pickup::Moment {
                scene: pickup::Scene::Unconfirmed,
                at: 24_000,
            };
            direct_agent::setup(state, direct_agent::Frame::Pickup(moment), cx)
        },
    },
    Scene {
        name: "direct-agent-prompt-keyboard-preview",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::ModelKeyboard, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-unavailable-preview",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::ModelUnavailable, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-duringwork-preview",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::ModelDuringWork, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-codex-wide",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionPreview, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-codex-compact",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionPreview, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-bypass-wide",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionBypass, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-bypass-compact",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionBypass, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-slash-wide",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionSlash, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-slash-compact",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionSlash, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-agy-slash-wide",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionAgySlash, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-agy-slash-compact",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionAgySlash, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-agy-after-wide",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionAgyAfter, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-agy-after-compact",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionAgyAfter, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-agy-clear-wide",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionAgyClear, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-agy-clear-compact",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionAgyClear, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-codex-clear-wide",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionCodexClear, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-codex-clear-compact",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionCodexClear, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-pending-wide",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionStaged, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-pending-compact",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionStaged, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-unavailable",
        size: (414., 680.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionUnavailable, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-permission-no-match",
        size: (414., 680.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::PermissionNoMatch, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-model-preview",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::ModelPreview, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-model-compact-preview",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::ModelPreview, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-effort-wide-preview",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::EffortPreview, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-effort-preview",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::EffortPreview, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-codex-effort-preview",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::CodexEffort, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-codex-effort-compact-preview",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::CodexEffort, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-antigravity-model-preview",
        size: (1074., 944.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::AntigravityModel, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-antigravity-model-compact-preview",
        size: (414., 1004.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::AntigravityModel, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-scroll-preview",
        size: (414., 584.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::ScrolledModels, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-scroll-compact-preview",
        size: (344., 364.),
        draw: direct_agent::draw,
        setup: |state, window, cx| {
            window.set_driver_enabled(true);
            direct_agent::setup(state, direct_agent::Frame::ScrolledModels, cx);
        },
    },
    Scene {
        name: "direct-agent-prompt-switch",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::PromptSwitch, cx),
    },
    Scene {
        name: "direct-agent-prompt-unconfirmed-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| {
            direct_agent::setup(state, direct_agent::Frame::PromptUnconfirmed, cx)
        },
    },
    Scene {
        name: "direct-agent-prompt-finished",
        size: direct_agent::NORMAL,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::PromptFinished, cx),
    },
    Scene {
        name: "direct-agent-prompt-finished-compact",
        size: direct_agent::COMPACT,
        draw: direct_agent::draw,
        setup: |state, _, cx| direct_agent::setup(state, direct_agent::Frame::PromptFinished, cx),
    },
    Scene {
        name: "buttons",
        size: (560., 152.),
        draw: buttons,
        setup: no_setup,
    },
    Scene {
        name: "solid-button-primary-hover",
        size: (560., 152.),
        draw: buttons,
        setup: |_, window, cx| solid_button_pointer_at("primary", false, window, cx),
    },
    Scene {
        name: "solid-button-primary-held",
        size: (560., 152.),
        draw: buttons,
        setup: |_, window, cx| solid_button_pointer_at("primary", true, window, cx),
    },
    Scene {
        name: "solid-button-danger-hover",
        size: (560., 152.),
        draw: buttons,
        setup: |_, window, cx| solid_button_pointer_at("danger", false, window, cx),
    },
    Scene {
        name: "solid-button-danger-held",
        size: (560., 152.),
        draw: buttons,
        setup: |_, window, cx| solid_button_pointer_at("danger", true, window, cx),
    },
    Scene {
        name: "text-input",
        size: (320., 64.),
        draw: text_input,
        setup: text_input_setup,
    },
    Scene {
        name: "text-input-line-breaks",
        size: (320., 140.),
        draw: kept_line_breaks,
        setup: kept_line_breaks_setup,
    },
    Scene {
        name: "checkbox",
        size: (360., 48.),
        draw: checkboxes,
        setup: no_setup,
    },
    Scene {
        name: "switch",
        size: (700., 48.),
        draw: switches,
        setup: no_setup,
    },
    Scene {
        name: "command-well",
        size: (600., 200.),
        draw: command_wells,
        setup: no_setup,
    },
    Scene {
        name: "text-input-growing",
        size: (620., 300.),
        draw: growing,
        setup: growing_setup,
    },
    Scene {
        name: "dialog",
        size: (540., 300.),
        draw: dialog,
        setup: no_setup,
    },
    Scene {
        name: "dialog-footer-tooltip",
        size: (540., 340.),
        draw: dialog,
        setup: dialog_footer_help_setup,
    },
    Scene {
        name: "dialog-list-tooltip",
        size: (620., 340.),
        draw: dialog_list_help,
        setup: dialog_list_help_setup,
    },
    Scene {
        name: "dialog-notices-stop",
        size: (540., 340.),
        draw: dialog_notices_stop,
        setup: focus_ring_setup,
    },
    Scene {
        name: "tooltip",
        size: (400., 140.),
        draw: tooltip,
        setup: tooltip_setup,
    },
    Scene {
        name: "tooltip-paragraphs",
        size: (520., 320.),
        draw: tooltip_paragraphs,
        setup: tooltip_paragraphs_setup,
    },
    Scene {
        name: "tooltip-beside",
        size: (600., 160.),
        draw: tooltip_beside,
        setup: tooltip_beside_setup,
    },
    Scene {
        name: "focus-ring",
        size: (260., 64.),
        draw: focus_ring,
        setup: focus_ring_setup,
    },
    Scene {
        name: "divider-focus",
        size: (60., 152.),
        draw: divider_focus,
        setup: focus_ring_setup,
    },
    Scene {
        name: "custom-flags",
        size: (520., 300.),
        draw: custom_flags,
        setup: no_setup,
    },
    Scene {
        name: "segmented-control",
        size: (360., 170.),
        draw: segmented_control,
        setup: focus_ring_setup,
    },
    Scene {
        name: "radio-group",
        size: (300., 130.),
        draw: radio_group,
        setup: no_setup,
    },
    Scene {
        name: "radio-group-variants",
        size: (560., 420.),
        draw: radio_group_variants,
        setup: focus_ring_setup,
    },
    Scene {
        name: "popover",
        size: (340., 200.),
        draw: popover,
        setup: popover_setup,
    },
    Scene {
        name: "prompt",
        size: (560., 320.),
        draw: empty,
        setup: prompt_setup,
    },
    Scene {
        name: "prompt-host-text",
        size: (560., 320.),
        draw: empty,
        setup: prompt_host_text_setup,
    },
    Scene {
        name: "prompt-body",
        size: (640., 440.),
        draw: empty,
        setup: prompt_body_setup,
    },
    Scene {
        name: "anchored-prompt",
        size: (340., 190.),
        draw: anchored_prompt,
        setup: anchored_prompt_setup,
    },
    Scene {
        name: "inline-prompt",
        size: (1000., 300.),
        draw: inline_prompt,
        setup: inline_prompt_setup,
    },
    Scene {
        name: "host-text",
        size: (420., 500.),
        draw: host_text,
        setup: no_setup,
    },
    Scene {
        name: "notice-banner",
        size: (760., 128.),
        draw: notice_banner,
        setup: focus_ring_setup,
    },
    Scene {
        name: "interrupted-upload-notices",
        size: (920., 176.),
        draw: interrupted_upload_notices,
        setup: no_setup,
    },
    Scene {
        name: "kept-recording-notices",
        size: (920., 164.),
        draw: kept_recording_notices,
        setup: no_setup,
    },
    Scene {
        name: "ended-download-notices",
        size: (920., 176.),
        draw: ended_download_notices,
        setup: no_setup,
    },
    Scene {
        name: "restored-notice-stack",
        size: (704., 424.),
        draw: restored_notice_stack,
        setup: no_setup,
    },
    Scene {
        name: "upgrade-highlights-opt-out-notice",
        size: (760., 72.),
        draw: upgrade_highlights_opt_out_notice,
        setup: no_setup,
    },
    // Keep the grant explanations and the entire answer bar in view, including where both wrap.
    // Only approval-more-below deliberately gives the card too little height.
    Scene {
        name: "approval-card",
        size: (684., 620.),
        draw: approval_card,
        setup: no_setup,
    },
    Scene {
        name: "approval-card-narrow",
        size: (308., 1200.),
        draw: approval_card_narrow,
        setup: no_setup,
    },
    Scene {
        name: "approval-yolo-actions",
        size: (1088., 824.),
        draw: approval_yolo_actions,
        setup: no_setup,
    },
    Scene {
        name: "approval-shell-template",
        size: (684., 630.),
        draw: shell_template_approval,
        setup: no_setup,
    },
    Scene {
        name: "approval-template-unavailable-permission",
        size: (684., 630.),
        draw: unavailable_template_permission,
        setup: no_setup,
    },
    Scene {
        name: "approval-hidden-text",
        size: (544., 840.),
        draw: approval_hidden_text,
        setup: no_setup,
    },
    Scene {
        name: "approval-more-below",
        size: (684., 324.),
        draw: approval_more_below,
        setup: no_setup,
    },
    Scene {
        name: "terminal-styles",
        size: (380., 200.),
        draw: terminals,
        setup: terminal_styles_setup,
    },
    Scene {
        name: "terminal-wide-glyphs",
        size: (340., 192.),
        draw: terminals,
        setup: terminal_wide_glyphs_setup,
    },
    Scene {
        name: "terminal-cursors",
        size: (380., 80.),
        draw: terminals,
        setup: terminal_cursors_setup,
    },
    Scene {
        name: "terminal-status",
        size: (444., 336.),
        draw: attached_terminals,
        setup: terminal_status_setup,
    },
    Scene {
        name: "terminal-cut-session-row",
        size: (520., 260.),
        draw: terminal_cut_row,
        setup: terminal_cut_row_setup,
    },
    Scene {
        name: "terminal-tab-overflow",
        size: (600., 110.),
        draw: terminal_tab_overflow,
        setup: terminal_tab_overflow_setup,
    },
    Scene {
        name: "terminal-tab-overflow-menu",
        size: (600., 940.),
        draw: terminal_tab_overflow_menu,
        setup: terminal_tab_overflow_menu_setup,
    },
    Scene {
        name: "terminal-file-disclosures",
        size: (420., 260.),
        draw: terminal_file_disclosures,
        setup: no_setup,
    },
    Scene {
        name: "terminal-link-disclosures",
        size: (480., 600.),
        draw: terminal_link_disclosures,
        setup: no_setup,
    },
    Scene {
        name: "terminal-covered-link",
        size: (784., 444.),
        draw: terminal_covered_link,
        setup: terminal_covered_link_setup,
    },
    Scene {
        name: "sequence-pill",
        size: (680., 240.),
        draw: sequence_pill,
        setup: sequence_pill_setup,
    },
    Scene {
        name: "terminal-delete-scrim",
        size: (444., 174.),
        draw: terminal_delete_scrim,
        setup: terminal_delete_scrim_setup,
    },
    Scene {
        name: "session-interrupted-card",
        size: (1036., 398.),
        draw: session_interrupted_cards,
        setup: no_setup,
    },
    Scene {
        name: "session-missing-terminal-card",
        size: (1036., 324.),
        draw: session_missing_terminal_cards,
        setup: no_setup,
    },
    Scene {
        name: "session-unavailable",
        size: (1548., 348.),
        draw: session_unavailable_cards,
        setup: no_setup,
    },
    Scene {
        name: "session-environment-unavailable",
        size: (1548., 348.),
        draw: environment_unavailable_cards,
        setup: environment_unavailable_setup,
    },
    Scene {
        name: "ssh-sign-in-code",
        size: (970., 522.),
        draw: sign_in_surfaces,
        setup: sign_in_code,
    },
    Scene {
        name: "ssh-sign-in-duo",
        size: (970., 522.),
        draw: sign_in_surfaces,
        setup: sign_in_duo,
    },
    Scene {
        name: "ssh-sign-in-host-key",
        size: (970., 522.),
        draw: sign_in_surfaces,
        setup: sign_in_host_key,
    },
    Scene {
        name: "ssh-sign-in-notice",
        size: (970., 522.),
        draw: sign_in_surfaces,
        setup: sign_in_notice,
    },
    Scene {
        name: "ssh-sign-in-link",
        size: (970., 522.),
        draw: sign_in_surfaces,
        setup: sign_in_link,
    },
    Scene {
        name: "ssh-sign-in-needed",
        size: (970., 522.),
        draw: sign_in_surfaces,
        setup: sign_in_needed,
    },
    Scene {
        name: "attention-cue-flight",
        size: (640., 310.),
        draw: cue_target,
        setup: cue_in_flight,
    },
    Scene {
        name: "attention-cue-flash",
        size: (640., 310.),
        draw: cue_target,
        setup: cue_flash,
    },
    Scene {
        name: "session-toolbar",
        // macOS needs room for two 48-point title bands, the 12-point gap, and 24 points of padding.
        size: (
            1428.,
            if crate::desktop::title_band::ON {
                140.
            } else {
                104.
            },
        ),
        draw: session_toolbar,
        setup: session_toolbar_setup,
    },
    Scene {
        name: "voice-input",
        size: (640., 870.),
        draw: voice_input,
        setup: no_setup,
    },
    Scene {
        name: "session-details-bar",
        size: (644., 368.),
        draw: session_details_bars,
        setup: session_details_bar_setup,
    },
    Scene {
        name: "session-hook-setup-hint",
        size: (780., 150.),
        draw: hook_setup_hint,
        setup: no_setup,
    },
    Scene {
        name: "session-flag-agent-trust-hints",
        size: (780., 240.),
        draw: flag_agent_trust_hints,
        setup: no_setup,
    },
    Scene {
        name: "session-claude-trust-hint",
        size: (780., 150.),
        draw: claude_trust_hint,
        setup: no_setup,
    },
    Scene {
        name: "session-details-copy-warning",
        size: (644., 102.),
        draw: session_details_copy_warning,
        setup: session_details_copy_warning_setup,
    },
    Scene {
        name: "session-list",
        size: (420., 418.),
        draw: session_lists,
        setup: session_list_setup,
    },
    Scene {
        name: "session-list-guarded-replace",
        size: (420., 620.),
        draw: session_list_guarded_replace,
        setup: session_list_guarded_replace_setup,
    },
    Scene {
        name: "session-row-hover-beside",
        size: (800., 418.),
        draw: session_lists_beside,
        setup: session_row_hover_setup,
    },
    Scene {
        name: "muted-waiting-dot-hover",
        size: (800., 418.),
        draw: session_lists_beside,
        setup: muted_waiting_dot_hover_setup,
    },
    Scene {
        name: "host-rail-hover-beside",
        size: (800., 560.),
        draw: session_lists_beside,
        setup: host_rail_hover_setup,
    },
    Scene {
        name: "session-summary-card",
        size: (800., 418.),
        draw: session_lists_beside,
        setup: session_summary_card_setup,
    },
    Scene {
        name: "session-list-selected-stale",
        size: (420., 418.),
        draw: session_lists,
        setup: session_list_selected_stale_setup,
    },
    Scene {
        name: "session-list-empty",
        size: (420., 418.),
        draw: session_lists,
        setup: session_list_empty_setup,
    },
    Scene {
        name: "session-list-compact",
        size: (420., 418.),
        draw: session_lists,
        setup: session_list_compact_setup,
    },
    Scene {
        name: "session-list-pinned",
        size: (420., 418.),
        draw: session_lists,
        setup: session_list_pinned_setup,
    },
    Scene {
        name: "session-list-groups",
        size: (420., 520.),
        draw: session_list_groups,
        setup: session_list_groups_setup,
    },
    Scene {
        name: "host-rail-status",
        size: (420., 700.),
        draw: host_rail_lists,
        setup: host_rail_status_setup,
    },
    Scene {
        name: "session-list-marked",
        size: (420., 418.),
        draw: session_lists_then,
        setup: session_list_marked_setup,
    },
    Scene {
        name: "session-row-menu",
        // The app's minimum window height, so the whole menu shows, Delete last, since Clone and Replace with joined
        // it; wide enough, with the sidebar centred, for the menu beside it, where it opens, rather than pushed back
        // over the list by the window's edge.
        size: (920., 560.),
        draw: session_lists_then,
        setup: session_row_menu_setup,
    },
    Scene {
        name: "open-session-row-menu",
        // Keep the last command visible so the capture shows Delete's full Linux shortcut.
        size: (920., 680.),
        draw: session_lists_then,
        setup: open_session_row_menu_setup,
    },
    Scene {
        name: "quick-switcher-sessions",
        // At the dialog's 75% cap this leaves all six statuses visible.
        size: (960., 900.),
        draw: quick_switcher_scene,
        setup: quick_switcher_recent_setup,
    },
    Scene {
        name: "quick-switcher-query",
        size: (920., 560.),
        draw: quick_switcher_scene,
        setup: quick_switcher_query_setup,
    },
    Scene {
        name: "quick-switcher-templates",
        size: (920., 560.),
        draw: quick_switcher_scene,
        setup: quick_switcher_templates_setup,
    },
    Scene {
        name: "quick-switcher-custom-agents",
        size: (920., 560.),
        draw: quick_switcher_scene,
        setup: custom_agent_switcher_setup,
    },
    Scene {
        name: "downloads",
        size: (820., 560.),
        draw: session_lists_then,
        setup: downloads_setup,
    },
    Scene {
        name: "notices-empty",
        size: (820., 560.),
        draw: session_lists_then,
        setup: notices_empty_setup,
    },
    Scene {
        name: "notices-bell-loud",
        size: (420., 418.),
        draw: session_lists_then,
        setup: notices_bell_loud_setup,
    },
    Scene {
        name: "notices-alerting",
        size: (820., 560.),
        draw: session_lists_then,
        setup: notices_alerting_setup,
    },
    Scene {
        name: "notices-announcements-refused",
        size: (820., 560.),
        draw: session_lists_then,
        setup: notices_announcements_refused_setup,
    },
    Scene {
        name: "help-menu",
        // The app's minimum window height. On Linux the menu, with Open-Source Notices last, is a few pixels taller
        // than that window allows, so this shows it at its cap (the window's height less 16 pixels), scrolled to its
        // top; the macOS menu fits.
        size: (420., 560.),
        draw: session_lists_then,
        setup: help_menu_setup,
    },
    Scene {
        name: "help-menu-announcements-hover",
        size: (1050., 640.),
        draw: session_lists_then,
        setup: help_menu_announcements_hover_setup,
    },
    Scene {
        name: "session-bell-list",
        // Wide and tall enough for the whole list beside the sidebar, which the scene centres.
        size: (960., 680.),
        draw: session_lists_then,
        setup: session_bell_list_setup,
    },
    Scene {
        name: "row-delete-confirmation",
        // Wide enough, with the sidebar centred, for the question beside it, where it opens from the row's menu button.
        size: (1000., 418.),
        draw: session_lists_then,
        setup: row_delete_confirmation_setup,
    },
    Scene {
        name: "environment-delete-confirmation",
        size: (1000., 418.),
        draw: session_lists_then,
        setup: environment_delete_confirmation_setup,
    },
    Scene {
        name: "tab-only-stop-confirmation",
        size: (1000., 418.),
        draw: session_lists_then,
        setup: tab_only_stop_confirmation_setup,
    },
    Scene {
        name: "environment-tab-only-stop-confirmation",
        size: (1000., 512.),
        draw: session_lists,
        setup: environment_tab_only_stop_confirmation_setup,
    },
    Scene {
        name: "stop-while-launching-confirmation",
        size: (1000., 418.),
        draw: session_lists_then,
        setup: stop_while_launching_setup,
    },
    Scene {
        name: "session-list-deleting",
        size: (420., 418.),
        draw: session_lists_then,
        setup: session_list_deleting_setup,
    },
    Scene {
        name: "stop-and-suspend-outcomes",
        size: (1040., 394.),
        draw: stop_and_suspend_outcomes,
        setup: stop_and_suspend_outcomes_setup,
    },
    Scene {
        name: "announcements-dialog",
        size: (640., 520.),
        draw: empty,
        setup: announcements_dialog_setup,
    },
    Scene {
        name: "welcome-dialog",
        size: (900., 620.),
        draw: welcome_pane,
        setup: welcome_dialog_setup,
    },
    Scene {
        name: "welcome-empty-pane",
        // The desktop's initial content size plus the scene ground's inset.
        size: (1124., 784.),
        draw: welcome_pane,
        setup: welcome_pane_setup,
    },
    Scene {
        name: "welcome-empty-pane-narrow",
        // The desktop's 720×560 floor plus the scene ground's 12-pixel inset on each side.
        size: (744., 584.),
        draw: welcome_pane,
        setup: welcome_pane_setup,
    },
    Scene {
        name: "whats-new-dialog",
        size: (780., 540.),
        draw: empty,
        setup: whats_new_dialog_setup,
    },
    Scene {
        name: "rename-dialog",
        size: (560., 320.),
        draw: empty,
        setup: rename_dialog_setup,
    },
    Scene {
        name: "rename-group-dialog",
        size: (560., 320.),
        draw: empty,
        setup: rename_group_dialog_setup,
    },
    Scene {
        name: "new-group-dialog",
        size: (560., 320.),
        draw: empty,
        setup: new_group_dialog_setup,
    },
    Scene {
        name: "feedback-dialog",
        size: (600., 580.),
        draw: empty,
        setup: feedback_dialog_setup,
    },
    Scene {
        name: "feedback-dialog-reuse",
        size: (600., 620.),
        draw: empty,
        setup: feedback_dialog_reuse_setup,
    },
    Scene {
        name: "keyboard-shortcuts-dialog",
        size: (700., 1020.),
        draw: empty,
        setup: keyboard_shortcuts_dialog_setup,
    },
    Scene {
        name: "host-filter-empty",
        size: (420., 418.),
        draw: session_lists_then,
        setup: host_filter_empty_setup,
    },
    Scene {
        name: "session-status-segments",
        size: (420., 418.),
        draw: session_lists_then,
        setup: session_status_segments_setup,
    },
    Scene {
        name: "filter-empty-both-links",
        size: (420., 418.),
        draw: session_lists_then,
        setup: filter_empty_both_links_setup,
    },
    Scene {
        name: "select",
        size: (560., 64.),
        draw: selects,
        setup: no_setup,
    },
    Scene {
        name: "select-open",
        size: (260., 240.),
        draw: select_open,
        setup: select_open_setup,
    },
    Scene {
        name: "templates-dialog",
        size: (1010., 600.),
        draw: empty,
        setup: templates_dialog_setup,
    },
    Scene {
        name: "template-editor",
        size: (1010., 940.),
        draw: empty,
        setup: template_editor_setup,
    },
    Scene {
        name: "template-generic-agent-refusal",
        size: (900., 720.),
        draw: empty,
        setup: template_generic_agent_refusal_setup,
    },
    Scene {
        name: "template-custom-yolo-refusal",
        size: (1010., 940.),
        draw: empty,
        setup: template_custom_yolo_refusal_setup,
    },
    Scene {
        name: "template-literal-effort",
        size: (1010., 940.),
        draw: empty,
        setup: template_literal_effort_setup,
    },
    Scene {
        name: "template-literal-effort-refusal",
        size: (1010., 940.),
        draw: empty,
        setup: template_literal_effort_refusal_setup,
    },
    Scene {
        name: "template-invalid-custom-model",
        size: (1010., 940.),
        draw: empty,
        setup: template_invalid_custom_model_setup,
    },
    Scene {
        name: "template-destination-editor",
        // Show the optional fields and their actions together in the scrolling editor.
        size: (1010., 1140.),
        draw: empty,
        setup: template_destination_editor_setup,
    },
    Scene {
        name: "template-wrapper-help",
        size: (1010., 1140.),
        draw: empty,
        setup: template_wrapper_help_setup,
    },
    Scene {
        name: "template-shell-permissions",
        size: (1010., 900.),
        draw: empty,
        setup: shell_template_setup,
    },
    Scene {
        name: "template-number-menu",
        size: (1010., 940.),
        draw: template_number_menu_scene,
        setup: template_number_menu_setup,
    },
    Scene {
        name: "launcher-new",
        // The dialog caps its height relative to the window. Leave enough room to see the prompt guidance alongside
        // the destination and agent controls in one capture.
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_new_setup,
    },
    Scene {
        name: "launcher-resuming-host",
        size: (940., 540.),
        draw: session_lists_then,
        setup: launcher_wake_setup,
    },
    Scene {
        name: "launcher-checkout-on-suspended-host",
        size: (1080., 900.),
        draw: session_lists_then,
        setup: launcher_waking_checkout_setup,
    },
    Scene {
        name: "launcher-checkout-on-unverified-host",
        size: (1080., 900.),
        draw: session_lists_then,
        setup: unverified_checkout_setup,
    },
    Scene {
        name: "launcher-checkout-preview-wake-refusal",
        size: (1080., 900.),
        draw: session_lists_then,
        setup: failed_checkout_setup,
    },
    Scene {
        name: "launcher-managed-checkout",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_managed_checkout_setup,
    },
    Scene {
        name: "launcher-managed-checkout-narrow",
        size: (720., 900.),
        draw: session_lists_then,
        setup: launcher_managed_checkout_setup,
    },
    Scene {
        name: "launcher-repository-history-failure",
        size: (1080., 900.),
        draw: session_lists_then,
        setup: launcher_repository_history_failure_setup,
    },
    Scene {
        name: "launcher-host-menu",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_host_menu_setup,
    },
    Scene {
        name: "launcher-new-container",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_container_setup,
    },
    Scene {
        name: "launcher-container-lingering",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_container_lingering_setup,
    },
    Scene {
        name: "launcher-container-checkout-refusal",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_container_checkout_refusal_setup,
    },
    Scene {
        name: "launcher-new-sandbox-checkout",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_sandbox_checkout_setup,
    },
    Scene {
        name: "launcher-new-sandbox-builds",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_sandbox_builds_setup,
    },
    Scene {
        name: "launcher-new-sandbox-setup",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_sandbox_setup_setup,
    },
    Scene {
        name: "launcher-refusal-opens-settings",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_sandbox_refusal_setup,
    },
    Scene {
        name: "launch-progress",
        size: (640., 420.),
        draw: launch_progress,
        setup: no_setup,
    },
    Scene {
        name: "launcher-more-options",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_more_options_setup,
    },
    Scene {
        name: "launcher-custom-agent",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_custom_agent_setup,
    },
    Scene {
        name: "launcher-custom-escalation",
        size: (1080., 950.),
        draw: session_lists_then,
        setup: launcher_custom_escalation_setup,
    },
    Scene {
        name: "launcher-custom-effort-default",
        size: (1080., 950.),
        draw: session_lists_then,
        setup: launcher_custom_effort_default_setup,
    },
    Scene {
        name: "launcher-unavailable-custom-agent",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_unavailable_custom_agent_setup,
    },
    Scene {
        name: "launcher-agent-registration-loading",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: |state, window, cx| {
            launcher_custom_registration_setup(
                state,
                crate::launcher::draft::Tab::Agent,
                CustomListState::Loading,
                window,
                cx,
            )
        },
    },
    Scene {
        name: "launcher-agent-registration-unavailable",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: |state, window, cx| {
            launcher_custom_registration_setup(
                state,
                crate::launcher::draft::Tab::Agent,
                CustomListState::Unavailable,
                window,
                cx,
            )
        },
    },
    Scene {
        name: "launcher-agent-registration-deleted",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: |state, window, cx| {
            launcher_custom_registration_setup(
                state,
                crate::launcher::draft::Tab::Agent,
                CustomListState::Deleted,
                window,
                cx,
            )
        },
    },
    Scene {
        name: "launcher-command-registration-loading",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: |state, window, cx| {
            launcher_custom_registration_setup(
                state,
                crate::launcher::draft::Tab::Command,
                CustomListState::Loading,
                window,
                cx,
            )
        },
    },
    Scene {
        name: "launcher-command-registration-unavailable",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: |state, window, cx| {
            launcher_custom_registration_setup(
                state,
                crate::launcher::draft::Tab::Command,
                CustomListState::Unavailable,
                window,
                cx,
            )
        },
    },
    Scene {
        name: "launcher-command-registration-deleted",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: |state, window, cx| {
            launcher_custom_registration_setup(
                state,
                crate::launcher::draft::Tab::Command,
                CustomListState::Deleted,
                window,
                cx,
            )
        },
    },
    Scene {
        name: "launcher-renamed-custom-search",
        size: (1080., 950.),
        draw: session_lists_then,
        setup: launcher_renamed_custom_search_setup,
    },
    Scene {
        name: "launcher-deleted-custom-quick-launch",
        size: (1080., 1080.),
        draw: session_lists_then,
        setup: launcher_deleted_quick_launch_setup,
    },
    Scene {
        name: "launcher-incomplete-custom-quick-launch",
        size: (1080., 1080.),
        draw: session_lists_then,
        setup: launcher_incomplete_custom_quick_launch_setup,
    },
    Scene {
        name: "launcher-custom-recents",
        size: (1080., 950.),
        draw: session_lists_then,
        setup: launcher_custom_recents_setup,
    },
    Scene {
        name: "launcher-custom-recents-narrow",
        size: (720., 900.),
        draw: session_lists_then,
        setup: launcher_narrow_custom_recents_setup,
    },
    Scene {
        name: "launcher-recent-custom-flags",
        size: (1080., 950.),
        draw: session_lists_then,
        setup: |state, window, cx| launcher_recent_flags_setup(state, false, window, cx),
    },
    Scene {
        name: "launcher-recent-custom-flags-narrow",
        size: (720., 900.),
        draw: session_lists_then,
        setup: |state, window, cx| launcher_recent_flags_setup(state, true, window, cx),
    },
    Scene {
        name: "launcher-claude-setup",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_claude_setup,
    },
    Scene {
        name: "launcher-claude-setup-narrow",
        size: (720., 900.),
        draw: session_lists_then,
        setup: launcher_claude_setup,
    },
    Scene {
        name: "launcher-experimental-agent",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: |state, window, cx| launcher_experimental_setup(state, false, window, cx),
    },
    Scene {
        name: "launcher-experimental-agent-narrow",
        size: (720., 900.),
        draw: session_lists_then,
        setup: |state, window, cx| launcher_experimental_setup(state, true, window, cx),
    },
    Scene {
        name: "launcher-shell-wrapper",
        size: (1080., 1040.),
        draw: session_lists_then,
        setup: launcher_shell_wrapper_setup,
    },
    Scene {
        name: "launcher-shell-wrapper-note",
        size: (1080., 1040.),
        draw: session_lists_then,
        setup: launcher_shell_wrapper_note_setup,
    },
    Scene {
        name: "launcher-command-results",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_results_setup,
    },
    Scene {
        name: "launcher-typed-recent",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_recent_fill_setup,
    },
    Scene {
        name: "launcher-incomplete-template",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_incomplete_template_setup,
    },
    Scene {
        name: "launcher-template-save-after-undo",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_template_save_after_undo_setup,
    },
    Scene {
        name: "launcher-restart-with",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_restart_setup,
    },
    Scene {
        name: "launcher-restart-wake-refusal",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_restart_wake_setup,
    },
    Scene {
        name: "launcher-late-wake-failure",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_late_wake_failure_setup,
    },
    Scene {
        name: "launcher-held-host-help",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_held_host_help_setup,
    },
    Scene {
        name: "launcher-shell-help",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_shell_help_setup,
    },
    Scene {
        name: "launcher-custom-restart-blocked",
        size: (1080., 1040.),
        draw: session_lists_then,
        setup: launcher_custom_restart_blocked_setup,
    },
    Scene {
        name: "launcher-custom-restart-menu",
        size: (420., 420.),
        draw: launcher_custom_restart_menu,
        setup: launcher_custom_restart_menu_setup,
    },
    Scene {
        name: "launcher-replace-with",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_replace_setup,
    },
    Scene {
        name: "launcher-narrow",
        size: (720., 900.),
        draw: session_lists_then,
        setup: launcher_narrow_setup,
    },
    Scene {
        name: "launcher-stale-choice",
        size: (720., 900.),
        draw: session_lists_then,
        setup: launcher_stale_choice_setup,
    },
    Scene {
        name: "launcher-replace-yolo-question",
        size: (720., 560.),
        draw: session_lists_then,
        setup: launcher_replace_yolo_setup,
    },
    Scene {
        name: "launcher-yolo-question",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_yolo_setup,
    },
    Scene {
        name: "launcher-yolo-save-panel-refusal",
        size: (1080., 1280.),
        draw: session_lists_then,
        setup: launcher_yolo_save_panel_refusal_setup,
    },
    Scene {
        name: "launcher-yolo-setting-saved",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_yolo_setting_saved_setup,
    },
    Scene {
        name: "launcher-custom-yolo-question",
        size: (1080., 1160.),
        draw: session_lists_then,
        setup: launcher_custom_yolo_setup,
    },
    Scene {
        name: "launcher-hook-setup",
        size: (1080., 1040.),
        draw: session_lists_then,
        setup: launcher_hook_setup,
    },
    Scene {
        name: "template-launcher",
        // The card at its widest, near the window's top as the layer manager places it. Tall enough that the layer
        // manager's height cap (75% of the window) leaves all three rows in view, as the reference's taller window did.
        size: (800., 640.),
        draw: empty,
        setup: template_launcher_setup,
    },
    Scene {
        name: "template-leave-question",
        // Keep the reference window size so both the editor and the question over it are visible.
        size: (1010., 1000.),
        draw: template_leave_question_scene,
        setup: template_leave_question_setup,
    },
    Scene {
        name: "settings-sessions",
        size: (800., 830.),
        draw: empty,
        setup: settings_sessions_setup,
    },
    Scene {
        name: "settings-appearance",
        size: (800., 830.),
        draw: empty,
        setup: settings_appearance_setup,
    },
    Scene {
        name: "settings-hosts",
        size: (800., 830.),
        draw: empty,
        setup: settings_hosts_setup,
    },
    Scene {
        name: "settings-recipes",
        size: (800., 830.),
        draw: empty,
        setup: settings_recipes_setup,
    },
    Scene {
        name: "settings-recipe-editor",
        size: (800., 830.),
        draw: settings_edited,
        setup: settings_recipe_editor_setup,
    },
    Scene {
        name: "settings-recipe-editor-end",
        size: (800., 830.),
        draw: settings_scroll_end,
        setup: settings_recipe_editor_end_setup,
    },
    Scene {
        name: "settings-recipe-editor-middle",
        size: (800., 830.),
        draw: settings_scroll_end,
        setup: settings_recipe_editor_middle_setup,
    },
    Scene {
        name: "settings-recipe-editor-delete",
        size: (720., 560.),
        draw: empty,
        setup: settings_recipe_editor_delete_setup,
    },
    Scene {
        name: "settings-recipe-editor-delete-anyway",
        size: (720., 560.),
        draw: empty,
        setup: settings_recipe_editor_delete_anyway_setup,
    },
    Scene {
        name: "settings-recipe-editor-in-use",
        size: (800., 830.),
        draw: empty,
        setup: settings_recipe_editor_in_use_setup,
    },
    Scene {
        name: "settings-recipe-editor-disk",
        size: (800., 830.),
        draw: empty,
        setup: settings_recipe_editor_disk_setup,
    },
    Scene {
        name: "settings-recipes-disk",
        size: (800., 830.),
        draw: empty,
        setup: settings_recipes_disk_setup,
    },
    Scene {
        name: "settings-recipes-rows",
        size: (800., 900.),
        draw: empty,
        setup: settings_recipes_rows_setup,
    },
    Scene {
        name: "settings-recipes-places",
        size: (800., 830.),
        draw: empty,
        setup: settings_recipes_places_setup,
    },
    Scene {
        name: "settings-tensorlake",
        size: (800., 830.),
        draw: empty,
        setup: settings_tensorlake_setup,
    },
    Scene {
        name: "settings-tensorlake-sandboxes",
        size: (800., 830.),
        draw: settings_tensorlake_sandboxes,
        setup: settings_tensorlake_sandboxes_setup,
    },
    Scene {
        name: "tensorlake-cleanup-key-refusal",
        size: (580., 330.),
        draw: |state, _, cx| {
            let keep = state.keep.borrow();
            let list = keep
                .first()
                .and_then(|view| view.downcast_ref::<gpui::AnyView>());
            let palette = theme::palette(cx);
            div()
                .w_full()
                .p(px(8.))
                .bg(theme::color(palette.settings_page))
                .text_color(theme::color(palette.fg_0))
                .children(list.cloned())
                .into_any_element()
        },
        setup: |state, _, cx| {
            let list = crate::settings::cleanup_key_refusal_for_golden(cx);
            state.keep.borrow_mut().push(Box::new(list));
        },
    },
    Scene {
        name: "settings-tensorlake-keys",
        size: (800., 830.),
        draw: settings_tensorlake_sandboxes,
        setup: settings_tensorlake_keys_setup,
    },
    Scene {
        name: "settings-tensorlake-end",
        size: (800., 830.),
        draw: settings_tensorlake_sandboxes,
        setup: settings_tensorlake_end_setup,
    },
    Scene {
        name: "settings-credentials",
        size: (800., 830.),
        draw: empty,
        setup: settings_credentials_setup,
    },
    Scene {
        name: "settings-transfer",
        size: (800., 830.),
        draw: empty,
        setup: settings_transfer_setup,
    },
    Scene {
        name: "settings-export-failure",
        size: (800., 830.),
        draw: empty,
        setup: settings_export_failure_setup,
    },
    Scene {
        name: "settings-import-question",
        size: (800., 830.),
        draw: empty,
        setup: settings_import_question_setup,
    },
    Scene {
        name: "settings-import-clears-tunnels",
        size: (800., 830.),
        draw: empty,
        setup: settings_import_clears_tunnels_setup,
    },
    Scene {
        name: "settings-save-failed-unseen",
        size: (800., 830.),
        draw: empty,
        setup: settings_save_failed_unseen_setup,
    },
    Scene {
        name: "settings-credentials-key-conflict",
        size: (800., 830.),
        draw: settings_edited,
        setup: settings_key_conflict_setup,
    },
    Scene {
        name: "settings-credential-editor",
        size: (800., 830.),
        draw: settings_edited,
        setup: settings_credential_editor_setup,
    },
    Scene {
        name: "settings-voice",
        size: (800., 830.),
        draw: empty,
        setup: settings_voice_setup,
    },
    Scene {
        name: "settings-voice-rebinding",
        size: (800., 830.),
        draw: empty,
        setup: settings_voice_rebinding_setup,
    },
    Scene {
        name: "settings-terminal",
        size: (800., 830.),
        draw: empty,
        setup: settings_terminal_setup,
    },
    Scene {
        name: "settings-tunnel-question-over-terminal",
        size: (800., 830.),
        draw: settings_edited,
        setup: settings_tunnel_question_setup,
    },
    Scene {
        name: "settings-terminal-edited",
        size: (800., 830.),
        draw: settings_edited,
        setup: settings_terminal_edited_setup,
    },
    Scene {
        name: "settings-containers",
        size: (800., 830.),
        draw: empty,
        setup: settings_containers_setup,
    },
    Scene {
        name: "settings-containers-lingering",
        size: (800., 830.),
        draw: empty,
        setup: settings_containers_lingering_setup,
    },
    Scene {
        name: "settings-containers-question",
        // Keep both the existing help and the added refresh error above the footer.
        size: (800., 880.),
        draw: settings_containers_question,
        setup: settings_containers_question_setup,
    },
    Scene {
        name: "settings-checkouts",
        size: (800., 830.),
        draw: empty,
        setup: settings_checkouts_setup,
    },
    Scene {
        name: "settings-checkouts-edited",
        size: (800., 830.),
        draw: settings_edited,
        setup: settings_checkouts_edited_setup,
    },
    Scene {
        name: "settings-checkouts-capped",
        size: (720., 560.),
        draw: settings_checkouts_capped,
        setup: settings_checkouts_capped_setup,
    },
    Scene {
        name: "settings-claude",
        size: (800., 830.),
        draw: empty,
        setup: settings_claude_setup,
    },
    Scene {
        name: "settings-custom-agent",
        size: (800., 900.),
        draw: settings_scroll_end,
        setup: settings_custom_agent_setup,
    },
    Scene {
        name: "settings-custom-agent-nav-tooltip",
        size: (800., 900.),
        draw: settings_custom_agent_nav_tooltip,
        setup: settings_custom_agent_nav_tooltip_setup,
    },
    Scene {
        name: "settings-custom-agent-empty",
        size: (800., 900.),
        draw: empty,
        setup: settings_custom_agent_empty_setup,
    },
    Scene {
        name: "settings-custom-agent-save-refused",
        size: (800., 900.),
        draw: empty,
        setup: settings_custom_agent_save_refused_setup,
    },
    Scene {
        name: "settings-custom-agent-catalog-unavailable",
        size: (800., 900.),
        draw: empty,
        setup: settings_custom_agent_catalog_unavailable_setup,
    },
    Scene {
        name: "settings-custom-agent-dirty",
        size: (800., 900.),
        draw: empty,
        setup: settings_custom_agent_dirty_setup,
    },
    Scene {
        name: "settings-custom-agent-long-name",
        size: (800., 900.),
        draw: empty,
        setup: settings_custom_agent_long_name_setup,
    },
    Scene {
        name: "settings-custom-agent-delete",
        size: (800., 900.),
        draw: settings_scroll_end,
        setup: settings_custom_agent_delete_setup,
    },
    Scene {
        name: "settings-custom-agent-busy-save",
        size: (800., 900.),
        draw: settings_scroll_end,
        setup: settings_busy_custom_agent_save_setup,
    },
    Scene {
        name: "settings-codex",
        size: (800., 830.),
        draw: empty,
        setup: settings_codex_setup,
    },
    Scene {
        name: "settings-muse",
        size: (800., 830.),
        draw: empty,
        setup: settings_muse_setup,
    },
    Scene {
        name: "settings-pi",
        size: (800., 830.),
        draw: empty,
        setup: settings_pi_setup,
    },
    Scene {
        name: "settings-antigravity",
        size: (800., 830.),
        draw: empty,
        setup: settings_antigravity_setup,
    },
    Scene {
        name: "settings-grok",
        size: (800., 830.),
        draw: empty,
        setup: settings_grok_setup,
    },
    Scene {
        name: "settings-goose",
        size: (800., 830.),
        draw: empty,
        setup: settings_goose_setup,
    },
    Scene {
        name: "settings-notifications",
        size: (800., 830.),
        draw: empty,
        setup: settings_notifications_setup,
    },
    Scene {
        name: "settings-notifications-edited",
        size: (800., 830.),
        draw: settings_edited,
        setup: settings_notifications_edited_setup,
    },
    Scene {
        name: "settings-notifications-close-refused",
        size: (720., 560.),
        draw: settings_edited,
        setup: ntfy_refusal_setup,
    },
    Scene {
        name: "settings-unsaved",
        size: (800., 830.),
        draw: settings_edited,
        setup: settings_unsaved_setup,
    },
    Scene {
        name: "settings-app",
        size: (800., 830.),
        draw: empty,
        setup: settings_app_setup,
    },
    Scene {
        name: "settings-search",
        size: (800., 830.),
        draw: empty,
        setup: settings_search_setup,
    },
    Scene {
        name: "settings-search-custom-agents",
        size: (800., 830.),
        draw: empty,
        setup: settings_search_custom_agents_setup,
    },
    Scene {
        name: "settings-search-empty",
        size: (800., 830.),
        draw: empty,
        setup: settings_search_empty_setup,
    },
    Scene {
        name: "hosts-panel",
        size: (364., 418.),
        draw: hosts_panels,
        setup: hosts_panel_setup,
    },
    Scene {
        name: "hosts-panel-details",
        size: (364., 418.),
        draw: hosts_panels,
        setup: hosts_panel_details_setup,
    },
    Scene {
        name: "hosts-panel-ssh-tunnels",
        size: (364., 620.),
        draw: hosts_panels,
        setup: hosts_panel_ssh_tunnels_setup,
    },
    Scene {
        name: "hosts-panel-host-unreachable",
        size: (364., 418.),
        draw: hosts_panels,
        setup: hosts_panel_host_unreachable_setup,
    },
    Scene {
        name: "hosts-panel-owned-elsewhere",
        size: (640., 418.),
        draw: host_menu_scene,
        setup: hosts_panel_owned_elsewhere_setup,
    },
    Scene {
        name: "hosts-panel-credentials-not-delivered",
        size: (364., 924.),
        draw: tall_hosts_panels,
        setup: hosts_panel_credentials_not_delivered_setup,
    },
    Scene {
        name: "host-menu",
        size: (640., 418.),
        draw: host_menu_scene,
        setup: host_menu_setup,
    },
    Scene {
        name: "host-settings-dialog",
        size: (800., 700.),
        draw: empty,
        setup: host_settings_dialog_setup,
    },
    Scene {
        name: "host-settings-tailscale-format",
        size: (800., 700.),
        draw: empty,
        setup: host_settings_tailscale_format_setup,
    },
    Scene {
        name: "host-settings-dialog-end",
        size: (800., 700.),
        draw: host_settings_dialog_end,
        setup: host_settings_dialog_end_setup,
    },
    Scene {
        name: "host-settings-tunnels",
        size: (800., 700.),
        draw: host_settings_tunnels,
        setup: host_settings_dialog_end_setup,
    },
    Scene {
        name: "tab-strip",
        size: (320., 60.),
        draw: tab_strip,
        setup: no_setup,
    },
    Scene {
        name: "dialog-launcher-frame",
        size: (640., 340.),
        draw: dialog_launcher_frame,
        setup: no_setup,
    },
    Scene {
        name: "host-add-dialog",
        size: (600., 600.),
        draw: empty,
        setup: host_add_dialog_setup,
    },
    Scene {
        name: "host-add-mac-missing-date",
        size: (600., 840.),
        draw: empty,
        setup: host_add_mac_clock,
    },
    Scene {
        name: "host-add-tailscale-refusal",
        size: (600., 840.),
        draw: empty,
        setup: host_add_tailscale_error,
    },
    Scene {
        name: "host-add-interrupted-probe",
        size: (600., 840.),
        draw: empty,
        setup: host_add_stopped_probe,
    },
    Scene {
        name: "host-add-ssh-sign-in",
        size: (970., 760.),
        draw: empty,
        setup: host_add_sign_in_setup,
    },
    Scene {
        name: "host-add-tensorlake-form",
        size: (600., 700.),
        draw: empty,
        setup: host_add_tensorlake_form_setup,
    },
    Scene {
        name: "host-add-tensorlake-recipe-editor",
        size: (600., 900.),
        draw: empty,
        setup: host_add_tensorlake_recipe_editor_setup,
    },
    Scene {
        name: "host-add-tensorlake-creation",
        size: (600., 900.),
        draw: empty,
        setup: host_add_tensorlake_creation_setup,
    },
    Scene {
        name: "host-add-dialog-agent",
        size: (600., 900.),
        draw: empty,
        setup: host_add_dialog_agent_setup,
    },
    Scene {
        name: "hosts-shown-with-a-host-chosen",
        size: (420., 418.),
        draw: session_lists_then,
        setup: hosts_shown_with_a_host_chosen_setup,
    },
    Scene {
        name: "host-add-setup-plan",
        size: (600., 1000.),
        draw: empty,
        setup: host_add_setup_plan_setup,
    },
    Scene {
        name: "host-add-takeover",
        size: (600., 418.),
        draw: empty,
        setup: host_add_takeover_setup,
    },
    Scene {
        name: "host-setup-running-hosts-panel",
        size: (364., 924.),
        draw: tall_hosts_panels,
        setup: host_setup_running_hosts_panel_setup,
    },
    Scene {
        name: "host-setup-failed-hosts-panel",
        size: (364., 924.),
        draw: tall_hosts_panels,
        setup: host_setup_failed_hosts_panel_setup,
    },
    Scene {
        name: "host-setup-busy-refusal",
        size: (364., 418.),
        draw: hosts_panels,
        setup: host_setup_busy_refusal,
    },
    Scene {
        name: "host-remove-confirmation",
        size: (560., 820.),
        draw: empty,
        setup: host_remove_confirmation_setup,
    },
    Scene {
        name: "host-suspend-confirmation",
        size: (600., 440.),
        draw: empty,
        setup: host_suspend_confirmation_setup,
    },
    Scene {
        name: "linux-title-bar",
        size: (924., 104.),
        draw: linux_title_bars,
        setup: no_setup,
    },
    Scene {
        name: "open-source-notices",
        size: (800., 364.),
        draw: notices_window,
        setup: no_setup,
    },
    Scene {
        name: "trash-button-empty",
        size: (120., 56.),
        draw: trash_scenes,
        setup: trash_button_empty_setup,
    },
    Scene {
        name: "trash-button-full",
        size: (120., 56.),
        draw: trash_scenes,
        setup: trash_button_full_setup,
    },
    Scene {
        name: "trash-button-emptying",
        size: (120., 56.),
        draw: trash_scenes,
        setup: trash_button_emptying_setup,
    },
    Scene {
        name: "checkout-trash-dialog",
        size: (760., 720.),
        draw: trash_scenes,
        setup: checkout_trash_dialog_setup,
    },
    Scene {
        name: "checkout-trash-confirm-all",
        size: (760., 720.),
        draw: trash_scenes,
        setup: checkout_trash_confirm_all_setup,
    },
    Scene {
        name: "checkout-trash-confirm-host",
        size: (760., 720.),
        draw: trash_scenes,
        setup: checkout_trash_confirm_host_setup,
    },
    Scene {
        name: "checkout-trash-after-host-leaves",
        size: (760., 720.),
        draw: trash_scenes,
        setup: checkout_trash_after_host_leaves_setup,
    },
    Scene {
        name: "session-order-menu",
        size: (420., 418.),
        draw: session_lists_then,
        setup: session_order_menu_setup,
    },
    Scene {
        name: "version-readout-check",
        size: (420., 268.),
        draw: version_readout_check,
        setup: version_readout_check_setup,
    },
    Scene {
        name: "version-readout-progress",
        size: (420., 219.),
        draw: version_readout_progress,
        setup: no_setup,
    },
    Scene {
        name: "version-readout-outcomes",
        size: (420., 219.),
        draw: version_readout_outcomes,
        setup: version_readout_outcomes_setup,
    },
    Scene {
        name: "version-readout-update-ready",
        size: (420., 219.),
        draw: version_readout_update_ready,
        setup: version_readout_update_ready_setup,
    },
    Scene {
        name: "version-readout-menu",
        size: (720., 240.),
        draw: version_readout_menu,
        setup: version_readout_menu_setup,
    },
    Scene {
        name: "version-readout-tooltip",
        size: (640., 260.),
        draw: version_readout_tooltip,
        setup: version_readout_tooltip_setup,
    },
    Scene {
        name: "hosts-panel-updates",
        size: (364., 418.),
        draw: hosts_panels,
        setup: hosts_panel_updates_setup,
    },
    Scene {
        name: "host-update-running-hosts-panel",
        size: (364., 418.),
        draw: hosts_panels,
        setup: host_update_running_hosts_panel_setup,
    },
    Scene {
        name: "host-mac-update-app-refusal",
        size: (560., 700.),
        draw: hosts_panels,
        setup: host_mac_update_app_refusal_setup,
    },
    Scene {
        name: "host-progress-card",
        size: (360., 520.),
        draw: progress_cards,
        setup: host_progress_card_setup,
    },
    Scene {
        name: "host-progress-card-preview",
        size: (360., 300.),
        draw: progress_cards,
        setup: host_progress_card_preview_setup,
    },
    Scene {
        name: "host-update-refusal",
        size: (640., 600.),
        draw: empty,
        setup: host_update_refusal_setup,
    },
    Scene {
        name: "host-update-mac-missing-date",
        size: (640., 600.),
        draw: empty,
        setup: host_update_mac_clock,
    },
    Scene {
        name: "scroll-box",
        size: (520., 136.),
        draw: scroll_boxes,
        setup: focus_ring_setup,
    },
    Scene {
        name: "scroll-box-pointer-help",
        size: (820., 340.),
        draw: scroll_box_help,
        setup: scroll_box_help_setup,
    },
    Scene {
        name: "host-uninstall-refusal",
        size: (640., 600.),
        draw: empty,
        setup: host_uninstall_refusal_setup,
    },
    Scene {
        name: "host-uninstall-mac-missing-date",
        size: (640., 600.),
        draw: empty,
        setup: host_uninstall_mac_clock,
    },
    Scene {
        name: "host-uninstall-confirmation",
        size: (600., 900.),
        draw: empty,
        setup: host_uninstall_confirmation_setup,
    },
    Scene {
        name: "host-uninstall-running-hosts-panel",
        size: (364., 924.),
        draw: tall_hosts_panels,
        setup: host_uninstall_running_hosts_panel_setup,
    },
    Scene {
        name: "hosts-panel-uninstall-notice",
        size: (364., 418.),
        draw: hosts_panels,
        setup: hosts_panel_uninstall_notice_setup,
    },
];

/// Draw until the scene finishes its after-draw interactions and two consecutive captures match.
/// An unchanged frame can precede a fake helm snapshot, so compare pixels only once the scene is ready.
fn settle(
    cx: &mut gpui::HeadlessAppContext,
    window: gpui::AnyWindowHandle,
    view: &Entity<SceneView>,
    capture: Capture,
) -> anyhow::Result<image::RgbaImage> {
    let mut previous = None;
    let mut remaining_staging = MAX_STAGING_FRAMES;
    for _ in 0..MAX_SETTLE_FRAMES {
        loop {
            cx.run_until_parked();
            cx.update_window(window, |_, window, cx| {
                window.draw(cx).clear(cx);
                let state = &view.read(cx).state;
                if let Some(id) = state.hover.get()
                    && let Some(bounds) = window
                        .driver_nodes()
                        .iter()
                        .find(|node| {
                            node.element_id.as_deref() == Some(id)
                                && !node.visible_bounds.is_empty()
                        })
                        .map(|node| node.visible_bounds)
                {
                    let state = state.clone();
                    state.hover.set(None);
                    // Rest near the field's right edge so the tooltip leaves its inline note visible.
                    let edge = point(bounds.right() - bounds.size.width / 8., bounds.center().y);
                    rest_pointer_at(&state, edge, window, cx);
                }
            })?;
            if let Some(delay) = cx.update(|cx| view.read(cx).state.advance_clock.take()) {
                cx.advance_clock(delay);
            }
            // The draw takes the after-draw callback out of the slot. Check after its deferred effect has had
            // a chance to put the next step back, or a partly staged scene can appear ready.
            let (ready, pane_unready) = cx.update_window(window, |_, window, cx| {
                let state = view.read(cx).state.clone();
                let ready = state.after.get().is_none()
                    && !direct_agent::advance(&state, window, cx)
                    && !settings::advance_settings_scene(&state, window, cx)
                    && state.hover.get().is_none();
                (ready, session_pane_unready(&state, window))
            })?;
            if ready && pane_unready.is_none() {
                break;
            }
            anyhow::ensure!(
                remaining_staging > 0,
                "after-draw interaction still pending after {MAX_STAGING_FRAMES} frames{}",
                pane_unready
                    .or(cx.update_window(window, |_, window, cx| {
                        launcher::container_staging_status(&view.read(cx).state, window)
                            .or_else(|| direct_agent::staging_status(&view.read(cx).state, cx))
                    })?)
                    .map_or_else(String::new, |reason| format!(": {reason}"))
            );
            remaining_staging -= 1;
            previous = None;
        }
        let capture = capture(cx, window)?;
        if previous.as_ref() == Some(&capture) {
            return Ok(capture);
        }
        previous = Some(capture);
    }
    anyhow::bail!("rendered pixels never settled after {MAX_SETTLE_FRAMES} captures")
}

/// Holds the per-run output path and, in compare mode, the immutable reference directory.
enum GoldenRun {
    /// Save the pixels of every scene for publication by `scripts/gui-goldens.py publish`.
    Update { captures: PathBuf },
    /// Save a capture only if its reference is missing, unreadable or has different pixels.
    Compare {
        references: PathBuf,
        captures: PathBuf,
    },
}

impl GoldenRun {
    /// The script supplies absolute paths because it runs the test binary from the crate's directory.
    fn from_env() -> anyhow::Result<Self> {
        if let Some(captures) = std::env::var_os("FARHELM_UPDATE_GOLDENS") {
            return Ok(Self::Update {
                captures: captures.into(),
            });
        }
        let references = std::env::var_os("FARHELM_GOLDENS_DIR").ok_or_else(|| {
            anyhow::anyhow!(
                "FARHELM_GOLDENS_DIR is unset, and the references are not in the tree: run \
                 scripts/check-gui-goldens.py, which fetches them"
            )
        })?;
        let captures = std::env::var_os("FARHELM_GOLDEN_CAPTURE_DIR").ok_or_else(|| {
            anyhow::anyhow!(
                "FARHELM_GOLDEN_CAPTURE_DIR is unset: run scripts/check-gui-goldens.py, \
                 which gives each comparison its own output directory"
            )
        })?;
        Ok(Self::Compare {
            references: references.into(),
            captures: captures.into(),
        })
    }

    /// Record the completed comparison or update without writing an image for a matching reference.
    /// An output error means the renderer could not finish the requested appearance.
    fn check(
        &self,
        name: &str,
        screenshot: &image::RgbaImage,
    ) -> anyhow::Result<changes::RenderOutcome> {
        use anyhow::Context as _;

        let os = std::env::consts::OS;
        let captures = match self {
            Self::Update { captures } | Self::Compare { captures, .. } => captures,
        };
        let directory = captures.join(os);
        let capture = directory.join(name);
        let save = || -> anyhow::Result<()> {
            std::fs::create_dir_all(&directory)?;
            screenshot
                .save(&capture)
                .with_context(|| format!("write {}", capture.display()))
        };
        let Self::Compare { references, .. } = self else {
            save()?;
            return Ok(changes::RenderOutcome::Rendered);
        };
        let reference = references.join(os).join(name);
        let (problem, expected) = match image::open(&reference)
            .map(|expected| expected.into_rgba8())
        {
            Ok(expected) if &expected == screenshot => return Ok(changes::RenderOutcome::Matched),
            Ok(expected) => (
                format!("differs from {}", reference.display()),
                Some(expected),
            ),
            Err(error) => (
                format!("could not read {}: {error}", reference.display()),
                None,
            ),
        };
        save().with_context(|| problem.clone())?;
        if let Err(error) =
            changes::write(&directory.join("review"), &capture, expected, screenshot)
        {
            eprintln!("could not make a pixel review for {name}: {error:#}");
        }
        Ok(changes::RenderOutcome::Different {
            reason: format!("{problem} (capture in {})", capture.display()),
        })
    }
}

/// Takes a settled frame's pixels. The goldens read them back from the headless renderer.
type Capture =
    fn(&mut gpui::HeadlessAppContext, gpui::AnyWindowHandle) -> anyhow::Result<image::RgbaImage>;

/// Where a batch gets each appearance's headless app and its pixels.
///
/// The goldens use [`GOLDEN_RENDERER`]. The harness's own tests use one without a renderer (`render_budget_tests`), so
/// they can run in an ordinary test run. Everything else (the scene's window, setup, staging, the render budget and the
/// panic handling) is the same code either way.
struct Renderer {
    headless: fn() -> anyhow::Result<gpui::HeadlessAppContext>,
    capture: Capture,
}

/// The platform's headless renderer and its real pixels.
const GOLDEN_RENDERER: Renderer = Renderer {
    headless: test_support::headless,
    capture: |cx, window| cx.capture_screenshot(window),
};

/// Draw one appearance in the headless app that belongs to it.
fn render_capture(
    cx: &mut gpui::HeadlessAppContext,
    scene: &'static Scene,
    preference: Preference,
    capture: Capture,
) -> anyhow::Result<image::RgbaImage> {
    cx.update(|cx| {
        theme::follow_system(WindowAppearance::Light, cx);
        theme::set_preference(preference, cx);
    });
    let mut view = None;
    let window = cx.open_window(size(px(scene.size.0), px(scene.size.1)), |window, cx| {
        let state = SceneState {
            input: TextInputState::new(window, cx),
            growing: [
                TextInputState::new_growing(3, window, cx),
                TextInputState::new_growing(3, window, cx),
            ],
            kept: [
                TextInputState::new_keeping_line_breaks(window, cx),
                TextInputState::new_keeping_line_breaks(window, cx),
            ],
            tooltip_owner: cx.new(|_| TooltipOwner::default()),
            anchor: Rc::new(RefCell::new(None)),
            ring: cx.focus_handle().tab_stop(true),
            terminals: Rc::new(RefCell::new(Vec::new())),
            attached: Rc::new(RefCell::new(Vec::new())),
            lists: Rc::new(RefCell::new(Vec::new())),
            keep: Rc::new(RefCell::new(Vec::new())),
            after: Rc::new(Cell::new(None)),
            hover: Rc::new(Cell::new(None)),
            advance_clock: Rc::new(Cell::new(None)),
            after_capture: Rc::new(Cell::new(None)),
            renders: Rc::new(Cell::new(0)),
        };
        let scene_view = cx.new(|cx| SceneView {
            scene,
            state,
            root: root::attach(window, cx),
        });
        view = Some(scene_view.clone());
        cx.new(|cx| Root::new(scene_view, window, cx))
    })?;
    let view = view.ok_or_else(|| anyhow::anyhow!("the scene view was not built"))?;
    // One frame first, so what the scene draws (an anchor's bounds, a focusable button) exists for its setup.
    cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))?;
    // Cheap clones: handles and shared cells. Taken before anything can fail, because a panic inside a render (the
    // render budget's, or a fixture's own) unwinds while GPUI holds the view, and GPUI drops it on the way out: reading
    // it afterwards panics with "already being updated" instead.
    let state = cx.update(|cx| view.read(cx).state.clone());
    cx.update_window(window.into(), |_, window, cx| {
        (scene.setup)(&state, window, cx)
    })?;
    let result = catch_render_panic(|| settle(cx, window.into(), &view, capture));
    // The scene's cleanup runs after a failed settle too, but whatever it panics with must not replace the settle's
    // failure, which is the one that says what went wrong.
    let cleanup = catch_render_panic(|| {
        if let Some(after) = state.after_capture.take() {
            after(&state);
        }
        cx.run_until_parked();
        Ok(())
    });
    result.and_then(|screenshot| cleanup.map(|()| screenshot))
}

/// Give a fixture panic the same scene-level context as an ordinary render error. The panic hook still reports
/// the original location in the failed libtest's output.
fn catch_render_panic<T>(render: impl FnOnce() -> anyhow::Result<T>) -> anyhow::Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(render)).unwrap_or_else(|payload| {
        let detail = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("unknown panic");
        Err(anyhow::anyhow!("scene panicked: {detail}"))
    })
}

/// Give the runner the test binary's actual catalog. The same build supplies both the names and their pixels.
#[test]
#[ignore = "queried by scripts/check-gui-goldens.py"]
fn list_scenes() -> anyhow::Result<()> {
    let names = SCENES.iter().map(|scene| scene.name).collect::<Vec<_>>();
    // Serial libtest can print the test name on the same line before running the body.
    println!("\nFARHELM_GOLDEN_SCENES={}", serde_json::to_string(&names)?);
    Ok(())
}

/// Resolve the runner's exact scene names before drawing. The Python wrapper owns wildcard matching and sharding.
fn selected_scenes() -> anyhow::Result<Vec<&'static Scene>> {
    let names = match std::env::var("FARHELM_GOLDEN_SCENES") {
        Ok(names) => names,
        Err(std::env::VarError::NotPresent) => return Ok(SCENES.iter().collect()),
        Err(error) => return Err(error.into()),
    };
    let names: Vec<String> = serde_json::from_str(&names)?;
    anyhow::ensure!(!names.is_empty(), "the golden runner selected no scenes");
    names
        .iter()
        .map(|name| {
            SCENES
                .iter()
                .find(|scene| scene.name == name.as_str())
                .ok_or_else(|| anyhow::anyhow!("unknown golden scene {name:?}"))
        })
        .collect()
}

/// Draw every appearance of `scenes` in catalog order (light, then dark), each in a headless app of its own, and hand
/// each one's pixels or failure to `report` before starting the next.
///
/// A failed appearance never stops the batch: a render error, a fixture panic and the [`MAX_SCENE_RENDERS`] panic all
/// arrive at `report` as an `Err` naming the scene, and the next appearance starts in a new app. The runner relies on
/// the order: the first appearance of a stuck worker's group that has no outcome receipt is the one it names as stuck.
fn render_batch(
    scenes: &[&'static Scene],
    renderer: &Renderer,
    mut report: impl FnMut(String, anyhow::Result<image::RgbaImage>),
) {
    for scene in scenes {
        for (appearance, preference) in [("light", Preference::Light), ("dark", Preference::Dark)] {
            let name = format!("{}--{appearance}.png", scene.name);
            let result = catch_render_panic(|| {
                let mut cx = (renderer.headless)()?;
                // Teardown may flush deferred fixture callbacks. Catch the render's panic first so teardown runs
                // outside that unwind, then teardown's own: a render that failed usually leaves the app broken, and
                // the panic its teardown then hits must not replace the render's failure, which names the cause.
                let rendered = catch_render_panic(|| {
                    render_capture(&mut cx, scene, preference, renderer.capture)
                });
                let teardown = catch_render_panic(move || {
                    drop(cx);
                    Ok(())
                })
                .map_err(|error| error.context("tearing down the scene's headless app"));
                rendered.and_then(|screenshot| teardown.map(|()| screenshot))
            });
            report(name, result);
        }
    }
}

/// Reports scene failures together so a broken fixture cannot hide failures or changes further down the catalog.
#[test]
#[ignore = "needs the headless renderer selected; run scripts/check-gui-goldens.py"]
fn component_goldens() -> anyhow::Result<()> {
    let run = GoldenRun::from_env()?;
    let outcomes = std::env::var_os("FARHELM_GOLDEN_OUTCOMES_DIR").map(PathBuf::from);
    let mut failures = Vec::new();
    render_batch(&selected_scenes()?, &GOLDEN_RENDERER, |name, result| {
        let outcome = result
            .and_then(|screenshot| run.check(&name, &screenshot))
            .unwrap_or_else(|error| changes::RenderOutcome::Failed {
                reason: format!("{error:#}"),
            });
        if let Some(reason) = outcome.problem() {
            failures.push(format!("{name}: {reason}"));
        }
        if let Some(directory) = &outcomes
            && let Err(error) = changes::write_outcome(directory, Path::new(&name), &outcome)
        {
            failures.push(format!("{name}: could not write render outcome: {error:#}"));
        }
    });
    anyhow::ensure!(
        failures.is_empty(),
        "golden failures:\n{}",
        failures.join("\n")
    );
    Ok(())
}

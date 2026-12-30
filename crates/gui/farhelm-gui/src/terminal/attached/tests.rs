//! The attached terminal's contract with its stream, against the helm client's fake terminal: when it attaches and at
//! what size, which view a replay goes to, how much one turn delivers, what the pane says while the stream is not live,
//! that a reset takes the whole thing down, and the input side: focus, which keys reach the program and when, and the
//! cursor blink.
//!
//! The fake plays the helm (`farhelm_helm_client::fake::terminal`); GPUI's deterministic executor cannot wait on a real
//! socket. The owner is drawn in a pane of a fixed size inside a window from the shared harness (`test_support`), so
//! its first fit is a real measurement, its status line's Reconnect is a real button, and the focus and layer
//! invariants are checked after every step.
//!
//! The file-link tests (`terminal::files`) drive the same harness, so it is visible across the terminal module, and
//! its UI session checks and saves files through the helm client's fake transfers ([`Harness::transfers`]).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::fake::terminal::{
    FakeAttach, FakePhase, FakeTerminal, FakeTerminalRequest,
};
use farhelm_helm_client::fake::transfers::FakeTransfers;
use farhelm_input_mapping::Modifiers as KeyModifiers;
use farhelm_proto::grid::HistoryOrigin;
use farhelm_proto::{DETACH_REASON_STALLED, DetachCode};
use gpui::{
    AppContext as _, Context, Entity, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, PlatformInput, Render, ScrollDelta, ScrollEvent,
    Styled, TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::*;
use crate::actions::{DeleteSession, TERMINAL_KEYS, THIS_PLATFORM, owner_on};
use crate::session::{self, Connection};
use crate::test_support::{self, advance, click, keys, redraw, settle};
use crate::{focus, root};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The pane every test draws the owner in, in logical pixels.
const PANE: (f32, f32) = (816., 496.);

/// Fixed metrics, so the fit is arithmetic the test can check: a 10 by 22 pixel character.
fn metrics() -> CellMetrics {
    CellMetrics::new(10., 22., 16.).unwrap()
}

/// The size of the second owner's pane, in tests that draw two: small enough that both fit the test window.
const SECOND_PANE: (f32, f32) = (400., 200.);

/// The height of the row the test pane draws the tunnel pill in, as the session's top row is at least 30 pixels high.
const PILL_ROW: f32 = 30.;

/// The window's root: a pane of the size in `size` holding the owner (and, in tests that need one, a second, smaller
/// pane below it), wired through [`root`] as the app's root views are, so the Reconnect button and focus behave as
/// they do there. It handles the session Delete shortcut's action on the root element, as the session view will,
/// counting its runs. Its own root view rather than [`test_support::open`]'s scene because the test changes its size
/// and reads its counts.
struct Pane {
    /// `None` once a test has taken the terminal out ([`Harness::close_terminal`], [`Harness::hide_terminal`]).
    owner: Option<Entity<AttachedTerminal>>,
    second: Option<Entity<AttachedTerminal>>,
    size: Rc<Cell<(f32, f32)>>,
    deletes: Rc<Cell<usize>>,
    /// An actual drawn anchor for coverage fixtures, so their popovers go through the ordinary layer manager.
    cover_anchor: Option<layers::Anchor>,
    /// The anchor over the whole window, as last drawn: where the approval region is placed, and where a test centers
    /// an armed quick-launch sequence's pill, as the main view centers it over the main area.
    pane_anchor: Option<layers::Anchor>,
    root: root::Attachment,
}

impl Pane {
    /// The pane for `owner` (and `second`) at [`PANE`]'s size, attached to the window it is built in.
    fn new(
        owner: Entity<AttachedTerminal>,
        second: Option<Entity<AttachedTerminal>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Pane {
        Pane {
            owner: Some(owner),
            second,
            size: Rc::new(Cell::new(PANE)),
            deletes: Rc::new(Cell::new(0)),
            cover_anchor: None,
            pane_anchor: None,
            root: root::attach(window, cx),
        }
    }
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let anchor = layers::Anchor::for_element("terminal-test-pane-anchor", window, cx);
        crate::approvals::region::set_pane(anchor.clone(), cx);
        self.pane_anchor = Some(anchor.clone());
        let cover_anchor = layers::Anchor::for_element("terminal-test-cover-anchor", window, cx);
        self.cover_anchor = Some(cover_anchor.clone());
        let (width, height) = self.size.get();
        let deletes = self.deletes.clone();
        // The open-tunnels pill, as the session's top row places it, in a row of its own above the terminal while the
        // session has tunnels open (never otherwise, so no other test's layout moves).
        let pill = self
            .owner
            .clone()
            .and_then(|owner| owner.update(cx, |owner, cx| owner.tunnel_pill(window, cx)))
            .map(|pill| {
                div()
                    .flex_none()
                    .h(px(PILL_ROW))
                    .flex()
                    .items_center()
                    .child(pill.element)
            });
        let content = div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .on_action(move |_: &DeleteSession, _, _| deletes.set(deletes.get() + 1))
            // The armed quick-launch sequence's window-wide press listener, which ends the sequence on any press. The
            // main view draws it last; drawn first here, its capture listener runs before the terminal's, so a press
            // hides the pill before the terminal asks whether the link's display was covered, the order the cover
            // check must not depend on (R-PKRA3). With no sequence armed it does nothing.
            .child(crate::templates::watch_sequence_presses())
            .children(pill)
            .child(
                div()
                    .flex_none()
                    .w(px(width))
                    .h(px(height))
                    .children(self.owner.clone()),
            )
            .children(self.second.clone().map(|second| {
                div()
                    .flex_none()
                    .w(px(SECOND_PANE.0))
                    .h(px(SECOND_PANE.1))
                    .child(second)
            }))
            .child(anchor.track())
            // A press on a popover's own anchor is exempt from outside-press dismissal. Keep this fixture's
            // anchor off the grid so a click on the link exercises capture before the cover closes.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .size(px(1.))
                    .child(cover_anchor.track()),
            );
        root::wrap(content, &self.root, window, cx)
    }
}

/// Where an owner's opener leaves the fake stream it opened and the attach it was asked for. An owner opens again only
/// to restart after a protocol fault; the newer stream then takes the slot, and the closed one is dropped.
pub(in crate::terminal) type Opened = Rc<RefCell<Option<(FakeTerminal, FakeAttach)>>>;

/// One owner in its window (and maybe a second), the helm behind its UI session, and the fake stream each opened
/// (once it has).
pub(in crate::terminal) struct Harness<'a> {
    pub(in crate::terminal) cx: &'a mut VisualTestContext,
    pub(in crate::terminal) helm: FakeHelm,
    /// The window's root view, which a test takes the terminal out of.
    pane: Entity<Pane>,
    connection: Entity<Connection>,
    pub(in crate::terminal) owner: Entity<AttachedTerminal>,
    size: Rc<Cell<(f32, f32)>>,
    pub(in crate::terminal) opened: Opened,
    /// The test's side of the UI session's file transfers: every check and save the terminal starts, held until the
    /// test answers it.
    pub(in crate::terminal) transfers: FakeTransfers,
    second: Option<(Entity<AttachedTerminal>, Opened)>,
    /// How many times the session Delete shortcut's action ran.
    deletes: Rc<Cell<usize>>,
}

/// A bootstrapped app connected to the fake helm, with an owner made for its UI session and drawn in a window the shared
/// harness opened ([`test_support::open_view`], which has run the per-step checks on its first frame). The owner's
/// opener records the attach it was asked for and hands out a fake stream for it. Every step a test takes after this
/// ends in one of the harness's step helpers ([`settle`] for a fake's delivery or a raw key event), so the checks run
/// after each.
pub(in crate::terminal) fn harness(cx: &mut TestAppContext) -> Harness<'_> {
    harness_with(cx, false)
}

/// [`harness`], with a second owner, made after the first, drawn below it when `two` is set.
fn harness_with(cx: &mut TestAppContext, two: bool) -> Harness<'_> {
    harness_connected(cx, two, Vec::new())
}

/// [`harness`], with the session `s1` listed on a remote host: the pinned session fixture, whose host is the pinned
/// host list's SSH host 2 ([`remote_hosts`]). Its terminal reads its tunnels as it opens.
fn remote_harness(cx: &mut TestAppContext) -> Harness<'_> {
    let entries: Vec<_> = remote_hosts()
        .into_iter()
        .map(|host| farhelm_proto::ui_channel::KeyedEntry {
            key: farhelm_proto::ui_channel::HostView::key(host["id"].as_i64().unwrap()),
            value: host,
        })
        .collect();
    let keys: Vec<String> = entries.iter().map(|entry| entry.key.clone()).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let hosts = farhelm_proto::ui_channel::CollectionState {
        collection: farhelm_proto::ui_channel::Collection::Hosts,
        meta: test_support::meta(&keys),
        entries,
    };
    harness_connected(cx, false, vec![test_support::sessions(&["s1"]), hosts])
}

/// The pinned host list as [`remote_harness`] lists it: host 2, the session's, is named `build-box`, the name the fake
/// helm's tunnel listings give it ([`Harness::answer_listing`]), since the helm names a host the same in its registry
/// and its listings. The tunnel hint, pill and notice name the host by the registry while it lists the host,
/// so a fixture where the two disagreed would test the registry's name against the listing's by accident.
fn remote_hosts() -> Vec<serde_json::Value> {
    let hosts: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../farhelm-helm/http-contract/host-list.json"
    ))
    .unwrap();
    hosts["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|host| {
            let mut host = host.clone();
            if host["id"] == 2 {
                host["name"] = serde_json::json!("build-box");
            }
            host
        })
        .collect()
}

/// The harness, connected with an empty preferences row and `more` collections.
pub(in crate::terminal) fn harness_connected(
    cx: &mut TestAppContext,
    two: bool,
    more: Vec<farhelm_proto::ui_channel::CollectionState>,
) -> Harness<'_> {
    test_support::install(cx);
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = cx.update(|cx| session::start(handle, events, None, cx));
    // The UI session takes its transfers when the snapshot makes it, so the fake's are served before the connect.
    let (transfers, served) = FakeTransfers::new();
    cx.update(|cx| connection.update(cx, |connection, _| connection.serve_transfers(served)));
    // An empty preferences row, as a fresh helm pushes it: a test changes a preference by pushing to it (the client
    // ignores changes to a collection it has no snapshot of).
    // `more` may bring its own preferences row; otherwise the row is empty.
    let mut snapshot = Vec::new();
    if !more
        .iter()
        .any(|state| state.collection == farhelm_proto::ui_channel::Collection::Preferences)
    {
        snapshot.push(farhelm_proto::ui_channel::CollectionState {
            collection: farhelm_proto::ui_channel::Collection::Preferences,
            meta: test_support::meta(&[farhelm_proto::ui_channel::PREFERENCES_KEY]),
            entries: vec![farhelm_proto::ui_channel::KeyedEntry {
                key: farhelm_proto::ui_channel::PREFERENCES_KEY.into(),
                value: serde_json::json!({}),
            }],
        });
    }
    snapshot.extend(more);
    helm.connect(snapshot);
    cx.run_until_parked();
    let session = cx.update(|cx| connection.read(cx).session().cloned().unwrap());
    let opened: Opened = Rc::new(RefCell::new(None));
    let second_opened: Opened = Rc::new(RefCell::new(None));
    let slots = [opened.clone(), second_opened.clone()];
    let (pane, cx) = test_support::open_view(cx, |window, cx| {
        let [first, second] = slots;
        let first = cx.new(|cx| owner(&session, first, cx));
        let second = two.then(|| cx.new(|cx| owner(&session, second, cx)));
        Pane::new(first, second, window, cx)
    });
    let (owner, second, size, deletes) = cx.update(|_, cx| {
        let pane = pane.read(cx);
        (
            pane.owner
                .clone()
                .expect("the pane was made with its owner"),
            pane.second.clone(),
            pane.size.clone(),
            pane.deletes.clone(),
        )
    });
    Harness {
        cx,
        helm,
        pane,
        connection,
        owner,
        size,
        opened,
        transfers,
        second: second.map(|owner| (owner, second_opened)),
        deletes,
    }
}

/// An owner of session `s1`'s agent terminal for `session`, at [`metrics`], whose opener reports into `slot`.
fn owner(
    session: &Entity<UiSession>,
    slot: Opened,
    cx: &mut Context<AttachedTerminal>,
) -> AttachedTerminal {
    owner_of(session, "s1", slot, cx)
}

/// [`owner`], for the agent terminal of the session filed under `key`.
fn owner_of(
    session: &Entity<UiSession>,
    key: &str,
    slot: Opened,
    cx: &mut Context<AttachedTerminal>,
) -> AttachedTerminal {
    let target = TerminalTarget {
        session: key.into(),
        tab: None,
        lease: AttachmentLease::new(),
    };
    AttachedTerminal::new(session, target, metrics(), opener(slot), cx)
}

/// An opener that records the attach it was asked for in `slot` and hands out a fake stream for it.
fn opener(slot: Opened) -> OpenStream {
    Box::new(move |attach| {
        let (fake, handle, events) = FakeTerminal::open(&attach);
        // What the opener was given; no resize can have overtaken it yet.
        let asked = FakeAttach {
            cols: attach.cols,
            rows: attach.rows,
            resize_on_open: None,
        };
        *slot.borrow_mut() = Some((fake, asked));
        (handle, events)
    })
}

impl Harness<'_> {
    /// Take the terminal out of its window, which stays open, so the test's own handle ([`Harness::owner`]) is the last
    /// one the window's views do not hold.
    pub(in crate::terminal) fn close_terminal(&mut self) {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| {
            pane.update(cx, |pane, cx| {
                pane.owner = None;
                cx.notify();
            })
        });
    }

    /// Put the terminal out of view as its set does for another tab: it is told and stops being drawn in one update.
    /// One drawn in between would count as shown again.
    pub(in crate::terminal) fn hide_terminal(&mut self) {
        let (owner, pane) = (self.owner.clone(), self.pane.clone());
        self.cx.update(|_, cx| {
            owner.update(cx, |owner, cx| owner.tab_hidden(cx));
            pane.update(cx, |pane, cx| {
                pane.owner = None;
                cx.notify();
            })
        });
    }

    /// The fake stream; panics if the owner has not opened one.
    pub(in crate::terminal) fn fake(&self) -> std::cell::RefMut<'_, FakeTerminal> {
        std::cell::RefMut::map(self.opened.borrow_mut(), |opened| {
            &mut opened.as_mut().expect("the owner opened no stream").0
        })
    }

    fn read<R>(&mut self, read: impl FnOnce(&AttachedTerminal, &App) -> R) -> R {
        let owner = self.owner.clone();
        self.cx.update(|_, cx| read(owner.read(cx), cx))
    }

    fn text(&mut self) -> Option<String> {
        self.read(|owner, cx| owner.terminal_text(cx))
    }

    fn status(&mut self) -> Option<StatusLine> {
        self.read(|owner, _| owner.status_line())
    }

    fn renders(&mut self, view: &str) -> usize {
        self.cx.update(|_, cx| render_count::count(view, cx))
    }

    fn reset_renders(&mut self) {
        self.cx.update(|_, cx| render_count::reset(cx));
    }

    /// The fake's attach opens and replays a complete screen showing `text` at the attach's own size.
    fn attach_showing(&mut self, text: &str) {
        let asked = self.fake().attach();
        for message in screen(asked.cols, asked.rows, text, serde_json::Value::Null) {
            self.fake().output(message);
        }
        self.fake().replay_complete();
        settle(self.cx);
    }

    /// [`Harness::attach_showing`], with the screen's cursor blinking.
    fn attach_blinking(&mut self) {
        let asked = self.fake().attach();
        let mut replay = screen(asked.cols, asked.rows, "blink", serde_json::Value::Null);
        if let Some(last) = replay.last_mut() {
            *last = serde_json::from_value(serde_json::json!({"t":"frame","rev":1,
                "cols":asked.cols,"rows":asked.rows,
                "cursor":{"x":0,"y":0,"visible":true,"shape":"block","blink":true}}))
            .unwrap();
        }
        for message in replay {
            self.fake().output(message);
        }
        self.fake().replay_complete();
        settle(self.cx);
    }

    /// The user chooses this terminal's session: the focus coordinator makes `owner` home and focuses it.
    pub(in crate::terminal) fn choose(&mut self, owner: &Entity<AttachedTerminal>) {
        let handle = self
            .cx
            .update(|_, cx| owner.read(cx).focus_handle().clone());
        self.cx.update(|window, cx| {
            let chosen = focus::Mark::take(cx);
            focus::choose_terminal(&handle, &chosen, window, cx);
        });
        settle(self.cx);
        assert!(
            self.focused(owner),
            "the premise: the chosen terminal holds focus"
        );
    }

    /// The second terminal of a harness made with two ([`harness_connected`]).
    pub(in crate::terminal) fn second_terminal(&self) -> Entity<AttachedTerminal> {
        self.second.clone().expect("the harness has two").0
    }

    /// Whether `owner`'s pane holds focus now.
    pub(in crate::terminal) fn focused(&mut self, owner: &Entity<AttachedTerminal>) -> bool {
        let handle = self
            .cx
            .update(|_, cx| owner.read(cx).focus_handle().clone());
        self.cx.update(|window, _| handle.is_focused(window))
    }

    /// A key-down for `chord`: a fresh press, or with `held` an auto-repeat of the key already held down, which is how
    /// the platform reports one. Filled in as GPUI's own simulated typing fills it (the text a plain key types).
    fn key_down(&mut self, chord: &'static str, held: bool) {
        self.cx.simulate_event(KeyDownEvent {
            native_key: None,
            keystroke: keystroke(chord),
            is_held: held,
            prefer_character_input: false,
        });
        settle(self.cx);
    }

    /// Hold `chord` down for a press and two auto-repeats, then release it.
    fn hold(&mut self, chord: &'static str) {
        self.key_down(chord, false);
        self.key_down(chord, true);
        self.key_down(chord, true);
        self.cx.simulate_event(KeyUpEvent {
            native_key: None,
            keystroke: keystroke(chord),
        });
        settle(self.cx);
    }

    /// The input the owner sent since the last call, with whether the stream carried each to the attachment it was
    /// stamped for. Other requests (resizes) are left out.
    pub(in crate::terminal) fn sent(&mut self) -> Vec<(GridInput, bool)> {
        self.fake()
            .received()
            .into_iter()
            .filter_map(|request| match request {
                FakeTerminalRequest::Input { input, delivered } => Some((input, delivered)),
                _ => None,
            })
            .collect()
    }

    /// The cursor the shown screen draws.
    fn phase(&mut self) -> CursorPhase {
        self.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).phase)
    }

    /// Let `ticks` animation ticks pass, one at a time.
    fn ticks(&mut self, ticks: u32) {
        for _ in 0..ticks {
            advance(self.cx, ticker::TICK);
        }
    }
}

/// `chord` as GPUI's simulated typing would send it: parsed, with the text a plain key types filled in.
fn keystroke(chord: &'static str) -> Keystroke {
    match Keystroke::parse(chord) {
        Ok(keystroke) => keystroke.with_simulated_ime(),
        Err(error) => panic!("{chord} does not parse: {error}"),
    }
}

/// The `Key` message a plain key sends on this platform: `key` and its DOM key code, no modifiers.
fn key(key: &str, kc: u32) -> GridInput {
    GridInput::Key {
        key: key.into(),
        code: String::new(),
        kc,
        mods: 0,
        mac: THIS_PLATFORM == Platform::Mac,
    }
}

fn text(data: &str) -> GridInput {
    GridInput::Text { data: data.into() }
}

/// A complete first screen: hello at `cols` by `rows`, the state with `exit`, `text` on the first row, one frame.
fn screen(cols: u16, rows: u16, text: &str, exit: serde_json::Value) -> Vec<GridOutput> {
    [
        serde_json::json!({"t":"hello","cols":cols,"rows":rows,"history_cap":0}),
        serde_json::json!({"t":"state","mouse":"off","focus":false,"alt_screen":false,
            "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":exit}),
        serde_json::json!({"t":"rows","rows":[[0,{"w":false,"r":[[0,text.len(),text,[0,-1,-1]]]}]]}),
        frame(1, cols, rows),
    ]
    .into_iter()
    .map(|json| serde_json::from_value(json).unwrap())
    .collect()
}

/// A frame committing revision `rev` of a `cols` by `rows` screen.
pub(in crate::terminal) fn frame(rev: u64, cols: u16, rows: u16) -> serde_json::Value {
    serde_json::json!({"t":"frame","rev":rev,"cols":cols,"rows":rows,
        "cursor":{"x":0,"y":0,"visible":true,"shape":"block","blink":false}})
}

/// Live output after a first screen: `text` on the first row, committed as revision `rev`.
fn update(rev: u64, cols: u16, rows: u16, text: &str) -> [GridOutput; 2] {
    let rows_message = serde_json::json!({"t":"rows","rows":[[0,{"w":false,"r":[[0,text.len(),text,[0,-1,-1]]]}]]});
    [
        serde_json::from_value(rows_message).unwrap(),
        serde_json::from_value(frame(rev, cols, rows)).unwrap(),
    ]
}

/// Apply `rows`, committed as revision `rev` of a [`FITTED`] screen, to `owner`'s view inside the caller's window update,
/// and return the address of the link now under the resting pointer.
///
/// Output sent through the fake stream is applied in an update of its own, and the test context draws a dirty window
/// when an update returns, so a click that follows always meets the new frame. A test of the moment before that frame
/// calls this and then [`test_support::click_before_redraw`] in one update.
pub(in crate::terminal) fn output_before_redraw(
    owner: &Entity<AttachedTerminal>,
    rows: serde_json::Value,
    rev: u64,
    cx: &mut App,
) -> Option<String> {
    let rows = serde_json::from_value(serde_json::json!({"t":"rows","rows":rows})).unwrap();
    let commit = serde_json::from_value(frame(rev, FITTED.0, FITTED.1)).unwrap();
    let view = owner.read(cx).committed.clone();
    let view = view.expect("the premise: the terminal shows its first screen");
    view.update(cx, |view, cx| {
        view.apply([rows, commit], cx).1.unwrap();
        view.hovered_link().map(|link| link.uri.clone())
    })
}

/// The size the old app's fit gives the test pane: 816 by 496 less 8 pixels of padding a side is 800 by 480; less the
/// 14-pixel scrollbar column that is 786 pixels of 10-pixel cells and 480 pixels of 22-pixel rows.
pub(in crate::terminal) const FITTED: (u16, u16) = (78, 21);

// ---- Fit -----------------------------------------------------------------------------------------------------------

/// The fit is the old app's arithmetic, which the program's size follows: an 80x24 reference cell, the scrollbar's
/// column left out, whole pixels, a 2x1 floor and a 1000x1000 ceiling, and nothing at all for an unmeasured pane. A
/// drift here resizes every program by a column or a row.
#[test]
fn the_fit_is_the_old_apps() {
    assert_eq!(fit(metrics(), 800., 480., 1.), Some(FITTED));
    // Fractional room counts in whole pixels, as `parseInt` read it.
    assert_eq!(fit(metrics(), 800.9, 480.9, 1.), Some(FITTED));
    assert_eq!(fit(metrics(), 20., 10., 1.), Some((2, 1)));
    assert_eq!(fit(metrics(), 100_000., 100_000., 1.), Some((1000, 1000)));
    assert_eq!(fit(metrics(), 0., 480., 1.), None);
    assert_eq!(fit(metrics(), 800., -3., 1.), None);
    // On a 2x display the row rounds up to whole device pixels (21.6 becomes 22) while the advance stays 10.3: 786
    // pixels hold 76 columns.
    let odd = CellMetrics::new(10.3, 21.6, 16.).unwrap();
    assert_eq!(fit(odd, 800., 480., 2.), Some((76, 21)));
}

/// Fit before attach: the stream is opened only after the pane was measured, and at the size it will be drawn at, so
/// the replay is rendered for the real size. An eager default-size attach followed by a resize lost replayed lines in
/// the prototype. Until a screen arrives the pane shows the old app's catch-up placeholder, which a screen reader can
/// read (R-R6TZG), and no status line.
#[gpui::test]
fn the_stream_opens_at_the_fitted_size(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let asked = h.opened.borrow().as_ref().map(|(_, asked)| *asked);
    assert_eq!(
        asked,
        Some(FakeAttach {
            cols: FITTED.0,
            rows: FITTED.1,
            resize_on_open: None,
        })
    );
    // The fake agrees: its displacing attach carries the size the stream was opened with.
    assert_eq!(
        h.fake().attach(),
        FakeAttach {
            cols: FITTED.0,
            rows: FITTED.1,
            resize_on_open: None,
        }
    );
    let placeholder = test_support::label(h.cx, "terminal-connecting");
    assert_eq!(placeholder.as_deref(), Some(super::CONNECTING_TEXT));
    assert_eq!(h.status(), None);
    assert_eq!(h.text(), None);
    assert_eq!(h.fake().received(), []);
}

/// A changed size goes out as one resize, and a redraw at the same size sends nothing: each resize can reflow the
/// program's screen and its history, so a repeated one is not free. That holds while the first attach is still
/// connecting too, where the helm client sends the new size as soon as the socket opens; the owner must not resend it
/// once the attachment is live, which it once did to work around a client that dropped that resize.
#[gpui::test]
fn a_new_size_is_sent_once(cx: &mut TestAppContext) {
    let h = harness(cx);
    h.size.set((PANE.0 - 40., PANE.1));
    redraw(h.cx);
    redraw(h.cx);
    let smaller = (FITTED.0 - 4, FITTED.1);
    assert_eq!(
        h.fake().received(),
        [FakeTerminalRequest::Resize {
            cols: smaller.0,
            rows: smaller.1
        }]
    );
    // The fake's attach was built when the stream started attaching, so its query still asks for the first size, and
    // the new one follows as the socket's first message.
    let asked = h.fake().attach();
    assert_eq!((asked.cols, asked.rows), FITTED);
    assert_eq!(asked.resize_on_open, Some(smaller));
    for message in screen(asked.cols, asked.rows, "x", serde_json::Value::Null) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert_eq!(
        h.fake().received(),
        [],
        "the owner does not resend the size once the attachment is live"
    );
    // Live: a later resize goes out once and is not repeated.
    h.size.set(PANE);
    redraw(h.cx);
    assert_eq!(
        h.fake().received(),
        [FakeTerminalRequest::Resize {
            cols: FITTED.0,
            rows: FITTED.1
        }]
    );
}

/// The pane owns the program's size (R-0BN45: "the PTY resizes to it"), so a first screen that arrives at another size
/// than the pane fits (an attach-time resize the supervisor clamped or lost) must be corrected, once, or the program
/// keeps drawing for a grid the pane does not show. Specified: the attach asks for the fitted size; when its replay
/// says hello at two columns fewer, the owner sends one resize to the fitted size, and a later redraw sends nothing
/// more; after a dropped link, the reconnect's first screen at the wrong size gets one resize again, and so does the
/// first screen of the user's Reconnect after a stall, an attach of its own that never passes through the stream's
/// reconnecting.
#[gpui::test]
fn a_first_screen_at_another_size_is_resized_once(cx: &mut TestAppContext) {
    let h = harness(cx);
    let asked = h.fake().attach();
    assert_eq!(
        (asked.cols, asked.rows),
        FITTED,
        "the premise: the attach asks for the fit"
    );
    for message in screen(FITTED.0 - 2, FITTED.1, "narrow", serde_json::Value::Null) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert_eq!(
        h.fake().received(),
        [FakeTerminalRequest::Resize {
            cols: FITTED.0,
            rows: FITTED.1
        }]
    );
    redraw(h.cx);
    assert_eq!(h.fake().received(), [], "once");

    // A reconnect is a new attach: its first screen at the wrong size is corrected too.
    h.fake().drop_link();
    settle(h.cx);
    h.fake().attach();
    for message in screen(FITTED.0 - 2, FITTED.1, "narrow", serde_json::Value::Null) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert_eq!(
        h.fake().received(),
        [FakeTerminalRequest::Resize {
            cols: FITTED.0,
            rows: FITTED.1
        }],
        "and after a reconnect"
    );

    // Reconnect never passes through the stream's reconnecting, and the attach before it already sent its correction.
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    let owner = h.owner.clone();
    h.cx.update(|_, cx| owner.update(cx, |owner, cx| owner.reconnect(cx)));
    settle(h.cx);
    h.fake().attach();
    for message in screen(FITTED.0 + 3, FITTED.1, "wide", serde_json::Value::Null) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert_eq!(
        h.fake().received(),
        [
            FakeTerminalRequest::TakeControl,
            FakeTerminalRequest::Resize {
                cols: FITTED.0,
                rows: FITTED.1
            }
        ],
        "and after Reconnect"
    );
}

/// What the bundled font measures at 13 points, 0.6 and 1.32 times the size (the terminal module's cell test pins
/// that). Its 7.8-pixel advance is no whole number of pixels, which is where a fit that depended on the size it fitted
/// before could round a column differently; the old grid-fit test used the same advance for that reason.
fn thirteen_points() -> CellMetrics {
    CellMetrics::new(7.8, 17.16, 13.).unwrap()
}

/// The pane, at the origin, that leaves the grid `room` pixels for its columns and `height` for its rows: the room
/// plus the scrollbar's column, and the padding on each side.
fn pane_for(room: f32, height: f32) -> Bounds<Pixels> {
    let width = room + SCROLLBAR_WIDTH + 2. * PANE_PADDING;
    let pane = gpui::size(px(width), px(height + 2. * PANE_PADDING));
    Bounds::new(point(px(0.), px(0.)), pane)
}

/// A new owner of `s1`'s agent terminal at `metrics`, for the harness's UI session, whose opener reports into the
/// returned slot. It is drawn nowhere: a test fits it by calling `fitted` as the pane does after each frame, which
/// lets it name a display scale the test window does not have.
fn undrawn_owner(h: &mut Harness, metrics: CellMetrics) -> (Entity<AttachedTerminal>, Opened) {
    let connection = h.connection.clone();
    let slot: Opened = Rc::default();
    let opened = slot.clone();
    let owner = h.cx.update(|_, cx| {
        let session = connection.read(cx).session().cloned().unwrap();
        let target = TerminalTarget {
            session: "s1".into(),
            tab: None,
            lease: AttachmentLease::new(),
        };
        cx.new(|cx| AttachedTerminal::new(&session, target, metrics, opener(slot), cx))
    });
    (owner, opened)
}

/// A new owner of `s1`'s agent terminal at `metrics`, in a window of its own, in a pane of `size` from its very first
/// frame: what a session switch makes, a fresh terminal in the pane the last one was drawn in. Returns its opener's
/// slot, the pane's size and the window's context.
fn owner_window(
    h: &mut Harness,
    metrics: CellMetrics,
    size: (f32, f32),
) -> (Opened, Rc<Cell<(f32, f32)>>, VisualTestContext) {
    let connection = h.connection.clone();
    let slot: Opened = Rc::default();
    let opened = slot.clone();
    let (pane, mut window) = test_support::another_window(h.cx, |window, cx| {
        let session = connection.read(cx).session().cloned().unwrap();
        let target = TerminalTarget {
            session: "s1".into(),
            tab: None,
            lease: AttachmentLease::new(),
        };
        let owner = cx.new(|cx| AttachedTerminal::new(&session, target, metrics, opener(slot), cx));
        let pane = Pane::new(owner, None, window, cx);
        pane.size.set(size);
        pane
    });
    let size = window.update(|_, cx| pane.read(cx).size.clone());
    (opened, size, window)
}

/// The resizes `opened`'s fake stream received since the last look, as sizes.
pub(in crate::terminal) fn resizes(opened: &Opened) -> Vec<(u16, u16)> {
    let mut opened = opened.borrow_mut();
    let fake = &mut opened.as_mut().expect("the owner opened a stream").0;
    let received = fake.received().into_iter();
    received
        .filter_map(|request| match request {
            FakeTerminalRequest::Resize { cols, rows } => Some((cols, rows)),
            _ => None,
        })
        .collect()
}

/// The size `opened`'s stream was opened at.
fn opened_at(opened: &Opened) -> (u16, u16) {
    let asked = opened
        .borrow()
        .as_ref()
        .expect("the owner opened a stream")
        .1;
    (asked.cols, asked.rows)
}

/// The same pane must give the program the same size however the pane got there: the old app once fitted from its
/// current size, so with a fractional advance a pane that grew by two pixels kept 84 columns where a fresh mount of it
/// fitted 83, and the program's size depended on the window's history. GPUI's fit reads only the pane, the cell and
/// the scale, so this is a fence against reintroducing that.
///
/// Specified: at 13 points (a 7.8-pixel advance) and scale 1.5, an owner fitted to rooms of 800x500, 653x400 and
/// 655x402 in turn opens at 102x28 and sends one resize, to exactly the size a fresh owner opens at for 655x402, which
/// is 83 columns.
#[gpui::test]
fn a_resize_history_ends_at_the_size_a_fresh_owner_fits(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let history = [
        pane_for(800., 500.),
        pane_for(653., 400.),
        pane_for(655., 402.),
    ];
    let (resized, resized_opened) = undrawn_owner(&mut h, thirteen_points());
    for pane in history {
        h.cx.update(|_, cx| resized.update(cx, |owner, cx| owner.fitted(pane, 1.5, cx)));
    }
    let (fresh, fresh_opened) = undrawn_owner(&mut h, thirteen_points());
    h.cx.update(|_, cx| fresh.update(cx, |owner, cx| owner.fitted(history[2], 1.5, cx)));
    settle(h.cx);
    let fresh_size = opened_at(&fresh_opened);
    assert_eq!(fresh_size.0, 83, "the premise: 655 pixels hold 83 columns");
    assert_eq!(
        opened_at(&resized_opened),
        (102, 28),
        "the premise: the history starts elsewhere"
    );
    assert_eq!(resizes(&resized_opened), [fresh_size]);
}

/// The fit is the old app's documented formula at every text size and display scale, with the bundled font's real
/// measurements: a fit that drifted at one size or scale would give the program another size than the old app did
/// only for the users at that zoom or on that display. The formula is restated here from the old grid-fit test rather
/// than taken from the code, so a change to either shows up.
///
/// Specified: for every text size from 9 to 28 points at scales 1, 1.5 and 2, a room of 987.6 by 595.3 pixels (no
/// round multiple of any cell, and fractions the fit must drop) fits `floor((987 - 14) / w)` columns and
/// `floor(595 / h)` rows, clamped to 2x1 and 1000x1000, where the measured character's advance `a` and height `c` give
/// `w = round(a * s * 80 / s) / 80` and `h = round(ceil(c * s) * 24 / s) / 24` at scale `s`.
#[test]
fn the_fit_is_the_documented_formula_at_every_text_size_and_scale() {
    let mut cx = test_support::headless().unwrap();
    let (room, height) = (987.6_f32, 595.3_f32);
    for points in super::super::TextSize::MIN..=super::super::TextSize::MAX {
        let m = cx
            .update(|cx| CellMetrics::measure(super::super::TextSize::new(points), cx))
            .unwrap();
        let (a, c) = (f64::from(m.char_width), f64::from(m.char_height));
        for s in [1., 1.5, 2.] {
            let w = (a * s * 80. / s).round() / 80.;
            let h = ((c * s).ceil() * 24. / s).round() / 24.;
            let cols = ((987. - 14.) / w).floor().clamp(2., 1000.) as u16;
            let rows = (595. / h).floor().clamp(1., 1000.) as u16;
            assert_eq!(
                fit(m, room, height, s as f32),
                Some((cols, rows)),
                "{points} points at scale {s}"
            );
        }
    }
}

/// Switching sessions makes a new terminal in the pane the last one was drawn in, and it must ask for the size the
/// program already has: an attach at another size, or a resize right after one, makes the program redraw, which the
/// old app's switch test watched for as a quiet program's full-width text and rules moving on a switch back. Run at
/// 13 points like the old test; a fit that depended on the size fitted before is guarded by
/// `a_resize_history_ends_at_the_size_a_fresh_owner_fits`, not here.
///
/// Specified: a live owner taken through two pane sizes ends at another size than it opened at; after its window
/// closes, a new owner in a pane of the last size opens its stream at exactly the last size the first one sent, and
/// through its replay and a redraw sends no resize at all.
#[gpui::test]
fn a_fresh_owner_on_the_same_pane_asks_for_the_last_size_and_resizes_nothing(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let (first, first_size, mut first_window) = owner_window(&mut h, thirteen_points(), PANE);
    let live = |opened: &Opened, window: &mut VisualTestContext| {
        let asked = opened.borrow_mut().as_mut().unwrap().0.attach();
        for message in screen(asked.cols, asked.rows, "x", serde_json::Value::Null) {
            opened.borrow_mut().as_mut().unwrap().0.output(message);
        }
        opened.borrow_mut().as_mut().unwrap().0.replay_complete();
        settle(window);
    };
    live(&first, &mut first_window);
    let history = [(PANE.0 - 117., PANE.1 - 63.), (PANE.0 - 41., PANE.1 - 22.)];
    for pane in history {
        first_size.set(pane);
        redraw(&mut first_window);
    }
    let last = *resizes(&first)
        .last()
        .expect("the premise: the history resized the program");
    assert_ne!(
        last,
        opened_at(&first),
        "the premise: the history ends at another size than it began at"
    );
    first_window.update(|window, _| window.remove_window());
    first_window.run_until_parked();

    let (fresh, _, mut fresh_window) = owner_window(&mut h, thirteen_points(), history[1]);
    assert_eq!(opened_at(&fresh), last);
    live(&fresh, &mut fresh_window);
    redraw(&mut fresh_window);
    assert_eq!(resizes(&fresh), []);
}

// ---- Delivery ------------------------------------------------------------------------------------------------------

/// Staged replay: a new attachment's replay goes to a view that is not drawn, so the last complete screen stays up
/// through a reconnect and nothing redraws while the replay arrives; the replay replaces it in one redraw when the
/// helm says it is complete. A replay cut off by a detach is dropped and the old screen stays.
#[gpui::test]
fn a_replay_is_shown_only_once_complete(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("first");
    assert_eq!(h.text().as_deref().map(first_line), Some("first"));
    assert!(h.read(|owner, _| owner.is_live()));

    h.fake().drop_link();
    settle(h.cx);
    assert!(
        h.read(|owner, _| owner.reconnecting()),
        "the premise: reconnecting"
    );
    let asked = h.fake().attach();
    h.fake()
        .output(screen(asked.cols, asked.rows, "second", serde_json::Value::Null)[0].clone());
    settle(h.cx);
    // The attachment is announced: no status line, the old screen still up, not live.
    assert_eq!(h.status(), None);
    assert!(!h.read(|owner, _| owner.is_live()));

    h.reset_renders();
    for message in screen(asked.cols, asked.rows, "second", serde_json::Value::Null)
        .into_iter()
        .skip(1)
    {
        h.fake().output(message);
    }
    settle(h.cx);
    assert_eq!(h.text().as_deref().map(first_line), Some("first"));
    assert_eq!(
        (h.renders("attached-terminal"), h.renders("terminal")),
        (0, 0)
    );

    h.fake().replay_complete();
    settle(h.cx);
    assert_eq!(h.text().as_deref().map(first_line), Some("second"));
    assert_eq!(h.renders("attached-terminal"), 1);
    assert!(h.read(|owner, _| owner.is_live()));

    // A stall in the middle of the next replay keeps the second screen.
    h.fake().drop_link();
    let asked = h.fake().attach();
    for message in screen(asked.cols, asked.rows, "third", serde_json::Value::Null) {
        h.fake().output(message);
    }
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    assert_eq!(h.text().as_deref().map(first_line), Some("second"));
}

/// A single layout of hard-ended rows. The row labels in history_chunk
/// are also the logical line numbers, even after a prefix is evicted.
pub(in crate::terminal) fn history_origin(dropped: usize, end: usize) -> HistoryOrigin {
    HistoryOrigin {
        generation: [1; 16],
        clears: 0,
        dropped: dropped as u64,
        end_line: end as u64,
        end_offset: 0,
    }
}

/// A resize or palette rewrite preserves the history generation.
fn resend(dropped: usize, end: usize) -> GridOutput {
    GridOutput::HistoryReset {
        origin: Some(history_origin(dropped, end)),
    }
}

/// Tests without reading-place assertions may replay arbitrary wrapped
/// rows. Omit the optional history coordinates in those fixtures.
fn first_screen(cols: u16, rows: u16, text: &str) -> Vec<GridOutput> {
    first_screen_for(cols, rows, text, Some(1), None)
}

/// Replay through the first frame, leaving room for 1000 history rows.
/// Shell tabs and older supervisors omit the run number.
pub(in crate::terminal) fn first_screen_for(
    cols: u16,
    rows: u16,
    text: &str,
    agent_generation: Option<i64>,
    origin: Option<HistoryOrigin>,
) -> Vec<GridOutput> {
    let mut replay = screen(cols, rows, text, serde_json::Value::Null);
    replay[0] = GridOutput::Hello {
        cols,
        rows,
        history_cap: 1000,
        agent_generation,
        origin,
    };
    replay
}

/// A history message carrying `lines` lines ("h0" oldest) at `cols`.
pub(in crate::terminal) fn history(lines: usize, cols: u16) -> GridOutput {
    history_chunk(0..lines, cols)
}

/// Split the same numbered history wherever a resend might yield to a frame.
fn history_chunk(lines: std::ops::Range<usize>, cols: u16) -> GridOutput {
    let first = lines.start;
    let rows: Vec<_> = lines
        .map(|i| {
            let text = format!("h{i}");
            serde_json::json!({"w":false,"r":[[0,text.len(),text,[0,-1,-1]]]})
        })
        .collect();
    serde_json::from_value(serde_json::json!({"t":"history","first":first,"rows":rows,"cols":cols}))
        .unwrap()
}

/// A resize takes effect before its history arrives. Keep the old top
/// through that gap, clear stale selection coordinates, and recover the
/// same line even if a second reset interrupts the first resend.
#[gpui::test]
fn a_text_size_step_keeps_the_reading_place_across_history_chunks(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.scroll_view(-20);
    assert_eq!(first_line(&h.text().unwrap()), "h20");
    let view = h.read(|owner, _| owner.committed.clone().unwrap());
    h.cx.update(|_, cx| {
        view.update(cx, |view, cx| view.select_all(cx));
        super::super::text_size::step(1, cx);
    });
    settle(h.cx);
    assert!(h.selection().is_some());
    let (cols, rows) = h.read(|owner, _| owner.fit.unwrap());
    assert_ne!((cols, rows), FITTED);
    h.fake()
        .output(serde_json::from_value(frame(2, cols, rows)).unwrap());
    settle(h.cx);
    assert_eq!(first_line(&h.text().unwrap()), "h20");
    assert_eq!(h.selection(), None);
    for count in [5, 20] {
        h.fake().output(resend(0, 40));
        h.fake().output(history(count, cols));
        settle(h.cx);
        assert!(h.following(), "h20 is still owed");
    }
    h.fake()
        .output(serde_json::from_value(frame(3, cols, rows)).unwrap());
    settle(h.cx);
    h.fake().output(history_chunk(20..40, cols));
    settle(h.cx);
    assert_eq!(first_line(&h.text().unwrap()), "h20");
}

/// A palette change can replace history in one delivery. Even with
/// identical text and numbering, the old paint must stop authorizing clicks.
#[gpui::test]
fn one_batch_restores_history_and_withdraws_the_old_paint(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.scroll_view(-20);
    let view = h.read(|owner, _| owner.committed.clone().unwrap());
    h.cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            assert!(view.painted_grid.get().is_some());
            assert_eq!(first_line(&view.terminal_text().unwrap()), "h20");
            view.apply([resend(0, 40), history(40, FITTED.0)], cx)
                .1
                .unwrap();
            assert_eq!(first_line(&view.terminal_text().unwrap()), "h20");
            assert!(view.painted_grid.get().is_none());
        })
    });
}

/// After CSI 3 J the first new output has already entered history before
/// the shift reaches the viewer. Clamping to that row would pull the
/// terminal away from live output. Later appends mustn't revive the place.
#[gpui::test]
fn a_live_shift_after_erasure_forgets_the_missing_place(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.scroll_view(-20);
    assert_eq!(first_line(&h.text().unwrap()), "h20");
    let mut shift = frame(2, FITTED.0, FITTED.1);
    shift["shift"] = serde_json::json!(1);
    h.fake().output(GridOutput::HistoryReset {
        origin: Some(HistoryOrigin {
            clears: 1,
            ..history_origin(0, 1)
        }),
    });
    h.fake().output(history(1, FITTED.0));
    h.fake().output(serde_json::from_value(shift).unwrap());
    settle(h.cx);
    assert_eq!(
        h.read(|owner, cx| owner
            .committed
            .as_ref()
            .unwrap()
            .read(cx)
            .model
            .history()
            .len()),
        1
    );
    assert!(h.following());
    h.fake().output(history_chunk(1..40, FITTED.0));
    settle(h.cx);
    assert!(h.following());
}

/// An older sender can omit the boundary. Even identical history
/// arriving now and again on reconnect must leave the view following.
#[gpui::test]
fn a_live_resend_that_lost_the_passage_stays_live_on_reconnect(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.scroll_view(-20);
    assert_eq!(first_line(&h.text().unwrap()), "h20");
    h.fake().output(GridOutput::HistoryReset { origin: None });
    h.fake().output(history(40, FITTED.0));
    settle(h.cx);
    assert!(h.following());
    h.fake().drop_link();
    settle(h.cx);
    h.attach_with_history(40);
    assert!(h.following());
    assert_eq!(first_line(&h.text().unwrap()), "screen");
}

/// The user's choice during a resend wins, including typing while the
/// incomplete view is temporarily following the bottom.
#[gpui::test]
fn scrolling_or_typing_cancels_a_pending_restore(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    for typing in [false, true] {
        h.scroll_view(-20);
        assert_eq!(first_line(&h.text().unwrap()), "h20");
        h.fake().output(resend(0, 40));
        h.fake().output(history(5, FITTED.0));
        settle(h.cx);
        assert!(h.following());
        if typing {
            assert!(h.focused(&owner));
            keys(h.cx, "a");
            assert_eq!(h.sent(), [(key("a", 65), true)]);
        } else {
            h.scroll_view(-2);
            assert_eq!(first_line(&h.text().unwrap()), "h3");
        }
        h.fake().output(history_chunk(5..40, FITTED.0));
        settle(h.cx);
        assert_eq!(
            first_line(&h.text().unwrap()),
            if typing { "screen" } else { "h3" }
        );
        h.scroll_view(100);
    }
}

/// Only the swap knows where the user left the disconnected screen.
/// New output can move the bottom, and a later replay can lose the
/// line to eviction. Clamp to the oldest remaining line.
#[gpui::test]
fn reconnect_keeps_a_disconnected_wheel_turn_and_clamps_an_evicted_place(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.fake().drop_link();
    settle(h.cx);
    assert!(!h.read(|owner, _| owner.is_live()));
    h.wheel(1.);
    let top = first_line(&h.text().unwrap()).to_owned();
    assert!(top.starts_with('h'));
    h.attach_with_history(80);
    assert_eq!(first_line(&h.text().unwrap()), top);
    h.fake().drop_link();
    settle(h.cx);
    let asked = h.fake().attach();
    for message in first_screen_for(
        asked.cols,
        asked.rows,
        "screen",
        Some(1),
        Some(history_origin(77, 80)),
    ) {
        h.fake().output(message);
    }
    h.fake().output(history_chunk(77..80, asked.cols));
    h.fake().replay_complete();
    settle(h.cx);
    assert_eq!(first_line(&h.text().unwrap()), "h77");
}

/// A reconnect takes its place from the screen still visible during the
/// outage. Even identical history cannot identify the run when either
/// attachment omits it, including when both omit it.
#[gpui::test]
fn a_missing_run_on_either_attachment_keeps_reconnect_live(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    for next in [None, None, Some(1)] {
        h.scroll_view(-20);
        assert_eq!(first_line(&h.text().unwrap()), "h20");
        h.fake().drop_link();
        settle(h.cx);
        assert!(!h.read(|owner, _| owner.is_live()));
        h.attach_run(40, next);
        assert!(h.read(|owner, _| owner.is_live()));
        assert_eq!(first_line(&h.text().unwrap()), "screen");
        assert!(h.following());
    }
}

/// A resize can end catch-up before the saved line. Keep waiting for
/// the live reset unless the user chooses another line.
#[gpui::test]
fn a_reset_after_partial_catch_up_restores_the_original_place(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    for manual in [false, true] {
        h.scroll_view(100);
        h.scroll_view(-20);
        assert_eq!(first_line(&h.text().unwrap()), "h20");
        h.fake().drop_link();
        settle(h.cx);
        let asked = h.fake().attach();
        for message in first_screen_for(
            asked.cols,
            asked.rows,
            "screen",
            Some(1),
            Some(history_origin(0, 40)),
        ) {
            h.fake().output(message);
        }
        h.fake().output(history(5, asked.cols));
        h.fake().replay_complete();
        settle(h.cx);
        assert!(h.following());
        h.fake()
            .output(serde_json::from_value(frame(2, FITTED.0, FITTED.1)).unwrap());
        settle(h.cx);
        if manual {
            h.scroll_view(-2);
        }
        // Another reset can interrupt this one after only five lines.
        h.fake().output(resend(0, 40));
        h.fake().output(history(5, FITTED.0));
        settle(h.cx);
        assert_eq!(
            first_line(&h.text().unwrap()),
            if manual { "h3" } else { "screen" }
        );
        h.fake().output(resend(0, 40));
        h.fake().output(history(40, FITTED.0));
        settle(h.cx);
        assert_eq!(
            first_line(&h.text().unwrap()),
            if manual { "h3" } else { "h20" }
        );
    }
}

/// A pause after Hello can reveal the grid before we know whether
/// the program exited in full screen. Its retained frame still has
/// primary history above it, including the line the reader left on.
#[gpui::test]
fn idle_before_state_keeps_history_above_an_exited_alternate_screen(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    // The exit banner clips the first painted row. Check the first
    // readable row both mid-history and at the very top.
    let visible = |h: &mut Harness<'_>| {
        let lifted = h.read(|owner, cx| {
            let view = owner.committed.as_ref().unwrap().read(cx);
            usize::from(owner.placement(view, cx).unwrap().lifted_rows)
        });
        h.text().unwrap().lines().nth(lifted).unwrap().to_owned()
    };
    for expected in [None, Some("h21"), Some("h0")] {
        if let Some(line) = expected {
            h.scroll_view(if line == "h0" { -1000 } else { -20 });
            assert_eq!(visible(&mut h), line);
            h.fake().drop_link();
            settle(h.cx);
        }
        let asked = h.fake().attach();
        let mut replay = first_screen_for(
            asked.cols,
            asked.rows,
            "end",
            Some(1),
            Some(history_origin(0, 40)),
        )
        .into_iter();
        h.fake().output(replay.next().unwrap());
        if expected.is_some() {
            h.fake().replay_idle();
            settle(h.cx);
        }
        for mut message in replay {
            if let GridOutput::State(state) = &mut message {
                state.alt_screen = true;
                state.exit = Some(ExitState::Signal(15));
            }
            h.fake().output(message);
        }
        h.fake().output(history(40, asked.cols));
        h.fake().replay_complete();
        settle(h.cx);
        if let Some(line) = expected {
            assert_eq!(visible(&mut h), line);
        }
    }
}

/// An unchanged run is insufficient if the supervisor reconstructed
/// history, the program cleared it, or an older peer omits coordinates.
/// Identical numbered rows should still leave the reader on the screen.
#[gpui::test]
fn reconnect_requires_the_same_history_generation(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let origin = history_origin(0, 40);
    for replacement in [
        None,
        Some(HistoryOrigin {
            generation: [2; 16],
            ..origin
        }),
        Some(HistoryOrigin {
            clears: 1,
            ..origin
        }),
    ] {
        h.attach_with_history(40);
        h.scroll_view(-20);
        assert_eq!(first_line(&h.text().unwrap()), "h20");
        h.fake().drop_link();
        settle(h.cx);
        let asked = h.fake().attach();
        for message in first_screen_for(asked.cols, asked.rows, "screen", Some(1), replacement) {
            h.fake().output(message);
        }
        h.fake().output(history(40, asked.cols));
        h.fake().replay_complete();
        settle(h.cx);
        assert!(h.read(|owner, _| owner.is_live()));
        assert!(h.following());
        h.fake().drop_link();
        settle(h.cx);
    }
}

/// A larger pane can pull the last prompt onto the screen, but seeing
/// the same prompt there during an idle replay doesn't prove it moved.
/// The real history row must still win when the final chunk arrives.
#[gpui::test]
fn idle_on_a_taller_screen_waits_for_the_last_history_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.scroll_view(-1);
    assert_eq!(first_line(&h.text().unwrap()), "h39");
    h.fake().drop_link();
    settle(h.cx);
    let asked = h.fake().attach();
    for message in first_screen_for(
        asked.cols,
        asked.rows + 1,
        "h39",
        Some(1),
        Some(history_origin(0, 40)),
    ) {
        h.fake().output(message);
    }
    h.fake().output(history(39, asked.cols));
    h.fake().replay_idle();
    settle(h.cx);
    assert!(h.following());
    h.fake().output(history_chunk(39..40, asked.cols));
    h.fake().replay_complete();
    settle(h.cx);
    assert!(!h.following());
    assert_eq!(first_line(&h.text().unwrap()), "h39");
}

/// The last replay chunk can be batched with the first live shift.
/// Batching must restore the same row as separate deliveries.
#[gpui::test]
fn an_idle_replay_finds_its_place_in_the_first_live_batch(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.scroll_view(-20);
    assert_eq!(first_line(&h.text().unwrap()), "h20");
    h.fake().drop_link();
    settle(h.cx);
    let asked = h.fake().attach();
    for message in first_screen_for(
        asked.cols,
        asked.rows,
        "screen",
        Some(1),
        Some(history_origin(0, 40)),
    ) {
        h.fake().output(message);
    }
    h.fake().output(history(5, asked.cols));
    h.fake().replay_idle();
    settle(h.cx);
    assert!(h.following());
    let mut shift = frame(3, asked.cols, asked.rows);
    shift["shift"] = serde_json::json!(1);
    let owner = h.owner.clone();
    h.cx.update(|_, cx| {
        owner.update(cx, |owner, cx| {
            assert!(owner.deliver(
                vec![
                    TerminalEvent::Output(history_chunk(5..40, asked.cols)),
                    TerminalEvent::Output(
                        serde_json::from_value(frame(2, asked.cols, asked.rows)).unwrap()
                    ),
                    TerminalEvent::Output(history_chunk(40..41, asked.cols)),
                    TerminalEvent::Output(serde_json::from_value(shift).unwrap()),
                ],
                cx
            ));
        });
    });
    settle(h.cx);
    assert_eq!(first_line(&h.text().unwrap()), "h20");
}

/// An eviction while catching up can start a longer resend before the
/// swap. A reader scrolling the old view now still gets the boundary at
/// attach. Of h38 and h39 only h38 was in history then, even though
/// both rows arrive.
#[gpui::test]
fn a_staged_reset_cannot_extend_the_attach_cutoff(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    for delta in [-1, -2] {
        h.attach_with_history(40);
        h.fake().drop_link();
        settle(h.cx);
        let asked = h.fake().attach();
        for message in first_screen_for(
            asked.cols,
            asked.rows + 1,
            "h39",
            Some(1),
            Some(history_origin(0, 39)),
        ) {
            h.fake().output(message);
        }
        h.fake().output(history(1, asked.cols));
        h.fake().output(resend(2, 40));
        h.fake().output(history_chunk(2..40, asked.cols));
        settle(h.cx);
        assert!(!h.read(|owner, _| owner.is_live()));
        h.scroll_view(delta);
        assert_eq!(
            first_line(&h.text().unwrap()),
            if delta == -1 { "h39" } else { "h38" }
        );
        h.fake().replay_complete();
        settle(h.cx);
        assert!(h.read(|owner, _| owner.is_live()));
        assert_eq!(h.following(), delta == -1);
        if delta == -2 {
            assert_eq!(first_line(&h.text().unwrap()), "h38");
        }
        h.fake().drop_link();
        settle(h.cx);
    }
}

/// A partial trim can shorten a wrapped line's retained prefix and
/// another reset can lengthen it again. A place past the intervening
/// cutoff stays live. A fresh choice in the new history still works.
#[gpui::test]
fn staged_resets_keep_the_shortest_wrapped_prefix(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let cols = FITTED.0;
    let prompt = "a".repeat(usize::from(cols));
    let origin = |rows: u64| {
        Some(HistoryOrigin {
            end_offset: rows * u64::from(cols),
            ..history_origin(0, 0)
        })
    };
    let chunk = |first: u64, count: usize| {
        serde_json::from_value(serde_json::json!({
            "t":"history", "first":first, "oldest":first, "cols":cols,
            "rows":vec![text_row(&prompt, true); count]
        }))
        .unwrap()
    };
    for (first, interrupted, following) in [(0, false, true), (4, true, true), (4, false, false)] {
        let asked = h.fake().attach();
        assert_eq!(asked.cols, cols);
        for message in first_screen_for(cols, asked.rows, "live", Some(1), origin(3)) {
            h.fake().output(message);
        }
        if interrupted {
            h.fake().output(chunk(0, 1));
            h.fake()
                .output(GridOutput::HistoryReset { origin: origin(2) });
            h.fake().output(chunk(2, 1));
            h.fake()
                .output(GridOutput::HistoryReset { origin: origin(3) });
        }
        h.fake().output(chunk(first, 3));
        h.fake().replay_complete();
        settle(h.cx);
        assert!(h.read(|owner, _| owner.is_live()));
        assert_eq!(h.following(), following);
        if following {
            h.scroll_view(-1);
        }
        assert_eq!(first_line(&h.text().unwrap()), prompt);
        if following {
            h.fake().drop_link();
            settle(h.cx);
        }
    }
}

/// The last row moves onto the live screen at the first reset. Even
/// in a single delivery neither an append nor a subsequent reset may
/// pick it up again. Reused row numbers alone cannot decide this.
#[gpui::test]
fn an_intervening_reset_cannot_revive_a_live_prompt(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let view = h.read(|owner, _| owner.committed.clone().unwrap());
    for another_reset in [false, true] {
        h.scroll_view(-1);
        assert_eq!(first_line(&h.text().unwrap()), "h39");
        h.cx.update(|_, cx| {
            view.update(cx, |view, cx| {
                let mut messages = vec![
                    resend(0, 39),
                    history(39, FITTED.0),
                    history_chunk(39..40, FITTED.0),
                ];
                if another_reset {
                    messages.extend([resend(0, 40), history(40, FITTED.0)]);
                }
                view.apply(messages, cx).1.unwrap();
                assert_eq!(view.model.history().len(), 40);
                assert!(view.is_following());
            });
        });
    }
}

/// Eviction can move the passage earlier in a shorter resend. No later
/// frame is guaranteed. As soon as its own row arrives, show it.
#[gpui::test]
fn a_shorter_live_resend_finds_a_shifted_place_without_a_frame(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.scroll_view(-5);
    assert_eq!(first_line(&h.text().unwrap()), "h35");
    h.fake().output(resend(20, 40));
    h.fake().output(history_chunk(20..37, FITTED.0));
    settle(h.cx);
    assert_eq!(first_line(&h.text().unwrap()), "h35");
    h.fake().output(history_chunk(37..40, FITTED.0));
    settle(h.cx);
    assert_eq!(first_line(&h.text().unwrap()), "h35");
}

/// A restart replaces the session's terminal with a new one that starts with the old one's scrollback above a blank
/// screen (R-TK73X), and the supervisor detaches the viewer with `other` to move it there. The
/// client must come back by itself: a restart is not a detach the user must answer, so offering Reconnect would ask the
/// user to fix something nobody broke (old `terminal-restart.spec.ts`, "a restarted session's terminal still shows the
/// previous run's scrollback above the new one", whose client half this is). The old screen must give way to the new
/// run's in one redraw, never to half a replay. Specified: with a live, focused terminal showing "screen" above 40
/// history lines, a detach with `other` offers no Reconnect and keeps "screen" up; the stream reattaches by itself, and
/// while the new replay (a screen with "new run" on its first row and the 40 lines above it) arrives nothing is redrawn
/// and "screen" stays; on completion the owner redraws once to show "new run" with no line of the old screen, following
/// the bottom; the wheel then reaches the carried-over history, and a typed key is delivered to the new attachment.
/// What the pane says during the backoff is the reconnect card's, which its own tests pin; here it is only checked to
/// be no red band.
#[gpui::test]
fn a_restarts_detach_reattaches_by_itself_and_shows_the_new_run_in_one_redraw(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    assert_eq!(
        h.text().as_deref().map(first_line),
        Some("screen"),
        "the premise"
    );

    h.fake()
        .detach(Some(DetachCode::Other), "session restarted");
    settle(h.cx);
    assert_eq!(h.fake().phase(), FakePhase::Reconnecting);
    assert_eq!(h.status(), None, "no band, so no Reconnect");
    assert!(h.cx.debug_bounds(STATUS_RECONNECT_ID).is_none());
    assert_eq!(h.text().as_deref().map(first_line), Some("screen"));

    let asked = h.fake().attach();
    let mut replay = first_screen_for(
        asked.cols,
        asked.rows,
        "new run",
        Some(2),
        Some(history_origin(0, 40)),
    );
    replay.push(history(40, asked.cols));
    let mut replay = replay.into_iter();
    // The first message announces the attachment, which redraws the owner (the reconnect card stays up through the
    // catch-up); the rest is the replay proper.
    h.fake().output(replay.next().unwrap());
    settle(h.cx);
    h.reset_renders();
    for message in replay {
        h.fake().output(message);
    }
    settle(h.cx);
    assert_eq!(h.text().as_deref().map(first_line), Some("screen"));
    assert_eq!(
        (h.renders("attached-terminal"), h.renders("terminal")),
        (0, 0)
    );

    h.fake().replay_complete();
    settle(h.cx);
    assert_eq!(h.renders("attached-terminal"), 1, "one redraw");
    let text = h.text().unwrap();
    assert_eq!(first_line(&text), "new run");
    assert!(!text.contains("screen"), "the old screen is gone: {text:?}");
    assert!(h.following());

    h.wheel(1.);
    assert!(
        h.text().unwrap().lines().any(|line| line.starts_with('h')),
        "the carried-over history is reachable"
    );
    keys(h.cx, "a");
    assert_eq!(h.sent(), [(key("a", 65), true)]);
}

/// A stalled viewer keeps its snapshot and its reason (decided by the migration's orchestrator on 2026-11-15; R-QT6HH:
/// "A viewer detached for stalling keeps its last screen (not live) and the reason"). When the stall cuts off the
/// first attach's replay there is no earlier screen to keep, and the supervisor sends no end of replay to a viewer it
/// has detached, so a terminal that only ever showed complete replays would sit blank under its Detached line. The old
/// app showed what had arrived (old `grid-attach.spec.ts`, "a takeover during a grid terminal's catch-up reveals what
/// arrived, under the banner"). A replay that a reconnect cuts off is still dropped, since the reconnect replays again;
/// so is one with no complete screen yet, which has nothing to draw. Specified: a stall after only the hello and state
/// shows no screen and offers Reconnect. A dropped link cuts off the next replay after a complete screen and still
/// leaves the pane blank. Once the retry delivers that screen and part of its history, a stall leaves "$ echo" on
/// the first row under the stall explanation and Reconnect. The screen is no longer live.
#[gpui::test]
fn a_stall_during_the_first_replay_keeps_what_arrived(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let asked = h.fake().attach();
    for message in first_screen(asked.cols, asked.rows, "$ echo")
        .into_iter()
        .take(2)
    {
        h.fake().output(message);
    }
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    assert_eq!(h.text(), None, "no screen had arrived");
    assert!(h.status().is_some_and(|line| line.offers_reconnect));

    click(h.cx, STATUS_RECONNECT_ID);
    assert_eq!(
        h.fake().phase(),
        FakePhase::Attaching,
        "the premise: Reconnect attaches again"
    );
    let asked = h.fake().attach();
    for message in first_screen(asked.cols, asked.rows, "$ echo") {
        h.fake().output(message);
    }
    h.fake().drop_link();
    settle(h.cx);
    assert_eq!(h.text(), None, "a reconnect's cut replay is dropped");

    let asked = h.fake().attach();
    for message in first_screen(asked.cols, asked.rows, "$ echo") {
        h.fake().output(message);
    }
    h.fake().output(history(10, asked.cols));
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    assert_eq!(h.text().as_deref().map(first_line), Some("$ echo"));
    let line = h.status().expect("the stall explanation");
    assert_eq!(line.words, "This view fell behind. Reconnect to catch up.");
    assert_eq!(line.reason, None);
    assert!(line.offers_reconnect);
    assert!(!h.read(|owner, _| owner.is_live()));
    assert!(h.cx.debug_bounds("terminal-connecting").is_none());
}

/// Why: the stream ends a replay that went quiet partway by itself (its catch-up idle bound), and that ending vouches
/// for nothing, so it may come on less than a whole screen. Holding it to the marker's checks would call a stall a
/// broken format: the terminal would restart six times and end on a red "Terminal stream error", blaming the peer,
/// where the old app revealed what had arrived (`armIdleTimer` in terminal.js at the reference commit). Only the idle
/// ending is lenient: the supervisor's own marker must still find a whole screen, or a broken peer would go unnoticed.
///
/// Spec: a first replay of a screen with "$ echo" and then the rows of an update with no frame (so not a whole screen),
/// ended by the stream's idle end, shows "$ echo" with no red band, no card and no status line; the terminal is live,
/// so a typed key is sent and a live update ("live", which commits the open one) is drawn. After the link drops, the
/// reattach's same partial screen ended by the supervisor's marker is a protocol fault: the stream is closed, the card
/// shows over the kept "live", and the terminal is not live.
#[gpui::test]
fn a_replay_that_went_quiet_shows_what_arrived_and_goes_live(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    // A whole first screen and then the rows of an update whose frame never came: the model refuses the marker on an
    // open update, so this is not a whole screen.
    let partial = |cols, rows| {
        let mut replay = screen(cols, rows, "$ echo", serde_json::Value::Null);
        replay.push(update(2, cols, rows, "never committed")[0].clone());
        replay
    };
    let asked = h.fake().attach();
    for message in partial(asked.cols, asked.rows) {
        h.fake().output(message);
    }
    h.fake().replay_idle();
    settle(h.cx);
    assert_eq!(h.text().as_deref().map(first_line), Some("$ echo"));
    assert!(!h.banner_drawn(), "no red band");
    assert!(!h.card_drawn());
    assert_eq!(h.status(), None);
    assert!(h.read(|owner, _| owner.is_live()));
    let owner = h.owner.clone();
    h.choose(&owner);
    keys(h.cx, "x");
    assert_eq!(h.sent(), [(key("x", 88), true)]);
    for message in update(3, asked.cols, asked.rows, "live") {
        h.fake().output(message);
    }
    settle(h.cx);
    assert_eq!(h.text().as_deref().map(first_line), Some("live"));

    h.fake().drop_link();
    let asked = h.fake().attach();
    for message in partial(asked.cols, asked.rows) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert_eq!(
        h.fake().phase(),
        FakePhase::Closed,
        "the marker's partial screen faulted"
    );
    assert!(h.card_drawn());
    assert_eq!(h.text().as_deref().map(first_line), Some("live"));
    assert!(!h.read(|owner, _| owner.is_live()));
}

/// A flood is delivered at most `BATCH` events per turn of the main thread, and the delivery then yields, so other
/// work queued on the main thread (input, a frame) runs between batches instead of after the whole flood. Consecutive
/// output in a turn is applied as one batch, so the terminal redraws once per turn, never once per message. Twenty
/// messages are three turns and three applications. The proof of the yield is a task queued behind the delivery: it
/// runs after the first batch, not after the last.
#[gpui::test]
fn a_flood_is_delivered_in_bounded_turns_that_yield(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("start");
    let (turns_before, applies_before) = h.read(|owner, _| (owner.turns, owner.applies));
    h.reset_renders();
    for rev in 2..12 {
        for message in update(rev, FITTED.0, FITTED.1, &format!("line {rev}")) {
            h.fake().output(message);
        }
    }
    // The first message woke the delivery loop, so it is queued first; this task is queued behind it.
    let seen = Rc::new(Cell::new(None));
    let (owner, witness) = (h.owner.clone(), seen.clone());
    let _behind = h.cx.update(|_, cx| {
        cx.spawn(async move |cx| witness.set(Some(cx.update(|cx| owner.read(cx).turns))))
    });
    settle(h.cx);
    assert_eq!(
        seen.get(),
        Some(turns_before + 1),
        "turns when the queued task ran"
    );
    let (turns, applies) = h.read(|owner, _| (owner.turns, owner.applies));
    assert_eq!((turns - turns_before, applies - applies_before), (3, 3));
    let redraws = h.renders("terminal");
    assert!((1..=3).contains(&redraws), "{redraws} redraws for 3 turns");
    assert_eq!(h.text().as_deref().map(first_line), Some("line 11"));
}

/// A program's own copy (OSC 52) reaches the clipboard, as in the old app.
#[gpui::test]
fn a_programs_clipboard_write_reaches_the_clipboard(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("x");
    assert_eq!(h.cx.read_from_clipboard(), None);
    let write: GridOutput = serde_json::from_value(
        serde_json::json!({"t":"clipboard","target":"clipboard","text":"copied","last":true}),
    )
    .unwrap();
    h.fake().output(write);
    settle(h.cx);
    assert_eq!(
        h.cx.read_from_clipboard().and_then(|item| item.text()),
        Some("copied".into())
    );
}

// ---- What the pane says --------------------------------------------------------------------------------------------

/// The stall code explains why Reconnect is needed even when the host sends a different reason. Keep that detail
/// as escaped host text. A refusal shows the old app's "Connection error" and offers the same button, since
/// the stream waits for the user there too: without the button the terminal would stay dead until the session is
/// reopened. A tab closed after it was attached says nothing at all: the session view drops
/// it moments later, and R-X6VMT has a reaped tab disappear silently.
#[gpui::test]
fn detached_and_refused_offer_reconnect(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.fake()
        .detach(Some(DetachCode::Stalled), "stalled\u{202e}");
    settle(h.cx);
    let line = h.status().unwrap();
    assert_eq!(line.words, "This view fell behind. Reconnect to catch up. ");
    assert_eq!(
        line.reason.as_ref().map(HostText::raw),
        Some("stalled\u{202e}")
    );
    assert!(line.offers_reconnect);
    // The screen stays up under the banner.
    assert_eq!(h.text().as_deref().map(first_line), Some("screen"));

    click(h.cx, STATUS_RECONNECT_ID);
    // The fake acts on the request when asked, and then tells the owner it is attaching again.
    assert_eq!(h.fake().phase(), FakePhase::Attaching);
    assert!(
        h.fake()
            .received()
            .contains(&FakeTerminalRequest::TakeControl)
    );
    settle(h.cx);
    assert_eq!(h.status(), None);
    h.fake().attach();

    h.fake().drop_link();
    h.fake().refuse(401);
    settle(h.cx);
    let line = h.status().unwrap();
    assert_eq!(line.words, "Connection error");
    assert!(line.offers_reconnect);
    assert!(h.cx.debug_bounds(STATUS_RECONNECT_ID).is_some());

    click(h.cx, STATUS_RECONNECT_ID);
    h.fake().phase();
    settle(h.cx);
    h.attach_showing("tab");
    h.fake()
        .detach(Some(DetachCode::TabClosed), "the tab was closed");
    settle(h.cx);
    assert_eq!(h.status(), None, "a closed tab goes silently");
    assert!(h.cx.debug_bounds(STATUS_RECONNECT_ID).is_none());
}

/// A tab the helm cannot attach (the supervisor never minted it, or it went before the attach) is detached as a closed
/// tab before anything was shown. Unlike a tab that was attached and then reaped, it is not about to be dropped by the
/// session view, so it must say why its pane is blank (the old spec's "a tab the supervisor cannot attach explains
/// itself instead of showing a blank pane"), and offer nothing to take. Specified: a stream detached as a closed tab
/// before its first replay shows "Detached: " with the helm's reason and no Reconnect.
#[gpui::test]
fn a_tab_closed_before_it_was_ever_attached_explains_itself(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.fake().attach();
    h.fake()
        .detach(Some(DetachCode::TabClosed), "no such terminal tab");
    settle(h.cx);
    let line = h.status().expect("the blank pane says why");
    assert_eq!(line.words, "Detached: ");
    assert_eq!(
        line.reason.as_ref().map(HostText::raw),
        Some("no such terminal tab")
    );
    assert!(!line.offers_reconnect);
}

/// A stop can produce a code if the process handled the signal. Keep that code,
/// but let the user's action explain a bare signal, even for older startup stops.
#[test]
fn a_stop_explains_the_signal_and_keeps_the_exit_code() {
    use farhelm_proto::{
        LEGACY_STOP_BEFORE_START_ANNOTATION, STOP_ANNOTATION, STOP_BEFORE_START_ANNOTATION,
    };

    let mut row: SessionRow =
        serde_json::from_value(test_support::session_entry("s1").value).unwrap();
    row.info.status = SessionStatus::Exited { exit_code: None };
    for (annotation, line, with_code) in [
        (
            STOP_ANNOTATION,
            "Stopped by user",
            "Process exited with status 3 — stopped by user",
        ),
        (
            STOP_BEFORE_START_ANNOTATION,
            "Stopped before it finished starting",
            "Process exited with status 3 — stopped before it finished starting",
        ),
        (
            LEGACY_STOP_BEFORE_START_ANNOTATION,
            "Stopped before it finished starting",
            "Process exited with status 3 — stopped before it finished starting",
        ),
    ] {
        row.info.annotation = Some(annotation.into());
        assert_eq!(exit_text(ExitState::Signal(9), Some(&row)), line);
        assert_eq!(exit_text(ExitState::Code(3), Some(&row)), with_code);
    }
    row.info.status = SessionStatus::Running;
    assert_eq!(
        exit_text(ExitState::Signal(15), Some(&row)),
        "The process was asked to stop (signal 15)"
    );
    row.info.status = SessionStatus::Exited { exit_code: None };
    row.info.annotation = Some("unrelated".into());
    assert_eq!(
        exit_text(ExitState::Signal(30), Some(&row)),
        "Process ended by signal 30"
    );
}

/// A shell tab has its own process. Only the main terminal can explain the
/// signal with the stop on the session row.
#[gpui::test]
fn only_the_main_terminal_borrows_the_session_stop(cx: &mut TestAppContext) {
    let mut sessions = test_support::sessions(&["s1"]);
    sessions.entries[0].value["annotation"] = farhelm_proto::STOP_ANNOTATION.into();
    sessions.entries[0].value["status"] = serde_json::json!({"state":"exited","exit_code":null});
    let mut h = harness_connected(cx, false, vec![sessions]);
    let asked = h.fake().attach();
    for message in screen(
        asked.cols,
        asked.rows,
        "bye",
        serde_json::json!({"signal":15}),
    ) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert!(h.painted().iter().any(|text| text == "Stopped by user"));
    assert_eq!(
        test_support::label(h.cx, "terminal-exit").as_deref(),
        Some("Stopped by user")
    );

    let connection = h.connection.clone();
    h.cx.update(|_, cx| {
        let session = connection.read(cx).session().cloned().unwrap();
        let target = TerminalTarget {
            session: "s1".into(),
            tab: Some("t1".into()),
            lease: AttachmentLease::new(),
        };
        let tab = cx.new(|cx| {
            AttachedTerminal::new(&session, target, metrics(), opener(Rc::default()), cx)
        });
        assert!(tab.read(cx).main_row(cx).is_none());
    });
}

/// At the pane's width floor, large text can push even the signal number off the end of the row.
/// Hovering the shortened line must reveal the same full explanation a screen reader gets.
#[test]
fn a_narrow_exit_line_shows_the_signal_or_stop_in_full_on_hover() {
    for (exit, annotation, expected) in [
        (
            serde_json::json!({"signal": 9}),
            None,
            "The process was killed (signal 9). The host may have run out of memory.",
        ),
        (
            serde_json::json!({"code": 3}),
            Some(farhelm_proto::STOP_BEFORE_START_ANNOTATION),
            "Process exited with status 3 — stopped before it finished starting",
        ),
    ] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut sessions = test_support::sessions(&["s1"]);
            let row = &mut sessions.entries[0].value;
            row["annotation"] = serde_json::json!(annotation);
            row["status"] = serde_json::json!({"state":"exited","exit_code":exit["code"]});
            let mut h = harness_connected(cx, false, vec![sessions]);
            let asked = h.fake().attach();
            for message in screen(asked.cols, asked.rows, "bye", exit) {
                h.fake().output(message);
            }
            h.fake().replay_complete();
            settle(h.cx);
            h.size.set((320., PANE.1));
            redraw(h.cx);
            h.cx.update(|_, cx| super::super::text_size::step(14, cx));
            settle(h.cx);

            let frame = test_support::frame(h.cx);
            let line = crate::session_list::tests::texts_within(&frame, "terminal-exit");
            assert_eq!(line.len(), 1);
            assert!(line[0].text.ends_with('…'), "{line:?}");
            assert_eq!(
                test_support::label(h.cx, "terminal-exit").as_deref(),
                Some(expected)
            );
            assert_eq!(h.hover_help("terminal-exit").as_deref(), Some(expected));
        });
    }
}

/// A replay that already holds the exit shows the line in the same redraw as
/// the screen. Waiting for another frame could leave the user looking at a
/// prompt that won't take input.
#[gpui::test]
fn a_replayed_exit_shows_its_line_with_the_screen(cx: &mut TestAppContext) {
    assert_eq!(
        exit_text(ExitState::Code(3), None),
        "Process exited with status 3"
    );
    assert_eq!(
        exit_text(ExitState::Signal(9), None),
        "The process was killed (signal 9). The host may have run out of memory."
    );
    let mut h = harness(cx);
    let asked = h.fake().attach();
    let mut replay = screen(
        asked.cols,
        asked.rows,
        "bye",
        serde_json::json!({"code": 3}),
    )
    .into_iter();
    h.fake().output(replay.next().unwrap());
    settle(h.cx);
    h.reset_renders();
    for message in replay {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert!(h.cx.debug_bounds("terminal-exit").is_some());
    assert_eq!(h.renders("attached-terminal"), 1);
    assert_eq!(
        test_support::label(h.cx, "terminal-exit").as_deref(),
        Some("Process exited with status 3")
    );
}

/// A program that exits while the terminal is live sends nothing but a new state; the owner draws the exit line from
/// that state, so the state alone must redraw it. This is the ordinary end of an agent session, watched. The line
/// belongs to the latest state only: every state is sent whole, so one that carries no exit means none, and the line
/// goes and the screen drops back into the room it took (the old app's `exit: null` step).
///
/// Specified: a live state with an exit draws the exit line and lifts the fitted screen; a later state with
/// `exit: null` removes the line and the lift.
#[gpui::test]
fn a_live_exit_shows_its_line(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("running");
    assert!(h.cx.debug_bounds("terminal-exit").is_none());
    let state = |exit: serde_json::Value| -> GridOutput {
        serde_json::from_value(serde_json::json!({"t":"state","mouse":"off","focus":false,
            "alt_screen":false,"default_fg":null,"default_bg":null,"history_trimmed":false,"exit":exit}))
        .unwrap()
    };
    h.fake().output(state(serde_json::json!({"signal": 15})));
    settle(h.cx);
    assert!(h.cx.debug_bounds("terminal-exit").is_some());
    assert_eq!(
        test_support::label(h.cx, "terminal-exit").as_deref(),
        Some("The process was asked to stop (signal 15)")
    );
    assert!(
        h.read(|owner, cx| owner.shown_lift(cx)).unwrap() > 0.,
        "the premise: the exit line lifts the fitted screen"
    );

    h.fake().output(state(serde_json::Value::Null));
    settle(h.cx);
    assert!(
        h.cx.debug_bounds("terminal-exit").is_none(),
        "a state without an exit removes the line"
    );
    assert_eq!(test_support::label(h.cx, "terminal-exit"), None);
    assert_eq!(h.read(|owner, cx| owner.shown_lift(cx)), Some(0.));
}

/// At the scroll limit the first painted row below the clip must hold the oldest content.
/// The exit line keeps its bounds, and a drag above the pane clamps to visible text.
#[gpui::test]
fn an_exited_terminal_reaches_the_start_of_its_history(cx: &mut TestAppContext) {
    for (trimmed, exit, band, expected_lift) in [
        (false, true, false, 1),
        (true, true, false, 1),
        (false, true, true, 2),
        (false, false, true, 1),
    ] {
        // App bootstrap owns one set of focus and layer registries per test case.
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach_with_history(40);
        let exit_state = exit.then(|| serde_json::json!({"code":0}));
        h.fake().output(
            serde_json::from_value(serde_json::json!({
                "t":"state","mouse":"off","focus":false,"alt_screen":false,"default_fg":null,
                "default_bg":null,"history_trimmed":trimmed,"exit":exit_state
            }))
            .unwrap(),
        );
        settle(h.cx);
        if band {
            h.fake()
                .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
            settle(h.cx);
        }
        assert_eq!(h.banner_drawn(), band);
        let exit_line = h.cx.debug_bounds("terminal-exit");
        assert_eq!(exit_line.is_some(), exit);
        let (first_visible, above) = h.read(|owner, cx| {
            let view = owner.committed.as_ref().unwrap().read(cx);
            let placement = owner.placement(view, cx).unwrap();
            let first = (placement.lift / placement.cell_height).round() as usize;
            let above = owner.grid_origin.unwrap() + point(px(1.), px(-2. * placement.lift));
            (first, above)
        });
        assert_eq!(
            first_visible, expected_lift,
            "the measured clip for exit={exit}, band={band}"
        );
        let lines = |h: &mut Harness| {
            h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).scroll_position())
        };
        let bottom = lines(&mut h);
        assert_eq!(bottom.visible, usize::from(FITTED.1) - expected_lift);
        assert_eq!(
            bottom.total - bottom.visible,
            40 + usize::from(trimmed) + expected_lift
        );
        assert_eq!(bottom.top, bottom.total - bottom.visible);
        h.wheel(1000.);
        assert_eq!(lines(&mut h).top, 0);
        let expected = if trimmed {
            crate::terminal::TRIMMED_TEXT
        } else {
            "h0"
        };
        assert_eq!(h.text().unwrap().lines().nth(first_visible), Some(expected));
        let from = h.at_cell(2, u16::try_from(first_visible + 2).unwrap());
        h.drag(from, above, Modifiers::none());
        let selection = h.selection().expect("drag reaches visible history");
        assert_eq!(selection.start.line.min(selection.end.line), 0);
        assert_eq!(h.cx.debug_bounds("terminal-exit"), exit_line);
        drop(h);
        app.quit();
    }
}

/// The screen is lifted by whole rows to fit its room, so the newest rows stay in view: under the status line, which
/// takes room the fit leaves to the grid, and above the exit line, which needs a row of its own (the old app's
/// placement). Neither showing, nothing is lifted.
#[test]
fn the_screen_lifts_by_whole_rows_to_fit_its_room() {
    // With an exit line: 21 rows of 22 pixels in 480 leave 18 pixels, short of a line by 4, so one row goes up.
    assert_eq!(lift_rows(21, 22., 480., true, false), 1);
    assert_eq!(lift_rows(20, 22., 480., true, false), 0);
    assert_eq!(lift_rows(20, 22., 462., true, false), 0);
    // A grid far taller than its room lifts by no more than all of its rows.
    assert_eq!(lift_rows(3, 22., 10., true, false), 3);
    // Under the status line: a 29-pixel band over a fitted grid lifts it two rows, and any shortfall lifts.
    assert_eq!(lift_rows(21, 22., 462. - 29., false, true), 2);
    assert_eq!(lift_rows(21, 22., 461.5, false, true), 1);
    assert_eq!(lift_rows(21, 22., 462., false, true), 0);
}

/// A live terminal is never lifted, even when its fitted grid is taller than its room. The fit sizes rows by an 80x24
/// reference cell and the grid is drawn with its own, so at a fractional scale the grid overshoots its room by a pixel
/// or more: at scale 1.25 a 17-pixel character in 1020 pixels fits 58 rows of 1021/58 pixels, 1.00006 pixels too tall
/// in `f32`. A tolerance of a pixel, which this replaced, lifted that terminal's top row out of view for nothing.
#[test]
fn a_fitted_live_grid_is_never_lifted_at_a_fractional_scale() {
    let metrics = CellMetrics::new(8.4, 17., 14.).unwrap();
    let (cols, rows) = fit(metrics, 800., 1020., 1.25).unwrap();
    let cell_height = metrics.cell_size(cols, rows, 1.25).height;
    let overshoot = f32::from(rows) * cell_height - 1020.;
    assert!(
        overshoot > 1.,
        "the premise: {rows} rows of {cell_height} overshoot by {overshoot}"
    );
    assert_eq!(lift_rows(rows, cell_height, 1020., false, false), 0);
}

/// While the status line shows, the kept screen's last row stays in view: the screen is lifted by whole rows into the
/// room under the band, rather than its newest rows being cut off at the bottom. Live, nothing is lifted.
#[gpui::test]
fn the_status_line_keeps_the_newest_rows_in_view(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let placed = |h: &mut Harness| {
        h.read(|owner, cx| {
            let shown = owner.committed.as_ref().unwrap().read(cx);
            (
                owner.placement(shown, cx).unwrap(),
                f32::from(owner.room.unwrap().height),
            )
        })
    };
    assert_eq!(placed(&mut h).0.lift, 0.);
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    assert!(h.status().is_some(), "the status line shows");
    let (placement, room) = placed(&mut h);
    assert!(placement.lift > 0., "{placement:?} in {room}");
    let bottom = f32::from(placement.rows) * placement.cell_height - placement.lift;
    assert!(
        bottom <= room,
        "the last row ends at {bottom}, below the room's {room}"
    );
}

// ---- The reconnect card --------------------------------------------------------------------------------------------

impl Harness<'_> {
    /// Whether the last frame drew the reconnect card.
    fn card_drawn(&mut self) -> bool {
        self.cx.debug_bounds(RECONNECT_CARD_ID).is_some()
    }

    /// Whether the last frame drew the red status band.
    fn banner_drawn(&mut self) -> bool {
        self.cx.debug_bounds(STATUS_BANNER_ID).is_some()
    }

    /// The old screen is readable but typing goes nowhere yet. Show one
    /// named progress line without offering a second press or promising retries.
    fn assert_manual_reconnect(&mut self) {
        assert!(!self.read(|owner, _| owner.is_live()));
        assert!(!self.card_drawn());
        assert!(!self.banner_drawn());
        assert!(self.cx.debug_bounds(STATUS_RECONNECT_ID).is_none());
        let frame = test_support::frame(self.cx);
        let line = frame
            .iter()
            .find(|node| node.element_id.as_deref() == Some(MANUAL_RECONNECT_ID))
            .expect("manual retry has a status line");
        assert_eq!(line.role, Some(Role::Status));
        assert_eq!(line.label.as_deref(), Some("Reconnecting…"));
        assert!(
            crate::session_list::tests::painted(&frame)
                .iter()
                .any(|text| text == "Reconnecting…")
        );
    }

    /// Every line of text a fresh frame painted.
    fn painted(&mut self) -> Vec<String> {
        crate::session_list::tests::painted(&test_support::frame(self.cx))
    }

    /// The card's phase line as a fresh frame paints it, `None` when no line is drawn. The painted text carries no
    /// selector. Exclude the manual retry's progress, which starts with the
    /// same word and never belongs to the card.
    fn phase_line(&mut self) -> Option<String> {
        let openings = ["Reconnecting", "Checking ", "Next check", "Retrying every"];
        let lines: Vec<String> = self
            .painted()
            .into_iter()
            .filter(|text| {
                text != MANUAL_RECONNECT_TEXT
                    && openings.iter().any(|opening| text.starts_with(opening))
            })
            .collect();
        let drawn = self.cx.debug_bounds(RECONNECT_LINE_ID).is_some();
        assert_eq!(
            drawn,
            !lines.is_empty(),
            "the line's element and its words go together: {lines:?}"
        );
        assert!(lines.len() <= 1, "one phase line, not {lines:?}");
        lines.into_iter().next()
    }

    /// The accessible name of the card's reason line, `None` when no line is drawn. Checks that the line and its name
    /// come and go together. The painted words are looked for in the whole frame, because the frame files them under an
    /// element inside the named one.
    fn reason_line(&mut self) -> Option<String> {
        let nodes = test_support::frame(self.cx);
        let name = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(RECONNECT_REASON_ID))
            .and_then(|node| node.label.as_ref().map(ToString::to_string));
        let painted = crate::session_list::tests::painted(&nodes);
        assert_eq!(
            painted
                .iter()
                .any(|text| text.contains("Last attempt failed: ")),
            name.is_some(),
            "the line and its name go together: {painted:?}"
        );
        name
    }

    /// Open the next attempt's socket and refuse the attach on it with `why`, as the helm does for a host that is not
    /// connected or a host that has no such session.
    fn refuse_attach(&mut self, why: &str) {
        self.fake().attach();
        self.fake().detach(Some(DetachCode::Other), why);
        settle(self.cx);
    }

    /// The stream's attempt number the owner holds for its card, which the probing lines do not show.
    fn shown_attempt(&mut self) -> Option<u32> {
        self.read(|owner, _| owner.reconnect_status())
            .map(|status| status.attempt)
    }

    /// How many Reconnect now requests the owner sent since the last call to the fake's `received`.
    fn reconnect_nows(&mut self) -> usize {
        self.fake()
            .received()
            .iter()
            .filter(|request| **request == FakeTerminalRequest::ReconnectNow)
            .count()
    }

    /// The hover help the layer manager shows once the pointer has rested on the element under `selector`.
    fn hover_help(&mut self, selector: &'static str) -> Option<String> {
        let at = test_support::center(self.cx, selector);
        self.cx.simulate_mouse_move(at, None, Modifiers::none());
        advance(self.cx, layers::HOVER_DELAY);
        self.cx
            .update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
    }

    /// Whether a fresh frame shows the card's explanation line and its Reconnect now whole, in that order: each drawn
    /// and not cut by the clip of the card that scrolls them, which is what a user in a pane too short for the card can
    /// read without scrolling it. Only the height is compared, since the card scrolls only up and down, and with half a
    /// pixel to spare for the clip's arithmetic.
    fn card_in_view(&mut self) -> (bool, bool) {
        let nodes = test_support::frame(self.cx);
        let whole = |bounds: Bounds<Pixels>, visible: Bounds<Pixels>| {
            visible.size.height >= bounds.size.height - px(0.5)
        };
        let explanation = nodes
            .iter()
            .flat_map(|node| &node.texts)
            .find(|line| line.text == RECONNECT_EXPLANATION)
            .is_some_and(|line| whole(line.bounds, line.visible_bounds));
        let button = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(RECONNECT_NOW_ID))
            .is_some_and(|node| whole(node.bounds, node.visible_bounds));
        (explanation, button)
    }
}

/// A recoverable drop needs no user action (R-48MNQ), and the red band reads as a failure waiting for them.
/// The card must leave the screen and focus alone. The user may be reading it, and typing belongs in the terminal once it is
/// back. Specified: with a live, focused terminal showing "screen", a dropped link draws the card with the heading, the
/// explanation and Reconnect now, whose hover help is the old tooltip; no red band is drawn and there is no status line;
/// "screen" is still the shown screen, the terminal keeps focus, and a typed key is not sent. A screen reader can read
/// the explanation and how the retry is going, but neither is announced: every attempt would interrupt (R-AMCX3).
#[gpui::test]
fn a_dropped_stream_shows_the_reconnect_card_over_the_kept_screen(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    assert!(!h.card_drawn(), "the premise: live, no card");

    h.fake().drop_link();
    settle(h.cx);
    assert_eq!(
        h.fake().phase(),
        FakePhase::Reconnecting,
        "the premise: reconnecting"
    );
    assert!(h.card_drawn());
    let painted = h.painted();
    for words in [RECONNECTING_TEXT, RECONNECT_EXPLANATION, "Reconnect now"] {
        assert_eq!(
            painted.iter().filter(|text| *text == words).count(),
            1,
            "{words:?} once in {painted:?}"
        );
    }
    let explanation = test_support::label(h.cx, RECONNECT_EXPLANATION_ID);
    assert_eq!(explanation.as_deref(), Some(RECONNECT_EXPLANATION));
    let line = test_support::label(h.cx, RECONNECT_LINE_ID).expect("the attempt can be read");
    assert!(painted.contains(&line), "{line} in {painted:?}");
    for id in [RECONNECT_EXPLANATION_ID, RECONNECT_LINE_ID] {
        assert_eq!(test_support::announced(h.cx, id), None, "{id}");
    }
    // Whatever is inside a live element is live too, so nothing around the lines may be.
    let tree = test_support::accessibility_tree(h.cx);
    assert!(tree.iter().all(|node| node["aria"]["live"].is_null()));
    assert!(!h.banner_drawn(), "no red band");
    assert_eq!(h.status(), None);
    assert_eq!(h.text().as_deref().map(first_line), Some("screen"));
    assert!(h.focused(&owner), "the card took no focus");
    keys(h.cx, "x");
    assert_eq!(h.sent(), [], "nothing is sent while reconnecting");
    assert_eq!(
        h.hover_help(RECONNECT_NOW_ID).as_deref(),
        Some("Try reconnecting right away")
    );
}

/// Both an initial refusal and losing a live attachment start the ladder at one. Neither
/// means a retry failed. The next refusal without an explanation clears the disconnect reason.
#[gpui::test]
fn the_reconnect_card_distinguishes_first_refusal_and_live_cut(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let reason = |h: &mut Harness<'_>| {
        test_support::label(h.cx, crate::terminal::chrome::RECONNECT_REASON_ID)
    };
    h.fake().attach();
    h.fake()
        .detach(Some(farhelm_proto::DetachCode::Other), "not ready");
    settle(h.cx);
    assert_eq!(
        reason(&mut h).as_deref(),
        Some("Could not connect: not ready")
    );

    h.attach_showing("screen");
    assert_eq!(reason(&mut h), None);
    h.fake().detach(
        Some(farhelm_proto::DetachCode::Other),
        "session restarted\u{202e}",
    );
    settle(h.cx);
    assert_eq!(
        reason(&mut h).as_deref(),
        Some("Disconnected: session restarted<U+202E>")
    );

    h.fake().attach();
    h.fake()
        .detach(Some(farhelm_proto::DetachCode::Other), "   ");
    settle(h.cx);
    assert_eq!(reason(&mut h), None);
}

/// The card says why the last attempt was refused, in the refuser's words, and stops saying it once another attempt has
/// ended or attached (R-48MNQ).
///
/// Why: a host that is off refuses every attach with an explanation, and the card used to promise a reconnect without
/// it. The words can be a host's, so an invisible or direction-changing character in them must show, on screen and to a
/// screen reader (R-07RYQ). A reason left standing after a later attempt could be untrue.
///
/// Specified: a dropped link shows the card without a reason line. An attach the helm then refuses, because the host is
/// not connected, adds one with the helm's words, and no red band. A refusal whose text holds a right-to-left override
/// shows it spelled out, in the drawn line and in its accessible name. An attempt that cannot reach the helm takes the
/// line away and the retries go on. A refusal followed by an attempt that attaches takes it away as soon as that
/// attachment begins, while the card still covers its replay.
#[gpui::test]
fn the_reconnect_card_gives_the_last_refusals_reason(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.fake().drop_link();
    settle(h.cx);
    assert!(h.card_drawn(), "the premise: the card shows");
    assert_eq!(h.reason_line(), None, "a lost link has no reason");

    h.refuse_attach("host is disconnected");
    assert_eq!(
        h.reason_line().as_deref(),
        Some("Last attempt failed: host is disconnected")
    );
    assert!(!h.banner_drawn(), "no red band while it retries");
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting in 1s (attempt 2 of 6)…")
    );

    h.refuse_attach("no session\u{202e}");
    assert_eq!(
        h.reason_line().as_deref(),
        Some("Last attempt failed: no session<U+202E>")
    );
    let painted = h.painted();
    assert!(
        painted.iter().any(|text| text.contains("<U+202E>"))
            && !painted.iter().any(|text| text.contains('\u{202e}')),
        "the override is drawn spelled out: {painted:?}"
    );

    h.fake().drop_link();
    settle(h.cx);
    assert_eq!(
        h.reason_line(),
        None,
        "the next attempt's result is unknown"
    );
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting in 4s (attempt 4 of 6)…")
    );

    h.refuse_attach("host is disconnected");
    assert!(h.reason_line().is_some(), "the premise: a reason shows");
    let asked = h.fake().attach();
    let replay = screen(asked.cols, asked.rows, "back", serde_json::Value::Null);
    h.fake().output(replay[0].clone());
    settle(h.cx);
    assert!(h.card_drawn(), "the premise: the replay is still coming");
    assert_eq!(h.reason_line(), None, "this attempt was not refused");
}

/// Waiting can't fix a lasting refusal, but a later check can find the terminal
/// repaired. The automatic probe must still reveal the new screen without another click.
#[gpui::test]
fn lasting_refusal_keeps_retries_without_a_spinner(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    chrome::tests::check_lasting_refusal(
        h.cx,
        &mut h.opened.borrow_mut().as_mut().unwrap().0,
        |stream| {
            stream.attach();
        },
        |cx| h.owner.read(cx).spinner.is_some(),
    );
    h.attach_showing("back");
    assert!(h.read(|owner, _| owner.is_live()));
    assert_eq!(h.text().as_deref().map(first_line), Some("back"));
    assert!(!h.card_drawn());
}

/// Before the button dims, one click must send exactly one request even during an attempt.
/// The stream ignores it then, which could mask a second dispatch. Completing the replay
/// removes the card.
#[gpui::test]
fn reconnect_now_sends_one_request_per_press(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.fake().drop_proven_link();
    settle(h.cx);
    assert_eq!(h.fake().received(), [], "the premise: nothing sent yet");

    click(h.cx, RECONNECT_NOW_ID);
    assert_eq!(h.fake().received(), [FakeTerminalRequest::ReconnectNow]);

    h.attach_showing("again");
    assert!(!h.card_drawn());
    assert!(!h.read(|owner, _| owner.reconnecting()));
}

/// A fast retry shouldn't flicker. A slow one must explain why pressing the button would do
/// nothing, keep focus and take no presses until the stream reports its next wait.
#[gpui::test]
fn reconnect_now_tracks_attempts_and_waits(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    chrome::tests::check_retries(h.cx, &mut h.opened.borrow_mut().as_mut().unwrap().0);

    // A host returning uses this same entry point. Even with the button busy, the stream
    // gets to decide whether it has a wait to skip.
    h.owner.update(h.cx, AttachedTerminal::reconnect_now);
    assert_eq!(h.reconnect_nows(), 1);
}

/// The old screen still takes no input during catch-up. An attachment mustn't buy the
/// button another delay, even if a tab switch cancelled the original redraw.
#[gpui::test]
fn reconnect_now_counts_hidden_time_and_catch_up(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.cx.update(|window, cx| {
        window.set_driver_enabled(true);
        ticker::set_reduced_motion(true, cx);
    });
    let show = |h: &mut Harness<'_>| {
        let owner = h.owner.clone();
        h.pane.update(h.cx, |pane, cx| {
            pane.owner = Some(owner);
            cx.notify();
        });
        settle(h.cx);
    };
    let delay = chrome::RECONNECT_BUSY_DELAY;
    for hidden in [delay / 2, delay] {
        h.fake().drop_link();
        h.fake().end_wait();
        settle(h.cx);
        chrome::tests::check_button(h.cx, false);
        assert!(h.read(|owner, _| owner.reconnect_busy.is_some()));
        h.hide_terminal();
        settle(h.cx);
        assert!(h.read(|owner, _| owner.reconnect_busy.is_none()));
        advance(h.cx, hidden);
        h.fake().attach();
        h.fake().announce();
        settle(h.cx);
        assert!(h.read(|owner, _| owner.reconnect_busy.is_none()));
        show(&mut h);
        chrome::tests::check_button(h.cx, hidden == delay);
        if hidden < delay {
            assert!(h.read(|owner, _| owner.reconnect_busy.is_some()));
            advance(h.cx, delay - hidden);
        }
        chrome::tests::check_busy_help(h.cx);
        assert!(h.read(|owner, _| owner.reconnect_busy.is_none()));
    }
}

/// R-HHRNV, and the component rule that every control is reachable the way buttons
/// are: Reconnect now is a tab stop like any button, while the card around it never takes focus by itself. Tab is the
/// program's from a focused terminal, so the button's place in Tab's order is right after the grid's area, where the
/// controls around the terminal reach it. Specified: with the link dropped and focus resting on nothing, the button is
/// not focused (the card took nothing); Shift+Tab from there, the last stop in the window, focuses it; Enter sends
/// exactly one ReconnectNow.
#[gpui::test]
fn reconnect_now_is_reached_and_pressed_from_the_keyboard(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.fake().drop_link();
    settle(h.cx);
    assert!(h.card_drawn(), "the premise: the card shows");
    assert_eq!(
        test_support::focused_id(h.cx),
        None,
        "focus rests on nothing: the card took none"
    );
    h.fake().received();

    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(RECONNECT_NOW_ID)
    );
    keys(h.cx, "enter");
    assert_eq!(h.reconnect_nows(), 1);
}

/// Why: in a pane too short for the card, Tab onto Reconnect now scrolls the button into view and the explanation above
/// it out of view, and before the card took the page keys from its button nothing on the keyboard brought the
/// explanation back (a wheel turn did), against R-W4PPP's keyboard reach. This is the Page Up half of the old
/// `terminal-reconnect.spec.ts` case "manual-reconnect-is-offered-during-the-first-rung", which focused the button in a
/// 48-pixel viewport and asserted that Page Up scrolled the card up.
///
/// Spec: R-W4PPP: every scrollable region can be scrolled with the keyboard alone.
/// With a terminal holding history and its link dropped, in a pane short enough to cut the card, busy Reconnect now focused
/// from the keyboard shows whole while the explanation does not; Page Up shows the explanation whole; Page Down shows
/// the button whole again; Home and End do the same. None of those keys reaches the program, and the terminal's own
/// view stays at the bottom of its history (guarded by the layout, not by the wrap: the card is drawn beside the
/// grid, outside its key handler, and the link is down).
#[gpui::test]
fn the_page_keys_scroll_a_cut_card_from_reconnect_now(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(60);
    h.fake().drop_proven_link();
    settle(h.cx);
    // 110 pixels less the scrim's 20 a side leave the card 70, too few for its heading, explanation, phase line and
    // button together; the premise after the Tab checks that the card is cut.
    h.size.set((PANE.0, 110.));
    redraw(h.cx);
    assert!(h.card_drawn(), "the premise: the card shows");
    assert!(h.following(), "the premise: the terminal shows the bottom");
    h.sent();
    test_support::frame(h.cx);
    advance(h.cx, chrome::RECONNECT_BUSY_DELAY);
    chrome::tests::check_button(h.cx, true);
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(RECONNECT_NOW_ID),
        "the premise: Reconnect now holds focus"
    );
    assert_eq!(
        h.card_in_view(),
        (false, true),
        "the premise: focus brought the button into view and cut the explanation"
    );

    keys(h.cx, "pageup");
    assert!(h.card_in_view().0, "Page Up brings the explanation back");
    keys(h.cx, "pagedown");
    assert!(h.card_in_view().1, "Page Down goes back to the button");
    keys(h.cx, "home");
    assert_eq!(
        h.card_in_view(),
        (true, false),
        "Home goes to the card's top"
    );
    keys(h.cx, "end");
    assert_eq!(h.card_in_view(), (false, true), "End goes to its bottom");

    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(RECONNECT_NOW_ID),
        "the keys left focus on the button"
    );
    assert_eq!(h.sent(), [], "the program heard none of the keys");
    assert!(h.following(), "the terminal's own view did not scroll");
}

/// The card sits over a screen that still answers the pointer: the scrim around it lets presses through, so the user
/// can still select and copy the kept screen while the stream comes back, but a press on the card's own words must not
/// start a selection (or, under mouse reporting, a report for the program) in the screen hidden behind them.
/// Specified: with the link dropped and nothing selected, a drag across the card selects nothing; a drag along the top
/// row, on the scrim beside the card, selects.
#[gpui::test]
fn a_drag_on_the_card_reaches_nothing_behind_it_and_the_scrim_lets_presses_through(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach_showing("screen line to select");
    h.fake().drop_link();
    settle(h.cx);
    assert!(h.card_drawn(), "the premise: the card shows");
    let on_card = test_support::center(h.cx, RECONNECT_CARD_ID);
    let card = h.cx.debug_bounds(RECONNECT_CARD_ID).unwrap();
    let (from, to) = (h.at_cell(0, 0), h.at_cell(6, 0));
    assert!(
        !card.contains(&from) && !card.contains(&to),
        "the premise: the top row's start lies beside the card"
    );

    h.drag(on_card, on_card + point(px(60.), px(0.)), Modifiers::none());
    assert_eq!(h.selection(), None, "a drag on the card selects nothing");
    h.drag(from, to, Modifiers::none());
    assert!(h.selection().is_some(), "a drag on the scrim selects");
}

/// An inert terminal lies under another status card (the session pane's unreachable-host card), which says what is
/// wrong and owns the keyboard meanwhile. A reconnect card drawn there would put a second, competing message under the
/// veil and a Reconnect now that Tab could still reach. An unreachable host very likely drops the stream as well, so
/// this is the common case where the two meet. Specified: with the terminal inert and its link dropped, the stream is
/// reconnecting (the premise), yet neither the card nor Reconnect now is drawn; once the terminal is no longer inert,
/// the card shows.
#[gpui::test]
fn an_inert_terminal_draws_no_reconnect_card(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.cx.update(|_, cx| owner.update(cx, |owner, cx| owner.set_inert(true, cx)));
    h.fake().drop_link();
    settle(h.cx);
    assert!(
        h.read(|owner, _| owner.reconnecting()),
        "the premise: reconnecting"
    );
    assert!(!h.card_drawn());
    assert!(h.cx.debug_bounds(RECONNECT_NOW_ID).is_none());

    // Even a lasting refusal must yield to the host's card while the terminal is inert.
    h.fake().attach();
    h.fake().refuse_lasting_attach("Check the folder.");
    settle(h.cx);
    assert!(!h.card_drawn());
    assert!(h.cx.debug_bounds(RECONNECT_NOW_ID).is_none());

    h.cx.update(|_, cx| owner.update(cx, |owner, cx| owner.set_inert(false, cx)));
    settle(h.cx);
    assert!(
        h.card_drawn(),
        "the card shows once the terminal is usable again"
    );
}

/// The card says the stream is coming back, so it must stay until it is back: the kept screen takes no input through
/// the reconnect's catch-up either, and a card that went at the attach would leave a dead screen with nothing saying
/// so. It must then go in the redraw that shows the new screen, so the terminal never sits live under it. Specified:
/// after a dropped link, the reconnect's socket opening and the first part of its replay keep the card up over the old
/// screen; the end of the replay shows the new screen and takes the card away, with the terminal live and nothing
/// held over from the outage.
#[gpui::test]
fn the_card_stays_through_the_reconnects_catch_up_and_goes_when_it_is_live(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach_showing("first");
    h.fake().drop_link();
    settle(h.cx);
    assert!(h.card_drawn(), "the premise: the card shows");

    let asked = h.fake().attach();
    let replay = screen(asked.cols, asked.rows, "second", serde_json::Value::Null);
    h.fake().output(replay[0].clone());
    settle(h.cx);
    assert!(
        !h.read(|owner, _| owner.is_live()),
        "the premise: catching up"
    );
    assert!(h.card_drawn(), "still up through the catch-up");
    assert_eq!(h.text().as_deref().map(first_line), Some("first"));

    for message in replay.into_iter().skip(1) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert!(h.read(|owner, _| owner.is_live()));
    assert_eq!(h.text().as_deref().map(first_line), Some("second"));
    assert!(!h.card_drawn());
    assert!(!h.banner_drawn());
}

/// The card is for drops the stream recovers from by itself. A stall, a refusal and a close stop the stream until the
/// user acts (or for good). Each must still show the red band and never the calm card (R-48MNQ), even when it ends
/// an outage. A detach as stalled during an outage shows
/// the band with Reconnect and no card; Reconnect, then a refusal, shows the band ("Connection error") and no card;
/// closing the stream then shows "Connection closed" in the band and no card.
#[gpui::test]
fn detached_refused_and_closed_streams_keep_the_red_band(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.fake().drop_link();
    settle(h.cx);
    assert!(h.card_drawn(), "the premise: an outage");
    h.fake().attach();
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    assert!(h.banner_drawn());
    assert!(h.status().is_some_and(|line| line.offers_reconnect));
    assert!(!h.card_drawn());

    click(h.cx, STATUS_RECONNECT_ID);
    h.fake().phase();
    h.fake().refuse(401);
    settle(h.cx);
    assert!(h.banner_drawn());
    assert_eq!(
        h.status().map(|line| line.words),
        Some("Connection error".into())
    );
    assert!(!h.card_drawn());

    h.read(|owner, _| owner.handle.clone().unwrap()).close();
    assert_eq!(h.fake().phase(), FakePhase::Closed, "the premise: closed");
    settle(h.cx);
    assert_eq!(
        h.status().map(|line| line.words),
        Some("Connection closed".into())
    );
    assert!(h.banner_drawn());
    assert!(!h.card_drawn());
}

/// Why: the helm detaches a viewer as stalled because it stopped reading its output; an attach that came back by
/// itself would stall again and again behind the user's back, so after a stall only the user's Reconnect may attach
/// (the stream stops in its detached state for exactly this). The owner has two ways it could attach on its own, the
/// stream's take-control and a fresh stream through its opener, and must use neither. Spec (old `grid-attach.spec.ts`,
/// "a grid attachment detached as stalled shows why and does not reconnect"): a live terminal detached as stalled shows
/// why the view disconnected and how to reconnect. A minute later, well past the stream's longest reconnect wait and the
/// restarts' last rung, the owner has sent the stream nothing (no take-control, no reconnect now, no close), the stream
/// is still detached, and the band still shows the reason; the user's Reconnect then sends one take-control.
#[gpui::test]
fn a_stalled_detach_attaches_again_only_when_the_user_asks(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    drop(h.fake().received());
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    let shown = Some(StatusLine {
        words: "This view fell behind. Reconnect to catch up.".into(),
        reason: None,
        offers_reconnect: true,
    });
    assert_eq!(h.status(), shown, "the premise: the band says why");

    // An absence over a window of the test clock. The longest wait of either way of attaching again is 15 s (the
    // stream ladder's last active rung, and the restarts' after a fault), so a minute covers any timer that would fire.
    advance(h.cx, Duration::from_secs(60));
    assert_eq!(
        h.fake().received(),
        [],
        "nothing asked the stream to attach again"
    );
    assert_eq!(
        h.fake().phase(),
        FakePhase::Detached,
        "and no new stream replaced it"
    );
    assert_eq!(h.status(), shown);

    click(h.cx, STATUS_RECONNECT_ID);
    assert_eq!(h.fake().received(), [FakeTerminalRequest::TakeControl]);
}

/// The old screen stays visible through attachment and replay. A refusal ends
/// the attempt, and the next press needs the same progress until input works.
#[gpui::test]
fn reconnect_after_a_stall_or_refusal_shows_progress_until_live(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    assert!(h.banner_drawn());
    click(h.cx, STATUS_RECONNECT_ID);
    assert_eq!(h.fake().phase(), FakePhase::Attaching);
    settle(h.cx);
    h.assert_manual_reconnect();
    assert!(h.read(|owner, cx| owner.shown_lift(cx)).unwrap() > 0.);

    // Delete suppresses all notices. Restart holds just the automatic
    // recovery card, so the user still needs to see the manual retry.
    for hold in [Hold::Everything, Hold::ReconnectCard] {
        h.owner.update(h.cx, |owner, cx| {
            owner.hold_notices(Box::new(move |_| hold));
            cx.notify();
        });
        settle(h.cx);
        if hold == Hold::Everything {
            assert!(h.cx.debug_bounds(MANUAL_RECONNECT_ID).is_none());
            assert_eq!(h.read(|owner, cx| owner.shown_lift(cx)), Some(0.));
        } else {
            h.assert_manual_reconnect();
        }
    }

    h.fake().refuse(401);
    settle(h.cx);
    assert!(h.banner_drawn());
    assert!(h.cx.debug_bounds(MANUAL_RECONNECT_ID).is_none());
    click(h.cx, STATUS_RECONNECT_ID);
    assert_eq!(h.fake().phase(), FakePhase::Attaching);
    settle(h.cx);
    h.assert_manual_reconnect();

    let asked = h.fake().attach();
    for message in screen(asked.cols, asked.rows, "after", serde_json::Value::Null) {
        h.fake().output(message);
    }
    settle(h.cx);
    assert_eq!(h.text().as_deref().map(first_line), Some("before"));
    h.assert_manual_reconnect();
    h.fake().replay_complete();
    settle(h.cx);
    assert!(h.read(|owner, _| owner.is_live()));
    assert_eq!(h.text().as_deref().map(first_line), Some("after"));
    assert!(h.cx.debug_bounds(MANUAL_RECONNECT_ID).is_none());
}

/// A protocol error during the user's replay hands recovery back to the
/// automatic ladder. Showing both messages would imply two ongoing attempts.
#[gpui::test]
fn an_unreadable_replay_replaces_manual_progress_with_the_card(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    assert!(h.banner_drawn());
    click(h.cx, STATUS_RECONNECT_ID);
    assert_eq!(h.fake().phase(), FakePhase::Attaching);
    h.fake().attach();
    settle(h.cx);
    h.assert_manual_reconnect();
    h.undecodable();
    assert!(h.card_drawn());
    assert!(!h.banner_drawn());
    assert!(h.cx.debug_bounds(MANUAL_RECONNECT_ID).is_none());
}

// ---- Protocol faults -----------------------------------------------------------------------------------------------

/// The grid model's words for the fault these tests make: a second hello on one attachment.
const FAULT_WORDS: &str = "grid message breaks a bound: a second hello on one attachment";

impl Harness<'_> {
    /// The fake's open socket sends a second hello, which the grid model refuses: a protocol fault. The attachment
    /// must have had its hello already (a replay begun, or a live screen).
    fn fault(&mut self) {
        let hello: GridOutput = serde_json::from_value(
            serde_json::json!({"t":"hello","cols":FITTED.0,"rows":FITTED.1,"history_cap":0}),
        )
        .unwrap();
        self.fake().output(hello);
        settle(self.cx);
    }

    /// The stream a restart opened attaches, begins its replay and faults in it: a peer that breaks the format on
    /// every replay.
    fn attach_and_fault(&mut self) {
        let asked = self.fake().attach();
        let replay = screen(asked.cols, asked.rows, "x", serde_json::Value::Null);
        self.fake().output(replay[0].clone());
        self.fault();
    }

    /// The report the card's phase line is drawn from, with the restart's attempt and wait.
    fn recovery(&mut self) -> Option<ReconnectStatus> {
        self.read(|owner, _| owner.reconnect_status())
    }

    /// From a live screen, fault on every replay until the restarts run out: the first fault on the live screen, then
    /// one in each restart's replay, each restart's wait let run out in full. Ends with the stream error showing.
    fn fault_past_the_bound(&mut self) {
        self.fault();
        for wait in TerminalLadder::default().retries {
            advance(self.cx, wait);
            assert_eq!(
                self.fake().phase(),
                FakePhase::Attaching,
                "the premise: the restart opened a stream"
            );
            self.attach_and_fault();
        }
    }
}

/// The waiting report of restart `attempt` after a fault, `ms` milliseconds away, on the default ladder's six rungs.
fn restarting(attempt: u32, ms: u64) -> Option<ReconnectStatus> {
    Some(ReconnectStatus {
        attempt,
        of: 6,
        phase: ReconnectPhase::Retrying,
        next_attempt_in: Some(Duration::from_millis(ms)),
    })
}

/// R-F6GJV: a terminal that loses its connection "recovers by itself". A peer that breaks the
/// grid format ends its attachment (the format's rule), and the old app treated that ending as one more transport
/// loss, restarting the terminal with a fresh attach and a full replay; a red band with no way back but reopening the
/// session is what this replaces. The restart must look like any other recovery: the calm card over the last good
/// screen, never the fault's text or the red band, and the new replay replacing the screen only once complete.
///
/// Specified: with a live screen showing "before", a refused message closes the stream and draws the card with
/// "Reconnecting in 1s (attempt 1 of 6)…", with no red band, no status line and none of the fault's words painted,
/// over "before", not live. No stream opens a millisecond before the first rung's half second, and one opens at it, at
/// the fitted size, with the card saying the attempt is under way. Through the new stream's replay the card stays over
/// "before" with no band; once the replay completes, "after" shows live with neither card nor band.
#[gpui::test]
fn a_protocol_fault_restarts_the_stream_and_its_replay_replaces_the_screen(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach_showing("before");
    assert!(h.read(|owner, _| owner.is_live()), "the premise: live");
    h.fault();
    assert_eq!(
        h.fake().phase(),
        FakePhase::Closed,
        "the faulted stream is closed"
    );
    assert!(h.card_drawn());
    assert!(!h.banner_drawn());
    assert_eq!(h.status(), None);
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting in 1s (attempt 1 of 6)…")
    );
    let painted = h.painted();
    assert!(
        !painted
            .iter()
            .any(|text| text.contains("Terminal stream error") || text.contains(FAULT_WORDS)),
        "the fault's text is not shown while recovering: {painted:?}"
    );
    assert_eq!(h.text().as_deref().map(first_line), Some("before"));
    assert!(!h.read(|owner, _| owner.is_live()));

    advance(h.cx, Duration::from_millis(499));
    assert_eq!(
        h.fake().phase(),
        FakePhase::Closed,
        "no restart before the first rung's wait"
    );
    advance(h.cx, Duration::from_millis(1));
    assert_eq!(
        h.fake().phase(),
        FakePhase::Attaching,
        "the restart opened a stream"
    );
    assert!(h.card_drawn());
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting (attempt 1 of 6)…")
    );

    let asked = h.fake().attach();
    assert_eq!(
        asked,
        FakeAttach {
            cols: FITTED.0,
            rows: FITTED.1,
            resize_on_open: None
        },
        "the restart attaches at the fitted size"
    );
    let replay = screen(asked.cols, asked.rows, "after", serde_json::Value::Null);
    h.fake().output(replay[0].clone());
    settle(h.cx);
    assert!(
        h.card_drawn(),
        "the card stays through the restart's catch-up"
    );
    assert!(!h.banner_drawn());
    assert_eq!(h.text().as_deref().map(first_line), Some("before"));

    for message in replay.into_iter().skip(1) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert!(h.read(|owner, _| owner.is_live()));
    assert_eq!(h.text().as_deref().map(first_line), Some("after"));
    assert!(!h.card_drawn());
    assert!(!h.banner_drawn());
}

/// A peer that breaks the format on every replay must neither hot-loop full replays nor leave the user watching a card
/// that promises a reattach that never works: the restarts back off on the stream ladder's six active rungs, and past
/// them the red band names the fault and offers Reconnect.
///
/// Specified: after a live screen "before", six faults in a row (the first on the live screen, the rest in each
/// restart's replay) each wait the next rung, 0.5, 1, 2, 4, 8 and 15 s, with no restart a millisecond before it and one
/// at it, the card counting "attempt n of 6" with no band. The seventh fault closes the stream and shows the band,
/// "Terminal stream error: " and the model's words, with Reconnect and no card, over "before"; no stream opens by
/// itself after that, a minute later.
#[gpui::test]
fn repeated_protocol_faults_back_off_and_end_in_the_red_band(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    assert!(h.read(|owner, _| owner.is_live()), "the premise: live");
    h.fault();
    let rungs = [500, 1_000, 2_000, 4_000, 8_000, 15_000];
    for (attempt, ms) in (1..).zip(rungs) {
        assert!(h.card_drawn(), "fault {attempt}: the card shows");
        assert!(!h.banner_drawn(), "fault {attempt}: no band yet");
        assert_eq!(h.recovery(), restarting(attempt, ms));
        advance(h.cx, Duration::from_millis(ms - 1));
        assert_eq!(
            h.fake().phase(),
            FakePhase::Closed,
            "no restart before rung {attempt}'s wait"
        );
        advance(h.cx, Duration::from_millis(1));
        assert_eq!(
            h.fake().phase(),
            FakePhase::Attaching,
            "rung {attempt}'s restart opened a stream"
        );
        h.attach_and_fault();
    }

    assert!(h.banner_drawn());
    assert!(!h.card_drawn());
    let line = h.status().expect("the stream error shows");
    assert_eq!(line.words, format!("Terminal stream error: {FAULT_WORDS}"));
    assert!(line.offers_reconnect);
    assert!(h.cx.debug_bounds(STATUS_RECONNECT_ID).is_some());
    assert_eq!(h.fake().phase(), FakePhase::Closed);
    assert_eq!(h.text().as_deref().map(first_line), Some("before"));
    advance(h.cx, Duration::from_secs(60));
    assert_eq!(
        h.fake().phase(),
        FakePhase::Closed,
        "nothing restarts by itself past the bound"
    );
}

impl Harness<'_> {
    /// The fake's open socket sends a binary message the helm client cannot decode: the stream reports a protocol fault
    /// and ends itself (R-6TMK4), before or after its attachment went live.
    fn undecodable(&mut self) {
        self.fake().protocol_fault();
        settle(self.cx);
    }

    /// Wait out restart `attempt`'s rung of `ms` milliseconds, checking that no stream opens a millisecond before it
    /// and one opens at it.
    fn restart_after(&mut self, attempt: u32, ms: u64) {
        assert_eq!(self.recovery(), restarting(attempt, ms), "fault {attempt}");
        advance(self.cx, Duration::from_millis(ms - 1));
        assert_eq!(
            self.fake().phase(),
            FakePhase::Closed,
            "no restart before rung {attempt}'s wait"
        );
        advance(self.cx, Duration::from_millis(1));
        assert_eq!(
            self.fake().phase(),
            FakePhase::Attaching,
            "rung {attempt}'s restart opened a stream"
        );
    }

    /// The band a run of faults past the bound ends on: the stream error naming an undecodable message, with
    /// Reconnect, no card, the last good screen `kept` (if any) under it, and nothing restarting by itself a minute on.
    fn ended_on_the_undecodable_band(&mut self, kept: Option<&str>) {
        assert!(self.banner_drawn());
        assert!(!self.card_drawn());
        let line = self.status().expect("the stream error shows");
        assert_eq!(line.words, "Terminal stream error: unreadable stream data");
        assert!(line.offers_reconnect);
        assert_eq!(self.text().as_deref().map(first_line), kept);
        advance(self.cx, Duration::from_secs(60));
        assert_eq!(
            self.fake().phase(),
            FakePhase::Closed,
            "nothing restarts by itself past the bound"
        );
    }
}

/// R-13JEK, R-MGAHC, R-6TMK4: a stream that keeps sending a message the helm client cannot decode must end on the red
/// band after the bounded restarts, exactly as one whose messages the grid model refuses does. The helm client once
/// reconnected such a stream itself: after an attachment's output that started its ladder over each time, a full
/// replay every half second forever, and the terminal never learned of a fault to count.
///
/// Specified: from a live screen "before", an undecodable message closes the stream and draws the card, with no band
/// and none of the band's words; then, with every restart attaching, replaying a screen live and sending another
/// undecodable message, the six faults wait 0.5, 1, 2, 4, 8 and 15 s in turn (no stream a millisecond before each,
/// one at it), and the seventh shows "Terminal stream error: an undecodable message" with Reconnect and no card over
/// the last restart's screen; no stream opens by itself a minute later.
#[gpui::test]
fn undecodable_messages_on_live_attachments_back_off_and_end_in_the_red_band(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.attach_showing("before");
    assert!(h.read(|owner, _| owner.is_live()), "the premise: live");
    h.undecodable();
    assert!(h.card_drawn());
    assert!(!h.banner_drawn());
    let painted = h.painted();
    assert!(
        !painted
            .iter()
            .any(|text| text.contains("Terminal stream error") || text.contains("unreadable")),
        "the fault's text is not shown while recovering: {painted:?}"
    );
    for (attempt, ms) in (1..).zip([500, 1_000, 2_000, 4_000, 8_000, 15_000]) {
        h.restart_after(attempt, ms);
        h.attach_showing("again");
        assert!(
            h.read(|owner, _| owner.is_live()),
            "restart {attempt}: the premise: live"
        );
        h.undecodable();
    }
    h.ended_on_the_undecodable_band(Some("again"));
}

/// R-13JEK, R-MGAHC, R-6TMK4: the same bound for a stream whose every attach opens and then sends a message the helm
/// client cannot decode before anything else, the case where the client once climbed into probing every 30 s forever
/// with the card up and no way for the terminal to stop it.
///
/// Specified: with the first stream's socket open and nothing received, an undecodable message waits the first rung
/// with the card up and no band; each restart's socket opens and its first message does not decode either; the six
/// faults wait 0.5, 1, 2, 4, 8 and 15 s, and the seventh shows "Terminal stream error: an undecodable message" with
/// Reconnect, over no screen; no stream opens by itself a minute later.
#[gpui::test]
fn undecodable_first_messages_back_off_and_end_in_the_red_band(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.fake().attach();
    h.undecodable();
    assert!(h.card_drawn());
    assert!(!h.banner_drawn());
    for (attempt, ms) in (1..).zip([500, 1_000, 2_000, 4_000, 8_000, 15_000]) {
        h.restart_after(attempt, ms);
        h.fake().attach();
        h.undecodable();
    }
    h.ended_on_the_undecodable_band(None);
}

/// The band after the restarts ran out must not be a dead end: a peer fixed since (a supervisor updated, say) is one
/// press away, and the press starts the count over, since the user chose to try again. Specified: from the band, a
/// click on Reconnect opens a new stream at once, with no time passing, and shows only the neutral progress band
/// until its replay shows "again" live. A fault after that waits the first rung again, attempt 1 of 6.
#[gpui::test]
fn reconnect_after_the_stream_error_attaches_a_fresh_stream(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fault_past_the_bound();
    assert!(h.banner_drawn(), "the premise: the stream error shows");

    click(h.cx, STATUS_RECONNECT_ID);
    assert_eq!(
        h.fake().phase(),
        FakePhase::Attaching,
        "Reconnect opened a stream"
    );
    settle(h.cx);
    h.assert_manual_reconnect();
    assert_eq!(h.status(), None);

    h.attach_showing("again");
    assert!(h.cx.debug_bounds(MANUAL_RECONNECT_ID).is_none());
    assert!(h.read(|owner, _| owner.is_live()));
    assert_eq!(h.text().as_deref().map(first_line), Some("again"));
    h.fault();
    assert_eq!(h.recovery(), restarting(1, 500));
}

/// Reconnect now promises to skip the wait the card shows, whatever made it. A restart after a fault waits on the
/// owner's clock rather than the stream's, so the button must reach that wait too, and only once: the skipped wait
/// must not open a second stream when it would have run out. Specified: after a fault, a click on Reconnect now
/// opens the restart's stream with no time passing. Reconnect now goes busy after the ordinary delay even though
/// the old stream is gone. The first rung's time passing opens no other stream.
#[gpui::test]
fn reconnect_now_skips_a_restarts_wait(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fault();
    assert_eq!(h.fake().phase(), FakePhase::Closed, "the premise: waiting");

    click(h.cx, RECONNECT_NOW_ID);
    assert_eq!(
        h.fake().phase(),
        FakePhase::Attaching,
        "Reconnect now opened the restart's stream"
    );
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting (attempt 1 of 6)…")
    );
    test_support::frame(h.cx);
    chrome::tests::check_button(h.cx, false);
    advance(h.cx, chrome::RECONNECT_BUSY_DELAY);
    chrome::tests::check_busy_help(h.cx);
    h.fake().attach();
    advance(h.cx, Duration::from_secs(1));
    assert_eq!(
        h.fake().phase(),
        FakePhase::Open,
        "the skipped wait opened no second stream"
    );
}

/// A fault in a reconnect's catch-up is one more failed attempt of the same outage: the card that was up must stay,
/// now counting the restart, rather than giving way to the red band. Specified: after a dropped link and the
/// reconnect's first message, a refused message closes the stream, and the card stays, with the first restart's wait
/// and no band, over the kept screen.
#[gpui::test]
fn a_fault_during_a_reconnects_catch_up_restarts_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.fake().drop_link();
    let asked = h.fake().attach();
    h.fake()
        .output(screen(asked.cols, asked.rows, "x", serde_json::Value::Null)[0].clone());
    settle(h.cx);
    assert!(h.card_drawn(), "the premise: catching up after an outage");

    h.fault();
    assert_eq!(h.fake().phase(), FakePhase::Closed);
    assert!(h.card_drawn());
    assert!(!h.banner_drawn());
    assert_eq!(h.recovery(), restarting(1, 500));
    assert_eq!(h.text().as_deref().map(first_line), Some("screen"));
}

/// The count must outlast a peer that replays cleanly and then faults on live output, or the restarts would loop on
/// the first rung, a full replay every half second, forever; and it must start over once a restart has held, or a
/// terminal that faults now and then would end on the band after six faults however far apart. Specified: a fault, a
/// clean restart that goes live, and a fault a millisecond short of [`FAULTS_FORGOTTEN_AFTER`] later waits the second
/// rung (attempt 2, 1 s); a clean restart that then stays live for [`FAULTS_FORGOTTEN_AFTER`], and a fault after
/// that, waits the first rung again (attempt 1, 0.5 s).
#[gpui::test]
fn the_fault_count_starts_over_only_once_a_restart_has_held(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fault();
    advance(h.cx, Duration::from_millis(500));
    h.attach_showing("one");
    advance(h.cx, FAULTS_FORGOTTEN_AFTER - Duration::from_millis(1));
    assert!(
        h.read(|owner, _| owner.is_live()),
        "the premise: the restart went live and is still live"
    );
    h.fault();
    assert_eq!(h.recovery(), restarting(2, 1_000));

    advance(h.cx, Duration::from_millis(1_000));
    h.attach_showing("two");
    advance(h.cx, FAULTS_FORGOTTEN_AFTER);
    assert!(
        h.read(|owner, _| owner.is_live()),
        "the premise: still live"
    );
    h.fault();
    assert_eq!(h.recovery(), restarting(1, 500));
}

/// The hold that forgets the count is armed when a restart goes live, and must not run out in the middle of the
/// recovery a later fault starts: a peer that faults again soon after, and then on every replay, would otherwise drop
/// back to the first rung when the hold's 15 s are up and never reach the band. Specified: a restart goes live and
/// faults at once, then faults in every restart's replay; the fault that comes once the hold's
/// [`FAULTS_FORGOTTEN_AFTER`] has passed still waits rung 6 (15 s), and the next one shows the band.
#[gpui::test]
fn a_fault_after_a_restart_went_live_keeps_climbing_past_the_hold(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fault();
    advance(h.cx, Duration::from_millis(500));
    h.attach_showing("live");
    assert!(
        h.read(|owner, _| owner.is_live()),
        "the premise: the restart went live, which arms the hold"
    );
    h.fault();
    // Rungs 2 to 5 add up to the hold's 15 s, so the fourth restart's fault comes as the hold would run out.
    for (attempt, ms) in (2..).zip([1_000, 2_000, 4_000, 8_000]) {
        assert_eq!(h.recovery(), restarting(attempt, ms));
        advance(h.cx, Duration::from_millis(ms));
        h.attach_and_fault();
    }
    assert_eq!(
        h.recovery(),
        restarting(6, 15_000),
        "the count stands past the hold's end"
    );
    advance(h.cx, Duration::from_secs(15));
    h.attach_and_fault();
    assert!(h.banner_drawn());
}

/// Nothing a faulted stream queued behind the refused message may apply: the format's rule is that nothing after it
/// can be trusted, and the owner has already moved on to its restart. Specified: with a live screen, the stream
/// delivers a second hello and then, in the same turn, a report that its proven link dropped (attempt 1 in flight);
/// the card shows the restart's own first wait, not the stream's report.
#[gpui::test]
fn the_rest_of_a_faulted_streams_batch_is_not_applied(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    let hello: GridOutput = serde_json::from_value(
        serde_json::json!({"t":"hello","cols":FITTED.0,"rows":FITTED.1,"history_cap":0}),
    )
    .unwrap();
    let turns = h.read(|owner, _| owner.turns);
    h.fake().output(hello);
    h.fake().drop_proven_link();
    settle(h.cx);
    assert_eq!(
        h.read(|owner, _| owner.turns),
        turns + 1,
        "the premise: the fault and the report after it came in one delivery turn"
    );
    assert_eq!(h.recovery(), restarting(1, 500));
}

/// A resize while no stream is open must wait for whatever opens the next one, or it would open a stream of its own:
/// during a restart's wait that skips the backoff (and the restart's timer then opens a second stream over it),
/// and under the stream error it restarts what the band says has stopped. The restart must still ask for the size the
/// pane has by then, or the program runs at the old size until the next resize. Specified: after a fault, a smaller
/// pane opens no stream; when the first rung's wait runs out, the restart's stream asks for the smaller fit.
#[gpui::test]
fn a_resize_during_a_restarts_wait_waits_for_the_restart(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fault();
    h.size.set((PANE.0 - 40., PANE.1));
    redraw(h.cx);
    assert_eq!(
        h.fake().phase(),
        FakePhase::Closed,
        "the resize opened no stream"
    );
    advance(h.cx, Duration::from_millis(500));
    assert_eq!(
        h.fake().phase(),
        FakePhase::Attaching,
        "the premise: the restart opened a stream"
    );
    let asked = h.fake().attach();
    assert_eq!((asked.cols, asked.rows), (FITTED.0 - 4, FITTED.1));
}

/// As for a restart's wait: under the stream error a resize must not open the stream that only Reconnect is meant to
/// open. Specified: from the band, a smaller pane opens no stream and the band stays; Reconnect then attaches at the
/// smaller fit.
#[gpui::test]
fn a_resize_under_the_stream_error_opens_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fault_past_the_bound();
    h.size.set((PANE.0 - 40., PANE.1));
    redraw(h.cx);
    assert_eq!(
        h.fake().phase(),
        FakePhase::Closed,
        "the resize opened no stream"
    );
    assert!(h.banner_drawn());
    click(h.cx, STATUS_RECONNECT_ID);
    let asked = h.fake().attach();
    assert_eq!((asked.cols, asked.rows), (FITTED.0 - 4, FITTED.1));
}

/// A resize sent on the faulted stream must not stand in for the restart's own correction: the restart is a new
/// attach, and a first screen at another size than it asked for (an attach-time resize the supervisor clamped or lost)
/// leaves the program drawing for a grid the pane does not show unless the owner corrects it. Specified: a smaller
/// pane sends one resize on the live stream; after a fault, the restart asks for the smaller fit, and when its replay
/// says hello at the old size the owner sends one resize to the fit on the new stream, and a redraw sends nothing more.
#[gpui::test]
fn a_restarts_first_screen_at_another_size_is_resized_once(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    let smaller = (FITTED.0 - 4, FITTED.1);
    h.size.set((PANE.0 - 40., PANE.1));
    redraw(h.cx);
    assert_eq!(
        h.fake().received(),
        [FakeTerminalRequest::Resize {
            cols: smaller.0,
            rows: smaller.1
        }],
        "the premise: the resize went out on the first stream"
    );
    h.fault();
    advance(h.cx, Duration::from_millis(500));
    let asked = h.fake().attach();
    assert_eq!(
        (asked.cols, asked.rows),
        smaller,
        "the premise: the restart asks for the fit"
    );
    for message in screen(FITTED.0, FITTED.1, "wide", serde_json::Value::Null) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert_eq!(
        h.fake().received(),
        [FakeTerminalRequest::Resize {
            cols: smaller.0,
            rows: smaller.1
        }]
    );
    redraw(h.cx);
    assert_eq!(h.fake().received(), [], "once");
}

/// R-PFA82: nothing started for an old connection may outlive it, and a restart's
/// wait is the owner's own timer, which the stream's close does not end. A restart that fired after a reset would
/// attach for a window that went inert, and every attach displaces. Specified: a reset during a restart's wait leaves
/// the faulted stream closed and opens none when the wait would have run out; Reconnect now, asked for directly
/// since the card is gone, opens none either.
#[gpui::test]
fn a_reset_during_a_restarts_wait_opens_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fault();
    assert!(h.card_drawn(), "the premise: a restart is waiting");
    h.helm.break_channel();
    settle(h.cx);
    assert!(h.cx.update(|_, cx| h.connection.read(cx).session().is_none()));
    advance(h.cx, Duration::from_secs(1));
    let owner = h.owner.clone();
    owner.update(h.cx, |owner, cx| owner.reconnect_now(cx));
    settle(h.cx);
    assert_eq!(h.fake().phase(), FakePhase::Closed, "no stream opened");
}

/// As for a restart's wait: the stream error's Reconnect must not attach once the owner has retired. Specified: from
/// the band, after a reset, Reconnect asked for directly (the band is gone) opens no stream.
#[gpui::test]
fn a_reset_under_the_stream_error_leaves_reconnect_inert(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("before");
    h.fault_past_the_bound();
    assert!(h.banner_drawn(), "the premise: the stream error shows");
    h.helm.break_channel();
    settle(h.cx);
    assert_eq!(h.status(), None);
    let owner = h.owner.clone();
    owner.update(h.cx, |owner, cx| owner.reconnect(cx));
    settle(h.cx);
    assert_eq!(h.fake().phase(), FakePhase::Closed, "no stream opened");
}

/// Pin the retry count and probe interval without assuming a network outage. Rounding the
/// scheduled wait matters at the first rung, as on the old card. A
/// truncating conversion would tell the user "Reconnecting in 0s" for the half-second wait. Specified: a retry in
/// flight names its attempt; a retry's wait names its rounded seconds and attempt (0.5 s and 1.499 s read "1s", 15 s
/// reads "15s"); a probe in flight and a probe's wait use the probing sentences, which name no attempt.
#[test]
fn the_phase_line_names_the_attempt_or_probe_interval() {
    let status = |attempt, phase, ms: Option<u64>| ReconnectStatus {
        attempt,
        of: 6,
        phase,
        next_attempt_in: ms.map(Duration::from_millis),
    };
    use ReconnectPhase::{Probing, Retrying};
    let cases = [
        (status(2, Retrying, None), "Reconnecting (attempt 2 of 6)…"),
        (
            status(1, Retrying, Some(500)),
            "Reconnecting in 1s (attempt 1 of 6)…",
        ),
        (
            status(2, Retrying, Some(1_499)),
            "Reconnecting in 1s (attempt 2 of 6)…",
        ),
        (
            status(6, Retrying, Some(15_000)),
            "Reconnecting in 15s (attempt 6 of 6)…",
        ),
        (
            status(7, Probing, None),
            "Checking whether the session is reachable again…",
        ),
        (status(9, Probing, Some(30_000)), "Retrying every 30s"),
    ];
    for (status, words) in cases {
        assert_eq!(reconnect_line(status, false), words, "for {status:?}");
    }
}

/// The recovery phase (R-X2Z4P) follows the ladder (old `terminal-reconnect.spec.ts`, "retry-exhaustion-shows-reprobe-phase":
/// the probing phase's "Retrying every" once the six retries are spent, an attempt number past six there, and
/// Reconnect now still on screen). The line must follow every report the stream makes, not just the outage's first,
/// and must not start over or stop counting where the phase changes. Specified, on the default ladder: a proven link's
/// drop shows attempt 1 in flight with no wait before it; each failed attempt (a 5xx refusal, then dropped links) shows
/// the next rung's wait with its attempt, 1 to 15 seconds over attempts 2 to 6, and each wait's end shows that attempt
/// in flight; once the sixth fails the line promises a retry every 30 s, the owner holds attempt 7 and Reconnect now
/// is still drawn; that probe in flight is "Checking whether…", and its failure moves to attempt 8, still probing.
#[gpui::test]
fn the_phase_line_follows_the_ladder_into_probing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    assert_eq!(h.phase_line(), None, "the premise: live, no line");

    h.fake().drop_proven_link();
    settle(h.cx);
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting (attempt 1 of 6)…")
    );

    h.fake().refuse(503);
    settle(h.cx);
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting in 1s (attempt 2 of 6)…")
    );
    h.fake().end_wait();
    settle(h.cx);
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting (attempt 2 of 6)…")
    );

    // A dropped link during an attempt fails it and shows the next wait.
    for (attempt, seconds) in [(3, 2), (4, 4), (5, 8), (6, 15)] {
        h.fake().drop_link();
        settle(h.cx);
        assert_eq!(
            h.phase_line(),
            Some(format!(
                "Reconnecting in {seconds}s (attempt {attempt} of 6)…"
            ))
        );
        h.fake().end_wait();
        settle(h.cx);
        assert_eq!(
            h.phase_line(),
            Some(format!("Reconnecting (attempt {attempt} of 6)…"))
        );
    }

    h.fake().drop_link();
    settle(h.cx);
    assert_eq!(h.phase_line().as_deref(), Some("Retrying every 30s"));
    assert_eq!(h.shown_attempt(), Some(7), "the count goes on past six");
    assert!(h.cx.debug_bounds(RECONNECT_NOW_ID).is_some());

    h.fake().end_wait();
    settle(h.cx);
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Checking whether the session is reachable again…")
    );
    h.fake().drop_link();
    settle(h.cx);
    assert_eq!(h.shown_attempt(), Some(8));
    assert!(
        h.phase_line()
            .is_some_and(|line| line == "Retrying every 30s")
    );
}

/// Old `terminal-reconnect.spec.ts`, "manual-reconnect-is-offered-during-the-first-rung": the first wait names its
/// attempt ("attempt 1 of 6"), and Reconnect now pressed inside it starts that attempt at once. The line must say so,
/// or a user who pressed it still reads a wait and presses again; and it must keep saying an attempt is under way
/// through the catch-up that attempt leads to, where the card stays up. Specified: after a dropped link the line reads
/// "Reconnecting in 1s (attempt 1 of 6)…" (the fake's wait runs until the test ends it, so it is a long rung); a click
/// on Reconnect now sends one request and the line reads "Reconnecting (attempt 1 of 6)…", with the attempt keeping
/// its number; it reads the same while the reconnect's replay arrives; the end of the replay takes the line away with
/// the card.
#[gpui::test]
fn reconnect_now_in_the_first_wait_shows_attempt_1_under_way(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("first");
    h.fake().drop_link();
    settle(h.cx);
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting in 1s (attempt 1 of 6)…")
    );

    click(h.cx, RECONNECT_NOW_ID);
    assert_eq!(h.fake().received(), [FakeTerminalRequest::ReconnectNow]);
    settle(h.cx);
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting (attempt 1 of 6)…")
    );

    let asked = h.fake().attach();
    let replay = screen(asked.cols, asked.rows, "second", serde_json::Value::Null);
    h.fake().output(replay[0].clone());
    settle(h.cx);
    assert!(
        !h.read(|owner, _| owner.is_live()),
        "the premise: catching up"
    );
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting (attempt 1 of 6)…"),
        "the attempt that attached is still under way"
    );

    for message in replay.into_iter().skip(1) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert!(h.read(|owner, _| owner.is_live()));
    assert_eq!(h.phase_line(), None);
}

/// Old `terminal-replay-rename.spec.ts`, case 11, "replay-unconnected: a stalled first mount retries on the reconnect
/// ladder", the pane's half (the stream's is helm-client
/// `a_first_attach_the_helm_accepts_and_never_answers_is_retried_on_the_ladder`). Why: a first attach that fails has
/// no screen to keep, and the pane must still say that the terminal is coming back by itself, rather than keep
/// promising a catch-up ("Connecting…") that is not happening or show the red band, which the old spec ruled out
/// because the two contradict each other. The old spec also kept focus out of such a terminal; here choosing a session
/// focuses its terminal whatever its stream is doing (R-CAC7H), and keys typed into it go nowhere.
///
/// Spec: with the terminal chosen and nothing ever shown, the "Connecting" placeholder is drawn; the first attach's
/// socket opens and fails, and the card is drawn reading "Reconnecting in 1s (attempt 1 of 6)…", with no placeholder,
/// no red band and no status line, and a typed key is not sent; the next attempt failing reads attempt 2; the attempt
/// after that replays "first", which shows live with neither card nor band.
#[gpui::test]
fn a_first_attach_that_fails_shows_the_reconnect_card_and_retries(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    assert!(
        h.cx.debug_bounds("terminal-connecting").is_some(),
        "the premise: the first attach is catching up"
    );

    h.fake().attach();
    h.fake().drop_link();
    settle(h.cx);
    assert!(h.card_drawn());
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting in 1s (attempt 1 of 6)…")
    );
    assert!(h.cx.debug_bounds("terminal-connecting").is_none());
    assert!(!h.banner_drawn());
    assert_eq!(h.status(), None);
    keys(h.cx, "x");
    assert_eq!(h.sent(), [], "nothing is sent before a first screen");

    h.fake().end_wait();
    h.fake().attach();
    h.fake().drop_link();
    settle(h.cx);
    assert_eq!(
        h.phase_line().as_deref(),
        Some("Reconnecting in 1s (attempt 2 of 6)…")
    );

    h.attach_showing("first");
    assert!(h.read(|owner, _| owner.is_live()));
    assert_eq!(h.text().as_deref().map(first_line), Some("first"));
    assert!(!h.card_drawn());
    assert!(!h.banner_drawn());
}

/// Old `terminal-replay-rename.spec.ts`, case 12, "replay-unconnected: without recovery the banner reports it instead
/// of revealing a dead terminal". The app has no switch that turns recovery off; what stops a first mount's stream for
/// good is an answer that would come back unchanged, a refusal (a 401 credential, a session that is gone). Why: a pane
/// whose stream stopped before anything was shown must say so, and must not keep promising a catch-up that will
/// never come, or the user is left to find out by typing.
///
/// Spec: with the terminal chosen and nothing ever shown, the first attach is refused with 401: the red band says
/// "Connection error" and offers Reconnect; neither the "Connecting" placeholder nor the reconnect card is drawn; no
/// screen is shown, the terminal is not live, and a typed key is not sent.
#[gpui::test]
fn a_first_attach_that_is_refused_says_so_instead_of_catching_up(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    assert!(
        h.cx.debug_bounds("terminal-connecting").is_some(),
        "the premise: the first attach is catching up"
    );

    h.fake().refuse(401);
    settle(h.cx);
    assert!(h.banner_drawn());
    let line = h.status().expect("the stopped stream says why");
    assert_eq!(line.words, "Connection error");
    assert!(line.offers_reconnect);
    assert!(h.cx.debug_bounds(STATUS_RECONNECT_ID).is_some());
    assert!(h.cx.debug_bounds("terminal-connecting").is_none());
    assert!(!h.card_drawn());
    assert_eq!(h.text(), None);
    assert!(!h.read(|owner, _| owner.is_live()));
    keys(h.cx, "x");
    assert_eq!(h.sent(), []);

    // With no screen to mistake for a live one, the placeholder still covers the wait.
    click(h.cx, STATUS_RECONNECT_ID);
    assert_eq!(h.fake().phase(), FakePhase::Attaching);
    settle(h.cx);
    assert!(h.cx.debug_bounds("terminal-connecting").is_some());
    assert!(h.cx.debug_bounds(MANUAL_RECONNECT_ID).is_none());
}

// ---- Lifetime ------------------------------------------------------------------------------------------------------

/// A reset retires the UI session, and the terminal owner goes with it: its stream is closed (the helm client's
/// reconnect worker ends with it), its screens are dropped, and it shows nothing from the old connection. R-PFA82:
/// nothing started for an old connection may outlive it.
#[gpui::test]
fn a_reset_retires_the_owner(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("old connection");
    h.helm.break_channel();
    settle(h.cx);
    assert!(h.cx.update(|_, cx| h.connection.read(cx).session().is_none()));
    assert_eq!(h.fake().phase(), FakePhase::Closed);
    assert_eq!(h.text(), None);
    assert_eq!(h.status(), None);
    assert!(!h.read(|owner, _| owner.is_live()));
    assert!(h.cx.debug_bounds("terminal-connecting").is_none());
}

/// The bridge's `terminal_text` probe reads the terminal that holds focus, which is where an end-to-end run's typing
/// goes, so the run reads the screen it typed into. Reading the newest terminal instead, as before terminals took
/// focus, reads the wrong one once a session view shows more than one. With no terminal focused it reads nothing.
#[gpui::test]
fn the_probe_reads_the_focused_terminal(cx: &mut TestAppContext) {
    let mut h = harness_with(cx, true);
    let probe = |h: &mut Harness| {
        h.cx.cx
            .update(probe::terminal_text)
            .map(|text| first_line(&text).to_owned())
    };
    h.attach_showing("older");
    let (second, second_opened) = h.second.clone().unwrap();
    let asked = second_opened.borrow_mut().as_mut().unwrap().0.attach();
    for message in screen(asked.cols, asked.rows, "newer", serde_json::Value::Null) {
        second_opened
            .borrow_mut()
            .as_mut()
            .unwrap()
            .0
            .output(message);
    }
    second_opened
        .borrow_mut()
        .as_mut()
        .unwrap()
        .0
        .replay_complete();
    settle(h.cx);
    assert_eq!(probe(&mut h), None, "no terminal holds focus");

    let first = h.owner.clone();
    h.choose(&first);
    assert_eq!(probe(&mut h).as_deref(), Some("older"));
    h.choose(&second);
    assert_eq!(probe(&mut h).as_deref(), Some("newer"));
}

/// Each window keeps its own focus, so two windows can each have a focused terminal. The probe then reads the active
/// window's, the one a script types into, and among windows that are all inactive (a headless run before activation,
/// say) the oldest terminal's, so the answer never depends on which window happened to be opened last.
#[gpui::test]
fn the_probe_prefers_the_active_windows_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("first");
    let first = h.owner.clone();
    h.choose(&first);

    // A second window with a terminal of its own, made after the first, for the same UI session.
    let connection = h.connection.clone();
    let session =
        h.cx.update(|_, cx| connection.read(cx).session().cloned().unwrap());
    let opened: Opened = Rc::new(RefCell::new(None));
    let slot = opened.clone();
    let (pane, mut other) = test_support::another_window(h.cx, |window, cx| {
        let owner = cx.new(|cx| owner(&session, slot, cx));
        Pane::new(owner, None, window, cx)
    });
    let second = other.update(|_, cx| {
        pane.read(cx)
            .owner
            .clone()
            .expect("the pane holds its owner")
    });
    {
        let mut opened = opened.borrow_mut();
        let fake = &mut opened
            .as_mut()
            .expect("the second terminal opened no stream")
            .0;
        let asked = fake.attach();
        for message in screen(asked.cols, asked.rows, "second", serde_json::Value::Null) {
            fake.output(message);
        }
        fake.replay_complete();
    }
    settle(&mut other);
    other.update(|window, cx| {
        let handle = second.read(cx).focus_handle().clone();
        focus::choose_terminal(&handle, &focus::Mark::take(cx), window, cx);
    });
    settle(&mut other);
    let probe = |h: &mut Harness| {
        h.cx.cx
            .update(probe::terminal_text)
            .map(|text| first_line(&text).to_owned())
    };
    assert!(
        h.focused(&first)
            && other.update(|window, cx| second.read(cx).focus_handle().is_focused(window)),
        "the premise: each window's terminal holds its focus"
    );
    assert!(other.update(|window, _| window.is_window_active()));
    assert_eq!(
        probe(&mut h).as_deref(),
        Some("second"),
        "the second window is active"
    );

    h.cx.update(|window, _| window.activate_window());
    settle(h.cx);
    assert_eq!(
        probe(&mut h).as_deref(),
        Some("first"),
        "the first window is active"
    );

    h.cx.deactivate_window();
    assert!(!other.update(|window, _| window.is_window_active()));
    assert_eq!(
        probe(&mut h).as_deref(),
        Some("first"),
        "no window is active: the oldest terminal"
    );
}

// ---- Input ---------------------------------------------------------------------------------------------------------

/// R-CAC7H: choosing a session focuses its terminal, taking focus from whatever holds it, and a
/// press on a terminal focuses it on every platform (a click there is for typing into it). The terminal takes focus
/// only through the focus coordinator, so this is what the session view's choice and the user's click do.
#[gpui::test]
fn clicking_or_choosing_a_terminal_focuses_it(cx: &mut TestAppContext) {
    let mut h = harness_with(cx, true);
    let (first, second) = (h.owner.clone(), h.second.clone().unwrap().0);
    assert!(
        !h.focused(&first) && !h.focused(&second),
        "the premise: focus rests on the root"
    );
    // The first pane sits at the window's top left; both panes carry the same debug selector.
    h.cx.simulate_click(point(px(PANE.0 / 2.), px(PANE.1 / 2.)), Modifiers::none());
    settle(h.cx);
    assert!(
        h.focused(&first),
        "a click focuses the terminal it lands on"
    );
    h.choose(&second);
    assert!(!h.focused(&first));
}

/// Only the grid's area is the terminal's for keys, not the status line above it: Tab moves through the status line's
/// Reconnect button and on into the terminal, where it then stays for the program. With the whole pane in the
/// terminal's key context, the context that hands Tab and Escape to the program, a focused button on the status line
/// kept Tab and Escape from doing anything, and the keyboard could not leave it.
#[gpui::test]
fn tab_moves_through_the_status_line_into_the_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    let owner = h.owner.clone();
    assert!(h.cx.debug_bounds(STATUS_RECONNECT_ID).is_some());
    let before = h.cx.update(|window, cx| window.focused(cx));
    keys(h.cx, "tab");
    // The window's tab stops are the button and the terminal (the root, where focus rested, is not one), so focus
    // that moved and is not on the terminal is on the button.
    let after = h.cx.update(|window, cx| window.focused(cx));
    assert!(
        after.is_some() && after != before && !h.focused(&owner),
        "the premise: Tab reached the button first"
    );
    keys(h.cx, "tab");
    assert!(
        h.focused(&owner),
        "Tab moved on from the button into the terminal"
    );
    keys(h.cx, "tab");
    assert!(h.focused(&owner), "Tab in the terminal is the program's");
}

/// The program's keys go out encoded by `farhelm-input-mapping`, stamped with the live attachment so the stream
/// carries them to it: a plain letter and Enter as keys, and a Shift letter and a space as the text they type, which
/// with no input method handler nothing else would send. After a reconnect, typing goes to the new attachment.
#[gpui::test]
fn program_keys_are_sent_to_the_live_attachment(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    keys(h.cx, "a enter shift-a space");
    assert_eq!(
        h.sent(),
        [
            (key("a", 65), true),
            (key("Enter", 13), true),
            (text("A"), true),
            (text(" "), true),
        ]
    );

    h.fake().drop_link();
    h.attach_showing("again");
    keys(h.cx, "b");
    assert_eq!(h.sent(), [(key("b", 66), true)]);
}

/// A program that tells Shift+Enter from Enter (an agent prompt taking one as a newline and the other as submit) must
/// see the Enter typed right after Shift+Enter as plain: a modifier carried from one key to the next would turn every
/// submit after a newline into another newline (the old app's terminal-keys check that the pty saw `1b 0d 0d`). The
/// input mapping keeps no state but a composition, so this holds by construction today; the test is the fence for
/// that.
///
/// Specified: in a live, focused terminal, Shift+Enter then Enter send two Enter key messages, the first with Shift
/// (mods 1) and the second with no modifiers, each in its own write.
#[gpui::test]
fn a_plain_enter_after_shift_enter_is_sent_without_shift(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    keys(h.cx, "shift-enter enter");
    let shifted = GridInput::Key {
        key: "Enter".into(),
        code: String::new(),
        kc: 13,
        mods: 1,
        mac: THIS_PLATFORM == Platform::Mac,
    };
    assert_eq!(h.sent(), [(shifted, true), (key("Enter", 13), true)]);
}

/// Nothing is sent while the terminal is not live: while it attaches, while its replay arrives (the screen it would
/// type at is not shown yet), while it reconnects, and while it waits detached or refused. Keys typed then are
/// dropped, not sent once it is live again, as the helm client does with input for a stream that is not attached.
#[gpui::test]
fn nothing_is_sent_unless_the_terminal_is_live(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    keys(h.cx, "a");
    assert_eq!(h.sent(), [], "attaching");

    let asked = h.fake().attach();
    let mut replay = screen(asked.cols, asked.rows, "x", serde_json::Value::Null).into_iter();
    h.fake().output(replay.next().unwrap());
    settle(h.cx);
    keys(h.cx, "b");
    assert_eq!(h.sent(), [], "replaying");
    for message in replay {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert!(h.focused(&owner) && h.read(|owner, _| owner.is_live()));
    keys(h.cx, "c");
    assert_eq!(h.sent(), [(key("c", 67), true)], "live");

    h.fake().drop_link();
    settle(h.cx);
    keys(h.cx, "d");
    assert_eq!(h.sent(), [], "reconnecting");

    h.attach_showing("y");
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    keys(h.cx, "e");
    assert_eq!(h.sent(), [], "detached");

    h.owner
        .clone()
        .update(h.cx, |owner, cx| owner.reconnect(cx));
    settle(h.cx);
    h.fake().refuse(401);
    settle(h.cx);
    keys(h.cx, "f");
    assert!(h.focused(&owner), "the premise: still focused");
    assert_eq!(h.sent(), [], "refused");
}

/// Keys that are not the program's never reach it: Farhelm's shortcuts that work from a terminal (bound or not yet
/// bound) and the terminal's own commands, which act on the terminal (scrolling, selecting, copying) and send the
/// program nothing. Each is pressed in a live, focused terminal, which sends a program key typed after them.
///
/// Two kinds of chord are left out. Paste's whole job is to send the clipboard to the program, and on a Mac the select
/// all and copy chords pressed before it fill the clipboard (`a_paste_sends_the_clipboards_text_as_a_paste` covers it);
/// Paste via file upload would upload that clipboard and type its path (the attachments' tests cover it). And on a Mac,
/// Hide, Hide Others and Minimize call the platform, whose test stand-in in GPUI does not implement them and panics;
/// patching the vendored GPUI for a test was declined by the migration's orchestrator on 2026-11-16. The app menu's
/// other chords are still pressed and still never reach the program; that their bindings run is the keymap tests' to
/// show.
#[gpui::test]
fn app_and_terminal_keys_never_reach_the_program(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    let unpressable: [&dyn gpui::Action; 3] = [
        &actions::HideApp,
        &actions::HideOtherApps,
        &actions::MinimizeWindow,
    ];
    let left_out: Vec<&str> = crate::actions::MAC_MENU_CHORDS
        .iter()
        .filter(|(chord, bind)| {
            let binding = bind(chord);
            unpressable
                .iter()
                .any(|unpressable| binding.action().partial_eq(*unpressable))
        })
        .map(|(chord, _)| *chord)
        .collect();
    assert_eq!(
        left_out.len(),
        3,
        "the premise: the Mac menu binds hide, hide others and minimize"
    );
    let left_out: Vec<&str> = left_out
        .into_iter()
        .chain(paste_chords())
        .chain(chords_of(&actions::PasteViaFileUpload))
        .collect();
    let kept: Vec<&str> = TERMINAL_KEYS
        .iter()
        .filter(|row| row.owner != KeyOwner::Program)
        .filter_map(|row| row.chord(THIS_PLATFORM))
        .filter(|chord| !left_out.contains(chord))
        .collect();
    assert!(!kept.is_empty());
    for chord in kept {
        keys(h.cx, chord);
        assert_eq!(h.sent(), [], "{chord} reached the program");
    }
    keys(h.cx, "x");
    assert_eq!(h.sent(), [(key("x", 88), true)]);
}

/// A held ordinary key repeats to the program, as in any terminal: held arrows and letters must keep coming.
#[gpui::test]
fn a_held_ordinary_key_repeats_to_the_program(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.hold("a");
    assert_eq!(h.sent(), vec![(key("a", 65), true); 3]);
}

/// A held app shortcut never reaches the program: one that acts once per press runs once (the keymap's repeat guard
/// drops its repeats before the terminal sees them), and one whose action nothing on screen handles goes on to the
/// terminal on its first press, which the terminal drops (the guard drops its repeats as well). Both chords are pressed
/// against the keymap the app installs. The harness's root handles Delete and has no handler for the quick switcher.
#[gpui::test]
fn a_held_app_shortcut_never_reaches_the_program(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    let (delete, switcher) = match THIS_PLATFORM {
        Platform::Mac => ("cmd-w", "cmd-k"),
        Platform::Linux => ("ctrl-shift-backspace", "ctrl-shift-k"),
    };
    h.hold(delete);
    assert_eq!(h.deletes.get(), 1, "the handled shortcut runs once");
    h.hold(switcher);
    assert_eq!(h.sent(), [], "neither reached the program");
    assert!(h.focused(&owner), "the premise: the terminal kept focus");
}

// ---- Scrollback ----------------------------------------------------------------------------------------------------

/// A crashed program cannot redraw a smaller grid. Both axes must reach the
/// original corners, and the cell that opens or copies a link must move with
/// its paint. Widening restores the left edge without waiting for any output.
#[test]
fn a_smaller_pane_scrolls_the_final_frame_on_both_axes() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let url = "https://example.com/last";
        let bottom = format!("{url:>width$}", width = usize::from(FITTED.0));
        let last = FITTED.1 - 1;
        h.attach_below_history(
            vec![text_row("earlier", false)],
            serde_json::json!([
                [0, text_row("top", false)],
                [last, text_row(&bottom, false)]
            ]),
        );
        let owner = h.owner.clone();
        h.choose(&owner);
        let mut state =
            h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).state.unwrap());
        state.mouse = MouseMode::Motion;
        state.alt_screen = true;
        state.exit = Some(ExitState::Signal(9));
        h.fake().output(GridOutput::State(state));
        settle(h.cx);
        assert!(h.cx.debug_bounds("terminal-exit").is_some());
        let original = h.read(|owner, cx| owner.place_of("last", cx)).unwrap();

        h.size.set(SECOND_PANE);
        redraw(h.cx);
        assert!(h.read(|owner, cx| owner.place_of("last", cx)).is_none());
        assert!(h.read(|owner, cx| owner.place_of("top", cx)).is_none());
        let origin = h.read(|owner, _| owner.grid_origin.unwrap());
        let first = origin + point(px(1.), px(1.));
        assert_eq!(h.read(|owner, cx| owner.link_cell(first, cx).unwrap().0), 0);
        keys(h.cx, "right");
        assert_eq!(h.read(|owner, cx| owner.link_cell(first, cx).unwrap().0), 1);
        keys(h.cx, "left");
        assert_eq!(h.read(|owner, cx| owner.link_cell(first, cx).unwrap().0), 0);

        h.cx.simulate_event(ScrollEvent {
            position: first,
            delta: ScrollDelta::Lines(point(0., -1000.)),
            modifiers: Modifiers::shift(),
            ..Default::default()
        });
        settle(h.cx);
        let on = h.read(|owner, cx| owner.place_of("last", cx)).unwrap();
        assert_eq!(h.hover_at(on).as_deref(), Some(url));
        let from = h.at_cell(FITTED.0 - 4, last);
        let to = h.at_cell(FITTED.0, last);
        h.drag(from, to, Modifiers::none());
        assert_eq!(h.clipboard().as_deref(), Some("last"));
        assert_eq!(h.cx.opened_url(), None);
        h.click_at(on);
        assert_eq!(h.cx.opened_url().as_deref(), Some(url));

        // Stay inside one update to observe the interval between the scroll
        // and the next paint, even when the same link stays under the pointer.
        h.cx.update(|_, cx| {
            owner.update(cx, |owner, cx| {
                let view = owner.committed.clone().unwrap();
                assert!(view.read(cx).painted_grid.get().is_some());
                assert!(owner.pan_by(-1., cx));
                assert!(view.read(cx).painted_grid.get().is_none());
            })
        });
        settle(h.cx);
        h.cx.simulate_event(ScrollEvent {
            position: first,
            delta: ScrollDelta::Lines(point(1000., 0.)),
            ..Default::default()
        });
        settle(h.cx);
        h.wheel_at(first, 1000.);
        assert!(h.read(|owner, cx| owner.place_of("earlier", cx)).is_some());
        assert!(h.read(|owner, cx| owner.place_of("top", cx)).is_some());
        h.wheel_at(first, -1000.);
        keys(h.cx, "right");
        assert!(h.following());
        assert_eq!(h.sent(), [], "navigation and mouse input stay local");
        h.size.set(PANE);
        redraw(h.cx);
        assert_eq!(
            h.read(|owner, cx| owner.place_of("last", cx)),
            Some(original)
        );
    });
}

/// A viewer reopening at a smaller size gets the original dimensions in Hello.
/// Stepping the font then changes the clip again. Even without a new frame,
/// both the final column and the history above the frame must be reachable.
#[test]
fn a_larger_font_scrolls_the_replayed_final_frame() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.size.set(SECOND_PANE);
        redraw(h.cx);
        let asked = h.fake().attach();
        assert!(asked.resize_on_open.unwrap().0 < FITTED.0);
        let mut replay = first_screen(FITTED.0, FITTED.1, "");
        let GridOutput::State(state) = &mut replay[1] else {
            panic!("expected state")
        };
        state.alt_screen = true;
        state.exit = Some(ExitState::Signal(9));
        let bottom = format!("{:>width$}", "end", width = usize::from(FITTED.0));
        replay[2] = serde_json::from_value(serde_json::json!({
            "t":"rows","rows":[[FITTED.1 - 1, text_row(&bottom, false)]]
        }))
        .unwrap();
        replay.push(history(1, FITTED.0));
        for message in replay {
            h.fake().output(message);
        }
        h.fake().replay_complete();
        settle(h.cx);
        let owner = h.owner.clone();
        h.choose(&owner);
        assert!(h.cx.debug_bounds("terminal-exit").is_some());
        let before = h.read(|owner, cx| owner.cell(cx).unwrap());
        h.cx.update(|_, cx| super::super::text_size::step(14, cx));
        settle(h.cx);
        let after = h.read(|owner, cx| owner.cell(cx).unwrap());
        assert!(after.width > before.width && after.height > before.height);
        assert!(h.read(|owner, cx| owner.place_of("end", cx)).is_none());
        let origin = h.read(|owner, _| owner.grid_origin.unwrap());
        let at = origin + point(px(5.), px(5.));
        h.wheel_at(at, 1000.);
        assert!(h.read(|owner, cx| owner.place_of("h0", cx)).is_some());
        h.wheel_at(at, -1000.);
        h.cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(-5000.), px(0.))),
            ..Default::default()
        });
        settle(h.cx);
        let end = h.read(|owner, cx| owner.place_of("end", cx)).unwrap();
        assert_eq!(
            h.read(|owner, cx| owner.link_cell(end, cx)),
            Some((FITTED.0 - 2, FITTED.1 - 1))
        );
        assert!(end.y < test_support::bounds(h.cx, "terminal-exit").top());
    });
}

/// A full-screen program keeps its final frame below primary history when it exits. The painted rows and Select All
/// must agree about which output is reachable, including when recovery left a gap before the oldest retained line.
#[gpui::test]
fn an_exited_alternate_screen_can_scroll_and_select_its_primary_history(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_below_history(
        (0..40).map(|i| text_row(&format!("h{i}"), false)).collect(),
        serde_json::json!([
            [0, text_row("screen", false)],
            [2, text_row("final frame", false)]
        ]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    let mut state = h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).state.unwrap());
    state.alt_screen = true;
    state.history_trimmed = true;
    h.fake().output(GridOutput::State(state));
    settle(h.cx);
    keys(h.cx, "shift-pageup");
    assert!(
        h.following(),
        "primary history is hidden while the program runs"
    );

    state.exit = Some(ExitState::Signal(15));
    h.fake().output(GridOutput::State(state));
    settle(h.cx);
    assert!(h.cx.debug_bounds("terminal-exit").is_some());
    assert!(h.following(), "exit leaves the last frame at the bottom");
    let first_visible = h.read(|owner, cx| {
        let view = owner.committed.as_ref().unwrap().read(cx);
        usize::from(owner.placement(view, cx).unwrap().lifted_rows)
    });
    assert!(
        h.text()
            .unwrap()
            .lines()
            .skip(first_visible)
            .any(|row| row == "final frame"),
        "the final frame is visible below the clip"
    );
    keys(h.cx, "shift-pageup");
    assert!(!h.following());
    keys(h.cx, "shift-pagedown");
    assert!(h.following());

    let assert_oldest_painted = |h: &mut Harness<'_>| {
        let painted = h.text().unwrap();
        let mut visible = painted.lines().skip(first_visible);
        assert_eq!(visible.next(), Some(crate::terminal::TRIMMED_TEXT));
        assert_eq!(visible.next(), Some("h0"));
    };
    let bar = test_support::bounds(h.cx, "terminal-scrollbar");
    h.click_at(point(bar.center().x, bar.top() + px(2.)));
    assert_oldest_painted(&mut h);
    h.wheel(-1000.);
    assert!(h.following(), "the wheel can return to the bottom");
    h.wheel(1000.);
    assert_oldest_painted(&mut h);

    h.cx.dispatch_action(actions::SelectAllInTerminal);
    settle(h.cx);
    h.cx.dispatch_action(actions::CopyTerminalSelection);
    settle(h.cx);
    let copied = h.clipboard().unwrap();
    assert!(copied.starts_with("h0\nh1\n"), "{copied:?}");
    assert!(
        copied.contains("\nh39\nscreen\n\nfinal frame"),
        "{copied:?}"
    );
    assert_eq!(h.sent(), []);
}

impl Harness<'_> {
    /// The fake's attach opens and replays a complete screen ("screen" on its first row) with `lines` history lines
    /// above it ("h0" oldest), then goes live.
    fn attach_with_history(&mut self, lines: usize) {
        self.attach_run(lines, Some(1));
    }

    /// Replay the same numbered lines independently of the run so a
    /// change in the identified run is all that can prevent a match.
    fn attach_run(&mut self, lines: usize, generation: Option<i64>) {
        let asked = self.fake().attach();
        for message in first_screen_for(
            asked.cols,
            asked.rows,
            "screen",
            generation,
            Some(history_origin(0, lines)),
        ) {
            self.fake().output(message);
        }
        self.fake().output(history(lines, asked.cols));
        self.fake().replay_complete();
        settle(self.cx);
    }

    /// Whether the shown screen follows the bottom.
    pub(in crate::terminal) fn following(&mut self) -> bool {
        self.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).is_following())
    }

    /// Scroll the shown screen by `lines` whole lines (negative into history), as the wheel, the page keys and the
    /// scrollbar all end up doing, and draw the frame after it. For tests outside this module that need the view moved
    /// under a resting pointer without going through one of those inputs' own rules.
    pub(in crate::terminal) fn scroll_view(&mut self, lines: i64) {
        let view = self.read(|owner, _| owner.committed.clone().unwrap());
        self.cx
            .update(|_, cx| view.update(cx, |view, cx| view.scroll_lines(lines, cx)));
        settle(self.cx);
        redraw(self.cx);
    }

    /// One wheel event over the middle of the grid: `notches` of an ordinary wheel, positive toward older lines.
    fn wheel(&mut self, notches: f32) {
        self.wheel_at(point(px(200.), px(200.)), notches);
    }

    /// [`Self::wheel`] with the pointer at `position`. A notch is as many lines as the platform sends for one: three on
    /// Linux, one on a Mac.
    pub(in crate::terminal) fn wheel_at(&mut self, position: Point<Pixels>, notches: f32) {
        let lines_per_notch = match THIS_PLATFORM {
            Platform::Mac => 1.,
            Platform::Linux => 3.,
        };
        self.cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Lines(point(0., notches * lines_per_notch)),
            ..Default::default()
        });
        settle(self.cx);
    }
}

/// On the ordinary screen with no mouse reporting the wheel scrolls the terminal's own history and sends the program
/// nothing; the next input the user sends (a key, committed text or a paste) brings the view back to the bottom, where
/// it lands (the old app's wheel policy and `sendUserInput`).
#[gpui::test]
fn the_wheel_scrolls_history_and_input_returns_to_the_bottom(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    assert!(h.following(), "the premise: following");
    h.wheel(1.);
    assert!(!h.following(), "a notch up scrolls back");
    assert_eq!(h.sent(), [], "the program hears nothing of it");
    assert!(
        h.text().unwrap().lines().any(|line| line.starts_with('h')),
        "history shows"
    );
    keys(h.cx, "a");
    assert!(h.following(), "typing returns to the bottom");
    assert_eq!(h.sent(), [(key("a", 65), true)]);

    // Text the platform commits and a paste are input the user sends too.
    h.wheel(1.);
    assert!(!h.following(), "the premise: scrolled back");
    keys(h.cx, "shift-a");
    assert!(h.following(), "committed text returns to the bottom");
    assert_eq!(h.sent(), [(text("A"), true)]);
    h.wheel(1.);
    assert!(!h.following(), "the premise: scrolled back");
    h.cx.write_to_clipboard(ClipboardItem::new_string("pasted".into()));
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert!(h.following(), "a paste returns to the bottom");
    assert_eq!(h.sent(), [(paste("pasted", true), true)]);
}

/// Shift+PageUp and Shift+PageDown page through the history a page less a line at a time, the old app's step, so the
/// line at the edge the user paged from stays in view as a landmark; paging down onto the live screen follows it
/// again, also with more modifiers held (Ctrl+Shift+PageUp), as in the old app. They are the terminal's own keys: the
/// program hears nothing of any of them.
#[gpui::test]
fn the_page_keys_page_through_history_and_send_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(60);
    let owner = h.owner.clone();
    h.choose(&owner);
    let rows = h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).rows.len());
    assert!(
        rows > 1 && 2 * (rows - 1) < 60,
        "the premise: two pages fit in the history ({rows} rows)"
    );
    keys(h.cx, "shift-pageup");
    assert!(!h.following());
    assert_eq!(
        h.text().unwrap().lines().next(),
        Some(format!("h{}", 60 - (rows - 1)).as_str()),
        "a page less a line back"
    );
    keys(h.cx, "shift-pageup");
    assert_eq!(
        h.text().unwrap().lines().next(),
        Some(format!("h{}", 60 - 2 * (rows - 1)).as_str())
    );
    keys(h.cx, "shift-pagedown");
    assert!(!h.following());
    assert_eq!(
        h.text().unwrap().lines().next(),
        Some(format!("h{}", 60 - (rows - 1)).as_str()),
        "a page less a line forward"
    );
    keys(h.cx, "shift-pagedown");
    assert!(h.following(), "paging down onto the screen follows it");
    // With more modifiers held the keys page all the same, as in the old app; the keymap binds only the plain
    // chords, so these reach the terminal's own key handling.
    keys(h.cx, "ctrl-shift-pageup");
    assert_eq!(
        h.text().unwrap().lines().next(),
        Some(format!("h{}", 60 - (rows - 1)).as_str()),
        "Ctrl+Shift+PageUp pages too"
    );
    keys(h.cx, "ctrl-shift-pagedown");
    assert!(h.following());
    assert_eq!(h.sent(), [], "the program hears nothing of the page keys");

    // The exit line costs a text row. A page leaves the previous first painted row visible at the other edge.
    let mut state = h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).state.unwrap());
    state.exit = Some(ExitState::Code(0));
    h.fake().output(GridOutput::State(state));
    settle(h.cx);
    let lift = h.read(|owner, cx| owner.shown_lift(cx));
    assert!(lift.is_some_and(|lift| lift > 0.));
    keys(h.cx, "shift-pageup");
    assert_eq!(h.text().unwrap().lines().next(), Some("h41"));
    keys(h.cx, "shift-pagedown");
    assert!(h.following());
    let height = h.read(|owner, cx| owner.cell(cx).unwrap().height);
    // Leave one cell and the exit line in view while the fake retains the original committed grid.
    h.size.set((PANE.0, 2.5 * height + 2. * PANE_PADDING));
    redraw(h.cx);
    let lines = |h: &mut Harness| {
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).scroll_position())
    };
    assert_eq!(lines(&mut h).visible, 1);
    let before = lines(&mut h).top;
    keys(h.cx, "shift-pageup");
    assert_eq!(lines(&mut h).top, before - 1);
}

/// On a live alternate screen the program owns the wheel. The supervisor turns each message into arrow keys
/// when reporting is off. It carries the cell under the pointer, and the view keeps primary history hidden.
#[gpui::test]
fn the_wheel_goes_to_the_program_on_the_alternate_screen(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    let alternate: GridOutput =
        serde_json::from_value(serde_json::json!({"t":"state","mouse":"off","focus":false,
        "alt_screen":true,"default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}))
        .unwrap();
    h.fake().output(alternate);
    settle(h.cx);
    h.wheel(1.);
    h.wheel(-1.);
    let sent = h.sent();
    assert_eq!(sent.len(), 2, "one message per event: {sent:?}");
    let under = h
        .read(|owner, cx| owner.cell_at(point(px(200.), px(200.)), cx))
        .unwrap();
    for ((input, delivered), button) in sent.iter().zip([0, 1]) {
        assert!(delivered);
        assert!(
            matches!(input, GridInput::Mouse { kind: MouseEventKind::Wheel, button: b, x, y, .. }
                if *b == button && (*x, *y) == under),
            "{input:?}, pointer over {under:?}"
        );
    }
    assert!(h.following());
}

/// Pointer coordinates follow the drawn row even when the exit line has lifted the screen. The grid's top then
/// shows a row below row zero, and a point exactly on a cell boundary still belongs to the cell before it.
#[gpui::test]
fn the_pointer_names_the_cell_drawn_under_it_on_a_lifted_screen(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("running");
    let exited: GridOutput = serde_json::from_value(serde_json::json!({"t":"state","mouse":"off","focus":false,
        "alt_screen":false,"default_fg":null,"default_bg":null,"history_trimmed":false,"exit":{"signal":15}}))
    .unwrap();
    h.fake().output(exited);
    settle(h.cx);
    let (origin, width, placement) = h.read(|owner, cx| {
        let view = owner.committed.as_ref().unwrap().read(cx);
        (
            owner.grid_origin.unwrap(),
            owner.cell(cx).unwrap().width,
            owner.placement(view, cx).unwrap(),
        )
    });
    let lifted = (placement.lift / placement.cell_height).round() as u16;
    assert!(lifted > 0, "the premise: the exit line lifts the screen");
    let at = |h: &mut Harness, x: f32, y: f32| {
        h.read(|owner, cx| owner.cell_at(origin + point(px(x), px(y)), cx))
    };
    assert_eq!(
        at(&mut h, width * 2.5, placement.cell_height * 0.5),
        Some((2, lifted))
    );
    assert_eq!(
        at(&mut h, width * 3., placement.cell_height),
        Some((2, lifted)),
        "a boundary belongs to the cell before it"
    );
}

// ---- The scrollbar ---------------------------------------------------------------------------------------------------

/// Whether the terminal's scrollbar is shown now (the owner's rule; the component draws it only with history).
fn scrollbar_shown(h: &mut Harness) -> bool {
    h.read(|owner, _| owner.scrollbar_shown())
}

/// The scrollbar shows while the pointer is over the terminal and for 800 milliseconds after the last scroll or after
/// the pointer leaves, as the old app's did; a later scroll restarts that time. Shown for good it would cover the
/// rightmost column's edge all the time; hidden at once it would vanish under a user still reading where it was.
#[gpui::test]
fn the_scrollbar_shows_on_hover_and_for_a_moment_after_a_scroll(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    // The premise: the pointer is nowhere near the terminal, and nothing has scrolled.
    h.cx.simulate_mouse_move(point(px(-10.), px(-10.)), None, Modifiers::none());
    advance(h.cx, Duration::from_secs(1));
    assert!(!scrollbar_shown(&mut h), "the premise: hidden");

    // Scrolled by the keyboard, so the pointer stays away (a wheel event puts it over the terminal).
    keys(h.cx, "shift-pageup");
    assert!(scrollbar_shown(&mut h), "a scroll shows it");
    advance(h.cx, Duration::from_millis(500));
    keys(h.cx, "shift-pageup");
    advance(h.cx, Duration::from_millis(500));
    assert!(scrollbar_shown(&mut h), "a later scroll restarts the time");
    advance(h.cx, Duration::from_millis(400));
    assert!(
        !scrollbar_shown(&mut h),
        "800 ms after the last scroll it hides"
    );

    // Over the grid, where the wheel helper points too.
    h.cx.simulate_mouse_move(point(px(200.), px(200.)), None, Modifiers::none());
    advance(h.cx, Duration::from_secs(2));
    assert!(
        scrollbar_shown(&mut h),
        "shown while the pointer is over the terminal"
    );
    // Typing does not count as the pointer leaving: the old app kept the bar while the pointer stayed.
    keys(h.cx, "a");
    advance(h.cx, Duration::from_secs(1));
    assert!(
        scrollbar_shown(&mut h),
        "typing with the pointer over the terminal keeps it"
    );
    h.cx.simulate_mouse_move(point(px(-10.), px(-10.)), None, Modifiers::none());
    assert!(
        scrollbar_shown(&mut h),
        "still shown just after the pointer leaves"
    );
    advance(h.cx, Duration::from_millis(900));
    assert!(!scrollbar_shown(&mut h));
}

/// A press at the top of the terminal's scrollbar takes the view to the oldest line, a drag to its bottom brings it
/// back to the live screen, and the program hears nothing of either: the bar is the terminal's own, as in the old
/// app. That holds under mouse reporting too, where every other press in the terminal is the program's: a bar whose
/// press also went out as a report would click whatever the program draws under its right edge.
///
/// Spec: with 40 history lines, a press at the bar's top shows `h0` as the first line and a drag past its bottom
/// follows the live screen again, first with mouse reporting off and then with the program's drag reporting on, and
/// the program is sent nothing either time.
#[gpui::test]
fn the_terminals_scrollbar_moves_the_view_and_sends_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    let bar = test_support::bounds(h.cx, "terminal-scrollbar");
    let top = point(bar.center().x, bar.top() + px(2.));
    let bottom = point(bar.center().x, bar.bottom() + px(50.));
    for reporting in ["off", "drag"] {
        h.fake().output(mouse_mode(reporting));
        settle(h.cx);
        h.cx.simulate_mouse_down(top, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert!(
            h.text().unwrap().starts_with("h0\n"),
            "a press at the top shows the oldest line (reporting {reporting})"
        );
        h.cx.simulate_mouse_move(bottom, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_up(bottom, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert!(
            h.following(),
            "dragged past the bottom, the view follows the screen (reporting {reporting})"
        );
        assert_eq!(
            h.sent(),
            [],
            "the program hears nothing of the bar (reporting {reporting})"
        );
    }
}

// ---- Selection -----------------------------------------------------------------------------------------------------

impl Harness<'_> {
    /// The window point a little inside the left edge of screen cell (`col`, `row`), vertically centred: a press there
    /// lands on the boundary before the cell, a drag's end there selects up to that boundary.
    pub(in crate::terminal) fn at_cell(&mut self, col: u16, row: u16) -> Point<Pixels> {
        self.read(|owner, cx| {
            let view = owner.committed.as_ref().unwrap().read(cx);
            let placement = owner.placement(view, cx).unwrap();
            let width = owner.cell(cx).unwrap().width;
            owner.grid_origin.unwrap()
                + point(
                    px(f32::from(col) * width + 1. - placement.pan),
                    px((f32::from(row) + 0.5) * placement.cell_height - placement.lift),
                )
        })
    }

    /// Drag with the primary button from `from` to `to`, with `modifiers` held, and release there.
    pub(in crate::terminal) fn drag(
        &mut self,
        from: Point<Pixels>,
        to: Point<Pixels>,
        modifiers: Modifiers,
    ) {
        self.cx
            .simulate_mouse_down(from, MouseButton::Left, modifiers);
        settle(self.cx);
        self.cx
            .simulate_mouse_move(to, MouseButton::Left, modifiers);
        settle(self.cx);
        self.cx.simulate_mouse_up(to, MouseButton::Left, modifiers);
        settle(self.cx);
    }

    /// The clipboard's text, if it holds text.
    pub(in crate::terminal) fn clipboard(&mut self) -> Option<String> {
        self.cx.read_from_clipboard().and_then(|item| item.text())
    }

    /// Put `text` on the clipboard, as another program would.
    fn set_clipboard(&mut self, text: &str) {
        self.cx
            .write_to_clipboard(ClipboardItem::new_string(text.into()));
    }

    /// The shown screen's local selection, if any.
    pub(in crate::terminal) fn selection(&mut self) -> Option<Selection> {
        self.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selection())
    }
}

/// A state message turning the program's mouse reporting `mode` on (or `"off"`).
pub(in crate::terminal) fn mouse_mode(mode: &str) -> GridOutput {
    serde_json::from_value(
        serde_json::json!({"t":"state","mouse":mode,"focus":false,"alt_screen":false,
        "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}),
    )
    .unwrap()
}

/// This platform's modifier that forces a local selection over mouse reporting: Option on a Mac, Shift elsewhere
/// (R-D132T).
fn forcing() -> Modifiers {
    match THIS_PLATFORM {
        Platform::Mac => Modifiers::alt(),
        Platform::Linux => Modifiers::shift(),
    }
}

/// With no mouse reporting a plain drag selects and copies, and every completed selection copies again, even the same
/// text, because something else may have replaced the clipboard meanwhile (R-D132T, R-TASG4). A plain
/// click selects nothing and leaves the clipboard to whoever filled it. Input sent to the program clears the
/// selection. None of it reaches the program.
#[gpui::test]
fn a_drag_selects_and_copies_and_a_click_does_not(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.set_clipboard("someone else's");
    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.drag(from, to, Modifiers::none());
    assert_eq!(h.clipboard().as_deref(), Some("hello"));

    h.set_clipboard("someone else's");
    h.drag(from, to, Modifiers::none());
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hello"),
        "the same selection copies again"
    );

    h.set_clipboard("someone else's");
    let middle = h.at_cell(2, 0);
    h.cx.simulate_click(middle, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("someone else's"),
        "a click copies nothing"
    );
    assert_eq!(h.sent(), [], "the program hears nothing of selecting");

    h.drag(from, to, Modifiers::none());
    assert!(
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selection())
            .is_some()
    );
    keys(h.cx, "a");
    assert_eq!(
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selection()),
        None,
        "typing clears the selection"
    );
}

/// A press, its moves and its release can all arrive before the app draws another frame (a fast drag; the test bridge
/// sends a whole drag at once). The drag must still follow the pointer and copy at the release: listeners that only
/// came into being in a frame drawn after the press missed all of it, and selected nothing.
#[gpui::test]
fn a_drag_delivered_between_frames_still_selects(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let owner = h.owner.clone();
    h.choose(&owner);
    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.cx.update(|window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: from,
                modifiers: Modifiers::none(),
                button: MouseButton::Left,
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: to,
                modifiers: Modifiers::none(),
                pressed_button: Some(MouseButton::Left),
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: to,
                modifiers: Modifiers::none(),
                button: MouseButton::Left,
                click_count: 1,
            }),
            cx,
        );
    });
    settle(h.cx);
    assert_eq!(h.clipboard().as_deref(), Some("hello"));
}

/// A drag ends when what it selects stops existing under it: the alternate screen switching mid-drag (a full-screen
/// program starting) clears the selection, and the drag must not rebuild one from its old anchor, which named the
/// primary screen's text, nor copy anything at the release. A reconnect that replaces the view ends the drag too.
#[gpui::test]
fn a_drag_ends_when_its_selection_is_reset_or_its_view_replaced(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.set_clipboard("someone else's");
    let selection = |h: &mut Harness| {
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selection())
    };
    let (from, to, further) = (h.at_cell(0, 0), h.at_cell(5, 0), h.at_cell(8, 0));
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(
        selection(&mut h).is_some(),
        "the premise: the drag selected"
    );
    let alternate: GridOutput =
        serde_json::from_value(serde_json::json!({"t":"state","mouse":"off","focus":false,
        "alt_screen":true,"default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}))
        .unwrap();
    h.fake().output(alternate);
    settle(h.cx);
    assert!(
        selection(&mut h).is_none(),
        "the premise: the switch cleared it"
    );
    h.cx.simulate_mouse_move(further, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(further, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        selection(&mut h),
        None,
        "no selection rebuilt from the old anchor"
    );
    assert_eq!(
        h.clipboard().as_deref(),
        Some("someone else's"),
        "and nothing copied"
    );

    // A reconnect mid-drag: the old drag does not reach the new view. Everything on the new view is selected first
    // (through the view, not the Select all action, which ends a drag itself), so a drag still alive would visibly
    // replace that selection at its next move.
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(
        selection(&mut h).is_some(),
        "the premise: a second drag is under way"
    );
    h.fake().drop_link();
    let asked = h.fake().attach();
    for message in screen(
        asked.cols,
        asked.rows,
        "again and again",
        serde_json::Value::Null,
    ) {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert!(
        h.read(|owner, _| owner.is_live()),
        "the premise: live on the new attachment"
    );
    assert_eq!(
        selection(&mut h),
        None,
        "the premise: the new view starts with nothing selected"
    );
    let owner = h.owner.clone();
    h.cx.update(|_, cx| {
        let view = owner.read(cx).committed.clone().unwrap();
        view.update(cx, |view, cx| view.select_all(cx));
    });
    let all = selection(&mut h);
    assert!(
        all.is_some(),
        "the premise: everything on the new view is selected"
    );
    h.cx.simulate_mouse_move(further, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(further, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        selection(&mut h),
        all,
        "the old drag did not reach the new view"
    );
    assert_eq!(
        h.clipboard().as_deref(),
        Some("someone else's"),
        "and copied nothing"
    );
}

/// An arrow key as the cursor move sends it: an ordinary key message the supervisor encodes in the program's
/// cursor-key mode.
fn arrow(name: &str, kc: u32) -> GridInput {
    GridInput::Key {
        key: name.into(),
        code: name.into(),
        kc,
        mods: 0,
        mac: THIS_PLATFORM == Platform::Mac,
    }
}

/// A quick Alt-click (Option on a Mac) moves the program's cursor to the clicked cell by typing arrow keys, as the old
/// app did, so a shell's line editor puts the cursor where the user clicked: to the release's cell, with Alt read at the
/// release, and still when the press selected one character. It must not fire for a slow Alt-press or an Alt-drag that
/// selected more than a character (a view scrolled back is the next test).
#[gpui::test]
fn a_quick_alt_click_moves_the_programs_cursor(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let owner = h.owner.clone();
    h.choose(&owner);
    let cursor = h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).cursor);
    assert_eq!(
        cursor.map(|cursor| (cursor.x, cursor.y)),
        Some((0, 0)),
        "the premise: the cursor is at the first cell"
    );
    let right = |n| vec![(arrow("ArrowRight", 39), true); n];
    let at = h.at_cell(3, 0);
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::alt());
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::alt());
    settle(h.cx);
    assert_eq!(h.sent(), right(3), "three cells right");

    // The cell is the release's, and Alt counts at the release: a press without it, a nudge of one cell (selecting
    // one character, which still counts as a click) and a release with Alt moves to where the button came up.
    let (two, three) = (h.at_cell(2, 0), h.at_cell(3, 0));
    h.cx.simulate_mouse_down(two, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(three, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(three, MouseButton::Left, Modifiers::alt());
    settle(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("l"),
        "the premise: one character selected"
    );
    assert_eq!(h.sent(), right(3));

    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::alt());
    settle(h.cx);
    advance(h.cx, Duration::from_millis(600));
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::alt());
    settle(h.cx);
    assert_eq!(h.sent(), [], "a slow Alt-press is not a click");

    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.drag(from, to, Modifiers::alt());
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hello"),
        "the premise: the drag selected text"
    );
    assert_eq!(h.sent(), [], "an Alt-drag that selected text moves nothing");
}

/// Scrolled back, the clicked cell is a history line, not the program's screen, so an Alt-click there moves nothing.
#[gpui::test]
fn an_alt_click_in_the_history_moves_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.wheel(1.);
    assert!(!h.following(), "the premise: scrolled back");
    let at = h.at_cell(2, 0);
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::alt());
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::alt());
    settle(h.cx);
    assert_eq!(h.sent(), []);
}

/// A double click selects the word and a triple click the line, and the release copies them, as in the old app.
#[gpui::test]
fn a_double_click_copies_the_word_and_a_triple_click_the_line(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let owner = h.owner.clone();
    h.choose(&owner);
    let at = h.at_cell(8, 0);
    for (count, expected) in [(2, "world"), (3, "hello world")] {
        h.cx.simulate_event(MouseDownEvent {
            position: at,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count: count,
            first_mouse: false,
        });
        h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.clipboard().as_deref(), Some(expected), "{count} clicks");
    }
}

/// The exit message has no terminal text to copy. Alt release on the actual final row still leaves a local selection.
#[gpui::test]
fn exit_line_clicks_leave_the_final_screen_selection_local(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let last = FITTED.1 - 1;
    h.attach_rows(
        serde_json::json!([[last,{"w":false,"r":[[0,5,"hello",[0,-1,-1]]]}]]),
        serde_json::json!([]),
    );
    h.choose(&h.owner.clone());
    let mut state = h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).state.unwrap());
    state.exit = Some(ExitState::Code(0));
    h.fake().output(GridOutput::State(state));
    settle(h.cx);
    let (from, to) = (h.at_cell(2, last), h.at_cell(3, last));
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::alt());
    settle(h.cx);
    assert_eq!(h.clipboard().as_deref(), Some("l"));
    let selected = h.selection();
    assert!(
        selected.is_some(),
        "the one-cell selection stays highlighted"
    );
    let exit = h.cx.debug_bounds("terminal-exit").unwrap();
    let at = point(from.x, exit.center().y);
    for count in [2, 3] {
        h.cx.simulate_event(MouseDownEvent {
            position: at,
            click_count: count,
            ..MouseDownEvent::default()
        });
        h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.selection(), selected);
        assert_eq!(h.clipboard().as_deref(), Some("l"));
    }
    assert_eq!(h.sent(), []);
}

/// Shift-click extends the selection to where it lands, from the selection's start, and copies the result; a word drag
/// (a double click held and dragged) grows by whole words and keeps the word it started on; a drag whose release the
/// window never saw (the button let go outside it) ends at the next move with the button up, and copies then. These
/// are the old app's gestures; each, lost, would leave the user selecting something other than what they pointed at.
#[gpui::test]
fn shift_click_extends_a_word_drag_grows_and_a_lost_release_ends(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world again");
    let owner = h.owner.clone();
    h.choose(&owner);
    let (start, three) = (h.at_cell(0, 0), h.at_cell(3, 0));
    h.drag(start, three, Modifiers::none());
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hel"),
        "the premise: a selection to extend"
    );
    let eight = h.at_cell(8, 0);
    h.cx.simulate_mouse_down(eight, MouseButton::Left, Modifiers::shift());
    h.cx.simulate_mouse_up(eight, MouseButton::Left, Modifiers::shift());
    settle(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hello wo"),
        "Shift-click extends from the start"
    );

    let (in_hello, in_world) = (h.at_cell(1, 0), h.at_cell(8, 0));
    h.cx.simulate_event(MouseDownEvent {
        position: in_hello,
        modifiers: Modifiers::none(),
        button: MouseButton::Left,
        click_count: 2,
        first_mouse: false,
    });
    h.cx.simulate_mouse_move(in_world, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(in_world, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hello world"),
        "whole words, from the first"
    );

    h.set_clipboard("someone else's");
    h.cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(three, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    let away = h.at_cell(10, 0);
    h.cx.simulate_mouse_move(away, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hel"),
        "a move with the button up ends the drag and copies"
    );
    let end = h.at_cell(15, 0);
    h.cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selected_text()),
        Some("hel".into()),
        "a later move with the button held drags nothing"
    );
}

/// Off a Mac, Alt-drag selects a rectangle: the same columns on every row, each row copied apart (the old app's column
/// selection). On a Mac Option is the forcing modifier instead, so the same drag there selects ordinary text.
#[gpui::test]
fn alt_drag_selects_a_rectangle_off_a_mac(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.wheel(10.);
    let text = h.text().unwrap();
    let rows: Vec<&str> = text.lines().take(3).collect();
    assert!(
        rows.iter()
            .all(|row| row.len() >= 3 && row.starts_with('h')),
        "the premise: three history rows on top: {rows:?}"
    );
    let (from, to) = (h.at_cell(1, 0), h.at_cell(2, 2));
    h.drag(from, to, Modifiers::alt());
    let expected = match THIS_PLATFORM {
        Platform::Linux => rows
            .iter()
            .map(|row| &row[1..2])
            .collect::<Vec<_>>()
            .join("\n"),
        // On a Mac it is an ordinary selection from the press's boundary to the release's.
        Platform::Mac => format!("{}\n{}\n{}", &rows[0][1..], rows[1], &rows[2][..2]),
    };
    assert_eq!(h.clipboard(), Some(expected));
}

/// Under mouse reporting a plain drag is the program's and selects nothing here, and neither does a drag with the
/// other platform's modifier; the forcing modifier (Option on a Mac, Shift elsewhere) wins a local selection back,
/// and it copies (R-D132T).
#[gpui::test]
fn under_mouse_reporting_only_the_forcing_modifier_selects(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world");
    h.fake().output(mouse_mode("drag"));
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.set_clipboard("someone else's");
    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.drag(from, to, Modifiers::none());
    assert_eq!(
        h.clipboard().as_deref(),
        Some("someone else's"),
        "a plain drag is the program's"
    );
    assert_eq!(
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selection()),
        None,
        "nor does it select"
    );
    let (forcing, other) = match THIS_PLATFORM {
        Platform::Mac => (Modifiers::alt(), Modifiers::shift()),
        Platform::Linux => (Modifiers::shift(), Modifiers::alt()),
    };
    h.drag(from, to, other);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("someone else's"),
        "the other platform's modifier forces nothing here"
    );
    h.drag(from, to, forcing);
    assert_eq!(h.clipboard().as_deref(), Some("hello"));
}

/// A retained exit frame can still say it reports mouse motion. A plain drag must copy locally, and a subsequent
/// bare pointer move must keep both the selection and the position the user scrolled to.
#[gpui::test]
fn a_plain_drag_and_pointer_motion_stay_local_after_exit(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    let mut state = h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).state.unwrap());
    state.mouse = MouseMode::Motion;
    state.exit = Some(ExitState::Code(0));
    h.fake().output(GridOutput::State(state));
    settle(h.cx);
    assert!(h.cx.debug_bounds("terminal-exit").is_some());
    h.wheel(1000.);
    assert!(!h.following());
    let first = h.read(|owner, cx| {
        let view = owner.committed.as_ref().unwrap().read(cx);
        owner.placement(view, cx).unwrap().lifted_rows
    });
    let (from, to) = (h.at_cell(0, first), h.at_cell(2, first));
    h.drag(from, to, Modifiers::none());
    assert_eq!(h.clipboard().as_deref(), Some("h0"));
    let selected = h.selection().expect("the drag made a local selection");
    let before = h.text();
    let pointer = h.at_cell(8, first + 1);
    h.cx.simulate_mouse_move(pointer, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.selection(), Some(selected));
    assert_eq!(h.text(), before);
    assert!(!h.following());
    assert_eq!(h.sent(), []);
}

/// A stalled viewer keeps a non-live snapshot (decided by the migration's orchestrator on 2026-11-15), and a snapshot
/// the user cannot copy from is only a picture: reading back what the agent printed before the stall is the point of
/// keeping it. Nothing may reach the program from it, though: input goes out only while the terminal is live (the
/// module docs, "Input"). The old app's "a frozen grid sends nothing but still selects and copies", and the selection
/// half of grid-attach's "a takeover keeps it as a usable snapshot".
///
/// Specified: on a screen whose program asked for click reporting, after a detach as stalled (the status line
/// offering Reconnect), a key and a plain click send nothing, a drag with the forcing modifier selects and copies the
/// text it covers, and the snapshot and its Reconnect stay.
#[gpui::test]
fn a_stalled_snapshot_still_selects_and_copies_and_sends_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    // The text sits on row 10, below the rows the status line's band lifts out of view once detached.
    let asked = h.fake().attach();
    let mut replay = screen(asked.cols, asked.rows, "x", serde_json::Value::Null);
    replay[2] = serde_json::from_value(serde_json::json!({"t":"rows",
        "rows":[[10,{"w":false,"r":[[0,11,"hello world",[0,-1,-1]]]}]]}))
    .unwrap();
    replay.push(mouse_mode("click"));
    for message in replay {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    assert!(!h.read(|owner, _| owner.is_live()), "the premise: detached");
    assert!(
        h.status().is_some_and(|line| line.offers_reconnect),
        "the premise: the snapshot offers Reconnect"
    );
    assert!(h.focused(&owner), "the premise: the terminal kept focus");

    keys(h.cx, "a");
    let (from, to) = (h.at_cell(0, 10), h.at_cell(5, 10));
    h.cx.simulate_click(from, Modifiers::none());
    settle(h.cx);
    h.set_clipboard("someone else's");
    h.drag(from, to, forcing());
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hello"),
        "the forcing modifier selects and copies"
    );
    assert_eq!(h.sent(), [], "neither the key nor the click reached anyone");
    assert!(h.status().is_some_and(|line| line.offers_reconnect));
    assert!(h.text().unwrap().contains("hello world"));
}

/// A program that takes the wheel must not keep it once the terminal has lost its connection. No program hears the
/// wheel then, and the user could not read back through the output that the kept screen still holds (R-VW7J4, R-QT6HH).
///
/// Specified: with history above the screen and mouse reporting on, a notch goes to the program while the terminal is
/// live. After it is detached, a notch up scrolls into the history, one down returns to the bottom, and neither sends
/// anything.
#[gpui::test]
fn the_wheel_scrolls_a_disconnected_terminal_whose_program_took_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    h.wheel(1.);
    assert_eq!(h.sent().len(), 1, "the premise: the program has the wheel");
    assert!(h.following(), "the premise: it did not scroll the history");

    h.fake()
        .detach(Some(DetachCode::Stalled), DETACH_REASON_STALLED);
    settle(h.cx);
    assert!(!h.read(|owner, _| owner.is_live()), "the premise: detached");
    h.wheel(1.);
    assert!(!h.following(), "a notch up scrolls back");
    assert!(
        h.text().unwrap().lines().any(|line| line.starts_with('h')),
        "history shows"
    );
    h.wheel(-1.);
    assert!(h.following(), "a notch down returns to the bottom");
    assert_eq!(h.sent(), [], "nobody was sent any of it");
}

/// Hold a selection above the screen with the first scroll still pending.
/// This leaves a timer that can move the view after its anchor is gone.
fn pending_drag(cx: &mut TestAppContext) -> Harness<'_> {
    let mut h = harness(cx);
    h.attach_with_history(60);
    let owner = h.owner.clone();
    h.choose(&owner);
    let from = h.at_cell(3, 0);
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    let above = from - point(px(0.), px(100.));
    h.cx.simulate_mouse_move(above, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(h.read(|owner, _| owner.select.as_ref().unwrap().scroll_tick.is_some()));
    assert!(h.following());
    h
}

/// Typing ends the drag before the next tick, even if the program
/// never echoes the key or sends output that could cancel the timer.
#[gpui::test]
fn typing_stops_drag_scrolling_before_the_next_step(cx: &mut TestAppContext) {
    let mut h = pending_drag(cx);
    let owner = h.owner.clone();
    assert!(h.focused(&owner));
    h.sent();
    keys(h.cx, "a");
    assert_eq!(h.sent(), [(key("a", 65), true)]);
    advance(h.cx, DRAG_SCROLL_INTERVAL);
    assert!(h.following());
    assert!(h.read(|owner, _| owner.select.is_none()));
}

/// A reset invalidates the drag's anchor. Even the first scheduled step
/// must leave the replacement history alone while the button stays down.
#[gpui::test]
fn a_history_reset_stops_drag_scrolling_before_the_next_step(cx: &mut TestAppContext) {
    let mut h = pending_drag(cx);
    h.fake().output(resend(0, 60));
    h.fake().output(history(60, FITTED.0));
    settle(h.cx);
    assert!(h.following());
    advance(h.cx, DRAG_SCROLL_INTERVAL);
    assert!(h.following());
    assert!(h.read(|owner, _| owner.select.is_none()));
}

/// A drag held above the screen scrolls back through the history while it stays there, extending the selection with
/// it, at the old app's speed: 50 pixels or more past the edge moves 15 lines a step, a step every 50 milliseconds
/// (20 a second). Releasing stops it, and what was selected, history included, is copied.
#[gpui::test]
fn a_drag_held_past_the_top_scrolls_and_selects_history(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(60);
    let owner = h.owner.clone();
    h.choose(&owner);
    let top_line = |h: &mut Harness| {
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).line_at_row(0))
            .unwrap()
    };
    let start = top_line(&mut h);
    let from = h.at_cell(3, 0);
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    let above = from - point(px(0.), px(100.));
    h.cx.simulate_mouse_move(above, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        top_line(&mut h),
        start,
        "the premise: nothing has scrolled before the first step"
    );
    advance(h.cx, Duration::from_millis(50));
    assert_eq!(top_line(&mut h), start - 15, "one step of 15 lines");
    advance(h.cx, Duration::from_millis(50));
    assert_eq!(top_line(&mut h), start - 30, "and another while held");
    h.cx.simulate_mouse_move(from, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    advance(h.cx, Duration::from_millis(200));
    assert_eq!(
        top_line(&mut h),
        start - 30,
        "back over the screen, the scrolling stops"
    );
    h.cx.simulate_mouse_move(above, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    advance(h.cx, Duration::from_millis(50));
    assert_eq!(
        top_line(&mut h),
        start - 45,
        "and starts again past the edge"
    );
    h.cx.simulate_mouse_up(above, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    advance(h.cx, Duration::from_millis(200));
    assert_eq!(top_line(&mut h), start - 45, "the release stops it");
    let copied = h.clipboard().unwrap();
    // From the top row's column 3 (the end of a history line `hNN`) down to where the press was.
    assert!(
        copied.contains("\nh31\nh32\n"),
        "history is selected: {copied:?}"
    );
}

/// A completed selection copies once already. After another app replaces
/// the clipboard, the Linux chord must copy it again without sending a
/// control character to the program, even when there is nothing to copy.
#[cfg(target_os = "linux")]
#[gpui::test]
fn linux_copy_stays_local_with_or_without_a_selection(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.set_clipboard("other");
    keys(h.cx, "ctrl-shift-c");
    assert_eq!(h.clipboard().as_deref(), Some("other"));
    assert_eq!(h.sent(), []);

    h.cx.dispatch_action(actions::SelectAllInTerminal);
    settle(h.cx);
    h.set_clipboard("replaced");
    keys(h.cx, "ctrl-shift-c");
    assert_eq!(h.clipboard().as_deref().map(first_line), Some("screen"));
    assert_eq!(h.sent(), []);
}

/// Select all and Copy, the terminal's own commands (Cmd+A and Cmd+C on a Mac), select everything the terminal can
/// show and copy it; Copy with nothing selected leaves the clipboard alone. Selecting all does not copy by itself.
#[gpui::test]
fn select_all_and_copy_copy_the_whole_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(5);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.set_clipboard("someone else's");
    h.cx.dispatch_action(actions::CopyTerminalSelection);
    settle(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("someone else's"),
        "nothing selected, nothing copied"
    );
    h.cx.dispatch_action(actions::SelectAllInTerminal);
    settle(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("someone else's"),
        "selecting is not copying"
    );
    h.cx.dispatch_action(actions::CopyTerminalSelection);
    settle(h.cx);
    let copied = h.clipboard().unwrap();
    assert!(
        copied.starts_with("h0\nh1\nh2\nh3\nh4\nscreen"),
        "{copied:?}"
    );
}

/// The Mac Edit menu is how a mouse user copies from and pastes into a session, and macOS enables an item only while
/// something on the focused element's path handles its action. The menu's Copy, Paste and Select All dispatch the
/// terminal's own actions so that a focused terminal answers them as it answers Cmd+C, Cmd+V and Cmd+A; before that
/// they were a text field's actions, so Paste and Select All were disabled over a terminal and Copy was enabled but did
/// nothing (GPUI Kit's window root took it). Undo, Redo and Cut have nothing to act on in a terminal (the old app's did
/// nothing useful there either), so they must stay disabled rather than look usable.
///
/// Spec: with a live terminal focused, the menu's Copy, Paste, Paste via File Upload and Select All are enabled and its
/// Undo, Redo and Cut are not; the menu's Select All and then Copy put everything the terminal shows, history included,
/// on the clipboard; the menu's Paste sends the clipboard's text to the program as one paste.
#[gpui::test]
fn the_edit_menus_copy_paste_and_select_all_reach_a_focused_terminal(cx: &mut TestAppContext) {
    use crate::components::EditCommand;
    let mut h = harness(cx);
    h.attach_with_history(5);
    let owner = h.owner.clone();
    h.choose(&owner);
    let enabled = [
        (EditCommand::Undo, false),
        (EditCommand::Redo, false),
        (EditCommand::Cut, false),
        (EditCommand::Copy, true),
        (EditCommand::Paste, true),
        (EditCommand::SelectAll, true),
    ];
    for (command, expected) in enabled {
        // The app's question, as macOS asks it before showing the menu: the focused path's handlers and app-wide ones.
        let on =
            h.cx.cx
                .update(|cx| cx.is_action_available(command.action().as_ref()));
        assert_eq!(on, expected, "{command:?} with a live terminal focused");
    }
    assert!(
        h.cx.cx
            .update(|cx| cx.is_action_available(&actions::PasteViaFileUpload)),
        "Paste via File Upload is enabled with a live terminal focused"
    );
    let from_menu = |h: &mut Harness, command: EditCommand| {
        h.cx.update(|window, cx| window.dispatch_action(command.action(), cx));
        settle(h.cx);
    };
    h.set_clipboard("someone else's");
    from_menu(&mut h, EditCommand::SelectAll);
    from_menu(&mut h, EditCommand::Copy);
    let copied = h.clipboard().unwrap();
    assert!(
        copied.starts_with("h0\nh1\nh2\nh3\nh4\nscreen"),
        "Select All and Copy copied the whole terminal: {copied:?}"
    );
    h.set_clipboard("pasted");
    from_menu(&mut h, EditCommand::Paste);
    assert_eq!(
        h.sent(),
        [(paste("pasted", true), true)],
        "Paste sent the clipboard's text as one paste"
    );
}

// ---- Links ---------------------------------------------------------------------------------------------------------

/// A screen whose first row prints a web address at columns 3 to 23 and another from column 29.
const LINKED: &str = "go https://example.com/x and https://example.com/y";
const LINKED_URL: &str = "https://example.com/x";
const OTHER_URL: &str = "https://example.com/y";

impl Harness<'_> {
    /// Set the Terminal settings' link choice (`intercept`, `both` or `program`) as the helm pushes it.
    pub(in crate::terminal) fn link_click(&mut self, mode: &str) {
        self.helm
            .push(farhelm_proto::ui_channel::CollectionChanges {
                collection: farhelm_proto::ui_channel::Collection::Preferences,
                meta: test_support::meta(&[farhelm_proto::ui_channel::PREFERENCES_KEY]),
                upsert: vec![farhelm_proto::ui_channel::KeyedEntry {
                    key: farhelm_proto::ui_channel::PREFERENCES_KEY.into(),
                    value: serde_json::json!({ "terminal_link_click": mode }),
                }],
                remove: Vec::new(),
            });
        settle(self.cx);
    }

    /// The link the view says the pointer rests on, by its address.
    fn hovered(&mut self) -> Option<String> {
        self.read(|owner, cx| {
            owner
                .committed
                .as_ref()
                .unwrap()
                .read(cx)
                .hovered_link()
                .map(|link| link.uri.clone())
        })
    }

    /// A click at `at`, the pointer having come to rest there first, as a real pointer does, long enough for what the
    /// hover drew to reach the screen.
    pub(in crate::terminal) fn click_at(&mut self, at: Point<Pixels>) {
        self.cx.simulate_mouse_move(at, None, Modifiers::none());
        test_support::show_next_frame(self.cx);
        self.cx
            .simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        self.cx
            .simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(self.cx);
    }
}

/// A web address printed in the terminal is a link: resting the pointer on it hovers it (the view underlines it and
/// the pointing hand shows) and moving off leaves it; a click opens it in the browser with no prompt (R-MMYJW,
/// R-Y6G4A). Small jitter between press and release still counts as a click; a drag never opens anything.
#[gpui::test]
fn a_printed_web_address_hovers_and_opens_on_a_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing(LINKED);
    let owner = h.owner.clone();
    h.choose(&owner);
    let (on, off) = (h.at_cell(5, 0), h.at_cell(0, 0));
    h.cx.simulate_mouse_move(on, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.hovered().as_deref(), Some(LINKED_URL));
    h.cx.simulate_mouse_move(off, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.hovered(), None, "moving off leaves it");

    h.cx.simulate_mouse_move(on, None, Modifiers::none());
    settle(h.cx);
    let far = on + point(px(30.), px(0.));
    h.drag(on, far, Modifiers::none());
    assert_eq!(h.cx.opened_url(), None, "a drag opens nothing");
    // A drag that wanders off and comes back is still a drag, not a click (the old app dropped the click candidate
    // once the pointer left the jitter).
    h.cx.simulate_mouse_move(on, None, Modifiers::none());
    settle(h.cx);
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(far, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(on, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.cx.opened_url(),
        None,
        "a drag back to the press opens nothing"
    );

    let nudged = on + point(px(3.), px(0.));
    h.cx.simulate_mouse_move(on, None, Modifiers::none());
    settle(h.cx);
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(nudged, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(nudged, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some(LINKED_URL),
        "jitter is still a click"
    );
    assert_eq!(h.sent(), [], "the program hears nothing of it");
}

/// Why this matters: a printed web address is often exactly what the user wants to copy, so a drag that starts on it
/// must be an ordinary selection that copies, not a gesture the link swallows; the link's only claim is that the drag
/// does not open it. The copy halves of the old app's "a drag starting and ending inside one URL selects and copies
/// without opening" and "dragging from inside a URL into surrounding text selects without opening"; that a drag opens
/// nothing is `a_printed_web_address_hovers_and_opens_on_a_click`'s too.
///
/// Spec: on the row `go https://example.com/x and https://example.com/y` with no mouse reporting, a drag pressed on
/// the first address at column 7 and released at column 20, inside it, copies exactly columns 7 to 19; one pressed
/// there and released at column 28, past the address's end, copies its rest and ` and`; neither opens anything or
/// reaches the program.
#[gpui::test]
fn a_drag_over_a_printed_web_address_selects_and_copies_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing(LINKED);
    let owner = h.owner.clone();
    h.choose(&owner);
    let inside = h.at_cell(7, 0);
    h.cx.simulate_mouse_move(inside, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.hovered().as_deref(),
        Some(LINKED_URL),
        "the premise: the press lands on the link"
    );
    let within = h.at_cell(20, 0);
    h.drag(inside, within, Modifiers::none());
    assert_eq!(
        h.clipboard().as_deref(),
        Some(&LINKED[7..20]),
        "a drag inside the address copies what it covers"
    );
    assert_eq!(h.cx.opened_url(), None, "and opens nothing");

    h.cx.simulate_mouse_move(inside, None, Modifiers::none());
    settle(h.cx);
    let beyond = h.at_cell(28, 0);
    h.drag(inside, beyond, Modifiers::none());
    let copied = h.clipboard().unwrap();
    assert_eq!(
        copied,
        &LINKED[7..28],
        "a drag out of the address copies what it covers"
    );
    assert!(
        copied.ends_with(" and"),
        "the premise: the drag ran past the address into the words after it: {copied:?}"
    );
    assert_eq!(
        h.cx.opened_url(),
        None,
        "a drag out of the address opens nothing"
    );
    assert_eq!(h.sent(), [], "the program hears nothing of either");
}

/// Hover lookups pause while a button is held, so the release looks again: a drag from a link onto plain text, let go
/// there with no further move, leaves no link underlined, and a press on plain text released over a link hovers it.
#[gpui::test]
fn the_release_looks_up_the_hover_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing(LINKED);
    let owner = h.owner.clone();
    h.choose(&owner);
    let (on, plain) = (h.at_cell(5, 0), h.at_cell(1, 0));
    h.cx.simulate_mouse_move(on, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.hovered().as_deref(),
        Some(LINKED_URL),
        "the premise: the link is hovered"
    );
    h.drag(on, plain, Modifiers::none());
    assert_eq!(h.hovered(), None, "released on plain text");
    h.drag(plain, on, Modifiers::none());
    assert_eq!(
        h.hovered().as_deref(),
        Some(LINKED_URL),
        "released on the link"
    );
}

/// The Terminal settings' link choice decides who a click on a web link belongs to under mouse reporting. Intercept
/// (the default) withholds the press from the program, with its release, and Farhelm opens the link, so a program
/// that opens links itself cannot open a second tab; both sends the click on and opens it too; program leaves it to
/// the program alone, and Farhelm opens nothing, with or without mouse reporting.
#[gpui::test]
fn the_link_choice_decides_who_gets_a_click_on_a_link(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Up};
    let mut h = harness(cx);
    h.attach_showing(LINKED);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(5, 0);

    // Program first, while nothing has been opened (the test platform remembers only the last address opened).
    h.link_click("program");
    h.click_at(on);
    assert_eq!(
        h.cx.opened_url(),
        None,
        "program, no reporting: nothing opens"
    );
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    h.click_at(on);
    assert_eq!(
        h.sent(),
        [report(Down, 0, (5, 0)), report(Up, 0, (5, 0))],
        "program: the click is the program's"
    );
    assert_eq!(h.cx.opened_url(), None, "and Farhelm opens nothing");

    h.link_click("intercept");
    h.click_at(on);
    assert_eq!(
        h.sent(),
        [],
        "intercept: the program hears nothing of the press"
    );
    assert_eq!(h.cx.opened_url().as_deref(), Some(LINKED_URL));

    // The other address, so its opening shows (the test platform keeps the last address opened).
    h.link_click("both");
    let other = h.at_cell(31, 0);
    h.click_at(other);
    assert_eq!(
        h.sent(),
        [report(Down, 0, (31, 0)), report(Up, 0, (31, 0))],
        "both: the program gets it"
    );
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some(OTHER_URL),
        "and Farhelm opens it"
    );
}

/// Why this matters: people double-click links out of habit, and a second browser tab for each of those clicks is
/// something they have to close (R-MMYJW). A repeated press that is dropped must also stay dropped for the program,
/// which would otherwise open the address itself.
///
/// Specified: with and without mouse reporting, the second press of a double-click on a printed address and the third
/// of a triple-click open nothing and send the program nothing, while a first press there opens it. Another address is
/// opened before each repeated press, because the test platform remembers only the last address opened.
#[gpui::test]
fn a_double_click_on_a_web_link_opens_it_once(cx: &mut TestAppContext) {
    let none = Modifiers::none();
    for reporting in ["off", "click"] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach_showing(LINKED);
        h.fake().output(mouse_mode(reporting));
        settle(h.cx);
        let owner = h.owner.clone();
        h.choose(&owner);
        h.link_click("intercept");
        let _ = h.sent();
        let (on, other) = (h.at_cell(5, 0), h.at_cell(31, 0));
        for count in [2, 3] {
            h.click_at(on);
            assert_eq!(
                h.cx.opened_url().as_deref(),
                Some(LINKED_URL),
                "the first press opens it, reporting {reporting}"
            );
            h.click_at(other);
            h.rest_on(on);
            assert_eq!(h.hovered().as_deref(), Some(LINKED_URL), "the premise");
            h.nth_click_at(on, count, none);
            assert_eq!(
                h.cx.opened_url().as_deref(),
                Some(OTHER_URL),
                "press {count} opens nothing, reporting {reporting}"
            );
        }
        assert_eq!(h.sent(), [], "and the program hears nothing");
        app.quit();
    }
}

/// Why this matters: an Option-click (Alt off a Mac) moves the program's cursor by typing arrow keys, and on a link it
/// used to do that and open the page as well. The arrow keys then landed in whatever the program was editing
/// (R-DVRZ1).
///
/// Specified: an Alt-click on a printed address opens it and sends nothing, and a fourth quick Alt-click there, which
/// selects like a first, sends nothing either. On plain text it still moves the cursor, and so it does on the address
/// once the link choice leaves clicks on links to the program.
#[gpui::test]
fn an_alt_click_on_a_web_link_opens_it_and_moves_no_cursor(cx: &mut TestAppContext) {
    let alt = Modifiers::alt();
    let mut h = harness(cx);
    h.attach_showing(LINKED);
    let owner = h.owner.clone();
    h.choose(&owner);
    let right = |n| vec![(arrow("ArrowRight", 39), true); n];
    let (plain, on) = (h.at_cell(1, 0), h.at_cell(5, 0));
    h.rest_on(on);
    h.nth_click_at(on, 1, alt);
    assert_eq!(h.cx.opened_url().as_deref(), Some(LINKED_URL));
    assert_eq!(h.sent(), [], "the click was the link's");
    h.nth_click_at(on, 4, alt);
    assert_eq!(h.sent(), [], "and so is a fourth");

    h.rest_on(plain);
    h.nth_click_at(plain, 1, alt);
    assert_eq!(h.sent(), right(1), "plain text");

    h.link_click("program");
    h.rest_on(on);
    h.nth_click_at(on, 1, alt);
    assert_eq!(h.sent(), right(5), "a link Farhelm leaves alone");
}

// ---- Printed addresses beyond the screen ---------------------------------------------------------------------------
//
// A printed address is found from the rows that hold it, which need not all be on the screen: its start can sit in
// the history above the view, a resize can reflow it over other rows, and the view can scroll away from it and back.
// These pin that hovering and opening follow the rows as they are now, wherever they are.

/// One row of plain ASCII text on the wire, soft-wrapped into the row below when `wraps` is set.
fn text_row(text: &str, wraps: bool) -> serde_json::Value {
    serde_json::json!({"w":wraps,"r":[[0,text.len(),text,[0,-1,-1]]]})
}

/// ASCII `line` as a terminal `cols` wide holds it: full rows soft-wrapped into the next, then its rest on a last row.
/// It splits by bytes, one cell each, so it takes ASCII only, as [`text_row`] does.
fn wrapped(line: &str, cols: u16) -> Vec<serde_json::Value> {
    let chunks: Vec<&str> = line
        .as_bytes()
        .chunks(usize::from(cols))
        .map(|chunk| std::str::from_utf8(chunk).unwrap())
        .collect();
    let last = chunks.len() - 1;
    chunks
        .into_iter()
        .enumerate()
        .map(|(index, chunk)| text_row(chunk, index < last))
        .collect()
}

impl Harness<'_> {
    /// Attach a screen that keeps history: the screen rows `rows` (the wire's `[line, row]` entries) below the history
    /// lines `history` (rows, oldest first), replayed whole, then live.
    fn attach_below_history(&mut self, history: Vec<serde_json::Value>, rows: serde_json::Value) {
        let asked = self.fake().attach();
        let mut replay = first_screen(asked.cols, asked.rows, "");
        replay[2] = serde_json::from_value(serde_json::json!({"t":"rows","rows":rows})).unwrap();
        if !history.is_empty() {
            replay.push(
                serde_json::from_value(
                    serde_json::json!({"t":"history","first":0,"rows":history,"cols":asked.cols}),
                )
                .unwrap(),
            );
        }
        for message in replay {
            self.fake().output(message);
        }
        self.fake().replay_complete();
        settle(self.cx);
    }

    /// Rest the pointer on `at` ([`Harness::rest_on`]) and say which link the view says it rests on.
    pub(in crate::terminal) fn hover_at(&mut self, at: Point<Pixels>) -> Option<String> {
        self.rest_on(at);
        self.hovered()
    }
}

/// Why this matters: a long address a program printed a while ago has often scrolled partly off the top, leaving only
/// its end on screen, and that end must still open the whole address rather than nothing or a truncated piece of it.
/// The old app's "a URL beginning above the viewport activates from its visible continuation".
///
/// Spec: with a 191-character line `ABOVE https://example.com/above/ddd…end-above` soft-wrapped over three rows, the
/// first two in the history above the live screen and the last on its top row, resting on that row's part of the
/// address hovers the whole address, and a click there opens it whole.
#[gpui::test]
fn an_address_begun_above_the_view_hovers_and_opens_whole(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let url = format!("https://example.com/above/{}end-above", "d".repeat(150));
    let mut rows = wrapped(&format!("ABOVE {url}"), FITTED.0);
    let tail = rows.pop().unwrap();
    assert_eq!(
        rows.len(),
        2,
        "the premise: two rows of it go in the history"
    );
    h.attach_below_history(rows, serde_json::json!([[0, tail]]));
    let owner = h.owner.clone();
    h.choose(&owner);
    let shown = h.text().unwrap();
    assert!(
        h.following() && !shown.contains("https://") && first_line(&shown).ends_with("end-above"),
        "the premise: the live screen shows the address's end and not its start: {shown:?}"
    );
    let on = h.at_cell(5, 0);
    assert_eq!(
        h.hover_at(on),
        Some(url.clone()),
        "the end hovers the whole address"
    );
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), Some(url), "and opens it whole");
}

/// Why this matters: narrowing the terminal reflows a long address over more rows, and with alacritty's reflow, which
/// the supervisor's emulator follows, the rows above the cursor go into the history, the address's start among them.
/// A link remembered from the rows as they were, or found from the screen's rows alone, would open a truncated
/// address or nothing. The old app's "a wrapped URL still activates after a resize reflows it".
///
/// Spec: a 144-character line `REFLOW https://example.com/reflow/bbb…reflow-end` wrapped over two rows of the fitted
/// width hovers whole from its second row; once the pane narrows, the owner sends one resize to fewer columns, and the
/// supervisor's reflow at that width puts the line's first row in the history and its other two on the screen; resting
/// on the end of the address where it now is hovers the whole address, and a click there opens it whole.
#[gpui::test]
fn an_address_reflowed_by_a_resize_hovers_and_opens_whole(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let url = format!("https://example.com/reflow/{}reflow-end", "b".repeat(100));
    let line = format!("REFLOW {url}");
    let before = wrapped(&line, FITTED.0);
    assert_eq!(before.len(), 2, "the premise: two rows at the fitted width");
    h.attach_below_history(
        Vec::new(),
        serde_json::json!([[0, before[0]], [1, before[1]]]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    let end = |cols: u16| u16::try_from(line.len()).unwrap() % cols - 5;
    let on = h.at_cell(end(FITTED.0), 1);
    assert_eq!(
        h.hover_at(on),
        Some(url.clone()),
        "the premise: the address hovers whole before the resize"
    );

    h.size.set((PANE.0 - 200., PANE.1));
    redraw(h.cx);
    let [(cols, rows)] = resizes(&h.opened)[..] else {
        panic!("the premise: one resize for the narrower pane");
    };
    assert!(cols < FITTED.0, "the premise: fewer columns ({cols})");
    let after = wrapped(&line, cols);
    assert_eq!(after.len(), 3, "the premise: three rows at {cols} columns");
    for message in [
        serde_json::json!({"t":"history","first":0,"rows":[after[0]],"cols":cols}),
        serde_json::json!({"t":"rows","rows":[[0, after[1]], [1, after[2]]]}),
        frame(2, cols, rows),
    ] {
        h.fake().output(serde_json::from_value(message).unwrap());
    }
    settle(h.cx);
    let shown = h.text().unwrap();
    assert!(
        !shown.contains("REFLOW")
            && shown
                .lines()
                .nth(1)
                .is_some_and(|row| row.contains("reflow-end")),
        "the premise: the line's start went into the history and its end is on the second row: {shown:?}"
    );
    let on = h.at_cell(end(cols), 1);
    assert_eq!(
        h.hover_at(on),
        Some(url.clone()),
        "the reflowed end hovers the whole address"
    );
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), Some(url), "and opens it whole");
}

/// Why this matters: output that scrolls an address off the screen moves it into the history, and a user scrolling
/// back to it must find it a link again where it now shows, not at the place it was printed, nor dead because it
/// left the screen. The old app's "a URL scrolled out of view activates after scrolling back to it".
///
/// Spec: `SCROLL https://example.com/scrollback` on the top row hovers; after 40 lines of output push it into the
/// history and the view follows the live screen without it, wheeling back until its line shows, resting on the
/// address where it now shows hovers it, and a click there opens it.
#[gpui::test]
fn an_address_scrolled_away_and_back_hovers_and_opens(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let url = "https://example.com/scrollback";
    let line = format!("SCROLL {url}");
    h.attach_below_history(Vec::new(), serde_json::json!([[0, text_row(&line, false)]]));
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(10, 0);
    assert_eq!(
        h.hover_at(on).as_deref(),
        Some(url),
        "the premise: printed on the screen, it hovers"
    );

    let mut pushed = vec![text_row(&line, false)];
    pushed.extend((1..=40).map(|i| text_row(&format!("filler-{i}"), false)));
    let (cols, rows) = FITTED;
    for message in [
        serde_json::json!({"t":"history","first":0,"rows":pushed,"cols":cols}),
        serde_json::json!({"t":"rows","rows":[[0, text_row("filler-screen", false)]]}),
        frame(2, cols, rows),
    ] {
        h.fake().output(serde_json::from_value(message).unwrap());
    }
    settle(h.cx);
    assert!(
        h.following() && !h.text().unwrap().contains("SCROLL"),
        "the premise: the output scrolled it out of view"
    );

    let mut row = None;
    for _ in 0..100 {
        row = h
            .text()
            .unwrap()
            .lines()
            .position(|text| text.starts_with("SCROLL"));
        if row.is_some() {
            break;
        }
        h.wheel(1.);
    }
    let row = row.expect("the premise: wheeling back shows its line again");
    let on = h.at_cell(10, u16::try_from(row).unwrap());
    assert_eq!(
        h.hover_at(on).as_deref(),
        Some(url),
        "scrolled back, it hovers where it now shows"
    );
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some(url), "and opens");
}

/// Why this matters: only a web address may reach the browser, so a forbidden scheme's text around an embedded
/// `http://` must neither hover as a link nor open, and the embedded address must open exactly itself, never the
/// enclosing `javascript:` or `data:` text. The old app recognized the embedded address on its own, as any printed
/// address: its "an http substring inside a forbidden scheme opens only the http part".
///
/// Spec: with `EMBJS javascript:http://evil.example/js-1` and `EMBDATA data:text/plain,see-http://evil.example/data-1`
/// printed on two rows, resting on the `javascript:` or the `data:` prefix hovers nothing and a click there opens
/// nothing; resting on each embedded address hovers exactly that address, and a click opens exactly it.
#[gpui::test]
fn an_address_inside_a_forbidden_scheme_opens_only_the_address(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (js, data) = ("http://evil.example/js-1", "http://evil.example/data-1");
    let lines = [
        format!("EMBJS javascript:{js}"),
        format!("EMBDATA data:text/plain,see-{data}"),
    ];
    h.attach_rows(
        serde_json::json!([
            [0, text_row(&lines[0], false)],
            [1, text_row(&lines[1], false)]
        ]),
        serde_json::json!([]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    // Inside `javascript:` (columns 6 to 16) and inside `data:text/plain,` (columns 8 to 23).
    for (col, row) in [(9, 0), (11, 1)] {
        let prefix = h.at_cell(col, row);
        assert_eq!(h.hover_at(prefix), None, "no link on row {row}'s scheme");
        h.click_at(prefix);
        assert_eq!(h.cx.opened_url(), None, "and a click there opens nothing");
    }
    for (row, (line, address)) in lines.iter().zip([js, data]).enumerate() {
        let col = u16::try_from(line.find("http").unwrap() + 4).unwrap();
        let on = h.at_cell(col, u16::try_from(row).unwrap());
        assert_eq!(
            h.hover_at(on).as_deref(),
            Some(address),
            "row {row}'s embedded address hovers as exactly itself"
        );
        h.click_at(on);
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some(address),
            "row {row} opens exactly its embedded address"
        );
    }
}

// ---- A program's hyperlinks ----------------------------------------------------------------------------------------

/// The refusal of a click on a link whose panel is too large for the window. Written out here, like [`NOT_SHOWN`], so a
/// change to what the user is told to do has to be made on purpose (R-7RPY1).
const TOO_LARGE: &str =
    "Can't open link: the full link preview isn't visible. Enlarge the window and hover again.";

/// The refusal of a click made before the link's panel had been on screen in full, or with no panel open.
const NOT_SHOWN: &str = "Can't open link: the link preview wasn't fully shown when you clicked. Move the pointer away and hover again.";

/// A row clear of the message line at the top of the terminal, which takes the pointer from the rows under it.
const CLEAR_ROW: u16 = 6;

impl Harness<'_> {
    /// Click at `on`, where a click was just refused, without moving the pointer: the press puts the earlier explanation
    /// away, and the click opens nothing and is refused with `words`.
    fn assert_repeat_click_refused(&mut self, on: Point<Pixels>, words: &str) {
        let opened = self.cx.opened_url();
        let shown = |h: &mut Self| test_support::label(h.cx, "terminal-link-refusal");
        assert!(shown(self).is_some(), "the premise: a click was refused");
        self.cx
            .simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        assert_eq!(shown(self), None, "the press clears the explanation");
        self.cx
            .simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        settle(self.cx);
        assert_eq!(shown(self).as_deref(), Some(words));
        assert_eq!(
            self.cx.opened_url(),
            opened,
            "the repeat click opens nothing"
        );
    }

    /// Attach a screen whose first row is `text`, all of it a program's hyperlink (OSC 8) to `uri`.
    fn attach_hyperlink(&mut self, text: &str, uri: &str) {
        self.attach_hyperlink_on(0, text, uri);
    }

    /// [`Harness::attach_hyperlink`], with the link on row `line`. A test that hovers the link again after a refusal
    /// needs it on [`CLEAR_ROW`]: once the pointer moves, the explanation over the top rows takes it (R-GJ3JZ).
    fn attach_hyperlink_on(&mut self, line: u16, text: &str, uri: &str) {
        self.attach_rows(
            serde_json::json!([[line, {"w":false,"r":[[0,text.chars().count(),text,[0,-1,-1],0]]}]]),
            serde_json::json!([["1", uri]]),
        );
    }

    /// Rest the pointer on `at`, let the destination display open (it opens after the frame that saw the hover) and
    /// show it, so that a click counts (R-E8249). [`Harness::draw_hover`] stops before it is shown.
    pub(in crate::terminal) fn rest_on(&mut self, at: Point<Pixels>) {
        self.draw_hover(at);
        test_support::show_next_frame(self.cx);
    }

    /// Rest the pointer on `at` and draw the destination display without showing the frame: what GPUI does when a key
    /// arrives while the window is dirty.
    pub(in crate::terminal) fn draw_hover(&mut self, at: Point<Pixels>) {
        self.cx.simulate_mouse_move(at, None, Modifiers::none());
        settle(self.cx);
        redraw(self.cx);
    }

    /// Whether the destination display is drawn, and whether in its loud warning form.
    fn disclosure_shown(&mut self) -> (bool, bool) {
        (
            self.cx.debug_bounds("terminal-link-disclosure").is_some(),
            self.cx
                .debug_bounds("terminal-link-disclosure-warning")
                .is_some(),
        )
    }

    /// Open an ordinary or pass-through popover at a known window position. Its size is small enough to cover a
    /// corner of the destination without covering the link underneath the pointer.
    pub(in crate::terminal) fn cover_at(&mut self, origin: Point<Pixels>, passes_pointer: bool) {
        struct Cover;
        impl Render for Cover {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                use gpui::InteractiveElement as _;
                div()
                    .id("terminal-test-cover")
                    .debug_selector(|| "terminal-test-cover".into())
                    .w(px(16.))
                    .h(px(16.))
            }
        }
        let pane = self.pane.clone();
        self.cx.update(|window, cx| {
            let anchor = pane
                .read(cx)
                .cover_anchor
                .clone()
                .expect("the pane drew the anchor");
            assert!(anchor.drawn_bounds().is_some());
            let cover = cx.new(|_| Cover);
            let mark = focus::Mark::take(cx);
            let popover = layers::Popover::floating(
                cover,
                cx.focus_handle(),
                anchor.placed_by(move |_, _, _| origin),
            );
            let popover = if passes_pointer {
                popover.passes_pointer()
            } else {
                popover
            };
            assert!(layers::open_popover(popover, &mark, window, cx).is_some());
        });
        settle(self.cx);
    }
}

/// A program's hyperlink can underline text that differs from where it goes, so resting the pointer on it shows its
/// real destination first, next to the pointer, and a click opens it while that display is shown (R-EFMN6,
/// R-7RPY1). Moving off closes the display.
#[gpui::test]
fn a_program_hyperlink_shows_its_destination_and_opens_on_a_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink("click here", "https://example.com/page");
    let owner = h.owner.clone();
    h.choose(&owner);
    let (on, off) = (h.at_cell(2, 0), h.at_cell(15, 0));
    h.rest_on(on);
    assert_eq!(h.disclosure_shown(), (true, false), "the ordinary display");
    h.click_at(on);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some("https://example.com/page")
    );
    h.rest_on(off);
    assert_eq!(h.disclosure_shown(), (false, false), "moving off closes it");
}

/// Why this matters: the first click of a double-click closes the destination display and opens the page, and the second
/// used to arrive with no display and be refused, so a link that had just opened said it couldn't be opened (R-MMYJW,
/// R-7RPY1). A link that was refused is the other way round: its second press puts the explanation away, so its release
/// has to bring it back, or a double-click would look like it did nothing.
///
/// Specified: right after a click that opened a hyperlink, the second click of the same double-click opens nothing and
/// explains nothing, both before its display is back and after. When the display ran past the window's edge, the second
/// and the third click open nothing and leave the refusal of the first on screen. All of it holds with mouse reporting
/// off, where the repeated presses select a word or a line, and with it on, where they are withheld from the program. A
/// plain address on the row below is opened before a repeated click, because the test platform remembers only the last
/// address opened.
#[gpui::test]
fn a_repeated_click_on_a_hyperlink_opens_nothing_and_says_nothing(cx: &mut TestAppContext) {
    const PAGE: &str = "https://example.com/page";
    let none = Modifiers::none();
    for reporting in ["off", "click"] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach_rows(
            serde_json::json!([
                [6, {"w":false,"r":[[0,10,"click here",[0,-1,-1],0]]}],
                [7, text_row(OTHER_URL, false)],
            ]),
            serde_json::json!([["1", PAGE]]),
        );
        h.fake().output(mouse_mode(reporting));
        settle(h.cx);
        let owner = h.owner.clone();
        h.choose(&owner);
        let (on, other) = (h.at_cell(2, 6), h.at_cell(2, 7));
        let refusal = |h: &mut Harness<'_>| test_support::label(h.cx, "terminal-link-refusal");
        h.rest_on(on);
        h.nth_click_at(on, 1, none);
        assert_eq!(h.cx.opened_url().as_deref(), Some(PAGE));
        h.nth_click_at(on, 2, none);
        assert_eq!(refusal(&mut h), None, "{reporting}: display not back");

        h.click_at(other);
        h.rest_on(on);
        assert!(h.disclosure_shown().0, "the premise: the display is shown");
        h.nth_click_at(on, 2, none);
        assert_eq!(refusal(&mut h), None, "{reporting}: display shown");
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some(OTHER_URL),
            "{reporting}: the second click opened nothing"
        );

        h.rest_on(other);
        h.rest_on(on);
        // As if the display had run past the bottom edge of the window's content area when it was last drawn.
        h.cx.update(|_, cx| {
            let shown = owner.read(cx).disclosure.as_ref().unwrap().drawn.clone();
            let mut panel = shown.get().expect("the display was drawn");
            panel.bounds.origin.y = panel.area.bottom() - px(4.);
            shown.set(Some(panel));
        });
        for count in [1, 2, 3] {
            h.nth_click_at(on, count, none);
            assert_eq!(
                refusal(&mut h).as_deref(),
                Some(TOO_LARGE),
                "{reporting}: press {count}"
            );
        }
        assert_eq!(h.cx.opened_url().as_deref(), Some(OTHER_URL));
        app.quit();
    }
}

/// Why: the panel is the only place a program's hyperlink says where it really goes, and GPUI can draw it just to
/// dispatch a key, before the user has seen it. A click that counted then would open an address whose warning never
/// reached the screen (R-7RPY1, R-E8249), on Linux and a Mac alike, with no tunnel involved.
///
/// Spec: a press on a hyperlink whose text names another site, made while its warning is drawn but not yet shown, opens
/// nothing and is explained, even though the frame shows before the release. Hovering again at another cell and seeing
/// the warning lets a click open the address.
#[gpui::test]
fn a_program_hyperlink_needs_its_panel_shown_before_the_press(cx: &mut TestAppContext) {
    for platform in [Platform::Linux, Platform::Mac] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.owner
            .clone()
            .update(h.cx, |owner, _| owner.set_platform(platform));
        h.attach_hyperlink_on(CLEAR_ROW, "https://bank.example/", "https://evil.example/");
        h.choose(&h.owner.clone());
        let (on, again) = (h.at_cell(2, CLEAR_ROW), h.at_cell(4, CLEAR_ROW));
        h.draw_hover(on);
        assert_eq!(
            h.disclosure_shown(),
            (true, true),
            "the premise: the warning is drawn"
        );
        h.assert_early_press_refused(on, Modifiers::none());

        h.rest_on(again);
        h.click_at(again);
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some("https://evil.example/"),
            "{platform:?}: once shown, a click opens it"
        );
        app.quit();
    }
}

/// The disclosed target authorizes an open only while all of it is visible. An approval card can cover some of
/// the panel while the link and pointer remain outside the card, so hit testing the pointer cannot enforce this.
/// The reason draws over the card while the link's panel is held back (the pointer has not moved to another cell),
/// then returns to its ordinary place, so it never covers the reopened panel.
#[gpui::test]
fn a_real_approval_card_covering_the_link_panel_refuses_the_click(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::{push, stop, waiting};
    let mut h = harness_connected(cx, false, vec![waiting(&[])]);
    let uri = format!("https://example.com/{}", "a-long-path-".repeat(12));
    h.attach_hyperlink("click here", &uri);
    h.choose(&h.owner.clone());
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    h.cx.update(crate::approvals::region::install);
    push(&mut h.helm, &[stop("cover-fixture", "build-box")], &[]);
    settle(h.cx);
    let panel = test_support::bounds(h.cx, "terminal-link-disclosure");
    let card = test_support::bounds(h.cx, "approval-region");
    assert!(
        panel.intersects(&card),
        "the approval card overlaps the panel"
    );
    assert!(!card.contains(&on), "the link itself is clickable");
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), None);
    assert_eq!(
        test_support::label(h.cx, "terminal-link-refusal").as_deref(),
        Some(
            "Can't open link: the link preview is covered by another panel. Move the pointer and hover again."
        )
    );
    let drawn_after = |cx: &mut VisualTestContext, other: &str| {
        let frame = test_support::frame(cx);
        let index = |id: &str| {
            let mut nodes = frame
                .iter()
                .enumerate()
                .filter(|(_, node)| node.element_id.as_deref() == Some(id));
            let (index, _) = nodes.next().unwrap_or_else(|| panic!("{id} was drawn"));
            assert!(nodes.next().is_none(), "{id} was exposed only once");
            index
        };
        index("terminal-link-refusal") > index(other)
    };
    let raised_at = test_support::bounds(h.cx, "terminal-link-refusal");
    assert!(
        raised_at.intersects(&card),
        "the ordinary line and card overlap"
    );
    assert!(drawn_after(h.cx, "approval-region"));

    let pane = h.pane.clone();
    let question = h.cx.update(|window, cx| {
        use crate::components::{HoverHelp, Tier};
        use crate::prompt::{self, Answer, Question};

        let anchor = pane.read(cx).cover_anchor.clone().expect("drawn anchor");
        let anchor = anchor.placed_by(|_, _, _| point(px(60.), px(0.)));
        let mark = focus::Mark::take(cx);
        prompt::ask_anchored(
            Question::new(
                "Delete this session?",
                Answer::new(
                    "Delete",
                    HoverHelp::tooltip("Delete it for good"),
                    Tier::Danger,
                ),
                (),
            ),
            anchor,
            None,
            &mark,
            |(), _, _| {},
            window,
            cx,
        )
        .expect("the question opened without moving the pointer")
    });
    settle(h.cx);
    assert!(test_support::bounds(h.cx, "prompt").intersects(&raised_at));
    assert!(!drawn_after(h.cx, "prompt"), "the question stays readable");
    h.cx.update(|window, cx| layers::close(question, window, cx));
    settle(h.cx);
    assert!(drawn_after(h.cx, "approval-region"));

    // A move to another cell of the same link reopens its panel, so the reason must drop under it: raised, it would
    // paint over the panel's destination line, which the cover check cannot see.
    let within = h.at_cell(4, 0);
    assert!(!card.contains(&within));
    h.rest_on(within);
    assert!(
        !drawn_after(h.cx, "approval-region"),
        "moving to another cell of the link lowers the reason under the reopened panel"
    );

    let off = h.at_cell(15, 0);
    h.rest_on(off);
    assert!(
        !drawn_after(h.cx, "approval-region"),
        "leaving the link lowers the reason"
    );
    assert_eq!(
        test_support::bounds(h.cx, "terminal-link-refusal"),
        raised_at
    );
}

/// Why: an approval card can be up when the pointer comes to rest on a link, so the first frame to show the link's panel
/// shows it covered. That used to count as having seen it. When the approval was answered or withdrawn, a key that made
/// GPUI draw early (the modifier of a Cmd-click) was enough for the next click to open an address that had never been in
/// full view (R-7RPY1, R-E8249).
///
/// Spec: with a real approval card covering part of a hyperlink's panel in every frame shown so far, the card goes and
/// the panel is drawn whole. A press before that frame is shown opens nothing and says why, even though the frame shows
/// before the release. Hovering another cell of the link and seeing its panel lets a click open the address.
#[gpui::test]
fn a_panel_shown_only_under_an_approval_card_admits_no_click_until_it_is_shown_clear(
    cx: &mut TestAppContext,
) {
    use crate::approvals::region_tests::{push, stop, waiting};
    let mut h = harness_connected(cx, false, vec![waiting(&[])]);
    let uri = format!("https://example.com/{}", "a-long-path-".repeat(12));
    h.attach_hyperlink_on(CLEAR_ROW, "click here", &uri);
    h.choose(&h.owner.clone());
    h.cx.update(crate::approvals::region::install);
    push(&mut h.helm, &[stop("cover-fixture", "build-box")], &[]);
    settle(h.cx);
    let (on, again) = (h.at_cell(2, CLEAR_ROW), h.at_cell(4, CLEAR_ROW));
    h.rest_on(on);
    assert_eq!(
        h.link_visibility(on),
        Err(Hidden::Covered),
        "the premise: the card covers part of the panel in the frame shown"
    );

    push(&mut h.helm, &[], &["cover-fixture"]);
    settle(h.cx);
    redraw(h.cx);
    assert!(
        !test_support::drawn(h.cx, "approval-region"),
        "the premise: the card is gone"
    );
    h.assert_early_press_refused(on, Modifiers::none());

    h.rest_on(again);
    h.click_at(again);
    assert_eq!(h.cx.opened_url().as_deref(), Some(uri.as_str()));
}

/// An adjacent card and a pass-through popover must leave the link usable even though both draw later than its
/// panel. The overlap fixture distinguishes a pass-through surface from one that simply missed the panel.
#[gpui::test]
fn adjacent_and_pass_through_popovers_do_not_refuse_a_link(cx: &mut TestAppContext) {
    for passes_pointer in [false, true] {
        let mut h = harness(cx);
        let uri = if passes_pointer {
            "https://example.com/pass-through"
        } else {
            "https://example.com/adjacent"
        };
        h.attach_hyperlink("click here", uri);
        h.choose(&h.owner.clone());
        let on = h.at_cell(2, 0);
        h.rest_on(on);
        let panel = test_support::bounds(h.cx, "terminal-link-disclosure");
        let origin = if passes_pointer {
            panel.center()
        } else {
            point(panel.right().ceil(), panel.top())
        };
        h.cover_at(origin, passes_pointer);
        let cover = test_support::bounds(h.cx, "terminal-test-cover");
        assert_eq!(cover.intersects(&panel), passes_pointer);
        h.click_at(on);
        assert_eq!(h.cx.opened_url().as_deref(), Some(uri));
    }
}

/// Why this matters: R-7RPY1 refuses a click while another Farhelm surface covers the link's destination display,
/// which is the user's only view of where the click goes. The quick-launch sequence pill is drawn above every popover
/// but takes no pointer input, so the cover check, which asked GPUI's hit test only, could not see it, and a click went
/// through while the pill hid part of the display (R-PKRA3; the review finding `trailing-tunnel-overlay.md`, from the
/// direct-agent transcript, which `direct_agent/tests.rs` covers). The press also ends the armed sequence and hides the
/// pill before the terminal asks (the test pane draws the sequence's press listener first), and the frame the user
/// pressed in had the pill over the display all the same (a click cancels a sequence, as the quick-launch rules say;
/// R-5MHWF).
///
/// Specified: with every row a hyperlink to one long address and a sequence armed, its pill overlapping the display of
/// the lowest row above the pill, a click on that row ends the sequence, opens nothing and is refused with the
/// "covered" explanation. The link is then held back with no display open and no pill, so a second click without moving
/// says to hover again, not to enlarge a window the display fits (R-7RPY1). Moving to another cell of the link opens its
/// display again with no pill over it, and a click there opens the address.
#[gpui::test]
fn a_sequence_pill_over_a_link_display_refuses_the_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let uri = format!("https://example.com/{}", "a-long-path-".repeat(12));
    let text = "x".repeat(70);
    let rows: Vec<serde_json::Value> = (0..FITTED.1)
        .map(|row| serde_json::json!([row, {"w":false,"r":[[0,70,text,[0,-1,-1],0]]}]))
        .collect();
    h.attach_rows(serde_json::json!(rows), serde_json::json!([["1", uri]]));
    h.choose(&h.owner.clone());
    let anchor = h.cx.update(|_, cx| h.pane.read(cx).pane_anchor.clone());
    let capsule = test_support::arm_sequence(h.cx, anchor.expect("the pane drew its anchor"));
    let row = (0..FITTED.1)
        .filter(|&row| h.at_cell(30, row).y < capsule.top())
        .last()
        .expect("the premise: a row sits above the pill");
    let on = h.at_cell(30, row);
    h.rest_on(on);
    let display = test_support::bounds(h.cx, "terminal-link-disclosure");
    assert!(
        display.intersects(&capsule),
        "the premise: the pill's capsule {capsule:?} overlaps the display {display:?}"
    );
    assert!(
        test_support::drawn_over(h.cx, "sequence-pill", "terminal-link-disclosure"),
        "the premise: the pill is drawn over the display"
    );

    h.click_at(on);
    assert!(
        !test_support::drawn(h.cx, "sequence-pill"),
        "the press ended the sequence"
    );
    assert_eq!(h.cx.opened_url(), None, "the click opens nothing");
    assert_eq!(
        test_support::label(h.cx, "terminal-link-refusal").as_deref(),
        Some(Hidden::Covered.link_words()),
        "and says why"
    );
    h.assert_repeat_click_refused(on, NOT_SHOWN);

    // The control: the same link's display with no pill over it lets the click through, so the refusal came from the
    // pill.
    let within = h.at_cell(31, row);
    h.rest_on(within);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "the premise: the display is open again"
    );
    h.click_at(within);
    assert_eq!(h.cx.opened_url().as_deref(), Some(uri.as_str()));
}

/// Why this matters: a program's hyperlink covers its whole label, often a long one (a path, a title), and a user who
/// drags across it wants that text copied, not the target opened behind their back; a click afterwards must still
/// open it. The web half of the old app's "an OSC 8 ${kind} span ignores a selection drag and still accepts a click"
/// (the file half is `terminal::files`'s `a_drag_across_a_checked_path_is_never_admitted`).
///
/// Spec: with no mouse reporting, on a 59-character label `OSC-DRAG-ccc…` that is all one hyperlink to
/// `https://example.com/osc-drag`, a drag from column 4 to column 50 that starts with the destination display shown
/// copies exactly the label's columns 4 to 49, opens nothing and sends the program nothing; resting on the label and
/// clicking then opens the target.
#[gpui::test]
fn a_drag_across_a_program_hyperlink_copies_and_opens_nothing(cx: &mut TestAppContext) {
    let target = "https://example.com/osc-drag";
    let label = format!("OSC-DRAG-{}", "c".repeat(50));
    let mut h = harness(cx);
    h.attach_hyperlink(&label, target);
    let owner = h.owner.clone();
    h.choose(&owner);
    let end = label.len() - 9;
    let (from, to) = (h.at_cell(4, 0), h.at_cell(u16::try_from(end).unwrap(), 0));
    h.rest_on(from);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "the premise: the press lands on the hyperlink with its display shown"
    );
    h.drag(from, to, Modifiers::none());
    assert_eq!(
        h.clipboard().as_deref(),
        Some(&label[4..end]),
        "the drag copies the label it covers"
    );
    assert_eq!(h.cx.opened_url(), None, "and opens nothing");
    assert_eq!(h.sent(), [], "nor reaches the program");

    h.rest_on(from);
    h.click_at(from);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some(target),
        "a click afterwards still opens it"
    );
}

impl Harness<'_> {
    /// The program rewrites row 0 as `text`, all of it hyperlink `1` to `uri` again, as live output at revision `rev`:
    /// the same link, relabelled.
    fn relabel_hyperlink(&mut self, text: &str, uri: &str, rev: u64) {
        self.relabel_hyperlink_on(0, text, uri, rev);
    }

    /// [`Harness::relabel_hyperlink`] for a link on row `line` ([`Harness::attach_hyperlink_on`]).
    fn relabel_hyperlink_on(&mut self, line: u16, text: &str, uri: &str, rev: u64) {
        let rows: GridOutput = serde_json::from_value(serde_json::json!({
            "t":"rows",
            "rows":[[line,{"w":false,"r":[[0,text.chars().count(),text,[0,-1,-1],0]]}]],
            "links":[["1",uri]]
        }))
        .unwrap();
        self.fake().output(rows);
        let (cols, rows) = FITTED;
        self.fake()
            .output(serde_json::from_value(frame(rev, cols, rows)).unwrap());
        settle(self.cx);
    }
}

/// The display judges what the user would be agreeing to, so a program that relabels the hyperlink under a resting
/// pointer into a lookalike, keeping its target and its cells, must be judged again: otherwise the ordinary display
/// stays up beside a label that now names somewhere else. Specified: resting on a hyperlink labelled with plain words,
/// the ordinary display shows; once the program rewrites the same cells, same target, as a web address naming another
/// site, the display is the warning, without the pointer moving.
#[gpui::test]
fn a_hyperlink_relabelled_under_the_pointer_is_judged_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink("open the dashboard now", "https://evil.example/");
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(4, 0);
    h.rest_on(on);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "the premise: the ordinary display"
    );
    h.relabel_hyperlink("https://bank.example/x", "https://evil.example/", 2);
    redraw(h.cx);
    assert_eq!(
        h.disclosure_shown(),
        (true, true),
        "the relabel is judged again"
    );
}

/// A press opens a link only if the release lands on the link the user agreed to, and a relabel between the two
/// changes what they agreed to (the old app's rule: a link relabelled between press and release does not open).
/// Specified: pressed on a plainly labelled hyperlink, then relabelled in place as a lookalike before the release, the
/// release opens nothing and the display shows the warning; a click on the link as it now reads then opens it.
#[gpui::test]
fn a_hyperlink_relabelled_between_press_and_release_does_not_open(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink("open the dashboard now", "https://evil.example/");
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(4, 0);
    h.rest_on(on);
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.relabel_hyperlink("https://bank.example/x", "https://evil.example/", 2);
    h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.cx.opened_url(), None, "nothing opens");
    redraw(h.cx);
    assert_eq!(
        h.disclosure_shown(),
        (true, true),
        "the relabelled link is shown as it now is"
    );
    h.click_at(on);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some("https://evil.example/"),
        "and a click on the link as it now reads opens it"
    );
}

/// A press opens a link only if the release lands on the link the user agreed to, and text with the link's destination
/// turning hidden on the hovered row changes what they agreed to, even though the hovered text and its range stay the
/// same: the display would now warn that part of the link's text is hard to see. Specified: a hyperlink reading
/// `click here` and, after a gap, `x`, is pressed on `click here`; the program recolors `x` to ANSI black on the default
/// background before the release, which opens nothing; the display then shows the warning, and a click on the link as
/// it now reads opens it.
#[gpui::test]
fn a_hyperlink_whose_text_turns_hidden_between_press_and_release_does_not_open(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let row = |x_style: serde_json::Value| serde_json::json!({"w":false,"r":[[0,10,"click here",[0,-1,-1],0],[11,1,"x",x_style,0]]});
    let uri = "https://example.com/page";
    h.attach_rows(
        serde_json::json!([[0, row(serde_json::json!([0, -1, -1]))]]),
        serde_json::json!([["1", uri]]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(4, 0);
    h.rest_on(on);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "the premise: the ordinary display"
    );
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    let recolor: GridOutput = serde_json::from_value(serde_json::json!({
        "t":"rows",
        "rows":[[0,row(serde_json::json!([0, 0, -1]))]],
        "links":[["1",uri]]
    }))
    .unwrap();
    h.fake().output(recolor);
    let (cols, rows) = FITTED;
    h.fake()
        .output(serde_json::from_value(frame(2, cols, rows)).unwrap());
    settle(h.cx);
    h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.cx.opened_url(), None, "nothing opens");
    redraw(h.cx);
    assert_eq!(
        h.disclosure_shown(),
        (true, true),
        "the link is shown as it now is"
    );
    h.click_at(on);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some(uri),
        "and a click on the link as it now reads opens it"
    );
}

impl Harness<'_> {
    /// Attach a screen whose rows are `rows` (the wire's `[line, {"w": wrapped, "r": runs}]` entries) with the
    /// hyperlinks `links` (`[id, uri]` pairs the runs index), replayed whole.
    pub(in crate::terminal) fn attach_rows(
        &mut self,
        rows: serde_json::Value,
        links: serde_json::Value,
    ) {
        let asked = self.fake().attach();
        let mut replay = screen(asked.cols, asked.rows, "", serde_json::Value::Null);
        replay[2] =
            serde_json::from_value(serde_json::json!({"t":"rows","rows":rows,"links":links}))
                .unwrap();
        for message in replay {
            self.fake().output(message);
        }
        self.fake().replay_complete();
        settle(self.cx);
    }
}

/// A program's hyperlink can spread its label over two rows, and the lookalike defence must judge the whole label from
/// either row: "https://example.com" on one row and ".evil.test/x" on the next name other places than the target,
/// however the rows are read. The warning informs and does not block. Specified: a hyperlink to
/// `https://example.com/x` labelled across rows 0 and 1 that way shows the warning when resting on either row, with the
/// mismatch reason's line and, under "Text mentions:", the first address that differs, `https://example.com`, with
/// one mark painted over the target's part it lacks (`x`); a click while it is shown opens the target.
#[gpui::test]
fn a_two_row_lookalike_hyperlink_warns_on_both_rows_and_still_opens(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_rows(
        serde_json::json!([
            [0, {"w":false,"r":[[0,19,"https://example.com",[0,-1,-1],0]]}],
            [1, {"w":false,"r":[[0,12,".evil.test/x",[0,-1,-1],0]]}]
        ]),
        serde_json::json!([["tag", "https://example.com/x"]]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    let (first, second) = (h.at_cell(4, 0), h.at_cell(4, 1));
    h.rest_on(first);
    assert_eq!(h.disclosure_shown(), (true, true), "the first row warns");
    let painted = crate::session_list::tests::painted(&test_support::frame(h.cx)).join(" ");
    for shown in [
        "The link text mentions an address that differs from where it goes",
        "Text mentions:",
        "https://example.com",
    ] {
        assert!(painted.contains(shown), "{shown:?} in {painted}");
    }
    let (text, target, marks) = h.painted_target();
    assert_eq!(text, "https://example.com/x");
    let [mark] = marks.as_slice() else {
        panic!("one mark over the target: {marks:?}");
    };
    assert!(
        mark.left() > target.left() && mark.right() <= target.right(),
        "the mark {mark:?} is at the target's end {target:?}"
    );
    h.rest_on(second);
    assert_eq!(h.disclosure_shown(), (true, true), "and so does the second");
    h.click_at(second);
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://example.com/x"));
}

/// A label can be thousands of characters long, and a warning about hidden text shows it under "Link text:". It must
/// wrap inside the warning: laid out beside its heading in a wrapping row, it once kept its whole width, so the warning
/// ran past the window's right edge and hid the end of the text the user is being warned about.
///
/// Spec: in a window 520 pixels wide, a hyperlink to `https://evil.example/` whose label is twelve rows of repeated
/// `https://evil.example/`, with an `x` drawn in ANSI black on the default background after the first row's text,
/// rested on, shows the warning; the label ends inside the warning, and the warning inside the window.
#[gpui::test]
fn a_long_lookalike_label_wraps_inside_the_window(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.simulate_resize(gpui::size(px(520.), px(600.)));
    let piece = "https://evil.example/ ".repeat(2);
    let width = piece.chars().count();
    let rows: Vec<serde_json::Value> = (0..12)
        .map(|row| {
            let mut runs = vec![serde_json::json!([0, width, piece, [0, -1, -1], 0])];
            if row == 0 {
                runs.push(serde_json::json!([width, 1, "x", [0, 0, -1], 0]));
            }
            serde_json::json!([row, {"w": true, "r": runs}])
        })
        .collect();
    h.attach_rows(
        serde_json::Value::Array(rows),
        serde_json::json!([["long", "https://evil.example/"]]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(4, 0);
    h.rest_on(on);
    assert_eq!(
        h.disclosure_shown(),
        (true, true),
        "the premise: the warning shows"
    );
    let display = h.cx.debug_bounds("terminal-link-disclosure").unwrap();
    let claimed =
        h.cx.debug_bounds("terminal-link-disclosure-claimed")
            .unwrap();
    assert!(
        claimed.right() <= display.right(),
        "the claimed text ends at {:?}, past the warning's edge {:?}",
        claimed.right(),
        display.right()
    );
    let window = h.cx.update(|window, _| window.viewport_size());
    assert!(
        display.right() <= window.width,
        "the warning ends at {:?}, past the window's width {:?}",
        display.right(),
        window.width
    );
}

/// A label is the program's text, so the display shows it as data: a right-to-left override cannot reorder what the
/// user reads, and it shows as its escape (R-07RYQ: host text is drawn escaped). A target that is not a web address
/// never reaches the browser and gets no display offering it. Specified: a hyperlink to `https://example.com/page`
/// labelled `https://github.com/` with a U+202E inside its host shows the warning (the address is disguised) with
/// `<U+202E>` painted in the address it quotes and nothing marked in the target, which a disguise's parsed form would
/// mark in the wrong place; a `javascript:` hyperlink shows no display on rest, and a click opens nothing.
#[gpui::test]
fn hostile_hyperlink_text_and_targets_stay_data(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_rows(
        serde_json::json!([
            [0, {"w":false,"r":[[0,20,"https://git\u{202e}hub.com/",[0,-1,-1],0]]}],
            [2, {"w":false,"r":[[0,10,"run script",[0,-1,-1],1]]}]
        ]),
        serde_json::json!([
            ["a", "https://example.com/page"],
            ["b", "javascript:alert(1)"]
        ]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    let label = h.at_cell(4, 0);
    h.rest_on(label);
    assert_eq!(
        h.disclosure_shown(),
        (true, true),
        "the lookalike label warns"
    );
    let painted = crate::session_list::tests::painted(&test_support::frame(h.cx)).join(" ");
    assert!(
        painted.contains("https://git<U+202E>hub.com/"),
        "shown escaped: {painted}"
    );
    assert!(
        painted.contains("look-alike or invisible characters"),
        "as a disguised address: {painted}"
    );
    let (_, _, marks) = h.painted_target();
    assert_eq!(marks, [], "a disguised address marks nothing");

    let script = h.at_cell(4, 2);
    h.rest_on(script);
    assert_eq!(
        h.disclosure_shown(),
        (false, false),
        "no display for a script target"
    );
    h.click_at(script);
    assert_eq!(h.cx.opened_url(), None, "and nothing opens");
}

/// A printed address already on screen can be clicked before the hover draws. Appending to its next row changes the
/// target, so a click during that update opens nothing. Once the grid draws, the click opens the extended address.
#[gpui::test]
fn a_printed_address_extended_on_the_next_row_opens_its_new_address(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (cols, _) = FITTED;
    let pad = "x ".repeat(((cols as usize) - 15) / 2);
    let pad = format!(
        "{pad}{}",
        if (cols as usize - 15) % 2 == 1 {
            " "
        } else {
            ""
        }
    );
    let row0 = format!("{pad}https://bank.co");
    assert_eq!(
        row0.chars().count(),
        cols as usize,
        "the premise: row 0 is full"
    );
    h.attach_rows(
        serde_json::json!([[0, {"w":true,"r":[[0,cols,row0,[0,-1,-1]]]}]]),
        serde_json::json!([]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(cols - 4, 0);
    assert_eq!(h.hovered(), None);
    h.cx.update(|window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: on,
                ..MouseMoveEvent::default()
            }),
            cx,
        );
        test_support::click_before_redraw(on, window, cx);
    });
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://bank.co/"));

    let extend = serde_json::json!([[1, {"w":false,"r":[[0,1,"m",[0,-1,-1]]]}]]);
    h.cx.update(|window, cx| {
        let hovered = output_before_redraw(&owner, extend, 2, cx);
        assert_eq!(hovered.as_deref(), Some("https://bank.com"));
        test_support::click_before_redraw(on, window, cx);
    });
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://bank.co/"));
    redraw(h.cx);
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://bank.com/"));
}

/// When a hyperlink's text is itself a web address naming somewhere else, the display becomes the loud warning that
/// shows the text beside the real target, with the part of the target that differs marked: the lookalike defence of
/// R-GVP2M. Specified: `https://bank.example/` linking to `https://evil.example/` shows the warning,
/// and one mark is painted inside the target, on its one line, short of both ends: `evil`, between the shared
/// `https://` and `.example/`.
#[gpui::test]
fn a_lookalike_hyperlink_shows_the_warning(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink("https://bank.example/", "https://evil.example/");
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(4, 0);
    h.rest_on(on);
    assert_eq!(h.disclosure_shown(), (true, true));
    let (text, target, marks) = h.painted_target();
    assert_eq!(text, "https://evil.example/");
    let [mark] = marks.as_slice() else {
        panic!("one mark over the target: {marks:?}");
    };
    assert!(
        mark.left() > target.left() && mark.right() < target.right(),
        "the mark {mark:?} is inside the target {target:?}, short of both ends"
    );
}

impl Harness<'_> {
    /// The display's target as painted, from a fresh frame: its text (every wrapped line of it, joined), its bounds,
    /// and the fills painted in the mark's ground (`on_fill`) wholly inside it, both in the frame's scaled pixels. The
    /// warning's own ground is `danger_bg` and the ordinary display's is the floating surface, so only a mark paints
    /// `on_fill` inside the target; the light appearance's window ground is `on_fill`'s white too, but it is larger
    /// than the target, so containment keeps it out.
    fn painted_target(
        &mut self,
    ) -> (
        String,
        gpui::Bounds<gpui::ScaledPixels>,
        Vec<gpui::Bounds<gpui::ScaledPixels>>,
    ) {
        let target = test_support::bounds(self.cx, "terminal-link-disclosure-target");
        let nodes = test_support::frame(self.cx);
        let text: String = nodes
            .iter()
            .flat_map(|node| &node.texts)
            .filter(|line| target.contains(&line.bounds.center()))
            .map(|line| line.text.to_string())
            .collect();
        let ground = self.cx.update(|_, cx| {
            gpui::Background::from(crate::theme::color(crate::theme::palette(cx).on_fill))
        });
        let (scale, quads) = self
            .cx
            .update(|window, _| (window.scale_factor(), window.painted_quads()));
        let target = target.scale(scale);
        let marks = quads
            .iter()
            .filter(|quad| {
                quad.background == ground && quad.bounds.intersect(&target) == quad.bounds
            })
            .map(|quad| quad.bounds)
            .collect();
        (text, target, marks)
    }
}

/// A destination can be up to the wire's 2,083 bytes long, and the part that matters can be anywhere in it, so the
/// display shows it all, wrapped inside the window, rather than shortened with its middle left out as it once was; a
/// click then opens exactly what was shown. Specified: in a window 1200 by 900 pixels, a hyperlink labelled
/// `click here` to a 2,000-character destination, rested on, shows the ordinary display; the target painted in it, its
/// wrapped lines joined, is the whole destination from its head to its tail, on more than one line, with no mark; and
/// a click opens that destination.
#[gpui::test]
fn a_long_destination_is_shown_in_full_and_a_click_opens_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.simulate_resize(gpui::size(px(1200.), px(900.)));
    let head = "https://example.com/";
    let path: String = (0..)
        .map(|index| format!("{index:04}-"))
        .flat_map(|piece| piece.chars().collect::<Vec<_>>())
        .take(2000 - head.len())
        .collect();
    let target = format!("{head}{path}");
    assert_eq!(target.len(), 2000, "the premise: the destination's length");
    h.attach_hyperlink("click here", &target);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "the premise: the ordinary display"
    );
    let (text, bounds, marks) = h.painted_target();
    assert!(text.starts_with(head), "the head is painted: {text}");
    assert!(
        text.ends_with(&target[1980..]),
        "the tail is painted: {text}"
    );
    assert_eq!(text, target, "and everything between");
    let line =
        h.cx.update(|window, _| window.line_height().scale(window.scale_factor()));
    assert!(
        bounds.size.height > line,
        "the destination wraps: {bounds:?}"
    );
    assert_eq!(marks, [], "the ordinary display marks nothing");
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some(target.as_str()));
}

/// The display is the click's safeguard, so a destination too long for the window to show whole must not open, and the
/// panel's real size, from layout, has to count, not only a panel moved out of view by hand. In a window too small for
/// it, the layer manager pushes the panel back over the resting pointer; once, that took the hover away from the link,
/// which closed the panel, uncovered the pointer and opened it again, every frame without end. Specified: in a window
/// 520 by 300 pixels, a hyperlink labelled `click here` to a short destination, rested on, shows its display, and a
/// click opens it (the control: the window itself does not refuse). The same hyperlink, now to a 2,000-character
/// destination, rested on at the same cell, is still the hovered link, but its display is held back rather than
/// flickering; a click opens nothing and says that the full preview isn't visible and to enlarge the window, and so
/// does a second click without moving, which finds the link still held back (R-7RPY1).
#[gpui::test]
fn a_window_too_small_for_the_whole_destination_refuses_the_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.simulate_resize(gpui::size(px(520.), px(300.)));
    let short = "https://example.com/page";
    h.attach_hyperlink("click here", short);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "the control: a short destination's display fits"
    );
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some(short));

    let long = format!("https://example.com/{}", "a".repeat(1980));
    h.relabel_hyperlink("click here", &long, 2);
    let beside = h.at_cell(3, 0);
    h.rest_on(beside);
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    assert_eq!(
        h.hovered().as_deref(),
        Some(long.as_str()),
        "the premise: the pointer is on the hyperlink"
    );
    assert_eq!(
        h.disclosure_shown(),
        (false, false),
        "the display that would cover the pointer is held back"
    );
    // Replace the fake platform's recorded URL, so the control's open cannot stand in for one here.
    h.cx.update(|_, cx| cx.open_url("https://example.com/previous"));
    h.click_at(on);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some("https://example.com/previous"),
        "nothing opens"
    );
    assert_eq!(
        test_support::label(h.cx, "terminal-link-refusal").as_deref(),
        Some(TOO_LARGE)
    );
    h.assert_repeat_click_refused(on, TOO_LARGE);
}

/// Why: only a link's own panel being too large makes "enlarge the window" useful advice (R-7RPY1), and in a terminal
/// output can put another link under a resting pointer while the first one's hold lasts (R-8CCXS). Advice kept for the
/// first link would send the user to enlarge a window the second one's panel fits.
///
/// Spec: in a window 520 by 300 pixels, a hyperlink to a 2,000-character destination is held back under the pointer.
/// Output that rewrites only its text leaves a click there refused for the panel's size, which has not changed. Output
/// then gives the same cells a short destination, without the pointer moving. The hold stays, so no panel opens, and a
/// click opens nothing and says to hover again rather than to enlarge the window. The control is another cell of the new
/// link: its panel shows there, and a click opens it.
#[gpui::test]
fn a_link_that_replaces_an_oversized_one_is_not_blamed_on_the_window(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.simulate_resize(gpui::size(px(520.), px(300.)));
    let long = format!("https://example.com/{}", "a".repeat(1980));
    h.attach_hyperlink_on(CLEAR_ROW, "click here", &long);
    h.choose(&h.owner.clone());
    let on = h.at_cell(2, CLEAR_ROW);
    h.rest_on(on);
    assert_eq!(
        h.disclosure_shown(),
        (false, false),
        "the premise: the oversized panel is held back"
    );
    assert_eq!(h.link_visibility(on), Err(Hidden::NotVisible));

    h.relabel_hyperlink_on(CLEAR_ROW, "click now!", &long, 2);
    redraw(h.cx);
    assert_eq!(
        h.link_visibility(on),
        Err(Hidden::NotVisible),
        "the same destination, so still too large"
    );

    let short = "https://example.com/page";
    h.relabel_hyperlink_on(CLEAR_ROW, "click now!", short, 3);
    redraw(h.cx);
    test_support::show_next_frame(h.cx);
    assert_eq!(
        h.hovered().as_deref(),
        Some(short),
        "the premise: the pointer is on the new link"
    );
    assert_eq!(
        h.disclosure_shown(),
        (false, false),
        "the premise: the hold outlasts the link it began on"
    );
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), None, "nothing opens");
    assert_eq!(
        test_support::label(h.cx, "terminal-link-refusal").as_deref(),
        Some(NOT_SHOWN)
    );

    let beside = h.at_cell(3, CLEAR_ROW);
    h.rest_on(beside);
    assert_eq!(h.disclosure_shown(), (true, false), "the control: it fits");
    h.click_at(beside);
    assert_eq!(h.cx.opened_url().as_deref(), Some(short));
}

/// The warning's mark makes the panel no larger than the window allows, and marking the target does not stop it from
/// opening: the warning informs and does not block. Specified: a hyperlink labelled `https://github.com/login` linking
/// to `https://evil.test/login`, rested on, shows the warning with the mismatch line and one mark painted in the
/// target; the display lies inside the window's content area; and a click opens the target.
#[gpui::test]
fn a_mismatch_warning_with_its_mark_fits_and_its_click_opens(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let target = "https://evil.test/login";
    h.attach_hyperlink("https://github.com/login", target);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(4, 0);
    h.rest_on(on);
    assert_eq!(
        h.disclosure_shown(),
        (true, true),
        "the premise: the warning"
    );
    let painted = crate::session_list::tests::painted(&test_support::frame(h.cx)).join(" ");
    assert!(
        painted.contains("The link text mentions an address that differs from where it goes"),
        "{painted}"
    );
    let (text, _, marks) = h.painted_target();
    assert_eq!(text, target);
    assert_eq!(marks.len(), 1, "one mark: {marks:?}");
    let panel = h.cx.update(|_, cx| {
        let drawn = owner.read(cx).disclosure_drawn().expect("a display");
        drawn
            .get()
            .expect("the display recorded where it was drawn")
    });
    assert!(
        panel.area.contains(&panel.bounds.origin)
            && panel.bounds.right() <= panel.area.right()
            && panel.bounds.bottom() <= panel.area.bottom(),
        "the display {:?} lies inside the content area {:?}",
        panel.bounds,
        panel.area
    );
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some(target));
}

/// The display is the whole safeguard: a click on a program's hyperlink whose display was not fully visible when last
/// drawn is refused, opens nothing, and says why at the top of the terminal until the next press there. This panel ran
/// past the window's edge, so the advice is to enlarge the window, also on a second click without moving, when no panel
/// is open (R-7RPY1). A program with mouse reporting on hears nothing of a press on the link Farhelm keeps for itself.
#[gpui::test]
fn a_click_whose_destination_is_not_fully_visible_is_refused(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink("click here", "https://example.com/page");
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "the premise: the display is shown"
    );
    // As if the display had run past the bottom edge of the window's content area when it was last drawn.
    h.cx.update(|_, cx| {
        let shown = owner.read(cx).disclosure.as_ref().unwrap().drawn.clone();
        let mut panel = shown.get().expect("the display was drawn");
        panel.bounds.origin.y = panel.area.bottom() - px(4.);
        shown.set(Some(panel));
    });
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.cx.opened_url(), None, "nothing opens");
    assert_eq!(
        test_support::label(h.cx, "terminal-link-refusal").as_deref(),
        Some(TOO_LARGE),
        "the refusal says why"
    );
    assert_eq!(
        h.disclosure_shown(),
        (false, false),
        "and is not covered by the display"
    );
    h.assert_repeat_click_refused(on, TOO_LARGE);
    assert_eq!(h.sent(), [], "the program heard nothing of the presses");
    let off = h.at_cell(15, 0);
    h.cx.simulate_mouse_down(off, MouseButton::Left, Modifiers::alt());
    h.cx.simulate_mouse_up(off, MouseButton::Left, Modifiers::alt());
    settle(h.cx);
    assert!(
        h.cx.debug_bounds("terminal-link-refusal").is_none(),
        "the next press clears it"
    );
}

/// The same display stays open across rows and survives a click. The press closes the popover and it comes
/// back while the pointer rests, so a second click opens too. Once, moving between rows closed both displays and every
/// click after was refused.
#[test]
fn the_display_follows_wrapped_rows_and_returns_after_a_click() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach_rows(
            serde_json::json!([
                [0,{"w":true,"r":[[0,10,"first half",[0,-1,-1],0]]}],
                [1,{"w":false,"r":[[0,11,"second half",[0,-1,-1],0]]}]
            ]),
            serde_json::json!([["1", "https://example.com/wrapped"]]),
        );
        let owner = h.owner.clone();
        h.choose(&owner);
        let (row0, row1) = (h.at_cell(2, 0), h.at_cell(2, 1));
        h.rest_on(row0);
        assert_eq!(h.disclosure_shown(), (true, false));
        let generation = h.read(|owner, _| owner.disclosure.as_ref().unwrap().generation);
        h.rest_on(row1);
        assert_eq!(
            h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).hover_cell()),
            Some((2, 1)),
            "the pointer actually moved onto the second row"
        );
        assert_eq!(
            h.read(|owner, _| owner.disclosure.as_ref().unwrap().generation),
            generation
        );
        assert_eq!(
            h.disclosure_shown(),
            (true, false),
            "the next row has a display too"
        );
        // Release two pixels above the press, across the row boundary, with no intervening selection drag.
        let boundary = (row0.y + row1.y) / 2.;
        let down = point(row1.x, boundary + px(1.));
        let up = point(row1.x, boundary - px(1.));
        h.rest_on(down);
        assert_eq!(h.read(|owner, cx| owner.link_cell(down, cx)), Some((2, 1)));
        assert_eq!(h.read(|owner, cx| owner.link_cell(up, cx)), Some((2, 0)));
        h.cx.simulate_mouse_down(down, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_up(up, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        redraw(h.cx);
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some("https://example.com/wrapped")
        );
        assert_eq!(
            h.disclosure_shown(),
            (true, false),
            "the display is back while the pointer rests"
        );
        // Replace the fake platform's recorded URL so a dropped second click cannot pass on the first click's result.
        h.cx.update(|_, cx| cx.open_url("https://example.com/previous"));
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some("https://example.com/previous")
        );
        h.click_at(up);
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some("https://example.com/wrapped"),
            "a second click opens too"
        );
    });
}

/// Scrolling between two rows of the same link leaves the destination panel valid. It can't
/// vouch for the new cell under the pointer until the grid has painted again.
#[test]
fn a_wrapped_link_waits_for_the_scrolled_cell_to_paint() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let target = "https://example.com/wrapped";
        let asked = h.fake().attach();
        let mut replay = first_screen(asked.cols, asked.rows, "");
        replay[2] = serde_json::from_value(serde_json::json!({
            "t":"rows","links":[["tag",target]],"rows":[
                [0,{"w":false,"r":[[0,5,"first",[0,-1,-1],0]]}],
                [1,{"w":false,"r":[[0,6,"second",[0,-1,-1],0]]}]
            ]
        }))
        .unwrap();
        replay.push(history(1, asked.cols));
        for message in replay {
            h.fake().output(message);
        }
        h.fake().replay_complete();
        settle(h.cx);
        let owner = h.owner.clone();
        h.choose(&owner);
        let at = h.at_cell(2, 1);
        h.rest_on(at);
        assert_eq!(h.disclosure_shown(), (true, false));
        let view = h.read(|owner, _| owner.committed.clone().unwrap());
        // Dispatch before leaving the update. The simulated mouse helpers can
        // service the pending repaint before they deliver the press.
        h.cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                let link = view.hovered_link().unwrap().clone();
                assert_eq!(view.line_at_row(1), Some(2));
                assert!(view.painted_grid.get().is_some());
                view.scroll_lines(-1, cx);
                assert_eq!(view.line_at_row(1), Some(1));
                assert_eq!(view.hovered_link(), Some(&link));
                assert!(view.painted_grid.get().is_none());
            });
            let link = owner.read(cx).pressed_link(at, cx).unwrap();
            assert_eq!(owner.read(cx).click_visibility(&link, window, cx), Ok(()));
            window.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    position: at,
                    button: MouseButton::Left,
                    modifiers: Modifiers::none(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            assert!(owner.read(cx).link_press.is_none());
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    position: at,
                    button: MouseButton::Left,
                    modifiers: Modifiers::none(),
                    click_count: 1,
                }),
                cx,
            );
        });
        settle(h.cx);
        redraw(h.cx);
        assert_eq!(h.cx.opened_url(), None);
        h.rest_on(at);
        assert_eq!(h.disclosure_shown(), (true, false));
        h.click_at(at);
        assert_eq!(h.cx.opened_url().as_deref(), Some(target));
    });
}

/// A single span per row loses the second piece. A single bounding span also makes hidden cells look clickable.
/// Even the final space in an otherwise visible run must stay bare when it pads a wide wrap.
#[test]
fn a_wrapped_hyperlink_underlines_every_visible_stretch() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let uri = "https://example.com/";
        let hidden = farhelm_grid_model::style_flags::HIDDEN;
        h.attach_rows(
            serde_json::json!([
                [0,{"w":true,"p":true,"r":[[74,4,"abc ",[0,-1,-1],0]]}],
                [1,{"w":false,"r":[[0,2,"界",[0,-1,-1],0],[2,1,"x",[hidden,-1,-1],0],
                    [3,2,"ab",[0,-1,-1],0],[5,1,"y",[0,0,-1],0],[6,2,"cd",[0,-1,-1],0]]}]
            ]),
            serde_json::json!([["1", uri]]),
        );
        let owner = h.owner.clone();
        h.choose(&owner);
        let on = h.at_cell(6, 1);
        assert_eq!(h.hover_at(on).as_deref(), Some(uri));
        assert_eq!(h.disclosure_shown(), (true, true));
        assert_eq!(
            h.read(AttachedTerminal::underlined_rows),
            [(0, 74..77), (1, 0..2), (1, 3..5), (1, 6..8)]
        );
    });
}

/// The cells under the pointer and the destination stay unchanged. A new address on the preceding row must
/// still trigger a warning, and replacing it during a click must invalidate the press.
#[test]
fn a_sibling_row_rewrite_refreshes_the_hover_and_invalidates_a_press() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let uri = "https://evil.example/";
        h.attach_rows(
            serde_json::json!([
                [0,{"w":false,"r":[[0,22,"open the dashboard now",[0,-1,-1],0]]}],
                [1,{"w":false,"r":[[0,4,"here",[0,-1,-1],0]]}]
            ]),
            serde_json::json!([["1", uri]]),
        );
        let owner = h.owner.clone();
        h.choose(&owner);
        let on = h.at_cell(2, 1);
        assert_eq!(h.hover_at(on).as_deref(), Some(uri));
        assert_eq!(h.disclosure_shown(), (true, false));
        h.relabel_hyperlink("https://bank.example/x", uri, 2);
        redraw(h.cx);
        assert_eq!(h.disclosure_shown(), (true, true));
        h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert!(h.read(|owner, _| owner.link_press.is_some()));
        h.relabel_hyperlink("open the dashboard now", uri, 3);
        h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.cx.opened_url(), None);
        redraw(h.cx);
        assert_eq!(h.disclosure_shown(), (true, false));
        h.click_at(on);
        assert_eq!(h.cx.opened_url().as_deref(), Some(uri));
    });
}

/// The refusal's advice has to work: after a refused click, hovering again brings the display back and a click then
/// opens. Until the pointer moves, the display stays away, so it does not sit over the explanation, which a press
/// elsewhere then clears. Once, a refusal kept every display away until the next press, so hovering again showed
/// nothing and the next click was refused too; and once, a move to another cell of the same link did not count,
/// since nothing redraws for it. Specified: no display while the pointer stays put; a bare move to another cell of the
/// link, with no other cause for a frame, shows it; a click then opens.
#[gpui::test]
fn hovering_again_after_a_refusal_shows_the_display_and_a_click_opens(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink_on(CLEAR_ROW, "click here", "https://example.com/page");
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(2, CLEAR_ROW);
    h.rest_on(on);
    h.cx.update(|_, cx| {
        let shown = owner.read(cx).disclosure.as_ref().unwrap().drawn.clone();
        let mut panel = shown.get().expect("the display was drawn");
        panel.bounds.origin.y = panel.area.bottom() - px(4.);
        shown.set(Some(panel));
    });
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), None, "the premise: the click is refused");
    redraw(h.cx);
    assert_eq!(
        h.disclosure_shown(),
        (false, false),
        "no display while the pointer stays put"
    );
    let next = h.at_cell(3, CLEAR_ROW);
    h.cx.simulate_mouse_move(next, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "hovering again, within the link, shows the display"
    );
    h.click_at(next);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some("https://example.com/page"),
        "and a click opens"
    );
}

/// Escape with focus outside the terminal closes the display (the layer manager's Escape rule for a popover); the
/// display must then stay closed while the pointer rests, or it reopens at once and the Escape does nothing visible.
/// Once, it did. Specified: a display put away with no press, by the layer manager's own Escape dismissal
/// (`layers::dismiss_top`, which Escape with focus outside the terminal calls), stays gone through further frames;
/// moving the pointer to another cell of the link shows it again, with no other cause for a frame.
#[gpui::test]
fn a_display_closed_without_a_press_stays_closed_until_the_pointer_moves(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink("click here", "https://example.com/page");
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "the premise: the display shows"
    );
    h.cx.update(|window, cx| {
        assert!(
            layers::dismiss_top(window, cx),
            "the premise: Escape put a layer away"
        );
    });
    settle(h.cx);
    redraw(h.cx);
    settle(h.cx);
    redraw(h.cx);
    assert_eq!(
        h.disclosure_shown(),
        (false, false),
        "closed, it stays closed"
    );
    // A bare move, no forced frame: within one link, nothing but the terminal itself asks for one.
    let next = h.at_cell(3, 0);
    h.cx.simulate_mouse_move(next, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "hovering again shows it"
    );
}

/// Why: a hyperlink's text need not match where it goes, so a click with its display put away must still open nothing
/// (R-7RPY1). The display fitted the window, so telling the user to enlarge it, as Farhelm once did, helps nobody.
///
/// Spec: a hyperlink's display is shown in full and then put away by the layer manager's Escape dismissal. A click
/// without moving the pointer opens nothing and says to hover again, and so does a second one.
#[gpui::test]
fn a_click_after_escape_put_the_display_away_says_to_hover_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink("click here", "https://example.com/page");
    h.choose(&h.owner.clone());
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    assert_eq!(
        h.link_visibility(on),
        Ok(()),
        "the premise: a click would count"
    );
    h.cx.update(|window, cx| {
        assert!(
            layers::dismiss_top(window, cx),
            "the premise: Escape put a layer away"
        );
    });
    settle(h.cx);
    redraw(h.cx);
    assert_eq!(
        h.disclosure_shown(),
        (false, false),
        "the premise: the display is gone"
    );
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), None, "nothing opens");
    assert_eq!(
        test_support::label(h.cx, "terminal-link-refusal").as_deref(),
        Some(NOT_SHOWN)
    );
    h.assert_repeat_click_refused(on, NOT_SHOWN);
}

impl Harness<'_> {
    /// What the view shows of the link under view cell `cell`, as (link found, underlined rows, pointing hand,
    /// destination display), together with the program hyperlink the grid model itself finds at that cell, by its
    /// target: the premise that the pointer really is over a hyperlink's cells.
    pub(in crate::terminal) fn link_under(
        &mut self,
        cell: (u16, u16),
    ) -> (bool, bool, bool, bool, Option<String>) {
        let at = self.at_cell(cell.0, cell.1);
        self.rest_on(at);
        let (found, underlined, pointer, model) = self.read(|owner, cx| {
            let view = owner.committed.as_ref().unwrap().read(cx);
            assert_eq!(
                view.hover_cell(),
                Some(cell),
                "the premise: the pointer rests there"
            );
            let model = view
                .line_at_row(cell.1)
                .and_then(|line| view.model.link_at(Position { line, col: cell.0 }))
                .filter(|link| matches!(link.kind, LinkKind::Osc { .. }))
                .map(|link| link.uri);
            (
                view.hovered_link().is_some(),
                !view.underlined_rows().is_empty(),
                owner.points_at_link(cx),
                model,
            )
        });
        let (shown, _) = self.disclosure_shown();
        (found, underlined, pointer, shown, model)
    }
}

/// R-017WP: a program's hyperlink whose target is not a web address is inert. Its target is whatever the program
/// sent under a label the program chose, so a `file://` hyperlink (as `ls --hyperlink` prints) may no longer offer a
/// download, and no other scheme does anything either; a program reporting the mouse must still hear a press on it
/// like a press on its text. Specified: over a `file://` and an `ssh://` hyperlink, each beside a hyperlink to a web
/// address on its row, the pointer rests on the hyperlink's own cells (the grid model finds it there), but the view
/// finds no link: no underline, no pointing hand, no display; a click there opens nothing, says nothing and asks the
/// host nothing, while the web hyperlink beside it is found and shows its display (the positive control). With mouse
/// reporting on, a press and release on the inert hyperlink reach the program, while one on the web hyperlink is
/// withheld and opens it.
#[gpui::test]
fn a_hyperlink_that_is_not_a_web_address_is_inert(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let run = |col: usize, text: &str, link: usize| {
        serde_json::json!([col, text.chars().count(), text, [0, -1, -1], link])
    };
    h.attach_rows(
        serde_json::json!([
            [0, {"w":false,"r":[run(0, "notes.txt", 0), run(10, "docs", 2)]}],
            [1, {"w":false,"r":[run(0, "build-box", 1), run(10, "docs", 2)]}]
        ]),
        serde_json::json!([
            ["file", "file:///home/user/notes.txt"],
            ["ssh", "ssh://build-box/work"],
            ["web", "https://example.com/docs"]
        ]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    for (row, uri) in [
        (0, "file:///home/user/notes.txt"),
        (1, "ssh://build-box/work"),
    ] {
        assert_eq!(
            h.link_under((11, row)),
            (
                true,
                true,
                true,
                true,
                Some("https://example.com/docs".to_owned())
            ),
            "row {row}: the web hyperlink beside it is a link with its display"
        );
        assert_eq!(
            h.link_under((3, row)),
            (false, false, false, false, Some(uri.to_owned())),
            "{uri}: over its cells, yet no link, underline, hand or display"
        );
        let inert = h.at_cell(3, row);
        h.click_at(inert);
        assert_eq!(h.cx.opened_url(), None, "{uri}: nothing opens");
        assert!(
            h.cx.debug_bounds("terminal-link-refusal").is_none(),
            "{uri}: nothing is said"
        );
        assert!(
            h.transfers.take().is_empty(),
            "{uri}: nothing is asked of the host"
        );
    }

    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    let presses = |sent: Vec<(GridInput, bool)>| -> Vec<MouseEventKind> {
        sent.into_iter()
            .filter_map(|(input, _)| match input {
                GridInput::Mouse { kind, .. } => Some(kind),
                _ => None,
            })
            .filter(|kind| matches!(kind, MouseEventKind::Down | MouseEventKind::Up))
            .collect()
    };
    for row in [0, 1] {
        let inert = h.at_cell(3, row);
        h.click_at(inert);
        assert_eq!(
            presses(h.sent()),
            [MouseEventKind::Down, MouseEventKind::Up],
            "row {row}: the program heard the press and the release"
        );
    }
    let web = h.at_cell(11, 0);
    h.rest_on(web);
    drop(h.sent());
    h.click_at(web);
    assert_eq!(
        presses(h.sent()),
        [],
        "the web hyperlink's press is withheld"
    );
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some("https://example.com/docs")
    );
}

// ---- Tunnels to a remote host's loopback ---------------------------------------------------------------------------

/// A dev server's address as a remote program prints it.
const LOOPBACK_LINE: &str = "serving http://localhost:5173/app?x=1";
const LOOPBACK_URL: &str = "http://localhost:5173/app?x=1";

/// The hint the display carries for [`LOOPBACK_URL`] on the host the fake helm names.
const LOOPBACK_HINT: &str = "This is port 5173 on build-box, not on this Mac. ⌘-click to open it through a tunnel. A \
                             plain click opens it on this Mac.";

/// Cmd, as the Mac's ⌘ key is held for a click.
fn cmd() -> Modifiers {
    Modifiers {
        platform: true,
        ..Modifiers::none()
    }
}

impl Harness<'_> {
    /// Decide the tunnel offer as the Mac app does, whatever machine runs the test.
    fn on_a_mac(&mut self) {
        let owner = self.owner.clone();
        self.cx.update(|_, cx| {
            owner.update(cx, |owner, _| owner.set_platform(Platform::Mac));
        });
    }

    /// Answer the one command the terminal has sent, which must be its tunnel read, as a helm whose session runs on
    /// the host `build-box`, remote when `available`.
    fn answer_tunnel_read(&mut self, available: bool) {
        let commands = self.helm.commands();
        assert_eq!(
            commands
                .iter()
                .map(|command| (command.method, command.path.as_str()))
                .collect::<Vec<_>>(),
            [(farhelm_helm_client::Method::Get, "/api/sessions/s1/tunnels")],
            "the premise: the terminal read its session's tunnels once"
        );
        self.helm.reply(
            commands[0].id,
            200,
            Some(serde_json::json!({
                "available": available,
                "host_name": "build-box",
                "consent": false,
                "tunnels": [],
            })),
        );
        settle(self.cx);
        redraw(self.cx);
    }

    /// The tunnel hint the open destination display carries, as a screen reader reads it.
    fn hint(&mut self) -> Option<String> {
        self.read(|owner, _| {
            owner
                .disclosure
                .as_ref()
                .and_then(|shown| shown.hint.as_ref())
                .map(|hint| hint.accessible_name().to_string())
        })
    }

    /// Push the shared tunnel consent preference as the helm does.
    fn tunnel_consent(&mut self, given: bool) {
        self.helm
            .push(farhelm_proto::ui_channel::CollectionChanges {
                collection: farhelm_proto::ui_channel::Collection::Preferences,
                meta: test_support::meta(&[farhelm_proto::ui_channel::PREFERENCES_KEY]),
                upsert: vec![farhelm_proto::ui_channel::KeyedEntry {
                    key: farhelm_proto::ui_channel::PREFERENCES_KEY.into(),
                    value: serde_json::json!({ "tunnel_consent": given }),
                }],
                remove: Vec::new(),
            });
        settle(self.cx);
    }

    /// A press and release at `at` with `modifiers` held, the pointer at rest there already.
    pub(in crate::terminal) fn click_with(&mut self, at: Point<Pixels>, modifiers: Modifiers) {
        self.cx
            .simulate_mouse_down(at, MouseButton::Left, modifiers);
        self.cx.simulate_mouse_up(at, MouseButton::Left, modifiers);
        settle(self.cx);
    }
}

/// R-EAST9: in the Mac app, a loopback address printed in a remote session's terminal shows a
/// display naming the port and host and saying a plain click still opens it on this Mac, which a printed address
/// otherwise never gets. Specified: hovering it reads the session's tunnels once; once the helm says the host is
/// remote, the display shows with the old app's hint, and a plain click opens the address unchanged on this Mac.
#[gpui::test]
fn a_loopback_address_in_a_remote_session_offers_a_tunnel_on_a_mac(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    assert_eq!(
        h.helm.commands(),
        [],
        "nothing is read before a loopback link is hovered"
    );
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    h.answer_tunnel_read(true);
    assert_eq!(
        h.disclosure_shown(),
        (true, false),
        "a display, for a printed address"
    );
    assert_eq!(h.hint().as_deref(), Some(LOOPBACK_HINT));
    assert!(
        h.cx.debug_bounds(tunnels::HINT_ID).is_some(),
        "and the hint is drawn"
    );
    test_support::show_next_frame(h.cx);
    h.click_with(on, Modifiers::none());
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some(LOOPBACK_URL),
        "a plain click opens it here"
    );
    assert_eq!(h.helm.commands(), [], "and asks the helm nothing");
}

/// Why this matters: a remote session's localhost address gets a display only for its tunnel hint, and the second click
/// of a double-click arrived with that display closed. The page had just opened, and the terminal then said the link
/// couldn't be opened (R-MMYJW).
///
/// Specified: with the program taking the mouse, a double-click on such an address, the display shown before it, opens
/// the address on this Mac with its first click; its second opens nothing and explains nothing. Another address is
/// opened before a further second click to show that one opens nothing. (Without mouse reporting the second press
/// selects a word, which always kept it from opening.)
#[gpui::test]
fn a_double_click_on_a_remote_localhost_link_opens_it_once(cx: &mut TestAppContext) {
    let none = Modifiers::none();
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_showing(&format!("{LOOPBACK_LINE} and {OTHER_URL}"));
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    let (on, other) = (h.at_cell(12, 0), h.at_cell(45, 0));
    h.rest_on(on);
    h.answer_tunnel_read(true);
    test_support::show_next_frame(h.cx);
    assert!(h.disclosure_shown().0, "the premise: the display is shown");
    h.nth_click_at(on, 1, none);
    assert_eq!(h.cx.opened_url().as_deref(), Some(LOOPBACK_URL));
    h.nth_click_at(on, 2, none);
    assert_eq!(
        test_support::label(h.cx, "terminal-link-refusal"),
        None,
        "nothing went wrong, so nothing is explained"
    );

    h.click_at(other);
    assert_eq!(h.cx.opened_url().as_deref(), Some(OTHER_URL));
    h.rest_on(on);
    h.nth_click_at(on, 2, none);
    assert_eq!(h.cx.opened_url().as_deref(), Some(OTHER_URL));
    assert_eq!(h.helm.commands(), [], "and no tunnel was asked for");
}

/// Why this matters: a refused link is held back until the pointer moves, but what the refusal was about can pass
/// before then. If a later click of the same series could then open the link, a double-click would open it at a moment
/// the user can't tell, and a triple-click twice (R-MMYJW).
///
/// Specified: a click on a localhost address before the helm has said where it leads is refused; once the answer says
/// that it leads to this Mac, the later clicks of that series open nothing and are refused with an explanation as well,
/// and a new click opens it. With mouse reporting on and off.
#[gpui::test]
fn a_repeated_click_never_opens_a_link_that_was_just_refused(cx: &mut TestAppContext) {
    let none = Modifiers::none();
    for reporting in ["off", "click"] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.on_a_mac();
        h.attach_showing(LOOPBACK_LINE);
        h.fake().output(mouse_mode(reporting));
        settle(h.cx);
        let owner = h.owner.clone();
        h.choose(&owner);
        let on = h.at_cell(12, 0);
        h.rest_on(on);
        h.nth_click_at(on, 1, none);
        assert!(
            test_support::label(h.cx, "terminal-link-refusal").is_some(),
            "the premise: the click came before the answer and was refused"
        );
        h.answer_tunnel_read(false);
        for count in [2, 3] {
            h.nth_click_at(on, count, none);
            assert_eq!(h.cx.opened_url(), None, "{reporting}: press {count}");
            assert_eq!(
                test_support::label(h.cx, "terminal-link-refusal").as_deref(),
                Some(tunnels::DESTINATION_CHANGED),
                "{reporting}: press {count} is explained"
            );
        }
        h.nth_click_at(on, 1, none);
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some(LOOPBACK_URL),
            "{reporting}: a new click opens it"
        );
        app.quit();
    }
}

/// Off a Mac there is no tunnel to offer, so the terminal does not even ask the helm about one. Specified: with the
/// platform decided as Linux, hovering a loopback address sends nothing and shows no display.
#[gpui::test]
fn off_a_mac_a_loopback_address_reads_nothing_and_shows_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let owner = h.owner.clone();
    h.cx.update(|_, cx| owner.update(cx, |owner, _| owner.set_platform(Platform::Linux)));
    h.attach_showing(LOOPBACK_LINE);
    h.choose(&owner);
    let at = h.at_cell(12, 0);
    h.rest_on(at);
    assert_eq!(h.helm.commands(), [], "nothing is read");
    assert_eq!(h.disclosure_shown(), (false, false));
}

/// A local session's loopback address is this Mac's own, so a plain click is already right and there is nothing to
/// offer. Once the helm answers `available: false`, hovering shows no display and even Cmd-click opens directly.
#[gpui::test]
fn a_local_sessions_loopback_address_gets_no_offer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let at = h.at_cell(12, 0);
    h.rest_on(at);
    h.answer_tunnel_read(false);
    assert_eq!(h.disclosure_shown(), (false, false));
    h.click_with(at, cmd());
    assert_eq!(h.cx.opened_url().as_deref(), Some(LOOPBACK_URL));
    assert_eq!(h.helm.commands(), []);
}

/// With the link choice that leaves clicks to the program, Farhelm opens nothing on a click, tunnel or not, so the
/// hint would promise something a click does not do. Specified: under "program" a remote session's loopback address
/// gets no hint and no display. Even if the preference changes with the button down, the program keeps its click.
#[gpui::test]
fn no_tunnel_is_offered_when_the_program_owns_clicks(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.link_click("program");
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let at = h.at_cell(12, 0);
    h.rest_on(at);
    h.answer_tunnel_read(true);
    assert_eq!(h.hint(), None);
    assert_eq!(h.disclosure_shown(), (false, false));
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    assert_eq!(h.hovered().as_deref(), Some(LOOPBACK_URL));
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    h.link_click("intercept");
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [
            report(MouseEventKind::Down, 0, (12, 0)),
            report(MouseEventKind::Up, 0, (12, 0))
        ]
    );
    assert_eq!(h.cx.opened_url(), None);
    assert!(h.cx.debug_bounds("terminal-link-refusal").is_none());
    assert_eq!(h.helm.commands(), []);
}

/// R-Z0J91: "Before the first tunnel opens, the user must accept R-NM54E's warning", consent being a shared helm
/// preference that is off until accepted; and the helm, not the app, opens the browser at the tunnel's own address.
/// A Cmd-click without consent asks above the approval cards and sends nothing. The dialog exposes the whole
/// warning to a screen reader before Allow. Allow saves `tunnel_consent: true`, and once that is saved the link
/// goes to the helm's open route as printed. Nothing opens in the app, and the tunnels are read again after the
/// open answers.
#[gpui::test]
fn a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    h.answer_tunnel_read(true);
    test_support::show_next_frame(h.cx);
    h.click_with(on, cmd());
    assert!(
        h.cx.debug_bounds("prompt").is_some(),
        "the warning asks first"
    );
    let raised =
        h.cx.update(|window, cx| crate::layers::top_is_above_approval_region(window, cx));
    assert!(raised, "with its box drawn above the approval cards");
    assert_eq!(
        h.helm.commands(),
        [],
        "and nothing is sent before it is answered"
    );
    tunnels::assert_accessible_warning(h.cx);
    click(h.cx, "prompt-confirm");
    let save = h.helm.commands();
    assert_eq!(
        save.iter()
            .map(|c| (c.method, c.path.as_str(), c.body.clone()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Put,
            "/api/preferences",
            Some(serde_json::json!({ "tunnel_consent": true }))
        )],
        "Allow saves consent"
    );
    h.helm.reply(save[0].id, 204, None);
    settle(h.cx);
    let open = h.helm.commands();
    assert_eq!(
        open.iter()
            .map(|c| (c.method, c.path.as_str(), c.body.clone()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/tunnels/open",
            Some(serde_json::json!({ "url": LOOPBACK_URL }))
        )],
        "then the link goes to the helm as printed"
    );
    h.helm.reply(
        open[0].id,
        200,
        Some(serde_json::json!({
            "tunnel": { "id": "t1", "local_port": 54321, "remote_port": 5173 },
            "url": "http://127.0.0.1:54321/app?x=1",
        })),
    );
    settle(h.cx);
    assert_eq!(
        h.cx.opened_url(),
        None,
        "the helm opened the browser, not the app"
    );
    assert_eq!(
        h.helm
            .commands()
            .iter()
            .map(|c| (c.method, c.path.clone()))
            .collect::<Vec<_>>(),
        [(
            farhelm_helm_client::Method::Get,
            "/api/sessions/s1/tunnels".to_string()
        )],
        "and the tunnels are read again"
    );
    assert!(
        h.cx.debug_bounds(tunnels::NOTICE_ID).is_none(),
        "nothing failed"
    );
}

/// The warning is a real choice: declining it must leave everything as it was, and say nothing, since nothing failed.
/// Specified: Cancel sends nothing and shows no notice.
#[gpui::test]
fn declining_the_warning_opens_nothing_and_says_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    h.answer_tunnel_read(true);
    test_support::show_next_frame(h.cx);
    h.click_with(on, cmd());
    click(h.cx, "prompt-cancel");
    assert_eq!(h.helm.commands(), []);
    assert_eq!(h.cx.opened_url(), None);
    assert!(h.cx.debug_bounds(tunnels::NOTICE_ID).is_none());
}

/// Once consent is given (here or elsewhere: it is a shared preference), Cmd-click opens at once; a refusal is
/// shown with the port and host in a notice that stays until dismissed. Only Cmd alone means a tunnel: with another
/// modifier the click opens the address as printed, as a plain click does. Specified: with consent pushed, Cmd-click
/// sends the open with no warning; the helm's refusal shows in the notice; Dismiss puts it away; Cmd+Shift opens the
/// address in the app.
#[gpui::test]
fn with_consent_a_cmd_click_opens_at_once_and_a_refusal_shows_until_dismissed(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.tunnel_consent(true);
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    h.answer_tunnel_read(true);
    test_support::show_next_frame(h.cx);
    h.click_with(on, cmd());
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "no warning once consent is given"
    );
    let open = h.helm.commands();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].path, "/api/sessions/s1/tunnels/open");
    h.helm.reply(
        open[0].id,
        409,
        Some(serde_json::json!("Farhelm is shutting down")),
    );
    settle(h.cx);
    assert!(
        h.cx.debug_bounds(tunnels::NOTICE_ID).is_some(),
        "the refusal shows"
    );
    assert_eq!(
        h.tunnel_notice().as_deref(),
        Some("Couldn't open port 5173 on build-box: Farhelm is shutting down"),
        "the target precedes the refusal"
    );
    let reread = h.helm.commands();
    assert_eq!(reread.len(), 1);
    assert_eq!(
        reread[0].path, "/api/sessions/s1/tunnels",
        "the premise: the re-read"
    );
    h.helm.reply(
        reread[0].id,
        200,
        Some(serde_json::json!({"available": true, "host_name": "build-box", "consent": true, "tunnels": []})),
    );
    settle(h.cx);
    assert!(
        h.cx.debug_bounds(tunnels::NOTICE_ID).is_some(),
        "a successful read after it leaves it up"
    );
    // The pointer goes to the button, leaving the link and so its display, which would otherwise cover the notice.
    let dismiss = test_support::center(h.cx, "terminal-tunnel-notice-dismiss");
    h.rest_on(dismiss);
    click(h.cx, "terminal-tunnel-notice-dismiss");
    settle(h.cx);
    redraw(h.cx);
    assert!(
        h.cx.debug_bounds(tunnels::NOTICE_ID).is_none(),
        "Dismiss puts it away"
    );
    let shift = Modifiers {
        shift: true,
        ..cmd()
    };
    let at = h.at_cell(13, 0);
    h.rest_on(at);
    test_support::show_next_frame(h.cx);
    h.click_with(at, shift);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some(LOOPBACK_URL),
        "Cmd+Shift opens it as printed"
    );
    assert_eq!(h.helm.commands(), []);
}

impl Harness<'_> {
    /// A session whose last open the helm refused, with consent withdrawn since, so the next Cmd-click asks the warning
    /// again. The link is a few rows down, where the refusal's notice doesn't cover it. Leaves the warning up.
    fn warned_again_after_a_refused_open(&mut self) {
        self.on_a_mac();
        self.tunnel_consent(true);
        self.attach_rows(
            serde_json::json!([[6, text_row(LOOPBACK_LINE, false)]]),
            serde_json::json!([]),
        );
        let owner = self.owner.clone();
        self.choose(&owner);
        let on = self.at_cell(12, 6);
        self.rest_on(on);
        self.answer_tunnel_read(true);
        test_support::show_next_frame(self.cx);
        self.click_with(on, cmd());
        let open = self.open_sent();
        let refusal = serde_json::json!("Farhelm is shutting down");
        self.helm.reply(open, 409, Some(refusal));
        settle(self.cx);
        self.answer_tunnel_read(true);
        self.tunnel_consent(false);
        self.answer_tunnel_read(true);
        test_support::show_next_frame(self.cx);
        self.assert_refusal_kept();
        self.click_with(on, cmd());
        let asks = self.cx.debug_bounds("prompt").is_some();
        assert!(asks, "the premise: the warning asks again");
        self.assert_refusal_kept();
    }

    /// The one command sent since the last look was an open; its id.
    fn open_sent(&mut self) -> u64 {
        let post = farhelm_helm_client::Method::Post;
        test_support::one_command(&mut self.helm, post, "/api/sessions/s1/tunnels/open").0
    }

    fn assert_refusal_kept(&mut self) {
        let shown = self.drawn_tunnel_notice();
        assert_eq!(
            shown.as_deref(),
            Some("Couldn't open port 5173 on build-box: Farhelm is shutting down")
        );
    }
}

/// Why this matters: a failure stays until it is dismissed or the next open starts (R-G4KWT). Cmd-click used to put it
/// away before the warning was answered, so cancelling lost a message nobody had dismissed
/// (`trailing-tunnel-open-clears-failures-before-consent`).
///
/// Specification: with a refused open's notice up and consent withdrawn, a Cmd-click asks the warning and Cancel
/// answers it. The notice stays through both, and nothing is sent.
#[gpui::test]
fn a_cancelled_warning_keeps_the_last_tunnel_failure(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.warned_again_after_a_refused_open();
    click(h.cx, "prompt-cancel");
    h.assert_refusal_kept();
    assert_eq!(h.helm.commands(), []);
}

/// The other answer to the same warning. Specification: after Allow the notice stays while the consent save is out, and
/// goes when the save is stored and the open is sent.
#[gpui::test]
fn an_allowed_open_puts_the_last_tunnel_failure_away_once_it_is_sent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.warned_again_after_a_refused_open();
    click(h.cx, "prompt-confirm");
    let put = farhelm_helm_client::Method::Put;
    let (save, _) = test_support::one_command(&mut h.helm, put, "/api/preferences");
    h.assert_refusal_kept();
    h.helm.reply(save, 204, None);
    settle(h.cx);
    h.open_sent();
    assert_eq!(h.drawn_tunnel_notice(), None);
}

/// A printed loopback address with a tunnel hint is disclosed like a program's hyperlink, so its display is a
/// safeguard too: the hint is what tells the user a plain click reaches this Mac rather than the remote host, and the
/// old app refused a click on such an address, raw or tunneled, while its display was not fully visible. Specified:
/// with the display faked as having run past the window's edge, a plain click opens nothing and explains why, and a
/// Cmd-click asks no warning and sends nothing.
#[gpui::test]
fn a_hinted_address_whose_display_is_not_fully_visible_is_refused(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_rows(
        serde_json::json!([[CLEAR_ROW, text_row(LOOPBACK_LINE, false)]]),
        serde_json::json!([]),
    );
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(12, CLEAR_ROW);
    h.rest_on(on);
    h.answer_tunnel_read(true);
    let off_screen = |h: &mut Harness<'_>| {
        test_support::show_next_frame(h.cx);
        let owner = h.owner.clone();
        h.cx.update(|_, cx| {
            let shown = owner.read(cx).disclosure.as_ref().unwrap().drawn.clone();
            let mut panel = shown.get().expect("the display was drawn");
            panel.bounds.origin.y = panel.area.bottom() - px(4.);
            shown.set(Some(panel));
        });
    };
    off_screen(&mut h);
    h.click_with(on, Modifiers::none());
    assert_eq!(h.cx.opened_url(), None, "a plain click opens nothing");
    assert!(
        h.cx.debug_bounds("terminal-link-refusal").is_some(),
        "and says why"
    );
    let back = h.at_cell(13, CLEAR_ROW);
    h.rest_on(back);
    off_screen(&mut h);
    h.click_with(back, cmd());
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "a Cmd-click asks nothing"
    );
    assert!(
        h.cx.debug_bounds("terminal-link-refusal").is_some(),
        "and is refused, saying why"
    );
    assert_eq!(h.helm.commands(), [], "and sends nothing");
}

/// A modifier-click opens a remote loopback tunnel only with the same visible disclosure as an ordinary open.
/// A blocking surface over the hint must refuse before sending a tunnel request or opening the browser.
#[gpui::test]
fn a_covered_tunnel_hint_refuses_the_modified_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    let panel = test_support::bounds(h.cx, "terminal-link-disclosure");
    h.cover_at(panel.center(), false);
    let cover = test_support::bounds(h.cx, "terminal-test-cover");
    assert!(panel.intersects(&cover) && !cover.contains(&on));
    h.click_with(on, cmd());
    let commands = h.helm.commands();
    assert!(
        commands.is_empty(),
        "the click makes no request: {commands:?}"
    );
    assert_eq!(h.cx.opened_url(), None);
    assert_eq!(
        test_support::label(h.cx, "terminal-link-refusal").as_deref(),
        Some(
            "Can't open link: the link preview is covered by another panel. Move the pointer and hover again."
        )
    );
}

impl Harness<'_> {
    /// Stop with the printed address's first hint painted. Consent is already given so an admitted
    /// Cmd-click would reach the helm immediately.
    fn draw_tunnel_offer(&mut self) -> Point<Pixels> {
        self.on_a_mac();
        self.tunnel_consent(true);
        self.attach_showing(LOOPBACK_LINE);
        let owner = self.owner.clone();
        self.choose(&owner);
        let on = self.at_cell(12, 0);
        self.rest_on(on);
        self.answer_tunnel_read(true);
        assert_eq!(
            self.hint().as_deref(),
            Some(LOOPBACK_HINT),
            "the premise: a tunnel is offered"
        );
        on
    }

    /// Check the actual link at the press point without closing the panel or advancing the frame.
    fn link_visibility(&mut self, on: Point<Pixels>) -> Result<(), Hidden> {
        let owner = self.owner.clone();
        self.cx.update(|window, cx| {
            let owner = owner.read(cx);
            let link = owner
                .pressed_link(on, cx)
                .expect("the press lands on the link");
            owner.click_visibility(&link, window, cx)
        })
    }

    /// Presentation alone must make the offer eligible. A missing or clipped panel would give the
    /// same early refusal but would still fail the second check.
    fn tunnel_offered(&mut self) -> Point<Pixels> {
        let on = self.draw_tunnel_offer();
        assert_eq!(self.link_visibility(on), Err(Hidden::Unpresented));
        test_support::show_next_frame(self.cx);
        assert_eq!(self.link_visibility(on), Ok(()));
        on
    }

    /// A press can close the panel before it reaches the screen. Running the presentation callback
    /// before release must leave the refusal in force for both printed addresses and program links.
    fn assert_early_press_refused(&mut self, on: Point<Pixels>, modifiers: Modifiers) {
        assert!(
            self.cx.debug_bounds("terminal-link-disclosure").is_some(),
            "the premise: the panel is drawn"
        );
        assert_eq!(self.link_visibility(on), Err(Hidden::Unpresented));
        self.cx
            .simulate_mouse_down(on, MouseButton::Left, modifiers);
        assert!(self.read(|owner, _| owner.link_press.is_some()));
        test_support::show_next_frame(self.cx);
        self.cx.simulate_mouse_up(on, MouseButton::Left, modifiers);
        settle(self.cx);
        assert_eq!(
            test_support::label(self.cx, "terminal-link-refusal").as_deref(),
            Some(NOT_SHOWN)
        );
        assert!(self.cx.debug_bounds("prompt").is_none());
        assert_eq!(self.helm.commands(), []);
        assert_eq!(self.cx.opened_url(), None);
    }

    /// The tunnel notice's words, as the helm or the app wrote them, a line per failure; `None` when it is empty.
    fn tunnel_notice(&mut self) -> Option<String> {
        self.read(|owner, cx| {
            let lines: Vec<String> = owner
                .tunnels()
                .read(cx)
                .notice(cx)
                .iter()
                .map(|line| line.accessible_name().to_string())
                .collect();
            (!lines.is_empty()).then(|| lines.join("\n"))
        })
    }
}

/// Only Cmd alone means a tunnel (the old app's rule): Cmd with Control, Option or fn has other meanings or none, and
/// a click that is not the tunnel gesture opens the address as printed, as the hint says a plain click does.
/// Specified: Cmd+Control, Cmd+Option and Cmd+fn send the helm nothing and ask no warning; the address opens as
/// printed.
#[gpui::test]
fn cmd_with_another_modifier_is_not_the_tunnel_gesture(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    for (name, modifiers) in [
        (
            "control",
            Modifiers {
                control: true,
                ..cmd()
            },
        ),
        ("option", Modifiers { alt: true, ..cmd() }),
        (
            "fn",
            Modifiers {
                function: true,
                ..cmd()
            },
        ),
    ] {
        // Each click closes the display. The next one needs the new display to have appeared.
        test_support::show_next_frame(h.cx);
        h.click_with(on, modifiers);
        assert_eq!(h.helm.commands(), [], "Cmd+{name} sends the helm nothing");
        assert!(h.cx.debug_bounds("prompt").is_none(), "nor asks anything");
        assert!(
            h.cx.debug_bounds("terminal-link-refusal").is_none(),
            "and the click went through, as a plain one does"
        );
    }
    // The test platform keeps only the last address opened, so this shows that the clicks opened the address as
    // printed, not that each did; the helm hearing nothing of any of them is the point.
    assert_eq!(h.cx.opened_url().as_deref(), Some(LOOPBACK_URL));
}

/// The old app ran one tunnel action at a time and said so when a second came; a second open sent while the first
/// is out would race it for the same listener. Specified: a Cmd-click while the session's open is still in flight
/// sends nothing more and shows "Another tunnel action is still waiting".
#[gpui::test]
fn a_second_open_while_one_is_in_flight_says_so(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    h.click_with(on, cmd());
    assert_eq!(
        h.helm.commands().len(),
        1,
        "the premise: the first open is out"
    );
    test_support::show_next_frame(h.cx);
    h.click_with(on, cmd());
    assert_eq!(h.helm.commands(), [], "no second open");
    assert_eq!(
        h.tunnel_notice().as_deref(),
        Some("Another tunnel action is already in progress")
    );
}

/// Allow is only half the answer: if the helm refuses to store consent, no tunnel may open, and the user must hear
/// why where they gave it (R-GYPW2, R-0GZCQ): the warning is fallible, so the refusal shows inside it rather than in
/// the terminal's tunnel notice after the warning has gone. Specified: a refused consent save leaves the warning up
/// with the helm's words inside it, sends no open and puts nothing in the notice.
#[gpui::test]
fn a_refused_consent_save_shows_why_in_the_warning_and_opens_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    h.answer_tunnel_read(true);
    test_support::show_next_frame(h.cx);
    h.click_with(on, cmd());
    click(h.cx, "prompt-confirm");
    let save = h.helm.commands();
    assert_eq!(save.len(), 1);
    assert_eq!(
        save[0].path, "/api/preferences",
        "the premise: Allow's consent save"
    );
    h.helm.reply(
        save[0].id,
        500,
        Some(serde_json::json!("the store is read-only")),
    );
    settle(h.cx);
    assert_eq!(h.helm.commands(), [], "no open");
    assert!(
        h.cx.debug_bounds("prompt").is_some(),
        "the warning stays up"
    );
    assert_eq!(
        test_support::label(h.cx, tunnels::CONSENT_REFUSAL_ID).as_deref(),
        Some("the store is read-only"),
        "with the helm's words inside it"
    );
    assert_eq!(h.tunnel_notice(), None, "and nothing in the notice");
}

/// A failed read must not cost the offer for as long as the terminal is open, nor be sent again every frame while
/// the pointer rests. Specified: a refused tunnel read shows in the notice; while the pointer stays on the address
/// nothing more is sent; once it has left (here to dismiss the notice, which sits over the address's row) and comes
/// back, the read is sent again, and that answer brings the hint.
#[gpui::test]
fn a_failed_tunnel_read_shows_why_and_is_tried_again_on_the_next_hover(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    let read = h.helm.commands();
    assert_eq!(read.len(), 1);
    h.helm
        .reply(read[0].id, 404, Some(serde_json::json!("no such session")));
    settle(h.cx);
    redraw(h.cx);
    assert_eq!(h.tunnel_notice().as_deref(), Some("no such session"));
    redraw(h.cx);
    redraw(h.cx);
    assert_eq!(
        h.helm.commands(),
        [],
        "not again while the pointer stays on the address"
    );
    let dismiss = test_support::center(h.cx, "terminal-tunnel-notice-dismiss");
    h.rest_on(dismiss);
    click(h.cx, "terminal-tunnel-notice-dismiss");
    settle(h.cx);
    redraw(h.cx);
    h.rest_on(on);
    h.answer_tunnel_read(true);
    assert_eq!(h.hint().as_deref(), Some(LOOPBACK_HINT));
}

/// The notice sits over the terminal's top rows, so a press on it must be the notice's alone: pressing Dismiss must
/// not also select, report a click to a program that asked for mouse reports, or open a link printed under it.
/// Specified: with mouse reporting on, clicking Dismiss puts the notice away and sends the program nothing.
#[gpui::test]
fn dismissing_the_tunnel_notice_does_not_reach_the_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let on = h.tunnel_offered();
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    h.click_with(on, cmd());
    let open = h.helm.commands();
    h.helm.reply(
        open[0].id,
        409,
        Some(serde_json::json!("Farhelm is shutting down")),
    );
    settle(h.cx);
    let reread = h.helm.commands();
    h.helm.reply(
        reread[0].id,
        200,
        Some(serde_json::json!({"available": true, "host_name": "build-box", "consent": true, "tunnels": []})),
    );
    settle(h.cx);
    redraw(h.cx);
    let _ = h.sent();
    let dismiss = test_support::center(h.cx, "terminal-tunnel-notice-dismiss");
    let grid = h.read(|owner, _| owner.grid_origin.unwrap());
    assert!(
        dismiss.y > grid.y && dismiss.x > grid.x,
        "the premise: Dismiss lies over the grid, where a press would otherwise be reported"
    );
    h.rest_on(dismiss);
    click(h.cx, "terminal-tunnel-notice-dismiss");
    settle(h.cx);
    redraw(h.cx);
    assert!(
        h.cx.debug_bounds(tunnels::NOTICE_ID).is_none(),
        "Dismiss puts it away"
    );
    assert_eq!(h.sent(), [], "and the program heard nothing of the press");
}

/// Allow can meet another preferences save still in flight (a Settings change, or an agent's preference write), and
/// the press must then say so rather than do nothing; the warning is where the user pressed, so it says so there, in a
/// save's busy words (R-NFHE1), and Allow can be pressed again once that save is done. While Allow's own save is out
/// the warning's answers are frozen, so a second Allow cannot send a second save. Specified: with an outside
/// preferences save unanswered, Allow sends nothing, the warning stays up showing "Not saved: " and the store's shared
/// reason, and the tunnel notice stays empty; after that save answers, Allow sends the consent save; a further Allow
/// while it is out sends nothing; once it is stored the warning closes and the open is sent.
#[gpui::test]
fn allow_meeting_another_preference_save_says_so_in_the_warning(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    h.answer_tunnel_read(true);
    let started = h.cx.update(|_, cx| {
        let operations = crate::session::current_operations(cx).expect("the premise: a UI session");
        let command = crate::settings::preference_command(serde_json::json!({ "compact": true }))
            .expect("the path builds");
        operations.update(cx, |operations, cx| {
            operations.start(
                &crate::operations::OpKey::preferences(),
                command,
                cx,
                |_, _| {},
            )
        })
    });
    assert!(started.is_ok(), "the premise: the outside save is out");
    let outside = h.helm.commands();
    assert_eq!(outside.len(), 1, "the premise: only the outside save");
    test_support::show_next_frame(h.cx);
    h.click_with(on, cmd());
    click(h.cx, "prompt-confirm");
    assert_eq!(h.helm.commands(), [], "Allow's save could not start");
    assert!(
        h.cx.debug_bounds("prompt").is_some(),
        "the warning stays up"
    );
    assert_eq!(
        test_support::label(h.cx, tunnels::CONSENT_REFUSAL_ID).as_deref(),
        Some("Not saved: another operation was in progress. Try again."),
        "saying why inside it"
    );
    assert_eq!(h.tunnel_notice(), None, "not in the notice");

    h.helm.reply(outside[0].id, 204, None);
    settle(h.cx);
    click(h.cx, "prompt-confirm");
    let save = h.helm.commands();
    assert_eq!(
        save.iter()
            .map(|c| (c.path.as_str(), c.body.clone()))
            .collect::<Vec<_>>(),
        [(
            "/api/preferences",
            Some(serde_json::json!({ "tunnel_consent": true }))
        )],
        "Allow again sends the consent save"
    );
    click(h.cx, "prompt-confirm");
    assert_eq!(h.helm.commands(), [], "a further Allow waits for it");
    h.tunnel_consent(true);
    let reads = h.helm.commands();
    h.helm.reply(save[0].id, 204, None);
    settle(h.cx);
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "the stored save closes the warning"
    );
    let open = h.helm.commands();
    assert_eq!(
        open.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
        ["/api/sessions/s1/tunnels/open"],
        "and the open is sent; the pushed consent's reads were {:?}",
        reads.iter().map(|c| c.path.as_str()).collect::<Vec<_>>()
    );
}

/// A printed loopback URL cannot tell the user which host is serving it. Before the read succeeds, even after a
/// failure, both plain and Cmd-click must explain the refusal and leave the browser and tunnel alone.
#[gpui::test]
fn a_loopback_click_needs_a_successful_tunnel_read(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    // Keep the address below both the notice and the click refusal so each press still lands on it.
    h.attach_rows(
        serde_json::json!([[8, text_row(LOOPBACK_LINE, false)]]),
        serde_json::json!([]),
    );
    h.choose(&h.owner.clone());
    let on = h.at_cell(12, 8);
    h.rest_on(on);
    let (read, _) = test_support::one_command(
        &mut h.helm,
        farhelm_helm_client::Method::Get,
        "/api/sessions/s1/tunnels",
    );
    for failed in [false, true] {
        if failed {
            h.helm
                .reply(read, 404, Some(serde_json::json!("no such session")));
            settle(h.cx);
            redraw(h.cx);
            assert_eq!(h.tunnel_notice().as_deref(), Some("no such session"));
            assert!(on.y > test_support::bounds(h.cx, tunnels::NOTICE_ID).bottom());
        }
        for modifiers in [Modifiers::none(), cmd()] {
            assert_eq!(h.hovered().as_deref(), Some(LOOPBACK_URL));
            assert_eq!(h.hint(), None);
            h.cx.simulate_mouse_down(on, MouseButton::Left, modifiers);
            assert!(h.read(|owner, _| owner.link_press.is_some()));
            assert!(test_support::label(h.cx, "terminal-link-refusal").is_none());
            h.cx.simulate_mouse_up(on, MouseButton::Left, modifiers);
            settle(h.cx);
            assert_eq!(
                test_support::label(h.cx, "terminal-link-refusal").as_deref(),
                Some(
                    "Farhelm couldn't tell whether the session is on this Mac. Move the pointer away and hover again."
                )
            );
            assert!(h.cx.debug_bounds("prompt").is_none());
            assert_eq!(h.helm.commands(), []);
            assert_eq!(h.cx.opened_url(), None);
        }
    }
}

/// The hint a remote loopback link carries when the helm could not open it through a tunnel, on the host the fake helm
/// names.
fn no_tunnel_hint(port: u16) -> String {
    format!(
        "This is port {port} on build-box, not on this Mac. Farhelm can't open this link through a tunnel, so \
         ⌘-click won't open it. A plain click opens it on this Mac."
    )
}

/// **Why** A browser accepts loopback addresses the helm will not tunnel. When the Mac app asked only whether a tunnel
/// was possible, those links looked like ordinary ones: a Cmd-click meant for the remote server opened whatever listens
/// on the same port of this Mac, with no warning (R-47Y29).
///
/// **Spec** In a remote session, for hyperlinks spelled loosely or on port 0, and for printed addresses on port 0 or
/// over 4096 bytes (longer than the supervisor sends a hyperlink's target, so only a printed one can be), wrapped over
/// rows: before the helm's answer Cmd-click is refused. After it the display names the port and host and says no
/// tunnel can open the link; a press before that display reached the screen is refused. Then Cmd-click is refused with
/// its own explanation, and a plain click opens the parsed address on this Mac. No click asks for consent or sends the
/// helm anything, though consent is already given.
#[gpui::test]
fn a_loopback_link_no_tunnel_can_carry_warns_and_refuses_a_cmd_click(cx: &mut TestAppContext) {
    // Three-byte characters, one cell each, take it past the limit while the terminal's search still covers it whole.
    let overlong = format!("http://localhost:5173/{}/../end", "€".repeat(1356));
    assert_eq!(overlong.len(), 4097);
    let admin = "http://localhost:5173/admin";
    for (printed, uri, port, opens) in [
        (false, " http://localhost:5173/admin", 5173, admin),
        (false, "http:localhost:5173/admin", 5173, admin),
        (false, "http://localhost:0/", 0, "http://localhost:0/"),
        (true, "http://localhost:0/", 0, "http://localhost:0/"),
        (true, overlong.as_str(), 5173, "http://localhost:5173/end"),
    ] {
        let case = format!("printed: {printed}, {:.40}", uri);
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.on_a_mac();
        h.tunnel_consent(true);
        // Every press is on row 8, below the refusal line, so that it lands on the link.
        if printed {
            let cols = usize::from(FITTED.0);
            let cells: Vec<char> = uri.chars().collect();
            // One run per cell, since the stream allows no longer run of anything but ASCII. An address of many rows
            // starts higher, so that it ends on the screen.
            let first = 8.min(usize::from(FITTED.1) - cells.len().div_ceil(cols));
            let rows: Vec<_> = cells
                .chunks(cols)
                .enumerate()
                .map(|(index, chunk)| {
                    let runs: Vec<_> = chunk
                        .iter()
                        .enumerate()
                        .map(|(col, cell)| serde_json::json!([col, 1, cell, [0, -1, -1]]))
                        .collect();
                    let wraps = (index + 1) * cols < cells.len();
                    serde_json::json!([first + index, {"w":wraps,"r":runs}])
                })
                .collect();
            h.attach_rows(serde_json::json!(rows), serde_json::json!([]));
        } else {
            h.attach_rows(
                serde_json::json!([[8, {"w":false,"r":[[0,15,"open dev server",[0,-1,-1],0]]}]]),
                serde_json::json!([["1", uri]]),
            );
        }
        h.choose(&h.owner.clone());
        let mut cells = 1..;
        let mut next = |h: &mut Harness<'_>| h.at_cell(cells.next().unwrap(), 8);
        let refusal = |h: &mut Harness<'_>| test_support::label(h.cx, "terminal-link-refusal");

        let on = next(&mut h);
        h.rest_on(on);
        assert_eq!(h.hovered().as_deref(), Some(uri), "the premise: {case}");
        h.click_with(on, cmd());
        assert!(
            refusal(&mut h)
                .is_some_and(|words| words.contains("whether the session is on this Mac")),
            "{case}"
        );
        // Also shows that the refused click sent nothing: the read is the only command there may be.
        h.answer_tunnel_read(true);

        let on = next(&mut h);
        h.draw_hover(on);
        assert_eq!(h.hint(), Some(no_tunnel_hint(port)), "{case}");
        h.assert_early_press_refused(on, Modifiers::none());

        let on = next(&mut h);
        h.rest_on(on);
        assert_eq!(h.link_visibility(on), Ok(()), "the premise: {case}");
        h.click_with(on, cmd());
        assert_eq!(
            refusal(&mut h).as_deref(),
            Some(tunnels::NO_TUNNEL),
            "{case}"
        );
        assert!(h.cx.debug_bounds("prompt").is_none(), "{case}");
        assert_eq!(h.helm.commands(), [], "{case}");
        assert_eq!(h.cx.opened_url(), None, "{case}");

        let on = next(&mut h);
        h.rest_on(on);
        h.click_with(on, Modifiers::none());
        assert_eq!(h.cx.opened_url().as_deref(), Some(opens), "{case}");
        assert_eq!(h.helm.commands(), [], "{case}");
        app.quit();
    }
}

/// The protection is only for a remote session's links on a Mac. A loosely spelled loopback link of a local session
/// already names the right machine, so refusing its Cmd-click or claiming it is on another host would be wrong. Off a
/// Mac every loopback link opens directly, a remote session's too, which is R-47Y29's accepted gap rather than the right
/// machine (no case here has a remote session off a Mac). Specified: once the helm answers that the session is local, and
/// off a Mac without asking the helm at all, the display carries no hint and Cmd-click opens the parsed address.
#[gpui::test]
fn a_loosely_spelled_loopback_link_opens_directly_where_loopback_is_right(cx: &mut TestAppContext) {
    for platform in [Platform::Mac, Platform::Linux] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let owner = h.owner.clone();
        h.cx.update(|_, cx| owner.update(cx, |owner, _| owner.set_platform(platform)));
        h.attach_hyperlink("open", "http:localhost:5173/admin");
        h.choose(&owner);
        let on = h.at_cell(1, 0);
        h.rest_on(on);
        if platform == Platform::Mac {
            h.answer_tunnel_read(false);
            test_support::show_next_frame(h.cx);
        }
        assert_eq!(h.disclosure_shown(), (true, false), "{platform:?}");
        assert_eq!(h.hint(), None, "{platform:?}");
        h.click_with(on, cmd());
        assert_eq!(
            h.cx.opened_url().as_deref(),
            Some("http://localhost:5173/admin"),
            "{platform:?}"
        );
        assert_eq!(h.helm.commands(), [], "{platform:?}");
        app.quit();
    }
}

/// The target of a program hyperlink already has a panel while the host check is outstanding. A visible URL
/// alone cannot authorize either destination, even if the panel warns that the label names another site.
#[gpui::test]
fn a_visible_osc_link_still_needs_its_loopback_host(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_hyperlink("https://bank.example/", LOOPBACK_URL);
    h.choose(&h.owner.clone());
    let on = h.at_cell(4, 0);
    h.rest_on(on);
    test_support::one_command(
        &mut h.helm,
        farhelm_helm_client::Method::Get,
        "/api/sessions/s1/tunnels",
    );
    assert_eq!(h.disclosure_shown(), (true, true));
    assert_eq!(h.hint(), None);
    h.click_with(on, cmd());
    assert!(
        test_support::label(h.cx, "terminal-link-refusal")
            .unwrap()
            .contains("whether the session is on this Mac")
    );
    assert_eq!(h.cx.opened_url(), None);
    assert!(h.cx.debug_bounds("prompt").is_none());
    assert_eq!(h.helm.commands(), []);
}

/// A printed localhost address gives no indication of which machine will serve the page. Until the
/// first hint appears, refuse both clicks even when presentation catches up before mouse up.
#[gpui::test]
fn both_clicks_need_the_first_tunnel_hint_to_have_been_shown(cx: &mut TestAppContext) {
    for modifiers in [Modifiers::none(), cmd()] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let on = h.draw_tunnel_offer();
        h.assert_early_press_refused(on, modifiers);
        app.quit();
    }
}

/// An OSC 8 panel painted before the tunnel read answered lacks the host and port. A Cmd press before the
/// repaint must be refused even though the destination is already known and the panel shows the right URL.
///
/// The harness redraws the panel when it answers the read. Set the recorded hint back to `None` and dispatch
/// the press in that same update, keeping the URL, hitbox and visibility unchanged.
#[gpui::test]
fn a_tunnel_offer_needs_its_hint_in_the_painted_osc_panel(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_hyperlink("open", LOOPBACK_URL);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(1, 0);
    h.rest_on(on);
    assert_eq!(h.disclosure_shown(), (true, false));
    assert_eq!(h.hint(), None);
    h.answer_tunnel_read(true);
    assert_eq!(h.link_visibility(on), Err(Hidden::Unpresented));
    test_support::show_next_frame(h.cx);
    assert_eq!(h.hint().as_deref(), Some(LOOPBACK_HINT));
    h.cx.update(|window, cx| {
        owner.update(cx, |owner, cx| {
            let link = owner
                .pressed_link(on, cx)
                .expect("the press lands on the hyperlink");
            assert_eq!(link.uri, LOOPBACK_URL);
            assert_eq!(owner.click_visibility(&link, window, cx), Ok(()));
            owner.disclosure.as_mut().unwrap().hint = None;
        });
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: on,
                button: MouseButton::Left,
                modifiers: cmd(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    });
    h.cx.simulate_mouse_up(on, MouseButton::Left, cmd());
    settle(h.cx);
    assert_eq!(
        test_support::label(h.cx, "terminal-link-refusal").as_deref(),
        Some(NOT_SHOWN)
    );
    assert!(h.cx.debug_bounds("prompt").is_none());
    assert_eq!(h.helm.commands(), []);
    assert_eq!(h.cx.opened_url(), None);
}

/// An OSC 8 panel can already be on screen when the helm identifies the remote host. The replacement
/// must show the tunnel hint before mouse down. A Cmd-click between its paint and presentation opens
/// neither destination, even with consent and a frame shown before release.
#[gpui::test]
fn a_presented_osc_panel_cannot_vouch_for_a_new_tunnel_hint(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.tunnel_consent(true);
    h.attach_hyperlink("open", LOOPBACK_URL);
    h.choose(&h.owner.clone());
    let on = h.at_cell(1, 0);
    h.rest_on(on);
    test_support::show_next_frame(h.cx);
    assert_eq!(h.disclosure_shown(), (true, false));
    assert_eq!(h.hint(), None);
    h.answer_tunnel_read(true);
    assert_eq!(h.hovered().as_deref(), Some(LOOPBACK_URL));
    assert_eq!(h.hint().as_deref(), Some(LOOPBACK_HINT));
    h.assert_early_press_refused(on, cmd());
}

/// An offer arriving after a Cmd press comes too late to explain the two destinations. The click must be refused
/// with an explanation even if the user has already consented to tunnels.
#[gpui::test]
fn a_tunnel_offer_arriving_mid_click_does_not_turn_it_into_a_tunnel(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.tunnel_consent(true);
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    assert_eq!(h.hovered().as_deref(), Some(LOOPBACK_URL));
    assert_eq!(h.hint(), None);
    h.cx.simulate_mouse_down(on, MouseButton::Left, cmd());
    settle(h.cx);
    assert!(h.read(|owner, _| owner.link_press.is_some()));
    h.answer_tunnel_read(true);
    h.cx.simulate_mouse_up(on, MouseButton::Left, cmd());
    settle(h.cx);
    assert!(h.cx.debug_bounds("prompt").is_none());
    assert_eq!(h.helm.commands(), [], "no tunnel");
    assert_eq!(h.cx.opened_url(), None, "no local fallback");
    assert!(
        test_support::label(h.cx, "terminal-link-refusal")
            .unwrap()
            .contains("whether the session is on this Mac")
    );
}

/// R-EAST9: the hover "preserves any OSC hyperlink mismatch warning". A program's hyperlink whose text names one site
/// while it goes to the remote host's loopback gets both: the loud warning first, the tunnel hint after it.
#[gpui::test]
fn a_lookalike_loopback_hyperlink_keeps_its_warning_and_adds_the_hint(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on_a_mac();
    h.attach_hyperlink("https://bank.example/", "http://localhost:5173/app?x=1");
    let owner = h.owner.clone();
    h.choose(&owner);
    let at = h.at_cell(4, 0);
    h.rest_on(at);
    h.answer_tunnel_read(true);
    assert_eq!(h.disclosure_shown(), (true, true), "the warning stays");
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "and the hint is added"
    );
}

// ---- The open-tunnels pill and its list ----------------------------------------------------------------------------

impl Harness<'_> {
    /// Answer the one command the terminal has sent, which must be its tunnel read, with `listed` tunnels as (id,
    /// local port, remote port) on the remote host `build-box`.
    fn answer_listing(&mut self, listed: &[(&str, u16, u16)]) {
        self.answer_listing_naming("build-box", listed);
    }

    /// [`Harness::answer_listing`], with the helm naming the session's host `host`.
    fn answer_listing_naming(&mut self, host: &str, listed: &[(&str, u16, u16)]) {
        let commands = self.helm.commands();
        assert_eq!(
            commands
                .iter()
                .map(|command| (command.method, command.path.as_str()))
                .collect::<Vec<_>>(),
            [(farhelm_helm_client::Method::Get, "/api/sessions/s1/tunnels")],
            "the premise: the terminal read its session's tunnels"
        );
        let tunnels: Vec<_> = listed
            .iter()
            .map(|(id, local, remote)| serde_json::json!({"id": id, "local_port": local, "remote_port": remote}))
            .collect();
        self.helm.reply(
            commands[0].id,
            200,
            Some(serde_json::json!({
                "available": true,
                "host_name": host,
                "consent": true,
                "tunnels": tunnels,
            })),
        );
        settle(self.cx);
        redraw(self.cx);
    }

    /// The pill's accessible name, from a fresh frame's record; `None` when no pill is drawn.
    fn pill_label(&mut self) -> Option<String> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(tunnels::PILL_ID))
            .and_then(|node| node.label.map(|label| label.to_string()))
    }
}

/// R-AJBAY: the pill lists a session's open tunnels, so its tunnels must be known as the session view opens, not only
/// once a loopback link happens to be hovered; and the listing is not pushed, so the read must not repeat on every
/// frame. Specified: a remote session's terminal sends one tunnel read as it opens, and further frames send nothing.
#[gpui::test]
fn a_remote_sessions_terminal_reads_its_tunnels_once_as_it_opens(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    h.answer_listing(&[]);
    redraw(h.cx);
    redraw(h.cx);
    assert_eq!(h.helm.commands(), [], "no second read");
    assert_eq!(h.pill_label(), None, "no pill without tunnels");
}

/// A failed open-time tunnel read must wait for the next hover of a loopback link, not go out again on every pushed
/// change: on a Mac each frame without a loopback link under the pointer re-arms the hover retry, and when that also
/// cleared what marked the open-time read as sent, every push after a failure sent another `GET` (caught by the
/// session list's exact-command tests when the GUI tests first ran on a Mac).
///
/// Spec: on a Mac, a remote session's terminal whose open-time tunnel read fails sends nothing more over several frames
/// (which re-arm the hover) and an unrelated pushed preferences change; resting on a loopback address then sends
/// exactly one read, whose answer brings the tunnel hint.
#[gpui::test]
fn a_failed_open_time_tunnel_read_waits_for_a_hover_on_a_mac(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    h.on_a_mac();
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    let read = h.helm.commands();
    assert_eq!(read.len(), 1, "the premise: the open-time read");
    h.helm
        .reply(read[0].id, 404, Some(serde_json::json!("no such session")));
    settle(h.cx);
    redraw(h.cx);
    assert!(
        h.read(|owner, cx| owner.tunnels.read(cx).unrequested()),
        "the premise: a frame off the address re-armed the hover"
    );
    h.helm.push(farhelm_proto::ui_channel::CollectionChanges {
        collection: farhelm_proto::ui_channel::Collection::Preferences,
        meta: test_support::meta(&[farhelm_proto::ui_channel::PREFERENCES_KEY]),
        upsert: vec![farhelm_proto::ui_channel::KeyedEntry {
            key: farhelm_proto::ui_channel::PREFERENCES_KEY.into(),
            value: serde_json::json!({ "color_terminal_frames": true }),
        }],
        remove: Vec::new(),
    });
    settle(h.cx);
    redraw(h.cx);
    assert_eq!(h.helm.commands(), [], "not again on a push");
    // The failure's notice sits over the address's row; dismissed, the address is under the pointer again.
    click(h.cx, "terminal-tunnel-notice-dismiss");
    settle(h.cx);
    redraw(h.cx);
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    h.answer_tunnel_read(true);
    assert_eq!(h.hint().as_deref(), Some(LOOPBACK_HINT));
}

/// R-AJBAY: "A distinct pill beside the terminal tabs shows local port → host port for one listener or a count for
/// several"; "The full mapping is in its tooltip and accessible name." Specified: one tunnel names its mapping; a
/// change of the shared consent reads the listing again (withdrawing it closes every tunnel), and with two tunnels the
/// pill names their count.
#[gpui::test]
fn the_pill_names_one_mapping_or_a_count_and_follows_consent_changes(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    h.answer_listing(&[("t1", 54321, 5173)]);
    assert_eq!(
        h.pill_label().as_deref(),
        Some("Open tunnels from this Mac: :54321 → build-box:5173")
    );
    h.tunnel_consent(true);
    h.answer_listing(&[("t1", 54321, 5173), ("t2", 54400, 8080)]);
    assert_eq!(
        h.pill_label().as_deref(),
        Some("2 open tunnels from this Mac")
    );
    h.tunnel_consent(false);
    h.answer_listing(&[]);
    assert_eq!(
        h.pill_label(),
        None,
        "consent withdrawn: the helm closed them, and the pill goes"
    );
}

impl Harness<'_> {
    /// Push host 2, the remote harness's session's host, renamed by the alias `alias`: the registry's display name for
    /// a host is its alias when it has one, so the helm pushes both.
    fn alias_remote_host(&mut self, alias: &str) {
        self.push_remote_host(|host| {
            host["alias"] = serde_json::json!(alias);
            host["name"] = serde_json::json!(alias);
        });
    }
}

/// The tunnel hint [`LOOPBACK_URL`] gets in a session on the host named `host`.
fn loopback_hint_on(host: &str) -> String {
    format!(
        "This is port 5173 on {host}, not on this Mac. ⌘-click to open it through a tunnel. A plain click opens it on \
         this Mac."
    )
}

/// Why: R-SD8RV makes a host's alias its name everywhere outside host details, and R-EAST9 has the tunnel hint name the
/// session's host. The hint, the pill, its list and the notice once named the host as the last tunnel listing had,
/// which nothing reads again on a rename, so an open terminal kept the old name, which another host may have taken
/// since, until a session switch or a consent change.
///
/// Specified: on a Mac, a remote session's terminal with one tunnel open and the hint open over a loopback address,
/// both drawn naming the host `build-box`. The helm pushes the host aliased `staging-box`; with nothing read from the
/// helm again and no frame asked for by the test, the window draws the open hint and the pill naming `staging-box`
/// (the views keep no observer of their own, so the push itself must redraw them); a fresh hover after the pointer
/// left names it too, and so does the tunnel list's row. A close the helm then refuses names `staging-box` in the
/// notice, and a second alias, `release-box`, pushed while the notice shows, is drawn in it as well, again with no
/// frame asked for.
#[gpui::test]
fn a_host_renamed_while_its_tunnels_show_is_named_anew_at_once(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;

    let mut h = remote_harness(cx);
    h.on_a_mac();
    h.attach_showing(LOOPBACK_LINE);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.answer_listing(&[("t1", 54321, 5173)]);
    let on = h.at_cell(12, 0);
    h.rest_on(on);
    assert_eq!(
        h.hint().as_deref(),
        Some(LOOPBACK_HINT),
        "the premise: the open hint names the host's old name"
    );
    assert_eq!(
        h.pill_label().as_deref(),
        Some("Open tunnels from this Mac: :54321 → build-box:5173"),
        "the premise: so does the pill"
    );
    assert_eq!(
        test_support::label(h.cx, tunnels::HINT_ID),
        Some(LOOPBACK_HINT.to_owned()),
        "the premise: the last frame drew the hint with the old name"
    );

    // Only the push and its settling run here: the frame read next is one the window drew by itself, since the push
    // invalidated what the last frame read from the store.
    h.alias_remote_host("staging-box");
    assert_eq!(
        test_support::last_label(h.cx, tunnels::HINT_ID),
        Some(loopback_hint_on("staging-box")),
        "the push alone redraws the open hint with the new name"
    );
    assert_eq!(
        test_support::last_label(h.cx, tunnels::PILL_ID).as_deref(),
        Some("Open tunnels from this Mac: :54321 → staging-box:5173"),
        "and the pill"
    );
    assert_eq!(
        h.helm.commands(),
        [],
        "the rename reads nothing from the helm"
    );
    assert_eq!(
        h.hint(),
        Some(loopback_hint_on("staging-box")),
        "the open display holds the new hint"
    );

    let off = h.at_cell(0, 0);
    h.rest_on(off);
    assert_eq!(h.hint(), None, "the premise: off the address, no hint");
    h.rest_on(on);
    assert_eq!(
        h.hint(),
        Some(loopback_hint_on("staging-box")),
        "a fresh hover names the new name"
    );

    click(h.cx, tunnels::PILL_ID);
    assert_eq!(
        test_support::label(h.cx, "session-tunnel-mapping-t1").as_deref(),
        Some(":54321 → staging-box:5173"),
        "the list's row names the new name"
    );
    click(h.cx, tunnels::CLOSE_ALL_ID);
    let (close, _) =
        test_support::one_command(&mut h.helm, Method::Delete, "/api/sessions/s1/tunnels/t1");
    h.helm
        .reply(close, 409, Some(serde_json::json!("the listener is busy")));
    settle(h.cx);
    h.answer_listing_naming("staging-box", &[("t1", 54321, 5173)]);
    assert_eq!(
        test_support::last_label(h.cx, tunnels::NOTICE_ID).as_deref(),
        Some(":54321 → staging-box:5173: the listener is busy"),
        "a close failure is drawn naming the new name"
    );
    h.alias_remote_host("release-box");
    assert_eq!(
        test_support::last_label(h.cx, tunnels::NOTICE_ID).as_deref(),
        Some(":54321 → release-box:5173: the listener is busy"),
        "the push alone redraws a notice already shown with a later rename"
    );
}

/// The listing is read again whenever consent changes, and withdrawing consent closes every tunnel, so a change that
/// lands while the first read is still out must be followed by another read: the first answer may predate it. Once,
/// such a change went unread until something else was pushed. Specified: with the first read unanswered, a consent
/// change sends a second read.
#[gpui::test]
fn a_consent_change_during_the_first_read_reads_again(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    let first = h.helm.commands();
    assert_eq!(first.len(), 1, "the premise: the first read is out");
    h.tunnel_consent(true);
    let second = h.helm.commands();
    assert_eq!(
        second.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
        ["/api/sessions/s1/tunnels"],
        "the change sends another read"
    );
}

/// R-SGXW9, R-Z7T07: "The pill's list offers a close per listener and Close all", and "Escape closes the tunnel list
/// and returns focus as R-DK175 says (the pill if it held focus)". Both click rules run because only Linux's has the
/// click on the pill focus it. Specified: pressing the pill draws the list with focus inside it, on Close all; Escape
/// closes it, with focus back where it was before the press under macOS's click rule, and on the pill under Linux's. The
/// list says that tunnels pause while the host is offline (R-PSNSB); it used to say that they stay active.
#[gpui::test]
fn the_pill_opens_its_list_and_escape_returns_focus_where_it_was(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    h.answer_listing(&[("t1", 54321, 5173)]);
    let before = test_support::focused_id(h.cx);
    assert_ne!(before.as_deref(), Some(tunnels::PILL_ID), "the premise");
    for (click_focuses, expected) in [(false, before), (true, Some(tunnels::PILL_ID.to_string()))] {
        h.cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses, cx));
        click(h.cx, tunnels::PILL_ID);
        settle(h.cx);
        assert!(
            h.cx.debug_bounds(tunnels::LIST_ID).is_some(),
            "the list opens"
        );
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(tunnels::CLOSE_ALL_ID),
            "with focus on Close all"
        );
        let note = "Open tunnels pause while the host is offline and work again when it returns";
        let nodes = test_support::frame(h.cx);
        let listed = crate::session_list::tests::texts_within(&nodes, tunnels::LIST_ID);
        assert!(listed.iter().any(|text| text.text == note), "{listed:?}");
        keys(h.cx, "escape");
        settle(h.cx);
        assert!(
            h.cx.debug_bounds(tunnels::LIST_ID).is_none(),
            "Escape closes it"
        );
        assert_eq!(
            test_support::focused_id(h.cx),
            expected,
            "focus is back where it was (click focuses: {click_focuses})"
        );
    }
}

/// R-Z7T07: "Tab moves through its controls, and leaving the list closes it without reclaiming focus", where a menu
/// would hold Tab. Specified: with the list open and focus on Close all, its last control, Tab leaves the list,
/// which closes, and focus is neither inside it nor sent back to the pill.
#[gpui::test]
fn tab_out_of_the_list_closes_it_without_reclaiming_focus(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    h.answer_listing(&[("t1", 54321, 5173)]);
    click(h.cx, tunnels::PILL_ID);
    settle(h.cx);
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(tunnels::CLOSE_ALL_ID),
        "the premise: focus is on Close all"
    );
    keys(h.cx, "tab");
    settle(h.cx);
    assert!(
        h.cx.debug_bounds(tunnels::LIST_ID).is_none(),
        "leaving the list closes it"
    );
    assert_ne!(
        test_support::focused_id(h.cx).as_deref(),
        Some(tunnels::PILL_ID),
        "without sending focus back to the pill"
    );
}

/// R-SGXW9: "Close all attempts the listeners shown when it was activated, in order, continuing after failures", and
/// "keeps failures with their reasons", in a notice that a refresh does not dismiss. Specified: three tunnels are
/// closed one at a time, in order; the first that closes leaves the list at once; the second's refusal does not stop
/// the third; afterwards the listing is read again, and the notice names the failed tunnel with the helm's words.
#[gpui::test]
fn close_all_closes_in_order_and_keeps_failures_with_their_reasons(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    h.answer_listing(&[
        ("t1", 54321, 5173),
        ("t2", 54400, 8080),
        ("t3", 54500, 9000),
    ]);
    click(h.cx, tunnels::PILL_ID);
    settle(h.cx);
    click(h.cx, tunnels::CLOSE_ALL_ID);
    settle(h.cx);
    let mut closed = Vec::new();
    for (id, status, body) in [
        ("t1", 204, None),
        ("t2", 409, Some(serde_json::json!("the listener is busy"))),
        ("t3", 204, None),
    ] {
        let commands = h.helm.commands();
        assert_eq!(commands.len(), 1, "one close at a time");
        assert_eq!(commands[0].method, farhelm_helm_client::Method::Delete);
        closed.push(commands[0].path.clone());
        h.helm.reply(commands[0].id, status, body);
        settle(h.cx);
        if id == "t1" {
            assert!(
                h.cx.debug_bounds("session-tunnel-close-t1").is_none(),
                "a closed tunnel leaves the list at once"
            );
        }
    }
    assert_eq!(
        closed,
        [
            "/api/sessions/s1/tunnels/t1",
            "/api/sessions/s1/tunnels/t2",
            "/api/sessions/s1/tunnels/t3",
        ],
        "in the order shown"
    );
    h.answer_listing(&[("t2", 54400, 8080)]);
    assert_eq!(
        h.tunnel_notice().as_deref(),
        Some(":54400 → build-box:8080: the listener is busy"),
        "the failure, named, survives the read"
    );
}

impl Harness<'_> {
    /// Start Close all over `listed` in a remote session on a Mac whose terminal shows [`LOOPBACK_LINE`], with consent
    /// given, and return the first close's command id, still unanswered, and the loopback link's point. The list is
    /// closed again (Escape), as a user may close it while the run goes on, so the link is free to be hovered.
    fn close_all_in_flight(&mut self, listed: &[(&str, u16, u16)]) -> (u64, Point<Pixels>) {
        self.on_a_mac();
        self.attach_showing(LOOPBACK_LINE);
        let owner = self.owner.clone();
        self.choose(&owner);
        self.answer_listing(listed);
        // Consent given after the open-time read, as the pill tests do: the change reads the listing again.
        self.tunnel_consent(true);
        self.answer_listing(listed);
        assert!(
            self.pill_label().is_some(),
            "the premise: the pill offers the listed tunnels"
        );
        click(self.cx, tunnels::PILL_ID);
        settle(self.cx);
        click(self.cx, tunnels::CLOSE_ALL_ID);
        settle(self.cx);
        let (close, _) = test_support::one_command(
            &mut self.helm,
            farhelm_helm_client::Method::Delete,
            &format!("/api/sessions/s1/tunnels/{}", listed[0].0),
        );
        keys(self.cx, "escape");
        settle(self.cx);
        assert!(
            self.cx.debug_bounds(tunnels::LIST_ID).is_none(),
            "the premise: the list is closed while the run goes on"
        );
        (close, self.at_cell(12, 0))
    }

    /// Cmd-click the loopback link at `on` once its display is on screen, while the session's tunnel key is held, and
    /// check that the click was refused as busy: nothing sent, and the busy line is the notice.
    fn cmd_click_refused_as_busy(&mut self, on: Point<Pixels>) {
        self.rest_on(on);
        assert_eq!(
            self.hint().as_deref(),
            Some(LOOPBACK_HINT),
            "the premise: the link offers a tunnel"
        );
        test_support::show_next_frame(self.cx);
        assert_eq!(
            self.link_visibility(on),
            Ok(()),
            "the premise: the link's display is on screen, so the Cmd-click is eligible"
        );
        self.click_with(on, cmd());
        assert_eq!(
            self.helm.commands(),
            [],
            "no open is sent while the close holds the key"
        );
        assert_eq!(
            self.tunnel_notice().as_deref(),
            Some("Another tunnel action is already in progress"),
            "the premise: the Cmd-click was refused as busy"
        );
    }
}

/// R-14Z7Z, R-97RYH: a Cmd-click refused because a close is still in flight is an action the user started, and its
/// refusal must stay in the notice until the user dismisses it or starts another tunnel action. The close run used to
/// replace the notice with its own result as it ended, so the refusal vanished, empty-handed on success, before or
/// soon after it was drawn. Specified: with Close all's one close in flight, a Cmd-click on a loopback link sends
/// nothing and says "Another tunnel action is still waiting"; the close succeeds and its re-read answers, and the busy
/// line is still drawn in the notice; Dismiss puts it away.
#[gpui::test]
fn a_busy_refusal_during_close_all_outlasts_the_close(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    let (close, on) = h.close_all_in_flight(&[("t1", 54321, 5173)]);
    h.cmd_click_refused_as_busy(on);
    h.helm.reply(close, 204, None);
    settle(h.cx);
    h.answer_listing(&[]);
    assert_eq!(
        h.tunnel_notice().as_deref(),
        Some("Another tunnel action is already in progress"),
        "the finished close keeps the refusal"
    );
    assert_eq!(
        h.drawn_tunnel_notice().as_deref(),
        Some("Another tunnel action is already in progress"),
        "and it is drawn"
    );
    click(h.cx, "terminal-tunnel-notice-dismiss");
    settle(h.cx);
    assert_eq!(h.drawn_tunnel_notice(), None, "Dismiss puts it away");
}

/// R-SGXW9 keeps every close failure of Close all with its reason, and R-14Z7Z keeps a refusal said while the run went
/// on; neither may cost the other its line. Specified: Close all over two tunnels, the first refused by the helm, the
/// second in flight when a Cmd-click is refused as busy; once the second closes, the notice holds the first's failure
/// and then the busy line, the run's lines first since it started first.
#[gpui::test]
fn close_all_keeps_its_failures_and_a_busy_refusal_said_while_it_ran(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    let (first, on) = h.close_all_in_flight(&[("t1", 54321, 5173), ("t2", 54400, 8080)]);
    h.helm
        .reply(first, 409, Some(serde_json::json!("the listener is busy")));
    settle(h.cx);
    let (second, _) = test_support::one_command(
        &mut h.helm,
        farhelm_helm_client::Method::Delete,
        "/api/sessions/s1/tunnels/t2",
    );
    h.cmd_click_refused_as_busy(on);
    h.helm.reply(second, 204, None);
    settle(h.cx);
    h.answer_listing(&[("t1", 54321, 5173)]);
    assert_eq!(
        h.tunnel_notice().as_deref(),
        Some(
            ":54321 → build-box:5173: the listener is busy\nAnother tunnel action is already in progress"
        ),
        "the batch's own failure first, then the busy refusal said while it ran"
    );
}

/// Close all must attempt its captured listeners after navigation drops the original terminal. Returning while it
/// closes the second listener shows the active batch and its refusal, so the view never presents an outdated list.
#[gpui::test]
fn close_all_finishes_after_the_terminal_leaves_the_pane(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;

    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    h.answer_listing(&[("t1", 54321, 5173), ("t2", 54400, 8080)]);
    click(h.cx, tunnels::PILL_ID);
    click(h.cx, tunnels::CLOSE_ALL_ID);
    let (first, _) =
        test_support::one_command(&mut h.helm, Method::Delete, "/api/sessions/s1/tunnels/t1");
    let old = h.owner.downgrade();
    h.close_terminal();
    let Harness {
        cx,
        mut helm,
        owner: original,
        connection,
        pane,
        ..
    } = h;
    drop(original);
    settle(cx);
    assert!(
        cx.update(|_, _| old.upgrade().is_none()),
        "navigation released the original terminal"
    );

    helm.reply(first, 204, None);
    settle(cx);
    let (second, _) =
        test_support::one_command(&mut helm, Method::Delete, "/api/sessions/s1/tunnels/t2");
    cx.update(|_, cx| {
        let ui = connection.read(cx).session().cloned().unwrap();
        let remounted = cx.new(|cx| owner(&ui, Rc::default(), cx));
        pane.update(cx, |pane, cx| {
            pane.owner = Some(remounted);
            cx.notify();
        });
    });
    settle(cx);
    assert!(
        helm.commands().is_empty(),
        "the remounted view uses the batch's listing"
    );
    click(cx, tunnels::PILL_ID);
    assert_eq!(
        test_support::label(cx, tunnels::CLOSE_ALL_ID).as_deref(),
        Some("Closing…")
    );
    helm.reply(second, 409, Some(serde_json::json!("the listener is busy")));
    settle(cx);
    assert!(
        test_support::label(cx, tunnels::NOTICE_ID)
            .is_some_and(|notice| notice.contains(":54400 → build-box:8080: the listener is busy"))
    );
}

impl Harness<'_> {
    /// Show the agent terminal of the session filed under `key` in the pane, in place of the terminal it showed, as
    /// the session pane does when the user chooses that session: the terminal shown before is dropped with the
    /// harness's handle on it, unless something else still holds it. The new terminal opens its stream into a slot of
    /// its own, so [`Harness::fake`] still names the first terminal's stream.
    fn show_session(&mut self, key: &str) {
        let (pane, connection) = (self.pane.clone(), self.connection.clone());
        let shown = self.cx.update(|_, cx| {
            let ui = connection
                .read(cx)
                .session()
                .cloned()
                .expect("the harness is connected");
            let shown = cx.new(|cx| owner_of(&ui, key, Rc::default(), cx));
            pane.update(cx, |pane, cx| {
                pane.owner = Some(shown.clone());
                cx.notify();
            });
            shown
        });
        self.owner = shown;
        settle(self.cx);
        redraw(self.cx);
    }

    /// The drawn tunnel notice's accessible name (its failure lines, joined), or `None` when no notice is drawn.
    fn drawn_tunnel_notice(&mut self) -> Option<String> {
        redraw(self.cx);
        test_support::label(self.cx, tunnels::NOTICE_ID)
    }
}

/// Why: choosing another session drops every view of the one the user left, and a tunnel open sent from it used to
/// settle into that dropped view, so a refusal arriving after the switch was never shown (R-14Z7Z: tunnel open failures
/// show in a dismissible notice; R-97RYH: an action the user started is never lost silently). The failure belongs to
/// the session, not to the view, until the user dismisses it.
///
/// Specified: after a Cmd-click sends `POST /api/sessions/s1/tunnels/open`, showing session s2's terminal in its place
/// releases s1's terminal; the helm's refusal then arrives while s2 is shown and nothing of s1's tunnel state is left
/// alive. Returning to s1 shows the port and reason even before a new listing names its host. Dismiss puts it
/// away, and it stays away across another switch to s2 and back.
#[gpui::test]
fn a_tunnel_open_refused_while_another_session_is_open_shows_on_return(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;

    let mut h = harness(cx);
    let on = h.tunnel_offered();
    h.click_with(on, cmd());
    let (open, _) =
        test_support::one_command(&mut h.helm, Method::Post, "/api/sessions/s1/tunnels/open");
    let old = h.owner.downgrade();
    let old_tunnels = h.read(|owner, _| owner.tunnels().downgrade());

    h.show_session("s2");
    assert!(
        h.cx.update(|_, _| old.upgrade().is_none()),
        "the premise: choosing s2 released s1's terminal"
    );
    h.helm.reply(
        open,
        409,
        Some(serde_json::json!("Farhelm is shutting down")),
    );
    settle(h.cx);
    let (reread, _) =
        test_support::one_command(&mut h.helm, Method::Get, "/api/sessions/s1/tunnels");
    h.helm.reply(
        reread,
        200,
        Some(serde_json::json!({"available": true, "host_name": "build-box", "tunnels": []})),
    );
    settle(h.cx);
    assert!(
        h.cx.update(|_, _| old_tunnels.upgrade().is_none()),
        "the premise: once the refusal settled, nothing of s1's tunnel state is left alive to hold it"
    );
    assert_eq!(h.tunnel_notice(), None, "s2's tunnels hold nothing of s1's");
    assert_eq!(
        h.drawn_tunnel_notice(),
        None,
        "and s2's terminal shows nothing"
    );

    h.show_session("s1");
    assert_eq!(
        h.drawn_tunnel_notice().as_deref(),
        Some("Couldn't open port 5173: Farhelm is shutting down"),
        "returning to s1 shows the refusal it missed"
    );
    click(h.cx, "terminal-tunnel-notice-dismiss");
    settle(h.cx);
    assert_eq!(h.drawn_tunnel_notice(), None, "Dismiss puts it away");
    h.show_session("s2");
    h.show_session("s1");
    assert_eq!(
        h.drawn_tunnel_notice(),
        None,
        "a dismissed failure does not come back"
    );
    assert_eq!(h.helm.commands(), [], "and returning sent nothing");
}

/// Why: a user who goes back to a session before its tunnel open has answered must see that answer there; a view
/// made afresh would know nothing of the open, so its refusal would land in the state of a view no longer shown
/// (R-14Z7Z, R-97RYH). The open keeps the session's tunnel state alive until it answers, and the view made on return
/// shares it.
///
/// Specified: after a Cmd-click sends the open, switching to s2 releases s1's terminal, and switching back to s1 before
/// the helm answers gives the new s1 terminal the same tunnel state the click used and sends no second open; the helm's
/// refusal then shows in the new terminal's notice.
#[gpui::test]
fn returning_while_a_tunnel_open_is_in_flight_shows_its_answer(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;

    let mut h = harness(cx);
    let on = h.tunnel_offered();
    h.click_with(on, cmd());
    let (open, _) =
        test_support::one_command(&mut h.helm, Method::Post, "/api/sessions/s1/tunnels/open");
    let pending = h.read(|owner, _| owner.tunnels().entity_id());
    let old = h.owner.downgrade();

    h.show_session("s2");
    assert!(
        h.cx.update(|_, _| old.upgrade().is_none()),
        "the premise: choosing s2 released s1's terminal, so only the open can hold its tunnel state"
    );
    h.show_session("s1");
    assert_eq!(
        h.read(|owner, _| owner.tunnels().entity_id()),
        pending,
        "the terminal made on return shares the state the open is settling into"
    );
    assert_eq!(h.helm.commands(), [], "returning sent no second open");
    h.helm.reply(
        open,
        409,
        Some(serde_json::json!("Farhelm is shutting down")),
    );
    settle(h.cx);
    assert_eq!(
        h.drawn_tunnel_notice().as_deref(),
        Some("Couldn't open port 5173 on build-box: Farhelm is shutting down")
    );
}

/// Why: Close all's failures are as much the user's action as an open's (R-14Z7Z: tunnel close failures show in the
/// notice), and the batch outlives the terminal that started it, so a refusal that arrives after the user chose another
/// session must still be shown when they come back, not only while a view of the session happens to exist.
///
/// Specified: with tunnel t1 listed, Close all sends `DELETE /api/sessions/s1/tunnels/t1`; showing s2's terminal
/// releases s1's; the helm refuses the close while s2 is shown, and once the batch's re-read is answered nothing of
/// s1's tunnel state is left alive; showing s1 again draws the notice naming the tunnel's mapping and the helm's
/// reason.
#[gpui::test]
fn a_tunnel_close_refused_while_another_session_is_open_shows_on_return(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;

    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    h.answer_listing(&[("t1", 54321, 5173)]);
    click(h.cx, tunnels::PILL_ID);
    click(h.cx, tunnels::CLOSE_ALL_ID);
    let (close, _) =
        test_support::one_command(&mut h.helm, Method::Delete, "/api/sessions/s1/tunnels/t1");
    let old = h.owner.downgrade();
    let old_tunnels = h.read(|owner, _| owner.tunnels().downgrade());

    h.show_session("s2");
    assert!(
        h.cx.update(|_, _| old.upgrade().is_none()),
        "the premise: choosing s2 released s1's terminal"
    );
    h.helm
        .reply(close, 409, Some(serde_json::json!("the listener is busy")));
    settle(h.cx);
    let (reread, _) =
        test_support::one_command(&mut h.helm, Method::Get, "/api/sessions/s1/tunnels");
    h.helm.reply(
        reread,
        200,
        Some(
            serde_json::json!({"available": true, "host_name": "build-box", "tunnels": [
                {"id": "t1", "local_port": 54321, "remote_port": 5173}
            ]}),
        ),
    );
    settle(h.cx);
    assert!(
        h.cx.update(|_, _| old_tunnels.upgrade().is_none()),
        "the premise: once the batch finished, nothing of s1's tunnel state is left alive to hold its failure"
    );
    assert_eq!(h.tunnel_notice(), None, "s2's tunnels hold nothing of s1's");

    h.show_session("s1");
    h.answer_listing(&[("t1", 54321, 5173)]);
    assert_eq!(
        h.drawn_tunnel_notice().as_deref(),
        Some(":54321 → build-box:5173: the listener is busy"),
        "returning to s1 shows the close failure it missed"
    );
}

/// Why: the failures kept across a session switch are transient UI state, and a UI-channel reset starts all of that
/// over (R-KD04V, R-2N7QS: no action tracks its own fate across a reset; the reset's generic notice is the report). A
/// kept failure that survived the reset would be a per-action report from the connection that broke.
///
/// Specified: a Cmd-click's open, refused by the helm, shows in s1's notice; after the channel breaks and the helm
/// connects again, a terminal of s1 made for the new UI session holds and draws no tunnel notice.
#[gpui::test]
fn a_reset_drops_a_kept_tunnel_failure(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;
    use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry, PREFERENCES_KEY};

    let mut h = harness(cx);
    let on = h.tunnel_offered();
    h.click_with(on, cmd());
    let (open, _) =
        test_support::one_command(&mut h.helm, Method::Post, "/api/sessions/s1/tunnels/open");
    h.helm.reply(
        open,
        409,
        Some(serde_json::json!("Farhelm is shutting down")),
    );
    settle(h.cx);
    let (reread, _) =
        test_support::one_command(&mut h.helm, Method::Get, "/api/sessions/s1/tunnels");
    h.helm.reply(
        reread,
        200,
        Some(serde_json::json!({"available": true, "host_name": "build-box", "tunnels": []})),
    );
    settle(h.cx);
    assert_eq!(
        h.drawn_tunnel_notice().as_deref(),
        Some("Couldn't open port 5173 on build-box: Farhelm is shutting down"),
        "the premise: the refusal is shown and kept"
    );
    let before = h.cx.update(|_, cx| session::current_ui_session(cx));

    h.helm.break_channel();
    settle(h.cx);
    h.helm.connect(vec![CollectionState {
        collection: Collection::Preferences,
        meta: test_support::meta(&[PREFERENCES_KEY]),
        entries: vec![KeyedEntry {
            key: PREFERENCES_KEY.into(),
            value: serde_json::json!({}),
        }],
    }]);
    settle(h.cx);
    let after = h.cx.update(|_, cx| session::current_ui_session(cx));
    assert!(
        after.is_some() && after != before,
        "the premise: the reconnect made a new UI session"
    );

    h.show_session("s1");
    assert_eq!(h.tunnel_notice(), None, "the new UI session keeps nothing");
    assert_eq!(
        h.drawn_tunnel_notice(),
        None,
        "and its terminal draws nothing"
    );
}

/// Why: a session's reference is its host entry's UUID and the supervisor's opaque id (R-VQKYV), and two entries can
/// report the same opaque id for two different sessions (R-B37QE). The failures kept across a switch are filed by the
/// full reference, so one session's refusal must never show in the other's notice.
///
/// Specified: for two sessions whose references share the opaque id `s1` on different entries, a refused open of the
/// first leaves its refusal in the first's notice and none in the second's, and after both states are dropped, the
/// states made again for each still show the refusal for the first only.
#[gpui::test]
fn sessions_sharing_a_bare_id_keep_their_own_tunnel_failures(cx: &mut TestAppContext) {
    use farhelm_helm_client::{ApiPath, Method};

    const FIRST: &str = "7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:s1";
    const SECOND: &str = "0a1b2c3d-4e5f-4a6b-8c7d-8e9f0a1b2c3d:s1";
    let mut h = harness(cx);
    h.tunnel_consent(true);
    let (first, second) = h.cx.update(|_, cx| {
        (
            Tunnels::for_session(FIRST, cx),
            Tunnels::for_session(SECOND, cx),
        )
    });
    let opening = first.clone();
    h.cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        opening.update(cx, |tunnels, cx| {
            tunnels.open("http://127.0.0.1:5173/".into(), &mark, window, cx)
        });
    });
    settle(h.cx);
    let path = ApiPath::api(&["sessions", FIRST, "tunnels", "open"]).expect("a valid path");
    let (open, _) = test_support::one_command(&mut h.helm, Method::Post, path.as_str());
    h.helm
        .reply(open, 409, Some(serde_json::json!("no tunnel for you")));
    settle(h.cx);
    let notices =
        |first: &Entity<Tunnels>, second: &Entity<Tunnels>, cx: &mut VisualTestContext| {
            cx.update(|_, cx| {
                let words = |tunnels: &Entity<Tunnels>| -> Vec<String> {
                    tunnels
                        .read(cx)
                        .notice(cx)
                        .iter()
                        .map(|line| line.accessible_name().to_string())
                        .collect()
                };
                (words(first), words(second))
            })
        };
    assert_eq!(
        notices(&first, &second, h.cx),
        (
            vec!["Couldn't open port 5173: no tunnel for you".to_owned()],
            Vec::new()
        )
    );

    let gone = (first.downgrade(), second.downgrade());
    drop((first, second, opening));
    settle(h.cx);
    assert!(
        gone.0.upgrade().is_none() && gone.1.upgrade().is_none(),
        "the premise: both states were dropped"
    );
    let (first, second) = h.cx.update(|_, cx| {
        (
            Tunnels::for_session(FIRST, cx),
            Tunnels::for_session(SECOND, cx),
        )
    });
    assert_eq!(
        notices(&first, &second, h.cx),
        (
            vec!["Couldn't open port 5173: no tunnel for you".to_owned()],
            Vec::new()
        )
    );
}

/// R-14Z7Z: "refreshing the list does not dismiss a close failure", and the notice must be readable while the list is
/// open, which would otherwise cover it. Specified: after a Close all with one refused tunnel, a failed read of the
/// listing shows its own reason first and keeps the close failure; while the list is open the notice is drawn inside
/// it.
#[gpui::test]
fn a_failed_read_after_close_all_keeps_the_close_failure_inside_the_open_list(
    cx: &mut TestAppContext,
) {
    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    h.answer_listing(&[("t1", 54321, 5173)]);
    click(h.cx, tunnels::PILL_ID);
    settle(h.cx);
    click(h.cx, tunnels::CLOSE_ALL_ID);
    settle(h.cx);
    let close = h.helm.commands();
    h.helm.reply(
        close[0].id,
        409,
        Some(serde_json::json!("the listener is busy")),
    );
    settle(h.cx);
    let read = h.helm.commands();
    assert_eq!(
        read[0].path, "/api/sessions/s1/tunnels",
        "the premise: the read after Close all"
    );
    h.helm.reply(
        read[0].id,
        500,
        Some(serde_json::json!("the helm is restarting")),
    );
    settle(h.cx);
    assert_eq!(
        h.tunnel_notice().as_deref(),
        Some("the helm is restarting\n:54321 → build-box:5173: the listener is busy"),
        "the read's failure first, and the close failure kept"
    );
    let (notice, list) = (
        h.cx.debug_bounds(tunnels::NOTICE_ID)
            .expect("the notice is drawn"),
        h.cx.debug_bounds(tunnels::LIST_ID)
            .expect("the premise: the list is open"),
    );
    assert!(
        list.contains(&notice.origin) && list.contains(&notice.bottom_right()),
        "inside the open list"
    );
    let drawn = test_support::frame(h.cx)
        .into_iter()
        .filter(|node| node.element_id.as_deref() == Some(tunnels::NOTICE_ID))
        .count();
    assert_eq!(drawn, 1, "and only there, not also under the list");
    keys(h.cx, "escape");
    settle(h.cx);
    assert!(
        h.cx.debug_bounds(tunnels::LIST_ID).is_none(),
        "the premise: Escape closed the list"
    );
    assert!(
        h.cx.debug_bounds(tunnels::NOTICE_ID).is_some(),
        "and the notice is back under the top row"
    );
    // The pill closes the list too, and the notice comes back the same way, with no other cause for a frame.
    click(h.cx, tunnels::PILL_ID);
    settle(h.cx);
    click(h.cx, tunnels::PILL_ID);
    settle(h.cx);
    assert!(
        h.cx.debug_bounds(tunnels::LIST_ID).is_none(),
        "the premise: the pill closed the list"
    );
    assert!(
        h.cx.debug_bounds(tunnels::NOTICE_ID).is_some(),
        "and the notice is back under the top row"
    );
}

/// Each tunnel's own close button closes just that tunnel. Specified: the second row's close sends that tunnel's
/// delete and nothing else.
#[gpui::test]
fn a_rows_close_button_closes_only_its_tunnel(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    h.answer_listing(&[("t1", 54321, 5173), ("t2", 54400, 8080)]);
    click(h.cx, tunnels::PILL_ID);
    settle(h.cx);
    click(h.cx, "session-tunnel-close-t2");
    settle(h.cx);
    let commands = h.helm.commands();
    assert_eq!(
        commands.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
        ["/api/sessions/s1/tunnels/t2"]
    );
}

/// Settings' tunnel switch turns tunnels on only through the same warning (R-Z0J91: consent is "off until accepted"),
/// so the terminal area offers it a way in, and that warning is the fallible one every opener shares (R-GYPW2): it must
/// not close before the helm has stored the consent. Specified: the warning's box is drawn above the approval cards;
/// Cancel saves nothing; Allow saves `tunnel_consent: true` and leaves the warning up until the helm answers, and the
/// helm's answer closes it.
#[gpui::test]
fn settings_way_into_the_warning_saves_consent_only_on_allow(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello");
    // Settings' call, with a mark taken now.
    fn ask(h: &mut Harness<'_>) {
        h.cx.update(|window, cx| {
            let mark = focus::Mark::take(cx);
            tunnels::ask_consent(&mark, window, cx)
        });
        settle(h.cx);
    }
    ask(&mut h);
    let raised =
        h.cx.update(|window, cx| crate::layers::top_is_above_approval_region(window, cx));
    assert!(
        raised,
        "the warning's box is drawn above the approval cards"
    );
    click(h.cx, "prompt-cancel");
    assert_eq!(h.helm.commands(), [], "Cancel saves nothing");
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "and closes the warning"
    );

    ask(&mut h);
    click(h.cx, "prompt-confirm");
    let save = h.helm.commands();
    assert_eq!(
        save.iter()
            .map(|c| (c.path.as_str(), c.body.clone()))
            .collect::<Vec<_>>(),
        [(
            "/api/preferences",
            Some(serde_json::json!({ "tunnel_consent": true }))
        )]
    );
    assert!(
        h.cx.debug_bounds("prompt").is_some(),
        "the warning stays up while Allow's save is out"
    );
    h.helm.reply(save[0].id, 204, None);
    settle(h.cx);
    assert!(
        h.cx.debug_bounds("prompt").is_none(),
        "the stored save closes it"
    );
}

// ---- The dimmed, inert terminal ----------------------------------------------------------------------------------

impl Harness<'_> {
    /// Make the first owner inert, or not, as the session view does under a status card.
    fn inert(&mut self, inert: bool) {
        let owner = self.owner.clone();
        self.cx
            .update(|_, cx| owner.update(cx, |owner, cx| owner.set_inert(inert, cx)));
        settle(self.cx);
    }
}

/// R-WHJ9X: "A terminal already open keeps its last screen and tab strip dimmed and inert beneath the card". The card
/// is the session view's; the terminal must show its screen dimmed and let nothing reach the program, or a keystroke or
/// a click aimed at the card would land in a program the user cannot see answering. Specified: an inert terminal keeps
/// its screen under the scrim; typing, a press under mouse reporting and a wheel turn over it send nothing; turned
/// back, typing reaches the program again.
#[gpui::test]
fn an_inert_terminal_is_dimmed_and_sends_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    let _ = h.sent();
    h.inert(true);
    assert!(
        h.cx.debug_bounds(INERT_SCRIM_ID).is_some(),
        "the scrim is drawn"
    );
    assert_eq!(
        h.read(|owner, cx| owner.terminal_text(cx))
            .map(|text| first_line(&text).to_owned())
            .as_deref(),
        Some("hello"),
        "over the screen it keeps"
    );
    keys(h.cx, "a");
    let at = h.at_cell(2, 0);
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    h.cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-200.))),
        ..Default::default()
    });
    settle(h.cx);
    assert_eq!(h.sent(), [], "no key, press or wheel reaches the program");
    // With no mouse reporting a drag would select and copy; the veil takes it before the grid sees it.
    h.fake().output(mouse_mode("off"));
    settle(h.cx);
    let (from, to) = (h.at_cell(0, 0), h.at_cell(4, 0));
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.cx.dispatch_action(actions::SelectAllInTerminal);
    settle(h.cx);
    assert_eq!(
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selected_text()),
        None,
        "nothing is selected, by the pointer or by Select All"
    );
    h.inert(false);
    assert!(
        h.cx.debug_bounds(INERT_SCRIM_ID).is_none(),
        "the scrim goes"
    );
    h.choose(&owner);
    keys(h.cx, "a");
    assert!(!h.sent().is_empty(), "and typing reaches the program again");
}

/// The mouse report deduper must hear only reports that are sent: a drag move dropped while the terminal was inert,
/// counted as sent, would suppress the same move once the terminal is usable again, and the program's pointer would
/// lag a cell behind until it left that cell. Specified: with drag reporting on and a button held, a move to another
/// cell while inert sends nothing, and the same move once the terminal is usable again sends that cell's report.
#[gpui::test]
fn a_move_dropped_while_inert_is_sent_once_usable_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world");
    h.fake().output(mouse_mode("drag"));
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    let (press, step, far) = (h.at_cell(2, 0), h.at_cell(3, 0), h.at_cell(6, 0));
    h.cx.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(step, Some(MouseButton::Left), Modifiers::none());
    settle(h.cx);
    assert!(
        !h.sent().is_empty(),
        "the premise: the program hears the drag"
    );

    h.inert(true);
    h.cx.simulate_mouse_move(far, Some(MouseButton::Left), Modifiers::none());
    settle(h.cx);
    assert_eq!(h.sent(), [], "nothing is sent while inert");

    h.inert(false);
    h.cx.simulate_mouse_move(far, Some(MouseButton::Left), Modifiers::none());
    settle(h.cx);
    let sent = h.sent();
    assert!(
        sent.iter().any(|(input, _)| matches!(
            input,
            GridInput::Mouse {
                kind: MouseEventKind::Move,
                x: 6,
                y: 0,
                ..
            }
        )),
        "the move reaches the program: {sent:?}"
    );
}

impl Harness<'_> {
    /// Whether a link press and a selection drag are pending, and whether anything is selected.
    fn gestures(&mut self) -> (bool, bool, bool) {
        self.read(|owner, cx| owner.gestures(cx))
    }

    /// A point in the window outside the terminal's pane, whose presses the grid's own handlers never hear.
    fn outside(&mut self) -> Point<Pixels> {
        let outside = self.at_cell(FITTED.0 - 1, FITTED.1 - 1) + point(px(300.), px(200.));
        assert!(outside.x > px(PANE.0) && outside.y > px(PANE.1));
        outside
    }

    /// Press the left button at `at` as the `count`th click of a run, and leave it held.
    fn hold_click(&mut self, at: Point<Pixels>, count: usize) {
        self.cx.simulate_event(MouseDownEvent {
            position: at,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count: count,
            first_mouse: false,
        });
        settle(self.cx);
    }
}

/// Why this matters: a press left waiting after another button's press or release could pair with a later release and
/// open a disguised link whose destination was no longer on screen. On macOS, Control alone leaves a press waiting: GPUI
/// turns the left button's release into a right one while Control is held (R-DVRZ1).
///
/// Spec: with a program hyperlink's destination shown, a left press on it is dropped by a right release on the spot,
/// and by a right press outside the terminal, with no pointer move or left release to help. A left release on the link
/// then opens nothing. While the pointer is still on the link its destination comes back, since no press holds it closed
/// any more. A fresh click still opens the link: canceling must keep what that click's own press recorded about the
/// display.
#[gpui::test]
fn another_press_or_another_buttons_release_ends_a_terminal_link_press(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink("click here", "https://example.com/page");
    let owner = h.owner.clone();
    h.choose(&owner);
    let (on, off, outside) = (h.at_cell(2, 0), h.at_cell(15, 0), h.outside());
    let control = Modifiers {
        control: true,
        ..Modifiers::none()
    };
    for release in [true, false] {
        h.rest_on(off);
        h.rest_on(on);
        assert_eq!(h.disclosure_shown(), (true, false), "the premise");
        h.hold_click(on, 1);
        assert_eq!(h.gestures(), (true, true, true), "the premise: pressed");
        assert_eq!(
            h.disclosure_shown(),
            (false, false),
            "the premise: the press closed the display"
        );
        if release {
            h.cx.simulate_mouse_up(on, MouseButton::Right, control);
        } else {
            h.cx.simulate_mouse_down(outside, MouseButton::Right, Modifiers::none());
        }
        settle(h.cx);
        redraw(h.cx);
        assert_eq!(h.gestures(), (false, false, false));
        // The press outside took the pointer off the link, so only the release leaves a link to show.
        assert_eq!(h.disclosure_shown(), (release, false));
        h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.cx.opened_url(), None);
    }
    h.click_at(on);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some("https://example.com/page")
    );
}

/// Why this matters: text selected by a double-click or a Shift-click is on screen as selected from the press on, so
/// losing its copy to a stray second button would leave a highlight whose text isn't on the clipboard (R-TASG4). A
/// drag isn't finished until its release, so interrupting one must not replace what the user copied before (R-DVRZ1).
///
/// Spec: a right release after a double-click copies the word, and a press outside the terminal after a Shift-click
/// copies the extended selection; both stay selected. A plain drag, and a double-click dragged on to another word, are
/// dropped by a right press with the clipboard unchanged and nothing selected, and moving on selects nothing.
#[gpui::test]
fn canceling_a_selection_copies_only_what_its_press_selected(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world again");
    let owner = h.owner.clone();
    h.choose(&owner);
    let outside = h.outside();
    let (start, three, eight, end) = (
        h.at_cell(0, 0),
        h.at_cell(3, 0),
        h.at_cell(8, 0),
        h.at_cell(15, 0),
    );
    let none = Modifiers::none();

    h.set_clipboard("before");
    h.hold_click(eight, 2);
    assert_eq!(h.clipboard().as_deref(), Some("before"), "the premise");
    h.cx.simulate_mouse_up(eight, MouseButton::Right, none);
    settle(h.cx);
    assert_eq!(h.clipboard().as_deref(), Some("world"));
    assert_eq!(h.gestures(), (false, false, true));
    h.cx.simulate_mouse_up(eight, MouseButton::Left, none);

    h.drag(start, three, none);
    assert_eq!(h.clipboard().as_deref(), Some("hel"), "the premise");
    h.cx.simulate_mouse_down(eight, MouseButton::Left, Modifiers::shift());
    h.cx.simulate_mouse_down(outside, MouseButton::Right, none);
    settle(h.cx);
    assert_eq!(h.clipboard().as_deref(), Some("hello wo"));
    assert_eq!(h.gestures(), (false, false, true));
    h.cx.simulate_mouse_up(eight, MouseButton::Left, none);

    for count in [1, 2] {
        h.set_clipboard("before");
        h.hold_click(start, count);
        h.cx.simulate_mouse_move(eight, MouseButton::Left, none);
        settle(h.cx);
        assert_eq!(h.gestures(), (false, true, true), "the premise: a drag");
        h.cx.simulate_mouse_down(eight, MouseButton::Right, none);
        h.cx.simulate_mouse_move(end, MouseButton::Left, none);
        h.cx.simulate_mouse_up(end, MouseButton::Left, none);
        settle(h.cx);
        assert_eq!(h.gestures(), (false, false, false), "{count} clicks");
        assert_eq!(h.clipboard().as_deref(), Some("before"), "{count} clicks");
    }
    assert_eq!(h.sent(), [], "the program hears nothing of selecting");
}

/// Why this matters: output can push the oldest line out of the kept history while the button is held, which trims a
/// selection that starts there. That isn't a drag, so a cancel must still copy what is left, as a release would (R-DVRZ1).
///
/// Spec: with the history full, a Shift-click extends a selection from the oldest line to the next; one more line of
/// output drops the oldest, and a press outside the terminal then copies the line that is left.
#[gpui::test]
fn canceling_copies_what_history_left_of_a_presss_selection(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(1000);
    h.choose(&h.owner.clone());
    h.scroll_view(-2000);
    let (start, mid, end, outside) = (
        h.at_cell(0, 0),
        h.at_cell(1, 0),
        h.at_cell(2, 1),
        h.outside(),
    );
    h.drag(start, mid, Modifiers::none());
    assert_eq!(h.clipboard().as_deref(), Some("h"), "the premise");
    h.cx.simulate_mouse_down(end, MouseButton::Left, Modifiers::shift());
    settle(h.cx);
    let selected = |h: &mut Harness| {
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selected_text())
    };
    assert_eq!(selected(&mut h).as_deref(), Some("h0\nh1"), "the premise");
    h.fake().output(
        serde_json::from_value(serde_json::json!({
            "t":"history","first":1000,"rows":[{"w":false,"r":[]}],"cols":FITTED.0
        }))
        .unwrap(),
    );
    settle(h.cx);
    assert_eq!(selected(&mut h).as_deref(), Some("h1"), "the premise");
    h.cx.simulate_mouse_down(outside, MouseButton::Right, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.clipboard().as_deref(), Some("h1"));
}

/// Why this matters: under mouse reporting the program is told of a press, so it must hear of that press's moves and
/// release too, or it is left mid-drag. Canceling Farhelm's own gesture must not touch the program's (R-DVRZ1).
///
/// Spec: under drag reporting, a left press, a right press and release outside the terminal, a move and the left
/// release send the program its press, move and release and nothing else. The other press ended the drag as far as the
/// drag-copy notice goes, so none appears.
#[gpui::test]
fn another_press_leaves_the_programs_own_drag_alone(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Move, Up};
    let mut h = harness(cx);
    h.attach_reporting("drag");
    // The premise: the same drag, uninterrupted, raises the notice. The next press puts it away.
    h.raise_notice();
    let _ = h.sent();
    let (from, to, outside) = (h.at_cell(2, 15), h.at_cell(30, 15), h.outside());
    let none = Modifiers::none();
    h.cx.simulate_mouse_down(from, MouseButton::Left, none);
    h.cx.simulate_mouse_down(outside, MouseButton::Right, none);
    h.cx.simulate_mouse_up(outside, MouseButton::Right, none);
    h.cx.simulate_mouse_move(to, MouseButton::Left, none);
    h.cx.simulate_mouse_up(to, MouseButton::Left, none);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [
            report(Down, 0, (2, 15)),
            report(Move, 0, (30, 15)),
            report(Up, 0, (30, 15))
        ]
    );
    h.wait(super::super::drag_notice::GRACE);
    assert_eq!(h.notice(), None);
}

/// What was under way when the terminal went inert must not finish behind the veil: a selection drag would copy at its
/// release and a press on a link would open it. Specified: a drag begun, then inert, then moved and released, copies
/// nothing; a press on a web link, then inert, then released, opens nothing.
#[gpui::test]
fn going_inert_drops_a_drag_and_a_link_press_under_way(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("go https://example.com/x and more words");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
    let (from, mid, to) = (h.at_cell(20, 0), h.at_cell(23, 0), h.at_cell(26, 0));
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(mid, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selected_text())
            .is_some(),
        "the premise: the drag has selected"
    );
    h.inert(true);
    h.cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.cx.read_from_clipboard().and_then(|item| item.text()),
        Some("before".to_string()),
        "the drag copied nothing"
    );
    h.inert(false);
    let link = h.at_cell(5, 0);
    h.rest_on(link);
    assert_eq!(
        h.hovered().as_deref(),
        Some("https://example.com/x"),
        "the premise: the press lands on a hovered web link"
    );
    h.cx.simulate_mouse_down(link, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.inert(true);
    h.cx.simulate_mouse_up(link, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.cx.opened_url(), None, "the link press opened nothing");
}

/// A paste is the user's input like a key: one still reading the clipboard when the terminal goes inert must not reach
/// the program, even if the terminal is no longer inert when the read answers (the inert check at sending would let it
/// through then). Specified: with the paste asked for, made inert and back in the same update, so the paste is still in
/// flight, nothing is sent; the same paste with no inert step in between is sent, which is the premise.
#[gpui::test]
fn a_paste_in_flight_when_the_terminal_goes_inert_is_dropped(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.cx.write_to_clipboard(ClipboardItem::new_string("pasted".into()));
    h.cx.update(|window, cx| {
        owner.update(cx, |owner, cx| owner.paste(&actions::Paste, window, cx));
    });
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [(paste("pasted", true), true)],
        "the premise: the same paste, with nothing in between, is sent"
    );
    h.cx.update(|window, cx| {
        owner.update(cx, |owner, cx| {
            owner.paste(&actions::Paste, window, cx);
            owner.set_inert(true, cx);
            owner.set_inert(false, cx);
        });
    });
    settle(h.cx);
    assert_eq!(h.sent(), [], "the paste in flight was dropped");
}

/// The card standing over an inert terminal is where the keyboard belongs (`CONTRACT/keyboard-focus.md`: a card's
/// controls are reached by Tab), so the terminal under it must leave the Tab order and take it back when it returns.
/// Tab inside a focused terminal is the program's, so this walks in from the window's root. Specified: from the root,
/// with the first of two terminals inert, Tab lands on the second, passing the first; with neither inert, Tab lands on
/// the first.
#[gpui::test]
fn an_inert_terminal_is_no_tab_stop(cx: &mut TestAppContext) {
    let mut h = harness_with(cx, true);
    let (first, second) = (h.owner.clone(), h.second.clone().unwrap().0);
    assert!(
        !h.focused(&first) && !h.focused(&second),
        "the premise: focus rests on the root"
    );
    h.inert(true);
    keys(h.cx, "tab");
    assert!(
        h.focused(&second) && !h.focused(&first),
        "Tab passes the inert terminal"
    );
}

/// [`an_inert_terminal_is_no_tab_stop`]'s other half, from a fresh window: with neither of two terminals inert, Tab
/// from the root lands on the first, so the first is a Tab stop again once it is not inert.
#[gpui::test]
fn a_terminal_that_is_not_inert_is_a_tab_stop(cx: &mut TestAppContext) {
    let mut h = harness_with(cx, true);
    let first = h.owner.clone();
    h.inert(true);
    h.inert(false);
    keys(h.cx, "tab");
    assert!(h.focused(&first), "Tab lands on the first terminal");
}

impl Harness<'_> {
    /// Push the shared **Color terminal frames by host** preference.
    fn color_frames(&mut self, on: bool) {
        self.helm
            .push(farhelm_proto::ui_channel::CollectionChanges {
                collection: farhelm_proto::ui_channel::Collection::Preferences,
                meta: test_support::meta(&[farhelm_proto::ui_channel::PREFERENCES_KEY]),
                upsert: vec![farhelm_proto::ui_channel::KeyedEntry {
                    key: farhelm_proto::ui_channel::PREFERENCES_KEY.into(),
                    value: serde_json::json!({ "color_terminal_frames": on }),
                }],
                remove: Vec::new(),
            });
        settle(self.cx);
    }

    /// Push host 2 (the remote harness's session's host) with identity color `color`, a wire word.
    fn host_color(&mut self, color: &str) {
        self.push_remote_host(|host| host["color"] = serde_json::json!(color));
    }

    /// Push host 2 (the remote harness's session's host) as [`remote_hosts`] lists it, changed by `change`, as the helm
    /// pushes an edited host.
    fn push_remote_host(&mut self, change: impl FnOnce(&mut serde_json::Value)) {
        let hosts = remote_hosts();
        let mut host = hosts.iter().find(|host| host["id"] == 2).unwrap().clone();
        change(&mut host);
        let keys: Vec<String> = hosts
            .iter()
            .map(|host| farhelm_proto::ui_channel::HostView::key(host["id"].as_i64().unwrap()))
            .collect();
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
        self.helm
            .push(farhelm_proto::ui_channel::CollectionChanges {
                collection: farhelm_proto::ui_channel::Collection::Hosts,
                meta: test_support::meta(&keys),
                upsert: vec![farhelm_proto::ui_channel::KeyedEntry {
                    key: farhelm_proto::ui_channel::HostView::key(2),
                    value: host,
                }],
                remove: Vec::new(),
            });
        settle(self.cx);
    }

    /// The frame's color as the terminal last took it from the pushed state.
    fn frame(&mut self) -> Option<farhelm_proto::host_appearance::HostColor> {
        self.read(|owner, _| owner.frame())
    }
}

/// R-64VZZ, R-X4C6X and R-Y77ME, with R-VBCAF making the switch shared: the frame switch "starts off; when on, every
/// session's thin terminal frame takes its host icon's color"; "a default-color host uses the ordinary foreground
/// color"; "A host color change updates open session frames through the existing hosts feed, and a change of the switch
/// applies immediately". Specified: with the preference unset no frame is drawn; turned on, the frame is drawn in the
/// host's color (the default color, for this host); the host's color changing changes the frame's at once; turned off,
/// the frame goes.
#[gpui::test]
fn the_frame_takes_the_hosts_color_while_the_preference_is_on(cx: &mut TestAppContext) {
    use farhelm_proto::host_appearance::HostColor;
    let mut h = remote_harness(cx);
    h.attach_showing("hello");
    let _ = h.helm.commands();
    assert_eq!(h.frame(), None, "off by default");
    assert!(h.cx.debug_bounds(HOST_FRAME_ID).is_none());
    let _ = h.fake().received();
    h.color_frames(true);
    redraw(h.cx);
    assert_eq!(
        h.frame(),
        Some(HostColor::Default),
        "the host's color, here the default"
    );
    assert!(h.cx.debug_bounds(HOST_FRAME_ID).is_some(), "drawn");
    assert!(
        !h.fake()
            .received()
            .iter()
            .any(|request| matches!(request, FakeTerminalRequest::Resize { .. })),
        "the terminal's size does not change"
    );
    h.host_color("teal");
    assert_eq!(
        h.frame(),
        Some(HostColor::Teal),
        "a host color change applies at once"
    );
    h.color_frames(false);
    assert_eq!(h.frame(), None, "and turning it off takes the frame away");
    assert!(h.cx.debug_bounds(HOST_FRAME_ID).is_none());
}

/// The frame follows the preference as the store holds it when the terminal opens, not only its changes after: a
/// session opened while the preference is already on is framed from its first frame. Specified: a remote session's
/// terminal made with the preference on and its host colored teal draws the teal frame at once.
#[gpui::test]
fn a_terminal_opened_with_the_preference_on_is_framed(cx: &mut TestAppContext) {
    use farhelm_proto::host_appearance::HostColor;
    let hosts: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../farhelm-helm/http-contract/host-list.json"
    ))
    .unwrap();
    let entries: Vec<_> = hosts["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|host| {
            let mut host = host.clone();
            if host["id"] == 2 {
                host["color"] = serde_json::json!("teal");
            }
            farhelm_proto::ui_channel::KeyedEntry {
                key: farhelm_proto::ui_channel::HostView::key(host["id"].as_i64().unwrap()),
                value: host,
            }
        })
        .collect();
    let keys: Vec<String> = entries.iter().map(|entry| entry.key.clone()).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let more = vec![
        test_support::sessions(&["s1"]),
        farhelm_proto::ui_channel::CollectionState {
            collection: farhelm_proto::ui_channel::Collection::Hosts,
            meta: test_support::meta(&keys),
            entries,
        },
        farhelm_proto::ui_channel::CollectionState {
            collection: farhelm_proto::ui_channel::Collection::Preferences,
            meta: test_support::meta(&[farhelm_proto::ui_channel::PREFERENCES_KEY]),
            entries: vec![farhelm_proto::ui_channel::KeyedEntry {
                key: farhelm_proto::ui_channel::PREFERENCES_KEY.into(),
                value: serde_json::json!({ "color_terminal_frames": true }),
            }],
        },
    ];
    let mut h = harness_connected(cx, false, more);
    h.attach_showing("hello");
    assert_eq!(h.frame(), Some(HostColor::Teal));
    assert!(
        h.cx.debug_bounds(HOST_FRAME_ID).is_some(),
        "drawn from the start"
    );
}

// ---- Mouse reporting -----------------------------------------------------------------------------------------------

/// A mouse report as the terminal sends it, with no modifier held.
fn report(kind: MouseEventKind, button: i8, (x, y): (u16, u16)) -> (GridInput, bool) {
    (
        GridInput::Mouse {
            kind,
            button,
            x,
            y,
            mods: 0,
        },
        true,
    )
}

/// A program that turned mouse reporting on gets the presses and releases of every button at the cell under the
/// pointer, in each mode; drag mode adds moves while a button is held and motion mode moves with none, each only
/// in a cell the last report did not name (the format leaves de-duplication to the client). Nothing the program did not ask for
/// is sent: click mode gets no moves. These are what full-screen programs (editors, agents) build their mouse
/// support on.
#[gpui::test]
fn the_program_gets_the_mouse_reports_its_mode_asks_for(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Move, Up};
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let owner = h.owner.clone();
    h.choose(&owner);
    let (a, b) = (h.at_cell(2, 1), h.at_cell(6, 1));
    let none = Modifiers::none();

    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    h.cx.simulate_mouse_down(a, MouseButton::Left, none);
    h.cx.simulate_mouse_move(b, MouseButton::Left, none);
    h.cx.simulate_mouse_up(b, MouseButton::Left, none);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [report(Down, 0, (2, 1)), report(Up, 0, (6, 1))],
        "click mode: no moves"
    );
    h.cx.simulate_mouse_down(a, MouseButton::Right, none);
    h.cx.simulate_mouse_up(a, MouseButton::Right, none);
    h.cx.simulate_mouse_down(a, MouseButton::Middle, none);
    h.cx.simulate_mouse_up(a, MouseButton::Middle, none);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [
            report(Down, 2, (2, 1)),
            report(Up, 2, (2, 1)),
            report(Down, 1, (2, 1)),
            report(Up, 1, (2, 1))
        ],
        "the right and middle buttons too"
    );

    h.fake().output(mouse_mode("drag"));
    settle(h.cx);
    let b_again = b + point(px(1.), px(0.));
    h.cx.simulate_mouse_down(a, MouseButton::Left, none);
    h.cx.simulate_mouse_move(b, MouseButton::Left, none);
    h.cx.simulate_mouse_move(b_again, MouseButton::Left, none);
    h.cx.simulate_mouse_up(b, MouseButton::Left, none);
    h.cx.simulate_mouse_move(a, None, none);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [
            report(Down, 0, (2, 1)),
            report(Move, 0, (6, 1)),
            report(Up, 0, (6, 1))
        ],
        "drag mode: one move per new cell while held, none without a button"
    );

    // Two buttons held: moves report the lower one (left before right), whichever the platform says was pressed last.
    h.cx.simulate_mouse_down(a, MouseButton::Left, none);
    h.cx.simulate_mouse_down(a, MouseButton::Right, none);
    h.cx.simulate_mouse_move(b, MouseButton::Right, none);
    h.cx.simulate_mouse_up(b, MouseButton::Right, none);
    h.cx.simulate_mouse_up(b, MouseButton::Left, none);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [
            report(Down, 0, (2, 1)),
            report(Down, 2, (2, 1)),
            report(Move, 0, (6, 1)),
            report(Up, 2, (6, 1)),
            report(Up, 0, (6, 1))
        ],
        "a chord drags with the left button"
    );

    h.fake().output(mouse_mode("motion"));
    settle(h.cx);
    h.cx.simulate_mouse_move(b, None, none);
    h.cx.simulate_mouse_move(b_again, None, none);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [report(Move, -1, (6, 1))],
        "motion mode: moves with no button"
    );
}

/// A press that goes to the program is input like a key: it clears the local selection and brings a scrolled view
/// back to the live screen. A release the window never saw (the button let go outside it) is still reported, at the
/// next move, so the program is not left thinking a button is held.
#[gpui::test]
fn a_reported_press_clears_the_selection_and_a_lost_release_is_reported(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Up};
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let owner = h.owner.clone();
    h.choose(&owner);
    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.drag(from, to, Modifiers::none());
    let selection = |h: &mut Harness| {
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).selection())
    };
    assert!(
        selection(&mut h).is_some(),
        "the premise: something is selected"
    );
    h.fake().output(mouse_mode("drag"));
    settle(h.cx);
    let at = h.at_cell(3, 0);
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(selection(&mut h), None, "the report cleared the selection");
    h.cx.simulate_mouse_move(at, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.sent(), [report(Down, 0, (3, 0)), report(Up, 0, (3, 0))]);
}

/// A press reported to the program is input like a key, so a view scrolled back into the history comes back to the
/// live screen with it: the program acts on the cell of the screen it drew, and a view left in the history would show
/// the user something other than what the click acted on. The old app's "a mouse report brings a scrolled-back view to
/// the bottom and clears the selection, as input does"; the selection half is also the test above's.
///
/// Specified: with history scrolled back by the wheel and a selection made while reporting was off, turning click
/// reporting on leaves the view scrolled back; a click then sends a press and a release at the clicked cell, the view
/// follows the live screen again, and the selection is gone.
#[gpui::test]
fn a_reported_press_brings_a_scrolled_back_view_to_the_live_screen(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Up};
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.drag(from, to, Modifiers::none());
    assert!(
        h.selection().is_some(),
        "the premise: something is selected"
    );
    h.wheel(1.);
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    assert!(
        !h.following(),
        "the premise: scrolled back, and turning reporting on leaves the view there"
    );
    assert_eq!(h.sent(), [], "the premise: nothing sent yet");
    assert!(
        h.selection().is_some(),
        "the premise: the wheel and the mode change left the selection"
    );

    let at = h.at_cell(2, 1);
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.sent(), [report(Down, 0, (2, 1)), report(Up, 0, (2, 1))]);
    assert!(
        h.following(),
        "the report brought the view to the live screen"
    );
    assert_eq!(h.selection(), None);
}

/// Moving the mouse is not typing. A program that tracks all motion hears of every cell the pointer crosses, and when
/// that counted as input, just moving the mouse over the terminal dropped the selection the user was about to copy and
/// threw them out of the history they were reading.
///
/// Specified: with history scrolled back and a selection, motion with no button held is reported in motion mode, and
/// the view and the selection stay. A press is still input and brings the view back, and so does a drag's move after the
/// view was scrolled away again under the held button.
#[gpui::test]
fn reported_motion_leaves_the_view_and_the_selection_alone(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Move, Up};
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.wheel(1.);
    let (from, to) = (h.at_cell(0, 0), h.at_cell(2, 0));
    h.drag(from, to, Modifiers::none());
    let selected = h.selection();
    h.fake().output(mouse_mode("motion"));
    settle(h.cx);
    assert!(
        selected.is_some() && !h.following(),
        "the premise: selected and scrolled back"
    );
    assert_eq!(h.sent(), [], "the premise: nothing sent yet");

    let none = Modifiers::none();
    let (a, b) = (h.at_cell(2, 1), h.at_cell(6, 1));
    h.cx.simulate_mouse_move(a, None, none);
    settle(h.cx);
    h.cx.simulate_mouse_move(b, None, none);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [report(Move, -1, (2, 1)), report(Move, -1, (6, 1))]
    );
    assert!(!h.following(), "the view stays in the history");
    assert_eq!(h.selection(), selected);

    h.cx.simulate_mouse_down(b, MouseButton::Left, none);
    settle(h.cx);
    assert!(h.following(), "a press is input");
    assert_eq!(h.selection(), None);
    h.scroll_view(-2);
    assert!(!h.following(), "the premise: scrolled away under the press");
    h.cx.simulate_mouse_move(a, MouseButton::Left, none);
    settle(h.cx);
    assert!(h.following(), "a drag is input");
    h.cx.simulate_mouse_up(a, MouseButton::Left, none);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [
            report(Down, 0, (6, 1)),
            report(Move, 0, (2, 1)),
            report(Up, 0, (2, 1))
        ]
    );
}

/// Under mouse reporting the wheel on the ordinary screen is the program's, not a scroll through the terminal's own
/// history: an editor or agent with mouse support scrolls its own content and would otherwise see nothing while the
/// terminal scrolled lines the program does not know about. The alternate screen's wheel has a test of its own; this is
/// the primary screen's, where history exists and the wrong owner would visibly scroll it (the wheel step of the old
/// app's "the mouse reports cells only in the modes the program asked for").
///
/// Specified: on the primary screen with 40 history lines and click reporting on, a notch toward older lines and one
/// toward newer each send one wheel report, buttons 0 and 1, at the cell under the pointer, and the view keeps
/// following the live screen.
#[gpui::test]
fn the_wheel_under_mouse_reporting_is_the_programs_on_the_primary_screen(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    assert!(
        h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).scroll_position())
            .scrollable(),
        "the premise: there is history the wheel could scroll"
    );
    h.wheel(1.);
    h.wheel(-1.);
    let under = h
        .read(|owner, cx| owner.cell_at(point(px(200.), px(200.)), cx))
        .unwrap();
    assert_eq!(
        h.sent(),
        [
            report(MouseEventKind::Wheel, 0, under),
            report(MouseEventKind::Wheel, 1, under)
        ]
    );
    assert!(h.following(), "the terminal's own history did not scroll");
}

/// A drag the program follows can leave the terminal and be let go outside it, and the program must still hear where
/// it went and that it ended: an editor extending a selection to the bottom of its window, or a pane divider being
/// dragged, would otherwise be left with its button held. Positions outside the grid are reported at its nearest cell,
/// the old app's clamp. Once released, a move with no button is no longer a drag.
///
/// Specified: under drag reporting, a press at cell (1, 0), a move to (4, 2), a move within that cell, a move to a
/// point below and right of the grid, a release there, and then a move with no button over the grid send exactly a
/// press at (1, 0), a move at (4, 2), and a move and a release at the grid's last cell.
#[gpui::test]
fn a_reported_drag_released_outside_the_grid_ends_at_its_last_cell(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Move, Up};
    let mut h = harness(cx);
    h.attach_showing("hello world");
    h.fake().output(mouse_mode("drag"));
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    let (cols, rows) = h.read(|owner, cx| {
        let view = owner.committed.as_ref().unwrap().read(cx);
        (view.cols, u16::try_from(view.rows.len()).unwrap())
    });
    let last = (cols - 1, rows - 1);
    let outside = h.at_cell(last.0, last.1) + point(px(300.), px(200.));
    assert!(
        outside.x > px(PANE.0) && outside.y > px(PANE.1),
        "the premise: {outside:?} is outside the terminal's pane"
    );
    let none = Modifiers::none();
    let (a, b, over) = (h.at_cell(1, 0), h.at_cell(4, 2), h.at_cell(2, 2));
    h.cx.simulate_mouse_down(a, MouseButton::Left, none);
    h.cx.simulate_mouse_move(b, MouseButton::Left, none);
    h.cx.simulate_mouse_move(b + point(px(1.), px(0.)), MouseButton::Left, none);
    h.cx.simulate_mouse_move(outside, MouseButton::Left, none);
    h.cx.simulate_mouse_up(outside, MouseButton::Left, none);
    h.cx.simulate_mouse_move(over, None, none);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [
            report(Down, 0, (1, 0)),
            report(Move, 0, (4, 2)),
            report(Move, 0, last),
            report(Up, 0, last)
        ]
    );
}

/// A program's mouse reporting is part of its terminal state, so a reattach that replays a screen with reporting on
/// brings the reports back at once, without the program having to ask again (the client half of the old app's
/// `mouse-modes-restored-on-reattach`; that the supervisor's replay carries the mode is the supervisor's to test).
#[gpui::test]
fn mouse_reporting_survives_a_reattach(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Up};
    let mut h = harness(cx);
    h.attach_showing("hello world");
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    let at = h.at_cell(1, 0);
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [report(Down, 0, (1, 0)), report(Up, 0, (1, 0))],
        "the premise: reporting is on before the reconnect"
    );
    h.fake().drop_link();
    let asked = h.fake().attach();
    for message in screen(asked.cols, asked.rows, "again", serde_json::Value::Null) {
        h.fake().output(message);
    }
    // The supervisor's replay carries the program's mode in its state, as for any other attach.
    h.fake().output(mouse_mode("click"));
    h.fake().replay_complete();
    settle(h.cx);
    assert!(
        h.read(|owner, _| owner.is_live()),
        "the premise: live again"
    );
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.sent(), [report(Down, 0, (1, 0)), report(Up, 0, (1, 0))]);
}

// ---- The drag-copy notice --------------------------------------------------------------------------------------------

/// The generic notice's words on this platform, as R-5QGED has them: the program handles selection itself, use its own
/// copy command, or hold this platform's forcing modifier.
fn generic_notice() -> String {
    super::super::drag_notice::text(None, THIS_PLATFORM)
}

impl Harness<'_> {
    /// Show "hello world" with the program's mouse reporting on in `mode`, and focus the terminal.
    fn attach_reporting(&mut self, mode: &str) {
        self.attach_showing("hello world");
        self.fake().output(mouse_mode(mode));
        settle(self.cx);
        let owner = self.owner.clone();
        self.choose(&owner);
        let _ = self.sent();
    }

    /// A plain primary drag across row 15, from column 2 to column 30: deep enough in the pane for the notice to fit
    /// three rows above its release, and well past the drag threshold. Returns the release point.
    pub(in crate::terminal) fn plain_drag(&mut self) -> Point<Pixels> {
        let (from, to) = (self.at_cell(2, 15), self.at_cell(30, 15));
        self.drag(from, to, Modifiers::none());
        to
    }

    /// Let `duration` pass and draw the frames that follow (the notice's layer opens after the frame that draws its
    /// anchor, and a put-away notice's layer closes after the next).
    pub(in crate::terminal) fn wait(&mut self, duration: std::time::Duration) {
        advance(self.cx, duration);
        redraw(self.cx);
        redraw(self.cx);
    }

    /// The notice's text, if its layer is open and drawn; `None` otherwise. Checks that the owner's state and what is
    /// drawn agree.
    pub(in crate::terminal) fn notice(&mut self) -> Option<String> {
        let owner = self.owner.clone();
        let open = self
            .cx
            .update(|window, cx| owner.read(cx).drag_notice_open(window, cx));
        let drawn = self
            .cx
            .debug_bounds(super::super::drag_notice::NOTICE_ID)
            .is_some();
        assert_eq!(
            open, drawn,
            "the notice's layer is open exactly while it is drawn"
        );
        open.then(|| {
            self.read(|owner, _| {
                owner
                    .drag_notice
                    .shown
                    .as_ref()
                    .map(|shown| shown.text.to_string())
                    .unwrap_or_default()
            })
        })
    }

    /// A plain drag under mouse reporting, and the grace window after it, ending with the notice shown.
    fn raise_notice(&mut self) -> Point<Pixels> {
        let release = self.plain_drag();
        self.wait(super::super::drag_notice::GRACE);
        assert_eq!(
            self.notice(),
            Some(generic_notice()),
            "the premise: the drag raised the notice"
        );
        release
    }
}

/// Why this matters: a program under mouse reporting takes a plain drag itself, so Farhelm copies nothing; a program
/// that only draws a highlight leaves the user with an unchanged clipboard and no clue why (R-5QGED).
///
/// Spec: after a plain primary drag under mouse reporting with no clipboard write, the notice appears once the
/// 1.5-second grace window has passed, not before, with the generic words for this platform (their wording is
/// `only_codex_has_its_own_copy_instruction`'s to pin).
#[gpui::test]
fn a_plain_drag_under_mouse_reporting_raises_the_notice_after_the_grace_window(
    cx: &mut TestAppContext,
) {
    use MouseEventKind::{Down, Up};
    let mut h = harness(cx);
    h.attach_reporting("click");
    h.set_clipboard("someone else's");
    h.plain_drag();
    assert_eq!(
        h.sent(),
        [report(Down, 0, (2, 15)), report(Up, 0, (30, 15))],
        "the premise: the program took the drag"
    );
    assert_eq!(
        h.clipboard().as_deref(),
        Some("someone else's"),
        "the premise: nothing was copied"
    );
    h.wait(super::super::drag_notice::GRACE - std::time::Duration::from_millis(1));
    assert_eq!(h.notice(), None, "the program still has time to copy");
    h.wait(std::time::Duration::from_millis(1));
    let text = h
        .notice()
        .expect("the notice shows once the grace window is over");
    assert_eq!(text, generic_notice());
}

/// Why this matters: the notice is only useful if it appears exactly when a drag copied nothing; one after a drag
/// that made Farhelm's own selection, or after a click, is noise users learn to ignore. And a forced drag never raises
/// it, even one that selected nothing: telling that user to hold the key they are holding would be wrong.
///
/// Spec: no notice after a drag with the forcing modifier under mouse reporting (which selects and copies), nor after
/// a click, a forced drag past the drag threshold that stayed in its cell and selected nothing, a right-button drag, or
/// a plain drag with mouse reporting off (which selects and copies).
#[gpui::test]
fn no_notice_after_a_forced_drag_a_click_or_a_drag_without_mouse_reporting(
    cx: &mut TestAppContext,
) {
    let grace = super::super::drag_notice::GRACE;
    let mut h = harness(cx);
    h.attach_reporting("drag");
    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.drag(from, to, forcing());
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hello"),
        "the premise: the forced drag selected and copied"
    );
    h.wait(grace);
    assert_eq!(h.notice(), None, "a forced drag");

    // The click also clears the forced drag's selection (a reported press does), so the forced press after it starts
    // a selection of its own rather than extending that one, which Shift, the forcing key off a Mac, would do.
    let click = h.at_cell(3, 15);
    h.drag(click, click + point(px(3.), px(0.)), Modifiers::none());
    assert!(
        !h.sent().is_empty(),
        "the premise: the program took the click"
    );
    h.wait(grace);
    assert_eq!(
        h.notice(),
        None,
        "a click (the pointer moved less than the drag threshold)"
    );

    // Straight down inside the row, so the drag passes the threshold without reaching another cell's boundary.
    let still = h.at_cell(3, 15);
    h.drag(still, still + point(px(0.), px(5.)), forcing());
    assert!(
        h.selection().is_none_or(|selection| selection.is_empty()),
        "the premise: the forced drag selected nothing ({:?})",
        h.selection()
    );
    h.wait(grace);
    assert_eq!(
        h.notice(),
        None,
        "a forced press is Farhelm's even when it selected nothing"
    );

    let (right_from, right_to) = (h.at_cell(2, 15), h.at_cell(30, 15));
    h.cx.simulate_mouse_down(right_from, MouseButton::Right, Modifiers::none());
    h.cx.simulate_mouse_move(right_to, MouseButton::Right, Modifiers::none());
    h.cx.simulate_mouse_up(right_to, MouseButton::Right, Modifiers::none());
    settle(h.cx);
    assert!(
        !h.sent().is_empty(),
        "the premise: the program took the right-button drag"
    );
    h.wait(grace);
    assert_eq!(h.notice(), None, "a right-button drag");

    h.fake().output(mouse_mode("off"));
    settle(h.cx);
    h.set_clipboard("someone else's");
    h.drag(from, to, Modifiers::none());
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hello"),
        "the premise: without reporting the drag copied"
    );
    h.wait(grace);
    assert_eq!(h.notice(), None, "a drag without mouse reporting");
}

/// R-XZJZF fixes where the notice sits so it stays clear of the row the user just dragged over and inside the window:
/// its bottom edge three terminal rows above the release when that fits the pane and the window, else its top three
/// rows below, else 6 pixels above, clamped; horizontally centred on the release and clamped. These are the old unit
/// cases (`copy-on-select.test.js` at the reference commit): a 800 by 600 window, a pane from 100 to 500, rows of 20
/// pixels and a notice of 200 by 50. R-XZJZF's "the window" is the area the window's content is laid out in, which
/// the layer manager hands the rule, so the last cases put that area's corner away from the window's: a notice kept
/// inside the whole window instead would sit over whatever lies outside that area (a title bar).
#[test]
fn the_notice_sits_three_rows_from_the_release_with_its_fallbacks() {
    use super::super::drag_notice::place;
    let window = Bounds::new(point(px(0.), px(0.)), gpui::size(px(800.), px(600.)));
    let size = gpui::size(px(200.), px(50.));
    let pane = |top: f32, bottom: f32| {
        Some(Bounds::from_corners(
            point(px(0.), px(top)),
            point(px(800.), px(bottom)),
        ))
    };
    let at = |x: f32, y: f32, pane: Option<Bounds<Pixels>>, row_height: f32| {
        let placed = place(point(px(x), px(y)), pane, row_height, size, window);
        (f32::from(placed.x), f32::from(placed.y))
    };
    assert_eq!(
        at(300., 400., pane(100., 500.), 20.),
        (200., 290.),
        "three rows above"
    );
    assert_eq!(
        at(300., 210., pane(100., 500.), 20.),
        (200., 100.),
        "an exact fit at the pane's top is enough room"
    );
    assert_eq!(
        at(300., 130., pane(100., 500.), 20.),
        (200., 190.),
        "three rows below when only that fits"
    );
    assert_eq!(
        at(300., 140., pane(100., 180.), 20.),
        (200., 84.),
        "a pane too short for either: 6 pixels above, clamped"
    );
    for (row_height, top) in [(10., 320.), (20., 290.), (30., 260.)] {
        assert_eq!(
            at(300., 400., pane(100., 500.), row_height),
            (200., top),
            "the gap is three rows of {row_height}"
        );
    }
    for (x, y) in [(0., 0.), (800., 600.), (300., 10.)] {
        let (left, top) = at(x, y, pane(100., 500.), 20.);
        assert!(
            left >= 4. && left + 200. <= 796.,
            "inside the window across at ({x}, {y})"
        );
        assert!(
            top >= 4. && top + 50. <= 596.,
            "inside the window down at ({x}, {y})"
        );
    }
    let wide = place(
        point(px(300.), px(400.)),
        None,
        20.,
        gpui::size(px(900.), px(50.)),
        window,
    );
    assert_eq!(
        f32::from(wide.x),
        4.,
        "a notice wider than the window starts at its left edge"
    );
    assert_eq!(
        at(300., 400., None, 20.),
        (200., 344.),
        "no pane drawn: the clamped fallback"
    );

    let content = Bounds::from_corners(point(px(100.), px(40.)), point(px(700.), px(560.)));
    let inside = |x: f32, y: f32, pane: Option<Bounds<Pixels>>| {
        let placed = place(point(px(x), px(y)), pane, 20., size, content);
        (f32::from(placed.x), f32::from(placed.y))
    };
    assert_eq!(
        inside(50., 50., pane(40., 80.)),
        (104., 44.),
        "the fallback is clamped 4 pixels inside the area's top left corner, not the window's"
    );
    assert_eq!(
        inside(750., 590., pane(570., 600.)),
        (496., 506.),
        "and inside its bottom right corner"
    );
    assert_eq!(
        inside(300., 130., pane(0., 600.)),
        (200., 190.),
        "room above counts only inside the area: three rows above would start at 20, over its top, so it goes below"
    );
}

/// The placement rule above must be the one the drawn notice follows, with the terminal's own row height and pane.
/// Specified: a notice raised by a drag released deep in the pane is drawn with its bottom edge three terminal rows
/// above the release and centred on it; one released on the top row, where there is no room above, is drawn with its
/// top edge three rows below.
#[gpui::test]
fn the_drawn_notice_sits_three_terminal_rows_from_its_release(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_reporting("click");
    let row = h.read(|owner, cx| {
        let view = owner.committed.as_ref().unwrap().read(cx);
        owner.placement(view, cx).unwrap().cell_height
    });
    let release = h.raise_notice();
    let drawn =
        h.cx.debug_bounds(super::super::drag_notice::NOTICE_ID)
            .unwrap();
    let close = |a: Pixels, b: f32| (f32::from(a) - b).abs() <= 1.;
    assert!(
        close(drawn.bottom(), f32::from(release.y) - 3. * row),
        "bottom {:?} three {row}-pixel rows above {:?}",
        drawn.bottom(),
        release.y
    );
    assert!(
        close(drawn.center().x, f32::from(release.x)),
        "centred on the release"
    );

    let (from, to) = (h.at_cell(2, 0), h.at_cell(30, 0));
    h.drag(from, to, Modifiers::none());
    h.wait(super::super::drag_notice::GRACE);
    assert!(
        h.notice().is_some(),
        "the premise: the second drag raised the notice"
    );
    let drawn =
        h.cx.debug_bounds(super::super::drag_notice::NOTICE_ID)
            .unwrap();
    assert!(
        close(drawn.top(), f32::from(to.y) + 3. * row),
        "top {:?} three rows below {:?}",
        drawn.top(),
        to.y
    );
}

/// Why this matters: R-CVZHA has the notice stay for 30 seconds or until its × is clicked, and "dismissal keeps
/// terminal focus and sends no input". A dismissal that sent the press on would click the program
/// under it, and one that moved focus would leave the user typing nowhere.
///
/// Spec: with the terminal focused, the press on × is not a press in the terminal (the notice is still up while the
/// button is held, where a terminal press would have put it away), its click hides the notice, the terminal keeps
/// focus and the program hears nothing.
#[gpui::test]
fn the_notices_x_puts_it_away_keeping_focus_and_sending_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_reporting("click");
    h.raise_notice();
    let _ = h.sent();
    let dismiss = test_support::center(h.cx, super::super::drag_notice::DISMISS_ID);
    let grid = h.read(|owner, _| owner.grid_origin.unwrap());
    assert!(
        dismiss.x > grid.x && dismiss.y > grid.y,
        "the premise: × lies over the grid, where a press would otherwise be reported"
    );
    h.rest_on(dismiss);
    let owner = h.owner.clone();
    assert!(
        h.focused(&owner),
        "the premise: the terminal holds focus before the press"
    );
    h.cx.simulate_mouse_down(dismiss, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    redraw(h.cx);
    assert!(
        h.notice().is_some(),
        "the press on × is the button's, not the terminal's"
    );
    h.cx.simulate_mouse_up(dismiss, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    redraw(h.cx);
    assert_eq!(h.notice(), None, "× puts it away");
    assert_eq!(h.sent(), [], "the program heard nothing of the press");
    assert!(h.focused(&owner), "the terminal keeps focus");
}

/// Why this matters: the × is the notice's one control, and every control has a role, a name and hover help (the
/// component layer's rule, which the × keeps although it is built from a plain element). The old app's "drag-copy
/// notice: shown only for a drag the program kept without copying" found the × as the button named "Dismiss drag-copy
/// notice" and checked that hovering it showed "Dismiss this notice".
///
/// Spec: with the notice up, the × is drawn as a button named "Dismiss drag-copy notice"; resting the pointer on it
/// shows the hover help "Dismiss this notice", and the notice stays up meanwhile.
#[gpui::test]
fn the_notices_x_is_a_named_button_with_its_hover_help(cx: &mut TestAppContext) {
    let dismiss = super::super::drag_notice::DISMISS_ID;
    let mut h = harness(cx);
    h.attach_reporting("click");
    h.raise_notice();
    let drawn = test_support::frame(h.cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(dismiss))
        .map(|node| (node.role, node.label.map(|label| label.to_string())));
    assert_eq!(
        drawn,
        Some((Some(Role::Button), Some("Dismiss drag-copy notice".into()))),
        "the × is a button with the old name"
    );
    assert_eq!(
        h.hover_help(dismiss).as_deref(),
        Some("Dismiss this notice"),
        "hovering × shows its help"
    );
    assert!(h.notice().is_some(), "hovering × leaves the notice up");
}

/// Why this matters: the scrollbar is the terminal's own, so a drag on it never went to the program and copied
/// nothing it could have copied; a notice saying the program handles selection itself would be wrong there. The
/// scrollbar case of the old unit test "no notice for a gesture that copied or never tried to".
///
/// Spec: with 40 history lines and the program's drag reporting on, a primary press at the top of the scrollbar,
/// dragged past its bottom and released there, moves the view and sends the program nothing, and no notice shows
/// once the grace window has passed; a plain drag over the grid after it still raises the notice.
#[gpui::test]
fn a_drag_on_the_scrollbar_under_mouse_reporting_raises_no_notice(cx: &mut TestAppContext) {
    let grace = super::super::drag_notice::GRACE;
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.fake().output(mouse_mode("drag"));
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    let bar = test_support::bounds(h.cx, "terminal-scrollbar");
    let (top, bottom) = (
        point(bar.center().x, bar.top() + px(2.)),
        point(bar.center().x, bar.bottom() + px(50.)),
    );
    h.cx.simulate_mouse_down(top, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(
        h.text().unwrap().starts_with("h0\n"),
        "the premise: the bar took the press"
    );
    h.cx.simulate_mouse_move(bottom, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(bottom, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(h.following(), "the premise: the bar took the drag");
    assert_eq!(h.sent(), [], "the premise: the program heard nothing of it");
    h.wait(grace);
    assert_eq!(h.notice(), None, "a drag on the scrollbar raises no notice");

    h.plain_drag();
    h.wait(grace);
    assert_eq!(
        h.notice(),
        Some(generic_notice()),
        "the premise holds: a plain drag over the grid still raises it"
    );
}

/// The notice is pointer-transparent apart from its × (R-CVZHA), and "the next mouse press in that terminal" puts it
/// away: a notice that ate presses would block the program under it for 30 seconds. Specified: a press on the
/// notice's words reaches the program as a mouse report at the cell under it, and the notice goes.
#[gpui::test]
fn a_press_on_the_notice_reaches_the_terminal_and_puts_it_away(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Up};
    let mut h = harness(cx);
    h.attach_reporting("click");
    h.raise_notice();
    let _ = h.sent();
    let drawn =
        h.cx.debug_bounds(super::super::drag_notice::NOTICE_ID)
            .unwrap();
    let on_words = drawn.origin + point(px(16.), px(12.));
    let cell = h.read(|owner, cx| owner.cell_at(on_words, cx)).unwrap();
    assert!(
        h.cx.debug_bounds(super::super::drag_notice::DISMISS_ID)
            .is_some_and(|dismiss| !dismiss.contains(&on_words)),
        "the premise: the press lands on the words, not on ×"
    );
    h.cx.simulate_mouse_down(on_words, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(on_words, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    redraw(h.cx);
    assert_eq!(
        h.sent(),
        [report(Down, 0, cell), report(Up, 0, cell)],
        "the press went through to the program"
    );
    assert_eq!(h.notice(), None, "and put the notice away");
}

/// The next press anywhere in the terminal puts the notice away, whatever it lands on and whichever button (the old
/// "a new press dismisses old guidance"); it starts the next gesture, which may raise its own notice. Specified: a
/// right click elsewhere in the grid hides the notice and reaches the program.
#[gpui::test]
fn the_next_press_in_the_terminal_puts_the_notice_away(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Up};
    let mut h = harness(cx);
    h.attach_reporting("click");
    h.raise_notice();
    let _ = h.sent();
    let elsewhere = h.at_cell(60, 2);
    h.cx.simulate_mouse_down(elsewhere, MouseButton::Right, Modifiers::none());
    h.cx.simulate_mouse_up(elsewhere, MouseButton::Right, Modifiers::none());
    settle(h.cx);
    redraw(h.cx);
    assert_eq!(h.sent(), [report(Down, 2, (60, 2)), report(Up, 2, (60, 2))]);
    assert_eq!(h.notice(), None);
}

/// Why this matters: R-CVZHA has the notice stay for 30 seconds, long enough to read without watching for it, and
/// appear on every qualifying drag, so every notice gets its full 30 seconds from when it appears, a notice raised
/// while an earlier one shows included.
///
/// Spec: a notice raised 20 seconds after the first, which is still up then, is still up 30 seconds less a
/// millisecond after it appeared (long past the first one's 30), and gone at 30 seconds.
#[gpui::test]
fn the_notice_goes_after_thirty_seconds(cx: &mut TestAppContext) {
    use super::super::drag_notice::SHOWN_FOR;
    let millisecond = std::time::Duration::from_millis(1);
    let mut h = harness(cx);
    h.attach_reporting("click");
    h.raise_notice();
    h.wait(std::time::Duration::from_secs(20));
    assert!(
        h.notice().is_some(),
        "the premise: the first notice is still up"
    );
    h.raise_notice();
    h.wait(SHOWN_FOR - millisecond);
    assert!(
        h.notice().is_some(),
        "still up just before its own 30 seconds"
    );
    h.wait(millisecond);
    assert_eq!(h.notice(), None, "gone at 30 seconds");
}

/// A program that copies by itself answers a drag with a clipboard write (OSC 52); telling its user that nothing was
/// copied would be wrong. R-5QGED: "Any completed OSC 52 write to the clipboard or primary selection suppresses it
/// during the grace window." Specified: a primary-selection write within the grace window after the release, or a
/// clipboard write between the press and the release, means no notice.
#[gpui::test]
fn a_program_clipboard_write_in_the_grace_window_suppresses_the_notice(cx: &mut TestAppContext) {
    let grace = super::super::drag_notice::GRACE;
    let write = |target: &str, text: &str| -> GridOutput {
        serde_json::from_value(
            serde_json::json!({"t":"clipboard","target":target,"text":text,"last":true}),
        )
        .unwrap()
    };
    let mut h = harness(cx);
    h.attach_reporting("drag");
    h.set_clipboard("someone else's");
    h.plain_drag();
    h.wait(grace / 2);
    h.fake().output(write("primary", ""));
    settle(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("someone else's"),
        "the premise: a primary-selection write leaves the clipboard alone"
    );
    h.wait(grace);
    assert_eq!(
        h.notice(),
        None,
        "a primary-selection write in the grace window"
    );

    let (from, to) = (h.at_cell(2, 15), h.at_cell(30, 15));
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    h.fake().output(write("clipboard", "copied"));
    settle(h.cx);
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("copied"),
        "the premise: the program copied"
    );
    h.wait(grace);
    assert_eq!(h.notice(), None, "a write during the drag");

    h.plain_drag();
    h.wait(grace);
    assert!(
        h.notice().is_some(),
        "the premise holds: a drag with no write still raises it"
    );
}

/// Why this matters: a Codex session's user is told Codex's own copy key, since Codex in its prompt box highlights
/// without copying and Ctrl+C there copies only while the highlight is up (R-5QGED: "For a Codex session's agent
/// terminal the notice names Codex's own copy key instead").
///
/// Spec: the agent terminal of a session the helm lists with the Codex kind shows the notice with Codex's instruction
/// for this platform (its wording is `only_codex_has_its_own_copy_instruction`'s to pin).
#[gpui::test]
fn a_codex_sessions_notice_names_codexs_own_copy_key(cx: &mut TestAppContext) {
    let mut h = harness_connected(cx, false, vec![test_support::sessions(&["s1"])]);
    let kind = h.cx.update(|_, cx| {
        session::current_store(cx)
            .unwrap()
            .read(cx)
            .collections()
            .get::<SessionRow>("s1")
            .map(|row| row.info.agent_kind)
    });
    assert_eq!(
        kind,
        Some(farhelm_proto::AgentKind::Codex),
        "the premise: s1 is listed as Codex"
    );
    h.attach_reporting("click");
    h.plain_drag();
    h.wait(super::super::drag_notice::GRACE);
    let text = h.notice().expect("the notice shows");
    assert_eq!(
        text,
        super::super::drag_notice::text(
            super::super::drag_notice::copy_hint(farhelm_proto::AgentKind::Codex),
            THIS_PLATFORM
        )
    );
}

/// Why this matters: the instruction is only true of Codex (Ctrl+C while the text is highlighted; without a highlight
/// Ctrl+C clears the draft), and telling another agent's user to press Ctrl+C could interrupt it. The terminal's tests
/// compare the notice they see against [`text`](super::super::drag_notice::text), so this is where its words are
/// pinned, words that carry R-5QGED's "use its own copy command, or hold the forcing modifier while dragging".
///
/// Spec: Codex alone has a copy instruction and every other kind gets the generic advice; the generic notice and
/// Codex's read exactly as below, and the forcing key they name is Shift on Linux and Option on a Mac, as the
/// terminal's forcing rule reads it.
#[test]
fn only_codex_has_its_own_copy_instruction() {
    use super::super::drag_notice::{copy_hint, text};
    use farhelm_proto::AgentKind;
    for kind in AgentKind::ALL {
        match copy_hint(*kind) {
            Some(hint) => {
                assert_eq!(*kind, AgentKind::Codex, "{kind:?}");
                assert!(hint.contains("Ctrl+C") && hint.contains("still highlighted"));
            }
            None => assert_ne!(*kind, AgentKind::Codex),
        }
    }
    assert_eq!(
        text(None, Platform::Linux),
        "This program handles mouse selection itself, so this drag did not copy anything. Use the program's own \
         copy command. Or hold Shift while dragging to select and copy here."
    );
    assert_eq!(
        text(None, Platform::Mac),
        "This program handles mouse selection itself, so this drag did not copy anything. Use the program's own \
         copy command. Or hold Option while dragging to select and copy here."
    );
    assert_eq!(
        text(copy_hint(AgentKind::Codex), Platform::Mac),
        "Codex handles mouse selection itself: to copy what you highlighted, press Ctrl+C while it is still \
         highlighted (without a highlight, Ctrl+C clears your draft). Or hold Option while dragging to select and \
         copy here."
    );
}

/// Why this matters: in intercept mode a press on a web link is Farhelm's, withheld from the program with its drag and
/// release, so the program never had the drag and a notice saying it handles mouse selection itself would be wrong
/// (R-FYYPX: "A withheld link press dismisses the drag-copy notice and never raises it").
///
/// Spec: with mouse reporting on and the link choice on intercept, a primary drag pressed on a printed web address and
/// released far from it reaches the program not at all, and no notice shows once the grace window has passed.
#[gpui::test]
fn a_withheld_press_on_a_web_link_never_raises_the_notice(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing(LINKED);
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.link_click("intercept");
    let _ = h.sent();
    let (on, far) = (h.at_cell(5, 0), h.at_cell(30, 15));
    // The pointer comes to rest on the link first, as a real pointer does before a press.
    h.cx.simulate_mouse_move(on, None, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.hovered().as_deref(),
        Some(LINKED_URL),
        "the premise: the pointer rests on the link"
    );
    h.drag(on, far, Modifiers::none());
    assert_eq!(
        h.sent(),
        [],
        "the premise: the press was withheld from the program, its drag and release with it"
    );
    h.wait(super::super::drag_notice::GRACE);
    assert_eq!(h.notice(), None, "a withheld press raises no notice");
}

/// Why this matters: a tab runs a shell, whatever the session's agent is, so telling its user Codex's copy key would be
/// wrong, and Ctrl+C there would interrupt whatever the shell runs. The old app gave a tab the generic advice.
///
/// Spec: in a session the helm lists with the Codex kind, the words the agent terminal's notice gets name Codex's copy
/// key, and the words a tab's notice gets are the generic advice.
#[gpui::test]
fn a_tabs_notice_gives_the_generic_advice_in_a_codex_session(cx: &mut TestAppContext) {
    use super::super::drag_notice::{copy_hint, text};
    let h = harness_connected(cx, false, vec![test_support::sessions(&["s1"])]);
    let connection = h.connection.clone();
    let tab = h.cx.update(|_, cx| {
        let session = connection.read(cx).session().cloned().unwrap();
        let target = TerminalTarget {
            session: "s1".into(),
            tab: Some("t1".into()),
            lease: AttachmentLease::new(),
        };
        cx.new(|cx| AttachedTerminal::new(&session, target, metrics(), opener(Rc::default()), cx))
    });
    let words = |terminal: &Entity<AttachedTerminal>, cx: &mut VisualTestContext| {
        cx.update(|_, cx| text(terminal.read(cx).copy_hint(cx), THIS_PLATFORM))
    };
    assert_eq!(
        words(&h.owner, h.cx),
        text(copy_hint(farhelm_proto::AgentKind::Codex), THIS_PLATFORM),
        "the premise: the session is listed as Codex, and its agent terminal names Codex's copy key"
    );
    assert_eq!(
        words(&tab, h.cx),
        generic_notice(),
        "a tab gets the generic advice"
    );
}

/// Why this matters: a click opens a program's hyperlink only while its destination display is fully visible and not
/// covered (R-7RPY1). The notice lets the pointer through, so drawn over the display it would hide
/// the target that a click on the link then opens, and the display's cover check, a hit test, could not see it. The
/// old app drew the display above the notice; here the notice does not open while the display is (a deviation the
/// parity doc records).
///
/// Spec: with mouse reporting on, a plain drag released on a program's hyperlink, whose destination display opens at
/// the release and is still open when the grace window ends, raises no notice.
#[gpui::test]
fn no_notice_opens_while_a_link_destination_display_is_open(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_hyperlink("click here", "https://example.com/page");
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    let (from, on) = (h.at_cell(2, 15), h.at_cell(2, 0));
    h.drag(from, on, Modifiers::none());
    redraw(h.cx);
    assert!(
        !h.sent().is_empty(),
        "the premise: the program took the drag"
    );
    assert!(
        h.disclosure_shown().0,
        "the premise: the display opened at the release, on the link"
    );
    h.wait(super::super::drag_notice::GRACE);
    assert!(
        h.disclosure_shown().0,
        "the premise: the display is still open as the grace window ends"
    );
    assert_eq!(h.notice(), None, "no notice opens over the display");
}

/// Why this matters: the user who needs the notice is the one who tries to copy right after the drag, and the copy key
/// they press then used to take the notice away before it had shown (R-5QGED). A press in the terminal is different:
/// they have gone on to something else there.
///
/// Specified: with mouse reporting on, a key typed into the terminal between a plain drag and the end of the grace
/// window leaves the notice to appear at its time; a click in the terminal in that time drops it.
#[gpui::test]
fn a_key_in_the_grace_window_leaves_the_notice_and_a_press_in_the_terminal_drops_it(
    cx: &mut TestAppContext,
) {
    let grace = super::super::drag_notice::GRACE;
    let mut h = harness(cx);
    h.attach_reporting("click");
    let release = h.plain_drag();
    let _ = h.sent();
    h.wait(grace / 2);
    keys(h.cx, "c");
    assert!(
        !h.sent().is_empty(),
        "the premise: the key reached the program"
    );
    h.wait(grace / 2);
    assert_eq!(h.notice(), Some(generic_notice()), "a key leaves it");

    // The press that puts this notice away ends in a click, which raises none of its own.
    h.click_with(release, Modifiers::none());
    h.wait(grace);
    assert_eq!(h.notice(), None, "the premise: the notice is gone");
    let release = h.plain_drag();
    h.wait(grace / 2);
    h.click_with(release, Modifiers::none());
    h.wait(grace);
    assert_eq!(h.notice(), None, "a press in the terminal drops it");
}

/// Why this matters: the notice tells the user to try the program's own copy command, which is no help once the program
/// has ended or nothing typed reaches it (R-5QGED).
///
/// Specified: when the program ends, the connection drops, or the terminal goes under the unavailable card between a
/// plain drag and the end of the grace window, no notice appears. A connection that is back before the window ends makes
/// no difference: a copy the program made while nothing was attached never arrives, so the notice could be wrong.
#[gpui::test]
fn no_notice_once_the_terminal_takes_no_input(cx: &mut TestAppContext) {
    let grace = super::super::drag_notice::GRACE;
    for ending in ["exit", "drop", "drop and return", "inert"] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach_reporting("click");
        h.plain_drag();
        h.wait(grace / 2);
        match ending {
            "exit" => {
                let state = serde_json::json!({"t":"state","mouse":"click","focus":false,"alt_screen":false,
                    "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":{"code":0}});
                h.fake().output(serde_json::from_value(state).unwrap());
            }
            "drop" => h.fake().drop_link(),
            "drop and return" => {
                h.fake().drop_link();
                settle(h.cx);
                h.attach_reporting("click");
                assert!(
                    h.read(|owner, _| owner.is_live()),
                    "the premise: live again within the grace window"
                );
            }
            _ => {
                let owner = h.owner.clone();
                h.cx.update(|_, cx| owner.update(cx, |owner, cx| owner.set_inert(true, cx)));
            }
        }
        settle(h.cx);
        h.wait(grace / 2);
        assert_eq!(h.notice(), None, "{ending}");
        app.quit();
    }
}

/// Why this matters: the notice floats above whatever is open, so one that is due while a dialog asks something would
/// lie over the dialog, and one that waited for the dialog to close would come long after its drag (R-5QGED).
///
/// Specified: with a dialog open as the grace window ends, no notice opens, and none opens once the dialog is closed.
#[gpui::test]
fn the_notice_is_dropped_when_a_dialog_is_open_as_the_grace_window_ends(cx: &mut TestAppContext) {
    let grace = super::super::drag_notice::GRACE;
    let mut h = harness(cx);
    h.attach_reporting("click");
    h.plain_drag();
    let only = test_support::handle(h.cx);
    let (dialog, _, _) = test_support::open_dialog(h.cx, vec![("only", only.clone())], &only);
    h.wait(grace);
    assert!(
        test_support::is_open(h.cx, dialog),
        "the premise: the dialog is still open"
    );
    assert_eq!(h.notice(), None, "under a dialog");
    h.cx.update(|window, cx| layers::close(dialog, window, cx));
    h.wait(grace);
    assert_eq!(h.notice(), None, "and after it");
}

// ---- Paste ---------------------------------------------------------------------------------------------------------

/// This platform's chords for the terminal action `action`, as the keymap binds them.
fn chords_of(action: &dyn gpui::Action) -> Vec<&'static str> {
    crate::actions::TERMINAL_KEYS
        .iter()
        .filter_map(|key| Some((key.chord(THIS_PLATFORM)?, key.bind?)))
        .filter(|(chord, bind)| bind(chord).action().partial_eq(action))
        .map(|(chord, _)| chord)
        .collect()
}

/// This platform's paste chords, as the keymap binds them.
fn paste_chords() -> Vec<&'static str> {
    chords_of(&actions::Paste)
}

fn paste(data: &str, last: bool) -> GridInput {
    GridInput::Paste {
        data: data.into(),
        last,
    }
}

/// Speechify checks the focused element before it sends the paste shortcut. A terminal that takes keys but has
/// no accessible role leaves it looking at the window. Connecting after focus has settled must find the live grid
/// as a text area, without offering the program's screen as an editable value.
#[gpui::test]
fn dictation_finds_the_live_terminal_before_paste(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.choose(&h.owner.clone());
    h.cx.simulate_accessibility_activation();
    settle(h.cx);
    let tree =
        h.cx.update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let focused = &tree["nodes"][tree["gpui_focus"].as_str().expect("accessible focus")]["aria"];
    assert_eq!(focused["role"], "MultilineTextInput");
    assert!(focused["value"].is_null());
    h.set_clipboard("blue canoe");
    keys(h.cx, paste_chords()[0]);
    assert_eq!(h.sent(), [(paste("blue canoe", true), true)]);
    h.inert(true);
    let tree =
        h.cx.update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
    assert!(
        !tree.contains("MultilineTextInput"),
        "an inert grid cannot take paste"
    );
}

/// A paste sends the clipboard's text to the program as a paste, not as typing, so the supervisor can bracket it for a
/// program that asked: from each of this platform's chords (Cmd+V on a Mac; Ctrl+Shift+V and Shift+Insert on Linux)
/// and from the action itself, which is how a menu item reaches the focused terminal. The text goes out exactly as
/// copied, an embedded end-of-paste marker included: stripping that marker so it cannot end the paste is the
/// supervisor's sanitizing (`grid_input.rs`), and a second copy here would drift from it.
#[gpui::test]
fn a_paste_sends_the_clipboards_text_as_a_paste(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    let copied = "one\ntwo \u{1b}[201~ three";
    h.cx.write_to_clipboard(ClipboardItem::new_string(copied.into()));
    let chords = paste_chords();
    assert!(
        !chords.is_empty(),
        "the premise: this platform has a paste chord"
    );
    for chord in chords {
        keys(h.cx, chord);
        assert_eq!(h.sent(), [(paste(copied, true), true)], "{chord}");
    }
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(h.sent(), [(paste(copied, true), true)], "the action");
}

/// Count bytes before the supervisor can strip controls or fold CRLF. Sending even the first
/// part of an oversized command could leave a runnable prefix at the prompt. All three paste
/// paths must refuse the whole item, leave one remedy visible and keep the attachment usable.
#[gpui::test]
fn the_paste_limit_counts_original_utf8_bytes(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    let limit = 8 * 1024 * 1024;
    let prefix = "é".repeat(limit / 2 - 1);
    let item = ClipboardItem::new_string(format!("{prefix}\r\n\u{1b}"));
    for route in 0..3 {
        h.cx.write_to_clipboard(ClipboardItem::new_string(format!("{prefix}\r\n\u{1b}")));
        match route {
            0 => keys(h.cx, paste_chords()[0]),
            1 => h.cx.dispatch_action(actions::Paste),
            _ => {
                h.cx.update(|_, cx| owner.update(cx, |terminal, cx| terminal.paste_item(&item, cx)))
            }
        }
        settle(h.cx);
        assert!(h.sent().is_empty());
        assert_eq!(
            h.read(|terminal, cx| terminal.attachments().read(cx).lines_shown()),
            [gpui::SharedString::from(
                "Nothing pasted. The limit is 8 MiB. Try Paste via file upload."
            )]
        );
        h.cx.write_to_clipboard(ClipboardItem::new_string("ok".into()));
        h.cx.dispatch_action(actions::Paste);
        settle(h.cx);
        assert_eq!(h.sent(), [(paste("ok", true), true)]);
        assert!(h.read(|terminal, cx| terminal.attachments().read(cx).lines_shown().is_empty()));
    }

    // The app permits both sizes. A real host may still have earlier input waiting.
    for suffix in ["x", "é"] {
        let text = format!("{prefix}{suffix}");
        h.cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        h.cx.dispatch_action(actions::Paste);
        settle(h.cx);
        let mut joined = String::new();
        for (input, delivered) in h.sent() {
            assert!(delivered);
            let GridInput::Paste { data, .. } = input else {
                panic!("expected paste")
            };
            joined.push_str(&data);
        }
        assert!(joined == text);
    }
}

/// A paste is input the user sends, like a key, so it clears the local selection: the highlight would otherwise stay
/// on text the program may already have redrawn, and the next copy would take that stale range (the paste half of the
/// old app's "typing and pasting clear the selection"; typing is `a_drag_selects_and_copies_and_a_click_does_not`'s).
///
/// Specified: with a drag's selection on the screen, a paste sends the clipboard's text as one paste and leaves no
/// selection.
#[gpui::test]
fn a_paste_clears_the_selection(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let owner = h.owner.clone();
    h.choose(&owner);
    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.drag(from, to, Modifiers::none());
    assert!(
        h.selection().is_some(),
        "the premise: something is selected"
    );
    h.set_clipboard("pasted");
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(h.sent(), [(paste("pasted", true), true)]);
    assert_eq!(h.selection(), None, "the paste cleared the selection");
}

/// A paste of more than a megabyte reaches the program whole and in order, as the old app's large-paste test asked
/// (`terminal-flood.spec.ts` at the reference commit). A single input message over 64 KiB would end the attachment, so
/// the paste goes out as the input mapping's parts, one group, with only the last part closing the paste. The text is
/// a 23-letter cycle, which no part boundary lines up with, so a lost, repeated or reordered part changes the joined
/// text.
#[gpui::test]
fn a_large_paste_arrives_whole_and_in_order(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    let size = 1024 * 1024 + 1;
    let copied: String = "abcdefghijklmnopqrstuvw"
        .chars()
        .cycle()
        .take(size)
        .collect();
    h.cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    let sent = h.sent();
    assert!(sent.len() > 1, "a paste this large goes in parts");
    let mut joined = String::new();
    for (index, (input, delivered)) in sent.iter().enumerate() {
        assert!(delivered, "part {index} reached the attachment");
        match input {
            GridInput::Paste { data, last } => {
                assert_eq!(
                    *last,
                    index == sent.len() - 1,
                    "only the last part closes the paste"
                );
                joined.push_str(data);
            }
            other => panic!("part {index} is not a paste: {other:?}"),
        }
    }
    assert!(joined == copied, "the parts join to the copied text");
}

/// A paste goes to the program only while the terminal is live, like typing: not while it attaches or replays, and not
/// while it reconnects, so a paste never lands in a screen the user cannot see.
#[gpui::test]
fn a_paste_goes_nowhere_unless_the_terminal_is_live(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.cx.write_to_clipboard(ClipboardItem::new_string("copied".into()));
    assert!(h.focused(&owner), "the premise: focused");
    assert!(
        !h.read(|owner, _| owner.is_live()),
        "the premise: attaching"
    );
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(h.sent(), [], "attaching");

    h.attach_showing("screen");
    assert!(h.focused(&owner), "the premise: still focused");
    h.fake().drop_link();
    settle(h.cx);
    assert!(
        !h.read(|owner, _| owner.is_live()),
        "the premise: reconnecting"
    );
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(h.sent(), [], "reconnecting");

    h.attach_showing("again");
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(h.sent(), [(paste("copied", true), true)], "live again");
}

/// Input made for one attachment never reaches a later one: a paste whose clipboard read finishes after a reconnect
/// is dropped rather than typed into the new attachment, which the user may not have seen yet. The stream's own stamp
/// check does the dropping; this pins that the terminal sends with the stamp it was given, not the one live now.
///
/// NOTE: The test calls the stamped send directly, because it was written when the test platform's clipboard answered
/// at once and could not hold a read across a reconnect. So two things about a slow read are not exercised yet: that
/// `paste` stamps the group with the attachment live when the user asked, and that a second paste waits for the
/// first. Both are a few lines in `AttachedTerminal::paste`, read by review; `simulate_foreign_clipboard` can now hold
/// the read for a test of either.
#[gpui::test]
fn input_made_for_an_earlier_attachment_is_dropped(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("first");
    let first = h.read(|owner, _| owner.attachment).unwrap();
    h.fake().drop_link();
    h.attach_showing("second");
    let second = h.read(|owner, _| owner.attachment).unwrap();
    assert_ne!(
        first, second,
        "the premise: the reconnect made a new attachment"
    );
    let owner = h.owner.clone();
    owner.update(h.cx, |owner, _| {
        owner.send(first, vec![paste("late", true)]);
        owner.send(second, vec![paste("now", true)]);
    });
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [(paste("late", true), false), (paste("now", true), true)],
        "the stream refuses the earlier attachment's input and carries the live one's"
    );
}

/// Only plain text is typed, and a clipboard read that reports a file or an image types nothing at all, even with text
/// beside it: R-ZT4FW ranks a paste's flavors files first, then images, then text, and a Finder copy on
/// macOS carries the file's path as text too, which would otherwise be typed into the program. Such a paste attaches
/// the file instead (here, with no transfers served, it fails visibly). Wayland clipboard file entries use the same
/// attachment path. `terminal/attachments/tests.rs` pins the transfer behavior.
#[gpui::test]
fn only_the_clipboards_text_is_pasted(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    let file = gpui::ClipboardEntry::ExternalPaths(gpui::ExternalPaths(
        vec![std::path::PathBuf::from("/tmp/copied.png")].into(),
    ));
    h.cx.write_to_clipboard(ClipboardItem {
        entries: vec![file.clone()],
    });
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(h.sent(), [], "a file alone pastes nothing");

    h.cx.write_to_clipboard(ClipboardItem {
        entries: vec![
            file,
            gpui::ClipboardEntry::String(gpui::ClipboardString::new("text".into())),
        ],
    });
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(h.sent(), [], "nor a file with text beside it");

    h.cx.write_to_clipboard(ClipboardItem::new_string("text".into()));
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [(paste("text", true), true)],
        "the premise: text alone pastes"
    );
}

/// Why this matters: the vendored GPUI has two async clipboard reads, and only the payload read keeps files ahead of
/// text; the other one, which text fields use, prefers text. If the terminal's paste took the text read, a Finder copy
/// on macOS or a file manager's copy on Wayland would type the file's path into the program instead of attaching the
/// file, and every test that writes this app's own clipboard would still pass, since its own copy answers both reads
/// whole.
///
/// Specification: with another program holding a clipboard of a file and text beside it, a paste waits for one read
/// and, once the contents arrive, types nothing; with the same program holding text alone, the same paste types that
/// text once it arrives.
#[gpui::test]
fn a_paste_from_another_programs_clipboard_reads_files_before_text(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    let file = gpui::ClipboardEntry::ExternalPaths(gpui::ExternalPaths(
        vec![std::path::PathBuf::from("/tmp/copied.png")].into(),
    ));
    h.cx.simulate_foreign_clipboard(ClipboardItem {
        entries: vec![
            file,
            gpui::ClipboardEntry::String(gpui::ClipboardString::new("text".into())),
        ],
    });
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(h.sent(), [], "nothing is typed before the contents arrive");
    assert_eq!(
        h.cx.answer_clipboard_reads(),
        1,
        "the paste read the clipboard once"
    );
    settle(h.cx);
    assert_eq!(h.sent(), [], "the file wins over the text beside it");

    h.cx.simulate_foreign_clipboard(ClipboardItem::new_string("text".into()));
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);
    assert_eq!(
        h.cx.answer_clipboard_reads(),
        1,
        "the premise: a second read"
    );
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [(paste("text", true), true)],
        "the premise: another program's text alone pastes"
    );
}

// ---- Text input and focus reports ----------------------------------------------------------------------------------

/// Run `f` on the terminal's input handler as GPUI runs it, with the window: how a test plays the platform's text
/// input (an input method's commit or composition, a Mac dead key's accent), which the test platform has no keystroke
/// for. It goes through the handler entity the terminal hands GPUI, so these tests cover that too.
fn text_input<R>(
    h: &mut Harness<'_>,
    f: impl FnOnce(&mut TerminalInputHandler, &mut Window, &mut Context<TerminalInputHandler>) -> R,
) -> R {
    let owner = h.owner.clone();
    let result = h.cx.update(|window, cx| {
        let handler = owner.read(cx).text_input.clone();
        handler.update(cx, |handler, cx| f(handler, window, cx))
    });
    settle(h.cx);
    result
}

/// A live state message: the program asks for focus reports (mode 1004) or stops asking.
fn focus_mode(on: bool) -> GridOutput {
    serde_json::from_value(
        serde_json::json!({"t":"state","mouse":"off","focus":on,"alt_screen":false,
        "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}),
    )
    .unwrap()
}

fn focus_input(focused: bool) -> GridInput {
    GridInput::Focus { focused }
}

/// Text an input method commits reaches the program once, as typed text. Before the terminal had an input handler,
/// GPUI had nowhere to put such text on Linux (IBus, XIM), so it was dropped; this is kept to what GPUI gives, which is
/// exactly the committed string. Nothing goes out while the terminal is not live.
#[gpui::test]
fn text_an_input_method_commits_reaches_the_program(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    text_input(&mut h, |handler, window, cx| {
        handler.replace_text_in_range(None, "日本語", window, cx)
    });
    assert_eq!(h.sent(), [(text("日本語"), true)]);

    h.fake().drop_link();
    settle(h.cx);
    assert!(
        !h.read(|owner, _| owner.is_live()),
        "the premise: reconnecting"
    );
    text_input(&mut h, |handler, window, cx| {
        handler.replace_text_in_range(None, "後", window, cx)
    });
    assert_eq!(h.sent(), [], "nothing while not live");
}

/// While an input method composes, nothing reaches the program: the composition is reported as marked text and not
/// drawn, and only its commit goes out, as text. After it, Enter is the program's key again. This is also the Mac
/// dead key's path: the accent is marked text until the letter commits the composed character, where the terminal
/// used to send the spacing accent and then a plain letter. (On macOS, keys typed during a composition go to the input
/// method before any key listener; elsewhere they reach the listener, which leaves them to text input, as the key
/// routing's table test pins for a composing Enter.)
#[gpui::test]
fn a_composition_reaches_the_program_only_when_it_commits(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    text_input(&mut h, |handler, window, cx| {
        handler.replace_and_mark_text_in_range(None, "´", None, window, cx)
    });
    let marked = text_input(&mut h, |handler, window, cx| {
        handler.marked_text_range(window, cx)
    });
    assert_eq!(marked, Some(0..1), "the composition is marked");
    assert_eq!(h.sent(), [], "a composition sends nothing");
    text_input(&mut h, |handler, window, cx| {
        handler.replace_text_in_range(None, "é", window, cx)
    });
    let marked = text_input(&mut h, |handler, window, cx| {
        handler.marked_text_range(window, cx)
    });
    assert_eq!(marked, None, "the commit ends the composition");
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(text("é"), true), (key("Enter", 13), true)]);
}

/// A dead key pressed inside a template sequence must not outlive it. On Linux the sequence takes the letter that ends
/// the composition, so a mark left on the terminal would hold back Enter and Ctrl+C from the agent until another
/// character was typed. Specified: with the key capture armed a mark leaves the terminal as not composing, and Enter
/// reaches the program once the capture is over.
#[gpui::test]
fn a_dead_key_in_a_sequence_leaves_no_composition_behind(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.cx.update(|_, cx| {
        assert!(actions::arm_key_capture(
            |_, _, _| actions::Captured::Consumed,
            |_| (),
            cx
        ));
    });
    let marked = text_input(&mut h, |handler, window, cx| {
        handler.replace_and_mark_text_in_range(None, "´", None, window, cx);
        handler.marked_text_range(window, cx)
    });
    let mac = THIS_PLATFORM == Platform::Mac;
    assert_eq!(marked, mac.then_some(0..1));
    if mac {
        // The input method takes the letter there, and hands the terminal the finished text.
        text_input(&mut h, |handler, window, cx| {
            handler.replace_text_in_range(None, "á", window, cx)
        });
    } else {
        keys(h.cx, "a");
    }
    h.cx.update(|_, cx| actions::disarm_key_capture(cx));
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(key("Enter", 13), true)]);
}

/// A Linux dead key is composed by the platform: the dead key itself types nothing, and the composed key arrives with
/// the composed character as its text, which goes to the program through the input handler. That ends the dead-key
/// sequence: left pending, the mapping held back the next key that sends a sequence, so Enter after a composed `é`
/// sent nothing and only a second Enter went through.
#[gpui::test]
fn a_dead_key_composes_with_the_next_key(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    // Sent as a raw event: GPUI's simulated keystrokes (`keys`) give every key its own name as typed text, and a dead
    // key types nothing on a real platform. The composed key after it does type its character, as `keys` sends it.
    h.cx.simulate_event(KeyDownEvent {
        native_key: None,
        keystroke: Keystroke {
            modifiers: Modifiers::none(),
            key: "dead_acute".into(),
            key_char: None,
        },
        is_held: false,
        prefer_character_input: false,
    });
    settle(h.cx);
    assert_eq!(h.sent(), [], "the dead key types nothing");
    keys(h.cx, "é enter");
    assert_eq!(h.sent(), [(text("é"), true), (key("Enter", 13), true)]);
}

/// A program that asked for focus reports (mode 1004) is told when its terminal gains and loses focus, including when
/// the window does (switching to another app, as a browser's blur did in the old app), and only on a change. A program
/// that did not ask hears nothing.
///
/// NOTE: The test platform draws every changed window as each step settles, so the window's activation reaches the
/// report through a redraw here. What matters on a Mac, where a hidden window draws nothing, is not what this
/// exercises: the terminal's activation observer (a check on the test Mac, posting real app switches and minimizing
/// the window, covers it), and the reports sent without a frame when a program starts asking or a reconnect goes live
/// (read by review only).
#[gpui::test]
fn a_program_asking_for_focus_reports_hears_focus_change(cx: &mut TestAppContext) {
    let mut h = harness_with(cx, true);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    assert_eq!(h.sent(), [], "not asking yet");
    h.fake().output(focus_mode(true));
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [(focus_input(true), true)],
        "starting to ask hears the current state"
    );
    h.fake().output(focus_mode(true));
    settle(h.cx);
    assert_eq!(h.sent(), [], "asking again repeats nothing");

    h.cx.deactivate_window();
    settle(h.cx);
    assert_eq!(
        h.sent(),
        [(focus_input(false), true)],
        "the window went inactive"
    );
    h.cx.update(|window, _| window.activate_window());
    settle(h.cx);
    assert_eq!(h.sent(), [(focus_input(true), true)], "and active again");

    let (second, _) = h.second.clone().unwrap();
    h.choose(&second);
    assert_eq!(
        h.sent(),
        [(focus_input(false), true)],
        "focus moved to another terminal"
    );
    h.choose(&owner);
    assert_eq!(h.sent(), [(focus_input(true), true)]);

    h.fake().output(focus_mode(false));
    settle(h.cx);
    h.choose(&second);
    assert_eq!(h.sent(), [], "a program that stopped asking hears nothing");
}

/// A program that starts asking for focus reports hears the current state at once, without waiting for a frame: on a
/// Mac a hidden window draws none, and a program that turned reports on while the user was in another app would
/// otherwise hear nothing until the window came back, and then only that it is focused. Specified: with the window
/// inactive, the report is recorded within the very update that delivered the program's request, before any draw (the
/// test platform draws only once an update's effects are flushed).
#[gpui::test]
fn a_program_that_starts_asking_hears_at_once_without_a_frame(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.cx.deactivate_window();
    settle(h.cx);
    assert_eq!(h.sent(), [], "the premise: not asking yet");
    let reported = h.cx.update(|_, cx| {
        owner.update(cx, |owner, cx| {
            owner.deliver(vec![TerminalEvent::Output(focus_mode(true))], cx);
            owner.reported_focus
        })
    });
    assert_eq!(reported, Some(false), "reported before any frame");
    settle(h.cx);
    assert_eq!(h.sent(), [(focus_input(false), true)], "and sent once");
}

/// Each attachment's program hears the current focus state once it is live and asking, as the old app's grid, built
/// afresh for every attach, reported it: the program behind a reconnect cannot know what the last attachment said.
/// The realistic case is a program that turned reports on long ago, so its replay already says it is asking, and the
/// reconnect, replay and going live all land before the terminal draws again: the state the terminal last reported
/// (focused) is the state it would report now, and only forgetting it per attachment sends the report.
#[gpui::test]
fn a_new_attachment_hears_the_focus_state_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.fake().output(focus_mode(true));
    settle(h.cx);
    assert_eq!(h.sent(), [(focus_input(true), true)]);

    // No settle until the new attachment is live: nothing draws in between. The premise is checked below: the whole
    // reconnect arrives in one delivery turn, so no frame could have cleared the last report on the way.
    let turns = h.read(|owner, _| owner.turns);
    h.fake().drop_link();
    let asked = h.fake().attach();
    // The replay's own state message says the program is asking, as a long-running program's replay does. A separate
    // message after it would be one event too many for one turn: the stream shows each reconnect wait and the attempt
    // after it, so the drop, the attempt, the attachment and this replay already take a whole batch.
    let mut replay = screen(asked.cols, asked.rows, "again", serde_json::Value::Null);
    replay[1] = focus_mode(true);
    for message in replay {
        h.fake().output(message);
    }
    h.fake().replay_complete();
    settle(h.cx);
    assert!(
        h.read(|owner, _| owner.is_live()) && h.focused(&owner),
        "the premise: live again, still focused"
    );
    assert_eq!(
        h.read(|owner, _| owner.turns),
        turns + 1,
        "the premise: one delivery turn"
    );
    assert_eq!(
        h.sent(),
        [(focus_input(true), true)],
        "the new attachment hears it once"
    );
}

/// The cursor blinks on the ticker, half a second shown and half hidden (the old cursor's blink), only while the
/// terminal has focus in an active window: unfocused, or with the window inactive, it is drawn outlined and nothing
/// ticks, so an idle window does not redraw twice a second for a cursor nobody is typing at.
#[gpui::test]
fn the_cursor_blinks_only_while_focused(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_blinking();
    let owner = h.owner.clone();
    h.reset_renders();
    h.ticks(10);
    assert_eq!(
        h.phase(),
        CursorPhase {
            focused: false,
            on: true
        }
    );
    assert_eq!(
        h.renders("attached-terminal"),
        0,
        "unfocused, nothing ticks"
    );

    h.choose(&owner);
    assert_eq!(
        h.phase(),
        CursorPhase {
            focused: true,
            on: true
        }
    );
    h.ticks(ticker::BLINK_HALF_TICKS as u32);
    assert_eq!(
        h.phase(),
        CursorPhase {
            focused: true,
            on: false
        }
    );
    h.ticks(ticker::BLINK_HALF_TICKS as u32);
    assert_eq!(
        h.phase(),
        CursorPhase {
            focused: true,
            on: true
        }
    );

    h.cx.deactivate_window();
    settle(h.cx);
    assert_eq!(
        h.phase(),
        CursorPhase {
            focused: false,
            on: true
        }
    );
    h.reset_renders();
    h.ticks(10);
    assert_eq!(h.renders("attached-terminal"), 0, "inactive, nothing ticks");
}

/// Under reduced motion the cursor holds still, shown, in a focused terminal: nothing on screen moves on its own.
#[gpui::test]
fn reduced_motion_keeps_the_cursor_steady(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.update(|_, cx| ticker::set_reduced_motion(true, cx));
    h.attach_blinking();
    let owner = h.owner.clone();
    h.choose(&owner);
    h.reset_renders();
    h.ticks(10);
    assert_eq!(
        h.phase(),
        CursorPhase {
            focused: true,
            on: true
        }
    );
    assert_eq!(h.renders("attached-terminal"), 0);
}

/// The keymap (`actions::TERMINAL_KEYS`, through [`owner_on`]) and the input mapping decide terminal keys in two
/// places, so they are compared on both platforms: every chord the keymap gives the program must be one the terminal
/// sends, and none it keeps for the app or the terminal itself may be, whether pressed or held (the input mapping is
/// told an app shortcut is one, as its route asks). Then the other way round: every chord the input mapping treats
/// as the terminal's own command (paging, select all) must be the terminal's in the keymap, except Shift+PageUp and
/// Shift+PageDown with further modifiers held, which the keymap leaves to the terminal's listener on purpose: it pages
/// them there (`program_input_routes_keys_to_the_program_or_text_input` pins that).
///
/// Some program keys have no legacy encoding, so the terminal sends nothing for them, and both sides are right: GPUI
/// Kit's inspector toggle (Cmd+Option+I, Ctrl+Shift+I) is the program's only so that Kit's debug-only binding cannot
/// take it from a focused terminal, and the input mapping, like the old app, has no sequence for either chord and
/// neither types text. They are listed, so that a program key that starts or stops sending fails here and whoever
/// changes it updates the list. One terminal chord is the other way round: Linux's Paste via file upload, Ctrl+Alt+V,
/// is a key the input mapping would send, kept from the program by its binding (and, should the key get past that, by
/// the terminal's listener, which drops a terminal key). It is listed too, so that the entry fails once the mapping
/// stops sending the chord, and `the_chord_uploads_clipboard_text_once_and_types_its_path_instead` (in the attachments'
/// tests) shows that pressing it in a focused terminal sends the program nothing but the uploaded path.
#[test]
fn the_keymap_and_the_input_mapping_agree_on_terminal_keys() {
    let no_legacy_encoding: [(Platform, &str); 2] = [
        (Platform::Mac, "cmd-alt-i"),
        (Platform::Linux, "ctrl-shift-i"),
    ];
    // Terminal chords the input mapping would send if the keymap let them through. Paste via file upload's Linux chord
    // is an ordinary Ctrl+Alt key to the mapping, which ports the old terminal's encoding and knows no GUI command (a
    // carve-out there would make it judge the keymap's rules), while the binding in the terminal's context takes the
    // key before the terminal's listener, and so before the mapping, ever sees it; should it get there anyway, the
    // listener drops it as a terminal key (`terminal_key_owner`).
    let bound_before_the_mapping: [(Platform, &str); 1] = [(Platform::Linux, "ctrl-alt-v")];
    let event = |chord: &'static str, held: bool| KeyDownEvent {
        native_key: None,
        keystroke: keystroke(chord),
        is_held: held,
        prefer_character_input: false,
    };
    let mut silent = Vec::new();
    for platform in [Platform::Mac, Platform::Linux] {
        for row in TERMINAL_KEYS {
            let Some(chord) = row.chord(platform) else {
                continue;
            };
            assert_eq!(
                owner_on(platform, &event(chord, false)),
                row.owner,
                "{chord}"
            );
            let pressed = event(chord, false);
            let delivers = delivers(
                &program_input(&pressed, platform, &mut Composition::default()),
                &pressed,
            );
            match row.owner {
                KeyOwner::Program if !delivers => silent.push((platform, chord)),
                KeyOwner::Program => {}
                KeyOwner::Terminal if bound_before_the_mapping.contains(&(platform, chord)) => {
                    assert!(
                        delivers,
                        "{platform:?} {chord}: the mapping no longer sends it, so drop it from the list"
                    );
                }
                KeyOwner::Terminal => assert!(!delivers, "{platform:?} {chord}"),
                KeyOwner::App => {
                    for held in [false, true] {
                        let keystroke = keystroke(chord);
                        let decision = map_key(
                            KeyDown {
                                native: None,
                                modifiers: KeyModifiers {
                                    control: keystroke.modifiers.control,
                                    alt: keystroke.modifiers.alt,
                                    shift: keystroke.modifiers.shift,
                                    platform: keystroke.modifiers.platform,
                                    function: keystroke.modifiers.function,
                                },
                                key: &keystroke.key,
                                key_char: keystroke.key_char.as_deref(),
                                is_held: held,
                                prefer_character_input: false,
                            },
                            platform,
                            &mut Composition::default(),
                            Route {
                                terminal_focused: true,
                                modal_open: false,
                                app_shortcut: true,
                            },
                        );
                        assert!(
                            !matches!(decision, Decision::Send(_)),
                            "{platform:?} {chord} held={held}: {decision:?}"
                        );
                    }
                }
            }
        }
        for chord in [
            "shift-pageup",
            "shift-pagedown",
            "cmd-a",
            "ctrl-a",
            "pageup",
        ] {
            let decision = map_key(
                KeyDown {
                    native: None,
                    modifiers: {
                        let modifiers = keystroke(chord).modifiers;
                        KeyModifiers {
                            control: modifiers.control,
                            alt: modifiers.alt,
                            shift: modifiers.shift,
                            platform: modifiers.platform,
                            function: modifiers.function,
                        }
                    },
                    key: &keystroke(chord).key,
                    key_char: None,
                    is_held: false,
                    prefer_character_input: false,
                },
                platform,
                &mut Composition::default(),
                Route {
                    terminal_focused: true,
                    ..Route::default()
                },
            );
            if matches!(
                decision,
                Decision::PageUp | Decision::PageDown | Decision::SelectAll
            ) {
                assert_eq!(
                    owner_on(platform, &event(chord, false)),
                    KeyOwner::Terminal,
                    "{platform:?} {chord}: {decision:?}"
                );
            }
        }
    }
    assert_eq!(
        silent, no_legacy_encoding,
        "program chords the terminal sends nothing for"
    );
}

/// Whether a key on `route` reaches the program at all: a key sent as one, or a key left to text input that types
/// something (the platform commits its text through the input handler). A key left to text input that types nothing,
/// such as Ctrl+Shift+I, reaches nothing.
fn delivers(route: &KeyRoute, event: &KeyDownEvent) -> bool {
    match route {
        KeyRoute::Send(_) => true,
        KeyRoute::TextInput => event.keystroke.key_char.is_some(),
        KeyRoute::Page(_) | KeyRoute::Nothing => false,
    }
}

/// The key rules as a table, so that each rule is pinned apart from the window: which keys go out as keys, which are
/// left to the platform's text input (whose committed text the input handler sends), and which reach nothing.
#[test]
fn program_input_routes_keys_to_the_program_or_text_input() {
    let event = |chord: &'static str| KeyDownEvent {
        native_key: None,
        keystroke: keystroke(chord),
        is_held: false,
        prefer_character_input: false,
    };
    let on = |chord: &'static str| {
        program_input(&event(chord), Platform::Linux, &mut Composition::default())
    };
    let mods = |mods: u8, kc: u32, key: &str| {
        KeyRoute::Send(GridInput::Key {
            key: key.into(),
            code: String::new(),
            kc,
            mods,
            mac: false,
        })
    };
    assert_eq!(on("a"), mods(0, 65, "a"));
    assert_eq!(on("ctrl-c"), mods(4, 67, "c"));
    assert_eq!(on("escape"), mods(0, 27, "Escape"));
    assert_eq!(
        on("shift-enter"),
        mods(1, 13, "Enter"),
        "one key, one write"
    );
    assert_eq!(on("shift-a"), KeyRoute::TextInput);
    assert_eq!(
        on("ctrl-shift-pageup"),
        KeyRoute::Page(-1),
        "a page key with more modifiers pages, which the keymap leaves to the listener"
    );
    assert_eq!(on("alt-shift-pagedown"), KeyRoute::Page(1));
    assert_eq!(on("space"), KeyRoute::TextInput);
    assert_eq!(on("fn-a"), KeyRoute::Nothing, "a function-modified key");
    // A key with text the platform typed, unknown to the mapping's US inference, is text input's.
    let mut accented = event("é");
    accented.keystroke.key_char = Some("é".into());
    assert_eq!(
        program_input(&accented, Platform::Linux, &mut Composition::default()),
        KeyRoute::TextInput
    );
    // A Mac Option character that is not a dead key is text, as in the old app: Option-S types ß on a US layout.
    let mut option = event("alt-s");
    option.keystroke.key_char = Some("ß".into());
    assert_eq!(
        program_input(&option, Platform::Mac, &mut Composition::default()),
        KeyRoute::TextInput
    );
    // While an input method composes, even Enter is its, not the program's: it commits the composition.
    let mut composing = Composition {
        marked: true,
        dead_pending: false,
    };
    assert_eq!(
        program_input(&event("enter"), Platform::Linux, &mut composing),
        KeyRoute::TextInput
    );
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("")
}

// ---- Text size -----------------------------------------------------------------------------------------------------

/// R-1G35Z: a text size step reaches "every open terminal's text size together, hidden tabs
/// included", and "each terminal is resized so the program inside sees its new rows and columns". A terminal that
/// redrew at the new size without telling its program would leave the program drawing for the old grid, wrapping and
/// cropping wrongly. Specified: with two live terminals, one step up draws both at the font measured at 15 points and
/// sends each fake stream exactly one resize, to the size that font fits in its own pane; a redraw sends nothing more.
#[gpui::test]
fn a_text_size_step_resizes_every_open_terminal(cx: &mut TestAppContext) {
    let mut h = harness_with(cx, true);
    h.attach_showing("first");
    let (second, second_opened) = h.second.clone().unwrap();
    let asked = second_opened.borrow_mut().as_mut().unwrap().0.attach();
    for message in screen(asked.cols, asked.rows, "second", serde_json::Value::Null) {
        second_opened
            .borrow_mut()
            .as_mut()
            .unwrap()
            .0
            .output(message);
    }
    second_opened
        .borrow_mut()
        .as_mut()
        .unwrap()
        .0
        .replay_complete();
    settle(h.cx);
    assert_eq!(
        h.fake().received(),
        [],
        "the premise: both are live at their fitted size"
    );
    assert_eq!(
        second_opened.borrow_mut().as_mut().unwrap().0.received(),
        []
    );

    h.cx.update(|_, cx| super::super::text_size::step(1, cx));
    settle(h.cx);
    let larger =
        h.cx.update(|_, cx| CellMetrics::measure(super::super::TextSize::new(15), cx))
            .expect("the test font measures");
    let first = h.owner.clone();
    for (owner, name) in [(&first, "first"), (&second, "second")] {
        let (metrics, drawn) = h.cx.update(|_, cx| {
            let owner = owner.read(cx);
            (
                owner.metrics,
                owner.committed.as_ref().unwrap().read(cx).metrics,
            )
        });
        assert!(
            metrics == larger,
            "the {name} terminal fits its grid at 15 points"
        );
        assert!(drawn == larger, "and its screen draws at 15 points");
    }
    let fits = |pane: (f32, f32)| {
        fit(
            larger,
            pane.0 - 2. * PANE_PADDING,
            pane.1 - 2. * PANE_PADDING,
            1.,
        )
        .unwrap()
    };
    let resize = |size: (u16, u16)| FakeTerminalRequest::Resize {
        cols: size.0,
        rows: size.1,
    };
    assert_eq!(h.fake().received(), [resize(fits(PANE))]);
    assert_eq!(
        second_opened.borrow_mut().as_mut().unwrap().0.received(),
        [resize(fits(SECOND_PANE))]
    );
    redraw(h.cx);
    assert_eq!(h.fake().received(), [], "no second resize");
}

/// Why this matters: the docs screenshot of a file hover needs a path's hover to show the scenario's file, and the
/// staged session's real folder (the run's scratch directory) never, and the bridge cannot rest a pointer on a
/// terminal cell (`agent_startup`, "Staged host values", and its `HoverStagedTerminalFile`). Specified, with session
/// `s1`'s host (`alias2`) staging `missing.txt` and `notes.txt`, the screen showing only the second and the pointer
/// off the terminal: the hover action rests on the middle of `notes.txt`, where a pointer would; the display shows the
/// staged name, the host's name with the staged folder, and the staged size, at once; the host is never asked; and a
/// click on it saves nothing.
#[gpui::test]
fn the_staged_file_hover_rests_on_a_staged_path_and_never_asks_the_host(cx: &mut TestAppContext) {
    let mut h = remote_harness(cx);
    let pins = r#"{"sessions": [], "hosts": [{"alias": "alias2", "launches": [], "folders": [], "trash": [],
        "files": [{"path": "missing.txt", "shown_path": "/Users/you/missing.txt", "size": 1},
                  {"path": "notes.txt", "shown_path": "/Users/you/notes.txt", "size": 4800}]}]}"#;
    let staged = crate::agent_startup::StagedValues::parse(pins, 1_800_000_000).unwrap();
    h.cx.update(|_, cx| cx.set_global(staged));
    let line = "see notes.txt now";
    h.attach_rows(
        serde_json::json!([[0, {"w": false, "r": [[0, line.len(), line, [0, -1, -1]]]}]]),
        serde_json::json!([]),
    );
    h.answer_listing(&[]);
    redraw(h.cx);
    assert_eq!(
        h.text().as_deref().map(str::trim_end),
        Some(line),
        "the premise"
    );

    // The pointer outside the terminal, as a capture leaves it: one over the grid would take the hover back at the
    // next frame's pointer check, as a real pointer there would.
    h.rest_on(point(px(PANE.0 + 100.), px(100.)));
    assert!(
        !h.read(|owner, _| owner.pointer_over),
        "the premise: the pointer is off the terminal"
    );
    assert!(h.cx.update(|_, cx| crate::terminal::hover_staged_file(cx)));
    settle(h.cx);
    redraw(h.cx);
    let cell = h.read(|owner, cx| owner.committed.as_ref().unwrap().read(cx).hover_cell());
    assert_eq!(cell, Some((8, 0)), "the middle of `notes.txt`");
    let line_of = |h: &mut Harness<'_>, id: &str| test_support::label(h.cx, id);
    assert_eq!(
        line_of(&mut h, "terminal-file-name").as_deref(),
        Some("notes.txt")
    );
    assert_eq!(
        line_of(&mut h, "terminal-file-directory").as_deref(),
        Some("build-box:/Users/you/")
    );
    assert_eq!(
        line_of(&mut h, "terminal-file-status").as_deref(),
        Some("4.8 KB")
    );
    assert!(h.transfers.take().is_empty(), "the host was never asked");

    // The click the file tests show saving a ready file: resting on the path, then pressing and releasing there.
    let at = h.at_cell(8, 0);
    h.rest_on(at);
    assert!(
        h.read(|owner, cx| owner.points_at_link(cx)),
        "the premise: a ready check, which shows the pointing hand"
    );
    h.click_with(at, Modifiers::none());
    redraw(h.cx);
    assert!(
        h.transfers.take().is_empty(),
        "nothing is saved from a staged answer"
    );
}

// ---- The attachment messages over the terminal ----------------------------------------------------------------------

impl Harness<'_> {
    /// Offer the terminal `count` files whose names aren't valid UTF-8, which leaves one line each on the attachment
    /// strip and uploads nothing, so a test gets a long strip without playing the transfers.
    pub(in crate::terminal) fn fill_strip(&mut self, count: usize) {
        use std::os::unix::ffi::OsStringExt as _;
        let offered = (0..count)
            .map(|n| {
                let name = [format!("/home/u/{n}-").as_bytes(), b"\xe9"].concat();
                attachments::Offered::File(std::ffi::OsString::from_vec(name).into())
            })
            .collect();
        let owner = self.owner.clone();
        self.cx.update(|_, cx| {
            let attachments = owner.read(cx).attachments().clone();
            attachments.update(cx, |attachments, cx| attachments.attach(offered, cx));
        });
        settle(self.cx);
        redraw(self.cx);
    }

    /// How far the attachment strip is scrolled down and how far it can scroll, both as of a fresh frame: the offset
    /// runs from zero at the top to minus the second value at the end.
    fn strip_scroll(&mut self) -> (Pixels, Pixels) {
        redraw(self.cx);
        let scroll = self.read(|owner, cx| owner.attachments().read(cx).strip_scroll());
        (scroll.offset().y, scroll.max_offset().y)
    }
}

/// Why this matters: each file that can't be attached adds a line to the strip over the terminal, and a dropped folder's
/// worth of them used to grow it over the whole screen, hiding the program with no way to put it away (R-QGTVP).
///
/// Specified: with 30 lines the strip takes at most a third of the terminal's height, stays at its bottom right, just
/// clear of the scrollbar, whose drags would otherwise move the history from under the strip, and shows the newest
/// line. The same holds while dictating, when the strip lies below the recording pill, all of which stays in the
/// terminal.
#[gpui::test]
fn many_attachment_messages_leave_most_of_the_terminal_in_view(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    h.fill_strip(30);
    let pane = Bounds::new(point(px(0.), px(0.)), gpui::size(px(PANE.0), px(PANE.1)));
    let within_its_share = |h: &mut Harness, when: &str| {
        let (offset, hidden) = h.strip_scroll();
        assert!(
            hidden > px(0.),
            "the premise, {when}: the lines overflow the strip"
        );
        assert_eq!(offset, -hidden, "{when}: the newest line is in view");
        let strip = test_support::bounds(h.cx, attachments::STRIP_ID);
        assert!(
            strip.size.height <= pane.size.height / 3. + px(1.),
            "{when}: the strip is {:?} tall",
            strip.size.height
        );
        assert!(strip.size.width <= pane.size.width * 0.8 + px(1.));
        assert_eq!(
            strip.bottom_right(),
            pane.bottom_right() - point(px(SCROLLBAR_WIDTH), px(0.)),
            "{when}"
        );
        strip
    };
    within_its_share(&mut h, "alone");

    let target = h.owner.entity_id();
    h.cx.update(|_, cx| crate::voice::controller::show_listening(target, false, false, cx));
    settle(h.cx);
    let strip = within_its_share(&mut h, "dictating");
    let pill = test_support::bounds(h.cx, "voice-status");
    assert!(
        pill.bottom() <= strip.top() && pill.top() >= pane.top(),
        "the pill at {pill:?} is clear of the strip at {strip:?}"
    );
}

/// Why this matters: the strip lies over the terminal, and GPUI passes a wheel turn on to what is under the element it
/// scrolls. Reading the messages would otherwise scroll the screen behind them out of place, or send the turn to a
/// full-screen program (R-QGTVP).
///
/// Specified: with history above the screen and an overflowing strip, a turn over the strip scrolls the strip, also when
/// it is already at the end it is turned toward, and the terminal still follows the bottom; on the alternate screen the
/// program hears nothing of it. A turn beside the strip is the terminal's.
#[gpui::test]
fn a_wheel_turn_over_an_overflowing_strip_is_the_strips(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.fill_strip(30);
    let over = test_support::center(h.cx, attachments::STRIP_ID);
    let (end, hidden) = h.strip_scroll();
    assert!(
        hidden > px(0.) && end == -hidden,
        "the premise: an overflowing strip at its end"
    );
    h.wheel_at(over, 2.);
    let (up, _) = h.strip_scroll();
    assert!(up > end, "the turn scrolled the strip, to {up:?}");
    let dismiss = test_support::center(h.cx, attachments::DISMISS_ID);
    assert!(up < px(0.), "the premise: more lines above");
    h.wheel_at(dismiss, 2.);
    assert!(
        h.strip_scroll().0 > up,
        "the fixed column scrolls the lines"
    );
    assert!(h.following(), "a turn over Dismiss leaves the grid alone");
    h.wheel_at(over, 500.);
    assert_eq!(h.strip_scroll().0, px(0.), "to its first line");
    h.wheel_at(over, 2.);
    assert!(h.following(), "the terminal's history never moved");
    h.wheel(1.);
    assert!(!h.following(), "a turn beside the strip scrolls history");
    h.scroll_view(100);
    assert!(h.following(), "the premise: back at the bottom");

    let alternate: GridOutput =
        serde_json::from_value(serde_json::json!({"t":"state","mouse":"off","focus":false,
        "alt_screen":true,"default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}))
        .unwrap();
    h.fake().output(alternate);
    settle(h.cx);
    h.wheel_at(over, -2.);
    assert_eq!(h.sent(), [], "the program hears nothing of it");
    h.wheel(1.);
    assert_eq!(
        h.sent().len(),
        1,
        "a turn beside the strip is the program's"
    );
}

/// The other side of that rule: a strip with nothing out of view has no use for the wheel, and lies over the rows the
/// user is most likely to point at. Specified: with one line on the strip, a turn over it scrolls the history.
#[gpui::test]
fn a_wheel_turn_over_a_strip_that_fits_is_the_terminals(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_with_history(40);
    h.fill_strip(1);
    assert_eq!(h.strip_scroll().1, px(0.), "the premise: nothing is hidden");
    let over = test_support::center(h.cx, attachments::STRIP_ID);
    h.wheel_at(over, 1.);
    assert!(!h.following());
}

impl Harness<'_> {
    /// Attach with a web address filling the first 60 columns of every row, put one line on the attachment strip and
    /// give the terminal focus. Returns a point on the strip and one on the same row just left of it, both over the
    /// row's address.
    fn attach_strip_over_links(&mut self) -> (Point<Pixels>, Point<Pixels>) {
        let asked = self.fake().attach();
        let mut replay = screen(asked.cols, asked.rows, "", serde_json::Value::Null);
        let rows: Vec<_> = (0..asked.rows)
            .map(|row| {
                serde_json::json!([row,{"w":false,"r":[[0,COVERED_URL.len(),COVERED_URL,[0,-1,-1]]]}])
            })
            .collect();
        replay[2] = serde_json::from_value(serde_json::json!({"t":"rows","rows":rows})).unwrap();
        for message in replay {
            self.fake().output(message);
        }
        self.fake().replay_complete();
        settle(self.cx);
        let (over, beside) = self.strip_and_beside();
        let address = self.at_cell(COVERED_URL.len() as u16, 0).x;
        assert!(
            over.x < address,
            "the premise: an address lies under the strip"
        );
        (over, beside)
    }

    /// Put one line on the attachment strip and give the terminal focus. Returns a point on the strip and one just left
    /// of it, both on the terminal's last row, which the strip covers part of. Not at the strip's own middle: that can
    /// lie in the padding below the last row, where there is no text to tell the two points apart by.
    fn strip_and_beside(&mut self) -> (Point<Pixels>, Point<Pixels>) {
        self.fill_strip(1);
        let owner = self.owner.clone();
        self.choose(&owner);
        let strip = test_support::bounds(self.cx, attachments::STRIP_ID);
        let last = self.read(|owner, cx| owner.cell_at(strip.bottom_right(), cx).unwrap().1);
        let y = self.at_cell(0, last).y;
        let (over, beside) = (
            point(strip.left() + px(40.), y),
            point(strip.left() - px(40.), y),
        );
        assert!(
            strip.contains(&over) && beside.x > self.at_cell(0, 0).x,
            "the premise: the strip covers part of the last row"
        );
        (over, beside)
    }

    /// Two points on the attachment strip 2 px apart with a cell's edge between them, near `over`.
    fn across_an_edge(&mut self, over: Point<Pixels>) -> (Point<Pixels>, Point<Pixels>) {
        self.read(|owner, cx| {
            let cell = owner.cell_at(over, cx);
            let past = (1..40)
                .map(|dx| over + point(px(dx as f32), px(0.)))
                .find(|at| owner.cell_at(*at, cx) != cell)
                .expect("the premise: a cell is narrower than 40 px");
            let points = (past - point(px(2.), px(0.)), past);
            assert!(
                owner.cell_at(points.0, cx) == cell
                    && owner.attachments.read(cx).covers(points.0)
                    && owner.attachments.read(cx).covers(points.1),
                "the premise: both points are on the strip, in neighboring cells"
            );
            points
        })
    }

    /// A press and release at `at` that the platform counts as the `count`th in a row.
    pub(in crate::terminal) fn nth_click_at(
        &mut self,
        at: Point<Pixels>,
        count: usize,
        modifiers: Modifiers,
    ) {
        self.cx.simulate_event(MouseDownEvent {
            position: at,
            modifiers,
            button: MouseButton::Left,
            click_count: count,
            first_mouse: false,
        });
        self.cx.simulate_mouse_up(at, MouseButton::Left, modifiers);
        settle(self.cx);
    }
}

/// An address long enough to reach under a one-line attachment strip, which takes up to 80% of the pane's width.
const COVERED_URL: &str = "https://example.com/0123456789012345678901234567890123456789";

/// Why this matters: the attachment messages lie over the terminal, and a click on one used to open an address hidden
/// under it, which the user never saw and didn't mean to visit (R-2VP7A, R-QGTVP).
///
/// Specified: with an address printed right across the strip's edge, the pointer over the strip rests on no link and a
/// click there opens nothing; a click on the same address just beside the strip opens it.
#[gpui::test]
fn a_click_on_an_attachment_message_opens_no_link_under_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (over, beside) = h.attach_strip_over_links();
    h.rest_on(over);
    assert_eq!(h.hovered(), None, "no hand over the messages");
    h.click_at(over);
    assert_eq!(h.cx.opened_url(), None);

    h.rest_on(beside);
    assert_eq!(h.hovered().as_deref(), Some(COVERED_URL));
    h.click_at(beside);
    assert_eq!(h.cx.opened_url().as_deref(), Some(COVERED_URL));
}

/// Why this matters: a click on a message means the message, but it lands on terminal text the user can't see. A double
/// click there used to replace the clipboard with that text, and an Alt-click to type arrow keys into the program
/// (R-QGTVP).
///
/// Specified: on the strip a double, triple or Alt-click selects nothing, leaves the clipboard alone and sends nothing,
/// while each does its work just beside the strip. An Alt-press there that moves away and comes back was a drag, so it
/// moves no cursor either. With text selected, a Shift-click there leaves the selection and the clipboard as they were,
/// and so does a click whose pointer slips across a cell's edge.
#[gpui::test]
fn a_click_on_an_attachment_message_selects_and_types_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (over, beside) = h.attach_strip_over_links();
    let none = Modifiers::none();
    h.set_clipboard("someone else's");
    for count in [2, 3] {
        h.nth_click_at(over, count, none);
        assert_eq!(h.selection(), None, "{count} clicks");
    }
    h.nth_click_at(over, 1, Modifiers::alt());
    assert_eq!(h.sent(), [], "an Alt-click");
    assert_eq!(h.clipboard().as_deref(), Some("someone else's"));

    let alt = Modifiers::alt();
    h.cx.simulate_mouse_down(over, MouseButton::Left, alt);
    h.cx.simulate_mouse_move(beside, MouseButton::Left, alt);
    h.cx.simulate_mouse_move(over, MouseButton::Left, alt);
    h.cx.simulate_mouse_up(over, MouseButton::Left, alt);
    settle(h.cx);
    assert_eq!(h.sent(), [], "an Alt-drag that came back");

    h.nth_click_at(beside, 1, Modifiers::alt());
    assert!(
        !h.sent().is_empty(),
        "beside the strip an Alt-click moves the cursor"
    );
    h.nth_click_at(beside, 3, none);
    assert_eq!(h.clipboard().as_deref(), Some(COVERED_URL), "beside it");

    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.drag(from, to, none);
    let selected = h.selection();
    assert!(selected.is_some(), "the premise: text is selected");
    h.set_clipboard("someone else's");
    h.nth_click_at(over, 1, Modifiers::shift());
    assert_eq!(h.selection(), selected, "a Shift-click extends nothing");
    assert_eq!(h.clipboard().as_deref(), Some("someone else's"));
    let (pressed, released) = h.across_an_edge(over);
    h.drag(pressed, released, none);
    assert_eq!(h.selection(), selected, "a click that slipped 2 px");
    assert_eq!(h.clipboard().as_deref(), Some("someone else's"));
}

/// A press on Dismiss must never start a terminal drag, even while the button is held. A check on release alone
/// would miss a pending selection that only starts with the first movement.
#[gpui::test]
fn dismiss_takes_its_press_before_the_grid(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("screen");
    let owner = h.owner.clone();
    h.choose(&owner);
    h.fill_strip(1);
    let at = test_support::center(h.cx, attachments::DISMISS_ID);
    assert!(h.read(|owner, cx| owner.attachments().read(cx).covers(at)));
    assert!(h.focused(&owner));
    assert!(h.selection().is_none());
    h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    assert!(h.read(|owner, _| owner.strip_press.is_none()));
    assert!(h.selection().is_none());
    h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    redraw(h.cx);
    assert!(!test_support::drawn(h.cx, attachments::STRIP_ID));
    assert!(h.focused(&owner));
    assert!(h.selection().is_none());
}

/// Dismiss uncovers the terminal before the second press of a double-click. The remaining clicks must neither copy
/// the address under the button nor reach the browser or a program listening for the mouse. A fresh double-click at
/// that very spot must still work, starting with its first press.
#[test]
fn repeated_clicks_on_upload_dismiss_leave_the_terminal_alone() {
    use MouseEventKind::{Down, Up};

    for reporting in ["off", "click"] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            // Dismiss is at the right edge. Give every row the same link so its height and padding don't decide
            // which click we test. Several messages put the button clear of the padding below the grid.
            let line = format!("{COVERED_URL:>width$}", width = usize::from(FITTED.0));
            let rows = (0..FITTED.1)
                .map(|row| serde_json::json!([row, text_row(&line, false)]))
                .collect();
            h.attach_below_history(Vec::new(), serde_json::Value::Array(rows));
            h.fake().output(mouse_mode(reporting));
            settle(h.cx);
            h.link_click("both");
            let owner = h.owner.clone();
            h.choose(&owner);
            h.fill_strip(3);
            let at = test_support::center(h.cx, attachments::DISMISS_ID);
            h.rest_on(at);
            assert!(h.read(|owner, cx| owner.attachments().read(cx).covers(at)));
            assert_eq!(h.hovered(), None);
            h.set_clipboard("keep");
            let writes = h.read(|_, cx| crate::components::clipboard_writes(cx));
            assert_eq!(h.sent(), []);

            h.hold_click(at, 1);
            assert!(test_support::drawn(h.cx, attachments::DISMISS_ID));
            h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            settle(h.cx);
            redraw(h.cx);
            assert!(!test_support::drawn(h.cx, attachments::STRIP_ID));
            assert!(h.focused(&owner));
            let cell = h
                .read(|owner, cx| owner.link_cell(at, cx))
                .expect("Dismiss exposed a grid cell");
            assert_eq!(h.hover_at(at).as_deref(), Some(COVERED_URL));
            for count in [2, 3] {
                if count == 3 {
                    // Returning by keyboard hasn't started another click sequence.
                    h.hide_terminal();
                    settle(h.cx);
                    redraw(h.cx);
                    h.pane.update(h.cx, |pane, cx| {
                        pane.owner = Some(owner.clone());
                        cx.notify();
                    });
                    settle(h.cx);
                    redraw(h.cx);
                    assert_eq!(h.hover_at(at).as_deref(), Some(COVERED_URL));
                }
                h.hold_click(at, count);
                assert_eq!(h.gestures(), (false, false, false), "press {count}");
                h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
                settle(h.cx);
                redraw(h.cx);
                assert_eq!(h.selection(), None);
                assert_eq!(h.clipboard().as_deref(), Some("keep"));
                assert_eq!(
                    h.read(|_, cx| crate::components::clipboard_writes(cx)),
                    writes
                );
                assert_eq!(h.cx.opened_url(), None);
                assert_eq!(h.sent(), [], "click {count}, reporting {reporting}");
            }

            h.nth_click_at(at, 1, Modifiers::none());
            assert_eq!(h.cx.opened_url().as_deref(), Some(COVERED_URL));
            if reporting == "click" {
                assert_eq!(h.sent(), [report(Down, 0, cell), report(Up, 0, cell)]);
            } else {
                h.nth_click_at(at, 2, Modifiers::none());
                assert!(h.selection().is_some());
                assert_eq!(h.clipboard().as_deref(), Some(COVERED_URL));
            }
        });
    }
}

/// A second failure can put the same Dismiss button under a held press.
/// Only a new press on that message may dismiss it.
#[test]
fn voice_dismiss_does_not_follow_a_replacement() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach_reporting("click");
        let target = h.owner.entity_id();
        let show = |cx: &mut gpui::App| crate::voice::controller::show_microphone_error(target, cx);
        h.cx.update(|_, cx| show(cx));
        settle(h.cx);
        let at = test_support::center(h.cx, "voice-dismiss");
        h.hold_click(at, 1);
        h.cx.update(|_, cx| show(cx));
        settle(h.cx);
        assert_eq!(test_support::center(h.cx, "voice-dismiss"), at);
        h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert!(test_support::drawn(h.cx, "voice-dismiss"));
        h.nth_click_at(at, 1, Modifiers::none());
        assert!(!test_support::drawn(h.cx, "voice-dismiss"));
    });
}

/// Closing the microphone error exposes a live terminal. A second click
/// belongs to Dismiss, but a fresh press at that cell must still reach the host.
#[test]
fn voice_dismiss_absorbs_the_second_grid_click() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach_reporting("click");
        let owner = h.owner.clone();
        h.cx.update(|_, cx| crate::voice::controller::show_microphone_error(owner.entity_id(), cx));
        settle(h.cx);
        let at = test_support::center(h.cx, "voice-dismiss");
        h.nth_click_at(at, 1, Modifiers::none());
        assert!(!test_support::drawn(h.cx, "voice-dismiss"));
        let cell = h
            .read(|owner, cx| owner.link_cell(at, cx))
            .expect("the button covered a cell");
        h.nth_click_at(at, 2, Modifiers::none());
        assert!(h.sent().is_empty());
        h.nth_click_at(at, 1, Modifiers::none());
        assert_eq!(
            h.sent(),
            [
                report(MouseEventKind::Down, 0, cell),
                report(MouseEventKind::Up, 0, cell)
            ]
        );
    });
}

/// After a keyboard tab switch the first press of a new double-click can
/// land elsewhere. A retained terminal must let its second press select.
#[test]
fn a_fresh_click_while_the_terminal_is_hidden_ends_the_upload_dismiss_sequence() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach_showing("word");
        h.fill_strip(3);
        let dismiss = test_support::center(h.cx, attachments::DISMISS_ID);
        h.nth_click_at(dismiss, 1, Modifiers::none());
        redraw(h.cx);
        assert!(!test_support::drawn(h.cx, attachments::STRIP_ID));
        let at = h.at_cell(1, 0);
        h.hide_terminal();
        settle(h.cx);
        redraw(h.cx);
        h.nth_click_at(at, 1, Modifiers::none());
        let owner = h.owner.clone();
        h.pane.update(h.cx, |pane, cx| {
            pane.owner = Some(owner);
            cx.notify();
        });
        settle(h.cx);
        redraw(h.cx);
        h.nth_click_at(at, 2, Modifiers::none());
        assert_eq!(h.clipboard().as_deref(), Some("word"));
    });
}

/// Outside the buttons the strip covers rows the user may want to copy from, so a drag passes through it
/// (R-QGTVP). Specified: a drag from the strip to a cell beside it selects and copies the text between, also when the
/// platform counts its press as the second of a double click; so does one that ends on the strip; and a Shift-drag from
/// the strip extends what is selected.
#[gpui::test]
fn a_drag_from_or_to_an_attachment_message_selects(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (over, beside) = h.attach_strip_over_links();
    let none = Modifiers::none();
    let columns = h.read(|owner, cx| [beside, over].map(|at| owner.cell_at(at, cx).unwrap().0));
    let boundaries = usize::from(columns[0])..=usize::from(columns[1]) + 1;
    // Which side of its cell each point falls on decides the boundary it selects to, so only the text's extent is fixed
    // to a cell.
    let between = |text: Option<String>, case: &str| {
        let text = text.unwrap_or_default();
        assert!(
            COVERED_URL[boundaries.clone()].contains(&text)
                && text.len() + 2 >= boundaries.clone().count(),
            "{case}: copied {text:?}"
        );
    };

    h.drag(over, beside, none);
    between(h.clipboard(), "from the strip");
    h.set_clipboard("someone else's");
    h.drag(beside, over, none);
    between(h.clipboard(), "onto the strip");

    h.set_clipboard("someone else's");
    h.cx.simulate_event(MouseDownEvent {
        position: over,
        modifiers: none,
        button: MouseButton::Left,
        click_count: 2,
        first_mouse: false,
    });
    h.cx.simulate_mouse_move(beside, MouseButton::Left, none);
    h.cx.simulate_mouse_up(beside, MouseButton::Left, none);
    settle(h.cx);
    between(h.clipboard(), "as a second press");

    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.drag(from, to, none);
    assert_eq!(h.clipboard().as_deref(), Some(&COVERED_URL[..5]));
    h.drag(over, beside, Modifiers::shift());
    let extended = h.clipboard().unwrap();
    assert!(
        extended.starts_with(&format!("{COVERED_URL}\n")),
        "extended from the first cell, over whole rows: {extended:?}"
    );
}

/// Why this matters: a full-screen program that asked for the mouse would take a click on a message for one on whatever
/// it drew there, such as a button (R-QGTVP).
///
/// Specified, with the program tracking drags: a click of any button on the strip reports nothing, even when the pointer
/// slips across a cell's edge, and neither does a
/// press whose window lost the release, whose next move without a button would otherwise look like a drag. A drag from
/// the strip is reported from the cell it began in, press, move and release. With text selected, a click there with the
/// modifier that selects locally leaves the selection and the clipboard alone.
#[gpui::test]
fn a_program_with_the_mouse_hears_drags_on_an_attachment_message_and_no_clicks(
    cx: &mut TestAppContext,
) {
    use MouseEventKind::{Down, Move, Up};
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let (over, beside) = h.strip_and_beside();
    let none = Modifiers::none();
    let (from, to) = (h.at_cell(0, 0), h.at_cell(5, 0));
    h.fake().output(mouse_mode("drag"));
    settle(h.cx);
    for button in [MouseButton::Left, MouseButton::Middle, MouseButton::Right] {
        h.cx.simulate_mouse_down(over, button, none);
        h.cx.simulate_mouse_up(over, button, none);
        settle(h.cx);
        assert_eq!(h.sent(), [], "a click of {button:?}");
    }
    let (pressed, released) = h.across_an_edge(over);
    h.drag(pressed, released, none);
    assert_eq!(h.sent(), [], "a click that slipped 2 px");
    h.cx.simulate_mouse_down(over, MouseButton::Left, none);
    h.cx.simulate_mouse_move(beside, None, none);
    h.cx.simulate_mouse_move(from, MouseButton::Left, none);
    settle(h.cx);
    assert_eq!(h.sent(), [], "after a release the window never got");
    h.cx.simulate_mouse_up(from, MouseButton::Left, none);
    settle(h.cx);
    assert_eq!(h.sent(), [], "nor for the late release");

    let [began, ended] =
        h.read(|owner, cx| [over, beside].map(|at| owner.cell_at(at, cx).unwrap()));
    for (button, code) in [(MouseButton::Left, 0), (MouseButton::Right, 2)] {
        h.cx.simulate_mouse_down(over, button, none);
        h.cx.simulate_mouse_move(beside, button, none);
        h.cx.simulate_mouse_up(beside, button, none);
        settle(h.cx);
        assert_eq!(
            h.sent(),
            [
                report(Down, code, began),
                report(Move, code, ended),
                report(Up, code, ended)
            ],
            "a drag with {button:?}"
        );
    }

    h.drag(from, to, forcing());
    let selected = h.selection();
    assert!(
        selected.is_some(),
        "the premise: text is selected despite the program's mouse"
    );
    h.set_clipboard("someone else's");
    h.nth_click_at(over, 1, forcing());
    assert_eq!(h.selection(), selected);
    assert_eq!(h.clipboard().as_deref(), Some("someone else's"));
    assert_eq!(h.sent(), []);
}

/// Why this matters: a press on the messages is held until it turns out to be a click or a drag. If something else ends
/// the gesture first, replaying the press later would send the program a button nobody is pressing for it (R-DVRZ1,
/// R-QGTVP).
///
/// Specified, with the program tracking drags: after a left press on the strip, a right press elsewhere in the window, or
/// the terminal turning inert and back, ends it, and a move to another cell with the left button still down and its
/// release report nothing. Select All ends it too, so the next move keeps everything selected.
#[gpui::test]
fn a_press_held_over_the_messages_ends_with_the_gesture(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach_showing("hello world");
    let (over, beside) = h.strip_and_beside();
    let outside = h.outside();
    let none = Modifiers::none();
    h.fake().output(mouse_mode("drag"));
    settle(h.cx);
    for inert in [false, true] {
        h.cx.simulate_mouse_down(over, MouseButton::Left, none);
        if inert {
            let owner = h.owner.clone();
            for inert in [true, false] {
                h.cx.update(|_, cx| owner.update(cx, |owner, cx| owner.set_inert(inert, cx)));
            }
        } else {
            h.cx.simulate_mouse_down(outside, MouseButton::Right, none);
            h.cx.simulate_mouse_up(outside, MouseButton::Right, none);
        }
        h.cx.simulate_mouse_move(beside, MouseButton::Left, none);
        h.cx.simulate_mouse_up(beside, MouseButton::Left, none);
        settle(h.cx);
        assert_eq!(h.sent(), [], "turned inert: {inert}");
    }

    h.fake().output(mouse_mode("off"));
    settle(h.cx);
    h.cx.simulate_mouse_down(over, MouseButton::Left, none);
    let owner = h.owner.clone();
    h.cx.update(|window, cx| {
        owner.update(cx, |owner, cx| {
            owner.select_all(&actions::SelectAllInTerminal, window, cx);
        });
    });
    let all = h.selection();
    assert!(all.is_some(), "the premise: everything is selected");
    h.cx.simulate_mouse_move(beside, MouseButton::Left, none);
    h.cx.simulate_mouse_up(beside, MouseButton::Left, none);
    settle(h.cx);
    assert_eq!(h.selection(), all);
}

/// Terminal mouse reports bypass the control click helper. Neither Farhelm nor the program
/// gets the activating gesture or its repeats, even when both would normally act.
#[gpui::test]
fn activation_click_reaches_neither_browser_nor_program(cx: &mut TestAppContext) {
    use MouseEventKind::{Down, Up};
    let mut h = harness(cx);
    h.attach_showing(LINKED);
    let owner = h.owner.clone();
    h.choose(&owner);
    h.cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    h.link_click("both");
    let on = h.at_cell(5, 0);
    let to = h.at_cell(12, 0);
    h.set_clipboard("keep");
    h.rest_on(on);
    assert_eq!(h.hovered().as_deref(), Some(LINKED_URL));
    test_support::activation_click(h.cx, on, to);
    assert!(h.selection().is_none());
    assert_eq!(h.clipboard().as_deref(), Some("keep"));
    h.fake().output(mouse_mode("drag"));
    settle(h.cx);
    let _ = h.sent();
    h.rest_on(on);
    test_support::activation_click(h.cx, on, to);
    test_support::activation_click(h.cx, on, on);
    h.nth_click_at(on, 2, Modifiers::none());
    // GPUI maps a Control-click to a right press. Releasing Control first can
    // leave the move and release naming the physical left button.
    h.cx.simulate_event(gpui::MouseDownEvent {
        button: MouseButton::Right,
        position: on,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: true,
    });
    h.cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    // macOS can count a quick plain click after that as its second click.
    h.nth_click_at(on, 2, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.cx.opened_url(), None);
    assert_eq!(h.sent(), []);
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some(LINKED_URL));
    assert_eq!(h.sent(), [report(Down, 0, (5, 0)), report(Up, 0, (5, 0))]);
}

//! The attachments' contract, against the helm client's fake terminal and fake transfers: which flavor of a paste wins,
//! what a pasted or dropped file or image is uploaded as, when and how its host path is typed, what the strip says
//! while uploads run and after they fail, what a terminal that is not live refuses, and what a terminal that goes away
//! leaves behind. One test per sentence of `CONTRACT/attachments.md`, ported from the old app's
//! `crates/farhelm-ui/src/attachments.rs` tests, `crates/farhelm-ui/js-tests/clipboard-name.test.js`,
//! `e2e/tests/terminal-attachments.spec.ts` and the attachment cases of `e2e/grid-client/grid-attach.spec.ts` (each test
//! names the cases it replaces).
//!
//! The terminal is a real attached owner in a window from the shared harness, pasting through its own Paste action and
//! taking drops as the platform delivers them (the files entering the window, then released over the pane); the fake
//! transfers hold each upload's answer until the test gives it, which is how a test sees the state while an upload
//! runs.

use std::cell::RefCell;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::PathBuf;
use std::rc::Rc;

use farhelm_helm_client::UploadSource;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::fake::terminal::{FakeTerminal, FakeTerminalRequest};
use farhelm_helm_client::fake::transfers::{FakeAnswer, FakeTransfer, FakeTransfers};
use farhelm_helm_client::terminal::AttachmentLease;
use farhelm_input_mapping::Platform;
use farhelm_proto::SessionStatus;
use farhelm_proto::grid::{GridInput, GridOutput, MouseEventKind};
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, KeyedEntry, PREFERENCES_KEY,
};
use gpui::accesskit::Live;
use gpui::{
    AppContext as _, ClipboardString, Context, Entity, ExternalPaths, FileDropEvent, FocusHandle,
    ImageFormat, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, px,
};

use super::*;
use crate::actions::{self, THIS_PLATFORM};
use crate::host_text::tests::paints_isolated;
use crate::session;
use crate::session_list::host_rail::tests::hover_help;
use crate::terminal::CellMetrics;
use crate::terminal::attached::tests::{FITTED, mouse_mode};
use crate::terminal::attached::{AttachedTerminal, OpenStream, RECONNECT_CARD_ID, TerminalTarget};
use crate::test_support::{self, keys, redraw, settle};
use crate::voice::files::Stopped;
use crate::{focus, root};

// ---- Pure rules ------------------------------------------------------------------------------------------------------

/// A paste carrying several flavors at once is the common case (a Finder copy carries the file and its path as text; a
/// copied screenshot often carries a text label), and without one winner a paste would upload a file and type its path
/// too. Specified: file references beat image data, which beats text, for every combination, and a paste with nothing
/// in it is a no-op. Replaces the old Rust `precedence_is_file_then_image_then_text` and
/// `the_shipped_table_is_the_exact_eight_entry_wire_array` (the table existed only to ship the rule to JS).
#[test]
fn precedence_is_files_then_images_then_text() {
    for (has_file, has_image, has_text, expected) in [
        (true, true, true, Flavor::File),
        (true, true, false, Flavor::File),
        (true, false, true, Flavor::File),
        (true, false, false, Flavor::File),
        (false, true, true, Flavor::Image),
        (false, true, false, Flavor::Image),
        (false, false, true, Flavor::Text),
        (false, false, false, Flavor::None),
    ] {
        assert_eq!(
            flavor(has_file, has_image, has_text),
            expected,
            "file {has_file}, image {has_image}, text {has_text}"
        );
    }
}

/// The precedence is applied to what GPUI's clipboard read hands over, and the winner is taken whole: every file of a
/// file paste, every image of an image paste, every text entry of a text paste, and nothing of the losers. Specified: a
/// file beside its path's text attaches only the file; an image beside a text label attaches only the image; text that
/// looks like a path is text, its entries joined; empty text and an empty file list count as nothing. Replaces the
/// classification halves of the old spec's "a pasted image is uploaded under a generated name" (its text sibling not
/// pasted) and "pasted text that looks like a path arrives as text".
#[test]
fn a_paste_takes_its_winning_flavor_whole() {
    let file =
        |path: &str| ClipboardEntry::ExternalPaths(ExternalPaths(vec![PathBuf::from(path)].into()));
    let text = |text: &str| ClipboardEntry::String(ClipboardString::new(text.into()));
    let image = Image::from_bytes(ImageFormat::Png, vec![1, 2, 3]);
    let item = |entries| ClipboardItem { entries };

    assert_eq!(
        classify(&item(vec![
            file("/home/u/a.png"),
            text("/home/u/a.png"),
            file("/home/u/b.txt")
        ])),
        Paste::Attach(vec![
            Offered::File("/home/u/a.png".into()),
            Offered::File("/home/u/b.txt".into())
        ])
    );
    assert_eq!(
        classify(&item(vec![
            text("screenshot label"),
            ClipboardEntry::Image(image.clone())
        ])),
        Paste::Attach(vec![Offered::Image(image)])
    );
    assert_eq!(
        classify(&item(vec![text("/etc/"), text("hosts")])),
        Paste::Text("/etc/hosts".into())
    );
    assert_eq!(
        classify(&item(vec![
            text(""),
            ClipboardEntry::ExternalPaths(ExternalPaths(Vec::new().into()))
        ])),
        Paste::Nothing
    );
}

/// A pasted image's name is the only thing that tells the agent reading the path what the bytes are, so its extension
/// must follow the type. Specified by a literal table, not by rerunning the derivation: every type GPUI reads names its
/// usual extension (Netpbm's over-long subtype falls back to `bin`), and the old rule's shapes hold (parameters and case
/// ignored, a `+suffix` dropped, a vendor tree cut to its last segment, `x-` stripped, aliases applied, and `bin` for
/// anything that yields nothing usable). Replaces the old Rust `extensions_come_from_the_mime_type_for_any_image_subtype`
/// and `the_shipped_aliases_are_the_corrections_the_rule_applies`, and `clipboard-name.test.js`'s "extension derivation
/// covers normalized and hostile MIME spellings" (with the Rust alias table, so `image/x-icon` is `ico`).
#[test]
fn an_images_extension_comes_from_its_type() {
    for (format, extension) in [
        (ImageFormat::Png, "png"),
        (ImageFormat::Jpeg, "jpg"),
        (ImageFormat::Webp, "webp"),
        (ImageFormat::Gif, "gif"),
        (ImageFormat::Svg, "svg"),
        (ImageFormat::Bmp, "bmp"),
        (ImageFormat::Tiff, "tiff"),
        (ImageFormat::Ico, "ico"),
        (ImageFormat::Pnm, "bin"),
    ] {
        assert_eq!(
            image_extension_for(format.mime_type()),
            extension,
            "{format:?}"
        );
    }
    for (mime, extension) in [
        ("IMAGE/PNG; charset=binary", "png"),
        ("  image/gif  ", "gif"),
        ("image/avif", "avif"),
        ("image/heic", "heic"),
        ("image/jxl", "jxl"),
        ("image/vnd.microsoft.icon", "ico"),
        ("image/vnd.example.webp", "webp"),
        ("image/x-icon", "ico"),
        ("image/vnd.adobe.photoshop", "photoshop"),
        ("image/this-extension-is-far-too-long", "bin"),
        ("image/!!!", "bin"),
        ("image/", "bin"),
        ("application/octet-stream", "bin"),
        ("", "bin"),
    ] {
        assert_eq!(image_extension_for(mime), extension, "{mime}");
    }
}

/// The host path's directories come from where the user keeps Farhelm's state, which may hold a space, an apostrophe
/// or a `$`; typed bare, such a path reaches the agent as several words or, worse, gets expanded. Specified: a path of
/// only safe characters is typed bare; anything else, and the empty path, is single-quoted with each `'` escaped, and a
/// real `sh` reads every one of them back as exactly one word, unchanged. Replaces the old Rust
/// `paths_a_shell_would_mangle_are_the_ones_that_need_quoting` and the spec's "a path whose directories need quoting
/// arrives at the shell as one word" (there through a tab's real shell, here through `sh` directly).
#[test]
fn a_typed_path_is_one_shell_word() {
    let bare = "/home/dev/.local/state/farhelm/attachments/s-1/a-b_c.d@e%f+g=h:i,j.png";
    assert_eq!(shell_safe_path(bare), bare);
    for path in [
        "/Users/dev/Library/Application Support/farhelm/a.png",
        "/home/o'brien/state/a.png",
        "/tmp/fh attach '1'/attachments/s/shot.png",
        "/tmp/$(echo injected)/a.png",
        "/tmp/back\\slash/a.png",
        "/tmp/star*/a ~#!.png",
        "",
    ] {
        let quoted = shell_safe_path(path);
        assert!(quoted.starts_with('\''), "{path:?} is quoted: {quoted}");
        let out = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!("set -- {quoted}; printf '%s|%s' \"$#\" \"$1\""))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "sh read {quoted}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("1|{path}"));
    }
}

// ---- Harness ---------------------------------------------------------------------------------------------------------

/// The window's root: the terminal in a fixed 816 by 496 pane, below it a button that focus can move to and the
/// further terminals a test adds ([`Harness::add`]), each in a smaller pane, wired through [`root`] as the app's root
/// views are.
struct Pane {
    owner: Entity<AttachedTerminal>,
    elsewhere: FocusHandle,
    extra: Extra,
    root: root::Attachment,
}

/// The further terminals, which a test adds and takes away.
type Extra = Rc<RefCell<Vec<Entity<AttachedTerminal>>>>;

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pane = div()
            .debug_selector(|| MAIN_PANE.into())
            .w(px(816.))
            .h(px(496.))
            .child(self.owner.clone());
        let elsewhere = test_support::button("elsewhere", &self.elsewhere);
        let owners = self.extra.borrow().clone();
        let extra = owners.iter().map(|owner| {
            div()
                .debug_selector(|| EXTRA_PANE.into())
                .w(px(816.))
                .h(px(160.))
                .child(owner.clone())
        });
        let extra: Vec<_> = extra.collect();
        root::wrap(
            div()
                .size_full()
                .child(pane)
                .child(elsewhere)
                .children(extra),
            &self.root,
            window,
            cx,
        )
    }
}

/// The snapshot a fresh helm sends: an empty preferences row.
fn preferences() -> Vec<CollectionState> {
    vec![CollectionState {
        collection: Collection::Preferences,
        meta: test_support::meta(&[PREFERENCES_KEY]),
        entries: vec![KeyedEntry {
            key: PREFERENCES_KEY.into(),
            value: serde_json::json!({}),
        }],
    }]
}

/// The selectors of the main terminal's pane and of an added terminal's (the tests add one at a time).
const MAIN_PANE: &str = "attachments-test-main-pane";
const EXTRA_PANE: &str = "attachments-test-extra-pane";

/// An attached terminal of session `s1`, drawn, live and focused, uploading through the fake transfers.
struct Harness<'a> {
    cx: &'a mut VisualTestContext,
    pane: Entity<Pane>,
    owner: Entity<AttachedTerminal>,
    /// The focus handle of the button beside the terminal.
    elsewhere: FocusHandle,
    stream: Rc<RefCell<Option<FakeTerminal>>>,
    transfers: FakeTransfers,
    /// The terminals a test added, drawn below the main one.
    extra: Extra,
    /// The UI session the terminals were made for, for terminals a test adds.
    session: Entity<session::UiSession>,
    /// The UI channel's helm: it keeps the UI session the terminal was made for current, and a test breaks and reopens
    /// the channel through it.
    helm: FakeHelm,
    /// The window's connection, which makes a new UI session after a reset.
    connection: Entity<session::Connection>,
}

/// A connected app with the terminal drawn in its own window, its UI session's transfers the fake's (served through
/// the connection before the snapshot that makes the session, as the app's own are), its stream attached showing a
/// blank screen, and focus on it, so the Paste action reaches it as the user's would.
fn harness(cx: &mut TestAppContext) -> Harness<'_> {
    let (transfers, served) = FakeTransfers::new();
    harness_with(cx, Some(served), transfers)
}

/// [`harness`], on a connection with no helm client and nothing served: a UI session with no transfers, which only
/// tests make.
fn unserved(cx: &mut TestAppContext) -> Harness<'_> {
    let (transfers, _) = FakeTransfers::new();
    harness_with(cx, None, transfers)
}

/// The harness, its UI session's transfers `served` (none when `None`), with the test's side of them, `transfers`.
fn harness_with(
    cx: &mut TestAppContext,
    served: Option<Transfers>,
    transfers: FakeTransfers,
) -> Harness<'_> {
    test_support::install(cx);
    let (mut helm, handle, events) = FakeHelm::new();
    let connection = cx.update(|cx| session::start(handle, events, None, cx));
    if let Some(served) = served {
        cx.update(|cx| connection.update(cx, |connection, _| connection.serve_transfers(served)));
    }
    let mut snapshot = preferences();
    snapshot.push(test_support::sessions(&["s1", "s2"]));
    helm.connect(snapshot);
    cx.run_until_parked();
    cx.update(|cx| local_state::select("s1", cx));
    let session = cx.update(|cx| connection.read(cx).session().cloned().unwrap());
    let stream: Rc<RefCell<Option<FakeTerminal>>> = Rc::default();
    let extra: Extra = Rc::default();
    let (made, drawn) = (session.clone(), extra.clone());
    let (pane, cx) = test_support::open_view(cx, |window, cx| {
        let owner = cx.new(|cx| terminal(&made, "s1", None, &stream, cx));
        Pane {
            owner,
            elsewhere: cx.focus_handle().tab_stop(true),
            extra: drawn,
            root: root::attach(window, cx),
        }
    });
    let (owner, elsewhere) = cx.update(|_, cx| {
        let pane = pane.read(cx);
        (pane.owner.clone(), pane.elsewhere.clone())
    });
    let mut h = Harness {
        cx,
        pane,
        owner,
        elsewhere,
        stream,
        transfers,
        extra,
        session,
        helm,
        connection,
    };
    h.attach();
    let handle = h.cx.update(|_, cx| h.owner.read(cx).focus_handle().clone());
    h.cx.update(|window, cx| {
        let chosen = focus::Mark::take(cx);
        focus::choose_terminal(&handle, &chosen, window, cx);
    });
    settle(h.cx);
    h
}

/// An attached terminal of session `session` (its tab `tab`, or its agent terminal), whose opener leaves the fake
/// stream it opens in `stream`.
fn terminal(
    ui: &Entity<session::UiSession>,
    session: &str,
    tab: Option<&str>,
    stream: &Rc<RefCell<Option<FakeTerminal>>>,
    cx: &mut Context<AttachedTerminal>,
) -> AttachedTerminal {
    let slot = stream.clone();
    let open: OpenStream = Box::new(move |attach| {
        let (fake, handle, events) = FakeTerminal::open(&attach);
        *slot.borrow_mut() = Some(fake);
        (handle, events)
    });
    let target = TerminalTarget {
        session: session.into(),
        tab: tab.map(Into::into),
        lease: AttachmentLease::new(),
    };
    let metrics = CellMetrics::new(10., 22., 16.).unwrap();
    AttachedTerminal::new(ui, target, metrics, open, cx)
}

/// Attach `stream` (again, after a dropped link) and replay a blank screen, which makes `owner` live.
fn attach_stream(
    cx: &mut VisualTestContext,
    owner: &Entity<AttachedTerminal>,
    stream: &Rc<RefCell<Option<FakeTerminal>>>,
) {
    {
        let mut stream = stream.borrow_mut();
        let stream = stream
            .as_mut()
            .expect("the premise: the measured terminal opened its stream");
        let asked = stream.attach();
        for mut message in test_support::blank_screen(asked.cols, asked.rows) {
            // The shared blank screen discards all history. Leave room for the line a test can
            // scroll back to while an upload runs.
            if let GridOutput::Hello { history_cap, .. } = &mut message {
                *history_cap = 1;
            }
            stream.output(message);
        }
        stream.replay_complete();
    }
    settle(cx);
    assert!(
        cx.update(|_, cx| owner.read(cx).is_live()),
        "the premise: the terminal is live"
    );
}

/// The input a terminal's stream carried since the last call, with whether it reached its attachment.
fn sent_on(stream: &Rc<RefCell<Option<FakeTerminal>>>) -> Vec<(GridInput, bool)> {
    stream
        .borrow_mut()
        .as_mut()
        .unwrap()
        .received()
        .into_iter()
        .filter_map(|request| match request {
            FakeTerminalRequest::Input { input, delivered } => Some((input, delivered)),
            _ => None,
        })
        .collect()
}

/// The strip's lines in `owner`, as assistive technology reads them.
fn lines_of(cx: &mut VisualTestContext, owner: &Entity<AttachedTerminal>) -> Vec<String> {
    cx.update(|_, cx| {
        let attachments = owner.read(cx).attachments().clone();
        let lines = attachments.read(cx).lines_shown();
        lines.into_iter().map(String::from).collect()
    })
}

impl Harness<'_> {
    /// Push the agent's status independently of the terminal stream, as the helm does. The shared
    /// HTTP fixture starts with an exited session, so establish a running agent before dictating.
    fn agent_status(&mut self, status: SessionStatus) {
        self.agent_row(status, false);
    }

    /// [`Self::agent_status`], with the mark the agent itself sets to say it is blocked.
    fn agent_row(&mut self, status: SessionStatus, blocked: bool) {
        let mut entry = test_support::session_entry("s1");
        entry.value["status"] = serde_json::json!(status);
        entry.value["blocked"] = blocked.into();
        self.helm.push(CollectionChanges {
            collection: Collection::Sessions,
            meta: test_support::meta(&["s1", "s2"]),
            upsert: vec![entry],
            remove: Vec::new(),
        });
        settle(self.cx);
        self.cx.update(|_, cx| {
            let store = session::current_store(cx).unwrap();
            let row = store
                .read(cx)
                .collections()
                .get::<farhelm_proto::ui_channel::SessionRow>("s1")
                .unwrap();
            assert_eq!(row.info.status, status);
        });
    }

    /// Stop just after the first recording reaches the fake transfer client. The answer stays under test
    /// control so input and connection changes happen strictly inside the upload window.
    fn record(&mut self) -> FakeAnswer<String> {
        self.agent_status(SessionStatus::Running);
        let (_, wav) = self.dictate();
        assert!(self.sent().is_empty());
        self.upload(UploadSource::Bytes(wav), "voice-1.wav")
    }

    /// Record six seconds and send them, whatever the queue does with them.
    fn dictate(&mut self) -> (RecordingId, Vec<u8>) {
        let (id, wav) = self
            .cx
            .update(|_, cx| recordings::six_seconds("s1", "Listen.", cx));
        self.cx.update(|window, cx| {
            let owner = self.owner.read(cx);
            assert!(owner.voice_focused(window, cx));
            owner.voice_ready(window, cx).unwrap();
        });
        self.send(id);
        (id, wav)
    }

    /// Send a recording as the bar's button does.
    fn send(&mut self, id: RecordingId) {
        self.cx.update(|window, cx| {
            self.owner.update(cx, |owner, cx| {
                owner.voice_accepts_kept(cx).unwrap();
                owner.voice_attach(id, None, window, cx);
            });
        });
        settle(self.cx);
    }

    /// The recording the session's bar shows, which must say why it waits and be drawn.
    #[track_caller]
    fn kept(&mut self, reason: Stopped) -> RecordingId {
        let kept = self
            .cx
            .update(|_, cx| recordings::kept("s1", cx))
            .expect("the recording was lost");
        let words = test_support::label(self.cx, "voice-kept-status").unwrap();
        assert!(
            words.starts_with(&*reason.sentence(false, false).accessible_name()),
            "{words}"
        );
        assert_eq!(kept.reason, Some(reason));
        kept.id
    }

    /// Nothing is left of any recording: the prompt has it.
    #[track_caller]
    fn assert_delivered(&mut self) {
        assert_eq!(self.cx.update(|_, cx| recordings::kept("s1", cx)), None);
    }

    /// Attach the stream (again, after a dropped link) and replay a blank screen, which makes the terminal live.
    fn attach(&mut self) {
        let (owner, stream) = (self.owner.clone(), self.stream.clone());
        attach_stream(self.cx, &owner, &stream);
    }

    /// Add a live terminal of `session` (`tab`, or its agent terminal) below the main one, made for the same UI session
    /// and so uploading through the same transfers, and return it with its stream.
    fn add(
        &mut self,
        session: &str,
        tab: Option<&str>,
    ) -> (Entity<AttachedTerminal>, Rc<RefCell<Option<FakeTerminal>>>) {
        let stream: Rc<RefCell<Option<FakeTerminal>>> = Rc::default();
        let ui = self.session.clone();
        let owner = self
            .cx
            .update(|_, cx| cx.new(|cx| terminal(&ui, session, tab, &stream, cx)));
        self.extra.borrow_mut().push(owner.clone());
        redraw(self.cx);
        attach_stream(self.cx, &owner, &stream);
        (owner, stream)
    }

    /// Take the added terminals away and let them go, as a closed tab's or a left session's terminal goes.
    fn remove_added(&mut self) {
        self.extra.borrow_mut().clear();
        redraw(self.cx);
    }

    /// Drop `paths` on the middle of the element drawn under `selector`, as the platform delivers a drop from a file
    /// manager: the files enter the window there, then are released.
    fn drop_files(&mut self, selector: &'static str, paths: Vec<PathBuf>) {
        let position = test_support::center(self.cx, selector);
        // GPUI decides what's hovered before translating a file drop into mouse events. After a keystroke a
        // synthetic drop with no preceding pointer motion would miss every target, as in the chat harness.
        self.cx
            .simulate_mouse_move(position, None, gpui::Modifiers::none());
        self.cx.simulate_event(FileDropEvent::Entered {
            position,
            paths: ExternalPaths(paths.into()),
        });
        self.cx.simulate_event(FileDropEvent::Submit { position });
        settle(self.cx);
    }

    /// Where the main terminal's grid is drawn.
    fn grid_bounds(&mut self) -> gpui::Bounds<gpui::Pixels> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("terminal-grid"))
            .expect("the premise: the grid is drawn")
            .bounds
    }

    /// Drop `count` files whose names aren't valid UTF-8 on the terminal: a refusal line each, and nothing uploaded.
    fn refuse_names(&mut self, count: usize) {
        let before = self.lines().len();
        let names = (0..count).map(|n| {
            let name = [format!("/home/u/{n}-").as_bytes(), b"\xe9"].concat();
            PathBuf::from(OsStr::from_bytes(&name))
        });
        self.drop_files(MAIN_PANE, names.collect());
        assert_eq!(
            self.lines().len(),
            before + count,
            "the premise: a line each"
        );
    }

    /// Focus the button drawn after the terminal.
    fn focus_elsewhere(&mut self) {
        let elsewhere = self.elsewhere.clone();
        self.cx.update(|window, cx| {
            let chosen = focus::Mark::take(cx);
            focus::focus_control(&elsewhere, &chosen, window, cx);
        });
        settle(self.cx);
    }

    fn focus_terminal(&mut self) {
        let handle = self
            .cx
            .update(|_, cx| self.owner.read(cx).focus_handle().clone());
        self.cx.update(|window, cx| {
            let chosen = focus::Mark::take(cx);
            focus::choose_terminal(&handle, &chosen, window, cx);
        });
        settle(self.cx);
    }

    /// The main terminal's strip, as a fresh frame drew it.
    fn strip_node(&mut self) -> gpui::DriverNode {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(STRIP_ID))
            .expect("the strip is drawn")
    }

    /// How far the strip is scrolled down and how far it can scroll, both as of a fresh frame: the offset runs from
    /// zero at the top to minus the second value at the end.
    fn strip_scroll(&mut self) -> (Pixels, Pixels) {
        redraw(self.cx);
        let scroll = self
            .cx
            .update(|_, cx| self.owner.read(cx).attachments().read(cx).strip_scroll());
        (scroll.offset().y, scroll.max_offset().y)
    }

    /// Leave the line that says where an upload landed, by losing the link while it runs, and return it. The terminal
    /// is live again afterwards.
    fn landed(&mut self) -> &'static str {
        self.paste(vec![file(real_file().to_str().unwrap())]);
        let answer = self.upload(UploadSource::File(real_file()), "Cargo.toml");
        self.drop_link();
        self.answer(answer, Ok("/state/Cargo.toml".into()));
        self.attach();
        let line = "Cargo.toml uploaded to /state/Cargo.toml — the terminal wasn't ready for input, so the path wasn't \
                    inserted";
        assert_eq!(self.lines(), [line], "the premise: the path is shown");
        line
    }

    /// Drop the stream's link, so the terminal reconnects and is not live.
    fn drop_link(&mut self) {
        self.stream.borrow_mut().as_mut().unwrap().drop_link();
        settle(self.cx);
        assert!(
            !self.cx.update(|_, cx| self.owner.read(cx).is_live()),
            "the premise: the dropped link left the terminal not live"
        );
    }

    /// Lose the link and attach again, to a running program's blank screen.
    fn reattach(&mut self) {
        self.drop_link();
        self.attach();
    }

    /// The program exits while the terminal stays attached to its last screen, as an ended session's does (R-7BF1B).
    fn end_program(&mut self) {
        let state = serde_json::json!({"t":"state","mouse":"off","focus":false,"alt_screen":false,
            "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":{"code":0}});
        self.stream
            .borrow_mut()
            .as_mut()
            .unwrap()
            .output(serde_json::from_value(state).unwrap());
        settle(self.cx);
        assert!(
            self.cx.update(|_, cx| self.owner.read(cx).is_live()),
            "the premise: the ended program's terminal is still connected"
        );
    }

    /// Put `entries` on the clipboard and paste them, as Cmd+V or the menu's Paste does.
    fn paste(&mut self, entries: Vec<ClipboardEntry>) {
        self.cx.write_to_clipboard(ClipboardItem { entries });
        self.cx.dispatch_action(actions::Paste);
        settle(self.cx);
    }

    /// The input the terminal sent since the last call, with whether the stream carried each to its attachment.
    fn sent(&mut self) -> Vec<(GridInput, bool)> {
        sent_on(&self.stream)
    }

    /// Put one selectable line above the blank screen and page back to it during the upload.
    /// The first row alone then tells us whether the path moved the view.
    fn scroll_back(&mut self) {
        let history = serde_json::json!({
            "t":"history", "first":0, "cols":FITTED.0,
            "rows":[{"w":false,"r":[[0,11,"hello world",[0,-1,-1]]]}]
        });
        self.stream
            .borrow_mut()
            .as_mut()
            .unwrap()
            .output(serde_json::from_value(history).unwrap());
        settle(self.cx);
        assert_eq!(self.first_row(), "");
        assert!(test_support::terminal_focused(self.cx));
        keys(self.cx, "shift-pageup");
        assert_eq!(self.first_row(), "hello world");
    }

    /// Read the top row as drawn, including history when the user has scrolled back.
    fn first_row(&mut self) -> String {
        self.owner.read_with(self.cx, |owner, cx| {
            owner
                .terminal_text(cx)
                .unwrap()
                .lines()
                .next()
                .unwrap()
                .to_owned()
        })
    }

    /// Start a local drag over "hello" in history and leave the button down. Check that the drag
    /// has already selected text so a release alone can't account for the whole gesture.
    fn start_drag(&mut self) -> gpui::Point<Pixels> {
        self.scroll_back();
        let (from, to) = self.owner.read_with(self.cx, |owner, cx| {
            // place_of returns cell centers. Aim just left of each center so the boundary
            // before the space is the end of the selection.
            let at = |text| owner.place_of(text, cx).unwrap() - gpui::point(px(1.), px(0.));
            (at("h"), at(" "))
        });
        self.cx
            .simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        settle(self.cx);
        self.cx
            .simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        settle(self.cx);
        assert_eq!(
            self.owner
                .read_with(self.cx, |owner, cx| owner.gestures(cx)),
            (false, true, true)
        );
        to
    }

    /// A file paste leaves paths on the clipboard until the drag replaces them with text.
    fn clipboard_text(&mut self) -> Option<String> {
        self.cx.read_from_clipboard().and_then(|item| item.text())
    }

    /// The uploads started since the last call, as (what, proposed name, answer), all for session `s1`.
    fn uploads(&mut self) -> Vec<(UploadSource, String, FakeAnswer<String>)> {
        self.uploads_in("s1")
    }

    /// The uploads started since the last call, all for session `session`.
    fn uploads_in(&mut self, session: &str) -> Vec<(UploadSource, String, FakeAnswer<String>)> {
        self.transfers
            .take()
            .into_iter()
            .map(|transfer| match transfer {
                FakeTransfer::Upload {
                    session: asked,
                    source,
                    filename,
                    answer,
                } => {
                    assert_eq!(
                        asked, session,
                        "an upload goes to the terminal's own session"
                    );
                    (source, filename, answer)
                }
                other => panic!("only uploads go out on a paste: {other:?}"),
            })
            .collect()
    }

    /// The one upload started since the last call, which must be `source` proposed as `filename`, for session `s1`.
    fn upload(&mut self, source: UploadSource, filename: &str) -> FakeAnswer<String> {
        self.upload_in("s1", source, filename)
    }

    /// [`Harness::upload`], for session `session`.
    fn upload_in(
        &mut self,
        session: &str,
        source: UploadSource,
        filename: &str,
    ) -> FakeAnswer<String> {
        let mut uploads = self.uploads_in(session);
        assert_eq!(uploads.len(), 1, "one upload went out");
        let (asked, name, answer) = uploads.remove(0);
        assert_eq!((asked, name.as_str()), (source, filename));
        answer
    }

    /// Answer an upload and let its result arrive.
    fn answer(&mut self, answer: FakeAnswer<String>, result: Result<String, TransferError>) {
        answer.answer(result);
        settle(self.cx);
    }

    /// The attachment lines the terminal draws now, as assistive technology reads them, checked against the frame.
    fn lines(&mut self) -> Vec<String> {
        let owner = self.owner.clone();
        let lines = lines_of(self.cx, &owner);
        let drawn = test_support::label(self.cx, "terminal-attachment-status");
        assert_eq!(
            drawn,
            (!lines.is_empty()).then(|| lines.join("\n")),
            "the lines are drawn"
        );
        lines
    }
}

fn file(path: &str) -> ClipboardEntry {
    ClipboardEntry::ExternalPaths(ExternalPaths(vec![PathBuf::from(path)].into()))
}

fn text(text: &str) -> ClipboardEntry {
    ClipboardEntry::String(ClipboardString::new(text.into()))
}

/// The paste a typed path goes out as: one part, closing the paste.
fn typed(data: &str) -> GridInput {
    GridInput::Paste {
        data: data.into(),
        last: true,
    }
}

/// A real file of this checkout, so the directory check finds a regular file; the fake transfers never read it.
fn real_file() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
}

// ---- Dictation -------------------------------------------------------------------------------------------------------

/// The agent needs the entire path before Enter arrives. Even a path with spaces rides the same closed
/// paste as the preamble, and only the separate carriage return submits it.
#[gpui::test]
fn a_voice_upload_pastes_the_prompt_and_then_submits(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    // The bar reports it. A second line in the strip would only repeat that.
    assert_eq!(h.lines(), [""; 0]);
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(words.starts_with("Uploading the recording…"), "{words}");
    assert!(test_support::label(h.cx, "voice-kept-send").is_none());
    h.answer(answer, Ok("/state/voice one.wav".into()));
    h.assert_delivered();
    assert_eq!(
        h.sent(),
        [
            (typed("Listen. '/state/voice one.wav' "), true),
            (GridInput::Text { data: "\r".into() }, true),
        ]
    );
}

/// A permission question can appear after recording stops. Hold back even the paste, keep the recording and leave the
/// terminal open for the user's own response. Once the agent goes on, a new Send types the path that is already on the
/// host. A second upload would only leave a second copy there.
#[gpui::test]
fn a_voice_upload_waits_instead_of_answering_a_waiting_agent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    h.agent_status(SessionStatus::Waiting);
    h.answer(answer, Ok("/state/voice.wav".into()));
    assert!(h.sent().is_empty());
    let id = h.kept(Stopped::NotSent(Undelivered::Waiting));
    h.paste(vec![text("reply")]);
    assert_eq!(h.sent(), [(typed("reply"), true)]);

    h.agent_status(SessionStatus::Running);
    assert!(h.sent().is_empty(), "nothing goes without a new Send");
    h.send(id);
    assert!(h.uploads().is_empty());
    assert_eq!(
        h.sent(),
        [
            (typed("Listen. /state/voice.wav "), true),
            (GridInput::Text { data: "\r".into() }, true),
        ]
    );
    h.assert_delivered();
}

/// The host can report an agent as ended before its terminal shows an exit, or without one. Whatever still reads that
/// terminal, a shell perhaps, must not get the prompt, let alone Enter. The recording waits with its path for the user,
/// who can restart the agent and press Send again.
#[gpui::test]
fn a_voice_upload_types_nothing_for_an_ended_agent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let statuses = [
        SessionStatus::Exited { exit_code: Some(0) },
        SessionStatus::Error {
            detail: "no such program".into(),
            failed_run: None,
            agent_ended: false,
        },
        SessionStatus::Interrupted,
    ];
    for (index, ended) in statuses.into_iter().enumerate() {
        h.agent_status(SessionStatus::Running);
        let (_, wav) = h.dictate();
        // Sending the kept recording again counts as an upload too.
        let name = format!("voice-{}.wav", 2 * index + 1);
        let answer = h.upload(UploadSource::Bytes(wav), &name);
        h.agent_status(ended.clone());
        h.cx.update(|_, cx| h.owner.read(cx).voice_accepts_kept(cx))
            .expect("the terminal has seen no exit, and the status alone refuses no Send");
        h.answer(answer, Ok("/state/voice.wav".into()));
        assert_eq!(h.sent(), [], "{ended:?}");
        let id = h.kept(Stopped::NotSent(Undelivered::ReadEnded));
        // The agent may be running again by now, so the words must not claim that it ended.
        let words = test_support::label(h.cx, "voice-kept-status").unwrap();
        assert!(
            words.starts_with("Not sent because the session's status showed the agent had ended."),
            "{words}"
        );

        h.agent_status(SessionStatus::Idle);
        assert_eq!(h.sent(), [], "nothing goes without a new Send");
        h.send(id);
        assert!(h.uploads().is_empty(), "the host already has the file");
        assert_eq!(
            h.sent(),
            [
                (typed("Listen. /state/voice.wav "), true),
                (GridInput::Text { data: "\r".into() }, true),
            ]
        );
        h.assert_delivered();
    }
}

/// The finding this behavior exists for: a refused upload used to take the speech with it. The bar gives the host's
/// words, which aren't trusted to be printable, and Send tries again.
#[gpui::test]
fn a_refused_voice_upload_can_be_sent_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    let refused = TransferError::Refused {
        status: 413,
        message: "disk\u{202e} full".into(),
    };
    h.answer(answer, Err(refused));
    assert_eq!(h.lines(), [""; 0]);
    let id = h.kept(Stopped::UploadRefused("disk\u{202e} full".into()));
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(!words.contains('\u{202e}'), "{words:?}");
    // The host's words end without a full stop, and more of ours follow.
    assert!(
        words.starts_with("Couldn't upload the recording: disk<U+202E> full. Voice recording"),
        "{words:?}"
    );
    assert_eq!(
        hover_help(h.cx, "voice-kept-send").as_deref(),
        Some("Send this recording as a voice prompt")
    );
    // Right-to-left words in it must not reorder ours around them either (R-V21EK).
    let drawn = test_support::frame(h.cx);
    assert!(
        drawn
            .iter()
            .flat_map(|node| &node.texts)
            .any(|line| paints_isolated(&line.text, "disk<U+202E> full")),
        "the bar doesn't isolate the host's words"
    );
    assert!(h.uploads().is_empty(), "nothing retries by itself");

    h.send(id);
    let mut uploads = h.uploads();
    assert_eq!(uploads.len(), 1);
    h.answer(uploads.remove(0).2, Ok("/state/a".into()));
    assert_eq!(h.sent()[0], (typed("Listen. /state/a "), true));
    h.assert_delivered();
}

/// When the answer is lost, the host may have the file. The user has to know that before pressing Send again
/// (R-632BV).
#[gpui::test]
fn a_voice_upload_with_an_unknown_outcome_warns_of_a_second_copy(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    h.answer(answer, Err(TransferError::Lost("reset".into())));
    h.kept(Stopped::UploadUnknown);
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(words.contains("may add a second copy"), "{words}");
    // Beside a question the bar can show too few lines for that, so the button warns as well.
    assert_eq!(
        hover_help(h.cx, "voice-kept-send").as_deref(),
        Some("Send again (may add a second copy on the host)")
    );
    assert!(h.sent().is_empty());
}

/// The next attempt replaces the reason that carried the warning. If that attempt certainly uploads nothing, the first
/// copy may still be on the host, so the warning has to stay with the new reason, and also if the
/// microphone fails right after Continue. Audio that the host can't have ends it, and so does a Send to another session,
/// where no copy can be.
#[gpui::test]
fn a_later_failure_keeps_the_second_copy_warning(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    h.answer(answer, Err(TransferError::Lost("reset".into())));
    let id = h.kept(Stopped::UploadUnknown);
    h.send(id);
    let answer = h.uploads().remove(0).2;
    h.answer(answer, Err(TransferError::NotSent("refused".into())));
    let reason = Stopped::UploadRefused("the request did not reach the helm".into());
    assert_eq!(h.kept(reason), id);
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(
        words.starts_with(
            "Couldn't upload the recording: the request did not reach the helm. The recording may already be on the \
             host, so sending again may add a second copy. Voice recording"
        ),
        "{words}"
    );
    assert_eq!(
        hover_help(h.cx, "voice-kept-send").as_deref(),
        Some("Send again (may add a second copy on the host)")
    );
    h.cx.update(|_, cx| {
        let warns = |cx: &App| recordings::waiting(cx)[0].maybe_uploaded;
        recordings::resume(id, cx);
        recordings::keep(id, Stopped::NotReady, cx);
        assert!(warns(cx), "nothing was added");
        recordings::resume(id, cx);
        recordings::append(id, vec![1], cx);
        recordings::keep(id, Stopped::NotReady, cx);
        assert!(!warns(cx), "the host can't have the new part");

        recordings::keep(id, Stopped::UploadUnknown, cx);
        recordings::sending(id, "s2", None, cx).unwrap();
        recordings::keep(id, Stopped::UploadRefused("disk full".into()), cx);
        assert!(!warns(cx), "the first session has that copy");
    });
}

/// With nothing waiting, the bar shows the oldest upload, and the others are more of the same.
#[gpui::test]
fn an_uploading_recording_counts_the_others(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.agent_status(SessionStatus::Running);
    h.dictate();
    h.dictate();
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(words.starts_with("Uploading the recording…"), "{words}");
    assert!(words.ends_with(" · 1 more uploading"), "{words}");
}

/// Recordings take their turn behind files while the user is here. On departure the holder starts the
/// queued recording independently. Neither upload needs to wait for the other to finish.
#[gpui::test]
fn a_recording_waits_its_turn_and_outlives_the_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.agent_status(SessionStatus::Running);
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let file = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    let (id, wav) = h.dictate();
    assert!(h.uploads().is_empty());
    assert_eq!(h.lines(), ["Attaching Cargo.toml…"]);
    let attachments = h
        .owner
        .read_with(h.cx, |owner, _| owner.attachments().clone());
    assert_eq!(attachments.read_with(h.cx, |a, _| a.outstanding()), 2);

    let view = h.owner.entity_id();
    h.cx.update(|_, cx| attachments.update(cx, |a, cx| a.detach_view(view, cx)));
    settle(h.cx);
    let answer = h.upload(UploadSource::Bytes(wav), "voice-1.wav");
    h.answer(answer, Ok("/state/a".into()));
    assert!(!file.abandoned());
    h.answer(file, Ok("/state/Cargo.toml".into()));
    assert!(h.sent().is_empty());
    assert_eq!(h.kept(Stopped::NotSent(Undelivered::Switched)), id);
}

/// Closing the main window quits Farhelm, which releases every terminal like leaving it does. That must not start an
/// upload: nothing could record how it ended, so the next start would call a recording unsent that the host may have.
#[gpui::test]
fn quitting_starts_no_upload_for_a_queued_recording(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.agent_status(SessionStatus::Running);
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let _file = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    let (id, _) = h.dictate();
    let view = h.owner.entity_id();
    let attachments = h
        .owner
        .read_with(h.cx, |owner, _| owner.attachments().clone());
    h.cx.update(|window, cx| {
        crate::desktop::quit_when_closed(window.window_handle(), cx);
        window.remove_window();
    });
    TestAppContext::update(h.cx, |cx| {
        attachments.update(cx, |a, cx| a.detach_view(view, cx));
        assert_eq!(
            recordings::stopped(id, cx),
            Some(Stopped::UploadRefused(
                "Farhelm closed before the upload started.".into()
            ))
        );
    });
    h.cx.run_until_parked();
    assert!(h.uploads().is_empty());
}

/// Normally a recording leaves its place in the queue to the next file on detach. Quit must
/// suppress that handoff too, even with the old queue still alive long enough to run a task.
#[gpui::test]
fn quitting_starts_no_file_behind_a_recording(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let _recording = h.record();
    h.paste(vec![file(real_file().to_str().unwrap())]);
    assert_eq!(h.lines(), ["Attaching Cargo.toml…"]);
    assert!(h.uploads().is_empty());
    let view = h.owner.entity_id();
    let attachments = h
        .owner
        .read_with(h.cx, |owner, _| owner.attachments().clone());
    h.cx.update(|window, cx| {
        crate::desktop::quit_when_closed(window.window_handle(), cx);
        window.remove_window();
    });
    TestAppContext::update(h.cx, |cx| {
        attachments.update(cx, |a, cx| a.detach_view(view, cx));
    });
    h.cx.run_until_parked();
    assert!(h.uploads().is_empty());
    TestAppContext::update(h.cx, |cx| assert!(notices::posted(cx).is_empty()));
}

/// A running upload doesn't depend on the terminal that asked for it. It finishes, but the prompt isn't typed anywhere:
/// the path waits with the recording.
#[gpui::test]
fn a_running_voice_upload_finishes_without_its_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    let attachments = h
        .owner
        .read_with(h.cx, |owner, _| owner.attachments().clone());
    let view = h.owner.entity_id();
    h.cx.update(|_, cx| attachments.update(cx, |a, cx| a.detach_view(view, cx)));
    settle(h.cx);
    h.answer(answer, Ok("/state/a".into()));
    assert!(h.sent().is_empty());
    let id = h.kept(Stopped::NotSent(Undelivered::Switched));
    let path = h.cx.update(|_, cx| {
        assert!(!recordings::uploading(id, cx));
        recordings::host_path(id, cx)
    });
    assert_eq!(path.as_deref(), Some("/state/a"));
}

/// Exercise the actual retirement order. If the queue retired first it could start the waiting
/// recording on its own, even though the connection it needs is already gone.
#[gpui::test]
fn a_reset_does_not_start_a_recording_behind_a_file(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.agent_status(SessionStatus::Running);
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let file = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    let (id, _) = h.dictate();
    assert!(h.uploads().is_empty());
    assert!(h.cx.update(|_, cx| recordings::uploading(id, cx)));
    h.helm.break_channel();
    settle(h.cx);
    assert!(file.abandoned());
    assert!(h.uploads().is_empty());
    assert_eq!(
        h.cx.update(|_, cx| recordings::stopped(id, cx)),
        Some(Stopped::UploadRefused(
            "Farhelm disconnected before the upload started.".into()
        ))
    );
}

/// The previous frame may still own the old terminal when the new one subscribes. The old
/// recording must lose permission to type, and its late answer must leave the running file
/// alone. Even the old terminal's eventual release must spare a new Send.
#[gpui::test]
fn overlapping_terminals_deliver_each_upload_to_its_owner(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let first = h.record();
    h.paste(vec![file(real_file().to_str().unwrap())]);
    assert!(h.uploads().is_empty());
    assert_eq!(h.lines(), ["Attaching Cargo.toml…"]);
    h.focus_elsewhere();
    let old_stream = std::mem::take(&mut h.stream);
    let new =
        h.cx.update(|_, cx| cx.new(|cx| terminal(&h.session, "s1", None, &h.stream, cx)));
    let old = std::mem::replace(&mut h.owner, new.clone());
    h.pane.update(h.cx, |pane, cx| {
        pane.owner = new;
        cx.notify();
    });
    redraw(h.cx);
    h.attach();
    h.focus_terminal();
    let file = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.answer(first, Ok("/state/first.wav".into()));
    let kept = h.kept(Stopped::NotSent(Undelivered::Switched));
    assert_eq!(
        h.cx.update(|_, cx| recordings::host_path(kept, cx))
            .as_deref(),
        Some("/state/first.wav")
    );
    assert!(!file.abandoned());
    assert!(h.sent().is_empty());
    assert!(sent_on(&old_stream).is_empty());
    h.answer(file, Ok("/state/Cargo.toml".into()));
    assert_eq!(h.sent(), [(typed("/state/Cargo.toml "), true)]);
    assert!(sent_on(&old_stream).is_empty());
    assert!(h.lines().is_empty());

    let (_, wav) = h.dictate();
    let second = h.upload(UploadSource::Bytes(wav), "voice-2.wav");
    let weak = old.downgrade();
    drop(old);
    settle(h.cx);
    assert!(weak.upgrade().is_none());
    h.answer(second, Ok("/state/second.wav".into()));
    assert_eq!(
        h.sent(),
        [
            (typed("Listen. /state/second.wav "), true),
            (GridInput::Text { data: "\r".into() }, true),
        ]
    );
    assert_eq!(h.kept(Stopped::NotSent(Undelivered::Switched)), kept);
}

/// A reset takes a queued Send back, and the old view's queue can still be alive when its running file ends. It must not
/// start the recording's upload then, since nobody has asked for it since. A path the host already gave stays good.
#[gpui::test]
fn a_reset_takes_back_a_queued_recording(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    for path in [Some("/state/a"), None] {
        h.agent_status(SessionStatus::Running);
        let id = if let Some(path) = path {
            let answer = h.record();
            h.agent_status(SessionStatus::Waiting);
            h.answer(answer, Ok(path.into()));
            h.kept(Stopped::NotSent(Undelivered::Waiting))
        } else {
            h.cx.update(|_, cx| recordings::six_seconds("s1", "Listen.", cx))
                .0
        };
        h.agent_status(SessionStatus::Running);
        h.paste(vec![file(real_file().to_str().unwrap())]);
        let file = h.upload(UploadSource::File(real_file()), "Cargo.toml");
        h.send(id);
        h.cx.update(|_, cx| recordings::cut_uploads(cx));
        settle(h.cx);
        h.kept(match path {
            Some(_) => Stopped::NotSent(Undelivered::Disconnected),
            None => {
                Stopped::UploadRefused("Farhelm disconnected before the upload started.".into())
            }
        });
        h.answer(file, Ok("/state/Cargo.toml".into()));
        assert!(h.uploads().is_empty());
        assert_eq!(h.sent(), [(typed("/state/Cargo.toml "), true)]);
        assert_eq!(
            h.cx.update(|_, cx| recordings::host_path(id, cx))
                .as_deref(),
            path
        );
        h.cx.update(|_, cx| recordings::take(id, cx));
        settle(h.cx);
    }
}

/// A host that answers with an error can still have the file (R-632BV). The user needs both the reason, to fix it, and
/// the warning.
#[gpui::test]
fn a_host_error_gives_its_reason_and_the_second_copy_warning(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    let error = TransferError::Refused {
        status: 500,
        message: "disk full.".into(),
    };
    h.answer(answer, Err(error));
    h.kept(Stopped::UploadUnclear("disk full.".into()));
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(
        words.contains(
            "Couldn't confirm the upload: disk full. The recording may already be on the host"
        ),
        "{words}"
    );
    assert!(words.contains("may add a second copy"), "{words}");
}

/// A failed upload can come back just as the user reaches for Discard. The count changes, but the
/// button must still throw away the recording they saw and leave the failed upload for another try.
#[gpui::test]
fn a_refused_voice_upload_waits_behind_the_recording_on_screen(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    let first = h.cx.update(|_, cx| recordings::kept("s1", cx).unwrap().id);
    let second = h.cx.update(|_, cx| {
        let (id, _) = recordings::six_seconds("s1", "Listen.", cx);
        recordings::keep(id, Stopped::Switched, cx);
        id
    });
    settle(h.cx);
    assert_eq!(h.kept(Stopped::Switched), second);
    h.answer(
        answer,
        Err(TransferError::Refused {
            status: 413,
            message: "disk full".into(),
        }),
    );
    assert_eq!(h.kept(Stopped::Switched), second);
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(words.contains("1 of 2 recordings"), "{words}");
    test_support::click(h.cx, "voice-discard");
    settle(h.cx);
    assert_eq!(h.kept(Stopped::UploadRefused("disk full".into())), first);
    assert_eq!(h.cx.update(|_, cx| recordings::recorded(second, cx)), 0);
}

/// A prompt sent while an older recording waits has no bar of its own. The older one's has to mention it, and a Discard
/// from a frame drawn before the Send must not take it out of the queue.
#[gpui::test]
fn a_waiting_recording_mentions_one_that_uploads(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let first = h.record();
    h.agent_status(SessionStatus::Waiting);
    h.answer(first, Ok("/state/a".into()));
    let waiting = h.kept(Stopped::NotSent(Undelivered::Waiting));
    h.agent_status(SessionStatus::Running);
    let (second, wav) = h.dictate();
    let answer = h.upload(UploadSource::Bytes(wav), "voice-2.wav");
    assert_eq!(h.kept(Stopped::NotSent(Undelivered::Waiting)), waiting);
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(words.ends_with(" · 1 other recording uploading"), "{words}");
    assert!(words.contains("Another recording isn't saved."), "{words}");
    h.cx.update(|_, cx| recordings::discard(second, cx));
    h.answer(answer, Ok("/state/b".into()));
    assert_eq!(h.sent()[0], (typed("Listen. /state/b "), true));
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(!words.contains("uploading"), "{words}");
    assert!(!words.contains("Another recording"), "{words}");
}

/// Losing the status reading during upload leaves the prompt at the cursor. An automatic Enter
/// could answer a question the reader hasn't recognized yet. Once an uploaded path edits
/// that prompt, the advice about sending the original prompt no longer applies.
#[gpui::test]
fn a_voice_upload_leaves_enter_to_the_user_for_unknown_status(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    h.agent_status(SessionStatus::Unknown);
    h.answer(answer, Ok("/state/voice.wav".into()));
    assert_eq!(h.sent(), [(typed("Listen. /state/voice.wav "), true)]);
    let note =
        h.cx.update(|_, cx| crate::voice::controller::status(cx).unwrap());
    assert!(
        matches!(note.phase, crate::voice::controller::Phase::Note(words)
        if words.contains("Check for an agent question before pressing Enter"))
    );
    assert!(note.dismiss.is_some());

    h.paste(vec![file(real_file().to_str().unwrap())]);
    let file = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    assert!(h.cx.update(|_, cx| crate::voice::controller::status(cx).is_some()));
    h.answer(file, Ok("/state/Cargo.toml".into()));
    assert_eq!(h.sent(), [(typed("/state/Cargo.toml "), true)]);
    assert!(h.cx.update(|_, cx| crate::voice::controller::status(cx).is_none()));
}

/// Enter would submit the user's intervening edits too. They must reach the terminal immediately and
/// the prompt must still land at the cursor when its upload completes.
#[gpui::test]
fn typing_during_a_voice_upload_keeps_the_paste_but_suppresses_enter(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    keys(h.cx, "x");
    let key = GridInput::Key {
        key: "x".into(),
        code: String::new(),
        kc: 88,
        mods: 0,
        mac: THIS_PLATFORM == Platform::Mac,
    };
    assert_eq!(h.sent(), [(key, true)]);
    h.answer(answer, Ok("/state/a".into()));
    assert_eq!(h.sent(), [(typed("Listen. /state/a "), true)]);
}

/// The pointer crosses the terminal while the user does something else, and an agent that tracks all motion hears each
/// cell of it. None of that edits the prompt, so it must not leave a dictated message unsent (R-D30DP).
///
/// Specified: motion with no button held, reported to the program during the upload, leaves the Enter in place.
#[gpui::test]
fn pointer_motion_during_a_voice_upload_still_submits(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    h.stream
        .borrow_mut()
        .as_mut()
        .unwrap()
        .output(mouse_mode("motion"));
    settle(h.cx);
    let over = h.grid_bounds().center();
    h.cx.simulate_mouse_move(over, None, gpui::Modifiers::none());
    settle(h.cx);
    let sent = h.sent();
    assert!(
        matches!(
            &sent[..],
            [(
                GridInput::Mouse {
                    kind: MouseEventKind::Move,
                    button: -1,
                    ..
                },
                true
            )]
        ),
        "the premise: the program heard the motion, {sent:?}"
    );
    h.answer(answer, Ok("/state/a".into()));
    h.assert_delivered();
    assert_eq!(
        h.sent(),
        [
            (typed("Listen. /state/a "), true),
            (GridInput::Text { data: "\r".into() }, true),
        ]
    );
}

/// A clipboard paste can edit the prompt without a single key reaching the terminal. Its contents
/// must stay unsubmitted just like typed text.
#[gpui::test]
fn pasting_during_a_voice_upload_also_suppresses_enter(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    h.paste(vec![text("draft")]);
    assert_eq!(h.sent(), [(typed("draft"), true)]);
    h.answer(answer, Ok("/state/a".into()));
    assert_eq!(h.sent(), [(typed("Listen. /state/a "), true)]);
}

/// Send starts watching for edits even while the recording waits behind a file. The file's path
/// counts as input, so the dictated prompt returns to the live screen but leaves Enter to the user.
#[gpui::test]
fn a_file_path_suppresses_enter_for_a_queued_recording(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.agent_status(SessionStatus::Running);
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let file = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.scroll_back();
    let (id, wav) = h.dictate();
    assert!(h.cx.update(|_, cx| recordings::uploading(id, cx)));
    assert!(h.uploads().is_empty());
    assert!(h.sent().is_empty());

    h.answer(file, Ok("/state/Cargo.toml".into()));
    assert_eq!(h.sent(), [(typed("/state/Cargo.toml "), true)]);
    let voice = h.upload(UploadSource::Bytes(wav), "voice-1.wav");
    assert_eq!(h.first_row(), "hello world");
    h.answer(voice, Ok("/state/voice.wav".into()));
    assert_eq!(h.sent(), [(typed("Listen. /state/voice.wav "), true)]);
    assert_eq!(h.first_row(), "");
    h.assert_delivered();
}

/// Looking only at the currently open dialogs would miss a dialog the user already dismissed.
/// Returning focus to the grid must still leave submission to the user.
#[gpui::test]
fn a_dialog_opened_and_closed_during_a_voice_upload_suppresses_enter(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    let start = test_support::handle(h.cx);
    let (id, _, _) = test_support::open_dialog(h.cx, vec![("inside", start.clone())], &start);
    assert!(test_support::is_open(h.cx, id));
    keys(h.cx, "escape");
    assert!(!test_support::is_open(h.cx, id));
    assert!(h.cx.update(|window, cx| h.owner.read(cx).voice_focused(window, cx)));
    h.answer(answer, Ok("/state/a".into()));
    assert_eq!(h.sent(), [(typed("Listen. /state/a "), true)]);
}

/// A reconnect can replace the program receiving input. Even a successful replay before the upload
/// answers must leave the new program untouched and the recording waiting.
#[gpui::test]
fn a_voice_upload_never_types_through_a_reconnect(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    h.drop_link();
    h.attach();
    h.answer(answer, Ok("/state/a".into()));
    assert!(h.sent().is_empty());
    h.kept(Stopped::NotSent(Undelivered::Disconnected));
}

/// Each recording gives its own reason. The second one here is sent after the outage that stopped the first, so nothing
/// is wrong with it, but it must not hide the outage either: the first would then claim that the user had switched away.
#[gpui::test]
fn a_later_send_leaves_an_interrupted_recordings_reason_alone(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let first = h.record();
    h.drop_link();
    h.attach();
    let (_, wav) = h.dictate();
    h.answer(first, Ok("/state/a".into()));
    assert!(h.sent().is_empty());
    h.kept(Stopped::NotSent(Undelivered::Disconnected));
    let second = h.upload(UploadSource::Bytes(wav), "voice-2.wav");
    h.answer(second, Ok("/state/b".into()));
    assert_eq!(h.sent()[0], (typed("Listen. /state/b "), true));
}

/// Continue makes the host's copy too short. Reusing its path would lose the added speech for good, because the local
/// copy goes as soon as the prompt is in.
#[gpui::test]
fn a_continued_recording_uploads_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let answer = h.record();
    h.agent_status(SessionStatus::Waiting);
    h.answer(answer, Ok("/state/a".into()));
    let id = h.kept(Stopped::NotSent(Undelivered::Waiting));
    // What the recorder's next buffer does after Continue.
    h.cx.update(|_, cx| recordings::append(id, vec![7], cx));
    h.agent_status(SessionStatus::Running);
    h.send(id);
    let mut samples = vec![0; 6 * crate::voice::SAMPLE_RATE as usize];
    samples.push(7);
    let whole = UploadSource::Bytes(crate::voice::wav(&samples));
    let answer = h.upload(whole, "voice-2.wav");
    h.answer(answer, Ok("/state/b".into()));
    assert_eq!(h.sent()[0], (typed("Listen. /state/b "), true));
    h.assert_delivered();
}

/// The unreachable-host veil can come and go without changing the stream. A session switch can also
/// leave an old terminal alive briefly. Neither may restore submission authority for an earlier recording.
#[gpui::test]
fn a_voice_upload_stays_disarmed_after_the_veil_lifts_or_selection_returns(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let answer = h.record();
    h.owner.update(h.cx, |owner, cx| {
        owner.set_inert(true, cx);
        owner.set_inert(false, cx);
    });
    h.answer(answer, Ok("/state/a".into()));
    assert!(h.sent().is_empty());
    let first = h.kept(Stopped::NotSent(Undelivered::Disconnected));
    h.cx.update(|_, cx| recordings::take(first, cx));

    let (_, wav) = h.dictate();
    let answer = h.upload(UploadSource::Bytes(wav), "voice-2.wav");
    h.cx.update(|_, cx| {
        assert!(local_state::select("s2", cx));
        assert!(local_state::select("s1", cx));
    });
    h.answer(answer, Ok("/state/b".into()));
    assert!(h.sent().is_empty());
    h.kept(Stopped::NotSent(Undelivered::Switched));
}

// ---- Pastes ----------------------------------------------------------------------------------------------------------

/// The whole point of an attachment is that the agent picks the path up with no manual copying, so a pasted file must
/// reach the host and its path the program, exactly once. Specified: a pasted file beside the text of its path uploads
/// once, the file itself under its own name, to the terminal's session; nothing is typed while it runs; once the host
/// answers, its path is typed as one closed paste (which the supervisor brackets for a program that asked), followed by
/// a space, focus staying where the user moved it meanwhile (a button outside the terminal), and no line is shown.
/// Replaces the paste half of the old spec's "a file dropped
/// on the agent terminal uploads and inserts its host path at the cursor", "a completed upload keeps focus where it was
/// and inserts through bracketed paste", and `clipboard-name.test.js`'s "a copied file keeps DataTransferItem
/// File.name".
#[gpui::test]
fn a_pasted_file_is_uploaded_and_its_host_path_typed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let path = real_file();
    h.paste(vec![
        file(path.to_str().unwrap()),
        text(path.to_str().unwrap()),
    ]);
    let answer = h.upload(UploadSource::File(path), "Cargo.toml");
    assert_eq!(
        h.sent(),
        [],
        "nothing is typed while the upload runs, the path's text included"
    );
    // The user moves on while the upload runs, as the old test parked focus on the Hosts toggle.
    let elsewhere = h.elsewhere.clone();
    h.cx.update(|window, cx| {
        let chosen = focus::Mark::take(cx);
        focus::focus_control(&elsewhere, &chosen, window, cx);
    });
    settle(h.cx);
    assert!(
        test_support::focused(h.cx, &elsewhere) && !test_support::terminal_focused(h.cx),
        "the premise: focus left the terminal for the button"
    );

    h.answer(answer, Ok("/state/attachments/s1/Cargo.toml".into()));
    assert_eq!(
        h.sent(),
        [(typed("/state/attachments/s1/Cargo.toml "), true)],
        "typed though the terminal is not focused"
    );
    assert!(
        test_support::focused(h.cx, &elsewhere),
        "a completed upload leaves focus where it was"
    );
    assert_eq!(h.lines(), Vec::<String>::new());
    assert!(h.uploads().is_empty(), "one upload, once");
}

/// The user can be reading and copying history when the path lands. Copy must still find the
/// same selection even if another program has since replaced the clipboard.
#[test]
fn a_file_upload_keeps_the_selection_and_scroll_position() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.paste(vec![file(real_file().to_str().unwrap())]);
        let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
        let to = h.start_drag();
        h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.clipboard_text().as_deref(), Some("hello"));
        h.cx.write_to_clipboard(ClipboardItem::new_string("other".into()));
        assert_eq!(h.clipboard_text().as_deref(), Some("other"));

        h.answer(answer, Ok("/state/Cargo.toml".into()));
        assert_eq!(h.sent(), [(typed("/state/Cargo.toml "), true)]);
        assert_eq!(h.first_row(), "hello world");
        h.cx.dispatch_action(actions::CopyTerminalSelection);
        settle(h.cx);
        assert_eq!(h.clipboard_text().as_deref(), Some("hello"));
    });
}

/// The file can arrive between a drag and its release. The path must reach the program right
/// away, with the drag still active and the selection copied only on release.
#[test]
fn a_file_upload_during_a_drag_still_copies_on_release() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.paste(vec![file(real_file().to_str().unwrap())]);
        let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
        let to = h.start_drag();
        h.answer(answer, Ok("/state/Cargo.toml".into()));
        assert_eq!(h.sent(), [(typed("/state/Cargo.toml "), true)]);
        assert_eq!(
            h.owner.read_with(h.cx, |owner, cx| owner.gestures(cx)),
            (false, true, true)
        );
        assert_ne!(h.clipboard_text().as_deref(), Some("hello"));
        h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.clipboard_text().as_deref(), Some("hello"));
    });
}

/// A pasted screenshot has no file name behind it, and its name is all the agent learns of its type. Specified: image
/// data beside a text label uploads its bytes, not the label, as `pasted-1.png`; the next pasted image is
/// `pasted-2.<its own extension>`; and the label is never typed. Replaces the old spec's "a pasted image is uploaded
/// under a generated name and its path inserted" and `clipboard-name.test.js`'s "a nameless clipboard image gets a
/// generated name" and "a freshly synthesized engine placeholder gets a generated name" (GPUI hands no placeholder
/// name, so the old freshness cases are superseded).
#[gpui::test]
fn a_pasted_image_is_uploaded_under_a_generated_name(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let png = Image::from_bytes(ImageFormat::Png, b"png bytes".to_vec());
    h.paste(vec![
        ClipboardEntry::Image(png),
        text("https://example.invalid/screenshot.png"),
    ]);
    let answer = h.upload(UploadSource::Bytes(b"png bytes".to_vec()), "pasted-1.png");
    h.answer(answer, Ok("/state/attachments/s1/pasted-1.png".into()));
    assert_eq!(
        h.sent(),
        [(typed("/state/attachments/s1/pasted-1.png "), true)]
    );

    let jpeg = Image::from_bytes(ImageFormat::Jpeg, b"jpeg bytes".to_vec());
    h.paste(vec![ClipboardEntry::Image(jpeg)]);
    let _held = h.upload(UploadSource::Bytes(b"jpeg bytes".to_vec()), "pasted-2.jpg");
}

/// R-E2PP7. A completed upload must leave no active queue behind, but losing that queue on a switch
/// must not reuse the last screenshot's name. Only a fresh UI session starts the sequence over.
#[gpui::test]
fn paste_numbers_survive_remount_and_reset_with_the_ui_session(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    for expected in ["pasted-1.png", "pasted-2.png", "pasted-1.png"] {
        h.cx.update(|_, cx| local_state::select("s2", cx));
        let (owner, _stream) = h.add("s2", None);
        test_support::click(h.cx, EXTRA_PANE);
        let png = Image::from_bytes(ImageFormat::Png, b"screenshot".to_vec());
        h.paste(vec![ClipboardEntry::Image(png)]);
        let answer = h.upload_in("s2", UploadSource::Bytes(b"screenshot".to_vec()), expected);
        h.answer(answer, Ok(format!("/attachments/{expected}")));
        assert!(h.cx.update(|_, cx| active_targets(cx)).is_empty());
        h.cx.update(|_, cx| local_state::select("s1", cx));
        drop(owner);
        h.remove_added();

        if expected == "pasted-2.png" {
            h.helm.break_channel();
            settle(h.cx);
            assert!(h.cx.update(|_, cx| h.session.read(cx).is_retired()));
            let mut snapshot = preferences();
            snapshot.push(test_support::sessions(&["s1", "s2"]));
            h.helm.connect(snapshot);
            settle(h.cx);
            h.session =
                h.cx.update(|_, cx| h.connection.read(cx).session().cloned())
                    .expect("the channel is back with a fresh UI session");
        }
    }
}

/// R-ZT4FW: "pasted text that merely looks like a path is still text". Specified: a pasted absolute path is typed as a
/// paste, and nothing is uploaded or shown. Replaces the old spec's "pasted text that looks like a path arrives as
/// text, with nothing uploaded".
#[gpui::test]
fn pasted_text_that_looks_like_a_path_is_typed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.paste(vec![text("/etc/hosts")]);
    assert_eq!(h.sent(), [(typed("/etc/hosts"), true)]);
    assert!(h.uploads().is_empty(), "text is not an attachment");
    assert_eq!(h.lines(), Vec::<String>::new());
}

// ---- Paste via file upload ------------------------------------------------------------------------------------------

/// Paste via file upload's chord on this platform (R-MV5XQ): Shift+Cmd+V on a Mac, Ctrl+Alt+V on Linux.
const PASTE_VIA_FILE_UPLOAD: &str = match THIS_PLATFORM {
    Platform::Mac => "cmd-shift-v",
    Platform::Linux => "ctrl-alt-v",
};

impl Harness<'_> {
    /// Put `entries` on the clipboard and paste them via file upload, as the Mac Edit menu's item does.
    fn paste_via_upload(&mut self, entries: Vec<ClipboardEntry>) {
        self.cx.write_to_clipboard(ClipboardItem { entries });
        self.cx.dispatch_action(actions::PasteViaFileUpload);
        settle(self.cx);
    }

    /// Press `chord` in the focused terminal and hold it for two auto-repeats, then release it, as a held key arrives
    /// from the platform.
    fn hold(&mut self, chord: &'static str) {
        let keystroke = Keystroke::parse(chord)
            .unwrap_or_else(|error| panic!("{chord} does not parse: {error}"));
        for held in [false, true, true] {
            self.cx.simulate_event(KeyDownEvent {
                native_key: None,
                keystroke: keystroke.clone(),
                is_held: held,
                prefer_character_input: false,
            });
            settle(self.cx);
        }
        self.cx.simulate_event(KeyUpEvent {
            native_key: None,
            keystroke,
        });
        settle(self.cx);
    }
}

/// The remedy for an oversized paste must accept the very same bytes. Only an explicit
/// request can upload them, even when the terminal already has a refusal on screen.
#[gpui::test]
fn only_explicit_upload_accepts_an_oversized_paste(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let clipboard = "a".repeat(8 * 1024 * 1024 + 1);
    h.paste(vec![text(&clipboard)]);
    assert!(h.uploads().is_empty());
    assert_eq!(h.lines().len(), 1);
    h.paste_via_upload(vec![text(&clipboard)]);
    let answer = h.upload(UploadSource::Bytes(clipboard.into_bytes()), "pasted-1.txt");
    assert!(h.sent().is_empty());
    // Only a successful upload supersedes earlier messages on the strip.
    h.answer(answer, Ok("/state/attachments/s1/pasted-1.txt".into()));
    assert_eq!(
        h.sent(),
        [(typed("/state/attachments/s1/pasted-1.txt "), true)]
    );
    assert!(h.lines().is_empty());
}

/// The point of Paste via file upload is that a giant block of text never lands in an agent's input as typing: the
/// agent gets a short path to a file holding it instead. Specified, pressing the chord itself in a focused live
/// terminal and holding it through two auto-repeats: clipboard text with line breaks, a tab, an escape sequence and
/// non-ASCII characters uploads once, byte for byte as UTF-8, as `pasted-1.txt` to the terminal's session; none of it
/// is typed, while the upload runs or after; once the host answers, the host path is typed as one closed paste followed
/// by a space, and no line is shown.
#[gpui::test]
fn the_chord_uploads_clipboard_text_once_and_types_its_path_instead(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let clipboard = "line one\n\tdeux é ☃\r\n\u{1b}[31mred\u{1b}[0m\n";
    h.cx.write_to_clipboard(ClipboardItem {
        entries: vec![text(clipboard)],
    });
    h.hold(PASTE_VIA_FILE_UPLOAD);
    let answer = h.upload(
        UploadSource::Bytes(clipboard.as_bytes().to_vec()),
        "pasted-1.txt",
    );
    assert_eq!(h.sent(), [], "the text is not typed while it uploads");
    h.answer(answer, Ok("/state/attachments/s1/pasted-1.txt".into()));
    assert_eq!(
        h.sent(),
        [(typed("/state/attachments/s1/pasted-1.txt "), true)],
        "only the path is typed"
    );
    assert!(
        h.uploads().is_empty(),
        "the held repeats uploaded nothing more"
    );
    assert_eq!(h.lines(), Vec::<String>::new());
}

/// Paste via file upload differs from Paste only for text, so a user can reach for it whatever the clipboard holds and
/// never get a surprise. Specified: a pasted image uploads as Paste's does (`pasted-1.png`), and the text pasted after
/// it takes the next number of the same counter (`pasted-2.txt`), so generated names never collide within a terminal; a
/// file beside the text of its path uploads the file under its own name and nothing of the text; and an empty clipboard
/// does nothing at all, with no upload, nothing typed and no line.
#[gpui::test]
fn paste_via_file_upload_treats_files_and_images_as_paste_does(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let png = Image::from_bytes(ImageFormat::Png, b"png bytes".to_vec());
    h.paste_via_upload(vec![ClipboardEntry::Image(png)]);
    let image = h.upload(UploadSource::Bytes(b"png bytes".to_vec()), "pasted-1.png");
    h.answer(image, Ok("/state/attachments/s1/pasted-1.png".into()));
    assert_eq!(
        h.sent(),
        [(typed("/state/attachments/s1/pasted-1.png "), true)]
    );

    h.paste_via_upload(vec![text("notes")]);
    let notes = h.upload(UploadSource::Bytes(b"notes".to_vec()), "pasted-2.txt");
    h.answer(notes, Ok("/state/attachments/s1/pasted-2.txt".into()));
    assert_eq!(
        h.sent(),
        [(typed("/state/attachments/s1/pasted-2.txt "), true)]
    );

    let path = real_file();
    h.paste_via_upload(vec![
        file(path.to_str().unwrap()),
        text(path.to_str().unwrap()),
    ]);
    let attached = h.upload(UploadSource::File(path), "Cargo.toml");
    h.answer(attached, Ok("/state/attachments/s1/Cargo.toml".into()));
    assert_eq!(
        h.sent(),
        [(typed("/state/attachments/s1/Cargo.toml "), true)]
    );

    h.paste_via_upload(vec![text("")]);
    assert!(h.uploads().is_empty(), "an empty clipboard uploads nothing");
    assert_eq!(h.sent(), []);
    assert_eq!(h.lines(), Vec::<String>::new());
}

/// Unlike an ordinary paste, whose text simply goes nowhere while the terminal is not connected, Paste via file upload
/// is an upload the user asked for, so silence would read as an upload that got lost. Specified: with the link dropped,
/// pasting text via file upload uploads nothing, types nothing, and shows the not-connected refusal, which goes once
/// the terminal is live again.
#[gpui::test]
fn paste_via_file_upload_into_a_terminal_that_is_not_live_is_refused_visibly(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.drop_link();
    h.paste_via_upload(vec![text("notes")]);
    assert!(h.uploads().is_empty(), "nothing is uploaded");
    assert_eq!(h.sent(), []);
    assert_eq!(h.lines(), [DETACHED_TEXT]);
    h.attach();
    assert_eq!(
        h.lines(),
        Vec::<String>::new(),
        "live again, the refusal goes"
    );
}

/// R-9A5T9 rejects directories visibly in v1, and the failure to guard against is quietly typing the folder's path
/// instead. Specified: a pasted directory beside the text of its path uploads nothing and types nothing, and a line
/// names the directory and says it was not uploaded. Replaces the paste half of the old spec's "a dropped directory is
/// rejected visibly, uploading nothing and pasting nothing".
#[gpui::test]
fn a_pasted_directory_is_refused_visibly(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let folder = env!("CARGO_MANIFEST_DIR");
    h.paste(vec![file(folder), text(folder)]);
    assert!(
        h.uploads().is_empty(),
        "nothing directory-shaped reaches the helm"
    );
    assert_eq!(h.sent(), []);
    assert_eq!(
        h.lines(),
        ["farhelm-gui is a folder — only files can be attached, so it wasn't uploaded"]
    );
}

/// R-FSQB0: "typing continues, and the path is inserted at the cursor position current when the transfer completes".
/// The program's cursor is wherever the user's typing left it, in whichever attachment is live then. Specified: a key
/// typed while an upload runs goes to the program at once, the path follows it when the upload completes; and a path
/// whose upload completes after a reconnect goes to the new attachment, not the one that was live at the paste.
/// Replaces the old spec's "typing stays live during an upload, and the path lands at the cursor position it finds".
#[gpui::test]
fn typing_goes_on_during_an_upload_and_the_path_lands_after_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let path = real_file();
    h.paste(vec![file(path.to_str().unwrap())]);
    let answer = h.upload(UploadSource::File(path.clone()), "Cargo.toml");
    keys(h.cx, "enter");
    let enter = GridInput::Key {
        key: "Enter".into(),
        code: String::new(),
        kc: 13,
        mods: 0,
        mac: THIS_PLATFORM == Platform::Mac,
    };
    assert_eq!(
        h.sent(),
        [(enter, true)],
        "typing reached the program during the upload"
    );
    h.answer(answer, Ok("/state/a".into()));
    assert_eq!(h.sent(), [(typed("/state/a "), true)]);

    h.paste(vec![file(path.to_str().unwrap())]);
    let answer = h.upload(UploadSource::File(path), "Cargo.toml");
    h.drop_link();
    h.attach();
    h.answer(answer, Ok("/state/b".into()));
    assert_eq!(
        h.sent(),
        [(typed("/state/b "), true)],
        "typed into the attachment live at completion"
    );
}

/// Uploads run one at a time (the old `send`), and one bad file must not cost the user the rest. Specified: two pasted
/// files upload in order, the second only once the first has answered; the first failing shows its line and the second
/// still uploads and is typed, each path its own word. Replaces the paste halves of the old spec's "a clipboard payload
/// of two real files uploads both, each under its own name", "two dropped files insert both paths, each its own word"
/// and "a failure on the first of two dropped files does not stop the second".
#[gpui::test]
fn pasted_files_upload_one_at_a_time_and_a_failure_stops_none(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let first = real_file();
    let second = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    h.paste(vec![ClipboardEntry::ExternalPaths(ExternalPaths(
        vec![first.clone(), second.clone()].into(),
    ))]);
    let answer = h.upload(UploadSource::File(first), "Cargo.toml");
    h.answer(
        answer,
        Err(TransferError::Refused {
            status: 404,
            message: "no such session".into(),
        }),
    );
    let answer = h.upload(UploadSource::File(second), "lib.rs");
    h.answer(answer, Ok("/state/lib.rs".into()));
    assert_eq!(h.sent(), [(typed("/state/lib.rs "), true)]);
    assert_eq!(
        h.lines(),
        ["Attaching Cargo.toml failed: no such session — not uploaded, and no path was inserted"]
    );
}

/// Every failure must be visible and say whether the file was definitely not attached or that this cannot be told
/// (R-EDBS2, R-632BV), in the helm's own words where it sent some, drawn escaped and never read as a template.
/// Specified, one upload each: a refusal before publication (a 4xx) with its message, a full disk on the host, which the
/// helm marks as definitely not published although it is a 500 (not attached), a server error with no words and no mark
/// (its status, outcome unknown), a lost answer (unknown), a reply without a path, which must not claim a success the same
/// line then says can't be confirmed (unknown), a request that never reached the helm (not attached), and a local file
/// that could not be read (not attached); none types anything; all the lines stay while the next paste uploads, and go
/// once it has. Replaces the old spec's "an upload that fails surfaces the error and inserts no path", "a dead request
/// and a malformed reply both fail visibly", "error text carrying replacement tokens renders literally", "an item whose
/// bytes cannot be read is rejected before anything is uploaded" (here the helm client's read fails, before the body is
/// complete) and "an upload failure stays on screen" (the part within one terminal).
/// Each failure's line, and not the `Attaching …` line, is announced politely to a screen reader.
#[gpui::test]
fn each_failure_says_whether_the_file_was_attached(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let path = real_file();
    let path_text = path.to_str().unwrap().to_owned();
    // One paste of the same file seven times: the uploads run in turn, and each is failed a different way.
    h.paste(vec![ClipboardEntry::ExternalPaths(ExternalPaths(
        vec![path.clone(); 7].into(),
    ))]);
    for error in [
        TransferError::Refused {
            status: 413,
            message: "no\u{202E}space {name} $1 left".into(),
        },
        TransferError::UnpublishedUpload {
            status: 500,
            message: "could not publish this upload: no space left on device; nothing was stored"
                .into(),
        },
        TransferError::Refused {
            status: 500,
            message: String::new(),
        },
        TransferError::Lost("connection reset".into()),
        TransferError::BadReply("missing field `path`".into()),
        TransferError::NotSent("connection refused".into()),
        TransferError::File("Permission denied".into()),
    ] {
        let answer = h.upload(UploadSource::File(path.clone()), "Cargo.toml");
        h.answer(answer, Err(error));
    }
    assert_eq!(h.sent(), [], "a failed upload types nothing");
    let failed = "Attaching Cargo.toml failed: ";
    let not = " — not uploaded, and no path was inserted";
    let unknown = " — couldn't confirm whether it uploaded, and no path was inserted";
    assert_eq!(
        h.lines(),
        [
            format!("{failed}no<U+202E>space {{name}} $1 left{not}"),
            format!(
                "{failed}could not publish this upload: no space left on device; nothing was stored{not}"
            ),
            format!("{failed}HTTP 500 with no error details{unknown}"),
            format!("{failed}the connection to the helm was lost: connection reset{unknown}"),
            format!("{failed}the helm's reply didn't include a usable file path{unknown}"),
            format!("{failed}the request did not reach the helm: connection refused{not}"),
            format!("{failed}the file could not be read: Permission denied{not}"),
        ]
    );

    h.paste(vec![file(&path_text)]);
    let answer = h.upload(UploadSource::File(path), "Cargo.toml");
    let lines = h.lines();
    assert_eq!(
        (lines[0].as_str(), lines.len()),
        ("Attaching Cargo.toml…", 8),
        "they stay while the next paste uploads: {lines:?}"
    );
    let nodes = test_support::frame(h.cx);
    let ids = nodes.iter().filter_map(|node| node.element_id.as_deref());
    let announced: Vec<_> = ids
        .filter_map(|id| test_support::announced(h.cx, id))
        .collect();
    let failures = lines[1..].iter().map(|line| (line.clone(), Live::Polite));
    assert_eq!(
        announced,
        failures.collect::<Vec<_>>(),
        "the busy line is silent"
    );
    h.answer(answer, Ok("/state/attachments/s1/Cargo.toml".into()));
    assert_eq!(h.sent().len(), 1, "the premise: its path was typed");
    assert_eq!(h.lines(), Vec::<String>::new());
}

/// A UI session with no transfers (a connection with no helm client, which only tests make) must still fail an
/// attachment visibly rather than let it vanish. Specified: a pasted file says the request did not reach the helm,
/// since there is no helm client, and that it was not attached; nothing is typed.
#[gpui::test]
fn with_no_helm_client_a_paste_fails_visibly(cx: &mut TestAppContext) {
    let mut h = unserved(cx);
    h.paste(vec![file(real_file().to_str().unwrap())]);
    assert_eq!(h.sent(), []);
    assert_eq!(
        h.lines(),
        [
            "Attaching Cargo.toml failed: the request did not reach the helm: this window isn't connected to Farhelm \
             — not uploaded, and no path was inserted"
        ]
    );
}

/// A published attachment must never disappear silently, and a terminal that is not live has nowhere to type its path.
/// Specified: an upload that completes while the stream reconnects types nothing, then or once the terminal is live
/// again, and a line hands the user the path. Replaces the old spec's "an upload that outlives its socket reports the
/// path it could not insert" (the reconnect case; a terminal taken away mid-upload is
/// `a_closed_tab_reports_its_cut_off_uploads_in_the_agent_terminal`).
#[gpui::test]
fn an_upload_that_lands_with_no_live_terminal_shows_its_path(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let path = real_file();
    h.paste(vec![file(path.to_str().unwrap())]);
    let answer = h.upload(UploadSource::File(path), "Cargo.toml");
    h.drop_link();
    h.answer(answer, Ok("/state/attachments/s1/Cargo.toml".into()));
    h.attach();
    assert_eq!(
        h.sent(),
        [],
        "nothing typed into a later attachment the user did not paste into"
    );
    assert_eq!(
        h.lines(),
        [
            "Cargo.toml uploaded to /state/attachments/s1/Cargo.toml — the terminal wasn't ready for input, so the \
             path wasn't inserted"
        ]
    );
}

/// R-039HR: Farhelm refuses a path that isn't valid UTF-8. Uploading it under a repaired name would leave the user
/// looking on the host for a name that isn't there. Specified: in one drop, a file with such a name and a well-named one
/// in such a folder are each refused with a line that names the path, its bad bytes replaced, and the file between them
/// still uploads. The paths needn't exist, since nothing is read before the check.
#[gpui::test]
fn a_path_that_is_not_utf8_is_refused_by_name_and_its_neighbor_uploads(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let path = |bytes: &[u8]| PathBuf::from(OsStr::from_bytes(bytes));
    h.drop_files(
        MAIN_PANE,
        vec![
            path(b"/home/u/caf\xe9.txt"),
            real_file(),
            path(b"/home/u/caf\xe9/menu.txt"),
        ],
    );
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.answer(answer, Ok("/state/Cargo.toml".into()));
    assert_eq!(h.sent(), [(typed("/state/Cargo.toml "), true)]);
    assert!(h.uploads().is_empty(), "nothing else is uploaded");
    assert_eq!(
        h.lines(),
        [
            "/home/u/caf\u{FFFD}.txt can't be attached because its path isn't valid UTF-8, so it wasn't uploaded",
            "/home/u/caf\u{FFFD}/menu.txt can't be attached because its path isn't valid UTF-8, so it wasn't uploaded",
        ]
    );
}

/// A paste can outlast a tab switch. An invalid path fails before it even enters the queue, but the
/// refusal must still reach the user once, in a notice rather than the hidden tab's strip (R-EDBS2).
#[gpui::test]
fn an_invalid_path_pasted_before_a_tab_switch_reports_in_a_notice(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (tab, _stream) = h.add("s1", Some("t1"));
    let handle = h.cx.update(|_, cx| tab.read(cx).focus_handle().clone());
    h.cx.update(|window, cx| {
        let chosen = focus::Mark::take(cx);
        focus::choose_terminal(&handle, &chosen, window, cx);
    });
    settle(h.cx);
    assert!(h.cx.update(|window, _| handle.is_focused(window)));
    let path = PathBuf::from(OsStr::from_bytes(b"/home/u/caf\xe9.txt"));
    h.cx.simulate_foreign_clipboard(ClipboardItem {
        entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(
            vec![path].into(),
        ))],
    });
    h.cx.dispatch_action(actions::Paste);
    settle(h.cx);

    // Keep the tab alive with its pending read, but leave it out of subsequent frames.
    h.focus_terminal();
    h.cx.update(|_, cx| tab.update(cx, |tab, cx| tab.tab_hidden(cx)));
    h.remove_added();
    assert!(h.cx.update(|_, cx| !tab.read(cx).attachments().read(cx).shown));
    assert!(h.cx.update(|_, cx| notices::posted(cx)).is_empty());
    assert_eq!(
        h.cx.answer_clipboard_reads(),
        1,
        "the paste was still waiting"
    );
    settle(h.cx);

    let notices = h.cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(notices.as_slice(), [Notice::UploadFailed(_)]),
        "{notices:?}"
    );
    assert_eq!(
        notices[0].text().as_ref(),
        "/home/u/caf\u{FFFD}.txt can't be attached to Fix the widget because its path isn't valid UTF-8, \
         so it wasn't uploaded"
    );
    assert!(lines_of(h.cx, &tab).is_empty());
    assert!(h.uploads().is_empty());
}

/// R-EDBS2: the line that says where a file landed can be the only record of its path, so an offer that uploads nothing
/// must not take it away. Specified: with such a line showing, a drop refused while the terminal is disconnected leaves
/// it, also once the terminal is live and the refusal goes; so do a drop of only a file whose name isn't valid UTF-8 and
/// one of only a folder, each adding its own refusal below, and so does a file whose upload fails, also while it runs.
/// A second refused drop replaces the first one's refusal, and the same name dropped again replaces its own, so repeats
/// don't pile up. Two failures of one name in one drop are two files, and each keeps its line.
#[gpui::test]
fn an_offer_that_uploads_nothing_keeps_the_earlier_lines(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let landed = h.landed();
    h.drop_link();
    for _ in 0..2 {
        h.drop_files(MAIN_PANE, vec![real_file()]);
        assert_eq!(h.lines(), [landed, DETACHED_TEXT]);
    }
    h.attach();
    assert_eq!(h.lines(), [landed], "only the refusal goes");

    let bad_name = PathBuf::from(OsStr::from_bytes(b"/home/u/caf\xe9.txt"));
    h.drop_files(MAIN_PANE, vec![bad_name.clone()]);
    let not_utf8 = "/home/u/caf\u{FFFD}.txt can't be attached because its path isn't valid UTF-8, so it wasn't uploaded";
    assert_eq!(h.lines(), [landed, not_utf8]);
    h.drop_files(MAIN_PANE, vec![PathBuf::from(env!("CARGO_MANIFEST_DIR"))]);
    let folder = "farhelm-gui is a folder — only files can be attached, so it wasn't uploaded";
    assert_eq!(h.lines(), [landed, not_utf8, folder]);
    h.drop_files(MAIN_PANE, vec![bad_name]);
    assert_eq!(h.lines(), [landed, folder, not_utf8]);
    h.drop_files(MAIN_PANE, vec![PathBuf::from(env!("CARGO_MANIFEST_DIR"))]);
    assert_eq!(h.lines(), [landed, not_utf8, folder]);
    assert!(h.uploads().is_empty());

    h.drop_files(MAIN_PANE, vec![real_file()]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    assert_eq!(
        h.lines(),
        ["Attaching Cargo.toml…", landed, not_utf8, folder]
    );
    h.answer(answer, Err(TransferError::File("Permission denied".into())));
    let unread = "Attaching Cargo.toml failed: the file could not be read: Permission denied — not uploaded, and no path \
                  was inserted";
    assert_eq!(h.lines(), [landed, not_utf8, folder, unread]);
    h.drop_files(MAIN_PANE, vec![real_file(); 2]);
    for _ in 0..2 {
        let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
        h.answer(answer, Err(TransferError::File("Permission denied".into())));
    }
    assert_eq!(h.lines(), [landed, not_utf8, folder, unread, unread]);
}

/// Once an offer uploads something, the failures it found are out of date and go, but not what was said
/// since, which the user may not have seen. Specified: a folder and then a file are dropped while another upload runs.
/// The running upload fails and the folder is refused, each adding its line below the one that stood before the drop.
/// Once the file has uploaded, that earlier line goes and the other two stay.
#[gpui::test]
fn an_offer_replaces_the_lines_it_found_once_it_uploads_something(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let running = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.drop_files(
        MAIN_PANE,
        vec![PathBuf::from(OsStr::from_bytes(b"/home/u/caf\xe9.txt"))],
    );
    let before = "/home/u/caf\u{FFFD}.txt can't be attached because its path isn't valid UTF-8, so it wasn't uploaded";
    let second = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    h.drop_files(
        MAIN_PANE,
        vec![PathBuf::from(env!("CARGO_MANIFEST_DIR")), second.clone()],
    );
    assert_eq!(
        h.lines(),
        ["Attaching 3 files…", before],
        "the premise: the drop waits behind the running upload"
    );
    h.answer(
        running,
        Err(TransferError::NotSent("connection refused".into())),
    );
    let answer = h.upload(UploadSource::File(second), "lib.rs");
    let failed = "Attaching Cargo.toml failed: the request did not reach the helm: connection refused — not uploaded, \
                  and no path was inserted";
    let folder = "farhelm-gui is a folder — only files can be attached, so it wasn't uploaded";
    assert_eq!(h.lines(), ["Attaching lib.rs…", before, failed, folder]);
    h.answer(answer, Ok("/state/attachments/s1/lib.rs".into()));
    assert_eq!(h.sent(), [(typed("/state/attachments/s1/lib.rs "), true)]);
    assert_eq!(h.lines(), [failed, folder]);
}

// ---- Not live ----------------------------------------------------------------------------------------------------------

/// R-EDBS2: an attachment must never disappear silently, and a terminal that is not live has nowhere to type a path.
/// The refusal is about the connection, so it must not outlive it, or it would sit on a working terminal. Specified: a
/// file pasted while the stream reconnects uploads nothing and shows the not-connected refusal in the strip; text pasted
/// then goes nowhere; once the terminal is live again the refusal goes. After the next lost link a dropped file is
/// refused the same way, and goes the same way. Replaces the paste and drop halves of the old spec's "a payload dropped
/// on a detached terminal is refused instead of uploaded", "the not-connected refusal clears when the terminal
/// reconnects", and the pane half of "a file dropped where no live terminal takes it is refused, never opened by the
/// page".
#[gpui::test]
fn a_paste_or_drop_into_a_terminal_that_is_not_live_is_refused_until_it_is_live(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.drop_link();
    h.paste(vec![file(real_file().to_str().unwrap()), text("/home/u/a")]);
    assert!(h.uploads().is_empty(), "nothing is uploaded for a paste");
    assert_eq!(h.lines(), [DETACHED_TEXT]);
    h.paste(vec![text("typed")]);
    assert_eq!(h.sent(), [], "nothing is typed while not live");
    h.attach();
    assert_eq!(
        h.lines(),
        Vec::<String>::new(),
        "live again, the paste's refusal goes"
    );

    h.drop_link();
    h.drop_files(MAIN_PANE, vec![real_file()]);
    assert!(h.uploads().is_empty(), "nothing is uploaded for a drop");
    assert_eq!(h.lines(), [DETACHED_TEXT], "the drop's own refusal");
    h.attach();
    assert_eq!(
        h.lines(),
        Vec::<String>::new(),
        "live again, the drop's refusal goes"
    );
}

/// Going live takes away the refusal only: a failure beside it is about a file, not the connection, and must stay.
/// Specified: an upload started while live, then a paste refused after the link drops, then the running upload failing,
/// leave the refusal and the failure; once the terminal is live again only the failure remains.
#[gpui::test]
fn going_live_takes_away_the_refusal_and_keeps_a_failure(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let running = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.drop_link();
    h.paste(vec![file(real_file().to_str().unwrap())]);
    h.answer(
        running,
        Err(TransferError::Refused {
            status: 404,
            message: "no such session".into(),
        }),
    );
    let failed =
        "Attaching Cargo.toml failed: no such session — not uploaded, and no path was inserted";
    assert_eq!(h.lines(), [DETACHED_TEXT, failed], "the premise: both show");
    h.attach();
    assert_eq!(h.lines(), [failed]);
}

/// An ended session keeps its last screen on a live stream (R-7BF1B), and the supervisor discards what is typed there
/// without a word, so a file taken there would upload and its path go nowhere (R-EDBS2). Specified: once the program has
/// exited, a dropped file and text pasted via file upload (R-ZQQ17) each upload nothing and type nothing, and the strip
/// says that the program has ended, not that the terminal is disconnected. A terminal attached again to a running
/// program takes the refusal away.
#[gpui::test]
fn a_terminal_whose_program_has_ended_refuses_files(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.agent_status(SessionStatus::Running);
    h.end_program();
    h.drop_files(MAIN_PANE, vec![real_file()]);
    assert_eq!(h.lines(), [ENDED_TEXT], "the dropped file");
    h.reattach();
    assert_eq!(h.lines(), Vec::<String>::new());

    h.end_program();
    h.paste_via_upload(vec![text("notes")]);
    assert_eq!(h.lines(), [ENDED_TEXT], "the pasted text");
    assert!(h.uploads().is_empty(), "nothing is uploaded");
    assert_eq!(h.sent(), []);
}

/// The same loss for a file whose upload finishes just after the program exits: it is published, and only the strip can
/// say where (R-EDBS2, R-FSQB0). Specified: the program exits while a file uploads, and when the upload completes
/// nothing is typed and the line names the path and says why it wasn't inserted.
#[gpui::test]
fn a_program_that_ends_during_an_upload_leaves_the_path_shown(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.end_program();
    h.answer(answer, Ok("/state/Cargo.toml".into()));
    assert_eq!(h.sent(), []);
    assert_eq!(
        h.lines(),
        [
            "Cargo.toml uploaded to /state/Cargo.toml — the terminal's program had ended, so the path wasn't inserted"
        ]
    );
}

/// R-FSQB0, R-4MQ7F: the user pastes a screenshot, and while it uploads the agent asks for permission. A path that lands
/// in the question might read as an answer the user never gave. Specified: when an upload finishes while the session row
/// says the agent is waiting, nothing is typed and the line shows the path and why, for a pasted file and for text
/// pasted via file upload (R-E2PP7), also when another session has been selected meanwhile; it isn't typed later either,
/// once the agent is running again. Running, idle and unknown agents get the path as before, and so does a running one
/// that marked itself blocked, since that mark isn't a status (R-3N5WK).
#[gpui::test]
fn an_upload_shows_its_path_instead_of_typing_it_to_a_waiting_agent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.agent_status(SessionStatus::Running);
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.agent_status(SessionStatus::Waiting);
    h.answer(answer, Ok("/state/Cargo.toml".into()));
    let shown = |name: &str| {
        format!(
            "{name} uploaded to /state/{name} — the agent was waiting for an answer, so the path wasn't inserted"
        )
    };
    assert_eq!(h.lines(), [shown("Cargo.toml")]);

    h.paste_via_upload(vec![text("notes")]);
    let answer = h.upload(UploadSource::Bytes(b"notes".to_vec()), "pasted-1.txt");
    h.answer(answer, Ok("/state/pasted-1.txt".into()));
    assert_eq!(h.lines(), [shown("Cargo.toml"), shown("pasted-1.txt")]);

    h.paste(vec![file(real_file().to_str().unwrap())]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.cx.update(|_, cx| local_state::select("s2", cx));
    h.answer(answer, Ok("/state/Cargo.toml".into()));
    let standing = [
        shown("Cargo.toml"),
        shown("pasted-1.txt"),
        shown("Cargo.toml"),
    ];
    assert_eq!(h.lines(), standing, "with another selected");
    h.cx.update(|_, cx| local_state::select("s1", cx));
    h.agent_status(SessionStatus::Running);
    assert_eq!(h.sent(), [], "nothing is typed later either");

    for (status, blocked) in [
        (SessionStatus::Running, false),
        (SessionStatus::Idle, false),
        (SessionStatus::Unknown, false),
        (SessionStatus::Running, true),
    ] {
        h.agent_row(status.clone(), blocked);
        h.paste(vec![file(real_file().to_str().unwrap())]);
        let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
        h.answer(answer, Ok("/state/Cargo.toml".into()));
        assert_eq!(
            h.sent(),
            [(typed("/state/Cargo.toml "), true)],
            "{status:?}, blocked: {blocked}"
        );
        assert_eq!(
            h.lines(),
            standing,
            "typing a new path leaves every shown path"
        );
    }
}

/// The question is in the agent's terminal, so a shell beside it has none to answer. Specified: while the agent waits, a
/// file dropped on a shell tab of its session has its path typed there.
#[gpui::test]
fn a_shell_tab_of_a_waiting_agent_still_gets_the_path(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.agent_status(SessionStatus::Waiting);
    let (tab, stream) = h.add("s1", Some("tab-1"));
    h.drop_files(EXTRA_PANE, vec![real_file()]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.answer(answer, Ok("/state/Cargo.toml".into()));
    assert_eq!(sent_on(&stream), [(typed("/state/Cargo.toml "), true)]);
    assert_eq!(lines_of(h.cx, &tab), Vec::<String>::new());
    assert_eq!(h.sent(), []);
}

/// An inert terminal (a status card stands over it) takes nothing, and its veil covers the pane, so a drop lands on the
/// veil. Specified: a file dropped there is refused in the strip and uploads nothing, rather than vanishing; once the
/// veil lifts from the live terminal, the refusal goes. Focus moves off the terminal first, as the session view moves it
/// when it puts the card up: focus resting on an inert terminal, which takes nothing, is what the focus invariant the
/// harness checks after every step refuses.
#[gpui::test]
fn a_drop_on_an_inert_terminal_is_refused_until_the_veil_lifts(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let elsewhere = h.elsewhere.clone();
    h.cx.update(|window, cx| {
        let chosen = focus::Mark::take(cx);
        focus::focus_control(&elsewhere, &chosen, window, cx);
    });
    let owner = h.owner.clone();
    owner.update(h.cx, |owner, cx| owner.set_inert(true, cx));
    settle(h.cx);
    h.drop_files(MAIN_PANE, vec![real_file()]);
    assert!(h.uploads().is_empty());
    assert_eq!(h.lines(), [INERT_TEXT]);
    owner.update(h.cx, |owner, cx| owner.set_inert(false, cx));
    settle(h.cx);
    assert_eq!(h.lines(), Vec::<String>::new());
}

/// While its stream comes back, a terminal shows the reconnect card over its grid, and the card occludes the pointer,
/// so a drop on it never reaches the pane's own drop target under it; without a target of its own the file would be
/// lost without a word (R-EDBS2: an attachment must never disappear silently). Specified: with the card drawn (the
/// premise, checked), a file dropped on the card itself uploads nothing and the strip shows the not-connected refusal.
#[gpui::test]
fn a_drop_on_the_reconnect_card_is_refused(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.drop_link();
    redraw(h.cx);
    assert!(
        h.cx.debug_bounds(RECONNECT_CARD_ID).is_some(),
        "the premise: the reconnect card is drawn over the terminal"
    );
    h.drop_files(RECONNECT_CARD_ID, vec![real_file()]);
    assert!(h.uploads().is_empty(), "nothing is uploaded for it");
    assert_eq!(h.lines(), [DETACHED_TEXT]);
}

// ---- Drops -----------------------------------------------------------------------------------------------------------

/// A drop is the other way to attach, and several files must reach the program as several words, in the order dropped,
/// or a shell sees one impossible path. Specified: two files dropped on the terminal upload one at a time under their
/// own names, and each path is typed as its own paste with its trailing space, first then second. Replaces the old
/// spec's "a file dropped on the agent terminal uploads and inserts its host path at the cursor" and "two dropped files
/// insert both paths, each its own word", and grid-attach's "a drop on a grid terminal uploads the file and pastes its
/// path without navigating".
#[gpui::test]
fn two_dropped_files_are_typed_as_two_words_in_order(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let second = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    h.drop_files(MAIN_PANE, vec![real_file(), second.clone()]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.answer(answer, Ok("/state/a/Cargo.toml".into()));
    let answer = h.upload(UploadSource::File(second), "lib.rs");
    h.answer(answer, Ok("/state/a/lib.rs".into()));
    assert_eq!(
        h.sent(),
        [
            (typed("/state/a/Cargo.toml "), true),
            (typed("/state/a/lib.rs "), true)
        ]
    );
}

/// R-ZT4FW sends a drop to the terminal it lands on, a tab's included; the agent terminal beside it must not get the
/// path. Specified: a file dropped on a tab's pane, with the agent terminal drawn beside it, is uploaded once and its
/// path typed into the tab's stream only; a directory dropped there is refused in the tab's strip, the agent
/// terminal's staying empty. Replaces the old spec's "a file dropped on a tab inserts its path in that tab, leaving the
/// agent terminal untouched" and "an attachment failure stays in the terminal that received it".
#[gpui::test]
fn a_drop_on_a_tab_reaches_only_that_tab(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (tab, tab_stream) = h.add("s1", Some("t1"));
    h.drop_files(EXTRA_PANE, vec![real_file()]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.answer(answer, Ok("/state/t/Cargo.toml".into()));
    assert_eq!(
        sent_on(&tab_stream),
        [(typed("/state/t/Cargo.toml "), true)]
    );
    assert_eq!(h.sent(), [], "the agent terminal beside it gets nothing");
    h.drop_files(EXTRA_PANE, vec![PathBuf::from(env!("CARGO_MANIFEST_DIR"))]);
    assert_eq!(
        lines_of(h.cx, &tab),
        ["farhelm-gui is a folder — only files can be attached, so it wasn't uploaded"]
    );
    let main = h.owner.clone();
    assert_eq!(lines_of(h.cx, &main), Vec::<String>::new());
}

/// R-9A5T9 rejects dropped directories visibly in v1. Specified: a dropped directory uploads nothing, types nothing,
/// and its line names it. Replaces the drop half of the old spec's "a dropped directory is rejected visibly, uploading
/// nothing and pasting nothing".
#[gpui::test]
fn a_dropped_directory_is_refused_visibly(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.drop_files(MAIN_PANE, vec![PathBuf::from(env!("CARGO_MANIFEST_DIR"))]);
    assert!(h.uploads().is_empty());
    assert_eq!(h.sent(), []);
    assert_eq!(
        h.lines(),
        ["farhelm-gui is a folder — only files can be attached, so it wasn't uploaded"]
    );
}

// ---- The strip -------------------------------------------------------------------------------------------------------

const FIRST_COPY: &str = "terminal-attachment-copy-0";

/// A path with invisible characters must be readable on screen and usable verbatim elsewhere. Copy counts once
/// so a pending file read can't overwrite it. Neither button should take the keyboard from the current control.
#[gpui::test]
fn copy_takes_the_raw_path_and_leaves_focus_alone(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let path = "/state/a \u{202e}b";
    h.agent_status(SessionStatus::Waiting);
    h.drop_files(MAIN_PANE, vec![real_file()]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.answer(answer, Ok(path.into()));
    let lines = h.lines();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("/state/a <U+202E>b"));
    assert_eq!(
        test_support::label(h.cx, FIRST_COPY).as_deref(),
        Some("Copy /state/a <U+202E>b")
    );
    let announced: Vec<_> = test_support::frame(h.cx)
        .into_iter()
        .filter_map(|node| test_support::announced(h.cx, node.element_id.as_deref()?))
        .collect();
    assert_eq!(announced, [(lines[0].clone(), Live::Polite)]);
    assert!(test_support::terminal_focused(h.cx));
    let before = h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
    test_support::click(h.cx, FIRST_COPY);
    assert_eq!(
        h.cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(path)
    );
    assert_eq!(
        h.cx.update(|_, cx| crate::components::clipboard_writes(cx)),
        before + 1
    );
    assert!(test_support::terminal_focused(h.cx));
    assert_eq!(h.lines(), lines);
    h.focus_elsewhere();
    assert!(test_support::focused(h.cx, &h.elsewhere));
    assert_eq!(
        hover_help(h.cx, DISMISS_ID).as_deref(),
        Some("Dismiss all upload messages")
    );
    test_support::click(h.cx, DISMISS_ID);
    assert!(test_support::focused(h.cx, &h.elsewhere));
    assert!(h.lines().is_empty());
    assert!(h.sent().is_empty());
}

/// A host reply can arrive between a frame and the click on that frame. Dismiss clears the old message and
/// leaves the new path, which the user has not had a chance to copy.
#[gpui::test]
fn dismiss_spares_a_path_that_has_not_been_drawn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let first = h.landed();
    test_support::show_next_frame(h.cx);
    let at = test_support::center(h.cx, DISMISS_ID);
    let owner = h.owner.clone();
    h.cx.update(|window, cx| {
        let queue = owner.read(cx).attachments().clone();
        queue.update(cx, |attachments, cx| {
            attachments.not_typed(
                &Uploaded {
                    history: None,
                    name: HostText::from_host("second"),
                    path: "/state/second".into(),
                    voice: None,
                },
                LANDED_NOT_TYPED,
                cx,
            );
        });
        assert_eq!(queue.read(cx).lines_shown().len(), 2);
        let drawn = window
            .driver_nodes()
            .iter()
            .find(|node| node.element_id.as_deref() == Some(STRIP_ID))
            .and_then(test_support::spoken);
        assert_eq!(drawn, Some(first), "only the first path has been drawn");
        test_support::click_before_redraw(at, window, cx);
    });
    settle(h.cx);
    let left = h.lines();
    assert_eq!(left.len(), 1);
    assert!(left[0].contains("/state/second"));
}

/// A new failure scrolls a path out of sight. Tab must bring its button back, while Dismiss stays put and lets
/// the reader page through the messages. Scrolling away leaves Copy focused, so the first activation must
/// reveal it without overwriting the clipboard or cancelling a pending copy. Dismiss leaves the upload running.
#[test]
fn tab_reveals_copy_and_dismiss_leaves_the_upload_running() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        test_support::follow(h.cx, &Rc::new(Cell::new(focus::TabReach::EveryControl)));
        h.landed();
        h.drop_files(MAIN_PANE, vec![real_file()]);
        let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
        h.refuse_names(30);
        assert_eq!(h.lines().len(), 32);
        let (end, hidden) = h.strip_scroll();
        assert!(hidden > px(0.) && end == -hidden);
        let strip = test_support::bounds(h.cx, STRIP_ID);
        assert!(test_support::bounds(h.cx, FIRST_COPY).bottom() < strip.top());
        h.focus_elsewhere();
        keys(h.cx, "shift-tab");
        assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(DISMISS_ID));
        let dismiss = test_support::bounds(h.cx, DISMISS_ID);
        keys(h.cx, "pageup");
        assert!(h.strip_scroll().0 > end);
        assert_eq!(test_support::bounds(h.cx, DISMISS_ID), dismiss);
        keys(h.cx, "end shift-tab");
        assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(FIRST_COPY));
        let copy = test_support::bounds(h.cx, FIRST_COPY);
        assert_eq!(strip.intersect(&copy), copy);
        h.cx.write_to_clipboard(ClipboardItem::new_string("keep".into()));
        let before = h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
        for key in ["enter", "space"] {
            keys(h.cx, "end");
            assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(FIRST_COPY));
            assert!(test_support::bounds(h.cx, FIRST_COPY).bottom() < strip.top());
            keys(h.cx, key);
            assert_eq!(
                h.cx.read_from_clipboard()
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("keep")
            );
            assert_eq!(
                h.cx.update(|_, cx| crate::components::clipboard_writes(cx)),
                before
            );
            assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(FIRST_COPY));
            let revealed = test_support::bounds(h.cx, FIRST_COPY);
            assert_eq!(strip.intersect(&revealed), revealed);
        }
        keys(h.cx, "enter");
        assert_eq!(
            h.cx.update(|_, cx| crate::components::clipboard_writes(cx)),
            before + 1
        );
        assert_eq!(
            h.cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("/state/Cargo.toml")
        );
        keys(h.cx, "tab");
        assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(DISMISS_ID));
        keys(h.cx, "enter");
        assert_eq!(h.lines(), ["Attaching Cargo.toml…"]);
        assert!(!test_support::drawn(h.cx, DISMISS_ID));
        assert!(test_support::terminal_focused(h.cx));
        assert!(!answer.abandoned());
        h.answer(answer, Ok("/state/second".into()));
        assert_eq!(h.sent(), [(typed("/state/second "), true)]);
        assert!(h.lines().is_empty());
    });
}

/// A strip that took room from the grid would resize the program twice per upload, reflowing its scrollback and
/// redrawing a full-screen agent. Specified: while the strip shows, the grid is drawn at exactly its size and place
/// before, and no resize reaches the stream. Replaces the old spec's "the attachment indicator never resizes the
/// terminal".
#[gpui::test]
fn the_strip_never_resizes_the_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    redraw(h.cx);
    let before = h.grid_bounds();
    h.stream.borrow_mut().as_mut().unwrap().received();
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let _held = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    redraw(h.cx);
    assert_eq!(
        h.lines(),
        ["Attaching Cargo.toml…"],
        "the premise: the strip shows"
    );
    assert_eq!(h.grid_bounds(), before);
    let resized = h
        .stream
        .borrow_mut()
        .as_mut()
        .unwrap()
        .received()
        .into_iter()
        .any(|request| matches!(request, FakeTerminalRequest::Resize { .. }));
    assert!(!resized, "no resize went out");
}

/// Why this matters: the strip scrolls, and a line on it can be the only record of where a file landed, so a user
/// without a pointer has to be able to read every one (R-QGTVP, R-W4PPP, R-A06TZ). The terminal under it keeps Tab for
/// its program (R-Y35VV), so the way there is from the controls after the terminal.
///
/// Specified: with 30 lines, Shift+Tab past Dismiss focuses the strip, a status named by every
/// line; Home shows its first line, End its last, and neither reaches the program. Tab goes back to the button. With the
/// terminal focused, Tab is sent to the program and focus stays. While the terminal is inert the strip is a status that
/// tracks no focus.
#[gpui::test]
fn the_strip_is_read_with_the_keyboard_from_outside_the_terminal(cx: &mut TestAppContext) {
    const LINES: usize = 30;
    let mut h = harness(cx);
    h.refuse_names(LINES);
    test_support::follow(h.cx, &Rc::new(Cell::new(focus::TabReach::EveryControl)));
    h.focus_elsewhere();
    keys(h.cx, "shift-tab shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(STRIP_ID),
        "Shift+Tab from beside the terminal reached the strip"
    );
    let strip = h.strip_node();
    assert_eq!(strip.role, Some(gpui::Role::Status));
    let label = strip.label.expect("the strip is named");
    for line in h.lines() {
        assert!(label.contains(&line), "{line:?} is not in {label:?}");
    }
    keys(h.cx, "home");
    let (top, hidden) = h.strip_scroll();
    assert!(
        top == px(0.) && hidden > px(0.),
        "Home showed the first line ({top:?} of {hidden:?})"
    );
    keys(h.cx, "end");
    let (end, hidden) = h.strip_scroll();
    assert_eq!(end, -hidden, "End showed the last line");
    assert!(h.sent().is_empty(), "the keys were the strip's");
    keys(h.cx, "tab tab");
    assert!(
        test_support::focused(h.cx, &h.elsewhere),
        "Tab from the strip returned to the button"
    );

    h.focus_terminal();
    keys(h.cx, "tab");
    assert!(test_support::terminal_focused(h.cx));
    assert_eq!(h.sent().len(), 1, "Tab in the terminal is the program's");

    h.agent_status(SessionStatus::Waiting);
    h.drop_files(STRIP_ID, vec![real_file()]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.answer(answer, Ok("/state/first".into()));
    let shown = h.lines();
    assert_eq!(shown.len(), 1);
    assert!(shown[0].contains("uploaded to /state/first"));
    assert!(h.sent().is_empty(), "the waiting agent got no input");
    assert!(test_support::drawn(h.cx, "terminal-attachment-copy-30"));
    assert!(test_support::drawn(h.cx, DISMISS_ID));
    let owner = h.owner.clone();
    h.cx.update(|_, cx| owner.update(cx, |owner, cx| owner.set_inert(true, cx)));
    settle(h.cx);
    let inert = h.strip_node();
    assert_eq!(inert.role, Some(gpui::Role::Status));
    assert_eq!(h.lines(), shown, "the same path stays under the veil");
    assert_eq!(inert.focus, None, "the inert strip is no Tab stop");
    assert!(!test_support::drawn(h.cx, "terminal-attachment-copy-30"));
    assert!(!test_support::drawn(h.cx, DISMISS_ID));
}

/// Why this matters: the strip lies over the terminal, and a click there that took the keyboard would leave the user
/// typing at a message instead of the program (R-PQ114). Specified: a click on the strip, with the primary or the
/// secondary button, leaves the terminal focused; with focus elsewhere it focuses the terminal, as a click beside the
/// strip does.
#[gpui::test]
fn a_press_on_the_strip_is_one_on_the_terminal_for_focus(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.refuse_names(30);
    let on_strip = test_support::center(h.cx, STRIP_ID);
    for from_elsewhere in [false, true] {
        for button in [gpui::MouseButton::Left, gpui::MouseButton::Right] {
            if from_elsewhere {
                h.focus_elsewhere();
            }
            assert_eq!(
                test_support::terminal_focused(h.cx),
                !from_elsewhere,
                "the premise"
            );
            h.cx.simulate_mouse_down(on_strip, button, gpui::Modifiers::none());
            h.cx.simulate_mouse_up(on_strip, button, gpui::Modifiers::none());
            settle(h.cx);
            assert!(
                test_support::terminal_focused(h.cx),
                "after a {button:?} click, from elsewhere: {from_elsewhere}"
            );
        }
    }
}

/// Why this matters: a dictated recording uploads through the same queue as files, but its own bar reports it. A strip
/// drawn for it would be an empty box over the terminal that takes the clicks meant for the program (R-QGTVP).
/// Specified: while only a recording uploads no strip is drawn, and the place where the last one was drawn belongs to
/// the terminal again. A file upload before it is what gives the strip a place to be remembered at.
#[gpui::test]
fn a_recordings_upload_draws_no_strip_over_the_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let covered = |h: &mut Harness<'_>, at| {
        h.cx.update(|_, cx| h.owner.read(cx).attachments().read(cx).covers(at))
    };
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let on_strip = test_support::center(h.cx, STRIP_ID);
    assert!(covered(&mut h, on_strip), "the premise: a strip lies there");
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.answer(answer, Ok("/state/Cargo.toml".into()));
    h.sent();

    let _uploading = h.record();
    let words = test_support::label(h.cx, "voice-kept-status").unwrap();
    assert!(words.starts_with("Uploading the recording…"), "{words}");
    let drawn = test_support::frame(h.cx)
        .into_iter()
        .any(|node| node.element_id.as_deref() == Some(STRIP_ID));
    assert!(!drawn, "the bar alone reports a recording");
    assert!(!covered(&mut h, on_strip));
}

/// Why this matters: what the strip says can go while the user is reading it, and keyboard focus left on nothing would
/// swallow the next keys (R-S0XCJ). Specified: with focus on a strip that holds only the not-connected refusal, the
/// reconnect that takes the refusal away puts focus in the terminal.
#[gpui::test]
fn focus_goes_to_the_terminal_when_the_strip_it_was_on_goes(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.drop_link();
    h.drop_files(MAIN_PANE, vec![real_file()]);
    assert_eq!(h.lines(), [DETACHED_TEXT], "the premise");
    h.focus_elsewhere();
    // Pass Dismiss and the reconnect card's button on platforms where Tab reaches them.
    for _ in 0..3 {
        keys(h.cx, "shift-tab");
        if test_support::focused_id(h.cx).as_deref() == Some(STRIP_ID) {
            break;
        }
    }
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(STRIP_ID),
        "the premise: the strip has focus"
    );
    h.attach();
    redraw(h.cx);
    assert_eq!(h.lines(), Vec::<String>::new(), "the premise: it went");
    assert!(test_support::terminal_focused(h.cx));
}

/// The busy line must describe what is still running, not what started last, or it names a file that already landed.
/// Specified: two pasted files read "Attaching 2 files…" while the first runs and the second waits, then the second's
/// own name once the first is done, and nothing once both are. Replaces the old spec's "the indicator names the upload
/// still running, not the one that just finished" and the busy half of "typing stays live during an upload".
#[gpui::test]
fn the_strip_names_what_is_running_and_counts_what_waits(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let second = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    h.paste(vec![ClipboardEntry::ExternalPaths(ExternalPaths(
        vec![real_file(), second.clone()].into(),
    ))]);
    assert_eq!(h.lines(), ["Attaching 2 files…"]);
    let answer = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    h.answer(answer, Ok("/state/Cargo.toml".into()));
    assert_eq!(h.lines(), ["Attaching lib.rs…"]);
    let answer = h.upload(UploadSource::File(second), "lib.rs");
    h.answer(answer, Ok("/state/lib.rs".into()));
    assert_eq!(h.lines(), Vec::<String>::new());
}

// ---- A terminal going away -------------------------------------------------------------------------------------------

/// R-EDBS2: an attachment must never disappear silently, and a closed tab takes its terminal with it. Specified: a tab
/// closed while one dropped file uploads and another waits abandons the running request, and the session's agent
/// terminal then shows a line for each: the running one's outcome cannot be told, the waiting one was never sent.
/// Replaces the old spec's "uploads cut off by a reconnect are reported by the remounted terminal" (here a terminal
/// goes away whole; a stream's reconnect keeps its uploads, as
/// `typing_goes_on_during_an_upload_and_the_path_lands_after_it` shows).
#[gpui::test]
fn a_closed_tab_reports_its_cut_off_uploads_in_the_agent_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut row = test_support::session_entry("s1");
    row.value["tabs"] = serde_json::json!([{"id":"t1"}]);
    h.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: test_support::meta(&["s1", "s2"]),
        upsert: vec![row.clone()],
        remove: vec![],
    });
    settle(h.cx);
    let (tab, _stream) = h.add("s1", Some("t1"));
    let second = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    h.drop_files(EXTRA_PANE, vec![real_file(), second]);
    let running = h.upload(UploadSource::File(real_file()), "Cargo.toml");
    drop(tab);
    h.remove_added();
    assert!(
        !running.abandoned(),
        "dropping the view alone is no proof of closure"
    );
    row.value["tabs"] = serde_json::json!([]);
    h.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: test_support::meta(&["s1", "s2"]),
        upsert: vec![row],
        remove: vec![],
    });
    settle(h.cx);
    assert!(
        running.abandoned(),
        "the request was abandoned when the tab was removed"
    );
    assert!(h.cx.update(|_, cx| notices::posted(cx)).is_empty());
    assert_eq!(
        h.lines(),
        [
            "Attaching Cargo.toml was interrupted — couldn't confirm whether it uploaded, and no path was inserted",
            "Attaching lib.rs was interrupted before it was sent, so nothing was uploaded",
        ]
    );
}

/// A chat never inserts a path. If the stream goes away after dispatch, its replacement must
/// explain the missing draft attachment even though the host may have received the file.
#[gpui::test]
fn an_interrupted_chat_upload_names_the_draft_on_return(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let target = UploadTarget {
        session: "s2".into(),
        tab: None,
    };
    let queue = h.cx.update(|_, cx| {
        assert!(local_state::select("s2", cx));
        let queue = Attachments::for_target(
            &h.session,
            target.clone(),
            StreamKind::DirectAgent,
            false,
            cx,
        );
        queue.update(cx, |queue, cx| {
            queue.attach(vec![Offered::File(real_file())], cx)
        });
        queue
    });
    settle(h.cx);
    let running = h.upload_in("s2", UploadSource::File(real_file()), "Cargo.toml");
    assert!(!running.abandoned());

    let lines = h.cx.update(|_, cx| {
        queue.update(cx, |queue, cx| queue.hand_over(cx));
        let next = Attachments::for_target(&h.session, target, StreamKind::DirectAgent, false, cx);
        next.update(cx, |queue, cx| {
            queue.take_carried(true, cx);
            queue.lines_shown()
        })
    });
    settle(h.cx);
    assert!(running.abandoned());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(
        lines[0].as_ref(),
        "Attaching Cargo.toml was interrupted — couldn't confirm whether it uploaded, and nothing was added to the draft"
    );
}

/// A failure already shown stays on the strip across a switch. A later one, while the session
/// has no terminal, belongs to the notice center alone. Neither file gets uploaded again.
#[gpui::test]
fn a_shown_failure_and_a_background_upload_outlive_their_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.update(|_, cx| local_state::select("s2", cx));
    let (owner, _stream) = h.add("s2", None);
    let second = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    h.drop_files(EXTRA_PANE, vec![real_file(), second.clone()]);
    let answer = h.upload_in("s2", UploadSource::File(real_file()), "Cargo.toml");
    h.answer(
        answer,
        Err(TransferError::Refused {
            status: 500,
            message: "no space left on device".into(),
        }),
    );
    let running = h.upload_in("s2", UploadSource::File(second), "lib.rs");
    let failed = "Attaching Cargo.toml failed: no space left on device — couldn't confirm whether it uploaded, and no path was inserted";
    assert!(
        lines_of(h.cx, &owner).iter().any(|line| line == failed),
        "the premise: the first failure was already on the strip"
    );
    h.cx.update(|_, cx| local_state::select("s1", cx));
    drop(owner);
    h.remove_added();
    assert!(!running.abandoned());
    assert!(h.cx.update(|_, cx| notices::posted(cx)).is_empty());
    h.answer(
        running,
        Err(TransferError::Refused {
            status: 500,
            message: "disk full".into(),
        }),
    );
    let notices = h.cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(notices.as_slice(), [Notice::UploadFailed(_)]),
        "{notices:?}"
    );
    let text = notices[0].text();
    for part in [
        "lib.rs",
        "Fix the widget",
        "disk full",
        "couldn't confirm whether it uploaded",
    ] {
        assert!(text.contains(part), "{text}");
    }

    h.cx.update(|_, cx| local_state::select("s2", cx));
    let (owner, _stream) = h.add("s2", None);
    assert_eq!(lines_of(h.cx, &owner), [failed]);
    assert_eq!(h.cx.update(|_, cx| notices::posted(cx)), notices);
    assert!(h.uploads_in("s2").is_empty(), "nothing is uploaded again");
    let main = h.owner.clone();
    assert_eq!(
        lines_of(h.cx, &main),
        Vec::<String>::new(),
        "another session's terminal shows nothing of it"
    );
}

/// Files offered before a title arrives can share a batch with later files. On departure, use the first nonempty
/// captured title in each outcome group. Interleaved uploads with repeated names must still be accounted for
/// in order, including names past the old cutoff and a group for which no title ever arrived.
#[gpui::test]
fn interrupted_upload_batches_use_the_first_nonempty_title(cx: &mut TestAppContext) {
    cx.update(|cx| {
        notices::install(cx);
        local_state::install(cx);
        assert!(local_state::select("departed", cx));
        let upload = |name, title: Option<&str>, sent| Interrupted {
            kind: StreamKind::Grid,
            name: HostText::from_host(name),
            title: title.map(HostText::from_host),
            sent,
        };
        cx.set_global(Carried(HashMap::from([(
            "departed".into(),
            CarriedLines {
                interrupted: vec![
                    upload("one.txt", None, true),
                    upload("five.txt", Some(""), false),
                    upload("two.txt", Some(""), true),
                    upload("six.txt", None, false),
                    upload("one.txt", Some("Build\u{200b} artifacts."), true),
                    upload("five.txt", None, false),
                    upload("four\u{202e}.txt", Some("Release artifacts"), true),
                    upload("eight\u{200b}.txt", None, false),
                ],
                ..CarriedLines::default()
            },
        )])));
        post_window_uploads(None, cx);
        assert!(notices::posted(cx).is_empty(), "the session is still selected");

        assert!(local_state::select("next", cx));
        post_window_uploads(None, cx);
        let notices = notices::posted(cx);
        assert_eq!(notices.len(), 2);
        assert_eq!(
            notices[0].text().as_ref(),
            "4 uploads were interrupted. Farhelm can't tell which files arrived, if any. \
             Session: Build<U+200B> artifacts. Files: one.txt, two.txt, one.txt and four<U+202E>.txt"
        );
        assert_eq!(
            notices[1].text().as_ref(),
            "4 uploads were interrupted before they were sent. Files: five.txt, six.txt, five.txt and eight<U+200B>.txt"
        );
        let single = InterruptedUploads::new(None, vec![HostText::from_host("only.txt")], false);
        assert_eq!(single.sentence().accessible_name().as_ref(), "1 upload was interrupted before it was sent. File: only.txt");
    });
}

/// A reset of the window's connection retires its UI session and every terminal with it (R-PFA82), and an
/// upload running then must neither go on unseen nor vanish (R-EDBS2).
/// Specified: breaking the channel while an upload runs retires the old UI session and abandons the request; once the
/// channel is back, the session's new agent terminal shows the upload as cut off, its outcome not to be told.
#[gpui::test]
fn a_reset_reports_a_cut_off_upload_in_the_new_agent_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let old = h.session.clone();
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let running = h.upload(UploadSource::File(real_file()), "Cargo.toml");

    h.helm.break_channel();
    settle(h.cx);
    assert!(
        h.cx.update(|_, cx| old.read(cx).is_retired()),
        "the premise: the reset retired the old UI session"
    );
    assert!(running.abandoned(), "the request went with the terminal");

    assert_eq!(
        h.cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("s1"),
        "the inert window keeps the selection while the terminal is gone"
    );
    let mut snapshot = preferences();
    snapshot.push(test_support::sessions(&["s1"]));
    h.helm.connect(snapshot);
    settle(h.cx);
    let connection = h.connection.clone();
    let new =
        h.cx.update(|_, cx| connection.read(cx).session().cloned())
            .expect("the premise: the channel is back with a new UI session");
    assert!(new != old, "the premise: a new UI session");
    h.session = new;
    let (owner, _stream) = h.add("s1", None);
    assert_eq!(
        lines_of(h.cx, &owner),
        [
            "Attaching Cargo.toml was interrupted — couldn't confirm whether it uploaded, and no path was inserted"
        ]
    );
    assert_eq!(
        h.cx.update(|_, cx| notices::posted(cx)),
        [Notice::ConnectionLost],
        "the upload belongs to the new terminal of the still-open session"
    );
}

/// A failure that was already shown survives leaving its session, but a complete reconnect listing can prove
/// there will never be another terminal to take it. Only the current session's interrupted upload stays for its
/// next terminal.
#[gpui::test]
fn after_a_reset_the_lines_of_a_session_gone_from_the_listing_go(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.update(|_, cx| local_state::select("s2", cx));
    let (other, _stream) = h.add("s2", None);
    h.drop_files(EXTRA_PANE, vec![real_file()]);
    let answer = h.upload_in("s2", UploadSource::File(real_file()), "Cargo.toml");
    h.answer(
        answer,
        Err(TransferError::Refused {
            status: 500,
            message: "no space left on device".into(),
        }),
    );
    assert_eq!(
        lines_of(h.cx, &other).len(),
        1,
        "the failure was on the strip"
    );
    h.cx.update(|_, cx| local_state::select("s1", cx));
    drop(other);
    h.remove_added();
    h.paste(vec![file(real_file().to_str().unwrap())]);
    let running = h.upload(UploadSource::File(real_file()), "Cargo.toml");

    h.helm.break_channel();
    settle(h.cx);
    assert!(running.abandoned(), "the reset retired the open terminal");
    let carried = |h: &mut Harness<'_>, key: &str| {
        h.cx.update(|_, cx| {
            cx.try_global::<Carried>()
                .is_some_and(|carried| carried.0.contains_key(key))
        })
    };
    assert!(
        carried(&mut h, "s1") && carried(&mut h, "s2"),
        "the premise: the session left behind has its shown failure and the open session has its interrupted upload"
    );

    let mut snapshot = preferences();
    snapshot.push(test_support::sessions(&["s1"]));
    h.helm.connect(snapshot);
    settle(h.cx);
    assert!(
        !carried(&mut h, "s2"),
        "a session the listing no longer has loses its lines"
    );
    assert!(carried(&mut h, "s1"), "a session still listed keeps them");

    let connection = h.connection.clone();
    h.session =
        h.cx.update(|_, cx| connection.read(cx).session().cloned())
            .expect("the premise: the channel is back with a new UI session");
    let (s1, _stream) = h.add("s1", None);
    assert_eq!(
        lines_of(h.cx, &s1),
        [
            "Attaching Cargo.toml was interrupted — couldn't confirm whether it uploaded, and no path was inserted"
        ]
    );
}

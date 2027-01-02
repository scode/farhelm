//! The UI session owns one recording, including the wait for the last audio buffer.
//! The receiver belongs to that particular input stream. A switch waits for its
//! samples and starts another stream, while cancellation drops the receiver too.
//! The idle timer follows the whole recording. Only the explanation for
//! a lost recording can outlive it, while the host status catches up.
//!
//! The controller owns the microphone and never the audio. [`recordings`] gets
//! every buffer as it arrives, so a failed microphone costs none of it. A
//! recording kept there has no capture here: it holds no microphone, keeps no
//! host awake and takes no keys (R-Y35VV).

use std::time::{Duration, SystemTime};

use farhelm_proto::ui_channel::{
    HostStateView, HostView, PREFERENCES_KEY, Preferences, SessionRow,
};
use farhelm_proto::voice::{DEFAULT_VOICE_PREAMBLE, DEFAULT_VOICE_SHORTCUT};
use gpui::{
    AnyWindowHandle, App, Context, Entity, EntityId, Global, Subscription, Task, WeakEntity, Window,
};

use super::files::{Stopped, Undelivered};
use super::notice::Destination as Recipient;
use super::overlay::{self, Refusal};
use super::recordings::{self, RecordingId, Subject};
use super::{Level, MAX_SAMPLES, Recording, VoiceEvent, recorder};
use crate::direct_agent::DirectAgentView;
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText, Line};
use crate::notices::{self, Notice};
use crate::session_list::replace;
use crate::session_pane::SessionPane;
use crate::terminal::attached::AttachedTerminal;
use crate::terminal::attachments::SubmitGuard;
use crate::terminal::set::TerminalSet;
use crate::{local_state, session, ticker};

/// The window outlives reconnects. Only this weak route from keyboard input
/// to the pane survives them. The controller itself belongs to UiSession.
struct Route {
    pane: WeakEntity<SessionPane>,
    window: AnyWindowHandle,
}
impl Global for Route {}

/// Bind the main pane once for the lifetime of its window. A notices
/// window never constructs a pane and cannot take over the shortcut.
pub(crate) fn register(window: &Window, cx: &mut Context<SessionPane>) {
    let pane = cx.weak_entity();
    cx.set_global(Route {
        pane,
        window: window.window_handle(),
    });
}

/// App-wide key interception also sees the notices window.
pub(crate) fn owns(window: &Window, cx: &App) -> bool {
    cx.try_global::<Route>()
        .is_some_and(|r| r.window.window_id() == window.window_handle().window_id())
}

/// Forward a voice press inside the pane through its usual attention
/// throttle. The press counts even if the user later discards the audio.
pub(crate) fn interacted(window: &mut Window, cx: &mut App) {
    if let Some(pane) = cx.try_global::<Route>().and_then(|r| r.pane.upgrade()) {
        pane.update(cx, |pane, cx| pane.interacted(window, cx));
    }
}

/// A press takes its controller and activity hold from the same UI session.
/// A reset immediately removes the only route to the previous recording.
fn owner(cx: &App) -> Option<Entity<session::UiSession>> {
    let connection = session::connection(cx)?;
    connection.read(cx).session().cloned()
}

/// The open UI session's controller. It notifies whenever the pill appears, changes or goes ([`redraw`]).
pub(super) fn current(cx: &App) -> Option<Entity<Controller>> {
    Some(owner(cx)?.read(cx).voice.clone())
}

/// Draw the pill of the surface `target` again after its state changed. Observers of the controller hear of it too,
/// because the pill takes the place of a kept recording's bar, which decides whether a window notice is needed.
fn redraw(target: EntityId, cx: &mut Context<Controller>) {
    App::notify(cx, target);
    cx.notify();
}

fn preference(cx: &App, field: impl FnOnce(&Preferences) -> Option<String>) -> Option<String> {
    session::current_store(cx)?
        .read(cx)
        .collections()
        .get::<Preferences>(PREFERENCES_KEY)
        .and_then(field)
}

/// Read on press. A rebind applies to the next gesture.
pub(crate) fn shortcut(cx: &App) -> String {
    preference(cx, |p| p.voice_shortcut.clone()).unwrap_or_else(|| DEFAULT_VOICE_SHORTCUT.into())
}

/// The open session and its mounted tabs. `None` also while a recovery card stands alone in their place. Beside listed
/// shell tabs the set stays, and [`TerminalSet::holds_card`] says that the card has the main tab's place (R-S4T8H).
pub(crate) fn shown_set(cx: &App) -> Option<(String, Entity<TerminalSet>)> {
    let pane = cx.try_global::<Route>()?.pane.upgrade()?;
    pane.read(cx).voice_set(cx)
}

/// The opening tab takes shell keys before there's a terminal to receive them (R-8E0C9).
/// Its set owns the keyboard and draws the refusal until the shell takes over.
pub(crate) fn focused_opening(window: &Window, cx: &App) -> Option<EntityId> {
    let (_, set) = shown_set(cx)?;
    set.read(cx)
        .opening_is_focused(window)
        .then(|| set.entity_id())
}

/// The session whose kept recordings have their bar on screen: its agent is shown, and no pill (a new recording, or a
/// message) has the bar's place.
pub(crate) fn shows_kept(cx: &App) -> Option<String> {
    let (surface, agent) = Surface::shown(cx)?;
    if status(cx).is_some_and(|status| status.target == surface.id()) {
        return None;
    }
    Some(agent?.key)
}

/// Whether `key` is already open on its main tab, even if a card covers it.
pub(crate) fn main_tab_open(key: &str, cx: &App) -> bool {
    local_state::selected(cx).as_deref() == Some(key)
        && shown_set(cx).is_none_or(|(_, set)| set.read(cx).shows_main())
}

/// Name the running agent if it supports dictation, even when Replace disables Send.
/// [`send_to_open`] checks the surface again when the user clicks.
pub(crate) fn open_agent(cx: &App) -> Option<Recipient> {
    let (key, set) = shown_set(cx)?;
    let shown = set.read(cx);
    // Beside shell tabs the recovery card has the agent's place, whatever the row's last status says.
    if shown.is_inert() || shown.holds_card() {
        return None;
    }
    let store = session::current_store(cx)?;
    let row = store.read(cx).collections().get::<SessionRow>(&key)?;
    Refusal::check_agent(row.info.agent_kind).ok()?;
    let running = !row.info.launch.is_shell() && !row.stale && !row.info.status.has_ended();
    running.then(|| Recipient {
        replacing: replacing_chat(&key, shown, cx),
        key,
        title: HostText::from_host(row.info.title.clone()),
    })
}

/// Even from a shell tab the notice sends to the main surface. Only a chat has a
/// prompt box for Replace to lock (R-DEXZZ).
fn replacing_chat(key: &str, set: &TerminalSet, cx: &App) -> bool {
    set.main().direct_agent().is_some() && replace::lock_state(key, cx).is_some()
}

/// Re-resolve on completion. An entity kept alive by a parked session or
/// an old frame cannot receive the recording after the user switches away.
enum Surface {
    Terminal(Entity<AttachedTerminal>),
    Direct(Entity<DirectAgentView>),
}

/// One session row supplies both the destination and the host to keep awake.
struct Agent {
    key: String,
    title: String,
    host: i64,
}

impl Surface {
    /// Return the shown surface even for a shell so its own pill can
    /// explain the refusal. Only a known main agent surface supplies
    /// a session key and host for the activity hold.
    fn shown(cx: &App) -> Option<(Self, Option<Agent>)> {
        let (key, set) = shown_set(cx)?;
        let set = set.read(cx);
        if set.is_inert() {
            return None;
        }
        let agent = session::current_store(cx)?
            .read(cx)
            .collections()
            .get::<SessionRow>(&key)
            .filter(|row| set.shows_main() && !row.info.launch.is_shell())
            .map(|row| Agent {
                key,
                title: row.info.title.clone(),
                host: row.host,
            });
        if let Some(t) = set.shown() {
            Some((Self::Terminal(t.clone()), agent))
        } else if set.shows_main() {
            Some((Self::Direct(set.main().direct_agent()?.clone()), agent))
        } else {
            None
        }
    }

    fn id(&self) -> EntityId {
        match self {
            Self::Terminal(t) => t.entity_id(),
            Self::Direct(d) => d.entity_id(),
        }
    }

    /// A tab switch and a broken attachment both retire a target. Only
    /// the latter can be the first indication of a suspended host.
    fn watch_recovery(&self, cx: &mut Context<Controller>) -> Option<Subscription> {
        match self {
            Self::Terminal(t) if !t.read(cx).is_live() => Some(cx.observe(t, |state, t, cx| {
                if t.read(cx).is_live() {
                    state.interrupted = None;
                }
            })),
            Self::Direct(d) if !d.read(cx).is_live() => Some(cx.observe(d, |state, d, cx| {
                if d.read(cx).is_live() {
                    state.interrupted = None;
                }
            })),
            _ => None,
        }
    }

    fn focused(&self, window: &Window, cx: &App) -> bool {
        match self {
            Self::Terminal(t) => t.read(cx).voice_focused(window, cx),
            Self::Direct(d) => d.read(cx).voice_focused(window, cx),
        }
    }

    fn ready(&self, window: &Window, cx: &App) -> Result<(), String> {
        match self {
            Self::Terminal(t) => t.read(cx).voice_ready(window, cx),
            Self::Direct(d) => d.read(cx).voice_ready(window, cx),
        }
    }

    /// Whether a kept recording can be sent to this surface. Unlike a fresh press, this doesn't
    /// depend on focus: the user pressed a button that names what it does.
    fn accepts_kept(&self, cx: &App) -> Result<(), Refusal> {
        match self {
            Self::Terminal(t) => t.read(cx).voice_accepts_kept(cx),
            Self::Direct(d) => d.read(cx).voice_accepts_kept(cx),
        }
    }

    /// What this surface looked like just now, to compare with when the upload lands and the prompt
    /// could submit itself (R-D30DP, R-27FD6).
    fn guard(&self, window: &Window, cx: &App) -> SubmitGuard {
        match self {
            Self::Terminal(t) => t.read(cx).voice_guard(window, cx),
            Self::Direct(d) => d.read(cx).voice_guard(),
        }
    }

    /// Put a recording in this surface's upload queue. An error leaves it as it was. `guard` is
    /// this surface's snapshot from Send, or `None` if the surface was unavailable at Send.
    fn attach(
        self,
        id: RecordingId,
        guard: Option<SubmitGuard>,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<(), Refusal> {
        self.accepts_kept(cx)?;
        match self {
            Self::Terminal(t) => t.update(cx, |t, cx| t.voice_attach(id, guard, window, cx)),
            Self::Direct(d) => d.update(cx, |d, cx| d.voice_attach(id, guard, cx)),
        }
        Ok(())
    }
}

/// A view draws only the status naming its own entity. Meter updates never
/// notify the view directly, so the ticker controls redraw frequency.
#[derive(Clone)]
pub(crate) struct Status {
    pub target: EntityId,
    pub toggle: bool,
    /// Cancel returns to the kept recording even before the new microphone opens.
    pub continuing: bool,
    /// The live recording has audio a quit could lose. Read afresh in [`status`] since the writer can fail
    /// between microphone events.
    pub not_saved: bool,
    /// Remember the gesture across microphone switches and preference changes.
    lone_modifier: bool,
    pub uid: Option<String>,
    /// `None` until we try to open an input. A refusal before then says
    /// nothing about whether the user's microphone is available. A device's
    /// name stays host text until it is drawn (R-7KPFS, R-N9C6S).
    pub label: Option<Line>,
    /// Gives a replacement stream its own meter even if Opening lasted less than a frame.
    pub stream: u64,
    /// A persistent message owns its Dismiss button across redraws. A release
    /// from an older frame must never dismiss a replacement message.
    pub dismiss: Option<u64>,
    pub phase: Phase,
}

impl Status {
    /// Only a hold on the initiating modifier can consume the next key.
    /// Continuing a kept recording is hands-free even if the original
    /// modifier is still down.
    pub(crate) fn cancel_hint(&self) -> bool {
        self.lone_modifier
            && !self.toggle
            && matches!(self.phase, Phase::Opening | Phase::Listening { .. })
    }

    /// Whether this is only the message about a lone modifier's press that
    /// recorded nothing. Such a message never stands beside a recording.
    pub(crate) fn lone_modifier_error(&self) -> bool {
        self.lone_modifier && matches!(self.phase, Phase::Error(_))
    }

    /// The pill of a recording that goes on from its bar. No key is held, and
    /// there is no label until an input is looked up.
    fn for_kept(target: EntityId, uid: Option<String>) -> Self {
        Self {
            target,
            toggle: true,
            continuing: false,
            not_saved: false,
            dismiss: None,
            lone_modifier: false,
            uid,
            label: None,
            stream: 0,
            phase: Phase::Opening,
        }
    }
}

#[derive(Clone)]
pub(crate) enum Phase {
    Opening,
    Listening { since: SystemTime, level: Level },
    Error(String),
    Note(String),
}

/// A stop to send immediately removes the recording controls. A stop to
/// change devices goes back to amber until the new input delivers audio.
#[derive(PartialEq)]
enum Intent {
    Record,
    Switch,
    Send,
}

const TAP: Duration = Duration::from_millis(300);
/// Waiting for input consumes none of the sample budget, but the sandbox
/// can still be billing for the entire wait (R-AM9XZ).
const NON_LISTENING_TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// How long Send waits for a listening microphone to close. Closing can be
/// slow, and giving up too early costs the user another Send. Without a limit
/// a recorder that never answers would leave no controls, a dead shortcut and
/// an awake sandbox.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(10);

/// One open recording. While stored in Controller it always has a stream.
struct Capture {
    /// Device enumeration can delay the first poll of the ticker task.
    /// Check the press time too so that delay cannot latch a long hold.
    pressed: SystemTime,
    status: Status,
    subject: Subject,
    /// `None` until the first audio arrives. From then on the holder has
    /// everything the user said, whatever happens to this capture.
    recording: Option<RecordingId>,
    /// A live switch replaces the stream, but Cancel still goes back to the same stop. Sending or an
    /// interruption drops this with the capture and keeps both takes.
    continuation: Option<recordings::Continuation>,
    intent: Intent,
    /// The surface as it was when the user chose Send. The last buffer can take a while to arrive
    /// after the controls disappear, and anything typed into a terminal (R-D30DP) or a `/clear` in a
    /// chat (R-27FD6) in between must keep the prompt from submitting itself. `None` until Send.
    guard: Option<SubmitGuard>,
    stream: Option<Stream>,
    tap: Option<ticker::Deadline>,
    /// Each opening gets one deadline. Switching starts it before the old
    /// input drains. Entering Listening cancels it, and Send from there starts
    /// the shorter one for closing.
    wait_timeout: Option<ticker::Deadline>,
    destination: Destination,
    // A stream can come and go several times while the same prompt is open.
    _activity: session::RecordingActivity,
}

/// The stream and the UI channel can report an outage in either order.
/// Keep just enough information to explain the stop after the capture and
/// activity hold have gone away.
struct Destination {
    host: i64,
    key: String,
    _watch: session::ObservingCurrent,
}

impl Destination {
    /// A suspension in progress can still fail. Wait for confirmation
    /// before telling the user that the host was suspended.
    fn suspended(&self, cx: &App) -> bool {
        session::current_store(cx).is_some_and(|store| {
            store
                .read(cx)
                .collections()
                .get::<HostView>(&HostView::key(self.host))
                .is_some_and(|host| matches!(host.state, HostStateView::Suspended { .. }))
        })
    }

    /// The pane takes input away as soon as this row goes stale, even
    /// if the host registry still shows a connected supervisor.
    fn stale(&self, cx: &App) -> bool {
        session::current_store(cx).is_some_and(|store| {
            store
                .read(cx)
                .collections()
                .get::<SessionRow>(&self.key)
                .is_some_and(|row| row.stale)
        })
    }
}

/// Events that change recording state. Audio goes straight to the holder
/// and the bound device name only updates the pill.
enum Report {
    Ready,
    Finished { samples: Vec<i16>, capped: bool },
    Failed(String),
}

/// A recording ended by a lost connection whose cause may still turn out to be a suspended host.
struct Outage {
    destination: Destination,
    /// What to correct once the cause is known. `None` if no audio had arrived, which leaves only a window notice.
    recording: Option<RecordingId>,
    /// Before the session goes stale, only the stream can tell us it
    /// reconnected. Once stale, the row itself tells us when it's back.
    recovery: Option<Subscription>,
}

struct Stream {
    handle: Box<dyn Recording>,
    queued: async_channel::Receiver<VoiceEvent>,
    _events: Task<()>,
}

/// Retirement drops both the native recording handle and its GPUI task.
/// Even an already queued callback checks the stream's identity.
#[derive(Default)]
pub(crate) struct Controller {
    capture: Option<Capture>,
    interrupted: Option<Outage>,
    message: Option<(Status, Option<ticker::Deadline>)>,
    // A prior upload can finish while the next recording owns the pill.
    // Keep its result until the user acts on the pasted prompt.
    withheld_send: Option<Status>,
    // A paste can finish while another microphone is open. Giving its
    // Dismiss button an identity must never invalidate that stream's callbacks.
    message_serial: u64,
    serial: u64,
}

/// The indicator for this frame. A microphone switch keeps the same recording, so the warning follows it
/// even while the new input is opening. Once Send takes over the indicator goes away.
pub(crate) fn status(cx: &App) -> Option<Status> {
    let controller = current(cx)?;
    let state = controller.read(cx);
    if let Some(capture) = &state.capture {
        return (capture.intent != Intent::Send).then(|| {
            let mut status = capture.status.clone();
            status.continuing = capture.continuation.is_some();
            status.not_saved = capture
                .recording
                .is_some_and(|id| !recordings::is_saved(id, cx));
            status
        });
    }
    state
        .message
        .as_ref()
        .map(|(status, _)| status.clone())
        .or_else(|| state.withheld_send.clone())
}

/// Exercise the persistent error layout without opening a real microphone.
#[cfg(test)]
pub(crate) fn show_microphone_error(target: EntityId, cx: &mut App) {
    let mut status = Status::for_kept(target, None);
    status.label = Some("Studio USB Microphone with a long device name".into());
    current(cx).unwrap().update(cx, |state, cx| {
        state.microphone_error(
            status,
            "Microphone disconnected. Choose another microphone or System Default.".into(),
            cx,
        );
    });
}

/// Surface layout tests mount the editor without the session pane that routes microphone events.
/// Use the transient status slot to draw the hold hint or hands-free controls without a live stream.
#[cfg(test)]
pub(crate) fn show_listening(target: EntityId, held: bool, not_saved: bool, cx: &mut App) {
    let status = Status {
        target,
        toggle: !held,
        continuing: false,
        not_saved,
        dismiss: None,
        lone_modifier: true,
        uid: None,
        label: Some("Studio USB Microphone with a long device name".into()),
        stream: 1,
        phase: Phase::Listening {
            since: ticker::wall_now(cx),
            level: Level::default(),
        },
    };
    current(cx).unwrap().update(cx, |state, cx| {
        state.message = Some((
            status,
            Some(ticker::after(Duration::from_secs(8), cx, |_| {})),
        ));
        redraw(target, cx);
    });
}

/// A Send still draining the microphone belongs to this draft. Until the
/// upload takes over, looking only at the indicator would miss it.
pub(crate) fn recording_for(id: EntityId, cx: &App) -> bool {
    current(cx).is_some_and(|c| {
        c.read(cx)
            .capture
            .as_ref()
            .is_some_and(|v| v.status.target == id)
    })
}

/// Whether the user is dictating right now, so that Escape is theirs to cancel
/// with. A kept recording doesn't count, and neither does one already sent.
pub(crate) fn active(cx: &App) -> bool {
    current(cx).is_some_and(|c| {
        c.read(cx)
            .capture
            .as_ref()
            .is_some_and(|v| v.intent != Intent::Send)
    })
}

/// A chord or function key leaves other keys available throughout the hold.
pub(crate) fn press(window: &mut Window, cx: &mut App) -> bool {
    press_shortcut(false, window, cx)
}

/// A lone modifier starts immediately, before we know if another key
/// will join it. Only this gesture advertises cancellation by another key.
pub(crate) fn press_modifier(window: &mut Window, cx: &mut App) -> bool {
    press_shortcut(true, window, cx)
}

/// A fresh press starts in hold mode. Releasing before the deadline latches
/// it on. A second press in that mode is Send even if the pill took focus.
/// The return value says whether to consume the shortcut. It doesn't
/// guarantee that this press started a recording.
fn press_shortcut(lone_modifier: bool, window: &mut Window, cx: &mut App) -> bool {
    let Some(session) = owner(cx) else {
        return false;
    };
    let controller = session.read(cx).voice.clone();
    let Some(pane) = cx
        .try_global::<Route>()
        .and_then(|route| route.pane.upgrade())
    else {
        return false;
    };
    if !owns(window, cx) || SessionPane::surface_is_composing(&pane, window, cx) {
        return false;
    }
    if let Some(capture) = &controller.read(cx).capture {
        // Until the final buffer arrives the previous prompt still owns
        // the stream. Keep the shortcut and its repeats out of the terminal.
        if capture.intent == Intent::Send {
            return true;
        }
        if capture.status.toggle {
            send(window, cx);
        }
        return true;
    }
    // An opening tab can take the shortcut for the same refusal as any other shell.
    // Keep it out of Surface, where it would also need to handle recordings.
    let (target, recipient) = match Surface::shown(cx) {
        Some((surface, agent)) if surface.focused(window, cx) => {
            (surface.id(), agent.map(|agent| (surface, agent)))
        }
        None if let Some(id) = focused_opening(window, cx) => (id, None),
        _ => return false,
    };
    let status = Status {
        target,
        stream: 0,
        label: None,
        toggle: false,
        continuing: false,
        not_saved: false,
        lone_modifier,
        dismiss: None,
        phase: Phase::Opening,
        uid: preference(cx, |p| p.voice_input_device_uid.clone()),
    };
    controller.update(cx, |state, cx| {
        // Only starting another take retires the previous paste. The same
        // shortcut can also stop a recording that hid the note all along.
        state.clear_withheld(cx);
        state.message = None;
        let Some((surface, Agent { key, title, host })) = recipient else {
            state.message(
                status,
                Phase::Error(
                    "Voice dictation works only in the main tab of an agent session.".into(),
                ),
                cx,
            );
            return;
        };
        recordings::dictating_again(&key, cx);
        if let Err(reason) = surface.ready(window, cx) {
            state.message(status, Phase::Error(reason), cx);
            return;
        }
        let Some(destination) = state.destination(&status, key.clone(), host, cx) else {
            return;
        };
        let owner = cx.weak_entity();
        let pressed = ticker::wall_now(cx);
        let tap = ticker::after(TAP, cx, move |cx| {
            let _ = owner.update(cx, |state, _| {
                if let Some(capture) = &mut state.capture {
                    capture.tap = None;
                }
            });
        });
        let preamble = preference(cx, |p| p.voice_preamble.clone())
            .unwrap_or_else(|| DEFAULT_VOICE_PREAMBLE.into());
        state.open(
            Capture {
                pressed,
                status,
                subject: Subject {
                    session: key,
                    title,
                    preamble,
                },
                recording: None,
                continuation: None,
                intent: Intent::Record,
                guard: None,
                stream: None,
                tap: Some(tap),
                wait_timeout: None,
                destination,
                _activity: session.read(cx).recording_activity(host),
            },
            window.window_handle(),
            cx,
        );
    });
    true
}

/// Only the first release of the starting gesture decides between hold
/// and toggle. The microphone can still be opening in either case.
pub(crate) fn release(window: &mut Window, cx: &mut App) {
    let Some(controller) = current(cx) else {
        return;
    };
    controller.update(cx, |state, cx| {
        let Some(capture) = &mut state.capture else {
            return;
        };
        if capture.status.toggle || capture.intent == Intent::Send || capture.stream.is_none() {
            return;
        }
        if capture.tap.take().is_some()
            && ticker::wall_now(cx)
                .duration_since(capture.pressed)
                .is_ok_and(|elapsed| elapsed < TAP)
        {
            capture.status.toggle = true;
            redraw(capture.status.target, cx);
        } else {
            capture.send(window, cx);
        }
    });
}

/// The OS may deliver the matching key-up to another app. Only a completed
/// quick tap authorizes continuing to record in the background.
pub(crate) fn blur(cx: &mut App) {
    if active(cx) && status(cx).is_some_and(|s| !s.toggle) {
        interrupt_capture(Stopped::Left, cx);
    }
}

/// Close the microphone and discard only what this capture added, on disk too. A first capture owns the
/// whole recording. A continuation returns to the kept recording, even across a change of microphone.
///
/// Only for the user's own Escape, Cancel or cancel gesture. Everything else
/// that ends a recording goes through [`interrupt`], which keeps it (R-2P4J5).
pub(crate) fn cancel(cx: &mut App) {
    if let Some(c) = current(cx) {
        c.update(cx, |state, cx| {
            if let Some(capture) = state.capture.take() {
                redraw(capture.status.target, cx);
                if let Some(id) = capture.recording {
                    if let Some(before) = capture.continuation {
                        recordings::revert(id, before, cx);
                    } else {
                        recordings::take(id, cx);
                    }
                }
            }
            state.clear_message(cx);
        });
    }
}

/// Something other than the user's own cancellation ended the recording.
/// Close the microphone at once and keep what was said, with the reason. This
/// must run before a session switch can park the old surface.
pub(crate) fn interrupt(why: Stopped, cx: &mut App) {
    if let Some(controller) = current(cx) {
        controller.update(cx, |state, cx| state.clear_withheld(cx));
    }
    interrupt_capture(why, cx);
}

/// Losing focus ends a hold but leaves the pasted prompt where the user left it.
fn interrupt_capture(why: Stopped, cx: &mut App) {
    if let Some(c) = current(cx) {
        c.update(cx, |state, cx| {
            // This wait belongs to the session the user is leaving, so a switch
            // ends it even when that session's surface stays attached (R-CZFGC).
            // The pane also gets here when the
            // selected row goes stale. Keep waiting in that case, since
            // the host can still tell us why that recording ended.
            if let Some(Outage { destination, .. }) = &state.interrupted
                && (local_state::selected(cx).as_ref() != Some(&destination.key)
                    || !destination.stale(cx))
            {
                state.interrupted = None;
            }
            if let Some(capture) = state.capture.take() {
                state.stop_and_keep(capture, why, cx);
            }
            state.clear_message(cx);
        });
    }
}

/// The same shell tab is still selected. Move its refusal in place so the deadline and
/// the pending lone modifier gesture survive the change of view (R-6VHWT).
pub(crate) fn handoff_opening(set: EntityId, shell: EntityId, cx: &mut App) {
    if let Some(controller) = current(cx) {
        controller.update(cx, |state, cx| {
            if let Some((status, _)) = &mut state.message
                && status.target == set
            {
                status.target = shell;
                redraw(shell, cx);
            }
        });
    }
}

/// [`interrupt`] for the surface `id`. A background terminal can detach too,
/// and must leave the shown one alone.
pub(crate) fn interrupt_target(id: EntityId, why: Stopped, cx: &mut App) {
    clear_terminal_note(id, cx);
    if recording_for(id, cx) {
        interrupt_capture(why, cx);
    } else if let Some(controller) = current(cx) {
        controller.update(cx, |state, cx| {
            if state
                .message
                .as_ref()
                .is_some_and(|(status, _)| status.target == id)
            {
                state.clear_message(cx);
            }
        });
    }
}

/// Unknown status needs a separate warning because Enter might answer a question.
pub(crate) enum Withheld {
    Unknown,
    Changed,
}

/// Report a successful paste only after it has gone through the input path,
/// since the paste itself retires any earlier note.
pub(crate) fn withheld_send(target: EntityId, reason: Withheld, cx: &mut App) {
    if let Some(controller) = current(cx) {
        controller.update(cx, |state, cx| {
            let mut note = Status::for_kept(target, None);
            state.message_serial += 1;
            note.dismiss = Some(state.message_serial);
            note.toggle = false;
            note.phase = Phase::Note(match reason {
                Withheld::Unknown =>
                "Dictated prompt added, not sent. Check for an agent question before pressing Enter to send it.",
                Withheld::Changed =>
                "Dictated prompt added, not sent. Press Enter to send it."
            }.into());
            state.withheld_send = Some(note);
            redraw(target, cx);
        });
    }
}

/// Input or departure retires even a note hidden behind a microphone error.
pub(crate) fn clear_terminal_note(target: EntityId, cx: &mut App) {
    if let Some(controller) = current(cx)
        && controller
            .read(cx)
            .withheld_send
            .as_ref()
            .is_some_and(|note| note.target == target)
    {
        controller.update(cx, |state, cx| state.clear_withheld(cx));
    }
}

/// Return whether the button still belonged to the message on screen. Only
/// an actual dismissal should absorb the rest of a pointer click sequence.
pub(super) fn dismiss_message(id: u64, cx: &mut App) -> bool {
    let Some(controller) = current(cx) else {
        return false;
    };
    if status(cx).and_then(|shown| shown.dismiss) != Some(id) {
        return false;
    }
    controller.update(cx, |state, cx| {
        if state.message.is_some() {
            state.clear_message(cx);
        } else {
            state.clear_withheld(cx);
        }
    });
    true
}

/// Both the shortcut and the pill stop the same stream. The handle stays
/// alive solely to receive the final buffer.
pub(crate) fn send(window: &Window, cx: &mut App) {
    if let Some(c) = current(cx) {
        c.update(cx, |state, cx| {
            if let Some(capture) = &mut state.capture {
                capture.send(window, cx);
            }
        });
    }
}

/// Only an explicit local selection may change the live input. A preference
/// push alone must never open a microphone. Changing the pin after a failed
/// initial start clears the error and leaves recording off until the next
/// gesture. `about` is the kept recording whose bar the menu was opened
/// from, if any (R-PPJJJ).
pub(crate) fn switch(uid: Option<String>, about: Option<RecordingId>, cx: &mut App) {
    let Some(controller) = current(cx) else {
        return;
    };
    let idle = controller.update(cx, |state, cx| {
        if let Some(capture) = &mut state.capture {
            if capture.intent != Intent::Send && capture.status.uid != uid {
                capture.status.uid = uid.clone();
                // Opening includes draining the old stream. Its final
                // buffer mustn't start a second ten-minute wait.
                capture.wait_timeout = Some(wait_deadline(
                    NON_LISTENING_TIMEOUT,
                    Controller::never_ready,
                    cx,
                ));
                capture.stop(Intent::Switch, cx);
            }
            return false;
        }
        if let Some((status, _)) = state.message.take() {
            redraw(status.target, cx);
        }
        true
    });
    if idle
        && let Some(id) = about
        && recordings::stopped(id, cx).is_some_and(|reason| reason.microphone())
        && recordings::recorded(id, cx) < MAX_SAMPLES
    {
        reopen(id, uid, cx);
    }
}

/// Continue on the bar: record more of a kept recording, hands-free and on
/// the microphone chosen in the preferences.
pub(crate) fn resume(id: RecordingId, cx: &mut App) {
    let uid = preference(cx, |p| p.voice_input_device_uid.clone());
    reopen(id, uid, cx);
}

/// Open a microphone for a recording that already has audio. The bar can be a
/// frame behind, so check everything it relied on again. A refusal keeps the
/// recording exactly as it was.
fn reopen(id: RecordingId, uid: Option<String>, cx: &mut App) {
    let Some(session) = owner(cx) else {
        return;
    };
    let Some(window) = cx.try_global::<Route>().map(|route| route.window) else {
        return;
    };
    let (Some((surface, Some(agent))), Some(subject)) =
        (Surface::shown(cx), recordings::subject(id, cx))
    else {
        return;
    };
    let controller = session.read(cx).voice.clone();
    // The bar disables Continue while an earlier Send is still draining.
    if subject.session != agent.key || controller.read(cx).capture.is_some() {
        return;
    }
    controller.update(cx, |state, cx| {
        let status = Status::for_kept(surface.id(), uid);
        if let Err(refusal) = surface.accepts_kept(cx) {
            state.message(status, Phase::Error(refusal.help()), cx);
            return;
        }
        if let Surface::Direct(view) = &surface
            && let Err(reason) = view.read(cx).voice_model_ready()
        {
            state.message(status, Phase::Error(reason), cx);
            return;
        }
        let Some(destination) = state.destination(&status, agent.key, agent.host, cx) else {
            return;
        };
        state.message = None;
        let Some(before) = recordings::resume(id, cx) else {
            return;
        };
        state.open(
            Capture {
                pressed: ticker::wall_now(cx),
                status,
                subject,
                recording: Some(id),
                continuation: Some(before),
                intent: Intent::Record,
                guard: None,
                stream: None,
                tap: None,
                wait_timeout: None,
                destination,
                _activity: session.read(cx).recording_activity(agent.host),
            },
            window,
            cx,
        );
    });
}

/// Send on the bar. This is a Send like any other, so what the user does from
/// here on decides about Enter (R-D30DP).
pub(crate) fn send_kept(id: RecordingId, window: &mut Window, cx: &mut App) {
    if let Some(subject) = recordings::subject(id, cx) {
        deliver(id, &subject.session, window, cx);
    }
}

/// Send on the notice of a recording whose session is gone. `to` is the
/// session its button named. If another one has been opened since that was
/// drawn, do nothing: the button is about to name that one instead (R-G9KB0).
///
/// The prompt goes to the agent, so show it, in case a shell tab was open.
pub(crate) fn send_to_open(id: RecordingId, to: &str, window: &mut Window, cx: &mut App) {
    let Some((key, set)) = shown_set(cx) else {
        return;
    };
    // A stale button mustn't even take the user out of a shell tab to try a locked chat.
    if key != to || replacing_chat(&key, set.read(cx), cx) {
        return;
    }
    if !set.read(cx).shows_main() {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| set.choose(None, &mark, window, cx));
    }
    deliver(id, to, window, cx);
}

/// Hand a kept recording to the session filed under `to`, if its agent is on
/// screen and can take it. Otherwise the recording stays as it was.
fn deliver(id: RecordingId, to: &str, window: &mut Window, cx: &mut App) {
    // The button can be a frame behind an earlier press. Attaching a recording
    // that is already on its way would drop its upload without giving up its
    // place in the queue, and nothing would be uploaded there again.
    if recordings::stopped(id, cx).is_none() {
        return;
    }
    let Some((surface, Some(agent))) = Surface::shown(cx) else {
        return;
    };
    if agent.key != to {
        return;
    }
    let (target, guard) = (surface.id(), surface.guard(window, cx));
    if let Err(refusal) = surface.attach(id, Some(guard), window, cx)
        && let Some(controller) = current(cx)
    {
        controller.update(cx, |state, cx| {
            let status = Status::for_kept(target, None);
            state.message(status, Phase::Error(refusal.help()), cx);
        });
    }
}

/// Whether an earlier Send still waits for its last buffer. Its pill is gone,
/// so nothing else on screen says that the microphone isn't free yet.
pub(crate) fn draining(cx: &App) -> bool {
    current(cx).is_some_and(|c| c.read(cx).capture.is_some())
}

/// Each wait owns its cancellation through Capture. Replacing or dropping
/// the deadline cancels the callback even if a later recording uses the
/// same surface. The wait can also span a change of stream serial.
///
/// After closing the stream and collecting its audio, hand the capture to `expired` to end it.
fn wait_deadline(
    limit: Duration,
    expired: fn(&mut Controller, Capture, &mut Context<Controller>),
    cx: &mut Context<Controller>,
) -> ticker::Deadline {
    let owner = cx.weak_entity();
    ticker::after(limit, cx, move |cx| {
        let _ = owner.update(cx, |state, cx| {
            if let Some(mut capture) = state.capture.take() {
                capture.collect(cx);
                expired(state, capture, cx);
            }
        });
    })
}

impl Capture {
    /// Close before draining so a racing send either joins this recording or fails. The GUI task
    /// never yields between receiving and handling a buffer. A queued failure bars upload (R-D30DP).
    fn collect(&mut self, cx: &mut App) -> Option<Stopped> {
        use VoiceEvent::{Bound, Failed, Finished, Ready, Samples};
        let stream = self.stream.take()?;
        let sender_gone = !stream.queued.close();
        while let Ok(event) = stream.queued.try_recv() {
            match event {
                Samples(samples) => self.hear(samples, cx),
                Finished { samples, .. } => {
                    self.hear(samples, cx);
                    return None;
                }
                Failed(reason) => return Some(Stopped::Microphone(reason)),
                Bound(_) | Ready => {}
            }
        }
        sender_gone.then(|| Stopped::Microphone("Microphone stopped. Try recording again.".into()))
    }

    /// Correct the provisional name without touching readiness or its deadline.
    /// Send hides the chip while the recorder drains its last samples.
    fn bound(&mut self, name: Option<String>, cx: &mut Context<Controller>) {
        let label = overlay::pill_default_label(name.map(HostText::from_host).as_ref());
        if self.status.label.as_ref() != Some(&label) {
            self.status.label = Some(label);
            if self.intent != Intent::Send {
                redraw(self.status.target, cx);
            }
        }
    }

    /// Hand audio to the holder at once. Nothing redraws for it.
    fn hear(&mut self, samples: Vec<i16>, cx: &mut App) {
        if samples.is_empty() {
            return;
        }
        match self.recording {
            Some(id) => recordings::append(id, samples, cx),
            None => self.recording = recordings::begin(self.subject.clone(), samples, cx),
        }
    }

    /// How much of the ten minutes earlier microphones and takes have used, in samples.
    fn recorded(&self, cx: &App) -> usize {
        self.recording.map_or(0, |id| recordings::recorded(id, cx))
    }

    /// Every way for the user to send comes through here, so each one takes the surface's snapshot
    /// before asking the recorder for its last buffer. `window` must be the pane's own, where the
    /// terminal's dialogs open. A second Send keeps the first snapshot.
    ///
    /// Only a listening microphone gets the short deadline for closing. One that is still opening
    /// or being switched may be waiting for the user or for macOS, and keeps the deadline it has.
    fn send(&mut self, window: &Window, cx: &mut Context<Controller>) {
        if self.stream.is_none() {
            return;
        }
        if self.guard.is_none() {
            self.guard = Surface::shown(cx)
                .filter(|(surface, _)| surface.id() == self.status.target)
                .map(|(surface, _)| surface.guard(window, cx));
        }
        if self.intent == Intent::Record && matches!(self.status.phase, Phase::Listening { .. }) {
            self.wait_timeout = Some(wait_deadline(CLOSE_TIMEOUT, Controller::never_closed, cx));
        }
        if let Some(id) = self.recording {
            recordings::closing_for_send(id, cx);
        }
        self.stop(Intent::Send, cx);
    }

    /// Use [`Capture::send`] to send. On its own this takes no snapshot of the surface.
    ///
    /// Send wins over a switch already draining its final buffer. In either
    /// order each native stream gets exactly one stop request. Keep any
    /// opening deadline until completion. A blocked native start can't
    /// observe the stop request, even after the controls disappear.
    fn stop(&mut self, intent: Intent, cx: &mut Context<Controller>) {
        let Some(stream) = &self.stream else {
            return;
        };
        if self.intent == Intent::Record {
            stream.handle.stop();
        }
        if intent == Intent::Switch {
            self.status.phase = Phase::Opening;
        }
        self.intent = intent;
        redraw(self.status.target, cx);
    }
}

impl Controller {
    /// The UI session is resetting and takes its microphone along. What was
    /// said stays with the holder, and the rebuilt window offers it. The
    /// connection has a notice of its own. Uploads end with the session too,
    /// before any view can take its queue apart (R-6YTCT).
    pub(crate) fn retire(&mut self, cx: &mut Context<Self>) {
        recordings::cut_uploads(cx);
        let mut capture = std::mem::take(self).capture;
        if let Some(capture) = &mut capture {
            capture.collect(cx);
        }
        if let Some(id) = capture.and_then(|capture| capture.recording) {
            recordings::keep(id, Stopped::Disconnected, cx);
        }
    }

    /// Close the microphone, let the host sleep, and leave what was said with
    /// the holder. An earlier Send still uploads it if the user left or the agent ended.
    /// `why` is what the caller saw. A suspended host explains any of it
    /// better.
    ///
    /// Without audio there is no recording to carry the reason. Then only a
    /// lost connection needs a notice: the user caused or can see the rest.
    fn stop_and_keep(&mut self, mut capture: Capture, why: Stopped, cx: &mut Context<Self>) {
        let failure = capture.collect(cx);
        let target = capture.status.target;
        redraw(target, cx);
        let Capture {
            recording,
            destination,
            intent,
            ..
        } = capture;
        let why = if destination.suspended(cx) {
            Stopped::Suspended
        } else if matches!(why, Stopped::Disconnected | Stopped::Suspended) {
            why
        } else {
            failure.unwrap_or(why)
        };
        // Leaving or losing the agent lets a Send finish uploading unattended. A lost connection,
        // failed microphone or Replace during the final drain needs a fresh Send (R-2P4J5).
        let sent = intent == Intent::Send
            && matches!(why, Stopped::Switched | Stopped::Left | Stopped::AgentEnded);
        match recording {
            Some(id) if sent => {
                let transfers = owner(cx).and_then(|owner| owner.read(cx).transfers().cloned());
                let left = Undelivered::after_leaving(&why);
                recordings::upload_unattended(id, "voice-1.wav".into(), transfers, left, cx);
            }
            Some(id) => recordings::keep(id, why.clone(), cx),
            None => {}
        }
        match why {
            Stopped::Suspended if recording.is_none() => notices::post(suspended_notice(), cx),
            Stopped::Disconnected if destination.stale(cx) => {
                self.await_cause(destination, recording, None, cx);
            }
            Stopped::Disconnected => {
                // The set or the surface is being updated. Read it only
                // after the caller has put it back. A stream can break
                // before the UI channel has any reason to show a card.
                let owner = cx.weak_entity();
                cx.defer(move |cx| {
                    let _ = owner.update(cx, |state, cx| {
                        let recovery = if destination.suspended(cx) || destination.stale(cx) {
                            None
                        } else if let Some((surface, _)) = Surface::shown(cx)
                            && surface.id() == target
                            && let Some(recovery) = surface.watch_recovery(cx)
                        {
                            Some(recovery)
                        } else {
                            return;
                        };
                        state.await_cause(destination, recording, recovery, cx);
                    });
                });
            }
            _ => {}
        }
    }

    fn clear_withheld(&mut self, cx: &mut Context<Self>) {
        if let Some(note) = self.withheld_send.take() {
            redraw(note.target, cx);
        }
    }

    fn clear_message(&mut self, cx: &mut Context<Self>) {
        if let Some((status, _)) = self.message.take() {
            redraw(status.target, cx);
        }
    }

    /// Start watching the host a recording depends on, or explain why there's
    /// no point in opening a microphone for it.
    fn destination(
        &mut self,
        status: &Status,
        key: String,
        host: i64,
        cx: &mut Context<Self>,
    ) -> Option<Destination> {
        self.interrupted = None;
        let destination = Destination {
            key,
            host,
            _watch: session::observe_current(cx, Controller::host_changed),
        };
        if destination.suspended(cx) || destination.stale(cx) {
            self.message(
                status.clone(),
                Phase::Error("Resume the host or reconnect before recording.".into()),
                cx,
            );
            return None;
        }
        Some(destination)
    }

    /// Report a lost connection now, and be ready to name a suspended host as
    /// its cause. The unavailable card hides the recording pill, so without a
    /// recording to show the reason, use a window notice.
    fn await_cause(
        &mut self,
        destination: Destination,
        recording: Option<RecordingId>,
        recovery: Option<Subscription>,
        cx: &mut Context<Self>,
    ) {
        if destination.suspended(cx) {
            explain_suspension(recording, cx);
            return;
        }
        if recording.is_none() {
            notices::post(disconnected_notice(), cx);
        }
        if local_state::selected(cx).as_ref() == Some(&destination.key) {
            self.interrupted = Some(Outage {
                destination,
                recording,
                recovery,
            });
        }
    }

    /// A host update alone can end the recording. If the stream or
    /// stale row arrived first, refine the reason already given only during
    /// that outage, and respect a dismissal.
    fn host_changed(&mut self, cx: &mut Context<Self>) {
        if self
            .capture
            .as_ref()
            .is_some_and(|c| c.destination.suspended(cx) || c.destination.stale(cx))
            && let Some(capture) = self.capture.take()
        {
            self.stop_and_keep(capture, Stopped::Disconnected, cx);
        }
        let Some(Outage {
            destination,
            recording,
            recovery,
        }) = &mut self.interrupted
        else {
            return;
        };
        if destination.suspended(cx) {
            let recording = *recording;
            self.interrupted = None;
            if recording.is_some() || notices::posted(cx).contains(&disconnected_notice()) {
                explain_suspension(recording, cx);
            }
        } else if destination.stale(cx) {
            // From here the row going fresh is enough evidence of
            // recovery, even if the user has closed the old terminal.
            *recovery = None;
        } else if recovery.is_none() {
            self.interrupted = None;
        }
    }

    /// The microphone is gone and the capture with it, which also lets the
    /// sandbox sleep. Whatever was heard stays with the holder, even if the
    /// user had already pressed Send. They may have said more than we heard,
    /// so sending the rest is up to them. A failed first start leaves nothing
    /// to keep and only explains itself.
    /// A failure can mean macOS couldn't confirm shutdown. Pass on the reason
    /// without claiming the microphone is off.
    fn failed(&mut self, capture: Capture, reason: String, cx: &mut Context<Self>) {
        redraw(capture.status.target, cx);
        match capture.recording {
            Some(id) => recordings::keep(id, Stopped::Microphone(reason), cx),
            None => self.microphone_error(capture.status, reason, cx),
        }
    }

    /// A microphone took too long to open, or a switch to finish. Leave a window
    /// notice even if the user returns to a different session.
    fn never_ready(&mut self, capture: Capture, cx: &mut Context<Self>) {
        redraw(capture.status.target, cx);
        let recording = capture.recording;
        // Release the activity hold before posting.
        drop(capture);
        let message = if let Some(id) = recording {
            recordings::keep(id, Stopped::NotReady, cx);
            "The microphone wasn't ready after 10 minutes. What you had already recorded is kept in its session. Check microphone access in macOS or choose another input."
        } else {
            "Recording discarded because the microphone wasn't ready after 10 minutes. Check microphone access in macOS or choose another input and record again."
        };
        notices::post(Notice::VoiceInputFailed(message.into()), cx);
    }

    /// The recorder never reported the end after Send. The last moment of
    /// speech may be missing from what was heard, so this is a failed
    /// microphone: keep the recording and leave sending it to the user. The
    /// stuck recorder has a thread of its own, so nothing here waits for it.
    /// Whether macOS opens another microphone meanwhile is unknown.
    ///
    /// Reopening Farhelm may be the only way to free the microphone, but a
    /// recording that couldn't be saved is lost on quitting. So say that there
    /// is one, and to send it first.
    fn never_closed(&mut self, capture: Capture, cx: &mut Context<Self>) {
        let reason = if capture.recording.is_some() {
            "The microphone didn't close in time, so nothing was sent. What was recorded so far is kept so you can send it. If your Mac still shows the microphone in use, send the recording first if you can, then quit and reopen Farhelm."
        } else {
            "The microphone didn't close in time, so nothing was recorded or sent. If your Mac still shows it in use, quit and reopen Farhelm."
        };
        self.failed(capture, reason.into(), cx);
    }

    /// Let the user read permission instructions or choose a replacement
    /// microphone at their own pace. No timer may take down the open menu.
    fn microphone_error(&mut self, mut status: Status, reason: String, cx: &mut Context<Self>) {
        self.message_serial += 1;
        status.dismiss = Some(self.message_serial);
        status.toggle = false;
        status.phase = Phase::Error(reason);
        redraw(status.target, cx);
        self.message = Some((status, None));
    }

    /// Brief refusals and progress notes never offer the microphone menu.
    /// Losing its anchor on expiry would close it under the user's pointer.
    fn message(&mut self, mut status: Status, phase: Phase, cx: &mut Context<Self>) {
        status.phase = phase;
        status.label = None;
        status.toggle = false;
        let owner = cx.weak_entity();
        let expire = ticker::after(Duration::from_secs(8), cx, move |cx| {
            let _ = owner.update(cx, |state, cx| {
                if let Some((status, _)) = state.message.take() {
                    redraw(status.target, cx);
                }
            });
        });
        redraw(status.target, cx);
        self.message = Some((status, Some(expire)));
    }

    /// Re-enumerate for every segment. A pinned input is an explicit choice,
    /// even if the system would happily start another input in its place.
    /// A switch starts a new receiver with only the remaining sample budget.
    /// Keep the switch's deadline so draining the old stream counts too.
    fn open(&mut self, mut capture: Capture, window: AnyWindowHandle, cx: &mut Context<Self>) {
        capture.wait_timeout.get_or_insert_with(|| {
            wait_deadline(NON_LISTENING_TIMEOUT, Controller::never_ready, cx)
        });
        let (tx, rx) = super::events(cx);
        let level = Level::default();
        let remaining = MAX_SAMPLES.saturating_sub(capture.recorded(cx));
        let status = &mut capture.status;
        status.label = Some("Unavailable".into());
        let start = || {
            let backend = recorder(cx).ok_or("Voice dictation is unavailable.")?;
            let devices = backend.devices()?;
            status.label = Some(if let Some(uid) = &status.uid {
                let device = devices.into_iter().find(|d| &d.uid == uid).ok_or(
                    "Microphone disconnected. Choose another microphone or System Default.",
                )?;
                HostSentence::new("voice-mic")
                    .host(&HostText::from_host(device.name))
                    .into()
            } else {
                // Give the pill a provisional name while macOS asks for permission.
                let default = devices
                    .into_iter()
                    .find(|d| d.default)
                    .map(|d| HostText::from_host(d.name));
                overlay::pill_default_label(default.as_ref())
            });
            backend.start(status.uid.clone(), remaining, level.clone(), tx)
        };
        let handle = match start() {
            Ok(handle) => handle,
            Err(reason) => {
                self.failed(capture, reason, cx);
                return;
            }
        };
        self.serial += 1;
        let serial = self.serial;
        status.stream = serial;
        let queued = rx.clone();
        let events = cx.spawn(async move |owner, cx| {
            loop {
                let event = rx.recv().await.unwrap_or_else(|_| {
                    VoiceEvent::Failed("Microphone stopped. Try recording again.".into())
                });
                let event = match event {
                    VoiceEvent::Bound(name) => {
                        let updated = owner.update(cx, |state, cx| {
                            if state.serial == serial
                                && let Some(capture) = &mut state.capture
                                && capture.status.uid.is_none()
                            {
                                capture.bound(name, cx);
                            }
                        });
                        if updated.is_err() {
                            break;
                        }
                        continue;
                    }
                    // Audio counts whatever the stream was asked to do next. Only a change in
                    // save status needs a redraw, which the holder requests itself.
                    VoiceEvent::Samples(samples) => {
                        let heard = owner.update(cx, |state, cx| {
                            if state.serial == serial
                                && let Some(capture) = &mut state.capture
                            {
                                capture.hear(samples, cx);
                            }
                        });
                        if heard.is_err() {
                            break;
                        }
                        continue;
                    }
                    VoiceEvent::Ready => Report::Ready,
                    VoiceEvent::Finished { samples, capped } => {
                        Report::Finished { samples, capped }
                    }
                    VoiceEvent::Failed(reason) => Report::Failed(reason),
                };
                let finished = !matches!(event, Report::Ready);
                if window
                    .update(cx, |_, window, cx| {
                        let _ = owner.update(cx, |state, cx| {
                            if state.serial == serial {
                                state.event(event, &level, window, cx);
                            }
                        });
                    })
                    .is_err()
                    || finished
                {
                    break;
                }
            }
        });
        capture.stream = Some(Stream {
            handle,
            queued,
            _events: events,
        });
        redraw(status.target, cx);
        self.capture = Some(capture);
    }

    /// Only Ready from the current stream can turn the indicator green.
    /// A late Ready after stop has no effect, even during a device switch.
    fn event(&mut self, event: Report, level: &Level, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut capture) = self.capture.take() else {
            return;
        };
        let id = capture.status.target;
        redraw(id, cx);
        let surface = match Surface::shown(cx) {
            Some((surface, Some(_))) if surface.id() == id => Some(surface),
            _ => None,
        };
        match event {
            // The surface went away without anything having ended the
            // recording yet. Don't start listening for a hidden one.
            Report::Ready if surface.is_none() => {
                self.stop_and_keep(capture, Stopped::Switched, cx)
            }
            Report::Ready => {
                if capture.intent == Intent::Record {
                    capture.wait_timeout = None;
                    let prior = recordings::length(capture.recorded(cx));
                    capture.status.phase = Phase::Listening {
                        since: ticker::wall_now(cx) - prior,
                        level: level.clone(),
                    };
                }
                self.capture = Some(capture);
            }
            Report::Failed(reason) => self.failed(capture, reason, cx),
            Report::Finished { samples, capped } => {
                capture.stream = None;
                capture.hear(samples, cx);
                // The last buffer can fill the recording during a microphone switch or while Send
                // drains it. Only Send authorizes an upload.
                if capped && capture.intent != Intent::Send {
                    self.stop_and_keep(capture, Stopped::Microphone(Stopped::LIMIT.into()), cx);
                    return;
                }
                let Some(surface) = surface else {
                    self.stop_and_keep(capture, Stopped::Switched, cx);
                    return;
                };
                if capture.intent == Intent::Switch {
                    capture.intent = Intent::Record;
                    self.open(capture, window.window_handle(), cx);
                } else if let Some(id) = capture.recording {
                    // A paste could have taken the last attachment slot or Replace could have locked
                    // the chat. Check again at handoff and keep the recording with the reason.
                    if let Err(refusal) = surface.attach(id, capture.guard, window, cx) {
                        recordings::keep(id, refusal.stopped(), cx);
                    } else if capped {
                        self.message(
                            capture.status,
                            Phase::Note(
                                "10-minute limit reached. Preparing your recording for upload."
                                    .into(),
                            ),
                            cx,
                        );
                    }
                } else {
                    self.message(
                        capture.status,
                        Phase::Error(
                            "No audio recorded. Wait for Listening before speaking.".into(),
                        ),
                        cx,
                    );
                }
            }
        }
    }
}

/// The exact same notice is also the key for withdrawing it on confirmation.
fn disconnected_notice() -> Notice {
    Notice::VoiceInputFailed(
        "Recording discarded because the session disconnected. Record again after it reconnects."
            .into(),
    )
}

/// A lost connection turned out to be a suspended host. Correct the recording, or without one the notice.
fn explain_suspension(recording: Option<RecordingId>, cx: &mut App) {
    if let Some(id) = recording {
        recordings::explain_suspension(id, cx);
    } else {
        notices::withdraw(disconnected_notice(), cx);
        notices::post(suspended_notice(), cx);
    }
}

/// Shared by a host push that beats the detach and one that follows it.
fn suspended_notice() -> Notice {
    Notice::VoiceInputFailed(
        "Recording discarded because the host was suspended. Resume the host and record again."
            .into(),
    )
}

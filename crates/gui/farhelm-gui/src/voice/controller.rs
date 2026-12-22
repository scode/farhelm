//! The UI session owns one recording, including the wait for the last audio buffer.
//! The receiver belongs to that particular input stream. A switch waits for its
//! samples and starts another stream, while cancellation drops the receiver too.
//! The idle timer follows the whole recording. Only the explanation for
//! a lost recording can outlive it, while the host status catches up.

use std::time::{Duration, SystemTime};

use farhelm_proto::ui_channel::{
    HostStateView, HostView, PREFERENCES_KEY, Preferences, SessionRow,
};
use farhelm_proto::voice::{DEFAULT_VOICE_PREAMBLE, DEFAULT_VOICE_SHORTCUT};
use gpui::{
    AnyWindowHandle, App, Context, Entity, EntityId, Global, Subscription, Task, WeakEntity, Window,
};

use super::{Level, MAX_SAMPLES, Recording, SAMPLE_RATE, VoiceEvent, recorder, wav};
use crate::direct_agent::DirectAgentView;
use crate::notices::{self, Notice};
use crate::session_pane::SessionPane;
use crate::terminal::attached::{AttachedTerminal, VoiceGuard};
use crate::{session, ticker};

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

fn current(cx: &App) -> Option<Entity<Controller>> {
    Some(owner(cx)?.read(cx).voice.clone())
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

/// Re-resolve on completion. An entity kept alive by a parked session or
/// an old frame cannot receive the recording after the user switches away.
enum Surface {
    Terminal(Entity<AttachedTerminal>),
    Direct(Entity<DirectAgentView>),
}

/// One session row supplies both the destination and the host to keep awake.
struct Agent {
    key: String,
    host: i64,
}

impl Surface {
    /// Return the shown surface even for a shell so its own pill can
    /// explain the refusal. Only a known main agent surface supplies
    /// a session key and host for the activity hold.
    fn shown(cx: &App) -> Option<(Self, Option<Agent>)> {
        let pane = cx.try_global::<Route>()?.pane.upgrade()?;
        let (key, set) = pane.read(cx).voice_set(cx)?;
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

    /// What the terminal looked like just now, to compare with when the upload lands. A direct agent
    /// needs nothing from Send. It takes its own guard at the handoff and checks the live draft
    /// when the upload lands (R-27FD6).
    fn guard(&self, window: &Window, cx: &App) -> Option<VoiceGuard> {
        match self {
            Self::Terminal(t) => Some(t.read(cx).voice_guard(window, cx)),
            Self::Direct(_) => None,
        }
    }

    /// From here the ordinary attachment queue owns both the bytes and any error. `guard` is the
    /// terminal's snapshot from Send, or `None` if the recording ended without one.
    fn attach(
        self,
        samples: &[i16],
        preamble: String,
        guard: Option<VoiceGuard>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let bytes = wav(samples);
        let duration_ms = super::wav_duration_ms(samples.len());
        match self {
            Self::Terminal(t) => t.update(cx, |t, cx| {
                t.voice_attach(bytes, preamble, duration_ms, guard, window, cx)
            }),
            Self::Direct(d) => d.update(cx, |d, cx| {
                d.voice_attach(bytes, preamble, duration_ms, window, cx)
            }),
        }
    }
}

/// A view draws only the status naming its own entity. Meter updates never
/// notify the view directly, so the ticker controls redraw frequency.
#[derive(Clone)]
pub(crate) struct Status {
    pub target: EntityId,
    pub toggle: bool,
    /// Remember the gesture across microphone switches and preference changes.
    lone_modifier: bool,
    pub uid: Option<String>,
    /// Empty until we try to open an input. A refusal before then says
    /// nothing about whether the user's microphone is available.
    pub label: String,
    /// Gives a replacement stream its own meter even if Opening lasted less than a frame.
    pub stream: u64,
    pub phase: Phase,
}

impl Status {
    /// Only a hold on the initiating modifier can consume the next key.
    /// A failed switch keeps the recording around, but a retry resumes
    /// hands-free even if the original modifier is still down.
    pub(crate) fn cancel_hint(&self) -> bool {
        self.lone_modifier
            && !self.toggle
            && matches!(self.phase, Phase::Opening | Phase::Listening { .. })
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

/// While stored in Controller, a missing stream means that a failed switch
/// left earlier audio waiting for the user to choose an input or discard it.
struct Capture {
    /// Device enumeration can delay the first poll of the ticker task.
    /// Check the press time too so that delay cannot latch a long hold.
    pressed: SystemTime,
    status: Status,
    preamble: String,
    samples: Vec<i16>,
    intent: Intent,
    /// The terminal as it was when the user chose Send. The last buffer can take a while to arrive
    /// after the controls disappear, and anything typed in between must hold back Enter (R-D30DP).
    /// `None` until Send, and throughout for a direct agent.
    guard: Option<VoiceGuard>,
    stream: Option<Stream>,
    tap: Option<ticker::Deadline>,
    /// Each opening or pause gets one deadline. Switching starts it
    /// before the old input drains. Entering Listening cancels it.
    wait_timeout: Option<ticker::Deadline>,
    destination: Destination,
    // A stream can come and go several times while the same prompt is open.
    _activity: session::RecordingActivity,
}

/// The stream and the UI channel can report an outage in either order.
/// Keep just enough information to explain a discard after the audio and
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

struct Stream {
    handle: Box<dyn Recording>,
    _events: Task<()>,
}

/// Retirement drops both the native recording handle and its GPUI task.
/// Even an already queued callback checks the stream's identity.
#[derive(Default)]
pub(crate) struct Controller {
    capture: Option<Capture>,
    /// Before the session goes stale, only the stream can tell us it
    /// reconnected. Once stale, the row itself tells us when it's back.
    interrupted: Option<(Destination, Option<Subscription>)>,
    message: Option<(Status, ticker::Deadline)>,
    serial: u64,
}

pub(crate) fn status(cx: &App) -> Option<Status> {
    let controller = current(cx)?;
    let state = controller.read(cx);
    if let Some(capture) = &state.capture {
        return (capture.intent != Intent::Send).then(|| capture.status.clone());
    }
    state.message.as_ref().map(|(status, _)| status.clone())
}

/// Surface layout tests mount the editor without the session pane that routes microphone events.
/// Use the transient status slot to draw the hold hint or hands-free controls without a live stream.
#[cfg(test)]
pub(crate) fn show_listening(target: EntityId, held: bool, cx: &mut App) {
    let status = Status {
        target,
        toggle: !held,
        lone_modifier: true,
        uid: None,
        label: "Studio USB Microphone with a long device name".into(),
        stream: 1,
        phase: Phase::Listening {
            since: ticker::wall_now(cx),
            level: Level::default(),
        },
    };
    current(cx).unwrap().update(cx, |state, cx| {
        state.message = Some((status, ticker::after(Duration::from_secs(8), cx, |_| {})));
        App::notify(cx, target);
    });
}

/// Escape also discards the completed segments kept for a microphone retry.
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
    let Some((surface, agent)) = Surface::shown(cx) else {
        return false;
    };
    if !surface.focused(window, cx) {
        return false;
    }
    let status = Status {
        target: surface.id(),
        stream: 0,
        label: String::new(),
        toggle: false,
        lone_modifier,
        phase: Phase::Opening,
        uid: preference(cx, |p| p.voice_input_device_uid.clone()),
    };
    controller.update(cx, |state, cx| {
        state.message = None;
        let Some(Agent { key, host }) = agent else {
            state.message(
                status,
                Phase::Error(
                    "Voice dictation works only in the main tab of an agent session.".into(),
                ),
                cx,
            );
            return;
        };
        if let Err(reason) = surface.ready(window, cx) {
            state.message(status, Phase::Error(reason), cx);
            return;
        }
        state.interrupted = None;
        let destination = Destination {
            key,
            host,
            _watch: session::observe_current(cx, Controller::host_changed),
        };
        if destination.suspended(cx) || destination.stale(cx) {
            state.message(
                status,
                Phase::Error("Resume the host or reconnect before recording.".into()),
                cx,
            );
            return;
        }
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
                preamble,
                samples: Vec::new(),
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
            App::notify(cx, capture.status.target);
        } else {
            capture.send(window, cx);
        }
    });
}

/// The OS may deliver the matching key-up to another app. Only a completed
/// quick tap authorizes continuing to record in the background. A paused
/// recording waiting for another device is discarded on blur too.
pub(crate) fn blur(cx: &mut App) {
    if active(cx) && status(cx).is_some_and(|s| !s.toggle) {
        cancel(cx);
    }
}

/// Discard the samples, including any stop reply still in flight. This
/// must run before a session switch can park the old surface.
pub(crate) fn cancel(cx: &mut App) {
    discard(false, cx);
}

/// The pane cancels as soon as its row goes stale. A stream can get
/// there first, before the UI channel has any reason to show a card.
fn discard(lost_target: bool, cx: &mut App) {
    if let Some(c) = current(cx) {
        c.update(cx, |state, cx| {
            // Switching sessions drops the surface whose reattachment
            // would end this wait. The pane also calls cancel when the
            // selected row goes stale. Keep waiting in that case, since
            // the host can still tell us why that recording was lost.
            if let Some((destination, _)) = &state.interrupted
                && (crate::local_state::selected(cx).as_ref() != Some(&destination.key)
                    || !destination.stale(cx))
            {
                state.interrupted = None;
            }
            if let Some(capture) = state.capture.take() {
                let id = capture.status.target;
                App::notify(cx, id);
                let destination = capture.destination;
                if destination.suspended(cx) || destination.stale(cx) {
                    state.interrupt(destination, None, cx);
                } else if lost_target {
                    // The set or the surface is being updated. Read it
                    // only after the caller has put it back. The audio
                    // and activity hold still drop synchronously.
                    let owner = cx.weak_entity();
                    cx.defer(move |cx| {
                        let _ = owner.update(cx, |state, cx| {
                            if destination.suspended(cx) || destination.stale(cx) {
                                state.interrupt(destination, None, cx);
                            } else if let Some((surface, _)) = Surface::shown(cx)
                                && surface.id() == id
                                && let Some(recovery) = surface.watch_recovery(cx)
                            {
                                state.interrupt(destination, Some(recovery), cx);
                            }
                        });
                    });
                }
            }
            if let Some((status, _)) = state.message.take() {
                App::notify(cx, status.target);
            }
        });
    }
}

/// A background terminal can detach too. It must leave the shown one alone.
pub(crate) fn cancel_target(id: EntityId, cx: &mut App) {
    if current(cx).is_some_and(|c| {
        c.read(cx)
            .capture
            .as_ref()
            .is_some_and(|v| v.status.target == id)
    }) {
        discard(true, cx);
    }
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
/// gesture. Resume paused audio only on its original surface. If we can't
/// resolve it, leave the paused recording and its original deadline alone.
/// Target loss has its own cancellation path.
pub(crate) fn switch(uid: Option<String>, cx: &mut App) {
    if let Some(c) = current(cx) {
        c.update(cx, |state, cx| {
            if let Some(mut capture) = state.capture.take() {
                if capture.stream.is_some() {
                    if capture.intent != Intent::Send && capture.status.uid != uid {
                        capture.status.uid = uid;
                        // Opening includes draining the old stream. Its final
                        // buffer mustn't start a second ten-minute wait.
                        capture.wait_timeout = Some(wait_deadline(cx));
                        capture.stop(Intent::Switch, cx);
                    }
                } else if let Some((surface, Some(_))) = Surface::shown(cx)
                    && surface.id() == capture.status.target
                    && let Some(route) = cx.try_global::<Route>()
                {
                    // A release during the error must neither send partial
                    // audio nor leave a hold waiting for a second release.
                    capture.status.toggle = true;
                    capture.status.phase = Phase::Opening;
                    capture.wait_timeout = None;
                    capture.status.uid = uid;
                    state.open(capture, route.window, cx);
                    return;
                }
                state.capture = Some(capture);
            } else if let Some((status, _)) = state.message.take() {
                App::notify(cx, status.target);
            }
        });
    }
}

/// Each wait owns its cancellation through Capture. Replacing or dropping
/// the deadline cancels the callback even if a later recording uses the
/// same surface. The wait can also span a change of stream serial.
fn wait_deadline(cx: &mut Context<Controller>) -> ticker::Deadline {
    let owner = cx.weak_entity();
    ticker::after(NON_LISTENING_TIMEOUT, cx, move |cx| {
        let _ = owner.update(cx, |state, cx| {
            let Some(capture) = state.capture.take() else {
                return;
            };
            let message = if capture.stream.is_none() {
                "Recording discarded after 10 minutes waiting for a replacement microphone. Choose a microphone and record again."
            } else {
                "Recording discarded because the microphone wasn't ready after 10 minutes. Check microphone access in macOS or choose another input and record again."
            };
            App::notify(cx, capture.status.target);
            // Release the activity hold and discard the native stream before
            // posting. A hands-free user may be away longer than the pill's
            // eight seconds, so leave a notice they can read on return.
            drop(capture);
            notices::post(Notice::VoiceInputFailed(message.into()), cx);
        });
    })
}

impl Capture {
    /// Every way for the user to send comes through here, so each one takes the terminal's snapshot
    /// before asking the recorder for its last buffer. `window` must be the pane's own, where the
    /// terminal's dialogs open. A second Send keeps the first snapshot. Paused audio has no stream
    /// to stop and stays paused, so it takes no snapshot either.
    fn send(&mut self, window: &Window, cx: &mut App) {
        if self.stream.is_none() {
            return;
        }
        if self.guard.is_none() {
            self.guard = Surface::shown(cx)
                .filter(|(surface, _)| surface.id() == self.status.target)
                .and_then(|(surface, _)| surface.guard(window, cx));
        }
        self.stop(Intent::Send, cx);
    }

    /// Use [`Capture::send`] to send. On its own this takes no snapshot of the terminal.
    ///
    /// Send wins over a switch already draining its final buffer. In either
    /// order each native stream gets exactly one stop request. Keep any
    /// opening deadline until completion. A blocked native start can't
    /// observe the stop request, even after the controls disappear.
    fn stop(&mut self, intent: Intent, cx: &mut App) {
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
        cx.notify(self.status.target);
    }
}

impl Controller {
    /// The unavailable card hides the recording pill. Use a window
    /// notice so the user can still tell what happened to the audio.
    fn interrupt(
        &mut self,
        destination: Destination,
        recovery: Option<Subscription>,
        cx: &mut Context<Self>,
    ) {
        if destination.suspended(cx) {
            notices::post(suspended_notice(), cx);
        } else {
            notices::post(disconnected_notice(), cx);
            if crate::local_state::selected(cx).as_ref() == Some(&destination.key) {
                self.interrupted = Some((destination, recovery));
            }
        }
    }

    /// A host update alone can end the recording. If the stream or
    /// stale row arrived first, refine the existing notice only during
    /// that outage, and respect a dismissal.
    fn host_changed(&mut self, cx: &mut Context<Self>) {
        if self
            .capture
            .as_ref()
            .is_some_and(|c| c.destination.suspended(cx) || c.destination.stale(cx))
            && let Some(capture) = self.capture.take()
        {
            App::notify(cx, capture.status.target);
            self.interrupt(capture.destination, None, cx);
        }
        let Some((destination, recovery)) = &mut self.interrupted else {
            return;
        };
        if destination.suspended(cx) {
            self.interrupted = None;
            if notices::posted(cx).contains(&disconnected_notice()) {
                notices::withdraw(disconnected_notice(), cx);
                notices::post(suspended_notice(), cx);
            }
        } else if destination.stale(cx) {
            // From here the row going fresh is enough evidence of
            // recovery, even if the user has closed the old terminal.
            *recovery = None;
        } else if recovery.is_none() {
            self.interrupted = None;
        }
    }

    /// Only completed segments can be recovered. A failed stream supplies
    /// no samples, and a failed first start leaves no recording to resume.
    /// Keep a partial recording off the upload path until an explicit retry.
    /// The user gets a full ten minutes to choose a replacement input.
    /// A failure can mean macOS couldn't confirm shutdown. Describe what
    /// happened to the recording without claiming the microphone is off.
    fn failed(&mut self, mut capture: Capture, reason: String, cx: &mut Context<Self>) {
        if capture.samples.is_empty() {
            self.message(capture.status, Phase::Error(reason), cx);
            return;
        }
        capture.stream = None;
        capture.tap = None;
        capture.wait_timeout = Some(wait_deadline(cx));
        capture.intent = Intent::Record;
        // Resuming starts a new take. Its own Send, or the ten-minute limit, decides what counts as
        // intervening input, so whatever the user types while it's paused must not hold back Enter.
        capture.guard = None;
        capture.status.toggle = false;
        capture.status.phase = Phase::Error(format!(
            "{reason} Recording paused. Choose a microphone to continue with your earlier audio, or press Escape to discard it."
        ));
        App::notify(cx, capture.status.target);
        self.capture = Some(capture);
    }

    /// Keep errors on the affected surface briefly, without keeping the
    /// microphone or the Escape binding alive for the message's lifetime.
    fn message(&mut self, mut status: Status, phase: Phase, cx: &mut Context<Self>) {
        status.phase = phase;
        status.toggle = false;
        let owner = cx.weak_entity();
        let expire = ticker::after(Duration::from_secs(8), cx, move |cx| {
            let _ = owner.update(cx, |state, cx| {
                if let Some((status, _)) = state.message.take() {
                    App::notify(cx, status.target);
                }
            });
        });
        App::notify(cx, status.target);
        self.message = Some((status, expire));
    }

    /// Re-enumerate for every segment. A pinned input is an explicit choice,
    /// even if the system would happily start another input in its place.
    /// A switch starts a new receiver with only the remaining sample budget.
    /// Keep the switch's deadline so draining the old stream counts too.
    fn open(&mut self, mut capture: Capture, window: AnyWindowHandle, cx: &mut Context<Self>) {
        capture
            .wait_timeout
            .get_or_insert_with(|| wait_deadline(cx));
        let (tx, rx) = super::events(cx);
        let level = Level::default();
        let status = &mut capture.status;
        status.label = "Unavailable".into();
        let start = || {
            let backend = recorder(cx).ok_or("Voice dictation is unavailable.")?;
            let devices = backend.devices()?;
            status.label = if let Some(uid) = &status.uid {
                let device = devices.into_iter().find(|d| &d.uid == uid).ok_or(
                    "Microphone disconnected. Choose another microphone or System Default.",
                )?;
                crate::host_text::HostSentence::new("voice-mic")
                    .host(&crate::host_text::HostText::from_host(device.name))
                    .accessible_name()
                    .to_string()
            } else {
                "System Default".into()
            };
            backend.start(
                status.uid.clone(),
                MAX_SAMPLES - capture.samples.len(),
                level.clone(),
                tx,
            )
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
        let events = cx.spawn(async move |owner, cx| {
            loop {
                let event = rx.recv().await.unwrap_or_else(|_| {
                    VoiceEvent::Failed("Microphone stopped. Try recording again.".into())
                });
                let finished = !matches!(event, VoiceEvent::Ready);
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
            _events: events,
        });
        App::notify(cx, status.target);
        self.capture = Some(capture);
    }

    /// Only Ready from the current stream can turn the indicator green.
    /// A late Ready after stop has no effect, even during a device switch.
    fn event(
        &mut self,
        event: VoiceEvent,
        level: &Level,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut capture) = self.capture.take() else {
            return;
        };
        let id = capture.status.target;
        App::notify(cx, id);
        let Some((surface, Some(_))) = Surface::shown(cx) else {
            return;
        };
        if surface.id() != id {
            return;
        }
        match event {
            VoiceEvent::Ready => {
                if capture.intent == Intent::Record {
                    capture.wait_timeout = None;
                    let prior = Duration::from_secs_f64(
                        capture.samples.len() as f64 / f64::from(SAMPLE_RATE),
                    );
                    capture.status.phase = Phase::Listening {
                        since: ticker::wall_now(cx) - prior,
                        level: level.clone(),
                    };
                }
                self.capture = Some(capture);
            }
            VoiceEvent::Failed(reason) => self.failed(capture, reason, cx),
            VoiceEvent::Finished { samples, capped } => {
                capture.stream = None;
                if capture.samples.is_empty() {
                    capture.samples = samples;
                } else {
                    capture.samples.extend(samples);
                }
                if capture.intent == Intent::Switch && !capped {
                    capture.intent = Intent::Record;
                    self.open(capture, window.window_handle(), cx);
                } else if capture.samples.is_empty() {
                    self.message(
                        capture.status,
                        Phase::Error(
                            "No audio recorded. Wait for Listening before speaking.".into(),
                        ),
                        cx,
                    );
                } else {
                    if capped {
                        self.message(
                            capture.status,
                            Phase::Note(
                                "10-minute limit reached. Preparing your recording for upload."
                                    .into(),
                            ),
                            cx,
                        );
                    }
                    // A paste could have taken the last attachment slot.
                    // Let the queue explain a refusal at this point, since
                    // the preflight advice applies only before recording.
                    surface.attach(
                        &capture.samples,
                        capture.preamble,
                        capture.guard,
                        window,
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

/// Shared by a host push that beats the detach and one that follows it.
fn suspended_notice() -> Notice {
    Notice::VoiceInputFailed(
        "Recording discarded because the host was suspended. Resume the host and record again."
            .into(),
    )
}

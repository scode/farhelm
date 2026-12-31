//! The one owner of dictated speech that hasn't been delivered.
//!
//! Kept speech outlives the microphone, the controller, the terminal or chat view and the helm connection (R-3J7J9), so
//! none of them can own the samples. The controller only names its recording by [`RecordingId`], and a session's bar
//! looks recordings up by session key.
//!
//! A recording is being recorded (no reason to stop yet), kept, or on its way to an agent. The upload belongs here too,
//! so that leaving the view that sent it doesn't lose the speech. The attachment queue
//! ([`crate::terminal::attachments`]) gives the recording a turn only while that view is attached. It can outlive
//! the view for ordinary files, but only the sending view can deliver the prompt ([`delivered`]). Leaving before
//! the recording's turn starts its upload without a queue ([`upload_unattended`]).
//!
//! Nothing here sends a recording by itself.
//!
//! The samples are in memory for as long as the recording exists. The copy on disk is there for a quit or a crash, so
//! it's written as the audio arrives. Quit waits only for outstanding removals (R-PHJV3, R-37E83). A disk that refuses
//! a save costs only that protection. The recording goes on, and its bar says that quitting loses it.

use std::collections::HashSet;
use std::fmt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use farhelm_helm_client::{TransferError, Transfers, UploadOutcome};
use gpui::{App, AppContext as _, Context, Entity, Global, Subscription, Task, WeakEntity};
use uuid::Uuid;

use super::files::{Change, Description, Folder, Found, HostCopy, Stopped, Undelivered};
use super::{MAX_SAMPLES, SAMPLE_RATE};
use crate::notices::{self, Notice};
use crate::terminal::attachments::{self, Attachments};
use crate::ticker;

/// The user believes this speech is gone, or was delivered. They need to know that a copy is still there and will come
/// back. Nothing tries again (R-DCCV6).
const NOT_DELETED: &str = "Farhelm couldn't delete a voice recording from this computer. It will be offered again the next time Farhelm starts.";

/// Why an upload didn't happen that was still waiting its turn. Written when it joins the queue, for a quit.
const CLOSED_FIRST: &str = "Farhelm closed before the upload started.";
/// The same for a connection reset.
const DISCONNECTED_FIRST: &str = "Farhelm disconnected before the upload started.";
/// The error behind it is technical and means nothing to the user. The log has it.
const NOT_REACHED: &str = "the request did not reach the helm";

/// Names a recording across switches, continuations and restarts. Random, so it can also name its files.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct RecordingId(Uuid);

#[cfg(test)]
impl RecordingId {
    /// For notices drawn without a recording behind them.
    pub(super) fn sample(number: u128) -> Self {
        Self(Uuid::from_u128(number))
    }
}

/// For element IDs. Never shown.
impl fmt::Display for RecordingId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// What the controller knows about a recording before it has any audio.
#[derive(Clone)]
pub(crate) struct Subject {
    pub session: String,
    pub title: String,
    pub preamble: String,
}

struct Recording {
    id: Uuid,
    description: Description,
    samples: Vec<i16>,
    /// Whether everything recorded so far is on disk, or on its way there without a reported problem.
    saved: bool,
    /// Has a place in the waiting order. Continue reserves that place while the pill hides the bar.
    /// Send gives it up, since the user can already be looking at the next recording if this one comes back.
    placed: bool,
    /// The user hid this stop's notice. The first failed save clears that choice. In memory only,
    /// so the next start shows the notice again.
    dismissed: bool,
    /// Its reason is still news, for [`Kept::announce`]. Set by every stop and cleared by [`dictating_again`].
    news: bool,
    /// From a Send until it is delivered or kept again.
    upload: Option<Upload>,
}

/// A recording on its way to an agent. Dropping this abandons the request.
struct Upload {
    /// Whether the request went out, after which a cut leaves its outcome unknown.
    started: bool,
    /// Why nobody will type the prompt, should the view be gone by the time the host has the file.
    left: Undelivered,
    /// `None` while other uploads of the same view go first.
    _task: Option<Task<()>>,
}

impl Recording {
    /// Why it waits for the user. `None` while it's being recorded or uploaded, when there is nothing to decide.
    fn waiting(&self) -> Option<&Stopped> {
        self.description
            .stopped
            .as_ref()
            .filter(|_| self.upload.is_none())
    }

    /// Whether its session's host may have the audio already without having confirmed it, from any Send so far.
    fn maybe_uploaded(&self) -> bool {
        let description = &self.description;
        description.maybe_uploaded
            || description
                .stopped
                .as_ref()
                .is_some_and(Stopped::may_be_uploaded)
    }

    /// Its path on the host of the session it belongs to now.
    fn landed(&self) -> Option<&str> {
        let copy = self.description.uploaded.as_ref()?;
        (copy.session == self.description.session).then_some(copy.path.as_str())
    }
}

/// A kept recording as the window notice needs it, copied so that working out the notices borrows nothing.
pub(crate) struct Waiting {
    pub id: RecordingId,
    pub session: String,
    pub title: String,
    pub reason: Stopped,
    /// Part of the audio may have been missing when the recording was read back.
    pub incomplete: bool,
    /// Another Send may add a second copy on the host.
    pub maybe_uploaded: bool,
    pub length: Duration,
    pub saved: bool,
    pub dismissed: bool,
    /// See [`Description::gone`].
    pub gone: bool,
}

/// What a kept recording's bar shows, copied so that drawing borrows nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Kept {
    pub id: RecordingId,
    /// `None` while it uploads. Then there is nothing to decide, so the bar has no buttons.
    pub reason: Option<Stopped>,
    /// A possible gap in recovered audio, independent of whether saving works now.
    pub incomplete: bool,
    /// Another Send may add a second copy on the host.
    pub maybe_uploaded: bool,
    pub length: Duration,
    /// How many recordings wait at this session, including the one shown if it waits.
    pub count: usize,
    /// How many more of this session's recordings are uploading behind the one shown.
    pub uploading: usize,
    /// Other recordings in this session that quitting would lose. Include uploads since Quit interrupts them.
    pub unsaved_others: usize,
    pub saved: bool,
    /// At ten minutes there is nothing left to add, so Continue would only fail.
    pub full: bool,
    /// Tell a screen reader the reason when the bar appears. Not once the user has dictated again at this session: the
    /// bar comes back after that, and "Not sent" right after a Send would sound like the new prompt's fate.
    pub announce: bool,
}

/// Views observe this entity for changes to a bar or an indicator, including the first failed save.
/// Receiving another buffer alone is no reason to redraw a terminal (R-22S1P).
pub(crate) struct Recordings {
    /// Waiting order. A continuation without Send keeps its place. See [`Self::place`].
    all: Vec<Recording>,
    /// `None` keeps recordings in memory only, when the host has no folder to give.
    writes: Option<async_channel::Sender<(Uuid, Change)>>,
    removals: Arc<Mutex<Removals>>,
    _writer: Option<Task<()>>,
    _reports: Option<Task<()>>,
    /// Farhelm is closing ([`quit`]).
    quitting: bool,
}

struct Holder(Entity<Recordings>);
impl Global for Holder {}

/// Install the holder without a folder. [`open`] supplies it once the host's is known.
pub(crate) fn install(cx: &mut App) {
    let recordings = cx.new(|_| Recordings {
        all: Vec::new(),
        writes: None,
        removals: Arc::default(),
        _writer: None,
        _reports: None,
        quitting: false,
    });
    cx.set_global(Holder(recordings));
}

fn holder(cx: &App) -> Option<Entity<Recordings>> {
    crate::bootstrap::installed::<Holder>(cx).map(|holder| holder.0.clone())
}

/// Offer what an earlier run left in `folder` and save new recordings there from now on.
pub(crate) fn open(folder: PathBuf, cx: &mut App) {
    if let Some(recordings) = holder(cx) {
        recordings.update(cx, |recordings, cx| recordings.open(Folder(folder), cx));
    }
}

/// Redraw `view` whenever a recording is kept, continued, delivered, thrown away or first fails to save.
/// The view decides by session key whether that's any of its business.
pub(crate) fn watch<T: 'static>(cx: &mut Context<T>) -> Option<Subscription> {
    observe(cx, |_, cx| cx.notify())
}

/// Call `changed` for the same transitions as [`watch`], including the first failed save.
pub(crate) fn observe<T: 'static>(
    cx: &mut Context<T>,
    mut changed: impl FnMut(&mut T, &mut Context<T>) + 'static,
) -> Option<Subscription> {
    let recordings = holder(cx)?;
    Some(cx.observe(&recordings, move |view, _, cx| changed(view, cx)))
}

/// The first audio of a new prompt. There is no recording before this, so a microphone that never delivered anything
/// leaves nothing behind.
pub(crate) fn begin(subject: Subject, samples: Vec<i16>, cx: &mut App) -> Option<RecordingId> {
    let started_at = ticker::wall_now(cx)
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let id = Uuid::new_v4();
    holder(cx)?.update(cx, |recordings, cx| {
        let Subject {
            session,
            title,
            preamble,
        } = subject;
        let description = Description::new(session, title, preamble, started_at);
        let saved = recordings.write(id, Change::Describe(description.clone()));
        recordings.all.push(Recording {
            id,
            description,
            samples: Vec::new(),
            saved,
            placed: false,
            dismissed: false,
            news: true,
            upload: None,
        });
        recordings.append(id, samples);
        // Without a folder no writer will report the failure. Warn on the first audio, even if the meter is idle.
        if !saved {
            cx.notify();
        }
    });
    Some(RecordingId(id))
}

/// A recording of six seconds that has just ended at `session`, and the file a Send of it uploads. For tests of what
/// comes after the microphone.
#[cfg(test)]
pub(crate) fn six_seconds(session: &str, preamble: &str, cx: &mut App) -> (RecordingId, Vec<u8>) {
    let samples = vec![0; 6 * SAMPLE_RATE as usize];
    let wav = super::wav(&samples);
    let subject = Subject {
        session: session.into(),
        title: String::new(),
        preamble: preamble.into(),
    };
    (begin(subject, samples, cx).unwrap(), wav)
}

/// Where a host has the recording, which decides whether the next Send uploads.
#[cfg(test)]
pub(crate) fn host_path(id: RecordingId, cx: &App) -> Option<String> {
    let recordings = holder(cx)?;
    Some(recordings.read(cx).get(id.0)?.landed()?.to_owned())
}

/// More audio for a recording that is under way.
pub(crate) fn append(id: RecordingId, samples: Vec<i16>, cx: &mut App) {
    if let Some(recordings) = holder(cx) {
        recordings.update(cx, |recordings, _| recordings.append(id.0, samples));
    }
}

/// How much of the ten minutes a recording has used, in samples.
pub(crate) fn recorded(id: RecordingId, cx: &App) -> usize {
    holder(cx)
        .and_then(|recordings| Some(recordings.read(cx).get(id.0)?.samples.len()))
        .unwrap_or_default()
}

/// The recording stopped without being sent. Offer it at its session, with the reason.
pub(crate) fn keep(id: RecordingId, reason: Stopped, cx: &mut App) {
    change(id, cx, |recording| {
        recording.description.stopped = Some(reason);
        recording.dismissed = false;
        recording.upload = None;
    });
}

/// The user pressed the shortcut to dictate at `session`, whatever comes of it. What still waits there is old news from
/// now on ([`Kept::announce`]).
pub(crate) fn dictating_again(session: &str, cx: &mut App) {
    if let Some(recordings) = holder(cx) {
        recordings.update(cx, |recordings, _| {
            for recording in &mut recordings.all {
                if recording.description.session == session {
                    recording.news = false;
                }
            }
        });
    }
}

/// What an agent's prompt needs besides the audio.
pub(crate) struct Prompt {
    pub preamble: String,
    pub duration_ms: u64,
}

/// Send hides the pill before the microphone closes. Release a continuation's place now, since a microphone
/// failure can bring it back without ever reaching [`sending`].
pub(super) fn closing_for_send(id: RecordingId, cx: &mut App) {
    change(id, cx, |recording| recording.placed = false);
}

/// The user sent it to `session`, titled `title`, whose attachment queue has taken it. The recording belongs to that
/// session from now on, so if this fails, it waits where the user sent it.
pub(crate) fn sending(
    id: RecordingId,
    session: &str,
    title: Option<&str>,
    cx: &mut App,
) -> Option<Prompt> {
    change(id, cx, |recording| {
        // The reason goes now, and what it said about the host's copy must not go with it.
        let maybe_uploaded = recording.maybe_uploaded();
        let description = &mut recording.description;
        if description.session != session {
            description.session = session.to_owned();
            description.title = title.unwrap_or_default().to_owned();
            description.gone = false;
            // That copy would be with the other session.
            description.maybe_uploaded = false;
        } else {
            description.maybe_uploaded = maybe_uploaded;
        }
        // A copy that is already there makes the last reason as true after a quit as it is now.
        if recording.landed().is_none() {
            recording.description.stopped = Some(Stopped::UploadRefused(CLOSED_FIRST.into()));
        }
        recording.dismissed = false;
        recording.placed = false;
        recording.upload = Some(Upload {
            started: false,
            left: Undelivered::Switched,
            _task: None,
        });
        Prompt {
            preamble: recording.description.preamble.clone(),
            duration_ms: super::wav_duration_ms(recording.samples.len()),
        }
    })
}

/// It's this recording's turn in `queue`. Upload it as `filename`, unless its session's host has it already,
/// and tell the queue how that ended ([`Attachments::recording_ended`]).
///
/// The view can go away meanwhile, or decide not to type the prompt. The recording is kept in either case, and never
/// uploaded again without another Send.
///
/// `false` if the Send has been taken back since ([`cut_uploads`]). Then nothing starts, and the queue moves on.
pub(crate) fn upload(
    id: RecordingId,
    filename: String,
    transfers: Option<Transfers>,
    queue: WeakEntity<Attachments>,
    cx: &mut App,
) -> bool {
    start(id, filename, transfers, Some(queue), cx)
}

/// The user pressed Send and then left, for the reason `left`, before the recording's turn came or before the
/// microphone had handed over its last audio. Finish what they asked for as far as it's safe: get the file to the
/// session's host, and let the recording wait there with its path (R-D30DP). No queue orders it, since nothing gets
/// typed when it lands.
///
/// Farhelm closing drops the views too, and that isn't the user leaving one. Then nothing starts, and the recording
/// stays for the next start.
pub(crate) fn upload_unattended(
    id: RecordingId,
    filename: String,
    transfers: Option<Transfers>,
    left: Undelivered,
    cx: &mut App,
) {
    let Some(session) = change(id, cx, |recording| recording.description.session.clone()) else {
        return;
    };
    // Its session doesn't change, so neither does its title.
    if sending(id, &session, None, cx).is_none() {
        return;
    }
    if quitting(cx) {
        change(id, cx, |recording| recording.upload = None);
    } else {
        leave(id, left, cx);
        start(id, filename, transfers, None, cx);
    }
}

/// Upload the recording for `queue`, or for nobody. Then its session keeps it with the file's path until the next Send.
/// Returns what [`upload`] does.
fn start(
    id: RecordingId,
    filename: String,
    transfers: Option<Transfers>,
    queue: Option<WeakEntity<Attachments>>,
    cx: &mut App,
) -> bool {
    let Some(holder) = holder(cx) else {
        return false;
    };
    holder.update(cx, |recordings, cx| {
        let Some(recording) = recordings.get(id.0).filter(|r| r.upload.is_some()) else {
            return false;
        };
        let session = recording.description.session.clone();
        let transfer = match (recording.landed(), transfers) {
            (Some(path), _) => Err(Ok(path.to_owned())),
            (None, None) => Err(Err(attachments::no_helm_client())),
            (None, Some(transfers)) => {
                Ok(transfers.upload_bytes(&session, super::wav(&recording.samples), &filename))
            }
        };
        let started = transfer.is_ok();
        let task = cx.spawn(async move |this, cx| {
            let result = match transfer {
                Ok(transfer) => transfer.await,
                Err(known) => known,
            };
            let landed = result.as_ref().ok().cloned();
            let ended = this.update(cx, |recordings, cx| {
                recordings.upload_ended(id.0, session, result, cx);
            });
            if ended.is_err() {
                return;
            }
            // The queue can outlive the view that sent this recording and already be on another item.
            // If it still has this recording, the view's subscriber answers before the update returns.
            if let Some(queue) = queue {
                let _ = queue.update(cx, |queue, cx| queue.recording_ended(id, landed, cx));
            }
            // Nobody did: the view is gone. By now the reason says so.
            let _ = this.update(cx, |recordings, cx| {
                if recordings.get(id.0).is_some_and(|r| r.upload.is_some()) {
                    recordings.change(id.0, cx, |recording| recording.upload = None);
                }
            });
        });
        recordings.change(id.0, cx, |recording| {
            if started {
                recording.description.stopped = Some(Stopped::UploadUnknown);
            }
            if let Some(upload) = &mut recording.upload {
                upload.started = started;
                upload._task = Some(task);
            }
        });
        true
    })
}

/// The view that would have typed the prompt goes away because of `left`. The upload goes on without it.
pub(crate) fn leave(id: RecordingId, left: Undelivered, cx: &mut App) {
    if let Some(recordings) = holder(cx) {
        recordings.update(cx, |recordings, _| {
            if let Some(upload) = recordings.get_mut(id.0).and_then(|r| r.upload.as_mut()) {
                upload.left = left;
            }
        });
    }
}

/// The host has the file and the prompt is in the terminal or the chat draft. From here on it's the agent's, and the
/// local copy goes.
pub(crate) fn delivered(id: RecordingId, cx: &mut App) {
    take(id, cx);
}

/// The view that sent it can't or mustn't type the prompt. Only a new Send tries again (R-D30DP). Does nothing for a
/// recording that no longer is on its way, so a late answer can't replace a truer reason.
pub(crate) fn not_sent(id: RecordingId, why: Undelivered, cx: &mut App) {
    not_sent_stopped(id, Stopped::NotSent(why), cx);
}

/// Replace has no tag in [`Undelivered`]. Keep its reason under the same late-answer guard
/// and leave the uploaded path intact so a new Send can use it (R-27FD6).
pub(crate) fn not_sent_stopped(id: RecordingId, why: Stopped, cx: &mut App) {
    if uploading(id, cx) {
        keep(id, why, cx);
    }
}

/// Whether a Send of this recording is still under way.
pub(crate) fn uploading(id: RecordingId, cx: &App) -> bool {
    holder(cx).is_some_and(|recordings| {
        recordings
            .read(cx)
            .get(id.0)
            .is_some_and(|recording| recording.upload.is_some())
    })
}

/// Farhelm is about to close. Quitting interrupts uploads (R-W5BYY), so releasing the views from here on must not start
/// any ([`upload_unattended`]). A delivery already underway can still reach the holder before the quit handler
/// closes the queue.
pub(crate) fn quit(cx: &mut App) {
    if let Some(recordings) = holder(cx) {
        recordings.update(cx, |recordings, _| recordings.quitting = true);
    }
}

pub(crate) fn quitting(cx: &App) -> bool {
    holder(cx).is_some_and(|recordings| recordings.read(cx).quitting)
}

/// Wait for queued removals to finish or fail. With none pending the future is ready immediately.
/// The writer drops saves queued after the last removal.
///
/// Close the queue only in the quit handler. A delivery can still arrive between the main window closing
/// (which calls [`quit`]) and this point. GPUI gives the writer up to 200 ms and won't run foreground tasks
/// meanwhile, so wait for the writer itself, never for its reports or for an upload.
pub(crate) fn finish_deletions_on_quit(cx: &mut App) -> impl Future<Output = ()> + use<> {
    quit(cx);
    let writer = holder(cx).and_then(|holder| {
        holder.update(cx, |recordings, _| {
            recordings.writes.as_ref()?.close();
            if removals(&recordings.removals).pending_removals == 0 {
                return None;
            }
            recordings._writer.take()
        })
    });
    async move {
        if let Some(writer) = writer {
            writer.await;
        }
    }
}

/// The connection to the helm was reset, which ends every upload (R-6YTCT). Keep the recordings, and send none of them
/// again: whether a second copy is worth it is the user's call.
pub(crate) fn cut_uploads(cx: &mut App) {
    if let Some(recordings) = holder(cx) {
        recordings.update(cx, |recordings, cx| {
            let cut: Vec<Uuid> = recordings
                .all
                .iter()
                .filter(|recording| recording.upload.is_some())
                .map(|recording| recording.id)
                .collect();
            for id in cut {
                recordings.change(id, cx, |recording| {
                    let started = recording.upload.take().is_some_and(|upload| upload.started);
                    if recording.landed().is_some() {
                        recording.description.stopped =
                            Some(Stopped::NotSent(Undelivered::Disconnected));
                    } else if !started {
                        recording.description.stopped =
                            Some(Stopped::UploadRefused(DISCONNECTED_FIRST.into()));
                    }
                });
            }
        });
    }
}

/// What Cancel can restore. The samples themselves stay in the holder. Keep only the parts of the description
/// that continuing can replace, so that a title change or a warning about missing audio survives cancellation.
pub(crate) struct Continuation {
    samples: usize,
    reason: Stopped,
    uploaded: Option<HostCopy>,
    maybe_uploaded: bool,
}

/// Give the controller the earlier stop before the bar gives way to the recording indicator.
pub(crate) fn resume(id: RecordingId, cx: &mut App) -> Option<Continuation> {
    change(id, cx, |recording| {
        let before = Continuation {
            samples: recording.samples.len(),
            reason: recording.waiting()?.clone(),
            uploaded: recording.description.uploaded.clone(),
            maybe_uploaded: recording.description.maybe_uploaded,
        };
        recording.description.maybe_uploaded = recording.maybe_uploaded();
        recording.description.stopped = None;
        Some(before)
    })?
}

/// Cancel is a new stop, including for a notice the user hid. Restore the samples and description together
/// so the writer can't publish a host path for the original audio before it has removed the new part.
pub(super) fn revert(id: RecordingId, before: Continuation, cx: &mut App) {
    if let Some(holder) = holder(cx) {
        holder.update(cx, |recordings, cx| {
            let Some(index) = recordings.all.iter().position(|r| r.id == id.0) else {
                return;
            };
            let recording = &mut recordings.all[index];
            recording.samples.truncate(before.samples);
            recording.description.stopped = Some(before.reason);
            recording.description.uploaded = before.uploaded;
            recording.description.maybe_uploaded = before.maybe_uploaded;
            recording.dismissed = false;
            recording.news = true;
            let description = recording.description.clone();
            recordings.place(index);
            recordings.write(
                id.0,
                Change::Revert {
                    samples: before.samples,
                    description,
                },
            );
            cx.notify();
        });
    }
}

fn change<R>(id: RecordingId, cx: &mut App, change: impl FnOnce(&mut Recording) -> R) -> Option<R> {
    holder(cx)?.update(cx, |recordings, cx| recordings.change(id.0, cx, change))
}

/// The session of a recording that was cut off turned out to be on a suspended host. Say so instead of only that it
/// disconnected, without bringing back a notice the user has dismissed.
pub(crate) fn explain_suspension(id: RecordingId, cx: &mut App) {
    if stopped(id, cx) == Some(Stopped::Disconnected) {
        change(id, cx, |recording| {
            recording.description.stopped = Some(Stopped::Suspended);
        });
    }
}

/// The session list has a row for the recording's session. Remember the title, for a notice after the session is gone.
pub(crate) fn session_listed(id: RecordingId, title: &str, cx: &mut App) {
    change(id, cx, |recording| {
        recording.description.title = title.to_owned();
        recording.description.gone = false;
    });
}

/// The session list proved that the recording's session is gone.
pub(crate) fn session_gone(id: RecordingId, cx: &mut App) {
    change(id, cx, |recording| recording.description.gone = true);
}

/// Hide the notice until the recording stops again, saving it first fails or Farhelm restarts.
/// The recording stays. If its session goes away, the notice is the only way back and can't be hidden.
/// A failed write can reach the holder before the window redraws. In that interval even a press
/// on the last frame shown would hide a warning the user hasn't seen.
pub(crate) fn dismiss(id: RecordingId, shown_saved: bool, cx: &mut App) {
    change(id, cx, |recording| {
        if recording.saved == shown_saved {
            recording.dismissed = true;
        }
    });
}

/// Let a test deliver the writer's first failure before GPUI gets a chance to redraw.
#[cfg(test)]
pub(crate) fn report_save_failure(id: RecordingId, cx: &mut App) {
    holder(cx)
        .unwrap()
        .update(cx, |holder, cx| holder.not_saved(id.0, cx));
}

/// The user pressed Discard on a kept recording. The button can be a frame behind a Send or a Continue, so this does
/// nothing unless the recording still waits: one on its way would never give up its place in the upload queue, and one
/// being added to would lose what the user says next without a word.
pub(crate) fn discard(id: RecordingId, cx: &mut App) {
    if stopped(id, cx).is_some() {
        take(id, cx);
    }
}

/// Take a recording out, from memory and from disk: the user threw it away, or the agent has it.
pub(crate) fn take(id: RecordingId, cx: &mut App) -> Option<(Vec<i16>, String)> {
    holder(cx)?.update(cx, |recordings, cx| {
        let index = recordings.all.iter().position(|r| r.id == id.0)?;
        let recording = recordings.all.remove(index);
        recordings.write(id.0, Change::Delete);
        cx.notify();
        Some((recording.samples, recording.description.preamble))
    })
}

/// Whether the live recording still has a disk copy, counting writes that haven't reported a failure yet.
pub(crate) fn is_saved(id: RecordingId, cx: &App) -> bool {
    holder(cx).is_some_and(|holder| {
        holder
            .read(cx)
            .get(id.0)
            .is_some_and(|recording| recording.saved)
    })
}

/// The first recording waiting at `session`, or else one that is uploading there: a recording that needs the user goes
/// before one that doesn't. A live recording's pill and a message about one go before the bar, so ask only when the
/// surface draws neither.
pub(crate) fn kept(session: &str, cx: &App) -> Option<Kept> {
    let holder = holder(cx)?;
    let recordings = holder.read(cx);
    let here = || {
        recordings
            .all
            .iter()
            .filter(|recording| recording.description.session == session)
    };
    let waiting = || here().filter(|recording| recording.waiting().is_some());
    let first = waiting()
        .next()
        .or_else(|| here().find(|recording| recording.upload.is_some()))?;
    Some(Kept {
        id: RecordingId(first.id),
        reason: first.waiting().cloned(),
        incomplete: first.description.incomplete,
        maybe_uploaded: first.maybe_uploaded(),
        length: length(first.samples.len()),
        count: waiting().count(),
        uploading: here()
            .filter(|recording| recording.upload.is_some() && recording.id != first.id)
            .count(),
        unsaved_others: here()
            .filter(|recording| !recording.saved && recording.id != first.id)
            .count(),
        saved: first.saved,
        full: first.samples.len() >= MAX_SAMPLES,
        announce: first.news && first.waiting().is_some(),
    })
}

/// Every recording that waits for the user, across sessions, in the same order as the bars.
pub(crate) fn waiting(cx: &App) -> Vec<Waiting> {
    let Some(holder) = holder(cx) else {
        return Vec::new();
    };
    holder
        .read(cx)
        .all
        .iter()
        .filter_map(|recording| {
            Some(Waiting {
                id: RecordingId(recording.id),
                session: recording.description.session.clone(),
                title: recording.description.title.clone(),
                reason: recording.waiting()?.clone(),
                incomplete: recording.description.incomplete,
                maybe_uploaded: recording.maybe_uploaded(),
                length: length(recording.samples.len()),
                saved: recording.saved,
                dismissed: recording.dismissed,
                gone: recording.description.gone,
            })
        })
        .collect()
}

/// The subject of a kept recording, to continue it as the same prompt.
pub(crate) fn subject(id: RecordingId, cx: &App) -> Option<Subject> {
    let holder = holder(cx)?;
    let recording = holder.read(cx).get(id.0)?;
    recording.waiting()?;
    let description = &recording.description;
    Some(Subject {
        session: description.session.clone(),
        title: description.title.clone(),
        preamble: description.preamble.clone(),
    })
}

/// Why a recording is kept, or `None` while it's being recorded or uploaded and once it's gone.
pub(crate) fn stopped(id: RecordingId, cx: &App) -> Option<Stopped> {
    holder(cx)?.read(cx).get(id.0)?.waiting().cloned()
}

/// A length as the bar and the notice give it, such as `0:42`.
pub(crate) fn clock(length: Duration) -> String {
    let seconds = length.as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The time a number of samples takes to say.
pub(crate) fn length(samples: usize) -> Duration {
    Duration::from_secs_f64(samples as f64 / f64::from(SAMPLE_RATE))
}

impl Recordings {
    fn get(&self, id: Uuid) -> Option<&Recording> {
        self.all.iter().find(|recording| recording.id == id)
    }

    fn get_mut(&mut self, id: Uuid) -> Option<&mut Recording> {
        self.all.iter_mut().find(|recording| recording.id == id)
    }

    /// New arrivals wait behind every recording already on a bar (R-3J7J9). A change to a waiting
    /// recording, e.g. a session rename, must leave it in place. So must stopping a continuation
    /// without Send. Cancel goes through this too in case the press came just after Send.
    fn place(&mut self, index: usize) {
        let recording = &mut self.all[index];
        if !recording.placed && recording.waiting().is_some() {
            recording.placed = true;
            self.all[index..].rotate_left(1);
        }
    }

    /// Change a recording other than by adding audio, on disk too where the description differs.
    fn change<R>(
        &mut self,
        id: Uuid,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Recording) -> R,
    ) -> Option<R> {
        let index = self.all.iter().position(|r| r.id == id)?;
        let recording = &mut self.all[index];
        let before = recording.description.clone();
        let waited_for = recording.waiting().cloned();
        let result = change(recording);
        // A failed Send counts even with the same reason as before. Cancelling a continuation sets news in revert.
        if recording.waiting().is_some() && recording.waiting() != waited_for.as_ref() {
            recording.news = true;
        }
        let after = recording.description.clone();
        self.place(index);
        if after != before {
            self.write(id, Change::Describe(after));
        }
        cx.notify();
        Some(result)
    }

    /// Record how an upload to `session` ended. Success isn't delivery yet: until the view has typed the prompt, the
    /// path is what makes the next Send work without a second upload. The reason covers a view that never answers.
    fn upload_ended(
        &mut self,
        id: Uuid,
        session: String,
        result: Result<String, TransferError>,
        cx: &mut Context<Self>,
    ) {
        self.change(id, cx, |recording| match result {
            Ok(path) => {
                recording.description.uploaded = Some(HostCopy { session, path });
                // From here on a Send uses that path instead of uploading.
                recording.description.maybe_uploaded = false;
                let left = recording.upload.as_ref().map(|upload| upload.left);
                recording.description.stopped =
                    Some(Stopped::NotSent(left.unwrap_or(Undelivered::Switched)));
            }
            Err(error) => {
                tracing::warn!(%id, %error, "could not upload a voice recording");
                recording.upload = None;
                let reason = match &error {
                    TransferError::NotSent(_) => NOT_REACHED.to_owned(),
                    error => attachments::failure_reason(error),
                };
                recording.description.stopped = Some(match (&error, error.upload_outcome()) {
                    (_, UploadOutcome::NotPublished) => Stopped::UploadRefused(reason),
                    (TransferError::Lost(_), UploadOutcome::Unknown) => Stopped::UploadUnknown,
                    (_, UploadOutcome::Unknown) => Stopped::UploadUnclear(reason),
                });
            }
        });
    }

    fn append(&mut self, id: Uuid, samples: Vec<i16>) {
        let Some(recording) = self.get_mut(id) else {
            return;
        };
        recording.samples.extend_from_slice(&samples);
        // The host's copy ends where the last take did. A cancelled continuation restores what this clears
        // (R-37E83). Say so on disk before the audio that makes it true.
        if !samples.is_empty() {
            let known = recording.description.uploaded.take().is_some();
            let maybe = std::mem::take(&mut recording.description.maybe_uploaded);
            if known || maybe {
                let description = recording.description.clone();
                self.write(id, Change::Describe(description));
            }
        }
        self.write(id, Change::Append(samples));
    }

    /// Queue a change, returning false without a folder or after the queue closes.
    /// Count a removal before the writer can see it. Once [`take`] removes the recording, nothing can queue
    /// another write for it, so the writer can forget its ID as soon as it handles the deletion.
    fn write(&self, id: Uuid, change: Change) -> bool {
        let removal = change.removes_audio();
        let deleting = matches!(change, Change::Delete);
        if removal {
            let mut state = removals(&self.removals);
            if deleting {
                state.deleted.insert(id);
            }
            state.pending_removals += 1;
        }
        let queued = self
            .writes
            .as_ref()
            .is_some_and(|writes| writes.try_send((id, change)).is_ok());
        if removal && !queued {
            removals(&self.removals).finished(id, deleting);
        }
        queued
    }

    /// Read the folder, then write to it. One task does both, one step at a time: a recording's changes reach the disk
    /// in the order they happened, and reading first means it can't mistake a new recording for an old one.
    fn open(&mut self, folder: Folder, cx: &mut Context<Self>) {
        let (writes, changes) = async_channel::unbounded::<(Uuid, Change)>();
        self.writes = Some(writes);
        let (reports, received) = async_channel::unbounded();
        self._writer = Some(cx.background_executor().spawn(write_recordings(
            folder,
            changes,
            reports,
            self.removals.clone(),
        )));
        self._reports = Some(cx.spawn(async move |this, cx| {
            while let Ok(report) = received.recv().await {
                if this
                    .update(cx, |this, cx| match report {
                        Report::Found(found) => this.offer(found, cx),
                        Report::NotSaved(id) => this.not_saved(id, cx),
                        // The recording is gone from the app, so its bar can't say this.
                        Report::NotDeleted if !this.quitting => {
                            notices::post(Notice::VoiceInputFailed(NOT_DELETED.into()), cx);
                        }
                        Report::NotDeleted => {}
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }

    /// The folder supplies the oldest first. A recording already on the bar while the folder was
    /// being read keeps its place ahead of the whole batch.
    fn offer(&mut self, found: Vec<Found>, cx: &mut Context<Self>) {
        if found.is_empty() {
            return;
        }
        self.all.extend(found.into_iter().map(|found| Recording {
            id: found.id,
            description: found.description,
            samples: found.samples,
            saved: true,
            placed: true,
            dismissed: false,
            news: true,
            upload: None,
        }));
        cx.notify();
    }

    /// The user may have hidden a notice that said the recording was saved. The writer reports only
    /// the first failure per recording, so hiding the warning itself still works.
    fn not_saved(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if let Some(recording) = self.get_mut(id) {
            recording.saved = false;
            recording.dismissed = false;
            cx.notify();
        }
    }
}

/// The writer needs to know about a deletion even before it gets to it in the queue. Writing that recording's
/// own backlog first could use up all of Quit's time.
#[derive(Default)]
struct Removals {
    deleted: HashSet<Uuid>,
    pending_removals: usize,
}

impl Removals {
    /// A failed or superseded removal is final too (R-DCCV6). A revert can precede a deletion for the
    /// same ID, so only the deletion itself can take the ID out of the set.
    fn finished(&mut self, id: Uuid, deleting: bool) {
        if deleting {
            self.deleted.remove(&id);
        }
        self.pending_removals -= 1;
    }
}

/// The main thread takes this lock too. Never hold it over a file operation or an await.
fn removals(shared: &Mutex<Removals>) -> MutexGuard<'_, Removals> {
    shared
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Only these results need the main thread. The writer can finish even if nobody reads them.
enum Report {
    Found(Vec<Found>),
    NotSaved(Uuid),
    NotDeleted,
}

/// Keep the entire loop on the background executor so that Quit can wait for it (R-37E83).
async fn write_recordings(
    folder: Folder,
    changes: async_channel::Receiver<(Uuid, Change)>,
    reports: async_channel::Sender<Report>,
    shared: Arc<Mutex<Removals>>,
) {
    let _ = reports.try_send(Report::Found(folder.read()));
    let mut failed = HashSet::new();
    while let Ok((id, mut change)) = changes.recv().await {
        let deleting = matches!(change, Change::Delete);
        {
            let mut state = removals(&shared);
            // Keep other recordings' writes ahead of the last removal. Quit needn't wait for anything after it.
            if changes.is_closed() && state.pending_removals == 0 {
                break;
            }
            if !deleting && state.deleted.contains(&id) {
                if change.removes_audio() {
                    state.finished(id, deleting);
                }
                continue;
            }
        }
        if failed.contains(&id) {
            // Audio after a gap would run two parts together. The disk might take an ordinary stop after
            // refusing audio. Mark that description even if it was already queued. Never try an extra write.
            match &mut change {
                Change::Append(_) => continue,
                Change::Describe(description) | Change::Revert { description, .. } => {
                    description.incomplete = true
                }
                Change::Delete => {}
            }
        }
        if let Err(error) = folder.apply(id, &change) {
            tracing::warn!(%id, %error, deleting, "could not update a saved voice recording");
            if deleting {
                let _ = reports.try_send(Report::NotDeleted);
            } else if failed.insert(id) {
                let _ = reports.try_send(Report::NotSaved(id));
            }
        }
        if deleting {
            failed.remove(&id);
        }
        if change.removes_audio() {
            removals(&shared).finished(id, deleting);
        }
    }
}

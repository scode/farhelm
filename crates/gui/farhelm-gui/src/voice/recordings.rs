//! The one owner of dictated speech that hasn't been delivered.
//!
//! Kept speech outlives the microphone, the controller, the terminal or chat view and the helm connection (R-3J7J9), so
//! none of them can own the samples. The controller only names its recording by [`RecordingId`], and a session's bar
//! looks recordings up by session key.
//!
//! A recording is either being recorded (no reason to stop yet) or kept. Only kept ones are shown. Nothing here ever
//! sends one.
//!
//! The samples are in memory for as long as the recording exists. The copy on disk is there for a quit or a crash, so
//! it's written as the audio arrives and never at quit (R-PHJV3). A disk that refuses it costs only that protection: the
//! recording goes on, and its bar says that quitting loses it.

use std::collections::HashSet;
use std::fmt;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use gpui::{App, AppContext as _, Context, Entity, Global, Subscription, Task};
use uuid::Uuid;

use super::files::{Change, Description, Folder, Found, Stopped};
use super::{MAX_SAMPLES, SAMPLE_RATE};
use crate::notices::{self, Notice};
use crate::ticker;

/// The user believes this speech is gone, or was delivered. They need to know that a copy is still there and will come
/// back. Nothing tries again (R-DCCV6).
const NOT_DELETED: &str = "Farhelm couldn't delete a voice recording from this computer. It will be offered again the next time Farhelm starts.";

/// Names a recording across switches, continuations and restarts. Random, so it can also name its files.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RecordingId(Uuid);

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
}

/// What a kept recording's bar shows, copied so that drawing borrows nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Kept {
    pub id: RecordingId,
    pub reason: Stopped,
    pub length: Duration,
    /// How many recordings this session has. The bar shows the oldest, so it's always the first of them.
    pub count: usize,
    pub saved: bool,
    /// At ten minutes there is nothing left to add, so Continue would only fail.
    pub full: bool,
}

/// Views observe this entity. It notifies when what a bar shows changes and never for audio: a meter tick is not a
/// reason to redraw a terminal (R-22S1P).
pub(crate) struct Recordings {
    /// Oldest first.
    all: Vec<Recording>,
    /// `None` keeps recordings in memory only, when the host has no folder to give.
    writes: Option<async_channel::Sender<(Uuid, Change)>>,
    _writer: Option<Task<()>>,
}

struct Holder(Entity<Recordings>);
impl Global for Holder {}

/// Install the holder without a folder. [`open`] supplies it once the host's is known.
pub(crate) fn install(cx: &mut App) {
    let recordings = cx.new(|_| Recordings {
        all: Vec::new(),
        writes: None,
        _writer: None,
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

/// Redraw `view` whenever a recording is kept, continued, delivered or thrown away. The view decides by session key
/// whether that's any of its business.
pub(crate) fn watch<T: 'static>(cx: &mut Context<T>) -> Option<Subscription> {
    let recordings = holder(cx)?;
    Some(cx.observe(&recordings, |_, _, cx| cx.notify()))
}

/// The first audio of a new prompt. There is no recording before this, so a microphone that never delivered anything
/// leaves nothing behind.
pub(crate) fn begin(subject: Subject, samples: Vec<i16>, cx: &mut App) -> Option<RecordingId> {
    let started_at = ticker::wall_now(cx)
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let id = Uuid::new_v4();
    holder(cx)?.update(cx, |recordings, _| {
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
        });
        recordings.append(id, samples);
    });
    Some(RecordingId(id))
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
    set_stopped(id, Some(reason), cx);
}

/// The microphone is about to open for it again, so its bar gives way to the recording pill.
pub(crate) fn resume(id: RecordingId, cx: &mut App) {
    set_stopped(id, None, cx);
}

fn set_stopped(id: RecordingId, stopped: Option<Stopped>, cx: &mut App) {
    if let Some(recordings) = holder(cx) {
        recordings.update(cx, |recordings, cx| {
            let Some(recording) = recordings.get_mut(id.0) else {
                return;
            };
            recording.description.stopped = stopped;
            let description = recording.description.clone();
            recordings.write(id.0, Change::Describe(description));
            cx.notify();
        });
    }
}

/// Take a recording out, from memory and from disk: the user threw it away, or something else owns it now.
pub(crate) fn take(id: RecordingId, cx: &mut App) -> Option<(Vec<i16>, String)> {
    holder(cx)?.update(cx, |recordings, cx| {
        let index = recordings.all.iter().position(|r| r.id == id.0)?;
        let recording = recordings.all.remove(index);
        recordings.write(id.0, Change::Delete);
        cx.notify();
        Some((recording.samples, recording.description.preamble))
    })
}

/// The oldest recording waiting at `session`, which is the one its bar shows. A live recording's pill and a message about
/// one go before the bar, so ask only when the surface draws neither.
pub(crate) fn kept(session: &str, cx: &App) -> Option<Kept> {
    let holder = holder(cx)?;
    let recordings = holder.read(cx);
    let mut waiting = recordings.all.iter().filter_map(|recording| {
        (recording.description.session == session)
            .then_some((recording, recording.description.stopped.as_ref()?))
    });
    let (first, reason) = waiting.next()?;
    Some(Kept {
        id: RecordingId(first.id),
        reason: reason.clone(),
        length: length(first.samples.len()),
        count: 1 + waiting.count(),
        saved: first.saved,
        full: first.samples.len() >= MAX_SAMPLES,
    })
}

/// The subject of a kept recording, to continue it as the same prompt.
pub(crate) fn subject(id: RecordingId, cx: &App) -> Option<Subject> {
    let holder = holder(cx)?;
    let description = &holder.read(cx).get(id.0)?.description;
    description.stopped.as_ref()?;
    Some(Subject {
        session: description.session.clone(),
        title: description.title.clone(),
        preamble: description.preamble.clone(),
    })
}

/// Why a recording is kept, or `None` while it's being recorded and once it's gone.
pub(crate) fn stopped(id: RecordingId, cx: &App) -> Option<Stopped> {
    holder(cx)?.read(cx).get(id.0)?.description.stopped.clone()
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

    fn append(&mut self, id: Uuid, samples: Vec<i16>) {
        let Some(recording) = self.get_mut(id) else {
            return;
        };
        recording.samples.extend_from_slice(&samples);
        self.write(id, Change::Append(samples));
    }

    /// Queue a change for the disk. `false` when there is no folder.
    fn write(&self, id: Uuid, change: Change) -> bool {
        self.writes
            .as_ref()
            .is_some_and(|writes| writes.try_send((id, change)).is_ok())
    }

    /// Read the folder, then write to it. One task does both, one step at a time: a recording's changes reach the disk
    /// in the order they happened, and reading first means it can't mistake a new recording for an old one.
    fn open(&mut self, folder: Folder, cx: &mut Context<Self>) {
        let (writes, changes) = async_channel::unbounded::<(Uuid, Change)>();
        self.writes = Some(writes);
        self._writer = Some(cx.spawn(async move |this, cx| {
            let found = {
                let folder = folder.clone();
                cx.background_executor()
                    .spawn(async move { folder.read() })
                    .await
            };
            if this.update(cx, |this, cx| this.offer(found, cx)).is_err() {
                return;
            }
            // Audio after a gap would run two parts together as if nothing were missing. Once a recording's file has
            // failed, leave it at the part that was written.
            let mut failed = HashSet::new();
            while let Ok((id, change)) = changes.recv().await {
                let deleting = matches!(change, Change::Delete);
                if matches!(change, Change::Append(_)) && failed.contains(&id) {
                    continue;
                }
                let folder = folder.clone();
                let result = cx
                    .background_executor()
                    .spawn(async move { folder.apply(id, &change) })
                    .await;
                if deleting {
                    failed.remove(&id);
                }
                let Err(error) = result else {
                    continue;
                };
                tracing::warn!(%id, %error, deleting, "could not update a saved voice recording");
                if deleting {
                    // The recording is gone from the app, so its bar can't say this.
                    let _ = this.update(cx, |_, cx| {
                        notices::post(Notice::VoiceInputFailed(NOT_DELETED.into()), cx);
                    });
                } else if failed.insert(id) {
                    let _ = this.update(cx, |this, cx| this.not_saved(id, cx));
                }
            }
        }));
    }

    /// Put an earlier run's recordings before this run's, which may already have started.
    fn offer(&mut self, found: Vec<Found>, cx: &mut Context<Self>) {
        if found.is_empty() {
            return;
        }
        let new = std::mem::take(&mut self.all);
        self.all = found
            .into_iter()
            .map(|found| Recording {
                id: found.id,
                description: found.description,
                samples: found.samples,
                saved: true,
            })
            .chain(new)
            .collect();
        cx.notify();
    }

    fn not_saved(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if let Some(recording) = self.get_mut(id) {
            recording.saved = false;
            cx.notify();
        }
    }
}

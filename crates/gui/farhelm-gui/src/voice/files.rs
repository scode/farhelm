//! The private copy of undelivered recordings: what is on disk, in which order it changes, and how a start reads it.
//!
//! Every recording has two files under its random ID. The description (`<id>.json`) says whose speech it is and why it
//! stopped. The samples (`<id>.pcm`) are raw 16 kHz mono 16-bit little-endian audio. They have no header, because a
//! crash between writing audio and updating a header would leave a file that lies about its own length.
//!
//! The description is written first and deleted last, so no crash can leave speech that nobody can place. The reverse
//! (a description without samples) is harmless and stays where it is: a start deletes nothing.
//!
//! All of this blocks. Only the holder's writer ([`super::recordings`]) calls it, from GPUI's background executor and
//! one operation at a time.

use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io::{self, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use farhelm_common::files::{RealFs, overwrite_private_file_sync};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::MAX_SAMPLES;
use crate::host_text::{HostSentence, HostText};

/// Raise this only for a change that an older app would misread. A new optional field needs no new version. A start
/// leaves files with any other version alone, since a newer app may still want them.
const VERSION: u32 = 1;

/// Also used when the session is gone and the notice gives no stop reason.
pub(super) const MISSING_AUDIO: &str = " Part of the recording may be missing.";

/// Why a recording is waiting for the user. Stored, so a restart can still give the reason. Names are part of the file
/// format.
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(tag = "why", content = "detail", rename_all = "snake_case")]
pub(crate) enum Stopped {
    /// A recorder message, including the audio limit and the two Replace reasons. See
    /// [`Self::microphone`] before treating the message as a microphone failure.
    Microphone(String),
    /// Opening a microphone took ten minutes. A permission prompt nobody answered is the likely cause.
    NotReady,
    /// Another session or tab was opened.
    Switched,
    /// The window lost focus during a hold, so its release might never have arrived.
    Left,
    AgentEnded,
    /// Also when the window was rebuilt. The user can't tell the two apart.
    Disconnected,
    Suspended,
    /// Farhelm quit or crashed. Nothing writes this at quit; a start infers it from a description without a reason.
    Closed,
    /// This attempt uploaded nothing, though an earlier one still may have ([`Description::maybe_uploaded`]). The detail
    /// can be the host's own words.
    UploadRefused(String),
    /// Nothing answered the upload, so its outcome is unknown. Sending again is still right, but the user has to hear
    /// about the second copy it may make (R-632BV).
    UploadUnknown,
    /// The answer was an error that doesn't rule out a file on the host either. The detail says what to fix, and can be
    /// the host's own words.
    UploadUnclear(String),
    /// The host may have the file, but nothing was typed. See [`Description::uploaded`].
    NotSent(Undelivered),
}

/// Why a sent recording never got into the prompt.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Undelivered {
    /// The user opened another session or tab (R-D30DP).
    Switched,
    /// The agent was waiting for an answer, which the prompt could have become.
    Waiting,
    /// The surface lost its agent: it exited, its chat broke off, or the recovery card took its place.
    AgentEnded,
    /// Only the session's status said that the agent had ended. Right after a Restart it can still say so although the
    /// agent is running again, so this must not claim the end as a fact (R-D30DP).
    ReadEnded,
    Disconnected,
    /// The chat's draft holds as many attachments as it can.
    Full,
    /// The draft that reserved the upload slot is now only in prompt history.
    DraftMoved,
}

impl Undelivered {
    /// What a surface that ended recordings for `why` means for one that was already on its way to it.
    pub(crate) fn after_leaving(why: &Stopped) -> Self {
        match why {
            Stopped::AgentEnded => Self::AgentEnded,
            Stopped::Disconnected | Stopped::Suspended => Self::Disconnected,
            Stopped::Microphone(_)
            | Stopped::NotReady
            | Stopped::Switched
            | Stopped::Left
            | Stopped::Closed
            | Stopped::UploadRefused(_)
            | Stopped::UploadUnknown
            | Stopped::UploadUnclear(_)
            | Stopped::NotSent(_) => Self::Switched,
        }
    }
}

impl Stopped {
    /// Older readers can display this recorder message but can't load a new stop variant.
    /// Keep the stored wording stable. A failed append can leave fewer than ten minutes on
    /// disk, so the length alone can't distinguish this stop from a microphone failure.
    pub(super) const LIMIT: &str = "Recording stopped at the 10-minute limit.";

    /// Like [`Self::LIMIT`], these strings are part of the file format. A microphone choice must
    /// still recognize them after a restart so it doesn't open a microphone (R-3J7J9).
    pub(crate) const REPLACING: &str =
        "Recording stopped because the prompt box became read-only during Replace.";
    /// Send can also reach a locked chat after the host already has the file (R-27FD6).
    pub(crate) const NOT_SENT_REPLACING: &str =
        "Not sent to the agent because the prompt box was read-only during Replace.";

    /// The bar's first line. A host can have written part of it, so it stays a sentence until it is drawn: escaped
    /// (R-07RYQ), and isolated from our own words, which right-to-left text would otherwise reorder (R-V21EK).
    ///
    /// Keep the warnings independent. A recovered recording can both lack audio and have a copy on the host.
    pub(crate) fn sentence(&self, maybe_uploaded: bool, incomplete: bool) -> HostSentence {
        let mut sentence = self.reason();
        if incomplete && *self != Self::Closed {
            sentence = sentence.text(MISSING_AUDIO);
        }
        // The cut-off upload has a sentence of its own for it.
        if maybe_uploaded && *self != Self::UploadUnknown {
            return sentence.text(
                " The recording may already be on the host, so sending again may add a second copy.",
            );
        }
        sentence
    }

    fn reason(&self) -> HostSentence {
        let sentence = HostSentence::new("voice-kept-reason");
        // More words of ours always follow, so close a reason that doesn't end like a sentence. The full stop is ours
        // and stays outside the isolated part.
        let because = |failed: &'static str, reason: &str| {
            let ended = reason.trim_end().ends_with(['.', '!', '?']);
            sentence
                .clone()
                .text(failed)
                .host(&HostText::from_host(reason))
                .text(if ended { "" } else { "." })
        };
        let words = match self {
            Self::Microphone(reason) => return sentence.text(reason.clone()),
            Self::UploadRefused(reason) => {
                return because("Couldn't upload the recording: ", reason);
            }
            Self::UploadUnclear(reason) => {
                return because("Couldn't confirm the upload: ", reason);
            }
            Self::UploadUnknown => {
                "The upload was cut off, so the recording may already be on the host. Sending again may add a second copy."
            }
            Self::NotSent(Undelivered::Switched) => {
                "Not sent to the agent because you switched away."
            }
            Self::NotSent(Undelivered::Waiting) => {
                "Not sent because the agent was waiting for an answer."
            }
            Self::NotSent(Undelivered::AgentEnded) => "Not sent because the agent ended.",
            Self::NotSent(Undelivered::ReadEnded) => {
                "Not sent because the session's status showed the agent had ended."
            }
            Self::NotSent(Undelivered::Disconnected) => {
                "Not sent to the agent because the session disconnected."
            }
            Self::NotSent(Undelivered::Full) => {
                "Not sent to the agent because all attachment slots are in use."
            }
            Self::NotSent(Undelivered::DraftMoved) => {
                "Not sent to the agent because you switched to an earlier prompt."
            }
            Self::NotReady => "The microphone wasn't ready after 10 minutes.",
            Self::Switched => "Recording stopped when you switched away.",
            Self::Left => "Recording stopped when you left Farhelm.",
            Self::AgentEnded => "Recording stopped because the agent ended.",
            Self::Disconnected => "Recording stopped because the session disconnected.",
            Self::Suspended => "Recording stopped because the host was suspended.",
            Self::Closed => "Farhelm closed while you were recording, so the end may be missing.",
        };
        sentence.text(words)
    }

    /// Whether the host may already have the file although its path never came back, so that a new Send can leave a
    /// second copy there (R-632BV). This is about the latest attempt only. What earlier ones may have left is in
    /// [`Description::maybe_uploaded`].
    pub(crate) fn may_be_uploaded(&self) -> bool {
        match self {
            Self::UploadUnknown | Self::UploadUnclear(_) => true,
            Self::Microphone(_)
            | Self::NotReady
            | Self::Switched
            | Self::Left
            | Self::AgentEnded
            | Self::Disconnected
            | Self::Suspended
            | Self::Closed
            | Self::UploadRefused(_)
            | Self::NotSent(_) => false,
        }
    }

    /// Whether choosing a microphone on the kept recording's bar continues it. After any other stop the choice
    /// may be about the next prompt, and must not open a microphone (R-06NS4).
    pub(crate) fn microphone(&self) -> bool {
        match self {
            Self::Microphone(reason) => !matches!(
                reason.as_str(),
                Self::LIMIT | Self::REPLACING | Self::NOT_SENT_REPLACING
            ),
            Self::NotReady => true,
            Self::Switched
            | Self::Left
            | Self::AgentEnded
            | Self::Disconnected
            | Self::Suspended
            | Self::Closed
            | Self::UploadRefused(_)
            | Self::UploadUnknown
            | Self::UploadUnclear(_)
            | Self::NotSent(_) => false,
        }
    }
}

/// Everything about a recording except its audio. `session` is the helm-wide session key, never a bare per-host
/// number, so a recording can't reach a different session that happens to share the number (R-B37QE).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct Description {
    version: u32,
    pub session: String,
    /// As the session list gave it, unescaped. Escape it for display (R-07RYQ).
    pub title: String,
    /// The instruction in force when the user spoke. A later change in Settings is about later prompts.
    pub preamble: String,
    /// When the recording began, in Unix milliseconds. Orders a session's recordings.
    pub started_at: u64,
    /// `None` while recording, which after a quit or crash is all that is left to say so. During an upload it already
    /// holds what a start would have to say if Farhelm went away right then.
    pub stopped: Option<Stopped>,
    /// A gap may outlive the reason for stopping. Only the copy on disk gets this flag on a write failure:
    /// this run still has every sample in memory (R-37E83).
    #[serde(default)]
    pub incomplete: bool,
    /// The copy on a host, if a finished upload has made one of exactly this audio.
    #[serde(default)]
    pub uploaded: Option<HostCopy>,
    /// An earlier Send may have put exactly this audio on the session's host, but nothing confirmed it. The next attempt
    /// replaces the reason that said so, and the warning about a second copy has to outlast it (R-MC1DX).
    #[serde(default)]
    pub maybe_uploaded: bool,
    /// The session list once proved that the session is gone (R-3J7J9). Later lists can be filtered, cut or unreadable
    /// and prove nothing, so only a row for the session clears this.
    #[serde(default)]
    pub gone: bool,
}

impl Description {
    pub(super) fn new(session: String, title: String, preamble: String, started_at: u64) -> Self {
        Self {
            version: VERSION,
            session,
            title,
            preamble,
            started_at,
            stopped: None,
            incomplete: false,
            uploaded: None,
            maybe_uploaded: false,
            gone: false,
        }
    }
}

/// Where a session's host has the recording. A Send to that session needs no second upload.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct HostCopy {
    /// The helm-wide session key. Another session, even on the same host, has its own attachments (R-A24HN).
    pub session: String,
    pub path: String,
}

/// A recording a start found, ready to be offered.
pub(super) struct Found {
    pub id: Uuid,
    pub description: Description,
    pub samples: Vec<i16>,
}

/// One step of a recording's life on disk. The writer applies them in the order the holder queued them.
pub(super) enum Change {
    /// Replace the whole description. The first one creates the folder.
    Describe(Description),
    Append(Vec<i16>),
    /// Discard just the continuation. A later Send may need the host path in this description again.
    Revert {
        samples: usize,
        description: Description,
    },
    Delete,
}

impl Change {
    /// Quit waits for both kinds of discard, even if the continuation never heard a new sample.
    pub(super) fn removes_audio(&self) -> bool {
        matches!(self, Self::Delete | Self::Revert { .. })
    }
}

/// The desktop app's `voice-recordings` folder. It needs no lock, because only one app at a time uses its state
/// directory.
pub(super) struct Folder(pub PathBuf);

impl Folder {
    fn description(&self, id: Uuid) -> PathBuf {
        self.0.join(format!("{id}.json"))
    }

    fn samples(&self, id: Uuid) -> PathBuf {
        self.0.join(format!("{id}.pcm"))
    }

    pub(super) fn apply(&self, id: Uuid, change: &Change) -> io::Result<()> {
        match change {
            Change::Describe(description) => self.describe(id, description),
            Change::Append(samples) => self.append(id, samples),
            Change::Revert {
                samples,
                description,
            } => {
                // Shorten first. A crash after restoring a host path mustn't leave extra speech that Send
                // would silently omit. A failed append can have left us fewer samples than the holder has.
                let file = OpenOptions::new().write(true).open(self.samples(id))?;
                let bytes = *samples as u64 * 2;
                if file.metadata()?.len() > bytes {
                    file.set_len(bytes)?;
                }
                self.describe(id, description)
            }
            Change::Delete => {
                remove(&self.samples(id))?;
                remove(&self.description(id))
            }
        }
    }

    /// Set the folder's mode every time, not only at creation: it may have been widened, or restored from a backup.
    fn describe(&self, id: Uuid, description: &Description) -> io::Result<()> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.0)?;
        fs::set_permissions(&self.0, Permissions::from_mode(0o700))?;
        let bytes = serde_json::to_vec(description)?;
        overwrite_private_file_sync(&self.description(id), &bytes, &RealFs)
    }

    /// Append without forcing the disk to sync, so a power loss can cost more than an app crash does. A crash can also
    /// stop a write in the middle of a sample. The next append drops that odd byte first, or it would shift every
    /// later sample by one byte and turn the rest into noise.
    fn append(&self, id: Uuid, samples: &[i16]) -> io::Result<()> {
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .mode(0o600)
            .open(self.samples(id))?;
        let length = file.metadata()?.len();
        if length % 2 == 1 {
            file.set_len(length - 1)?;
        }
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        file.write_all(&bytes)
    }

    /// Every recording with a readable description and at least one whole sample, oldest first. Anything else is logged
    /// and left alone: it may be a newer app's, and nothing here can tell what the user would want done with it.
    pub(super) fn read(&self) -> Vec<Found> {
        let entries = match fs::read_dir(&self.0) {
            Ok(entries) => entries,
            // The first recording creates the folder.
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Vec::new(),
            Err(error) => {
                tracing::warn!(%error, "could not read the saved voice recordings");
                return Vec::new();
            }
        };
        let mut found = Vec::new();
        for path in entries.flatten().map(|entry| entry.path()) {
            let id = path
                .file_stem()
                .and_then(|stem| Uuid::try_parse(stem.to_str()?).ok());
            let extension = path.extension().and_then(|extension| extension.to_str());
            match (id, extension) {
                (Some(id), Some("json")) => match self.read_one(id) {
                    Ok(recording) => found.push(recording),
                    Err(error) => {
                        tracing::warn!(%id, %error, "left a voice recording that could not be offered");
                    }
                },
                (Some(id), Some("pcm")) if self.description(id).exists() => {}
                _ => tracing::warn!(
                    name = ?path.file_name(),
                    "left an unrecognized file among the voice recordings"
                ),
            }
        }
        found.sort_by_key(|recording| recording.description.started_at);
        found
    }

    /// Check the version by itself first, so a newer description is reported as newer rather than as malformed.
    fn read_one(&self, id: Uuid) -> io::Result<Found> {
        #[derive(Deserialize)]
        struct Versioned {
            version: u32,
        }
        let bytes = fs::read(self.description(id))?;
        let Versioned { version } = serde_json::from_slice(&bytes)?;
        if version != VERSION {
            return Err(io::Error::other(format!(
                "its description has version {version}"
            )));
        }
        let mut description: Description = serde_json::from_slice(&bytes)?;
        // A crash can cut the last sample in half. The odd byte is left out here and dropped by the next append.
        let samples: Vec<i16> = fs::read(self.samples(id))?
            .as_chunks()
            .0
            .iter()
            .take(MAX_SAMPLES)
            .map(|sample| i16::from_le_bytes(*sample))
            .collect();
        if samples.is_empty() {
            return Err(io::Error::other("it has no audio"));
        }
        // An older app may already have written the inferred reason back. Either way, keep the warning
        // even if Continue replaces that reason.
        if *description.stopped.get_or_insert(Stopped::Closed) == Stopped::Closed {
            description.incomplete = true;
        }
        Ok(Found {
            id,
            description,
            samples,
        })
    }
}

/// A file that was never written, because the disk refused it, is as good as deleted.
fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// A saved Replace message uses the same tag as an input failure so older readers can display
/// it. Choosing an input on either kept recording must leave the microphone closed.
#[test]
fn replace_reasons_never_resume_the_microphone() {
    for (reason, message) in [
        (
            Stopped::REPLACING,
            "Recording stopped because the prompt box became read-only during Replace.",
        ),
        (
            Stopped::NOT_SENT_REPLACING,
            "Not sent to the agent because the prompt box was read-only during Replace.",
        ),
    ] {
        let stored = serde_json::json!({"why": "microphone", "detail": reason});
        let stopped = serde_json::from_value::<Stopped>(stored).unwrap();
        assert_eq!(stopped.sentence(false, false).accessible_name(), message);
        assert!(!stopped.microphone());
    }
    assert!(Stopped::Microphone("Microphone disconnected.".into()).microphone());
}

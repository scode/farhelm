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

/// Raise this only for a change that an older app would misread. A new optional field needs no new version. A start
/// leaves files with any other version alone, since a newer app may still want them.
const VERSION: u32 = 1;

/// Why a recording is waiting for the user. Stored, so a restart can still give the reason. Names are part of the file
/// format.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "why", content = "detail", rename_all = "snake_case")]
pub(crate) enum Stopped {
    /// The recorder's own message, which already says what to do about the microphone.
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
}

impl Stopped {
    /// The bar's first line.
    pub(crate) fn line(&self) -> &str {
        match self {
            Self::Microphone(reason) => reason,
            Self::NotReady => "The microphone wasn't ready after 10 minutes.",
            Self::Switched => "Recording stopped when you switched away.",
            Self::Left => "Recording stopped when you left Farhelm.",
            Self::AgentEnded => "Recording stopped because the agent ended.",
            Self::Disconnected => "Recording stopped because the session disconnected.",
            Self::Suspended => "Recording stopped because the host was suspended.",
            Self::Closed => "Farhelm closed while you were recording.",
        }
    }

    /// Whether choosing a microphone is an answer to what went wrong, and so continues the recording by itself. After
    /// any other stop the choice may be about the next prompt, and must not open a microphone (R-06NS4).
    pub(crate) fn microphone(&self) -> bool {
        match self {
            Self::Microphone(_) | Self::NotReady => true,
            Self::Switched
            | Self::Left
            | Self::AgentEnded
            | Self::Disconnected
            | Self::Suspended
            | Self::Closed => false,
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
    /// `None` while recording, which after a quit or crash is all that is left to say so.
    pub stopped: Option<Stopped>,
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
            gone: false,
        }
    }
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
    Delete,
}

/// The desktop app's `voice-recordings` folder. It needs no lock, because only one app at a time uses its state
/// directory.
#[derive(Clone)]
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
        description.stopped.get_or_insert(Stopped::Closed);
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

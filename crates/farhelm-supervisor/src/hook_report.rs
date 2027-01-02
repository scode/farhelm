//! Conversation reports handed from an agent's hook to the supervisor as
//! files, and the on-disk format both sides share.
//!
//! A per-launch hook (`farhelm internal hook`, the Goose helper, the Pi and
//! OMP extension assets) learns which conversation its agent is in and has
//! to tell the supervisor. It does that by writing a report file into a
//! per-session drop directory under the supervisor's state directory and
//! exiting; the supervisor applies waiting files on watch events, with its
//! periodic reconciliation pass as the backstop (`service::report_files`).
//! Nothing here talks to a socket, so a report made while the supervisor is not running (on the
//! Mac, whenever the desktop app is closed) waits on disk instead of being
//! lost, and a hook never stalls its agent waiting for a reply.
//!
//! # Layout
//!
//! ```text
//! <state_dir>/hook-reports/<session-id>/latest.json      single-report integrations
//! <state_dir>/hook-reports/<session-id>/selection.json   Codex / Grok SessionStart
//! <state_dir>/hook-reports/<session-id>/prompt.json      Grok UserPromptSubmit
//! <state_dir>/hook-reports/<session-id>/enrichment.json  Codex Stop; Grok Stop
//! ```
//!
//! Each slot holds only the LATEST report of its kind, replaced by an atomic
//! rename. The single-report integrations carry independently usable identities.
//! Codex and Grok instead select a conversation before a later event confirms
//! its persisted record. An enrichment is refused unless a selection for that
//! conversation came first. Their slots
//! are drained selection first, so a long supervisor outage can never evict
//! the selection in favour of later enrichments. Grok's prompts have a slot of
//! their own because a prompt can select too (R-J5WYD), and the `Stop` that
//! ends its turn would otherwise evict it. A prompt or `Stop` that replaces a
//! waiting one says so, since a prompt may select only if nothing that came
//! before it is missing. The directory is therefore
//! bounded at three report files, with no queue, cap, or eviction rule; a
//! queue of files would need one, and a capped queue dropping its oldest
//! entries would drop exactly that selection.
//!
//! Names starting with `.` are private to one side, and the other never draws
//! conclusions from them. The hook writes under [`TEMP_PREFIX`] and then links
//! or renames the file into the slot, so a reader never sees a
//! half-written report. The supervisor takes a slot by renaming it to a name
//! under [`TAKEN_PREFIX`] before applying it, so a hook filling the slot
//! meanwhile does not have its newer report deleted with the old one. If the
//! supervisor then can't put the old one back, it is the supervisor that knows
//! of the loss, and it keeps that file until a pass has acted on it.
//!
//! # Trust
//!
//! The file sits in the supervisor's private state directory, which only the
//! same Unix user can write, and that user already owns the agent, its
//! credential, and its vendor files. So the file is not a security boundary,
//! and attribution never claimed to be one. What it must still do is let the
//! supervisor stop honest mistakes — a native sub-agent, a nested agent, or a
//! shelled-out child replacing the session's conversation — so it carries
//! the hook's own process ancestry ([`RecordedLink`]), recorded when the
//! report was made, for the supervisor's per-kind attribution to read. The
//! supervisor still treats every field as untrusted input: it bounds the read
//! and re-applies the attribution budgets before using the evidence.

use crate::procs;
use serde::{Deserialize, Serialize};
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// The directory under the state directory that holds one drop directory
/// per session.
pub const REPORTS_DIR: &str = "hook-reports";

/// The version of the report file format this build writes and reads. A
/// file carrying another version is refused, not guessed at: within one
/// installation the hook and the supervisor are the same binary, and the
/// upgrade gap where they differ is accepted as a briefly missed report.
pub const FORMAT_VERSION: u32 = 1;

/// Prefix of a report the hook is still writing. The supervisor ignores
/// these, and removes ones old enough that no hook can still be writing them.
pub const TEMP_PREFIX: &str = ".tmp-";

/// Prefix of a slot the supervisor has taken for processing. One left over
/// at the start of a pass belongs to a supervisor that died mid-pass, and is
/// put back.
pub const TAKEN_PREFIX: &str = ".taken-";

/// Prefix of a prompt or `Stop` that the supervisor had taken and couldn't put
/// back, because the slot held a newer one by then. Its content no longer
/// matters. It tells the next pass that a report was lost, as
/// [`HookReport::replaced_waiting`] does when the hook is the one to know.
pub(crate) const LOST_PREFIX: &str = ".lost-";

/// Largest report file the supervisor reads. A report is a few hundred
/// bytes plus its ancestry, whose command lines the hook bounds at 1 MiB in
/// total; base64 grows that by a third. The hook drops ancestry links from
/// the top to stay under this (see `serialize_within_cap`), so anything
/// larger was not written by this build's hook and is refused unread.
pub const MAX_REPORT_FILE_BYTES: u64 = 2 * 1024 * 1024;

/// Longest recorded working directory the supervisor keeps; longer is not a
/// real working directory, and the link is read as having none.
const MAX_CWD_BYTES: usize = 4096;

/// Longest session id this module will turn into a directory name.
const MAX_SESSION_ID_BYTES: usize = 128;

/// One report slot in a session's drop directory. See the module docs for
/// why there are exactly these four.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// The latest independently usable report.
    Latest,
    /// Codex or Grok's latest `SessionStart`, selecting a conversation.
    Selection,
    /// Grok's latest `UserPromptSubmit`, which enriches the selected conversation
    /// or returns to an earlier one.
    Prompt,
    /// Codex's or Grok's latest `Stop`, enriching the selected conversation.
    Enrichment,
}

impl Slot {
    /// The order the supervisor applies slots in. Selection comes
    /// before its enrichment, because an enrichment is only accepted for a
    /// conversation already selected. A pass swaps the prompt and the
    /// enrichment when the enrichment happened first
    /// (`service::report_files::drain_session_dir`).
    pub const DRAIN_ORDER: [Slot; 4] = [
        Slot::Selection,
        Slot::Prompt,
        Slot::Enrichment,
        Slot::Latest,
    ];

    /// The order the supervisor takes slots in before applying any:
    /// a prompt before the enrichment and both before the selection, so that
    /// whatever was written just before a report the pass takes is taken by
    /// the same pass (see `service::report_files::drain_session_dir`).
    pub const TAKE_ORDER: [Slot; 4] = [
        Slot::Latest,
        Slot::Prompt,
        Slot::Enrichment,
        Slot::Selection,
    ];

    /// Whether a report here can matter after a later one of its kind has
    /// replaced it. Only Grok's are, which say when its turns start and end
    /// (R-J5WYD). For the other slots the newest report says it all.
    pub(crate) fn loss_matters(self) -> bool {
        match self {
            Slot::Prompt | Slot::Enrichment => true,
            Slot::Latest | Slot::Selection => false,
        }
    }

    /// The slot's file name, and the word naming it in private file names.
    pub fn name(self) -> &'static str {
        match self {
            Slot::Latest => "latest",
            Slot::Selection => "selection",
            Slot::Prompt => "prompt",
            Slot::Enrichment => "enrichment",
        }
    }

    /// The slot's file name in the drop directory.
    pub fn file_name(self) -> String {
        format!("{}.json", self.name())
    }
}

/// One conversation report as the hook wrote it.
///
/// After `version`: `vendor` is the entry point the report came through
/// (never inferred from the payload), `conversation` the vendor's id or
/// encoded locator, `source` the vendor's reason for the hook, and the three
/// optional JSON values raw vendor evidence that admission validates rather
/// than the hook. `ancestry` is the hook's own process chain, recorded when
/// it made the report, from the hook upwards (what attribution reads), or `None`
/// when the hook could not read it (the supervisor then refuses the report,
/// whatever its vendor: without it, the report cannot be tied to the
/// session's current launch).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookReport {
    pub version: u32,
    pub vendor: farhelm_proto::ReportVendor,
    pub conversation: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript_path: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hook_event_name: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<serde_json::Value>,
    /// When the event happened, in the vendor's own RFC 3339 spelling. Only Grok's hook sets it.
    ///
    /// Optional without a new `FORMAT_VERSION`: a supervisor that doesn't know the field ignores it and treats the
    /// report as it always did, where a new version would make it refuse every agent's reports. A report without it
    /// can enrich but never select by prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_time: Option<String>,
    /// Whether this report took the place of a prompt or `Stop` the supervisor had not settled. [`write_report`] sets it.
    ///
    /// Grok's prompts select only in a conversation known to be at rest (R-J5WYD), and the lost report may have been the
    /// one that says it wasn't. So the supervisor forgets every rest it knew when it sees this. Like `event_time`, it
    /// needs no new `FORMAT_VERSION`: a supervisor that doesn't know it never selects by prompt.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replaced_waiting: bool,
    #[serde(default)]
    pub ancestry: Option<Vec<RecordedLink>>,
    /// Why ancestry collection stopped before running out of parents (an
    /// ancestor that could not be read, one that changed mid-walk), or
    /// `None` when it reached the top. Context for a refusal when the
    /// session's terminal root is not in the chain; never a reason by itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ancestry_ended: Option<String>,
}

impl HookReport {
    /// Ask the integration which durable slot this event replaces. Selection
    /// and enrichment must survive independently while the supervisor is down.
    pub fn slot(&self) -> Slot {
        crate::agent_kind::conversation_report_slot(
            self.vendor,
            self.hook_event_name.as_ref().and_then(|v| v.as_str()),
        )
    }

    /// Whether both reports say when they happened and this one happened first.
    pub(crate) fn happened_before(&self, other: &Self) -> bool {
        match (&self.event_time, &other.event_time) {
            (Some(own), Some(other)) => crate::agent_kind::grok_event_precedes(own, other),
            _ => false,
        }
    }

    /// Grok reports carry file evidence in the same field as the runtime ID. Keep the ID available to the
    /// committed witness even when the diagnostic locator exceeds the display limit.
    pub(crate) fn acknowledgment_runtime_id(&self) -> Option<String> {
        crate::agent_kind::acknowledgment_runtime_id(self.vendor, &self.conversation)
    }

    /// Decode the recorded ancestry into attribution evidence.
    ///
    /// The file is input to the supervisor, so its evidence is bounded again
    /// rather than trusted to be what this build's hook wrote: at most
    /// [`procs::MAX_ATTRIBUTION_ANCESTORS`] links here, and anchoring at the
    /// session's terminal root (`procs::anchor_chain`) refuses a chain with a link
    /// over the per-process command-line budget or a slice over the walk
    /// budget. Collection never records such a link, so one can only come
    /// from a file this build did not write. `Ok(None)` is a report written
    /// without ancestry.
    pub(crate) fn chain(&self) -> Result<Option<Vec<procs::ChainLink>>, String> {
        let Some(links) = &self.ancestry else {
            return Ok(None);
        };
        if links.len() > procs::MAX_ATTRIBUTION_ANCESTORS {
            return Err("the report's process ancestry is longer than attribution allows".into());
        }
        links
            .iter()
            .map(RecordedLink::decode)
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }
}

/// One link of a hook's process ancestry, as recorded in a report file.
///
/// The byte fields are base64 because executable paths, command lines, and
/// working directories are arbitrary bytes, not UTF-8, and attribution
/// matches them byte for byte.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordedLink {
    pub pid: u32,
    pub ppid: u32,
    /// The kernel start token: opaque, comparable only with another token
    /// read on the same boot (see `procs`).
    pub start: u64,
    pub exe: String,
    pub argv: Option<Vec<String>>,
    pub cwd: Option<String>,
}

impl From<&procs::ChainLink> for RecordedLink {
    fn from(link: &procs::ChainLink) -> Self {
        RecordedLink::encode(link)
    }
}

impl RecordedLink {
    fn encode(link: &procs::ChainLink) -> Self {
        use base64::Engine as _;
        let b64 = |bytes: &[u8]| base64::engine::general_purpose::STANDARD.encode(bytes);
        RecordedLink {
            pid: link.pid,
            ppid: link.ppid,
            start: link.start,
            exe: b64(&link.exe),
            argv: link
                .argv
                .as_ref()
                .map(|argv| argv.iter().map(|arg| b64(arg)).collect()),
            cwd: link.cwd.as_deref().map(b64),
        }
    }

    fn decode(&self) -> Result<procs::ChainLink, String> {
        use base64::Engine as _;
        let unb64 = |text: &str| {
            base64::engine::general_purpose::STANDARD
                .decode(text)
                .map_err(|_| "the report's process ancestry is not valid base64".to_string())
        };
        let argv = match &self.argv {
            None => None,
            Some(argv) => Some(
                argv.iter()
                    .map(|arg| unb64(arg))
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        };
        Ok(procs::ChainLink {
            pid: self.pid,
            ppid: self.ppid,
            start: self.start,
            exe: unb64(&self.exe)?,
            argv,
            cwd: self
                .cwd
                .as_deref()
                .map(unb64)
                .transpose()?
                .filter(|cwd| cwd.len() <= MAX_CWD_BYTES),
        })
    }
}

/// A hook's own recorded ancestry, ready to go into a [`HookReport`]'s
/// `ancestry` and `ancestry_ended`.
pub struct RecordedAncestry {
    pub links: Vec<RecordedLink>,
    pub ended: Option<String>,
}

/// Record the calling process's own ancestry for a report: the hook, its
/// parents, and so on up to wherever collection stops (see
/// `procs::collect_ancestry`). The hook does not know which process is the
/// session's terminal root; the supervisor finds it in the chain later.
pub fn record_own_ancestry() -> Result<RecordedAncestry, String> {
    let me = procs::ProcessIdentity::read(std::process::id())
        .ok_or_else(|| "this process's own identity could not be read".to_string())?;
    let ancestry = procs::collect_ancestry(me)?;
    Ok(RecordedAncestry {
        links: ancestry.links.iter().map(RecordedLink::encode).collect(),
        ended: ancestry.ended,
    })
}

/// The drop directory for one session, or `None` when the session id could
/// not safely be a single directory name.
///
/// Session ids are UUIDs minted by the supervisor, but the hook reads its id
/// from the environment, so it is checked here rather than trusted to stay
/// inside [`REPORTS_DIR`]: only ASCII letters, digits, `-` and `_`, at most
/// 128 bytes.
pub fn session_dir(state_dir: &Path, session_id: &str) -> Option<PathBuf> {
    let safe = !session_id.is_empty()
        && session_id.len() <= MAX_SESSION_ID_BYTES
        && session_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    safe.then(|| state_dir.join(REPORTS_DIR).join(session_id))
}

/// Write `report` into its slot in the session's drop directory, replacing
/// whatever report the slot held.
///
/// The report is written under a private temporary name and published
/// whole, so the supervisor reads either the old report or the new one,
/// never part of one. Creates [`REPORTS_DIR`] and the session's directory
/// (private to the user) when missing, but never the state directory itself:
/// a state directory that does not exist means no supervisor ever ran for
/// this session there, and creating one would only leave a stray tree behind.
///
/// A prompt or `Stop` that takes the place of a waiting one is written with
/// `replaced_waiting` set: see [`publish`].
pub fn write_report(
    state_dir: &Path,
    session_id: &str,
    report: &HookReport,
) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt as _;
    let dir = session_dir(state_dir, session_id).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "the session id cannot name a report directory",
        )
    })?;
    for path in [state_dir.join(REPORTS_DIR), dir.clone()] {
        match std::fs::DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    publish(&dir, report)
}

/// Put `report` into its slot. A prompt or `Stop` goes in unmarked only if
/// this call creates the slot's file.
///
/// A hard link fails if the name exists, so of two hooks at once the second
/// learns that it is about to replace a report, and marks its own. A report the
/// supervisor has taken leaves the slot empty and isn't lost: either it is
/// settled, or the supervisor notices that it can't be put back. If the link
/// fails for any other reason, the report is marked too. That costs the user at
/// most one more prompt, where giving up would lose the report.
fn publish(dir: &Path, report: &HookReport) -> std::io::Result<()> {
    let slot = report.slot();
    let public = dir.join(slot.file_name());
    if !slot.loss_matters() {
        return replace_with(dir, report, &public);
    }
    let temp = write_temp(dir, report)?;
    let created = std::fs::hard_link(&temp, &public);
    let _ = std::fs::remove_file(&temp);
    if created.is_ok() {
        return Ok(());
    }
    let marked = HookReport {
        replaced_waiting: true,
        ..report.clone()
    };
    replace_with(dir, &marked, &public)
}

/// Rename a complete copy of `report` over whatever `public` holds.
fn replace_with(dir: &Path, report: &HookReport, public: &Path) -> std::io::Result<()> {
    let temp = write_temp(dir, report)?;
    let renamed = std::fs::rename(&temp, public);
    if renamed.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    renamed
}

/// Write `report` under a private name in `dir` and return its path. Nothing
/// is left behind if that fails.
fn write_temp(dir: &Path, report: &HookReport) -> std::io::Result<PathBuf> {
    use std::os::unix::fs::OpenOptionsExt as _;
    let bytes = serialize_within_cap(report)?;
    // Unique per process and instant, so two hooks firing at once never
    // write into each other's temporary file.
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let temp = dir.join(format!(
        "{TEMP_PREFIX}{}-{}-{nonce}",
        report.slot().name(),
        std::process::id()
    ));
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)
        .and_then(|mut file| file.write_all(&bytes));
    match written {
        Ok(()) => Ok(temp),
        Err(error) => {
            let _ = std::fs::remove_file(&temp);
            Err(error)
        }
    }
}

/// Why a report file could not be read, split by what the reader should do
/// about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReadError {
    /// Opening or reading the file failed (a descriptor shortage, a storage
    /// error): the report itself may be fine, so it is kept for a later try.
    Io(String),
    /// The file is not a report this build reads: larger than any it
    /// writes, not JSON of this shape, or another format version. Trying
    /// again cannot change that.
    Invalid(String),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReadError::Io(reason) | ReadError::Invalid(reason) => f.write_str(reason),
        }
    }
}

/// Serialize `report`, dropping ancestry links from the top until the file
/// fits [`MAX_REPORT_FILE_BYTES`].
///
/// The walk budget bounds command-line bytes, not the JSON around them, and
/// many short arguments cost far more as base64 strings than they count
/// against that budget; a file over the cap would be refused unread. The
/// links that go are the ones furthest from the hook, above the session's
/// terminal root in any real ancestry, and `ancestry_ended` says the chain was
/// cut, so a report that loses its root to this is refused with that reason.
///
/// The cut can also drop the link of the terminal host just above the root. It
/// is only missed when the session has lost its terminal by the time the
/// report is applied (`procs::anchor_below_host`); such a report is refused.
fn serialize_within_cap(report: &HookReport) -> std::io::Result<Vec<u8>> {
    let bytes = serde_json::to_vec(report)?;
    let Some(links) = report.ancestry.as_ref() else {
        return Ok(bytes);
    };
    if bytes.len() as u64 <= MAX_REPORT_FILE_BYTES {
        return Ok(bytes);
    }
    // Measure everything but the links once, with the cut noted, then keep
    // as many links from the hook's end as fit beside it, counting each
    // link's own encoding and the comma that separates it.
    const CUT: &str = "the recorded ancestry was cut to fit the report file";
    let mut trimmed = report.clone();
    trimmed.ancestry_ended = Some(match &report.ancestry_ended {
        Some(ended) => format!("{ended}; {CUT}"),
        None => CUT.to_string(),
    });
    trimmed.ancestry = Some(Vec::new());
    let mut used = serde_json::to_vec(&trimmed)?.len() as u64;
    let mut keep = 0;
    for link in links {
        let cost = serde_json::to_vec(link)?.len() as u64 + 1;
        if used + cost > MAX_REPORT_FILE_BYTES {
            break;
        }
        used += cost;
        keep += 1;
    }
    trimmed.ancestry = Some(links[..keep].to_vec());
    Ok(serde_json::to_vec(&trimmed)?)
}

/// Read one report file, refusing anything this build would not have
/// written: larger than [`MAX_REPORT_FILE_BYTES`], not JSON of this shape,
/// or another [`FORMAT_VERSION`]. The error says whether the file failed to
/// read or failed to be a report (see [`ReadError`]), as a sentence for the
/// supervisor's log.
pub(crate) fn read_report(path: &Path) -> Result<HookReport, ReadError> {
    use std::io::Read as _;
    // A slot that is not a plain file (a directory, a symlink loop) will
    // not become one by waiting; anything else that stops the open (a
    // descriptor shortage, a permission or storage error) might.
    let file = std::fs::File::open(path).map_err(|error| {
        let reason = format!("could not open it: {error}");
        if error.kind() == std::io::ErrorKind::IsADirectory
            || error.raw_os_error() == Some(libc::ELOOP)
        {
            ReadError::Invalid(reason)
        } else {
            ReadError::Io(reason)
        }
    })?;
    let mut bytes = Vec::new();
    file.take(MAX_REPORT_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| ReadError::Io(format!("could not read it: {error}")))?;
    if bytes.len() as u64 > MAX_REPORT_FILE_BYTES {
        return Err(ReadError::Invalid(
            "it is larger than any report this build writes".into(),
        ));
    }
    let report: HookReport = serde_json::from_slice(&bytes)
        .map_err(|error| ReadError::Invalid(format!("it is not a report: {error}")))?;
    if report.version != FORMAT_VERSION {
        return Err(ReadError::Invalid(format!(
            "it is report format {}, and this build reads only {FORMAT_VERSION}",
            report.version
        )));
    }
    Ok(report)
}

// ---------------------------------------------------------------------------
// The per-session hook log
// ---------------------------------------------------------------------------
//
// `<state_dir>/hook-log/<session-id>.log` is the one place a report's fate is
// visible to a person: the hook may not print, and the supervisor that judges
// the report runs later and elsewhere. Two writers share it, one line each:
// the hook, for what its run did (`written`, `bad-payload`, ...; see the
// `farhelm` crate's `hook` module), and the supervisor, for its verdict on
// each report it settles (`acked`, or `refused` with the reason). Both render
// through [`render_log_line`] and append through [`append_hook_log`], so the
// line shape and its sanitizing have one definition. A tab separates a
// hook's optional event or the supervisor's admission outcome from the
// sanitized identity and source.

/// Size past which the hook log is truncated before the next append.
///
/// Truncation rather than rotation is deliberate: this file is a
/// last-resort diagnostic for a session someone is actively looking at,
/// and losing an old line is cheaper than owning a rotation scheme (and
/// its own failure modes) for a file nothing else reads.
pub const MAX_LOG_BYTES: u64 = 64 * 1024;

/// Longest conversation id a log line carries, in characters.
const MAX_LOGGED_ID_CHARS: usize = 128;

/// Render one hook-log line:
/// `<unix-seconds> <word> [<detail> ]<conversation-id> <source>`, with the
/// identity pair present only when `about` names one and an empty source
/// rendered as `-` so the line keeps a fixed shape (a trailing space is
/// invisible in a log and turns "no source" into "unparsable line"). Every
/// interpolated value is sanitized; see `sanitize`.
pub fn render_log_line(
    seconds: u64,
    word: &str,
    detail: &str,
    about: Option<(&str, &str)>,
) -> String {
    let mut line = format!("{seconds} {word}");
    if !detail.is_empty() {
        line.push(' ');
        line.push_str(&sanitize(detail, 512, false));
    }
    if let Some((conversation, source)) = about {
        line.push(' ');
        line.push_str(&sanitize(conversation, MAX_LOGGED_ID_CHARS, true));
        line.push(' ');
        if source.is_empty() {
            line.push('-');
        } else {
            line.push_str(&sanitize(source, 64, true));
        }
    }
    line
}

/// A settled report can acknowledge an event without committing its identity to the launch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportAdmission {
    /// The generation-fenced store write succeeded for this launch.
    Committed { generation: i64 },
    /// The acknowledgment intentionally left the binding unchanged.
    Ignored,
    /// The launch's own process reported on a conversation that isn't the
    /// selected one. Farhelm kept what that says about the process (Grok's
    /// record of conversations at rest, R-J5WYD) and left the binding
    /// unchanged.
    Noted,
}

/// Preserve the acknowledgment and its identity fields for older readers. The tab suffix supplies the write proof.
pub(crate) fn render_acknowledgment(
    seconds: u64,
    about: (&str, &str),
    admission: ReportAdmission,
    runtime_id: Option<&str>,
) -> String {
    let mut line = render_log_line(seconds, "acked", "", Some(about));
    match admission {
        ReportAdmission::Committed { generation } => {
            line.push_str(&format!("\tcommitted gen={generation}"));
            if let Some(id) = runtime_id {
                line.push_str(" id=");
                line.push_str(&sanitize(id, MAX_LOGGED_ID_CHARS, true));
            }
        }
        ReportAdmission::Ignored => line.push_str("\tignored"),
        ReportAdmission::Noted => line.push_str("\tnoted"),
    }
    line
}

/// The fields readers can rely on even when free-form detail precedes the identity pair.
pub struct HookLogLine<'a> {
    pub word: &'a str,
    pub detail: &'a str,
    pub about: Option<(&'a str, &'a str)>,
    pub suffix: Option<&'a str>,
    /// A bare acknowledgment from an older supervisor supplies no evidence of a store write.
    pub admission: Option<ReportAdmission>,
    /// The full runtime ID, when the displayed conversation field contains a bounded locator.
    committed_runtime_id: Option<&'a str>,
}

impl<'a> HookLogLine<'a> {
    /// Prefer the bounded runtime ID when the base field contains truncated locator evidence.
    pub fn identity(&self) -> Option<&'a str> {
        self.committed_runtime_id
            .or_else(|| self.about.map(|(id, _)| id))
    }
}

/// The hook's `bad-payload` reason for a report that names a sub-agent by a string `agent_id`.
pub const SUBAGENT_REPORT: &str = "subagent-report";

/// The hook's `bad-payload` reason for a report whose `agent_id` is present but not a string.
pub const AGENT_ID_NOT_A_STRING: &str = "agent-id-not-a-string";

/// The `bad-payload` reasons the hook logs together with the refused report's identity pair.
///
/// A sub-agent's payload parses in full, so the hook knows which conversation it refused and names it
/// (`bad-payload subagent-report conv-sub -`). Every other `bad-payload` line is written before there is an id to name,
/// and some of those details are free-form text (`no-reader: <io error>`, `expected --id and one value`), so a reader may
/// split a trailing identity pair off a `bad-payload` line only after one of these reasons. The hook spells its refusals
/// with these same constants; a new sub-agent refusal reason must be added here too, or [`parse_log_line`] leaves its
/// identity pair inside the detail (the hook's own sub-agent test parses its lines to catch that).
pub const SUBAGENT_REFUSAL_REASONS: [&str; 2] = [SUBAGENT_REPORT, AGENT_ID_NOT_A_STRING];

/// Read one hook-log line without letting a free-form detail or sanitized vendor value become an admission marker.
///
/// The `<conversation> <source>` pair lands in [`HookLogLine::about`] for every line shape that carries one: the
/// supervisor's `acked` and `refused` verdicts (except `refused unreadable ...`, which had no identity to name), the
/// hook's `written` and `write-failed` outcomes, and its `bad-payload` refusal of a sub-agent report
/// ([`SUBAGENT_REFUSAL_REASONS`]). Any other word keeps its whole payload as detail, because the hook logs those before a
/// payload has parsed and their detail may itself contain spaces.
pub fn parse_log_line(line: &str) -> Option<HookLogLine<'_>> {
    let (body, suffix) = line
        .split_once('\t')
        .map_or((line, None), |(body, suffix)| (body, Some(suffix)));
    let (seconds, remainder) = body.split_once(' ')?;
    seconds.parse::<u64>().ok()?;
    let (word, payload) = remainder.split_once(' ').unwrap_or((remainder, ""));
    if word.is_empty() {
        return None;
    }
    let (about, detail) = match word {
        "acked" => (exact_identity_pair(payload), ""),
        "refused" if payload.starts_with("unreadable ") => (None, payload),
        "bad-payload" => payload
            .split_once(' ')
            .filter(|(reason, _)| SUBAGENT_REFUSAL_REASONS.contains(reason))
            .and_then(|(reason, pair)| exact_identity_pair(pair).map(|about| (Some(about), reason)))
            .unwrap_or((None, payload)),
        // These always end in the identity pair, after a detail that may contain spaces (the
        // supervisor's refusal reason, the hook's I/O error), so the pair is taken from the right.
        "written" | "write-failed" | "refused" => {
            let mut fields = payload.rsplitn(3, ' ');
            let about = fields
                .next()
                .zip(fields.next())
                .map(|(source, id)| (id, source));
            (about, fields.next().unwrap_or_default())
        }
        _ => (None, payload),
    };
    let (admission, committed_runtime_id) = match (word, about, suffix) {
        ("acked", Some(_), Some("ignored")) => (Some(ReportAdmission::Ignored), None),
        ("acked", Some(_), Some("noted")) => (Some(ReportAdmission::Noted), None),
        ("acked", Some(_), Some(suffix)) => parse_commit_suffix(suffix)
            .map_or((None, None), |(admission, id)| (Some(admission), id)),
        _ => (None, None),
    };
    Some(HookLogLine {
        word,
        detail,
        about,
        suffix,
        admission,
        committed_runtime_id,
    })
}

/// Split `text` into an identity pair only when it is exactly two non-empty fields.
///
/// Used where nothing may follow the pair, so a third field means the text was not an identity pair at all rather than a
/// pair with a source that happens to contain a space (the writer replaces whitespace in both identity fields with `_`).
fn exact_identity_pair(text: &str) -> Option<(&str, &str)> {
    text.split_once(' ').filter(|(id, source)| {
        !id.is_empty() && !source.is_empty() && !source.contains(char::is_whitespace)
    })
}

/// The optional runtime ID must occupy a complete field inside the supervisor's commit suffix.
fn parse_commit_suffix(suffix: &str) -> Option<(ReportAdmission, Option<&str>)> {
    let commit = suffix.strip_prefix("committed gen=")?;
    let (generation, runtime_id) = match commit.split_once(" id=") {
        Some((generation, runtime_id))
            if farhelm_proto::conversation::is_plausible_conversation_id(runtime_id) =>
        {
            (generation, Some(runtime_id))
        }
        Some(_) => return None,
        None => (commit, None),
    };
    let generation = generation.parse().ok()?;
    Some((ReportAdmission::Committed { generation }, runtime_id))
}

/// Make a value safe to interpolate into one log line.
///
/// Every character [`farhelm_proto::text::is_presentation_unsafe`] names
/// becomes `_`. Control characters are the obvious case: they stop an
/// agent-supplied conversation id from embedding a newline and forging an
/// extra line. The rest do the same damage without being controls (line
/// separators many viewers break on, bidi controls that make a `refused` line
/// render as a `written` one) or let two different ids read identically
/// (zero-width characters), which in an audit log is the same lie.
/// `single_token` additionally collapses spaces, and is used for the
/// trailing identity fields: those are positional, so a space inside one
/// would silently shift the other. Free-form detail keeps its spaces,
/// because an I/O error is a sentence and mangling it would defeat the
/// log's only purpose.
///
/// The length cap is counted in chars and applied before replacement, so a
/// hostile value cannot outgrow its field.
fn sanitize(value: &str, max_chars: usize, single_token: bool) -> String {
    value
        .chars()
        .take(max_chars)
        .map(|c| {
            if farhelm_proto::text::is_presentation_unsafe(c) || (single_token && c.is_whitespace())
            {
                '_'
            } else {
                c
            }
        })
        .collect()
}

/// Append one line to the hook log, ignoring every failure.
///
/// Creates the log's own directory 0700 if missing — it holds one file per
/// session under the supervisor's state directory, and nothing outside
/// that state directory has any business reading them — but never the
/// state directory itself. Truncates the file
/// first when it has grown past [`MAX_LOG_BYTES`].
///
/// ## One line, one write
///
/// The line and its trailing newline go out in a SINGLE `write_all`, never
/// as a `writeln!` that may reach the descriptor in pieces. There is no
/// locking here and deliberately so: several agents can be launched in one
/// session, and the supervisor appends its verdicts to the same file, so two
/// writers appending at once would, with a split write, interleave halfway
/// through a line and destroy the one property this format promises. With one write per line the worst case is whole lines
/// out of order, which costs a reader nothing. This relies on
/// `O_APPEND` + a single small write, which is atomic on the local
/// filesystems this file lives on; it is a diagnostic, not a ledger, and
/// that is the right amount of guarantee to buy for it.
///
/// ## Why no symlink hardening
///
/// The path is inside the supervisor's own 0700 state directory. Any
/// process able to plant a symlink or a FIFO there already holds the
/// session credential sitting beside it and already has the user's own
/// file access, so `O_NOFOLLOW` would defend a boundary that was crossed
/// before this function ran.
///
/// Nothing here reports failure, by design: this function exists to
/// explain a broken run, and a hook (or a report) that fails because its
/// own diagnostics failed would be the worst outcome of all.
pub fn append_hook_log(path: &Path, line: &str) {
    use std::os::unix::fs::DirBuilderExt as _;

    // Only the log's own directory is created, never the state directory
    // above it: a hook pointed at a state directory that does not exist
    // has no supervisor to explain anything to, and creating one would leave
    // a stray tree behind (the same rule `write_report` keeps).
    if let Some(parent) = path.parent() {
        let _ = std::fs::DirBuilder::new().mode(0o700).create(parent);
    }
    if std::fs::metadata(path).is_ok_and(|meta| meta.len() > MAX_LOG_BYTES) {
        // Truncate rather than rotate; see MAX_LOG_BYTES.
        let _ = std::fs::File::create(path);
    }
    let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    else {
        return;
    };
    let _ = file.write_all(format!("{line}\n").as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::ReportVendor;

    /// Keep acknowledgment identity compatible while proving exactly which durable generation accepted the report.
    #[test]
    fn hook_log_separates_committed_ignored_noted_and_historical_acknowledgments() {
        let committed = render_acknowledgment(
            12,
            ("conv-1", "resume"),
            ReportAdmission::Committed { generation: 7 },
            None,
        );
        let ignored = render_acknowledgment(12, ("conv-1", ""), ReportAdmission::Ignored, None);
        assert_eq!(committed, "12 acked conv-1 resume\tcommitted gen=7");
        assert_eq!(ignored, "12 acked conv-1 -\tignored");
        let parsed = parse_log_line(&committed).unwrap();
        assert_eq!(parsed.about, Some(("conv-1", "resume")));
        assert_eq!(
            parsed.admission,
            Some(ReportAdmission::Committed { generation: 7 })
        );
        assert_eq!(
            parse_log_line(&ignored).unwrap().admission,
            Some(ReportAdmission::Ignored)
        );
        let noted = render_acknowledgment(12, ("conv-1", ""), ReportAdmission::Noted, None);
        assert_eq!(noted, "12 acked conv-1 -\tnoted");
        assert_eq!(
            parse_log_line(&noted).unwrap().admission,
            Some(ReportAdmission::Noted)
        );
        let historical = parse_log_line("11 acked conv-1 resume").unwrap();
        assert_eq!(historical.about, Some(("conv-1", "resume")));
        assert_eq!(historical.admission, None);
    }

    /// Truncating a Grok locator must leave the complete runtime ID in the supervisor's committed witness.
    #[test]
    fn hook_log_preserves_the_longest_grok_id_when_its_display_locator_is_truncated() {
        let id = "x".repeat(farhelm_proto::conversation::MAX_CONVERSATION_ID_LEN);
        let path = format!("/session/{}/updates.jsonl", "p".repeat(200));
        let mut grok = report(ReportVendor::Grok, Some("SessionStart"));
        grok.conversation =
            crate::agent_kind::grok::GrokLocator::reported(id.clone(), Some(path), None)
                .unwrap()
                .encode()
                .unwrap();
        let runtime = grok.acknowledgment_runtime_id();
        let line = render_acknowledgment(
            12,
            (&grok.conversation, "load"),
            ReportAdmission::Committed { generation: 7 },
            runtime.as_deref(),
        );
        let parsed = parse_log_line(&line).unwrap();
        assert!(
            !parsed.about.unwrap().0.contains(&id),
            "the display locator reached its cap"
        );
        assert_eq!(parsed.identity(), Some(id.as_str()));
        assert_eq!(
            parsed.admission,
            Some(ReportAdmission::Committed { generation: 7 })
        );
    }

    /// A control character in a report value cannot create a second structured suffix or a committed verdict.
    #[test]
    fn hook_log_admission_requires_the_supervisors_typed_suffix() {
        let written = render_log_line(
            12,
            "written",
            "no-ancestry: error details",
            Some(("id\tcommitted gen=7", "")),
        );
        let entry = parse_log_line(&written).unwrap();
        assert_eq!(entry.about, Some(("id_committed_gen=7", "-")));
        assert_eq!(entry.suffix, None);
        let forged = parse_log_line("12 written conv-1 -\tcommitted gen=7").unwrap();
        assert_eq!(forged.admission, None);
        let refused =
            parse_log_line("12 refused invalid-request several words conv-1 resume").unwrap();
        assert_eq!(refused.about, Some(("conv-1", "resume")));
    }

    /// A refusal with no decoded identity uses reserved detail. An ordinary report can still name that word.
    #[test]
    fn hook_log_reserves_unreadable_only_for_refusal_detail() {
        let written = parse_log_line("12 written unreadable -").unwrap();
        assert_eq!(written.about, Some(("unreadable", "-")));
        assert_eq!(written.detail, "");
        let refused = parse_log_line("12 refused unreadable several words").unwrap();
        assert_eq!(refused.about, None);
        assert_eq!(refused.detail, "unreadable several words");
    }

    /// A hook that could not save its report still names the conversation it was for, after an I/O error that has spaces.
    ///
    /// Why: tests read hook logs through this parser. Before the `write-failed` shape was parsed, its identity pair
    /// stayed inside `detail` and `about` read as `None`, so an assertion that a failed write carried no identity
    /// passed against a line that plainly carried one.
    #[test]
    fn hook_log_splits_the_identity_pair_off_a_write_failure() {
        let line = render_log_line(
            12,
            "write-failed",
            "No such file or directory (os error 2)",
            Some(("conv-1", "")),
        );
        let entry = parse_log_line(&line).unwrap();
        assert_eq!(entry.word, "write-failed");
        assert_eq!(entry.detail, "No such file or directory (os error 2)");
        assert_eq!(entry.about, Some(("conv-1", "-")));
        assert_eq!(entry.identity(), Some("conv-1"));

        let bare = parse_log_line("12 write-failed conv-1 startup").unwrap();
        assert_eq!(bare.detail, "");
        assert_eq!(bare.about, Some(("conv-1", "startup")));
    }

    /// Only a sub-agent refusal's `bad-payload` line carries an identity pair; every other reason keeps its whole text.
    ///
    /// Why: the hook names the refused conversation only when the payload parsed far enough to have one, which for
    /// `bad-payload` means the sub-agent refusals. The other reasons are one word or free-form text with spaces
    /// (`no-reader: <io error>`, `expected --id and one value`), and splitting their last two words off as an identity
    /// would make a test believe the hook named a conversation it never saw.
    #[test]
    fn hook_log_reads_an_identity_only_from_a_subagent_refusal() {
        for reason in SUBAGENT_REFUSAL_REASONS {
            let line = render_log_line(12, "bad-payload", reason, Some(("conv-sub", "")));
            let entry = parse_log_line(&line).unwrap();
            assert_eq!(entry.detail, reason, "{line}");
            assert_eq!(entry.about, Some(("conv-sub", "-")), "{line}");
        }

        for detail in [
            "unparsable",
            "missing-session-id",
            "no-reader: Resource temporarily unavailable (os error 11)",
            "expected --id and one value",
            "unsupported-hook-event conv-1 -",
        ] {
            let line = render_log_line(12, "bad-payload", detail, None);
            let entry = parse_log_line(&line).unwrap();
            assert_eq!(entry.detail, detail, "{line}");
            assert_eq!(entry.about, None, "{line}");
        }

        let malformed = parse_log_line("12 bad-payload subagent-report conv-sub - extra").unwrap();
        assert_eq!(malformed.about, None);
        assert_eq!(malformed.detail, "subagent-report conv-sub - extra");
    }

    fn report(vendor: ReportVendor, event: Option<&str>) -> HookReport {
        HookReport {
            event_time: None,
            replaced_waiting: false,
            version: FORMAT_VERSION,
            vendor,
            conversation: "conv-1".to_string(),
            source: "startup".to_string(),
            transcript_path: None,
            hook_event_name: event.map(|e| serde_json::Value::String(e.to_string())),
            agent_id: None,
            ancestry: None,
            ancestry_ended: None,
        }
    }

    /// Codex and Grok keep selection independently of later confirmation.
    /// A supervisor outage must not lose the clear/new transition to a Stop;
    /// integrations with complete independent reports retain one latest slot.
    ///
    /// Why: Grok's enrichment is refused unless its selection was applied
    /// first. With one slot, enrichments made during a long supervisor
    /// outage would overwrite the selection and the conversation would be
    /// lost; the slot split is what keeps the drop directory bounded at three
    /// files without that loss.
    #[test]
    fn selecting_integrations_keep_enrichment_in_a_separate_slot() {
        assert_eq!(
            report(ReportVendor::Grok, Some("SessionStart")).slot(),
            Slot::Selection
        );
        assert_eq!(
            report(ReportVendor::Grok, Some("Stop")).slot(),
            Slot::Enrichment
        );
        assert_eq!(
            report(ReportVendor::Grok, Some("UserPromptSubmit")).slot(),
            Slot::Prompt,
            "a prompt can select, so the Stop after it must not replace it"
        );
        assert_eq!(
            report(ReportVendor::Codex, Some("SessionStart")).slot(),
            Slot::Selection
        );
        assert_eq!(
            report(ReportVendor::Codex, Some("Stop")).slot(),
            Slot::Enrichment
        );
        for vendor in [
            ReportVendor::Claude,
            ReportVendor::Goose,
            ReportVendor::Pi,
            ReportVendor::Omp,
            ReportVendor::Muse,
        ] {
            assert_eq!(report(vendor, Some("SessionStart")).slot(), Slot::Latest);
        }
        assert_eq!(
            Slot::DRAIN_ORDER
                .iter()
                .position(|slot| *slot == Slot::Selection),
            Some(0),
            "selection drains before enrichment"
        );
    }

    /// Spec: a written report replaces its slot whole, reads back
    /// unchanged, and leaves no temporary file behind; the hook creates the
    /// drop directories but not a missing state directory.
    ///
    /// Why: the supervisor may read the slot at any moment, so a report must
    /// appear in it atomically, and the latest report must win. Creating a
    /// state directory would scatter trees wherever a stray environment
    /// points.
    #[test]
    fn a_report_replaces_its_slot_atomically() {
        let state = farhelm_teststate::tempdir().expect("state dir");
        let mut first = report(ReportVendor::Claude, Some("SessionStart"));
        first.ancestry = Some(record_own_ancestry().expect("own ancestry").links);
        write_report(state.path(), "session-1", &first).expect("first write");
        let mut second = first.clone();
        second.conversation = "conv-2".to_string();
        write_report(state.path(), "session-1", &second).expect("second write");

        let dir = session_dir(state.path(), "session-1").expect("valid id");
        let names: Vec<_> = std::fs::read_dir(&dir)
            .expect("drop dir")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(names, ["latest.json"], "one slot file and nothing else");
        let read = read_report(&dir.join("latest.json")).expect("readable");
        assert_eq!(read.conversation, "conv-2");
        let chain = read.chain().expect("decodes").expect("has ancestry");
        assert_eq!(
            chain[0].pid,
            std::process::id(),
            "the chain starts at the writer"
        );

        let missing = state.path().join("no-such-state");
        assert!(write_report(&missing, "session-1", &first).is_err());
        assert!(!missing.exists(), "the state directory is never created");
    }

    /// A prompt or `Stop` says when it took the place of a waiting one.
    /// Specified: one that creates its slot's file doesn't, one that finds the
    /// file there does and leaves no temporary file, and the next one after that
    /// is settled doesn't. A report in another slot makes no difference, nor does
    /// another process's private file. Replacing a `SessionStart` is never
    /// marked.
    ///
    /// Why: the files keep only the last of each kind. Without this, a prompt
    /// Grok sent from its queue looks like the user's return once the reports
    /// that gave it away are gone (R-J5WYD). The private names belong to whoever
    /// made them and must not steer another process (R-7NVTN).
    #[test]
    fn a_report_says_when_it_replaced_a_waiting_one() {
        for event in ["UserPromptSubmit", "Stop"] {
            let state = farhelm_teststate::tempdir().expect("state dir");
            let write = |event, conversation: &str| {
                let report = HookReport {
                    conversation: conversation.to_string(),
                    ..report(ReportVendor::Grok, Some(event))
                };
                write_report(state.path(), "session-1", &report).expect("write");
            };
            for other in ["SessionStart", "UserPromptSubmit", "Stop"] {
                if other != event {
                    write(other, "other");
                }
            }
            let slot = report(ReportVendor::Grok, Some(event)).slot();
            let dir = session_dir(state.path(), "session-1").expect("valid id");
            for prefix in [TAKEN_PREFIX, TEMP_PREFIX] {
                std::fs::write(dir.join(format!("{prefix}{}-x", slot.name())), b"{}").unwrap();
            }
            let files = || std::fs::read_dir(&dir).expect("drop dir").count();
            let others = files();
            let path = dir.join(slot.file_name());
            let waiting = || {
                let read = read_report(&path).expect("readable");
                (read.conversation, read.replaced_waiting)
            };
            write(event, "first");
            assert_eq!(waiting(), ("first".to_string(), false), "{event}");
            write(event, "second");
            assert_eq!(waiting(), ("second".to_string(), true), "{event}");
            assert_eq!(files(), others + 1, "{event}: no temporary file is left");
            std::fs::remove_file(&path).expect("settle it");
            write(event, "third");
            assert_eq!(waiting(), ("third".to_string(), false), "{event}");
        }
        let state = farhelm_teststate::tempdir().expect("state dir");
        let start = report(ReportVendor::Grok, Some("SessionStart"));
        for _ in 0..2 {
            write_report(state.path(), "session-1", &start).expect("write");
        }
        let dir = session_dir(state.path(), "session-1").expect("valid id");
        let read = read_report(&dir.join(start.slot().file_name())).expect("readable");
        assert!(!read.replaced_waiting);
    }

    /// Spec: a report file's JSON shape — field names, the vendor's
    /// spelling, base64 byte fields, omitted empty optionals — is exactly
    /// this.
    ///
    /// Why: these files cross builds. A hook binary and a supervisor of
    /// different versions meet across an update, and the format version only
    /// helps if the shape under one version never drifts; a serde attribute
    /// change would compile and round-trip while writing files the other
    /// side cannot read. A field left out while empty reads back as empty
    /// under any name, so the optional ones are pinned with a value too, and
    /// the same JSON must survive being read and written again.
    #[test]
    fn the_report_file_shape_is_pinned() {
        let mut pinned = report(ReportVendor::Claude, Some("SessionStart"));
        pinned.ancestry = Some(vec![RecordedLink {
            pid: 2,
            ppid: 1,
            start: 3,
            exe: "L2Jpbi9zaA==".to_string(),
            argv: Some(vec!["c2g=".to_string()]),
            cwd: None,
        }]);
        let mut shape = serde_json::json!({
            "version": 1,
            "vendor": "claude",
            "conversation": "conv-1",
            "source": "startup",
            "hook_event_name": "SessionStart",
            "ancestry": [{
                "pid": 2,
                "ppid": 1,
                "start": 3,
                "exe": "L2Jpbi9zaA==",
                "argv": ["c2g="],
                "cwd": null,
            }],
        });
        assert_eq!(serde_json::to_value(&pinned).unwrap(), shape);

        pinned.transcript_path = Some("/transcript.jsonl".into());
        pinned.agent_id = Some("agent-1".into());
        pinned.ancestry_ended = Some("unreadable".to_string());
        pinned.event_time = Some("2027-01-02T05:46:53Z".to_string());
        pinned.replaced_waiting = true;
        shape["event_time"] = "2027-01-02T05:46:53Z".into();
        shape["replaced_waiting"] = true.into();
        shape["transcript_path"] = "/transcript.jsonl".into();
        shape["agent_id"] = "agent-1".into();
        shape["ancestry_ended"] = "unreadable".into();
        assert_eq!(serde_json::to_value(&pinned).unwrap(), shape);
        let read: HookReport = serde_json::from_value(shape.clone()).expect("reads its own shape");
        assert_eq!(serde_json::to_value(&read).unwrap(), shape);
    }

    /// Spec: a report whose ancestry would make the file larger than the
    /// supervisor reads is written with links dropped from the top until it
    /// fits, and says the chain was cut.
    ///
    /// Why: the walk budget counts command-line bytes, but many short
    /// arguments cost far more once encoded, and a file over the cap would be
    /// refused unread, losing the report. The links nearest the hook are the
    /// ones attribution needs, so those are kept.
    #[test]
    fn an_oversized_ancestry_is_cut_to_fit_the_file() {
        use base64::Engine as _;
        let state = farhelm_teststate::tempdir().expect("state dir");
        let short_args: Vec<String> = (0..30_000)
            .map(|_| base64::engine::general_purpose::STANDARD.encode(b"a"))
            .collect();
        let mut big = report(ReportVendor::Claude, None);
        big.ancestry = Some(
            (0..40u32)
                .map(|i| RecordedLink {
                    pid: 100 + i,
                    ppid: 101 + i,
                    start: 1,
                    exe: "L2Jpbi9zaA==".to_string(),
                    argv: Some(short_args.clone()),
                    cwd: None,
                })
                .collect(),
        );
        assert!(
            serde_json::to_vec(&big).unwrap().len() as u64 > MAX_REPORT_FILE_BYTES,
            "fixture premise: untrimmed, the report is over the cap"
        );
        write_report(state.path(), "session-1", &big).expect("write");
        let path = session_dir(state.path(), "session-1")
            .unwrap()
            .join(Slot::Latest.file_name());
        assert!(std::fs::metadata(&path).unwrap().len() <= MAX_REPORT_FILE_BYTES);
        let read = read_report(&path).expect("the cut report reads back");
        let links = read.ancestry.expect("ancestry kept");
        assert!(
            !links.is_empty() && links.len() < 40,
            "{} links",
            links.len()
        );
        assert_eq!(links[0].pid, 100, "the hook's end of the chain is kept");
        assert!(
            read.ancestry_ended
                .is_some_and(|ended| ended.contains("cut"))
        );
    }

    /// Spec: a session id that is not a plain single name is refused before
    /// anything is written.
    ///
    /// Why: the hook takes its session id from the environment, and an id
    /// like `../x` would otherwise write a report outside the drop tree.
    #[test]
    fn an_unsafe_session_id_names_no_directory() {
        let state = std::path::Path::new("/state");
        for id in ["", "..", "../x", "a/b", "a b", &"x".repeat(129)] {
            assert!(session_dir(state, id).is_none(), "{id:?}");
        }
        assert!(session_dir(state, "0c3b1f6e-5a1d-4c55-9f7e-2d1f7b0a9e11").is_some());
    }

    /// Spec: the reader refuses oversized files and other format versions,
    /// and a recorded command line over the per-process budget refuses the
    /// report at anchoring rather than being kept or cut short.
    ///
    /// Why: the file is input to the supervisor. Its bounds must hold even
    /// for a file this build's hook did not write, and a truncated command
    /// line could be mistaken by attribution for a whole one. The oversized
    /// file is a valid report padded with spaces, which reads at the limit,
    /// so only the size can refuse it one byte later.
    #[test]
    fn reading_rebounds_the_file_and_its_evidence() {
        let state = farhelm_teststate::tempdir().expect("state dir");
        let path = state.path().join("latest.json");
        let mut padded = serde_json::to_vec(&report(ReportVendor::Pi, None)).unwrap();
        padded.resize(MAX_REPORT_FILE_BYTES as usize, b' ');
        std::fs::write(&path, &padded).expect("write");
        read_report(&path).expect("a report of exactly the limit reads");
        padded.push(b' ');
        std::fs::write(&path, &padded).expect("write");
        assert!(
            matches!(
                read_report(&path),
                Err(ReadError::Invalid(reason)) if reason.contains("larger than any report")
            ),
            "oversized"
        );

        let mut future = report(ReportVendor::Pi, None);
        future.version = FORMAT_VERSION + 1;
        std::fs::write(&path, serde_json::to_vec(&future).unwrap()).expect("write");
        assert!(read_report(&path).is_err(), "another format version");

        use base64::Engine as _;
        let mut long = report(ReportVendor::Claude, None);
        long.ancestry = Some(vec![RecordedLink {
            pid: 1,
            ppid: 0,
            start: 1,
            exe: base64::engine::general_purpose::STANDARD.encode(b"/bin/sh"),
            argv: Some(vec![
                base64::engine::general_purpose::STANDARD.encode(vec![
                    b'x';
                    procs::MAX_ARGV_BYTES_PER_PROCESS
                        + 1
                ]),
            ]),
            cwd: None,
        }]);
        let chain = long.chain().expect("decodes").expect("has ancestry");
        let root = procs::TerminalAnchor {
            pid: 1,
            start: None,
        };
        let error = procs::anchor_chain(&chain, None, root).expect_err("over-budget argv refuses");
        assert!(error.contains("per-process evidence budget"), "{error}");
    }
}

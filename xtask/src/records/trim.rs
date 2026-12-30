//! Keeps the logs that never end small: an executor slot's log and the landing monitor's.
//!
//! A plan's log ends with the plan, but these two grow for as long as the slot exists, and every push carries a new
//! version of the whole file. Stock git sends such an update as a small delta. Artifacts was measured (2026-12-29)
//! sending the versions nearly whole: nine hours of pushes that git packs into 1.1 MB came to more than 79 MB, 93% of
//! the uncompressed content being five logs of 1.5 to 2.2 MB, and a clone that was a few hours behind could no longer
//! catch up in reasonable time. The cost of a push has to stay bounded, so the file does.
//!
//! [`trimmed`] is the text half: what a log becomes. `SlotClone::trim_log` (`clone` module) decides when it is safe to
//! replace the file, which is only right after the remote has confirmed it. The dropped entries are therefore always
//! in the repository's history, and the note this leaves in the log names a commit that has them.
//!
//! What this does not do: it knows nothing about the meaning of an entry. The current claim or scratch directory leaves
//! the live file like any other old entry, so the instructions have agents write their current state again after a trim,
//! and say where lasting rules go instead of a log (`plans/.agents/outside-files.md`, "Trimmed logs").

use super::names::RecordName;

/// The file both records keep their log in. Other files in the record are never touched.
pub const LOG_NAME: &str = "log.md";
/// A log's history is trimmed once it is larger than this.
pub const TRIM_ABOVE: usize = 200 * 1024;
/// About how much of the newest history a trim keeps. The gap to `TRIM_ABOVE` is what makes a trim rare: once in about
/// 100 KB of new entries, rather than at every push.
pub const KEEP: usize = 100 * 1024;
/// How far past the intended cut an entry's start is looked for.
const BOUNDARY_SEARCH: usize = 8 * 1024;
/// The heading that starts the landing log's entries. Everything above it is state the monitor and `landing.py`
/// rewrite in place, so it is always kept.
pub const LANDING_HISTORY: &str = "## History";

/// Where the part of a log that may be trimmed starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// An executor's log: only a title on the first line is kept.
    Executor,
    /// The monitor's log: everything through the `## History` heading is kept. A log without it is left alone.
    Landing,
}

impl Layout {
    /// The layout of a record's log, or `None` for records whose files are never trimmed: a plan's log is read in full
    /// by the plan's next holder, and a round's files are small and final.
    pub fn of(name: &RecordName) -> Option<Self> {
        match name {
            RecordName::Executor => Some(Self::Executor),
            RecordName::Landing => Some(Self::Landing),
            RecordName::Plan(_) | RecordName::Round(_) => None,
        }
    }

    /// The offset just after the part that is always kept.
    pub fn history_start(self, text: &str) -> Option<usize> {
        let mut offset = 0;
        for line in text.split_inclusive('\n') {
            let end = offset + line.len();
            match self {
                Self::Executor => return Some(if line.starts_with("# ") { end } else { 0 }),
                Self::Landing if line.trim_end() == LANDING_HISTORY => return Some(end),
                Self::Landing => offset = end,
            }
        }
        None
    }
}

/// The log without its oldest entries, or `None` when its history is not over [`TRIM_ABOVE`] or cannot be cut.
///
/// `note` is the paragraph that says where the dropped entries are. It goes where the cut was made, so an earlier
/// trim's note, being the oldest text there, is dropped by the next one.
pub fn trimmed(text: &str, layout: Layout, note: &str) -> Option<String> {
    let start = layout.history_start(text)?;
    let history = &text[start..];
    if history.len() <= TRIM_ABOVE {
        return None;
    }
    let cut = entry_boundary(history, history.len() - KEEP)?;
    Some(format!(
        "{}\n{note}\n\n{}",
        &text[..start],
        history[cut..].trim_start_matches('\n')
    ))
}

/// The start of the first entry at or after byte `from`: a heading or an unindented list item, so that what is kept
/// never begins with the tail of an entry. Logs are free-form, and some executors write bare lines for days, so when no
/// such line comes within [`BOUNDARY_SEARCH`], the first line start is taken instead: a lone list item much further down
/// must not decide how much is kept. Neither must one very long line: when the first line start after `from` would leave
/// under half of [`KEEP`], the cut moves to the start of the line that `from` is in, unless the log would then stay so
/// large that it is soon trimmed again.
fn entry_boundary(history: &str, from: usize) -> Option<usize> {
    let mut any_line = None;
    let mut offset = 0;
    for line in history.split_inclusive('\n') {
        if offset > from + BOUNDARY_SEARCH && any_line.is_some() {
            break;
        }
        if offset >= from {
            if history.len() - offset < KEEP / 2 {
                any_line.get_or_insert(offset);
                break;
            }
            if line.starts_with('#') || line.starts_with("- ") {
                return Some(offset);
            }
            any_line.get_or_insert(offset);
        }
        offset += line.len();
    }
    let before = history.as_bytes()[..from]
        .iter()
        .rposition(|&b| b == b'\n')
        .map(|newline| newline + 1);
    match (before, any_line) {
        (Some(before), after)
            if after.is_none_or(|cut| history.len() - cut < KEEP / 2)
                && history.len() - before <= TRIM_ABOVE / 4 * 3 =>
        {
            Some(before)
        }
        _ => any_line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "NOTE: older entries were trimmed.";

    /// `count` numbered entries of two lines each, the second one indented the way the logs wrap.
    fn entries(range: std::ops::Range<usize>) -> String {
        range
            .map(|n| format!("- entry {n:05} {}\n  wrapped {n:05}\n", "x".repeat(70)))
            .collect()
    }

    /// The landing log's state is what a resumed monitor and `landing.py` read first and rewrite in place, however old
    /// it is, so a trim keeps every byte of it. What is left of the history is its newest part, unbroken, starting
    /// with a whole entry and about as long as intended.
    #[test]
    fn landing_keeps_its_state_and_its_newest_entries() {
        let state = "## Status\n\nrunning, last checked 2026-01-01T00:00Z\n\n## Monitor state\n\n- standing rule\n\n## History\n";
        let history = entries(0..3000);
        let out = trimmed(&format!("{state}\n{history}"), Layout::Landing, NOTE).unwrap();
        let kept = out
            .strip_prefix(&format!("{state}\n{NOTE}\n\n"))
            .expect("the state, then the note");
        assert!(kept.starts_with("- entry "), "{}", &kept[..40]);
        assert!(history.ends_with(kept));
        assert!(kept.len() <= KEEP && kept.len() > KEEP - 200);
    }

    /// An executor's log has no state section: the title stays when there is one, and a log without one is cut too.
    #[test]
    fn executor_keeps_only_a_title() {
        let history = entries(0..3000);
        let titled = trimmed(
            &format!("# Executor log\n\n{history}"),
            Layout::Executor,
            NOTE,
        );
        assert!(
            titled
                .unwrap()
                .starts_with(&format!("# Executor log\n\n{NOTE}\n\n- entry "))
        );
        let untitled = trimmed(&format!("\n{history}"), Layout::Executor, NOTE).unwrap();
        assert!(untitled.starts_with(&format!("\n{NOTE}\n\n- entry ")));
    }

    /// Trimming again, after the log grew back, replaces the note rather than stacking a second one, and right after a
    /// trim there is nothing to do. Without the second half every push would rewrite the file.
    #[test]
    fn a_trimmed_log_is_left_alone_until_it_grows_back() {
        let first = trimmed(
            &format!("# Log\n{}", entries(0..3000)),
            Layout::Executor,
            NOTE,
        )
        .unwrap();
        assert_eq!(trimmed(&first, Layout::Executor, NOTE), None);
        let grown = first + &entries(3000..4500);
        let second = trimmed(&grown, Layout::Executor, NOTE).unwrap();
        assert_eq!(second.matches(NOTE).count(), 1);
        assert!(second.ends_with(&entries(4499..4500)));
    }

    /// A large state section is not a reason to trim: it cannot shrink, so counting it would trim at every push. A
    /// landing log without the heading has no known state to protect and is left whole.
    #[test]
    fn landing_measures_only_its_history() {
        let state = format!("## Monitor state\n\n{}\n## History\n\n", entries(0..3000));
        assert_eq!(
            trimmed(&format!("{state}- one\n"), Layout::Landing, NOTE),
            None
        );
        assert_eq!(trimmed(&entries(0..3000), Layout::Landing, NOTE), None);
    }

    /// One huge pasted line near the end is kept whole rather than taking everything but the last entry with it.
    #[test]
    fn a_huge_line_does_not_empty_the_log() {
        let log = format!("{}- {}\n- newest\n", entries(0..1500), "y".repeat(120_000));
        let out = trimmed(&log, Layout::Executor, NOTE).unwrap();
        assert!(out.contains(&"y".repeat(120_000)) && out.ends_with("- newest\n"));
        assert!(!out.contains("entry"));
    }

    /// Free-form text without list items is still cut at a line start, never inside a line or a multi-byte character,
    /// and one endless line, which has no place to cut, is left whole.
    #[test]
    fn prose_is_cut_at_a_line_start() {
        let prose = "Größe geprüft, weiter.\n".repeat(20_000);
        let out = trimmed(&prose, Layout::Executor, NOTE).unwrap();
        assert!(out.starts_with(&format!("\n{NOTE}\n\nGröße geprüft")));
        // A list item near the end is no better place to cut: almost nothing would be kept.
        let with_item = trimmed(&format!("{prose}- last\n"), Layout::Executor, NOTE).unwrap();
        assert!(with_item.len() > KEEP - 200);
        assert_eq!(trimmed(&"é".repeat(300_000), Layout::Executor, NOTE), None);
    }
}

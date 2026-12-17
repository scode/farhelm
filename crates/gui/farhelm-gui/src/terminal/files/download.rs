//! What an admitted click on a file link asks for ([`ClickAction`]), and what a plain or opening click does: save the
//! file into the user's Downloads through the helm, open the completed save on the platform's modifier-click, and say
//! how it went on the status line at the top of the terminal (a copy click is [`super::copy`]'s)
//! (R-N7S0F, R-9XT34; the old app's `FileLinks.download` and `message` in
//! terminal-files.js at the reference commit).
//!
//! NOTE: Saving and opening both happen in the helm. The desktop app hands its embedded helm the Downloads folder and a
//! file opener, so a download here only asks for the save, with `open` for a modifier-click, and reports where the file
//! went: the helm picks the no-clobber name (`report (1).pdf`), publishes no partial file, checks the saved file's
//! type against the shared list of types to open, and opens it. No GUI code touches the file.
//!
//! The status line ports the old one message per terminal: "Downloading…" while a save runs, "Saved to …" when it is
//! done (gone after [`SUCCESS_SHOWN`]), and "Download failed: …" until the next press in the terminal or the next
//! download there. It shares its place with a refused click's explanation, and the newer of the two shows: a refusal
//! clears the status ([`FileLinks::clear_status`]), and a new status tells the owner to put a refusal away
//! ([`StatusShown`]), as the old message and refusal replaced each other in one element.
//!
//! One line serves every save and the copy ([`super::copy`]) in the terminal, and they can overlap, so the line has a
//! precedence rather than showing whatever finished last (R-GJ3JZ, refining R-9XT34 and R-NY7J3):
//!
//! - A failure is the user's only explanation for a transfer that did nothing, so a success finishing behind it (an
//!   earlier save, say) does not replace it; only the next press, download or copy does, or a newer failure.
//! - When a success fades or a failure is pressed away while a save or the copy still runs, the line goes back to
//!   "Downloading…" or "Copying…" rather than to nothing, so a transfer in flight is never left unannounced.
//! - A refused click still takes the line outright: the refusal is the newest thing the user did, and its explanation
//!   replaces the line whatever it said, as before.

use std::time::Duration;

use farhelm_helm_client::{OpenOutcome, SavedDownload, TransferError};
use farhelm_input_mapping::Platform;
use gpui::{AnyElement, App, Context, EventEmitter, Modifiers};

use super::{FileLinks, failure};
use crate::host_text::{HostSentence, HostText};
use crate::terminal::disclosure::message_line;
use crate::ticker;

/// How long a successful save's line stays: the old message's five seconds.
const SUCCESS_SHOWN: Duration = Duration::from_secs(5);

/// The element id of the status line ([`FileLinks::status_line`]), whose accessible name is what it says: tests and
/// the bridge read it by this.
const LINE_ID: &str = "terminal-file-message-line";

/// The id of the sentence inside the status line, which a host sentence needs. A copy's line ([`super::copy`]) uses
/// it too: the two share the one status line.
pub(super) const SENTENCE_ID: &str = "terminal-file-message";

/// What the status line says about the latest save or copy in the terminal, and how long it stays.
pub(super) struct Status {
    line: HostSentence,
    /// Whether it is a failure, which stays until the next press in the terminal; progress and a success do not
    /// answer to a press.
    failure: bool,
    /// Takes a success away after [`SUCCESS_SHOWN`]; dropping it, with the status, cancels that.
    _fade: Option<ticker::Deadline>,
}

/// How a status line leaves: a save or copy in progress when an outcome replaces it, a success after
/// [`SUCCESS_SHOWN`], a failure at the next press, download or copy.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Leaves {
    Replaced,
    Fading,
    AtPress,
}

/// Emitted whenever the status line shows something new: the owner puts a refused click's explanation away for it, as
/// the old message replaced a refusal in their one element.
pub(crate) struct StatusShown;

impl EventEmitter<StatusShown> for FileLinks {}

/// What an admitted click on a file link asks for, by the modifiers held at its release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClickAction {
    /// A plain click, or any chord that is neither of the others: save into Downloads.
    Download,
    /// The platform's opening modifier without Shift: save, and open the save where the hover offered it.
    Open,
    /// The opening modifier and Shift, and nothing else: copy the file's contents into the clipboard ([`super::copy`]).
    Copy,
}

impl ClickAction {
    /// Read `modifiers` on `platform`. The opening modifier is Cmd on a Mac and Ctrl elsewhere, as the old app read
    /// `metaKey` or `ctrlKey`; for opening, other modifiers held beside it do not matter, as they did not there, except
    /// Shift, which now asks for a copy. Copying takes exactly Shift and the opening modifier, so that a chord nobody
    /// meant as a copy (Shift-Option-Cmd, say) never reads a file into the clipboard; such a chord downloads, as an
    /// unmodified click does, which is the gesture a click on a file has always been.
    pub(crate) fn of(modifiers: Modifiers, platform: Platform) -> ClickAction {
        let (opening, other) = match platform {
            Platform::Mac => (modifiers.platform, modifiers.control),
            Platform::Linux => (modifiers.control, modifiers.platform),
        };
        match (opening, modifiers.shift) {
            (true, false) => ClickAction::Open,
            (true, true) if !other && !modifiers.alt && !modifiers.function => ClickAction::Copy,
            _ => ClickAction::Download,
        }
    }
}

impl FileLinks {
    /// Save `path` (the host's resolved path, which the host reopens) into Downloads, asking the helm to open the save
    /// as well when the click `requested` it ([`ClickAction::Open`]) and the check offered opening
    /// (`can_open`): a list that grew after the hover cannot add an opening the user was not offered, though the helm
    /// may still refuse one it was.
    pub(super) fn download(
        &mut self,
        path: String,
        can_open: bool,
        requested: bool,
        cx: &mut Context<Self>,
    ) {
        // A check succeeded, so the session has transfers; without them there is nothing to ask.
        let Some(transfers) = self.transfers.clone() else {
            return;
        };
        let open = requested && can_open;
        let saving = transfers.download(&self.session, &path, open);
        let id = self.next_download;
        self.next_download += 1;
        let task = cx.spawn(async move |files, cx| {
            let saved = saving.await;
            // Dropping the file links drops this task with the rest, which abandons the save (the helm then removes
            // what it staged). The terminal holds them, and so does an open file display's popover, so a closed
            // terminal's save is abandoned once that popover has closed too.
            let _ = files.update(cx, |files, cx| {
                files.downloads.remove(&id);
                files.saved(saved, open, requested, cx);
            });
        });
        self.downloads.insert(id, task);
        self.show(
            HostSentence::new(SENTENCE_ID).text("Downloading…"),
            Leaves::Replaced,
            cx,
        );
    }

    /// A save finished: say where the file went and what came of opening it, in the old app's words, or why it
    /// failed. A modifier-click on a file the check offered no opening for saves and says so.
    fn saved(
        &mut self,
        saved: Result<SavedDownload, TransferError>,
        open: bool,
        requested: bool,
        cx: &mut Context<Self>,
    ) {
        match saved {
            Ok(saved) => {
                let line = HostSentence::new(SENTENCE_ID)
                    .text("Saved to ")
                    .host(&HostText::from_host(saved.path));
                let line = match (open, saved.open) {
                    (true, OpenOutcome::Opened) => line.text(" · opened"),
                    (true, OpenOutcome::NotOpened(why)) => {
                        line.text(" · not opened: ").host(&HostText::from_host(why))
                    }
                    // Asked to open, and the helm said nothing about it: no reason to give, and no claim either way.
                    (true, OpenOutcome::NotAsked) => line.text(" · not opened"),
                    (false, _) if requested => {
                        line.text(" · not opened (this file type can't be opened automatically)")
                    }
                    (false, _) => line,
                };
                self.show(line, Leaves::Fading, cx);
            }
            Err(error) => {
                let line = HostSentence::new(SENTENCE_ID)
                    .text("Download failed: ")
                    .host(&failure(&error, "Download refused"));
                self.show(line, Leaves::AtPress, cx);
            }
        }
    }

    /// Show `line` on the status line, replacing whatever it said (and cancelling that line's fade), until it `leaves`;
    /// the owner then puts a refusal away for it ([`StatusShown`]). A success (`Leaves::Fading`) does not replace a
    /// failure still showing: it is dropped unseen, since the failure explains something the user is still waiting to
    /// read about and the success would have faded on its own anyway.
    pub(super) fn show(&mut self, line: HostSentence, leaves: Leaves, cx: &mut Context<Self>) {
        if leaves == Leaves::Fading && self.status.as_ref().is_some_and(|status| status.failure) {
            return;
        }
        let fade = (leaves == Leaves::Fading).then(|| {
            let files = cx.weak_entity();
            ticker::after(SUCCESS_SHOWN, cx, move |cx| {
                let _ = files.update(cx, |files, cx| files.status_left(cx));
            })
        });
        self.status = Some(Status {
            line,
            failure: leaves == Leaves::AtPress,
            _fade: fade,
        });
        cx.emit(StatusShown);
        cx.notify();
    }

    /// Take the status line away, whatever it said and whatever still runs: a refused click's explanation takes its
    /// place. A save or copy still running says so again only with its outcome.
    pub(crate) fn clear_status(&mut self, cx: &mut Context<Self>) {
        if self.status.take().is_some() {
            cx.notify();
        }
    }

    /// The line's own time is up (a success faded, or a failure was pressed away): go back to saying what still runs,
    /// or to nothing. When a copy and a save both run, it names the copy: the line holds one sentence, and either is
    /// true.
    fn status_left(&mut self, cx: &mut Context<Self>) {
        let running = if self.copying.is_some() {
            Some("Copying…")
        } else if !self.downloads.is_empty() {
            Some("Downloading…")
        } else {
            None
        };
        match running {
            // Not through [`FileLinks::show`]: its [`StatusShown`] tells the owner to put a refusal away, and there is
            // none to put away here, since a refusal clears the line (dropping its fade) and so never shows beside it.
            // The owner also ends a held-back panel's hold on that event, which would close and reopen the panel for
            // nothing.
            Some(words) => {
                self.status = Some(Status {
                    line: HostSentence::new(SENTENCE_ID).text(words),
                    failure: false,
                    _fade: None,
                });
                cx.notify();
            }
            None => self.clear_status(cx),
        }
    }

    /// A press in the terminal: a failure's line goes, as the old app's did on the next click there, back to what
    /// still runs ([`FileLinks::status_left`]).
    pub(crate) fn pressed(&mut self, cx: &mut Context<Self>) {
        if self.status.as_ref().is_some_and(|status| status.failure) {
            self.status_left(cx);
        }
    }

    /// The status line, for the owner to draw at the top of the terminal, where a refused click's explanation goes:
    /// the old `.terminal-file-message`, as the owner's refusal line draws it too, clear of the newest output at the
    /// bottom and at most three lines tall. It takes no pointer and no room: the owner overlays it.
    pub(crate) fn status_line(&self, cx: &App) -> Option<AnyElement> {
        let status = self.status.as_ref()?;
        let label = status.line.accessible_name();
        Some(message_line(LINE_ID, label, status.line.clone(), cx))
    }
}

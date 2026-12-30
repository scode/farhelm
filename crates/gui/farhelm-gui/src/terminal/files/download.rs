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
//! done (gone after [`SUCCESS_SHOWN`]), and a failure naming the file until dismissed, replaced or handed off.
//! It shares its place with a refused click's explanation, and the newer of the two shows: a refusal
//! clears the status ([`FileLinks::clear_status`]), and a new status tells the owner to put a refusal away
//! ([`StatusShown`]), as the old message and refusal replaced each other in one element.
//!
//! One line serves every save and the copy ([`super::copy`]) in the terminal, and they can overlap, so the line has a
//! precedence rather than showing whatever finished last (R-GJ3JZ, refining R-9XT34 and R-NY7J3):
//!
//! - A failure is the user's only explanation for a transfer that did nothing, so a success finishing behind it (an
//!   earlier save, say) does not replace it.
//! - When a success fades or a failure is pressed away while a save or the copy still runs, the line goes back to
//!   "Downloading…" or "Copying…" rather than to nothing.
//! - A click on the line puts it away and does nothing else ([`FileLinks::put_away`]). A progress line put away like
//!   that stays away until a save or copy starts or reports an outcome.
//! - A refused click still takes the line outright: the refusal is the newest thing the user did, and its explanation
//!   replaces the line whatever it said, as before.
//!
//! A save can take minutes, and the user need not wait for it: the download store holds it, so it goes on after its
//! session is left or its tab closed. A save that finishes or fails while its terminal is hidden or dimmed under
//! the unavailable card reports in a notice (R-9XT34). A failure still on the line when that card goes up moves
//! to a notice too, with any failed save or copy it replaced there ([`FileLinks::dimmed`]).
//! A result that gets no notice can still go unread. The downloads list keeps it when the window was
//! inactive, a dialog was open, or another result took its place on the line. It also keeps a fading save
//! obscured by a disconnect. Switching sessions in the sidebar or a window reset hands off undismissed
//! download failures (R-9XT34). Cancel silently removes the save and updates any progress still showing.
//! A reset drops unfinished requests with the generic notice alone (R-1ZM6T). Quit drops them too.

use std::rc::Rc;
use std::time::Duration;

use farhelm_helm_client::{OpenOutcome, SavedDownload, TransferError};
use farhelm_input_mapping::Platform;
use gpui::{
    AnyElement, AnyWindowHandle, App, Context, EventEmitter, Modifiers, ParentElement,
    SharedString, Styled, div, px,
};

use super::{FileLinks, failure};
use crate::host_text::{HostSentence, HostText};
use crate::notices::{self, DownloadEnd, EndedDownload, Notice, Opening};
use crate::store::downloads::{DownloadId, waiting};
use crate::terminal::disclosure::message_line;
use crate::{layers, session, ticker};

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
    leaves: Leaves,
    /// The failures the line replaced and the one it shows, oldest first. A host that drops away can fail all its
    /// transfers at once. The line shows only the last one, but [`FileLinks::dimmed`] reports them all.
    failures: Vec<Notice>,
    /// The one chance to keep this download if another result replaces it or the pane goes away.
    /// A pending notice can outlive the user's dismissal in Downloads, so it cannot supply this result.
    if_replaced: Option<Rc<EndedDownload>>,
    /// Takes a success away after [`SUCCESS_SHOWN`]; dropping it, with the status, cancels that.
    _fade: Option<ticker::Deadline>,
}

impl Status {
    /// The last failure is the one on screen. A failed save or copy names its file on a second line.
    /// Keep both sentences in the status's accessible name even when either is cut short.
    pub(super) fn words(&self) -> (SharedString, Option<HostSentence>) {
        const FILE_ID: &str = "terminal-file-message-name";
        let name = self.line.accessible_name();
        let file = match self.failures.last() {
            Some(Notice::DownloadEnded(ended)) => ended.file_line(FILE_ID),
            Some(Notice::CopyInterrupted(copy)) => copy.file_line(FILE_ID),
            _ => return (name, None),
        };
        (
            HostSentence::name_for_all("", &[name, file.accessible_name()]),
            Some(file),
        )
    }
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
    ///
    /// The download store holds the save (see the module docs), so nothing here ends it.
    pub(super) fn download(
        &mut self,
        path: String,
        can_open: bool,
        requested: bool,
        window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        // A check succeeded, so the session has transfers; without them there is nothing to ask.
        let (Some(transfers), Some(downloads)) =
            (self.transfers.clone(), session::current_downloads(cx))
        else {
            return;
        };
        let open = requested && can_open;
        // Read now: by the end the session's row can be gone, or renamed to something the user never saw here.
        let file = HostText::from_host(path.rsplit('/').next().unwrap_or(&path));
        let title = session::title(&self.session, cx);
        let files = cx.weak_entity();
        let Some(id) = downloads.update(cx, |downloads, cx| {
            downloads.start(
                file,
                title,
                || transfers.download(&self.session, &path, open),
                move |row, saved, cx| {
                    // Cancel reports nothing, even when the terminal is gone (R-9XT34). A terminal that
                    // comes back must still have the right progress line for whatever is left.
                    let Some(saved) = saved else {
                        let _ = files.update(cx, |files, cx| {
                            files.downloads.remove(&row.id);
                            files.clear_finished_progress(cx);
                        });
                        return;
                    };
                    let end = ended(saved, open, requested);
                    let ended = Rc::new(EndedDownload::new(row.file, row.title, end));
                    let reported = files.update(cx, |files, cx| {
                        files.download_ended(row.id, &ended, window, cx)
                    });
                    if !reported.unwrap_or(false) {
                        notices::post(Notice::DownloadEnded(ended), cx);
                    }
                },
                cx,
            )
        }) else {
            return;
        };
        self.downloads.insert(id);
        self.show(
            HostSentence::new(SENTENCE_ID).text("Downloading…"),
            Leaves::Replaced,
            cx,
        );
    }

    /// Return false when the caller owes a notice. Otherwise this terminal owns the result, even if
    /// a failure keeps it off the line or the window is inactive.
    ///
    /// The line of a hidden tab, a parked chat or a dimmed terminal comes back with it, so a "Downloading…" that is no
    /// longer true goes even though nobody sees the line now.
    fn download_ended(
        &mut self,
        id: DownloadId,
        ended: &Rc<EndedDownload>,
        window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) -> bool {
        self.downloads.remove(&id);
        if !self.shown(cx) {
            self.clear_finished_progress(cx);
            return false;
        }
        match ended.end() {
            DownloadEnd::Saved { .. } => {
                if self.status_leaves() == Some(Leaves::AtPress) {
                    keep(ended.clone(), cx);
                    return true;
                }
                self.show(ended.status_line(SENTENCE_ID), Leaves::Fading, cx)
            }
            DownloadEnd::Failed(_) => {
                let line = ended.status_line(SENTENCE_ID);
                self.show_failure(line, Notice::DownloadEnded(ended.clone()), cx);
            }
        }
        // The click's window can lose focus while the save runs. If we can't check it, err on
        // the side of leaving a result the user can find.
        let in_view = window
            .update(cx, |_, window, cx| {
                ticker::is_active(window, cx) && !layers::dialog_open(window, cx)
            })
            .unwrap_or(false);
        if in_view && let Some(status) = &mut self.status {
            status.if_replaced = Some(ended.clone());
        } else {
            keep(ended.clone(), cx);
        }
        true
    }

    /// A hidden tab can come back, and a save can be cancelled from anywhere. Replace stale progress alone,
    /// leaving any outcome in place and a dismissed line dismissed.
    pub(super) fn clear_finished_progress(&mut self, cx: &mut Context<Self>) {
        if self.status_leaves() == Some(Leaves::Replaced) {
            self.status_left(cx);
        }
    }

    /// A failure stays on the line until pressed away. Keep its notice ready in case the card hides it first.
    pub(super) fn show_failure(
        &mut self,
        line: HostSentence,
        notice: Notice,
        cx: &mut Context<Self>,
    ) {
        self.show(line, Leaves::AtPress, cx);
        if let Some(status) = &mut self.status {
            status.failures.push(notice);
        }
    }

    /// A disconnect can hide a save for its entire fade. Keep the original outcome without
    /// shortening the fade or posting a banner. The owner knows which tab was visible before
    /// teardown, when asking it through `shown` may already be too late (R-9XT34).
    pub(crate) fn covered(&mut self, cx: &mut Context<Self>) {
        if let Some(status) = &mut self.status
            && status.leaves == Leaves::Fading
            && let Some(result) = status.if_replaced.take()
        {
            // Take it before the surface can disappear. A reconnect card can be drawn
            // after the rail, so notify Downloads outside that draw (R-6A4K7).
            cx.defer(move |cx| keep(result, cx));
        }
    }

    /// Downloads takes over failed saves on a window reset or a sidebar switch, whether
    /// the surface goes away or stays parked. Forget their pending notices, including for
    /// replaced failures whose rows the user may already have cleared (R-9XT34).
    pub(crate) fn leave_session(&mut self, cx: &mut Context<Self>) {
        let Some(status) = &mut self.status else {
            return;
        };
        let showing_save = matches!(status.failures.last(), Some(Notice::DownloadEnded(_)));
        status
            .failures
            .retain(|notice| !matches!(notice, Notice::DownloadEnded(_)));
        if !showing_save {
            return;
        }
        if let Some(result) = status.if_replaced.take() {
            keep(result, cx);
        }
        // A failed copy displaced by the save still belongs to this surface.
        if let Some(Notice::CopyInterrupted(copy)) = status.failures.last()
            && let Some(line) = copy.failure_line(SENTENCE_ID)
        {
            status.line = line;
            cx.notify();
        } else {
            self.status_left(cx);
        }
    }

    /// The unavailable card is going up over the terminal, which draws no status line until the card goes. A failed
    /// save or copy still on the line moves to a notice, and so does every failure it replaced (R-9XT34, R-NY7J3).
    ///
    /// A host that drops away usually gets here this way: the helm fails the host's transfers first and only then
    /// reports the host gone, so the failure is on the line for an instant before the card hides it. The terminal, and
    /// the line with it, may never come back: the user can open another session, or the host can return with the
    /// session interrupted. A failure the user has read but not pressed away is repeated, which nothing here can tell.
    pub(crate) fn dimmed(&mut self, cx: &mut Context<Self>) {
        let Some(status) = &mut self.status else {
            return;
        };
        if !status.failures.is_empty() {
            // This includes failures that only waited because a newer failure took the line.
            // Move all of them in the same update, leaving no second report in the list.
            if let Some(waiting) = waiting(cx) {
                let ids = status
                    .failures
                    .iter()
                    .filter_map(|notice| match notice {
                        Notice::DownloadEnded(result) => Some(result.key()),
                        _ => None,
                    })
                    .collect();
                waiting.update(cx, |waiting, cx| waiting.seen(&ids, cx));
            }
            for notice in status.failures.drain(..) {
                notices::post(notice, cx);
            }
            self.status_left(cx);
        }
    }

    /// How the line showing now leaves, or `None` while there is none.
    fn status_leaves(&self) -> Option<Leaves> {
        self.status.as_ref().map(|status| status.leaves)
    }

    /// Show `line` on the status line, replacing whatever it said (and cancelling that line's fade), until it `leaves`;
    /// the owner then puts a refusal away for it ([`StatusShown`]). A success (`Leaves::Fading`) does not replace a
    /// failure still showing. A save hidden this way goes straight to the downloads list.
    ///
    /// A failure takes over the failures it replaces, since those may not have been read yet and
    /// [`Self::dimmed`] still owes them a notice. Any other line drops them: it follows a click, which counts as having
    /// read them.
    pub(super) fn show(&mut self, line: HostSentence, leaves: Leaves, cx: &mut Context<Self>) {
        if leaves == Leaves::Fading && self.status_leaves() == Some(Leaves::AtPress) {
            return;
        }
        let fade = (leaves == Leaves::Fading).then(|| {
            let files = cx.weak_entity();
            ticker::after(SUCCESS_SHOWN, cx, move |cx| {
                let _ = files.update(cx, |files, cx| files.status_left(cx));
            })
        });
        // A new outcome can replace a result before even one frame showed it. Starting another
        // transfer is a press instead, as is putting away the line (R-GJ3JZ).
        if leaves != Leaves::Replaced
            && let Some(result) = self.status.as_mut().and_then(|old| old.if_replaced.take())
        {
            keep(result, cx);
        }
        let failures = match self.status.take() {
            Some(old) if leaves == Leaves::AtPress => old.failures,
            _ => Vec::new(),
        };
        self.status = Some(Status {
            line,
            leaves,
            failures,
            if_replaced: None,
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
                    leaves: Leaves::Replaced,
                    failures: Vec::new(),
                    if_replaced: None,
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
        if self.status_leaves() == Some(Leaves::AtPress) {
            self.status_left(cx);
        }
    }

    /// A press on the status line itself, which reaches nothing else: put away what it says. An outcome leaves as if its
    /// time were up, back to what still runs ([`FileLinks::status_left`]). A progress line goes for good, since it would
    /// otherwise put itself back; the save or copy speaks again when it ends.
    pub(crate) fn put_away(&mut self, cx: &mut Context<Self>) {
        if self.status_leaves() == Some(Leaves::Replaced) {
            self.clear_status(cx);
        } else {
            self.status_left(cx);
        }
    }

    /// The status line, for the owner to draw at the top of the terminal, where a refused click's explanation goes:
    /// the old `.terminal-file-message`, as the owner's refusal line draws it too, clear of the newest output at the
    /// bottom and at most three lines tall. It takes no room: the owner overlays it, and wraps it so that a press on it
    /// puts it away ([`FileLinks::put_away`]) rather than reaching the text under it
    /// ([`crate::terminal::disclosure::MessagePresses`]).
    pub(crate) fn status_line(&self, cx: &App) -> Option<AnyElement> {
        let status = self.status.as_ref()?;
        let (label, file) = status.words();
        let line = status.line.clone();
        let Some(file) = file else {
            return Some(message_line(LINE_ID, label, line, cx));
        };
        // The message frame leaves 46 px after padding. Chat can inherit a much taller line height.
        // Neither a long reason nor a long name may push the other out of the frame.
        let content = div()
            .line_height(px(15.))
            .child(
                div()
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(line.named_by_parent()),
            )
            .child(div().truncate().child(file.named_by_parent()));
        Some(message_line(LINE_ID, label, content, cx))
    }
}

/// Keep the same occurrence a failure's notice will identify if the host goes away (R-9XT34).
fn keep(result: Rc<EndedDownload>, cx: &mut App) {
    if let Some(waiting) = waiting(cx) {
        waiting.update(cx, |waiting, cx| waiting.keep(result, cx));
    }
}

/// What the helm's answer to a save says about its end. A modifier-click (`requested`) on a file the check offered no
/// opening for saves without asking to `open` it, which the user is told.
fn ended(saved: Result<SavedDownload, TransferError>, open: bool, requested: bool) -> DownloadEnd {
    let saved = match saved {
        Ok(saved) => saved,
        Err(error) => return DownloadEnd::Failed(failure(&error, "Download refused")),
    };
    let opening = match (open, saved.open) {
        (true, OpenOutcome::Opened) => Some(Opening::Opened),
        (true, OpenOutcome::NotOpened(why)) => Some(Opening::Refused(HostText::from_host(why))),
        (true, OpenOutcome::NotAsked) => Some(Opening::Unanswered),
        (false, _) => requested.then_some(Opening::NotOffered),
    };
    DownloadEnd::Saved {
        path: HostText::from_host(saved.path),
        opening,
    }
}

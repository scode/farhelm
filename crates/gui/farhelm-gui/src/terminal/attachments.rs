//! Attachments: a file or an image pasted or dropped into a session terminal is uploaded to the session's host, and the
//! host path it lands at is typed at the program's cursor (R-ZT4FW, R-PGWZB; the old app's `installAttachments`
//! in terminal.js and the rules in `crates/farhelm-ui/src/attachments.rs`, both at the reference commit).
//!
//! Here's the TLDR of the rules this module keeps, each a decision the old app made and `CONTRACT/attachments.md` pins:
//!
//! - One winning flavor per paste ([`Flavor`]): file references, then image data, then plain text. A clipboard holding
//!   a file and the text of its path (a Finder copy does) attaches the file and types nothing else; text that merely
//!   looks like a path is text. There is no path heuristic anywhere to get wrong. Paste via file upload follows the
//!   same rule and differs only for text, which it uploads as `pasted-<n>.txt` ([`Offered::Text`]) instead of typing.
//! - A directory is refused visibly ([`DIRECTORY_TEXT`]); nothing of it is uploaded. So is a path that isn't valid
//!   UTF-8 ([`NOT_UTF8_TEXT`]), which would otherwise reach the host under a name the user never saw (R-039HR).
//! - Uploads run one at a time, in the order pasted (the old `send`). The bytes move on the helm client's runtime and
//!   this side only awaits the answer, so typing goes on meanwhile.
//! - The path is typed when its upload completes, into whatever attachment is live then, as a paste (so the supervisor
//!   brackets it for a program that asked) and shell-quoted ([`shell_safe_path`]), one word with a trailing space. When
//!   the terminal can't take it, or its agent is waiting on a question the path might answer, the strip shows it instead
//!   ([`Attachments::not_typed`]), and nothing types it later (R-FSQB0).
//!   A dictated prompt takes its turn in the same queue. It carries a [`SubmitGuard`] because its owner also has to
//!   decide whether it can still submit the prompt. Its audio and its upload stay with the holder
//!   ([`crate::voice::recordings`]), so the rules below about failures and interruptions aren't for it: the session's
//!   recording bar says what became of it, and it is never lost with the terminal (R-MC1DX).
//! - Every failure is shown in the strip ([`Strip`]) and says whether the upload was definitely not attached or its
//!   outcome cannot be told ([`TransferError::upload_outcome`]). A later upload can supersede a failure, but never a
//!   path shown instead of typed. Both outlive the terminal ([`Carried`]) and Dismiss puts both away (R-FSQB0).
//! - The strip lies over the bottom right of a terminal, where it takes no room from the grid ([`Place::Overlay`]). On a
//!   direct agent's surface it is a row of its own below the transcript ([`Place::Row`]), so it never covers the newest
//!   rows. Either way its height is capped, it has its newest line in view, and Tab reaches it and the scroll keys
//!   scroll it.
//! - Files or an image offered to a terminal that can't take a path, or text pasted via file upload there, are refused
//!   with the reason ([`Unready`]), and the refusal goes once the terminal is live again.
//! - A terminal that goes away with uploads running or waiting preserves each outcome ([`Attachments::hand_over`]).
//!   The next terminal can report them while the session stays open. Leaving the session puts them in the notice
//!   center so the user learns about the interruption even after the session is gone.
//!
//! The terminal's owner ([`super::attached`]) hands a classified paste or a drop to [`Attachments::attach`] and types
//! each [`Uploaded`] event's path itself, because only it knows which attachment is live when the upload completes.
//! Drops reach a terminal through its own pane only; a file dropped anywhere else in the window opens nothing, since a
//! native window has no default action for a drop (the old page needed a window-wide guard, because a browser's
//! default opened the file).
//!
//! Uploads go through the UI session's transfers, which the terminal's owner hands over as it makes this. Only a
//! connection with no helm client has none, which the app never makes; there every upload fails visibly, saying so
//! ([`NO_HELM_CLIENT`]). Tests serve the fake through the connection, as the app's own transfers are served.
//!
//! On Wayland, GPUI turns local URIs from a file manager's clipboard into file entries. Offers with only web links
//! can still supply image or text entries. X11 uses GPUI's synchronous read, which reports text and images.

#[cfg(test)]
mod tests;

use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use farhelm_helm_client::{TransferError, Transfers, UploadOutcome};
use gpui::{
    App, Axis, Bounds, ClipboardEntry, ClipboardItem, Context, Div, ElementId, EventEmitter,
    Global, Image, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Point,
    RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled, Subscription,
    Task, WeakEntity, Window, accesskit::Live, canvas, div, px, relative,
};

use crate::components::{
    Button, HoverHelp, Ring, Role, SCROLLBAR_WIDTH, Tier, activates_a_button, copy_button,
    overflow_cue, scroll_from_controls, scroll_stop_on_axis,
};
use crate::focus;
use crate::host_text::{HostSentence, HostText};
use crate::local_state::{self, LocalState};
use crate::notices::{self, InterruptedUploads, Notice};
use crate::session;
use crate::theme;
use crate::voice::files::Undelivered;
use crate::voice::recordings::{self, RecordingId};

// ---- The rules ---------------------------------------------------------------------------------------------------------

/// The prefix of the name a pasted image, or text pasted via file upload, is uploaded under: `pasted-<n>.<ext>`, the
/// old app's shape, with `txt` for text.
///
/// GPUI hands a pasted image over as bytes and a format, with no file name behind it, so every pasted image gets a
/// generated name, and so does text, which never had one. The old app's test of whether a browser-made `image.png` was
/// really a fresh screenshot does not come back: there is no name to judge. Uniqueness is not this name's job: the
/// counter is per terminal, so two terminals can both paste `pasted-1.png`, and the supervisor publishes the second
/// under another name.
const GENERATED_NAME_PREFIX: &str = "pasted-";

/// What is typed after each host path: one space, so a second attachment's path never fuses onto the first's, and the
/// cursor ends where the user's next word goes (the old `PATH_SEPARATOR`, whose docs tell why a trailing separator
/// beats one placed between paths).
const PATH_SEPARATOR: &str = " ";

/// Every character a host path may contain and still be typed into a shell unquoted (the old `SHELL_SAFE_PATH_CHARS`).
///
/// The supervisor sanitizes the file name, but the directories above it come from where the user keeps Farhelm's state,
/// which may hold a space (`Application Support`), an apostrophe or a `$`. Conservative on purpose: `~`, `#` and `!` are
/// safe inside a word for most shells and are quoted anyway, because a needless pair of quotes costs nothing and a
/// missing one costs the user the attachment.
const SHELL_SAFE_PATH_CHARS: &str = concat!(
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    "abcdefghijklmnopqrstuvwxyz",
    "0123456789",
    "_@%+=:,./-",
);

/// The extension of an image whose type names nothing usable: not an image type, or a subtype that reduces to nothing
/// or to something too long to be an extension. `bin` rather than a plausible `png`, because naming unknown bytes after
/// a format they probably are not misleads whoever reads the path.
const FALLBACK_EXTENSION: &str = "bin";

/// The longest extension [`image_extension_for`] derives before giving up: past this a vendor subtype is noise glued to
/// a file name, not a file type.
const MAX_DERIVED_EXTENSION: usize = 12;

/// Image subtypes whose usual extension is not the subtype itself, as (derived token, extension).
const EXTENSION_ALIASES: &[(&str, &str)] = &[("jpeg", "jpg"), ("icon", "ico")];

/// One paste's winning interpretation: R-ZT4FW's flavors, plus the paste with nothing to act on.
///
/// Exactly one applies to a paste, which is what keeps a clipboard holding a file and its path from both uploading the
/// file and typing the path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flavor {
    /// One or more actual files (a directory among them, which is then refused).
    File,
    /// Image bytes with no file behind them: a screenshot on the clipboard.
    Image,
    /// Plain text, including text that looks like a path.
    Text,
    /// Nothing at all: not a failure, and not reported.
    None,
}

/// R-ZT4FW's precedence, applied to what a paste carries: file references beat image data, which beats text (the old
/// `classify`, unchanged).
pub(crate) fn flavor(has_file: bool, has_image: bool, has_text: bool) -> Flavor {
    if has_file {
        Flavor::File
    } else if has_image {
        Flavor::Image
    } else if has_text {
        Flavor::Text
    } else {
        Flavor::None
    }
}

/// What a paste does, once its flavor is decided.
#[derive(Debug, PartialEq)]
pub(crate) enum Paste {
    /// Type the clipboard's text as a paste.
    Text(String),
    /// Attach these, in order.
    Attach(Vec<Offered>),
    /// Do nothing.
    Nothing,
}

/// One item offered to the upload queue. Only a dictated recording carries instructions for submitting a prompt.
#[derive(Debug, PartialEq)]
pub(crate) enum Offered {
    /// A local file (or directory) the clipboard refers to.
    File(PathBuf),
    /// Image bytes, in the format GPUI read them in.
    Image(Image),
    /// Clipboard text that Paste via file upload ([`crate::actions::PasteViaFileUpload`]) uploads as a file instead of
    /// typing: uploaded verbatim as its UTF-8 bytes under a generated `pasted-<n>.txt`, numbered with the pasted
    /// images. [`classify`] never makes one; only the terminal's owner turns a text paste into this.
    Text(String),
    /// A recording the user sent, by name: the holder keeps the audio. The guard is this Send's own, so a second
    /// recording waiting behind this one can't affect what happens when this upload lands.
    Recording(RecordingId, SubmitGuard),
}

/// Local context that follows one recording through the queue. The direct agent uses the captured
/// duration when it gets the host path back, even if the draft has changed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct VoicePrompt {
    pub(crate) recording: RecordingId,
    pub(crate) preamble: String,
    pub(crate) duration_ms: u64,
    pub(crate) submit_guard: SubmitGuard,
    /// Why this recording's view last went out of reach ([`Attachments::leave`]). Each recording has its own, because
    /// a later one can be sent after the interruption that disqualified this one. Before any interruption, the only
    /// way to lose the view is to leave it.
    pub(crate) left: Undelivered,
}

/// Each surface checks its own snapshot on completion. Keep it in the queue alongside the recording so a failure,
/// interruption or duplicate filename cannot shift it to the next upload.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SubmitGuard {
    Terminal(super::attached::VoiceGuard),
    Direct(u64),
}

/// Classify the clipboard `item` a paste read: its files when it holds any, otherwise its images, otherwise its text
/// (every text entry, joined). Empty text counts as no text, and an empty file list as no file, as in the old app.
///
/// The vendored macOS read never reports a file and an image together (a copied file comes with its path as text), so
/// the old note about an image left out beside a file does not come back: an image here is never a file of the user's.
pub(crate) fn classify(item: &ClipboardItem) -> Paste {
    let mut files = Vec::new();
    let mut images = Vec::new();
    let mut text = String::new();
    for entry in item.entries() {
        match entry {
            ClipboardEntry::ExternalPaths(paths) => {
                files.extend(paths.paths().iter().cloned().map(Offered::File));
            }
            ClipboardEntry::Image(image) => images.push(Offered::Image(image.clone())),
            ClipboardEntry::String(string) => text.push_str(string.text()),
        }
    }
    match flavor(!files.is_empty(), !images.is_empty(), !text.is_empty()) {
        Flavor::File => Paste::Attach(files),
        Flavor::Image => Paste::Attach(images),
        Flavor::Text => Paste::Text(text),
        Flavor::None => Paste::Nothing,
    }
}

/// The file extension a pasted image of MIME type `mime` is named with (the old `image_extension_for`): the subtype
/// reduced to a plausible token (parameters and a `+suffix` dropped, a vendor tree cut to its last segment, a leading
/// `x-` stripped, anything not alphanumeric removed), then corrected by [`EXTENSION_ALIASES`]. Derived rather than
/// looked up, so any `image/*` gets a sensible name; [`FALLBACK_EXTENSION`] when nothing usable is left.
///
/// GPUI names its formats' types (`ImageFormat::mime_type`), so a pasted PNG is `png`, a JPEG `jpg`, an icon
/// (`image/ico`) `ico`. Its Netpbm type, `image/x-portable-anymap`, reduces to a token over the length bound and is
/// named `bin`: the old rule, kept rather than special-cased for a format no clipboard is known to offer.
pub(crate) fn image_extension_for(mime: &str) -> String {
    let normalized = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let Some(subtype) = normalized.strip_prefix("image/") else {
        return FALLBACK_EXTENSION.to_owned();
    };
    let subtype = subtype.split('+').next().unwrap_or("");
    let subtype = subtype.rsplit('.').next().unwrap_or("");
    let subtype = subtype.strip_prefix("x-").unwrap_or(subtype);
    let token: String = subtype
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    if token.is_empty() || token.len() > MAX_DERIVED_EXTENSION {
        return FALLBACK_EXTENSION.to_owned();
    }
    EXTENSION_ALIASES
        .iter()
        .find(|(from, _)| *from == token)
        .map_or(token, |(_, to)| (*to).to_owned())
}

/// `path` as it can be typed at a shell as one word: bare when every character is in [`SHELL_SAFE_PATH_CHARS`],
/// otherwise in POSIX single quotes, each embedded `'` closed, escaped and reopened (`'\''`). An empty path is quoted
/// too, so it cannot vanish from the command line (the old `shellSafePath`).
pub(crate) fn shell_safe_path(path: &str) -> String {
    if !path.is_empty() && path.chars().all(|c| SHELL_SAFE_PATH_CHARS.contains(c)) {
        return path.to_owned();
    }
    format!("'{}'", path.replace('\'', r"'\''"))
}

// ---- Wording ---------------------------------------------------------------------------------------------------------

/// Speak only for this directory. Files in the same drop can still upload.
const DIRECTORY_TEXT: &str = " is a folder — only files can be attached, so it wasn't uploaded";

/// After the path of a file whose name, or whose folder's, isn't valid UTF-8 (R-039HR).
const NOT_UTF8_TEXT: &str =
    " can't be attached because its path isn't valid UTF-8, so it wasn't uploaded";

/// The end of a failure line when nothing was attached: the old `FAILED_TEXT`'s ending, with R-632BV's required
/// statement that the upload is definitely not published.
const NOT_ATTACHED_TEXT: &str = " — not uploaded, and no path was inserted";

/// The end of a failure line when the request went out and its answer was lost: the host may or may not have kept the
/// file, and nothing here can tell which, so the line says exactly that and leans neither way (R-632BV: a failure
/// "must distinguish a definitely unpublished upload from one whose publication outcome is unknown").
const UNKNOWN_TEXT: &str = " — couldn't confirm whether it uploaded, and no path was inserted";

/// The reason for a refusal the helm sent no words with: the old `HTTP_STATUS_TEXT`.
const HTTP_STATUS_TEXT: &str = "HTTP {status} with no error details";

/// The reason for a reply that named no path. The host may have kept the file, but a reply this module can't read is no
/// evidence of it, so this says nothing about success and leaves that to [`UNKNOWN_TEXT`], which always follows it.
const NO_PATH_TEXT: &str = "the helm's reply didn't include a usable file path";

/// Why every upload fails for a terminal whose UI session has no transfers: only a connection with no helm client has
/// none, which the app never makes; tests that serve no transfers do.
const NO_HELM_CLIENT: &str = "this window isn't connected to Farhelm";

/// Files, an image or text to upload offered to a disconnected terminal: refused before anything is uploaded, since
/// no path could be typed (the old `DETACHED_TEXT`). It goes once the terminal is live again ([`Attachments::live`]).
pub(crate) const DETACHED_TEXT: &str =
    "Not connected, so nothing was attached — reconnect and try again";

/// A veil keeps a terminal from taking a drop even while its stream is still live. The veil is the "Session
/// unavailable" card, which shows exactly while the terminals are inert, so the line names that state in the card's
/// own word rather than leaving the user to guess why the drop did nothing.
const INERT_TEXT: &str = "This session is unavailable, so nothing was attached";

/// The same for a terminal whose program has ended. Its last screen stays up and its stream stays connected (R-7BF1B),
/// so without this the file would upload and its path be typed to nobody.
const ENDED_TEXT: &str = "This terminal's program has ended, so nothing was attached";

/// Why a terminal, or a direct agent's surface, can't take a path now. Files are refused with this reason when they are
/// offered, and a path that arrives meanwhile is shown with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unready {
    /// Not connected, or connected but not yet showing the program's screen.
    Detached,
    /// The "Session unavailable" veil covers it.
    Inert,
    /// Only for terminals. A direct agent's surface has its own words for an agent that ended.
    Ended,
}

impl Unready {
    /// The whole line that refuses an offer.
    fn refusal(self) -> &'static str {
        match self {
            Self::Detached => DETACHED_TEXT,
            Self::Inert => INERT_TEXT,
            Self::Ended => ENDED_TEXT,
        }
    }

    /// What [`Attachments::not_typed`] says after the path.
    pub(crate) fn landed(self) -> &'static str {
        match self {
            Self::Detached | Self::Inert => LANDED_NOT_TYPED,
            Self::Ended => LANDED_AFTER_END,
        }
    }
}

/// Between the name and the host path of a finished upload whose path could not be typed (the old `LANDED_TEXT`'s
/// start). The file is published, so the line names the path.
const LANDED_AT: &str = " uploaded to ";

/// The end of the shown-path line for a terminal that isn't ready, including while reconnecting or inert.
pub(crate) const LANDED_NOT_TYPED: &str =
    " — the terminal wasn't ready for input, so the path wasn't inserted";

/// The end of that line when the terminal's agent was waiting on a question, which the path could have answered.
pub(crate) const LANDED_IN_QUESTION: &str =
    " — the agent was waiting for an answer, so the path wasn't inserted";

/// The end of that line when the program ended during the upload.
const LANDED_AFTER_END: &str = " — the terminal's program had ended, so the path wasn't inserted";

/// The end of the line for an upload the terminal's going away stopped before it started (the old
/// `INTERRUPTED_UNSENT_TEXT`'s ending): nothing reached the helm.
const INTERRUPTED_UNSENT_TEXT: &str =
    " was interrupted before it was sent, so nothing was uploaded";

/// The end of the line for an upload the terminal's going away stopped after it started. The old line said the file
/// "may have reached the host anyway"; like every unknown outcome here, this one says only that it cannot be told.
const INTERRUPTED_UNKNOWN_TEXT: &str =
    " was interrupted — couldn't confirm whether it uploaded, and no path was inserted";

// ---- The strip -------------------------------------------------------------------------------------------------------

/// Progress and standing messages, oldest first. Copy scrolls with its path. Dismiss stays beside the scroller so it
/// is always in reach, even in the two lines a chat has to spare.
///
/// It is drawn in one of two places ([`Place`]) and in both takes a bounded part of its owner's area and scrolls past
/// that, so a batch of failures (one per file of an offer) hides neither the terminal nor the transcript and still keeps
/// every failure (R-EDBS2), each of which can be the only record of where a file went. Three things keep every line
/// within reach of that small window:
///
/// - It is the component layer's scroll stop (R-A06TZ, R-KNSJK): Tab reaches it, the scroll keys scroll it, and its
///   accessible name reads every line. Its role is the status role, not the region role other scroll stops take, as
///   it is one. Each new standing message is announced (R-2ZY9Q's exception, R-EDBS2). It is a stop whenever drawn on a
///   surface that is not inert, short content included, as the permission details beside a chat's and a `ScrollBox` are;
///   under the inert veil it is the same status with no stop, since an inert surface draws no Tab stop (R-40VYY,
///   R-CZFGC).
/// - Every line added scrolls it to its end ([`Attachments::add`]), so a failure that arrives below the visible lines
///   shows at once, whatever the reader had scrolled to. Deliberately, that also scrolls the `Attaching …` line, drawn
///   first, out of view once the failures fill the slot: the newest failure wins, and the busy line stays in the
///   accessible name and one scroll key away.
/// - While its lines overflow, a slim thumb at its right edge shows how much more there is and where the visible part
///   sits ([`overflow_cue`]), the busy line scrolled out of view included.
#[derive(IntoElement)]
pub(crate) struct Strip {
    /// What is uploading now, drawn first ([`Attachments::busy`]). `None` with nothing running.
    busy: Option<HostSentence>,
    /// Standing messages, oldest first, including the raw paths for Copy.
    lines: Vec<Line>,
    /// The owner's scroll state for the strip ([`Attachments::scroll`]), so a line added between frames can ask for the
    /// end before the next draw.
    scroll: ScrollHandle,
    place: Place,
    /// Where paint records the whole strip's area for [`Attachments::covers`].
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// An inert surface has neither controls nor a stop. A drawn button mustn't keep a retired queue alive.
    owner: Option<WeakEntity<Attachments>>,
}

/// Where a [`Strip`] is drawn, which settles its size, its colors and what a press on it does.
#[derive(Clone, Copy)]
enum Place {
    /// At the bottom right of a terminal, over it, at most [`OVERLAY_SHARE`] of its height and 80% of its width.
    ///
    /// Overlaid rather than placed beside the terminal, because a line that took room from the grid would resize the
    /// program twice per upload, reflowing its scrollback and making a full-screen agent redraw (the old stylesheet's
    /// reason, which holds the same here). Bottom right and only as wide as its text, because the cursor's row is at the
    /// bottom and its right end is almost always empty.
    ///
    /// It stays clear of the terminal's own scrollbar ([`SCROLLBAR_WIDTH`], a column the grid leaves free), or the thumb
    /// that says the strip has more to show would lie on the bar, and dragging it would scroll the terminal.
    ///
    /// The terminal is under it, so it doesn't take focus from a press ([`focus::OnPress::Keep`]). Outside the
    /// buttons the terminal still gets every press and asks what the strip covers. A click there does
    /// nothing, while a drag is the terminal's as if the strip weren't there ([`Attachments::covers`], R-QGTVP). A
    /// wheel turn is the strip's while it has more to show ([`Attachments::takes_wheel`]).
    ///
    /// The owner puts it in a box as large as the terminal, which these shares are of.
    Overlay,
    /// A row of its own between a direct agent's transcript and its prompt area, at most `max_height` tall: the room
    /// its owner's layout budgets for it.
    ///
    /// The overlay's reason does not hold there: no program reads a transcript's size, and an overlay covers its bottom
    /// rows, the newest ones, where the supervisor's reason for refusing a prompt or a `/clear` can be the last row
    /// (R-QHC43). Scrolling never uncovers a bottom row, so the strip takes room instead. As with the permission
    /// details below it, a press on it takes focus from the editor ([`focus::OnPress::Focus`]), so a click there leaves
    /// the keys with the strip until the user goes back.
    Row { max_height: Pixels },
}

/// The largest share of a terminal's height the strip covers. A third keeps most of the screen readable, the rows above
/// a prompt included, and still shows several failures at once in a window of ordinary size.
const OVERLAY_SHARE: f32 = 1. / 3.;

impl RenderOnce for Strip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = strip_label(self.busy.as_ref(), &self.lines);
        let interactive = self.owner.is_some();
        let dismiss = self.owner.zip(self.lines.last()).map(|(owner, last)| {
            // A completion can arrive before a click on this frame is delivered. Leave the new message for the
            // user to see (R-G9KB0). The busy line belongs to the upload itself and is never in this list.
            let through = last.number;
            let scroll = self.scroll.clone();
            let button = Button::new(
                DISMISS_ID,
                "Dismiss",
                HoverHelp::tooltip("Dismiss all upload messages"),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .on_click(move |_, _, cx| {
                let _ = owner.update(cx, |attachments, cx| {
                    attachments.lines.retain(|line| line.number > through);
                    cx.notify();
                });
            });
            div()
                .flex()
                .items_center()
                .flex_none()
                .pr(px(8.))
                // This column sits outside GPUI's scroll hitbox, but a wheel turn anywhere over an overflowing
                // strip belongs to it (R-QGTVP). Use the same line units and vertical fallback as the scroller.
                .on_scroll(move |event, window, _| {
                    let hidden = scroll.max_offset().y;
                    if hidden > px(0.) {
                        let delta = event.delta.pixel_delta(window.line_height());
                        let dy = if delta.y == px(0.) { delta.x } else { delta.y };
                        let mut offset = scroll.offset();
                        offset.y = (offset.y + dy).clamp(-hidden, px(0.));
                        scroll.set_offset(offset);
                        window.refresh();
                    }
                })
                .child(self.place.button(button))
        });
        // A row sits directly on the transcript's dark ground in both appearances; the overlay brings its own ground,
        // which follows the window's.
        let palette = theme::palette(cx);
        let (progress, danger, cue, ring) = match self.place {
            Place::Overlay => (palette.fg_dim, palette.danger, palette.fg_dim, None),
            Place::Row { .. } => (
                theme::TERMINAL.ansi[14],
                theme::DARK.danger,
                theme::DARK.fg_dim,
                Some(theme::DARK.accent),
            ),
        };
        // The stop is a box around the scrolling element, never the scrolling element itself (`scroll_box.rs`, "Its
        // shape"), so the ring and the overflow cue stay put while the lines move.
        let scroller = div()
            .id(STRIP_SCROLLER_ID)
            .flex()
            .flex_col()
            .flex_grow(1.)
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .px(match self.place {
                Place::Overlay => STRIP_PADDING.1,
                Place::Row { .. } => px(8.),
            })
            .py(STRIP_PADDING.0)
            .children(strip_lines(
                self.busy,
                self.lines,
                progress,
                danger,
                self.place,
                interactive,
            ));
        let bounds = self.bounds;
        let strip = div()
            .id(STRIP_ID)
            .debug_selector(|| STRIP_ID.into())
            .text_size(theme::metrics::TEXT_SM)
            .relative()
            .flex_none()
            .flex()
            .flex_row()
            .child(focus::scroll_region(scroller, &self.scroll))
            .children(dismiss)
            .child(
                canvas(|_, _, _| (), move |area, (), _, _| bounds.set(area))
                    .absolute()
                    .inset_0(),
            )
            .child(overflow_cue(&self.scroll, cue));
        let strip = match self.place {
            Place::Overlay => strip
                .max_w(relative(0.8))
                .max_h(relative(OVERLAY_SHARE))
                .mr(px(SCROLLBAR_WIDTH))
                // It has to obscure the terminal text behind it.
                .bg(theme::color(palette.bg_2))
                .text_color(theme::color(palette.fg_0)),
            Place::Row { max_height } => strip.line_height(px(17.)).max_h(max_height),
        };
        if !interactive {
            return strip.role(Role::Status).aria_label(label);
        }
        let press = match self.place {
            Place::Overlay => focus::OnPress::Keep,
            Place::Row { .. } => focus::OnPress::Focus,
        };
        let id = SharedString::from(STRIP_ID);
        let focus =
            focus::control_handle(ElementId::Name(format!("{id}-focus").into()), window, cx);
        scroll_stop_on_axis(
            scroll_from_controls(strip, &self.scroll),
            &id,
            &focus,
            &self.scroll,
            Axis::Vertical,
            press,
            Role::Status,
            label,
            Ring {
                ink: ring,
                ..Ring::default()
            },
            window,
            cx,
        )
    }
}

impl Place {
    /// Only the button itself takes the press. The padding around it still belongs to the grid for a selection drag.
    fn button(self, button: Button) -> Div {
        let button = button.compact();
        let button = match self {
            Self::Overlay => button.keeps_focus_on_press(),
            Self::Row { .. } => button.on_dark(true),
        };
        div()
            .flex_none()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .child(button)
    }
}

pub(crate) const DISMISS_ID: &str = "terminal-attachment-dismiss";

/// The strip's padding, vertical then horizontal, in both placements.
const STRIP_PADDING: (Pixels, Pixels) = (px(2.), px(10.));

/// The strip's accessible name: every line, the busy one first, each host value escaped (R-BHA03). A screen reader
/// hears the whole strip from it, whatever part of it is scrolled into view.
fn strip_label(busy: Option<&HostSentence>, lines: &[Line]) -> SharedString {
    busy.into_iter()
        .chain(lines.iter().map(|line| &line.sentence))
        .map(HostSentence::accessible_name)
        .collect::<Vec<_>>()
        .join("\n")
        .into()
}

/// Announce each new message, with Copy beside the live label so only the words are announced (R-EDBS2).
/// The line keeps its id ([`line_id`]) so a redraw does not repeat it. The `Attaching …` line comes with every
/// attachment and stays silent.
fn strip_lines(
    busy: Option<HostSentence>,
    lines: Vec<Line>,
    progress: theme::Token,
    danger: theme::Token,
    place: Place,
    interactive: bool,
) -> impl Iterator<Item = Div> + use<> {
    let busy = busy.map(move |busy| {
        div()
            .flex_none()
            .text_color(theme::color(progress))
            .child(busy)
    });
    let lines = lines.into_iter().map(move |line| {
        let words = div()
            .min_w_0()
            .text_color(theme::color(danger))
            .child(line.sentence.announced(Live::Polite));
        if interactive && let LineKind::Landed(path) = line.kind {
            let copy = copy_button(
                format!("terminal-attachment-copy-{}", line.number),
                "Copy",
                HoverHelp::tooltip("Copy the uploaded file's path"),
                path.raw().to_owned(),
            )
            .accessible_name(
                HostSentence::new("copy-uploaded-path")
                    .text("Copy ")
                    .mono(&path)
                    .accessible_name(),
            )
            // Scrolling can leave focus on a Copy button the user can no longer see. The first
            // press then shows which path would replace the clipboard (R-G9KB0).
            .on_key_down(|event, window, cx| {
                if activates_a_button(event)
                    && let Some(focused) = window.focused(cx)
                    && focus::fully_clipped(&focused, window, cx)
                {
                    cx.stop_propagation();
                    focus::reveal_control(&focused, window, cx);
                }
            });
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(words)
                .child(place.button(copy))
        } else {
            words.flex_none()
        }
    });
    busy.into_iter().chain(lines)
}

/// The strip's element id, and the selector tests and the bridge find it by. It is the scroll stop, not the scrolling
/// element inside it ([`STRIP_SCROLLER_ID`]).
pub(crate) const STRIP_ID: &str = "terminal-attachment-status";

/// The scrolling element inside the strip ([`Strip`]).
const STRIP_SCROLLER_ID: &str = "terminal-attachment-status-scroller";

/// A new line's element id. Process-wide, because lines move between terminals ([`Carried`]) and two with one id in
/// one frame would be one accessible node.
fn line_id() -> ElementId {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    (
        "terminal-attachment-line",
        NEXT.fetch_add(1, Ordering::Relaxed),
    )
        .into()
}

// ---- The queue -------------------------------------------------------------------------------------------------------

/// A finished upload. The terminal's owner checks whether it can still insert [`Uploaded::typed`]
/// at the cursor. Even a live attachment can be unsafe: its agent may be waiting on a question (R-FSQB0), and a voice
/// prompt has conditions of its own (R-D30DP).
///
/// For a recording the owner also has to say what it did ([`recordings::delivered`], [`recordings::not_sent`]).
/// Otherwise the recording stays, as if the user had left.
#[derive(Clone, Debug)]
pub(crate) struct Uploaded {
    /// The name the upload was shown under: the file's own, or the generated one.
    name: HostText,
    /// The attachment's host path, as the helm reported it.
    path: String,
    voice: Option<VoicePrompt>,
}

impl Uploaded {
    /// A file pasted from disk may have the same name as a recording. Only the recording gets a preamble.
    pub(crate) fn voice_preamble(&self) -> Option<&str> {
        self.voice.as_ref().map(|voice| voice.preamble.as_str())
    }

    /// Which kept copy to let go of once the prompt is in.
    pub(crate) fn recording(&self) -> Option<RecordingId> {
        self.voice.as_ref().map(|voice| voice.recording)
    }

    /// Only local dictation supplies a duration. Never infer it from a path or file type.
    pub(crate) fn voice_duration_ms(&self) -> Option<u64> {
        self.voice.as_ref().map(|voice| voice.duration_ms)
    }

    /// Why the recording can't be typed, if its view went out of reach during the upload.
    pub(super) fn left(&self) -> Option<Undelivered> {
        self.voice.as_ref().map(|voice| voice.left)
    }

    /// The direct agent checks whether its view was lost or a `/clear` ran since Send.
    pub(crate) fn direct_guard(&self) -> Option<u64> {
        match self.voice.as_ref()?.submit_guard {
            SubmitGuard::Direct(guard) => Some(guard),
            SubmitGuard::Terminal(_) => None,
        }
    }

    /// Ordinary attachments have no guard and can still type into a reconnected terminal.
    pub(super) fn terminal_guard(&self) -> Option<super::attached::VoiceGuard> {
        match self.voice.as_ref()?.submit_guard {
            SubmitGuard::Terminal(guard) => Some(guard),
            SubmitGuard::Direct(_) => None,
        }
    }

    /// What to type: the path shell-quoted, then the separator.
    pub(crate) fn typed(&self) -> String {
        shell_safe_path(&self.path) + PATH_SEPARATOR
    }

    /// The name the upload was shown under, for an owner that shows the upload rather than typing it (a direct agent's
    /// attachment chip).
    pub(crate) fn name(&self) -> &HostText {
        &self.name
    }

    /// The attachment's host path, as the helm reported it, unquoted: for an owner that hands the path on as data (a
    /// direct agent's prompt carries it in `SendPrompt.attachments`) rather than typing it at a shell.
    pub(crate) fn path(&self) -> &str {
        &self.path
    }
}

/// Upload results left by a retired terminal, keyed by the same session key as the window selection.
///
/// The old app kept a pane's messages on its status element, which outlived the terminal a reconnect or a restart
/// remounted into it (R-EDBS2: an attachment must never disappear silently). Here a terminal goes away whole when its
/// session is closed, its tab closes or the window's connection resets. Lines that were already shown wait for that
/// session's next terminal, with the raw paths their Copy buttons need. An interrupted upload becomes a window notice
/// when the selection moves on or the selected pane settles without a terminal set, or on the recovery card in the
/// main tab's place. A reset keeps the selection through its disconnected window.
///
/// A store that proves a session is gone can prune its already-shown lines ([`prune_carried`]). Pending
/// interruptions are promoted by the selection and pane observers, independently of listing completeness.
#[derive(Default)]
pub(crate) struct Carried(HashMap<String, CarriedLines>);

impl Global for Carried {}

/// Already visible failures and paths, and interruptions waiting for their first delivery.
#[derive(Default)]
struct CarriedLines {
    lines: Vec<Line>,
    interrupted: Vec<Interrupted>,
}

impl CarriedLines {
    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.interrupted.is_empty()
    }
}

/// An abandoned upload retains the names as they were offered and how far Farhelm got before retiring its terminal.
struct Interrupted {
    name: HostText,
    title: Option<HostText>,
    sent: bool,
}

/// Watch uploads and selection for the app's lifetime, even while the window has no terminals.
pub(crate) fn install_carried(cx: &mut App) {
    cx.set_global(Carried::default());
    cx.observe_global::<Carried>(|cx| post_window_uploads(None, cx))
        .detach();
    cx.observe_global::<LocalState>(|cx| post_window_uploads(None, cx))
        .detach();
}

/// Promote departures, and the interruptions of `unmounted`: the pane's selected session, once the pane confirms that
/// it has no terminal set or shows the recovery card, so that no terminal is there to report them.
pub(crate) fn post_window_uploads(unmounted: Option<&str>, cx: &mut App) {
    let selected = local_state::selected(cx);
    let Some(carried) = cx.try_global::<Carried>() else {
        return;
    };
    let sessions: Vec<_> = carried
        .0
        .iter()
        .filter(|(key, entry)| {
            (selected.as_ref() != Some(*key) || unmounted == Some(key.as_str()))
                && !entry.interrupted.is_empty()
        })
        .map(|(key, _)| key.clone())
        .collect();
    if sessions.is_empty() {
        return;
    }
    let mut notices_to_post = Vec::new();
    let carried = cx.global_mut::<Carried>();
    for key in sessions {
        let Some(entry) = carried.0.get_mut(&key) else {
            continue;
        };
        let (sent, unsent): (Vec<_>, Vec<_>) = std::mem::take(&mut entry.interrupted)
            .into_iter()
            .partition(|upload| upload.sent);
        for (sent, uploads) in [(true, sent), (false, unsent)] {
            if !uploads.is_empty() {
                // The session row may have arrived after the first file was offered. Use the first available
                // captured title so the notice can name the session even after the row goes away.
                let title = uploads
                    .iter()
                    .filter_map(|upload| upload.title.as_ref())
                    .find(|title| !title.raw().is_empty())
                    .cloned();
                let files = uploads.into_iter().map(|upload| upload.name).collect();
                notices_to_post.push(Notice::InterruptedUpload(Rc::new(InterruptedUploads::new(
                    title, files, sent,
                ))));
            }
        }
    }
    carried.0.retain(|_, entry| !entry.is_empty());
    for notice in notices_to_post {
        notices::post(notice, cx);
    }
}

/// Prune already-shown lines when the current store proves their session gone. Interrupted uploads belong to the
/// selection observer, even if disappearance in the listing and terminal retirement happen in the same update.
fn prune_carried(cx: &mut App) {
    let Some(carried) = cx.try_global::<Carried>() else {
        return;
    };
    if carried.0.is_empty() {
        return;
    }
    let Some(store) = session::current_store(cx) else {
        return;
    };
    let collections = store.read(cx).collections();
    let gone: Vec<String> = carried
        .0
        .iter()
        .filter(|(key, entry)| {
            !entry.lines.is_empty() && session::listing_proves_gone(collections, key)
        })
        .map(|(key, _)| key.clone())
        .collect();
    if gone.is_empty() {
        return;
    }
    let carried = cx.default_global::<Carried>();
    for key in gone {
        if let Some(entry) = carried.0.get_mut(&key) {
            entry.lines.clear();
        }
    }
    carried.0.retain(|_, entry| !entry.is_empty());
}

/// The attachments of one terminal: the uploads waiting and the one running, and the lines its strip shows. One per
/// terminal, made with it; dropping it, or retiring it with its terminal ([`Attachments::hand_over`]), drops the
/// running upload, which abandons the request, and leaves a line for every upload that did not finish. Recordings are
/// the exception to both: the holder runs their uploads and keeps what didn't get through.
pub(crate) struct Attachments {
    /// The session's served id, which the upload goes to.
    session: String,
    /// Where uploads go: the UI session's transfers, `None` only without a helm client ([`NO_HELM_CLIENT`]).
    transfers: Option<Transfers>,
    /// Pasted images and text share a counter. Recordings have their own sequence.
    pasted: u64,
    recordings: u64,
    queue: VecDeque<Queued>,
    /// The upload in flight.
    running: Option<Running>,
    /// Standing messages, oldest first. Only a landed path survives a later successful upload.
    lines: Vec<Line>,
    /// How many lines were ever added, which numbers them ([`Line::number`]).
    added: u64,
    /// Set once the terminal went away; from then on nothing is started or taken.
    retired: bool,
    /// The strip's scroll state ([`Strip`]), kept here rather than in element state because a line added between frames
    /// must ask for the strip's end ([`Self::add`]) before the next draw, and because the terminal under the strip has
    /// to know which wheel turns are the strip's ([`Self::takes_wheel`]).
    scroll: ScrollHandle,
    /// Dismiss sits outside the scroller. The terminal needs the whole painted strip for hit testing.
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Hands the lines over when the entity goes, and (for an agent terminal) takes those carried for it.
    _carry: Vec<Subscription>,
    /// Prunes the carried lines of gone sessions whenever the current UI session's store changes ([`prune_carried`]).
    _prune: session::ObservingCurrent,
}

/// One upload waiting its turn.
struct Queued {
    /// The name it is shown under in every line about it.
    name: HostText,
    /// Capture this while the row still exists, before a Replace or Delete can remove it.
    title: Option<HostText>,
    /// The name proposed to the host: the file's own, or the generated one; empty lets the supervisor choose.
    filename: String,
    source: Source,
    /// [`Attachments::added`] when offered. Only failures already standing then can give way to this upload.
    supersedes: u64,
}

/// The upload in flight.
struct Running {
    name: HostText,
    title: Option<HostText>,
    /// Whether its request was handed to the helm client, after which its outcome is unknown if it is cut off.
    sent: bool,
    work: Work,
}

/// Who runs the upload in flight, and so what becomes of it when this queue goes.
enum Work {
    /// Dropping it abandons the request.
    File { _task: Task<()> },
    /// The holder's, which outlives this queue. It reports back to [`Attachments::recording_ended`].
    Recording {
        prompt: VoicePrompt,
        /// [`Queued::supersedes`].
        supersedes: u64,
    },
}

/// One line of the strip.
#[derive(Clone)]
struct Line {
    sentence: HostSentence,
    /// Its place among all lines ever added here, which tells the lines that stood when an offer was made from those
    /// that came later ([`Attachments::supersede`]).
    number: u64,
    kind: LineKind,
}

/// What can retire the line besides Dismiss. A path shown instead of typed can be the only record of where a file
/// landed. Keep the host's value for Copy separately from the escaped sentence the user sees.
#[derive(Clone)]
enum LineKind {
    /// Specific to this terminal. Goes when it is live again.
    Refusal,
    /// A later successful offer can supersede this.
    Failure,
    Landed(HostText),
}

/// Where a queued upload's bytes come from.
enum Source {
    File(PathBuf),
    Bytes(Vec<u8>),
    Recording(VoicePrompt),
}

impl Source {
    fn recording(&self) -> Option<RecordingId> {
        match self {
            Self::Recording(prompt) => Some(prompt.recording),
            Self::File(_) | Self::Bytes(_) => None,
        }
    }
}

/// How a queued upload ended.
enum Outcome {
    Uploaded(String),
    /// Nothing was sent.
    Directory,
    Failed(TransferError),
}

impl EventEmitter<Uploaded> for Attachments {}

impl Attachments {
    /// The attachments of a terminal of session `session`, uploading through `transfers`. The terminal can take the
    /// session's carried lines itself when a terminal set does not choose a recipient for them.
    pub(crate) fn new(
        session: String,
        takes_carried: bool,
        transfers: Option<Transfers>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut carry = vec![cx.on_release(|attachments, cx| attachments.hand_over(cx))];
        if takes_carried {
            carry.push(cx.observe_global::<Carried>(|attachments, cx| {
                attachments.take_carried(true, cx);
            }));
        }
        let prune = session::observe_current(cx, |_: &mut Self, cx| prune_carried(cx));
        prune_carried(cx);
        let mut attachments = Attachments {
            session,
            transfers,
            pasted: 0,
            recordings: 0,
            queue: VecDeque::new(),
            running: None,
            lines: Vec::new(),
            added: 0,
            retired: false,
            scroll: ScrollHandle::new(),
            bounds: Rc::default(),
            _carry: carry,
            _prune: prune,
        };
        if takes_carried {
            attachments.take_carried(true, cx);
        }
        attachments
    }

    /// Count every item waiting plus the one running, including the time spent checking for a directory. A direct
    /// agent's draft needs a slot for each (R-1S9PD), even before the request goes to the helm client.
    pub(crate) fn outstanding(&self) -> usize {
        self.queue.len() + usize::from(self.running.is_some())
    }

    /// Queue a recording, paste or drop behind earlier uploads. The new offer replaces earlier failures only once one
    /// of its items is uploaded ([`Self::supersede`]). A shown path stays until dismissed (R-FSQB0). A path that
    /// isn't valid UTF-8 is refused here, by name, and the other items go on (R-039HR). A directory is found later
    /// ([`Self::next`]).
    ///
    /// Take generated names now so they follow the order offered.
    pub(crate) fn attach(&mut self, offered: Vec<Offered>, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        let supersedes = self.added;
        let title = session::title(&self.session, cx);
        for offered in offered {
            let queued = match offered {
                Offered::File(path) => {
                    // The whole path, not just its name: a folder can carry the bad bytes too.
                    let Some(text) = path.to_str() else {
                        let shown = HostText::from_host(path.to_string_lossy().into_owned());
                        self.push(
                            HostSentence::new(line_id())
                                .host(&shown)
                                .text(NOT_UTF8_TEXT),
                            supersedes,
                        );
                        continue;
                    };
                    let filename = path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or_default()
                        .to_owned();
                    let shown = if filename.is_empty() {
                        text.to_owned()
                    } else {
                        filename.clone()
                    };
                    Queued {
                        name: HostText::from_host(shown),
                        title: title.clone(),
                        filename,
                        source: Source::File(path),
                        supersedes,
                    }
                }
                Offered::Image(image) => {
                    self.pasted += 1;
                    let filename = format!(
                        "{GENERATED_NAME_PREFIX}{}.{}",
                        self.pasted,
                        image_extension_for(image.format.mime_type())
                    );
                    Queued {
                        name: HostText::from_host(filename.clone()),
                        title: title.clone(),
                        filename,
                        source: Source::Bytes(image.bytes),
                        supersedes,
                    }
                }
                Offered::Text(text) => {
                    // The same counter as images, so a terminal never offers two generated names with one number,
                    // whichever kind came first.
                    self.pasted += 1;
                    let filename = format!("{GENERATED_NAME_PREFIX}{}.txt", self.pasted);
                    Queued {
                        name: HostText::from_host(filename.clone()),
                        title: title.clone(),
                        filename,
                        source: Source::Bytes(text.into_bytes()),
                        supersedes,
                    }
                }
                Offered::Recording(id, submit_guard) => {
                    let Some(prompt) = recordings::sending(
                        id,
                        &self.session,
                        title.as_ref().map(HostText::raw),
                        cx,
                    ) else {
                        continue;
                    };
                    self.recordings += 1;
                    let filename = format!("voice-{}.wav", self.recordings);
                    Queued {
                        name: HostText::from_host(filename.clone()),
                        title: title.clone(),
                        filename,
                        source: Source::Recording(VoicePrompt {
                            recording: id,
                            preamble: prompt.preamble,
                            duration_ms: prompt.duration_ms,
                            submit_guard,
                            left: Undelivered::Switched,
                        }),
                        supersedes,
                    }
                }
            };
            self.queue.push_back(queued);
        }
        cx.notify();
        self.next(cx);
    }

    /// Drop failures that stood when an offer was made, `added` being the count then. Lines added since stay, those
    /// about the offer's own items included. Called as each item of the offer is uploaded. After the first, nothing is
    /// left to drop.
    fn supersede(&mut self, added: u64) {
        self.lines
            .retain(|line| line.number >= added || matches!(line.kind, LineKind::Landed(_)));
    }

    /// Files, an image or text to upload were offered to a terminal or a direct agent's surface that can't take a path:
    /// say why instead. Nothing is uploaded, so an earlier line stays until something is. It can be the only
    /// record of where a file landed, and the state that refuses this offer is one that also leaves landed paths
    /// untyped. Only the previous refusal gives way, so repeated ones don't pile up.
    pub(crate) fn refuse(&mut self, why: Unready, cx: &mut Context<Self>) {
        self.lines
            .retain(|line| !matches!(line.kind, LineKind::Refusal));
        self.add(
            HostSentence::new(line_id()).text(why.refusal()),
            LineKind::Refusal,
        );
        cx.notify();
    }

    /// The terminal is live again: a refusal goes, since what it said about the terminal may no longer hold. Every other
    /// line stays.
    pub(crate) fn live(&mut self, cx: &mut Context<Self>) {
        let before = self.lines.len();
        self.lines
            .retain(|line| !matches!(line.kind, LineKind::Refusal));
        if self.lines.len() != before {
            cx.notify();
        }
    }

    /// Start the next waiting upload, unless one is running: one at a time, as the old `send` ran them.
    fn next(&mut self, cx: &mut Context<Self>) {
        if self.running.is_some() || self.retired {
            return;
        }
        let Some(queued) = self.queue.pop_front() else {
            return;
        };
        let (session, transfers) = (self.session.clone(), self.transfers.clone());
        let Queued {
            name,
            title,
            filename,
            source,
            supersedes,
        } = queued;
        let source = match source {
            Source::Recording(prompt) => {
                let id = prompt.recording;
                self.running = Some(Running {
                    name,
                    title,
                    sent: false,
                    work: Work::Recording { prompt, supersedes },
                });
                if !recordings::upload(id, filename, transfers, cx.weak_entity(), cx) {
                    self.running = None;
                    self.next(cx);
                }
                return;
            }
            source => source,
        };
        let shown = name.clone();
        let task = cx.spawn(async move |attachments, cx| {
            let outcome = match (source, transfers) {
                (_, None) => Outcome::Failed(no_helm_client()),
                (Source::File(path), Some(transfers)) => {
                    // Asked off the main thread, as every file read in the GUI is, so a slow or stuck disk never holds
                    // the window. A path that cannot be read is no directory: its upload fails with the reason.
                    let probe = path.clone();
                    let directory = cx
                        .background_executor()
                        .spawn(
                            async move { std::fs::metadata(probe).is_ok_and(|meta| meta.is_dir()) },
                        )
                        .await;
                    if directory {
                        Outcome::Directory
                    } else {
                        let upload = transfers.upload(&session, path, &filename);
                        let _ = attachments.update(cx, |attachments, _| attachments.sent());
                        ended(upload.await)
                    }
                }
                // Handled above. The holder runs these.
                (Source::Recording(_), Some(_)) => return,
                (Source::Bytes(bytes), Some(transfers)) => {
                    let upload = transfers.upload_bytes(&session, bytes, &filename);
                    let _ = attachments.update(cx, |attachments, _| attachments.sent());
                    ended(upload.await)
                }
            };
            let _ = attachments.update(cx, |attachments, cx| {
                attachments.finished(name, supersedes, outcome, cx)
            });
        });
        self.running = Some(Running {
            name: shown,
            title,
            sent: false,
            work: Work::File { _task: task },
        });
    }

    /// The holder's upload of the running recording ended, with the host path if it succeeded. A failure shows on the
    /// recording's bar, so the strip says nothing. As in [`Self::finished`], the owner's subscriber must run before
    /// anything else can see the smaller count.
    pub(crate) fn recording_ended(&mut self, landed: Option<String>, cx: &mut Context<Self>) {
        // Retired meanwhile: nobody is left to type it.
        let Some(Running {
            name,
            work: Work::Recording { prompt, supersedes },
            ..
        }) = self.running.take()
        else {
            return;
        };
        if let Some(path) = landed {
            self.supersede(supersedes);
            cx.emit(Uploaded {
                name,
                path,
                voice: Some(prompt),
            });
        }
        cx.notify();
        self.next(cx);
    }

    /// The prompt that recordings were sent to is out of reach, because of `why`. Uploads go on. This is the reason to
    /// give for those that then can't be typed. It says nothing about recordings sent later.
    ///
    /// The latest reason wins: an agent's exit can first look like a lost connection.
    pub(crate) fn leave(&mut self, why: Undelivered) {
        if let Some(Running {
            work: Work::Recording { prompt, .. },
            ..
        }) = &mut self.running
        {
            prompt.left = why;
        }
        for queued in &mut self.queue {
            if let Source::Recording(prompt) = &mut queued.source {
                prompt.left = why;
            }
        }
    }

    /// The running upload's request went to the helm client: from now on, cut off, its outcome is unknown.
    fn sent(&mut self) {
        if let Some(running) = &mut self.running {
            running.sent = true;
        }
    }

    /// Hand a path to the owner or show the failure. A direct agent counts the upload until the chip takes its
    /// place (R-1S9PD). Keep this in the foreground task's own entity update. GPUI queues the `Uploaded` event
    /// and runs its subscriber when that outermost update finishes, before another input or clipboard task can
    /// observe the smaller outstanding count. Deferring the event to another task would open a slot in between.
    fn finished(
        &mut self,
        name: HostText,
        supersedes: u64,
        outcome: Outcome,
        cx: &mut Context<Self>,
    ) {
        self.running = None;
        match outcome {
            Outcome::Uploaded(path) => {
                self.supersede(supersedes);
                cx.emit(Uploaded {
                    name,
                    path,
                    voice: None,
                });
            }
            Outcome::Directory => {
                self.push(
                    HostSentence::new(line_id())
                        .host(&name)
                        .text(DIRECTORY_TEXT),
                    supersedes,
                );
            }
            Outcome::Failed(error) => self.push(failure_line(&name, &error), supersedes),
        }
        cx.notify();
        self.next(cx);
    }

    /// Keep a published file within reach when the owner can't safely insert its path, including
    /// when a terminal agent is waiting for an answer as the upload finishes. `why` ends the line, and says so.
    pub(crate) fn not_typed(
        &mut self,
        uploaded: &Uploaded,
        why: &'static str,
        cx: &mut Context<Self>,
    ) {
        let path = HostText::from_host(uploaded.path.as_str());
        let line = HostSentence::new(line_id())
            .host(&uploaded.name)
            .text(LANDED_AT)
            .mono(&path)
            .text(why);
        self.add(line, LineKind::Landed(path));
        cx.notify();
    }

    /// Add a line about one file of the offer made when `offered` lines had been added ([`Queued::supersedes`]).
    /// Offering the same thing again and failing the same way replaces the line the earlier offer left, so repeats
    /// don't pile up. Within one offer every file keeps its line: two files of one name from different folders read
    /// alike, and one line for both would hide a failure (R-EDBS2).
    fn push(&mut self, sentence: HostSentence, offered: u64) {
        let read = sentence.accessible_name();
        self.lines.retain(|line| {
            line.number >= offered
                || !matches!(line.kind, LineKind::Failure)
                || line.sentence.accessible_name() != read
        });
        self.add(sentence, LineKind::Failure);
    }

    /// Show `sentence` below the others, and scroll the strip to its end at its next layout, so the newest line
    /// is in view however few the strip's slot shows (R-EDBS2). Always, even when the reader had scrolled the strip
    /// themselves: the new line is a failure or refusal they have not seen yet, and the older ones stay one scroll key
    /// away and in the strip's accessible name. Deliberately, this also scrolls the busy line (`Attaching …`, drawn
    /// first) out of view once the failures overflow the slot: the newest failure wins, the busy line stays in the
    /// accessible name and one scroll key away, and the strip's thumb shows there is more ([`Strip`]).
    fn add(&mut self, sentence: HostSentence, kind: LineKind) {
        self.lines.push(Line {
            sentence,
            number: self.added,
            kind,
        });
        self.added += 1;
        self.scroll.scroll_to_bottom();
    }

    /// The terminal is going away (retired with its window's connection, or dropped): stop the running upload, which
    /// abandons its request, and leave the original upload facts for the still-open terminal or the notice center.
    /// Already-shown failures and paths wait for the session's next terminal. A refusal was specific to this terminal.
    /// Once only; nothing starts afterwards.
    ///
    /// Recordings are in neither. They upload without this queue, also those still waiting their turn, and then wait at
    /// their session's bar.
    pub(crate) fn hand_over(&mut self, cx: &mut App) {
        if std::mem::replace(&mut self.retired, true) {
            return;
        }
        let lines: Vec<Line> = self
            .lines
            .drain(..)
            .filter(|line| !matches!(line.kind, LineKind::Refusal))
            .collect();
        let mut queued = Vec::new();
        for waiting in self.queue.drain(..) {
            match waiting.source {
                Source::Recording(prompt) => {
                    // A reset has already taken this Send back (`recordings::cut_uploads`).
                    if recordings::uploading(prompt.recording, cx) {
                        recordings::upload_unattended(
                            prompt.recording,
                            waiting.filename,
                            self.transfers.clone(),
                            prompt.left,
                            cx,
                        );
                    }
                }
                Source::File(_) | Source::Bytes(_) => queued.push(waiting),
            }
        }
        if let Some(Running {
            work: Work::Recording { prompt, .. },
            ..
        }) = &self.running
        {
            recordings::leave(prompt.recording, prompt.left, cx);
        }
        let interrupted: Vec<_> = self
            .running
            .take()
            .filter(|running| matches!(running.work, Work::File { .. }))
            .map(|running| Interrupted {
                name: running.name,
                title: running.title,
                sent: running.sent,
            })
            .into_iter()
            .chain(queued.into_iter().map(|queued| Interrupted {
                name: queued.name,
                title: queued.title,
                sent: false,
            }))
            .collect();
        if !lines.is_empty() || !interrupted.is_empty() {
            let carried = cx.default_global::<Carried>();
            let entry = carried.0.entry(self.session.clone()).or_default();
            entry.lines.extend(lines);
            entry.interrupted.extend(interrupted);
        }
    }

    /// Take this terminal's session's old strip lines. Only a visible terminal of the current selection can
    /// report an interruption for the first time. Read first because updating the global notifies its observers.
    pub(super) fn take_carried(&mut self, shown: bool, cx: &mut Context<Self>) {
        let can_report =
            shown && local_state::selected(cx).as_deref() == Some(self.session.as_str());
        let waiting = cx
            .try_global::<Carried>()
            .and_then(|carried| carried.0.get(&self.session))
            .is_some_and(|entry| {
                !entry.lines.is_empty() || (can_report && !entry.interrupted.is_empty())
            });
        if self.retired || !waiting {
            return;
        }
        let carried = cx.default_global::<Carried>();
        let Some(entry) = carried.0.get_mut(&self.session) else {
            return;
        };
        let lines = std::mem::take(&mut entry.lines);
        // A retiring or hidden terminal must leave the facts for the notice center or a visible replacement.
        let interrupted = if can_report {
            std::mem::take(&mut entry.interrupted)
        } else {
            Vec::new()
        };
        if entry.is_empty() {
            carried.0.remove(&self.session);
        }
        // Renumber in the receiving queue. Its outstanding offers predate these lines.
        for line in lines {
            self.add(line.sentence, line.kind);
        }
        for upload in interrupted {
            self.add(
                interrupted_line(&upload.name, upload.sent),
                LineKind::Failure,
            );
        }
        cx.notify();
    }

    /// What the strip's first line says: the upload running, by name, or how many are running and waiting. Recordings
    /// have their own line on the bar.
    fn busy(&self) -> Option<HostSentence> {
        let running = self
            .running
            .iter()
            .filter(|running| matches!(running.work, Work::File { .. }))
            .map(|running| &running.name);
        let waiting = self
            .queue
            .iter()
            .filter(|queued| queued.source.recording().is_none())
            .map(|queued| &queued.name);
        let mut files = running.chain(waiting);
        let first = files.next()?;
        let line = HostSentence::new(("terminal-attachment-busy", 0usize));
        Some(match files.count() {
            0 => line.text("Attaching ").host(first).text("…"),
            more => line.text(format!("Attaching {} files…", more + 1)),
        })
    }

    /// The strip's lines, as assistive technology reads them (each host value escaped): the busy line first, then the
    /// standing messages, oldest first. Test builds only. The strip names itself the same way.
    #[cfg(test)]
    pub(crate) fn lines_shown(&self) -> Vec<SharedString> {
        self.busy()
            .iter()
            .chain(self.lines.iter().map(|line| &line.sentence))
            .map(HostSentence::accessible_name)
            .collect()
    }

    /// The strip over a terminal ([`Place::Overlay`]), for the owner to draw in a box as large as the terminal; `None`
    /// when there is nothing to say. Withhold the owner while inert to draw only the messages.
    pub(crate) fn strip_over(&self, owner: Option<WeakEntity<Self>>) -> Option<Strip> {
        self.strip(Place::Overlay, owner)
    }

    /// The strip as a row in the owner's layout ([`Place::Row`]), at most `max_height` tall, for a direct agent's
    /// surface, which places it below its transcript rather than over it. Otherwise as [`Self::strip_over`].
    pub(crate) fn strip_in_flow(
        &self,
        max_height: Pixels,
        owner: Option<WeakEntity<Self>>,
    ) -> Option<Strip> {
        self.strip(Place::Row { max_height }, owner)
    }

    /// Snapshot the messages together with the actions for this frame. The scroll position and hit area belong to
    /// the terminal or chat and must survive a redraw.
    fn strip(&self, place: Place, owner: Option<WeakEntity<Self>>) -> Option<Strip> {
        self.shown().then(|| Strip {
            busy: self.busy(),
            lines: self.lines.clone(),
            scroll: self.scroll.clone(),
            bounds: self.bounds.clone(),
            place,
            owner,
        })
    }

    /// Whether there is anything to say, so that the owner draws a strip. A recording that uploads isn't: its own bar
    /// reports it, and a strip for it would be an empty box over the terminal.
    fn shown(&self) -> bool {
        self.busy().is_some() || !self.lines.is_empty()
    }

    /// Whether a wheel turn at `position` (window coordinates) is the strip's rather than the terminal's under it: over
    /// a strip with more lines than it shows. Both the scroller and Dismiss pass the event on, so without this the same
    /// turn would also scroll the terminal's history or reach its program. A strip already at the end it is turned
    /// toward keeps the turn too, or a user reading to its last line would start moving the terminal without noticing.
    pub(crate) fn takes_wheel(&self, position: Point<Pixels>) -> bool {
        self.covers(position) && self.scroll.max_offset().y > px(0.)
    }

    /// Whether the strip is drawn over `position` (window coordinates), so that a click there is on a message and not
    /// on what the terminal shows under it (R-QGTVP).
    ///
    /// The bounds are the ones the strip was last drawn at, kept for as long as this lives, so they
    /// count only while a strip is shown.
    pub(crate) fn covers(&self, position: Point<Pixels>) -> bool {
        self.shown() && self.bounds.get().contains(&position)
    }

    /// The strip's scroll state, for tests that check what it shows.
    #[cfg(test)]
    pub(crate) fn strip_scroll(&self) -> ScrollHandle {
        self.scroll.clone()
    }
}

/// What every upload fails with when the UI session has no transfers.
pub(crate) fn no_helm_client() -> TransferError {
    TransferError::NotSent(NO_HELM_CLIENT.into())
}

/// Why an upload failed, in the helm's own words where it gave any. Escape it for display.
pub(crate) fn failure_reason(error: &TransferError) -> String {
    match error {
        TransferError::Refused { message, .. }
        | TransferError::UnpublishedUpload { message, .. }
            if !message.is_empty() =>
        {
            message.clone()
        }
        TransferError::Refused { status, .. } | TransferError::UnpublishedUpload { status, .. } => {
            HTTP_STATUS_TEXT.replace("{status}", &status.to_string())
        }
        TransferError::BadReply(_) => NO_PATH_TEXT.to_owned(),
        other => other.to_string(),
    }
}

/// The line for an upload of `name` that failed with `error`: the old `FAILED_TEXT`, with the reason drawn as the helm's
/// own words, escaped (they may come from another machine), and the ending saying what became of the file.
fn failure_line(name: &HostText, error: &TransferError) -> HostSentence {
    let ending = match error.upload_outcome() {
        UploadOutcome::NotPublished => NOT_ATTACHED_TEXT,
        UploadOutcome::Unknown => UNKNOWN_TEXT,
    };
    HostSentence::new(line_id())
        .text("Attaching ")
        .host(name)
        .text(" failed: ")
        .host(&HostText::from_host(failure_reason(error)))
        .text(ending)
}

/// The line for an upload of `name` its terminal's going away cut off, `sent` or not yet.
fn interrupted_line(name: &HostText, sent: bool) -> HostSentence {
    let ending = if sent {
        INTERRUPTED_UNKNOWN_TEXT
    } else {
        INTERRUPTED_UNSENT_TEXT
    };
    HostSentence::new(line_id())
        .text("Attaching ")
        .host(name)
        .text(ending)
}

/// An upload's answer as an [`Outcome`].
fn ended(answer: Result<String, TransferError>) -> Outcome {
    match answer {
        Ok(path) => Outcome::Uploaded(path),
        Err(error) => Outcome::Failed(error),
    }
}

//! Files, images and text uploaded to a session's host. Each terminal or chat has its own queue. While ordinary
//! uploads run or wait, [`SessionUploads`] keeps that queue alive across switches (R-6YTCT).
//!
//! Here's the TLDR of the rules this module keeps (`CONTRACT/attachments.md`):
//!
//! - One winning flavor per paste ([`Flavor`]): file references, then image data, then plain text. A clipboard holding
//!   a file and the text of its path (a Finder copy does) attaches the file and types nothing else; text that merely
//!   looks like a path is text. There is no path heuristic anywhere to get wrong. Paste via file upload follows the
//!   same rule and differs only for text, which it uploads as `pasted-<n>.txt` ([`Offered::Text`]) instead of typing.
//! - A directory is refused visibly ([`DIRECTORY_TEXT`]); nothing of it is uploaded. So is a path that isn't valid
//!   UTF-8 ([`NOT_UTF8_TEXT`]), which would otherwise reach the host under a name the user never saw (R-039HR).
//! - Uploads run one at a time, in the order pasted (the old `send`). The bytes move on the helm client's runtime and
//!   this side only awaits the answer, so typing goes on meanwhile.
//! - In a shown terminal the path is typed when its upload completes, as a paste (so the supervisor
//!   brackets it for a program that asked) and shell-quoted ([`shell_safe_path`]), one word with a trailing space. When
//!   the user is elsewhere, the terminal can't take it or its agent is waiting, the strip shows it instead
//!   ([`Attachments::not_typed`]), and nothing types it later. A chat gets a chip even while closed (R-FSQB0).
//!   On replacement [`Destination`] keeps files headed for the old agent separate from new offers (R-DYVZK).
//!   A dictated prompt takes its turn in the same queue. It carries a [`SubmitGuard`] because its owner also has to
//!   decide whether it can still submit the prompt. Its audio and its upload stay with the holder
//!   ([`crate::voice::recordings`]), so the rules below about failures and interruptions aren't for it: the session's
//!   recording bar says what became of it, and it is never lost with the terminal (R-MC1DX).
//! - A failure goes to the strip ([`Strip`]) or, while away or inert, a notice. It says whether the file might have
//!   landed ([`TransferError::upload_outcome`]). A later upload can supersede a strip failure, but never a
//!   path shown instead of typed. Both outlive the terminal ([`Carried`]) and Dismiss puts both away (R-FSQB0).
//! - The strip lies over the bottom right of a terminal, where it takes no room from the grid ([`Place::Overlay`]). On a
//!   direct agent's surface it is a row of its own below the transcript ([`Place::Row`]), so it never covers the newest
//!   rows. Either way its height is capped, it has its newest line in view, and Tab reaches it and the scroll keys
//!   scroll it.
//! - Files or an image offered to a terminal that can't take a path, or text pasted via file upload there, are refused
//!   with the reason ([`Unready`]), and the refusal goes once the terminal is live again.
//!   Ordinary pastes over 8 MiB share that refusal line until a smaller paste or a new attachment (R-DMFXM).
//! - Losing the target or resetting the connection cuts uploads off ([`Attachments::hand_over`], R-DYVZK).
//!   The next surface can report them while the session stays open. Other interruptions go to the notice center.
//!
//! The terminal's owner ([`super::attached`]) hands a classified paste or a drop to [`Attachments::attach`] and types
//! each [`Uploaded`] event's path itself, because only it knows which attachment is live when the upload completes.
//! Drops reach a terminal through its own pane only; a file dropped anywhere else in the window opens nothing, since a
//! native window has no default action for a drop (the old page needed a window-wide guard, because a browser's
//! default opened the file).
//!
//! Uploads go through the UI session's transfers. Only a connection with no helm client has none, which the app
//! never makes. There every upload fails visibly, saying so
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
use farhelm_proto::StreamKind;
use farhelm_proto::ui_channel::SessionRow;
use gpui::{
    App, AppContext as _, Axis, Bounds, ClipboardEntry, ClipboardItem, Context, Div, ElementId,
    Entity, EntityId, EventEmitter, Global, Image, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Point, RenderOnce, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, Subscription, Task, WeakEntity, Window,
    accesskit::Live, canvas, div, prelude::FluentBuilder as _, px, relative,
};

use super::disclosure::MessagePresses;
use crate::components::{
    Button, HoverHelp, Ring, Role, SCROLLBAR_WIDTH, Tier, activates_a_button, copy_button,
    overflow_cue, scroll_from_controls, scroll_stop_on_axis,
};
use crate::focus;
use crate::host_text::{HostSentence, HostText};
use crate::local_state::{self, LocalState};
use crate::notices::{self, FailedUpload, InterruptedUploads, Notice};
use crate::session::{self, UiSession};
use crate::session_list::{delete, retired};
use crate::theme;
use crate::voice::files::Undelivered;
use crate::voice::recordings::{self, RecordingId};

// ---- The rules ---------------------------------------------------------------------------------------------------------

/// The prefix of the name a pasted image, or text pasted via file upload, is uploaded under: `pasted-<n>.<ext>`, the
/// old app's shape, with `txt` for text.
///
/// GPUI hands a pasted image over as bytes and a format, with no file name behind it, so every pasted image gets a
/// generated name, and so does text, which never had one. The old app's test of whether a browser-made `image.png` was
/// really a fresh screenshot does not come back: there is no name to judge. The counter belongs to
/// the UI session so each terminal or chat keeps its place across view remounts. Two targets can both offer
/// `pasted-1.png`. Treat the name as a suggestion (R-YWXPG).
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

/// Why the file can't be attached, even if only a parent folder's name has bad bytes (R-039HR).
const NOT_UTF8_TEXT: &str = " because its path isn't valid UTF-8, so it wasn't uploaded";

/// The host definitely didn't publish the file (R-632BV).
const NOT_ATTACHED_TEXT: &str = " — not uploaded";

/// A lost answer or an unmarked server error leaves open whether the host kept the file (R-632BV).
const UNKNOWN_TEXT: &str = " — couldn't confirm whether it uploaded";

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

/// A path shown after a switch is never typed on return (R-FSQB0).
pub(crate) const LANDED_WHILE_AWAY: &str =
    " — you were on another session or tab, so the path wasn't inserted";

/// The end of that line when the terminal's agent was waiting on a question, which the path could have answered.
pub(crate) const LANDED_IN_QUESTION: &str =
    " — the agent was waiting for an answer, so the path wasn't inserted";

/// The end of that line when the program ended during the upload.
const LANDED_AFTER_END: &str = " — the terminal's program had ended, so the path wasn't inserted";

/// The end of the line for an upload the terminal's going away stopped before it started (the old
/// `INTERRUPTED_UNSENT_TEXT`'s ending): nothing reached the helm.
const INTERRUPTED_UNSENT_TEXT: &str =
    " was interrupted before it was sent, so nothing was uploaded";

/// After dispatch only the missing edit is certain. The upload itself may still have succeeded.
const INTERRUPTED_UNKNOWN_TEXT: &str = " was interrupted — couldn't confirm whether it uploaded";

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
    /// The surface keeps listening after the last message goes away.
    presses: MessagePresses,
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
            .on_click(move |event, _, cx| {
                let _ = owner.update(cx, |attachments, cx| {
                    let before = attachments.lines.len();
                    attachments.lines.retain(|line| line.number > through);
                    // A stale button can outlive its messages. Only an
                    // actual pointer dismissal owns the following clicks.
                    if attachments.lines.len() < before
                        && matches!(event, gpui::ClickEvent::Mouse(_))
                    {
                        self.presses.dismissed_by_pointer(cx);
                    }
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
    /// Index into the UI session's local prompt history if the receiving draft moved there.
    pub(crate) history: Option<usize>,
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

/// Lines left by a drained or interrupted queue, keyed by the same full session key as the window selection.
///
/// While a file is still on its way, the queue keeps its own lines across a switch. Once it drains, failures
/// already shown and paths the terminal didn't type wait here for the next strip, with the raw paths their Copy
/// buttons need. An interrupted upload becomes a window notice when the selection moves on or the selected pane
/// settles without a terminal set, or on the recovery card in the
/// main tab's place. A reset keeps the selection through its disconnected window.
///
/// A store that proves a session is gone can prune its already-shown lines ([`prune_carried`]). Pending
/// interruptions are promoted by the selection and pane observers, independently of listing completeness.
#[derive(Default)]
pub(crate) struct Carried(HashMap<String, CarriedLines>);

impl Global for Carried {}

/// Paths (possibly still unseen), previously shown failures and interruptions awaiting their first report.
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

/// An abandoned upload retains the names as offered and how far Farhelm got before the interruption.
struct Interrupted {
    /// A chat can inherit a shell tab's interrupted upload. Describe what the original target missed.
    kind: StreamKind,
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

/// The prompt that would have shown this note is gone. Route it to the next strip in
/// this session, just like an upload failure the previous view left behind.
pub(crate) fn paste_cut_off(session: String, cx: &mut App) {
    let line = Line {
        sentence: HostSentence::new(line_id())
            .text("The agent changed before your paste finished. The text wasn't added."),
        number: 0, // Renumbered in take_carried.
        kind: LineKind::Failure,
    };
    cx.default_global::<Carried>()
        .0
        .entry(session)
        .or_default()
        .lines
        .push(line);
}

/// The session key includes the host entry (R-B37QE). A shell tab never shares the main surface's queue.
#[derive(Clone, Eq, Hash, PartialEq)]
pub(crate) struct UploadTarget {
    pub(crate) session: String,
    pub(crate) tab: Option<String>,
}

/// The UI session owns each queue only while it has ordinary files. Recordings have their own holder.
#[derive(Default)]
pub(crate) struct SessionUploads {
    queues: HashMap<UploadTarget, Entity<Attachments>>,
    /// Remember idle targets without keeping their queues alive or reporting them as active uploads.
    pasted: HashMap<UploadTarget, u64>,
}

impl SessionUploads {
    /// End even the queues whose views are long gone. Called after voice has taken its recordings back.
    pub(crate) fn retire(self, cx: &mut App) {
        for queue in self.queues.into_values() {
            queue.update(cx, |queue, cx| queue.hand_over(cx));
        }
    }
}

/// Recovery cards can apply to a session the pane isn't showing. It needs only the targets still uploading.
pub(crate) fn active_targets(cx: &App) -> Vec<UploadTarget> {
    let Some(connection) = session::connection(cx) else {
        return Vec::new();
    };
    let Some(session) = connection.read(cx).session() else {
        return Vec::new();
    };
    session.read(cx).uploads.queues.keys().cloned().collect()
}

/// Look up an upload without making a new queue or mounting its view.
fn active_queue(target: &UploadTarget, cx: &App) -> Option<Entity<Attachments>> {
    let connection = session::connection(cx)?;
    let session = connection.read(cx).session()?;
    session.read(cx).uploads.queues.get(target).cloned()
}

/// A filter can hide the row even after a chat has started uploading. Its queue still knows
/// which surface to reopen. A shell tab's uploads say nothing about the main surface.
pub(super) fn active_kind(key: &str, cx: &App) -> Option<StreamKind> {
    let target = UploadTarget {
        session: key.to_owned(),
        tab: None,
    };
    Some(active_queue(&target, cx)?.read(cx).kind)
}

/// The recovery card replaced the main surface. Its recordings need the reason even if the pane
/// learned this before the terminal set did (R-3J7J9).
pub(crate) fn interrupt(target: &UploadTarget, cx: &mut App) {
    if let Some(queue) = active_queue(target, cx) {
        queue.update(cx, |queue, cx| {
            // A failed replacement can go straight to the card, with no
            // surface to take over the previous agent's files (R-DYVZK).
            queue.check_target(cx);
            if queue.awaiting_replacement_view {
                return;
            }
            queue.leave(Undelivered::AgentEnded);
            queue.hand_over(cx);
        });
    }
}

/// The queue and strip of one terminal or chat. The view holds it while mounted, the UI session while
/// uploading. The return link is weak so that even an unfinished upload cannot keep the UI session alive.
pub(crate) struct Attachments {
    owner: WeakEntity<UiSession>,
    target: UploadTarget,
    kind: StreamKind,
    /// A filtered listing can temporarily omit the row. Keep the last listed agent in that case.
    agent_instance: Option<String>,
    /// Until the new view mounts, a recovery card describes the replacement.
    /// It says nothing about the files the previous agent left uploading.
    awaiting_replacement_view: bool,
    registered: bool,
    /// Only this view can act on an Uploaded event. A frame can keep its predecessor alive.
    attached_view: Option<EntityId>,
    /// Hidden and inert views still share the queue but cannot show a failure.
    shown: bool,
    /// Where uploads go: the UI session's transfers, `None` only without a helm client ([`NO_HELM_CLIENT`]).
    transfers: Option<Transfers>,
    recordings: u64,
    queue: VecDeque<Queued>,
    /// The upload in flight.
    running: Option<Running>,
    /// Standing messages, oldest first. Only a landed path survives a later successful upload.
    lines: Vec<Line>,
    /// How many lines were ever added, which numbers them ([`Line::number`]).
    added: u64,
    /// Set once the target is lost or the session resets. A switch alone doesn't retire the queue.
    retired: bool,
    /// The strip's scroll state ([`Strip`]), kept here rather than in element state because a line added between frames
    /// must ask for the strip's end ([`Self::add`]) before the next draw, and because the terminal under the strip has
    /// to know which wheel turns are the strip's ([`Self::takes_wheel`]).
    scroll: ScrollHandle,
    /// Dismiss sits outside the scroller. The terminal needs the whole painted strip for hit testing.
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Watch for removal evidence, a queue's release and, for a lone terminal, its carried lines.
    _subscriptions: Vec<Subscription>,
    /// A queue can outlive every view of the session. Track replacement and
    /// removal here too, even when a file will finish in the background.
    _store: session::ObservingCurrent,
}

/// Where an upload can still go. A history index alone can't tell whether the
/// original agent was replaced while the file was on its way.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Destination {
    /// The terminal or the current draft, depending on the surface.
    Current,
    History(usize),
    CopyOnly,
}

impl Destination {
    /// Only uploads still eligible for insertion need the history index at delivery.
    fn history(self) -> Option<usize> {
        match self {
            Self::History(index) => Some(index),
            Self::Current | Self::CopyOnly => None,
        }
    }
}

/// One upload waiting its turn.
struct Queued {
    destination: Destination,
    /// The name it is shown under in every line about it.
    name: HostText,
    /// Capture this while the row still exists, before Delete can remove it.
    title: Option<HostText>,
    /// The name proposed to the host: the file's own, or the generated one; empty lets the supervisor choose.
    filename: String,
    source: Source,
    /// [`Attachments::added`] when offered. Only failures already standing then can give way to this upload.
    supersedes: u64,
}

/// The upload in flight.
struct Running {
    destination: Destination,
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
    /// Specific to this terminal. Cleared on reconnect or a permitted text paste.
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
    /// Find the queue a previous view left running, or make an idle queue for the view alone.
    /// Replacing a placeholder terminal by a chat interrupts its uploads instead of turning paths into chips.
    pub(crate) fn for_target(
        session: &Entity<UiSession>,
        target: UploadTarget,
        kind: StreamKind,
        takes_carried: bool,
        cx: &mut App,
    ) -> Entity<Self> {
        if let Some(queue) = session.read(cx).uploads.queues.get(&target).cloned() {
            // The pane and the queue observe the same store. The pane can get here first.
            queue.update(cx, |queue, cx| queue.check_target(cx));
            if !queue.read(cx).retired && queue.read(cx).kind == kind {
                return queue;
            }
            queue.update(cx, |queue, cx| queue.hand_over(cx));
        }
        cx.new(|cx| Self::new(session, target, kind, takes_carried, cx))
    }

    /// A lone terminal takes its own carried lines. Otherwise the terminal set routes them after tab restoration.
    fn new(
        session: &Entity<UiSession>,
        target: UploadTarget,
        kind: StreamKind,
        takes_carried: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut subscriptions = vec![
            cx.on_release(|attachments, cx| attachments.hand_over(cx)),
            cx.observe_global::<delete::ConfirmedGone>(Self::check_target),
        ];
        if takes_carried {
            subscriptions.push(cx.observe_global::<Carried>(|attachments, cx| {
                if attachments.attached_view.is_some() {
                    attachments.take_carried(true, cx);
                }
            }));
        }
        let store = session::observe_current(cx, |queue: &mut Self, cx| {
            queue.check_target(cx);
            prune_carried(cx);
        });
        prune_carried(cx);
        let agent_instance = session::current_store(cx).and_then(|store| {
            let row = store
                .read(cx)
                .collections()
                .get::<SessionRow>(&target.session)?;
            row.info.agent_instance.clone()
        });
        let mut attachments = Attachments {
            owner: session.downgrade(),
            target,
            kind,
            agent_instance,
            awaiting_replacement_view: false,
            registered: false,
            attached_view: None,
            shown: false,
            transfers: session.read(cx).transfers().cloned(),
            recordings: 0,
            queue: VecDeque::new(),
            running: None,
            lines: Vec::new(),
            added: 0,
            retired: false,
            scroll: ScrollHandle::new(),
            bounds: Rc::default(),
            _subscriptions: subscriptions,
            _store: store,
        };
        if takes_carried {
            attachments.take_carried(true, cx);
        }
        attachments
    }

    /// A missing row may only mean the filter changed. Only the list knows when the helm has
    /// answered the query naming the open session (R-269TH). Read its verdict without notifying it.
    fn check_target(&mut self, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        let Some(store) = session::current_store(cx) else {
            return;
        };
        let collections = store.read(cx).collections();
        let key = &self.target.session;
        let Some(row) = collections.get::<SessionRow>(key) else {
            if self.registered
                && (session::listing_proves_gone(collections, key)
                    || delete::recorded_gone(key, cx))
            {
                self.hand_over(cx);
            }
            return;
        };
        if self.registered && retired::is(row) {
            self.leave(Undelivered::AgentEnded);
            self.hand_over(cx);
        } else if self.registered
            && let Some(id) = &self.target.tab
            && !row.info.tabs.iter().any(|tab| &tab.id == id)
        {
            self.hand_over(cx);
        } else if self.target.tab.is_none() && self.agent_instance != row.info.agent_instance {
            self.agent_instance.clone_from(&row.info.agent_instance);
            self.replace_agent(row.info.agent_kind.stream_kind(), cx);
        }
    }

    /// Keep the file transfers in order even across a change of surface. Only a kept draft
    /// can still take its files. A recording has a Send of its own, so detach it even then.
    fn replace_agent(&mut self, kind: StreamKind, cx: &mut Context<Self>) {
        let keep_draft = self.kind == StreamKind::DirectAgent && kind == StreamKind::DirectAgent;
        self.awaiting_replacement_view = true;
        self.kind = kind;
        for destination in self.destinations() {
            if !keep_draft || *destination != Destination::Current {
                *destination = Destination::CopyOnly;
            }
        }
        if let Some(id) = self.attached_view {
            self.leave(Undelivered::AgentEnded);
            self.detach_view(id, cx);
        }
    }

    /// Switch delivery to a new view. A recording sent from the old one cannot follow it (R-D30DP).
    pub(crate) fn attach_view(&mut self, id: EntityId, cx: &mut Context<Self>) {
        if self.retired || self.is_attached(id) {
            return;
        }
        if let Some(old) = self.attached_view {
            self.detach_view(old, cx);
        }
        self.attached_view = Some(id);
        self.awaiting_replacement_view = false;
    }

    /// Guard view callbacks, including a late release of the view replaced by [`Self::attach_view`].
    pub(crate) fn is_attached(&self, id: EntityId) -> bool {
        self.attached_view == Some(id)
    }

    /// Shown means mounted, visible and able to show a failure outside the unavailable card.
    pub(crate) fn set_shown(&mut self, id: EntityId, shown: bool) {
        if self.is_attached(id) {
            self.shown = shown;
        }
    }

    /// Keep uploading ordinary files. A running recording frees its slot immediately, so the next
    /// file can start without waiting for the holder to finish uploading the audio.
    pub(crate) fn detach_view(&mut self, id: EntityId, cx: &mut Context<Self>) {
        if !self.is_attached(id) {
            return;
        }
        self.attached_view = None;
        self.shown = false;
        self.release_recordings(cx);
        self.live(cx);
        self.next(cx);
    }

    /// Release the UI session's hold when the last ordinary file finishes or the target goes away.
    /// A mounted view can go on using this same queue after its files drain.
    fn unregister(&mut self, cx: &mut App) {
        if std::mem::take(&mut self.registered) {
            let _ = self
                .owner
                .update(cx, |owner, _| owner.uploads.queues.remove(&self.target));
            // A failed upload can leave no view or draft to retire the filtered
            // session's name. Let any successful Uploaded event reach its editor
            // first, and never prune a new UI session's copy after a reset.
            if self.kind == StreamKind::DirectAgent && self.target.tab.is_none() {
                let owner = self.owner.entity_id();
                let key = self.target.session.clone();
                cx.defer(move |cx| {
                    if session::current_ui_session(cx) == Some(owner) {
                        crate::drafts::prune_exit_label(&key, cx);
                    }
                });
            }
        }
    }

    /// Count every item waiting plus the one running, including files that can
    /// no longer take a slot in the current draft. For slots use [`Self::uploads_for`].
    pub(crate) fn outstanding(&self) -> usize {
        self.queue.len() + usize::from(self.running.is_some())
    }

    /// Slots still belonging to the kept draft, including while Up shows another entry.
    pub(crate) fn draft_uploads(&self) -> usize {
        self.uploads_for(None)
    }

    /// A drop on a recalled entry must fit alongside that entry's earlier offers.
    pub(crate) fn uploads_for(&self, owner: Option<usize>) -> usize {
        let destination = owner.map_or(Destination::Current, Destination::History);
        self.queue
            .iter()
            .filter(|item| item.destination == destination)
            .count()
            + usize::from(
                self.running
                    .as_ref()
                    .is_some_and(|item| item.destination == destination),
            )
    }

    /// Offer order matters when a drop displaces only the earlier uploads.
    fn destinations(&mut self) -> impl Iterator<Item = &mut Destination> {
        self.running
            .iter_mut()
            .map(|item| &mut item.destination)
            .chain(self.queue.iter_mut().map(|item| &mut item.destination))
    }

    /// A recalled draft that becomes the editor's own again takes back its pending
    /// uploads. On submission the editor's next draft receives them as usual.
    pub(crate) fn resume_uploads(&mut self, index: usize) {
        for slot in self.destinations() {
            if *slot == Destination::History(index) {
                *slot = Destination::Current;
            }
        }
    }

    /// Follow the draft when the user edits or sends a recalled choice. The first
    /// `count` unassigned uploads belong to it. A drop that ended the walk can already
    /// have added more at the tail, and those belong to the new draft.
    pub(crate) fn displace(&mut self, index: usize, count: usize) {
        for slot in self
            .destinations()
            .filter(|slot| **slot == Destination::Current)
            .take(count)
        {
            *slot = Destination::History(index);
        }
    }

    /// Images and text share a sequence in offer order, even if the upload later fails.
    /// A stale view whose UI session is gone cannot reserve a name in its replacement.
    fn paste_name(&self, extension: &str, cx: &mut App) -> Option<String> {
        self.owner
            .update(cx, |owner, _| {
                let number = owner.uploads.pasted.entry(self.target.clone()).or_default();
                *number += 1;
                format!("{GENERATED_NAME_PREFIX}{number}.{extension}")
            })
            .ok()
    }

    /// Queue a recording, paste or drop behind earlier uploads. The new offer replaces earlier failures only once one
    /// of its items is uploaded ([`Self::supersede`]). A shown path stays until dismissed (R-FSQB0). A path that
    /// isn't valid UTF-8 is refused here, by name, and the other items go on (R-039HR). A directory is found later
    /// ([`Self::next`]).
    ///
    /// Take generated names now so they follow the order offered.
    pub(crate) fn attach(&mut self, offered: Vec<Offered>, cx: &mut Context<Self>) {
        if self.retired || recordings::quitting(cx) {
            return;
        }
        let supersedes = self.added;
        let title = session::title(&self.target.session, cx);
        for offered in offered {
            let queued = match offered {
                Offered::File(path) => {
                    // The whole path, not just its name: a folder can carry the bad bytes too.
                    let Some(text) = path.to_str() else {
                        let shown = HostText::from_host(path.to_string_lossy().into_owned());
                        self.report_failure(
                            HostSentence::new(line_id())
                                .host(&shown)
                                .text(" can't be attached")
                                .when_some(self.notice_title(title.as_ref()), |line, title| {
                                    line.text(" to ").host(title)
                                })
                                .text(NOT_UTF8_TEXT),
                            supersedes,
                            cx,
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
                        destination: Destination::Current,
                        name: HostText::from_host(shown),
                        title: title.clone(),
                        filename,
                        source: Source::File(path),
                        supersedes,
                    }
                }
                Offered::Image(image) => {
                    let Some(filename) =
                        self.paste_name(&image_extension_for(image.format.mime_type()), cx)
                    else {
                        return;
                    };
                    Queued {
                        destination: Destination::Current,
                        name: HostText::from_host(filename.clone()),
                        title: title.clone(),
                        filename,
                        source: Source::Bytes(image.bytes),
                        supersedes,
                    }
                }
                Offered::Text(text) => {
                    let Some(filename) = self.paste_name("txt", cx) else {
                        return;
                    };
                    Queued {
                        destination: Destination::Current,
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
                        &self.target.session,
                        title.as_ref().map(HostText::raw),
                        cx,
                    ) else {
                        continue;
                    };
                    self.recordings += 1;
                    let filename = format!("voice-{}.wav", self.recordings);
                    Queued {
                        destination: Destination::Current,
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
            if !self.registered && queued.source.recording().is_none() {
                let queue = cx.entity();
                let _ = self.owner.update(cx, |owner, _| {
                    owner.uploads.queues.insert(self.target.clone(), queue);
                    self.registered = true;
                });
            }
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
        self.replace_refusal(why.refusal(), cx);
    }

    /// The terminal can still take input. Let the user choose whether to upload the text instead.
    pub(super) fn refuse_large_paste(&mut self, cx: &mut Context<Self>) {
        self.replace_refusal(
            "Nothing pasted. The limit is 8 MiB. Try Paste via file upload.",
            cx,
        );
    }

    /// Keep landed paths visible when a later paste fails before sending anything.
    fn replace_refusal(&mut self, message: &'static str, cx: &mut Context<Self>) {
        self.lines
            .retain(|line| !matches!(line.kind, LineKind::Refusal));
        self.add(
            HostSentence::new(line_id()).text(message),
            LineKind::Refusal,
        );
        cx.notify();
    }

    /// A live terminal or a permitted text paste retires a stale refusal. Every other line stays.
    pub(crate) fn live(&mut self, cx: &mut Context<Self>) {
        let before = self.lines.len();
        self.lines
            .retain(|line| !matches!(line.kind, LineKind::Refusal));
        if self.lines.len() != before {
            cx.notify();
        }
    }

    /// Start the next waiting upload. If the last ordinary file finished, give up the session's hold
    /// even if a recording is next. With no view left either, keep the strip's lines in [`Carried`].
    fn next(&mut self, cx: &mut Context<Self>) {
        if self.retired || recordings::quitting(cx) {
            return;
        }
        if self.files().next().is_none() {
            self.unregister(cx);
            if self.attached_view.is_none() {
                self.carry(Vec::new(), cx);
            }
        }
        if self.running.is_some() {
            return;
        }
        let Some(queued) = self.queue.pop_front() else {
            return;
        };
        let (session, transfers) = (self.target.session.clone(), self.transfers.clone());
        let Queued {
            destination,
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
                    destination,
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
                        // Quit can overtake even the local directory check. No new request after it (R-W5BYY).
                        if cx.update(|cx| recordings::quitting(cx)) {
                            return;
                        }
                        let upload = transfers.upload(&session, path, &filename);
                        let _ = attachments.update(cx, |attachments, _| attachments.sent());
                        ended(upload.await)
                    }
                }
                // Handled above. The holder runs these.
                (Source::Recording(_), Some(_)) => return,
                (Source::Bytes(bytes), Some(transfers)) => {
                    if cx.update(|cx| recordings::quitting(cx)) {
                        return;
                    }
                    let upload = transfers.upload_bytes(&session, bytes, &filename);
                    let _ = attachments.update(cx, |attachments, _| attachments.sent());
                    ended(upload.await)
                }
            };
            let _ = attachments.update(cx, |attachments, cx| {
                attachments.finished(supersedes, outcome, cx)
            });
        });
        self.running = Some(Running {
            destination,
            name,
            title,
            sent: false,
            work: Work::File { _task: task },
        });
    }

    /// The holder's upload of the running recording ended, with the host path if it succeeded. A failure shows on the
    /// recording's bar, so the strip says nothing. As in [`Self::finished`], the owner's subscriber must run before
    /// anything else can see the smaller count.
    pub(crate) fn recording_ended(
        &mut self,
        id: RecordingId,
        landed: Option<String>,
        cx: &mut Context<Self>,
    ) {
        // Detaching releases this slot while the holder keeps uploading. Its late answer must never
        // take the next file (dropping its task) or deliver another view's recording.
        let Some(Running {
            destination,
            name,
            work: Work::Recording { prompt, supersedes },
            ..
        }) = self.running.take_if(|running| {
            matches!(&running.work, Work::Recording { prompt, .. } if prompt.recording == id)
        })
        else {
            return;
        };
        if let Some(path) = landed
            && self.attached_view.is_some()
        {
            self.supersede(supersedes);
            cx.emit(Uploaded {
                history: destination.history(),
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
    fn finished(&mut self, supersedes: u64, outcome: Outcome, cx: &mut Context<Self>) {
        let Some(running) = self.running.take() else {
            return;
        };
        if recordings::quitting(cx) {
            return;
        }
        let name = running.name;
        let title = self.notice_title(running.title.as_ref());
        let failure = match outcome {
            Outcome::Uploaded(path) => {
                self.supersede(supersedes);
                let uploaded = Uploaded {
                    history: running.destination.history(),
                    name,
                    path,
                    voice: None,
                };
                if running.destination == Destination::CopyOnly {
                    self.not_typed(
                        &uploaded,
                        " — path not inserted because the agent changed",
                        cx,
                    );
                    None
                } else {
                    self.deliver(uploaded, title, cx)
                }
            }
            Outcome::Directory => Some(
                HostSentence::new(line_id())
                    .host(&name)
                    .text(DIRECTORY_TEXT)
                    .when_some(title, |line, title| line.text(" to ").host(title)),
            ),
            Outcome::Failed(error) => Some(failure_line(&name, title, self.kind, &error)),
        };
        if let Some(reason) = failure {
            self.report_failure(reason, supersedes, cx);
        }
        cx.notify();
        self.next(cx);
    }

    /// Only a window notice needs to name the destination. Use the title captured at the offer, since the
    /// session may have been renamed or left the list before the failure (R-V5WP6).
    fn notice_title<'a>(&self, title: Option<&'a HostText>) -> Option<&'a HostText> {
        title.filter(|title| !self.shown && !title.raw().is_empty())
    }

    /// Report a failure once, wherever the user can see it (R-EDBS2). Even a refusal before
    /// queueing can be late, since the clipboard read may outlast a tab switch.
    fn report_failure(&mut self, reason: HostSentence, supersedes: u64, cx: &mut App) {
        if self.shown {
            self.push(reason, supersedes);
        } else {
            notices::post(Notice::UploadFailed(Rc::new(FailedUpload::new(reason))), cx);
        }
    }

    /// A chat view can be showing the receiving draft under Up. Let it update both
    /// the history and the editor. With no view, only the stored copy needs the chip.
    /// Admission reserved the chip's slot, but if the draft is full anyway, report
    /// the path and what went wrong (R-EDBS2).
    fn deliver(
        &mut self,
        uploaded: Uploaded,
        title: Option<&HostText>,
        cx: &mut Context<Self>,
    ) -> Option<HostSentence> {
        if self.attached_view.is_some() {
            cx.emit(uploaded);
        } else {
            match self.kind {
                StreamKind::Grid => self.not_typed(&uploaded, LANDED_WHILE_AWAY, cx),
                StreamKind::DirectAgent => {
                    if crate::drafts::append_attachment(&self.target.session, &uploaded, None, cx)
                        .is_none()
                    {
                        return Some(
                            HostSentence::new(line_id())
                                .host(&uploaded.name)
                                .text(LANDED_AT)
                                .mono(&HostText::from_host(uploaded.path.as_str()))
                                .text(" — the draft")
                                .when_some(title, |line, title| line.text(" in ").host(title))
                                .text(" has no room for another attachment"),
                        );
                    }
                }
            }
        }
        None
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

    /// Leave the holder to finish recordings without this view. Reset has already taken back queued
    /// recordings and Quit leaves them for next launch. Neither starts an unattended request.
    fn release_recordings(&mut self, cx: &mut App) {
        self.queue.retain_mut(|waiting| {
            match &waiting.source {
                Source::Recording(prompt) => {
                    // A reset has already taken this Send back (`recordings::cut_uploads`).
                    if recordings::uploading(prompt.recording, cx) {
                        recordings::upload_unattended(
                            prompt.recording,
                            std::mem::take(&mut waiting.filename),
                            self.transfers.clone(),
                            prompt.left,
                            cx,
                        );
                    }
                    false
                }
                Source::File(_) | Source::Bytes(_) => true,
            }
        });
        if let Some(Running {
            work: Work::Recording { prompt, .. },
            ..
        }) = &self.running
        {
            recordings::leave(prompt.recording, prompt.left, cx);
            self.running = None;
        }
    }

    /// Losing the target or resetting the UI session ends its queue once, including any running request.
    /// A switch calls [`Self::detach_view`] instead. On Quit neither the strip nor a notice should report
    /// the interruptions (R-W5BYY).
    pub(crate) fn hand_over(&mut self, cx: &mut App) {
        if std::mem::replace(&mut self.retired, true) {
            return;
        }
        self.attached_view = None;
        self.shown = false;
        self.unregister(cx);
        self.release_recordings(cx);
        if recordings::quitting(cx) {
            self.running = None;
            self.queue.clear();
            return;
        }
        let interrupted: Vec<_> = self
            .running
            .take()
            .map(|running| Interrupted {
                kind: self.kind,
                name: running.name,
                title: running.title,
                sent: running.sent,
            })
            .into_iter()
            .chain(self.queue.drain(..).map(|queued| Interrupted {
                kind: self.kind,
                name: queued.name,
                title: queued.title,
                sent: false,
            }))
            .collect();
        self.carry(interrupted, cx);
    }

    /// Keep failures and paths for the next strip, alongside interruptions still owed a first report.
    /// A refusal described only the view that has just gone.
    fn carry(&mut self, interrupted: Vec<Interrupted>, cx: &mut App) {
        let lines: Vec<Line> = self
            .lines
            .drain(..)
            .filter(|line| !matches!(line.kind, LineKind::Refusal))
            .collect();
        if !lines.is_empty() || !interrupted.is_empty() {
            let carried = cx.default_global::<Carried>();
            let entry = carried.0.entry(self.target.session.clone()).or_default();
            entry.lines.extend(lines);
            entry.interrupted.extend(interrupted);
        }
    }

    /// Take this terminal's session's old strip lines. Only a visible terminal of the current selection can
    /// report an interruption for the first time. Read first because updating the global notifies its observers.
    pub(super) fn take_carried(&mut self, shown: bool, cx: &mut Context<Self>) {
        let can_report =
            shown && local_state::selected(cx).as_deref() == Some(self.target.session.as_str());
        let waiting = cx
            .try_global::<Carried>()
            .and_then(|carried| carried.0.get(&self.target.session))
            .is_some_and(|entry| {
                !entry.lines.is_empty() || (can_report && !entry.interrupted.is_empty())
            });
        if self.retired || !waiting {
            return;
        }
        let carried = cx.default_global::<Carried>();
        let Some(entry) = carried.0.get_mut(&self.target.session) else {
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
            carried.0.remove(&self.target.session);
        }
        // Renumber in the receiving queue. Its outstanding offers predate these lines.
        for line in lines {
            self.add(line.sentence, line.kind);
        }
        for upload in interrupted {
            self.add(
                interrupted_line(&upload.name, upload.sent, upload.kind),
                LineKind::Failure,
            );
        }
        cx.notify();
    }

    /// Exactly the uploads the UI session keeps alive. Recordings have their own holder and status bar.
    fn files(&self) -> impl Iterator<Item = &HostText> {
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
        running.chain(waiting)
    }

    /// What the strip's first line says: the upload running, by name, or how many are running and waiting.
    fn busy(&self) -> Option<HostSentence> {
        let mut files = self.files();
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
    pub(crate) fn strip_over(
        &self,
        owner: Option<WeakEntity<Self>>,
        presses: &MessagePresses,
    ) -> Option<Strip> {
        self.strip(Place::Overlay, owner, presses)
    }

    /// The strip as a row in the owner's layout ([`Place::Row`]), at most `max_height` tall, for a direct agent's
    /// surface, which places it below its transcript rather than over it. Otherwise as [`Self::strip_over`].
    pub(crate) fn strip_in_flow(
        &self,
        max_height: Pixels,
        owner: Option<WeakEntity<Self>>,
        presses: &MessagePresses,
    ) -> Option<Strip> {
        self.strip(Place::Row { max_height }, owner, presses)
    }

    /// Snapshot the messages together with the actions for this frame. The scroll position and hit area belong to
    /// the terminal or chat and must survive a redraw.
    fn strip(
        &self,
        place: Place,
        owner: Option<WeakEntity<Self>>,
        presses: &MessagePresses,
    ) -> Option<Strip> {
        self.has_strip().then(|| Strip {
            busy: self.busy(),
            lines: self.lines.clone(),
            scroll: self.scroll.clone(),
            bounds: self.bounds.clone(),
            place,
            owner,
            presses: presses.clone(),
        })
    }

    /// Whether there is anything to say, so that the owner draws a strip. A recording that uploads isn't: its own bar
    /// reports it, and a strip for it would be an empty box over the terminal.
    fn has_strip(&self) -> bool {
        self.files().next().is_some() || !self.lines.is_empty()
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
        self.has_strip() && self.bounds.get().contains(&position)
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

/// The host may have kept the file even when nothing reached the draft or terminal. Say both, keeping the
/// helm's reason escaped and naming the destination when this is a notice (R-632BV, R-V5WP6).
fn failure_line(
    name: &HostText,
    title: Option<&HostText>,
    kind: StreamKind,
    error: &TransferError,
) -> HostSentence {
    let publication = match error.upload_outcome() {
        UploadOutcome::NotPublished => NOT_ATTACHED_TEXT,
        UploadOutcome::Unknown => UNKNOWN_TEXT,
    };
    HostSentence::new(line_id())
        .text("Attaching ")
        .host(name)
        .when_some(title, |line, title| line.text(" to ").host(title))
        .text(" failed: ")
        .host(&HostText::from_host(failure_reason(error)))
        .text(publication)
        .text(missed_input(kind))
}

/// A sent file can reach the host without reaching the draft or terminal. Say which edit never happened.
fn missed_input(kind: StreamKind) -> &'static str {
    match kind {
        StreamKind::Grid => ", and no path was inserted",
        StreamKind::DirectAgent => ", and nothing was added to the draft",
    }
}

/// Only a request sent before teardown can have left a file on the host. A queued one never got there.
fn interrupted_line(name: &HostText, sent: bool, kind: StreamKind) -> HostSentence {
    let line = HostSentence::new(line_id()).text("Attaching ").host(name);
    if sent {
        line.text(INTERRUPTED_UNKNOWN_TEXT).text(missed_input(kind))
    } else {
        line.text(INTERRUPTED_UNSENT_TEXT)
    }
}

/// An upload's answer as an [`Outcome`].
fn ended(answer: Result<String, TransferError>) -> Outcome {
    match answer {
        Ok(path) => Outcome::Uploaded(path),
        Err(error) => Outcome::Failed(error),
    }
}

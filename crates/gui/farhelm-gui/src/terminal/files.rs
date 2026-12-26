//! Hovering a printed file path checks it on the session's host. Only a downloadable file gets a disclosure and a
//! click action (R-F53V8); a readable regular file over the download limit gets the same disclosure with the limit in
//! place of the action hints, and no click action. The grid model only recognizes web destinations in OSC 8 links, so
//! a program's `file://` hyperlink never reaches this module.
//!
//! The grid model recognizes the links ([`farhelm_grid_model::TerminalLink::file_path`]); a link grants nothing. Only
//! the host can say what a path names, so each hover asks it afresh (a stat through the helm client's
//! [`Transfers`]). A successful check discloses the host, the full resolved path and the size.
//!
//! Two questions about a hover's answer are kept apart on purpose. [`FileLinks::disclosure_stat`] says whether the
//! user gets to see the file's details, which a file over the limit does: without them the path looks broken, when
//! the host has in fact found the file and only refuses to send it. [`FileLinks::ready_for`] says whether anything may
//! act on the path (underline, pointing hand, click), which only a downloadable file may. Every gate that leads to a
//! transfer asks the second; asking the first there would turn a file the host refuses into a click that looks live
//! and does nothing. Missing, unreadable, folder and other non-regular paths answer neither, so a hover over ordinary
//! prose that happens to look like a path stays silent.
//!
//! - One hover, one check. A hover is the link as the grid model finds it under the pointer: its file (the path as
//!   printed) and its cells. A redraw that finds the same link again is the same hover and keeps its check; a changed
//!   link (other text over the same cells, a path that grew, other cells) is a new hover and checks again. Leaving
//!   drops the check, and dropping its future abandons the request on the helm. When the host has no file at a path
//!   the grid joined over a program's line break, the view takes the row's own path as the link there, which is a new
//!   hover with its own check (R-1TGWM, [`FileLinks::missing`]).
//! - Only a check that found a downloadable file admits a click, and only for the link it checked: the owner finds the
//!   link again from the live text at the release, and a click counts only when that link's cells and file are still
//!   the checked one's ([`FileLinks::ready_for`]). The press must come after the answer's display reached the screen
//!   (R-M5XPE). A click that starts before that stays silent unless the display was clipped or covered (R-FAJVX), and
//!   one while a check is pending or unsuccessful always does.
//! - The display is the safeguard. Even after it closes, the owner can explain a refusal using the reason the
//!   click couldn't proceed (R-FAJVX).
//! - A printed path gets an underline and a pointing hand only once its check found a downloadable file. A file over
//!   the limit gets its disclosure without either, and a click on it, however modified and whether its disclosure is
//!   shown, clipped, covered or held back, does nothing and explains nothing: there is nothing it could have done.
//! - A staged run's host (agent builds with a pins file only) is never asked: the check is answered at once from the
//!   pins file ([`crate::agent_startup::staged_file_stat`]), and a click on such an answer saves nothing, since the
//!   file it names exists on no host.
//!
//! The terminal's owner ([`super::attached`]) draws the display through the same non-focusing popover and anchor as a
//! web link's destination display, so it opens by the pointer, closes on a press, comes back after it and is judged
//! fully visible exactly as that one is. The popover holds a snapshot of the disclosed check and a fresh paint witness.
//!
//! An admitted click saves the file into Downloads, and opens the save on the platform's modifier-click
//! ([`download`]); with Shift added to that modifier it copies the file's contents into the clipboard instead
//! ([`copy`]). A save that ends or a copy that fails out of view or under the unavailable card reports in a
//! notice, as does a copy cut off when its terminal goes away (R-9XT34, R-NY7J3).
//!
//! Checks go through the UI session's transfers (`UiSession::transfers`), which the terminal hands over as it is made;
//! tests serve fake ones through the connection, the same path (`Connection::serve_transfers`).
//!
//! A directly integrated agent's transcript has no grid, but its printed paths get this same check, disclosure and
//! click ([`crate::direct_agent`]). What this module needs of a link is only its file and where it sits, so a hover is
//! keyed by a [`LinkRange`]: the grid's link for a terminal, or a stretch of a transcript row for the direct surface.
//! Everything past that (the check, the staged answer, the click's refusals, the download and the copy, the status
//! line) is one code path for both surfaces.

mod copy;
mod download;
pub(crate) use download::ClickAction;
pub(crate) use download::StatusShown;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::ops::Range;

use farhelm_grid_model::TerminalLink;
use farhelm_helm_client::{FileStat, TransferError, Transfers};
use farhelm_input_mapping::Platform;
use farhelm_proto::{DownloadFileInfo, DownloadFileStatus};
use gpui::{
    AnyElement, App, Context, FontWeight, InteractiveElement, IntoElement, Modifiers,
    ParentElement, Render, SharedString, StatefulInteractiveElement as _, Styled, Task, Window,
    div, px,
};

use super::disclosure::{self, Drawn, Hidden};
use crate::assets::TERMINAL_FONT;
use crate::components::Role;
use crate::host_text::{HostSentence, HostText};
use crate::local_state;
use crate::operations::OpKey;
use crate::theme::{self, Palette, Token};

#[cfg(test)]
const FILE_REFUSAL: &str = Hidden::NotVisible
    .file_words(ClickAction::Download)
    .expect("a clipped file display explains itself");

/// The display's element id, which tests and the bridge find it by.
const PANEL_ID: &str = "terminal-file-disclosure";

/// The file checks, saves and copies of one terminal. The owner cancels its copy on release. Its saves go
/// on: the operation store holds them, and each reports in a notice when there is no terminal left to report in
/// ([`download`]).
pub(crate) struct FileLinks {
    /// The session's served id, which the helm resolves a path against (its working directory and home).
    session: String,
    /// The UI session's transfers. A session with no helm client can only answer with a staged stat.
    transfers: Option<Transfers>,
    hover: Option<Hover>,
    /// What the status line at the top of the terminal says about the latest download or copy ([`download`],
    /// [`copy`]).
    status: Option<download::Status>,
    /// The saves in flight, by their keys in the operation store, which holds the saves themselves. Only the status
    /// line needs them, to go back to "Downloading…" while one still runs. Each goes when its save ends.
    downloads: HashSet<OpKey>,
    /// Whether the owner exists and draws its status line: it is the surface its session's pane draws, rather than
    /// behind another tab or parked, and isn't dimmed under the unavailable card's veil (R-WHJ9X). Asked when a save
    /// ends or a copy fails ([`FileLinks::shown`]). A deferred hover update can still hold these links after the
    /// owner has gone.
    on_screen: OnScreen,
    /// The read and the information its owner needs to report a cancellation. A new copy here drops the previous
    /// read silently. Copies elsewhere supersede it through the clipboard count (R-1JGRX).
    copying: Option<copy::Copying>,
}

/// How a [`FileLinks`]' owner says whether it is on screen. It should hold its owner weakly.
type OnScreen = Box<dyn Fn(&App) -> bool>;

/// Where a hovered file path sits on the surface that drew it, and its file: what a hover is keyed by and what a click
/// must still find (see the module docs on why there are two kinds).
///
/// Equality is the hover's identity, as before the split: a redraw that finds an equal link keeps the check, anything
/// else starts a new one. The looser identity a click uses is [`LinkRange::same_place`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LinkRange {
    /// A terminal's printed path, as the grid model found it ([`LinkKind::Path`](farhelm_grid_model::LinkKind::Path)).
    /// A web link is a `Grid` too, but never has a file, so it never gets a check.
    Grid(TerminalLink),
    /// A path in a directly integrated agent's transcript: transcript row `row`, the byte range `range` of that row's
    /// shown text (`HostSentence::shown_text`), and `path` the host's own text there. The owner drops a hover whose row
    /// no longer holds the same link at that place when it draws, so equal rows, ranges and paths are the same printed
    /// path.
    Span {
        row: usize,
        range: Range<usize>,
        path: String,
    },
}

impl LinkRange {
    /// The path the host is asked about, as printed; `None` for a link that names no file (a web link on the grid).
    pub(crate) fn file_path(&self) -> Option<String> {
        match self {
            LinkRange::Grid(link) => link.file_path(),
            LinkRange::Span { path, .. } => Some(path.clone()),
        }
    }

    /// The grid's link, for the terminal's own comparisons; `None` for a transcript stretch.
    pub(crate) fn grid(&self) -> Option<&TerminalLink> {
        match self {
            LinkRange::Grid(link) => Some(link),
            LinkRange::Span { .. } => None,
        }
    }

    /// Whether both sit in the same place: for the grid the same cell boundaries
    /// ([`TerminalLink::same_range`]), for a transcript the same row and range. Looser than `==`, which also compares a
    /// grid link's evidence; the file is compared separately ([`FileLinks::checked`]).
    fn same_place(&self, other: &LinkRange) -> bool {
        match (self, other) {
            (LinkRange::Grid(a), LinkRange::Grid(b)) => a.same_range(b),
            (
                LinkRange::Span { row, range, .. },
                LinkRange::Span {
                    row: other_row,
                    range: other_range,
                    ..
                },
            ) => row == other_row && range == other_range,
            (LinkRange::Grid(_), LinkRange::Span { .. })
            | (LinkRange::Span { .. }, LinkRange::Grid(_)) => false,
        }
    }
}

/// One hover over a file link, with its check.
struct Hover {
    /// The link as the owner found it when the hover started: what a click must still find.
    link: LinkRange,
    /// Whose modifier opens the save on a click. The disclosure's hint takes the owner's platform when it opens.
    platform: Platform,
    check: Check,
    /// Whether `check` came from a staged run's pins file rather than the host (agent builds only): the file it names
    /// exists on no host, so a click on it downloads nothing.
    staged: bool,
    /// The stat in flight. Dropping it, with the hover, abandons the request.
    _stat: Option<Task<()>>,
}

/// How far a hover's check got.
enum Check {
    Checking,
    /// A downloadable file: disclosed, and a click on it acts.
    Ready(FileStat),
    /// A readable regular file the host refuses to send because it is over the download limit (R-XRKHP). Disclosed, so
    /// the user learns why the path does nothing, but never acted on.
    TooLarge(FileStat),
    /// The host has no file it can read at the path. As silent as [`Check::NotActionable`], but the owner of a terminal
    /// asks for it ([`FileLinks::missing`]): a path joined over a program's line break may be two complete ones.
    Missing,
    /// Retain a settled negative result for this hover. Redraws must not keep asking about the same path.
    NotActionable,
}

impl Check {
    /// Only an answer that names a real file the host could read carries file details into the UI: a downloadable one,
    /// or one over the limit. The other refusals stay silent, since a path-shaped word in prose that names nothing on
    /// the host would otherwise pop up a card on every hover.
    fn from_stat(stat: FileStat) -> Self {
        match stat.info.status {
            DownloadFileStatus::Ready => Self::Ready(stat),
            DownloadFileStatus::TooLarge => Self::TooLarge(stat),
            // "Can't be read" counts as missing because that is what the host answers below a file: with `/x/a.txt`
            // listed above `/y/b.txt`, the joined `/x/a.txt/y/b.txt` fails with "not a directory", which its
            // `io_status` reports as `NotReadable` (R-R73TB). Telling the two apart on the host would leave the fault
            // on every host with an older supervisor.
            DownloadFileStatus::NotFound | DownloadFileStatus::NotReadable => Self::Missing,
            DownloadFileStatus::Folder | DownloadFileStatus::NotRegular => Self::NotActionable,
        }
    }

    /// Whether the owner must draw again for this answer: to show its disclosure, or to look for another path under the
    /// pointer ([`FileLinks::missing`]).
    fn redraws_owner(&self) -> bool {
        match self {
            Check::Ready(_) | Check::TooLarge(_) | Check::Missing => true,
            Check::Checking | Check::NotActionable => false,
        }
    }
}

impl FileLinks {
    /// Start at the admitted click in tests of the session pane's lifetime. The pointer tests cover admission.
    #[cfg(test)]
    pub(crate) fn start_test_copy(&mut self, cx: &mut Context<Self>) {
        self.copy("/work/notes.txt".into(), Some(4), Platform::Mac, cx);
    }

    /// The file links of a terminal of session `session`, checking through `transfers`. `on_screen` says whether the
    /// terminal is there, drawn in its session's pane and not dimmed, and answers no once it is gone.
    pub(crate) fn new(
        session: String,
        transfers: Option<Transfers>,
        on_screen: impl Fn(&App) -> bool + 'static,
    ) -> Self {
        FileLinks {
            session,
            transfers,
            hover: None,
            status: None,
            downloads: HashSet::new(),
            on_screen: Box::new(on_screen),
            copying: None,
        }
    }

    /// Whether the user can see the status line of the terminal these links belong to: its session is selected, it is
    /// the tab that session shows, and no card has it dimmed. What is on the line already when a card goes up is
    /// [`FileLinks::dimmed`]'s.
    fn shown(&self, cx: &App) -> bool {
        local_state::selected(cx).as_deref() == Some(self.session.as_str()) && (self.on_screen)(cx)
    }

    /// The link whose check belongs to the current hover, including a pending or settled negative check.
    pub(crate) fn tracking(&self) -> Option<&LinkRange> {
        self.hover.as_ref().map(|hover| &hover.link)
    }

    /// Follow the hovered file independently of its popover. Leaving the link drops its task and abandons the request.
    pub(crate) fn follow(
        &mut self,
        hovered: Option<LinkRange>,
        platform: Platform,
        cx: &mut Context<Self>,
    ) {
        if self.tracking() == hovered.as_ref() {
            return;
        }
        self.hover = None;
        let Some((path, link)) = hovered.and_then(|link| Some((link.file_path()?, link))) else {
            return;
        };
        // A staged run's host is never asked: its answer comes from the pins file (`agent_startup`, "Staged host
        // values"), at once, as if the host had answered.
        let staged = crate::agent_startup::staged_file_stat(&self.session, &path, cx);
        let was_staged = staged.is_some();
        let (check, stat) = match (&self.transfers, staged) {
            (_, Some(stat)) => (Check::from_stat(stat), None),
            (Some(transfers), None) => {
                let stat = transfers.stat(&self.session, &path);
                let task = cx.spawn(async move |files, cx| {
                    let answer = stat.await;
                    let _ = files.update(cx, |files, cx| files.answered(answer, cx));
                });
                (Check::Checking, Some(task))
            }
            (None, None) => (Check::NotActionable, None),
        };
        let redraws = check.redraws_owner();
        self.hover = Some(Hover {
            link,
            platform,
            check,
            staged: was_staged,
            _stat: stat,
        });
        if redraws {
            cx.notify();
        }
    }

    /// The host answered the current hover's check. A replaced hover's answer never gets here: dropping its task
    /// cancelled it.
    fn answered(&mut self, answer: Result<FileStat, TransferError>, cx: &mut Context<Self>) {
        let Some(hover) = &mut self.hover else {
            return;
        };
        hover.check = answer.map_or(Check::NotActionable, Check::from_stat);
        if hover.check.redraws_owner() {
            cx.notify();
        }
    }

    /// Whether a click on `link` may transfer a file: the current hover's check found a ready file, and `link`, as the
    /// owner found it from the live text, is still the link that hover checked. Still the same means the same cells and
    /// the same file. A printed path's file is its text, so a partial redraw that changed the text over the same cells
    /// withdraws the click: the user has not seen the new file checked.
    ///
    /// This is the only gate for acting on a path: the underline, the pointing hand and a click. A file over the
    /// download limit is disclosed ([`FileLinks::disclosure_stat`]) but never ready.
    pub(crate) fn ready_for(&self, link: &LinkRange) -> bool {
        matches!(self.checked(link), Some(Check::Ready(_)))
    }

    /// The answer a new disclosure for these cells and path snapshots when it opens: a downloadable file, or one over
    /// the download limit. Disclosure only; whether anything may act on the path is [`FileLinks::ready_for`]'s.
    pub(crate) fn disclosure_stat(&self, link: &LinkRange) -> Option<&FileStat> {
        match self.checked(link)? {
            Check::Ready(stat) | Check::TooLarge(stat) => Some(stat),
            Check::Checking | Check::Missing | Check::NotActionable => None,
        }
    }

    /// Whether the host answered that it has no file it can read at this link's path. A check that failed to get an
    /// answer says nothing about the file, so it is not missing.
    pub(crate) fn missing(&self, link: &LinkRange) -> bool {
        matches!(self.checked(link), Some(Check::Missing))
    }

    /// The current hover's check, if `link` is still the link it checked: the same place and the same file.
    fn checked(&self, link: &LinkRange) -> Option<&Check> {
        let hover = self.hover.as_ref()?;
        (link.same_place(&hover.link) && link.file_path() == hover.link.file_path())
            .then_some(&hover.check)
    }

    /// A click on the same checked link saves the disclosed file, with its opening modifier also opens the save
    /// ([`download`]), and with Shift added copies its contents into the clipboard instead ([`copy`]); see
    /// [`ClickAction`]. The owner calls this only when the press and release refer to the same painted disclosure and
    /// the press was about it ([`disclosure::file_press_counts`]).
    /// At release an observed cover still refuses the click, though a hidden panel is normal after a press closes it.
    /// A refusal comes back as its reason, which the owner words for what the click asked for ([`Hidden::file_words`])
    /// and may have to give again for another click. If the host check no longer applies to these cells and path, or
    /// found no downloadable file (a file over the limit included), the click stays silent: no transfer and no refusal,
    /// since a refusal's advice to hover again could not lead anywhere.
    pub(crate) fn clicked(
        &mut self,
        link: &LinkRange,
        pressed: Result<(), Hidden>,
        released: Result<(), Hidden>,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) -> Option<Hidden> {
        if !self.ready_for(link) {
            return None;
        }
        let hover = self.hover.as_ref()?;
        let platform = hover.platform;
        let action = ClickAction::of(modifiers, platform);
        // A staged answer names a file on no host, so its click transfers nothing.
        let file = match &hover.check {
            Check::Ready(stat) if !hover.staged => Some((
                stat.info.path.clone(),
                stat.info.size,
                stat.can_open == Some(true),
            )),
            _ => None,
        };
        let refusal = match (pressed, released) {
            // The mouse-down frame remains authoritative even if pressing dismissed the cover.
            (Err(Hidden::Covered), _) | (Ok(()), Err(Hidden::Covered)) => Hidden::Covered,
            // A second click can find the panel's layer already closed while the panel is still whole in the last
            // frame, shown or not. Nothing about the panel needs explaining then.
            (Err(Hidden::Unpresented), _)
            | (Err(Hidden::NotVisible | Hidden::Absent), Ok(()) | Err(Hidden::Unpresented)) => {
                return None;
            }
            (Err(hidden), Err(_)) => hidden,
            (Ok(()), _) => {
                if let Some((path, size, can_open)) = file {
                    match action {
                        ClickAction::Copy => self.copy(path, size, platform, cx),
                        ClickAction::Download | ClickAction::Open => {
                            self.download(path, can_open, action == ClickAction::Open, cx);
                        }
                    }
                }
                return None;
            }
        };
        self.clear_status(cx);
        Some(refusal)
    }
}

/// The status line's reason for a failed download or copy. Use the helm's words when it sent a refusal message, and
/// `refused` (the operation's own "… refused") when it sent a refusal without any.
fn failure(error: &TransferError, refused: &str) -> HostText {
    match error {
        TransferError::Refused { message, .. } if !message.is_empty() => {
            HostText::from_host(message.as_str())
        }
        TransferError::Refused { .. } => HostText::from_host(refused),
        other => HostText::from_host(other.to_string()),
    }
}

// ---- What the display shows ------------------------------------------------------------------------------------------

/// The display's left stripe, and the size's color, by what the check found (the old `sizeTier` and its `data-tier`
/// styles in app.css). The thresholds use decimal bytes, like the host's download limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SizeTier {
    /// The host reported a downloadable file without a size.
    Neutral,
    /// Under 1 MB: green stripe and size.
    Small,
    /// 1 MB up to 10 MB: blue stripe, neutral size.
    Medium,
    /// 10 MB up to the 100 MB limit, which itself is allowed: amber stripe and size.
    Large,
    /// Over the 100 MB limit, so the host will not send it: red stripe and size.
    TooLarge,
}

impl SizeTier {
    /// The tier of a disclosed answer. Past the limit the tier comes from the host's own verdict rather than from the
    /// size: the host measured the file against the limit when it refused it, and a second copy of the threshold here
    /// could only disagree with that verdict, painting a refused file amber or a sendable one red.
    fn of(info: &DownloadFileInfo) -> SizeTier {
        match info.status {
            DownloadFileStatus::TooLarge => SizeTier::TooLarge,
            // The other refusals are never disclosed (`Check::from_stat`), so only a ready file reaches the sizes.
            DownloadFileStatus::Ready
            | DownloadFileStatus::NotFound
            | DownloadFileStatus::Folder
            | DownloadFileStatus::NotReadable
            | DownloadFileStatus::NotRegular => match info.size {
                None => SizeTier::Neutral,
                Some(size) if size < 1_000_000 => SizeTier::Small,
                Some(size) if size < 10_000_000 => SizeTier::Medium,
                Some(_) => SizeTier::Large,
            },
        }
    }

    /// The stripe's color: `--fg-2`, `--ok`, `--info` and `--warn`, as the old tiers set
    /// `border-left-color`, and the theme's danger color for a file over the limit.
    fn stripe(self, palette: &Palette) -> Token {
        match self {
            SizeTier::Neutral => palette.fg_2,
            SizeTier::Small => palette.ok,
            SizeTier::Medium => palette.info,
            SizeTier::Large => palette.warn,
            SizeTier::TooLarge => palette.danger,
        }
    }

    /// The size's color: green, amber and red for their tiers, and the display's own text
    /// color otherwise, as the old `.terminal-file-size` inherited it.
    fn words(self, palette: &Palette) -> Token {
        match self {
            SizeTier::Small => palette.ok,
            SizeTier::Large => palette.warn,
            SizeTier::TooLarge => palette.danger,
            SizeTier::Neutral | SizeTier::Medium => palette.fg_1,
        }
    }

    /// The tier's name in the old `data-tier` attribute, which the status line's debug selector carries for tests.
    fn name(self) -> &'static str {
        match self {
            SizeTier::Neutral => "neutral",
            SizeTier::Small => "small",
            SizeTier::Medium => "medium",
            SizeTier::Large => "large",
            SizeTier::TooLarge => "too-large",
        }
    }
}

/// `bytes` in decimal units, as the old `formatSize`: whole bytes under 1000, then KB, MB and GB to one decimal with a
/// trailing `.0` dropped. Decimal units agree with the host's 100,000,000-byte limit.
///
/// The tenths round half up on exact integers. The old code rounded the floating-point quotient with `toFixed`, which
/// can differ for a quotient that floating point stores just below a half (1,150 bytes read "1.1 KB" there and "1.2 KB"
/// here); every size its tests pinned reads the same.
fn format_size(bytes: u64) -> String {
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let (unit, suffix) = if bytes < 1_000_000 {
        (1_000_u64, "KB")
    } else if bytes < 1_000_000_000 {
        (1_000_000, "MB")
    } else {
        (1_000_000_000, "GB")
    };
    let tenths = (u128::from(bytes) * 20 + u128::from(unit)) / (u128::from(unit) * 2);
    match tenths % 10 {
        0 => format!("{} {suffix}", tenths / 10),
        tenth => format!("{}.{tenth} {suffix}", tenths / 10),
    }
}

/// The action hints after a ready file's size: a click downloads; where the helm offers opening (only the desktop
/// app's helm has an opener, and only for a type on the shared list), the platform's modifier-click opens; and where a
/// copy could succeed, that modifier with Shift copies the contents, while a file the copy would refuse for its size
/// says it is too large to copy instead.
///
/// A file over the download limit gets the limit in place of every hint. No click does anything there, so offering one
/// would promise an action that cannot happen. The limit is named from [`farhelm_proto::DOWNLOAD_LIMIT_BYTES`] so the
/// words cannot drift from the host's actual cap.
///
/// A copy is offered for a file of known size within [`copy::COPY_MAX_BYTES`], except an image on Linux, which copies
/// text only. It is not withheld from other binary files by extension: no list of such extensions is ever complete, and
/// the copy itself reads the bytes and refuses what is neither text nor a supported image, saying so. Over the cap the
/// hint says "too large to copy contents", so that a user who knows the shortcut is not left wondering where it went;
/// an image on Linux gets neither hint at any size, since size is not why it cannot be copied. A file of unknown size
/// gets neither: the hover cannot promise it fits, and cannot say it does not.
fn hints(stat: &FileStat, platform: Platform) -> String {
    match stat.info.status {
        DownloadFileStatus::TooLarge => {
            return format!(
                " · too large to download ({} limit)",
                format_size(farhelm_proto::DOWNLOAD_LIMIT_BYTES)
            );
        }
        DownloadFileStatus::Ready
        | DownloadFileStatus::NotFound
        | DownloadFileStatus::Folder
        | DownloadFileStatus::NotReadable
        | DownloadFileStatus::NotRegular => {}
    }
    let mut hints = String::from(" · click to download");
    if stat.can_open == Some(true) {
        hints.push_str(match platform {
            Platform::Mac => " · ⌘-click to open",
            Platform::Linux => " · Ctrl-click to open",
        });
    }
    let linux_image = platform == Platform::Linux && copy::is_image_path(&stat.info.path);
    match stat.info.size {
        Some(_) if linux_image => {}
        Some(size) if size <= copy::COPY_MAX_BYTES => hints.push_str(match platform {
            Platform::Mac => " · ⇧⌘-click to copy contents",
            Platform::Linux => " · Shift-Ctrl-click to copy contents",
        }),
        Some(_) => hints.push_str(" · too large to copy contents"),
        None => {}
    }
    hints
}

/// The bundled Nerd Font symbol for a file's broad kind (the old `fileIcon`): a PDF, an image, an archive, a
/// text or source file, or a generic file. It names a kind, never whether the file may be opened; only the helm
/// decides that.
fn file_icon(path: &str) -> char {
    let name = path.rsplit('/').next().unwrap_or(path);
    let extension = name.rsplit('.').next().unwrap_or(name).to_ascii_lowercase();
    match extension.as_str() {
        "pdf" => '\u{f1c1}',
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "avif" => '\u{f1c5}',
        "zip" | "gz" | "xz" | "bz2" | "tar" | "7z" | "zst" => '\u{f1c6}',
        "txt" | "md" | "rs" | "js" | "ts" | "py" | "html" | "css" | "json" | "toml" | "yaml"
        | "yml" | "sh" | "c" | "h" => '\u{f15c}',
        _ => '\u{f15b}',
    }
}

/// One line of the app's own words, under `id` with them as its accessible name, so tests and the bridge read it as
/// drawn.
fn words(id: &'static str, text: impl Into<SharedString>) -> gpui::Stateful<gpui::Div> {
    let text = text.into();
    div()
        .id(id)
        .role(Role::Label)
        .aria_label(text.clone())
        .child(text)
}

/// The disclosed stat for one popover: a downloadable file, or one over the download limit, whose panel shows the limit
/// instead of action hints. The owner supplies a fresh witness so only this panel reaching the screen can admit a
/// click, and only for a ready file ([`FileLinks::ready_for`]).
pub(crate) struct FileDisclosureView {
    pub(crate) stat: FileStat,
    pub(crate) platform: Platform,
    pub(crate) drawn: Drawn,
}

impl Render for FileDisclosureView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        panel(&self.stat, self.platform, self.drawn.clone(), window, cx)
    }
}

/// The file disclosure uses the web-link display's floating surface with a 3-pixel stripe in the size tier's color.
/// Its three lines show the file's icon and name, `host:directory`, and the size with the action hints (or, for a file
/// over the download limit, the limit in their place). Every host value goes through the host-text element, so hidden
/// characters show and repeated spaces stay. Long paths wrap to show the full path. The click needs the whole panel to
/// fit and to have reached the screen, as a web link's does.
fn panel(
    stat: &FileStat,
    platform: Platform,
    drawn: Drawn,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let palette = theme::palette(cx);
    let tier = SizeTier::of(&stat.info);
    let panel = disclosure::surface(PANEL_ID, window, cx)
        .border_l(px(3.))
        .border_color(theme::color(tier.stripe(palette)))
        .children(answer_lines(stat, platform, tier, palette));
    disclosure::witnessed(panel, drawn).into_any_element()
}

/// The three size tiers for ready file disclosures, with the opening hint on the small file. The medium file is under
/// the copy cap and the large one over it, so the scene shows both the copy hint and the too-large hint; keep them on
/// either side of [`copy::COPY_MAX_BYTES`] when changing the sizes.
#[cfg(test)]
pub(crate) fn golden_displays(window: &Window, cx: &App) -> AnyElement {
    let answers = [
        ("/home/dev/notes/plan.md", 4_800, true),
        ("/home/dev/report.pdf", 8_400_000, false),
        ("/home/dev/dump.tar.gz", 87_000_000, false),
    ];
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .children(answers.into_iter().map(|(path, size, can_open)| {
            let stat = FileStat {
                host: "build-box".into(),
                can_open: Some(can_open),
                info: DownloadFileInfo {
                    path: path.into(),
                    size: Some(size),
                    status: DownloadFileStatus::Ready,
                },
            };
            panel(&stat, Platform::Mac, Drawn::default(), window, cx)
        }))
        .into_any_element()
}

/// The three lines of a host's answer (see [`panel`]). The path is split at its last slash for presentation only:
/// together the name and directory lines still show every character of the resolved path.
fn answer_lines(
    stat: &FileStat,
    platform: Platform,
    tier: SizeTier,
    palette: &Palette,
) -> Vec<AnyElement> {
    let path = stat.info.path.as_str();
    let split = path.rfind('/').map_or(0, |slash| slash + 1);
    let (directory, name) = path.split_at(split);
    let icon = file_icon(path);
    let size = stat
        .info
        .size
        .map_or_else(|| "Size unknown".into(), format_size);
    vec![
        div()
            .flex()
            .text_color(theme::color(palette.fg_0))
            .font_weight(FontWeight::SEMIBOLD)
            // The Nerd Font symbol keeps its face beside the interface face, as the old icon span did.
            .child(
                div()
                    .flex_none()
                    .font_family(TERMINAL_FONT)
                    .child(format!("{icon} ")),
            )
            .child(HostSentence::new("terminal-file-name").host(&HostText::from_host(name)))
            .into_any_element(),
        div()
            .text_color(theme::color(palette.fg_2))
            .child(
                HostSentence::new("terminal-file-directory")
                    .host(&HostText::from_host(stat.host.as_str()))
                    .text(":")
                    .host(&HostText::from_host(directory)),
            )
            .into_any_element(),
        div()
            .flex()
            .flex_wrap()
            .child(
                words("terminal-file-status", size)
                    .debug_selector(|| format!("terminal-file-status-{}", tier.name()))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::color(tier.words(palette))),
            )
            .child(words("terminal-file-hint", hints(stat, platform)))
            .into_any_element(),
    ]
}

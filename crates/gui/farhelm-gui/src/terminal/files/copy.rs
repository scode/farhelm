//! What a copy-contents click on a file link does: read the file's bytes from its host into memory, decide what they
//! are, and put them on the clipboard. Failures out of view and cancellations when the owner goes get a notice
//! (R-3RJ9Q, R-NY7J3).
//!
//! NOTE: The contents go to the clipboard only as one of a short, explicit list of things: text (valid UTF-8 with no
//! NUL byte, which covers source, logs with escape sequences, and SVG), or, on macOS, a raster image whose extension is
//! on [`IMAGE_EXTENSIONS`] and whose first bytes are that format's signature. Nothing is ever guessed: an image
//! extension whose bytes are not that image is refused rather than copied as text, and anything else (a PDF, an
//! archive, AVIF, an executable) is refused with words saying so. The maintainer asked for exactly this: "a clear, loud
//! list of specific formats that make sense" (the plan's decisions). Linux copies text only for now, because its
//! clipboard backend in GPUI writes text alone; an image there is refused before any bytes move.
//!
//! The bytes come through the helm's download route asked to relay rather than save
//! ([`farhelm_helm_client::Transfers::download_bytes`]), so nothing lands in Downloads, capped at [`COPY_MAX_BYTES`].
//! The status line follows the download's: "Copying…" while the read runs, "Copied to clipboard" (fading as a save's
//! success does), or "Copy failed: …" until the next press. "Copied" means Farhelm handed the contents to the system
//! clipboard; whether the system kept them is outside Farhelm's control (R-3FK26's best-effort clipboard rule, which
//! includes Wayland dropping a write from an unfocused window, and an empty text being no write at all there).
//!
//! ## The newer copy wins
//!
//! The read can take seconds, and the user may copy something else meanwhile: select text in a terminal, press Cmd+C,
//! click a copy button, or a program may write the clipboard (OSC 52). The contents must not then land over that, or
//! the next paste gives the file instead of what the user copied last (R-1JGRX). So a copy notes the app's count of its
//! own clipboard writes when it starts ([`crate::components::clipboard_writes`]), and when its bytes arrive it writes
//! only if the count has not moved; otherwise it puts nothing on the clipboard and the line says it was skipped
//! ([`SKIPPED`], R-NY7J3). Starting a copy that will read counts as a write too, so a copy started in another terminal
//! cancels this one, as a second copy in the same terminal always has. A click refused before any bytes move (a file the
//! hover measured over the cap, an image on Linux) does not count: it will never write, so it must not cost any
//! terminal its copy, this one included; the earlier copy keeps reading and lands. Copies made in other apps are not
//! counted and do not cancel one.
//!
//! The count decides only the order. The terminal still keeps one copy in flight ([`FileLinks::copy`]), because
//! replacing it abandons the earlier read on the helm at once, which saves moving up to 10 MB nobody will use; a copy
//! cancelled by any other write reads on to the end and then stands down.

use std::rc::Rc;

use farhelm_helm_client::TransferError;
use farhelm_input_mapping::Platform;
use gpui::{App, ClipboardItem, Context, Image, ImageFormat, Task};

use super::download::{Leaves, SENTENCE_ID};
use super::{FileLinks, failure, format_size};
use crate::components;
use crate::host_text::{HostSentence, HostText};
use crate::notices::{self, CopyReason as Reason, InterruptedCopy, Notice};
use crate::session;

/// The largest file a copy reads: 10 MB in decimal bytes, like the host's own download limit, so the hover's sizes and
/// this cap use one unit. A clipboard is not where a bigger file belongs.
pub(in crate::terminal) const COPY_MAX_BYTES: u64 = 10_000_000;

/// What the status line says when a newer copy cancelled one whose read was still running (R-1JGRX, R-NY7J3): a
/// clipboard write inside Farhelm, or another contents copy that began reading. It claims only that the newer copy
/// started, because a newer contents copy counts at its click and can still fail and write nothing; "something newer
/// was copied" was false then. It fades as a success does: the user moved on to the newer copy, whose own outcome
/// shows where they made it.
pub(super) const SKIPPED: &str = "Copy skipped: a newer copy was started";

/// Why an image cannot be copied on Linux, whether the hover's path or the read's says so.
const LINUX_IMAGE_REFUSAL: &str = "only text can be copied on Linux (image copy is macOS-only)";

/// Either text check can reject another encoding. Offer a download (R-N7S0F) and name only what this clipboard accepts.
fn text_refusal(platform: Platform) -> String {
    match platform {
        Platform::Mac => {
            "Farhelm can copy only supported images or UTF-8 text without null bytes. \
             Click the file link to download it instead."
        }
        Platform::Linux => {
            "Farhelm can copy only UTF-8 text without null bytes. \
             Click the file link to download it instead."
        }
    }
    .into()
}

/// The raster image extensions a copy recognizes, lower case. Each names one of GPUI's clipboard image formats
/// ([`image_format`]); SVG is not here because it is text and copies as such, and AVIF is not because GPUI cannot put it
/// on the clipboard.
const IMAGE_EXTENSIONS: [&str; 9] = [
    "png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff", "ico",
];

/// What a copy puts on the clipboard.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Clip {
    Text(String),
    Image(Image),
}

/// The final extension of `path`, lower case, as the helm reads one when it decides what may open (`Path::extension`:
/// a dotfile such as `.png` has none).
fn extension(path: &str) -> Option<String> {
    std::path::Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
}

/// Whether `path` names a raster image a copy recognizes by its extension.
pub(super) fn is_image_path(path: &str) -> bool {
    extension(path).is_some_and(|extension| IMAGE_EXTENSIONS.contains(&extension.as_str()))
}

/// The clipboard image format an [`IMAGE_EXTENSIONS`] entry names.
fn image_format(extension: &str) -> Option<ImageFormat> {
    Some(match extension {
        "png" => ImageFormat::Png,
        "jpg" | "jpeg" => ImageFormat::Jpeg,
        "webp" => ImageFormat::Webp,
        "gif" => ImageFormat::Gif,
        "bmp" => ImageFormat::Bmp,
        "tif" | "tiff" => ImageFormat::Tiff,
        "ico" => ImageFormat::Ico,
        _ => return None,
    })
}

/// Whether `bytes` start with `format`'s signature: the fixed bytes every file of that format begins with. This proves
/// the file claims to be that format, which is all the clipboard needs; it does not decode the image.
fn has_signature(format: ImageFormat, bytes: &[u8]) -> bool {
    match format {
        ImageFormat::Png => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        ImageFormat::Jpeg => bytes.starts_with(b"\xff\xd8\xff"),
        ImageFormat::Gif => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
        ImageFormat::Webp => {
            bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP"
        }
        ImageFormat::Bmp => bytes.starts_with(b"BM"),
        ImageFormat::Tiff => bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*"),
        ImageFormat::Ico => bytes.starts_with(b"\0\0\x01\0"),
        // Never reached: `image_format` names none of these, so no copy is ever checked against them.
        ImageFormat::Svg | ImageFormat::Pnm => false,
    }
}

/// Why a copy on `platform` of `path` cannot start, known before any bytes move: an image on Linux, where only text
/// copies, and a file the hover already showed to be over [`COPY_MAX_BYTES`]. `None` lets the copy read the file.
pub(super) fn refused_before_reading(
    path: &str,
    size: Option<u64>,
    platform: Platform,
) -> Option<String> {
    if platform == Platform::Linux && is_image_path(path) {
        return Some(LINUX_IMAGE_REFUSAL.into());
    }
    match size {
        Some(size) if size > COPY_MAX_BYTES => Some(too_large()),
        _ => None,
    }
}

/// The refusal of a file over the cap, in the hover's own size units.
fn too_large() -> String {
    format!("the file is larger than {}", format_size(COPY_MAX_BYTES))
}

/// What the clipboard gets for `bytes`, the contents of `path` on its host, copied on `platform`; or why nothing.
///
/// An image extension decides the kind before the bytes do, so a `.png` that is not a PNG is refused, never copied as
/// whatever its bytes look like. Everything else must be text. Pure, so that the whole list is tested without a
/// clipboard.
pub(super) fn classify(path: &str, bytes: Vec<u8>, platform: Platform) -> Result<Clip, String> {
    if let Some(format) = extension(path).as_deref().and_then(image_format) {
        if platform == Platform::Linux {
            return Err(LINUX_IMAGE_REFUSAL.into());
        }
        if !has_signature(format, &bytes) {
            return Err(format!(
                "the file has {} extension, but its contents don't match",
                format_name(format)
            ));
        }
        return Ok(Clip::Image(Image::from_bytes(format, bytes)));
    }
    if bytes.contains(&0) {
        return Err(text_refusal(platform));
    }
    String::from_utf8(bytes)
        .map(Clip::Text)
        .map_err(|_| text_refusal(platform))
}

/// A format's name with its article, as it reads before "extension" in a refusal.
fn format_name(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png => "a PNG",
        ImageFormat::Jpeg => "a JPEG",
        ImageFormat::Webp => "a WebP",
        ImageFormat::Gif => "a GIF",
        ImageFormat::Bmp => "a BMP",
        ImageFormat::Tiff => "a TIFF",
        ImageFormat::Ico => "an ICO",
        ImageFormat::Svg => "an SVG",
        ImageFormat::Pnm => "a Netpbm",
    }
}

/// Dropping the task abandons the read. Keep the click's names outside it so the owner can report a cancellation
/// even after the session has disappeared from the listing.
pub(super) struct Copying {
    file: HostText,
    title: Option<HostText>,
    started: u64,
    _read: Task<()>,
}

impl FileLinks {
    /// The UI session retired. Its generic notice covers the copy, including when displacement caused the reset.
    pub(crate) fn retire_copy(&mut self) {
        self.copying = None;
    }

    /// End the read with the terminal or chat (R-X7G70). Waiting for the last reference to the links to go away
    /// could let the read write the clipboard after the user left. If a reset already took the UI session away
    /// before this owner's retirement callback ran, the reset still covers the interruption. The app's quit
    /// flag lives with recordings even when voice is off.
    pub(crate) fn owner_released(&mut self, cx: &mut App) {
        if let Some(copy) = self.copying.take()
            && session::current_ui_session(cx).is_some()
            && !crate::voice::recordings::quitting(cx)
            && components::clipboard_writes(cx) == copy.started
        {
            notices::post(
                Notice::CopyInterrupted(Rc::new(InterruptedCopy::new(copy.file, copy.title, None))),
                cx,
            );
        }
    }

    /// Copy the contents of `path` (the host's resolved path, which the host reopens) into the clipboard. `size` is the
    /// hover's size, which refuses an oversized file before anything is read; the read enforces the cap again, since
    /// the file may have grown since. `platform` is the hover's, which decides whether images copy.
    ///
    /// Only the latest copy may reach the clipboard: starting one that will read drops the copy still in flight, which
    /// abandons its read, so a large file asked for first can never land over a small one asked for after it. Nor may a
    /// copy land over any later clipboard write in the app (the module docs, "The newer copy wins"): starting one that
    /// will read counts as such a write, which cancels a copy pending in another terminal, and the read's late write
    /// checks the count. A copy refused here, before reading, counts nothing and leaves this terminal's copy in flight
    /// too, since it will never write (R-1JGRX: a refused copy cancels no earlier one); its failure holds the status
    /// line over the earlier copy's success (R-GJ3JZ). The click captures the names a later failure or cancellation
    /// needs if it can't use that line.
    pub(super) fn copy(
        &mut self,
        path: String,
        size: Option<u64>,
        platform: Platform,
        cx: &mut Context<Self>,
    ) {
        let file = HostText::from_host(path.rsplit('/').next().unwrap_or(&path));
        let title = session::title(&self.session, cx);
        if let Some(reason) = refused_before_reading(&path, size, platform) {
            // The click is still being handled by the owner. It is in view and can't be borrowed again via shown().
            self.copy_failed(file, title, Reason::Ours(reason), true, cx);
            return;
        }
        // A check succeeded, so the session has transfers; without them there is nothing to ask.
        let Some(transfers) = self.transfers.clone() else {
            return;
        };
        // This copy will read and then write, so it is the newer copy now: counting it here, at the click, makes every
        // copy still pending in another terminal stand down, as the same terminal's earlier copy does below. Only
        // after that is the start noted, so this copy's own count never cancels it and only a later write does.
        components::note_clipboard_write(cx);
        let started = components::clipboard_writes(cx);
        // The cap fits `usize` on every platform the app builds for.
        let reading = transfers.download_bytes(&self.session, &path, COPY_MAX_BYTES as usize);
        let task = cx.spawn(async move |files, cx| {
            let read = reading.await;
            let _ = files.update(cx, |files, cx| {
                if let Some(copy) = files.copying.take() {
                    files.read(&path, read, platform, copy, cx);
                }
            });
        });
        self.copying = Some(Copying {
            file,
            title,
            started,
            _read: task,
        });
        self.show(
            HostSentence::new(SENTENCE_ID).text("Copying…"),
            Leaves::Replaced,
            cx,
        );
    }

    /// A copy's read finished: put what it read on the clipboard, or say why not. `copy.started` is the app's clipboard
    /// write count when the copy started; a count that moved since means a newer copy cancelled this one, whatever the
    /// read brought, a failure included: the user has moved on to a later clipboard write or a newer contents copy
    /// (which counts at its click and may itself still fail), so this copy's outcome no longer matters to them.
    fn read(
        &mut self,
        path: &str,
        read: Result<Vec<u8>, TransferError>,
        platform: Platform,
        copy: Copying,
        cx: &mut Context<Self>,
    ) {
        if components::clipboard_writes(cx) != copy.started {
            return self.show(
                HostSentence::new(SENTENCE_ID).text(SKIPPED),
                Leaves::Fading,
                cx,
            );
        }
        let failed = |files: &mut Self, reason, cx: &mut Context<Self>| {
            files.copy_failed(copy.file, copy.title, reason, files.shown(cx), cx);
        };
        let bytes = match read {
            Ok(bytes) => bytes,
            Err(TransferError::TooLarge { .. }) => {
                return failed(self, Reason::Ours(too_large()), cx);
            }
            Err(TransferError::BodyCutShort(cause)) => {
                tracing::warn!(%cause, "file contents copy ended before EOF");
                return failed(
                    self,
                    Reason::Ours(
                        "the file could not be read to the end — the host may have disconnected. Try again."
                            .into(),
                    ),
                    cx,
                );
            }
            Err(error) => {
                return failed(self, Reason::Hosts(failure(&error, "Copy refused")), cx);
            }
        };
        let item = match classify(path, bytes, platform) {
            Ok(Clip::Text(text)) => ClipboardItem::new_string(text),
            Ok(Clip::Image(image)) => ClipboardItem::new_image(&image),
            Err(reason) => return failed(self, Reason::Ours(reason), cx),
        };
        // Best effort, as every clipboard write in the app is (R-3FK26): GPUI reports no failure to report here. Counted
        // like every app clipboard write (R-KB6F9). No pending copy needs this count today, since this copy's click
        // already cancelled every copy started before it and any started after cancelled this one, but a write that
        // skipped the count would be the bypass that rule forbids, and a later reader would have to prove it harmless.
        components::write_clipboard(item, cx);
        self.show(
            HostSentence::new(SENTENCE_ID).text("Copied to clipboard"),
            Leaves::Fading,
            cx,
        );
    }

    /// Keep the reason on the line until a press or promote it to a banner when the user can't see the line.
    fn copy_failed(
        &mut self,
        file: HostText,
        title: Option<HostText>,
        reason: Reason,
        shown: bool,
        cx: &mut Context<Self>,
    ) {
        let line = reason.append(HostSentence::new(SENTENCE_ID).text("Copy failed: "));
        let notice =
            Notice::CopyInterrupted(Rc::new(InterruptedCopy::new(file, title, Some(reason))));
        if shown {
            self.show_failure(line, notice, cx);
        } else {
            notices::post(notice, cx);
            self.clear_finished_progress(cx);
        }
    }
}

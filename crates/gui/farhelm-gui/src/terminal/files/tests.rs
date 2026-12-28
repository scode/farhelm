//! The file links' contract, against the helm client's fake terminal and fake transfers: what a hover on a printed path
//! asks the host, what becomes visible when the file is ready, when a hover counts as new, and which clicks
//! a check admits. A program's `file://` hyperlink is no file link (it is inert, which
//! `attached::tests::a_hyperlink_that_is_not_a_web_address_is_inert` pins), so it appears here only to show it asks
//! nothing. One test per sentence of `CONTRACT/file-links.md` in this
//! scope, ported from the old app's `terminal-files.test.js` and `e2e/tests/terminal-files.spec.ts` (each test names
//! the cases it replaces).
//!
//! The terminal is a real attached owner in a window from the shared harness, so the display opens through the layer
//! manager as in the app; the fake transfers hold each check's answer until the test gives it, which is how a test sees
//! the checking state and whether leaving abandoned a check.

use std::ops::{Deref, DerefMut};
use std::time::Duration;

use farhelm_grid_model::LinkKind;
use farhelm_helm_client::fake::transfers::{FakeAnswer, FakeTransfer};
use farhelm_helm_client::{OpenOutcome, SavedDownload};
use farhelm_proto::grid::{GridInput, GridOutput, MouseEventKind};
use farhelm_proto::ui_channel::{Collection, CollectionChanges, PREFERENCES_KEY, Preferences};
use gpui::{
    AppContext as _, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, PlatformInput,
    Point, TestAppContext, point, px,
};

use super::*;
use crate::notices::{self, Notice};
use crate::session;
use crate::store::downloads::waiting;
use crate::terminal::attached::tests::{
    FITTED, Harness, frame, mouse_mode, output_before_redraw, resizes,
};
use crate::terminal::{attached, attachments};
use crate::test_support::{self, advance, redraw, settle};
use crate::theme;

// ---- Pure rules ------------------------------------------------------------------------------------------------------

/// Sizes are what the user weighs before a transfer, and their units must agree with the host's decimal 100 MB limit:
/// a file just over it must never read as under "100 MB". The red tier is the host's verdict rather than a size the
/// display works out itself, so the color can never call a file too large that the host would send, or the reverse.
/// Specified (the old "file sizes and tiers use decimal boundaries including the exact cap"): whole bytes under 1000,
/// then one decimal with `.0` dropped; the tiers switch at exactly 1 MB and 10 MB, and the limit itself is still large;
/// a file the host refused as too large is in the red tier, stripe and size both, whatever size it reports.
#[test]
fn sizes_and_tiers_use_decimal_boundaries_including_the_exact_limit() {
    let info = |size, status| DownloadFileInfo {
        path: "/work/big.bin".into(),
        size,
        status,
    };
    for (bytes, text, tier) in [
        (0, "0 B", SizeTier::Small),
        (999, "999 B", SizeTier::Small),
        (4800, "4.8 KB", SizeTier::Small),
        (999_999, "1000 KB", SizeTier::Small),
        (1_000_000, "1 MB", SizeTier::Medium),
        (8_400_000, "8.4 MB", SizeTier::Medium),
        (10_000_000, "10 MB", SizeTier::Large),
        (87_000_000, "87 MB", SizeTier::Large),
        (100_000_000, "100 MB", SizeTier::Large),
    ] {
        assert_eq!(format_size(bytes), text);
        assert_eq!(
            SizeTier::of(&info(Some(bytes), DownloadFileStatus::Ready)),
            tier,
            "{bytes} bytes"
        );
    }
    assert_eq!(format_size(100_000_001), "100 MB");
    assert_eq!(format_size(2_500_000_000), "2.5 GB");
    // Half up on the exact quotient, where the old `toFixed` read the float just below it as "1.1 KB".
    assert_eq!(format_size(1150), "1.2 KB");
    assert_eq!(
        SizeTier::of(&info(None, DownloadFileStatus::Ready)),
        SizeTier::Neutral
    );
    for size in [Some(100_000_001), Some(2_500_000_000), None] {
        assert_eq!(
            SizeTier::of(&info(size, DownloadFileStatus::TooLarge)),
            SizeTier::TooLarge,
            "{size:?}"
        );
    }
    for palette in [&theme::DARK, &theme::LIGHT] {
        assert_eq!(SizeTier::TooLarge.stripe(palette), palette.danger);
        assert_eq!(
            SizeTier::TooLarge.words(palette),
            palette.danger,
            "an over-limit size is red too"
        );
        assert_eq!(SizeTier::Small.stripe(palette), palette.ok);
        assert_eq!(SizeTier::Medium.stripe(palette), palette.info);
        assert_eq!(
            SizeTier::Medium.words(palette),
            palette.fg_1,
            "a medium size is neutral"
        );
        assert_eq!(SizeTier::Large.stripe(palette), palette.warn);
        assert_eq!(
            SizeTier::Neutral.stripe(palette),
            palette.fg_2,
            "an unknown size is neutral"
        );
    }
}

/// The icon tells kinds of file apart and claims nothing about opening: an unknown extension stays generic. Specified
/// by case-insensitive extensions, with the last one deciding.
#[test]
fn icons_distinguish_documents_pdfs_images_and_archives() {
    assert_eq!(file_icon("/work/notes.MD"), '\u{f15c}');
    assert_eq!(file_icon("/work/main.rs"), '\u{f15c}');
    assert_eq!(file_icon("/work/report.pdf"), '\u{f1c1}');
    assert_eq!(file_icon("/work/shot.png"), '\u{f1c5}');
    assert_eq!(file_icon("/work/files.tar.gz"), '\u{f1c6}');
    assert_eq!(file_icon("/work/notes.txt.command"), '\u{f15b}');
}

/// Only the helm decides whether a modifier-click may open a file, and the hint must name this platform's modifier.
/// Specified (the hint half of the old "hover advertises open only for native admitted types"): a ready file always
/// says a click downloads; the opening hint appears only when the helm offered opening (`can_open`), as ⌘ on a Mac and
/// Ctrl elsewhere.
#[test]
fn hints_offer_opening_only_where_the_helm_does_with_the_platforms_modifier() {
    // Of unknown size, which gets no copy hint of either kind, so that only the opening hint varies here; the copy
    // hints have their own test below.
    let stat = |can_open| FileStat {
        can_open,
        info: DownloadFileInfo {
            path: "/work/notes.txt".into(),
            size: None,
            status: DownloadFileStatus::Ready,
        },
        ..ready("/work/notes.txt", 0)
    };
    for (can_open, platform, hint) in [
        (
            Some(true),
            Platform::Mac,
            " · click to download · ⌘-click to open",
        ),
        (
            Some(true),
            Platform::Linux,
            " · click to download · Ctrl-click to open",
        ),
        (Some(false), Platform::Mac, " · click to download"),
        (None, Platform::Linux, " · click to download"),
    ] {
        assert_eq!(hints(&stat(can_open), platform), hint);
    }
}

/// The copy hint promises a copy that can work, so it must not appear where the click is refused before reading:
/// over the 10 MB cap, or for an image on Linux, which copies text only. It must not be withheld from a file whose
/// contents only the click can judge (a binary under the cap is refused then, loudly). Over the cap the hover says
/// "too large to copy contents" instead, so the shortcut does not just vanish without a reason; the maintainer asked
/// for that, and earlier for the words "copy contents", not just "copy". Specified: a file of exactly the cap
/// (10,000,000 bytes) gets the copy hint and one byte more gets the too-large hint, on both platforms and after the
/// opening hint; a file of unknown size gets neither, since the hover cannot promise it fits or say it does not; on a
/// Mac an image gets the copy hint, and on Linux it gets neither at any size, while text, an SVG and an unknown binary
/// get the copy hint on both; the modifier is ⇧⌘ on a Mac and Shift-Ctrl elsewhere, after the opening hint.
#[test]
fn the_copy_hint_appears_only_where_a_copy_can_be_attempted() {
    let stat = |path: &str, size: Option<u64>| FileStat {
        can_open: Some(false),
        info: DownloadFileInfo {
            path: path.into(),
            size,
            status: DownloadFileStatus::Ready,
        },
        ..ready(path, 0)
    };
    let mac = " · click to download · ⇧⌘-click to copy contents";
    let linux = " · click to download · Shift-Ctrl-click to copy contents";
    let none = " · click to download";
    let too_large = " · click to download · too large to copy contents";
    for (path, size, platform, hint) in [
        ("/w/a.txt", Some(10_000_000), Platform::Mac, mac),
        ("/w/a.txt", Some(10_000_001), Platform::Mac, too_large),
        ("/w/a.txt", Some(10_000_001), Platform::Linux, too_large),
        ("/w/a.txt", Some(87_000_000), Platform::Linux, too_large),
        ("/w/a.txt", None, Platform::Mac, none),
        ("/w/a.txt", None, Platform::Linux, none),
        ("/w/a.txt", Some(0), Platform::Linux, linux),
        ("/w/shot.PNG", Some(10), Platform::Mac, mac),
        ("/w/shot.PNG", Some(10_000_001), Platform::Mac, too_large),
        ("/w/shot.PNG", Some(10), Platform::Linux, none),
        ("/w/shot.PNG", Some(10_000_001), Platform::Linux, none),
        ("/w/logo.svg", Some(10), Platform::Linux, linux),
        ("/w/data.bin", Some(10), Platform::Linux, linux),
    ] {
        assert_eq!(hints(&stat(path, size), platform), hint, "{path} {size:?}");
    }
    let open = |size| FileStat {
        can_open: Some(true),
        ..stat("/w/a.txt", Some(size))
    };
    assert_eq!(
        hints(&open(10), Platform::Mac),
        " · click to download · ⌘-click to open · ⇧⌘-click to copy contents"
    );
    assert_eq!(
        hints(&open(10_000_001), Platform::Linux),
        " · click to download · Ctrl-click to open · too large to copy contents"
    );
}

/// A file over the download limit has no click to advertise, so a hint to download, open or copy it would promise
/// something the host refuses; the maintainer approved naming the limit instead, so a path that does nothing says why.
/// Specified: a file the host refused as too large reads exactly ` · too large to download (100 MB limit)`, on both
/// platforms and whether or not the helm would open its kind of file, with no download, open or copy hint.
#[test]
fn an_over_limit_file_names_the_limit_in_place_of_the_action_hints() {
    let stat = |can_open| FileStat {
        can_open,
        info: DownloadFileInfo {
            path: "/work/demo.mp4".into(),
            size: Some(250_000_000),
            status: DownloadFileStatus::TooLarge,
        },
        ..ready("/work/demo.mp4", 0)
    };
    for platform in [Platform::Mac, Platform::Linux] {
        for can_open in [Some(true), Some(false), None] {
            assert_eq!(
                hints(&stat(can_open), platform),
                " · too large to download (100 MB limit)",
                "{platform:?} {can_open:?}"
            );
        }
    }
}

/// A click on a file has three outcomes, and each chord must mean one of them and nothing else: copying reads a file
/// into the clipboard, so it takes exactly Shift and the opening modifier, while opening keeps ignoring other modifiers
/// as the old app did, except Shift, which now means a copy. Specified: on each platform a plain click and Shift alone
/// download; the opening modifier (Cmd on a Mac, Ctrl elsewhere), alone or with Option/Alt, opens; that modifier with
/// Shift copies; with Shift and anything more (the other platform's modifier, Option/Alt, Fn) it downloads; and the
/// other platform's opening modifier with Shift does not copy.
#[test]
fn each_click_chord_names_exactly_one_action() {
    use ClickAction::{Copy, Download, Open};
    let none = Modifiers::none();
    let shift = Modifiers {
        shift: true,
        ..none
    };
    let alt = Modifiers { alt: true, ..none };
    let function = Modifiers {
        function: true,
        ..none
    };
    for platform in [Platform::Mac, Platform::Linux] {
        // `opening` adds this platform's opening modifier to a chord, and `other` the other platform's.
        let opening = |chord: Modifiers| match platform {
            Platform::Mac => Modifiers {
                platform: true,
                ..chord
            },
            Platform::Linux => Modifiers {
                control: true,
                ..chord
            },
        };
        let other = |chord: Modifiers| match platform {
            Platform::Mac => Modifiers {
                control: true,
                ..chord
            },
            Platform::Linux => Modifiers {
                platform: true,
                ..chord
            },
        };
        let with = |a: Modifiers, b: Modifiers| Modifiers {
            alt: a.alt || b.alt,
            function: a.function || b.function,
            ..a
        };
        for (modifiers, action) in [
            (none, Download),
            (shift, Download),
            (opening(none), Open),
            (opening(alt), Open),
            (opening(shift), Copy),
            (opening(with(shift, alt)), Download),
            (opening(with(shift, function)), Download),
            (other(opening(shift)), Download),
            (other(shift), Download),
        ] {
            assert_eq!(
                ClickAction::of(modifiers, platform),
                action,
                "{platform:?} {modifiers:?}"
            );
        }
    }
}

/// What reaches the clipboard is the maintainer's explicit list, so the classifier must take exactly it and refuse
/// the rest loudly, never guessing: an image extension decides the kind, so a mislabelled image is refused rather than
/// copied as text, and nothing but valid UTF-8 without NUL is text. Specified: text, text with escape sequences and an
/// SVG copy as text on both platforms, an empty file as empty text; each listed raster extension (any case) holding its
/// format's signature copies as that image on a Mac, and as nothing on Linux; a PNG name over text, an AVIF and a PDF
/// (binary) are refused, as are invalid UTF-8 and text holding a NUL byte. The Linux refusal must not suggest
/// that its clipboard accepts images.
#[test]
fn only_text_and_listed_images_reach_the_clipboard() {
    use copy::{Clip, classify};
    use gpui::{Image, ImageFormat};
    assert_eq!(
        classify("customers.csv", b"caf\xe9".to_vec(), Platform::Linux),
        Err("Farhelm can copy only UTF-8 text without null bytes. Click the file link to download it instead.".into())
    );
    for platform in [Platform::Mac, Platform::Linux] {
        for (path, bytes) in [
            ("/w/notes.md", b"# notes\n".to_vec()),
            ("/w/build.log", b"\x1b[31merror\x1b[0m\n".to_vec()),
            (
                "/w/logo.svg",
                b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(),
            ),
            ("/w/empty.txt", Vec::new()),
            ("/w/caf\u{e9}.txt", "caf\u{e9}\n".as_bytes().to_vec()),
        ] {
            let text = String::from_utf8(bytes.clone()).unwrap();
            assert_eq!(
                classify(path, bytes, platform),
                Ok(Clip::Text(text)),
                "{path}"
            );
        }
        for (path, bytes) in [
            ("/w/shot.png", b"not a png at all".to_vec()),
            ("/w/photo.avif", b"\0\0\0\x1cftypavif".to_vec()),
            ("/w/doc.pdf", b"%PDF-1.7\n\xe2\xe3\xcf\xd3\n".to_vec()),
            ("/w/bad.txt", vec![0xff, 0xfe, b'a']),
            ("/w/nul.txt", b"a\0b".to_vec()),
        ] {
            assert!(
                classify(path, bytes, platform).is_err(),
                "{path} on {platform:?}"
            );
        }
    }
    let webp = [b"RIFF".as_slice(), b"\x10\0\0\0", b"WEBPVP8 "].concat();
    for (path, format, bytes) in [
        (
            "/w/a.png",
            ImageFormat::Png,
            b"\x89PNG\r\n\x1a\n....".to_vec(),
        ),
        ("/w/a.JPG", ImageFormat::Jpeg, b"\xff\xd8\xff\xe0".to_vec()),
        ("/w/a.jpeg", ImageFormat::Jpeg, b"\xff\xd8\xff\xdb".to_vec()),
        ("/w/a.webp", ImageFormat::Webp, webp),
        ("/w/a.gif", ImageFormat::Gif, b"GIF89a..".to_vec()),
        ("/w/a.bmp", ImageFormat::Bmp, b"BM......".to_vec()),
        ("/w/a.tif", ImageFormat::Tiff, b"II*\0....".to_vec()),
        ("/w/a.tiff", ImageFormat::Tiff, b"MM\0*....".to_vec()),
        ("/w/a.ico", ImageFormat::Ico, b"\0\0\x01\0..".to_vec()),
    ] {
        assert_eq!(
            classify(path, bytes.clone(), Platform::Mac),
            Ok(Clip::Image(Image::from_bytes(format, bytes.clone()))),
            "{path}"
        );
        assert!(
            classify(path, bytes, Platform::Linux).is_err(),
            "{path} on Linux"
        );
    }
    // A JPEG's bytes under a PNG's name are refused: the extension, not a sniff, says what the file must be.
    assert!(classify("/w/a.png", b"\xff\xd8\xff\xe0".to_vec(), Platform::Mac).is_err());
}

/// A copy that cannot succeed must fail at once with words, before any bytes cross from the host. Specified: on Linux
/// an image is refused before reading; a file the hover measured over 10,000,000 bytes is refused, naming 10 MB; a
/// file of exactly the cap, and one of unknown size (whose read still enforces the cap), may be read.
#[test]
fn hopeless_copies_are_refused_before_reading() {
    use copy::refused_before_reading as refused;
    assert!(refused("/w/a.png", Some(10), Platform::Linux).is_some());
    assert_eq!(refused("/w/a.png", Some(10), Platform::Mac), None);
    assert_eq!(
        refused("/w/a.txt", Some(10_000_001), Platform::Mac).as_deref(),
        Some("the file is larger than 10 MB")
    );
    assert_eq!(refused("/w/a.txt", Some(10_000_000), Platform::Linux), None);
    assert_eq!(refused("/w/a.txt", None, Platform::Mac), None);
}

// ---- Harness ---------------------------------------------------------------------------------------------------------

/// One copy's read as the terminal asked for it: the path, the cap, and the answer it waits on until a test gives it.
type CopyRead = (String, usize, Option<FakeAnswer<Vec<u8>>>);

/// The terminal's own test harness ([`attached::tests::harness`]: an attached owner of session `s1` in a window, its
/// stream and its UI session's transfers the helm client's fakes), with the saves the terminal has asked for so far.
/// Steps the terminal's harness already has (resting on a cell, a click with modifiers, the link choice) are its own.
struct Files<'a> {
    h: Harness<'a>,
    /// Every save the terminal asked for so far, in order: the path, whether it asked to open the save, and the answer
    /// the save waits on (taken by [`Files::save`]).
    downloads: Vec<(String, bool, Option<FakeAnswer<SavedDownload>>)>,
    /// Every copy's read the terminal asked for so far, in order: the path, the cap it asked the client to hold, and
    /// the answer the read waits on (taken by [`Files::read_back`]).
    copies: Vec<CopyRead>,
}

impl<'a> Deref for Files<'a> {
    type Target = Harness<'a>;
    fn deref(&self) -> &Harness<'a> {
        &self.h
    }
}

impl<'a> DerefMut for Files<'a> {
    fn deref_mut(&mut self) -> &mut Harness<'a> {
        &mut self.h
    }
}

/// The terminal's harness, its stream opened (the pane has been measured) but not attached; [`Files::show`] attaches
/// it. The helm lists no session, so a report about this one has no title to give ([`titled`] lists it).
fn harness(cx: &mut TestAppContext) -> Files<'_> {
    selected(attached::tests::harness(cx))
}

/// [`harness`], with the terminal's session listed under `title`.
fn titled<'a>(cx: &'a mut TestAppContext, title: &str) -> Files<'a> {
    let mut sessions = test_support::sessions(&["s1"]);
    sessions.entries[0].value["title"] = title.into();
    selected(attached::tests::harness_connected(
        cx,
        false,
        vec![sessions],
    ))
}

/// The harness with its session selected, as the session of a drawn terminal is in the app. A save or failed copy
/// reports on its terminal's status line only then.
fn selected(h: Harness<'_>) -> Files<'_> {
    h.cx.update(|_, cx| crate::local_state::select("s1", cx));
    Files {
        h,
        downloads: Vec::new(),
        copies: Vec::new(),
    }
}

/// Row `line` of a screen, holding `text` from column 0; with `link`, all of it is hyperlink `1`.
fn row(line: u64, text: &str, link: bool) -> serde_json::Value {
    let run = if link {
        serde_json::json!([0, text.len(), text, [0, -1, -1], 0])
    } else {
        serde_json::json!([0, text.len(), text, [0, -1, -1]])
    };
    serde_json::json!([line, {"w": false, "r": [run]}])
}

/// A ready file's answer.
fn ready(path: &str, size: u64) -> FileStat {
    FileStat {
        host: "build-box".into(),
        can_open: Some(true),
        info: DownloadFileInfo {
            path: path.into(),
            size: Some(size),
            status: DownloadFileStatus::Ready,
        },
    }
}

/// A file the host found and refused to send for being over the download limit: the answer a hover on it gets.
fn too_large(path: &str, size: u64) -> FileStat {
    let mut stat = ready(path, size);
    stat.info.status = DownloadFileStatus::TooLarge;
    stat
}

/// The tier names the status line can carry as its debug selector.
const TIERS: [&str; 5] = [
    "terminal-file-status-neutral",
    "terminal-file-status-small",
    "terminal-file-status-medium",
    "terminal-file-status-large",
    "terminal-file-status-too-large",
];

impl Files<'_> {
    /// Attach and replay a complete screen with `rows` (see [`row`]), whose hyperlink `1`, if any, goes to `link`.
    /// The attach is the [`FITTED`] size, which [`Files::rewrite`] and the tests' layouts (a cut path's head four
    /// columns short of the edge) count on.
    fn show(&mut self, rows: Vec<serde_json::Value>, link: Option<&str>) {
        let links = link.map_or(serde_json::json!([]), |uri| serde_json::json!([["1", uri]]));
        self.attach_rows(serde_json::json!(rows), links);
        let asked = self
            .opened
            .borrow()
            .as_ref()
            .map(|(_, asked)| (asked.cols, asked.rows));
        assert_eq!(
            asked,
            Some(FITTED),
            "the premise: the terminal attached at the fitted size"
        );
    }

    /// Live output: `rows` rewritten, committed as revision `rev`, with hyperlink `1` going to `link`.
    fn rewrite(&mut self, rows: Vec<serde_json::Value>, link: Option<&str>, rev: u64) {
        let links = link.map_or(serde_json::json!([]), |uri| serde_json::json!([["1", uri]]));
        let message = serde_json::json!({"t":"rows","rows":rows,"links":links});
        self.fake().output(serde_json::from_value(message).unwrap());
        let frame = frame(rev, FITTED.0, FITTED.1);
        self.fake().output(serde_json::from_value(frame).unwrap());
        settle(self.cx);
        redraw(self.cx);
    }

    /// A plain click at `at`, where the pointer already rests, and the frame after it, in which a display a press
    /// closed comes back.
    fn click(&mut self, at: Point<Pixels>) {
        self.click_with(at, Modifiers::none());
    }

    /// [`Files::click`] with `modifiers` held: the terminal harness's press and release, and the frame after them,
    /// shown so that a second click counts.
    fn click_with(&mut self, at: Point<Pixels>, modifiers: Modifiers) {
        self.h.click_with(at, modifiers);
        test_support::show_next_frame(self.cx);
    }

    /// The checks the terminal started since the last call, by the path each asked about, all for session `s1`. Saves
    /// and copies it started meanwhile are kept in [`Files::downloads`] and [`Files::copies`].
    fn checks(&mut self) -> Vec<(String, FakeAnswer<FileStat>)> {
        let mut checks = Vec::new();
        for transfer in self.transfers.take() {
            match transfer {
                FakeTransfer::Stat {
                    session,
                    path,
                    answer,
                } => {
                    assert_eq!(
                        session, "s1",
                        "a check asks about the terminal's own session"
                    );
                    checks.push((path, answer));
                }
                FakeTransfer::Download {
                    session,
                    path,
                    open,
                    answer,
                    ..
                } => {
                    assert_eq!(session, "s1", "a save asks the terminal's own session");
                    self.downloads.push((path, open, Some(answer)));
                }
                FakeTransfer::DownloadBytes {
                    session,
                    path,
                    max_bytes,
                    answer,
                } => {
                    assert_eq!(session, "s1", "a copy asks the terminal's own session");
                    self.copies.push((path, max_bytes, Some(answer)));
                }
                other => panic!("a file link starts checks, saves and copies only: {other:?}"),
            }
        }
        checks
    }

    /// Answer the latest save the terminal asked for, which must not have been answered yet, and draw the outcome. No
    /// check may be in flight: collecting the saves takes the checks too.
    fn save(&mut self, result: Result<SavedDownload, TransferError>) {
        assert!(
            self.checks().is_empty(),
            "the premise: no check is in flight"
        );
        let answer = self
            .downloads
            .last_mut()
            .and_then(|(_, _, answer)| answer.take())
            .expect("the premise: a save waits for its answer");
        answer.answer(result);
        settle(self.cx);
        redraw(self.cx);
    }

    /// The status line at the top of the terminal, as it reads.
    fn status(&mut self) -> Option<String> {
        test_support::label(self.cx, "terminal-file-message-line")
    }

    /// The one check started since the last call, which must have asked about `path`.
    fn check(&mut self, path: &str) -> FakeAnswer<FileStat> {
        let mut checks = self.checks();
        assert_eq!(checks.len(), 1, "one check went out");
        let (asked, answer) = checks.remove(0);
        assert_eq!(asked, path);
        answer
    }

    /// Give a check its answer and show the result, so that a click on the path counts (R-M5XPE).
    /// [`Files::draw_answer`] stops before it is shown.
    fn answer(&mut self, answer: FakeAnswer<FileStat>, stat: FileStat) {
        answer.answer(Ok(stat));
        settle(self.cx);
        redraw(self.cx);
        test_support::show_next_frame(self.cx);
    }

    /// Give a check its answer and draw the result without showing the frame: what GPUI does when a key arrives while
    /// the window is dirty. Only the wait for the screen keeps a click from counting then.
    fn draw_answer(&mut self, answer: FakeAnswer<FileStat>, stat: FileStat) {
        answer.answer(Ok(stat));
        settle(self.cx);
        redraw(self.cx);
        let owner = self.owner.clone();
        let visibility = self.cx.update(|window, cx| {
            let drawn = owner
                .read(cx)
                .disclosure_drawn()
                .expect("the premise: a panel was asked for");
            disclosure::visibility(&drawn, window, cx)
        });
        assert_eq!(
            visibility,
            Err(Hidden::Unpresented),
            "the premise: the panel is drawn whole and only waits for the screen"
        );
    }

    /// Whether the file display is back in full and on screen, so that a press now would count as one about it
    /// ([`Files::shown`] is true a frame earlier, when it is only drawn).
    fn display_counts(&mut self) -> bool {
        let owner = self.owner.clone();
        self.cx.update(|window, cx| {
            let drawn = owner.read(cx).disclosure_drawn();
            drawn.is_some_and(|drawn| disclosure::visibility(&drawn, window, cx) == Ok(()))
        })
    }

    /// Put away a preview that would have admitted a click, using Escape's dismissal. The pointer must still
    /// rest on the ready file so the next click tests the missing preview and not a pending check.
    fn dismiss_preview(&mut self) {
        assert!(self.display_counts());
        self.cx.update(|window, cx| {
            assert!(crate::layers::dismiss_top(window, cx));
        });
        settle(self.cx);
        redraw(self.cx);
        assert!(!self.shown() && self.pointer());
    }

    /// Whether the file display is drawn.
    fn shown(&mut self) -> bool {
        self.cx.debug_bounds(PANEL_ID).is_some()
    }

    /// The accessible name of the display's line drawn under `id`.
    fn line(&mut self, id: &str) -> Option<String> {
        test_support::label(self.cx, id)
    }

    /// The tier the status line shows, by its old `data-tier` name.
    fn tier(&mut self) -> Option<&'static str> {
        TIERS
            .into_iter()
            .find(|selector| self.cx.debug_bounds(selector).is_some())
            .map(|selector| selector.trim_start_matches("terminal-file-status-"))
    }

    /// The resolved paths of the clicks a check admitted so far: the saves the terminal asked the helm for.
    fn admitted(&mut self) -> Vec<String> {
        // A check drained here would be dropped, which answers it as a lost connection.
        assert!(
            self.checks().is_empty(),
            "the premise: no check is in flight"
        );
        self.downloads
            .iter()
            .map(|(path, ..)| path.clone())
            .collect()
    }

    /// The refused click's explanation at the top of the terminal, if one shows.
    fn refusal(&mut self) -> Option<String> {
        test_support::label(self.cx, "terminal-link-refusal")
    }

    /// Whether the owner draws the pointing hand over the link the pointer rests on, as its render asks
    /// (`AttachedTerminal::points_at_link`; the test platform does not report the cursor it was asked for).
    fn pointer(&mut self) -> bool {
        let owner = self.owner.clone();
        self.cx.update(|_, cx| owner.read(cx).points_at_link(cx))
    }

    /// Inspect all three affordances together at an intentionally pending or unsuccessful check boundary.
    fn assert_silent_hover(&mut self) {
        assert!(!self.shown(), "no file disclosure");
        assert!(!self.pointer(), "no pointing hand");
        let owner = self.owner.clone();
        assert_eq!(
            self.cx.update(|_, cx| owner.read(cx).underlined_rows(cx)),
            []
        );
    }

    /// Rest on `at`, the printed path `path`, and answer its check: a ready file of `size` bytes at `path`, resolved
    /// against `/work` when relative.
    fn checked(&mut self, at: Point<Pixels>, path: &str, size: u64) {
        self.rest_on(at);
        let answer = self.check(path);
        let resolved = if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/work/{path}")
        };
        self.answer(answer, ready(&resolved, size));
    }
}

// ---- Hover and check -------------------------------------------------------------------------------------------------

/// A printed path checks silently. Once ready, the underline and pointing hand accompany the three-line disclosure,
/// which gives the user the resolved path they are about to download.
#[gpui::test]
fn a_hover_is_silent_until_the_host_confirms_the_file_is_ready(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "see notes.txt now", false)], None);
    let on = h.at_cell(5, 0);
    h.rest_on(on);
    let answer = h.check("notes.txt");
    h.assert_silent_hover();

    h.answer(answer, ready("/work/notes.txt", 4800));
    assert!(h.shown());
    assert!(h.pointer());
    let owner = h.owner.clone();
    assert_eq!(
        h.cx.update(|_, cx| owner.read(cx).underlined_rows(cx)),
        [(0, 4..13)]
    );
    assert_eq!(h.line("terminal-file-name").as_deref(), Some("notes.txt"));
    assert_eq!(
        h.line("terminal-file-directory").as_deref(),
        Some("build-box:/work/")
    );
    assert_eq!(h.line("terminal-file-status").as_deref(), Some("4.8 KB"));
    let hint = h.line("terminal-file-hint").unwrap();
    assert!(hint.starts_with(" · click to download · "), "{hint:?}");
    assert_eq!(h.tier(), Some("small"));

    h.click(on);
    assert_eq!(h.admitted(), ["/work/notes.txt"]);
    assert_eq!(h.refusal(), None);
}

/// Evidence belongs to one hover: a check answered for an earlier hover must not stand for a later one, and a pending
/// check must not outlive the pointer (R-HDDB6: "Each hover checks afresh ... Leaving cancels it"). Specified (the old
/// "real departure aborts and hides, and a later same-path hover checks afresh", and the e2e "leaving cancels lookup
/// and the next hover checks again"): leaving while checking abandons the request and hides the display; the next
/// hover on the same path asks again, and its answer shows. A step to another tab abandons a pending check at once,
/// although the terminal isn't drawn again.
#[gpui::test]
fn each_hover_checks_afresh_and_leaving_cancels(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "fresh.txt", false)], None);
    let (on, off) = (h.at_cell(2, 0), h.at_cell(40, 5));
    h.rest_on(on);
    let first = h.check("fresh.txt");
    h.rest_on(off);
    assert!(first.abandoned(), "leaving dropped the check");
    assert!(!h.shown(), "and its display");

    h.rest_on(on);
    let second = h.check("fresh.txt");
    assert!(!second.abandoned());
    h.answer(second, ready("/work/fresh.txt", 8));
    assert_eq!(h.line("terminal-file-status").as_deref(), Some("8 B"));

    h.rest_on(off);
    h.rest_on(on);
    let third = h.check("fresh.txt");
    assert!(!third.abandoned(), "the premise: still pending");
    h.hide();
    assert!(third.abandoned(), "so did hiding the tab");
}

// ---- Tiers and refusals ----------------------------------------------------------------------------------------------

/// Failed checks and non-downloadable paths leave no affordance or notice. A redraw that preserves a settled check
/// must also stay quiet on the wire, since a resting pointer can sit over a refused path through many frames. A file
/// over the download limit is the one refusal that is disclosed; its own tests follow. Specified (R-F53V8: "all other
/// non-downloadable paths stay silent"; R-HS80C): a missing path, a directory, an unreadable file, something other than
/// a regular file and a failed check each get no disclosure, underline or pointing hand, and a click on them transfers
/// nothing and explains nothing.
#[gpui::test]
fn unsuccessful_file_checks_stay_silent_and_admit_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    use DownloadFileStatus::{Folder, NotFound, NotReadable, NotRegular};
    let cases = [
        ("missing.txt", NotFound, 0),
        ("folder.dir", Folder, 0),
        ("private.txt", NotReadable, 0),
        ("fifo.sock", NotRegular, 0),
    ];
    let mut rows: Vec<_> = (0u64..)
        .zip(cases.clone())
        .map(|(line, (name, ..))| row(line, name, false))
        .collect();
    rows.push(row(5, "gone.txt", false));
    h.show(rows, None);
    for (row, (name, status, size)) in (0u16..).zip(cases) {
        let at = h.at_cell(1, row);
        h.rest_on(at);
        let answer = h.check(name);
        let mut stat = ready(&format!("/work/{name}"), size);
        stat.info.status = status;
        h.answer(answer, stat);
        h.assert_silent_hover();
        h.click(at);
        assert_eq!(h.admitted(), Vec::<String>::new(), "{name}");
        assert_eq!(h.refusal(), None, "{name}");
    }
    h.rewrite(vec![row(7, "other output", false)], None, 2);
    assert!(
        h.checks().is_empty(),
        "the same refused link is the same hover"
    );
    h.assert_silent_hover();

    let at = h.at_cell(1, 5);
    h.rest_on(at);
    let answer = h.check("gone.txt");
    answer.answer(Err(TransferError::Lost("connection reset".into())));
    settle(h.cx);
    redraw(h.cx);
    h.assert_silent_hover();
    h.click(at);
    assert_eq!(h.admitted(), Vec::<String>::new());
    assert_eq!(h.refusal(), None);
}

// ---- A file over the download limit ---------------------------------------------------------------------------------

impl Files<'_> {
    /// Every press chord a click on a file can carry on a Mac, the platform these tests run the terminal as: plain,
    /// Shift alone, the opening modifier and the copy chord.
    fn every_click_chord() -> [Modifiers; 4] {
        [
            Modifiers::none(),
            Modifiers {
                shift: true,
                ..Modifiers::none()
            },
            Modifiers {
                platform: true,
                ..Modifiers::none()
            },
            copy_chord(Platform::Mac),
        ]
    }

    /// Click `at` with every chord in turn and require that none did anything a click on a file can do: no save, no
    /// copy, no refusal and no status line.
    fn assert_every_click_does_nothing(&mut self, at: Point<Pixels>) {
        for modifiers in Self::every_click_chord() {
            self.click_with(at, modifiers);
            assert_eq!(self.admitted(), Vec::<String>::new(), "{modifiers:?}");
            assert_eq!(
                self.copied(),
                Vec::<(String, usize)>::new(),
                "{modifiers:?}"
            );
            assert_eq!(self.refusal(), None, "{modifiers:?}");
            assert_eq!(self.status(), None, "{modifiers:?}");
        }
    }
}

/// A path to a file that exists but is too large to download used to show nothing on hover, so it looked like a broken
/// link (the report that started this was a video over the limit); the disclosure says what the file is and why
/// nothing will happen. It must not look clickable, since no click can transfer it. Specified (R-F53V8, R-PEJ30,
/// R-HS80C): a check the host answers as too large shows the disclosure with the name, `host:directory`, the decimal
/// size in the red tier and exactly ` · too large to download (100 MB limit)` in place of action hints, with no
/// underline and no pointing hand.
#[gpui::test]
fn a_file_over_the_download_limit_is_disclosed_without_inviting_a_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "see videos/demo.mp4 now", false)], None);
    let on = h.at_cell(8, 0);
    h.rest_on(on);
    let answer = h.check("videos/demo.mp4");
    h.assert_silent_hover();

    h.answer(answer, too_large("/work/videos/demo.mp4", 250_000_000));
    assert!(h.shown(), "the disclosure shows");
    assert_eq!(h.line("terminal-file-name").as_deref(), Some("demo.mp4"));
    assert_eq!(
        h.line("terminal-file-directory").as_deref(),
        Some("build-box:/work/videos/")
    );
    assert_eq!(h.line("terminal-file-status").as_deref(), Some("250 MB"));
    assert_eq!(
        h.line("terminal-file-hint").as_deref(),
        Some(" · too large to download (100 MB limit)")
    );
    assert_eq!(h.tier(), Some("too-large"));
    assert!(!h.pointer(), "no pointing hand");
    let owner = h.owner.clone();
    assert_eq!(
        h.cx.update(|_, cx| owner.read(cx).underlined_rows(cx)),
        [],
        "no underline"
    );
}

/// The disclosure explains that the file cannot be downloaded, so every click on the path must match it: a refusal
/// advising the user to hover again or enlarge the window would promise a transfer that cannot happen, and a copy
/// chord must not throw away the user's selection for a copy that will not run. Specified (R-F53V8: "non-clickable";
/// R-FAC96): with the disclosure painted in full, a plain click, Shift alone, the opening modifier and the copy chord
/// each save, open and copy nothing, show no refusal and no status line; the copy chord does not clear an earlier
/// selection for the file, as it does for a downloadable one, but keeps it, its Shift extending it as on any text.
#[gpui::test]
fn every_click_on_a_file_over_the_download_limit_does_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(0, "big.bin", false), row(1, "some other text", false)],
        None,
    );
    let (from, to) = (h.at_cell(0, 1), h.at_cell(8, 1));
    h.drag(from, to, Modifiers::none());
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    let answer = h.check("big.bin");
    h.answer(answer, too_large("/work/big.bin", 100_000_001));
    assert!(h.shown(), "the premise: the disclosure painted");
    assert!(
        h.selection().is_some_and(|selection| !selection.is_empty()),
        "the premise: text is selected"
    );
    h.click_with(on, copy_chord(Platform::Mac));
    assert!(
        h.selection().is_some_and(|selection| !selection.is_empty()),
        "a copy chord on a file it cannot copy keeps the selection (its Shift extends it as on any text)"
    );
    h.assert_every_click_does_nothing(on);
}

/// A clipped or covered disclosure refuses a downloadable file's click with advice to hover again or enlarge the
/// window, but for a file over the limit that advice would lead nowhere: seen in full, its click still does nothing.
/// Specified (R-FAJVX, R-E8249: the refusal is a downloadable file's): with the disclosure staged past the window's
/// bottom edge, and then, drawn again in full, with another surface over its stripe, every click chord does nothing and
/// explains nothing.
#[gpui::test]
fn a_clipped_or_covered_over_limit_disclosure_refuses_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(vec![row(0, "/work/big.bin", false)], None);
    let on = h.at_cell(3, 0);
    h.rest_on(on);
    let answer = h.check("/work/big.bin");
    h.answer(answer, too_large("/work/big.bin", 100_000_001));
    for modifiers in Files::every_click_chord() {
        // Each click's press closes the disclosure, and the frame after it draws it again, so it is clipped anew.
        h.stage_off_window();
        h.click_with(on, modifiers);
        assert_eq!(h.refusal(), None, "clipped, {modifiers:?}");
    }
    assert_eq!(h.admitted(), Vec::<String>::new());
    assert_eq!(h.copied(), Vec::<(String, usize)>::new());

    // No refusal withdrew the hover, so the same check stands and its disclosure is drawn again, in full now.
    assert!(
        h.checks().is_empty(),
        "the premise: the hover kept its check"
    );
    for modifiers in Files::every_click_chord() {
        // A press closes the cover as it closes the disclosure, so each click gets a cover of its own.
        let panel = test_support::bounds(h.cx, "terminal-file-disclosure");
        h.cover_at(
            point(panel.left().ceil() - px(15.), panel.top().ceil()),
            false,
        );
        let cover = test_support::bounds(h.cx, "terminal-test-cover");
        assert!(
            panel.intersects(&cover) && !cover.contains(&on),
            "the premise: the cover is over the panel, not the pointer"
        );
        h.click_with(on, modifiers);
        assert_eq!(h.refusal(), None, "covered, {modifiers:?}");
    }
    assert_eq!(h.admitted(), Vec::<String>::new());
    assert_eq!(h.copied(), Vec::<(String, usize)>::new());
    assert_eq!(h.status(), None);
}

/// A panel that opens over its own pointer is held back, for a file over the limit as for any other, or it would
/// flicker open and shut; but the "not visible" refusal a downloadable file's click gets there would tell the user to
/// enlarge the window for a transfer that cannot happen. Specified (R-8CCXS: the refusal is a downloadable file's): a
/// too-large file's panel that painted over the pointer is held back without being recorded for a refusal, and every
/// click chord on the path then does nothing and explains nothing.
#[gpui::test]
fn a_held_back_over_limit_panel_refuses_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.cx.simulate_resize(gpui::size(px(520.), px(300.)));
    h.show(vec![row(0, "/work/report.mp4", false)], None);
    let on = h.at_cell(3, 0);
    h.rest_on(on);
    let answer = h.check("/work/report.mp4");
    let resolved = format!("/work/{}report.mp4", "deep/".repeat(420));
    h.answer(answer, too_large(&resolved, 100_000_001));
    let owner = h.owner.clone();
    assert!(
        h.cx.update(|_, cx| owner.read(cx).display_waits_for_hover()),
        "the premise: the panel painted over the pointer and was held back"
    );
    assert!(
        !h.cx
            .update(|_, cx| owner.read(cx).file_disclosure_held_back("/work/report.mp4")),
        "but not recorded for a refusal"
    );
    assert!(!h.shown(), "the panel is gone");
    h.assert_every_click_does_nothing(on);
}

/// A held-back panel's hold must end when output replaces the path under the resting pointer, or the new path, which
/// may well be a downloadable file, gets no check, underline or panel until the pointer moves. A too-large file's
/// panel takes part in that like any other: only whether its click is refused differs, and an earlier version that
/// remembered only refusable panels left a too-large file's hold in place across the rewrite. Specified (R-7V1TS: a
/// changed link is a new hover and checks again; R-8CCXS): with a too-large file's panel held back over the resting
/// pointer, output that rewrites the row with another path of the same length starts a check of that path; when that
/// check finds a downloadable file whose panel is held back in its turn, that panel is recorded for a refusal, and a
/// click there transfers nothing and gets the "not visible" explanation.
#[gpui::test]
fn output_replacing_a_held_back_over_limit_path_checks_the_new_path(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.simulate_resize(gpui::size(px(520.), px(300.)));
    h.show(vec![row(0, "/work/report.mp4", false)], None);
    let on = h.at_cell(3, 0);
    h.rest_on(on);
    let answer = h.check("/work/report.mp4");
    let resolved = format!("/work/{}report.mp4", "deep/".repeat(420));
    h.answer(answer, too_large(&resolved, 100_000_001));
    let owner = h.owner.clone();
    assert!(
        h.cx.update(|_, cx| owner.read(cx).display_waits_for_hover()),
        "the premise: the too-large file's panel painted over the pointer and was held back"
    );
    assert!(
        !h.cx
            .update(|_, cx| owner.read(cx).file_disclosure_held_back("/work/report.mp4")),
        "the premise: as a panel whose click stays silent"
    );

    // The same cells, so the pointer stays on the link and only the output says this is a new hover.
    h.rewrite(vec![row(0, "/work/report.pdf", false)], None, 2);
    let answer = h.check("/work/report.pdf");
    let resolved = format!("/work/{}report.pdf", "deep/".repeat(420));
    h.answer(answer, ready(&resolved, 2000));
    assert!(
        h.cx.update(|_, cx| owner.read(cx).file_disclosure_held_back("/work/report.pdf")),
        "the new path's downloadable panel is held back in its turn, for a refusal"
    );
    h.click(on);
    assert_eq!(h.admitted(), Vec::<String>::new());
    assert_eq!(h.refusal().as_deref(), Some(FILE_REFUSAL));
}

// ---- Admission -------------------------------------------------------------------------------------------------------

const FILE_NOT_SHOWN: &str = "Can't download file: the file preview wasn't fully shown when you clicked. Move the pointer away and hover again.";
const COPY_NOT_SHOWN: &str = "Can't copy file: the file preview wasn't fully shown when you clicked. Move the pointer away and hover again.";

/// Escape closed a preview that fit. Enlarging the window won't help. Each click, including the second press of
/// a double-click and a fresh attempt at the same spot, must explain how to see the preview again (R-FAJVX).
#[gpui::test]
fn a_closed_file_preview_says_to_hover_again_on_every_click(cx: &mut TestAppContext) {
    let [plain, _, open, copy] = Files::every_click_chord();
    for (modifiers, words) in [
        (plain, FILE_NOT_SHOWN),
        (open, FILE_NOT_SHOWN),
        (copy, COPY_NOT_SHOWN),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.on(Platform::Mac);
        h.show(vec![row(6, "/work/report.pdf", false)], None);
        let on = h.at_cell(3, 6);
        h.checked(on, "/work/report.pdf", 10);
        h.dismiss_preview();

        for count in [1, 2, 1] {
            h.nth_click_at(on, count, modifiers);
            assert_eq!(
                h.refusal().as_deref(),
                Some(words),
                "{modifiers:?}, {count}"
            );
            assert!(h.admitted().is_empty() && h.copied().is_empty());
        }
        app.quit();
    }
}

/// Dismissing upload messages can uncover a downloadable path. If its preview opens before the second press of a
/// double-click, that press closes the preview without reaching the terminal. The preview must come back, and a fresh
/// click must download at once instead of being told to move the pointer away (R-EDBS2, R-M5XPE).
#[test]
fn a_repeated_upload_dismiss_click_leaves_the_file_preview_usable() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        // Dismiss is at the right edge. Every row ends in the path so the button's height doesn't matter.
        let line = format!(
            "{:>width$}",
            "/work/report.pdf",
            width = usize::from(FITTED.0)
        );
        h.show(
            (0..u64::from(FITTED.1))
                .map(|n| row(n, &line, false))
                .collect(),
            None,
        );
        let owner = h.owner.clone();
        h.choose(&owner);
        h.fill_strip(3);
        let at = test_support::center(h.cx, attachments::DISMISS_ID);
        h.rest_on(at);
        assert!(h.checks().is_empty(), "the strip covers the path");
        h.nth_click_at(at, 1, Modifiers::none());
        redraw(h.cx);
        assert!(!test_support::drawn(h.cx, attachments::STRIP_ID));
        h.checked(at, "/work/report.pdf", 10);
        assert!(h.display_counts(), "the premise: the preview is on screen");

        h.nth_click_at(at, 2, Modifiers::none());
        redraw(h.cx);
        test_support::show_next_frame(h.cx);
        assert!(h.admitted().is_empty());
        assert_eq!(h.refusal(), None);
        assert!(h.display_counts(), "the preview came back");

        h.click(at);
        assert_eq!(h.refusal(), None);
        assert_eq!(h.admitted(), ["/work/report.pdf"]);
    });
}

/// A popover can take the hover where the dismissed preview used to be. The terminal holds the preview back
/// because its last bounds include the pointer, even though it fit above the pointer when it opened (R-8CCXS).
#[gpui::test]
fn a_hold_over_a_dismissed_file_preview_says_to_hover_again(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.simulate_resize(gpui::size(px(820.), px(500.)));
    let text = format!("{}report.txt", " ".repeat(67));
    h.show(vec![row(20, &text, false)], None);
    // Near the bottom right the preview opens above the pointer and shifts left to fit. Moving up within the
    // same cell reaches those bounds without reopening the preview.
    let on = h.at_cell(73, 20) + point(px(0.), px(6.));
    h.checked(on, "report.txt", 10);
    let panel = test_support::bounds(h.cx, PANEL_ID);
    h.dismiss_preview();
    let there = on - point(px(0.), px(14.));
    assert!(panel.contains(&there) && !panel.contains(&on));
    h.rest_on(there);
    assert!(!h.shown() && h.pointer());
    h.cover_at(there - point(px(8.), px(8.)), false);
    test_support::show_next_frame(h.cx);
    assert!(test_support::bounds(h.cx, "terminal-test-cover").contains(&there));
    let owner = h.owner.clone();
    assert!(h.cx.update(|_, cx| owner.read(cx).file_disclosure_held_back("report.txt")));
    h.cx.update(|window, cx| {
        assert!(crate::layers::dismiss_top(window, cx));
    });
    settle(h.cx);
    redraw(h.cx);
    assert!(h.cx.debug_bounds("terminal-test-cover").is_none());
    h.click(there);
    assert_eq!(h.refusal().as_deref(), Some(FILE_NOT_SHOWN));
    assert!(h.admitted().is_empty());
}

/// The refusal belongs to the link, even when output puts a new path in exactly the same cells. Without moving
/// the pointer, the replacement gets its own check, preview and chance to download (R-7V1TS).
#[gpui::test]
fn output_replacing_a_refused_file_checks_the_new_path(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(6, "/work/report.txt", false)], None);
    let on = h.at_cell(3, 6);
    h.checked(on, "/work/report.txt", 10);
    h.stage_off_window();
    h.click(on);
    assert_eq!(h.refusal().as_deref(), Some(FILE_REFUSAL));
    h.rewrite(vec![row(6, "/work/report.pdf", false)], None, 2);
    let answer = h.check("/work/report.pdf");
    h.answer(answer, ready("/work/report.pdf", 10));
    assert!(h.display_counts());
    h.click(on);
    assert_eq!(h.admitted(), ["/work/report.pdf"]);
}

/// The preview ran past the window's bottom edge. A repeat click must remember that it didn't fit even though
/// the first refusal closed it. Changing the action to Copy changes only the verb. Moving to another cell of the
/// path checks afresh and lets the user see the whole preview and download the file (R-FAJVX).
#[gpui::test]
fn a_click_whose_file_details_are_not_fully_visible_is_refused(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(vec![row(6, "/work/report.pdf", false)], None);
    let on = h.at_cell(3, 6);
    h.rest_on(on);
    let answer = h.check("/work/report.pdf");
    h.answer(answer, ready("/work/report.pdf", 2000));
    h.stage_off_window();
    h.click(on);
    assert_eq!(h.admitted(), Vec::<String>::new(), "nothing is admitted");
    assert_eq!(
        h.refusal().as_deref(),
        Some(FILE_REFUSAL),
        "and the terminal says why"
    );
    assert!(!h.shown(), "the display does not sit over the explanation");
    h.nth_click_at(on, 2, Modifiers::none());
    assert_eq!(h.refusal().as_deref(), Some(FILE_REFUSAL));
    h.click(on);
    assert_eq!(h.refusal().as_deref(), Some(FILE_REFUSAL));
    h.click_with(on, copy_chord(Platform::Mac));
    assert_eq!(h.refusal().as_deref(), Some(COPY_REFUSAL));
    assert!(h.admitted().is_empty() && h.copied().is_empty());

    let again = h.at_cell(5, 6);
    h.rest_on(again);
    let answer = h.check("/work/report.pdf");
    h.answer(answer, ready("/work/report.pdf", 2000));
    h.click(again);
    assert_eq!(h.admitted(), ["/work/report.pdf"]);
}

/// A file panel held back over its own pointer still explains a refused transfer and replaces any earlier result.
/// Rewriting its path starts a new check, even if output later puts the original text back under the resting pointer.
#[gpui::test]
fn a_file_panel_held_back_over_its_pointer_explains_the_refusal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.simulate_resize(gpui::size(px(520.), px(300.)));
    h.show(
        vec![
            row(6, "/work/report.pdf", false),
            row(7, "notes.txt", false),
        ],
        None,
    );
    let previous = h.at_cell(3, 7);
    h.checked(previous, "notes.txt", 10);
    h.click(previous);
    h.save(Ok(saved(
        "/home/u/Downloads/notes.txt",
        OpenOutcome::NotAsked,
    )));
    assert!(h.status().is_some(), "an earlier save is still on screen");
    let on = h.at_cell(3, 6);
    h.rest_on(on);
    let answer = h.check("/work/report.pdf");
    let resolved = format!("/work/{}report.pdf", "deep/".repeat(420));
    h.answer(answer, ready(&resolved, 2000));
    let owner = h.owner.clone();
    assert!(
        h.cx.update(|_, cx| owner.read(cx).file_disclosure_held_back("/work/report.pdf")),
        "the panel painted over the pointer and was held back"
    );
    assert!(!h.shown(), "the file panel is gone");
    h.click(on);
    assert_eq!(
        h.admitted(),
        ["/work/notes.txt"],
        "no new transfer was admitted"
    );
    assert_eq!(h.refusal().as_deref(), Some(FILE_REFUSAL));

    h.rewrite(vec![row(6, "/work/plans.pdf", false)], None, 2);
    let intervening = h.check("/work/plans.pdf");
    h.rewrite(vec![row(6, "/work/report.pdf", false)], None, 3);
    assert!(intervening.abandoned(), "the old hover's check was retired");
    let pending = h.check("/work/report.pdf");
    h.click(on);
    assert!(
        !pending.abandoned(),
        "the replacement check is still outstanding"
    );
    assert_eq!(h.refusal(), None, "the pending check stays silent");
    assert_eq!(h.status(), None, "the earlier save does not come back");
    assert_eq!(h.admitted(), ["/work/notes.txt"]);
}

/// A covering popover may disappear on mouse down. The release preserves the frame's refusal even when the blocker
/// overlaps only the stripe of an otherwise visible file panel. A second click must remember the cover even
/// though there's nothing left on screen to detect.
#[gpui::test]
fn a_covered_file_panel_refuses_the_transfer_even_if_the_press_dismisses_the_cover(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.show(vec![row(0, "report.pdf", false)], None);
    let on = h.at_cell(3, 0);
    h.checked(on, "report.pdf", 2000);
    assert!(h.pointer(), "the host check found a ready file");
    let panel = test_support::bounds(h.cx, "terminal-file-disclosure");
    h.cover_at(
        point(panel.left().ceil() - px(15.), panel.top().ceil()),
        false,
    );
    let cover = test_support::bounds(h.cx, "terminal-test-cover");
    assert!(panel.intersects(&cover) && !cover.contains(&on));
    assert!(
        cover.right() - panel.left() < px(3.),
        "only the stripe is covered"
    );
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(
        h.cx.debug_bounds("terminal-test-cover").is_none(),
        "the press closed the cover"
    );
    h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.admitted(), Vec::<String>::new());
    let words = "Can't download file: the file preview is covered by another panel. Move the pointer and hover again.";
    assert_eq!(h.refusal().as_deref(), Some(words));
    h.click(on);
    assert_eq!(h.refusal().as_deref(), Some(words));
    assert!(h.admitted().is_empty());
}

/// A drag across a link must never download it (R-Y6G4A: "Dragging across a terminal link never ... downloads a
/// file"), while a hand's small jitter must still count as a click. Specified (the old "file transfers refuse gestures
/// the terminal did not admit as clicks"): over a ready check, a press dragged past the jitter and released is not
/// admitted, nor is one that wanders off and comes back; a press released 3 pixels away is.
#[gpui::test]
fn a_drag_across_a_checked_path_is_never_admitted(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "build/output.zip done", false)], None);
    let on = h.at_cell(4, 0);
    h.rest_on(on);
    let answer = h.check("build/output.zip");
    h.answer(answer, ready("/work/build/output.zip", 5));
    let far = on + point(px(30.), px(0.));
    for back in [far, on] {
        assert_eq!(
            h.line("terminal-file-status").as_deref(),
            Some("5 B"),
            "the premise: the check is ready before the drag"
        );
        h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_move(far, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_move(back, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_up(back, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.admitted(), Vec::<String>::new(), "a drag is no click");
        // Resting on the path again; should the drag have left it, its check was dropped, and the new one is answered.
        h.rest_on(on);
        for (_, answer) in h.checks() {
            h.answer(answer, ready("/work/build/output.zip", 5));
        }
    }
    assert_eq!(h.line("terminal-file-status").as_deref(), Some("5 B"));
    let nudged = on + point(px(3.), px(0.));
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(nudged, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_up(nudged, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(
        h.admitted(),
        ["/work/build/output.zip"],
        "jitter is still a click"
    );
}

// ---- What a click is judged on ---------------------------------------------------------------------------------------

/// A check vouches for the text it was shown for, so what counts as "the same link" is the whole of a click's safety:
/// too loose, and a click transfers a file the user never saw checked; too strict, and redraws withdraw good clicks.
/// Specified: a hover's ready check on a printed path admits a link with the same cells and the same path, whatever
/// rows around it it reads; another start or end cell, or other text over the same cells, is not admitted, and nothing
/// is while the check is not a ready file. A file over the download limit is disclosed at the same cells but never
/// admitted (R-HS80C), and no other refusal and no pending check is disclosed.
#[test]
fn ready_for_requires_the_same_cells_and_file() {
    use farhelm_grid_model::{Position, Selection, SelectionMode};
    let span = |from: u16, to: u16| {
        vec![Selection::new(
            Position { line: 4, col: from },
            Position { line: 4, col: to },
            SelectionMode::Linear,
        )]
    };
    let checked = TerminalLink {
        kind: LinkKind::Path,
        uri: "/work/a.txt".into(),
        ranges: span(0, 11),
        evidence: [2, 3, 4, 5, 6].into_iter().collect(),
        label: String::new(),
        osc: None,
        unseen: false,
    };
    let mut files = FileLinks::new("s1".into(), None, |_| true);
    let hover = |check| Hover {
        link: LinkRange::Grid(checked.clone()),
        platform: Platform::Linux,
        check,
        staged: false,
        _stat: None,
    };
    files.hover = Some(hover(Check::Ready(ready("/work/a.txt", 3))));
    let with = |change: &dyn Fn(&mut TerminalLink)| {
        let mut link = checked.clone();
        change(&mut link);
        LinkRange::Grid(link)
    };
    let checked = LinkRange::Grid(checked.clone());
    assert!(files.ready_for(&checked));
    assert!(files.ready_for(&with(
        &|link| link.evidence = [3, 4, 5].into_iter().collect()
    )));
    assert!(
        !files.ready_for(&with(&|link| link.ranges = span(1, 11))),
        "another start"
    );
    assert!(
        !files.ready_for(&with(&|link| link.ranges = span(0, 12))),
        "another end"
    );
    assert!(
        !files.ready_for(&with(&|link| link.uri = "/work/b.txt".into())),
        "other text over the same cells"
    );
    assert!(files.disclosure_stat(&checked).is_some());
    let mut folder = ready("/work/a.txt", 3);
    folder.info.status = DownloadFileStatus::Folder;
    files.hover = Some(hover(Check::from_stat(folder)));
    assert!(!files.ready_for(&checked), "a refusal admits nothing");
    assert!(files.disclosure_stat(&checked).is_none(), "nor discloses");
    files.hover = Some(hover(Check::from_stat(too_large(
        "/work/a.txt",
        100_000_001,
    ))));
    assert!(
        !files.ready_for(&checked),
        "a file over the limit admits nothing"
    );
    assert!(
        files.disclosure_stat(&checked).is_some(),
        "but is disclosed"
    );
    assert!(
        files
            .disclosure_stat(&with(&|link| link.ranges = span(1, 11)))
            .is_none(),
        "only at the checked cells"
    );
    files.hover = Some(hover(Check::Checking));
    assert!(!files.ready_for(&checked), "nor does a check in flight");
    assert!(files.disclosure_stat(&checked).is_none());
}

/// A directly integrated agent's transcript keys its file hovers by a stretch of a row rather than by cells, and that
/// stretch must be judged as strictly as a grid link: a check vouches for one printed path in one place. Specified: a
/// ready check on a transcript stretch admits the same row, range and path; another row, another range or another path
/// is not admitted, and a grid link never matches a transcript stretch.
#[test]
fn ready_for_a_transcript_stretch_requires_the_same_row_range_and_file() {
    let checked = LinkRange::Span {
        row: 3,
        range: 4..15,
        path: "src/main.rs".into(),
    };
    let mut files = FileLinks::new("s1".into(), None, |_| true);
    files.hover = Some(Hover {
        link: checked.clone(),
        platform: Platform::Linux,
        check: Check::Ready(ready("/work/src/main.rs", 3)),
        staged: false,
        _stat: None,
    });
    let span = |row, range, path: &str| LinkRange::Span {
        row,
        range,
        path: path.into(),
    };
    assert!(files.ready_for(&checked));
    assert!(
        !files.ready_for(&span(4, 4..15, "src/main.rs")),
        "another row"
    );
    assert!(
        !files.ready_for(&span(3, 5..15, "src/main.rs")),
        "another range"
    );
    assert!(
        !files.ready_for(&span(3, 4..15, "src/lib.rs")),
        "another path"
    );
    let grid = LinkRange::Grid(TerminalLink {
        kind: LinkKind::Path,
        uri: "src/main.rs".into(),
        ranges: Vec::new(),
        evidence: Default::default(),
        label: String::new(),
        osc: None,
        unseen: false,
    });
    assert!(!files.ready_for(&grid), "a grid link is never a stretch");
}

/// Output under a resting pointer is the everyday case: a redraw that leaves the path's text as it was must keep the
/// check (or every prompt redraw would restart it and refuse clicks), while one that changes the text over the same
/// cells must withdraw it (R-M5XPE: "A partial redraw that changes the link text withdraws transfer and opening
/// permission"). Specified: with the pointer resting on a checked printed path, rewriting its own row with the same text,
/// then the row below, starts no check and a click is admitted each time; rewriting its cells with another path, with
/// the pointer still, starts a silent check of the new path and leaves a click there unadmitted.
#[gpui::test]
fn a_rewrite_under_the_pointer_withdraws_the_check_only_when_the_paths_text_changes(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.show(
        vec![row(6, "notes.txt", false), row(7, "other", false)],
        None,
    );
    let on = h.at_cell(2, 6);
    h.checked(on, "notes.txt", 10);
    h.rewrite(vec![row(6, "notes.txt", false)], None, 2);
    assert!(
        h.checks().is_empty(),
        "the same text on its own row is the same hover"
    );
    h.click(on);
    h.rewrite(vec![row(7, "other", false)], None, 3);
    assert!(
        h.checks().is_empty(),
        "and so is the same text on the row below"
    );
    h.click(on);
    assert_eq!(h.admitted(), ["/work/notes.txt", "/work/notes.txt"]);

    h.rewrite(vec![row(6, "plans.txt", false)], None, 4);
    let fresh = h.check("plans.txt");
    h.assert_silent_hover();
    h.click(on);
    assert_eq!(h.admitted().len(), 2, "the relabel withdrew the click");
    assert_eq!(h.refusal(), None);
    drop(fresh);
}

/// The press and release find the link again from the live text, so output that changes the path between the last
/// frame and the click must decide the click, not the display still on screen. Otherwise the click would download a
/// file whose name is no longer there. Specified: over a checked printed path with its display painted, output rewrites
/// its cells with another path and a click follows before the next frame, while the old path's display is still held.
/// Nothing is downloaded and no refusal shows, and the new path gets a check of its own.
///
/// NOTE: four checks each stop this click. The press compares the display's link with the one under the pointer, both
/// when it records whether the display was visible and when it decides whether the click is about the file. The press
/// also asks whether that link's own check is ready, and [`FileLinks::clicked`] asks again at the release. The test
/// fails only once all four are gone.
#[gpui::test]
fn a_click_right_after_output_changed_the_path_is_judged_on_the_new_text(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "notes.txt", false)], None);
    let on = h.at_cell(2, 0);
    h.checked(on, "notes.txt", 10);
    assert!(
        h.display_counts(),
        "the premise: a click on the old path would count"
    );
    let owner = h.owner.clone();
    h.cx.update(|window, cx| {
        let rows = serde_json::json!([row(0, "plans.txt", false)]);
        let hovered = output_before_redraw(&owner, rows, 2, cx);
        assert_eq!(
            hovered.as_deref(),
            Some("plans.txt"),
            "the premise: the pointer is over the new path"
        );
        let drawn = owner.read(cx).disclosure_drawn();
        assert!(
            drawn.is_some_and(|drawn| drawn.get().is_some()),
            "the premise: the old path's painted display is still held"
        );
        test_support::click_before_redraw(on, window, cx);
    });
    settle(h.cx);
    let _fresh = h.check("plans.txt");
    assert_eq!(h.admitted(), Vec::<String>::new());
    assert_eq!(h.refusal(), None);
}

/// The host can answer before the first disclosure frame. A click in that interval stays silent because the user
/// has yet to see the target. Once the same answer has painted, it admits a click.
#[gpui::test]
fn a_click_before_the_answer_has_painted_stays_silent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "/work/report.pdf", false)], None);
    let on = h.at_cell(3, 0);
    h.rest_on(on);
    let pending = h.check("/work/report.pdf");
    // Place the disclosure with one draw, then dispatch the click before the deferred popover paints.
    let owner = h.owner.clone();
    h.cx.update(|window, cx| {
        let files = owner.read(cx).files().clone();
        files.update(cx, |files, cx| {
            files.answered(Ok(ready("/work/report.pdf", 2000)), cx);
            let link = files.tracking().expect("the premise: the check is tracked");
            assert!(files.ready_for(link), "the premise: the host answered");
        });
        window.draw(cx).clear(cx);
        let drawn = owner
            .read(cx)
            .disclosure_drawn()
            .expect("the frame placed the disclosure");
        assert!(drawn.get().is_none(), "the popover has yet to paint");
        let down = MouseDownEvent {
            button: MouseButton::Left,
            position: on,
            modifiers: Modifiers::none(),
            click_count: 1,
            first_mouse: false,
        };
        let up = MouseUpEvent {
            button: MouseButton::Left,
            position: on,
            modifiers: Modifiers::none(),
            click_count: 1,
        };
        window.dispatch_event(PlatformInput::MouseDown(down), cx);
        window.dispatch_event(PlatformInput::MouseUp(up), cx);
    });
    settle(h.cx);
    assert_eq!(h.admitted(), Vec::<String>::new());
    assert_eq!(h.refusal(), None);
    h.answer(pending, ready("/work/report.pdf", 2000));
    assert!(h.shown(), "the premise: the ready answer painted");
    h.click(on);
    assert_eq!(h.admitted(), ["/work/report.pdf"]);
}

/// Why: a file's panel is where the user learns which file on the host the printed path really names, and GPUI can draw
/// it just to dispatch a key, before it reaches the screen. A click that counted then could download and open a file
/// the user was never shown (R-M5XPE). It must also stay silent, because the refusal's advice, to enlarge the window,
/// would be wrong about a panel that fits (R-FAJVX, R-E8249).
///
/// Spec: with a ready file's panel drawn in full but not yet shown, a plain click, the opening click and the copy click,
/// on either platform, save, open and copy nothing and explain nothing, even though the frame shows before the
/// release. Once it has been shown, a plain click saves the file.
#[gpui::test]
fn a_click_before_the_panel_is_shown_stays_silent(cx: &mut TestAppContext) {
    for platform in [Platform::Linux, Platform::Mac] {
        let open = match platform {
            Platform::Linux => Modifiers::control(),
            Platform::Mac => Modifiers::command(),
        };
        for modifiers in [Modifiers::none(), open, copy_chord(platform)] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            h.on(platform);
            h.show(vec![row(0, "/work/report.pdf", false)], None);
            let on = h.at_cell(3, 0);
            h.rest_on(on);
            let answer = h.check("/work/report.pdf");
            h.draw_answer(answer, ready("/work/report.pdf", 2000));

            h.cx.simulate_mouse_down(on, MouseButton::Left, modifiers);
            test_support::show_next_frame(h.cx);
            h.cx.simulate_mouse_up(on, MouseButton::Left, modifiers);
            settle(h.cx);
            let case = format!("{platform:?}, {modifiers:?}");
            assert_eq!(h.admitted(), Vec::<String>::new(), "{case}");
            assert_eq!(h.copied(), Vec::<(String, usize)>::new(), "{case}");
            assert_eq!(h.refusal(), None, "{case}");
            assert_eq!(h.status(), None, "{case}");

            test_support::show_next_frame(h.cx);
            h.click(on);
            assert_eq!(h.admitted(), ["/work/report.pdf"], "{case}");
            app.quit();
        }
    }
}

/// Why: the first press closes the panel's layer, and a mouse press draws no frame, so a second one can be judged with
/// the layer closed and the panel still waiting for the screen. Taking that for a panel outside the window told the
/// user to enlarge a window it fits (R-M5XPE, R-FAJVX).
///
/// Spec: with a ready file's panel drawn but not yet shown, two clicks handled before any other frame save nothing and
/// explain nothing.
#[gpui::test]
fn a_second_click_before_the_panel_is_shown_stays_silent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "/work/report.pdf", false)], None);
    let on = h.at_cell(3, 0);
    h.rest_on(on);
    let answer = h.check("/work/report.pdf");
    h.draw_answer(answer, ready("/work/report.pdf", 2000));
    h.cx.update(|window, cx| {
        test_support::click_before_redraw(on, window, cx);
        test_support::click_before_redraw(on, window, cx);
    });
    settle(h.cx);
    assert_eq!(h.refusal(), None);
    assert_eq!(h.admitted(), Vec::<String>::new());
}

/// Why: staying silent about a panel the user was about to see must not swallow the explanations of R-FAJVX. A panel
/// that runs off the window, or lies under another surface, does not become readable by waiting for the next frame, so
/// the user needs the advice whether or not the frame had been shown.
///
/// Spec: with a ready file's panel drawn but not yet shown, a click while it runs past the window's edge is refused as
/// not visible, and one while another surface covers it is refused as covered. Neither saves anything.
#[gpui::test]
fn a_clipped_or_covered_panel_refuses_even_before_it_is_shown(cx: &mut TestAppContext) {
    for covered in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.show(vec![row(0, "/work/report.pdf", false)], None);
        let on = h.at_cell(3, 0);
        h.rest_on(on);
        let answer = h.check("/work/report.pdf");
        h.draw_answer(answer, ready("/work/report.pdf", 2000));
        if covered {
            let panel = test_support::bounds(h.cx, PANEL_ID);
            h.cover_at(
                point(panel.left().ceil() - px(15.), panel.top().ceil()),
                false,
            );
        } else {
            h.stage_off_window();
        }
        let hidden = if covered {
            Hidden::Covered
        } else {
            Hidden::NotVisible
        };
        h.click(on);
        assert_eq!(
            h.refusal().as_deref(),
            hidden.file_words(ClickAction::Download)
        );
        assert_eq!(h.admitted(), Vec::<String>::new());
        app.quit();
    }
}

/// A press while the stat is pending cannot gain permission from an answer that lands before release.
#[gpui::test]
fn an_answer_landing_between_press_and_release_leaves_the_click_silent(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "notes.txt", false)], None);
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    let answer = h.check("notes.txt");
    h.assert_silent_hover();
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    answer.answer(Ok(ready("/work/notes.txt", 10)));
    settle(h.cx);
    redraw(h.cx);
    assert!(
        h.pointer(),
        "the premise: the file is ready before mouse-up"
    );
    h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.admitted(), Vec::<String>::new());
    assert_eq!(h.refusal(), None);
}

/// Restoring the same printed path can resolve to a different file. A press against the earlier disclosure cannot
/// authorize the replacement, even after the new disclosure has painted at the same cells.
#[gpui::test]
fn a_replacement_file_check_cannot_inherit_a_press(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "notes.txt", false)], None);
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    let original = h.check("notes.txt");
    h.answer(original, ready("/work/first/notes.txt", 10));
    assert_eq!(
        h.line("terminal-file-directory").as_deref(),
        Some("build-box:/work/first/"),
        "the premise: the original target painted before the press"
    );
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);

    h.rewrite(vec![row(0, "plans.txt", false)], None, 2);
    let intervening = h.check("plans.txt");
    h.rewrite(vec![row(0, "notes.txt", false)], None, 3);
    assert!(intervening.abandoned());
    let replacement = h.check("notes.txt");
    h.answer(replacement, ready("/work/second/notes.txt", 20));
    assert_eq!(
        h.line("terminal-file-directory").as_deref(),
        Some("build-box:/work/second/"),
        "the premise: the replacement target painted before release"
    );

    h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    redraw(h.cx);
    assert!(h.admitted().is_empty());
    assert_eq!(h.refusal(), None);

    h.click(on);
    assert_eq!(h.admitted(), ["/work/second/notes.txt"]);
}

/// R-F53V8: "only a downloadable file gets an underline, pointing hand and a disclosure", and the old app gave a
/// printed path the pointing hand only once its check was ready, so the hand never promises a click that would do
/// nothing. The old app also gave a program's `file://` hyperlink the hand at once; that hyperlink is now inert.
/// Specified: on a printed path, no hand while checking or after a refusal, and the hand once the file is ready;
/// resting on the cells of a program's `file://` hyperlink labelled with a path-shaped `report.txt` (the grid model
/// finds the hyperlink there), no link, no hand and no check at all, so neither the hyperlink nor its path-shaped label
/// is a file link.
#[gpui::test]
fn the_pointing_hand_waits_for_a_ready_check_on_a_printed_path(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(
        vec![
            row(0, "notes.txt", false),
            row(1, "report.txt", true),
            row(2, "folder.dir", false),
        ],
        Some("file:///work/report.txt"),
    );
    let printed = h.at_cell(2, 0);
    h.rest_on(printed);
    let answer = h.check("notes.txt");
    assert!(!h.pointer(), "checking");
    h.answer(answer, ready("/work/notes.txt", 10));
    assert!(h.pointer(), "ready");

    let folder = h.at_cell(2, 2);
    h.rest_on(folder);
    let answer = h.check("folder.dir");
    let mut refused = ready("/work/folder.dir", 0);
    refused.info.status = DownloadFileStatus::Folder;
    h.answer(answer, refused);
    assert!(!h.pointer(), "refused");

    assert_eq!(
        h.link_under((2, 1)),
        (
            false,
            false,
            false,
            false,
            Some("file:///work/report.txt".to_owned())
        ),
        "over the hyperlink's cells, no link, underline, hand or display"
    );
    assert!(
        h.checks().is_empty(),
        "a program's file hyperlink asks nothing"
    );
}

// ---- Where file clicks differ from web links -------------------------------------------------------------------------

/// The old app never withheld a press on a file link from a program under mouse reporting: only web links could be
/// withheld (terminal.js at the reference commit passes `link.web` to `interceptLinkPress`), and its release still
/// downloaded the file. Porting that, not redesigning it, means a program and Farhelm both get the click. Specified:
/// with the program reporting clicks, a click on a checked printed path is admitted, and the program hears the press and
/// the release.
#[gpui::test]
fn under_mouse_reporting_a_file_click_is_admitted_and_still_reported(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "notes.txt", false)], None);
    h.fake().output(mouse_mode("click"));
    settle(h.cx);
    let on = h.at_cell(2, 0);
    h.checked(on, "notes.txt", 10);
    drop(h.sent());
    h.click(on);
    assert_eq!(h.admitted(), ["/work/notes.txt"]);
    let reports: Vec<MouseEventKind> = h
        .sent()
        .into_iter()
        .filter_map(|(input, _)| match input {
            GridInput::Mouse { kind, .. } => Some(kind),
            _ => None,
        })
        .collect();
    assert!(
        reports.contains(&MouseEventKind::Down) && reports.contains(&MouseEventKind::Up),
        "the program heard the press and the release: {reports:?}"
    );
}

/// The Terminal settings' link choice is about web links (R-VSRPH: whether "PTY terminals' web links open in Farhelm"),
/// and the old app's file links downloaded without reading it (terminal.js at the reference commit: only `activateWeb`
/// passes the choice on). Specified: with the choice set to leave clicks to the program, a click on a checked printed
/// path is still admitted.
#[gpui::test]
fn a_file_click_is_farhelms_whatever_the_link_choice(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "notes.txt", false)], None);
    h.link_click("program");
    let choice = h.cx.update(|_, cx| {
        session::current_store(cx).and_then(|store| {
            let collections = store.read(cx).collections();
            let preferences = collections.get::<Preferences>(PREFERENCES_KEY)?;
            preferences.terminal_link_click.clone()
        })
    });
    assert_eq!(
        choice.as_deref(),
        Some("program"),
        "the premise: clicks are left to the program"
    );
    let on = h.at_cell(2, 0);
    h.checked(on, "notes.txt", 10);
    h.click(on);
    assert_eq!(h.admitted(), ["/work/notes.txt"]);
}

// ---- Downloads and the status line -----------------------------------------------------------------------------------

impl Files<'_> {
    /// The latest save the terminal asked for: its path and whether it asked to open the save.
    fn last_save(&mut self) -> (String, bool) {
        assert!(
            self.checks().is_empty(),
            "the premise: no check is in flight"
        );
        let (path, open, _) = self
            .downloads
            .last()
            .expect("the premise: a save was asked for");
        (path.clone(), *open)
    }
}

/// A save into Downloads under the name the helm chose, where the user can find it.
fn saved(path: &str, open: OpenOutcome) -> SavedDownload {
    SavedDownload {
        path: path.into(),
        open,
    }
}

/// The click is the whole point of a file link: it must ask the helm to save the very file the check disclosed, and
/// then say where it went, since the helm, not the user, picks a free name. Specified (R-M10FN: "The desktop app saves
/// into Downloads under a unique name and shows where it went"; R-N7S0F: "A plain click on a file link only downloads";
/// the save half of the e2e "file hover and complete browser download", and the old "modifier opening is native-only
/// and save outcomes survive opener refusal" for the plain case): a plain click asks the session's host for the
/// resolved path, without opening, and the status line says "Downloading…", then "Saved to" the path the helm answered;
/// a second click whose save the helm put under a free name shows that name.
#[gpui::test]
fn a_click_saves_into_downloads_and_the_line_says_where(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(6, "notes.txt", false)], None);
    let on = h.at_cell(2, 6);
    h.checked(on, "notes.txt", 10);
    h.click(on);
    assert_eq!(h.last_save(), ("/work/notes.txt".to_owned(), false));
    assert_eq!(h.status().as_deref(), Some("Downloading…"));
    h.save(Ok(saved(
        "/home/u/Downloads/notes.txt",
        OpenOutcome::NotAsked,
    )));
    assert_eq!(
        h.status().as_deref(),
        Some("Saved to /home/u/Downloads/notes.txt")
    );

    h.click(on);
    h.save(Ok(saved(
        "/home/u/Downloads/notes (1).txt",
        OpenOutcome::NotAsked,
    )));
    assert_eq!(
        h.status().as_deref(),
        Some("Saved to /home/u/Downloads/notes (1).txt")
    );
}

/// Why this matters: each save gets a free name of its own, so a double-click left two copies of the file in Downloads
/// (R-M5XPE).
///
/// Specified: with the program taking the mouse, a double-click on a ready file saves it once and explains nothing, both
/// when the second press comes before the display that the first one closed is back and when it comes after. (Without
/// mouse reporting the second press selects a word, which always kept it from saving.)
#[gpui::test]
fn a_double_click_saves_a_file_once(cx: &mut TestAppContext) {
    let none = Modifiers::none();
    for display_back in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.show(vec![row(6, "notes.txt", false)], None);
        h.fake()
            .output(crate::terminal::attached::tests::mouse_mode("click"));
        settle(h.cx);
        let on = h.at_cell(2, 6);
        h.checked(on, "notes.txt", 10);
        h.nth_click_at(on, 1, none);
        if display_back {
            test_support::show_next_frame(h.cx);
        }
        assert_eq!(h.display_counts(), display_back, "the premise");
        h.nth_click_at(on, 2, none);
        assert_eq!(h.admitted(), ["/work/notes.txt"], "{display_back}");
        assert_eq!(h.refusal(), None, "{display_back}");
        app.quit();
    }
}

/// Why this matters: a press on a held-back file puts away the explanation of the click before it. If the second click of
/// a double-click then did nothing at all, the user would see the message flash and never learn why nothing was saved
/// (R-FAJVX, R-M5XPE).
///
/// Specified: with a file's display held back because it covers its own pointer, each click of a triple-click saves
/// nothing and leaves the same explanation on screen, with mouse reporting off, where the later presses select text, and
/// on.
#[gpui::test]
fn a_double_click_on_a_held_back_file_leaves_its_explanation(cx: &mut TestAppContext) {
    for reporting in ["off", "click"] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.cx.simulate_resize(gpui::size(px(520.), px(300.)));
        h.show(vec![row(0, "/work/report.pdf", false)], None);
        h.fake()
            .output(crate::terminal::attached::tests::mouse_mode(reporting));
        settle(h.cx);
        let on = h.at_cell(3, 0);
        h.rest_on(on);
        let answer = h.check("/work/report.pdf");
        let resolved = format!("/work/{}report.pdf", "deep/".repeat(420));
        h.answer(answer, ready(&resolved, 2000));
        let owner = h.owner.clone();
        assert!(
            h.cx.update(|_, cx| owner.read(cx).file_disclosure_held_back("/work/report.pdf")),
            "the premise: the panel painted over the pointer and was held back"
        );
        h.nth_click_at(on, 1, Modifiers::none());
        let explained = h.refusal();
        assert!(explained.is_some(), "the premise: the click was refused");
        for count in [2, 3] {
            h.nth_click_at(on, count, Modifiers::none());
            assert_eq!(h.refusal(), explained, "{reporting}: press {count}");
        }
        assert_eq!(h.admitted(), Vec::<String>::new());
        app.quit();
    }
}

/// Why this matters: an Alt-click on a file saved it and also typed arrow keys into the program (R-DVRZ1). But a path is
/// ordinary text until the host has confirmed the file, and there the click has nothing else to do.
///
/// Specified: an Alt-click on a ready file saves it and sends nothing. On a path whose check hasn't been answered, it
/// saves nothing and moves the cursor as on any other text.
#[gpui::test]
fn an_alt_click_on_a_path_moves_the_cursor_only_without_a_ready_file(cx: &mut TestAppContext) {
    let alt = Modifiers::alt();
    let mut h = harness(cx);
    h.show(
        vec![row(0, "notes.txt", false), row(1, "other.txt", false)],
        None,
    );
    let (on, unchecked) = (h.at_cell(2, 0), h.at_cell(2, 1));
    h.checked(on, "notes.txt", 10);
    h.nth_click_at(on, 1, alt);
    assert_eq!(h.admitted(), ["/work/notes.txt"]);
    assert_eq!(h.sent(), [], "the click was the file's");

    h.rest_on(unchecked);
    let _pending = h.check("other.txt");
    h.nth_click_at(unchecked, 1, alt);
    assert!(!h.sent().is_empty(), "on a path still being checked");
    assert_eq!(h.admitted(), ["/work/notes.txt"]);
}

/// A long name can fill the whole message box before the word "failed". Even in the narrowest pane,
/// the reason and a recognizable part of the file name must both fit. The full escaped name is still read aloud.
#[test]
fn a_long_file_name_leaves_room_for_the_download_error() {
    use crate::notices::{DownloadEnd, EndedDownload};
    use std::rc::Rc;
    use std::sync::Arc;

    // Give the shared line the terminal font and a tall inherited line height, as in a chat at large text size.
    struct Pane(gpui::Entity<FileLinks>);

    impl Render for Pane {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .font_family(TERMINAL_FONT)
                .line_height(px(34.))
                .child(self.0.read(cx).status_line(cx).unwrap())
        }
    }

    let fonts = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
        crate::assets::UI_FONT,
    ));
    let mut cx =
        gpui::HeadlessAppContext::with_asset_source(fonts, Arc::new(crate::assets::Assets));
    cx.update(crate::bootstrap::install).unwrap();
    let files = cx.update(|cx| cx.new(|_| FileLinks::new("s1".into(), None, |_| true)));
    let stem = "WWWW-".repeat(44);
    let why = "the file is no longer readable on this host";
    let ended = Rc::new(EndedDownload::new(
        HostText::from_host(format!("{stem}\u{202e}a.txt")),
        None,
        DownloadEnd::Failed(HostText::from_host(why)),
    ));
    cx.update(|cx| {
        files.update(cx, |files, cx| {
            files.show_failure(
                ended.status_line(download::SENTENCE_ID),
                Notice::DownloadEnded(ended),
                cx,
            );
        });
    });
    let window = cx
        .open_window(gpui::size(px(320.), px(100.)), |_, cx| {
            cx.new(|_| Pane(files))
        })
        .unwrap();
    cx.run_until_parked();
    let nodes = cx
        .update_window(window.into(), |_, window, cx| {
            window.set_driver_enabled(true);
            window.draw(cx).clear(cx);
            window.driver_nodes().to_vec()
        })
        .unwrap();
    let status = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(STATUS_LINE))
        .unwrap();
    let label = format!("Download failed: {why}, File: {stem}<U+202E>a.txt");
    assert_eq!(status.label.as_deref(), Some(label.as_str()));
    // The driver records even the text outside the clip. Check the bounds of the actual wrapped text.
    let texts: Vec<_> = nodes.iter().flat_map(|node| &node.texts).collect();
    let [error, file] = texts.as_slice() else {
        panic!("expected the reason and the file, saw {texts:?}");
    };
    assert_eq!(
        crate::host_text::tests::painted_words(&error.text),
        format!("Download failed: {why}")
    );
    assert!(
        file.text.contains("WWWW-") && file.text.ends_with('…'),
        "{file:?}"
    );
    assert!(
        error.bounds.size.height > file.bounds.size.height,
        "the reason wraps: {texts:?}"
    );
    assert_eq!(error.visible_bounds, error.bounds, "{error:?}");
    assert!(
        file.visible_bounds.size.width > px(0.)
            && file.visible_bounds.top() >= error.bounds.bottom(),
        "{texts:?}"
    );
    assert_eq!(
        file.visible_bounds.size.height, file.bounds.size.height,
        "{file:?}"
    );
}

const LOST_DOWNLOAD: &str =
    "Download failed: the connection to the helm was lost: connection reset, File: notes.txt";

/// A success is news for a moment, while a failure is something the user must read, so they leave differently
/// (R-9XT34).
/// Specified (the old "browser and native successes fade, while a failure waits for a terminal click" and "replacement
/// cancels an earlier notice deadline and retires a failure"): a success is gone five seconds after it showed, not
/// before; a later download replaces it and the earlier deadline does not take the new line away; a failure, in the
/// helm's words, stays past that deadline, a press anywhere in the terminal takes it away, and so does the next
/// download.
#[gpui::test]
fn a_success_fades_and_a_failure_stays_until_the_next_press_or_download(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(6, "notes.txt", false)], None);
    let (on, blank) = (h.at_cell(2, 6), h.at_cell(40, 11));
    h.checked(on, "notes.txt", 10);
    h.click(on);
    h.save(Ok(saved(
        "/home/u/Downloads/notes.txt",
        OpenOutcome::NotAsked,
    )));
    advance(h.cx, Duration::from_millis(4_900));
    assert!(h.status().is_some(), "still shown just before five seconds");
    advance(h.cx, Duration::from_millis(100));
    assert_eq!(h.status(), None, "gone at five seconds");

    h.click(on);
    h.save(Ok(saved(
        "/home/u/Downloads/notes.txt",
        OpenOutcome::NotAsked,
    )));
    advance(h.cx, Duration::from_secs(3));
    h.click(on);
    advance(h.cx, Duration::from_secs(3));
    assert_eq!(
        h.status().as_deref(),
        Some("Downloading…"),
        "the old deadline went with its line"
    );

    h.save(Err(TransferError::Refused {
        status: 502,
        message: "the host went away".into(),
    }));
    let failed = "Download failed: the host went away, File: notes.txt";
    advance(h.cx, Duration::from_secs(10));
    assert_eq!(h.status().as_deref(), Some(failed), "a failure stays");
    h.click(on);
    assert_eq!(
        h.status().as_deref(),
        Some("Downloading…"),
        "the next download replaces it"
    );
    h.save(Err(TransferError::Lost("connection reset".into())));
    assert_eq!(h.status().as_deref(), Some(LOST_DOWNLOAD));
    h.rest_on(blank);
    assert!(h.status().is_some(), "moving the pointer leaves it");
    h.click(blank);
    assert_eq!(h.status(), None, "a press in the terminal takes it away");
}

/// Opening is the one thing a click can do beyond saving, so it must take the platform's own modifier and only what
/// the user was offered at hover; and an opening that fails must not undo the save (R-EDXZZ: "Cmd-click on macOS
/// (Ctrl-click elsewhere) also opens the completed save ... an opening failure leaves the save successful and says why
/// it was not opened"). Specified (the old "modifier opening is native-only and save outcomes survive opener refusal"
/// and "a native modified click saves without opening when hover offered only download"): off a Mac a Ctrl-click on a
/// file the helm offered opening asks to open, and the line adds "opened", or, when the helm could not, "not opened:"
/// and its reason after where the file was saved; Cmd does nothing there; on a Mac Cmd opens and Ctrl does not; a
/// modified click on a file the hover offered no opening for saves without asking to open and points to the
/// file type setting.
#[gpui::test]
fn the_modifier_click_opens_only_what_the_helm_offered(cx: &mut TestAppContext) {
    let (ctrl, cmd) = (
        Modifiers {
            control: true,
            ..Modifiers::none()
        },
        Modifiers {
            platform: true,
            ..Modifiers::none()
        },
    );
    let mut h = harness(cx);
    let owner = h.owner.clone();
    h.cx.update(|_, cx| owner.update(cx, |owner, _| owner.set_platform(Platform::Linux)));
    h.show(
        vec![row(6, "notes.txt", false), row(7, "data.bin", false)],
        None,
    );
    let on = h.at_cell(2, 6);
    h.checked(on, "notes.txt", 10);
    let saved_to = "/home/u/Downloads/notes.txt";
    h.click_with(on, ctrl);
    assert_eq!(h.last_save(), ("/work/notes.txt".to_owned(), true));
    h.save(Ok(saved(saved_to, OpenOutcome::Opened)));
    assert_eq!(
        h.status().as_deref(),
        Some("Saved to /home/u/Downloads/notes.txt · opened")
    );
    h.click_with(on, ctrl);
    h.save(Ok(saved(
        saved_to,
        OpenOutcome::NotOpened("no app opens it".into()),
    )));
    assert_eq!(
        h.status().as_deref(),
        Some("Saved to /home/u/Downloads/notes.txt · not opened: no app opens it")
    );
    h.click_with(on, cmd);
    assert!(!h.last_save().1, "Cmd is not the modifier off a Mac");

    let other = h.at_cell(2, 7);
    h.rest_on(other);
    let answer = h.check("data.bin");
    let mut unlisted = ready("/work/data.bin", 10);
    unlisted.can_open = Some(false);
    h.answer(answer, unlisted);
    h.click_with(other, ctrl);
    assert_eq!(h.last_save(), ("/work/data.bin".to_owned(), false));
    h.save(Ok(saved(
        "/home/u/Downloads/data.bin",
        OpenOutcome::NotAsked,
    )));
    assert_eq!(
        h.status().as_deref(),
        Some(
            "Saved to /home/u/Downloads/data.bin · not opened: this type wasn't set to open. Check Settings → Terminal → File types to open."
        )
    );

    // On a Mac. The hover takes the platform when its display next changes, so the pointer leaves and comes back.
    h.cx.update(|_, cx| owner.update(cx, |owner, _| owner.set_platform(Platform::Mac)));
    let away = h.at_cell(40, 11);
    h.rest_on(away);
    h.checked(on, "notes.txt", 10);
    h.click_with(on, cmd);
    assert!(h.last_save().1, "Cmd opens on a Mac");
    h.click_with(on, ctrl);
    assert!(!h.last_save().1, "Ctrl does not");
}

// ---- Copying the contents --------------------------------------------------------------------------------------------

/// Shift and the platform's opening modifier: the copy chord on `platform`.
fn copy_chord(platform: Platform) -> Modifiers {
    match platform {
        Platform::Mac => Modifiers {
            platform: true,
            shift: true,
            ..Modifiers::none()
        },
        Platform::Linux => Modifiers {
            control: true,
            shift: true,
            ..Modifiers::none()
        },
    }
}

impl Files<'_> {
    /// Make the terminal `platform`'s, before any hover takes its platform.
    fn on(&mut self, platform: Platform) {
        let owner = self.owner.clone();
        self.cx
            .update(|_, cx| owner.update(cx, |owner, _| owner.set_platform(platform)));
    }

    /// Every copy's read the terminal asked for so far: the path and the cap it asked for.
    fn copied(&mut self) -> Vec<(String, usize)> {
        assert!(
            self.checks().is_empty(),
            "the premise: no check is in flight"
        );
        self.copies
            .iter()
            .map(|(path, cap, _)| (path.clone(), *cap))
            .collect()
    }

    /// Answer the latest copy's read, which must not have been answered yet, and draw the outcome.
    fn read_back(&mut self, result: Result<Vec<u8>, TransferError>) {
        assert!(
            self.checks().is_empty(),
            "the premise: no check is in flight"
        );
        let answer = self
            .copies
            .last_mut()
            .and_then(|(_, _, answer)| answer.take())
            .expect("the premise: a copy waits for its read");
        answer.answer(result);
        settle(self.cx);
        redraw(self.cx);
    }

    /// The image on the clipboard, if it holds one.
    fn clipboard_image(&mut self) -> Option<gpui::Image> {
        let item = self.cx.read_from_clipboard()?;
        item.entries().iter().find_map(|entry| match entry {
            gpui::ClipboardEntry::Image(image) => Some(image.clone()),
            _ => None,
        })
    }
}

/// The copy chord exists to put a file's contents on the clipboard without a trip through Downloads, so it must read
/// the very file the hover disclosed, capped at 10 MB, save nothing, and say how it went in the status line the way a
/// save does (the maintainer's words: "Copying…", "Copied to clipboard", "Copy failed: …"). Specified: on a Mac,
/// Shift-Cmd-click on a checked path asks the host for the resolved path's bytes with a 10,000,000-byte cap and asks
/// for no save; the line says "Copying…"; once the bytes arrive the clipboard holds them as text and the line says
/// "Copied to clipboard", gone at five seconds as a save's success is; a refusal without words reads "Copy failed: Copy
/// refused", and stays past that; one with words shows them; a file found over the cap reads "the file is larger than
/// 10 MB". A cut-short body leaves the clipboard alone and names a possible host disconnect. Only losing the
/// connection before the answer names the helm. Bytes that are neither text nor a listed image are refused too.
#[gpui::test]
fn a_copy_click_puts_the_contents_on_the_clipboard_without_saving(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(vec![row(6, "notes.txt", false)], None);
    let on = h.at_cell(2, 6);
    h.checked(on, "notes.txt", 10);
    h.click_with(on, copy_chord(Platform::Mac));
    assert_eq!(
        h.copied(),
        [("/work/notes.txt".to_owned(), 10_000_000)],
        "the disclosed file, capped"
    );
    assert_eq!(h.admitted(), Vec::<String>::new(), "nothing is saved");
    assert_eq!(h.status().as_deref(), Some("Copying…"));
    h.read_back(Ok(b"hello\n".to_vec()));
    assert_eq!(h.clipboard().as_deref(), Some("hello\n"));
    assert_eq!(h.status().as_deref(), Some("Copied to clipboard"));
    advance(h.cx, Duration::from_secs(5));
    assert_eq!(h.status(), None, "the success fades as a save's does");

    for (error, line) in [
        (
            TransferError::Refused {
                status: 404,
                message: String::new(),
            },
            "Copy failed: Copy refused",
        ),
        (
            TransferError::Refused {
                status: 404,
                message: "the file is no longer readable".into(),
            },
            "Copy failed: the file is no longer readable",
        ),
        (
            TransferError::TooLarge {
                max_bytes: 10_000_000,
            },
            "Copy failed: the file is larger than 10 MB",
        ),
        (
            TransferError::BodyCutShort("unexpected EOF".into()),
            "Copy failed: the file could not be read to the end — the host may have disconnected. Try again.",
        ),
        (
            TransferError::Lost("connection reset".into()),
            "Copy failed: the connection to the helm was lost: connection reset",
        ),
    ] {
        h.click_with(on, copy_chord(Platform::Mac));
        h.read_back(Err(error));
        advance(h.cx, Duration::from_secs(10));
        assert_eq!(h.status().as_deref(), Some(line), "a failure stays");
        assert_eq!(h.clipboard().as_deref(), Some("hello\n"));
    }

    h.click_with(on, copy_chord(Platform::Mac));
    h.read_back(Ok(b"\x7fELF\x02\x01\x01\0".to_vec()));
    assert_eq!(
        h.status().as_deref(),
        Some(
            "Copy failed: Farhelm can copy only supported images or UTF-8 text without null bytes. \
             Click the file link to download it instead."
        )
    );
    assert_eq!(
        h.clipboard().as_deref(),
        Some("hello\n"),
        "a refused copy leaves the clipboard alone"
    );
}

/// Why this matters: the second press of a double-click used to select the word under it, and copying that word cancels
/// the pending copy of the file (R-1JGRX). The user then pasted the file's name where they expected its contents.
///
/// Specified: on a Mac, a double copy-click on a ready file reads it once and leaves its contents on the clipboard, both
/// when the second press comes before the display that the first one closed is back and when it comes after.
#[gpui::test]
fn a_double_copy_click_leaves_the_files_contents_on_the_clipboard(cx: &mut TestAppContext) {
    let copy = copy_chord(Platform::Mac);
    for display_back in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.on(Platform::Mac);
        h.show(vec![row(6, "notes.txt", false)], None);
        let on = h.at_cell(2, 6);
        h.checked(on, "notes.txt", 10);
        h.nth_click_at(on, 1, copy);
        if display_back {
            test_support::show_next_frame(h.cx);
        }
        assert_eq!(h.display_counts(), display_back, "the premise");
        h.nth_click_at(on, 2, copy);
        assert_eq!(h.selection(), None, "no word is selected, {display_back}");
        assert_eq!(h.copied().len(), 1, "{display_back}");
        h.read_back(Ok(b"hello\n".to_vec()));
        assert_eq!(h.clipboard().as_deref(), Some("hello\n"), "{display_back}");
        app.quit();
    }
}

/// Images copy as images on a Mac, where GPUI's clipboard takes them, and are refused at once on Linux, where it takes
/// text only, so no bytes cross for a copy that cannot land; the chord is Shift-Ctrl there, and Shift-Cmd is not.
/// Specified: on a Mac a checked `shot.png` holding a PNG copies as a PNG image; on Linux Shift-Ctrl on it reads
/// nothing, counts no clipboard write (it cancels no copy pending elsewhere) and says only text can be copied, while Shift-Ctrl on a text file copies it, and Shift-Cmd on that file
/// copies nothing.
#[gpui::test]
fn images_copy_on_a_mac_and_are_refused_before_reading_on_linux(cx: &mut TestAppContext) {
    let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(6, "shot.png", false), row(7, "notes.txt", false)],
        None,
    );
    let (image, text) = (h.at_cell(2, 6), h.at_cell(2, 7));
    h.checked(image, "shot.png", 16);
    h.click_with(image, copy_chord(Platform::Mac));
    h.read_back(Ok(png.clone()));
    assert_eq!(
        h.clipboard_image(),
        Some(gpui::Image::from_bytes(gpui::ImageFormat::Png, png))
    );
    assert_eq!(h.status().as_deref(), Some("Copied to clipboard"));

    // On Linux. The hover takes the platform when its display next changes, so the pointer leaves and comes back.
    h.on(Platform::Linux);
    let away = h.at_cell(40, 11);
    h.rest_on(away);
    h.checked(image, "shot.png", 16);
    let writes = h.writes();
    h.click_with(image, copy_chord(Platform::Linux));
    assert_eq!(h.copied().len(), 1, "no new read for the image");
    assert_eq!(
        h.writes(),
        writes,
        "a refused copy cancels no copy pending elsewhere"
    );
    assert_eq!(
        h.status().as_deref(),
        Some("Copy failed: only text can be copied on Linux (image copy is macOS-only)")
    );
    h.checked(text, "notes.txt", 6);
    h.click_with(text, copy_chord(Platform::Mac));
    assert_eq!(h.copied().len(), 1, "Shift-Cmd does not copy on Linux");
    assert_eq!(
        h.last_save(),
        ("/work/notes.txt".to_owned(), false),
        "it is a plain download there"
    );
    h.click_with(text, copy_chord(Platform::Linux));
    assert_eq!(
        h.copied().last().map(|(path, _)| path.as_str()),
        Some("/work/notes.txt")
    );
    h.read_back(Ok(b"notes\n".to_vec()));
    assert_eq!(h.clipboard().as_deref(), Some("notes\n"));
}

/// The clipboard must end up holding the file the user copied last, even when an earlier, larger file's read is still
/// on its way. Specified: two copies started one after the other (premise: both reads went out) leave the first read
/// abandoned; the second's bytes reach the clipboard; and the first, answered afterwards, changes nothing.
#[gpui::test]
fn only_the_latest_copy_reaches_the_clipboard(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(0, "big.log", false), row(1, "notes.txt", false)],
        None,
    );
    let (big, small) = (h.at_cell(2, 0), h.at_cell(2, 1));
    h.checked(big, "big.log", 9_000_000);
    h.click_with(big, copy_chord(Platform::Mac));
    h.checked(small, "notes.txt", 6);
    h.click_with(small, copy_chord(Platform::Mac));
    assert_eq!(h.copied().len(), 2, "the premise: both reads went out");
    let first = h.copies[0].2.take().expect("the first read is unanswered");
    assert!(first.abandoned(), "the second copy abandoned the first");
    h.read_back(Ok(b"notes\n".to_vec()));
    assert_eq!(h.clipboard().as_deref(), Some("notes\n"));
    first.answer(Ok(b"big\n".to_vec()));
    settle(h.cx);
    redraw(h.cx);
    assert_eq!(h.clipboard().as_deref(), Some("notes\n"));
    assert_eq!(h.status().as_deref(), Some("Copied to clipboard"));
    assert!(h.posted().is_empty(), "a replacement is silent");
}

impl Files<'_> {
    /// The app's count of its own clipboard writes, which a pending copy compares at its late write.
    fn writes(&mut self) -> u64 {
        self.cx
            .update(|_, cx| crate::components::clipboard_writes(cx))
    }

    /// How many program clipboard writes (OSC 52, either target) the terminal has applied. A primary-selection write
    /// leaves the clipboard alone, so only this shows that one arrived and was handled rather than dropped.
    fn program_writes(&mut self) -> u64 {
        let owner = self.owner.clone();
        self.cx
            .update(|_, cx| owner.read(cx).program_clipboard_writes())
    }

    /// Put `text` on the clipboard as another app would: no Farhelm write, so no pending copy is cancelled by it.
    fn foreign_clipboard(&mut self, text: &str) {
        self.cx
            .write_to_clipboard(gpui::ClipboardItem::new_string(text.into()));
    }

    /// Start a copy of the checked file at `on` (premise: its read went out and the line says "Copying…"), with
    /// another app's "before" on the clipboard, so a later write is seen to replace it. The pointer first leaves, so
    /// the hover and its check are fresh whatever the previous step left.
    fn start_copy(&mut self, on: Point<Pixels>, path: &str) {
        let away = self.at_cell(40, 5);
        self.rest_on(away);
        self.checked(on, path, 9_000_000);
        self.foreign_clipboard("before");
        let reads = self.copied().len();
        self.click_with(on, copy_chord(Platform::Mac));
        assert_eq!(
            self.copied().len(),
            reads + 1,
            "the premise: the read went out"
        );
        assert_eq!(self.status().as_deref(), Some("Copying…"));
    }
}

/// R-1JGRX, "The newer copy wins": a contents copy reads for seconds, and whatever the user copies inside Farhelm
/// meanwhile is what the next paste must give, not the file that arrives later. Without this, an ordinary selection
/// made while a big remote file loads is silently overwritten and the user pastes the wrong thing.
///
/// Specified: with a copy's read in flight, each of these later clipboard writes cancels it: a completed selection in
/// the terminal (R-TASG4), Cmd+C on a selection, a program's OSC 52 clipboard write (R-FARNY), and a write through the
/// app's copy controls' write point (every copy button and click-to-copy field). When the read then arrives, the
/// clipboard keeps the later write, the status line says "Copy skipped: a newer copy was started" (R-NY7J3), and that
/// line fades at five seconds like a success. A read that fails after a later write is skipped the same way. Starting a
/// copy that reads itself moves the app's write count, which is how a copy pending in another terminal learns of a
/// newer one.
#[gpui::test]
fn a_later_clipboard_write_in_the_app_cancels_a_pending_copy(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(6, "big.log", false), row(7, "some other text", false)],
        None,
    );
    let on = h.at_cell(2, 6);

    for later in ["a selection", "Cmd+C", "OSC 52", "a copy control"] {
        h.start_copy(on, "big.log");
        match later {
            "a selection" => {
                let (from, to) = (h.at_cell(0, 7), h.at_cell(8, 7));
                h.drag(from, to, Modifiers::none());
            }
            "Cmd+C" => {
                h.cx.dispatch_action(crate::actions::SelectAllInTerminal);
                settle(h.cx);
                h.cx.dispatch_action(crate::actions::CopyTerminalSelection);
                settle(h.cx);
            }
            "OSC 52" => {
                let write: GridOutput = serde_json::from_value(serde_json::json!(
                    {"t":"clipboard","target":"clipboard","text":"from the program","last":true}
                ))
                .unwrap();
                h.fake().output(write);
                settle(h.cx);
            }
            _ => h.cx.update(|_, cx| {
                crate::components::write_clipboard(
                    gpui::ClipboardItem::new_string("from a copy button".into()),
                    cx,
                )
            }),
        }
        let copied = h.clipboard();
        assert!(
            copied.as_deref().is_some_and(|text| text != "before"),
            "the premise: {later} wrote the clipboard"
        );
        h.read_back(Ok(b"big\n".to_vec()));
        assert_eq!(h.clipboard(), copied, "{later} stays on the clipboard");
        assert_eq!(h.status().as_deref(), Some(copy::SKIPPED), "{later}");
        advance(h.cx, Duration::from_secs(5));
        assert_eq!(h.status(), None, "the skipped line fades");
    }

    h.start_copy(on, "big.log");
    h.cx.update(|_, cx| {
        crate::components::write_clipboard(gpui::ClipboardItem::new_string("newer".into()), cx)
    });
    h.read_back(Err(TransferError::Refused {
        status: 404,
        message: "the file is no longer readable".into(),
    }));
    assert_eq!(
        h.status().as_deref(),
        Some(copy::SKIPPED),
        "a failed read after a newer write is skipped, not reported"
    );

    let away = h.at_cell(40, 11);
    h.rest_on(away);
    h.checked(on, "big.log", 9_000_000);
    let before = h.writes();
    h.click_with(on, copy_chord(Platform::Mac));
    assert_eq!(
        h.writes(),
        before + 1,
        "starting a copy counts as a newer copy"
    );
}

/// R-1JGRX counts a newer contents copy at its click, so the older copy stands down even when the newer one then fails
/// and writes nothing; letting the older copy land instead would put a file the user had moved on from onto the
/// clipboard. Its skipped line must then not claim that something newer was copied, which used to be false here
/// (R-NY7J3: the wording "stays truthful even if a newer file-contents copy later fails"). Specified: on a Mac, with a
/// copy of big.log reading in this terminal and another app's text on the clipboard, a copy of notes.txt started in
/// another terminal of the session (its own file links, as that terminal's click runs them) begins reading and then
/// fails; when big.log's bytes arrive, the clipboard still holds the other app's text and this terminal's line says
/// "Copy skipped: a newer copy was started".
#[gpui::test]
fn a_copy_cancelled_by_a_newer_copy_that_fails_says_only_that_it_was_skipped(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(vec![row(0, "big.log", false)], None);
    let on = h.at_cell(2, 0);
    h.start_copy(on, "big.log");

    let owner = h.owner.clone();
    let other = h.cx.update(|_, cx| {
        let files = owner.read(cx).files().read(cx);
        let (session, transfers) = (files.session.clone(), files.transfers.clone());
        cx.new(|_| FileLinks::new(session, transfers, |_| true))
    });
    h.cx.update(|_, cx| {
        other.update(cx, |files, cx| {
            files.copy("/work/notes.txt".into(), Some(6), Platform::Mac, cx)
        })
    });
    settle(h.cx);
    assert_eq!(
        h.copied().len(),
        2,
        "the premise: the other terminal's copy began reading"
    );
    h.read_back(Err(TransferError::Refused {
        status: 404,
        message: "the file is no longer readable".into(),
    }));
    assert!(
        h.cx.update(|_, cx| other.read(cx).copying.is_none()),
        "the premise: the newer copy's read has finished"
    );
    assert_eq!(
        h.clipboard().as_deref(),
        Some("before"),
        "the premise: the newer copy failed and wrote nothing"
    );

    let older = h.copies[0].2.take().expect("big.log's read is unanswered");
    older.answer(Ok(b"big\n".to_vec()));
    settle(h.cx);
    redraw(h.cx);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("before"),
        "the cancelled copy did not land"
    );
    assert_eq!(h.status().as_deref(), Some(copy::SKIPPED));
    assert_eq!(copy::SKIPPED, "Copy skipped: a newer copy was started");
}

/// The other side of R-1JGRX: only a write after the click cancels a copy, and only one that replaces the clipboard, so
/// a copy is not lost to a write it already followed, or to a program setting the primary selection, which leaves the
/// clipboard alone (R-376YQ), or to a copy made in another app, which Farhelm cannot see. Specified: with a Farhelm write
/// made before the click, a program's primary-selection write (OSC 52; premise: the terminal applied it) and another
/// app's clipboard write during the read, the read's contents reach the clipboard and the line says "Copied to
/// clipboard".
#[gpui::test]
fn a_copy_survives_writes_before_it_and_writes_that_leave_the_clipboard_alone(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(vec![row(0, "big.log", false)], None);
    let on = h.at_cell(2, 0);
    h.cx.update(|_, cx| {
        crate::components::write_clipboard(gpui::ClipboardItem::new_string("earlier".into()), cx)
    });
    h.start_copy(on, "big.log");
    let primary: GridOutput = serde_json::from_value(
        serde_json::json!({"t":"clipboard","target":"primary","text":"selected","last":true}),
    )
    .unwrap();
    let applied = h.program_writes();
    h.fake().output(primary);
    settle(h.cx);
    assert_eq!(
        h.program_writes(),
        applied + 1,
        "the premise: the terminal applied the primary-selection write"
    );
    h.foreign_clipboard("another app's");
    h.read_back(Ok(b"big\n".to_vec()));
    assert_eq!(h.clipboard().as_deref(), Some("big\n"));
    assert_eq!(h.status().as_deref(), Some("Copied to clipboard"));
}

/// A file the hover already measured over the cap cannot be copied, so the click says so at once instead of moving up
/// to 10 MB to find out. Such a click will never write the clipboard, so it must not cost a copy pending in another
/// terminal its result either (R-1JGRX counts only a newer copy). Specified: a checked file of 10,000,001 bytes copied
/// with the chord reads nothing, leaves the app's clipboard write count where it was, and the line says "Copy failed:
/// the file is larger than 10 MB".
#[gpui::test]
fn a_file_the_hover_measured_over_the_cap_is_refused_before_reading(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(vec![row(0, "big.log", false)], None);
    let on = h.at_cell(2, 0);
    h.checked(on, "big.log", 10_000_001);
    let writes = h.writes();
    h.click_with(on, copy_chord(Platform::Mac));
    assert_eq!(h.copied(), Vec::<(String, usize)>::new());
    assert_eq!(
        h.writes(),
        writes,
        "a refused copy cancels no copy pending elsewhere"
    );
    assert_eq!(
        h.status().as_deref(),
        Some("Copy failed: the file is larger than 10 MB")
    );
}

/// R-1JGRX says a newer contents copy refused before reading does not cancel an earlier one, and that holds in the same
/// terminal too: the refused click never writes, so dropping the earlier copy there would leave the user with neither
/// file. The terminal used to drop its own copy in flight on any refused click, which the approved rule text does not
/// allow. Specified: on a Mac, with a copy of notes.txt reading in this terminal, a copy of a file the hover measured at
/// 10,000,001 bytes reads nothing and says "Copy failed: the file is larger than 10 MB"; when notes.txt's bytes then
/// arrive they reach the clipboard, and the failure stays on the status line over the earlier copy's success (R-GJ3JZ).
#[gpui::test]
fn a_copy_refused_before_reading_keeps_this_terminals_earlier_copy(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(0, "notes.txt", false), row(1, "huge.log", false)],
        None,
    );
    let earlier = h.at_cell(2, 0);
    h.start_copy(earlier, "notes.txt");
    let away = h.at_cell(40, 5);
    h.rest_on(away);
    let huge = h.at_cell(2, 1);
    h.checked(huge, "huge.log", 10_000_001);
    h.click_with(huge, copy_chord(Platform::Mac));
    assert_eq!(
        h.copied().len(),
        1,
        "the refused copy read nothing; only notes.txt's read went out"
    );
    assert_eq!(
        h.status().as_deref(),
        Some("Copy failed: the file is larger than 10 MB")
    );
    h.read_back(Ok(b"notes\n".to_vec()));
    assert_eq!(
        h.clipboard().as_deref(),
        Some("notes\n"),
        "the earlier copy landed"
    );
    assert_eq!(
        h.status().as_deref(),
        Some("Copy failed: the file is larger than 10 MB"),
        "the refusal's failure stays over the earlier copy's success"
    );
}

/// Shift extends a selection, and a click on a link counts only with nothing selected, so without care an earlier
/// selection would grow to the path and silently swallow the copy. Specified: with text selected elsewhere on the
/// screen (premise: the selection is there once the path's check answered), the copy chord on the checked path clears
/// the selection and reads the file.
#[gpui::test]
fn an_earlier_selection_never_swallows_a_copy_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(0, "notes.txt", false), row(1, "some other text", false)],
        None,
    );
    let (from, to) = (h.at_cell(0, 1), h.at_cell(8, 1));
    h.drag(from, to, Modifiers::none());
    let on = h.at_cell(2, 0);
    h.checked(on, "notes.txt", 10);
    assert!(
        h.selection().is_some_and(|selection| !selection.is_empty()),
        "the premise: text is selected"
    );
    h.click_with(on, copy_chord(Platform::Mac));
    assert_eq!(h.selection(), None, "the copy cleared the selection");
    assert_eq!(h.copied(), [("/work/notes.txt".to_owned(), 10_000_000)]);
}

/// Why: a copy click clears the selection because it is about the file. Before the file's panel has reached the screen
/// the click is not about the file (R-M5XPE), so it must be the Shift-press on text that it is over any other text,
/// as it already is before the panel has painted.
///
/// Spec: with text selected and a ready file's panel drawn but not yet shown, the copy chord on the path reads no file
/// and moves the selection's far end to the press.
#[gpui::test]
fn a_copy_click_before_the_panel_is_shown_is_a_shift_press_on_text(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(0, "notes.txt", false), row(1, "some other text", false)],
        None,
    );
    let (from, to) = (h.at_cell(0, 1), h.at_cell(8, 1));
    h.drag(from, to, Modifiers::none());
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    let answer = h.check("notes.txt");
    h.draw_answer(answer, ready("/work/notes.txt", 10));
    let before = h.selection().expect("the premise: text is selected");
    assert!(!before.is_empty(), "the premise: text is selected");
    h.click_with(on, copy_chord(Platform::Mac));
    let after = h.selection().expect("the selection was extended");
    assert_eq!(
        after.end, before.start,
        "the press is above the selection, so where the drag began is now its end"
    );
    assert_eq!(after.start.col, 2, "it reaches the press");
    assert_eq!(h.copied(), Vec::<(String, usize)>::new());
}

/// The wording a copy refused for file details not fully visible gets.
const COPY_REFUSAL: &str =
    "Can't copy file: the full file preview isn't visible. Enlarge the window and hover again.";

/// A copy refused because the file details were not fully visible must say "cannot copy", not "cannot download": the
/// user asked for a copy, and the refusal's words are the only feedback. This is the file check's refusal, for a display
/// that ran past the window's edge; the next test is the terminal's own, for a display held back over the pointer.
/// Specified: with a ready check whose display ran off the window, the copy chord reads nothing and the top of the
/// terminal says the copy wording.
#[gpui::test]
fn a_copy_refused_for_a_clipped_display_says_it_could_not_copy(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(vec![row(0, "/work/report.pdf", false)], None);
    let on = h.at_cell(3, 0);
    h.checked(on, "/work/report.pdf", 2000);
    h.stage_off_window();
    h.click_with(on, copy_chord(Platform::Mac));
    assert_eq!(h.copied(), Vec::<(String, usize)>::new());
    assert_eq!(h.refusal().as_deref(), Some(COPY_REFUSAL));
}

/// The terminal's own refusal, for a file display held back over its pointer, names the copy too (see the previous
/// test for why). Specified: with a display held back over its pointer, the copy chord reads nothing and the top of the
/// terminal says the copy wording.
#[gpui::test]
fn a_copy_refused_for_a_held_back_display_says_it_could_not_copy(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.cx.simulate_resize(gpui::size(px(520.), px(300.)));
    h.show(vec![row(0, "/work/report.pdf", false)], None);
    let on = h.at_cell(3, 0);
    h.rest_on(on);
    let answer = h.check("/work/report.pdf");
    let resolved = format!("/work/{}report.pdf", "deep/".repeat(420));
    h.answer(answer, ready(&resolved, 2000));
    let owner = h.owner.clone();
    assert!(
        h.cx.update(|_, cx| owner.read(cx).file_disclosure_held_back("/work/report.pdf")),
        "the premise: the panel painted over the pointer and was held back"
    );
    h.click_with(on, copy_chord(Platform::Mac));
    assert_eq!(h.copied(), Vec::<(String, usize)>::new());
    assert_eq!(h.refusal().as_deref(), Some(COPY_REFUSAL));
}

/// One status line serves a terminal's saves and its copy, and a slow save can finish long after a copy click that
/// failed. If the save's success replaced the failure, the failure would fade with it, and the user would be left with
/// no explanation for a copy that put nothing on the clipboard (R-NY7J3: "Copy failed:" with a reason "stays until next
/// click"). Specified: on a Mac, with a save of notes.txt still running, a copy of data.txt that fails says "Copy
/// failed:" and its reason. The save succeeding leaves that failure on the line, still there ten seconds later,
/// and waits in the downloads list. A press in the terminal, with nothing left running, takes the line away.
#[gpui::test]
fn a_save_finishing_behind_a_copy_failure_leaves_the_failure(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(0, "notes.txt", false), row(1, "data.txt", false)],
        None,
    );
    let (notes, data, blank) = (h.at_cell(2, 0), h.at_cell(2, 1), h.at_cell(40, 5));
    h.checked(notes, "notes.txt", 10);
    h.click(notes);
    assert_eq!(h.status().as_deref(), Some("Downloading…"), "the premise");
    h.checked(data, "data.txt", 6);
    h.click_with(data, copy_chord(Platform::Mac));
    h.read_back(Err(TransferError::Refused {
        status: 404,
        message: "the file is no longer readable".into(),
    }));
    let failed = "Copy failed: the file is no longer readable";
    assert_eq!(h.status().as_deref(), Some(failed), "the premise");

    h.save(Ok(saved(
        "/home/u/Downloads/notes.txt",
        OpenOutcome::NotAsked,
    )));
    assert_eq!(
        h.status().as_deref(),
        Some(failed),
        "the success did not replace it"
    );
    assert_eq!(
        h.waiting_results(),
        ["Saved notes.txt to /home/u/Downloads/notes.txt"]
    );
    advance(h.cx, Duration::from_secs(10));
    assert_eq!(h.status().as_deref(), Some(failed), "and it stays");
    h.rest_on(blank);
    h.click(blank);
    assert_eq!(h.status(), None, "a press takes it away");
}

/// The other order: a copy is quick and a save can take minutes, so a copy's success must not end the only sign that
/// the save is still running, and pressing a failure away must not either (R-9XT34; R-NY7J3: "Copied to clipboard"
/// fades). Specified: on a Mac, with a save of notes.txt running, a copy of data.txt that succeeds says "Copied to
/// clipboard"; when that fades at five seconds the line says "Downloading…" again, and when the save finishes it says
/// where. Then, with another save running, a copy that fails says so, and a press in the terminal brings back
/// "Downloading…" rather than an empty line.
#[gpui::test]
fn a_copy_outcome_leaving_while_a_save_runs_goes_back_to_downloading(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(6, "notes.txt", false), row(7, "data.txt", false)],
        None,
    );
    let (notes, data, blank) = (h.at_cell(2, 6), h.at_cell(2, 7), h.at_cell(40, 11));
    h.checked(notes, "notes.txt", 10);
    h.click(notes);
    h.checked(data, "data.txt", 6);
    h.click_with(data, copy_chord(Platform::Mac));
    assert_eq!(h.status().as_deref(), Some("Copying…"), "the premise");
    h.read_back(Ok(b"data\n".to_vec()));
    assert_eq!(h.status().as_deref(), Some("Copied to clipboard"));
    advance(h.cx, Duration::from_secs(5));
    assert_eq!(
        h.status().as_deref(),
        Some("Downloading…"),
        "the save is still running"
    );
    h.save(Ok(saved(
        "/home/u/Downloads/notes.txt",
        OpenOutcome::NotAsked,
    )));
    assert_eq!(
        h.status().as_deref(),
        Some("Saved to /home/u/Downloads/notes.txt")
    );

    // Leave first, so resting on notes.txt again is a new hover with a fresh check.
    h.rest_on(blank);
    h.checked(notes, "notes.txt", 10);
    h.click(notes);
    h.checked(data, "data.txt", 6);
    h.click_with(data, copy_chord(Platform::Mac));
    h.read_back(Err(TransferError::Lost("connection reset".into())));
    assert!(
        h.status()
            .is_some_and(|line| line.starts_with("Copy failed: ")),
        "the premise: the copy failed"
    );
    h.rest_on(blank);
    h.click(blank);
    assert_eq!(h.status().as_deref(), Some("Downloading…"));
}

/// The two edges of the shared line's precedence that the orders above do not reach: with both a copy and a save
/// running, the line can name only one of them, and it names the copy (R-GJ3JZ); and a refused click is the newest
/// thing the user did, so its explanation still takes the line outright even while transfers run, rather than the
/// line coming back to "Copying…" under it. Specified: on a Mac, with one save of notes.txt and a copy of data.txt
/// still running, a second save that fails says so, and a press in the terminal brings back "Copying…"; then a click
/// on notes.txt refused for a display off the window shows the refusal and leaves the status line empty.
#[gpui::test]
fn with_a_copy_and_a_save_running_the_line_names_the_copy_and_a_refusal_still_clears_it(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(6, "notes.txt", false), row(7, "data.txt", false)],
        None,
    );
    let (notes, data, blank) = (h.at_cell(2, 6), h.at_cell(2, 7), h.at_cell(40, 11));
    h.checked(notes, "notes.txt", 10);
    h.click(notes);
    h.click(notes);
    h.checked(data, "data.txt", 6);
    h.click_with(data, copy_chord(Platform::Mac));
    assert_eq!(h.status().as_deref(), Some("Copying…"), "the premise");
    h.save(Err(TransferError::Lost("connection reset".into())));
    assert_eq!(
        h.status().as_deref(),
        Some(LOST_DOWNLOAD),
        "the premise: the second save failed while the first and the copy run"
    );
    h.rest_on(blank);
    h.click(blank);
    assert_eq!(h.status().as_deref(), Some("Copying…"));

    h.checked(notes, "notes.txt", 10);
    h.stage_off_window();
    h.click(notes);
    assert!(h.refusal().is_some(), "the premise: the click was refused");
    assert_eq!(h.status(), None, "the refusal took the line");
}

/// The status line sits over the top of the terminal, and the program must never be resized for it: a resize would
/// redraw the program's screen on every download. Specified (R-9XT34: "Download status shows at the top of that
/// terminal"; the old message was positioned over the grid): showing the status line, and then a failure that stays,
/// asks the program for no new size and leaves the grid's area where it was.
#[gpui::test]
fn the_status_line_never_resizes_the_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "notes.txt", false)], None);
    let on = h.at_cell(2, 0);
    h.checked(on, "notes.txt", 10);
    drop(resizes(&h.opened));
    let before = h.at_cell(0, 0);
    h.click(on);
    h.save(Err(TransferError::Lost("connection reset".into())));
    assert!(h.status().is_some(), "the premise: the line shows");
    assert_eq!(resizes(&h.opened), Vec::<(u16, u16)>::new());
    assert_eq!(h.at_cell(0, 0), before, "the grid did not move");
}

/// A TUI that breaks a long path itself still printed one file, and both halves must name it, check it once and save
/// it whole, or a click on the tail would save the wrong file or none (R-1TGWM: "a path cut by a program's line break
/// links to the joined path from either half"). Specified (the e2e "both halves of a program-broken path disclose and
/// download the whole file"): a path whose head ends four columns short of the right edge, continued indented on the
/// next row, is checked once as the joined path, from its head; resting on the tail is the same hover and asks
/// nothing; a click on the tail saves the whole file.
#[gpui::test]
fn both_halves_of_a_cut_path_check_and_save_the_whole_file(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    // The head ends four columns short of the edge of the fitted width ([`Files::show`] checks the attach).
    let head = format!("{}/work/broken-", " ".repeat(usize::from(FITTED.0) - 17));
    h.show(
        vec![row(0, &head, false), row(1, "  file.txt", false)],
        None,
    );
    let (on_head, on_tail) = (h.at_cell(66, 0), h.at_cell(4, 1));
    h.checked(on_head, "/work/broken-file.txt", 29);
    h.rest_on(on_tail);
    assert!(h.checks().is_empty(), "the tail is the same hover");
    h.click(on_tail);
    assert_eq!(h.last_save(), ("/work/broken-file.txt".to_owned(), false));
}

/// A command that lists two long paths, one per line, prints what a path cut by a program's line break looks like, and
/// the join hid both files (R-1TGWM). Specified, when the host answers that the joined path is missing, or that it can't
/// be read (its answer when the upper path is a file): nothing shows until then, the path of the row under the pointer
/// is checked next, disclosed and saved, and moving to the other row checks that row's path. After the pointer left, the
/// joined path is asked for first again.
#[gpui::test]
fn two_paths_that_look_like_one_cut_path_are_each_offered(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (one, two) = (
        "/work/reports/january/sales-by-region.csv",
        "/work/reports/february/sales-by-region.csv",
    );
    let joined = format!("{one}{two}");
    h.show(vec![row(6, one, false), row(7, two, false)], None);
    let (upper, lower, off) = (h.at_cell(8, 6), h.at_cell(8, 7), h.at_cell(40, 11));
    for status in [
        DownloadFileStatus::NotFound,
        DownloadFileStatus::NotReadable,
    ] {
        h.rest_on(upper);
        let answer = h.check(&joined);
        h.assert_silent_hover();
        let mut stat = ready(&joined, 0);
        stat.info.status = status;
        h.answer(answer, stat);
        h.assert_silent_hover();

        let answer = h.check(one);
        h.answer(answer, ready(one, 10));
        assert!(h.shown() && h.pointer(), "the upper file is offered");
        h.checked(lower, two, 20);
        assert_eq!(h.line("terminal-file-status").as_deref(), Some("20 B"));
        h.click(lower);
        assert_eq!(h.last_save(), (two.to_owned(), false));
        h.checked(upper, one, 10);
        h.click(upper);
        assert_eq!(h.last_save(), (one.to_owned(), false));

        h.rest_on(off);
    }
}

/// Only the host's word that the joined path names no readable file says that the rows may be two paths; a check that
/// got no answer says nothing, and a folder there is something, so neither falls back (R-1TGWM). And the fallback is
/// about the text it was given for: output that changes the lower row makes a new joined path, which is asked for
/// first.
#[gpui::test]
fn only_a_missing_joined_path_gives_way_and_only_while_its_text_stays(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let (one, two) = (
        "/work/reports/january/sales-by-region.csv",
        "/work/reports/february/sales-by-region.csv",
    );
    let joined = format!("{one}{two}");
    h.show(vec![row(0, one, false), row(1, two, false)], None);
    let (on, off) = (h.at_cell(8, 0), h.at_cell(40, 5));
    let mut folder = ready(&joined, 0);
    folder.info.status = DownloadFileStatus::Folder;
    for answered in [
        Err(TransferError::Lost("connection reset".into())),
        Ok(folder),
    ] {
        h.rest_on(on);
        h.check(&joined).answer(answered);
        settle(h.cx);
        redraw(h.cx);
        assert!(h.checks().is_empty(), "nothing else is asked");
        h.assert_silent_hover();
        h.rest_on(off);
    }

    h.rest_on(on);
    let answer = h.check(&joined);
    let mut stat = ready(&joined, 0);
    stat.info.status = DownloadFileStatus::NotFound;
    h.answer(answer, stat);
    let answer = h.check(one);
    h.answer(answer, ready(one, 10));
    assert!(h.shown(), "the premise: the row's own path is offered");
    let other = "/work/reports/march/sales-by-country.csv";
    h.rewrite(vec![row(1, other, false)], None, 2);
    h.check(&format!("{one}{other}"));
    h.assert_silent_hover();
}

/// Often neither reading of two rows names a file: a path a program really cut whose file is gone, or two listed names
/// that no longer exist. If giving up the joined path could be undone by the answer for the row's own path, the two
/// would take turns and a resting pointer would ask the host about them forever. Specified (R-1TGWM; R-F53V8, "stay
/// silent"): with the joined path and then the row's own path answered as missing, further frames ask nothing and offer
/// nothing; and where the row by itself holds no path, the joined path's answer already ends the asking.
#[gpui::test]
fn two_missing_readings_settle_and_ask_nothing_more(cx: &mut TestAppContext) {
    let missing = |path: &str| {
        let mut stat = ready(path, 0);
        stat.info.status = DownloadFileStatus::NotFound;
        stat
    };
    let (one, two) = (
        "/work/reports/january/sales-by-region.csv",
        "/work/reports/february/sales-by-region.csv",
    );
    // The head ends four columns short of the edge, as in `both_halves_of_a_cut_path_check_and_save_the_whole_file`.
    let head = format!("{}/work/broken-", " ".repeat(usize::from(FITTED.0) - 17));
    for (rows, joined, own) in [
        ([one, two], format!("{one}{two}"), Some(two)),
        ([head.as_str(), "  file"], "/work/broken-file".into(), None),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.show(vec![row(0, rows[0], false), row(1, rows[1], false)], None);
        let on = h.at_cell(4, 1);
        h.rest_on(on);
        let answer = h.check(&joined);
        h.answer(answer, missing(&joined));
        if let Some(own) = own {
            let answer = h.check(own);
            h.answer(answer, missing(own));
        }
        for frame in 0..3 {
            redraw(h.cx);
            settle(h.cx);
            assert!(h.checks().is_empty(), "{joined}: asked again, {frame}");
            h.assert_silent_hover();
        }
        app.quit();
    }
}

impl Files<'_> {
    /// As if the destination display the pointer rests on had run past the bottom edge of the window's content area
    /// when last drawn, so the next click on its link is refused. No frame may come before that click, or the display
    /// records itself again.
    fn stage_off_window(&mut self) {
        let owner = self.owner.clone();
        self.cx.update(|_, cx| {
            let drawn = owner
                .read(cx)
                .disclosure_drawn()
                .expect("the premise: a display is shown");
            let mut panel = drawn.get().expect("the premise: the display was drawn");
            panel.bounds.origin.y = panel.area.bottom() - px(4.);
            drawn.set(Some(panel));
        });
    }
}

/// The terminal has one message line, and the newer of a refusal and a download's outcome must show there: a save that
/// fails while a refused click's explanation stands would otherwise stay hidden behind it and be cleared with it at the
/// next press, never seen (the old app's late message replaced the refusal). Specified: with a save in flight, a click
/// refused for a hidden display shows its explanation; the save then fails, and the failure shows in its place and
/// stays until the next press.
#[gpui::test]
fn a_save_failing_behind_a_refusal_shows_its_failure(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(6, "notes.txt", false)], None);
    let on = h.at_cell(2, 6);
    h.checked(on, "notes.txt", 10);
    h.click(on);
    h.stage_off_window();
    h.click(on);
    assert_eq!(
        h.refusal().as_deref(),
        Some(FILE_REFUSAL),
        "the premise: the refusal shows"
    );
    h.save(Err(TransferError::Lost("connection reset".into())));
    assert_eq!(h.refusal(), None);
    let failed = h.status().expect("the failure shows");
    assert_eq!(failed, LOST_DOWNLOAD);
    advance(h.cx, Duration::from_secs(10));
    assert_eq!(h.status(), Some(failed), "and stays");
}

/// A refusal takes the message line from a download's outcome for good: once the refusal is cleared at the next press,
/// an older success must not come back as if it were news. Both refusals clear it, a file click's and a web link's.
/// Specified: a success shows; a file click refused for a hidden display shows the refusal, and after the next press
/// neither shows; again, with a program's web hyperlink refused for a hidden display.
#[gpui::test]
fn a_refusal_takes_the_status_lines_place(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(
        vec![row(6, "notes.txt", false), row(7, "click here", true)],
        Some("https://example.com/page"),
    );
    let (on, web, blank) = (h.at_cell(2, 6), h.at_cell(2, 7), h.at_cell(40, 11));
    for refused in [on, web] {
        h.checked(on, "notes.txt", 10);
        h.click(on);
        h.save(Ok(saved(
            "/home/u/Downloads/notes.txt",
            OpenOutcome::NotAsked,
        )));
        assert!(h.status().is_some(), "the premise: the success shows");
        h.rest_on(refused);
        h.stage_off_window();
        h.click(refused);
        assert!(h.refusal().is_some(), "the refusal shows");
        h.rest_on(blank);
        h.click(blank);
        assert_eq!(h.refusal(), None);
        assert_eq!(
            h.status(),
            None,
            "and the success it replaced does not come back"
        );
    }
}

// ---- Presses on the message line -------------------------------------------------------------------------------------

/// The message line's two contents, by the element a test finds them under: a transfer's status and a refused click's
/// explanation. One helper gives both their press handling, but each is wired to its owner separately.
const STATUS_LINE: &str = "terminal-file-message-line";
const REFUSAL_LINE: &str = "terminal-link-refusal";

/// The row the file link is on in these tests: below the message line at its tallest, so the line never covers it.
const FILE_ROW: u16 = 6;

impl Files<'_> {
    /// Show an address on each of the top rows, where the message line goes, and `notes.txt` on [`FILE_ROW`], with the
    /// program's mouse reporting `reporting`. Returns the point on the file.
    fn show_addresses_under_the_line(&mut self, reporting: &str) -> Point<Pixels> {
        let address = |line| {
            format!(
                "https://example.com/{line}/{}",
                "under-the-message/".repeat(3)
            )
        };
        let mut rows: Vec<_> = (0u64..3)
            .map(|line| row(line, &address(line), false))
            .collect();
        rows.push(row(FILE_ROW.into(), "notes.txt", false));
        self.show(rows, None);
        self.h.fake().output(mouse_mode(reporting));
        settle(self.cx);
        self.at_cell(2, FILE_ROW)
    }

    /// Put the message drawn under `line` on screen, about a click on the file at `on`, with the pointer moved off the
    /// file afterwards: a refusal is raised above the approval cards until then and takes no press (R-FV5SS). Returns
    /// the middle of the line.
    fn raise_message(&mut self, line: &'static str, on: Point<Pixels>) -> Point<Pixels> {
        self.checked(on, "notes.txt", 10);
        if line == REFUSAL_LINE {
            self.stage_off_window();
            self.click(on);
        } else {
            self.click(on);
            self.save(Err(TransferError::Lost("connection reset".into())));
        }
        let blank = self.at_cell(40, 12);
        self.rest_on(blank);
        assert!(
            test_support::label(self.cx, line).is_some(),
            "the premise: the message shows"
        );
        test_support::center(self.cx, line)
    }
}

/// Why this matters: the message is a solid box over the top of the terminal, and a click on it used to go through to
/// text the user couldn't see: it opened an address, moved a selection or was reported to the program, while the message
/// went away as if it had been the target (R-GJ3JZ).
///
/// Specified: over rows of addresses, a single and a double click on a failed download's line, and on a refused click's
/// explanation, open nothing, select nothing, send the program nothing and leave focus in the other terminal, and the
/// message is gone. The first press of a double-click already takes the message away, so the second one lands where the
/// text is in view again. That holds with mouse reporting off and on. Afterwards the address that was under it can be
/// hovered and opened, and a double-click on it selects a word as usual.
#[gpui::test]
fn a_click_on_the_message_line_only_puts_it_away(cx: &mut TestAppContext) {
    let none = Modifiers::none();
    for line in [STATUS_LINE, REFUSAL_LINE] {
        for (reporting, count) in [("off", 1), ("off", 2), ("click", 1), ("click", 2)] {
            let case = format!("{line}, reporting {reporting}, click {count}");
            let mut app = cx.new_app();
            let mut h = selected(attached::tests::harness_connected(
                &mut app,
                true,
                Vec::new(),
            ));
            let file = h.show_addresses_under_the_line(reporting);
            let over = h.raise_message(line, file);
            let second = h.second_terminal();
            h.choose(&second);
            let _ = h.sent();
            let selection = h.selection();

            h.rest_on(over);
            for press in 1..=count {
                h.nth_click_at(over, press, none);
                redraw(h.cx);
            }
            assert_eq!(test_support::label(h.cx, line), None, "{case}: gone");
            assert_eq!(h.cx.opened_url(), None, "{case}: nothing opens");
            assert_eq!(h.selection(), selection, "{case}: nothing is selected");
            assert_eq!(h.sent(), [], "{case}: the program hears nothing");
            assert!(h.focused(&second), "{case}: focus stays");

            let blank = h.at_cell(40, 12);
            h.rest_on(blank);
            let under = h.hover_at(over);
            assert!(under.is_some(), "{case}: an address was under the line");
            h.click_at(over);
            assert_eq!(h.cx.opened_url(), under, "{case}: and opens now");
            if reporting == "off" {
                h.nth_click_at(over, 2, none);
                assert_ne!(h.selection(), selection, "{case}: a word is selected again");
            }
            app.quit();
        }
    }
}

/// Why this matters: a progress line stays up for as long as the transfer runs, which can be minutes, so putting it away
/// is only useful if it stays away; and the outcome is the news the user waits for, so it must still come (R-GJ3JZ,
/// R-9XT34).
///
/// Specified: a click on "Downloading…" removes it, and it hasn't come back ten seconds later; the save's outcome then
/// shows, and a click removes that too. On a Mac, with a save and a copy running, a click removes "Copying…"; the copy's
/// failure then shows, and a click on it leaves "Downloading…", since the save still runs.
#[gpui::test]
fn a_progress_line_clicked_away_stays_away_and_the_outcome_still_shows(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.show(
        vec![row(6, "notes.txt", false), row(7, "data.txt", false)],
        None,
    );
    let (notes, data, blank) = (h.at_cell(2, 6), h.at_cell(2, 7), h.at_cell(40, 12));
    let put_away = |h: &mut Files<'_>| {
        let over = test_support::center(h.cx, STATUS_LINE);
        h.click_at(over);
        redraw(h.cx);
        h.rest_on(blank);
    };
    h.checked(notes, "notes.txt", 10);
    h.click(notes);
    assert_eq!(h.status().as_deref(), Some("Downloading…"), "the premise");
    put_away(&mut h);
    assert_eq!(h.status(), None);
    advance(h.cx, Duration::from_secs(10));
    redraw(h.cx);
    assert_eq!(h.status(), None, "it stays away");
    let path = "/home/u/Downloads/notes.txt";
    h.save(Ok(saved(path, OpenOutcome::NotAsked)));
    assert_eq!(h.status(), Some(format!("Saved to {path}")));
    put_away(&mut h);
    assert_eq!(h.status(), None);

    h.checked(notes, "notes.txt", 10);
    h.click(notes);
    h.checked(data, "data.txt", 6);
    h.click_with(data, copy_chord(Platform::Mac));
    assert_eq!(h.status().as_deref(), Some("Copying…"), "the premise");
    put_away(&mut h);
    assert_eq!(h.status(), None);
    h.read_back(Err(TransferError::Lost("connection reset".into())));
    let failed = h.status();
    assert!(
        failed.is_some_and(|line| line.starts_with("Copy failed: ")),
        "the copy's outcome shows"
    );
    put_away(&mut h);
    assert_eq!(h.status().as_deref(), Some("Downloading…"));
}

/// Why this matters: people double-click file names out of habit. On the top rows, "Downloading…" comes up under the
/// pointer after the first press, and if the second one put it away, the user would see nothing more until the save ends
/// (R-GJ3JZ).
///
/// Specified: a double-click on a file on the top row saves it once and leaves "Downloading…" up; a single click on the
/// line then puts it away.
#[gpui::test]
fn a_double_click_on_a_file_under_the_message_line_keeps_its_progress(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "notes.txt", false)], None);
    let on = h.at_cell(2, 0);
    h.checked(on, "notes.txt", 10);
    h.nth_click_at(on, 1, Modifiers::none());
    redraw(h.cx);
    assert_eq!(h.status().as_deref(), Some("Downloading…"), "the premise");
    assert!(
        test_support::bounds(h.cx, STATUS_LINE).contains(&on),
        "the premise: the line lies under the pointer"
    );
    h.nth_click_at(on, 2, Modifiers::none());
    redraw(h.cx);
    assert_eq!(h.status().as_deref(), Some("Downloading…"));
    assert_eq!(h.admitted().len(), 1, "one save");
    h.nth_click_at(on, 1, Modifiers::none());
    redraw(h.cx);
    assert_eq!(h.status(), None);
}

/// Why this matters: the line takes the pointer's presses, but someone reading back through the output shouldn't have to
/// move the pointer off it first (R-GJ3JZ).
///
/// Specified: with "Downloading…" up, a wheel turn over it scrolls the terminal back, and the line stays.
#[gpui::test]
fn the_wheel_over_the_message_line_scrolls_the_terminal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let history = vec!["older output"; 40];
    h.show_with_history(&history, vec![row(6, "notes.txt", false)]);
    let on = h.at_cell(2, 6);
    h.checked(on, "notes.txt", 10);
    h.click(on);
    assert_eq!(h.status().as_deref(), Some("Downloading…"), "the premise");
    assert!(h.following(), "the premise: at the bottom");
    let over = test_support::center(h.cx, STATUS_LINE);
    h.wheel_at(over, 3.);
    assert!(!h.following(), "it scrolled back");
    assert_eq!(h.status().as_deref(), Some("Downloading…"));
}

/// Why this matters: a link's display near the top of the terminal lies partly over the message line, and a click on a
/// link counts only while nothing covers its display (R-7RPY1, R-2B4KQ). The line takes the pointer now, so if it were
/// taken for a cover, a file near the top couldn't be downloaded while a failure is up.
///
/// Specified: in a window with room for the display only above the link, a file link's display overlaps a long failure's
/// line, and a click on the link still saves the file.
#[gpui::test]
fn a_display_over_the_message_line_still_lets_its_link_be_clicked(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(4, "notes.txt", false)], None);
    let on = h.at_cell(2, 4);
    h.checked(on, "notes.txt", 10);
    h.click(on);
    let long = "the host said that the connection was reset by the other side. ".repeat(5);
    h.save(Err(TransferError::Lost(long)));
    let blank = h.at_cell(40, 4);
    h.rest_on(blank);
    let bottom = on.y + px(24.);
    h.cx.simulate_resize(gpui::size(px(816.), bottom));
    settle(h.cx);
    h.checked(on, "notes.txt", 10);
    let line = test_support::bounds(h.cx, STATUS_LINE);
    let display = test_support::bounds(h.cx, PANEL_ID);
    assert!(
        line.intersects(&display),
        "the premise: they overlap, {line:?} and {display:?}"
    );
    h.click(on);
    assert_eq!(h.admitted().len(), 2, "the click saved the file again");
    assert_eq!(h.refusal(), None);
}

/// Why this matters: the hint about a drag that copied nothing is dropped once the user does something else in that
/// terminal, and a click on the message is something else, though the terminal's own press handling never sees it
/// (R-CVZHA, R-5QGED).
///
/// Specified: with the program taking the mouse and "Downloading…" up, a drag followed by a right-click on the line
/// shows no hint when its waiting time ends; a click on the line after the hint has appeared closes it.
#[gpui::test]
fn a_click_on_the_message_line_ends_the_drag_hint(cx: &mut TestAppContext) {
    let grace = crate::terminal::drag_notice::GRACE;
    for (shown, button) in [(false, MouseButton::Right), (true, MouseButton::Left)] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.show(vec![row(6, "notes.txt", false)], None);
        h.fake().output(mouse_mode("click"));
        settle(h.cx);
        let on = h.at_cell(2, 6);
        h.checked(on, "notes.txt", 10);
        h.click(on);
        h.plain_drag();
        if shown {
            h.wait(grace);
        }
        assert_eq!(h.notice().is_some(), shown, "the premise");
        let over = test_support::center(h.cx, STATUS_LINE);
        h.cx.simulate_mouse_move(over, None, Modifiers::none());
        redraw(h.cx);
        h.cx.simulate_mouse_down(over, button, Modifiers::none());
        h.cx.simulate_mouse_up(over, button, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.status(), None, "the premise: the line took the click");
        h.wait(grace);
        assert_eq!(h.notice(), None, "{button:?}");
        app.quit();
    }
}

/// Why this matters: a click on a link in the top rows brings the message up under the pointer itself. To the terminal
/// the pointer then leaves the link, and it must not take that for a link display that covered its own pointer: that
/// holds the display back until the pointer moves to another cell, so the link would seem dead once the message was gone
/// (R-8CCXS, R-GJ3JZ).
///
/// Specified: a click on a file on the top row saves it, and "Downloading…" lies under the pointer. After a click on
/// that, resting on the same cell checks the file and shows its display again, and a click saves it again.
#[gpui::test]
fn a_message_that_comes_up_under_the_pointer_holds_nothing_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "notes.txt", false)], None);
    let on = h.at_cell(2, 0);
    h.checked(on, "notes.txt", 10);
    h.click(on);
    assert_eq!(h.status().as_deref(), Some("Downloading…"), "the premise");
    assert!(
        test_support::bounds(h.cx, STATUS_LINE).contains(&on),
        "the premise: the line lies under the pointer"
    );
    redraw(h.cx);
    h.click(on);
    assert_eq!(h.status(), None, "the click put the line away");
    h.rest_on(on);
    let (_, answer) = h.checks().pop().expect("the file is checked again");
    h.answer(answer, ready("/work/notes.txt", 10));
    assert!(h.display_counts(), "the display is back");
    h.click(on);
    assert_eq!(h.admitted().len(), 2, "and a click saves the file again");
}

// ---- Cancelling a save ----------------------------------------------------------------------------------------------

impl Files<'_> {
    /// Cancel the oldest running save through the same store as the panel. Check the request as well as the
    /// line, since forgetting an entry while leaving the transfer alive would look the same on screen.
    fn cancel_oldest(&mut self, request: usize) {
        assert!(!self.downloads[request].2.as_ref().unwrap().abandoned());
        self.cx.update(|_, cx| {
            let downloads = session::current_downloads(cx).unwrap();
            let id = downloads.read(cx).rows()[0].id;
            downloads.update(cx, |store, cx| store.cancel(id, cx));
        });
        settle(self.cx);
        redraw(self.cx);
        assert!(self.downloads[request].2.as_ref().unwrap().abandoned());
        assert!(self.posted().is_empty(), "Cancel posts nothing");
    }
}

/// Two clicks on one file can be cancelled separately, even after the user has left the terminal.
/// A hidden terminal must come back with progress for the remaining save only.
#[gpui::test]
fn cancel_from_another_session_abandons_only_its_save(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    h.cx.update(|_, cx| crate::local_state::select("s2", cx));
    h.cancel_oldest(0);
    assert!(!h.pending().abandoned());
    assert_eq!(h.hidden_line().as_deref(), Some("Downloading…"));
    h.cancel_oldest(1);
    assert_eq!(h.hidden_line(), None);
    assert!(h.waiting_results().is_empty());
}

/// The copy and the saves share a line but have independent lifetimes. Cancel must restore the copy's
/// progress both with another save running and when only the copy is left.
#[gpui::test]
fn cancel_restores_copy_progress_with_or_without_another_save(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.start_a_copy();
    let on = h.at_cell(2, 6);
    h.click(on);
    h.click(on);
    assert_eq!(h.admitted().len(), 2);
    assert_eq!(h.status().as_deref(), Some("Downloading…"));
    for request in 0..2 {
        h.cancel_oldest(request);
        assert!(!h.copies[0].2.as_ref().unwrap().abandoned());
        assert_eq!(h.status().as_deref(), Some("Copying…"));
    }
    h.read_back(Ok(b"copied".to_vec()));
    assert_eq!(h.status().as_deref(), Some("Copied to clipboard"));
}

/// A failure is the only explanation a user gets. Cancel must leave it in place, including when
/// the failed operation was a copy and the cancelled operation was a save.
#[gpui::test]
fn cancel_preserves_a_save_or_copy_failure(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.on(Platform::Mac);
    h.start_two_saves();
    let refused = || TransferError::Refused {
        status: 502,
        message: "the host went away".into(),
    };
    h.save(Err(refused()));
    let failed = Some("Download failed: the host went away, File: notes.txt");
    assert_eq!(h.status().as_deref(), failed);
    h.cancel_oldest(0);
    assert_eq!(h.status().as_deref(), failed);

    let on = h.at_cell(2, 6);
    h.click(on);
    assert_eq!(h.admitted().len(), 3);
    h.start_copy(on, "notes.txt");
    h.read_back(Err(refused()));
    let failed = Some("Copy failed: the host went away");
    assert_eq!(h.status().as_deref(), failed);
    h.cancel_oldest(2);
    assert_eq!(h.status().as_deref(), failed);
}

/// Cancel has no result of its own to replace a success. Once that success fades, the line must not
/// resurrect progress for the cancelled save.
#[gpui::test]
fn cancel_preserves_a_success_until_it_fades(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.start_two_saves();
    h.save(Ok(saved("/downloads/notes.txt", OpenOutcome::NotAsked)));
    let success = Some("Saved to /downloads/notes.txt");
    assert_eq!(h.status().as_deref(), success);
    h.cancel_oldest(0);
    assert_eq!(h.status().as_deref(), success);
    advance(h.cx, Duration::from_secs(5));
    assert_eq!(h.status(), None);
}

/// Dismissing progress is deliberate. Cancelling one of two saves must not put the line back for the other.
#[gpui::test]
fn cancel_leaves_dismissed_progress_hidden(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.start_two_saves();
    let over = test_support::center(h.cx, STATUS_LINE);
    h.click_at(over);
    redraw(h.cx);
    assert_eq!(h.status(), None);
    h.cancel_oldest(0);
    assert!(!h.pending().abandoned());
    assert_eq!(h.status(), None);
}

// ---- A copy ends with its terminal. A save goes on. -------------------------------------------------------------------

impl Files<'_> {
    /// Leave a copy waiting for its bytes. Keep the pointer over the file so a release test can leave with its
    /// disclosure still open.
    fn start_a_copy(&mut self) {
        self.on(Platform::Mac);
        self.show(vec![row(6, "notes.txt", false)], None);
        let on = self.at_cell(2, 6);
        self.start_copy(on, "notes.txt");
        assert!(!self.copies[0].2.as_ref().unwrap().abandoned());
        assert!(self.posted().is_empty());
    }

    /// Attach the terminal, which prints `notes.txt` on row 6, and click it: one save, still unanswered. The row is clear
    /// of the message line, which would take a second click there (R-GJ3JZ).
    fn start_a_save(&mut self) {
        self.show(vec![row(6, "notes.txt", false)], None);
        let on = self.at_cell(2, 6);
        self.checked(on, "notes.txt", 10);
        self.click(on);
        assert_eq!(self.admitted(), ["/work/notes.txt"], "one save went out");
        assert_eq!(self.status().as_deref(), Some("Downloading…"));
        assert_eq!(self.posted(), [""; 0], "the premise: no notice yet");
    }

    /// Two saves of the same file, both running.
    fn start_two_saves(&mut self) {
        self.start_a_save();
        let on = self.at_cell(2, 6);
        self.click(on);
        assert_eq!(
            self.admitted().len(),
            2,
            "the second click started its own save"
        );
    }

    /// Leave a successful save on the line, with no other report. The renamed file and failed
    /// open distinguish the helm's result from anything reconstructed from the click.
    fn fading_save(&mut self) {
        self.on(Platform::Mac);
        self.show(vec![row(6, "notes.txt", false)], None);
        let on = self.at_cell(2, 6);
        self.checked(on, "notes.txt", 10);
        self.click_with(
            on,
            Modifiers {
                platform: true,
                ..Modifiers::none()
            },
        );
        assert_eq!(self.last_save(), ("/work/notes.txt".to_owned(), true));
        self.save(Ok(saved(
            "/Downloads/notes (1).txt",
            OpenOutcome::NotOpened("no app opens it".into()),
        )));
        assert_eq!(
            self.status().as_deref(),
            Some("Saved to /Downloads/notes (1).txt · not opened: no app opens it")
        );
        assert!(self.waiting_results().is_empty());
        assert!(self.posted().is_empty());
    }

    /// This harness has no session list. Give the links the same departure signal and keep the
    /// terminal alive so a later host outage can expose a stale pending notice.
    fn leave_session(&mut self) {
        let owner = self.owner.clone();
        self.cx.update(|_, cx| {
            let files = owner.read(cx).files().clone();
            files.update(cx, FileLinks::leave_session);
        });
        settle(self.cx);
    }

    /// Acknowledge the one waiting result as the Downloads panel does on user close.
    /// The panel tests exercise which rows qualify. Here the line still holds the same result.
    fn acknowledge_result(&mut self) {
        self.cx.update(|_, cx| {
            let waiting = waiting(cx).unwrap();
            let rows = waiting.read(cx).rows();
            assert_eq!(rows.len(), 1);
            let id = rows[0].key();
            waiting.update(cx, |results, cx| results.seen(&HashSet::from([id]), cx));
        });
        assert!(self.waiting_results().is_empty());
    }

    /// End the save at `index`, whether or not its terminal is drawn.
    fn end(&mut self, index: usize, result: Result<SavedDownload, TransferError>) {
        let answer = self.downloads[index].2.take();
        answer.expect("the save still runs").answer(result);
        settle(self.cx);
    }

    /// Let the save at `index` succeed in a terminal that isn't drawn.
    fn finish_hidden(&mut self, index: usize) {
        self.end(
            index,
            Ok(saved("/home/u/Downloads/notes.txt", OpenOutcome::NotAsked)),
        );
    }

    /// What the status line says, also in a terminal that isn't drawn.
    fn hidden_line(&mut self) -> Option<String> {
        let owner = self.owner.clone();
        self.cx.update(|_, cx| {
            let status = &owner.read(cx).files().read(cx).status;
            status.as_ref().map(|status| status.words().0.to_string())
        })
    }

    /// The latest save, whose answer the terminal waits for.
    fn pending(&self) -> &FakeAnswer<SavedDownload> {
        let (_, _, answer) = self.downloads.last().expect("a save was asked for");
        answer.as_ref().expect("the save is unanswered")
    }

    /// The notices posted, as they read, oldest first.
    fn posted(&mut self) -> Vec<String> {
        let posted = self.cx.update(|_, cx| notices::posted(cx));
        posted
            .iter()
            .map(|notice| notice.text().to_string())
            .collect()
    }

    /// Read the waiting results in the same words as the list. This also works when the terminal
    /// isn't drawn, or when a dialog obscures the status line.
    fn waiting_results(&mut self) -> Vec<String> {
        self.cx.update(|_, cx| {
            waiting(cx)
                .unwrap()
                .read(cx)
                .rows()
                .iter()
                .map(|result| result.sentence().accessible_name().to_string())
                .collect()
        })
    }

    /// The session's host becomes unreachable, or answers again: its card dims the terminal, or goes.
    fn set_inert(&mut self, inert: bool) {
        let owner = self.owner.clone();
        self.cx
            .update(|_, cx| owner.update(cx, |owner, cx| owner.set_inert(inert, cx)));
        settle(self.cx);
        redraw(self.cx);
    }

    /// Another tab of the session takes this terminal's place in the pane: its set tells it so and stops drawing it.
    fn hide(&mut self) {
        self.hide_terminal();
        settle(self.cx);
    }
}

/// Keep the file links alive beyond their owner. A late answer must have no way to change the clipboard even then.
fn leave_during_copy(mut files: Files<'_>, expected: &str) -> Vec<String> {
    files.close_terminal();
    let Files { h, mut copies, .. } = files;
    let Harness { cx, owner, .. } = h;
    let _held = cx.update(|_, cx| owner.read(cx).files().clone());
    let gone = owner.downgrade();
    drop(owner);
    redraw(cx);
    settle(cx);
    assert!(gone.upgrade().is_none(), "the terminal is gone");
    let answer = copies[0].2.take().unwrap();
    assert!(answer.abandoned(), "the terminal abandoned the read");
    answer.answer(Ok(b"late".to_vec()));
    settle(cx);
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(expected)
    );
    cx.update(|_, cx| notices::posted(cx))
        .iter()
        .map(|n| n.text().to_string())
        .collect()
}

/// An open disclosure mustn't postpone cancellation. Report the session as the user knew it at the click, even
/// after a rename, and leave the clipboard alone (R-NY7J3).
#[gpui::test]
fn leaving_with_the_file_display_open_cancels_one_copy(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_copy();
    let mut renamed = test_support::session_entry("s1");
    renamed.value["title"] = "Something else".into();
    h.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: test_support::meta(&["s1"]),
        upsert: vec![renamed],
        remove: Vec::new(),
    });
    settle(h.cx);
    let away = h.at_cell(40, 5);
    h.rest_on(away);
    let on = h.at_cell(2, 6);
    h.checked(on, "notes.txt", 10);
    assert!(h.display_counts(), "the disclosure is open");
    assert_eq!(
        leave_during_copy(h, "before"),
        ["Copying notes.txt from Build artifacts was cancelled. Nothing was copied."]
    );
}

/// A newer write already decided what belongs on the clipboard. Leaving mustn't report that nothing was copied.
#[gpui::test]
fn leaving_after_a_newer_write_abandons_the_copy_silently(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_copy();
    h.cx.update(|_, cx| {
        crate::components::write_clipboard(gpui::ClipboardItem::new_string("new".into()), cx)
    });
    assert!(leave_during_copy(h, "new").is_empty());
}

/// The window is going away on Quit, so releasing its terminal mustn't post a notice even with voice disabled.
#[gpui::test]
fn quitting_abandons_the_copy_silently(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_copy();
    h.cx.update(|_, cx| crate::voice::recordings::quit(cx));
    assert!(leave_during_copy(h, "before").is_empty());
}

/// A hidden tab keeps its copy, but a failure needs a notice immediately. The old progress mustn't reappear.
#[gpui::test]
fn a_copy_that_fails_behind_another_tab_posts_its_reason(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.start_a_copy();
    h.hide();
    assert!(!h.copies[0].2.as_ref().unwrap().abandoned());
    h.read_back(Err(TransferError::Refused {
        status: 502,
        message: "the host went away".into(),
    }));
    assert_eq!(h.posted(), ["Copying notes.txt failed: the host went away"]);
    assert_eq!(h.hidden_line(), None);
    assert_eq!(h.clipboard().as_deref(), Some("before"));
}

/// A copy in another tab can still succeed. Its contents reach the clipboard without posting a banner.
#[gpui::test]
fn a_hidden_copy_can_still_succeed_silently(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.start_a_copy();
    h.hide();
    h.read_back(Ok(b"new".to_vec()));
    assert_eq!(h.clipboard().as_deref(), Some("new"));
    assert!(h.posted().is_empty());
}

/// An unreachable host obscures the line. A failure arriving after that point goes directly to a notice.
#[gpui::test]
fn a_copy_that_fails_in_a_dimmed_terminal_posts_its_reason(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_copy();
    h.set_inert(true);
    assert!(!h.copies[0].2.as_ref().unwrap().abandoned());
    h.read_back(Err(TransferError::Refused {
        status: 502,
        message: "the host went away".into(),
    }));
    h.set_inert(false);
    assert_eq!(
        h.posted(),
        ["Copying notes.txt from Build artifacts failed: the host went away"]
    );
    assert_eq!(h.status(), None);
}

/// Why: a large file takes minutes, and a user who opens another session meanwhile expects to find it in Downloads. The
/// save used to end silently with its terminal, which every session switch drops. Once the terminal has gone, a notice
/// is the only place that can say where the file went, and it needs to say which file and session it is about.
///
/// Specified (R-9XT34 and R-X7G70): a save goes on after the pointer leaves the link and after its terminal has closed.
/// When it ends, one notice names the file, the session as it was titled at the click, and where the file was saved.
/// Renaming the session meanwhile doesn't change that. Neither does something that still holds the terminal's file
/// links while the session is still the selected one.
#[gpui::test]
fn a_save_outlives_the_hover_and_the_terminal(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_save();
    let away = h.at_cell(40, 5);
    h.rest_on(away);
    assert!(!h.pending().abandoned(), "leaving the link keeps the save");

    let mut renamed = test_support::session_entry("s1");
    renamed.value["title"] = "Something else".into();
    h.helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: test_support::meta(&["s1"]),
        upsert: vec![renamed],
        remove: Vec::new(),
    });
    settle(h.cx);

    // The terminal leaves its window, which stays open, and the test's own handle goes too.
    h.close_terminal();
    let Files {
        h, mut downloads, ..
    } = h;
    let Harness { cx, owner, .. } = h;
    let _held = cx.update(|_, cx| owner.read(cx).files().clone());
    let gone = owner.downgrade();
    drop(owner);
    redraw(cx);
    assert!(
        gone.upgrade().is_none(),
        "the premise: the terminal is gone"
    );
    let answer = downloads[0].2.take().expect("the save is unanswered");
    assert!(!answer.abandoned(), "closing the terminal keeps the save");

    answer.answer(Ok(saved(
        "/home/u/Downloads/notes.txt",
        OpenOutcome::NotAsked,
    )));
    settle(cx);
    let posted = cx.update(|_, cx| notices::posted(cx));
    let texts: Vec<_> = posted.iter().map(Notice::text).collect();
    assert_eq!(
        texts,
        ["Saved notes.txt from Build artifacts to /home/u/Downloads/notes.txt"]
    );
}

/// Why: a failure nobody hears about is what the user takes for a finished download. It also has to read well for a
/// session that has no title, where naming the session would leave a hole in the sentence.
///
/// Specified (R-9XT34): a save that fails once another session is selected posts one notice with the file and the
/// reason, also while its terminal still exists. With an empty session title, the notice leaves the session out.
#[gpui::test]
fn a_save_that_fails_after_switching_sessions_says_why(cx: &mut TestAppContext) {
    let mut h = titled(cx, "");
    h.start_a_save();
    h.cx.update(|_, cx| crate::local_state::select("s2", cx));
    h.save(Err(TransferError::Refused {
        status: 502,
        message: "the host went away".into(),
    }));
    assert_eq!(
        h.posted(),
        ["Downloading notes.txt failed: the host went away"]
    );
}

/// Why: the notice is for a save the user can't see end. Posting one for a terminal in front of them would say
/// everything twice and leave a banner to dismiss after every download.
///
/// Specified (R-9XT34): a save that ends in the terminal shown reports on its status line, whether it succeeds or fails,
/// and posts no notice. In an active window neither waits in the list when a click starts the next save.
#[gpui::test]
fn a_save_that_ends_in_the_terminal_shown_posts_no_notice(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_save();
    assert!(h.cx.update(|window, cx| crate::ticker::is_active(window, cx)));
    h.save(Ok(saved(
        "/home/u/Downloads/notes.txt",
        OpenOutcome::NotAsked,
    )));
    assert_eq!(
        h.status().as_deref(),
        Some("Saved to /home/u/Downloads/notes.txt")
    );
    assert!(h.waiting_results().is_empty());
    let on = h.at_cell(2, 6);
    h.click(on);
    h.save(Err(TransferError::Lost("connection reset".into())));
    assert_eq!(h.status().as_deref(), Some(LOST_DOWNLOAD));
    assert_eq!(h.posted(), [""; 0]);
    assert!(h.waiting_results().is_empty());
}

/// The Downloads row for [`Files::fading_save`], including both the requested and published names.
const WAITING_SAVE: &str = "Saved notes.txt from Build artifacts to /Downloads/notes (1).txt · not opened: no app opens it";

/// The stream can drop independently of the download. Keep the save as soon as the reconnect
/// card covers it. If the user reads it then, a second cover before the fade must not put it back.
#[gpui::test]
fn a_reconnect_keeps_a_fading_save(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.fading_save();
    h.fake().drop_link();
    settle(h.cx);
    let owner = h.owner.clone();
    assert!(h.cx.update(|_, cx| owner.read(cx).reconnecting()));
    assert_eq!(h.waiting_results(), [WAITING_SAVE]);
    h.acknowledge_result();
    h.set_inert(true);
    advance(h.cx, Duration::from_secs(5));
    assert!(h.waiting_results().is_empty());
    assert!(h.posted().is_empty());
}

/// The host can disappear without a stream event first. Dimming alone must keep the result,
/// even if the terminal becomes usable again after the fade.
#[gpui::test]
fn dimming_keeps_only_a_shown_fading_save(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.fading_save();
    h.set_inert(true);
    assert_eq!(h.status(), None);
    assert_eq!(h.waiting_results(), [WAITING_SAVE]);
    advance(h.cx, Duration::from_secs(5));
    h.set_inert(false);
    assert_eq!(h.status(), None);
    assert_eq!(h.waiting_results(), [WAITING_SAVE]);
    assert!(h.posted().is_empty());
}

/// A card that arrives after the line went away covered nothing. Even an open error fades
/// with the save and must not turn into a waiting failure.
#[gpui::test]
fn a_disconnect_after_the_fade_keeps_nothing(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.fading_save();
    advance(h.cx, Duration::from_secs(5));
    assert_eq!(h.status(), None);
    h.set_inert(true);
    assert!(h.waiting_results().is_empty());
    assert!(h.posted().is_empty());
}

/// All tabs get the host outage, including ones the user already left. Neither switching
/// away voluntarily nor dimming that hidden terminal should add a saved result.
#[gpui::test]
fn dimming_a_hidden_tab_leaves_its_save_out_of_downloads(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.fading_save();
    h.hide();
    assert!(h.hidden_line().is_some());
    assert!(h.waiting_results().is_empty());
    h.set_inert(true);
    h.leave_session();
    assert!(h.waiting_results().is_empty());
    assert!(h.posted().is_empty());
}

/// A window reset drops the terminal and its timers. The completed save must already be
/// in Downloads by then and the only notice on reconnect must be the connection loss.
#[gpui::test]
fn a_reset_keeps_a_fading_save(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.fading_save();
    h.helm.break_channel();
    h.cx.run_until_parked();
    assert_eq!(h.waiting_results(), [WAITING_SAVE]);
    assert!(h.posted().is_empty());
    h.helm.connect(vec![test_support::sessions(&["s1"])]);
    h.cx.run_until_parked();
    assert_eq!(h.waiting_results(), [WAITING_SAVE]);
    assert_eq!(
        h.cx.update(|_, cx| notices::posted(cx)),
        [Notice::ConnectionLost]
    );
}

/// Reset retires hidden terminals too. Neither those nor an already expired line
/// lost a visible result when the window went away.
#[gpui::test]
fn a_reset_leaves_hidden_or_faded_saves_alone(cx: &mut TestAppContext) {
    for hidden in [true, false] {
        let mut app = cx.new_app();
        let mut h = titled(&mut app, "Build artifacts");
        h.fading_save();
        if hidden {
            h.hide();
            assert!(h.hidden_line().is_some());
        } else {
            advance(h.cx, Duration::from_secs(5));
            assert!(h.hidden_line().is_none());
        }
        h.helm.break_channel();
        h.cx.run_until_parked();
        assert!(h.waiting_results().is_empty());
    }
}

/// A success can fade while another app is in front. The result must still be there when the
/// user returns, under the numbered name the helm chose, with no duplicate banner (R-9XT34).
#[gpui::test]
fn a_save_in_an_inactive_window_waits_past_the_fade(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_save();
    h.cx.deactivate_window();
    assert!(
        !h.cx
            .update(|window, cx| crate::ticker::is_active(window, cx))
    );
    h.end(0, Ok(saved("notes (1).txt", OpenOutcome::NotAsked)));
    assert_eq!(h.hidden_line().as_deref(), Some("Saved to notes (1).txt"));
    advance(h.cx, Duration::from_secs(5));
    assert_eq!(h.hidden_line(), None);
    assert_eq!(
        h.waiting_results(),
        ["Saved notes.txt from Build artifacts to notes (1).txt"]
    );
    assert!(h.posted().is_empty());
}

/// An active window alone doesn't mean a line can be read. Settings can cover it for the whole fade.
#[gpui::test]
fn a_save_behind_settings_waits(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_save();
    let opener = test_support::handle(h.cx);
    let settings =
        h.cx.update(|window, cx| {
            crate::settings::open(&opener, &crate::focus::Mark::take(cx), window, cx)
        })
        .expect("Settings opened");
    settle(h.cx);
    h.cx.update(|window, cx| {
        assert!(crate::ticker::is_active(window, cx));
        assert!(crate::layers::is_open(settings, window, cx));
    });
    h.end(0, Ok(saved("notes.txt", OpenOutcome::NotAsked)));
    assert_eq!(
        h.waiting_results(),
        ["Saved notes.txt from Build artifacts to notes.txt"]
    );
    assert!(h.posted().is_empty());
}

/// Both saves can finish before the terminal draws a single frame. The second gets the line
/// and only the one it replaced waits, even after the line fades (R-9XT34).
#[gpui::test]
fn only_the_replaced_success_waits_past_the_fade(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    assert!(h.cx.update(|window, cx| crate::ticker::is_active(window, cx)));
    h.end(0, Ok(saved("notes.txt", OpenOutcome::NotAsked)));
    assert_eq!(h.hidden_line().as_deref(), Some("Saved to notes.txt"));
    assert!(h.waiting_results().is_empty());
    h.end(1, Ok(saved("notes (1).txt", OpenOutcome::NotAsked)));
    assert_eq!(h.hidden_line().as_deref(), Some("Saved to notes (1).txt"));
    advance(h.cx, Duration::from_secs(5));
    assert_eq!(h.hidden_line(), None);
    assert_eq!(
        h.waiting_results(),
        ["Saved notes.txt from Build artifacts to notes.txt"]
    );
    assert!(h.posted().is_empty());
}

/// One line can explain only the last result. Keep a success replaced before its fade and one
/// suppressed by a failure, even if the two saves are of the same file.
#[gpui::test]
fn a_replaced_save_and_one_behind_a_failure_both_wait(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    let on = h.at_cell(2, 6);
    h.click(on);
    assert_eq!(h.admitted().len(), 3);
    h.end(0, Ok(saved("notes.txt", OpenOutcome::NotAsked)));
    assert_eq!(h.hidden_line().as_deref(), Some("Saved to notes.txt"));
    assert!(h.waiting_results().is_empty());
    h.end(1, Err(TransferError::Lost("interrupted".into())));
    let failure = h.hidden_line().expect("the failure took the line");
    assert!(failure.contains("interrupted"));
    let first = "Saved notes.txt from Build artifacts to notes.txt";
    assert_eq!(h.waiting_results(), [first]);
    h.end(2, Ok(saved("notes (1).txt", OpenOutcome::NotAsked)));
    assert_eq!(h.hidden_line(), Some(failure));
    assert_eq!(
        h.waiting_results(),
        [
            first,
            "Saved notes.txt from Build artifacts to notes (1).txt"
        ]
    );
    assert!(h.posted().is_empty());
}

/// A result can be read in the list while its line still shows. Replacing the line then must not
/// put that same result back, even though its status hadn't faded or been pressed away.
#[gpui::test]
fn a_result_seen_before_replacement_stays_seen(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    h.cx.deactivate_window();
    assert!(
        !h.cx
            .update(|window, cx| crate::ticker::is_active(window, cx))
    );
    h.end(0, Ok(saved("notes.txt", OpenOutcome::NotAsked)));
    assert_eq!(h.waiting_results().len(), 1);
    h.acknowledge_result();
    assert_eq!(h.hidden_line().as_deref(), Some("Saved to notes.txt"));
    h.end(1, Ok(saved("notes (1).txt", OpenOutcome::NotAsked)));
    assert_eq!(
        h.waiting_results(),
        ["Saved notes.txt from Build artifacts to notes (1).txt"]
    );
}

/// A replaced failure already waits. Leaving must add only the newest failure, and take both
/// out of the queue of notices a host outage would otherwise post on return.
#[gpui::test]
fn departure_transfers_each_failure_once(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    for save in 0..2 {
        h.end(save, Err(TransferError::Lost(format!("reason {save}"))));
    }
    assert!(h.status().unwrap().contains("reason 1"));
    let replaced = h.waiting_results();
    assert_eq!(replaced.len(), 1);
    assert!(replaced[0].contains("reason 0"));
    h.hide();
    assert_eq!(h.waiting_results(), replaced, "hiding a tab is not leaving");
    h.leave_session();
    assert_eq!(h.hidden_line(), None);
    let both = h.waiting_results();
    assert_eq!(both.len(), 2);
    assert_eq!(both[0], replaced[0]);
    assert!(both[1].contains("reason 1"));
    h.leave_session();
    h.set_inert(true);
    assert_eq!(h.waiting_results(), both);
    assert!(h.posted().is_empty());
}

/// A failed download can still be on the line after the user has read it in Downloads.
/// Departure must drop its pending notice even though there's no longer a row to move.
#[gpui::test]
fn departure_does_not_recreate_a_seen_failure(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_save();
    h.cx.deactivate_window();
    assert!(
        !h.cx
            .update(|window, cx| crate::ticker::is_active(window, cx))
    );
    h.end(0, Err(TransferError::Lost("connection reset".into())));
    h.acknowledge_result();
    assert_eq!(h.hidden_line().as_deref(), Some(LOST_DOWNLOAD));
    h.leave_session();
    assert_eq!(h.hidden_line(), None);
    h.set_inert(true);
    assert!(h.waiting_results().is_empty());
    assert!(h.posted().is_empty());
}

/// A press already dismissed this failure. Switching sessions cannot make it unread again.
#[gpui::test]
fn departure_leaves_a_dismissed_failure_alone(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_save();
    h.save(Err(TransferError::Lost("connection reset".into())));
    assert_eq!(h.status().as_deref(), Some(LOST_DOWNLOAD));
    let away = h.at_cell(40, 5);
    h.rest_on(away);
    h.click(away);
    assert_eq!(h.status(), None);
    h.leave_session();
    assert!(h.waiting_results().is_empty());
    assert!(h.posted().is_empty());
}

/// The copy and save can fail in either order. Only the save belongs in Downloads. A later
/// outage must still report the copy once, even if the save replaced it on the line.
fn leave_with_both_failures(cx: &mut TestAppContext, copy_first: bool) {
    let mut h = titled(cx, "Build artifacts");
    h.on(Platform::Mac);
    h.start_a_save();
    let on = h.at_cell(2, 6);
    h.start_copy(on, "notes.txt");
    let copy = "Copy failed: unreadable";
    let save = "Download failed: disk full, File: notes.txt";
    for copying in [copy_first, !copy_first] {
        let error = TransferError::Refused {
            status: 502,
            message: if copying { "unreadable" } else { "disk full" }.into(),
        };
        if copying {
            h.read_back(Err(error));
            assert_eq!(h.status().as_deref(), Some(copy));
        } else {
            h.save(Err(error));
            assert_eq!(h.status().as_deref(), Some(save));
        }
    }
    let failed = "Downloading notes.txt from Build artifacts failed: disk full";
    h.leave_session();
    assert_eq!(h.hidden_line().as_deref(), Some(copy));
    assert_eq!(h.waiting_results(), [failed]);
    assert!(h.posted().is_empty());
    h.set_inert(true);
    assert_eq!(h.waiting_results(), [failed]);
    assert_eq!(
        h.posted(),
        ["Copying notes.txt from Build artifacts failed: unreadable"]
    );
}

/// The save that lost the line to a copy is already waiting. Remove only its pending notice.
#[gpui::test]
fn departure_keeps_a_copy_failure_on_the_line(cx: &mut TestAppContext) {
    leave_with_both_failures(cx, false);
}

/// A save can replace a copy failure. Once the save leaves, restore the copy's line and
/// keep its pending notice so a later outage still explains why nothing was copied.
#[gpui::test]
fn departure_restores_a_replaced_copy_failure(cx: &mut TestAppContext) {
    leave_with_both_failures(cx, true);
}

/// Why: a tab behind another one still exists, so asking only whether the terminal is there would put the report on a
/// line nobody sees, where a success fades before the user comes back. The hidden line must not go on saying
/// "Downloading…" either, since it comes back with its tab.
///
/// Specified (R-9XT34): a save that ends while another tab of its session is shown posts one notice, and the hidden
/// tab's status line is empty.
#[gpui::test]
fn a_save_that_ends_behind_another_tab_posts_a_notice(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_save();
    h.hide();
    h.save(Ok(saved(
        "/home/u/Downloads/notes.txt",
        OpenOutcome::NotAsked,
    )));
    assert_eq!(
        h.posted(),
        ["Saved notes.txt from Build artifacts to /home/u/Downloads/notes.txt"]
    );
    assert_eq!(h.hidden_line(), None, "it no longer says Downloading");
    assert!(h.waiting_results().is_empty());
}

/// Why: a host that drops away is an ordinary reason for a download to fail, and it also brings up the card that dims
/// the terminal. No status line is drawn then, so a failure written there would be gone for good once the user opened
/// another session.
///
/// Specified (R-9XT34, R-WHJ9X): a save that fails while its terminal is dimmed under the unreachable card posts one
/// notice with the reason, and the status line is empty when the terminal comes back.
#[gpui::test]
fn a_save_that_fails_in_a_dimmed_terminal_posts_a_notice(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_save();
    h.set_inert(true);
    h.save(Err(TransferError::Refused {
        status: 502,
        message: "the host went away".into(),
    }));
    assert_eq!(
        h.posted(),
        ["Downloading notes.txt from Build artifacts failed: the host went away"]
    );
    h.set_inert(false);
    assert_eq!(h.status(), None, "it no longer says Downloading");
}

/// Why: when a host drops away, its downloads usually fail just before the card goes up, so the reason is on the status
/// line for an instant and then hidden. It would be gone for good once the user opened another session, or once the
/// host came back with the session interrupted.
///
/// Specified (R-9XT34, R-WHJ9X): one of two saves fails in view, then the terminal is dimmed. One notice says why it
/// failed, and the line goes back to "Downloading…" for the other. A second card posts nothing more.
#[gpui::test]
fn a_failure_in_view_moves_to_a_notice_when_the_terminal_is_dimmed(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    h.save(Err(TransferError::Refused {
        status: 502,
        message: "the host went away".into(),
    }));
    assert_eq!(h.posted(), [""; 0], "the premise: no notice yet");
    assert_eq!(
        h.status().as_deref(),
        Some("Download failed: the host went away, File: notes.txt"),
        "the premise: the line reports it"
    );
    for _ in 0..2 {
        h.set_inert(true);
        assert_eq!(
            h.posted(),
            ["Downloading notes.txt from Build artifacts failed: the host went away"]
        );
        h.set_inert(false);
        assert_eq!(h.status().as_deref(), Some("Downloading…"));
    }
}

/// Why: a host that drops away fails everything it was sending at once, while the line shows only the newest failure.
/// The ones it replaced were never on screen long enough to read.
///
/// Specified (R-9XT34, R-GJ3JZ): two saves fail in view, then the terminal is dimmed. Each save gets a notice, the
/// older one first, and nothing is left on the line or in the list where the older failure waited.
#[gpui::test]
fn every_failure_in_view_moves_to_a_notice_when_the_terminal_is_dimmed(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    for save in 0..2 {
        h.end(save, Err(TransferError::Lost(format!("reason {save}"))));
    }
    assert_eq!(h.posted(), [""; 0], "the premise: no notice yet");
    let line = h.status().expect("the premise: the line shows a failure");
    assert!(line.contains("reason 1"), "the premise: the newest: {line}");
    let waiting = h.waiting_results();
    assert_eq!(waiting.len(), 1);
    assert!(waiting[0].contains("reason 0"), "the one replaced waits");
    h.set_inert(true);
    assert_each_save_reported(&h.posted());
    assert!(h.waiting_results().is_empty(), "both now have banners");
    h.set_inert(false);
    assert_eq!(h.status(), None);
}

/// One notice for each of the two failed saves, in the order they failed. Their reasons are "reason 0" and "reason 1".
#[track_caller]
fn assert_each_save_reported(posted: &[String]) {
    assert_eq!(posted.len(), 2, "one notice per save: {posted:?}");
    for (save, notice) in posted.iter().enumerate() {
        assert!(notice.contains(&format!("reason {save}")), "{notice}");
    }
}

/// Why: the copy and the saves share a single line. Moving it to notices must account for all the failures.
///
/// Specified (R-9XT34, R-GJ3JZ): two saves fail in view, then a contents copy does, then the terminal is dimmed. Each
/// save and the copy get a notice, leaving the line clear.
#[gpui::test]
fn failures_a_copys_failure_replaced_move_to_notices_when_the_terminal_is_dimmed(
    cx: &mut TestAppContext,
) {
    let mut h = titled(cx, "Build artifacts");
    h.on(Platform::Mac);
    h.start_two_saves();
    let on = h.at_cell(2, 6);
    h.start_copy(on, "notes.txt");
    for save in 0..2 {
        h.end(save, Err(TransferError::Lost(format!("reason {save}"))));
    }
    h.read_back(Err(TransferError::Refused {
        status: 502,
        message: "the host went away".into(),
    }));
    let copy_failed = "Copy failed: the host went away";
    assert_eq!(h.posted(), [""; 0], "the premise: no notice yet");
    assert_eq!(h.status().as_deref(), Some(copy_failed), "the premise");
    h.set_inert(true);
    let posted = h.posted();
    assert_eq!(posted.len(), 3);
    assert_each_save_reported(&posted[..2]);
    assert_eq!(
        posted[2],
        "Copying notes.txt from Build artifacts failed: the host went away"
    );
    h.set_inert(false);
    assert_eq!(h.status(), None);
}

/// Why: the line of a hidden tab comes back with its tab, so a save that ends meanwhile must not take away what is
/// still true on it (R-GJ3JZ).
///
/// Specified: with two saves in a tab that gets hidden, the line says "Downloading…" until the second one ends too.
#[gpui::test]
fn a_hidden_line_still_names_a_save_that_runs(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    h.hide();
    for (save, line) in [(0, Some("Downloading…")), (1, None)] {
        h.finish_hidden(save);
        assert_eq!(h.posted().len(), save + 1, "each end is reported");
        assert_eq!(h.hidden_line().as_deref(), line);
    }
}

/// Why: a failure stays until the user has read it (R-GJ3JZ), also when another save ends while its tab is hidden.
///
/// Specified: one of two saves fails in view, then the tab is hidden and the other ends. The line still says why the
/// first one failed.
#[gpui::test]
fn a_hidden_line_keeps_an_unread_failure(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    h.save(Err(TransferError::Refused {
        status: 502,
        message: "the host went away".into(),
    }));
    let failed = h.hidden_line().expect("the failure shows");
    assert_eq!(
        failed,
        "Download failed: the host went away, File: notes.txt"
    );
    h.hide();
    h.finish_hidden(0);
    assert_eq!(h.posted().len(), 1, "the other save's end is reported");
    assert_eq!(h.hidden_line(), Some(failed));
}

/// A reset has its own explanation. Neither a connection loss nor displacement may add a cancellation notice.
#[gpui::test]
fn a_reset_ends_a_copy_silently(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_copy();
    h.helm.break_channel();
    h.cx.run_until_parked();
    assert!(h.copies[0].2.as_ref().unwrap().abandoned());
    assert!(h.posted().is_empty());
    h.helm.connect(vec![test_support::sessions(&["s1"])]);
    h.cx.run_until_parked();
    assert_eq!(
        h.cx.update(|_, cx| notices::posted(cx)),
        [Notice::ConnectionLost]
    );
}

/// Displacement retires the UI session too, even if the window never takes the helm back.
#[gpui::test]
fn displacement_ends_a_copy_silently(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_copy();
    h.helm.displace();
    h.cx.run_until_parked();
    assert!(h.copies[0].2.as_ref().unwrap().abandoned());
    assert!(
        !h.cx
            .update(|_, cx| notices::posted(cx))
            .iter()
            .any(|n| matches!(n, Notice::CopyInterrupted(_)))
    );
}

/// Why: the reset is the one event that still ends a save while the app runs. Its request must go with it, so that the
/// helm removes what it staged, and one generic notice covers everything the reset interrupted. A second notice per
/// save would claim an end the app never learned.
///
/// Specified (R-1ZM6T, R-TPNGF, R-EYM56): when the helm channel resets, a running save's request is dropped then, not
/// when the app reconnects, and the only notice after the reconnect is the one about the lost connection.
#[gpui::test]
fn a_reset_ends_a_save_with_the_generic_notice_alone(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_a_save();
    h.helm.break_channel();
    h.cx.run_until_parked();
    assert!(h.pending().abandoned(), "the reset dropped the request");
    assert!(h.waiting_results().is_empty(), "the save never finished");
    assert_eq!(h.posted(), [""; 0], "the save says nothing of its own");
    h.helm.connect(vec![test_support::sessions(&["s1"])]);
    h.cx.run_until_parked();
    assert_eq!(
        h.cx.update(|_, cx| notices::posted(cx)),
        [Notice::ConnectionLost]
    );
}

/// Why: a user can save one file twice, or two files of the same name, and both reports can read the same. Merged into
/// one they would hide a save, and one Dismiss would clear a report the user has not read.
///
/// Specified (R-HNHN8): two saves with the same name that end the same way post two notices, and withdrawing one leaves
/// the other.
#[gpui::test]
fn two_saves_of_one_name_give_two_notices(cx: &mut TestAppContext) {
    let mut h = titled(cx, "Build artifacts");
    h.start_two_saves();
    h.hide();
    for (_, _, answer) in &mut h.downloads {
        let answer = answer.take().expect("neither save was answered yet");
        answer.answer(Err(TransferError::Refused {
            status: 502,
            message: "the host went away".into(),
        }));
    }
    settle(h.cx);
    let line = "Downloading notes.txt from Build artifacts failed: the host went away";
    assert_eq!(h.posted(), [line, line]);

    let first = h.cx.update(|_, cx| notices::posted(cx).remove(0));
    h.cx.update(|_, cx| notices::withdraw(first, cx));
    assert_eq!(h.posted(), [line]);
}

/// Two attempts can fail in identical words. Each report must survive a reset and have its own Dismiss.
#[gpui::test]
fn identical_copy_failures_survive_a_reset_and_dismiss_separately(cx: &mut TestAppContext) {
    let mut h = titled(cx, "");
    h.on(Platform::Mac);
    h.show(vec![row(6, "notes.txt", false)], None);
    let on = h.at_cell(2, 6);
    let away = h.at_cell(40, 5);
    for _ in 0..2 {
        h.start_copy(on, "notes.txt");
        h.rest_on(away);
        h.read_back(Err(TransferError::Refused {
            status: 502,
            message: "the host went away".into(),
        }));
        h.set_inert(true);
        h.set_inert(false);
    }
    let line = "Copying notes.txt failed: the host went away";
    assert_eq!(h.posted(), [line, line]);
    h.helm.break_channel();
    h.cx.run_until_parked();
    assert_eq!(h.posted(), [line, line]);
    let first = h.cx.update(|_, cx| notices::posted(cx).remove(0));
    h.cx.update(|_, cx| notices::withdraw(first, cx));
    assert_eq!(h.posted(), [line]);
}

// ---- What the host names ---------------------------------------------------------------------------------------------

/// Why: the resolved path comes from the host, and it is the evidence the user reads before a click transfers a file.
/// A right-to-left override in a file name would reorder what they read (`invoice`, U+202E, `txt.exe` is drawn as
/// "invoiceexe.txt", an executable posing as text), so the display must show such characters rather than obey them.
/// Spec (old `grid-attach.spec.ts`, "a host's file name with format characters is shown with them visible"; R-KBW56:
/// "File disclosures ... make presentation-unsafe characters visible"): hovering a printed path the host resolves to
/// `/tmp/invoice` U+202E `txt.exe`, the name line is named "invoice<U+202E>txt.exe" and painted that way inside its own
/// direction isolate, and no painted line carries the raw override.
#[gpui::test]
fn a_hosts_file_name_with_format_characters_is_shown_with_them_visible(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(vec![row(0, "/tmp/a.txt", false)], None);
    let on = h.at_cell(2, 0);
    h.rest_on(on);
    let answer = h.check("/tmp/a.txt");
    h.answer(answer, ready("/tmp/invoice\u{202E}txt.exe", 10));
    let shown = "invoice<U+202E>txt.exe";
    assert_eq!(h.line("terminal-file-name").as_deref(), Some(shown));
    // The texts as painted, isolates and all: the session list's `painted` drops a sentence's isolates, which this
    // test needs to see.
    let painted: Vec<String> = test_support::frame(h.cx)
        .iter()
        .flat_map(|node| node.texts.iter().map(|text| text.text.to_string()))
        .collect();
    assert!(
        painted
            .iter()
            .any(|line| crate::host_text::tests::paints_isolated(line, shown)),
        "the name is painted escaped: {painted:?}"
    );
    assert!(
        painted.iter().all(|line| !line.contains('\u{202E}')),
        "the override itself is never painted: {painted:?}"
    );
}

// ---- Late answers and unrelated output -------------------------------------------------------------------------------

impl Files<'_> {
    /// Attach and replay a complete screen with `rows` (see [`row`]) and history lines `history` above it, numbered
    /// from 0, so the screen's first line is `history.len()`. The cap keeps them all.
    fn show_with_history(&mut self, history: &[&str], rows: Vec<serde_json::Value>) {
        let asked = self.fake().attach();
        assert_eq!(
            (asked.cols, asked.rows),
            FITTED,
            "the premise: the terminal attached at the fitted size"
        );
        let (cols, height) = FITTED;
        let replay = [
            serde_json::json!({"t":"hello","cols":cols,"rows":height,"history_cap":100}),
            serde_json::json!({"t":"state","mouse":"off","focus":false,"alt_screen":false,
                "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}),
            serde_json::json!({"t":"rows","rows":rows,"links":[]}),
            frame(1, cols, height),
            history_message(history),
        ];
        for message in replay {
            self.fake().output(serde_json::from_value(message).unwrap());
        }
        self.fake().replay_complete();
        settle(self.cx);
        redraw(self.cx);
    }

    /// The link the current hover checks (or checked), as the grid model found it when the hover started.
    fn hovered_file_link(&mut self) -> Option<TerminalLink> {
        let owner = self.owner.clone();
        self.cx.update(|_, cx| {
            let files = owner.read(cx).files().read(cx);
            files
                .hover
                .as_ref()
                .and_then(|hover| hover.link.grid().cloned())
        })
    }
}

/// A `history` message appending `lines` from line 0, as the first one after a `hello` or a `history_reset` may.
fn history_message(lines: &[&str]) -> serde_json::Value {
    let rows: Vec<_> = lines
        .iter()
        .map(|text| serde_json::json!({"w":false,"r":[[0,text.len(),text,[0,-1,-1]]]}))
        .collect();
    serde_json::json!({"t":"history","first":0,"rows":rows,"cols":FITTED.0})
}

/// Why: a check waits on the host, and a program writing meanwhile (an agent at work, a prompt's clock) must not void
/// it, or no file link would ever show while the terminal is busy; but an answer must never stand for a line whose
/// path changed while it was asked. Spec (old `grid-terminal.spec.ts`, "a late link answer still hovers after output
/// that did not touch its line"): resting on a printed path, with its check unanswered, a frame that only moves the
/// cursor and then a rewrite of another row start no check and keep the pending one; its answer then shows and a
/// click is admitted. The control: with a fresh check pending, a rewrite of the path's own row with another path drops
/// that check and starts one for the new path, which the display shows as checking. (The old control rewrote the line
/// with its old text, which the old grid treated as a new line; R-HDDB6 makes the same text at the
/// same position the same hover, which the rewrite tests above pin, so the control here changes the path.)
#[gpui::test]
fn a_pending_check_survives_output_that_does_not_touch_its_line(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show(
        vec![row(6, "notes.txt", false), row(8, "idle", false)],
        None,
    );
    let (on, away) = (h.at_cell(2, 6), h.at_cell(40, 11));
    h.rest_on(on);
    let pending = h.check("notes.txt");

    let cursor_only = serde_json::json!({"t":"frame","rev":2,"cols":FITTED.0,"rows":FITTED.1,
        "cursor":{"x":3,"y":2,"visible":true,"shape":"block","blink":false}});
    h.fake()
        .output(serde_json::from_value(cursor_only).unwrap());
    settle(h.cx);
    redraw(h.cx);
    h.rewrite(vec![row(8, "busy...", false)], None, 3);
    assert!(h.checks().is_empty(), "output elsewhere starts no check");
    assert!(!pending.abandoned(), "and keeps the one in flight");
    h.answer(pending, ready("/work/notes.txt", 10));
    assert_eq!(h.line("terminal-file-status").as_deref(), Some("10 B"));
    h.click(on);
    assert_eq!(h.admitted(), ["/work/notes.txt"]);

    h.rest_on(away);
    h.rest_on(on);
    let pending = h.check("notes.txt");
    h.rewrite(vec![row(6, "plans.txt", false)], None, 4);
    assert!(pending.abandoned(), "a changed path drops its check");
    let _fresh = h.check("plans.txt");
    h.assert_silent_hover();
}

/// Why: a check vouches for the line it was asked about, and scrolling while it is pending puts another line under the
/// still pointer; using the answer then would show one file's details beside the text of another, which is exactly
/// what the display exists to rule out. Spec (old `grid-terminal.spec.ts`, "a late link answer is not used for a line
/// the view scrolled away from the pointer"): over a screen with history above it, resting on the printed path
/// `/work/asked.txt` on the second row and scrolling one line back while its check is pending drops that check and
/// checks `/work/above.txt`, now under the pointer; the dropped check's late answer changes nothing, and the display
/// stays silent while the new path checks, then shows its answer.
#[gpui::test]
fn a_pending_check_is_not_used_for_a_line_scrolled_away(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.show_with_history(
        &["h0", "h1", "h2"],
        vec![
            row(0, "/work/above.txt", false),
            row(1, "/work/asked.txt", false),
        ],
    );
    let on = h.at_cell(3, 1);
    h.rest_on(on);
    let asked = h.check("/work/asked.txt");

    h.scroll_view(-1);
    assert!(!h.following(), "the premise: the view scrolled back");
    assert!(
        asked.abandoned(),
        "the scrolled-away line's check was dropped"
    );
    let above = h.check("/work/above.txt");
    asked.answer(Ok(ready("/work/asked.txt", 99)));
    settle(h.cx);
    redraw(h.cx);
    h.assert_silent_hover();
    h.answer(above, ready("/work/above.txt", 5));
    assert_eq!(h.line("terminal-file-status").as_deref(), Some("5 B"));
}

/// Why: a history reset can rebuild the history with the same text at the same line numbers (a reflow that changed
/// nothing on those lines), so neither text nor numbers tell the old line from its replacement; a check asked about
/// the old line must still not stand for the new one, while a fresh hover over the replacement must work. Spec (old
/// `grid-terminal.spec.ts`, "a late history link answer is refused after a same-number same-text reset"): scrolled to
/// the top, resting on the printed path in history line 0, with its check pending, a `history_reset` and the same
/// three lines from line 0 return the view to the live screen and drop the check; scrolling back to the top finds a
/// link equal in text, cells and file to the first and checks it afresh; the dropped check's late answer changes
/// nothing, and the fresh one's shows.
///
/// NOTE: This departs from the old case, where the view stayed at the top through the reset with the check still
/// pending, and the old grid refused the late answer by comparing the stored line itself. Here a file hover is the
/// same hover whenever its link is equal (`FileLinks::follow` compares `hover.link == link`), and the replacement's
/// link is equal, so the only thing that drops the old check is the view letting go of its place in history on the
/// reset. No rule asks for that; it is this app's viewport rule (line numbers no longer name the lines they named). A
/// change that keeps the view's place through a reset must give the hover a line identity that a reset changes, not
/// delete the `following` assertion below.
#[gpui::test]
fn a_pending_history_check_is_not_used_after_a_same_number_same_text_reset(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let history = ["/work/history.txt", "second line", "third line"];
    h.show_with_history(&history, vec![row(0, "screen 0", false)]);
    h.scroll_view(-100);
    assert!(!h.following(), "the premise: the view shows history");
    let on = h.at_cell(3, 0);
    h.rest_on(on);
    let old = h.check("/work/history.txt");
    let asked = h.hovered_file_link();

    let reset = serde_json::json!({"t":"history_reset"});
    h.fake().output(serde_json::from_value(reset).unwrap());
    h.fake()
        .output(serde_json::from_value(history_message(&history)).unwrap());
    settle(h.cx);
    redraw(h.cx);
    assert!(
        h.following(),
        "the reset returned the view to the screen, which is what drops the old check: the replacement's link is \
         equal to the asked one, so a view that kept its place would keep the check (see the NOTE above)"
    );
    assert!(old.abandoned(), "and dropped the check of the old line");

    h.scroll_view(-100);
    let fresh = h.check("/work/history.txt");
    assert_eq!(
        h.hovered_file_link(),
        asked,
        "the premise: the replacement is the same link by text, cells and file"
    );
    old.answer(Ok(ready("/work/history.txt", 99)));
    settle(h.cx);
    redraw(h.cx);
    h.assert_silent_hover();
    h.answer(fresh, ready("/work/history.txt", 7));
    assert_eq!(h.line("terminal-file-status").as_deref(), Some("7 B"));
}

/// Why: a printed path's link reads the rows around it (two above and two below, to rule out a chain of program cuts),
/// so output there is neighbor evidence, but output past a blank row cannot change the path or its cells, and treating
/// it as a change would restart the host check (and withdraw the click) every time a status line below redraws. Spec
/// (old `grid-attach.spec.ts`, "a container file hover survives unrelated neighboring output", both its variants):
/// with a printed path (on row 0, or `cut` across rows 0 and 1 as a program broke it), a blank row after it and
/// "status" on the next row, which lies in the link's evidence, a checked hover on the path's first row stays checked
/// when that status row is rewritten as "update": no check starts, the display keeps its answer, the pointing hand
/// stays, and a click saves the whole path's file.
fn hover_survives_output_past_a_blank_row(cx: &mut TestAppContext, cut: bool) {
    let mut h = harness(cx);
    let (rows, on, path, status_row) = if cut {
        // The head ends four columns short of the edge of the fitted width, as in the cut-path test above.
        let head = format!("{}/work/broken-", " ".repeat(usize::from(FITTED.0) - 17));
        let rows = vec![
            row(0, &head, false),
            row(1, "  file.txt", false),
            row(3, "status", false),
        ];
        (rows, (66, 0), "/work/broken-file.txt", 3)
    } else {
        let rows = vec![row(0, "/work/real.txt", false), row(2, "status", false)];
        (rows, (3, 0), "/work/real.txt", 2)
    };
    h.show(rows, None);
    let on = h.at_cell(on.0, on.1);
    h.checked(on, path, 29);
    let link = h.hovered_file_link().expect("the premise: a hover");
    let first = link.ranges[0].start.line;
    assert!(
        link.evidence.contains(&(first + status_row)),
        "the premise: the status row is part of the link's evidence: {:?}",
        link.evidence
    );

    h.rewrite(vec![row(status_row, "update", false)], None, 2);
    assert!(
        h.checks().is_empty(),
        "the rewrite past the blank row starts no check"
    );
    assert_eq!(h.line("terminal-file-status").as_deref(), Some("29 B"));
    assert!(h.pointer(), "the hand stays");
    h.click(on);
    assert_eq!(h.last_save(), (path.to_owned(), false));
}

/// [`hover_survives_output_past_a_blank_row`] for a path on one row (old `grid-attach.spec.ts`, "a container file hover
/// survives unrelated neighboring output (single row)").
#[gpui::test]
fn a_single_row_paths_hover_survives_output_past_a_blank_row(cx: &mut TestAppContext) {
    hover_survives_output_past_a_blank_row(cx, false);
}

/// [`hover_survives_output_past_a_blank_row`] for a path a program cut across two rows (old `grid-attach.spec.ts`, "a
/// container file hover survives unrelated neighboring output (cut)").
#[gpui::test]
fn a_cut_paths_hover_survives_output_past_a_blank_row(cx: &mut TestAppContext) {
    hover_survives_output_past_a_blank_row(cx, true);
}

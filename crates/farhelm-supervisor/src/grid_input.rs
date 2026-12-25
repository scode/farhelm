//! Viewer input for terminals in terminal hosts: the bytes a program reads
//! for each grid input message.
//!
//! A terminal in a terminal host gets its input as the grid client's reports
//! of what the user did ([`GridInput`]: `key`, `text`, `paste`, `mouse`,
//! `focus`), and the program's modes live in the supervisor's emulator, so
//! this module turns each message into bytes from those modes. It is pure: no I/O, no clock, and
//! the only state is the paste in progress, so the grid sender that receives
//! messages and writes `Input` frames to the host owns everything else.
//!
//! The bytes are Farhelm's input contract. They are the xterm terminal
//! family's encodings, which agents and shells depend on (R-869QJ and
//! R-Y35VV promise Shift+Enter's and Escape's behavior), and they are byte for byte what
//! Farhelm's terminals sent before this encoder existed, when the browser's
//! xterm.js encoded input, so programs read the keys and clicks they always
//! have. There are two exceptions: pastes lose more control characters than
//! they did then, and Ctrl+/ sends 0x1f, where it sent nothing. The key and
//! mouse encodings are ported from xterm.js 6.0.0 (each ported function says
//! what it came from), and the checked-in key and mouse tables pin them:
//!
//! - **Keys** ([`encode_key`]): for a keydown with a sequence of its own,
//!   that sequence in the legacy xterm encoding only (the kitty keyboard
//!   protocol stays off), with Option on a Mac not acting as Meta, plus
//!   Shift+Enter as ESC CR in one write. Farhelm's key table
//!   (`tests/fixtures/grid-keys.jsonl`, edited by hand since the old web
//!   GUI's generator went with it, and first computed from the xterm.js code
//!   Farhelm's terminals used before the grid) holds this encoder and the
//!   GUI's keyboard rules (`crates/gui/farhelm-input-mapping`) to the same bytes for every key code, modifier set,
//!   platform and cursor-key mode. The application keypad mode (DECKPAM) is
//!   ignored: the keypad's keys send their digits, as they always have in
//!   Farhelm's terminals.
//!
//!   Which keydowns are sent at all is the grid client's decision, not this
//!   module's: its filters (a third-level shift, Option on a Mac or Ctrl+Alt
//!   and AltGraph on Windows, leaving the key to text input or sending
//!   nothing for F1 to F12 and the iOS arrows; capitals A to Z left to text
//!   input; the keydown after a dead key) send only the keydowns that survive
//!   them as `key` messages (`GridInput::Key`'s docs list them). The key
//!   table pins the encoding, not those filters; the client's own tables pin
//!   them.
//! - **Text** is written as is, as UTF-8.
//! - **Paste**: Farhelm's own paste sanitizing (dropping every ASCII control
//!   character but tab and line endings, so the text can neither end a
//!   bracketed paste nor interrupt the shell reading it, R-DMFXM), then
//!   every CRLF and LF as CR, then bracketed paste markers when the program
//!   set mode 2004, over the whole paste from its first part to the one
//!   marked `last`.
//! - **Mouse**: the reporting modes the emulator tracks (1000, 1002, 1003)
//!   in the default encoding (with its byte limit) and SGR 1006, by
//!   Farhelm's mouse table (`tests/fixtures/grid-mouse.jsonl`). On the
//!   alternate screen with mouse reporting off, a wheel step becomes an up
//!   or down arrow key, so a full-screen program without mouse support still
//!   scrolls. The modes come from the emulator, which departs from the
//!   ported encoding in two places. X10 mode 9 is not tracked, so a program
//!   that sets only it gets no reports. UTF-8 coordinates (1005), which the
//!   ported code ignored (sending the default encoding, which a 1005 program
//!   misreads past column 94), are encoded as the program asked, unless SGR
//!   (1006) is set too: then SGR wins, whichever the program set first, as
//!   it did in Farhelm's terminals before this encoder (the emulator keeps
//!   the two modes apart and reports SGR when both are set). De-duplicating
//!   motion is the client's job (`GridInput::Mouse`'s docs).
//! - **Focus**: `CSI I` and `CSI O`, only while the program set mode 1004.
//!
//! Every message's bytes fit one host `Input` frame (at most
//! [`MAX_INPUT`]); [`input_frames`] cuts anything longer and never cuts
//! inside one that fits, so a key's bytes (Shift+Enter's ESC CR among them)
//! always reach the host as one `Input`, which the host offers to the pty in
//! one write since it is at most `ATOMIC_INPUT` bytes (terminal host
//! crates/terminal-host/SPEC.md, "Input").

use farhelm_proto::grid::{GridInput, MouseEventKind, modifiers};
use farhelm_terminal_emulator::{Modes, MouseEncoding, MouseReporting, Size};
use terminal_host::protocol::MAX_INPUT;

/// The license notices for the xterm.js code this module ports, verbatim, as they must travel with every binary that
/// compiles it.
///
/// MIT requires the copyright and permission notice to be included with copies of the code, and this module is
/// compiled into every `farhelm` binary. The notice used to ship inside the web bundle that binary embedded; with that
/// bundle gone, embedding the file here is what keeps it in the binary, and `farhelm licenses` prints it.
pub const PORTED_CODE_NOTICES: &str = include_str!("../grid-ported-code-LICENSES.txt");

/// Opens a bracketed paste (mode 2004).
pub const PASTE_START: &[u8] = b"\x1b[200~";
/// Closes a bracketed paste.
pub const PASTE_END: &[u8] = b"\x1b[201~";

// ---- The encoder --------------------------------------------------------

/// The platform the viewer's keyboard is on, which changes a few keys'
/// bytes: Option is a key of its own on a Mac (where it types characters)
/// and Alt acts as Meta (ESC plus the key) everywhere else.
///
/// The keys that differ are mostly ones a Mac client never sends as `key`
/// messages, but not all: Ctrl+Option with `_` or `@` sends US or NUL on a
/// Mac and ESC plus the key elsewhere, for example. Each `key` message says
/// which (its `mac` field), so [`InputEncoder`] reads it from the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyPlatform {
    /// A Mac: `navigator.platform` is one of the Mac values the grid client's
    /// `platformOf` lists.
    Mac,
    /// Anything else.
    Other,
}

/// A grid input message that breaks a rule spanning messages: a protocol
/// violation, on which the caller ends the attachment as on a malformed
/// message. The encoder leaves the paste open, for a caller that wrote its
/// parts as they came and must close it ([`InputEncoder::finish`]).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InputError {
    /// The parts of one paste must arrive with no other input between them
    /// (grid format, "Client to supervisor"); anything else would type into
    /// the middle of the pasted text, inside its bracketed-paste markers.
    #[error("a {0} message arrived in the middle of a paste")]
    PasteInterrupted(&'static str),
}

/// Turns one attachment's grid input messages into the bytes to write to its
/// terminal. One per attachment: the only state is the paste in progress,
/// which belongs to the attachment its parts arrive on.
#[derive(Debug, Default)]
pub struct InputEncoder {
    paste: Option<PasteInProgress>,
}

/// A paste whose first part has been encoded and whose `last` part has not.
#[derive(Debug)]
struct PasteInProgress {
    /// Whether the paste opened with [`PASTE_START`] and so must close with
    /// [`PASTE_END`]. Decided by the program's mode when the paste began and
    /// kept for the whole paste, so the markers always pair up even if the
    /// program changes the mode while the parts arrive.
    bracketed: bool,
    /// The text filter's state between parts.
    text: PasteText,
}

impl InputEncoder {
    /// An encoder for one attachment, with no paste in progress.
    pub fn new() -> InputEncoder {
        InputEncoder::default()
    }

    /// The bytes to write for one message, from the program's current
    /// `modes` and the terminal's current `size`; empty when the program
    /// gets nothing for it (a mouse event its mode does not report, focus
    /// without mode 1004, a key with no sequence).
    ///
    /// For a message that passed [`GridInput::validate`], the bytes fit one
    /// `Input` frame. `size` matters only for mouse events: one past the
    /// current screen (the screen shrank after the client sent it) is
    /// dropped.
    pub fn encode(
        &mut self,
        input: &GridInput,
        modes: &Modes,
        size: Size,
    ) -> Result<Vec<u8>, InputError> {
        if let Some(kind) = interrupting_kind(input)
            && self.paste.is_some()
        {
            return Err(InputError::PasteInterrupted(kind));
        }
        Ok(match input {
            GridInput::Key {
                key,
                code,
                kc,
                mods,
                mac,
            } => encode_key(
                key,
                code,
                *kc,
                *mods,
                modes.application_cursor,
                if *mac {
                    KeyPlatform::Mac
                } else {
                    KeyPlatform::Other
                },
            ),
            GridInput::Text { data } => data.as_bytes().to_vec(),
            GridInput::Paste { data, last } => self.encode_paste(data, *last, modes),
            GridInput::Mouse {
                kind,
                button,
                x,
                y,
                mods,
            } => encode_mouse(*kind, *button, *x, *y, *mods, modes, size),
            GridInput::Focus { focused } => encode_focus(*focused, modes),
        })
    }

    /// Whether a paste has begun and its `last` part has not arrived.
    ///
    /// While it is true, nothing else may be written to the program: in a
    /// bracketed paste the program would read it as pasted text (a query
    /// answer would go unanswered and land in the paste, a prompt would be
    /// pasted rather than sent), and in any paste it would land between the
    /// pasted characters. The encoder refuses viewer input meanwhile
    /// ([`InputError::PasteInterrupted`]), but it cannot see the
    /// supervisor's own writes to the terminal (emulator query answers,
    /// prompt sends). The grid sender keeps those out by writing nothing of
    /// a paste until its last part has arrived, and then the whole paste at
    /// once (`service::grid_stream`, "Input").
    pub fn paste_open(&self) -> bool {
        self.paste.is_some()
    }

    /// The bytes to write when the attachment ends, for a caller that wrote
    /// a paste's parts as they came (the grid sender does not: it drops a
    /// paste cut short whole): [`PASTE_END`] if it ended in the middle of a
    /// bracketed paste, so the program is not left reading everything after
    /// as pasted text; otherwise nothing. Forgets the paste either way,
    /// including a held start of a marker, which an abandoned paste has no
    /// use for.
    pub fn finish(&mut self) -> Option<&'static [u8]> {
        match self.paste.take() {
            Some(PasteInProgress {
                bracketed: true, ..
            }) => Some(PASTE_END),
            _ => None,
        }
    }

    /// One part of a paste: the opening marker with its first part, the
    /// closing one with its last, the text sanitized and its line endings
    /// converted in between.
    fn encode_paste(&mut self, data: &str, last: bool, modes: &Modes) -> Vec<u8> {
        let mut out = Vec::with_capacity(data.len() + PASTE_START.len() + PASTE_END.len());
        let mut paste = match self.paste.take() {
            Some(paste) => paste,
            // An empty paste writes nothing, not a pair of markers around
            // nothing.
            None if data.is_empty() && last => return out,
            None => {
                let bracketed = modes.bracketed_paste;
                if bracketed {
                    out.extend_from_slice(PASTE_START);
                }
                PasteInProgress {
                    bracketed,
                    text: PasteText::default(),
                }
            }
        };
        paste.text.push(data.as_bytes(), &mut out);
        if !last {
            self.paste = Some(paste);
            return out;
        }
        paste.text.end(&mut out);
        if paste.bracketed {
            out.extend_from_slice(PASTE_END);
        }
        out
    }
}

/// The message kind a paste in progress refuses, or `None` for a paste part.
fn interrupting_kind(input: &GridInput) -> Option<&'static str> {
    match input {
        GridInput::Key { .. } => Some("key"),
        GridInput::Text { .. } => Some("text"),
        GridInput::Paste { .. } => None,
        GridInput::Mouse { .. } => Some("mouse"),
        GridInput::Focus { .. } => Some("focus"),
    }
}

/// Cut bytes into `Input` frames of at most [`MAX_INPUT`] bytes. Bytes that
/// fit one frame stay one frame, so a small input such as Shift+Enter's ESC
/// CR is never split; nothing comes out for no bytes, since an `Input`
/// carries at least one.
pub fn input_frames(bytes: &[u8]) -> std::slice::Chunks<'_, u8> {
    bytes.chunks(MAX_INPUT)
}

// ---- Keys -----------------------------------------------------------------

const ESC: &str = "\x1b";

/// The bytes a keydown with a sequence sends: the key table's row for it
/// (`key_sequence`'s answer with Option not acting as Meta), and ESC before
/// the CR of a Shift+Enter (R-869QJ). Empty where
/// the key has no sequence.
///
/// Whether the sequence is sent at all is not decided here: the grid client
/// drops or leaves to text input some keydowns that have one (a third-level
/// shift, a lone capital, the keydown after a dead key) before it sends a
/// `key` message (module docs, "Keys").
///
/// `key`, `code` and `kc` are DOM-shaped `key`, `code` and `keyCode` values
/// (the desktop app's input mapping, `crates/gui/farhelm-input-mapping`,
/// derives them from native keys); `mods`
/// is the grid format's [`modifiers`] bit set, which is the xterm encoding's
/// modifier number less one. Where the ported original measures `key` in UTF-16
/// code units or slices `code`, so does this, and a lone surrogate it would
/// produce becomes U+FFFD as the old browser client's `TextEncoder` made it.
///
/// Shift+Enter is recognized by `key` and exactly the Shift modifier.
/// AltGraph and composition never reach the supervisor (the grid client
/// sends no composing keys, and `mods` has no AltGraph bit), so this
/// assumes neither.
pub fn encode_key(
    key: &str,
    code: &str,
    kc: u32,
    mods: u8,
    application_cursor: bool,
    platform: KeyPlatform,
) -> Vec<u8> {
    let Some(mut sent) = key_sequence(key, code, kc, mods, application_cursor, platform) else {
        return Vec::new();
    };
    if key == "Enter" && mods == modifiers::SHIFT && sent.starts_with('\r') {
        sent.insert_str(0, ESC);
    }
    sent.into_bytes()
}

/// The keyboard rules, case for case: the sequence for a keydown, or `None`
/// where it sends nothing (including Shift+PageUp/PageDown, which scroll
/// locally, and Cmd+A on a Mac, which selects locally). Kept in the ported
/// original's shape rather than simplified, since its value is giving
/// exactly xterm.js's bytes, apart from Ctrl+/; the key table holds it to
/// them.
///
/// Ported from xterm.js 6.0.0's `evaluateKeyboardEvent`
/// (src/common/input/Keyboard.ts), MIT; THIRD_PARTY_NOTICES.md, "Code ported
/// from xterm.js".
fn key_sequence(
    key: &str,
    code: &str,
    kc: u32,
    mods: u8,
    application_cursor: bool,
    platform: KeyPlatform,
) -> Option<String> {
    let shift = mods & modifiers::SHIFT != 0;
    let alt = mods & modifiers::ALT != 0;
    let ctrl = mods & modifiers::CTRL != 0;
    let meta = mods & modifiers::META != 0;
    // xterm's modifier parameter: 1 plus the modifier bits.
    let param = u32::from(mods & modifiers::ALL) + 1;
    let modified = param > 1;
    // Cursor keys, Home and End: a modified form, else SS3 under
    // application cursor keys, else CSI.
    let cursor = |letter: char| -> String {
        if modified {
            format!("{ESC}[1;{param}{letter}")
        } else if application_cursor {
            format!("{ESC}O{letter}")
        } else {
            format!("{ESC}[{letter}")
        }
    };
    // The iOS arrow names, which ignore modifiers.
    let ios_arrow = |letter: char| -> String {
        if application_cursor {
            format!("{ESC}O{letter}")
        } else {
            format!("{ESC}[{letter}")
        }
    };
    let sent = match kc {
        0 => match key {
            "UIKeyInputUpArrow" => ios_arrow('A'),
            "UIKeyInputLeftArrow" => ios_arrow('D'),
            "UIKeyInputRightArrow" => ios_arrow('C'),
            "UIKeyInputDownArrow" => ios_arrow('B'),
            _ => return None,
        },
        // Backspace.
        8 => {
            let erase = if ctrl { "\x08" } else { "\x7f" };
            if alt {
                format!("{ESC}{erase}")
            } else {
                erase.to_owned()
            }
        }
        // Tab.
        9 => {
            if shift {
                format!("{ESC}[Z")
            } else {
                "\t".to_owned()
            }
        }
        // Enter.
        13 => {
            if alt {
                format!("{ESC}\r")
            } else {
                "\r".to_owned()
            }
        }
        // Escape.
        27 => {
            if alt {
                format!("{ESC}{ESC}")
            } else {
                ESC.to_owned()
            }
        }
        // The arrows, which are left to the client under Meta.
        37..=40 if meta => return None,
        37 => cursor('D'),
        39 => cursor('C'),
        38 => cursor('A'),
        40 => cursor('B'),
        // Insert.
        45 => {
            if shift || ctrl {
                return None;
            }
            format!("{ESC}[2~")
        }
        // Delete.
        46 => {
            if modified {
                format!("{ESC}[3;{param}~")
            } else {
                format!("{ESC}[3~")
            }
        }
        36 => cursor('H'),
        35 => cursor('F'),
        // Page Up and Page Down: Shift scrolls the local view.
        33 | 34 => {
            let number = if kc == 33 { 5 } else { 6 };
            if shift {
                return None;
            } else if ctrl {
                format!("{ESC}[{number};{param}~")
            } else {
                format!("{ESC}[{number}~")
            }
        }
        // F1 to F4.
        112..=115 => {
            let letter = ['P', 'Q', 'R', 'S'][(kc - 112) as usize];
            if modified {
                format!("{ESC}[1;{param}{letter}")
            } else {
                format!("{ESC}O{letter}")
            }
        }
        // F5 to F12.
        116..=123 => {
            let number = [15, 17, 18, 19, 20, 21, 23, 24][(kc - 116) as usize];
            if modified {
                format!("{ESC}[{number};{param}~")
            } else {
                format!("{ESC}[{number}~")
            }
        }
        _ => return other_key(key, code, kc, shift, alt, ctrl, meta, platform),
    };
    Some(sent)
}

/// `evaluateKeyboardEvent`'s default case: every key code the switch does
/// not name.
///
/// Ported from the default case of xterm.js 6.0.0's `evaluateKeyboardEvent`
/// (Ctrl+/ is added), MIT; THIRD_PARTY_NOTICES.md, "Code ported from xterm.js".
#[allow(clippy::too_many_arguments)]
fn other_key(
    key: &str,
    code: &str,
    kc: u32,
    shift: bool,
    alt: bool,
    ctrl: bool,
    meta: bool,
    platform: KeyPlatform,
) -> Option<String> {
    let is_mac = platform == KeyPlatform::Mac;
    if ctrl && !shift && !alt && !meta {
        // Ctrl alone: the C0 control characters.
        let control = match kc {
            65..=90 => kc - 64,
            32 => 0,
            51..=55 => kc - 51 + 27,
            56 => 0x7f,
            // Ctrl+/ is Farhelm's addition: xterm.js sends nothing for it, terminals commonly send 0x1f, and what works
            // over plain SSH has to work here (R-CAP7W).
            191 => 0x1f,
            219 => 0x1b,
            220 => 0x1c,
            221 => 0x1d,
            _ => return None,
        };
        return char::from_u32(control).map(String::from);
    }
    // `(isMac && !macOptionIsMeta) || !alt || meta`, with `macOptionIsMeta`
    // off: unless this is Alt (and not Meta) off a Mac, Alt is not Meta.
    if is_mac || !alt || meta {
        if is_mac && !alt && !ctrl && !shift && meta {
            // Cmd alone on a Mac: Cmd+A selects locally, the rest are the
            // client's.
            return None;
        }
        if !key.is_empty() && !ctrl && !alt && !meta && kc >= 48 && utf16_len(key) == 1 {
            // A key that types exactly one character (one UTF-16 unit).
            return Some(key.to_owned());
        }
        if !key.is_empty() && ctrl {
            return match key {
                "_" => Some("\x1f".to_owned()),
                "@" => Some("\0".to_owned()),
                _ => None,
            };
        }
        return None;
    }
    // Alt as Meta: ESC and the key's character on a US layout.
    if let Some((plain, shifted)) = alt_key_mapping(kc) {
        return Some(format!("{ESC}{}", if shift { shifted } else { plain }));
    }
    if (65..=90).contains(&kc) {
        let unit = if ctrl { kc - 64 } else { kc + 32 };
        let mut character = char::from_u32(unit)?;
        if shift {
            character = character.to_ascii_uppercase();
        }
        return Some(format!("{ESC}{character}"));
    }
    if kc == 32 {
        return Some(format!("{ESC}{}", if ctrl { "\0" } else { " " }));
    }
    if key == "Dead" && code.starts_with("Key") {
        // The dead key's letter, from `code.slice(3, 4)`: one UTF-16 unit.
        let unit: Vec<u16> = code.encode_utf16().skip(3).take(1).collect();
        let letter = String::from_utf16_lossy(&unit);
        let letter = if shift { letter } else { letter.to_lowercase() };
        return Some(format!("{ESC}{letter}"));
    }
    None
}

/// The unshifted and shifted character of each US-layout key that Alt (as Meta)
/// sends after ESC.
///
/// Ported from xterm.js 6.0.0's src/common/input/Keyboard.ts, MIT;
/// THIRD_PARTY_NOTICES.md, "Code ported from xterm.js".
fn alt_key_mapping(kc: u32) -> Option<(&'static str, &'static str)> {
    Some(match kc {
        48 => ("0", ")"),
        49 => ("1", "!"),
        50 => ("2", "@"),
        51 => ("3", "#"),
        52 => ("4", "$"),
        53 => ("5", "%"),
        54 => ("6", "^"),
        55 => ("7", "&"),
        56 => ("8", "*"),
        57 => ("9", "("),
        186 => (";", ":"),
        187 => ("=", "+"),
        188 => (",", "<"),
        189 => ("-", "_"),
        190 => (".", ">"),
        191 => ("/", "?"),
        192 => ("`", "~"),
        219 => ("[", "{"),
        220 => ("\\", "|"),
        221 => ("]", "}"),
        222 => ("'", "\""),
        _ => return None,
    })
}

/// A string's JavaScript `length`: its UTF-16 code units.
fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

// ---- Paste ----------------------------------------------------------------

/// The pasted text between the markers, made from the parts as they arrive:
/// Farhelm's sanitizing and then the line-ending conversion, carried
/// across parts so that a paste comes out the same however it was split.
///
/// - Sanitizing is `paste-sanitizer.js`'s `sanitizePastedText`,
///   `text.replace(/\x1b\[201~|\x1b/g, "")`: every end-of-paste marker goes
///   whole and every other ESC alone, so pasted text can never close the
///   bracketed paste around it and have the rest run as typed commands.
///   The old browser client applied it before handing a paste to the
///   terminal; the desktop app sends the text as it is and leaves the
///   sanitizing to this encoder. The supervisor writes the markers, so the
///   guarantee that pasted text stays inside them belongs here.
/// - Every other ASCII control character except tab, CR and LF goes too,
///   DEL included (R-DMFXM), since the terminal driver can act on one before
///   the program sees it. A hidden Ctrl+C is the case that matters: the
///   driver discards the unread start of the paste and interrupts the shell,
///   which can then read the rest as typed commands even though both markers
///   were sent. This applies without bracketed paste too. Bytes of 0x80 and
///   up always pass: they only occur inside multi-byte UTF-8 characters (the
///   C1 controls among them, which the driver does not act on).
/// - Conversion is `text.replace(/\r?\n/g, "\r")`, as in xterm.js: every
///   CRLF and every lone LF becomes one CR, so a pasted line ends the way a
///   typed Enter does.
///
/// The grid client never splits a CRLF, and the format does not forbid
/// splitting a marker after its ESC; carrying both across parts is simpler
/// than refusing either split.
///
/// Ported from xterm.js 6.0.0's `prepareTextForTerminal`
/// (src/browser/Clipboard.ts), for the line-ending conversion, MIT;
/// THIRD_PARTY_NOTICES.md, "Code ported from xterm.js".
#[derive(Debug, Default)]
struct PasteText {
    /// The start of a possible end-of-paste marker at the end of what has
    /// arrived (ESC and up to four bytes of `[201~`), held until the next
    /// bytes say whether it is one. Never empty except as "nothing held".
    held: Vec<u8>,
    /// The last byte passed on was a CR from the text, so an LF next belongs
    /// to it and is dropped. A dropped control character leaves this alone,
    /// so one hidden inside a CRLF does not turn it into two line endings.
    after_cr: bool,
}

impl PasteText {
    /// Filter one part's bytes into `out`.
    fn push(&mut self, data: &[u8], out: &mut Vec<u8>) {
        for &byte in data {
            self.byte(byte, out);
        }
    }

    /// The paste's last part has arrived: a held prefix was not a marker, so
    /// its ESC goes as a lone ESC would and the rest is ordinary text.
    fn end(&mut self, out: &mut Vec<u8>) {
        let held = std::mem::take(&mut self.held);
        for &byte in held.iter().skip(1) {
            self.emit(byte, out);
        }
    }

    fn byte(&mut self, byte: u8, out: &mut Vec<u8>) {
        if self.held.is_empty() {
            if byte == 0x1b {
                self.held.push(byte);
            } else {
                self.emit(byte, out);
            }
            return;
        }
        self.held.push(byte);
        if self.held == PASTE_END {
            self.held.clear();
        } else if !PASTE_END.starts_with(&self.held) {
            // Not a marker after all: the regex would have dropped the ESC
            // alone, so what followed it is read again from the start (it
            // may hold the next ESC).
            let rest = std::mem::take(&mut self.held);
            for &byte in &rest[1..] {
                self.byte(byte, out);
            }
        }
    }

    /// Pass one byte on, converting line endings and dropping the control
    /// characters a paste must not carry. Every byte a paste passes on comes
    /// through here (ESC is already gone by then), so this is the one place
    /// that decides what a program can receive from a paste.
    fn emit(&mut self, byte: u8, out: &mut Vec<u8>) {
        match byte {
            b'\n' if self.after_cr => {}
            b'\n' => out.push(b'\r'),
            b'\t' | b'\r' => out.push(byte),
            control if control.is_ascii_control() => return,
            other => out.push(other),
        }
        self.after_cr = byte == b'\r';
    }
}

// ---- Mouse ----------------------------------------------------------------

/// Button numbers, as the ported original numbers them (`CoreMouseButton`).
const BUTTON_NONE: u8 = 3;
const BUTTON_WHEEL: u8 = 4;

/// Actions (the ported original's `CoreMouseAction`); wheel steps reuse up and
/// down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Up,
    Down,
    Move,
}

/// The bytes for one mouse event, from the point where it has a cell, a button
/// and an action: the event must be on the screen, the program's reporting mode
/// must report it, and the encoding must be able to express it; otherwise
/// nothing.
///
/// A wheel step with mouse reporting off is the exception: on the alternate
/// screen it is an up or down arrow key, one per step, so a full-screen program
/// without mouse support still scrolls (honoring application cursor keys,
/// ignoring modifiers and the event's position, and regardless of mode 1007,
/// which xterm.js does not implement either); on the normal screen it is the
/// viewer's own scrolling and sends nothing.
///
/// Ported from xterm.js 6.0.0's `CoreMouseService.triggerMouseEvent` and its
/// encodings, and its wheel handling in `CoreBrowserTerminal`, MIT;
/// THIRD_PARTY_NOTICES.md, "Code ported from xterm.js".
fn encode_mouse(
    kind: MouseEventKind,
    button: i8,
    x: u16,
    y: u16,
    mods: u8,
    modes: &Modes,
    size: Size,
) -> Vec<u8> {
    if modes.mouse_reporting == MouseReporting::Off {
        if kind == MouseEventKind::Wheel && modes.alternate_screen {
            let letter = if button == 0 { 'A' } else { 'B' };
            let intro = if modes.application_cursor { 'O' } else { '[' };
            return format!("{ESC}{intro}{letter}").into_bytes();
        }
        return Vec::new();
    }
    if x >= size.columns || y >= size.lines {
        return Vec::new();
    }
    // Buttons outside the format's range never pass `GridInput::validate`;
    // treating them as no button keeps this total.
    let held = u8::try_from(button).ok().filter(|b| *b <= 2);
    let (button, action) = match kind {
        MouseEventKind::Down => (held.unwrap_or(BUTTON_NONE), Action::Down),
        MouseEventKind::Up => (held.unwrap_or(BUTTON_NONE), Action::Up),
        MouseEventKind::Move => (held.unwrap_or(BUTTON_NONE), Action::Move),
        // Wheel up is the "up" action, wheel down the "down" one.
        MouseEventKind::Wheel if button == 0 => (BUTTON_WHEEL, Action::Up),
        MouseEventKind::Wheel => (BUTTON_WHEEL, Action::Down),
    };
    // `triggerMouseEvent`: a press or release needs a button.
    if button == BUTTON_NONE && action != Action::Move {
        return Vec::new();
    }
    // The protocol's `restrict`: 1000 reports no motion, 1002 only motion
    // with a button held, 1003 everything.
    let reported = match modes.mouse_reporting {
        MouseReporting::Off => false,
        MouseReporting::Clicks => action != Action::Move,
        MouseReporting::Drag => action != Action::Move || button != BUTTON_NONE,
        MouseReporting::Motion => true,
    };
    if !reported {
        return Vec::new();
    }
    // Report coordinates are 1-based.
    let column = u32::from(x) + 1;
    let row = u32::from(y) + 1;
    match modes.mouse_encoding {
        MouseEncoding::Sgr => {
            let code = event_code(button, action, mods, true);
            let last = if action == Action::Up && button != BUTTON_WHEEL {
                'm'
            } else {
                'M'
            };
            format!("{ESC}[<{code};{column};{row}{last}").into_bytes()
        }
        MouseEncoding::Default => {
            let values = [
                event_code(button, action, mods, false) + 32,
                column + 32,
                row + 32,
            ];
            // One byte each: past 255 (a column or row past 223) the
            // encoding cannot say it, and nothing is sent (as in xterm.js).
            let mut out = b"\x1b[M".to_vec();
            for value in values {
                let Ok(byte) = u8::try_from(value) else {
                    return Vec::new();
                };
                out.push(byte);
            }
            out
        }
        MouseEncoding::Utf8 => {
            // The default encoding's values, each written as a UTF-8
            // character (xterm's mode 1005). The largest grid keeps every
            // value under 2048, so each takes one or two bytes.
            let values = [
                event_code(button, action, mods, false) + 32,
                column + 32,
                row + 32,
            ];
            let mut out = format!("{ESC}[M");
            for value in values {
                let Some(character) = char::from_u32(value) else {
                    return Vec::new();
                };
                out.push(character);
            }
            out.into_bytes()
        }
    }
}

/// The report's event code (`h` in the ported `CoreMouseService`): the button,
/// the modifiers (Shift 4, Alt 8, Ctrl 16; Meta is not reported), 32 for motion
/// and 64 for the wheel. A release is button 3 in the encodings that cannot say
/// which button was released; SGR keeps the button and marks the release with
/// its final `m` instead.
///
/// Ported from xterm.js 6.0.0's `CoreMouseService`, MIT;
/// THIRD_PARTY_NOTICES.md, "Code ported from xterm.js".
fn event_code(button: u8, action: Action, mods: u8, sgr: bool) -> u32 {
    let mut code = 0;
    if mods & modifiers::CTRL != 0 {
        code |= 16;
    }
    if mods & modifiers::SHIFT != 0 {
        code |= 4;
    }
    if mods & modifiers::ALT != 0 {
        code |= 8;
    }
    if button == BUTTON_WHEEL {
        code |= 64;
        if action == Action::Down {
            code |= 1;
        }
        return code;
    }
    code |= u32::from(button & 3);
    match action {
        Action::Move => code |= 32,
        Action::Up if !sgr => code |= 3,
        Action::Up | Action::Down => {}
    }
    code
}

// ---- Focus ----------------------------------------------------------------

/// `CSI I` when the terminal gains focus and `CSI O` when it loses it, only
/// while the program asked for them (mode 1004).
fn encode_focus(focused: bool, modes: &Modes) -> Vec<u8> {
    if !modes.focus_reporting {
        return Vec::new();
    }
    if focused {
        b"\x1b[I".to_vec()
    } else {
        b"\x1b[O".to_vec()
    }
}

#[cfg(test)]
mod tests;

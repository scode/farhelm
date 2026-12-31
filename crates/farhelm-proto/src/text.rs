//! Which characters are unsafe to show verbatim when text from another host
//! or an agent reaches a human, and the one way the GUI spells them.
//!
//! Session titles, host identities, conversation ids, and refusal messages all
//! arrive from peers Farhelm does not control, and they are printed in CLI
//! tables, written to audit and hook logs, and drawn in the desktop app. Every
//! one of those surfaces has the same failure: a character that changes what
//! the reader SEES without looking like anything. This module is the single
//! answer to "which characters", so a spoofing defense that one surface
//! tightens is tightened everywhere.
//!
//! There are two answers, because there are two questions (R-99X1Y):
//!
//! - Ordinary text that is SHOWN goes through [`shown_chars`] (or [`escaped`],
//!   built on it). It reads the whole string and spells out everything that
//!   draws as nothing, except the selector inside a real emoji (R-07RYQ).
//!   Identities the reader compares get the stricter [`escaped_identity`].
//! - A value that is REFUSED, stripped, or written to a log is judged one
//!   character at a time by [`is_presentation_unsafe`], a narrower set that
//!   leaves variation selectors alone.
//!
//! Code that shows text must not ask [`is_presentation_unsafe`]: it would let
//! two different values look the same.
//!
//! The notation is shared too where the readers are the same: everything the
//! desktop app shows (labels, link disclosures, startup alerts) writes an
//! escaped character as `<U+XXXX>` through [`notation`]. A duplicate-ID refusal
//! uses that same spelling for the ID on the command line. CLI tables write
//! `\u{202e}` and `\x1b` inside fields whose backslashes it escapes first, so an
//! agent parsing `farhelm agent sessions` reads one unambiguous form (the
//! `--json` listings use JSON's own escapes, so a program decodes the real
//! value, R-RMDS0), and logs replace with `_`.

use std::borrow::Cow;

/// Maximum byte length of an explicit session title accepted during launch.
pub const MAX_SESSION_TITLE_BYTES: usize = 64 * 1024;

/// Refuse control characters in an explicit session title. Empty titles pass
/// so the caller can choose a default. Peer-supplied titles still use the
/// ordinary rendering rules.
pub fn check_session_title_printable(title: &str) -> Result<(), &'static str> {
    if title.chars().any(char::is_control) {
        return Err("title must not contain control characters");
    }
    Ok(())
}

/// Whether `ch` is a control, direction-changing or invisible formatting
/// character: the test for refusing, stripping or log-escaping a value.
///
/// NOTE: This is not the set that shown text spells out. That one is larger and
/// needs the characters around `ch`; use [`shown_chars`] or [`escaped`].
///
/// The two are kept apart because this test also judges values that were saved
/// earlier: a custom agent is checked again before each launch from it, and a
/// template before every later save. A character added here would make saved
/// ones that hold it unusable (R-99X1Y).
///
/// Three families, each with a known presentation attack:
///
/// - Unicode's `Cc` controls ([`char::is_control`]): the C0 range, DEL, and
///   C1. A newline forges an extra log line or table row; the rest can drive a
///   terminal.
/// - Characters that break or reorder a line without being controls: the line
///   and paragraph separators U+2028 and U+2029 (many viewers break lines on
///   them), and the bidirectional formatting characters: the marks U+200E,
///   U+200F and U+061C, the embeddings and overrides U+202A–U+202E, and the
///   isolates U+2066–U+2069. An override inside a value reverses the text that
///   follows it, so "recorded X, reported Y" can be made to read with the two
///   swapped while the bytes are unchanged.
/// - Invisible characters that let two different values render identically:
///   the soft hyphen U+00AD, the combining grapheme joiner U+034F, the Hangul
///   fillers U+115F, U+1160, U+3164 and U+FFA0, the Khmer inherent vowels
///   U+17B4–U+17B5, the Mongolian vowel separator U+180E, the zero-width
///   space, non-joiner and joiner U+200B–U+200D, the word joiner and
///   invisible operators U+2060–U+2064, the deprecated format characters
///   U+206A–U+206F, the zero-width no-break space (byte-order mark) U+FEFF,
///   the interlinear annotation controls U+FFF9–U+FFFB, and the tag block
///   U+E0000–U+E007F.
///
/// Variation selectors (U+FE00–U+FE0F, U+E0100–U+E01EF) are deliberately NOT
/// here, although they render as nothing: ordinary emoji carry them ("❤️"
/// is U+2764 U+FE0F), so refusing them would refuse ordinary names, and one
/// character alone cannot say whether it belongs to an emoji. The tag block is
/// listed anyway, although subdivision flag emoji use it, because those are
/// rare in titles and tags are otherwise pure hidden payload.
///
/// Unicode's whole format category (`Cf`) is in, spelled out by code point as
/// of Unicode 17: besides the families above, the Arabic and Syriac
/// prepended concatenation marks (U+0600–U+0605, U+06DD, U+070F, U+0890,
/// U+0891, U+08E2, U+110BD, U+110CD), the Egyptian hieroglyph format
/// controls U+13430–U+1343F, the shorthand format controls U+1BCA0–U+1BCA3
/// and the musical symbol format controls U+1D173–U+1D17A. The old browser
/// GUI's terminal-link disclosure escaped the entire category through a
/// regular expression (its policy is pinned in the grid model's link oracle);
/// listing it here lets that disclosure use this table without showing less
/// than it did.
///
/// This is a KNOWN-BAD list, not a Unicode general-category test: the standard
/// library has no category tables, and escaping everything non-ASCII would
/// mangle every legitimately non-English title. A format character added by a
/// later Unicode version is accepted and shown as itself until it is listed (here
/// or in [`can_be_spelled_out`], which builds on this list), which is why
/// the desktop app also draws host text in its own direction-isolated element
/// (R-V21EK).
pub fn is_presentation_unsafe(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{0600}'..='\u{0605}'
                | '\u{061C}'
                | '\u{06DD}'
                | '\u{070F}'
                | '\u{0890}'..='\u{0891}'
                | '\u{08E2}'
                | '\u{115F}'
                | '\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{110BD}'
                | '\u{110CD}'
                | '\u{13430}'..='\u{1343F}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

/// Whether shown text ever spells `ch` out, whatever stands around it.
///
/// This is [`is_presentation_unsafe`]'s set plus the rest of what Unicode says
/// to draw as nothing (`Default_Ignorable_Code_Point`): the Mongolian variation
/// selectors U+180B–U+180D and U+180F, the variation selectors U+FE00–U+FE0F
/// and U+E0100–U+E01EF, and the code points Unicode reserves for more such
/// characters (U+2065, U+FFF0–U+FFF8 and the rest of U+E0080–U+E0FFF).
///
/// For all but U+FE0F the answer is also what happens: they are always spelled
/// out. Whether a U+FE0F is depends on its neighbors, so to decide what to show,
/// use [`shown_chars`]. This test is for reading a spelling back, where every
/// character that can be spelled out has to be recognized.
pub fn can_be_spelled_out(ch: char) -> bool {
    is_presentation_unsafe(ch)
        || matches!(
            ch,
            '\u{180B}'..='\u{180D}'
                | '\u{180F}'
                | '\u{2065}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FFF0}'..='\u{FFF8}'
                | '\u{E0080}'..='\u{E0FFF}'
        )
}

/// The emoji selector (variation selector 16): asks for the colored form of the
/// character before it.
const EMOJI_SELECTOR: char = '\u{FE0F}';

/// The combining enclosing keycap, which turns a digit, `#` or `*` with an emoji
/// selector into a keycap emoji ("1️⃣").
const ENCLOSING_KEYCAP: char = '\u{20E3}';

/// The characters Unicode lists with an emoji variation, in code point order:
/// the bases of the `emoji style` lines in Unicode 18.0's
/// `emoji-variation-sequences.txt`, unchanged since Unicode 16.0.
///
/// It is the list itself rather than a rule because no Unicode property that the
/// standard library has gives it. A base that a later version adds is missing
/// until this list is updated. Its selector is then spelled out, which is ugly
/// but hides nothing.
const EMOJI_VARIATION_BASES: [u32; 371] = [
    0x0023, 0x002A, 0x0030, 0x0031, 0x0032, 0x0033, 0x0034, 0x0035, 0x0036, 0x0037, 0x0038, 0x0039,
    0x00A9, 0x00AE, 0x203C, 0x2049, 0x2122, 0x2139, 0x2194, 0x2195, 0x2196, 0x2197, 0x2198, 0x2199,
    0x21A9, 0x21AA, 0x231A, 0x231B, 0x2328, 0x23CF, 0x23E9, 0x23EA, 0x23EB, 0x23EC, 0x23ED, 0x23EE,
    0x23EF, 0x23F0, 0x23F1, 0x23F2, 0x23F3, 0x23F8, 0x23F9, 0x23FA, 0x24C2, 0x25AA, 0x25AB, 0x25B6,
    0x25C0, 0x25FB, 0x25FC, 0x25FD, 0x25FE, 0x2600, 0x2601, 0x2602, 0x2603, 0x2604, 0x260E, 0x2611,
    0x2614, 0x2615, 0x2618, 0x261D, 0x2620, 0x2622, 0x2623, 0x2626, 0x262A, 0x262E, 0x262F, 0x2638,
    0x2639, 0x263A, 0x2640, 0x2642, 0x2648, 0x2649, 0x264A, 0x264B, 0x264C, 0x264D, 0x264E, 0x264F,
    0x2650, 0x2651, 0x2652, 0x2653, 0x265F, 0x2660, 0x2663, 0x2665, 0x2666, 0x2668, 0x267B, 0x267E,
    0x267F, 0x2692, 0x2693, 0x2694, 0x2695, 0x2696, 0x2697, 0x2699, 0x269B, 0x269C, 0x26A0, 0x26A1,
    0x26A7, 0x26AA, 0x26AB, 0x26B0, 0x26B1, 0x26BD, 0x26BE, 0x26C4, 0x26C5, 0x26C8, 0x26CE, 0x26CF,
    0x26D1, 0x26D3, 0x26D4, 0x26E9, 0x26EA, 0x26F0, 0x26F1, 0x26F2, 0x26F3, 0x26F4, 0x26F5, 0x26F7,
    0x26F8, 0x26F9, 0x26FA, 0x26FD, 0x2702, 0x2705, 0x2708, 0x2709, 0x270A, 0x270B, 0x270C, 0x270D,
    0x270F, 0x2712, 0x2714, 0x2716, 0x271D, 0x2721, 0x2728, 0x2733, 0x2734, 0x2744, 0x2747, 0x274C,
    0x274E, 0x2753, 0x2754, 0x2755, 0x2757, 0x2763, 0x2764, 0x2795, 0x2796, 0x2797, 0x27A1, 0x27B0,
    0x27BF, 0x2934, 0x2935, 0x2B05, 0x2B06, 0x2B07, 0x2B1B, 0x2B1C, 0x2B50, 0x2B55, 0x3030, 0x303D,
    0x3297, 0x3299, 0x1F004, 0x1F170, 0x1F171, 0x1F17E, 0x1F17F, 0x1F202, 0x1F21A, 0x1F22F,
    0x1F237, 0x1F30D, 0x1F30E, 0x1F30F, 0x1F315, 0x1F31C, 0x1F321, 0x1F324, 0x1F325, 0x1F326,
    0x1F327, 0x1F328, 0x1F329, 0x1F32A, 0x1F32B, 0x1F32C, 0x1F336, 0x1F378, 0x1F37D, 0x1F393,
    0x1F396, 0x1F397, 0x1F399, 0x1F39A, 0x1F39B, 0x1F39E, 0x1F39F, 0x1F3A7, 0x1F3AC, 0x1F3AD,
    0x1F3AE, 0x1F3C2, 0x1F3C4, 0x1F3C6, 0x1F3CA, 0x1F3CB, 0x1F3CC, 0x1F3CD, 0x1F3CE, 0x1F3D4,
    0x1F3D5, 0x1F3D6, 0x1F3D7, 0x1F3D8, 0x1F3D9, 0x1F3DA, 0x1F3DB, 0x1F3DC, 0x1F3DD, 0x1F3DE,
    0x1F3DF, 0x1F3E0, 0x1F3ED, 0x1F3F3, 0x1F3F5, 0x1F3F7, 0x1F408, 0x1F415, 0x1F41F, 0x1F426,
    0x1F43F, 0x1F441, 0x1F442, 0x1F446, 0x1F447, 0x1F448, 0x1F449, 0x1F44D, 0x1F44E, 0x1F453,
    0x1F46A, 0x1F47D, 0x1F4A3, 0x1F4B0, 0x1F4B3, 0x1F4BB, 0x1F4BF, 0x1F4CB, 0x1F4DA, 0x1F4DF,
    0x1F4E4, 0x1F4E5, 0x1F4E6, 0x1F4EA, 0x1F4EB, 0x1F4EC, 0x1F4ED, 0x1F4F7, 0x1F4F9, 0x1F4FA,
    0x1F4FB, 0x1F4FD, 0x1F508, 0x1F50D, 0x1F512, 0x1F513, 0x1F549, 0x1F54A, 0x1F550, 0x1F551,
    0x1F552, 0x1F553, 0x1F554, 0x1F555, 0x1F556, 0x1F557, 0x1F558, 0x1F559, 0x1F55A, 0x1F55B,
    0x1F55C, 0x1F55D, 0x1F55E, 0x1F55F, 0x1F560, 0x1F561, 0x1F562, 0x1F563, 0x1F564, 0x1F565,
    0x1F566, 0x1F567, 0x1F56F, 0x1F570, 0x1F573, 0x1F574, 0x1F575, 0x1F576, 0x1F577, 0x1F578,
    0x1F579, 0x1F587, 0x1F58A, 0x1F58B, 0x1F58C, 0x1F58D, 0x1F590, 0x1F5A5, 0x1F5A8, 0x1F5B1,
    0x1F5B2, 0x1F5BC, 0x1F5C2, 0x1F5C3, 0x1F5C4, 0x1F5D1, 0x1F5D2, 0x1F5D3, 0x1F5DC, 0x1F5DD,
    0x1F5DE, 0x1F5E1, 0x1F5E3, 0x1F5E8, 0x1F5EF, 0x1F5F3, 0x1F5FA, 0x1F610, 0x1F687, 0x1F68D,
    0x1F691, 0x1F694, 0x1F698, 0x1F6AD, 0x1F6B2, 0x1F6B9, 0x1F6BA, 0x1F6BC, 0x1F6CB, 0x1F6CD,
    0x1F6CE, 0x1F6CF, 0x1F6E0, 0x1F6E1, 0x1F6E2, 0x1F6E3, 0x1F6E4, 0x1F6E5, 0x1F6E9, 0x1F6F0,
    0x1F6F3,
];

/// Whether an emoji selector standing between `before` and `after` is part of an
/// emoji the reader sees, and may stay invisible (R-07RYQ).
///
/// It is only directly after a character with an emoji variation, so a second
/// selector after the first never qualifies. Unicode lists the digits, `#` and
/// `*` for the sake of keycaps, and without the keycap they look like the plain
/// character, so for them [`ENCLOSING_KEYCAP`] has to follow.
fn selects_an_emoji(before: Option<char>, after: Option<char>) -> bool {
    match before {
        Some('0'..='9' | '#' | '*') => after == Some(ENCLOSING_KEYCAP),
        Some(base) => EMOJI_VARIATION_BASES
            .binary_search(&u32::from(base))
            .is_ok(),
        None => false,
    }
}

/// Every character of `text` in order, each with whether a surface that shows
/// `text` must spell it out instead of drawing it. This is the one decision
/// for ordinary peer-supplied text (R-07RYQ, R-BHA03). Compared IDs have
/// their own stricter spelling in [`escaped_identity`].
///
/// Pass the whole value, not a piece of it: an emoji selector is judged by the
/// characters around it, so a piece cut between an emoji and its selector gets
/// the selector spelled out. That errs on the side of showing too much. No
/// surface can hide a character by cutting.
///
/// A literal `<U+` that would pose as an escape is NOT marked, since that
/// depends on the notation a surface uses. [`escaped`] handles it for its own.
pub fn shown_chars(text: &str) -> impl Iterator<Item = (char, bool)> {
    let mut chars = text.chars().peekable();
    let mut before = None;
    std::iter::from_fn(move || {
        let ch = chars.next()?;
        let part_of_an_emoji =
            ch == EMOJI_SELECTOR && selects_an_emoji(before, chars.peek().copied());
        before = Some(ch);
        Some((ch, can_be_spelled_out(ch) && !part_of_an_emoji))
    })
}

/// `serde_json`'s compact format, except that the characters [`shown_chars`] marks become `\uXXXX`.
///
/// `serde_json` writes only what JSON requires as escapes: the quote, the backslash and the controls below U+0020. DEL,
/// the C1 controls and the invisible or direction-changing characters are legal inside a JSON string, so it passes them
/// through.
///
/// This works on the pieces of a string between `serde_json`'s own escapes, not on the finished text. There, the end of
/// an escape would stand beside the next character, and an emoji selector is judged by the character before it. A piece
/// loses nothing by being judged alone, since no character that `serde_json` escapes can be part of an emoji.
pub struct HiddenAsEscapes;

impl serde_json::ser::Formatter for HiddenAsEscapes {
    fn write_string_fragment<W: ?Sized + std::io::Write>(
        &mut self,
        writer: &mut W,
        fragment: &str,
    ) -> std::io::Result<()> {
        for (ch, spelled_out) in shown_chars(fragment) {
            if spelled_out {
                // JSON has no notation for a code point above U+FFFF other than its surrogate pair.
                for unit in ch.encode_utf16(&mut [0; 2]) {
                    write!(writer, "\\u{unit:04x}")?;
                }
            } else {
                writer.write_all(ch.encode_utf8(&mut [0; 4]).as_bytes())?;
            }
        }
        Ok(())
    }
}

/// Whether showing `text` spells any of its characters out ([`shown_chars`]), so
/// that what the reader sees is not the text itself.
pub fn needs_spelling_out(text: &str) -> bool {
    shown_chars(text).any(|(_, spelled_out)| spelled_out)
}

/// How the desktop app writes one escaped character: `<U+202E>`, at least four
/// upper-case hex digits. The one spelling every GUI surface uses, so a reader
/// learns it once.
pub fn notation(ch: char) -> String {
    format!("<U+{:04X}>", ch as u32)
}

/// One indivisible piece of [`escaped_identity`] for displays that abbreviate
/// an ID. Cutting inside an escape would leave an ambiguous fragment.
pub fn identity_token(ch: char) -> String {
    if ch.is_ascii_graphic() && !matches!(ch, '<' | '(' | ')') {
        ch.to_string()
    } else {
        notation(ch)
    }
}

/// Spell a raw ID for comparison in Hosts, startup alerts and refusals
/// (R-ZTSHZ). Even spaces and emoji selectors must be visible. Escaping
/// `<` and parentheses keeps literal text distinct from an escape and
/// from the empty ID's placeholder. Compare and store the raw ID.
pub fn escaped_identity(raw: &str) -> String {
    if raw.is_empty() {
        return "(empty)".to_owned();
    }
    raw.chars().map(identity_token).collect()
}

/// Walk the displayed spelling one whole unit at a time. Each unit is one
/// borrowed Unicode scalar or an owned escape in [`notation`]. A caller that
/// truncates can count scalars in a unit and drop the whole unit at a cut.
/// Which characters are escaped is [`shown_chars`]'s decision over all of `text`,
/// so cut the units, never the text before it gets here.
///
/// The literal-notation rule is R-KBW56's for terminal-link disclosures ("make
/// presentation-unsafe characters visible, distinguish literal escape notation
/// from escaped characters"). The `<` of any literal `<U+` becomes its own
/// `<U+003C>` escape, so a peer cannot pass raw text off as an escape.
pub fn escaped_units(text: &str) -> impl Iterator<Item = Cow<'_, str>> {
    let mut rest = text;
    shown_chars(text).map(move |(ch, spelled_out)| {
        let poses_as_escape = rest.starts_with("<U+");
        let (unit, after) = rest.split_at(ch.len_utf8());
        rest = after;
        if spelled_out || poses_as_escape {
            Cow::Owned(notation(ch))
        } else {
            Cow::Borrowed(unit)
        }
    })
}

/// Spell all of `text` exactly as the desktop shows it. Join the same units
/// used by truncating labels so their escape boundaries match this spelling.
pub fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for unit in escaped_units(text) {
        out.push_str(&unit);
    }
    out
}

/// Give an empty value or one made entirely of ordinary blanks a visible label.
/// A line break or other escaped character will show its spelling
/// and therefore needs no placeholder. The count is in Unicode characters.
pub fn blank_placeholder(text: &str) -> Option<String> {
    if text.is_empty() {
        return Some("(empty)".to_owned());
    }
    shown_chars(text)
        .all(|(ch, spelled_out)| ch.is_whitespace() && !spelled_out)
        .then(|| format!("(whitespace only: {} characters)", text.chars().count()))
}

/// Give a peer value a visible spelling for a native alert or build readout.
/// Other text uses the same escaping as [`escaped`], including literal `<U+`.
pub fn escaped_or_placeholder(text: &str) -> String {
    blank_placeholder(text).unwrap_or_else(|| escaped(text))
}

/// What stands between `sentence` and the next one: a full stop, unless the
/// words already end with one.
///
/// Reasons come from vendors, supervisors and Farhelm itself, some with a
/// final period and some without. Joining them with a fixed ". " shows two
/// periods for the first kind. Use this to join a sentence of ours to one.
pub fn sentence_gap(sentence: &str) -> &'static str {
    if sentence.trim_end().ends_with(['.', '!', '?']) {
        " "
    } else {
        ". "
    }
}

/// Quote one word so a POSIX-family shell reads it back byte for byte, with
/// no expansion of any kind.
///
/// Always single quotes, even for words that look plain. `shell_words::quote`
/// leaves words it considers safe bare, and its safe set includes characters
/// that are live syntax in the shells Farhelm actually hands command lines
/// to: braces (bash and zsh brace expansion), `!` (history expansion in the
/// interactive login shell an agent launches under), and `^`. Paths come from
/// `$HOME`, state-directory flags, and remote install locations, so a
/// directory named `a{1,2}` must not turn into two words. An embedded single
/// quote is closed, escaped, and reopened (`'\''`), the one encoding every
/// POSIX shell reads the same way.
///
/// Only for text that reaches a shell. Farhelm's own shell-word parsing
/// (`shell_words::split` on an invocation) round-trips either encoding.
pub fn shell_quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

#[cfg(test)]
mod tests {
    use super::{
        EMOJI_VARIATION_BASES, can_be_spelled_out, escaped, is_presentation_unsafe,
        needs_spelling_out, notation, shown_chars,
    };

    /// A peer can send the exact text we use for a space or an empty ID.
    /// Keep those spellings distinct and show even differences ordinary
    /// host text hides, such as a selector inside an emoji.
    #[farhelm_testtrace::test]
    fn compared_identities_distinguish_spaces_escapes_and_empty_values() {
        use super::escaped_identity;
        assert_eq!(escaped_identity("prod 1"), "prod<U+0020>1");
        assert_eq!(escaped_identity("prod<U+0020>1"), "prod<U+003C>U+0020>1");
        assert_eq!(escaped_identity(""), "(empty)");
        assert_eq!(escaped_identity("(empty)"), "<U+0028>empty<U+0029>");
        assert_eq!(
            escaped_identity(" \n\u{2764}\u{FE0F}"),
            "<U+0020><U+000A><U+2764><U+FE0F>"
        );
    }

    /// Why this matters: four surfaces used to keep their own copies of this
    /// set and had drifted apart, so a zero-width character escaped in the
    /// browser printed raw in `farhelm agent sessions`. This table is now the
    /// one place the set is stated. It also decides which saved agents and
    /// templates are still accepted, so growing it by the characters that only
    /// shown text spells out would break ones that work today (R-99X1Y,
    /// R-MHSFN).
    ///
    /// Specification: every listed character is unsafe. Ordinary text (ASCII,
    /// non-English letters, a plain space, emoji, and characters just outside
    /// each listed range) is not, and neither is any character that
    /// `can_be_spelled_out` adds.
    #[farhelm_testtrace::test]
    fn the_unsafe_set_is_exactly_the_documented_families() {
        let unsafe_chars = [
            '\n',
            '\r',
            '\t',
            '\0',
            '\u{1b}',
            '\u{7f}',
            '\u{85}',
            '\u{9f}',
            '\u{00AD}',
            '\u{061C}',
            '\u{180E}',
            '\u{200B}',
            '\u{200C}',
            '\u{200D}',
            '\u{200E}',
            '\u{200F}',
            '\u{2028}',
            '\u{2029}',
            '\u{202A}',
            '\u{202B}',
            '\u{202C}',
            '\u{202D}',
            '\u{202E}',
            '\u{2060}',
            '\u{2061}',
            '\u{2062}',
            '\u{2063}',
            '\u{2064}',
            '\u{2066}',
            '\u{2067}',
            '\u{2068}',
            '\u{2069}',
            '\u{FEFF}',
            '\u{034F}',
            '\u{115F}',
            '\u{1160}',
            '\u{17B4}',
            '\u{17B5}',
            '\u{206A}',
            '\u{206F}',
            '\u{3164}',
            '\u{FFA0}',
            '\u{FFF9}',
            '\u{FFFB}',
            '\u{0600}',
            '\u{0605}',
            '\u{06DD}',
            '\u{070F}',
            '\u{0890}',
            '\u{0891}',
            '\u{08E2}',
            '\u{110BD}',
            '\u{110CD}',
            '\u{13430}',
            '\u{1343F}',
            '\u{1BCA0}',
            '\u{1BCA3}',
            '\u{1D173}',
            '\u{1D17A}',
            '\u{E0000}',
            '\u{E0041}',
            '\u{E007F}',
        ];
        for ch in unsafe_chars {
            assert!(
                is_presentation_unsafe(ch),
                "U+{:04X} must be refused",
                ch as u32
            );
        }
        let safe_chars = [
            'a',
            ' ',
            '~',
            'é',
            'ß',
            'Ж',
            'ع',
            '日',
            '😀',
            '\u{00AC}',
            '\u{00AE}',
            '\u{200A}',
            '\u{2010}',
            '\u{2027}',
            '\u{202F}',
            '\u{2065}',
            '\u{FEFE}',
            '\u{034E}',
            '\u{17B3}',
            '\u{17B6}',
            '\u{2070}',
            '\u{3165}',
            '\u{FFF8}',
            '\u{FFFC}',
            '\u{E0080}',
            // Just outside the format characters added with the whole category.
            '\u{0606}',
            '\u{06DE}',
            '\u{0710}',
            '\u{08E3}',
            '\u{1342F}',
            '\u{13440}',
            '\u{1BC9F}',
            '\u{1BCA4}',
            '\u{1D172}',
            '\u{1D17B}',
            // Shown text spells these out; values holding them stay accepted.
            '\u{180B}',
            '\u{180D}',
            '\u{180F}',
            '\u{FE00}',
            '\u{FE0E}',
            '\u{FE0F}',
            '\u{FFF0}',
            '\u{E0100}',
            '\u{E01EF}',
            '\u{E0FFF}',
        ];
        for ch in safe_chars {
            assert!(
                !is_presentation_unsafe(ch),
                "U+{:04X} must stay accepted",
                ch as u32
            );
        }
    }

    /// Why this matters: a folder or command can hold any character, and one
    /// that draws as nothing makes an approval card for it look like the card
    /// for another folder or command (R-07RYQ). Unicode says which characters
    /// those are, so the set is checked against Unicode's own list rather than
    /// against the characters someone thought of.
    ///
    /// Specification: over all of Unicode, the characters that can be spelled
    /// out are exactly the ones a value is refused for and the ones Unicode
    /// 18.0's `DerivedCoreProperties.txt` lists as
    /// `Default_Ignorable_Code_Point`. Each of the latter is spelled out at the
    /// start of a text, after a letter and after a space.
    #[farhelm_testtrace::test]
    fn everything_unicode_draws_as_nothing_is_spelled_out() {
        let ignorable = [
            0x00AD..=0x00AD,
            0x034F..=0x034F,
            0x061C..=0x061C,
            0x115F..=0x1160,
            0x17B4..=0x17B5,
            0x180B..=0x180F,
            0x200B..=0x200F,
            0x202A..=0x202E,
            0x2060..=0x206F,
            0x3164..=0x3164,
            0xFE00..=0xFE0F,
            0xFEFF..=0xFEFF,
            0xFFA0..=0xFFA0,
            0xFFF0..=0xFFF8,
            0x1BCA0..=0x1BCA3,
            0x1D173..=0x1D17A,
            0xE0000..=0xE0FFF,
        ];
        for ch in '\0'..=char::MAX {
            let draws_as_nothing = ignorable.iter().any(|range| range.contains(&(ch as u32)));
            assert_eq!(
                can_be_spelled_out(ch),
                draws_as_nothing || is_presentation_unsafe(ch),
                "U+{:04X}",
                ch as u32
            );
            if draws_as_nothing {
                let spelled = notation(ch);
                assert_eq!(
                    escaped(&format!("{ch}a{ch} {ch}")),
                    format!("{spelled}a{spelled} {spelled}")
                );
            }
        }
    }

    /// Why this matters: the emoji selector is the one hidden character that
    /// shown text leaves alone, so this is where a difference between two values
    /// could still hide. It has to be exactly the selector a reader sees as part
    /// of an emoji, or ordinary emoji turn into code (R-07RYQ).
    ///
    /// Specification: one U+FE0F directly after a character with an emoji
    /// variation stays, also inside a longer emoji. A digit, `#` or `*` counts
    /// only as part of a keycap. A selector after anything else, a second one, one at
    /// the start of the text, and the text selector U+FE0E are spelled out.
    #[farhelm_testtrace::test]
    fn only_the_selector_inside_a_real_emoji_stays_invisible() {
        for emoji in [
            "\u{2764}\u{FE0F}",
            "I \u{2764}\u{FE0F} it \u{2764}\u{FE0F}\u{2600}\u{FE0F}",
            "1\u{FE0F}\u{20E3}",
            "#\u{FE0F}\u{20E3}*\u{FE0F}\u{20E3}",
            "\u{1F3F3}\u{FE0F}",
        ] {
            assert_eq!(escaped(emoji), emoji);
            assert!(!needs_spelling_out(emoji), "{emoji:?}");
        }
        for (raw, shown) in [
            // After a character that has no emoji form.
            ("rm\u{FE0F}", "rm<U+FE0F>"),
            ("/srv/\u{FE0F}app", "/srv/<U+FE0F>app"),
            ("\u{845B}\u{FE0F}", "\u{845B}<U+FE0F>"),
            // A digit is no emoji without its keycap.
            ("v1\u{FE0F}", "v1<U+FE0F>"),
            ("1\u{FE0F}2", "1<U+FE0F>2"),
            ("1\u{FE0F}\u{FE0F}\u{20E3}", "1<U+FE0F><U+FE0F>\u{20E3}"),
            // Only the first selector can belong to the emoji.
            ("\u{2764}\u{FE0F}\u{FE0F}", "\u{2764}\u{FE0F}<U+FE0F>"),
            // The base has to stand directly before it, and in the text at all.
            ("\u{FE0F}", "<U+FE0F>"),
            ("\u{FE0F}\u{2764}", "<U+FE0F>\u{2764}"),
            ("\u{2764}\u{200B}\u{FE0F}", "\u{2764}<U+200B><U+FE0F>"),
            // Asking for the text form never draws an emoji.
            ("\u{2764}\u{FE0E}", "\u{2764}<U+FE0E>"),
            ("1\u{FE0E}\u{20E3}", "1<U+FE0E>\u{20E3}"),
            // The other selectors, after a letter each is registered for.
            ("\u{1820}\u{180B}", "\u{1820}<U+180B>"),
            ("\u{845B}\u{E0100}", "\u{845B}<U+E0100>"),
        ] {
            assert_eq!(escaped(raw), shown, "{raw:?}");
            assert!(needs_spelling_out(raw), "{raw:?}");
            // The decision is per character, and no character is dropped.
            assert_eq!(
                shown_chars(raw).map(|(ch, _)| ch).collect::<String>(),
                raw,
                "{raw:?}"
            );
        }
    }

    /// Why this matters: a character wrongly in the list would let a selector
    /// after it hide, and one missing from it would turn an ordinary emoji into
    /// code. The list is typed into this file, so it is checked against another
    /// reading of Unicode's data: the `unicode-width` crate, whose tables are
    /// generated from it.
    ///
    /// Specification: the list is in order (it is searched by halves) and holds
    /// exactly the characters whose width changes with an emoji or text
    /// selector, plus the eight that have a variation but keep their width in
    /// that crate. A failure after an update of `unicode-width` means Unicode's
    /// `emoji-variation-sequences.txt` changed and the list has to follow it.
    #[farhelm_testtrace::test]
    fn the_emoji_bases_are_unicodes_list() {
        use unicode_width::{UnicodeWidthChar as _, UnicodeWidthStr as _};
        // Wide in every form, so their width says nothing. The vendored terminal
        // emulator's `emoji_variation_base` makes the same eight exceptions.
        let width_never_changes = [
            '\u{3030}',
            '\u{303D}',
            '\u{3297}',
            '\u{3299}',
            '\u{1F202}',
            '\u{1F21A}',
            '\u{1F22F}',
            '\u{1F237}',
        ];
        let has_variation = |ch: char| match ch.width() {
            Some(1) => format!("{ch}\u{FE0F}").width() == 2,
            Some(2) => width_never_changes.contains(&ch) || format!("{ch}\u{FE0E}").width() == 1,
            _ => false,
        };
        let expected: Vec<u32> = ('\0'..=char::MAX)
            .filter(|&ch| has_variation(ch))
            .map(u32::from)
            .collect();
        assert_eq!(EMOJI_VARIATION_BASES.as_slice(), expected);
    }

    /// Why this matters: the desktop app shows host-supplied text in several
    /// places (labels, link disclosures, startup alerts) that used to spell
    /// escapes on their own; one function means one spelling and one rule for
    /// literal notation a host might type to impersonate an escape.
    ///
    /// Specification: unsafe characters become `<U+XXXX>` with at least four
    /// upper-case hex digits, a literal `<U+` opener has its `<` escaped so it
    /// can never read as an escape, a `<` that does not open `U+` is kept, and
    /// ordinary text (spaces, letters, emoji with their selector) is kept byte
    /// for byte.
    #[farhelm_testtrace::test]
    fn escaped_text_spells_every_unsafe_character_and_literal_notation_visibly() {
        assert_eq!(notation('\u{202E}'), "<U+202E>");
        assert_eq!(notation('\u{1D173}'), "<U+1D173>");
        assert_eq!(notation('\u{7}'), "<U+0007>");
        assert_eq!(escaped("v1\u{202E}2"), "v1<U+202E>2");
        assert_eq!(escaped("a\nb"), "a<U+000A>b");
        assert_eq!(escaped("<U+202E> fake"), "<U+003C>U+202E> fake");
        assert_eq!(escaped("a < b <U"), "a < b <U");
        assert_eq!(escaped("  two  spaces  "), "  two  spaces  ");
        assert_eq!(
            escaped("caf\u{e9} \u{2764}\u{FE0F} \u{65e5}"),
            "caf\u{e9} \u{2764}\u{FE0F} \u{65e5}"
        );
    }

    /// Why this matters: messages put a second sentence behind a reason that
    /// Tensorlake or another service worded. Some of those end with a period
    /// and some do not, so a fixed ". " prints two periods for the first kind.
    ///
    /// Specification: a sentence that already ends with a period, question
    /// mark or exclamation mark gets a space; anything else, a colon or
    /// closing bracket included, gets a period and a space.
    #[farhelm_testtrace::test]
    fn a_sentence_gap_adds_a_period_only_where_one_is_missing() {
        use super::sentence_gap;
        for ended in ["Key revoked.", "Really?", "Stop!"] {
            assert_eq!(sentence_gap(ended), " ", "{ended}");
        }
        for open in ["HTTP 503: busy", "rejected (HTTP 403)", "reason:", ""] {
            assert_eq!(sentence_gap(open), ". ", "{open}");
        }
    }

    /// Why this matters: Farhelm hands command lines to the user's login
    /// shell (agent launches run under `$SHELL -l -i -c`) and to remote
    /// shells over ssh, with paths it did not choose inside them. A word the
    /// shell expands (braces, history, variables, globs) launches the wrong
    /// program or splits a path in two.
    ///
    /// Specification: each hostile word, quoted and handed to `sh -c` (and to
    /// `bash -c` when bash is installed), prints back exactly as given, and
    /// the quoted form still splits back to the word through the same
    /// shell-word parser Farhelm uses for invocations.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    fn shell_quote_round_trips_hostile_words_through_real_shells() {
        use super::shell_quote;
        let words = [
            "plain",
            "",
            "with space",
            "brace{a,b}",
            "bang!history",
            "caret^x",
            "dollar$HOME",
            "back`tick`",
            "glob*?[x]",
            "single'quote",
            "double\"quote",
            "back\\slash",
            "tilde~/x",
            "semi;colon&and|pipe",
            "new\nline",
        ];
        let shells: Vec<&str> = ["sh", "bash"]
            .into_iter()
            .filter(|shell| {
                std::process::Command::new(shell)
                    .args(["-c", "true"])
                    .status()
                    .is_ok_and(|status| status.success())
            })
            .collect();
        assert!(
            shells.contains(&"sh"),
            "a POSIX sh is required for this test"
        );
        for word in words {
            let quoted = shell_quote(word);
            assert_eq!(
                shell_words::split(&quoted).unwrap(),
                vec![word.to_string()],
                "{quoted}"
            );
            for shell in &shells {
                let out = std::process::Command::new(shell)
                    .args(["-c", &format!("printf %s {quoted}")])
                    .output()
                    .unwrap();
                assert!(out.status.success(), "{shell} failed on {quoted}");
                assert_eq!(
                    String::from_utf8(out.stdout).unwrap(),
                    word,
                    "{shell} did not read {quoted} back verbatim"
                );
            }
        }
    }
}

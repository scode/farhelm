//! How an editable text field spells out characters that change how text reads (a direction override, a zero-width
//! space, a selector outside an emoji; [`farhelm_proto::text::shown_chars`]): each one as `<U+XXXX>`, and how an edit of
//! that spelling is read back.
//!
//! The launcher (`launcher::view::shown_text`) and the template editor (`templates::editor`) share it, because a text
//! that one of them spelled in a way the other did not read back would reach an agent or Bash as the literal code.
//! Which fields use it, and when, is theirs to decide (R-YQCPT, R-FFS9P). Their owners always hold the raw text.
//!
//! The spelling here escapes only the hidden characters, and [`unspell`] accepts only exactly what [`spelled`] writes,
//! so `<U+0041>`, `<U+200b>` or `<U+0200B>` stay as typed. It takes `<U+FE0F>` for the emoji selector whatever stands
//! before it: the app shows that spelling only outside an emoji, but an edit can put an emoji in front of it. Text that
//! is shown and never edited uses the app's full host-text spelling instead ([`farhelm_proto::text::escaped`]), which
//! also marks a literal `<U+`.

use farhelm_proto::text::{can_be_spelled_out, notation, shown_chars};

/// Whether a field has to spell out `ch`, which [`shown_chars`] says is hidden: with `multiline`, a newline or tab is
/// left alone, since a message legitimately has them.
fn hidden(ch: char, multiline: bool) -> bool {
    !(multiline && matches!(ch, '\n' | '\t'))
}

/// Whether `text` holds a hidden character; with `multiline`, a newline or tab does not count. The selector inside an
/// ordinary emoji is not one (R-07RYQ), so a message with "❤️" in it stays editable.
pub(crate) fn needs_escaping(text: &str, multiline: bool) -> bool {
    shown_chars(text).any(|(ch, spelled_out)| spelled_out && hidden(ch, multiline))
}

/// The editable spelling of `raw`. It leaves ordinary punctuation alone, so the field can still be edited as written,
/// and with `multiline` newlines and tabs too.
pub(crate) fn spelled(raw: &str, multiline: bool) -> String {
    render(raw, raw, multiline, &mut [])
}

/// Decode the app's exact spelling of any character it can spell out ([`can_be_spelled_out`]), whatever now stands
/// around it (R-YQCPT). Comparing with `notation` keeps case and padding in step with the renderer.
pub(crate) fn unspell(mut visible: &str) -> String {
    let mut raw = String::with_capacity(visible.len());
    while let Some(start) = visible.find("<U+") {
        raw.push_str(&visible[..start]);
        visible = &visible[start..];
        let candidate = visible.as_bytes().iter().take(10).position(|b| *b == b'>');
        if let Some(end @ 7..=9) = candidate
            && let Ok(code) = u32::from_str_radix(&visible[3..end], 16)
            && let Some(ch) = char::from_u32(code)
            && can_be_spelled_out(ch)
            && notation(ch) == visible[..=end]
        {
            raw.push(ch);
            visible = &visible[end + 1..];
        } else {
            // An invalid prefix can precede a valid spelling. Resume at the end of the prefix.
            raw.push_str("<U+");
            visible = &visible[3..];
        }
    }
    raw.push_str(visible);
    raw
}

/// Spell a paste in context. Spelling a prefix alone to find the caret misses the keycap after a
/// selector (R-07RYQ). Map all carets in document order through the resulting text.
pub(super) fn spell_paste(visible: &str, multiline: bool, carets: &mut [usize]) -> String {
    render(&unspell(visible), visible, multiline, carets)
}

/// Use the same contextual spelling on load and after a paste, even if the paste moved several cursors.
fn render(raw: &str, visible: &str, multiline: bool, mut carets: &mut [usize]) -> String {
    let mut shown = String::with_capacity(raw.len());
    let mut offset = 0;
    for (ch, escape) in shown_chars(raw) {
        let start = shown.len();
        if escape && hidden(ch, multiline) {
            shown.push_str(&notation(ch));
        } else {
            shown.push(ch);
        }
        if !carets.is_empty() {
            // The only possible mismatch is a complete code decoded by unspell. Keep a caret
            // inside a code if the code survives. If it became a single character, follow it.
            let len = if visible[offset..].starts_with(ch) {
                ch.len_utf8()
            } else {
                notation(ch).len()
            };
            while let Some(at) = carets.first_mut().filter(|at| **at <= offset + len) {
                *at = if *at == offset || len == shown.len() - start {
                    start + (*at - offset)
                } else {
                    shown.len()
                };
                carets = &mut carets[1..];
            }
            offset += len;
        }
    }
    shown
}

/// What a field shows for the text `visible` an edit left in it: every hidden character that is still raw spelled out,
/// and the spellings already there kept.
pub(crate) fn respelled(visible: &str, multiline: bool) -> String {
    spelled(&unspell(visible), multiline)
}

#[cfg(test)]
mod tests {
    use super::{needs_escaping, respelled, spell_paste, spelled, unspell};

    /// A paste can finish a code, supply a selector before a keycap or expose a hidden selector.
    /// Carets follow the pasted text even when spelling changes on both sides of them.
    #[test]
    fn paste_carets_use_the_context_on_both_sides() {
        let mut carets = [0, 3, 7, 11, 15, 18];
        assert_eq!(
            spell_paste("\u{200b}<U+200B>1\u{fe0f}\u{20e3}", false, &mut carets),
            "<U+200B><U+200B>1\u{fe0f}\u{20e3}"
        );
        assert_eq!(carets, [0, 8, 12, 16, 20, 23]);
    }

    /// Nearby edits must keep the bytes the renderer spelled out, including controls and supplementary characters.
    #[test]
    fn editable_spellings_round_trip() {
        let raw = "é\u{0}\t\n\u{1b}\u{200b}\u{202e}\u{e0001}";
        assert_eq!(unspell(&spelled(raw, false)), raw);
        let message = spelled(raw, true);
        assert!(
            message.contains("\t\n"),
            "a message keeps these: {message:?}"
        );
        assert_eq!(unspell(&message), raw);
    }

    /// Why this matters: Clone and the command fields show a value from another session spelled out and send what comes
    /// back out of the field. A character the display spells and the decoder does not know would go out as the literal
    /// text `<U+FE0F>`, in a command a redirection (R-YQCPT).
    ///
    /// Specified: each kind of character that only shown text spells out goes to its spelling and back, the selector of
    /// an ordinary emoji stays as it is, and a selector whose spelling an edit left behind an emoji is still read as
    /// that character. A template's first message with a hidden selector counts as hiding something, which makes it
    /// read-only (R-C4JRZ), and one with an ordinary emoji does not.
    #[test]
    fn hidden_selectors_round_trip_and_an_emoji_keeps_its_own() {
        for (raw, shown) in [
            ("rm\u{fe0f} x", "rm<U+FE0F> x"),
            ("a\u{180b}\u{180f}", "a<U+180B><U+180F>"),
            ("a\u{2065}\u{fff0}", "a<U+2065><U+FFF0>"),
            ("a\u{fe00}\u{e0100}\u{e0fff}", "a<U+FE00><U+E0100><U+E0FFF>"),
            ("\u{2764}\u{fe0e}", "\u{2764}<U+FE0E>"),
            ("\u{2764}\u{fe0f}\u{fe0f}", "\u{2764}\u{fe0f}<U+FE0F>"),
            (
                "\u{2764}\u{fe0f} 1\u{fe0f}\u{20e3}",
                "\u{2764}\u{fe0f} 1\u{fe0f}\u{20e3}",
            ),
        ] {
            assert_eq!(spelled(raw, false), shown, "{raw:?}");
            assert_eq!(unspell(shown), raw, "{shown:?}");
        }
        assert_eq!(unspell("\u{2764}<U+FE0F>"), "\u{2764}\u{fe0f}");
        assert!(needs_escaping("review this\nrm\u{fe0f}", true));
        assert!(!needs_escaping("review this\n\u{2764}\u{fe0f}", true));
    }

    /// Accept only spellings the renderer could write. A malformed prefix may sit beside a real spelling.
    #[test]
    fn only_canonical_hidden_characters_decode() {
        let literal = "<U+0041><U+0200B><U+200b><U+D800><U+110000><U+200Bえ><U+200B";
        assert_eq!(unspell(literal), literal);
        assert_eq!(unspell("<U+x<U+200B>"), "<U+x\u{200b}");
    }

    /// An edit can leave a raw hidden character next to one that is already spelled out. Spelling the box's text again
    /// has to add only the new one, or the older spelling's brackets would grow with every edit.
    #[test]
    fn respelling_keeps_the_spellings_already_there() {
        let shown = respelled("a<U+200D>b\u{200d}\nc", true);
        assert_eq!(shown, "a<U+200D>b<U+200D>\nc");
        assert_eq!(respelled(&shown, true), shown);
    }
}

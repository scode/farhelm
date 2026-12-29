//! Direct sessions have no terminal to interpret progress and style.
//! Remove only the output conventions in R-TVR0D. Everything else still
//! reaches the viewer's control-character escaping (R-07RYQ).

/// One piece of display output, never a command or approval. Work on
/// complete lines so CRLF stays a newline and consecutive progress
/// updates leave the last visible text, even before a trailing return.
pub(super) fn output(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut line_start = 0;
    let mut overwrite = false;
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("\x1b[")
            && let Some(end) = display_code(after)
        {
            rest = &after[end..];
            continue;
        }
        if let Some(after) = rest.strip_prefix('\r') {
            overwrite = true;
            rest = after;
            continue;
        }
        if let Some(after) = rest.strip_prefix('\n') {
            result.push('\n');
            line_start = result.len();
            overwrite = false;
            rest = after;
            continue;
        }
        if overwrite {
            result.truncate(line_start);
            overwrite = false;
        }
        // Never interpret embedded escapes in a terminal string. In
        // particular a hyperlink's payload isn't command formatting.
        let n = string_len(rest).unwrap_or_else(|| rest.chars().next().unwrap().len_utf8());
        result.push_str(&rest[..n]);
        // An opaque string can span lines. A later repaint must
        // neither reach an earlier line nor split the string in two.
        if rest[..n].contains('\n') {
            line_start = result.len();
        }
        rest = &rest[n..];
    }
    result
}

/// The recognized string introducers run through ST (or BEL for OSC).
/// An unfinished one owns the remainder, which the GUI escapes as usual.
fn string_len(text: &str) -> Option<usize> {
    // Both the ESC pair and the UTF-8 encoding of the corresponding
    // C1 introducer occupy two bytes, but different character counts.
    let osc = match text.chars().next()? {
        '\x1b' => match text.as_bytes().get(1)? {
            b']' => true,
            b'P' | b'_' | b'^' | b'X' => false,
            _ => return None,
        },
        '\u{9d}' => true,
        '\u{90}' | '\u{98}' | '\u{9e}' | '\u{9f}' => false,
        _ => return None,
    };
    for (offset, c) in text[2..].char_indices() {
        let i = offset + 2;
        if c == '\u{9c}' || (osc && c == '\x07') {
            return Some(i + c.len_utf8());
        }
        if c == '\x1b' && text[i..].starts_with("\x1b\\") {
            return Some(i + 2);
        }
    }
    Some(text.len())
}

/// Return the byte count after ESC [ only for a complete supported CSI.
/// Private modes, queries and unexpected parameter lists stay visible.
fn display_code(after: &str) -> Option<usize> {
    let end = after.find(|c: char| !c.is_ascii_digit() && !matches!(c, ';' | ':' | '?'))?;
    let params = &after[..end];
    let number = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let supported = match after.as_bytes()[end] {
        b'm' => params.split([';', ':']).all(number),
        b'A'..=b'G' | b'd' | b'`' | b'a' | b'e' => number(params),
        b'H' | b'f' => params
            .split_once(';')
            .map_or_else(|| number(params), |(a, b)| number(a) && number(b)),
        b'h' | b'l' => params == "?25",
        b's' | b'u' => params.is_empty(),
        b'K' => matches!(params, "" | "0" | "1" | "2"),
        b'J' => matches!(params, "" | "0" | "1" | "2" | "3"),
        _ => false,
    };
    supported.then_some(end + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Progress often repaints in color and leaves the cursor at the
    /// margin. A final return must not erase the only useful message.
    #[test]
    fn progress_keeps_the_last_visible_segment() {
        assert_eq!(
            output("\x1b[?25l10%\r20%\r\x1b[2K\x1b[38;5;2mready\x1b[m\r\r\n\x1b[?25h"),
            "ready\n"
        );
        for opaque in ["\u{90}payload\nmore\u{9c}", "\x1b]0;a\n\x1b[31mb\x07"] {
            assert_eq!(
                output(&format!("fatal{opaque}10%\r20%")),
                format!("fatal{opaque}20%")
            );
        }
        assert_eq!(output("\x1b[s\x1b[4;2H\x1b[1Aok\x1b[u\x1b[J\r"), "ok");
    }

    /// Unsupported control text must reach the app for escaping. A
    /// matching final letter alone says nothing about a CSI's meaning.
    #[test]
    fn leave_unrelated_controls_visible() {
        for raw in [
            "\u{9d}0;before\rafter\u{9c}",
            "\u{90}\x1b[31m\u{9c}",
            "\u{9f}\rcontent\u{9c}",
            "\x1b[?1049h",
            "\x1b[6n",
            "\x1b[1;2A",
            "\x1b[3K",
            "\x1b[?1m",
            "\x1b[12",
            "\x1b]0;\x1b[31m\x07",
            "\x1bPq\x1b[2K\x1b\\",
            "\x1b_payload\x1b\\",
            "\u{9b}31m\u{202e}\u{200b}\x07",
        ] {
            assert_eq!(output(raw), raw);
        }
    }
}

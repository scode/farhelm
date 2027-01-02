//! Fill command placeholders without normalizing the user's Bash source.
//!
//! Literal `shell_words` slots remain the contract for the other launch phases. The native
//! Bash grammar only proves that those slots are actual unquoted argument words, rather than
//! quotes, comments, heredoc text or fragments of larger words. Only the proven original spans
//! are replaced. Bash itself remains responsible for interpreting the resulting program.

use std::ops::Range;

use crate::session_launch::shell_placeholders;
use crate::text::shell_quote;

/// Refuse placeholders whose original spelling is not a whole, unquoted Bash argument.
///
/// This supplements the existing literal shape, count and launch-kind checks; it does not
/// replace them. Marker-free programs are not rejected by the Bash grammar, including syntax
/// the parser does not recognize. NUL is always refused, even in comments, because the entire
/// source becomes one executable argument. Native save/admission and spawn both need this check; stored-row
/// decoding must keep using its shape-only validation so old rows remain readable.
pub fn validate_command_placeholders(field: &str, text: &str) -> Result<(), String> {
    marker_spans(field, text, None).map(|_| ())
}

/// Splice single-quoted literal replacement words into proven original marker spans.
///
/// The callback receives a reserved marker and returns its already-computed literal argv
/// expansion. Empty expansions remove the marker, while empty arguments become `''`. Results
/// are never scanned again: values containing marker text remain literal. All source bytes
/// outside the original marker spans, including whitespace and comments, survive unchanged.
pub fn render_command(
    field: &str,
    text: &str,
    mut replacement: impl FnMut(&str) -> Result<Vec<String>, String>,
) -> Result<String, String> {
    let spans = marker_spans(field, text, None)?;
    let mut rendered = String::with_capacity(text.len());
    let mut copied = 0;
    for marker in spans {
        rendered.push_str(&text[copied..marker.range.start]);
        let words = replacement(marker.name)?;
        if words.iter().any(|word| word.contains('\0')) {
            return Err(format!("{field}: {} replacement contains NUL", marker.name));
        }
        let mut filled = words
            .iter()
            .map(|word| shell_quote(word))
            .collect::<Vec<_>>()
            .join(" ");
        // Old-style substitutions remove escapes before parsing their contents. Undo each
        // containing stage, innermost first, or an inserted backtick could close an outer
        // substitution despite being single-quoted at the innermost shell's parsing stage.
        for frame in marker.backticks.iter().rev() {
            filled = frame.encode(&filled);
        }
        rendered.push_str(&filled);
        copied = marker.range.end;
    }
    rendered.push_str(&text[copied..]);
    Ok(rendered)
}

/// The words of the one simple command that has `marker` as an argument, program first and the
/// marker included. `None` when there is no such command or its placement is refused. Meant for
/// a marker the command has once; of several, only one is answered for.
///
/// This is for noticing an option the user gave the same program that Farhelm is about to add
/// options to. Words of the rest of the script, past a `;`, a `|` or a newline, are not there.
/// Quotes around a literal word are removed. A word that Bash would still expand keeps its
/// source spelling, so a caller must not read a value out of it or conclude that an option is
/// absent: what a variable, an alias or a script adds can't be seen.
pub fn command_holding(text: &str, marker: &str) -> Option<Vec<String>> {
    marker_spans("command", text, Some(marker))
        .ok()?
        .into_iter()
        .find_map(|found| found.command)
}

/// One replacement target, still in the original source's byte coordinates.
struct Marker {
    range: Range<usize>,
    name: &'static str,
    backticks: Vec<BacktickFrame>,
    /// The words of the simple command this marker is an argument of, for the one marker
    /// [`command_holding`] asks about. Keeping them for every marker would copy a command with
    /// many placeholders once per placeholder.
    command: Option<Vec<String>>,
}

/// The quote-removal stage applied before Bash reparses one backtick interior.
///
/// Escaped nested backticks are ordinary words in the grammar's original-source tree. Decode
/// only this construct, then ask the same maintained grammar to classify the resulting source.
/// Enclosing double quotes additionally remove backslashes before double quotes. Keeping that
/// context on each frame avoids treating escape depth as a sufficient quoting contract.
#[derive(Clone, Copy)]
struct BacktickFrame {
    double_quoted: bool,
}

impl BacktickFrame {
    /// Preserve a literal inner source string through this outer quote-removal stage.
    fn encode(self, source: &str) -> String {
        let mut encoded = String::with_capacity(source.len());
        for ch in source.chars() {
            if matches!(ch, '\\' | '$' | '`') || (self.double_quoted && ch == '"') {
                encoded.push('\\');
            }
            encoded.push(ch);
        }
        encoded
    }
}

/// A parser input plus the original byte range represented by each of its bytes.
///
/// Separate starts and ends matter after removing an escape: the byte after a marker can have
/// a discarded preceding backslash, which must not become part of the marker's original span.
struct Source {
    text: String,
    origins: Vec<Range<usize>>,
    backticks: Vec<BacktickFrame>,
}

impl Source {
    /// Map a nonempty parser node to the original bytes, without claiming contiguity.
    fn original_range(&self, range: Range<usize>) -> Range<usize> {
        self.origins[range.start].start..self.origins[range.end - 1].end
    }

    /// Decode exactly one backtick interior while preserving the source map.
    ///
    /// Command/word/quote/heredoc classification stays in tree-sitter. This only removes the
    /// backslashes Bash consumes before that next parse, including physical continuations.
    fn backtick_interior(&self, range: Range<usize>, frame: BacktickFrame) -> Self {
        let bytes = self.text.as_bytes();
        let mut decoded = Vec::with_capacity(range.len());
        let mut origins = Vec::with_capacity(range.len());
        let mut at = range.start;
        while at < range.end {
            if bytes[at] == b'\\' && at + 1 < range.end {
                let next = bytes[at + 1];
                if next == b'\n' {
                    at += 2;
                    continue;
                }
                if matches!(next, b'$' | b'`' | b'\\') || (frame.double_quoted && next == b'"') {
                    at += 1;
                }
            }
            decoded.push(bytes[at]);
            origins.push(self.origins[at].clone());
            at += 1;
        }
        let mut backticks = self.backticks.clone();
        backticks.push(frame);
        Self {
            // Removing only ASCII escape bytes cannot invalidate UTF-8.
            text: String::from_utf8(decoded).expect("backtick decoding preserves UTF-8"),
            origins,
            backticks,
        }
    }
}

/// Recover safe targets and reject any discrepancy with the existing literal marker slots.
/// The first `wanted` marker found also gets the words of its command.
fn marker_spans(field: &str, text: &str, wanted: Option<&str>) -> Result<Vec<Marker>, String> {
    if text.contains('\0') {
        return Err(format!("{field}: command source contains NUL"));
    }
    // The literal oracle also catches split spellings such as `\{cwd\}` or `'{c'wd'}'`.
    // Its own syntax errors remain the caller's existing shape-validation responsibility.
    // Every supported quote-removal stage only removes bytes. It cannot
    // synthesize either brace, so this bypass does not guess escape depth.
    if !text.contains('{') || !text.contains('}') {
        return Ok(Vec::new());
    }
    let literal = shell_words::split(text).unwrap_or_default();
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_bash::LANGUAGE.into())
        .map_err(|err| format!("{field}: cannot load Bash placeholder parser: {err}"))?;
    let mut pending = vec![Source {
        text: text.to_owned(),
        origins: (0..text.len()).map(|at| at..at + 1).collect(),
        backticks: Vec::new(),
    }];
    let mut markers = Vec::new();
    let mut wanted = wanted;
    let mut comments = Vec::new();
    let mut invalid_syntax = false;
    let mut literal_marker = false;
    while let Some(source) = pending.pop() {
        // Every backtick reparse has its own quote-removal stage. Inspect
        // that stage's literal words too: a glued escaped marker may only
        // become visible here, while only root slots authorize replacement.
        let stage_words = shell_words::split(&source.text).unwrap_or_default();
        for name in shell_placeholders() {
            for word in &stage_words {
                if word.contains(name) {
                    literal_marker = true;
                    if word != name {
                        return Err(placement_error(field, name));
                    }
                }
            }
        }
        let tree = parser
            .parse(&source.text, None)
            .ok_or_else(|| format!("{field}: cannot parse Bash placeholder placement"))?;
        // A cursor avoids a Rust call frame per nested command. Backtick interiors are the
        // only transformed inputs and are reparsed separately, never walked undecoded.
        let mut cursor = tree.root_node().walk();
        loop {
            let node = cursor.node();
            let range = node.byte_range();
            let raw = &source.text[range.clone()];
            let mut descend = true;
            if node.kind() == "command_substitution"
                && (raw.starts_with('`') || raw.starts_with("$`"))
            {
                // Error recovery may supply a missing closing delimiter. An opaque subtree
                // still needs real boundaries before any decoded children can certify spans.
                if !raw.ends_with('`')
                    || node
                        .child_count()
                        .checked_sub(1)
                        .and_then(|at| node.child(at))
                        .is_none_or(|last| last.is_missing() || last.kind() != "`")
                {
                    invalid_syntax = true;
                } else {
                    let frame = BacktickFrame {
                        double_quoted: inside_double_quotes(node),
                    };
                    let prefix = if raw.starts_with("$`") { 2 } else { 1 };
                    pending
                        .push(source.backtick_interior(range.start + prefix..range.end - 1, frame));
                }
                descend = false;
            } else if node.is_error() || node.is_missing() {
                invalid_syntax = true;
            } else if node.kind() == "comment" && !range.is_empty() {
                comments.push(source.original_range(range));
                descend = false;
            } else if is_argument(node, &cursor)
                && let Some(name) = shell_placeholders().find(|&marker| raw == marker)
            {
                let original = source.original_range(range);
                if &text[original.clone()] != name {
                    return Err(placement_error(field, name));
                }
                markers.push(Marker {
                    range: original,
                    name,
                    backticks: source.backticks.clone(),
                    command: wanted
                        .take_if(|wanted| *wanted == name)
                        .map(|_| command_words(node, &source.text)),
                });
                descend = false;
            }
            if descend && cursor.goto_first_child() {
                continue;
            }
            loop {
                if cursor.goto_next_sibling() {
                    break;
                }
                if !cursor.goto_parent() {
                    break;
                }
            }
            if cursor.node() == tree.root_node() {
                break;
            }
        }
    }
    markers.sort_by_key(|marker| marker.range.start);
    // Braces alone are not markers, and established comments remain inert.
    // Unknown grammar must not reject an otherwise untouched marker-free
    // program merely because discovery parsed it to inspect a backtick stage.
    let raw_marker = shell_placeholders().any(|name| {
        text.match_indices(name).any(|(at, _)| {
            !comments
                .iter()
                .any(|comment| comment.start <= at && at + name.len() <= comment.end)
        })
    });
    if invalid_syntax && (literal_marker || raw_marker || !markers.is_empty()) {
        return Err(format!(
            "{field}: cannot establish Bash placeholder placement; write each placeholder unquoted as its own word"
        ));
    }
    for name in shell_placeholders() {
        let literal_count = literal.iter().filter(|word| word.as_str() == name).count();
        if markers.iter().filter(|marker| marker.name == name).count() != literal_count {
            return Err(placement_error(field, name));
        }
        for (at, _) in text.match_indices(name) {
            let range = at..at + name.len();
            if !markers.iter().any(|marker| marker.range == range)
                && !comments
                    .iter()
                    .any(|comment| comment.start <= range.start && range.end <= comment.end)
            {
                return Err(placement_error(field, name));
            }
        }
    }
    Ok(markers)
}

/// Distinguish argument fields from superficially similar words in expressions and redirects.
fn is_argument(node: tree_sitter::Node<'_>, cursor: &tree_sitter::TreeCursor<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    (cursor.field_name() == Some("argument")
        && matches!(parent.kind(), "command" | "heredoc_redirect"))
        || (node.kind() == "command_name" && parent.kind() == "command")
}

/// Collect the words of the simple command an argument node belongs to.
///
/// Bash allows a redirection anywhere in a command, but the grammar hangs redirections beside
/// the command and gives them the words that follow: in `agent {cwd} 2>log --flag`, `--flag` is
/// a second "destination", and after a heredoc's `<<EOF` it is the redirection's argument.
fn command_words(argument: tree_sitter::Node<'_>, source: &str) -> Vec<String> {
    let parent = argument.parent();
    let command = parent.filter(|node| node.kind() == "command");
    let redirected = parent
        .and_then(|node| node.parent())
        .filter(|node| node.kind() == "redirected_statement");
    let command = command.or_else(|| {
        redirected
            .and_then(|statement| statement.child_by_field_name("body"))
            .filter(|body| body.kind() == "command")
    });
    let Some(command) = command else {
        return Vec::new();
    };
    let mut nodes = children_in_fields(command, &["name", "argument"]);
    for redirect in redirected
        .map(|statement| children_in_fields(statement, &["redirect"]))
        .unwrap_or_default()
    {
        nodes.extend(children_in_fields(redirect, &["argument"]));
        // The first destination is the file itself.
        nodes.extend(
            children_in_fields(redirect, &["destination"])
                .into_iter()
                .skip(1),
        );
    }
    // The grammar splits `$"…"` into two arguments. Nothing between two nodes means one word.
    let mut words: Vec<Vec<tree_sitter::Node<'_>>> = Vec::new();
    for node in nodes {
        match words.last_mut() {
            Some(word) if word.last().map(|last| last.end_byte()) == Some(node.start_byte()) => {
                word.push(node);
            }
            _ => words.push(vec![node]),
        }
    }
    words.iter().map(|word| unquoted(word, source)).collect()
}

/// One command word with its quotes removed, or its source spelling if it isn't a single literal.
///
/// `shell_words` knows only the POSIX quotes. Bash's `$'…'` and `$"…"` are rewritten to those
/// first, because it would otherwise leave their `$` in the word and hide an option spelled that
/// way.
fn unquoted(word: &[tree_sitter::Node<'_>], source: &str) -> String {
    let mut parts = Vec::new();
    for &node in word {
        let node = match node.kind() {
            "command_name" => node.child(0).unwrap_or(node),
            _ => node,
        };
        match node.kind() {
            "concatenation" => parts.extend(node.children(&mut node.walk())),
            _ => parts.push(node),
        }
    }
    let mut posix = String::new();
    for (at, part) in parts.iter().enumerate() {
        let raw = &source[part.byte_range()];
        let before_string = parts
            .get(at + 1)
            .is_some_and(|next| next.kind() == "string");
        match part.kind() {
            "ansi_c_string" => posix.push_str(&shell_quote(&ansi_c_decoded(raw))),
            "translated_string" => posix.push_str(raw.trim_start_matches('$')),
            _ if raw == "$" && before_string => {}
            _ => posix.push_str(raw),
        }
    }
    match shell_words::split(&posix).as_deref() {
        Ok([word]) => word.clone(),
        _ => word.iter().map(|node| &source[node.byte_range()]).collect(),
    }
}

/// What Bash passes for a whole `$'…'` string (its manual, "ANSI-C Quoting"). The control
/// characters spelled `\cx` stay as written, since no option name has one.
fn ansi_c_decoded(raw: &str) -> String {
    let body = raw
        .strip_prefix("$'")
        .and_then(|raw| raw.strip_suffix('\''))
        .unwrap_or(raw);
    let mut decoded = Vec::new();
    let mut rest = body.as_bytes();
    while let [byte, after @ ..] = rest {
        rest = after;
        let (b'\\', [escape, after @ ..]) = (*byte, rest) else {
            decoded.push(*byte);
            continue;
        };
        rest = after;
        let digits = match escape {
            b'0'..=b'7' => Some((&body.as_bytes()[body.len() - after.len() - 1..], 8, 3)),
            b'x' => Some((after, 16, 2)),
            b'u' => Some((after, 16, 4)),
            b'U' => Some((after, 16, 8)),
            _ => None,
        };
        let value = match (digits, escape) {
            (Some((digits, radix, most)), _) => {
                let (number, after) = leading_number(digits, radix, most);
                rest = after;
                number
            }
            (None, b'a') => Some(0x07),
            (None, b'b') => Some(0x08),
            (None, b'e' | b'E') => Some(0x1b),
            (None, b'f') => Some(0x0c),
            (None, b'n') => Some(0x0a),
            (None, b'r') => Some(0x0d),
            (None, b't') => Some(0x09),
            (None, b'v') => Some(0x0b),
            (None, b'\\' | b'\'' | b'"' | b'?') => Some(u32::from(*escape)),
            (None, _) => None,
        };
        match (value, escape) {
            // An argument can't hold a NUL, so Bash ends the string there.
            (Some(0), _) => break,
            (Some(value), b'u' | b'U') => decoded.extend(
                char::from_u32(value)
                    .unwrap_or(char::REPLACEMENT_CHARACTER)
                    .to_string()
                    .bytes(),
            ),
            (Some(value), _) => decoded.push(value as u8),
            (None, _) => decoded.extend([b'\\', *escape]),
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

/// The number in the first `most` digits at most, and what follows it. Without a digit there is
/// no number, and Bash keeps the escape as it was written.
fn leading_number(bytes: &[u8], radix: u32, most: usize) -> (Option<u32>, &[u8]) {
    let length = bytes
        .iter()
        .take(most)
        .take_while(|digit| char::from(**digit).is_digit(radix))
        .count();
    let (digits, after) = bytes.split_at(length);
    let number = std::str::from_utf8(digits)
        .ok()
        .and_then(|digits| u32::from_str_radix(digits, radix).ok());
    (number, after)
}

/// A node's direct children under any of `fields`, in source order.
fn children_in_fields<'tree>(
    node: tree_sitter::Node<'tree>,
    fields: &[&str],
) -> Vec<tree_sitter::Node<'tree>> {
    let mut cursor = node.walk();
    let mut found = Vec::new();
    let mut more = cursor.goto_first_child();
    while more {
        if cursor
            .field_name()
            .is_some_and(|field| fields.contains(&field))
        {
            found.push(cursor.node());
        }
        more = cursor.goto_next_sibling();
    }
    found
}

/// Find the quoting stage containing a backtick, stopping at a fresh shell grammar scope.
fn inside_double_quotes(node: tree_sitter::Node<'_>) -> bool {
    let mut ancestor = node.parent();
    while let Some(parent) = ancestor {
        match parent.kind() {
            "string" => return true,
            "command_substitution" | "process_substitution" | "heredoc_body" => return false,
            _ => ancestor = parent.parent(),
        }
    }
    false
}

/// Keep all placement failures actionable, including alternate quoted/escaped spellings.
fn placement_error(field: &str, marker: &str) -> String {
    format!("{field}: write {marker} unquoted as its own word")
}

#[cfg(test)]
mod tests {
    use super::{
        BacktickFrame, Source, command_holding, marker_spans, render_command,
        validate_command_placeholders,
    };
    use crate::text::shell_quote;

    /// Command text saved before the Antigravity compiler marker existed
    /// keeps the word byte for byte, including when the author quoted it.
    #[test]
    fn command_preserves_the_antigravity_trust_spelling_as_literal() {
        let source = "printf '%s\\n' {antigravity:trusted-cwd} '{antigravity:trusted-cwd}'";
        assert_eq!(
            render_command("command", source, |word| panic!(
                "unexpected marker: {word}"
            ))
            .unwrap(),
            source
        );
    }

    /// Shell rendering must preserve all non-marker bytes, including multibyte offsets and
    /// comments; reconstructing source from argv would silently change these programs.
    #[farhelm_testtrace::test]
    fn original_bytes_survive_and_values_are_not_rescanned() {
        let source = "écho $HOME \\\n{cwd}\n# {cwd} stays a comment\nagent {farhelm_args} ; cat <<EOF\nplain body\nEOF\n";
        let rendered = render_command("command", source, |marker| {
            Ok(match marker {
                "{cwd}" => vec!["a'{cwd}$`\\\n".to_owned()],
                "{farhelm_args}" => vec![String::new(), "--hook".to_owned()],
                _ => panic!("unexpected marker"),
            })
        })
        .unwrap();
        assert_eq!(
            rendered,
            "écho $HOME \\\n'a'\\''{cwd}$`\\\n'\n# {cwd} stays a comment\nagent '' '--hook' ; cat <<EOF\nplain body\nEOF\n"
        );
        assert_eq!(
            render_command("command", "agent {farhelm_args}", |_| Ok(vec![])).unwrap(),
            "agent "
        );
        assert_eq!(
            render_command("command", "agent {cwd} {cwd}", |_| Ok(vec![
                "two words".into()
            ]))
            .unwrap(),
            "agent 'two words' 'two words'"
        );
    }

    /// Quoting is safe only in real argument positions. A heredoc is especially important:
    /// single quotes in its body do not protect an inserted dollar-command substitution.
    #[farhelm_testtrace::test]
    fn quoted_glued_escaped_and_nonargument_markers_are_refused() {
        for source in [
            "agent '{cwd}'",
            "agent \"{cwd}\"",
            "agent $'{cwd}'",
            "agent $\"{cwd}\"",
            "agent \\{cwd\\}",
            "agent '{c'wd'}'",
            "printf '%s' pre'{c'wd'}'",
            "printf '%s' \\{cwd\\}/child",
            "agent {cwd} pre'{c'wd'}'",
            "agent {cwd} \\{cwd\\}/child",
            r": ` printf '%s' pre\\{cwd\\}/child `",
            r"printf '%s' {cwd} ; : ` printf '%s' pre\\{cwd\\}/child `",
            r": ` : \` printf '%s' pre\\\\{cwd\\\\}/child \` `",
            "agent x{cwd}",
            "agent {cwd}/child",
            "agent {cwd}''",
            "agent {cwd};",
            "agent $(printf x) --dir={cwd}",
            "cat <<EOF\n{cwd}\nEOF\n",
            "cat <<'{cwd}'\nbody\n{cwd}\n",
            "x={cwd} agent",
            "cat > {cwd}",
            "case x in {cwd} ) : ;; esac",
        ] {
            let error = validate_command_placeholders("command", source).expect_err(source);
            assert!(
                error.contains("unquoted as its own word"),
                "{source:?}: {error}"
            );
        }
    }

    /// Unrelated shell constructs cannot become a blanket rejection class. Nested markers
    /// still obey the unchanged literal whole-element slots used by the other launch phases.
    #[farhelm_testtrace::test]
    fn substitutions_and_unrelated_heredocs_keep_their_real_word_contexts() {
        for source in [
            "agent $(printf x) {cwd}",
            "echo $( agent {cwd} )",
            "echo $(case x in x) agent {cwd} ;; esac)",
            "echo $(cat <<EOF\n)\nEOF\nagent {cwd}\n)",
            "cat <<EOF {cwd}\nbody\nEOF\n",
            "cat <<EOF\nbody\nEOF\nagent {cwd}",
            "echo >( agent {cwd} )",
            ": ` printf '%s' {cwd} `",
            r": ` : \` printf '%s' {cwd} \` `",
        ] {
            validate_command_placeholders("command", source)
                .unwrap_or_else(|error| panic!("{source:?}: {error}"));
        }
        // Bash recognizes this argument, but shell_words has no whole marker slot to fill.
        assert!(validate_command_placeholders("command", "echo $(agent {cwd})").is_err());
    }

    /// An option counts only when Bash gives it to the program that gets Farhelm's arguments.
    /// Splitting the text on spaces gets this wrong both ways: it glues a `;` to the option
    /// before it and drops the newline that starts another command.
    ///
    /// Spec: the words of the marker's own simple command, unquoted, wherever its redirections
    /// are, and none of the words of the commands around it.
    #[farhelm_testtrace::test]
    fn only_the_markers_own_command_is_read() {
        let agent = |words: &[&str]| -> Option<Vec<String>> {
            Some(words.iter().map(|word| word.to_string()).collect())
        };
        for source in [
            "A=1 agent {cwd} --flag",
            "agent {cwd} --flag; :",
            "agent {cwd} \\\n  --\"flag\"",
            "'agent' {cwd} 2>log --flag",
            "agent {cwd} <<EOF --flag\n--body\nEOF\n",
            "agent <<EOF {cwd} --flag\n--body\nEOF\n",
            "echo $( agent {cwd} --flag )",
            ": ` agent {cwd} --flag `",
        ] {
            assert_eq!(
                command_holding(source, "{cwd}"),
                agent(&["agent", "{cwd}", "--flag"]),
                "{source:?}"
            );
        }
        for source in [
            "agent {cwd}\necho --flag",
            "agent --flag & agent {cwd}",
            "echo --flag | agent {cwd} && echo --flag",
            "agent {cwd} # --flag",
        ] {
            assert_eq!(
                command_holding(source, "{cwd}"),
                agent(&["agent", "{cwd}"]),
                "{source:?}"
            );
        }
        // One word stays one word, so an option inside it isn't taken for an option.
        assert_eq!(
            command_holding("env -- agent \"$X --flag\" {cwd}", "{cwd}"),
            agent(&["env", "--", "agent", "$X --flag", "{cwd}"])
        );
        assert_eq!(command_holding("agent --flag", "{cwd}"), None);
        assert_eq!(command_holding("agent '{cwd}'", "{cwd}"), None);
    }

    /// Bash has two quote styles of its own, and an option written in one must be recognized: a
    /// missed `--leader` makes Farhelm add its opposite, which Grok refuses to start with.
    ///
    /// Spec: `$'…'` is decoded as Bash does, alone or glued to other text, and `$"…"` reads
    /// like `"…"`. Each expectation is what Bash 5.2's `printf %s` gave for that word.
    #[farhelm_testtrace::test]
    fn bashs_own_quotes_are_removed_too() {
        for (word, expected) in [
            ("$'--flag'", "--flag"),
            ("$\"--flag\"", "--flag"),
            ("--$'fl'ag$\"=x\"", "--flag=x"),
            (r"$'\x2d\055\u002dflag'", "---flag"),
            (r"$'a\n\\\?'", "a\n\\?"),
            (r"$'\q\xzz'", r"\q\xzz"),
            (r"$'--flag\0rest'", "--flag"),
            ("$''", ""),
            ("\"$'--flag'\"", "$'--flag'"),
        ] {
            assert_eq!(
                command_holding(&format!("agent {word} {{cwd}}"), "{cwd}"),
                Some(vec!["agent".into(), expected.into(), "{cwd}".into()]),
                "{word}"
            );
        }
        assert_eq!(
            command_holding("$'agent' {cwd}", "{cwd}"),
            Some(vec!["agent".into(), "{cwd}".into()])
        );
    }

    /// Every save and launch of a command checks its placeholders, and a command may repeat one
    /// as often as it likes. Collecting the command's words for each of them took memory with the
    /// square of their number, gigabytes for a command that fits in a few dozen kilobytes.
    ///
    /// Spec: the check keeps no words, and reading one marker's command keeps them once.
    #[farhelm_testtrace::test]
    fn repeated_placeholders_do_not_multiply_the_words_kept() {
        let source = format!("agent{}", " {cwd}".repeat(200));
        let kept = |wanted| -> usize {
            let markers = marker_spans("command", &source, wanted).unwrap();
            assert_eq!(markers.len(), 200);
            markers
                .iter()
                .filter_map(|marker| marker.command.as_ref())
                .map(Vec::len)
                .sum()
        };
        assert_eq!(kept(None), 0);
        assert_eq!(kept(Some("{cwd}")), 201);
    }

    /// Marker-free source must not acquire a new grammar gate, while NUL can never be sent
    /// in bash's -c argument even when a literal parser would discard it as a comment.
    #[farhelm_testtrace::test]
    fn marker_free_source_has_no_new_grammar_gate_but_rejects_nul() {
        for source in [
            "cat <<EOF\n$(x)\nEOF\n",
            "syntax ' not even parsed",
            "syntax ' { not even parsed }",
            "; { }\n# {cwd} remains a comment",
            "écho ~ $VAR | cat >out &",
        ] {
            assert_eq!(
                render_command("command", source, |_| panic!("no marker")).unwrap(),
                source
            );
        }
        assert!(
            validate_command_placeholders("command", "agent # hidden\0")
                .unwrap_err()
                .contains("NUL")
        );
        assert!(
            render_command("command", "agent {cwd}", |_| Ok(vec!["bad\0value".into()]))
                .unwrap_err()
                .contains("NUL")
        );
    }

    /// The actual innermost Bash command must receive hostile values byte for byte. Its
    /// output goes directly to stderr so command-substitution trimming and field splitting
    /// cannot hide damage. Each case owns its child process and changes no test environment.
    #[farhelm_testtrace::test]
    fn real_bash_keeps_replacements_literal_through_backtick_stages() {
        for source in [
            "printf '%s' {cwd} >&2",
            ": $( printf '%s' {cwd} >&2 )",
            ": ` printf '%s' {cwd} >&2 `",
            r": ` : \` printf '%s' {cwd} >&2 \` `",
        ] {
            for value in [
                "",
                "a b",
                "quote'\"",
                "$(printf injected)",
                "`printf injected`",
                "back\\slash",
                "line\nbreak\n",
                "{cwd}",
            ] {
                let rendered =
                    render_command("command", source, |_| Ok(vec![value.to_owned()])).unwrap();
                let output = std::process::Command::new("bash")
                    .args(["-c", &rendered])
                    .output()
                    .unwrap();
                assert!(output.status.success(), "{source:?}: {:?}", output.stderr);
                assert!(output.stdout.is_empty(), "{source:?}: {:?}", output.stdout);
                assert_eq!(
                    output.stderr,
                    value.as_bytes(),
                    "source={source:?}, rendered={rendered:?}"
                );
            }
        }
    }

    /// An enclosing double-quoted string changes backtick quote removal. Such a marker is
    /// outside the current literal-slot contract, but the private codec must still describe
    /// that parsing stage correctly rather than depend on an unreachable-context assumption.
    #[farhelm_testtrace::test]
    fn real_bash_confirms_double_quoted_backtick_codec() {
        let frame = BacktickFrame {
            double_quoted: true,
        };
        assert!(
            validate_command_placeholders("command", ": \"` printf '%s' {cwd} >&2 `\"").is_err()
        );
        for value in [
            "quote'\"",
            "back\\\"slash",
            "$(printf injected)",
            "`printf injected`",
            "line\n\\\nbreak\n",
        ] {
            let inner = format!("printf '%s' {} >&2", shell_quote(value));
            let encoded = frame.encode(&inner);
            let source = Source {
                origins: (0..encoded.len()).map(|at| at..at + 1).collect(),
                text: encoded,
                backticks: Vec::new(),
            };
            let decoded = source.backtick_interior(0..source.text.len(), frame);
            assert_eq!(decoded.text, inner);
            let program = format!(": \"` {} `\"", source.text);
            let output = std::process::Command::new("bash")
                .args(["-c", &program])
                .output()
                .unwrap();
            assert!(output.status.success(), "{program:?}: {:?}", output.stderr);
            assert!(output.stdout.is_empty(), "{program:?}: {:?}", output.stdout);
            assert_eq!(output.stderr, value.as_bytes(), "{program:?}");
        }
    }
}

# layout_lines strips a lone trailing carriage return instead of escaping it

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd

## TLDR

A lone trailing carriage return at the end of a tool title or permission command is silently stripped instead of shown
as an escape before you click Allow (borderline `highest`/`other`: if hiding a lone EOF `\r` does not cross the
approval-integrity boundary, move to `other`).

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### layout_lines silently strips a lone trailing CR at end of text instead of keeping it to be escaped

Reviewer record `perm-whole-action/l1` (finding, log line 11); location: `crates/farhelm-proto/src/direct_agent.rs:917`.

Revision: upgraded lead l1 to confirmed finding after verifying `layout_lines` in
`crates/farhelm-proto/src/direct_agent.rs:917-930` and all callers across
`crates/gui/farhelm-gui/src/direct_agent/view.rs` and `transcript.rs` at HEAD
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`. Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd (confirmed
unchanged at HEAD ed4d8a9e425a8ac22f1a643d9286606d8dddab8b; originally moved from
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs` in `a841ca62` and now also shared by `diff_as_drawn`) Suggested
bucket: highest (uncertainty: borderline between `other` and `highest`; surfaced as `highest` per
`review_feedback_queue/AGENTS.md` "Priority buckets". What would move it to `other`: if hiding a lone trailing `\r` byte
at EOF in a permission request's title, command body, or diff—making `"foo" -> "foo\r"` render as zero changed lines—is
judged not to cross the security/data-loss boundary; what keeps it `highest` is that `R-07RYQ` / `R-TVR0D` is a security
escaping rule for untrusted agent text and a diff injecting a raw `\r` byte at EOF in a script/config file appears
completely empty in the ask bar before Allow) Confidence: confirmed (direct source inspection of `layout_lines` and
`raw_lines` at `crates/farhelm-proto/src/direct_agent.rs:917-930`) proposed_drop: none possible_cover: none Caveats:
Only affects a lone `\r` at the very end of `text` with no following `\n` (a lone `\r` in the middle of a line is
preserved and escaped; `\r\n` is intentionally treated as a line break per R-BGGMT). Pre-existed in
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs` before `a841ca62` moved it into `farhelm-proto` and tied
`diff_as_drawn` to it. TLDR: A lone carriage return (`\r`) at the very end of a permission request title, command body,
diff, or reply (not followed by `\n`) is silently stripped instead of displayed escaped. In a permission diff that adds
or removes a trailing `\r` on the final line without a newline, the ask bar shows no diff change at all. Details: In
`crates/farhelm-proto/src/direct_agent.rs:913-930` (moved from GUI `transcript.rs` in `a841ca62`, source.patch:110-127):

```rust
pub fn layout_lines(text: &str) -> Vec<String> {
    raw_lines(text)
        .into_iter()
        .map(|line| expand_tabs(line.strip_suffix('\r').unwrap_or(line)))
        .collect()
}

fn raw_lines(text: &str) -> Vec<&str> {
    text.strip_suffix('\n')
        .unwrap_or(text)
        .split('\n')
        .collect()
}
```

Because `raw_lines` strips an optional trailing `\n` and splits on `\n`, the last element of the returned `Vec` has lost
the distinction between having ended in `\r\n` vs ending in a lone `\r` at EOF. Calling `line.strip_suffix('\r')`
unconditionally on every line strips a lone trailing `\r` when there was no `\n` after it.

- Violates `layout_lines`'s own docstring
  (`"split at line breaks (a \r\n counts as one)... A lone \r and every other control character stay, to be escaped"`).
- Violates `CONTRACT/security.md`, `R-07RYQ` and `CONTRACT/direct-agents.md`, `R-TVR0D` (every control character other
  than layout breaks/tabs must be shown escaped, including in `ask_bar`'s title `view.rs:3299` and `detail_rows`
  `transcript.rs:1170-1176`).
- In `ToolBody::Diff` (`transcript.rs:1170-1174`), `old_text = Some("KEY=val")` and `new_text = "KEY=val\r"` both map to
  `layout_lines = ["KEY=val"]`, so `changed_region` is empty and the ask bar draws no diff lines at all.

How to verify: `assert_eq!(layout_lines("a\r"), ["a\r"])` fails today (returns `["a"]`).

Fix: Build `layout_lines` on `exact_lines(text)` and strip `"\r\n"` or `"\n"` only when the line actually ended with
`\n`: `let line = line.strip_suffix("\r\n").or_else(|| line.strip_suffix('\n')).unwrap_or(line); expand_tabs(line)`.
Because `exact_lines` has the exact same line count and indexing as `raw_lines`, `diff_as_drawn` remains aligned (and
note R-BGGMT: if protocol 103 has not shipped yet, fix before shipping; otherwise changing `layout_lines` affects
`diff_as_drawn` and bumps protocol per R-BGGMT).

### Corroborating record: layout_lines silently strips a lone trailing CR (\r) from tool titles and permission ask-bar commands instead of escaping it

Reviewer record `perm-ui-input/f2` (finding, log line 10); location: `crates/farhelm-proto/src/direct_agent.rs:917`.

Turn 2 cross-check of commit e5a5787cffc4c01c6dbac2f22acd32ad28b482a3 against perm-whole-action's layout_lines
trailing-CR observation (perm-whole-action/f7 & l1).

Reviewed commit: e5a5787cffc4c01c6dbac2f22acd32ad28b482a3 (still present at ed4d8a9e425a8ac22f1a643d9286606d8dddab8b)
Suggested bucket: highest (uncertainty noted: silently stripping a control character from an approved permission
command/title violates R-TVR0D/R-07RYQ/R-N40W8 in a destructive confirmation — e.g., concealing a CR byte in a command
argument or CR-suffixed filename, or making a retitling mismatch between 'cmd\r' and 'cmd' render identically — so
bucketed highest under the unattended uncertainty rule; moves to high or other if a lone trailing CR with no hidden text
following it is judged not to create a security or data-loss route) Confidence: confirmed proposed_drop: none
possible_cover: Shared root cause with perm-whole-action's layout_lines trailing-CR finding (perm-whole-action/f7 & l1);
deduplicate with perm-whole-action at recording time while keeping the drawer/ask-bar title consequence. Caveats: Only a
lone trailing '\r' (at the very end of the string, with no following '\n') is stripped; a lone '\r' in the middle of a
line (e.g. 'a\rb') is preserved and escaped as <U+000D>, and a '\r\n' CRLF pair is legitimately treated as a line break.
TLDR: A tool call or permission request whose command or title ends with a bare carriage-return character (\r) has that
character silently removed in both the transcript drawer and the permission ask bar instead of showing it escaped as
<U+000D>, so an action ending in a hidden control byte looks identical to a clean one. Details: In
crates/farhelm-proto/src/direct_agent.rs:917-930 (HEAD ed4d8a9e425a8ac22f1a643d9286606d8dddab8b), layout_lines() splits
text via raw_lines() (which strips one trailing '\n' and splits on '\n') and then strips a trailing '\r' from EVERY
resulting line via line.strip_suffix('\r').unwrap_or(line) — including the final line even when the original string did
NOT end with '\n'. This directly contradicts its own doc comment at line 915 ('A lone \r and every other control
character stay, to be escaped').

Commit e5a5787cffc4c01c6dbac2f22acd32ad28b482a3 wires layout_lines() to display tool call titles in the drawer
(crates/gui/farhelm-gui/src/direct_agent/transcript.rs:971, Item::Tool, and line 994, Item::Permission), and the ask bar
uses layout_lines() for both ask.title (crates/gui/farhelm-gui/src/direct_agent/view.rs:3299) and ToolBody::Text in
detail_rows (transcript.rs:1176), which is also where acp.rs:2694 places a call's own title when a permission request
retitles it. Consequently:

1. A tool call or permission request titled 'rm -rf foo\r' or 'make\nrm -rf build\r' renders as 'rm -rf foo' or 'make' /
   'rm -rf build' in both the drawer and the ask bar, silently dropping the lone '\r' instead of escaping it as <U+000D>
   (violating R-TVR0D, R-07RYQ, R-67S0N, and R-N40W8).
2. If a tool_call has title 'rm -rf foo\r' and a permission request retitles it to 'rm -rf foo', acp.rs:2692 detects own
   != asked and prepends own to details.body, but layout_lines strips the trailing '\r' so the ask bar displays 'rm -rf
   foo' twice with no indication of the CR byte.

How to verify: Source inspection of crates/farhelm-proto/src/direct_agent.rs:917-930, transcript.rs:971, 994, 1176,
view.rs:3299, acp.rs:2690-2711; layout_lines("echo ok\r") returns vec!["echo ok"] instead of vec!["echo ok\r"]. Fix: In
layout_lines() (crates/farhelm-proto/src/direct_agent.rs:917-930), strip '\r' only from lines that were actually
terminated by '\n' (for example, split with split_inclusive('\n') or track whether the final segment had a trailing
'\n'), so '\r\n' still counts as a line break while a lone trailing '\r' stays in the line for HostText escaping.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-whole-action/l1` (finding), group `perm-whole-action`, findings log line 11
- `perm-ui-input/f2` (finding, duplicate), group `perm-ui-input`, findings log line 10

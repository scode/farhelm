# Recalling or putting back a spaced agent command leaves bidi and invisible characters unescaped in the prompt editor

Reviewed commit: 53c1ba6cd25e4b6e9cbed97ff9ceebaa4ba09d73

## TLDR

When a directly integrated agent advertises a slash command whose name contains a space (or line/paragraph separator)
along with hidden or direction-reordering characters (such as `/model <RLO>evil`, `/review <RLO>pr`, or
`/clear<U+2028>x`), recalling that prompt from history or having Farhelm put it back after a reconnect inserts those
hidden characters raw and unseen into the prompt editor instead of showing their `<U+XXXX>` escapes. An agent command
with an unsafe character before a space also fails to match on resend and goes out as literal `<U+XXXX>` text.

## Details

Bucket: `highest`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Partial overlap / `possible_cover`: Part 2 (multi-word `put_back` splitting at the first whitespace) overlaps existing
`trailing-slash-hidden-recall.md` (planned in `plans/queue/prompt-history-drafts.md` PR 01). Recorded separately in
`highest` because commit `8c595999` introduced a new unescaped `Query::Choices` early-return path in `slash::put_back`
(`slash.rs:579-586`) and `put_back_draft` (`slash.rs:607-613`), and this finding also surfaces `U+2028`/`U+2029` and
leading-space splitting plus the unsafe-character-before-space resend mismatch, none of which
`trailing-slash-hidden-recall.md` or PR 01's pre-`8c595999` scope explicitly name.

### Recalling or putting back a spaced agent command leaves bidi and invisible characters unescaped in the prompt editor

Reviewer record `slash-command-submission/l1` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:570-599`.

Reviewed commit: 53c1ba6cd25e4b6e9cbed97ff9ceebaa4ba09d73, 8c595999f90278e8895593d748608662a7dd3e05 (verified at
eb65f30ac97ace103892d916d4adaabb1ef9858b) Suggested bucket: highest (security spoofing boundary R-TVR0D/R-07RYQ/R-3K9DF
for untrusted agent text in the prompt editor; note uncertainty: if hidden bidi/invisible characters entering the editor
only after a prior send of that command are judged UX degradation rather than security impact, triage may lower this to
high) Confidence: confirmed proposed_drop: none possible_cover: none TLDR: When a directly integrated agent advertises a
slash command whose name contains a space (or line/paragraph separator) along with hidden or direction-reordering
characters (such as `/model <RLO>evil`, `/review <RLO>pr`, or `/clear<U+2028>x`), recalling that prompt from history or
having Farhelm put it back after a reconnect inserts those hidden characters raw and unseen into the prompt editor
instead of showing their `<U+XXXX>` escapes. An agent command with an unsafe character before a space also fails to
match on resend and goes out as literal `<U+XXXX>` text. Details: Agent command names (`CommandInfo.name`) only pass
`check_id` / `fits_stream_id` (`crates/farhelm-proto/src/direct_agent.rs:685-687`,
`crates/farhelm-supervisor/src/direct_agent/transcript.rs:108-118`), which rejects Unicode control characters and caps
length at 256 bytes, so spaces, leading spaces, U+2028/U+2029 (whitespace and `is_presentation_unsafe`, not control),
and bidi/zero-width format characters (U+202E, U+200B, etc.) are all legal on the wire. Tab completion
(`Entry::completion`, `crates/gui/farhelm-gui/src/direct_agent/slash.rs:485-493`) escapes the entire `name` via
`farhelm_proto::text::escaped`, and `Completed::run` (`slash.rs:750-765`) sends the raw `/{name}` to the agent.

However, when that prompt is later recalled via prompt history (`DirectAgentView::history_entries`,
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2426-2455`) or put back into the editor after a disconnect
(`view.rs:3896-3905`), `slash::put_back` (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:570-599`) fails to escape
unsafe characters in three ways:

1. In commit `8c595999f90278e8895593d748608662a7dd3e05`, lines 579-586 add an early return for
   `matches!(query(prompt), Some(Query::Choices { .. }))` (e.g., `/model \u{202e}evil` or `/effort \u{202e}evil`) that
   returns `(prompt.to_owned(), Some(Completed { name: rest.to_owned(), spelled: prompt.to_owned(), restored: true }))`
   without checking `is_presentation_unsafe` or calling `escaped()` at all — even though it records all of `rest` as the
   command name. `put_back_draft` (`slash.rs:607-613`) inherits the same unescaped return for cleared drafts matching
   `Query::Choices`.
2. Lines 574-591 split `rest` only at the first `char::is_whitespace` (`word_end = rest.find(char::is_whitespace)`) and
   escape only `word`. Any advertised command with whitespace before or at an unsafe character — e.g.,
   `review \u{202e}pr`, a leading-space name ` \u{202e}evil` (hitting `word.is_empty()` at line 576), or
   `clear\u{2028}x` (since U+2028 and U+2029 satisfy `char::is_whitespace`, splitting stops at U+2028 so `word` is
   `"clear"` and `tail` starts with raw `\u{2028}`) — returns raw, unescaped bidi/invisible/separator characters
   directly into the editor.
3. Conversely, if an advertised command has an unsafe character before a space (e.g., `foo\u{202e} bar`),
   `put_back("/foo\u{202e} bar")` records only `name: "foo\u{202e}"` and `spelled: "/foo<U+202E>"`. On Enter,
   `Completed::run` (`slash.rs:752-758`) checks `meta.commands.iter().any(|command| command.name == self.name)`, which
   fails because the advertised name is `"foo\u{202e} bar"`, so it resends the escaped literal `"/foo<U+202E> bar"`
   instead of the raw command name.

This violates `R-TVR0D` (every piece of host or agent text in the surface is escaped) and `R-3K9DF` (a command name in a
prompt put back goes in escaped so the agent's invisible or direction-changing characters never sit there unseen). Note
that `R-67S0N` and `R-51AQN` currently phrase the put-back escaping around a leading `/word`, which should be reconciled
alongside the code fix to cover spaced command names.

How to verify: unit-test `slash::put_back("/model \u{202e}evil")`, `slash::put_back("/review \u{202e}pr")`,
`slash::put_back("/ \u{202e}evil")`, and `slash::put_back("/clear\u{2028}x")` (and GPUI recall/reattach tests with those
advertised commands) and observe that `shown` contains raw `\u{202e}` / `\u{2028}`.

Fix direction: In `put_back` (and `put_back_draft`), escape presentation-unsafe characters across the full command
prefix (at minimum, in the `Query::Choices` branch escape `rest` when `rest.chars().any(is_presentation_unsafe)` and set
`spelled` accordingly; more generally, match any advertised spaced command name or escape any presentation-unsafe
characters in the leading command / restored prompt while keeping `Completed.name` matching the raw advertised command,
or store the `Completed` record alongside sent/queued/restored prompts rather than trying to re-parse multi-word command
names from raw strings alone).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-command-submission/l1` (finding), group `slash-command-submission`, findings log line 2

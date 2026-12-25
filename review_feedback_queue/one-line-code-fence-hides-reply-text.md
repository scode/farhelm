# A code block fenced with tildes is read as Markdown

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Markdown allows a code block to be fenced with three or more tildes as well as with backticks, which is a usual way to
wrap text that itself contains backtick fences. The transcript doesn't know this form. It shows the tilde lines and
reads the code between them as Markdown, so characters of the code disappear from the screen and from copies.

## Details

Bucket: `high`. Part of the agent's answer disappears from the screen and from copies with no sign of it. How often the
shipped agent uses tildes is not known.

`ReplyBlocks::read` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`) knows only backticks. The tilde lines are
shown as written, and everything between them is read as Markdown: a shell comment such as `# install` is drawn as a
heading without its hash, stars and backticks disappear, and a copy has the same losses. Backtick fences inside such a
block are not drawn at all.

Why wrong: R-Z6HX9 (CONTRACT/direct-agents.md) promises that code blocks are styled and that other unfinished or
unsupported syntax 'show[s] as written'; nothing in it accepts dropping text.

Fix: remember the opening fence's character as well as its length, and close only on a run of the same character. The
change belongs in the same function, so that the table scan agrees.

Confidence: confirmed from source. Nothing was run.

### Provenance

This is what remains of a finding about two more forms of the same loss, a command fenced on one line and a longer fence
around a shorter one. The maintainer decided those on 2026-12-24 (`TRIAGE_OUTCOMES_ARCHIVE.md`, under this file's name)
and they are fixed. The whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9` added the
tildes on 2026-12-25, after that decision, so nobody has decided them yet.

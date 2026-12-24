# The "[N bytes cut]" marker on shortened direct-agent text gives the whole size, not what was cut

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm shortens a long command output, diff, prompt, title or notice in a directly integrated agent's
conversation, it says how many bytes were cut, but the number is the size of the whole text. The user cannot tell
whether a little or almost everything is missing.

## Details

Bucket: `other`. A wrong number in a truncation marker, with no loss.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-direct-runtime-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/direct_agent/transcript.rs:92`. From reading the source; nothing was executed.

`clamp_text` (`transcript.rs:88-98`) builds the marker from text.len() before choosing `end`, and never subtracts what
is kept. The module docs at `transcript.rs:10-11` state the intent: 'cut with a marker saying how much was cut'. Reached
from `fit_event` for prompts and notices (:298, :306), `fit_body` and `shrink_body` for tool output and diffs (:230-234,
:508-512), `clamp_label` for titles and option names (:102), and stderr lines (`runtime.rs:1107`). Tests cannot catch
it: `acp/tests.rs:793` and :811 only assert that the text ends with 'bytes cut]', never the number. Text cut twice (cut
live by `fit_body` and again by `shrink_body` or a title clamp) reports the already shortened length instead, so the
number is wrong in the other direction there. Verify: `clamp_text` of a 1025-byte ASCII string with max 1024 ends '[1025
bytes cut]' while keeping about 1000 bytes. Fix: compute the kept end first and report text.len() - end (the marker's
own width depends on that number, so reserve for the widest), and assert the number in a test.

Suggested bucket: other; a wrong number in a truncation marker, with no loss. Confidence: confirmed by source.

Possible cover: none known.

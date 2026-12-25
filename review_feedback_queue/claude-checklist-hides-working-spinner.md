# Claude working above a long checklist reads idle

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Claude can show a checklist under its working spinner during a long task. With about five items the spinner is too far
up for Farhelm to notice, and the session reads Idle although Claude is busy. The finished sound plays if it is on, the
user goes to look and finds Claude still working, and Restart stops it without asking.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `high`. It is a wrong status during ordinary multi-step work of a first-class agent. Claude's docs say
that newer models do not get the checklist by default, which would argue for `other`. The reviewer also named the
skipped Restart question. It is kept out of `highest` because the user chose Restart, which stops the agent in any case,
and the conversation continues. Triage may see that differently. A false Idle can also let a sandbox that is billed for
its time suspend itself early while Claude works (R-AM9XZ). R-0AT2H accepts that risk, and the processes are frozen and
not lost.

`ClaudeReader::read` (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`) searches for the spinner in the six
nonblank rows above the input box (`CLAUDE_SPINNER_LINES_ABOVE_BOX`, 904). When none matches it returns a definite Idle
(about 955-965), so the timer that changes every second does not count. The captured working screens already have one
row between spinner and box for the effort hint (`tests/fixtures/screens/claude/2.1.319/working-tool-1.txt`). That row
and five checklist rows put the spinner seventh. A wrapped item or a row counting the remaining items does it sooner.

Claude's interactive-mode documentation says that the task list is shown in the status area, shows up to five tasks at a
time and is toggled with Ctrl+T. It is on by default for Opus 4.7, Sonnet 4.6, Haiku 4.5 and earlier models, and other
models can opt in. Another tool that reads Claude's screen reports the same fault with a spinner above seven items
(github.com/cbarraford/greenlight/pull/337).

Verify by capturing Claude during a turn with five or more checklist items and running the reader on it.

Fix: skip checklist rows when counting, or search upward to the end of the status area, and add the capture as a
fixture. Keep the bound that stops old transcript text from being read as work.

Confidence: likely. The window and the vendor's list are confirmed. The order of the rows comes from outside reports,
and no capture shows an effort row together with a checklist. Possible cover: R-SGKRV (`agent_kind/INTERNALS.md`) sets
the six rows. Its accepted gap is about notices below a background wait. R-HSP22 accepts wrong status in general, and
R-X67KB says that a definite gap for Claude is a defect.

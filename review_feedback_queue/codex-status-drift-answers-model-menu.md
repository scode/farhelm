# The Codex status check can pick a model in the maintainer's own Codex

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The opt-in check that Farhelm still recognizes Codex's model menu presses Enter again, up to five times, when it does
not recognize the menu. Those presses pick a model and effort in the maintainer's logged-in Codex, and the run then
reports that the composer ignored Enter rather than that the menu was misread.

## Details

Bucket: `other`. Harm is confined to opt-in maintainer test tooling. The most it changes is a model choice the
maintainer can set again, and whether Codex saves it is unverified.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-drift-3/l3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs:740`.

`Session::command_overlay` (`screen_status.rs:740-743`) opens the picker with Session::submit("/model"). submit
(`screen_status.rs:597-620`) treats an anchored Idle reading for ENTER_WAIT (5 s) as a dropped Enter and sends another,
up to ENTER_ATTEMPTS = 6 in total. For Codex an unrecognized picker does read anchored Idle: CodexReader::read
(`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`, impl ScreenReader for CodexReader) recognizes the picker
only by the exact heading 'Select Model and Effort' plus 'esc back'. Without those it falls to `codex_has_composer`,
which accepts any last line starting with '›' that has only indented rows below it, and a menu's '› 1. Model A' / ' 2.
Model B' has that shape. The reader's own comment says menus share the mark and are told apart by their footers first.
So one reworded heading, which is the drift this step exists to catch, makes each retry confirm the highlighted row,
then the effort row after it. `submit_once`'s comment (`screen_status.rs:566-568`) states this hazard ('A dialog misread
as Idle would take a retried Enter as an answer') but applies the single-Enter form only to Muse. The trusted Codex
session has no private home (`check_activity` passes `extra_config` None for CodexDialogs), so it runs in the user's
real Codex home. The case still fails, but with 'the composer stayed Idle after 6 Enters', after the picker has closed,
so the screen in the failure no longer shows the menu that was misread. Claude is not exposed the same way: its picker
has no '─' rules around the '❯' row, so an unknown picker reads Waiting or unanchored and submit stops. Verify by
reading the two functions against the menu text in `the_screen_seam_reads_only_the_sampled_tail` with its heading
changed.

Fix: open overlays with `submit_once` (`codex_dialogs` already runs the picker after a finished turn, so the startup
window that drops Enter is over), or stop retrying once the typed command has left the composer.

Reviewer's suggested bucket: other. Harm is confined to an opt-in maintainer test and a model choice the user can set
again.

Confidence: likely. Confirmed from source: the Idle reading, the extra Enters and the misleading failure. Unverified
premise: that Codex saves the picked model and effort outside the per-session profile that Delete removes; nothing in
the repository says where it saves them.

Possible cover: none.

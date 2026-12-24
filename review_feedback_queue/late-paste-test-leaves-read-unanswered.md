# The late-paste test cannot fail when the user left the editor

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm drops text pasted from another program if you leave the prompt editor before it arrives. The test that claims to
check this for the direct agent's editor would still pass if the pane's own check were removed.

## Details

Bucket: `other`. A gap in a test; no wrong behavior was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-tests-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/direct_agent/tests.rs:12979`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

a_late_paste_is_dropped_once_the_user_moved_on_and_one_that_lands_is_kept (tests.rs:12917-12998) says the view's own
read must make these checks as well as Kit's paste (12904-12906), and its Spec includes 'a Paste, Shift+Tab to the
transcript and the clipboard arriving leave abclate'. The step is tests.rs:12979-12988: Paste, settle, shift-tab,
clipboard_arrives(1), assert the draft is still abclate. What the view does at that point is PasteTarget::paste_via_kit
(components/text_input.rs:357-373), whose is_focused test and Blur revision count (text_input.rs:379-384) refuse the
paste. Suppose both were gone. FocusHandle::dispatch_action (vendor/gpui/src/window.rs:656-664) dispatches to the
field's rendered node whether or not it has focus, so Kit's paste runs (gpui-base 1.1.0 src/input/base/state.rs,
InputBaseState::paste): its synchronous read finds nothing of a foreign clipboard, so it starts an asynchronous read and
inserts nothing yet. answer_clipboard_reads (vendor/gpui/src/platform/test/platform.rs:309-320) answers only the reads
already waiting when it is called, so this new read is left waiting and the draft is still abclate at the assertion. The
test then remounts the view and never calls clipboard_arrives again, so neither the text nor the extra read is noticed.
The earlier steps (typing, typing and deleting, moving the caret) do not have this hole: each is followed by another
clipboard_arrives with an exact count, which a leftover read would break. Why the view's check matters although Kit has
its own focus check: Kit checks focus only on its asynchronous path. When its synchronous read succeeds (this app's own
clipboard) it inserts at once without asking about focus, so there the view's check is the only one. Other coverage:
components/tests/text_input.rs, a_late_clipboard_reply_is_dropped_after_an_edit_a_cursor_move_or_leaving_the_field, has
a 'leaving the field' step, but its fields have no on_paste owner, so it tests Kit's check and not PasteTarget's; the
only product caller of paste_via_kit is direct_agent/view.rs:5643, and no other test in crates/gui that stages a foreign
clipboard covers leaving this editor.

How to verify: source reading only, nothing was run. Removing the is_focused test and the Blur arm should leave the test
passing.

Fix: after the assertion at 12984-12988, and before the remount, require that no read is waiting
(h.clipboard_arrives(0)). A second case with this app's own clipboard queued behind a slow foreign one would check the
text itself.

Confidence: confirmed from source, not by execution.

Possible cover: none known. R-5W6NH (CONTRACT/terminal-links.md) states the behavior and is enforced_by review only.

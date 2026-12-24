# The screenshot check that waits for an enabled Resume button cannot see a disabled one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A check meant to hold a reference screenshot until Resume is usable accepts the frame while Resume is still unavailable.
Users are not affected.

## Details

Bucket: `other`. A screenshot harness check with no user impact.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-1/f6`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/goldens/session_pane.rs:308`

`session_pane_unready` says a stable frame can come before the snapshot that enables Resume and that such a frame is not
a valid reference image. It tests this with `!node.disabled` on the suspended card (line 308) and by comparing
`node.disabled` with false for the two toolbar Resume buttons (lines 315-317). DriverNode.disabled comes from the
accessibility node's disabled flag (vendor/gpui/src/window.rs:4922), which nothing in vendor/gpui/src or the GUI crate
sets, so it is always false. The rest of the check, that the button is drawn whole and in the toolbar is labelled
Resume, still works. The card's button is drawn with the same id while disabled (session_pane/unavailable.rs,
`.disabled(!resume.is_available())`), so the state the check names passes it. Consequence: capture can accept the early
frame. Comparing that with a reference of the enabled button would fail for no product reason; capturing a new reference
then would record the wrong state. Whether the early frame is ever stable long enough to be taken was not established.
templates/editor_tests.rs:1384 also reads the field, but asserts `flags.click` beside it, which a disabled control
lacks, so that test still works. Fix: read `flags.click` or `flags.focusable`, as session_list/order/tests.rs:867 does,
or have the shared controls set the flag. Basis: source reading only; the goldens were not run.

Reviewer's bucket suggestion: other. A test harness check with no user impact. Confidence: confirmed by source that the
field is always false; likely for a wrong capture, whose unverified premise is that the early frame is taken. Possible
cover: none known.

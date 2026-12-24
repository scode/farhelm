# A refused configuration import can show its reason below the fold while its answers work again

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a small window, if an import is refused, the button stops being busy and nothing visible says why. The reason is
there, but only after scrolling the dialog's text to its end.

## Details

Bucket: `other`. A confusing failure in a small window. Nothing is lost, and the helm checks a retry again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-prompt-operations-1/f3`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: The filter "Dialog explanations out of view but reachable by scrolling" may fit: the
trigger is a small window, the reason can be scrolled to, and nothing happens without a click. It was not used because
R-45WFZ makes the reason being on screen a condition for the answers working again, which this breaks, and because the
frame's pinned notices region already exists for this.

Location: `crates/gui/farhelm-gui/src/prompt.rs:1180`

A centered question draws a failed attempt's reason as the last child of its scrolling body, after the lines, link and
feature body (crates/gui/farhelm-gui/src/prompt.rs:1172-1180). Prompt::settle (:889-927) sets the reason and moves focus
to Cancel in the footer; nothing scrolls the body, and the dialog frame's footer never scrolls (components/dialog.rs,
body overflow_y_scroll with flex_shrink). Showing any frame then admits the new wording (prompt.rs:1045-1052), whether
or not the reason is inside the visible part. The import question (settings/transfer.rs:836-933) is the long one:
version line, a mismatch banner of about five lines, contents, credentials, tunnels, blockers, the replacement banner,
what stays and unsaved drafts, 560 px wide. The dialog's height is capped at the window less at least 24 px each side
(components/dialog.rs frame_limits); at the 560 px minimum window (bootstrap.rs:64) that leaves very roughly 375 px for
the body, against an estimated 500 px for the mismatch question. The refusal is appended below that. Settings' own
outcome line carries the same words but lies behind the question. Route: Settings, Import configuration, choose a file
from another version in a small window, press Import anyway while a launch, a save or a helm-side blocker refuses it
(import_refusal and imported() both call attempt.failed). Why wrong: R-45WFZ (prompt/CONTRACT.md) says the wait after a
refusal lasts until its reason is on screen; R-GYPW2 says failure shows the reason in the question; R-0GZCQ asks for
every failure to surface. Tests: none of the refusal tests check that the reason is visible; they check that it was
painted or labelled, which is also true of clipped text. Fix: draw the reason outside the scrolling body (the frame's
notices region above the answers), or scroll it into view when the attempt fails.

Reviewer's bucket suggestion: other. Nothing is lost and a retry is refused or allowed by the helm again; it is a
confusing failure in a small window. Confidence: likely; the heights are estimated from source, not rendered. Possible
cover: none known.

The dialog frame already has a pinned place for this: the notices region above the answers
(components/dialog.rs:307-312), documented as being for what pressing an answer has to say, so that a refusal is always
seen beside the action that caused it. The prompt does not use it.

The tests that read a refusal (`painted_in_question` in prompt_tests.rs, used by the two `*_keeps_*_up_with_the_reason`
tests and by `an_inline_fallible_confirmation_can_retry_after_a_refusal`) collect every painted text, clipped or not, so
they would pass with the reason below the fold. The test R-45WFZ relies on,
`a_refused_question_takes_only_cancel_until_the_refusal_is_shown`, uses a short question that never scrolls.

The other centered questions whose answer can fail, host removal (hosts/remove.rs:321) and the tunnel warning
(terminal/tunnels.rs:996), draw their reason the same way. Whether they overflow at the minimum window was not
established.

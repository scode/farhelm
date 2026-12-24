# After a feedback send times out, the dialog says "Nothing was sent" though it may have been

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When sending feedback fails by timing out, by losing the connection, or because the feedback service reported an error
after contacting GitHub, the dialog states flatly 'Nothing was sent'. In those cases the message and contact may have
left the machine and may already be filed with the maintainer. A user who believes it may send a duplicate, or cancel
thinking their text never left.

## Details

Bucket: `other`. A wrong statement; the result is a duplicate or a mistaken belief, not a loss.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-6/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-37910 (`website/CONTRACT.md`) accepts the duplicate on retry, not a statement that
nothing was sent. R-MQZ1J asks only that the dialog say sending failed. The Close button's hover text after a successful
send is already queued in `trailing-feedback-close-tooltip-after-sent.md`; only its use after a failure is new here.

Location: `crates/gui/farhelm-gui/src/feedback.rs:817`.

`FeedbackDialog::render` shows frame.note("Nothing was sent") for every `Phase::Failed`
(`crates/gui/farhelm-gui/src/feedback.rs:817`), whatever the reason. `crates/farhelm-helm/src/feedback.rs` forward()
returns an error for a timeout ('the feedback service timed out'; FORWARD_TIMEOUT is 15 s for the whole send), for any
other request error ('could not be reached', which can include a connection lost after the body went out) and for any
non-2xx answer. The helm test `a_stalled_endpoint_times_out_as_a_502` asserts that the stand-in received the request
before the timeout. The endpoint answers 502 when its own 10 s GitHub call times out (website/feedback/handler.js),
which can be after GitHub created the issue. `website/CONTRACT.md` R-37910 confirms the case: a send 'that times out at
the helm after GitHub created the issue can be retried into a duplicate'. The test at
`crates/gui/farhelm-gui/src/feedback/tests.rs:436` pins the note, using a could-not-be-reached refusal. Same cause,
smaller: the header Close always has the hover text 'Close without sending', also after such a failure and during the
thanks after a successful send.

Verify: read those places; no phase or reason distinguishes a failure before the request went out from one after.

Fix: drop the note after a failure or word it so it is true for every failure ('Sending failed'), and choose the Close
hover text by phase.

Confidence: confirmed from source; not executed.

Possible cover: R-37910 (`website/CONTRACT.md`) accepts the duplicate on retry, not a statement that nothing was sent.
R-MQZ1J asks only that the dialog say sending failed. The Close button's hover text after a successful send is already
queued in `trailing-feedback-close-tooltip-after-sent.md`; only its use after a failure is new here.

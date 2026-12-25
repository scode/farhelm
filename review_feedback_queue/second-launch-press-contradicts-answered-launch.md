# Pressing Launch while an answered launch waits for its folder shows a refusal, then the session starts

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After the user answers the YOLO question for a managed checkout, Farhelm looks up the folder again before starting. If
the user presses Launch during that wait, New says to wait for the folder path, as though nothing were on its way. The
earlier answer then starts the session anyway. Because the extra press counts as moving on, the new session is not
opened.

## Details

Bucket: `other`. The user did ask for the launch and only one session starts. The harm is a contradictory message and a
session that is not opened.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-env-1/l9`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:1572`

Supported by source, not run. checkout.rs:420-434 keeps the answered launch in checkout.armed and only calls cx.notify,
so New stays up. press_at (view.rs:1562-1588) stops a second press only for a YOLO host write or a hook answer in flight
(1574-1576); its comment there gives the reason that applies equally here, that the answer owns the launch. The drawn
button is no different: launch_busy (view.rs:2672, 2684) reads only the YOLO and hook writes. submit (view.rs:1657)
clears the notes but not checkout.armed, finds no request because the preview is still waiting, and sets pressed, which
shows the refusal. disarm_checkout_launch is documented for draft changes, not presses. settle_waiting_launch
(checkout.rs:451-517) then submits with the earlier answer's consent and mark; focus::has_moved_on (focus.rs:335)
compares that mark with the input count the press advanced, and launch.rs:355, 816 and 1131 read it for the reply.

Only one create is sent: the refused press sends nothing, and the armed launch is taken once.

Route: New, Managed checkout, YOLO, Launch, 'Start guarded session instead' on a host whose preview takes a moment, then
Launch or its shortcut again.

Verify: read press_at for any check of checkout.armed; there is none.

Fix: treat an armed checkout launch like the other answers in flight, busy button included.

Confidence: confirmed by source; for a create, the reply (launch.rs:816-832) passes the armed mark's moved-on result to
`opened`.

Possible cover: none known.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this: the wait is invisible
even if the user never presses Launch a second time. After "Start guarded session instead" the question closes and the
form comes back. The changed permission needs a new folder lookup, so the launch waits for it, for up to 20 seconds on a
slow host. All the user sees is the ordinary "Resolving checkout folder…" in the Folder line and "(preview pending)" in
the footer, the same as when no launch is waiting. They pressed a button that says a session will start, and the form
looks as if it did not take the press. That is what invites the second press this entry describes, or an edit, which
cancels the launch.

The waiting launch is armed in `submit_or_wait_for_preview` (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:417)
and settled in `settle_waiting_launch` (line 468). No drawing code reads that state. One line near Launch, such as
"Launching once the checkout folder is known", would be enough. The plan `plans/queue/launch-answers-tell-the-truth.md`
(PR 8) lists a busy look for the button as not built, so this is a separate decision for the maintainer. Launches that
are dropped without a message are covered by `dropped-checkout-launch-gives-no-reason.md` and are not part of this
addition. Confidence: confirmed from source; not run.

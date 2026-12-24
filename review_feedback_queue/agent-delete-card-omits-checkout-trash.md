# An agent's Delete card doesn't say the session's checkout can move to the trash

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent asks to delete a session, the approval card says which programs would stop but never that the session's
working folder can be moved to the trash. The user allows what looks like removing a finished session, and the
repository folder (with uncommitted work) is no longer where it was. Deleting the same session from the session list
does warn about this.

## Details

Bucket: `high`. The approval leaves out that the session's working folder moves to the trash. Trash has no automatic
cleanup (R-XFFVE), so no file is lost and the user can move the folder back by hand. If moving a checkout the card did
not mention counts as harm beyond a destructive confirmation, this is highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-WEFWM (CONTRACT/agent-cli-core.md) lists what the delete card says and does not mention
the checkout. It does not accept the omission.

Location: `crates/gui/farhelm-gui/src/approvals/model.rs:595`

The card's Delete arm (model.rs:595-601) pushes only the target's title, ID and host plus 'what deletion stops'
(deletion_scope, 743-783); notes() (1199-1225) adds nothing for Delete, and the heading is 'Delete a session and its
saved history' (model.rs:249). The helm cannot tell the card either: ApprovalAction::Delete holds only target and guard,
and ApprovalSession has no checkout field (crates/farhelm-proto/src/approvals.rs:83-95, 316-321), although agent_delete
has the fresh SessionInfo with working_copy in hand when it builds the card
(crates/farhelm-helm/src/agent_requests.rs:3085-3112). After Allow, agent_delete runs the ordinary Delete teardown
(3115-3118), which moves the checkout into .farhelm-trash when the last session using it goes (R-08S7B). The app's own
question adds, for a session with a working_copy, 'The managed checkout stays while another session uses it. When its
last session is deleted, its folder moves to the trash; no files are deleted.'
(crates/gui/farhelm-gui/src/session_list/delete.rs:196-208), and the bulk question must 'Repeat single Delete's
conditional managed-checkout warning' (CONTRACT/destructive-consent.md:293). R-MSEN9: 'A destructive confirmation
authorizes only what the prompt on screen at the click said'. Trash has no restore action (R-XFFVE), so the user moves
the folder back by hand. Not a loss of files. Verify: build Card::of for a Delete of a session in a managed checkout; no
fact or note mentions the checkout. Test gap: agent_delete_preserves_the_card_guard_and_checkout_notice checks the
notice after the Delete, not the card. Fix: carry an optional managed-checkout flag on the Delete action (absent from an
older helm means unknown) and show the same sentence as a note; decide whether an older window may approve without it.
Reviewer's bucket suggestion: high. The consent text omits a consequence for the user's working folder, but no file is
lost, so highest is not established. If moving an unmentioned checkout counts as harm beyond a destructive confirmation,
it would be highest. Confidence: confirmed by source; not executed. Possible cover: none known. R-WEFWM lists what the
card says ('what deletion can stop and what would make Farhelm refuse') without the checkout, but does not say the
omission is accepted.

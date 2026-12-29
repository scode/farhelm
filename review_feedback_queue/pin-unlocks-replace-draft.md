# Pinning a session after a Replace timeout unlocks the draft before late deletion

Reviewed commit: 7e18d353f4dffd2ad8ef43e31f9cc1a16286d9c6

## TLDR

After a timeout, Pin or Unpin lets the user compose new work in a chat that can still disappear without another warning.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review drafts/l2 at `crates/gui/farhelm-gui/src/session_list/replace.rs:80`.

Source inspection only. Paths under crates/gui/farhelm-gui/src. Additional source verification of the Pin and delete
paths. session_list/availability.rs:211 and session_list/menu.rs:1288,1502 supply the Pin busy flag.
crates/farhelm-helm/src/sessions.rs:6517–6575 copies viewer state and deletes the old session without consulting the
desktop again. operations.rs:1458,1473–1494 releases the operation key on the marked timeout and remembers a line.
session_list/menu.rs:993–1008 and session_list/delete.rs:775–777 no longer consider this busy. Pin at
session_list/pins.rs:303–314 uses the same key via session_list.rs:301–311. operations.rs:1382,1429–1437 removes that
line before any Pin result. session_list/replace.rs:80–90 now returns no lock, so
direct_agent/view.rs:4922–4950,8264–8267 restores editing. crates/farhelm-helm/src/sessions.rs:4709–4738,6703–6747
allows the original replacement to finish independently and remove the source (R-FHFW5). Trace a still-live source after
the marked response, Pin, editing, then late success. Track outstanding Replace separately from display messages until
actual settlement. Synthesis verifies the consequence at drafts.rs:1232–1245,1392–1405. Once the old session is proven
gone, even Quit omits its draft. operations.rs:1415–1426 notifies observers on Pin start and
direct_agent/view.rs:3092,4915–4950 applies the unlock. session_list/lifecycle_tests.rs:1341–1428 covers switching and a
late failure without any new keyed command. launcher/replace_with_tests.rs:1697–1720 ends at timeout. Neither tests Pin
and late success. CONTRACT/sessions-lifecycle.md:199–205,229–240 and session_list/CONTRACT.md:537–550 allow superseding
the visible wait, while CONTRACT/direct-agents.md:1467–1473 ties editing to actual settlement. Separate these lifetimes.
Unlike consent/l2 this occurs after a valid dispatch and requires no message acknowledgement.

Reviewer priority — highest, a new substantial draft can be stranded without consent. Confidence: confirmed from source.

Possible overlap — R-FYHV7 and R-0AM7N prescribe clearing the line on another operation. Neither accepts losing new
work. R-DEXZZ links the lock to that line and needs clarification.

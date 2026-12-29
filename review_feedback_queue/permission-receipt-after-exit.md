# An agent exit before the matching permission receipt leaves an acknowledged command in the draft

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

A permission command already acknowledged by Farhelm can remain displayed as unsent text when the agent exits just
before the answer arrives.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review approval-ui/l15 at `crates/gui/farhelm-gui/src/direct_agent/view.rs:7326`.

The confirmed route is a live exit, not Replace alone. After the host saves a choice,
crates/farhelm-helm/src/sessions.rs:3562-3570 awaits a cache update before returning the request ID. The independent
stream can deliver Exited meanwhile. Under crates/gui/farhelm-gui/src/direct_agent/,
view.rs:4047-4049,4331-4338,4887-4890 closes the editor without a new snapshot. Only a snapshot ends the wait there
(4370-4376). When the matching receipt arrives, 7295-7305,7316 retires the request but 7323-7340 requires
composer_state(), which always returns None on exit (3262-3275). The draft survives with no deferred consumption.
Compare tests.rs:4578-4593 for retention on exit and tests/slash_menu.rs:313-346 which only interposes metadata. R-QHC43
in CONTRACT/direct-agents.md:1241-1243 requires consuming the unchanged built-in on acknowledgment. Use the retained
editor state with the same identity, text and composition checks to settle the unchanged command even after live exit,
preserving other text and chips. Further verification: view.rs:4267 applies the exit, 4922-4935 and 8173-8198 lock
without clearing the text, and 8264-8268 unlock without replaying the receipt. INTERNALS.md:1347-1350 explicitly reuses
the saved copy after Restart. Scope is a live exit after save, before receipt, with no intervening snapshot or user
edit.

Reviewer priority — other, stale command text after a narrow timing window. Confidence: confirmed by source inspection
only.

Possible overlap — R-F8PMQ protects unsent drafts. This command was acknowledged. agy/l6 instead changes the draft kind
during restoration.

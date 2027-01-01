# The changed direct-agent card test requires “Choose Replace” before the recovery option it claims to protect

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

An interrupted Antigravity (Farhelm) session tells the user to replace it before explaining how to reopen the
conversation by ID. The updated test would reject a correction.

## Details

Review report commands-1/l4 on 1a64260348fa07620cd3ec8cad03a8d21269c05e (changed assertion and card logic, inherited
direct-agent order).

crates/gui/farhelm-gui/src/session_pane/card_tests.rs:315–321,358–361 explicitly expects “Choose Replace to continue”
before “choose Restart with…”, despite the test's stated order. In
crates/gui/farhelm-gui/src/session_pane/card.rs:344–354 the lead is omitted only for terminal pointers and
confirmed-conversation-only agents. crates/gui/farhelm-gui/src/session_list/restart.rs:208–218 excludes direct agents,
then :358–386 adds their pointer after that lead. Compare the first occurrence of each action in the existing fixture,
as card_tests.rs:260 does for a terminal. Omit the lead also when giving direct-agent recovery instructions and assert
the order.

Suggested bucket: other. Conflicting recovery instructions and a regression test that enforces them. No evidence of
unconfirmed deletion.

Confidence: confirmed from source, no execution.

Possible cover: CONTRACT/session-view.md R-1DHJ0 and CONTRACT/sessions-restart.md R-S249S. The narrower clause about
Replace starting over comes after the pointer, but the earlier unconditional instruction contradicts the recovery
choice.

Proposed drop: none.

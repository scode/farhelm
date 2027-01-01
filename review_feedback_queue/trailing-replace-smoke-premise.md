# The updated Replace smoke check does not establish that the open session is the undeclared command

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can time out waiting for the plain-command heading without distinguishing a changed fixture or wrong open
session from a menu regression.

## Details

Review report commands-1/l10 on 6fdfdddedc30cc4c378befce52fc265bc1a0d82c

scripts/gui-e2e-smoke.py:2118–2127 discards the create result and waits for a shared ready line.
scripts/gui-agent.py:974–1002 does send an undeclared command today. The line alone does not identify the selected
session or establish the stored declaration that selects the heading at
crates/gui/farhelm-gui/src/session_pane/header.rs:1631–1638. listed_titles at scripts/gui-e2e-smoke.py:191–194 only
returns IDs and titles. Check the created ID, its listed launch and the open header before clicking, and include that
state on timeout. The later Clone name check cannot diagnose a timeout here.

Suggested bucket: other. Test premise and failure diagnostics only.

Confidence: confirmed by source, no execution.

Possible cover: none.

Proposed drop: none.

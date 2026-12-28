# Reworked duplicate advice retains impossible Remove instruction for SSH after the other entry is gone

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After following the instruction to remove the duplicate entry, the user is still told to remove it or change the SSH
address when Retry alone can work.

## Details

### Source from `hosts/l2`

Change under review: 88e5b7bc7b2bd17cd3e51d671796280bfc67e514

Location: `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:780-796`

The wording predates this range (base phase.rs:717). #6416 moves it into duplicate_remedy and fixes this case only for
non-SSH rows. Hosts looks up the other entry by id in the current list (crates/gui/farhelm-gui/src/hosts.rs:577-579).
crates/farhelm-helm/src/manager.rs:5473-5477,15421-15461 shows why the frozen duplicate remains after removal and Retry
alone suffices. Compare hosts/identity/phase/tests.rs:440, which pins the bad advice. Handle absent twins before the SSH
split as provisioning already does, and revise the test.

Suggested bucket: other, incorrect recovery instruction

Confidence: confirmed (source only)

Possible cover: R-JWFRY CONTRACT/hosts-connection.md:477-486 requires Retry alone for non-SSH and provisioning but gives
no rationale accepting impossible advice to SSH users.

Proposed drop: none

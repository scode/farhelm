# A delayed alias change leaves Not checked naming a host that no longer appears under that name

Reviewed commit: 674024b484755eecc70384d5092f81839272bf68

## TLDR

The host row can show a newly approved alias while the leftover warning still names its old destination. The user cannot
match the warning to the current list until Refresh.

## Details

R-SD8RV retains names from earlier attempts until a new one. Unclear whether a skipped host counts as part of an earlier
attempt, and no reason for stale skipped-host labels is given. Alias changes need no narrow window. See
`CONTRACT/hosts-connection.md` (R-SD8RV: Aliases).

### Evidence at the reviewed revision

R-SD8RV retains names from earlier attempts until a new one. Unclear whether a skipped host counts as part of an earlier
attempt, and no reason for stale skipped-host labels is given. Alias changes need no narrow window. See
`CONTRACT/hosts-connection.md` (R-SD8RV: Aliases).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l26` at `crates/gui/farhelm-gui/src/settings/containers.rs:319-331`.

Under crates/farhelm-helm/src/, consider an SSH host with failed Podman checks and no container resources during a slow
Update. provisioning/service.rs:2994-3000,3042-3066 holds its lock after acceptance. Allow an agent on another host to
set the alias. approvals.rs:660-663,1024-1030 acknowledges before agent_requests.rs:3847-3880 writes. hosts.rs:1727-1739
waits for that lock. Open Containers during the wait. environment/podman.rs:1114-1122 returns the skipped host's old
name without its ID. Once the update ends the alias write synchronizes the registry (hosts.rs:1665-1676). In
crates/gui/farhelm-gui/src/settings/containers.rs:461-466 the row follows the pushed name but :319-331 copies the
earlier names unchanged and :698 uses only ID and destination. Check the rename push in containers_tests.rs:406-414 with
build-box skipped instead of checked. Carry skipped host IDs and render current aliases, keeping a fallback for missing
rows.

Suggested bucket: other, confusing cleanup guidance until refreshed.

Confidence: confirmed by source for this ordering, no execution.

Possible cover: R-SD8RV and R-DNXMR. Distinct from l2 because coverage stays correct and the rename arrives after the
reply.

Proposed drop: none

## Further evidence through 6551db14

Settings can show a host under its new name and identify it as unchecked only by a name no longer on the page.

Review messages-1/l5 at 26e985cf44a03a017a85e9708ef7f06c655e093d

Synthesis narrows attribution. In crates/gui/farhelm-gui/src/settings/containers.rs:399-415 the listing supplies old
names. For an unaliased SSH host a destination change also changes display name
(crates/farhelm-helm/src/aggregate.rs:124-140). The new ID comparison suppresses the updated name even on a move that
changes address at containers.rs:803-805. A move during Settings is assumed in containers_tests.rs:275-313,406-458, but
the ordinary GUI destination editor is separate. An alias change alone is reachable via an approved host edit over
Settings (CONTRACT/keyboard-focus.md:140, crates/farhelm-helm/src/agent_requests.rs:4140-4210), although that case
predates this patch. Check a skipped host followed by a push updating its name. Resolve skipped IDs against live rows,
falling back to snapshot names.

Suggested bucket: other, stale label only. Confidence: confirmed for alias-only changes, likely for the changed branch,
which needs an address change reaching open Settings.

Possible coverage: CONTRACT/destructive-consent.md R-C8Q6V allows labels to lag behind agent changes but gives no
rationale in its detail. R-DNXMR requires naming unchecked hosts.

# A reopened Containers list can still offer Delete after successful removal

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Closing and reopening Settings during container deletion can leave a deleted container listed until Refresh.

## Details

Independent check. containers.rs:219–239,290–313,412–436 and podman.rs:1008–1038 support stale display corrected by
Refresh and harmless repeat deletion of an absent ID. R-TV9YX allows deletion to continue beyond 20 seconds. The
evidence does not establish that reopening before removal requires the narrow timing window FILTER.md:24–42 requires.

### Source from `host-check/l3`

Change under review: f6b4f79409a7e1eea4388d34ad9bdb51fee6a38b

Location: `crates/gui/farhelm-gui/src/settings/containers.rs:413`

Source only. In crates/gui/farhelm-gui/src/settings/containers.rs:218-224,290-313 and 412-436, Delete and the next
opening's read can run concurrently. The new opening can see the container before removal. Success only updates the
original weak section. The new listing counter protects one opening only. containers_tests.rs:1015-1022 explicitly
settles Delete before reopening. Track pending deletion across openings and invalidate an overlapping listing when it
finishes.

Suggested bucket: other, stale action and confusing retry

Confidence: confirmed by source ordering

Possible cover: R-NR1D5 permits closing and R-DNXMR limits failure text to one opening. Neither addresses stale
successful deletion.

Proposed drop: none

Synthesis revision: crates/farhelm-helm/src/environment/podman.rs:1008-1038,1098-1104 allows listing during inspections
before removal. Success bumps fleet events at :1334-1337 but crates/gui/farhelm-gui/src/settings/containers.rs:229-240
only checks hosts on store changes, without rereading leftovers. settings.rs:1111 creates the new section. A repeat
Delete of an absent ID can succeed (:1008-1010), so the consequence is stale UI, not inevitable refusal.

# A lingering warning hides why Re-run skipped installation after a failed connection

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After Linux setup warns about lingering and then fails to connect, trying again can show a completed run with the
connection step skipped and no explanation of how it succeeded.

## Details

Review report provision-1/l2 on 6bbe909d6de31ecb7eeea06566d267032165a80d

Trace crates/farhelm-helm/src/provisioning/plan.rs:920-933 and backend.rs:4916. Lingering can degrade before Attach
fails. service.rs:4738-4751 keeps the warning. If discovery now finds the supervisor,
service.rs:1711,4660-4671,5441-5449 preserves Degraded and clears the skipped step text that formerly explained
discovery. The distinct discovery explanation survives only on the run. The GUI hides it for any Degraded step. Suppress
only joined warning summaries, or distinguish the discovery outcome explicitly. Check the existing discovery GUI fixture
with a prior degraded step and skipped Attach, requiring both texts once.

Suggested bucket: other, the state is accurate but the recovery explanation is lost.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none

# A refused named Restart can forget the only process pin a failed direct create retained for Delete

Reviewed commit: 8b4059722f723401e054df8caf4b50e230f2dc5b

## TLDR

After Restart says to try again, Delete can remove the session and leave its agent running.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `history-1/l17` at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:3968`.

Commit `8b4059722f723401e054df8caf4b50e230f2dc5b` (new failed-start pin reaches an existing reopening bug).

Under crates/farhelm-supervisor/src/service, core.rs:12809–12864 keeps the pin for a failed direct start with a failed
sweep and no runtime. A named Restart with supplies a conversation even when none was captured
(core/direct_agents.rs:3740–3766, R-K9YVJ). If the root recheck fails at 3961–3976 or the sweep is refused at 3994–3998,
reopen_previous_runtime rebuilds even a runtime-less entry (4514–4574). core.rs:3778 clears leftover_child and only
later_launch_unread is restored. teardown.rs:494 cannot then reach the unmarked unscoped survivor. R-KQHJK requires
keeping the pin during this supervisor. Preserve the pin on pre-claim reopen, or leave an entry with no runtime in
place. Compare core/tests/failed_creates.rs:1296–1332 and 1393–1458, which never interpose a refused Restart before
Delete.

Suggested bucket: high, an invisible running agent beside a retry.

Confidence: confirmed pin loss by source, survivor depends on unscoped process and persistent recheck failure. Caller
check resolves the named-restart premise. core.rs:13667–13673,13756–13816 skips the missing-capture gate on named
Restart with, handlers.rs:2533–2539 delivers it, and core/direct_agents.rs:899–905 permits no runtime. See
crates/farhelm/tests/e2e/direct_agents.rs:3072. The host record has been removed at core.rs:12842–12864 and
teardown.rs:494–500 uses the missing root.

Possible cover: R-XJFA6 for independent rare failures, but one persistent inability to read a pinned process can affect
both sweeps.

Proposed drop: none.

### Related checks

restart-1/l10 (crates/farhelm-supervisor/src/service/core/direct_agents.rs:3968). Revised attribution after comparing
history-1/l17. The earlier record identified the shared #6090 machinery. The concrete caller identified by history-1/l17
is service/core.rs:12809–12864 in 8b4059722f723401e054df8caf4b50e230f2dc5b. Both records concern the same pre-claim
refusal, same fresh cells at core.rs:3778 and same lost root for teardown.rs:494. Refuted as a distinct issue in the
four assigned changes. Keep history-1/l17 as the finding. Not highest, missed process cleanup.

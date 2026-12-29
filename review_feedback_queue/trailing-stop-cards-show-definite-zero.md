# Stop cards show a definite zero while the supervisor knows the tab inventory is incomplete

Reviewed commit: 58f15468136ee280c79563ebe6df94bccc1a3b63

## TLDR

After a supervisor restart, a Stop request can show zero open tabs while earlier shells are still running and Farhelm
cannot count them. Approval can then immediately fail.

## Details

Review lifecycle-11/l3 at 58f15468136ee280c79563ebe6df94bccc1a3b63

Source only. CONTRACT/terminal-tabs.md:151-152 explicitly says earlier tabs keep running unlisted during launch folder
recovery. crates/farhelm-supervisor/src/service/status.rs:830-839,886-897 reads unread_tabs but exports only known tabs
and masks ended status. crates/farhelm-helm/src/aggregate.rs:289 treats a connected host as fresh.
crates/farhelm-helm/src/approvals.rs:943-946 counts that partial list as complete, and
crates/gui/farhelm-gui/src/approvals/model.rs:953-988 renders the number. R-1K60C requires identifying unavailable
information. Compare the unread folder branch in crates/farhelm-supervisor/src/service/handlers.rs:866-877 with the
recovery fixture in service/core/tests/host_terminals.rs:10263. Carry tab completeness into the projection and label
incomplete counts explicitly. Preserve the no-tabs guard when zero known, since simply replacing zero by None also
removes the guard. Cover the card before and after recovery.

Suggested bucket: other. Rare misleading count and refusal. Guarded Stop refuses before touching work, and the all-tabs
warning applies for positive counts. Confidence: confirmed from source.

Possible coverage: R-W8CDF permits omission from the tab list and R-06A3M calls the tabs unknown. Neither authorizes a
definite count.

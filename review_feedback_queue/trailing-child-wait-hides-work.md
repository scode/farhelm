# A child waiting for permission can hide active work from Stop and Restart

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Stop or Restart can interrupt an active main turn without asking while a child waits for permission. The rules
temporarily allow this but leave the reason for ignoring known work unclear.

## Details

Kept at highest. CONTRACT/sessions-restart.md:297–304 (R-ZHVGQ) explicitly names this exception. Its explanation
addresses asking on every live session. The independent check found no reason there for skipping a warning when main
work is known. If the rule explained that choice, only the accepted behavior would remain.

Review report children-2/l1 on 3294cc374e250e86b1bd9bcf7b531b2aee604f9c

For a live turn with one waiting child and no other work or tabs,
crates/farhelm-supervisor/src/direct_agent/claude/tasks.rs:492-501 excludes that child. In the same module
runtime.rs:3664-3676,4522-4529 gives Waiting priority over the open turn.
crates/farhelm-proto/src/lib.rs:1062-1066,1723-1724 then reports no work. Trace
crates/gui/farhelm-gui/src/session_list/stop.rs:147 and restart.rs:517,
crates/farhelm-supervisor/src/service/core/direct_agents.rs:1281-1289 and service/core.rs:4479. The final recheck makes
the same decision even with current status. See CONTRACT/sessions-lifecycle.md:353-358 for teardown. R-ZHVGQ's generic
reason about asking on every live agent does not explain skipping a known active root. Record the specific rationale in
the rule and cross-reference it, or track active main work separately through the work checks.

Synthesis verification: in crates/farhelm-supervisor/src/direct_agent/claude, requests.rs:116-119,934-966 binds the wait
to a child run independently of the main turn. runtime.rs:322-331 publishes both at once.
crates/farhelm-supervisor/src/service/handlers.rs:956-971,1027-1035 applies the same work check to Stop under its
reservation, so this does not require stale cache or a race. R-ZHVGQ says “That work alone does not prompt for
confirmation on Stop, Restart or Suspend or prevent automatic suspension” and “Why: a prompt shown on every live agent
gets clicked through unread.” The latter addresses blanket prompting, leaving the narrower decision to disregard a known
turn unexplained. The concern is confined to the documented exception and its missing rationale, not a new change to
signal handling.

Suggested bucket: highest due to stopping a working process, not the documentation omission alone. Pre-existing runtime
effect, no new executable change.

Confidence: confirmed by source.

Possible cover: CONTRACT/sessions-restart.md:297-304 R-ZHVGQ, crates/farhelm-proto/CONTRACT.md:782-784 R-SCEC9,
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:887-890 R-N0Z5E.
efforts/direct-agent-experience.md:3375-3380,4465-4469 records explicit temporary approval and planned work for both.
spec-lore/HISTORY.md:204-206 gives the prior Codex complexity rationale.

Proposed drop: none. Refer for independent assessment because acceptance is explicit but the edited rules replace the
specific reason with a milestone reference.

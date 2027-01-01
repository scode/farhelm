# Claude’s child-wait exception incorrectly excludes pending or current-turn background tasks from consent checks

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The new rules say Restart skips confirmation when a child waits and no sibling or earlier command is running. Claude can
still have a pending background command from this turn, and Farhelm correctly asks before stopping it.

## Details

Review report children-2/l2 on 3294cc374e250e86b1bd9bcf7b531b2aee604f9c

Compare CONTRACT/sessions-restart.md:297-302, crates/farhelm-proto/CONTRACT.md:772-784 and
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:887-896. R-N0Z5E requires counting pending background tasks
immediately. In that module claude/tasks.rs:215,492-501 counts a nonambient background command independent of the
waiting child and turn end, as illustrated at :779-801. runtime.rs:3669 derives the flag from that count.
crates/farhelm-proto/src/lib.rs:1723-1724 and crates/gui/farhelm-gui/src/session_list/restart.rs:517 use it for
confirmation. Verify by tracing those two independent entries. Limit the exception in all three rules to absence of any
other confirmed work, explicitly including Claude pending tasks before turn end. Keep present behavior.

Synthesis extension to cover the shared count: crates/farhelm-supervisor/src/direct_agent/claude/runtime.rs:326-330
projects requests and task membership together. crates/farhelm-supervisor/src/service/status.rs:918-919 carries that
count as a boolean for a live Waiting session. The related pre-existing stream rule R-MG4R6 in
crates/farhelm-proto/src/direct_agent/CONTRACT.md:175-176 also describes “commands that outlived their turn”. Align this
wording with R-N0Z5E: “For Claude, count active local agents and other background tasks once each, pending work
included.” R-ZHVGQ says “no other subagent or command from an earlier turn is running”, which misses precisely that
pending task. The edited summaries direct readers to the exception. Correct the details together.

Suggested bucket: other. Contradictory spec for an existing protective check, no runtime loss shown.

Confidence: confirmed by source.

Possible cover: R-N0Z5E's immediately following paragraph specifies the correct behavior but contradicts the exception.

Proposed drop: none.

# A failed Delete can copy the old chat's unread flag before its final poll updates it

Reviewed commit: 472a802c40209b48cc3b61a8b06837f7c008bab5

## TLDR

After a failed Delete ends a chat host, bulk Replace may treat the retained session as safe to replace despite evidence
of unread output.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review launch/l4 at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:5024`.

Change 472a802c40209b48cc3b61a8b06837f7c008bab5 (incomplete fix for late polls)

Synthesis found no handoff barrier in crates/farhelm-supervisor/src.
direct_agent/runtime.rs:7108-7109,7151-7157,7228-7248 records a delayed poll reply on the closed runtime.
runtime/tests.rs:15812-15836 explicitly shows known_run().unread false after close and true only after processing that
reply. service/teardown.rs:808-822 closes without joining that task, ends the host and can still fail, including at
survivor confirmation. Lines 342-353 then reopen. service/core/direct_agents.rs:4964-4971,5009-5025 copies known_run
once (direct_agent/runtime.rs:5061-5089,4816). A buffered reply processed after that copy updates only the old runtime.
With the host gone the successor cannot refresh it (runtime.rs:6068-6087). With no conversation already known and an
otherwise eligible row, service/core.rs:16002-16053,16102 reads the stale false on both admissions (10607 and
service/handlers.rs:1557), contrary to R-M429Y and R-650Q4. The failed-Delete test
service/core/tests/direct_agents.rs:8201-8244 waits for an already known outcome. Check the ordering by following the
old task through the copy. Preserve uncertainty at close for outstanding polls until resolved or synchronize the copy
with completion. Further ordering check removes the need for a socket buffering assumption. The poll can already have
returned Ok and the worker be descheduled before taking the state lock at direct_agent/runtime.rs:7238. close_shared at
6228-6249 sets a flag and wakes the worker without waiting. The outer stop deadline at 5978-5990 is for supervisor
shutdown. The join at service/teardown.rs:858-870 is for attachment forwarders only. The replacement runtime receives an
independent bool, so even a reply processed immediately after the copy cannot repair the successor. R-M429Y requires
refusal irrespective of actual output content.

Reviewer priority — other for missed refusal. Confidence: confirmed by source for the missed refusal. Whether the output
contains a previously unknown conversation is unverified. Evidence of losing user work would move it to highest.

Possible overlap — R-XJFA6 excludes paired rare faults, but a single failed teardown plus ordinary task scheduling need
not require two faults.

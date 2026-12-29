# A retained named Create can open the same conversation as a second session on adoption

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

After a failed launch leaves a Codex host behind, another session can resume the same chat. Recovering the first launch
can then put two agents on that conversation.

## Details

Review codex-12/l1 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Additional checks establish the checkpoint and retry path. In
crates/farhelm-supervisor/src/service/core.rs:12504-12511,12919,13385 a named Create holds a claim through publication
and puts its ID in the launch plan, not the new row's capture. service/core/direct_agents.rs:2010-2029,2079 puts that
plan in the host's initial checkpoint before the supervisor starts a runtime at 2166. An uncertain start with
unconfirmed cleanup (2254-2283) retains a Launching entry without runtime or capture (core.rs:13630-13660,12407-12427).
With the stopped source still captured, service/core/resume_goal.rs:254-290 misses this pending owner.
direct_agent/runtime.rs:5172-5181 only handles missing cores when there is a handle. A retry under the first key can
adopt that host after a second named Create under a different key. See core.rs:11885,11903 and
service/core/direct_agents.rs:2498-2522,2539-2575,2686-2703. Adoption takes a lifecycle lock but no thread claim and can
resume the initial checkpoint. Preserve the pending target independently of confirmed capture or exclude unresolved
hosts until settled. Verify by tracing a surviving unconfirmed start across this ordering. Source only.

Suggested bucket: high, concurrent writers and potential duplicate goal work. No established loss of work. Confidence:
likely, requires a surviving host with an opening still pending on recovery.

Possible coverage: R-KA324 and R-93YG7 exclude outside writers, but both launches are Farhelm's. The uncertain start can
be a process timeout, independent of R-DCCV6 filesystem failures.

Synthesis admission check: service/handlers.rs:320-350,412-451 permits a keyed named Create with an existing folder, no
bulk replace, no prompt and a matching request fingerprint. service/core.rs:10022-10053 serializes creates but releases
the guards on return. Use successive keys and then retry the original. The retained path requires no pinned child to
sweep (core.rs:13630-13660), a still-live host and no unreadable later launch (service/core/direct_agents.rs:2560-2575).
A timeout before obtaining the host's child is the relevant uncertainty. The second launch can use the same inactive
goal. No simultaneous admission required.

# A failed plain Restart whose undo cannot be saved can roll back a saved model or effort choice

Reviewed commit: 6cdee328d7356ed4797693dd1eeefcfc27f7f49b

## TLDR

After a failed plain Restart, the next retry can silently run with an older model or effort even though Farhelm had
saved the user's later choice.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `restart-1/l11` at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:4248–4262`.

Under crates/farhelm-supervisor/src, start with the documented case in direct_agent/INTERNALS.md:509–514 and
direct_agent/runtime/tests.rs:5439–5475. The ticker saved A, but after a journal gap the current runtime and its
checkpoint report B at an earlier positive offset. The pre-Restart save cannot replace A (store.rs:5546–5555). Plain
Restart resets A's offset to zero for the intended new host (:5330–5342). A definitive start failure whose undo fails
leaves that zero in place, yet service/core/direct_agents.rs:4248–4262 republishes the previous host under the claimed
generation, with replaced_launch false. direct_agent/runtime.rs:3174–3192,3270–3279 makes B available with a fresh
commit cache before and after adoption. When writes recover, the tick or retry (service/core/direct_agents.rs:3517–3555)
accepts B as newer than zero. Compare the gap test's recovered B with the plain case in
service/core/tests/direct_agents.rs:11285–11351, which assumes the saved and recovered choices match. Preserve the prior
host's acceptance floor on this recovery path, including subsequent reopenings, or prevent old-host writes from
superseding the saved pair. Caller verification: service/ticker.rs:1244 and service/core.rs:13678–13691 both invoke this
write. The latter does so before taking the next restart snapshot. direct_agent/acp.rs:5180–5207 retains the old reply's
position, and service/core/tests/direct_agents.rs:11339–11351 checks that an exited old host still offers its model
after adoption. CONTRACT/direct-agents.md:939 requires persistence across plain Restart.

Suggested bucket: other for wrong settings after exceptional recovery, no demonstrated conversation loss.

Confidence: confirmed by source only.

Possible cover: R-ZRWZT resets the position for a fresh host, not for reuse of the old one. R-DCCV6 excludes failed
direct undo from the ordinary storage failure allowance. The stale write itself succeeds after recovery.

Proposed drop: none

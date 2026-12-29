# Direct agent startup refusals still blame a terminal host

Reviewed commit: d8d3600691c6fa267c6811ff3f0f00a5722fbae3

## TLDR

A direct agent that fails to start can still send the user looking for a terminal problem.

## Details

Review hosts-13/l1 at d8d3600691c6fa267c6811ff3f0f00a5722fbae3 (incomplete fix of pre-existing wording).

Source inspection at crates/farhelm-supervisor/src/hosts/spawn.rs:618-626 turns nonzero starter exits into Refused.
crates/farhelm-supervisor/src/service/core/direct_agents.rs:2146-2161 passes the shared error unchanged under the new
agent process context. Its Display at hosts/spawn.rs:239 adds 'the terminal host did not start' ahead of the agent's own
reason. Name, Start and Abandoned at lines 229-245 do the same. Check the full chain on the existing failed-create path,
adapt these errors by flavor and assert the entire response excludes terminal host.

Suggested bucket: other, misleading diagnostic only. Confidence: confirmed from source.

Possible coverage: R-6GBV1. Additional source confirmation: service/handlers.rs:119 serializes the full error chain.
service/core/direct_agents.rs:2249 returns the failure into the common create path, where service/core.rs:13606 adds
another terminal-specific message when a managed checkout was allocated. Use neutral wording there too.

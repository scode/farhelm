# No test checks that an agent's ordinary create gets the 30-minute launch wait

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent can create a session from a template that builds a new sandbox, which may take up to thirty minutes. If a
change dropped the longer wait for that command, the agent would be told the outcome is unknown while the sandbox was
still being built, and no test would notice.

## Details

Bucket: `other`. A test gap; the product code is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-core-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-VG710 states the behavior and names this test; it does not cover the gap.
(crates/SHARED/agent-relay.md R-VG710)

Location: `crates/farhelm-proto/src/lib.rs:7299`.

`create_environment_has_its_own_tag_and_the_launch_wait` (`crates/farhelm-proto/src/lib.rs:7299-7362`) states in its doc
comment that `create` and `clone` may launch an environment too. Its body asserts `may_launch_environment` for
CreateEnvironment and Clone only, and false for Hosts, Stop and Delete. `AgentVerb::Create` is absent. R-VG710
(`crates/SHARED/agent-relay.md:254-263`) requires true for create-environment, create and clone, says the relay adds
`ENVIRONMENT_LAUNCH_WAIT` in one span, and names this test plus review as its enforcement. A search of crates/ finds the
predicate asserted only in `lib.rs` (7271, 7339, 7350, 7360, 7797), none for Create. The relay's addition
(`crates/farhelm-supervisor/src/service/agent_relay.rs:725-727`) and its injectable timeout `agent_environment_launch`
(`service/core.rs:418, 494`) appear in no test, so deleting that addition would also leave the suite green, although the
field's comment says it is injectable for tests. The product code is correct today (`lib.rs:2898-2902`), and its
exhaustive match does not protect against moving Create to the false arm.

Fix: add an `AgentVerb::Create` case to the positive assertions, and a relay test with a short injected launch
allowance, like the approval wait's.

Confidence: confirmed by source and search; not executed.

Possible cover: none.

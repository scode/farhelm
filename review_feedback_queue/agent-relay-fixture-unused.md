# A spec rule and a fake-agent script describe relay tests that no longer exist

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm's spec and test program describe an end-to-end test in which an agent started by Farhelm gets its start-up hint,
reads the manual it points to, and clones itself to another host. No such test exists any more. The steps are tested
separately, so this is mostly a stale rule and an unused script. Farhelm users are not affected.

## Details

Bucket: `other`. A stale rule and an unused fixture; no product misbehavior was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-harness-2/l2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-fixtures/src/fake_agent.rs:539`.

`agent_relay` (`crates/farhelm-fixtures/src/fake_agent.rs:539-600`, with `run_checkout_create` at 603,
`run_injected_hook` at 667 and `run_clone` at 819) prints POINTER:, INSTRUCTIONS:, CLONED:, CLONE-ERROR: and CREATED:
markers for a test to read. A repository search of Rust, Python, shell, TypeScript, TOML, YAML and Markdown (build
output, lore, plans and queue files excluded) finds no test or script that starts `--script agent-relay` or reads those
markers. The matches are the fixture crate, `crates/INTERNALS.md:60` and 205 (R-1W173) and spec-lore/frozen. The browser
spec that used it was removed; `docs/gpui/parity/approvals-and-agent-spawned-sessions.md:106-117` names the
replacements.

What covers the steps now: the hook's report by `crates/farhelm/tests/e2e/podman_environments.rs:48-62`, which takes the
injected SessionStart command from the launch's --settings and runs it through sh in the agent's own process with the
session's environment (the test then requires a resumable conversation at 1222-1224 and the same conversation after
Restart at 1309-1310 and 1370-1371); the `real_agent_capture` tests also depend on injected hooks but need real vendor
agents; the pointer text by `e2e/hook_identity.rs:2705-2760` (hook run directly) and 2923-2953 (the injected command,
with a cleared environment); the relay and clone by `e2e/agent_listing_real_stack.rs`, where the built command is a
child of the test process, and `e2e/agent_relay.rs` with scripted handlers.

What remains: `podman_environments.rs` captures the hook's output and does not check it, so no test was found that reads
the pointer from a hook run with its live session's credential, and none that goes from pointer to manual to clone
inside one session. This is a small gap. The main defect is a rule and about 350 lines of fixture that describe tests
which do not exist. The same search also finds no user outside the fixture crate for the flood-gated and mouse-modes
scripts or for --report-conversation.

How to verify: search crates and scripts for `agent-relay` and `CLONED:`.

Fix: drive the script from one Rust end-to-end test, or remove the script and R-1W173.

Reviewer's suggested bucket: other. A stale rule and an unused fixture; no product misbehavior found.

Confidence: confirmed by source search for the unused script. The remaining gap is likely: it rests on searches for
SessionStart, --announce and the pointer constant in crates/farhelm/tests.

Possible cover: R-1W173 (`crates/INTERNALS.md`) describes the stand-in but does not accept its absence.

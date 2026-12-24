# No test sees an agent's approved sandbox or container launch succeed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent can ask for a session in a new sandbox or container. Tests cover the approval card and the refusals, but none
lets an approved request succeed and checks that the agent gets the new session back. The code reads as correct.

## Details

Bucket: `other`. Missing coverage only; no wrong behavior found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-agent-requests-3/l2`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/farhelm-helm/src/agent_requests.rs:17173`

The environment-launch tests that press Allow are at `agent_requests.rs:17173` (the stand-in provider refuses the
build), 17235 (place changed), 17561 (size changed) and 18035 (clone source gone). Each ends in failure. A search of
crates/ and scripts/ for CreateEnvironment, AgentAllowed, --recipe, LaunchEnvironment and `LAUNCH_WAIT` found no
end-to-end or provisioning test of a successful agent environment launch.
`a_launch_reply_is_qualified_once_by_its_own_entry` (17716) checks only the id-qualifying helper. The 'still being set
up' answer after the wait limit (4951-4967) is untested too. R-4K56R ('the result is the new session's ID',
`agent_requests/CONTRACT.md`) names only 17173 as enforcement, with no review entry. Related:
`EnvironmentConsent::AgentAllowed` is constructed only at `agent_requests.rs:4942` and accepted at
`provisioning/tensorlake_add.rs:424`. No test Allows a Tensorlake launch with automatic creation off: the skip-off tests
at 17627 and 17673 are refused before the card, 17561 has it on, and container places never ask. R-VC2HW ('no separate
Tensorlake billing question even when automatic creation is off') names only 17038 and 17173. The test's own doc comment
does not claim success; the mismatch is in the spec's `enforced_by`.

Verify: read the final assertions of the four tests.

Fix: a stand-in provider that succeeds, with a scripted supervisor, asserting `AgentReply::Created` with the qualified
id; and an Allowed Tensorlake launch with automatic creation off that reaches preparation.

Confidence: high on the four tests; medium-high on the absence elsewhere (established by search).

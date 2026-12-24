# No test tries a template aimed at a sandbox's or container's own host entry

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A sandbox or container made for one session must not be usable as the destination of a saved template. The test
documented as covering creates and templates tries only a direct create, so the template half could break unnoticed. The
code reads as correct.

## Details

Bucket: `other`. Missing coverage of a second line of defense; no wrong behavior found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-agent-requests-3/l3`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/farhelm-helm/src/agent_requests.rs:16872`

`template_host_identities` and `template_host_row` (`agent_launch.rs:71-88`) filter out session-owned hosts. Their users
are `agent_requests.rs:2655`, 2684, 2724, 4118, 4172 and 4629. No unit test covers that filter, and no template in the
tests holds the identity 'owned-install', which occurs only in the fixture at 16418. The test at 16872 is documented as
'no create or template can aim at an environment's host entry' and is the only enforcement R-24Q9F and R-Y6BQB name,
with no review entry. Removing the filter would leave it green. Agent template writes resolve hosts through
`resolve_host`, which already excludes session-owned rows, so such a template would be unusual in practice.

Verify: read 16872 and search for owned-install.

Fix: store a template whose host is 'owned-install' and assert that creating from it is refused with no card and nothing
sent.

Confidence: high.

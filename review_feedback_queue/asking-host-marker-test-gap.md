# No test would catch a host list that always marks its first row as the asking machine

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent lists the user's machines, one row is marked as the machine the agent runs on. Two tests say they protect
that marker against marking the first machine, or always the desktop one, but both would pass with either bug. An
unrelated test catches the desktop bug, and none was found that catches the first-machine bug. The code is correct
today.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/agent_listing_real_stack.rs:1712`.

The doc of `the_shipped_agent_commands_are_answered_by_the_real_helm`
(`crates/farhelm/tests/e2e/agent_listing_real_stack.rs:1698-1716`) names a helm that marks 'the first row' or 'the local
row unconditionally'. Its fixture has one host and one session, so both mark the asserted rows (1763-1802).
`the_production_handler_marks_the_asking_hosts_row` (`crates/farhelm-helm/src/agent_requests.rs:7129-7169`) says the
same of its two-host fleet, but asks from the local host and asserts one marked row that is not the remote one. The
reviewer listed every test in that file that reads the marker or asks from a non-local host. None asks for the host list
from a non-local host with two or more hosts listed: 7143 and 16952 ask from the local host, and 16517 lists one host.
`hosts_are_projected_with_the_helms_own_phase_vocabulary` (6207-6245) projects each of two hosts separately with the
local one asking. It would catch a projection that marks every row, not one that marks by kind. The desktop-machine bug
is caught elsewhere: the environment test at `crates/farhelm-helm/src/agent_requests.rs:16493-16524` asks from an
environment host and requires its single row to be marked. The session marker is covered with a non-local asker by
`only_the_asking_session_on_the_asking_host_is_current` (6466-6477). Product code is right: `current: view.id == asking`
(5216). R-EZRYD (`CONTRACT/agent-cli-core.md`) cites the 7138 test.

How to verify: read the fixtures, or mark the first listed row in the Hosts arm (`agent_requests.rs:541`) and run the
tests above. No mutation was run.

Fix: in the 7138 test also ask from the remote host and assert that only its row is marked; correct the end-to-end
test's doc to what one host can show.

Reviewer's suggested bucket: other. A test gap over correct code.

Confidence: confirmed by source for the two tests; that no other test in the repository catches the first-row bug rests
on a search of `agent_requests.rs` and crates/farhelm/tests.

Possible cover: none known.

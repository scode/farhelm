# The test for the current-host marker asks only from the local host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

`farhelm agent hosts` marks the machine the asking agent runs on. The test for that asks only from an agent on the
user's own machine. A regression that always marked the user's own machine as current, even for an agent on a remote
server, would pass.

## Details

Bucket: `other`. Test gap only; the shipped listing is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-agent-requests-2/f1`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/farhelm-helm/src/agent_requests.rs:7138`

`the_production_handler_marks_the_asking_hosts_row` (`crates/farhelm-helm/src/agent_requests.rs:7138-7170`) says in its
doc comment that the fault to catch is a handler that marked 'the local row, or the first row'. Its fixture
`two_host_fleet` (6729-6765) takes the remote host down before the request, and the request's origin is `origin_of`(&h,
local) (7143). The assertions are: exactly one current row, and 'user@builder' not current. A handler that computed
current as kind == local, or as index 0 if the local row is listed first, satisfies both. The pure projection test at
6233-6246 also asks as host 1, which is the local row. Confined-origin coverage at 16516-16524 asserts hosts[0].current
for a listing filtered to the environment's own host, so a local-row marker would fail there, but only for an
environment origin, and a first-row marker would still pass. The review found no test of an ordinary connected SSH host
asking for the listing (grep over uses of `AgentVerb::Hosts` and .current). Production code is correct today:
`agent_host` compares view.id == asking (5206-5222).

Fix: ask from a connected SSH host as well and assert that its row is the only current one.

Confidence: confirmed from source, not by mutation run.

# A direct agent's reconnect delay never resets after a healthy connection

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm reconnects quickly the first few times it loses touch with a directly integrated agent. It never forgets those
losses, so after about six, however far apart, each later brief loss can leave the session Unknown, with prompts and
attaches refused, for up to ten seconds instead of a fraction of a second.

## Details

Bucket: `other`. A delay of at most 10 seconds with prompts refused; nothing is lost and the session recovers by itself.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-runtime-2/f2`, `sup-direct-runtime-3/f1`, `sup-direct-runtime-4/f1`,
`sup-hosts-2/f1`. Source and contract analysis only, unless the text says otherwise.

Location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:3692`. From reading the source; nothing was executed.

`backoff` is a local of run(), set to `RECONNECT_FIRST` (200 ms) once before the loop (`runtime.rs:3591`) and doubled
after every ended connection up to `RECONNECT_MAX` (10 s) (3692). Nothing else can write it.

Nothing outside run() resets it. `RECONNECT_MAX` is the only cap. The sleep itself can be cut short by shared.wake,
which a close notifies. `DirectAgentHandle::input` returns its refusal while the link is not Connected before it reaches
the notify, so a prompt typed while disconnected does not shorten the wait. A new runtime (Restart, or one reopened
after a failed Delete) starts again at 200 ms.

Fix: reset the backoff once a connection has been adopted, perhaps after it stayed up for a while so that a host that
fails right after adoption still backs off.

Suggested bucket: other. The delay is bounded, nothing is lost, and lost connections to a local socket are rare.
Confidence: confirmed from source.

Possible cover: none found. Terminal hosts keep their backoff across healthy runs on purpose
(`crates/farhelm-supervisor/src/service/core/host_handover.rs:1306`, 1439); I found no statement that this runtime means
to.

Three other reviewers found the same defect. They add:

- The waits are 200, 400, 800, 1600, 3200 and 6400 ms, then 10 s. The doubling runs after every `Ended::Lost` and
  `Ended::Refused`, also after a shortened wait. One outage of roughly 13 s or more of failed attempts is enough to
  reach the cap, for example a socket folder that fails its check for a while or a host that does not answer.
- Meanwhile attach is refused (`unserved_link`) and input is refused with "the agent's host is not connected right now".
- Any error from the host connection in serve() returns `Ended::Lost`, for example a request that misses ClientDeadlines
  on a loaded machine. How often a healthy local connection drops was not measured.
- No rule in the module's spec files names this delay. The terminal runtime counts reconnects within a window
  (`hosts/terminal.rs:370`), which does recover with time.
- A test could adopt a host, drop the connection seven times with a successful adoption between, and time the last
  re-adoption.

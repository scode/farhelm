# After lost output, a late Allow from an old view can approve a different permission request

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm can lose its connection to a running agent and pick it up again. If much of the agent's output was lost
meanwhile, a new permission request can get the same internal number as the one still on the user's screen. If the user
clicks Allow on the old one before that view is cut off, Farhelm approves the new action, which the user never saw.

## Details

Bucket: `highest`. An agent action runs without the consent the user believes they gave. The supervisor accepts the late
input and the ID can repeat, both confirmed from source. Uncertain: whether a shipped agent writes more than 32 MiB
while its question waits, and how often a live supervisor loses its connection to a host. If the first fails, `high` or
`other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-runtime-1/l7`, `sup-direct-acp-4/f1`, `sup-direct-acp-2/f7`,
`sup-direct-runtime-2/f4`, `sup-direct-runtime-3/f5`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: No rule accepts it. R-6A50T states the opposite guarantee, and R-5B6V2 accepts reused IDs
after such a gap for tool calls only. trailing-reattach-snapshot-before-old-link-removed.md is a neighbor (input
accepted from an attachment that is about to be replaced), but over a new helm connection and about prompts.

Location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:3211`. From reading the source; nothing was executed.

1. ID reuse: `acp.rs:4003` names a request `p{next_permission}`, saved in the checkpoint (423, 1498). After a restore
   with a journal gap, requests whose bytes were lost are not counted again, so the next request takes an ID already
   shown. `on_gap` steps `next_call` by `GAP_CALL_STRIDE` (`acp.rs:5025`) for this very reason but leaves
   `next_permission` alone. Option IDs are `o{index}`, so they match too.
2. Stale input is accepted: `DirectAgentHandle::input` (`runtime.rs:3211`) checks closed, link Connected and that a core
   exists, not which core the attachment came from. serve installs the new core and swaps the viewers channel under one
   lock, then publishes Connected (about `runtime.rs:4080`). It does not end attachments itself. `route_input`
   (`service/direct_stream.rs`) checks only that the channel still owns the attachment.
3. Window: the old attachment ends only when `DirectSender::stream` gets back to recv(), drains the buffered batches and
   sees Closed, and then a spawned detach takes the attachments lock. A sender parked in send() for a paused viewer does
   not look at recv() until the pause ends or `STALL_DETACH_TIMEOUT` (60 s, `service/core.rs:223`) passes. So the window
   is short normally and up to 60 s for a paused viewer.

Sequence: request p5 is made after the last checkpoint and shown; the host link drops; the host's journal overflows past
p5; the reconnect replays a tail with a gap; a later request, in that tail or live, becomes p5; the old viewer's Allow
for p5 with o0 arrives; `on_input` finds p5 and sends the approval.

Precondition: after a gap the driver cancels a request about a call it does not know as running (`tool_state_lost`,
`acp.rs` about 3895), so the later request must be about a call the agent started after the loss, or come after the loss
was cleared. That is the ordinary case for a new tool call. Without a gap the replay gives the same IDs to the same
requests, so this needs the gap.

Spec: R-6A50T says 'Input sent on an attachment reaches only the run its snapshot named: the supervisor ends an
attachment whose runtime re-adopts a host or is replaced'. R-ACCKR, on the other hand, plans for a retraction 'a viewer
sent to the runtime the rebuild replaced' reaching the new one, and makes queue ids fresh so it matches nothing; nothing
equivalent covers permission request IDs. R-5B6V2 accepts ID reuse after a gap only for tool calls, where the harm is a
fold choice, and itself describes the gap as reachable.

Fix: give each installed core a generation, hand it out with attach, and have DirectInput pass it so input() refuses
another generation. Also step `next_permission` over a gap as `next_call` is.

Verify: read input(), serve's install block and `DirectSender::send` together.

Suggested bucket: highest: it runs an agent action without the consent the user believes they gave. Confidence:
confirmed that input() accepts such input and that the ID can repeat; likely for the whole sequence, whose unobserved
part is an agent printing enough while a request waits to overflow the journal.

Possible cover: none found.

Four other reviewers found the same defect. What they add, by topic:

### Rules it breaks

R-N40W8 (`CONTRACT/direct-agents.md`): "Keys and clicks apply only to the displayed request and option on the same
connection. An ambiguous or stale choice does nothing." R-2G0T3 requires consent to the action the request was asked
with. R-6A50T goes on: "so a viewer that matched the run at attach need not check it again for each send". After a
re-adoption the run is the same, so the run check cannot catch this. The rule relies on the attachment having ended, and
that is the step that comes late. R-HCKBW gives the guarantee only for a viewer displaced by a takeover. R-ZE9PQ says a
re-adoption detaches the viewers, which holds only after this window. R-XJFA6 accepts some outcomes of two rare faults
together, but does not list a wrongly applied approval.

### How the window arises

- DirectInput holds only the DirectAgentHandle (`service/direct_stream.rs:264-267`), and `route_input` (306-350) checks
  only that the attachment in the map still has this channel and connection. RespondPermission matches the request ID
  and then the option ID (`acp.rs:4867-4891`). Option IDs are positional (`acp.rs:4007-4012`), so `o0` is commonly Allow
  in both requests.
- Viewers stay attached through the outage: `Ended::Lost` only sets the link (`runtime.rs:3675`). The old receiver
  closes at once on adoption, but the attachment leaves the map only after its sender task has seen that and
  `detach_naturally` has taken the attachments lock (`service/connection.rs:1327-1383`).
- A broadcast receiver drains its retained batches (up to `VIEWER_BACKLOG`, 4096) before it reads Closed, so a slow
  viewer that never pauses can also outlast the swap.
- The helm pauses the stream for a slow desktop at 2 MiB or 512 messages queued (R-9Z1BY). The sender then parks in
  `park_while_paused` (`connection.rs:1389-1412`), and a pause does not hold back input. A continuous pause ends in a
  stall detach after 60 s (R-HXE7S). A viewer that keeps pausing and resuming starts a new count each time, so 60 s is
  not a hard limit.
- Input handled while the link is not Connected is refused, and an answer after the detach is dropped, so only this
  window is open.
- The desktop is not at fault. It compares the request's content across a reattach (`release_rendered_ask` in `view.rs`)
  and clears its answering state on a new attachment (`view.rs:3492`). The click goes out on the old attachment before
  the client hears of the detach.

### What it takes

- A lost connection within a running supervisor: a socket error or close, a request or frame write unanswered for 10 s
  (`REPLY_DEADLINE`, `hosts/client.rs:173`), a malformed frame, a rejected or unexpected checkpoint, an input position
  mismatch, or another client taking the host over. No routine operation was found that causes one. The routine
  reconnect, `resume_deferred_output`, keeps the core, its request IDs and its viewers, so it is safe.
- The first request must not be in an accepted checkpoint (the interval is up to 2 s).
- The journal keeps 32 MiB after the latest checkpoint (`DEFAULT_AGENT_JOURNAL_CAP`) and trims only past that. The agent
  must write more than that with its question unanswered (another tool call in parallel, say). Reconnects start at 200
  ms and back off to 10 s, and the loss itself may have taken 10 s to notice.
- Without a trimmed request, replay gives the same ID to the same request, which is safe.

### Tests

None covers a permission answer from an attachment made before a gap.
`after_a_gap_only_a_call_started_since_can_be_asked_about` (`acp/tests.rs`) checks the action shown but never the
request ID. `a_pending_permission_survives_readoption` (`runtime/tests.rs:7397`) attaches after the re-adoption and has
no gap. The `p99` answers in `core/tests/direct_agents.rs:4586` and 4734 name a request that never existed. The
end-to-end `an_output_gap_while_no_supervisor_reads_is_recovered` has no permission request.

To verify: a runtime test with a small journal cap that drops the connection after request A is shown, trims A, replays
a gap plus a new tool call and request B, and sends an answer for A's ID through the old DirectInput before the sender
task runs.

### Fix

Tie input to the core the attachment was attached to, and refuse it once the viewers channel was replaced. That closes
the window for every kind of input. Alternatively mint request IDs that are never reused within the process, as queue
IDs are (R-ACCKR). A fixed stride in `on_gap` alone, as `next_call` has (`GAP_CALL_STRIDE`, `acp.rs:247`), leaves two
adoptions from the same checkpoint able to collide.

### Bucket views

Four of the five reviewers suggested highest. One suggested other, because no ordinary cause of a lost connection was
established. All rate the whole sequence as likely, not confirmed.

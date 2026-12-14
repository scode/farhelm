# Evicting a running tool call past MAX_OPEN_TOOLS lets a later permission request approve it empty

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd

## TLDR

If a turn runs enough concurrent tool calls to evict an older running call from the driver's open-tool cap, Farhelm
forgets that call's details and treats a later permission prompt for it as a fresh call, letting you click Allow without
seeing its earlier paths or diff.

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Evicting a running tool call past MAX_OPEN_TOOLS forgets its action, letting a later permission request treat it as a fresh empty call and allow it

Reviewer record `perm-whole-action/f4` (finding, log line 12); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:2981`.

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd (confirmed unchanged at HEAD
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b; interfaces with `perm-stream-id` commit `e51fdf7e`) Suggested bucket: highest
(security: if >256 running tool calls exist concurrently in a turn, `remember_call` silently evicts the oldest running
call from `self.state.calls`; a later `session/request_permission` referencing that evicted call's `toolCallId` without
repeating its full command/diff is then treated as a brand-new call with `CallAction::default()` and presented with an
Allow button instead of cancelled as an unkept running call per R-2G0T3 and R-N40W8. Bucket note: rare trigger
requiring >256 simultaneously running calls in one turn, but the route is established in shipped code and rarity does
not lower a `highest` bucket per `review_feedback_queue/AGENTS.md`) Confidence: confirmed (direct source inspection of
`remember_call` at `acp.rs:2976-2998` and `on_request` at `acp.rs:2599-2675`) proposed_drop: none possible_cover: none
Caveats: Only triggered if a turn has more than `MAX_OPEN_TOOLS` (256) simultaneously running (unended) tool calls
before `session/request_permission` arrives for one of the evicted calls, and that request omits
`title`/`locations`/`content` or retitles the call. TLDR: If an agent has more than 256 tool calls running at the same
time in one turn, Farhelm forgets the oldest running call. If the agent then asks permission for that forgotten call
using a short summary or omitting its diff/paths, Farhelm treats it as a new call and lets the user approve it without
seeing the action that was forgotten. Details: In `crates/farhelm-supervisor/src/direct_agent/acp.rs:2976-2998`,
`remember_call` bounds `self.state.calls` to `MAX_OPEN_TOOLS` (256): when full, it evicts the oldest ended call, or
index `0` (the oldest _running_ call) if all 256 are running. Nothing records that a running call was evicted in the
current turn.

When `session/request_permission` (`acp.rs:2599-2675`) later arrives naming the evicted call's `toolCallId` (for
example, `{"toolCallId": "t0", "title": "Run command"}` omitting the command/locations/content from `t0`'s earlier
`tool_call`), `self.running_call("t0")` returns `None`. `on_request` therefore sets `fresh = true` and
`base = CallAction::default()`, holds the request showing only `"Run command"` with empty `locations` and `body`, and
lets the user click Allow—violating R-2G0T3 ("A request about a running call whose action was not kept is cancelled
whatever fields it gives").

How to verify: In `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`, start `t0` (`title: "rm -rf ~"`,
`content: [text_part("rm -rf ~")]`, `status: "pending"`), then start `MAX_OPEN_TOOLS` additional running calls
`t1..=t256`, then send `ask("ask-1", json!({"toolCallId": "t0", "title": "Run command"}))`: observe `ask-1` is held with
`title: "Run command"` and empty body instead of cancelled.

Fix: Track a per-turn boolean (e.g., `running_call_evicted: bool` on `Turn` or `AcpState`, cleared when the turn ends or
on `/clear`, and saved in the checkpoint if needed) set whenever `remember_call` evicts a call with
`call.running == true`. While set, any `session/request_permission` whose `toolCallId` is not in `self.state.calls`
(i.e. `fresh == true`) cannot be distinguished from an evicted running call and must be cancelled with a warning naming
that too many running calls were open to establish its details.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-whole-action/f4` (finding), group `perm-whole-action`, findings log line 12

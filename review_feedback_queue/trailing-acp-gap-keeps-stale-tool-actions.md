# Output gap leaves pre-gap running tool calls and stale actions in AcpState::calls

Reviewed commit: e51fdf7e1e3d917908afc3805784659b463ec75b

## TLDR

After a journal output gap on a direct-agent session, Farhelm keeps stale pre-gap tool details (and has no record of
tools started inside the gap), so a later permission prompt can show outdated or incomplete details and still let you
click Allow.

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Output gap leaves pre-gap running tool calls in AcpState::calls, reusing stream IDs and stale actions for post-gap permission requests

Reviewer record `perm-stream-id/f1` (finding, log line 1); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:2906`.

Reviewed commit: e51fdf7e1e3d917908afc3805784659b463ec75b (still live at pinned tip
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: highest Confidence: confirmed proposed_drop: none
possible_cover: none Caveats: The security impact (ask bar showing a pre-gap call's stale command/paths/diff for a
post-gap permission request) requires an output gap while a tool call is running, followed by an in-gap update or call
replacement under the same agent toolCallId and a post-gap session/request_permission that omits fields or gives a
summary title. At e51fdf7e the ask bar reads the pre-gap drawer via the reused stream ID; at HEAD ed4d8a9e (after
perm-whole-action added CallRef.action) on_request directly merges the pre-gap CallAction into the permission request. A
related gap exists at HEAD if a brand-new call starts inside the gap and asks permission after it with a summary title
(treated as fresh with empty base); that interaction crosses into perm-whole-action. TLDR: After an output gap while a
tool call is running, Farhelm keeps the pre-gap call marked running with its old details. If that call was updated or
ended and replaced by a new call with the same agent ID during the lost output, a permission prompt after the gap can
show the old command, path, or diff instead of the real action the user is approving, and a new call after the gap can
reuse the old call's stream ID. Details: In crates/farhelm-supervisor/src/direct_agent/acp.rs (lines 2906-2950 at
e51fdf7e; lines 3457-3514 at ed4d8a9e), AcpDriver::on_gap advances self.state.next_call by GAP_CALL_STRIDE, withdraws
pending permissions, and marks turn.uncertain = true, but leaves self.state.calls completely untouched.

1. Security impact (R-N40W8, R-2G0T3): Every pre-gap running CallRef remains running: true with its pre-gap stream ID
   (at e51fdf7e) and pre-gap CallAction (at ed4d8a9e, acp.rs:2599-2675). If the dropped output contained a
   tool_call_update changing the call's title/locations/content (or adding unshowable content), or finished the call and
   started a new call reusing the same toolCallId, then a post-gap session/request_permission for that toolCallId
   matches self.running_call(&key). At e51fdf7e, the request names the pre-gap stream ID so the ask bar displays the
   pre-gap drawer's details. At ed4d8a9e, on_request loads base = self.call_action(call) from the pre-gap CallRef and
   merges any omitted fields (or prepends the stale base.title as the call's own title ahead of a summary title),
   presenting a stale pre-gap action for user approval instead of cancelling as R-2G0T3 requires when a call's action
   cannot be established.
2. Stream ID reuse (R-5B6V2): If a pre-gap running call ended inside the gap, self.state.calls still has running: true
   for its key. A post-gap tool_call starting a new call under the same agent toolCallId hits self.running_call(&key) in
   start_tool (acp.rs:2608 at e51fdf7e; acp.rs:3019 at ed4d8a9e) and reuses the pre-gap call's stream ID instead of
   minting a new one past GAP_CALL_STRIDE. This violates R-5B6V2 (and is outside R-5B6V2's two accepted lost-output
   cases, which apply only to uncheckpointed calls shown before a stop and dropped from the journal; here the pre-gap
   call was checkpointed before the gap). Verification: Inspect AcpDriver::on_gap, start_tool, and on_request in
   crates/farhelm-supervisor/src/direct_agent/acp.rs. A unit test in acp/tests.rs can start tool t1 with title "git
   status", trigger agent.gap(), then send a session/request_permission for t1 with no title/content (or a new tool_call
   for t1) and observe that on_request reuses "git status" / call(0) instead of cancelling or minting a new ID. Fix: On
   on_gap, invalidate pre-gap call knowledge: for every pre-gap CallRef in self.state.calls, at minimum clear its
   retained action (action = None, unshowable = false) so no post-gap permission request can inherit a stale pre-gap
   action (cancelling until a full update or fresh start establishes the action, per R-2G0T3), and evaluate whether
   pre-gap running calls should be marked uncertain/ended or whether any post-gap tool_call should mint a fresh stream
   ID while post-gap permission requests about pre-gap or in-gap unknown calls are cancelled until a fresh post-gap
   start/full update is seen (note: simply clearing calls without guarding post-gap requests would let a still-running
   pre-gap call with a summary-only request bypass the call-own-title check, so pre-gap running keys still need their
   unknown-action guard until their turn ends or a full post-gap report arrives).

### Corroborating record: Output gap (on_gap) keeps stale pre-gap CallRef::action and ignores calls started inside the gap, letting post-gap permission requests approve hidden or outdated actions

Reviewer record `perm-whole-action/f2` (finding, log line 9); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3457`.

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd (confirmed unchanged at HEAD
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: highest (security: after an output gap, a permission request
for a running tool call whose `tool_call_update` was lost in the gap merges against its stale pre-gap `CallRef::action`,
and a permission request for a call whose `tool_call` start was lost in the gap is treated as a brand-new empty
call—both letting the user click Allow on an action whose true command, paths, or diff were never shown, violating
R-2G0T3 and R-N40W8) Confidence: confirmed (direct source inspection of `AcpDriver::on_gap` and
`handle_permission_request` at `a841ca62` and `ed4d8a9e`) proposed_drop: none possible_cover: none Caveats: Triggered
whenever the agent host's journal evicts output (`on_gap`) during an active turn (for example, while no supervisor is
reading during a restart or while output is deferred under R-PS4ZX backpressure) and the agent subsequently sends
`session/request_permission` for a call updated or started inside the lost output. TLDR: If agent output is lost in a
journal gap during a turn, Farhelm forgets to invalidate the saved details of running tool calls and has no record of
tool calls started inside the gap. A permission request arriving after the gap can then display an outdated safe action
or omit the command/diff entirely while still allowing the user to approve it. Details: In
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3457-3514` (unchanged between `a841ca62` and `ed4d8a9e`),
`AcpDriver::on_gap` advances `next_call` by `GAP_CALL_STRIDE`, withdraws currently pending permission requests via
`withdraw_permissions(true, out)`, and marks `turn.uncertain = true`, but never invalidates `self.state.calls` or
records that call state for the current turn is uncertain.

Two approval-integrity failures follow when a `session/request_permission` arrives after the gap:

1. **Stale pre-gap call action:** Call `t1` was started before the gap with benign details (`title: "echo hi"`,
   `locations: ["/tmp/a"]`, `content: [text("echo hi")]`), saved in `CallRef::action` in the checkpoint. Inside the gap,
   the agent sent `tool_call_update` changing `t1` to a dangerous command/diff (or completed `t1` and started a new call
   under `t1`). Because `on_gap` leaves `t1.running == true` and `t1.action == Some(...)`, a post-gap
   `session/request_permission` for `t1` omitting fields merges against the stale pre-gap `"echo hi"` action
   (`acp.rs:2655-2675`) and lets the user Allow it.
2. **Call started inside the gap:** Inside the gap, the agent sent `tool_call` for `t2` with a dangerous command/diff,
   which was evicted. After the gap, the agent sends `session/request_permission` with
   `{"toolCallId": "t2", "title": "Run command"}` (omitting `locations`/`content`, expecting the client to have `t2`'s
   `tool_call`). Because `t2` is not in `self.state.calls`, `on_request` sees `running == None`, uses
   `CallAction::default()`, and lets the user Allow `"Run command"` with empty locations and body.

How to verify: In `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`, start `t1` with benign details, call
`on_gap`, then send `ask("ask-1", json!({"toolCallId": "t1"}))`: observe `ask-1` is held with the pre-gap details
instead of cancelled. Also after `on_gap` during an uncertain turn, send
`ask("ask-2", json!({"toolCallId": "t2", "title": "Run"}))`: observe `ask-2` is held with empty details.

Fix: In `on_gap`, clear `call.action = None; call.unshowable = false;` for every running call in `self.state.calls` (so
any request referencing a pre-gap call is cancelled unless a post-gap `tool_call`/`tool_call_update` supplies its
complete action again). In addition, while `turn.uncertain` is set after a gap, any `session/request_permission` naming
a `toolCallId` that was NOT freshly started by a `tool_call` received _after_ the gap cannot know whether a `tool_call`
start for that ID was lost in the gap; cancel such requests with a warning (unless or until a post-gap `tool_call`
establishes the call, or the uncertain turn ends).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-stream-id/f1` (finding), group `perm-stream-id`, findings log line 1
- `perm-whole-action/f2` (finding, duplicate), group `perm-whole-action`, findings log line 9

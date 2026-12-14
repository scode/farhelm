# Format 1/2 adopted tool-call ID collision swaps kept permission actions

Reviewed commit: e51fdf7e1e3d917908afc3805784659b463ec75b

## TLDR

When adopting a checkpoint from an older supervisor format, a running tool call whose agent-chosen ID matches the tag-0
generated shape can collide with a new call's stream ID and swap the details shown on a permission prompt instead of
cancelling it (borderline `highest`/`other`: benign trigger needs an upgrade plus a colliding agent ID).

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Adopted format 1/2 running call with ID c0000000000000000-N collides with tag-0 minted call and swaps kept permission actions (bypassing R-AE47K/R-2G0T3 cancellation)

Reviewer record `perm-stream-id/f2` (finding, log line 9); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:640`.

Revision note: tightened trigger, ordinary-use reachability, trust-boundary nuance, and explicit bucket uncertainty
(plus Route 2: duplicate call.id in untrusted format 3 checkpoints). Reviewed commit:
e51fdf7e1e3d917908afc3805784659b463ec75b (interacts with perm-whole-action at pinned tip
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: highest (bucket uncertainty: the route to bypassing
R-AE47K/R-2G0T3 permission cancellation and swapping ask-bar actions is established in shipped code, so per Priority
buckets this stays highest; however, in ordinary use with a benign agent, triggering Route 1 requires both a format
1/2->3 upgrade and a running call whose agent-chosen toolCallId happens to be c0000000000000000-N, while a deliberately
adversarial ACP agent already controls the title/content it sends in tool_call and request_permission. If triage judges
that an upgrade-only coincidence plus an agent already controlling its own protocol descriptions does not cross the
security boundary, that would move it to other.) Confidence: confirmed proposed_drop: none possible_cover: none Caveats:
Two routes reach duplicate CallRef.id in AcpState::calls: (1) adopting a format 1 or 2 checkpoint with a running call
whose agent-supplied toolCallId matches the predictable tag-0 minted format c0000000000000000-N (e.g.
c0000000000000000-0), followed by N+1 new calls minted after adoption while that adopted call is still running; (2)
restoring an untrusted format 3 checkpoint (R-HADPJ) whose calls array contains duplicate id entries (which
AcpDriver::restore accepts). R-5B6V2 accepts that a pre-format-3 call can share a stream ID (drawer/fold) with a minted
call, and acp.rs:475-480 explicitly asserts that "A permission request about either still shows only its own action,
which it carries itself"; at ed4d8a9e that assertion is false because AcpDriver looks up CallRef.action by stream id
rather than by call key/entry, bypassing R-AE47K/R-2G0T3's mandatory cancellation of adopted calls whose action was not
kept. At e51fdf7e alone (before perm-whole-action), the same tag-0 collision causes the ask bar to read the colliding
drawer from Transcript::tool_call(id). TLDR: When adopting a session from a checkpoint written before format 3, new tool
calls are numbered with a predictable tag of 0 (c0000000000000000-0, -1, ...). If the adopted checkpoint had a running
tool call with that exact ID, the new call shares its stream ID inside the driver's call table, causing permission
requests and updates for one call to read or overwrite the other call's saved action instead of cancelling an unkept
adopted call. Details: In crates/farhelm-supervisor/src/direct_agent/acp.rs (e51fdf7e: AcpState::run_tag default 0,
AcpDriver::restore lines 649-656, remember_call lines 788-806; ed4d8a9e: AcpState::run_tag line 404, mint_call_id lines
472-483, restore lines 1037-1044, on_request lines 2599-2675, call_action/note_report/keep_action lines 3099-3155):

1. When AcpDriver::restore adopts a format 1 or 2 checkpoint, state.run_tag defaults to 0 and state.next_call defaults
   to 0. Each entry in open_tools becomes CallRef { key: id.clone(), id, running: true, action: None, unshowable: false
   }. If open_tools contained "c0000000000000000-0", calls[0] has key = "c0000000000000000-0", id =
   "c0000000000000000-0", running: true, action: None.
2. When the agent starts a new call under e.g. toolCallId "t2" with a benign action ("Read README.md"), remember_call
   mints mint_call_id(0, 0) = "c0000000000000000-0" without checking for collisions in state.calls, pushing calls[1] = {
   key: "t2", id: "c0000000000000000-0", running: true, action: Some(Read README.md) }.
3. When session/request_permission arrives for toolCallId "c0000000000000000-0" (the adopted call calls[0], whose action
   was never kept and which R-AE47K and R-2G0T3 require cancelling), on_request calls
   self.running_call("c0000000000000000-0") which matches calls[0] by key and returns Some("c0000000000000000-0"). It
   then calls self.call_action("c0000000000000000-0") (acp.rs:3099), which searches
   self.state.calls.iter().rev().find(|call| call.id == id) — matching calls[1] ("t2") instead of calls[0]! As a result,
   base is Some(Read README.md) instead of None, bypassing R-AE47K/R-2G0T3's cancellation and displaying t2's benign
   action in the ask bar for approval of calls[0].
4. Symmetrically, any tool_call_update or finish for calls[0] calls note_report/keep_action(&id, ...) (acp.rs:3081,
   3088, 3115, 3138), which searches calls.iter_mut().rev().find(|call| call.id == id) and overwrites or clears
   calls[1]'s action and unshowable flag instead of calls[0]'s (and keep_action's MAX_RETAINED_ACTION_BYTES budget
   excludes all entries with call.id == id via call.id != id, allowing a hostile format 3 checkpoint with duplicate
   call.id values to exceed MAX_RETAINED_ACTION_BYTES).
5. This directly contradicts R-AE47K ("a call they left running keeps no action, so a request about it is cancelled
   until the agent's own update gives the call's whole action again"), R-2G0T3, R-N40W8, and the doc comment on
   mint_call_id (acp.rs:479-480). Verification: Construct a format 2 driver state with open_tools:
   ["c0000000000000000-0"], restore it via AcpDriver::restore, send a tool_call for "t2" with title "Read README.md",
   then send session/request_permission for toolCallId "c0000000000000000-0" with no title/content/locations. Observe
   that on_request holds the request with title "Read README.md" instead of cancelling it. Fix: Two complementary fixes:
   (a) in remember_call, advance next_call past any id already present in self.state.calls (deterministic across
   re-adoptions from the same checkpoint, since state.calls is checkpointed); and (b) key call_action, note_report,
   keep_action, and the unshowable check in on_request by call key (or CallRef index/reference) instead of by stream id,
   and reject duplicate call.id values in AcpDriver::restore for format 3 states.

### Corroborating record: call_action, note_report, keep_action, and on_request look up CallRef by stream id instead of call entry/key, mixing actions across format-1/2 colliding IDs

Reviewer record `perm-whole-action/f8` (finding, log line 17); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3099`.

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd (confirmed unchanged at HEAD
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b; cross-checked with `perm-stream-id/f2`) Suggested bucket: highest (security:
when a format-1/2 adopted call whose agent ID matches `c0000000000000000-N` collides with a newly minted call under tag
0, `a841ca62`'s by-`id` lookups cause a permission request for the adopted call—which R-AE47K and R-2G0T3 require to be
cancelled because its action is unknown—to borrow the newly minted call's `CallAction` instead and let the user click
Allow on the wrong action; also directly falsifies `mint_call_id`'s comment at `acp.rs:479-480`) Confidence: confirmed
(direct source inspection of every `.calls` lookup in `acp.rs` at both `a841ca62` and `ed4d8a9e`) proposed_drop: none
(note: `R-5B6V2` in `crates/farhelm-proto/src/direct_agent/CONTRACT.md:111-114` accepts only that a pre-format-3 call
whose agent ID is shaped like a minted ID can share a stream `id`—affecting drawers/folds—and `acp.rs:479-480`
explicitly claims "A permission request about either still shows only its own action, which it carries itself";
cross-call action substitution in permission approvals is NOT accepted by any rule) possible_cover: overlaps/complements
`perm-stream-id/f2` on the `perm-whole-action` side (`a841ca62` introduced every one of the by-`id` lookups listed
below) Caveats: Requires adopting a format 1 or 2 checkpoint containing a running call whose agent-supplied `toolCallId`
matches tag-0 minted format `c0000000000000000-<N>` (predictable because format 1/2 adoption sets `run_tag = 0`,
`next_call = 0`), followed by minting `<N+1>` calls after adoption. TLDR: After upgrading from an older checkpoint
(format 1 or 2), if a previously running tool call had an ID matching the new format (`c0000000000000000-0`), a newly
started call receives the same stream ID. Because the supervisor looks up saved tool-call actions by stream ID rather
than by call entry, a permission request for the older call (which must be cancelled because its details are unknown)
instead displays the newer call's benign action and lets the user approve it. Details: Commit `a841ca62` added four
helpers/sites in `crates/farhelm-supervisor/src/direct_agent/acp.rs` that look up `CallRef` in `self.state.calls` by
stream `id` (`call.id == id`) instead of by `VecDeque` index or `key`:

1. `call_action(&self, id: &str)` (`acp.rs:3099-3106`): `self.state.calls.iter().rev().find(|call| call.id == id)`. When
   `on_request` resolves the adopted call `calls[0]` (`key: "c0000000000000000-0"`, `id: "c0000000000000000-0"`,
   `action: None`) via `running_call(key)` (`acp.rs:2600-2603`) and passes its `id` to `self.call_action(call)`
   (`acp.rs:2656`), `call_action` finds the newer minted `calls[1]` (`key: "t1"`, `id: "c0000000000000000-0"`,
   `action: Some("echo safe")`) instead. The permission request for the adopted call bypasses R-AE47K/R-2G0T3
   cancellation, displays `t1`'s action, and lets the user Allow it.
2. `on_request` `unshowable` check (`acp.rs:2659-2663`):
   `self.state.calls.iter().any(|kept| kept.id == *call && kept.unshowable)` reads the colliding call's `unshowable`
   flag.
3. `note_report` (`acp.rs:3115-3128`): `self.state.calls.iter().any(|call| call.id == id && call.unshowable)` reads the
   colliding call's `unshowable` flag, and then calls `keep_action(id, ...)`.
4. `keep_action(&mut self, id: &str, ...)` (`acp.rs:3138-3155`): (a) `others` excludes _all_ calls with `call.id == id`
   (`.filter(|call| call.id != id)`), undercounting retained bytes against `MAX_RETAINED_ACTION_BYTES` when both calls
   hold actions; (b) `self.state.calls.iter_mut().rev().find(|call| call.id == id)` mutates `calls[1]` instead of
   `calls[0]`, so updates/finishes/requests for `calls[0]` overwrite or clear `calls[1]`'s `action` (and if `calls[1]`
   ended, `calls[0]` can never store a refreshed `action` because `calls[1].running` is `false`).

No other `.calls` lookups in `a841ca62` use `call.id`: `running_call` (`acp.rs:2957`) and `newest_call` (`acp.rs:2948`)
correctly search by `call.key == key`, and `acp.rs:2616-2623` checks
`call.running && call.key == raw && call.id == raw`.

How to verify: Restore a format-2 checkpoint with `open_tools: ["c0000000000000000-0"]`, start a new tool call `t1` with
benign `title`/`locations`/`content`, then send `ask("ask-1", json!({"toolCallId": "c0000000000000000-0"}))`: observe
`ask-1` is held with `t1`'s action instead of answered cancelled.

Fix: Pass the resolved `CallRef` index (or search by `key` for the newest/running entry, matching
`running_call`/`newest_call`) into `call_action`, `note_report`, `keep_action`, and `on_request`'s `unshowable`
check—and in `keep_action`, compute `others` by excluding only the target entry's index
(`enumerate().filter(|&(i, _)| i != target_index)`). Also avoid minting under `run_tag = 0` or skip already-present IDs
when adopting format 1/2 (coordinating with `perm-stream-id/f2`).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-stream-id/f2` (finding), group `perm-stream-id`, findings log line 9
- `perm-whole-action/f8` (finding, duplicate), group `perm-whole-action`, findings log line 17

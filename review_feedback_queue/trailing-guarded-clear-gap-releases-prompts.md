# Output gap during Guarded /clear can release held prompts without confirming Guarded mode

Reviewed commit: 65e1e086b016ca3064d78f5948fe6b3004e62a4c

## TLDR

If agent output overflows the journal during a Guarded `/clear`, Farhelm can drop the pending mode confirmation, return
to Ready, and release held prompts without confirming the new conversation is actually Guarded (borderline
`highest`/`high`: requires a >16 MiB stdout overflow during `/clear` setup combined with a refused or lost mode change).

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Output gap during a Guarded ACP /clear releases held prompts without confirming SetMode or guarding against a lost mode switch

Reviewer record `acp-approvals-mode/l1` (finding, log line 2); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:2074`.

Revision of lead l1 into a finding after inspecting full acp.rs (commit 65e1e086b016ca3064d78f5948fe6b3004e62a4c and
ef99b7eba9468d6846b4bb01a65d079b99a6ae7f) and R-BWGME / R-3CZP5.

Reviewed commit: 65e1e086b016ca3064d78f5948fe6b3004e62a4c, ef99b7eba9468d6846b4bb01a65d079b99a6ae7f Suggested bucket:
highest (uncertainty: an actual unguarded execution requires a >16 MiB stdout journal overflow during /clear setup in
which the agent either refused session/set_mode after previously emitting current_mode_update("auto") or switched out of
Guarded during SetMode/SetConfig inside the lost output; because no real agy acp version has been observed doing
this—the same source-only premise as commits 65e1e086 and ef99b7eb—if that agent-side step is judged an unestablished
route under the 2026-10-22 bucket rule, this moves to high or other; showing a real agent or test-harness case where
SetMode fails or mode reverts inside a gap would confirm highest) Confidence: confirmed (source analysis of
acp.rs:2074-2110 and acp.rs:3483-3490; behavior is directly asserted by unit test
a_guarded_clear_keeps_an_asking_mode_reported_before_a_gap) proposed_drop: none possible_cover: none Caveats: Commit
65e1e086 deliberately removed guard_unconfirmed in clear_cut_short and added unit test
a_guarded_clear_keeps_an_asking_mode_reported_before_a_gap asserting that a pre-gap current_mode_update("auto") lets a
Guarded /clear finish after an output gap loses the session/set_mode reply. CONTRACT.md R-BWGME (lines 777-782) says:
"after, the new one goes on with a warning that its model or effort may not be the old ones, unless Guarded was not yet
confirmed and the new conversation is not already in an asking mode, or the agent reported it switched to a mode that
does not ask, either of which fails the run (R-3CZP5)." That sentence describes the behavior rather than stating an
accepted gap for lost SetMode refusals or unseen mode-loss updates during a gap, and its phrasing ("unless Guarded was
not yet confirmed and the new conversation is not already in an asking mode") is in tension with trusting an unconfirmed
current_mode_update("auto") when session/new opened in YOLO and SetMode never answered. TLDR: When a Guarded Antigravity
(ACP) session runs /clear and heavy agent output overflows the host's output buffer before the agent finishes switching
modes or applying model/effort settings, Farhelm assumes the new conversation is still in Guarded mode and immediately
sends queued prompts to it—even though the lost output could have contained a refusal of the Guarded switch or a mode
change back to YOLO. Details: In crates/farhelm-supervisor/src/direct_agent/acp.rs:2074-2110 (clear_cut_short, called
from on_gap at lines 3483-3489 when self.state.phase == Phase::Clearing and !self.clear_request_unsent(unsent)), after
session/new has named the new conversation (opened == true), clear_cut_short drops all pending Call::SetMode { startup:
true } and Call::SetConfig { startup: true } requests and checks only
`if opened && plan.guarded && self.guard_not_applied(..., out)`. Because guard_not_applied (line 1582) returns false
whenever self.current_mode_is_guarded() is true, clear_cut_short transitions to Phase::Ready (line 2098) and on_gap
immediately calls self.send_queued(now_ms, out) (line 3487) in two unverified cases:

1. Unconfirmed Guarded switch: session/new opened in an unrestricted mode (e.g. yolo), the driver sent
   session/set_mode("auto"), the agent emitted current_mode_update("auto"), and an output gap occurred before
   session/set_mode replied. The reply is never confirmed (unlike ef99b7eb's startup/clear invariant that a Guarded
   session waits for a real session/set_mode reply before releasing work), and the lost output could have held a
   session/set_mode refusal or a revert to yolo.
2. Lost mode update during clear setup: after Guarded was set (or opened in auto), Call::SetConfig { startup: true } is
   in flight for carried model/effort, and an output gap drops stdout. Commit 65e1e086 specifically hardens against an
   agent switching out of Guarded during SetConfig, and initial startup on_gap (lines 3491-3497) fails the run on any
   output gap during startup setup. During a Guarded /clear, however, an output gap that could have dropped
   current_mode_update("yolo") still transitions to Ready and dispatches all held prompts. How to verify: Inspect
   crates/farhelm-supervisor/src/direct_agent/acp.rs:2074-2110, 3483-3497 and
   crates/farhelm-supervisor/src/direct_agent/acp/tests.rs (a_guarded_clear_keeps_an_asking_mode_reported_before_a_gap).
   Fix: In clear_cut_short, when opened && plan.guarded, fail the run whenever a Guarded switch (Call::SetMode {
   startup: true } or StartupStep::SetMode) was still unconfirmed—or conservatively whenever any setup step of a Guarded
   clear is cut short by an output gap (matching startup on_gap)—rather than trusting pre-gap current_mode_is_guarded()
   across lost output, and align R-BWGME and a_guarded_clear_keeps_an_asking_mode_reported_before_a_gap accordingly.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-approvals-mode/l1` (finding), group `acp-approvals-mode`, findings log line 2

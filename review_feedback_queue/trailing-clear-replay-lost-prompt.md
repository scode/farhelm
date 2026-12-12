# A later queued prompt can disappear without a delivery warning when a clear finishes during recovery

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

A reconnect can lose a later queued prompt and erase its delivery warning when the clear finishes.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### A later queued prompt can disappear without a delivery warning when a clear finishes during recovery

Reviewer `queue/q5`, log line 59, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:875-886,991-1001,2191-2208`

TLDR A later queued prompt can disappear without a delivery warning when a clear finishes during recovery. Source review
only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Same missing-warning root as clear:l16. Count once. A recorded
session/new is outstanding, a further /clear discards the held queue, and the empty snapshot allows a new desktop prompt
through (crates/gui/farhelm-gui/src/direct_agent/view.rs:1369-1378,1407-1438,1539-1551). The driver holds that prompt
while Clearing (crates/farhelm-supervisor/src/direct_agent/acp.rs:1633-1645,2266-2287). Lose the host link before this
later submission is saved. An independent desktop reattach can still see it held. service/handlers.rs:1798-1817 filters
only a missing host, direct_agent/runtime.rs:1536-1538,1765-1786,1966-1982 serves the old core during Unavailable. GUI
view.rs:1154-1166,1225-1227 then consumes the sending slot as R-A70GF GUI direct_agent/CONTRACT.md:96-104 prescribes.
The runtime's next adoption emits the queued-prompt warning into the old transcript (:840-886,2191-2208). A replayed
successful opening resets it before reattachment and drops fresh events (:994-1001,1895-1906), repeating only any
separate discard-risk warning. GUI direct_agent/transcript.rs:290,627-630,673-679 replaces held, history at
view.rs:1814-1820 lacks the never-echoed text, and the cleared draft and drained queue offer no backup. A substantial
submission can disappear from every recovery surface. This route needs no other agent. That alternative is unavailable
at crates/farhelm-helm/src/agent_requests.rs:309,347,457-462 and CONTRACT/agent-integration.md:177-178 R-JWP00, which
also limits the other-agent premise in restore:r14. Supervisor direct_agent/CONTRACT.md:347-354 R-650Q4 allows rollback
but requires “each lost message or queued prompt gets a warning.” possible_cover R-BWGME:528-530 excludes old
conversation events, not fresh recovery warnings. Carry these notices through replay until visible in the new snapshot.

Check a distinct later send with a prior held snapshot and replayed answer, unlike runtime/tests.rs:1391-1449. No
automatic retry.

Bucket highest for the combined silent loss of submitted work, uncertain because checkpoint rollback itself causes the
loss and the warning alone cannot restore text. High for warning omission in isolation as in clear:l16.

Confidence confirmed from source conditional on this ordering, no execution. Separate from q4 (second disconnect loses
discard warning), restore:r4 (intentional Restart) and r8 (delivery gap). proposed_drop false.

### Replaying a clear can erase the runtime warning about a missing prompt

Reviewer `clear/l16`, log line 64, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1985-2009,867-875,1676-1685`

Reviewed commit 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f, reconciled at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
While a clear is opening, a later queued prompt can be lost on a host reconnect and the replacement conversation can
hide the delivery warning. Reviewed runtime.rs:1985-2009,867-875,1676-1685.

At tip crates/farhelm-supervisor/src/direct_agent/runtime.rs:2191-2210 installs a restored core before processing tail
output. :829-887 compares live unrecorded messages and missing queued prompts with the saved state, writing warnings
into the restored transcript. If a recorded session/new completes on replay, :994-1001 resets the transcript and
:1895-1906 drops pending events. A viewer attaching afterward sees neither the missing prompt nor its warning. Only
discard risk is reissued, not this loss.

R-650Q4 CONTRACT.md:347-354 explicitly requires “each lost message or queued prompt gets a warning” in addition to the
discard warning. Same missing-queue case as queue q5. q4 requires another disconnect and concerns a different warning,
about discarded prompts still running. restore r4 concerns deliberate Restart rather than live replacement.
R-D4659:220-222 is dormant so reliance on another agent as a shipped sender is withdrawn. This is a runtime warning
violation regardless of a desktop's own uncertainty display, not proof the user's only copy was lost. Carry
missing-input warnings across replay until reflected in the fresh snapshot.

Bucket high.

Confidence confirmed by source for warning loss, contingent on reconnect before the later checkpoint. No execution.
Potential highest requires established loss of unrecoverable work.

possible_cover none. proposed_drop false. Viewer route explicitly supported by R-BWGME CONTRACT.md:523-531 and
R-S4ME6:678-680. runtime/tests.rs:1391-1449 holds a viewer's SendPrompt during an opening but checkpoints that addition
before the discard, testing the opposite loss.

R-JWP00 CONTRACT/agent-cli-core.md:689 and CONTRACT/agent-integration.md:177 exclude agent prompt. q4 differs because
runtime.rs:439,501 initialize repeat_discard_warning false, :883-886 sets it only on old.unrecorded_discard and :910-912
clears that marker on storage. A second replacement before storage of the warning does not inherit the marker from the
first replacement. R-BWGME:528-529 excludes old conversation events, not newly generated recovery warnings. No separate
finding for q4 in this group.

At tip view.rs:1369-1383,1416-1437 a live Ready desktop can send while clearing (R-ZE9PQ:593-595). acp.rs:2264-2287
queues the prompt. runtime.rs:813-816 requests urgent storage, but :2398-2404,2455-2476 does not atomically store it
with acceptance. Loss requires the connection to break before the newer checkpoint sticks, with the opening response
available to replay. Desktop view.rs:1154-1179 can separately restore missing text for its own post-clear send.
Therefore this is a missing supervisor warning, not a claim every desktop loses all recovery information.

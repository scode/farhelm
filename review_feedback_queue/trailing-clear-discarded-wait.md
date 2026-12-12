# After a failed clear write, the desktop can still show a dropped prompt as waiting

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

When the agent stops reading during a clear, a dropped prompt can still appear to be waiting and hold up later sends.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The session-status filter covers an incorrect account after partial failure. The independent check (DR18 and DR19) found
a further consequence here. The desktop actually stops dispatching.

### After a failed clear write, the desktop can still show a dropped prompt as waiting

Reviewer `clear/l22`, log line 89, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location —
`crates/farhelm-supervisor/src/direct_agent/acp.rs:1406-1431, crates/farhelm-supervisor/src/direct_agent/runtime.rs:861-885,1001-1014`

TLDR: If the agent stops reading during /clear, the transcript can warn that a prompt was dropped while the desktop
still says it is queued at the agent or sending.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 a viewer can send during the clear
(crates/gui/farhelm-gui/src/direct_agent/view.rs:1369-1383,1416-1437) or reattach and see a held prompt in the new
snapshot (crates/farhelm-supervisor/src/direct_agent/runtime.rs:1341-1355). On a live Discarded acknowledgement or later
inherited-write failure, runtime.rs:1173-1209,1266-1271 and acp.rs:2479-2487,1537-1563 empty the queue, emit warnings
and return to Ready. No UserPrompt, failure phase or viewer reset follows (runtime.rs:976-1008,1326-1333). GUI
transcript.rs:290,357-385,498-500,515-516 cannot remove the held row from a warning.
view.rs:1090-1095,1154-1180,1374-1375,3207-3229 keeps showing the pending item and holding the local queue until
reattach or session end.

R-BWGME supervisor direct_agent/CONTRACT.md:548-550 requires these prompts to be dropped. GUI direct_agent/CONTRACT.md
R-A70GF:96-112 explicitly discusses a refusal with an unnamed warning. This prompt was accepted and then removed.

R-89Q4W INTERNALS.md:97-99 relies on fresh state when a held item disappears without an echo. Send a queue refresh or
specific undelivered status for this transition.

Check a viewer already attached before the write failure, including one that saw the held list on entering setup.

Bucket other for conflicting delivery state. Broken stdin cannot carry later work anyway.

Confidence confirmed from source conditional on the process and stdout remaining alive.

possible_cover R-A70GF:111-112 “a prompt the supervisor refuses” applies to refusals only. proposed_drop false. Incoming
queue q19 corroborates this same dropped-prompt/blocked-gate path. Consolidate as one issue. send s21 concerns a prompt
already taken for a turn, whereas this prompt never left the driver's held list for delivery.

### A failed clear can leave a dropped prompt shown as waiting and block the desktop queue

Reviewer `queue/q19`, log line 76, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1537-1563,2479-2487`

Reviewed 21123d0a545e5c3502fb3924dd0631ef3d02af7c queue-refresh interaction at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.
TLDR When the agent stops reading during a clear, the desktop can keep a dropped prompt marked queued even after the
host says it was lost. Before a clear request or setup write resolves, a later viewer send waits
(crates/farhelm-supervisor/src/direct_agent/acp.rs:1633-1645,2266-2287). A reattach can list it held
(runtime.rs:1341-1354,1765-1786). A live Discarded acknowledgment at runtime.rs:1266-1270,1197-1208 reaches
acp.rs:2479-2487,1537-1563,790-795. It empties the queue with warning notices but keeps the ready phase (:2490-2497) and
sets neither reset effect. runtime.rs:984-1001,1895-1906 publishes notices only. GUI
direct_agent/transcript.rs:290,357-387,498-518 retains the row, GUI view.rs:1369-1378,3207-3220 displays it and blocks
later sends. Another /clear now sees an empty queue so does not refresh it on discard either. runtime/tests.rs:1650-1710
checks host state, not a viewer holding that snapshot.

R-BWGME supervisor direct_agent/CONTRACT.md:548-550 requires dropping the work.

R-05KGH supervisor direct_agent/INTERNALS.md:96-100 explains “A discarded prompt will never have a delivery event to
remove its row.” GUI R-F20D9 CONTRACT.md:240-243 and R-89Q4W INTERNALS.md:97-102 describe the held gate. Signal a viewer
refresh on this nonempty drop independently of the user-discard checkpoint marker.

Check a held snapshot followed by a live discarded write with stdout still open.

Bucket other.

Confidence confirmed by source for stale state, no execution. The broken stdin already prevents actual delivery, no
additional work loss claimed. Requires an agent that remains running, reattach or exit repairs the display.

possible_cover R-BWGME:538-541 avoids another replacement on an agent refusing or answering invalidly, distinct from
this broken write. No explicit gap accepting false held state. proposed_drop false. The drop path predates this patch,
which newly refreshes held rows for user discards only. Concrete queue-snapshot route without an independent desktop
disconnect. While session/new waits, submit the next prompt. Its successful opening with outstanding setup creates a
fresh transcript (acp.rs:1409-1417) and detaches the viewer (runtime.rs:994-1001,1895-1906). The reattach during a
blocked setup write sees held work and settles the sending slot (GUI view.rs:1154-1166). stdin breaking after this
snapshot causes the ClearSetup acknowledgment, but no row removal. crates/agent-host/CONTRACT.md:682-690,697-712 R-2EFTN
and src/host.rs:711-732,755-771,1997-2009 support discarded input while output continues. driver.rs:159-164 describes
the new reset signal. The warning is present but contradicts the still-held row. No assumption that any given vendor
stays alive after closing input. Retain other, proposed_drop false. Protocol contract
crates/farhelm-proto/src/direct_agent/CONTRACT.md:115-119 R-6A50T says “A discard refreshes the snapshot without a
delivery event.” If discard here is limited to intentional requests, that narrows the contractual issue but leaves GUI
state wrong. acp.rs:1417-1434,1059-1079,1111 starts an outstanding setup step without releasing held work, and
agent-host/src/host.rs:762-782 queues a Discarded acknowledgment on failed writes to the still-current connection.
Checked reviewed revision lines as well. acp.rs:1273,1409,1537-1562 and runtime.rs:984-1001,1895-1906 are unchanged for
this issue. GUI direct_agent/view.rs:1350-1356,3175 at the reviewed revision gates and draws held rows. No additional
issue from the later early-interrupt change. Incoming evidence reconciliation: same live failed-write issue as
clear:l22, count once. That review also covers the sending-slot presentation before reattach (GUI
direct_agent/view.rs:1090-1095,1154-1180,3207-3229).

R-A70GF GUI direct_agent/CONTRACT.md:111-112 covers a refused prompt, not an accepted one removed later. No coverage
drop or bucket change.

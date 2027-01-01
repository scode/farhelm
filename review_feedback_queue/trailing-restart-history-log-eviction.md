# Farhelm can say Antigravity returned no earlier messages after showing them during startup

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Farhelm can say Antigravity returned no earlier messages after showing them during startup

## Details

Review report restart-history-2/l4 on a59e25757828a662fd62b7725a6dad0fb6aaf630

In crates/farhelm-supervisor/src/direct_agent/, runtime.rs:1509–1525,3380–3393 appends startup stderr to the replay
transcript. If enough startup output follows the last replayed message before the load answer,
transcript.rs:1371–1373,1425–1426 evicts all returned messages. runtime.rs:3166–3176 then attributes the empty retained
tail to the agent. R-PS4ZX (CONTRACT.md:1421–1425) requires trimming, but R-A6JEC (2225–2226) predicates the notice on
what replay supplied. Follow a message through that eviction before History completion. Preserve a replay-content
observation across trimming and adoption, as for l6, or qualify the notice on a trimmed transcript.

Suggested bucket: other. Misleading diagnostic under heavy startup output. The trimming itself is specified. Related to
l6, opposite result.

Confidence: confirmed by source, no execution.

Possible cover: Same cause and consequence as restart-history-1/l1. Both trace startup stderr eviction before
runtime.rs:3166. Count once in synthesis. Preserve l6 as a distinct case because correcting eviction alone still counts
a local cancellation as replay content.

Proposed drop: none

### restart-history-1/l1

A busy agent can return messages during recovery and then be blamed for returning none if its startup log crowds them
out before loading finishes.

Review report restart-history-1/l1 on a59e25757828a662fd62b7725a6dad0fb6aaf630

Corrected the product rule line reference against the range tip. CONTRACT/sessions-restart.md:377-378 and
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2224-2226 condition the notice on the replay itself. In that
module acp.rs:2292,7416 keeps the load in Starting. runtime.rs:1519-1524 appends each nonblank stderr line to the
transcript, and transcript.rs:1424-1434 removes oldest events past 8192 events or 2 MiB. Thus a replayed message
followed by enough startup output before the load answer leaves only notices, all excluded by transcript.rs:1581-1612.
runtime.rs:3166-3176 then reports no earlier messages. Verify by following these paths and the successful answer at
acp.rs:4445-4460. Track whether any conversation event arrived during the load across trimming and adoption, or
distinguish a trimmed replay in the notice.

Synthesis: Same failure as restart-history-2 l4. Its l6 is the opposite misclassification at the same check, so count l4
and this once and preserve both failure cases when fixing the predicate. Confirmed user-visible impact through source.
runtime.rs:3201-3203,3316-3325 sends the Info notice live and retains it. On reattachment transcript.rs:1866 also marks
the snapshot as trimmed. crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1650-1654,2491-2496,2959-2968 displays
both “Earlier messages were omitted to stay within the transcript size limit” and the assertion that the agent returned
none. This can mislead users about why history is missing. No additional loss of stored history established.

Visibility check: GUI transcript.rs:2141-2152 hides startup notices at Ready but leaves this Info row visible.
Supervisor transcript.rs:1815-1867 keeps the newest suffix, so a ready snapshot without subsequent chat shows the two
conflicting explanations. The three new R-TK73X test citations exercise a short replay, rejected load and interrupted
load. None checks returned content evicted before a successful load answer.

Suggested bucket: other, inaccurate diagnostic under unusually verbose startup. Trimming itself is intended.

Confidence: confirmed by source, no execution.

Possible cover: R-PS4ZX and R-8SQ2T require trimming, neither authorizes attributing the omission to the agent.

Proposed drop: none

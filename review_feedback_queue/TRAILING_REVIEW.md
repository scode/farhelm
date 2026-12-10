# Trailing code review checkpoint

Last reviewed commit: `c077ca07355ee7dc386d6da49e49b9c09bb02aa8`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through c077ca07

The range starts after `0707b8918569d7e6cbfe7be26310413179fc1784` and includes
`c077ca07355ee7dc386d6da49e49b9c09bb02aa8`. Of the 128 commits inventoried, 23 have in-scope patches: boat sandbox
pooling, leases and `exec` framing under `scripts/boat/`; drift-test and `screen_status` test updates; SSH host
credential storage, delivery, take-over settlement, supervisor file sync, Host settings UI and their contracts; the
`agent-host` crate, protocol, tests and `farhelm internal agent-host` entry point; the Antigravity (ACP) agent type,
launch vocabulary, approval cards and contracts; the direct-agent ACP driver, runtime core, supervisor lifecycle,
reload, Restart, Delete, `farhelm internal agent-stdio` and e2e tests; and the direct-agent desktop GUI surface
(transcript, markdown links, permission ask bar, composer attachments, keyboard/IME focus,
header/shield/launcher/Welcome updates and their contracts). The other 105 commits contain only excluded material: plans
and their reports, review queue and triage bookkeeping, TODO and flake records, changelog fragments, agent instructions
and prose documentation. Excluded paths inside in-scope commits were read only as context.

Each in-scope commit was reviewed as its own patch, rename-aware, with three lines of context: 95,603 mandatory lines
(4,567.8 KiB) in 42 snapshots, against an extract of the pinned tip for context. Antigravity CLI `agy -p`
(`gemini-4-neon` at high reasoning effort) reviewed 23 functional groups over 80 turns: initial, synthesis and discovery
passes on every group until a clean empty-search discovery pass (15 groups took one discovery pass, 5 took two and 3
took three). Delivery audits matched every mandatory line in every group with zero missing ranges, zero rejected packets
and zero failed turns, and the run ended quiescent with no open leads. Cumulative reviewer token usage across the 23
sessions was 15,571,871 input, 2,792,859 output (18,364,730 total), 655,268,245 cache-read and 1,538,635 thinking
tokens.

Reviewers logged 150 open findings and 132 set-aside candidates (zero withdrawn, zero open leads). Consolidation
verified 126 deduplicated finding groups, kept 1 unverified-after-investigation finding group and excluded 129 candidate
groups (zero undispositioned, stale or conflicting records). Three fresh-context independent drop-check consultations
judged a 10-entry drop register (`DR-01`–`DR-10`): 6 entries received `AGREE` and were dropped (`DR-03` R-VWMFB, `DR-04`
R-7NVTN/R-NVVVC, `DR-05` R-4FXJF, `DR-08` `FILTER.md` unestablished route, `DR-09` and `DR-10` already covered by
`trailing-module-manifests-under-declare.md`), and 4 entries received `DISAGREE` and were recorded in `highest` (`DR-01`
uncovered remainder, `DR-02`, `DR-06` and `DR-07`). The queue adds 66 new items (27 `highest`, 18 `high`, 21 `other`)
and extends 2 existing items (`trailing-grid-decode-error-reconnects-forever.md` and
`trailing-module-manifests-under-declare.md`). The review inventory, delivery audits, findings logs, disposition log,
drop register and verdicts are retained under run `ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`.

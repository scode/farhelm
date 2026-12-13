# Direct-agent and ACP spec summary lines omit or contradict obligations stated in their detail sections

Reviewed commit: c077ca07355ee7dc386d6da49e49b9c09bb02aa8

## TLDR

Spec text only; six rules across the module spec tree have summary lines that omit or disagree with obligations in their
detail sections (`R-M3TA9`, `R-B2T5W`, `R-77XBE`, `R-HQJ57`, `R-E956A` and `R-89Q4W`). The `R-Z6HX9` part (its summary
omitting the adjacent-escape link suppression) was fixed when the `acp-shift-click-tunnel` plan landed. The
manifest-omission part of `g15/f8` was fixed with `trailing-module-manifests-under-declare.md` (its outcome is in
`TRIAGE_OUTCOMES_ARCHIVE.md`).

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`) (records span commits `2a803019f`, `d3fe68d45`, `e527fe255`, `25e286d63`; line numbers in each
section are against that record's reviewed commit). The reviewer records below are copied from the run's findings logs.

### R-M3TA9 and R-B2T5W in hosts/CONTRACT.md omit detail-only obligations from their summary lines

Reviewer record `g10/f1` (finding); location: crates/farhelm-supervisor/src/hosts/CONTRACT.md:161-164 (commit
2a803019f).

**Reviewed commit**: 2a803019f2f7b1f9067bcf9778aa31e8f8b03ab6 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Future changes to host stopping that rely on the `## Summary` lines of
`crates/farhelm-supervisor/src/hosts/CONTRACT.md` (as the spec-routing workflow directs) can miss two binding
requirements enforced only in the detail sections: continuing to stop the other socket directory when one is refused,
and keeping the stop client on its own fixed version-1 codec independent of the terminal client's protocol version.
**Details**: Under `.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Spec edits), every summary line
must be true and conservative on its own so a reader following only the summary never breaks the rule; a detail section
may add nuance and exceptions, never a new obligation. Commit `2a803019f2f7b1f9067bcf9778aa31e8f8b03ab6` added two
concrete obligations to detail sections in `crates/farhelm-supervisor/src/hosts/CONTRACT.md` without reflecting them in
the corresponding summary lines:

1. `R-M3TA9` (`crates/farhelm-supervisor/src/hosts/CONTRACT.md:161-162` summary vs `533-546` detail at `2a803019f`;
   `160-161` vs `538-551` at tip `c077ca07`):
   - Summary:
     `Hosts are found only as sockets directly in <dir>/hosts and <dir>/agents, each through one no-follow handle; a symlinked, non-directory or unopenable one is refused and nothing in it is contacted.`
   - Detail adds: `the other directory's hosts are still stopped, and the refusal fails the run.` (pinned by
     `test:stop.rs::a_refused_agents_directory_fails_but_hosts_are_still_stopped`).
   - A reader following only the summary can reasonably abort discovery on the first refused directory and leave the
     other directory's hosts running.

2. `R-B2T5W` (`crates/farhelm-supervisor/src/hosts/CONTRACT.md:163-164` summary vs `548-564` detail at `2a803019f`;
   `162-163` vs `553-569` at tip `c077ca07`):
   - Summary:
     `Each host is connected with take-over offering protocol version 1 and sent Shutdown, falling back to the verified signal when it does not answer, stays busy, welcomes another version, or does not end.`
   - Detail adds:
     `The exchange goes through a client of its own with a fixed version-1 codec, not the terminal client's connection, whose codec follows this build's protocol version: a stop path tied to that codec would stop reaching hosts once a later version changed it.`
     (the exact regression corrected in the second review of PR 1 per
     `spec-lore/crates/farhelm-supervisor/src/hosts/HISTORY.md:18-24`).
   - Directly parallel to `R-B7SE2` in `crates/INTERNALS.md:57-58`, where the third review of the same PR explicitly
     fixed the identical summary omission (`spec-lore/crates/HISTORY.md:65-67`: "the summary now says the sweep's
     request is version 1's lifecycle frames as fixed bytes, an obligation only the detail had stated, so a reader of
     the summary alone does not build the request from a host crate's codec"), while `R-B2T5W`'s summary was left
     without the fixed-codec requirement.

Turn 2 refinement: added the direct `R-B7SE2` precedent from `spec-lore/crates/HISTORY.md:65-67`. How to verify: inspect
lines 160-163 and 538-569 of `crates/farhelm-supervisor/src/hosts/CONTRACT.md`. Fix: fold both obligations into the
`R-M3TA9` and `R-B2T5W` summary lines (for `R-M3TA9`, note that a refused directory fails the run while the other
directory's hosts are still stopped; for `R-B2T5W`, note that the exchange goes through its own fixed version-1 codec
rather than the terminal client's codec). **possible_cover**: none **proposed_drop**: none

### R-77XBE summary omits the non-empty permission options obligation stated in its detail

Reviewer record `g11/f1` (finding); location: crates/farhelm-proto/src/direct_agent/CONTRACT.md:33-34,75-78 (commit
d3fe68d45).

**Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: A spec reader relying on `R-77XBE`'s summary line in `crates/farhelm-proto/src/direct_agent/CONTRACT.md` will
not see that `PermissionRequest.options` must be non-empty, even though `DirectAgentOutput::decode`/`encode` refuses an
empty option list. **Details**: In `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (lines 33-34 at tip; added in
commit `d3fe68d45d4a568c0d24bd777a032611ca23cfa4`), `R-77XBE`'s summary states:
`Decoding is hardened as the grid's is (R-29ZYE): length before parsing, objects only, unknown 't' refused, every identifier, label and list bounded; identifiers refuse control characters.`
Its detail section (lines 75-78) adds a lower-bound obligation that is absent from the summary:
`A permission request offers at least one option.` Every other list in `direct_agent.rs` (`modes`, `plan`, `commands`,
`locations`, `body`, `attachments`, `queued_prompts`, `transcript`) permits being empty, whereas
`PermissionRequest::validate` (`crates/farhelm-proto/src/direct_agent.rs:552-554`) rejects an empty `options` vector.
Under `.agents/spec-compliance-review.md` ("Checks beyond the verdicts" -> "Spec edits"), each summary line must be true
and conservative on its own with no new obligation added only in detail. Fix: add
`; permission requests carry at least one option` (or equivalent) to `R-77XBE`'s summary line. Verification: inspect
`crates/farhelm-proto/src/direct_agent/CONTRACT.md:33-34,75-78` and `crates/farhelm-proto/src/direct_agent.rs:552-554`.
**possible_cover**: none **proposed_drop**: none

### Spec-edit soundness and manifest honesty: direct-agents omitted from implements in three module manifests, and R-HQJ57/R-E956A summaries disagree with edited details

Reviewer record `g15/f8` (finding); location:
crates/farhelm-supervisor/src/launch/CONTRACT.md:4,crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:4,crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:4,crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md:46-48,77-78,242-243,353-355
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Three supervisor module manifests do not declare `direct-agents` in `implements` even though this commit gives
them direct-agent obligations, and two edited rules in `host_launch/INTERNALS.md` add direct-agent reversals in their
detail sections without updating their summary lines. **Details**: Per `.agents/spec-compliance-review.md`, "Checks
beyond the verdicts" (Manifest honesty and Spec edits):

1. **Under-declared `implements`**:
   - `crates/farhelm-supervisor/src/launch/CONTRACT.md:4` adds `R-HRGEV` (the direct-agent protocol pre-step parking
     stdout/stdin on FDs 40/41) and edits `R-ZBF29`, `R-74159`, `R-SQYV8` for directly integrated agents, directly
     affecting whether `CONTRACT/direct-agents.md` promises (`R-GB343`, `R-RRTQ6`) hold, yet `implements` does not list
     `"direct-agents"`.
   - `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:4` adds
     `crates/farhelm-supervisor/src/direct_agent` to `depends` and edits `R-M8Q1Y`, `R-SCDAF`, `R-C1KZ2`, `R-RDTSP`,
     `R-HHQBD`, `R-VYRDE`, `R-817Q5`, `R-KTME5`, `R-J75PP` for directly integrated agents, yet `implements` does not
     list `"direct-agents"`.
   - `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:4` adds
     `crates/farhelm-supervisor/src/direct_agent` to `depends` and edits `R-ZS4XF`, `R-3PDFZ`, `R-QGMNC`, `R-S9BVK` for
     agent hosts, yet `implements` does not list `"direct-agents"`. (By contrast, `hosts/CONTRACT.md:4` and
     `service/core/CONTRACT.md:4` properly added `"direct-agents"`.)
2. **Summary-vs-detail reversals in `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`**:
   - `R-HQJ57`: Summary (lines 77-78) states "The next start converges from both generations' launch records; only when
     the row's own generation has nothing does it take the newest earlier recorded host, passing over only hosts found
     gone (rules in detail)." The edited detail (lines 353-355) completely reverses this for `agent_host` rows: "An
     `agent_host` row gets no such convergence: a launching row with no address starts no runtime..." (see also `f3` for
     the substantive bug).
   - `R-E956A`: Summary (lines 46-48) states "After the stop and before the generation claim, Restart reads the old
     host's history once its runtime caught up and processed the exit...", whereas the edited detail (lines 242-243)
     reverses the timing for direct agents: "A directly integrated agent's Restart instead copies its runtime's
     transcript before the stop and waits for nothing (R-KTME5)."

Fix: Add `"direct-agents"` to `implements` in those three manifests, and update `R-HQJ57` (if kept, though see `f3`) and
`R-E956A` summary lines to name the direct-agent exception. **possible_cover**: none **proposed_drop**: none

### R-89Q4W summary in direct_agent/INTERNALS.md is narrower than its detail and implementation

Reviewer record `g20/l1` (finding); location: crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:11-12,56-64 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: A module specification summary line understates when the local prompt queue waits, potentially misleading
future changes into letting a queued prompt collide with another viewer's turn. **Details**: In
`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:11-12`, the summary for `R-89Q4W` states: "The oldest queued
prompt goes out only while the attachment is live, the surface usable, no turn running, the agent not ended, no prompt
in flight, **none of ours relayed without its turn's start** and none held by the supervisor." However, the detail
section (`INTERNALS.md:62-63`) and implementation (`view.rs:891-903`) require blocking on ANY `UserPrompt`: "Any
`UserPrompt` closes it, not only one with this viewer's text: another viewer's prompt starts a turn just the same."
Under `.agents/spec-compliance-review.md`, "Checks beyond the verdicts" (Spec edits), each summary line must be true and
conservative on its own, and a detail section must never add a new obligation omitted from the summary. **How to
verify**: Compare `direct_agent/INTERNALS.md:11-12` against `INTERNALS.md:62-63` and `direct_agent/view.rs:891-903`.
**Fix**: Change "none of ours relayed without its turn's start" in the `R-89Q4W` summary line to "no `UserPrompt`
relayed without its turn's start". **possible_cover**: none **proposed_drop**: none

### Triage notes

Record `g15/f8` spans two distinct issues: its three under-declared supervisor manifests (`launch`, `host_launch`,
`host_handover` omitting `direct-agents`) were fixed with `trailing-module-manifests-under-declare.md` (archived in
`TRIAGE_OUTCOMES_ARCHIVE.md`), while its summary-vs-detail mismatches (`R-HQJ57`, `R-E956A`) are tracked here.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g10/f1` (finding, verified), group `g10-agent-host-supervisor-and-provisioning`, findings log line 7
- `g11/f1` (finding, verified), group `g11-acp-type-contracts-and-proto`, findings log line 1
- `g15/f8` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 13
- `g19/f4` (finding, verified), group `g19-gui-helm-client-and-grid-model`, findings log line 5
- `g20/l1` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 14

## Follow-up through f677bd92

More summaries omit rules for YOLO, editable host text, setting fallback and startup notices.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### The YOLO summary describes an unrestricted mode as sufficient to latch the run

Reviewer `clear/f3`, log line 37, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:183-184`

TLDR: The YOLO summary describes an unrestricted mode as sufficient to latch the run.

R-3CZP5 says 'An unrestricted mode latches YOLO for the run' while detail says 'a report that repeats the mode already
recorded is no switch and latches nothing'. acp.rs:1124-1131 and the new repeat-report test require a switch, not merely
seeing that mode. The summary's detail pointer follows the separate Guarded failure clause. State 'A switch to an
unrestricted mode' to avoid reversing the tested rule when skimming. .agents/spec-compliance-review.md Checks beyond the
verdicts. No runtime consequence asserted.

Bucket other.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false.

### Host text summary omits the new editor exception

Reviewer `slash/l13`, log line 24, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/components/CONTRACT.md:60-61`

TLDR: Someone following only the shared text rules can miss the requirement to show escaped commands in the editor and
recover their raw values when sending.

Details: The reviewed change adds R-3K9DF detail at components/CONTRACT.md:167-170, “One exception puts an escaped
spelling in a text field the user edits” and requires decoding while advertised. Its summary at 60-61 still only says
“an escaped spelling never becomes a saved value” and does not point to the exception. The editor keeps completed values
in the session draft via direct_agent/view.rs:1761-1762,1600-1612. .agents/spec-compliance-review.md:224-230 requires a
conservative summary naming decision-changing exceptions or pointing to detail. Mention the editor exception or point
there. No persistent disk write claimed.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above.

### Slash setting guarantees omit fallback on clear and restart

Reviewer `slash/l14`, log line 55, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `CONTRACT/direct-agents.md:171-178`

TLDR: The product promise says the chosen model and effort survive a clear. A new conversation can instead start on the
agent’s own settings with a warning.

Details: R-QHC43 added an unqualified “a /model or /effort choice lasts for the agent's run and survives /clear” and
reset on Restart.

At tip crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:528-533 R-BWGME explicitly says “a model or effort the new
conversation does not offer is a warning, leaving the agent's own”. acp.rs:1405-1434,1089-1108 and 2857-2874 carry only
what is available by exact ID. On restart acp.rs:921-943 skips an omitted selector and warns for unavailable settings.
The new e2e test crates/farhelm/tests/e2e/direct_agents.rs:713-801 exercises explicit supported selectors only. Align
the promise with attempted reapplication and visible fallback, including mapped
website/src/content/docs/docs/using/work-in-a-session.mdx:293-298, or change the implementation after settling the
conflict per R-STXSN.

Check a changed choice list. No assertion about a particular vendor’s actual offerings.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: R-BWGME names the fallback but gives no exception rationale overriding R-QHC43. proposed_drop: false.
Basis: cited source and contract above. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Retain as contract
mismatch only. CONTRACT/direct-agents.md:249-251 and mapped page :295-298 promise survival. An explicit new choice list
lacking the prior ID and with a different current value suffices for the warning fallback in
acp.rs:1405-1434,2857-2874,1089-1108. This requires a changed agent offering, not a manual selector outside the GUI. No
claim of silent loss here. Clear l4 concerns stale displayed state after rejection and clear l19 concerns an absent
current value defaulted at :2784-2789. This conflict exists even if both are repaired. For restart, an omitted launch
selector is unspecified and is not by itself evidence of wrong behavior. The explicit selector unavailable case at
:921-943 is the evidence.

### Load replay gained a requirement absent from the supervisor summary

Reviewer `ready/r10`, log line 18, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:178-181,377-380`

TLDR A future change can follow the supervisor's summary yet remove startup diagnostics during a conversation load.

Details: R-A6JEC’s added “only after the current run's checkout-preparation notices, which stay” at
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:379-380 imposes a preservation and ordering requirement. Its
summary at :178-181 mentions resume/load and capture, ending “no Restart of that launch is offered (detail)”, without
this duty. .agents/spec-compliance-review.md “Spec edits” says “A detail section may add nuance and exceptions but never
a new obligation.” Name retained notices ahead of replay in the summary as well.

Bucket other, confirmed spec omission only.

possible_cover R-20EX4 sets product behavior and the summary links details on Restart availability, neither puts the
added duty into this summary. proposed_drop false.

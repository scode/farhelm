# Trailing code review checkpoint

Last reviewed commit: `0707b8918569d7e6cbfe7be26310413179fc1784`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through 0707b891

NOTE: This review did not complete. One group's discovery pass never ran (see "The gap" below). The maintainer chose on
2026-12-09 to advance the checkpoint anyway and to have that pass done as a separate review feeding this queue, so the
next trailing review does not repeat the rest of the range.

The range starts after `b2d540a8dacfb94140e5eb0927d78e447ce46111` and includes
`0707b8918569d7e6cbfe7be26310413179fc1784`. Of the 77 commits inventoried, 43 have in-scope patches: the terminal tab
strip's pinned main tab and overflow controls; blocked agents marked on their sessions and shown as waiting, ntfy
alerts' grace period, quiet hours and the blocked alert's reason; the module spec tree (its root files, every module's
specs, the product parts, the shared contracts, the rewrite of code citations from the old root specs to rule IDs,
settling its open questions) and `scripts/spec-for` with its later routing, manifest and summary-cap changes; trash
rechecks after a failed read; Restart held until a freshly started Claude reports; a newer copy winning over a pending
file contents copy; sign-in needed kept across a helm restart; the close-tab chord and the focus-return changes; the
helm no longer linking the supervisor (the `farhelm-common` crate) and the named-resume fill moved into proto;
subscription logins removed from Settings, storage and delivery; current Gemini model suggestions for Antigravity; the
drift tests' persistent hook files and Codex `--no-daemon` isolation; and boat runs from agent scratch checkouts. The
other 34 commits contain only excluded material: plans and their reports, review queue bookkeeping, TODO records,
changelog fragments, agent instructions and prose documentation. `spec-lore/` (the frozen old root specs and the
migration ledger) is historical record and was excluded, as was the deletion of the two old root spec files in
`87530b2c3`, whose content is byte-identical to `spec-lore/frozen/SPEC.md` and `spec-lore/frozen/SPEC_impl.md`.

Each in-scope commit was reviewed as its own patch, rename-aware, with three lines of context (one for the citation
rewrite `b77af4809`): 159,167 mandatory lines (9.1 MiB) in 1,356 snapshots, against an extract of the pinned tip for
context. Claude Code `claude -p` (`claude-opus-5-5` at high reasoning effort) reviewed 52 functional groups over 181
turns, refused turns included. Delivery audits matched every mandatory line in every group. 51 groups completed their
initial, synthesis and discovery passes and ended with no open leads. The reviewer model's safety filter refused turns
in five groups as a request for internal reasoning; after the first refusals, every later discovery prompt dropped its
sentence about the reviewer's private reasoning and was narrowed to source inspection, and four of the five groups then
finished on their own sessions.

The gap: group `c08`, commit `502fb05324d94894535b0504111416c2c505c414` "fix: keep sign-in needed across a helm restart
(#5204)", 1,245 patch lines in the helm's manager, store, provisioning, SSH sign-in, transport and their contracts. Its
initial and synthesis passes ran with full delivery and recorded six refuted candidates and no findings. Its discovery
pass was refused three times across two prompts and never ran. Until the separate review runs, #5204 has had no
discovery pass.

Consolidation verified 165 finding records, excluded 409 set-aside candidates and rejected 3 findings; one more was
folded into its duplicate. Four fresh-context Claude consultations judged a 26-entry drop register; on their verdicts,
four set-asides were recorded after all, and two questions nobody had checked were added as notes to the items they bear
on. The queue adds 33 items (6 `highest`, 2 `high`, 25 `other`) and extends 2. The review inventory, delivery audits,
findings logs, disposition log, drop register and verdicts are retained under run
`bfc60e63-3574-41fe-ad2f-3f5afa0bed46`.

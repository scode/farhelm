# Execute triage outcomes

This file is the procedure for executing the decisions triage recorded in `TRIAGE_OUTCOMES.md`: one draft PR per
outcome, in one linear stack. It starts only on a separate command that names it (`review_feedback_queue/AGENTS.md`,
"Triage and execution are separate"). It belongs to the "Executing triage outcomes" reading list in
`review_feedback_queue/AGENTS.md`.

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".

"Execute triage outcomes" is a separate user request. Read root `TRIAGE_OUTCOMES.md` and execute its pending decisions
(or the subset the user names); resume incomplete execution rather than making duplicate PRs. Outcomes marked
`` planned in `plans/queue/<slug>.md` `` belong to that plan: execute them only as part of running it. Scheduling
outcomes through `plans/` instead of executing them here happens only when the user explicitly asks for the planning
system; `plans/AGENTS.md` describes it. Do not silently triage undecided items or change an agreed outcome. If current
code or specs invalidate a decision, return that item to the user for clarification.

Load and follow the `jjstack` skill. Make one reviewable commit, stable bookmark, and draft PR per triaged outcome,
including `discard` and `other`, in a single linear stack. Use ledger order unless dependencies require another order;
state the order before starting. Base each PR on the preceding bookmark, with the bottom PR based on the chosen stack
base per jjstack. Do not combine items into one PR or split `fix spec+code` across PRs.

Each item's PR contains its agreed changes, the corresponding `TRIAGE_OUTCOMES.md` execution update, and removal of its
feedback file and index entry (or the agreed narrowing for a partial/custom outcome). Regular triage fixes follow
`website/AGENTS.md`, "Regular changes do not edit docs pages": do not edit user-facing docs pages under
`website/src/content/docs/` (except `custom-agent-contract.md` when the public custom-agent contract changes) or
`scripts/docs-shots/`, and leave a factual pointer note in `website/docs-notes.d/` only for a non-obvious gotcha. A
discard PR contains only that queue removal and outcome bookkeeping, with no spec or code change. A `fix spec` or
`fix spec+code` PR edits the rule the outcome names in its spec file (or adds the rule where the outcome places a new
one) and gets the spec-compliance review (`.agents/spec-compliance-review.md`); a change to a rule that needs the
maintainer follows that file's "Rules that need the maintainer", which in this flow means the user approves the new
wording unless the outcome's Decision already gives it word for word. The same change moves the entry, with its final
Execution field, from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`
(`review_feedback_queue/AGENTS.md`, "Lifecycle"), so an entry still in `TRIAGE_OUTCOMES.md` on main is one whose
execution has not landed. Record the change ID and bookmark before creating the PR, then add its URL to the same change
and update that PR; do not make a separate bookkeeping PR.

Validate each change using the rules in `AGENTS.md`, "Tests and validation", and `.agents/validation.md`. Completion
means the agreed work is verified and its draft PR exists, not that it has merged. Report the item-to-PR mapping and any
blocked items. This workflow never marks PRs ready, enables auto-merge, or merges them; publishing or landing requires a
separate user request.

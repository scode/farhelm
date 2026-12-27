# Clear stale Always update failures after an import

## Settled request

- **Clear stale Always update failures after an import.** Clear the attention entry whenever import replaced or might
  have replaced configuration, even if automatic updates remain off or Settings closed during import. Keep it on refusal
  before any change. From plan `settings-pages-keep-edits`.

## Implementation and acceptance

The attention list's **Try again** belongs to the failed preference save. An import can leave automatic remote-host
updates off, even by preserving the receiving machine's opt-out. Waiting to observe the switch turn on misses that case.

In `crates/gui/farhelm-gui/src/settings/transfer.rs`, use the existing `may_have_replaced` decision in `imported`. In
the first replacement branch, before either weak view update, tell `hosts/status.rs` to retire the old failure. Use that
module's session-scoped `change` to clear `failed_save`, as observing an enabled preference already does. The Settings
switch's `auto_update_chosen` also drops a waiting save. Leave pending work, choice ordering, other host warnings and
the saved preference alone. No new writes, retries or import counter. Document why this work outlives the dialog and why
the pushed value alone cannot retire the failure.

In `settings/transfer_tests.rs` use `open_rail_serving`, fake transfers and a refused `retry_auto_update` write with the
preference explicitly off. Establish that `auto_update_failed` is true before importing and while waiting. With no
enabling push, check that success, a 500 and a lost answer each remove the old error and Try again. Check a 409 and a
request never sent keep them. Exercise completion with the Settings dialog and page both gone in the same UI session,
verifying their weak handles are dead and the failure still present before answering. Simulate teardown in the test
only. Normal dismissal still waits, and resetting the UI session would itself erase the evidence. Check that a
subsequent failed save can show again. Run the focused transfer, host status and attention tests, including the existing
rendered failure and retry coverage. No open feedback file was identified for this fix. Leave unrelated transfer and
attention findings queued.

## Execution

First verify that the checkout the executing session runs in is Farhelm. Check the nearest Git worktree (including a
.git file) or jj workspace for root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never fall back to an enclosing checkout.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/clear-imported-update-failures` with `cargo xtask records path plan/clear-imported-update-failures` and invoke
`agent-resumeable` on the absolute path of its `log.md`. Start fresh only if absent. Otherwise read it all, reconcile
against VCS, open PRs and Decisions per step 7 and resume. Keep handoff material in the record per
`plans/.agents/outside-files.md`, "Files outside the repository".

Immediately after the resume protocol, before delegating, start your own memory and disk watchdog. Resolve
`scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Follow its “Resource watchdog”
instructions in full, including session verification, reconciling old handles, observer before sampler, fallback, alerts
and cleanup. Put `farhelm-plan-clear-imported-update-failures-watchdog.json` in the parent directory of the executing
checkout, outside the record. Sample every 60 seconds with default thresholds on the checkout, home, system temporary
directory, status directory, session scratch and any additional worktree or build filesystem. Log handles, paths and
delivery state through handoffs. Check before each launch and at boundaries. Pause launches on shortage or monitoring
failure until remedied and checked. Stop owned monitors at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`, or delegate any work to a weaker model or lower effort than your own. Consider bounded parallel
work at your own model and effort when useful, with separate worktrees or jj workspaces for writers. You own integration
and the PRs. The PR gate and the checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt (resume check,
Blocked and report cold reads, spec compliance, user-facing text and landing checks). Use native agents or
`scode-harness-shellout` for unavailable models where allowed.

### Scope and decisions

Treat the TODO above and subsequent Decisions as requirements. The outline is a proposed way to meet them. Before a
substantial departure or another round of repeated repairs, get a fresh-context scope review at your model and effort.
Reuse a suitable checkpoint. Supply the request, decisions, outline, current diff, proposed departure, why it is needed
and the simpler option ruled out. Use this charter.

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Have delegates leave unapproved mechanisms unbuilt and report the dependency, checks and incomplete work. Drop
unnecessary machinery. Decide routine forks, including close reuse calls within scope after review, and log
consequential choices and alternatives as DECISION when made. Never ask conversational questions or make offers. Put
information and possible follow-ups in the report. A scope expansion, weakened guarantee or omission without an agreed
fallback needs a decision. Continue independent work, then block under step 10 with the concrete tradeoff. Neither
review nor logging grants approval. Remove excluded work and its gates when a Decision narrows scope.

### Delivery

Aim for one small PR. Use `jjstack` for a linear stack on `main@origin` or this plan's own resumed PRs only. Keep the
step 6 base through delivery. Use `plan/clear-imported-update-failures/<nn>-<short-name>`. Restructure corrections into
the owning PR, including resumed PRs. Check the claim and push records before every bookmark push per step 9. Keep all
PRs drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Leave `plans/`
to the queue script and leave user docs and `scripts/docs-shots/` alone. Remove the covered `TODO.md` entry in the last
code PR. In the PR fixing an open `review_feedback_queue/` item, remove the file and index entry for complete coverage
or narrow both to the remainder per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Supply the
executing checkout root, range or bookmark, acceptance criteria, a private findings filename and, for tests or fixtures,
the full `.agents/test-authoring.md` verbatim. Give this charter. Review correctness, bugs, missed cases, broken
invariants, behavior against acceptance criteria, design fit, simpler options and language idioms. Write findings only
to the named file, most severe first, each with path, quoted code, failure and smallest fix. Make no other edits or VCS
changes. Resolve findings before proceeding.

The goal is met when the open draft PRs collectively satisfy the request and latest `## Decisions`, if any, and each has
passed its gate. Finish under steps 11 and 12, including the applicable wording review. Delivery of the report is a
closing step.

## Spec compliance

### Must honor

- R-0GZCQ keeps current failures actionable, including the import's own failure.
- R-4NQ49 keeps Always update scoped to displayed Update rows and one preference save.
- R-3Z04J keeps the success state tied to the stored choice.
- R-J2DFA keeps one preference key and supersession across Settings and attention.
- R-WG0C4 preserves planning order and each host's independent result.
- R-6V03Q keeps per-host warnings on their own acknowledgment rules.
- R-6SPBZ hides attention when empty or while Hosts is open.
- R-M37S7 retains menu invalidation when the header error disappears.
- R-VBSGD keeps the shared host status source.
- R-6R5W6 leaves shared preferences with the helm.
- R-9VCZC forbids replaying the failed save automatically.
- R-FN7TM keeps superseded replies silent.
- R-CC2S1 preserves a saved automatic-update choice when omitted from the bundle.
- R-5YFKT keeps the import outcome visible and distinguishes uncertain replacement.
- R-818J3 keeps the existing import blockers and launch exclusion.
- R-D49ES preserves exact-file consent and the question on pre-change refusal.
- R-YBFYG keeps the store-owned completion and resets shared Settings choices on possible replacement.
- R-6EQWQ preserves the independent unseen export failure.
- R-1ASHS lets the import settle after its view goes away.
- R-PFA82 prevents callbacks crossing UI-session resets.
- R-NY4Y2 uses the notifying state owner so the header redraws.
- R-TV26A preserves the distinction between pre-change refusals and potentially committed imports.
- R-HSMRA uses the fake ordered channel under GPUI's deterministic scheduler.
- R-T7BJX drains effects outside window updates and renders before querying.
- R-236HN — dismissed hosts alone never keep the list open.
- R-ZAXXN — report a current failure and use the stored value.
- R-898GY — no optimistic enablement.
- R-BX66A — preserve the file transfer and pre-send distinction.
- R-HTCR3 — a lost transfer alone does not reset the window.
- R-6HJWY — leave the wait with the operation.
- R-1ZM6T — dropping the view cannot cancel accepted work.
- R-J76YW — reset discards transient UI.
- R-B403W — add no lost-reply reconciliation.
- R-68T9A — clearing an error does not mean the save succeeded.
- R-1CA9Z — keep one owner per concern.
- R-F8C4B — use the existing operation store.
- R-6A4K7 — notify from the update.
- R-N05K3 — use the seeded scheduler.
- R-RQX27 — simulate teardown only in test code.
- R-0GZCQ and R-KJ5VF keep current failures actionable and the choice shared.
- R-R73TB, R-TV26A and R-BX66A keep the existing import outcome classification and HTTP path.
- R-S6GA7 and R-97TAW keep accepted work server-owned.
- R-M37S7 and R-7W585 preserve menu invalidation and focus guards.
- R-936S3 leaves reminder dismissal alone.
- R-CC2S1, R-YQD2C and R-4VKET preserve an omitted choice.
- R-TJ142 and R-CST9V retain defaults, saved opt-out and switch feedback.
- R-6WP69, R-ZXJSR and R-VCJH0 preserve automatic host work and failure semantics.
- R-6R5W6, R-H800G, R-51HMW and R-898GY apply only saved preferences outside the control.
- R-NR1D5, R-V4FJX, R-DBKX9, R-KB711 and R-9B0KF retain normal close handling.
- R-GYPW2 and R-PT006 keep question settlement safe after teardown.
- R-TS3PM, R-RY5HT, R-4NHYT, R-51X61 and R-XTSRJ preserve independent work, typed outcomes, focus and launch exclusion.
- R-17MA0 and R-6XCCZ retain command ordering and push semantics.

### Must change

Update R-Q69SB in `CONTRACT/hosts-ui.md` in the code PR and add the regression tests to its `enforced_by`. This follows
directly from the settled TODO.

Current summary

> If Always update's save fails, updates keep running and an error with Try again shows while the preference reads off
> (lifetime in detail); it never keeps an otherwise empty list visible.

Proposed summary

> If Always update's save fails, updates keep running. While the preference reads off, show an error with Try again
> until a newer choice. An import that replaced or may have replaced configuration also clears the error, even if
> Settings closed. A refusal before any change leaves the error alone. The error never keeps an otherwise empty list
> visible.

Current detail clause

> The error survives opening and closing Hosts while attention remains, and stops applying after a newer choice for that
> setting.

Proposed detail clause

> The error survives opening and closing Hosts while attention remains, and stops applying after a newer choice for that
> setting. An import that replaced or may have replaced the configuration also clears the earlier error and **Try
> again**, even if automatic updates remain off or Settings has closed by the time the answer arrives. A refusal before
> any change leaves them alone.

### Concerns

All six root triggers are negative. R-3BX7G and R-6D400 leave messages, protocol, running hosts and snapshots alone.
R-RDJKN and R-C5698 involve no site, feedback, installer, updater, Mac bundle or release changes. R-ZM4W8 and R-QMPWJ
involve only a transient UI error, with no changed format, field meaning, default, restart behavior or path used by
existing sessions. No CLI or terminal change, connection, credential flow, trust decision, destructive action or harness
or provider branch. Existing import consent in `CONTRACT/destructive-consent.md` and bundle semantics in
`CONTRACT/durability-and-upgrades.md` stand. Settings already depends on Hosts and both implement `hosts-ui`. The
session list consumes the same failure flag. The mapped Hosts and session list guides need no change.

Run the whole-stack spec review once at step 11 of `plans/.agents/executing.md`, "Executing one plan", from the step 6
base through the tip. Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected runtime checks. Block under step 10 for an
unlisted change needing the maintainer unless a Decision covers it.

## Release note

No release note now; ask during the release.

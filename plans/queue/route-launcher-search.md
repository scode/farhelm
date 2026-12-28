# Expose search rules to the launcher view

## Settled request

- **Expose search rules to the launcher view.** Move R-RJ347, R-SSYB3, R-N11WK and R-GCKJP intact into the search
  contract. Verify view routing and close launcher-rules-not-shown-for-view.md with the move. From plan
  `rules-reach-their-code`.

## Implementation and acceptance

Under `crates/gui/farhelm-gui/src/launcher/`, move the four rules below from search internals into `search/CONTRACT.md`,
replacing the empty summary placeholder and adding the Rules section. The parent already depends on search. Keep both
held-Escape test references. Do not split the view, change ranking, increase a budget or touch Rust.

Compare `scripts/spec-for --index crates/gui/farhelm-gui/src/launcher/view.rs` before and after. The view alone must now
see all four IDs under the search contract. Adding the search owner to that command could mask a broken dependency.
Check `search.rs` separately with `--summaries`. Compare the moved blocks with their originals, check history and live
citations, require one summary and detail per ID without retirement, then run `python3 -B scripts/spec-for check`. Close
`review_feedback_queue/launcher-rules-not-shown-for-view.md` in this PR.

## Execution

First verify that the nearest Git worktree or jj workspace containing this session (including a Git worktree file) is
Farhelm, with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If wrong, stop without writing anything or trying
a parent checkout. Report the checkout mismatch. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/route-launcher-search` with `cargo xtask records path plan/route-launcher-search` and invoke `agent-resumeable` on
the resulting absolute path to `log.md`. Start fresh only if absent. Otherwise read it all and reconcile with the
current Decisions, VCS and open PRs per steps 5–7. Keep handoff material in the record's `notes/`. Follow
`plans/.agents/outside-files.md`, "When records are pushed".

Immediately after resume setup and before delegating, start your own resource watchdog. Follow `scode-build-goal`, "What
the goal file must contain", Resource watchdog, in full. Resolve the skill's `scripts/watchdog` with `realpath`. Keep
`farhelm-plan-route-launcher-search-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile prior monitors from the log. Verify alert, exit and stale delivery on throwaway files at five seconds.
Arm the observer before the sampler (Codex wake-on-exit or Claude Code Monitors, logged background fallback for
unavailable or failed delivery). Sample every 60 seconds at default thresholds. Watch checkout, home, system temporary
directory, status directory, session scratch and additional worktree or build filesystems. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before every launch and at boundaries. Pause launches on
shortages or failed monitoring until recovered and checked, reclaiming only owned resources. Log persistent blockers.
Stop owned monitors at close.

No-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider bounded same-model, same-effort
help if faster at equal quality, using separate workspaces for writers. Integrate their work yourself. Delegates leave
new mechanisms outside the outline unbuilt and report dependencies, checks and unfinished work. Reviews retain their
required models. Exempt the resume check, question and report cold reads, spec-compliance and applicable user-facing
text reviews under `plans/AGENTS.md`, "Sub-agents this file requires". Use native agents or `scode-harness-shellout`
when the required model is unavailable natively.

### Scope reassessment

Before a substantial departure or another round of repeated repairs, have a fresh reader at your own model and effort
reassess necessity. Reuse a suitable checkpoint. Supply the request, decisions, constraints, existing paths, outline,
diff, proposed departure, why it is needed and simpler alternative ruled out. Give this charter.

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

Never ask the maintainer in conversation, even to offer extra work. Decide routine forks, including in-scope reuse
choices after reassessment, and log consequential choices and alternatives as DECISION. Drop needless machinery. For
scope expansion, weaker guarantees or omitted requirements without a settled fallback, continue independent work and
block under step 10. Neither review nor logging grants permission. Apply later scope reductions to code and checks. Put
caveats and follow-ups in the report.

### Draft PR and review

Aim for one small PR. Own a linear `jjstack` stack on `main@origin` or resume only this plan's open PRs per step 6. Stay
on that base through delivery. Use `plan/route-launcher-search/<nn>-<short-name>`. Restructure even earlier runs' PRs to
fold corrections into their owners. Verify the claim with `queue status` and push records before every bookmark push per
step 9. Keep PRs drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Supply
`.agents/test-authoring.md` verbatim to the reviewer for test changes. Leave `plans/`, `website/src/content/docs/` and
`scripts/docs-shots/` alone. Use the queue script for state. Remove the covered `TODO.md` entry in the last code PR. For
any open feedback item fixed, follow `review_feedback_queue/AGENTS.md` and remove its file and index entry in the fixing
PR.

Require one fresh-context **Opus high** review per PR before finishing it. Give the reviewer no author conversation.
Supply the executing checkout root, range or bookmark, goal and a private findings file. Review for correctness, bugs,
unhandled cases, broken invariants, acceptance criteria, design fit, simpler solutions and idiomatic code. Write
findings only to that file, most severe first, with file, quoted code, problem and smallest fix. Change no source or VCS
state. Resolve findings before moving on.

Done when every PR exists as an open draft, passes its gate and together they meet the goal and latest `## Decisions`,
which override conflicting instructions here. Delivery and close follow under steps 11–12.

## Spec compliance

### Must honor

- R-RJ347, R-SSYB3, R-N11WK and R-GCKJP retain their exact meaning below.
- R-S6TPM, R-DTNEW, R-KSDXN and R-HVQ8T stay private to search.
- R-9JKB8, R-7Y3X4, R-X617Z, R-W091R and R-9TKH5 retain the surrounding launcher and dismissal behavior.

### Must change

Move these rules intact from `crates/gui/farhelm-gui/src/launcher/search/INTERNALS.md` to
`crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md` in this PR. The TODO settles the new homes. For each ID the
current and proposed text is identical, quoted once below (summary followed by detail and enforcement). Keep the
original headings too.

#### R-RJ347

```text
The launcher's command field is the dialog frame's control heading; its rocket and Return hint share the input's focus outline and send clicks to its editor, and Close stays aligned to the input.

Mode guidance can wrap beneath that row.

enforced_by: review
```

#### R-SSYB3

```text
At a wide size the launcher has two independently scrolling regions, the command pane painting the narrow popover's grouped search rows; narrow windows keep the popover.

The wide layout is `DialogFrame` with two scrolling regions; the pane uses the search's default row and ordering, and
its empty state reads the ordinary history filter and template catalog. Narrow windows use the existing popover and
field anchor.

enforced_by: review
```

#### R-N11WK

```text
Tab, Escape and outside clicks first clear the highlight or close results before the dialog handles dismissal; repeats of an Escape that cleared the empty pane's highlight keep the form open.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_held_escape_clears_the_template_highlight_without_closing_the_launcher,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_held_escape_closes_inline_results_without_discarding_the_launcher,
review
```

#### R-GCKJP

```text
The form remembers the last applied template or setup across hand edits; Reset clears that mark and permission Undo restores the earlier one.

The mark records an applied template with its edits, or the setup that filled the form.

enforced_by: review
```

### Concern checks

R-ZM4W8 is no. No persisted format, default, snapshot, field meaning or restart behavior changes. R-3BX7G and R-6D400
are no. No component wire, stored launch or running host handoff changes. R-QMPWJ is no. Existing sessions and resumed
conversations need nothing new after upgrade. R-RDJKN and R-C5698 are no. Release site, feedback endpoint, installer,
updater and Mac bundle stay unchanged. No agent CLI or terminal output changes, new connections, credentials, trust
decisions, destructive actions or harness or provider branches.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, "Executing one plan", step 11, from
the step-6 base to tip. Apply `.agents/spec-compliance-review.md`, "Repeating a review", to all subsequent edits.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks. An unlisted rule change needing the maintainer without a covering decision blocks at step 10. Follow step 11 for
any final wording review.

## Release note

No release note needed.

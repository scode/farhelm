# Show the full permission warning in launcher help

## Settled request

- **Show the full permission warning in launcher help.** Use the paragraph presentation for the question mark, Guarded
  choice and permission search matches. Remove the eight-line cutoff that can hide the warning. Cover
  launcher-permission-help-cut-before-warning.md. From plan `menus-and-help-stay-clear`.

## Implementation and acceptance

Use the existing paragraph renderer in `crates/gui/farhelm-gui/src/launcher/view/choices.rs` and
`crates/gui/farhelm-gui/src/launcher/view/search.rs`. Reuse the blank-line split used by the session row on the
launcher's own words. Keep single newlines, distinct stable sentence IDs, accessible text and existing mode and flag
selection from `permission/words.rs`. The row's stored launch command does not belong in a draft.

Pass the question mark's permission help, the Guarded choice's help and permission rows' help in both the wide pane and
narrow popover to `HoverHelp::paragraphs`. Preserve refusal precedence and structured host text. Keep unrelated short
help, docs activation, focus, search ordering, wording and launch behavior unchanged.

Exercise all three surfaces with long Guarded Codex help. Check the selected presentation and painted final warning
beyond eight lines with real text and enough window height. Accessible words alone already pass. Reuse the layer layout
test and cover keyboard help where focusable, ordinary short help and docs activation. Close
`review_feedback_queue/launcher-permission-help-cut-before-warning.md` here.

## Execution

First verify that the nearest Git worktree or jj workspace containing this session (including a Git worktree file) is
Farhelm, with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If wrong, stop without writing anything or trying
a parent checkout. Report the checkout mismatch. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/show-full-launcher-permission-help` with `cargo xtask records path plan/show-full-launcher-permission-help` and
invoke `agent-resumeable` on the resulting absolute path to `log.md`. Start fresh only if absent. Otherwise read it all
and reconcile with the current Decisions, VCS and open PRs per steps 5–7. Keep handoff material in the record's
`notes/`. Follow `plans/.agents/outside-files.md`, "When records are pushed".

Immediately after resume setup and before delegating, start your own resource watchdog. Follow `scode-build-goal`, "What
the goal file must contain", Resource watchdog, in full. Resolve the skill's `scripts/watchdog` with `realpath`. Keep
`farhelm-plan-show-full-launcher-permission-help-watchdog.json` in the parent directory of the executing checkout,
outside the record. Reconcile prior monitors from the log. Verify alert, exit and stale delivery on throwaway files at
five seconds. Arm the observer before the sampler (Codex wake-on-exit or Claude Code Monitors, logged background
fallback for unavailable or failed delivery). Sample every 60 seconds at default thresholds. Watch checkout, home,
system temporary directory, status directory, session scratch and additional worktree or build filesystems. Log paths,
handles and delivery method and carry them through handoffs. Run `check` before every launch and at boundaries. Pause
launches on shortages or failed monitoring until recovered and checked, reclaiming only owned resources. Log persistent
blockers. Stop owned monitors at close.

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
on that base through delivery. Use `plan/show-full-launcher-permission-help/<nn>-<short-name>`. Restructure even earlier
runs' PRs to fold corrections into their owners. Verify the claim with `queue status` and push records before every
bookmark push per step 9. Keep PRs drafts. Never mark ready or merge.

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

- R-VVCRW and R-AVV1M require unclamped paragraphs within existing width and viewport limits.
- R-5TBDD, R-X68AF, R-50PZM, R-6HS4Y and R-EC8PY keep mode guidance, flags, caveats and docs behavior.
- R-SAMRN and R-95RYK preserve stable identity and host text boundaries.
- R-AXZPT, R-42WBP and R-GXHZE retain keyboard and pointer help behavior.
- R-VE9DD requires real text for layout assertions.
- R-48XTJ, R-BCYZQ, R-QJB3P, R-RRFDG and R-ANTM3 preserve dispatch and mode meanings.
- R-53A55, R-BFYED and R-4W7XQ keep the current defaults.
- R-W091R, R-EYQVX, R-THAT6, R-8EQFY and R-KJ5VF keep both layouts, grouping and refusal help.
- R-17G3N, R-YPHS5, R-PPBCM, R-FD7CR and R-1A6DV keep field focus and acceptance order.
- R-BN9KY, R-7KPFS, R-BHA03, R-N9C6S and R-V21EK preserve typed, escaped, direction-isolated host text.
- R-NJES0, R-R6TZG, R-NPQ44 and R-BB5SS preserve accessible descriptions and overlay placement.

### Must change

None.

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

No release note now; ask during the release.

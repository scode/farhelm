# Keep Enter from switching targets when a list changes

Build this as one independent draft PR. No prerequisite plan. The maintainer wants separate plans unless the work
touches the same component and functionality.

## Goal and acceptance criteria

- **Keep Enter from switching targets when a list changes.** If the highlighted session disappears, leave nothing
  selected until an arrow, search edit or row click. Keep the query and any refusal visible. Keep the selected template
  in Cmd+J when a new exact match arrives in the background. From plan `launcher-lists-stay-steady`.

## Implementation outline

GUI source paths in this outline are relative to `crates/gui/farhelm-gui/src/`.

“Keep Enter from switching targets when a list changes.” A second Enter after a refusal could start a command. In the
GUI's `session_list/quick_switcher.rs`, reuse the held session ID and optional selection. Distinguish a lost selection
from an initial search. Handle both `drop_gone` and registry changes that remove a match, including before repaint.
Latch the loss through renders and further pushes, even if the row returns. Never clamp to another session, New or Quick
launch. Keep text and existing error visible. No new error for a ranking change. Preserve the highlighted identity when
another row disappears. Up and Down resume around the former slot (preceding and following respectively, clamped at
ends), editing chooses afresh and a click acts on the clicked row. Keep the normal defaults for searches that never
matched. Preserve the existing proof of disappearance and filtered-list gap.

For Cmd+J use the held template name before considering exact matches. Prefer an exact name only on a fresh choice
(opening or editing, including the first results if loading). Remove redundant arrow tracking. Keep missing-name,
unreadable catalog, click and `tl:` semantics. Apply the switcher and template edits below. Update stale comments and
enforcing test references. In `quick_switcher/tests.rs` cover only/last/middle matches, empty and typed queries, a
second distinct Enter, repaint, registry loss, another row disappearing and recovery by each input. In
`quick_switcher/template_list_tests.rs` adjust both pushed-exact cases (choose explicitly in the deletion test), replace
the pushed-exact-wins expectation and prove Enter still uses the chosen name before and after arrow movement, and an
edit picks the exact name.

Remove only the Plan follow-ups entry quoted above from `TODO.md` in this PR. Run
`python3 -B scripts/todo-picker.py check`.

## Execution

First verify the nearest Git worktree (including a Git file) or jj workspace containing the session belongs to Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing anything, even a log, and report
the checkout error. Never try an enclosing checkout. Resolve project paths from this root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim resolve `plan/switcher-highlight-stability` with
`cargo xtask records path plan/switcher-highlight-stability`. Invoke `agent-resumeable` with the absolute path to its
`log.md`. Start fresh if absent. Otherwise read all of it, compare reality including open PRs, decisions and pushed
commits, and resume after step 7's independent check. Follow `plans/.agents/outside-files.md` for settings, notes and
record pushes.

Immediately after the resume protocol, before delegation, run the resource watchdog as specified below. Explicit
no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Consider parallel work only at your own model and effort, in separate workspaces for concurrent
writers. You own integration. Never delegate implementation to a weaker model or lower effort. Use native agents or
`scode-harness-shellout` where unavailable. The mandated PR gate and the resume check, blocked question and report cold
reads, spec compliance and final wording reviews in `plans/AGENTS.md`, “Sub-agents this file requires”, keep their
prescribed settings.

Use `jjstack` from step 6's `main@origin` base or resume your own open stack with the required careful rebase. Never
base on another plan or rebase onto main mid-run or before delivery. Use
`plan/switcher-highlight-stability/01-stable-picks` for the single draft PR. Restructure corrections into their owning
PR, including on resume. Before each push verify the claim and push records per step 9. Never mark ready, merge or edit
`plans/`. Use only the queue script for state. Leave docs pages and screenshot scripts alone. Follow root AGENTS.md for
Conventional Commits, Changelog fragments and Tests and validation. Apply path instructions, documentation pass, test
authoring and evidence rules per PR. Use recorded focused tests, the Rust sleep check for test edits and structural and
format checks as applicable. Check the final diff for gaps.

## Review and completion

Before finishing each PR require one fresh-context **Opus high** reviewer. Give it the checkout root resolved at
runtime, PR range or bookmark, goal and acceptance criteria, a private output file and this charter. Include
`.agents/test-authoring.md` verbatim for test changes. Review correctness, bugs, missed cases, invariants, fit to the
goal, design, simpler alternatives and idiomatic code. Write findings in severity order with file, quoted code, problem
and smallest fix. Change nothing else and touch no VCS state. Resolve findings before moving on.

Before a substantial departure or another repair round on a repeatedly corrected component, give a fresh reader at your
own model and effort the request, settled decisions, outline, diff, departure, why needed and simpler alternative ruled
out. Use this charter.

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

Give delegates bounded work. Have them report unapproved mechanisms, dependencies, checks and incomplete work before
building beyond scope. Remove unnecessary machinery. Decide routine forks including close reuse calls within scope and
record major decisions and alternatives as DECISION. Never ask questions in conversation or offer optional extras. Put
information and possible follow-ups in the report. For a material expansion, weaker guarantee, omission or required
authorization without a settled fallback, finish independent work and block under step 10. A review or log cannot
authorize it. Honor later Decisions over this text and drop superseded work and checks.

Done means the draft PR exists, passes its gate and meets the goal and latest Decisions. Delivery and close follow steps
11–12 separately, including the final wording review and report cold read.

## Resource watchdog

Resolve the scode-build-goal skill's `scripts/watchdog` with realpath. Keep
`farhelm-plan-switcher-highlight-stability-watchdog.json` in the executing checkout's parent, outside the record. Follow
the skill's “Resource watchdog” instructions throughout. Record handles, mechanism, status and watched paths in the log
and handoffs. Reconcile earlier fresh samplers through recorded handles or verified owned status PID before starting
your own. Ignore unrelated callbacks. Verify each session on separate throwaway status files at five seconds with
synthetic alert, killed sampler and observer-first stall after two samples (STALE within two missed intervals). Stop
throwaways.

Run observe before sample, both with `--status`, using Claude Code's paired 30-minute Monitors (rearm together) or
Codex's skillette-codex-wake-on-exit with `--exit-on-event` on observe. Rearm on events and replace stalled samplers
after stopping them and checking output. Without working callbacks including noninteractive runs log the fallback and
run sample in the background. Sample every 60 seconds with a separate `--path` for checkout, home, system temporary
directory, status parent, session scratch and later build or worktree filesystems (restart to add). Keep default
filesystem and memory limits. Run check at startup, before launches, after events and at boundaries. Pause launches on
shortage, missing Deno or monitoring failure. Reclaim only owned expendable resources, pause offending work, restore
monitoring and require a passing check. Log persistent failures as blockers. Never poll or extend the interval. Stop
owned monitors at close.

## Spec compliance

### Must honor

- R-WEFH2, R-N0X7F, R-WWYEG, R-08XQZ, R-NS099, R-3MAZA, R-C13SA and R-5Q8F9 keep proof, refusal, filters, loading and
  launcher handoff.
- R-WTM2M, R-3Q5QY, R-Z5PDW, R-6HPXC, R-SXMET, R-ZRXNE, R-KBCWJ, R-5Z8ZW, R-7W7CZ, R-VGB46, R-84SW3 and R-B7W3Y preserve
  entry, dismissal, ranked rows and accepted-switch effects.
- R-2ECM7, R-MVFNJ, R-CD1K3, R-JAC03, R-2F5EB, R-42F0M, R-4TAWW and R-TD05W preserve name dispatch, missing-name
  behavior and intrinsic defaults.
- R-SETXJ, R-66XHN, R-8WRYM, R-2CBD0, R-P2NN2, R-9H90D, R-ZXYFC, R-XEKMZ, R-RTA1T, R-N5DJ6, R-T3Z7X and R-RH01T preserve
  search, failed reads and admission.
- R-9GM3R, R-RBT5F, R-9K1CK, R-2J825, R-CAC7H, R-EC8PY, R-1A6DV, R-AXB3B, R-7H6BW and R-17VXP keep field focus, query,
  distinct keyboard and click choices and held-key behavior.
- R-G9KB0, R-P2EH0, R-5NHH8, R-YT23K, R-XRNS6, R-QH32R, R-CEG08, R-XBPQ5 and R-7XZJY preserve presented targets, reveal
  and input guards. R-H800G and R-TA0MY keep the pushed registry authoritative.
- R-T2TN6, R-4K6V3, R-HSMRA, R-T7BJX, R-N05K3 and R-RQX27 keep GUI checks deterministic and on production paths.
- R-STXSN, R-SMCM7, R-F64VS and R-765KA preserve product authority, confirmed decisions and scoped exceptions.
- R-XDDVD, R-NBMCM, R-BSNBS, R-G2CDR, R-4VP47, R-CYBYP and R-G1759 preserve the shared frame, entry conditions, pending
  form and catalog names.
- R-G2G6C, R-K4BPH, R-QAPWR, R-EYW5X, R-4FH5Z, R-12PKE, R-FW585 and R-X712X preserve quick launch, fallback and refusal
  by entry point.
- R-8GH0R, R-KD04V, R-8MRC4, R-G645K, R-6A4K7, R-0GZCQ, R-KJ5VF and R-569FE preserve focus, reset, redraw and safe
  dispatch.
- R-C8037, R-SAMRN, R-CD77R, R-B37QE, R-7P4ZT, R-2K9Y4 and R-ZE775 retain full session identities and template names.
- R-CZYVW, R-FRZG9, R-YBD2Z, R-9V9W1, R-YAEY1, R-6XCCZ, R-HEVXV and R-JM7BE preserve row order, labels and the
  distinction between missing and unreadable results.
- R-8XZ82 and R-46MDH tie attention changes to actual session switches.

### Must change

The adopted switcher decisions settle these six changes. Preserve other detail and check history, enforcing references
and summary budgets. No further approval needed.

- R-4F4BY currently reads “Arrow keys choose and Enter opens the selected session, even while a session action is
  pending; the first match starts selected, and a held Enter picks nothing, here or in the template list.” Replace with
  “Arrow keys choose and Enter opens the selected session even during a pending session action. The first match starts
  selected. If the highlighted session disappears, nothing is selected until an arrow key, a query edit or a row click.
  A held Enter picks nothing here or in the template list.”
- R-S1SXV currently reads “With text typed, a pinned "New session named X" row follows the matches; it is selected when
  nothing matches, except while the session list is loading.” Replace with “With text typed, a pinned "New session named
  X" row follows the matches. It starts selected for a search with no matches, except while loading. Losing the selected
  session never selects New (R-4F4BY).”
- R-DMFYA currently reads “With no query, a final "Quick launch: <template>" row uses the direct quick-launch path (or
  opens Templates to mark one); the first recent session stays selected.” Replace with “With no query, a final "Quick
  launch: <template>" row uses the direct quick-launch path (or opens Templates to mark one). The first recent session
  starts selected if present. Losing the selection never selects Quick launch (R-4F4BY).”
- R-GKGJR currently reads “The quick switcher takes host marks and names from the registry the store holds, while
  keeping its own session listing; a registry change never moves the selection off a row that is still listed.” Replace
  with “The switcher uses registry host marks and names with its own listing. Keep the selection by identity. If it
  disappears, keep the query and any refusal. Select nothing until an edit, row click or arrow (R-4F4BY). Up and Down
  select the rows before and after the lost slot respectively, clamped at the ends.”
- R-PZRJ5 currently reads “A template name exactly equal to the trimmed query (case-sensitive) is highlighted over an
  earlier substring match, and Enter starts it.” Replace with “When the template list first chooses after opening or a
  query edit, a case-sensitive exact match for the trimmed query beats an earlier substring match. A later exact match
  cannot take the highlight or Enter from the chosen template.”
- R-WN9TW currently reads “The Cmd+J list and the switcher's `tl:` section keep their choice as a template name, so a
  pushed change or a failed template read never hands Enter to another template, except that Cmd+J prefers an exact name
  until the arrows move (R-PZRJ5).” Replace with “The Cmd+J list and the switcher’s `tl:` section keep their choice by
  template name through pushes and failed reads. Cmd+J prefers an exact name only when choosing afresh (R-PZRJ5).”

R-4F4BY, R-S1SXV and R-DMFYA live in `CONTRACT/desktop-chrome-and-ui.md`. In
`crates/gui/farhelm-gui/src/session_list/INTERNALS.md` replace the final two R-GKGJR detail sentences “The selected row
stays selected when a pushed registry changes which sessions match, and when a pick drops a gone session (R-WEFH2). If
the selected session itself leaves the list, the match that takes its place is selected, or the one above if it was
last.” with “Keep a matching row selected when others disappear (R-WEFH2). After loss, Enter does nothing even if the
row returns.” In `CONTRACT/templates-quick-launch.md` replace R-PZRJ5 detail “Arrowing to another row changes that
choice.” with “Arrowing to another row changes that choice. The first results after a wait count as a fresh choice if no
template has yet been chosen for this query.” R-WN9TW lives in the GUI's `templates/INTERNALS.md`.

### Concern checks

R-3BX7G and R-6D400 no, neither wire nor version or snapshot changes. R-ZM4W8 no, stored data and defaults retain their
meaning. R-QMPWJ no, no restart, running session or update handoff changes. R-RDJKN and R-C5698 no, no site, bundle,
installer or updater work. No public API, agent CLI or terminal change. No new connection, credential flow, trust
decision or destructive action. No new harness or provider branch. Only transient list choices change.

Run the whole-stack review once under `plans/.agents/executing.md`, “Executing one plan”, step 11, applying
`.agents/spec-compliance-review.md`, “Repeating a review”. Block on unlisted changes needing maintainer approval.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks.

## Release note

No release note now; ask during the release.

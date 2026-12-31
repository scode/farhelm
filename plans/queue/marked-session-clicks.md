# Require a fresh click when marked session actions change

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7260, #7261, #7262, #7263. They are the scope of this
plan.

- **Marked sessions.** The marked bar and menu can act on changes during a click. Require a fresh click if the action,
  targets, availability or consequences change, including the first terminal opening. Cover Stop, Delete,
  Restart/Replace and environment actions. Even a changed title may cost a click. Address the queued Stop finding here.
  From plan `held-click-consent-changes`.

## Proposed implementation and verification

One GUI PR. In marking.rs require shown_before_press before any effect, including closing the menu, in EnvControl and
both pairs of bar and combined menu handlers. Keep ActionFrame equality and later checks. Compare the exact offer
including Restart/Replace exclusions in bulk.rs. Keep rows already starting out of that press even when a refusal leaves
both marks and the listing intact. Still exclude rows that have since started. In bulk_environment.rs preserve the
captured host exclusions through the frozen check as well as current activity checks. Keep the earlier result and
mixed-selection warning. Preserve keyboard controls, metadata, confirmation and dispatch rules.

Use real press and release events across presentation on both surfaces. With Skip on and no tab, hold Stop while a first
tab opens. After presentation the release must send nothing and open no question. Check a fresh click with the right
guard. Exercise changed targets, Delete consequences, Restart becoming Replace, a prior start settling, and the three
environment actions. With two marked hosts and one already checking activity, let that check finish before redraw. Only
the other host may enter the check. After a changed presentation even the check needs a fresh click. Cover unchanged
redraws and ordinary overlapping checks. Resolve marked-stop-first-tab.md.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/marked-session-clicks` after claiming. Follow plans/.agents/outside-files.md. If it
exists read the whole log, check it against VCS and open PRs and resume. Otherwise start fresh. Record consequential
decisions as DECISION with alternatives as they happen.

Immediately after resuming or starting, before delegating, start the resource watchdog below. Use no-workhorse mode.
Stop any active galaxy-brain orchestration. Never invoke, load or follow scode-galaxy-brain or scode-model-routing.
Never delegate implementation to a weaker model or lower effort. Consider parallel same-model, same-effort help where it
saves time without losing quality, isolating writers in separate worktrees or workspaces and integrating their work
yourself. Use scode-harness-shellout when the required model isn't available natively. The required resume check, cold
reads of blocks and reports, spec review and user-facing text review in plans/AGENTS.md are exempt and retain their
requirements. So does the PR gate below.

### Resource watchdog

Use `scripts/watchdog` beside the installed scode-build-goal skill, resolving its real path. Keep
`farhelm-plan-marked-session-clicks-watchdog.json` in the executing checkout's parent, outside the record. Follow that
skill's “Resource watchdog” instructions for verification, launch, operation, recovery and shutdown. Log handles,
delivery mechanism, status and paths across handoffs. Reconcile existing monitors on resume. Stop the earlier sampler
via its recorded handle or verified status PID before replacing it.

Prove delivery on fresh scratch files at five-second intervals with synthetic alert, sampler death and a stall after two
samples. Stop the trials. Start observe before sample. In Codex use separate skillette-codex-wake-on-exit runs with
--exit-on-event on observe. Acknowledge and rearm on events. In Claude Code use paired 30-minute Monitors and rearm both
together. If unavailable or verification fails, log why and run sample in the background with explicit check at launches
and boundaries. Without Deno pause launches. Sample every 60 seconds at default disk and memory thresholds. Watch
checkout, home, system temp, status directory and scratch. Restart with any additional filesystem used for worktrees or
builds.

Run check immediately, before each workload and at boundaries. Pause launches on shortage or monitor failure. Address
alerts by freeing owned finished work or stopping the responsible worker. Recover dead or stale monitors without
duplicate writers, check again and resume only when healthy. Log unresolved failures and follow the skill's retry
limits. Stop owned monitors at close.

### Scope and review

The requested behavior and the rules below bind the work. The outline is a proposal. Resolve routine choices within
scope and log them. Remove needless machinery. Before a substantial departure, or another round of repeated fixes to one
component, get a fresh independent reassessment at your own model and effort. Supply the request, decisions, outline,
current diff, proposed departure, reason, rejected simpler alternative and private findings path. Use this charter.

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

Keep delegated work within the outline. Have delegates report dependencies and incomplete work before building any
unapproved mechanism. Continue independent work. A scope expansion, weaker guarantee, dropped requirement or decision
only the maintainer can make without an agreed fallback requires blocking under plans/.agents/executing.md step 10.
Never ask in conversation, even for optional work. Put observations and possible follow-ups in the report. Neither a
review nor the log authorizes a change.

Use jjstack for a linear stack of small reviewable draft PRs. Follow plans/.agents/executing.md steps 5–12, starting on
main@origin or resuming this plan's own rebased stack. Stay on that base. Use
`plan/marked-session-clicks/<nn>-<short-name>`. Restructure existing PRs rather than stacking corrections. Keep claim
and record checks before pushes. Never mark ready, merge or edit plans/. Follow AGENTS.md for commit wording, changelog
fragments and validation. Keep website docs and screenshot specs out of scope. Remove every covered TODO in the last PR.

Before finishing each PR, require one fresh-context **Opus at high effort** reviewer. Supply the actual repo root,
commit range or bookmark, acceptance criteria, private findings file and the following charter. Review the PR for
correctness, bugs, unhandled cases, broken invariants, adherence to the goal, design fit, simpler alternatives and
idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write only the findings file.
Change no VCS state. Resolve findings before moving on.

The goal is complete when the open stack meets the criteria and latest Decisions and every PR has passed its gate.
Follow step 11 for the final whole-stack reviews and delivery report, then close under step 12.

## Spec compliance

Run the whole-stack review once under plans/.agents/executing.md step 11. Apply “Repeating a review” in
.agents/spec-compliance-review.md. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected checks. Block on any unlisted change that needs maintainer approval unless a later Decision
covers it.

### Must honor

- R-G9KB0, R-5NHH8, R-XRNS6, R-YT23K, R-NX2GG, R-97RYH — distinguish ignored input from accepted work and never widen
  early consent.
- R-DT3YT, R-TS3VJ, R-2TZ5M — carry the offer shown before the press. Live checks can narrow it.
- R-665XY, R-CEG08, R-RC5MA, R-EN0DJ, R-7W585 — preserve interrupted presses, keyboard activation, unavailable help and
  menu close behavior.
- R-PTEYX, R-XDAA9, R-3VDST, R-RY01J, R-KS7NC — same actions and displayed marks on both surfaces, with existing host
  rules.
- R-3V5KZ, R-CH7N8, R-4B1FS, R-HEN3Y, R-QJK5S, R-T6SEX, R-E517W — preserve per-row start choices, omissions, progress,
  consent and retries.
- R-YRP81, R-7VQSH, R-87FAP, R-Q4DVY, R-JB2D0, R-849X5 — keep independent batches, busy refusals, marks and admitted
  work.
- R-MSEN9, R-9BG71, R-7KJS4, R-X4PSX, R-5939G, R-SBZ3E, R-2SRFP, R-C8Q6V — protect shown state including zero tabs even
  with Skip.
- R-CR7XB, R-KZ5JW, R-HXPNJ, R-BTHWQ, R-MVW5B, R-FMMJV, R-G7ACS, R-WDCMN, R-CYFE7, R-45WFZ, R-0Q647, R-MND9D — preserve
  mandatory questions, reword, answer and focus behavior.
- R-08Z5Q, R-M9ES0, R-12H9H, R-XTSRJ, R-H800G — keep existing sources of availability, raw status and live vetoes.
- R-M429Y, R-399SH, R-RTG00, R-B2QVC, R-V46F9, R-JGQCF — retain request guards and grouping.
- R-KJ5VF parity, R-569FE accident protection and R-0GZCQ reporting after admission, R-5EYGS and R-3QQC4 common actions,
  R-XDAA9 inert sweep, R-3VDST combined menu, R-PTEYX displayed marks, R-RY01J Stop/Delete eligibility.
- R-2805S closing menus inert, R-2J825 mixed-input limit, R-9GM3R highlight, R-G9FHQ ordered keys, R-V4P1S moved-on
  results, R-7W585 automatic close and R-RC5MA shown highlight. R-CYFE7 freeze answers, R-45WFZ wait for presentation
  and R-0Q647 restore pre-menu focus. R-XY93X keep destructive focus classification aligned with included rows.
- R-MSEN9 shown consent, R-9BG71 independent checks, R-7KJS4 only additional tabs covered, R-CR7XB Skip exceptions,
  R-KZ5JW environment Delete always asks, R-HXPNJ other questions remain, R-BTHWQ one question with mixed/activity
  warnings, R-MVW5B per-row disclosures, R-X4PSX Stop exclusions and per-target guards, R-FMMJV Delete lanes, R-G7ACS no
  widening on reword, R-WDCMN dismissal and focus and R-849X5 no global lock. R-PAD9D tabs always ask on Delete. R-94YRK
  Stop warnings. R-6P0SX keep full targets.
- R-08Z5Q bulk eligibility ownership, R-12H9H raw activity, R-5939G failed runs and separate guards, R-M9ES0 dispatch
  host, R-P529B environment Delete consent and R-VFSWX grouped results, R-0AM7N skipped waits. R-RXT95 per-session
  store. R-5Y41Z billed Stop, R-N0VYH fresh activity, R-YKQTS per-session Delete, R-F6ZZ7 disconnected Delete, R-V1F7P
  no escalation. R-D683N both Stops, R-ETMN8 pending launcher, R-0QQ0X activity uncertainty, R-4MQ7F background work.
- R-QJK5S silent exclusions. Preserve R-3V5KZ ended-only, R-CH7N8 prefer Resume, R-4B1FS ask before Replace, R-HEN3Y
  unsafe exclusions, R-T6SEX availability and dispatch checks, R-E517W queue and focus. R-9H18Q and R-WP6AH protect
  drafts, R-D5TWK skip unknown/active goals, R-M429Y keep batch preconditions.
- R-KS7NC host grouping and activity rechecks, R-YRP81 per-host pacing, R-7VQSH accepted work, R-87FAP refusal lines,
  R-Q4DVY mark ownership and R-JB2D0 independent work. R-NJQ00 unrelated work and R-DEXZZ own exclusion. R-1ASHS
  operation lifetime and R-RY5HT typed keys.
- R-1CA9Z one mechanism, R-T2TN6 automated tests, R-8MRC4 no sleeps or system clock, R-G645K no callback panics. R-F8C4B
  use owners, R-N05K3 seeded scheduling, R-T7BJX flush outside updates, R-HSMRA fake channel, R-RQX27 real production
  path, R-SAMRN stable IDs, R-6A4K7 redraw in updates. Root R-48XTJ no provider or harness forks.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.
These edits follow directly from the settled behavior.

session_list/INTERNALS.md, new ID at execution. Current “no current rule”. Proposed summary “On the marked bar and
combined menu, Stop, Delete, Restart/Replace, Stop and suspend, Suspend and Resume need a fresh click if the action,
targets, availability or consequences change on screen during a press. Even a title change can cost a click. Before
redraw, live checks may narrow the shown offer but never widen it.” Detail “A first terminal tab changes what Stop can
close even with confirmations skipped (R-X4PSX). A row already restarting or being replaced stays out of this press
(R-QJK5S). A host already checking activity stays out of a new check. An unchanged redraw keeps the press.” Enforce with
the corresponding held and fresh GPUI cases plus review.

### Concern checklist

Root INTERNALS R-3BX7G no wire change or fixture, R-6D400 no host or replay change, R-RDJKN no fetch change, R-ZM4W8 no
persistence or defaults, R-QMPWJ no old session input change, R-C5698 no release or layout change. No CLI, agent
terminal, credential, outbound, trust or new destructive operation. Existing destructive activation checked against
destructive-consent.md. No per-kind branching. Short UI action is a synchronous admission check. Existing questions stay
modal and R-JB2D0, R-YRP81, R-849X5, R-DEXZZ require unrelated work to remain available with per-target exclusion. No
new overlap.

## Release note

No release note needed.

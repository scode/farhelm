# Show filled setups and tab changes before a separate launch

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7240, #7259. They are the scope of this plan.

- **Recent setups.** A separate Enter or Launch click can start a filled setup before you see it. Ignore that press
  until the new form appears. Press again if needed. Direct Enter on a highlighted recent in the starting list still
  launches immediately. Long details can still cut off Custom. From plan `launcher-yolo-visible-before-enter`.
- **Agent and Command.** Undo on a permission warning or a search pick can run the other tab before it appears. Require
  a fresh Enter or Launch click once the new tab is visible, even if permissions didn’t increase. From plan
  `launcher-yolo-visible-before-enter`.

## Proposed implementation and verification

One launcher PR. Advance the existing launch_revision on each successful take_recent in view/recents.rs, including
clicks and same-tab query fills. Compare tabs across undo_escalation and take_search_row. Cover both directions of Undo
and all search paths that change tabs. Keep existing template and permission waits. Same-tab Undo alone adds no wait.
Keep the checked take_start_row path to press_at for the direct Enter exception. Preserve the existing presentation and
consent checks. No new timer or layout work.

Use raw input as in check_rapid_launch so a test helper cannot draw the form too soon. Test early Enter, early click and
mouse-down spanning presentation, then a single fresh submission of the expected draft. Include same-risk switches, an
explicit folder and a case without a host question. Check direct Enter, wake and dropped templates.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/show-setup-before-launch` after claiming. Follow plans/.agents/outside-files.md. If it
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
`farhelm-plan-show-setup-before-launch-watchdog.json` in the executing checkout's parent, outside the record. Follow
that skill's “Resource watchdog” instructions for verification, launch, operation, recovery and shutdown. Log handles,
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
`plan/show-setup-before-launch/<nn>-<short-name>`. Restructure existing PRs rather than stacking corrections. Keep claim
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

- R-Q6GC6 preserve direct Enter, waiting-template and wake exceptions.
- R-YPHS5 preserve direct tab and raised-permission waits and ordinary choice behavior.
- R-MQ2SJ keep wake consent tied to the installation shown at press start.
- R-CHJ9S retain comparison and restore it on Undo.
- R-RHA5A keep recipe with place.
- R-EJQPF retain the installation binding.
- R-A646P keep high permissions in the footer.
- R-BW6CV preserve wrapping and paging for highlighted details.
- R-7Y3X4 keep source marks and restore on Undo.
- R-RCSSY retain both drafts.
- R-X617Z keep side-list keyboard behavior.
- R-17G3N keep search application and focus.
- R-NY78N keep disabled recents in Replace with and Restart with.
- R-WHFSN refuse stale choices.
- R-WRWWN preserve background result handling.
- R-9TKH5 retain closed-query and spaces behavior.
- R-RJXW9 keep one creation action.
- R-ZVB57 preserve ordinary validation and refusal.
- R-1EK0W retain shell selection then fresh submission.
- R-9RDJC never launch on repeat.
- R-04C7G keep confirmations modal.
- R-S5F31 disallow duplicate submissions.
- R-DT3YT use shown action state.
- R-TS3VJ require presentation even after a redraw for key dispatch.
- R-2TZ5M allow live refusals.
- R-665XY end presses on disabled controls.
- R-CEG08 ignore synthesized keyboard clicks.
- R-PPBCM retain owner-provided action.
- R-XBXJ6 retain shared tab handling.
- R-FD7CR preserve choice-before-action ordering.
- R-YPT41 preserve modified and held key behavior.
- R-1A6DV keep option rows unfocused.
- R-EC8PY keep focus on owning field.
- R-AQDRR retain applied installation claim.
- R-CK99T check offering installation.
- R-28N2Z preserve history refresh and checkout revision.
- R-2ZPSB bind any YOLO question to original dispatch.
- R-KJ5VF, R-569FE, R-0GZCQ, R-765KA — consistent controls, accidental input guards, ordinary failure reporting, scoped
  exceptions.
- R-G9KB0, R-5NHH8, R-YT23K, R-XRNS6, R-TS3VJ, R-DT3YT, R-2TZ5M, R-45WFZ — presented action at press start, live
  refusals and independent answer checks.
- R-P2EH0, R-QH32R, R-2J825, R-9K1CK, R-JM7S7, R-665XY, R-CEG08, R-FD7CR, R-XBXJ6, R-PPBCM — keep highlight, held-key,
  click and choice semantics.
- R-A646P, R-BW6CV, R-X617Z, R-17G3N, R-ZVB57, R-9RDJC, R-WRWWN, R-WHFSN, R-NY78N, R-GV6GH — unchanged presentation,
  focus, valid choice and tab semantics.
- R-MQ2SJ, R-04C7G, R-4VP47, R-TZDNA, R-QWG1W, R-4XYRN — preserve wake, modal confirmations and template guards.
- R-P8CTX, R-XCQ5R, R-5BEXS, R-QHP63, R-THAT6, R-8885F, R-2PHC8, R-6S5D7 — preserve pending work, holds and source
  consent.
- R-2456G, R-5RZZ4, R-TBNWK, R-T7TEN, R-WZ9QD, R-SK9D8, R-VBMRS, R-VWK8B, R-188T6, R-HQQK0 — retain danger comparison,
  complete Undo, focus, generation and answer guards.
- R-DTNEW, R-KSDXN, R-GCKJP, R-AQDRR, R-M1HSH, R-CK99T, R-505C2, R-5HJ9N, R-9E7MH, R-TWC9W, R-SM6K2 — keep row identity,
  refusal, installation and destination rules.
- R-T2TN6, R-8MRC4, R-6A4K7, R-T7BJX, R-HSMRA, R-RQX27 — deterministic GUI tests with explicit frames and production
  handlers.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.
These edits follow directly from the settled behavior.

- R-Q6GC6 summary currently ends “a query result only fills.” Append “After a recent setup fills the form, ignore any
  separate Enter or Launch click begun before the filled form appears.” Detail currently ends “A query result for a
  recent setup fills the form without launching.” Append “Ignore any separate launch press begun before the filled form
  appears, even if the tab and permissions stayed the same. Showing it before mouse-up doesn't count. This leaves Enter
  on the empty field's highlighted recent free to launch in that same press under the checks above.”
- R-YPHS5 summary currently “Switching tabs by keyboard or click only selects the tab. Wait for a fresh launch action
  after the new tab appears, even on a host that skips YOLO confirmation.” Replace with “Selecting the inactive tab only
  switches tabs. After that switch or a tab change from search or permission Undo, wait for a fresh launch action after
  the tab appears, even at the same or lower risk or on a host that skips YOLO confirmation. Direct Enter on a
  highlighted recent keeps R-Q6GC6.” Detail currently “When Enter, Space, a navigation key or a click selects the
  inactive Agent or Command tab, ignore Enter and Launch clicks until the new tab appears on screen (R-TS3VJ).” Append
  “The same wait applies when taking a search result or using Undo on the permission warning changes the active tab,
  whether or not permissions increase. Ignore a launch click begun before presentation even if released afterward. Enter
  on a highlighted recent in the empty field follows R-Q6GC6.”

### Concern checklist

- R-3BX7G no, same messages and protocol. R-6D400 no, no host, replay or snapshot changes.
- R-RDJKN no, no site traffic. R-ZM4W8 no, volatile form only, no changed defaults, persistence or fixtures.
- R-QMPWJ no, older sessions and resume paths unchanged. R-C5698 no, no installer, updater, bundle or release changes.
- No CLI or agent terminal changes. No outbound connection, credentials, new trust decision, permissions change or
  destructive action. The same launch still needs all its existing approvals. No harness/provider branch.
- Short UI operation yes. Synchronous edits in the modal launcher. The existing shown-frame check excludes premature
  launch by keyboard or pointer. No request, queue or additional overlap before admission. Existing confirmation and
  pending-launch behavior remains.

## Release note

No release note needed.

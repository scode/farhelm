# Check the Mac app after reboot before manual removal

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7239, #7242, #7255. They are the scope of this plan.

- **Check the Mac app after rebooting.** When an update refuses an old installation or cannot read its version and
  uninstall cannot finish the job, tell the user to verify the app before deleting it by hand. Update the guide, rule
  and regression test together. From plan `uninstall-manual-advice`.

## Proposed implementation and verification

One PR. In crates/farhelm-supervisor/src/installation/install.rs reuse mac_manual_removal_app_step with the actual
displayed app path in the upgrade floor refusal's manual fallback. A different copy could occupy the same path by the
time the Mac restarts. Keep the restart instruction first and the command paths specific to this installation. Keep
ordinary uninstall first, with no reboot on that path. Preserve the refusal conditions, exit status, data warning, older
layout handling, lock messages and protection for unrelated files. No new deletion or detection code.

In CONTRACT/install-local.md R-99RQA extend the requirement to check the app after rebooting from lock refusals to the
below-floor manual fallback too, including missing or unreadable installed-version records. Keep the command
qualification for lock refusals and the existing exceptions. In docs/install_uninstall.md put the check and instruction
to leave a different app alone immediately before the fallback's Trash step.

In crates/farhelm-supervisor/src/installation/install/tests.rs adapt the below-floor test and cover unreadable or
missing version information. Check the actual path, order, conditional deletion and leave-alone advice, both command
paths qualified, no update and no unconditional deletion. Run focused installer unit tests using temporary homes. Never
exercise the live installation. Last PR removes the TODO. No other product changes.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/verify-app-after-reboot` after claiming. Follow plans/.agents/outside-files.md. If it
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
`farhelm-plan-verify-app-after-reboot-watchdog.json` in the executing checkout's parent, outside the record. Follow that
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
`plan/verify-app-after-reboot/<nn>-<short-name>`. Restructure existing PRs rather than stacking corrections. Keep claim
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

- R-SMCM7, R-F64VS, R-4DGJ9 — retain prior decisions and record the new scope.
- R-0GZCQ, R-569FE, R-0T985, R-039HR, R-AXJCJ — give actionable, path-specific local recovery advice.
- R-3A4GF, R-DPG2Z, R-WEQJZ, R-E48FV — stop local work, uninstall first, then reinstall. Reboot only for manual removal.
- R-S8460, R-7E97J, R-BEPD8, R-E9EEE, R-0SAFR, R-T36TS, R-FZMJ6 — preserve state and unrelated files. Qualify both
  command paths.
- R-6W247, R-ZN3W4, R-NJQCK, R-697Z8, R-JXXEX, R-G5RC2, R-PPCBS, R-V27QE — retain lock, stop and partial-failure
  behavior.
- R-GD5AH, R-C7RX7, R-8VVRD — update the operator guide alongside the refusal.
- R-6BRNM, R-X1137, R-PNPEE, R-5XZ18 — verify fixture evidence, preserve native acceptance coverage.
- R-S32AJ, R-EZ49S, R-3BARK, R-F6CA5, R-2MV73, R-JY5EJ — preserve gate order, source cases, status 76, data caveat and
  all manual fallbacks.
- R-4R937, R-DV5XJ, R-HZP4G, R-JJ8B8 — retain the floor comparison and both installer entry paths.
- R-QG9WJ, R-SY6RS — account for the supervisor surviving quit.
- R-C9Q55, R-6F174, R-YSM2V, R-E5MAA, R-B4A43 — preserve the failure interface and updater warning.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.

The maintainer confirmed the post-reboot check in the landed review of uninstall-manual-advice. In
CONTRACT/install-local.md R-99RQA keep the first summary sentence and first detail paragraph, including both exceptions.

Current remainder of summary

> When a lock refusal gives these steps, it tells the user to check after rebooting that the app at the named path is
> the one they intend to remove and otherwise leave it alone. It also says to remove the Terminal command only if it
> belongs to this installation and to keep other links and wrappers.

Replacement

> Whenever a refusal gives these steps, including the installer's manual fallback for an old installation or a missing
> or unreadable installed version, it tells the user to check after rebooting that the app at the named path is the one
> they intend to remove and otherwise leave it alone. Lock refusals that give these steps also say to remove the
> Terminal command only if it belongs to this installation and to keep other links and wrappers.

Current final detail sentence

> Either way the path can change during the restart, so the lock refusal tells the user to verify the app after
> rebooting and leave it alone unless it is the Farhelm app they meant to remove.

Replacement

> Even when the installer checked ownership before refusing an update, another app can take the same path during the
> restart. Both the manual fallback for that refusal and the lock refusals tell the user to verify the app after
> rebooting and leave it alone unless it is the Farhelm app they meant to remove.

Record the December 30 confirmation in spec-lore/HISTORY.md under R-99RQA. An app at a previously checked path can
change during reboot.

### Concern checklist

R-3BX7G no supervisor wire. R-6D400 no terminal or agent host protocol. R-RDJKN no release fetch changes. R-ZM4W8 no
persisted state. R-QMPWJ no session paths or arguments changed. R-C5698 yes for human prose written to install-failure,
caught by installer-updater-layout. Checked install-local, app-updates, mac-bundle-layout, updater-installer and
release-site. No handoff format change.

No older/newer component semantics, snapshots, restart survival, session update needs, installation layout, release
site, agent CLI or agent terminal change. No connection, credential, trust decision or destructive action added. The
approved check concerns the user’s own manual removal. No harness or provider branching. No UI action or overlap.

## Release note

No release note needed.

# Keep credential delivery warnings visible and clarify Settings feedback

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7390, #7393, #7396. They are the scope of this plan.

- **Credential delivery.** Ordinary Save can focus Add and scroll a missed delivery warning out of sight. Keep a compact
  warning above the list, make affected hosts and reasons reachable, and restore focus to the edited row or previous
  control. Keep the save-on-close behavior. Long lists still need scrolling. Reconnect unreachable hosts and restart
  agents to pick up changed values. From plan `settings-navigation-and-validation`.
- **Test alert.** Say “the saved topic” instead of “this topic” on success. Send test still uses the saved settings.
  Save edits to test them. Acceptance still doesn’t prove the phone received it. From plan
  `settings-navigation-and-validation`.
- **Confirmations.** Remove doubled punctuation when restoring confirmations fails. Keep the failure reason followed by
  the warning that confirmations may still be off. From plan `settings-navigation-and-validation`.

## Proposed implementation and verification

1. In frame.rs keep the existing Credentials heading and put a compact accessible warning outside the scrolling
   overview, e.g. “Credential saved. Check delivery details at the top of the list.” Keep escaped host names and reasons
   at the top inside the list, below Resume when present. Explain reconnection and restart. Reuse the existing delivery
   report. Preserve secret handling and distinguish refused saves. Remove the ordinary missed-host shortcut to Add in
   close_editor. Use the existing opener and row fallback with the initiating press mark. Keep the separate closing
   branch, including a close awaiting Save. Test visible focus after a distant Edit, prior focus when clicking Edit,
   Home and Page Up to reach long details, pointer scrolling, refresh, moved-on cases and closing in a small window.
2. In ntfy.rs tested_line refer to the saved topic. Check fallback and quiet hours, keeping the unsaved hint and server
   acceptance semantics. In choices.rs join the escaped reason and existing warning using host_text::sentence_gap. Test
   punctuation and trailing whitespace.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/settings-save-and-warning-feedback` after claiming. Follow
plans/.agents/outside-files.md. If it exists read the whole log, check it against VCS and open PRs and resume. Otherwise
start fresh. Record consequential decisions as DECISION with alternatives as they happen.

Immediately after resuming or starting, before delegating, start the resource watchdog below. Use no-workhorse mode.
Stop any active galaxy-brain orchestration. Never invoke, load or follow scode-galaxy-brain or scode-model-routing.
Never delegate implementation to a weaker model or lower effort. Consider parallel same-model, same-effort help where it
saves time without losing quality, isolating writers in separate worktrees or workspaces and integrating their work
yourself. Use scode-harness-shellout when the required model isn't available natively. The required resume check, cold
reads of blocks and reports, spec review and user-facing text review in plans/AGENTS.md are exempt and retain their
requirements. So does the PR gate below.

### Resource watchdog

Use `scripts/watchdog` beside the installed scode-build-goal skill, resolving its real path. Keep
`farhelm-plan-settings-save-and-warning-feedback-watchdog.json` in the executing checkout's parent, outside the record.
Follow that skill's “Resource watchdog” instructions for verification, launch, operation, recovery and shutdown. Log
handles, delivery mechanism, status and paths across handoffs. Reconcile existing monitors on resume. Stop the earlier
sampler via its recorded handle or verified status PID before replacing it.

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
`plan/settings-save-and-warning-feedback/<nn>-<short-name>`. Restructure existing PRs rather than stacking corrections.
Keep claim and record checks before pushes. Never mark ready, merge or edit plans/. Follow AGENTS.md for commit wording,
changelog fragments and validation. Keep website docs and screenshot specs out of scope. Remove every covered TODO in
the last PR.

Before finishing each PR, require one fresh-context **Opus at high effort** reviewer. Supply the actual repo root,
commit range or bookmark, acceptance criteria, private findings file and the following charter. Review the PR for
correctness, bugs, unhandled cases, broken invariants, adherence to the goal, design fit, simpler alternatives and
idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write only the findings file.
Change no VCS state. Resolve findings before moving on.

The goal is complete when the open stack meets the criteria and latest Decisions and every PR has passed its gate.
Follow step 11 for the final whole-stack reviews and delivery report, then close under step 12.

Leave the effort brief, Status, direction, decisions, its review section and new TODOs to plan review. Stay within the
selected guidance and usability work. Leave changes to running work, permissions and user data for separate review. In
the delivery report reassess what this resolves elsewhere, whether a shared control would help and how much to take on
next, including stopping.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Run the whole-stack review once under plans/.agents/executing.md step 11. Apply “Repeating a review” in
.agents/spec-compliance-review.md. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected checks. Block on any unlisted change that needs maintainer approval unless a later Decision
covers it.

### Must honor

- R-N04HD, R-4YYYY, R-GN61V, R-ZXHK1. Keep the page heading, size, footer, scrolling and theme intact.
- R-2KR14, R-EV4ZQ. Keep search, Resume and retained results across sections.
- R-2743Q, R-7HPJ6, R-NS0X3, R-NR1D5, R-MBG7X, R-FCTN5. Preserve footer actions, draft scope, waiting closes, moved-on
  handling and close-time visibility.
- R-V4FJX, R-32JTB, R-9VCZC, R-ZAXXN, R-FN7TM. Keep in-dialog waits, failure handling and no replay.
- R-8C32M, R-Y6DQK, R-YX7JW, R-C5M7F. Keep the two lists, key form, storage warning and metadata reader.
- R-RW2E7, R-87W6Z, R-4G1V6. Keep refused drafts and write-only editing.
- R-52Y2H, R-4Z3DG, R-4TX2C, R-T15QW, R-ZB1PF, R-TD045. Use the existing safe failure details.
- R-GGTZ5, R-JEW0T, R-HK5RP. Reconnection retries delivery. Already running agents keep their environment.
- R-84MEN. Keep the one ntfy form.
- R-7KPFS, R-BHA03, R-V21EK, R-N9C6S. Escape host names and reasons in visible and accessible text.
- R-4QMTF, R-J71VR, R-V4D20, R-895Y0, R-RW94D, R-4XB1H, R-8GH0R, R-51X61, R-7P3DR. Use existing focus and scrolling
  paths, respecting later input.
- R-DK175 — restore prior focus first, including when the invoking button never took focus.
- R-KR9GC — keep fallback inside the dialog.
- R-8E0C9 — apply the initiating press test to late moves.
- R-V4P1S — leave newer focus alone.
- R-R6TZG — expose warning, host details, alert result and refusal to assistive technology.
- R-W4PPP — make the whole report keyboard-scrollable on Mac and Linux.
- R-A06TZ — supply a named stop if a scrolling region has no focusable content.
- R-YAFDH — report server acceptance inline with priority, quiet-hours effects and the saved subscription reminder.
- R-QW9BV — keep saved-state and unsaved-edit hints.
- R-1PRZX — preserve the refusal, switch rollback, warning lifetime and close wait.
- R-0GZCQ — retain actionable failure evidence.
- R-BN9KY — expose no secret values.
- R-0GZCQ, R-87W6Z, R-6EQWQ keep refusals actionable and drafts editable.
- R-BN9KY, R-4G1V6, R-07RYQ, R-7KPFS, R-BHA03, R-N9C6S, R-V21EK protect secrets and escape host text in visible and
  accessible output.
- R-8C32M, R-Y6DQK, R-YX7JW, R-1TKV9, R-2KR14 keep lists, storage notice, key form and search Resume usable.
- R-GS2BM, R-42X20, R-4TX2C, R-T15QW, R-XT92Q, R-JP9V3, R-GGTZ5, R-MQEMM preserve per-host reasons, delivery timing and
  restart advice.
- R-PEX44, R-7P3DR, R-4EZSC, R-4ZHP5, R-NR1D5, R-MBG7X, R-FCTN5 preserve busy state, close waits, detail visibility and
  focus recovery.
- R-DK175, R-60DWB, R-8E0C9, R-V4P1S, R-51X61, R-KR9GC, R-RW94D, R-895Y0, R-FZ5CF, R-4XB1H, R-MGT79 use coordinator
  return and reveal for a waiting user only.
- R-A373P, R-N04HD, R-4YYYY, R-EV4ZQ, R-R6TZG, R-W4PPP, R-4QMTF keep heading and warning accessible above a usable
  keyboard-scrollable page.
- R-YAFDH, R-QW9BV, R-SS16D, R-82HQS, R-KWMXF preserve saved test settings, server-only acknowledgement, priority, quiet
  hours and secret-free failures.
- R-1PRZX, R-2743Q, R-5QYXT, R-ZAXXN preserve the refusal and warning beside the reverted switch until the existing
  clearing event.
- R-T2TN6, R-9CBSD, R-T7BJX, R-VE9DD, R-HSMRA, R-8GH0R cover activated deterministic GUI tests and layout evidence.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.
These edits follow directly from the settled behavior.

In CONTRACT/environments-credentials.md R-JTP60 apply the following clarification with ordinary Save. Preserve the
separate close behavior and security requirements.

Current summary “A successful credential save with failed deliveries closes and clears the editor and shows the failures
on the Credentials overview.”

Current detail “A successful save with failed deliveries closes and clears the secret editor, and shows the delivery
failures on the Credentials overview.”

Proposed summary “A successful credential save that missed hosts closes and clears the editor. Keep a compact warning
visible above the scrolling Credentials overview and make each affected host and reason reachable by keyboard and
pointer. After ordinary Save, return focus to the previous control or edited row if the user waited. A close that sent
or awaits the save follows R-MBG7X.”

Proposed detail “Returning focus can scroll a long list past every failure. Keep the warning in view while the list
scrolls. For ordinary Save, follow R-DK175 and R-V4P1S. When Settings is closing, keep the missed-host lines in view if
the user waited (R-MBG7X).”

Retain existing enforcement and add the implemented ordinary-save regression test.

### Concern checklist

R-3BX7G no wire change. R-6D400 no host compatibility or checkpoint change. R-RDJKN no site or feedback change. R-ZM4W8
no persistence, default or restart change. R-QMPWJ no running-session or resume path change. R-C5698 no installer,
updater, bundle or publication change. No snapshot fixture, CLI, terminal content, outbound connection, credential flow,
trust decision, destructive action or provider/harness branch added. Short UI operations stay in the existing busy
editor or form, with close waiting, keyboard and pointer alike. Section changes and moved-on handling stay as specified.
No new overlap or cancellation.

## Release note

No release note needed.

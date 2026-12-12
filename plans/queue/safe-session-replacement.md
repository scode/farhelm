# Protect sessions and tabs during Delete and Replace

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/safe-session-replacement` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Check the displayed tabs, agent run and batch selection again before changing a session.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

## Stack in execution order

### PR 01 — Keep resumable sessions during bulk replacement

`trailing-bulk-replace-before-first-report-drained.md` · Implementation and regression coverage

Pressing Restart/Replace just after an agent first reports its conversation and exits can erase the session, scrollback
and Resume link. Confirmed in source. The exit wakes the list before reports drain. Even the first row gets a local
check, but missing rows pass and Replace ignores Resume on its fresh host read. R-5NHH8 cannot cover the two-second
fallback when the watcher fails. Timing unmeasured.

Check again before replacing. Skip a session if Farhelm can’t confirm its status or it turns out to be resumable.

**Acceptance criteria**

Enforce R-CH7N8 and R-T6SEX. Check pending reports before bulk replacement, refuse changed offers and skip unverifiable
queued rows with a reason.

**Approach**

Reuse pending-report and live resumability checks at each final replacement, including queued rows.

Check the original host and session at dispatch. A failed list refresh or changed filter is insufficient reason to drop
admitted work. Drain pending reports at the supervisor before creating a bulk replacement, as for Restart. Keep the
final deletion guard and intentional single Replace.

Start with `crates/farhelm-supervisor/src/service/ticker.rs`, `crates/gui/farhelm-gui/src/session_list/bulk.rs`,
`crates/farhelm-helm/src/sessions.rs`.

### PR 02 — Protect newly opened shell tabs

`trailing-delete-guard-ends-unseen-tab.md` · Implementation and regression coverage

An ordinary Delete or Replace showing a live agent and no tabs can close a shell the question never mentioned, even with
confirmations on. Confirmed. New terminal blocks Delete while pending, but its reply can precede the updated list. The
request then permits everything. R-7KJS4 covers only questions already naming tabs. R-MSEN9 protects this case, but
R-9BG71 omits it.

Refuse if the screen showed no tabs and a tab is now open. Apply this to groups and to skipped confirmations too.

**Acceptance criteria**

Explicitly add the no-tabs case to R-9BG71. Carry it through single and bulk actions and refuse before teardown,
including when the supervisor cannot enforce it.

**Approach**

Represent a displayed empty tab set explicitly in the existing guard and check it at teardown, including grouped and
automatic paths.

Carry tab and agent guards independently through the supervisor. Preserve existing explicit all-tab warnings and
separately confirmed environment deletion. Test unsupported peers, single, marked and skipped confirmations.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- When changing the guards, add destructive-consent to implements in crates/farhelm-proto and
  crates/farhelm-helm/src/client. Add sessions-delete to the protocol module, and sessions-lifecycle there and in the
  client for Stop.
- In the GUI launcher manifest add destructive-consent for the warning and guard that Replace with and Restart with
  dispatch.

Start with `crates/farhelm-helm/src/sessions.rs`, `crates/gui/farhelm-gui/src/session_list/delete.rs`,
`CONTRACT/destructive-consent.md`, `crates/farhelm-proto/src/lib.rs`.

### PR 03 — Avoid stopping a new run from an old error

`trailing-direct-agent-error-row-missing-ended-guard.md` · Implementation and regression coverage

After another agent restarts a failed direct session, Stop or a skipped Delete or Replace from the old Error row can
kill the new run. Confirmed. Under R-NDD3T the failed process may still be alive. The app deliberately allows stopping
it. R-5939G explicitly accepts the Stop race only. Confirmed Delete and Replace warn that it may run.

Let you stop the failed run you saw. Require a fresh action if another run has replaced it, including for Stop where the
rules currently allow this.

**Acceptance criteria**

Clarify R-9BG71 and revise R-5939G. Bind these actions to the run shown so an old Error row cannot stop a replacement.
Keep the failed process stoppable.

**Approach**

Carry the shown run through the existing ended-session guard for direct errors. Use one opaque identifier tied to the
actual launch, carried with the shown state and checked at the supervisor. A row generation alone can change on a failed
Restart.

Keep ordinary terminal errors unchanged. Reconcile the existing R-5939G follow-up if this work resolves it. Keep the run
guard independent of tab and liveness checks.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- When changing the guards, add destructive-consent to implements in crates/farhelm-proto and
  crates/farhelm-helm/src/client. Add sessions-delete to the protocol module, and sessions-lifecycle there and in the
  client for Stop.
- In the GUI launcher manifest add destructive-consent for the warning and guard that Replace with and Restart with
  dispatch.
- For the affected Stop path in supervisor service/handlers.rs add sessions-lifecycle and process-cleanup to the service
  manifest when changing that admission or root selection.
- Add destructive-consent to the supervisor direct_agent manifest when changing direct run admission and refusal.
- Add direct-agents to GUI session_list for the direct Error row's run guard.

Start with `crates/gui/farhelm-gui/src/session_list/stop.rs`, `crates/gui/farhelm-gui/src/session_list/delete.rs`,
`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `CONTRACT/session-status-row.md`,
`CONTRACT/destructive-consent.md`.

Reuse the work from PR 02.

### PR 04 — Keep excluded sessions out of a batch

`trailing-bulk-held-back-replace.md` · Implementation and regression coverage

In a mixed selection, Restart/Replace can delete an ended session if its suspended sandbox reconnects before the click
takes effect. Confirmed. A reconnect can add a session to Restart/Replace because the click ignores the displayed
exclusion. CONTRACT/session-list.md R-QJK5S says “A session whose environment is being deleted, suspended, stopped or
changing is left out with a line saying so.” crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-2TZ5M says “A question or
request that goes ahead uses the snapshot that admitted the press.”

**Acceptance criteria**

Keep the displayed exclusion and reason alongside live checks, as bulk Delete does. Test reconnect before redraw with
both confirmation settings.

**Approach**

Intersect displayed eligibility with live eligibility in the bulk path. Preserve the eligibility check at the point each
admitted row runs.

Start with `crates/gui/farhelm-gui/src/session_list/bulk.rs`, `crates/farhelm-helm/src/sessions.rs`,
`crates/farhelm-helm/src/manager.rs`, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `CONTRACT/session-list.md`,
`CONTRACT/destructive-consent.md`, `CONTRACT/environments-sandbox-sessions.md`.

Reuse the work from PR 01.

### Validation

For each code change, verify the reported failure and a neighboring valid action with focused regression coverage. Reuse
existing tests where they demonstrate the behavior. The paths above identify evidence, not mandatory edits. Choose
checks per root AGENTS.md, “Tests and validation”, `.agents/validation.md` and `.agents/test-evidence.md`.

## Scope changes and blocking

For every code fix in this stack, if execution reveals significant complexity the plan didn’t anticipate, block this
plan through `queue block`. Name the affected outcome, the requirement causing the complexity, why the simpler approach
fails and what decision is needed. Continue the drain with other eligible plans. Judge actual complexity. There is no
line-count gate.

Work unattended. Decide routine forks within the agreed scope and log them. Remove unnecessary machinery. A material
expansion, waived guarantee, missing required behavior or decision reserved for the maintainer without an agreed
fallback goes through step 10 of `plans/.agents/executing.md`. Push consistent work under step 9. Explain the tradeoff,
get the required cold read, push the records, use `queue block safe-session-replacement --claim <id> --question <file>`
and close under step 12. In a drain, continue with other eligible plans. Never ask in conversation, even to offer
optional work. Put things to know and possible follow-ups in the report. A review or log entry cannot authorize a
change. If scope shrinks, remove the excluded work and its gates.

Before substantial departures or another round of repeated repairs, use a fresh reviewer at your model and effort. Name
a private findings file and supply the request, decisions, outline, diff, proposed change, reason and rejected simpler
alternative. Reuse an existing independent review when it answers this question. Reassess necessity before implementing,
decide close calls within scope after review and apply the blocking rules above. Give the reviewer this charter.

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

## Execution and review

No-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If already active and the
conflict is unresolved, use the block procedure. Never delegate implementation to a weaker model or lower effort.
Consider same-model, same-effort agents for independent work when useful, with separate workspaces for conflicting
writers. Keep assignments within the outline. Have agents return unapproved mechanisms unimplemented with evidence,
checks and gaps. You own integration and PRs. The resume check, specification reviews and cold reads in
`plans/AGENTS.md`, “Sub-agents this file requires”, remain mandatory and exempt from delegation limits. Use native
agents where available and `scode-harness-shellout` for unavailable model types.

Immediately after resume and before delegation start a fresh resource watchdog for this run. Resolve the
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-safe-session-replacement-watchdog.json` in
the executing checkout's parent directory, outside records. Log the handles, delivery method, watched paths and status
location and keep them in handoffs. Reconcile an earlier fresh heartbeat by stopping the recorded monitors through their
handles or the verified sampler pid before starting yours. Ignore other sessions' callbacks.

Prove delivery each session on throwaway status files in scratch using the same mechanism and `--interval 5`. Check for
ALERT with `--synthetic-alert`, exit on killing your test sampler by its status pid, and STALE within two intervals of a
missed sample with observer first and `--stall-after 2`. Stop the trials. For the run use 60 seconds. Start
`watchdog observe --status <file>` before `watchdog sample --status <file>`, passing the sampler a separate `--path` for
checkout root, home, system temp, status directory and scratch. Restart with any additional build directories or
worktrees on other filesystems. Use default alerts for disk below 5 GiB (a quarter on disks smaller than 20 GiB) or
below both 10% and 20 GiB, and memory including cgroups below both 10% and 4 GiB. Expect one alert, another for each
further quarter lost and one on recovery.

In Claude Code use paired 30-minute Monitors. Treat output as notifications, rearm both on expiry or restart, observer
first, and check. An exit is a failure. In interactive Codex use separate `skillette-codex-wake-on-exit` runs with
`--exit-on-event` on the observer. Callbacks arrive at turn ends. Acknowledge observer exit 10 and rearm. On STALE also
stop your sampler by its wake-on-exit handle, inspect its output for missed alerts and restart. Check after arming.
Without working delivery, including noninteractive Codex, log the limitation and use a background sampler with explicit
checks. Never poll on a timer or rely on exit to relay intermediate events.

Run `watchdog check --status <file>` before launches and at natural boundaries including handoffs and after rearming. On
ALERT, WORSE or shortage pause launches, reclaim owned finished workspaces and caches, wait for or halt the responsible
owned work, and resume only on a passing check. Recheck RECOVERED and FRESH. On STALE, ERROR, monitor exit, missing Deno
or failed check pause launches until restored and checked. Stop a hung sampler before replacing it. Log unresolved
shortages or repeated startup or source failures as blockers, defer further retries to the next boundary and use the
executor's inability-to-continue procedure as applicable. Stop your own monitors by their recorded handles on close.

Use `jjstack` for one linear stack on `main@origin`, resuming only this plan’s own open work under step 6. Give each
outcome one commit and one draft PR. Use `plan/safe-session-replacement/<nn>-<short-name>` with the two-digit number
below and base each PR on the preceding bookmark. Restructure corrections in the affected commit, including on resume.
Follow root AGENTS.md for commits, changelog fragments, documentation and validation, and step 8 for the release note.
In each outcome’s own PR remove the finding and its index line, move the outcome to the end of the archive with final
Execution, change ID and bookmark, then amend it with the PR URL. Follow the queue lifecycle. Never edit the plans
directory, mark ready or merge. Before each push verify the claim and push records under step 9.

Require Opus 5.5 at high effort for each PR’s independent review. Start the reviewer with no prior context. Give the
reviewer the checkout root, commit range or bookmark, goal and criteria, a private findings file and this charter.
Review correctness, bugs, missed cases, broken invariants, compliance with acceptance criteria, design fit,
simplifications and idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write
only findings and touch no version-control state. Address findings before moving to the next PR. The goal is met when
all drafts are open, every PR has passed review and validation, and the stack delivers all outcomes and satisfies the
latest Decisions. Include the outcome-to-PR mapping in the report. Delivery and close follow under steps 11 and 12.

## Spec compliance

Run `scripts/spec-for` for actual paths and affected parts and read all required material. Run the independent review in
`.agents/spec-compliance-review.md` before each PR’s first push carrying a spec edit and on the whole stack before
delivery under steps 8 and 11. Fix findings and repeat as required. Never deliver on incomplete coverage. Block on any
unlisted change needing approval, quoting the current and proposed rule.

### Must honor

Numbers refer to the PRs above. Apply each requirement to its listed steps, including amendments made earlier in this
stack.

- All · R-KJ5VF — Controls for the same target and operation share state and behavior, including any pending
  confirmation.
- All · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful. Preserve the narrow local
  log-only exception.
- All · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never waives specific
  remote-host safeguards.
- All · R-S6GA7 — Accepted mutations remain server-owned through client loss. Unsent prompts are distinct from accepted
  work.
- All · R-9XTR3 — In a sandbox create the replacement before source removal and never destroy the sandbox on Replace.
- All · R-MSM0D — A failed or ambiguous Replace preserves the sandbox and names what is known.
- All · R-ZKWC6 — Container Restart and Replace stay in place and any failed Replace preserves the container.
- All · R-NNPK9 — Restart and Replace stay in the source sandbox.
- All · R-6P0SX — Keep the full displayed target through waiting cards and confirmations.
- All · R-KNJ10 — A re-added host has a different UUID. Retarget and adoption keep the entry.
- All · R-CD77R — Bind session-specific state to its own entry and session.
- 01, 02, 03 · R-97TAW — Retain router ownership for authenticated mutations before parsing.
- 01, 02, 03 · R-448M9 — Use existing router ownership without a second whole-handler task.
- 01, 02, 03 · R-VZZNA — Check the relay path of any changed shared handler.
- 01, 02, 03 · R-3FF5Q — Publish pushed-state changes through the existing shared invalidation boundary.
- 01, 02, 03 · R-JC44E — Bound ordinary host waits, preserving existing accepted operations.
- 01, 02, 03 · R-YFS7C — Only the helm decides client-steering HTTP signals.
- 01, 02, 03 · R-WFG7C — Never let a failed source Delete retire a successful replacement's identity.
- All · R-MSEN9 — Only the shown consequence and target are authorized, including skipped confirmation.
- 01, 04 · R-9BG71 — Check the displayed liveness precondition at action time and retain Restart's working-agent guard.
- All · R-SBZ3E — Refusal does not tear down or auto-prompt. A replacement already created remains and both sessions are
  reported.
- All · R-2SRFP — Keep displayed destructive and launch preconditions current.
- All · R-CR7XB — Skip only the listed prompts. Keep every shown-state guard when skipping.
- All · R-PTEYX — Admit only marked rows displayed at acceptance.
- All · R-YRP81 — Keep one request per host in flight per batch and independent progress on other hosts.
- All · R-7VQSH — Keep accepted rows pending through completion. Filtering or listing failure alone never cancels them
  or adds targets.
- All · R-87FAP — Show the ordinary refusal on its row and allow sibling operations to proceed.
- 01, 04 · R-3V5KZ — Offer Restart/Replace only for the existing eligible ended or missing-terminal set.
- 01, 04 · R-CH7N8 — Never start over a resumable session. Keep ordinary Restart and Replace eligibility.
- All · R-4B1FS — Restart/Replace keeps unasked Restart consent and each displayed source's Delete guard.
- All · R-HEN3Y — Leave out a potentially destructive bulk Replace with a reason unless questions are skipped.
- 01, 04 · R-QJK5S — Preserve exclusions and explanations for busy environments and the distinct silent exclusions.
- 01, 04 · R-T6SEX — Keep the unavailable reason and refuse changed offers and rows blocked by a host change.
- 01, 04 · R-E517W — Keep per-row progress, refusals, YOLO questions and focus behavior.
- All · R-7P4ZT — Use the host and session pair. Identical bare IDs on different entries are independent.
- 01, 04 · R-2K9Y4 — Resolve a full reference on the specified entry alone.
- 01 · R-BW23J — Preserve restart compatibility refusals when considering a cached offer.
- 01, 02, 03 · R-JS9B1 — Peers on the same protocol must interoperate. Gate incompatible wire changes by version.
- 01, 02, 03 · R-HECB1 — After a protocol bump, require an update for older supervisors.
- 01, 02, 03 · R-7H7DZ — Explain any incompatibility at connection clearly.
- 01, 02, 03 · R-5V0X2 — Do not decode or shim other supervisor protocol versions, including in tests.
- 01, 02, 03 · R-8F135 — Keep helm and supervisor data exchange in the proto seam.
- All · R-85V5V — Refuse operations on disconnected hosts and queue nothing there.
- 01, 04 · R-SCV1R — Only connected live detail may support a mutation.
- All · R-9J13N — Keep the entry-bound session reference across waits.
- 01 · R-0CJ9V — Live detail uses the owner's list. Preserve that unless explicitly changing the contract.
- All · R-QT4W7 — Read Replace's source live and keep one claim and client through create and delete.
- All · R-WBB7X — Report a failed delete after Replace's create with both IDs and the correct certainty.
- 01, 04 · R-YAEY1 — Partial or failed reads cannot establish deletion.
- 01, 04 · R-CTQCG — A missing selected row on a capped host may be outside the list.
- 01, 02, 04 · R-9H18Q — Preserve Replace and marked-bar confirmation rules.
- 01 · R-F9K19 — Evaluate the actual current restart offer, including a direct run known unable to resume.
- 01 · R-NNE7T — Keep the capture claim separate from lifecycle serialization.
- 01 · R-RJK57 — Pending reports before publication still get ordinary admission afterwards.
- 01 · R-3XDE5 — Restart requires a resumable target under the existing exceptions.
- 01 · R-Q6EV7 — A long-term loss of conversation tracking is outside the brief overlap.
- 01, 02, 03 · R-CZJE4 — Keep ordinary failures local to the affected host or session.
- 01, 02, 03 · R-N7GHQ — Do not stall terminals, status, listing, host removal or other hosts behind slow work.
- 01, 02, 03 · R-EMX7P — Management requests on one host may queue behind each other.
- 01, 02, 03 · R-R9RPJ — Keep attachment and terminal I/O off long management waits.
- 01, 02, 03 · R-1QVQG — Do not serialize list or status behind the lifecycle operation.
- 01 · R-FGV3A — Listings read only. The exit hint may precede a later report changing the offer.
- 01 · R-MQYER — Hint actual listed changes, including offer, status and lifecycle updates.
- 01 · R-FEZ5T — Use the existing private report admission and ancestry checks.
- 01 · R-NMAB1 — Drain existing slots in order, selection before enrichment, without creating a new queue.
- 01 · R-D1NGW — Allow for report pickup lag and missed watcher events.
- 01 · R-YNEAA — Use the normal offer gate, including ownership proof requirements.
- 01 · R-ZFRHN — Keep grandfathered Codex v1 tokens, never infer a usable target from a bare ID.
- 01 · R-X4A5H — Preserve per-kind resume decisions and direct-agent protocol capture.
- 01 · R-CB872 — An admitted callback can change the live Restart offer. Keep required evidence checks.
- 01, 04 · R-4ANQM — Status decides whether Restart asks before stopping a working agent.
- 01 · R-K32D7 — Commit conversation under the generation and capture claims. Wait for outstanding capture at Restart,
  suppress stale identity during replay and preserve the no-continuation exception.
- All · R-G9KB0 — Use the shown target, consent and preconditions, or ignore the gesture, subject to named exceptions.
- 01 · R-5NHH8 — Sub-second early input may act as delivered except where a specific guard applies. Preserve specific
  protections.
- All · R-YT23K — Enforce named guards even against early input.
- All · R-XRNS6 — Destructive consent and launches retiring a session act only on the shown action and consent.
- All · R-5EYGS — Keep marked lifecycle actions available together for their eligible targets.
- All · R-FYHV7 — Failures or partial lifecycle results stay with the source across selection changes.
- All · R-NJQ00 — A pending lifecycle request leaves unrelated sessions usable.
- All · R-5ET5A — Create before deleting the source. Report both sessions on removal failure and never roll back the
  replacement.
- All · R-F8C4B — Use the existing owners of focus, layers, questions, work, controls, time and host text.
- All · R-T2TN6 — Verify GUI behavior without manual interaction.
- All · R-T7BJX — For in-process tests flush outside updates and render before querying.
- 01, 02, 03 · R-BHMV9 — Treat new relied-on supervisor behavior and fields as incompatible even if an older decoder
  would ignore them.
- 01, 02, 03 · R-62WE3 — Once shipped, a protocol version takes only harmless additive changes.
- 01, 02, 03 · R-GHG95 — An additive field must have a harmless decode default and be safe to ignore.
- 01, 02, 03 · R-AF6SM — Refuse incompatible supervisor protocols at handshake before transfer. Build skew alone is
  allowed.
- All · R-C8037 — Scope sessions to host entry plus bare ID and keep public references qualified.
- All · R-E8PAW — Project replies using the captured registry entry even if removal won meanwhile.
- All · R-CYFE7 — Freeze a confirmation's targets, consequences and conditions with its displayed value, preserving
  existing exceptions.
- All · R-2GRVD — A plain Replace may accept a concurrent rename while retaining host incarnation, saved launch and
  Delete guard.
- All · R-2ZREY — Preserve each route's refusal when a target changes beyond consent.
- 01, 02, 03 · R-DRQ71 — Keep checks specific to the affected operations. Avoid a generic server precondition protocol.
- All · R-DT3YT — Bind the action to the shown target, skip preference and command-determining state from its initiating
  control.
- All · R-2TZ5M — Live state may refuse the shown action, never substitute a different one.
- 01, 02 · R-Y06B7 — Supervisor authority over sessions and their hosts survives a client or helm restart.
- 01, 02 · R-D81RN — Treat the helm's session projection as a cache. The supervisor owns live state.
- 01 · R-1QASV — Keep the UI and agent routes on the same helm action functions with their own authority.
- 01, 02, 03 · R-JEEEJ — Ordinary lifecycle actions keep the 20 s reply bound while work continues.
- 01 · R-H4XZZ — Use only accepted explicit reports, including a direct agent's protocol report.
- 01 · R-BPTZ2 — The accepted brief overlap does not excuse permanent rollback, skipped checks or omitted consent.
- All · R-CWTPV — Run accepted teardown and relaunch work on server-owned tasks.
- 01, 02, 03 · R-A2BX8 — New supervisors must continue to accept everything handed to running sessions.
- All · R-FG7RX — Refuse self-replacement replay before bookkeeping.
- All · R-APG16 — Carry the source deletion notice through replacement.
- 01, 04 · R-2K7GT — Deny pending and incoming cards during teardown.
- 01, 04 · R-4TE2D — Honor the asking session's mutation fence, including Replace.
- 01, 03, 04 · R-12H9H — Use raw supervisor status for lifecycle guards, independent of the blocked display.
- 01, 04 · R-3N5WK — Never treat the blocked mark as status evidence.
- 01, 03, 04 · R-PR742 — Unknown may display the prior status while the rest of the row changes. Never infer
  authorization from that display.
- 01 · R-TS3VJ — Only an actually shown frame admits the action. Refuse a premature press.
- 01 · R-M29V6 — Guarded Replace keeps original incarnation and Delete guard.
- 01 · R-WCVME — Refuse a guarded replacement on a changed source or launch.
- 01 · R-8J5JV — Refuse an unavailable Restart before stopping, preserving named-launch exceptions.
- 02, 03 · R-CGF1W — Session Delete in a sandbox always confirms both possible scopes.
- 02, 03 · R-KDK57 — The environment Delete warning still covers processes and tabs.
- 02, 03 · R-313KE — Keep the container last-session seal and mandatory confirmation.
- 02, 03 · R-AAJ6Z — Derive the agent Delete guard from the same listing row as the card. Keep it unchanged through
  dispatch.
- 02, 03 · R-WEFWM — An agent Delete must remain within the state disclosed by the card.
- 02, 03 · R-YJHT6 — Without permission to stop, refuse agent Delete of a running program or tab.
- 02, 03 · R-XSZ2K — Agent Delete shares UI teardown and preserves notices.
- 02, 03 · R-G6MD5 — An agent deleting a neighboring session never deletes the environment.
- 02, 03 · R-2Y9AW — Session-only deletion inside the environment never seals.
- 02, 03 · R-3GFG3 — Agent Delete refuses a held target fence promptly. GUI Delete and Replace retain their wait.
- 02, 03 · R-4TE2D — Keep the existing mutation fence ahead of credential checking and destructive work.
- 02, 03 · R-1QASV — Maintain the common agent and REST operation and shared refusal vocabulary.
- 02, 03 · R-KC3RE — Keep agent approval and launch-only YOLO checks around the shared operation.
- 02, 03 · R-T55JR — Identify what the destructive action would stop.
- 02, 03 · R-7KJS4 — A question already naming open tabs may cover another tab opened before the click.
- 02, 03 · R-A4QZ1 — Keep the limited allowance to reap leftover jobs after main-program exit.
- 02, 03 · R-KZ5JW — Both forms of environment Delete always ask, including in bulk.
- 02, 03 · R-BTHWQ — Keep the existing single bulk question and environment exception.
- 02, 03 · R-MVW5B — Keep status, name, full host and consequences for every listed target.
- 02, 03 · R-FMMJV — Preserve the separate environment consequences and one whole-resource action per resource.
- 02, 03 · R-X4PSX — Keep an independent no-tabs precondition for every applicable bulk Stop row.
- 02, 03 · R-G7ACS — Use only listed identities and drawn consequences. A changed question requires a new answer.
- 02, 03 · R-RY01J — Bulk Stop and Delete target the displayed marked rows at acceptance.
- 02, 03 · R-ZAA63 — Keep guarded ordinary requests out of the separately warned environment Delete routes.
- 02, 03 · R-7GYHB — Whole-environment warnings cover even unlisted sessions.
- 02, 03 · R-2RM4X — Agent Delete cards and the guards they authorize describe the same target snapshot.
- 02, 03 · R-2K7GT — Deny pending agent requests before Delete and through replacement teardown.
- 02, 03 · R-43TD4 — Replace with uses the ordinary replace endpoint.
- 02, 03 · R-D3VHJ — Keep teardown and successful cleanup shared with the ordinary delete path.
- 02 · R-WBJ5C — A tab's launch record outlives its host until the end is confirmed.
- 02 · R-06A3M — Unsettled tab records can mean a tab is still present.
- 02, 03 · R-NX4XQ — Only brief bounded local work may hold shared terminal locks.
- 02, 03 · R-T7TZV — Never hold terminal traffic across cleanup grace periods or other long work.
- 02, 03 · R-F7JYD — A long wait on a healthy host cannot block another session's input or output.
- 02, 03 · R-K3WPG — Delete ends the session's running agent and tabs and removes stored state after successful cleanup.
- 02, 03, 04 · R-PAD9D — A single Delete showing open tabs asks even with Skip on. Bulk still follows the switch.
- 02, 03 · R-W1MDY — Give live processes their grace before ending hosts. Keep the session until process cleanup is
  confirmed.
- 02, 03 · R-GDF5Z — Hold the expected-detach notice during a committed Delete. Restore the refusal on failure.
- 02, 03 · R-1N89H — Retain a visible retry after partial deletion without rollback.
- 02, 03 · R-QV14R — Permitted partial teardown never excuses an omitted preflight or attachment removal during Stop.
- 02, 03 · R-5ZTSZ — Keep the cleanup failure visible.
- 02, 03 · R-FECXS — Include open tabs in the guard and their pinned children in cleanup. Unreadable is uncertain.
- 02, 03 · R-PEZB3 — Count every verified launch in the guard, pin its child and keep the checked connection through
  shutdown.
- 02, 03 · R-5HNEH — A guarded environment Delete must finish preflight before its count and seal transaction.
- 02, 03 · R-DMF0C — Keep the environment Delete's agent fence, admission, directory and lifecycle lock order.
- 02, 03 · R-FZD2N — Replace with retains Replace's creation and partial-failure contract.
- 02, 03 · R-2PHC8 — Replace with carries the displayed source warning and precondition to deletion, including if the
  source changes after creation.
- 02, 03 · R-M29V6 — Guarded Replace retains the original incarnation and Delete guard.
- 02, 03 · R-3VXG8 — Skipped header and recovery questions still carry the screen's consent and guards.
- 02, 03 · R-PWN9D — Header Delete keeps its ordinary confirmation even when ended unless skipping applies.
- 02, 03 · R-X3S14 — The Delete shortcut retains header behavior, including the Mac shell-tab exception.
- 02, 03 · R-94YRK — Keep Stop's existing tab warning and skip semantics.
- 02 · R-A24HN — Delete removes attachments and a late failure is visible without rollback.
- 02, 04 · R-BN9KY — Treat remote data and agent text as untrusted and preserve existing redaction.
- 02, 03 · R-5MTN3 — Keep a single shared definition for GUI and helm message shapes.
- 02, 03, 04 · R-TS3VJ — Use the existing presentation signal. A newly drawn frame alone cannot establish that a user
  saw an action.
- 02, 03, 04 · R-DAVT7 — A bulk reword updates the displayed words and frozen value together and keeps focus.
- 02, 03, 04 · R-45WFZ — After a bulk reword refuse non-Cancel answers until the changed question is on screen.
- 02 · R-VVQ91 — Keep the main run distinct from optional shell tabs and preserve supervisor-owned metadata.
- 02, 03 · R-PQZDH — An agent Delete without stop consent refuses live main programs or tabs. Leftover jobs remain
  distinct.
- 02, 03 · R-CY42M — Keep agent Delete's explicit target and both self-delete refusals.
- 02, 03 · R-3NK5P — Keep Delete notices separate from the stdout success line.
- 02, 03 · R-ZZXEG — Keep taught verbs, options and parsed output compatible with running and resumed agents.
- 02, 03 · R-397JH — Replace with retains the source warning and directory guards across permission choices.
- 02 · R-B2QVC — Keep independent tab and agent Stop guards and account for omission defaults.
- 02, 03 · R-EEMBV — Refuse a wrong session tag before any destructive step.
- 02, 03 · R-JTD92 — Guarded cleanup refuses uncertain liveness. Never signal an unknown process.
- 02, 03 · R-NE49M — Keep Delete and last-session sealing one ordered supervisor operation.
- 02, 03 · R-HGZ4T — Retain the full-authority environment Delete route.
- 02, 03 · R-YKQTS — Serialize per-session bulk Delete on a connected sandbox.
- 02, 03 · R-V1F7P — Keep refusals per row. Never silently escalate to deleting an environment.
- 02, 03 · R-V46F9 — Keep connected bulk environment deletion session by session.
- 02, 03 · R-25VX6 — Preserve distinct whole-environment authorization.
- 02, 03 · R-6EA17 — Respect the 20-second reply limit even while cleanup continues.
- 02, 03 · R-9EWET — Agent Delete cannot authorize environment destruction.
- 02, 03 · R-GYT7W — Remove reservations only with the deleted row.
- 02, 03 · R-068V0 — Save late cleanup notices, and agent Delete notices even on timely replies.
- 02, 03 · R-05VEM — Leave tunnels open on failed deletion.
- 02, 03, 04 · R-WCVME — A changed source launch invalidates a pending guarded Replace answer.
- 02, 03, 04 · R-CA47T — Keep interrupted-card replacement on the shared path.
- 02 · R-2ABHP — Keep the separate agent-approved Stop semantics and refusal for an unconfirmed launch without a
  terminal.
- 02, 03, 04 · R-5NHH8 — Preserve ordinary early input exceptions outside the named guards.
- 02 · R-12H9H — Use raw supervisor status for lifecycle guards.
- 02 · R-5939G — Keep Stop's agent and tab guards independent across the row, header and bulk paths.
- 02, 03 · R-DCQ1C — Successful Delete ends all the session's terminal and agent hosts.
- 03, 04 · R-48XTJ — Keep any harness or provider decisions in exhaustive dispatch at the designated owners.
- 03 · R-Y06B7 — The supervisor owns the session, terminals and direct-agent host. Client and helm loss leave the
  session intact.
- 03 · R-VVQ91 — Session metadata including captured conversation identity lives durably with its supervisor.
- 03 · R-CCZG5 — Stop and suspend never suspends after an incomplete or refused Stop.
- 03 · R-D683N — Only a successful Stop precedes container suspension.
- 03 · R-MBTTZ — Do not label a lost or malformed mutation result as a retry-safe refusal.
- 03 · R-K8PV2 — Keep the separate unended direct Error treatment for remote uninstall.
- 03 · R-B2QVC — Keep existing defaults for omitted HTTP Stop guards. Desktop sends explicit guards.
- 03 · R-158VX — Keep protocol failure visible as Error even after process exit.
- 03 · R-D81RN — The helm owns host registration and cached views. The supervisor is authoritative for live runs.
- 03 · R-BN9KY — Treat remote content as untrusted and preserve redaction. No unintended local action or access to
  credentials.
- 03 · R-2ABHP — Every Stop still refuses an unconfirmed launch with no main terminal.
- 03 · R-EY962 — Treat a new Stop guard as a compatibility requirement. Never silently run it unguarded.
- 03 · R-E1ZBH — Keep Stop's lifecycle claim through cleanup, including tabs.
- 03 · R-D2PVJ — An aborted relaunch restores kind and address together. Do not conflate the row's generation with the
  host actually running.
- 03 · R-N0Z5E — Use runtime status. A failed direct run stays Error even after exit, an unfinished clear stays Idle,
  and an unadopted run is Unknown.
- 03 · R-KMFRF — Validate Info, host role, session, permissible generation and a real checkpoint. A definitive rollback
  can retain an older host.
- 03 · R-BQ832 — Preserve matched restart target and carried transcript, refusal on uncertainty, settlement of all
  unheld launches before replacement, rollback behavior and surviving tabs.
- 03 · R-BYFGV — Stop keeps the host and transcript. Delete verifies all generations and reopens a runtime it closed if
  teardown fails.
- 03 · R-NDD3T — A direct protocol Error may coexist with a live process. Do not infer exit or the user's authorization
  to end a replacement.
- 03 · R-E37RX — Use the direct runtime's status, independent of terminal screen sampling.
- 03 · R-BDDCN — Apply launch error, failed protocol, Stop and exit precedence to the published run. Clearing stays
  Idle.
- 03 · R-3N5WK — Use actual supervisor status for lifecycle checks, independent of the blocked mark.
- 03 · R-B6ZV0 — Stop the whole tree before closing tabs within the same lifecycle claim.
- 03 · R-9V7NV — Show external session changes automatically.
- 03 · R-FGZ0Q — Stop keeps attachments.
- 03 · R-Q543M — Read the stored resolved launch for later operations and preserve its meaning.
- 03 · R-K9R36 — Agent Restart resumes and forwards explicit stop consent unchanged. The supervisor rechecks.
- 03 · R-57JZH — Agent lifecycle verbs keep explicit targets.
- 03 · R-MQNF3 — Preserve the escaped one-line lifecycle confirmation on success.
- 03 · R-EJ80N — Retain the timed-out scope probe refusal interval.
- 03 · R-EXVER — Stop leaves the host itself running.
- 03 · R-8570K — Restart replaces only the main host and preserves tabs.
- 03 · R-MQYER — Keep actual listing changes observable via existing hints.
- 03 · R-5Y41Z — Keep Stop and suspend on the shared Stop path and warn about billing.
- 03 · R-G5ZC9 — Never suspend an environment after an incomplete Stop.
- 03 · R-R9KTJ — Keep dead-tab cleanup and report unresolved cleanup.
- 03 · R-MG4R6 — Keep direct-agent wire facts vendor-neutral and the restart separator unchanged.
- 03 · R-CH7N8 — Use the ordinary Restart offer for resumable rows. Never substitute Replace for a changed offer.
- 03 · R-T6SEX — Skip changed rows and retain the wait for host changes.
- 03 · R-QJK5S — Keep existing skip behavior and the per-row environment busy reason.
- 03 · R-E517W — Use ordinary row progress, refusal, YOLO and focus behavior.
- 03 · R-F9K19 — Use current launch-specific resumability, including direct-agent capability.
- 03 · R-8J5JV — Keep the ordinary current-offer requirement and named-start exceptions.
- 03 · R-VE4WN — Validate Restart with and its source offer before destructive work.
- 03 · R-R6TZG — Expose consent, status and warning words to assistive technology.
- 04 · R-6XCCZ — Keep collection pushes before command replies. Replies do not establish presentation.
- 04 · R-JEEEJ — Keep the 20-second helm reply bound and allow dispatched work to finish.
- 04 · R-WFG7C — A Delete refusal cannot retire a replacement as unaccepted.
- 04 · R-M29V6 — Preserve the Delete guard and host incarnation through the guarded YOLO path.
- 04 · R-ENS24 — Never route Replace with to a changed destination or stale incarnation.
- 04 · R-VG5KV — Keep the literal source directory.
- 04 · R-F9K19 — Keep the current offer predicate including incompatible old Grok and direct continuation capability.
- 04 · R-1QASV — Preserve shared lifecycle refusals across UI and relay.
- 04 · R-DRQ71 — Use operation-specific guards. Do not introduce generic preconditions.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 02 · R-9BG71 in `CONTRACT/destructive-consent.md`

Current wording at planning

> Destructive requests carry the shown state as a precondition; the supervisor refuses when the session has more alive
> than that (cases, the Restart exception and tab Close's exemption in detail).

Wording approved by the maintainer for this case

> A Delete or Replace that showed no open terminal tabs must refuse before teardown if any tab is open or the supervisor
> cannot verify that none are open, even if the agent was shown as running. This includes Replace with and applies to
> individual and bulk actions and when confirmations are skipped. A warning that explicitly covers all tabs still covers
> them.

#### PR 03 · R-9BG71 in `CONTRACT/destructive-consent.md`

Current wording at planning

> Destructive requests carry the shown state as a precondition; the supervisor refuses when the session has more alive
> than that (cases, the Restart exception and tab Close's exemption in detail).

Wording approved by the maintainer for this case

> A directly integrated agent showing Error can still be running. Stop, session Delete and Replace (including Replace
> with) may stop that displayed run only, including in a batch or when confirmation is skipped. If the run has changed
> or cannot be identified, refuse before teardown.

#### PR 03 · R-JGQCF in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

Current wording at planning

> Stop's tab and agent guards are checked before recording intent or signalling: no open tabs by a successful listing,
> authoritative evidence the agent ended; uncertainty refuses.

Planned wording for this case

> Before recording intent or signalling, Stop checks each requested guard. Require a successful listing with no open
> tabs for the tab guard, authoritative evidence of exit for the ended-agent guard, and the same failed run for a
> direct-agent Error. Uncertainty refuses.

#### PR 03 · R-5939G in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`

Current wording at planning

> a directly integrated agent's Error does not show an ended agent, so Stop gives up R-9BG71's restarted-agent refusal
> for it (accepted gap in detail).

Planned wording for this case

> a directly integrated agent's Error can still mean a live process. Stop and skipped Delete or Replace may stop that
> displayed run only. If it has been replaced or cannot be identified, refuse before teardown and require a fresh
> action.

### Concern checks

- 01 · R-3BX7G — Depends on the implementation. Resolve before choosing a representation. The supervisor must carry or
  enforce the relevant evidence. Check the protocol, grid, direct_agent and launch contracts, agent-relay,
  agent-credentials and durability-and-upgrades. Update affected fixtures and version incompatible changes.
- All · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- All · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains transient.
- 01, 02, 04 · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- All · No change to taught CLI commands or terminal input and output. Existing command and terminal contracts still
  apply.
- All · No new outbound service, credential flow, trust decision or destructive action. This covers existing actions and
  their preconditions under the consent and interaction rules.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 02, 03 · R-3BX7G — Yes. The supervisor must carry or enforce the relevant evidence. Check the protocol, grid,
  direct_agent and launch contracts, agent-relay, agent-credentials and durability-and-upgrades. Update affected
  fixtures and version incompatible changes.
- 03 · R-QMPWJ — Depends on the implementation. Resolve before choosing a representation. Check older live sessions
  against running-sessions, the terminal and agent host contracts, supervisor direct_agent and durability-and-upgrades.
  Missing evidence cannot authorize an action.
- 04 · R-3BX7G — No. The plan adds no supervisor wire requirement.

## Release note

No release note needed.

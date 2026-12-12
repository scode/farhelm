# Find and stop the right agent processes

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/agent-run-cleanup` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Account for previous launches before cleanup and recheck consent before restarting.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

## Stack in execution order

### PR 01 — Check the agent folder before reconnecting

`trailing-direct-agent-reload-skips-agents-dir-check.md` · Implementation and regression coverage

When the supervisor reconnects to a direct agent or retries cleanup, it can trust a socket in an unsafe directory.
Confirmed. Reload and the launch record reader build paths directly. Only the later orphan check validates the
directory. The client checks no peer user ID. R-9Q4QD requires refusal. R-4RH4T concerns races during checks.

Check before connecting. Leave only the affected sessions unavailable until the folder is safe.

**Acceptance criteria**

Use the existing directory check before contact. Reject symlinks, foreign owners and modes other than 0700. Keep
affected sessions unavailable and cleanup pending without blocking other sessions.

**Approach**

Apply the existing private directory check to both lookup paths before contacting a host.

Only the state-directory owner contacts a host. Unsafe or unreadable evidence differs from confirmed absence. Do not
expand startup cleanup.

Start with `crates/farhelm-supervisor/src/service/core.rs`,
`crates/farhelm-supervisor/src/service/core/host_restart.rs`, `crates/farhelm-supervisor/src/hosts/CONTRACT.md`.

### PR 02 — Find an agent after an interrupted launch

`trailing-direct-agent-reload-skips-launch-records.md` · Implementation and regression coverage

After an interrupted create or ambiguous Restart, the supervisor can return without the transcript or pending questions.
Retrying the create with its key can report success. Confirmed. Reload in core.rs requires a saved socket. The retry
checks the launch record but never reconnects. R-HQJ57 describes this omission. R-XJFA6 covers narrowly timed crashes,
leaving persistent non-crash failures unresolved.

Use the saved launch information to find the matching agent, without sending the same prompt twice.

**Acceptance criteria**

Align R-1PMHJ, R-HQJ57 and R-T7E3N with R-RRTQ6 and R-JBGB5. Recover and confirm matching recorded launches without
repeating input or adopting stale runs.

**Approach**

Reuse launch record reconciliation for reload and keyed retries when the ordinary socket is missing. Honor identity and
directory checks. Use the checked directory before opening a recorded socket. Resolve only recorded launches for the
session.

Only the state-directory owner contacts a host. Unsafe or unreadable evidence differs from confirmed absence. Do not
expand startup cleanup.

Distinguish a missing address awaiting confirmation from a confirmed host that has gone away. Verify the matching launch
tag before adoption.

Start with `crates/farhelm-supervisor/src/service/core.rs`, `crates/farhelm-supervisor/src/store.rs`,
`CONTRACT/direct-agents.md`, `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`,
`crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, `crates/farhelm-supervisor/src/hosts/CONTRACT.md`,
`crates/farhelm-supervisor/src/service/status.rs`.

Reuse the work from PR 01.

### PR 03 — Check earlier runs before deleting a session

`trailing-direct-agent-delete-skips-recorded-hosts.md` · Implementation and regression coverage

When the displayed run ends, Delete can also kill a leftover direct agent. A bad record can cause refusal only after
tabs and processes are gone. Confirmed. The guard checks the current run and refuses an unconfirmed launch with no
runtime, but session_hosts.rs skips direct records. Teardown checks them after cleanup. R-QV14R allows partial cleanup,
while R-9BG71 and R-PEZB3 still require consent.

Check all known runs first. Refuse before cleanup if a run is uncertain or would be stopped without consent.

**Acceptance criteria**

Check every recorded run before teardown. Refuse unsafe records and guarded requests with live or uncertain agents. Keep
verified connections through cleanup without displacing the active runtime.

**Approach**

Add direct runs to Delete's existing preflight, keeping the active connection. Reuse the checked lookup and the existing
retained connections, including the live runtime. A failed preflight leaves tabs untouched.

Complete preflight before any environment seal. Preserve independent time budgets and reopen the runtime on failed
teardown. Keep terminal-only signaling separate.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- For the affected Stop path in supervisor service/handlers.rs add sessions-lifecycle and process-cleanup to the service
  manifest when changing that admission or root selection.
- Add destructive-consent to the supervisor direct_agent manifest when changing direct run admission and refusal.
- Add direct-agents to the supervisor service/sweep manifest for recorded direct-run preflight and cleanup.

Start with `crates/farhelm-supervisor/src/service/core.rs`, `CONTRACT/destructive-consent.md`,
`crates/farhelm-supervisor/src/service/session_hosts.rs`, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`,
`CONTRACT/sessions-delete.md`, `crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
`crates/farhelm-supervisor/src/service/teardown.rs`.

Reuse the work from PR 01.

### PR 04 — Stop programs the agent started

`trailing-direct-agent-missing-child-sweep-root.md` · Implementation and regression coverage

On macOS or Linux without a usable systemd user manager, an agent or wrapper with no readable session marker can survive
Stop, Restart or Delete. Confirmed. The direct runtime ignores the child process ID. All three operations omit it from
cleanup. A marked ancestor can still lead to an unmarked child. R-VWAAM excludes detached survivors only.

Follow the programs back to the agent that started them and verify they still belong to it before stopping them.

**Acceptance criteria**

Pin and recheck the child’s process ID and start time per R-KQHJK. Include recorded hosts and test unmarked foreground
trees.

**Approach**

Supply verified child identity to the existing process sweep with its existing checks on reuse. Use the existing process
identity and start-time checks. Read agent host information through its own event path so replies keep moving.

Check the child before and after observing process identity. Use retained probes for recorded hosts and the live runtime
for its held host.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- For the affected Stop path in supervisor service/handlers.rs add sessions-lifecycle and process-cleanup to the service
  manifest when changing that admission or root selection.
- Add destructive-consent to the supervisor direct_agent manifest when changing direct run admission and refusal.
- Add direct-agents to the supervisor service/sweep manifest for recorded direct-run preflight and cleanup.

Start with `crates/farhelm-supervisor/src/service/core/direct_agents.rs`, `crates/farhelm-supervisor/src/launch.rs`,
`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, `crates/farhelm-supervisor/src/service/handlers.rs`,
`crates/agent-host/CONTRACT.md`, `crates/farhelm-supervisor/src/service/teardown.rs`, `CONTRACT/process-cleanup.md`,
`CONTRACT/sessions-delete.md`, `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`.

Reuse the work from PR 03.

### PR 05 — Finish the previous launch before restarting

`trailing-direct-agent-restart-skips-current-gen-settle.md` · Implementation and regression coverage

After an unconfirmed launch leaves no connected runtime, Restart can leave the prior host or its pending start alive
alongside the replacement. Confirmed. direct_agents.rs deliberately sets the current record aside to preserve the
transcript. Cleanup after launch runs only with an old handle. R-RZ3CE and R-BQ832 require checking every unheld record.

Wait for the previous start to finish or stop it safely. Refuse Restart if Farhelm can’t account for both runs.

**Acceptance criteria**

Exempt only a host the runtime actually holds. Settle every other start before relaunch, refuse uncertainty and retain
records until cleanup succeeds.

**Approach**

Narrow the exemption in Restart's existing settlement pass to a held host. Check the record through the same safe lookup
even if there is no live runtime.

Keep decision-time conversation matching separate from final stop consent and prompt checks. No launch settlement gap
may admit new work between final consent and stopping input.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- Add destructive-consent to the supervisor direct_agent manifest when changing direct run admission and refusal.

Start with `crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`,
`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`.

Reuse the work from PR 01.

### PR 06 — Protect work that starts during Restart

`trailing-direct-agent-restart-drops-consent-recheck.md` · Implementation and regression coverage

Restarting an idle direct agent can kill a turn started by a new prompt or by finishing /clear while Restart waits.
Confirmed. The supervisor checks once before directory and database reads. It checks conversation identity later, but
work can start under that same identity. It disconnects viewers before checking earlier launches. R-BPTZ2 covers a
different conversation race.

Check again before stopping the old run. If it started working, keep it visible and ask for permission.

**Acceptance criteria**

Settle earlier launches before detaching. Enforce R-2AHS7 and R-BB0YW by checking work as the old run stops accepting
input. Test both races and keep viewers attached on refusal.

**Approach**

Move settlement earlier and recheck consent at the existing handoff under serialization. Reuse the settlement pass.
Refusal returns to an attached view before a fresh action requests consent.

Keep decision-time conversation matching separate from final stop consent and prompt checks. No launch settlement gap
may admit new work between final consent and stopping input.

A lifecycle lock alone does not serialize new input. Keep viewers on refusal and ask only on a fresh attempt.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- Add destructive-consent to the supervisor direct_agent manifest when changing direct run admission and refusal.

Start with `crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, `CONTRACT/sessions-restart.md`,
`CONTRACT/destructive-consent.md`, `crates/farhelm/tests/e2e/direct_agents.rs`.

Reuse the work from PR 05.

### PR 07 — Keep shell tabs visible after Restart

`trailing-direct-agent-restart-reply-drops-open-tabs.md` · Implementation and regression coverage

After a direct agent restarts, Delete can omit running shell tabs from its warning or skip the question altogether.
Confirmed. Restart copies the original empty tab list and assumes the host is present. The helm preserves a known status
but replaces tabs until its immediate refresh completes. The existing test checks only the later list. Timing
unmeasured.

Return the actual tabs and session status as soon as Restart finishes. Distinguish a later display problem from a failed
Restart.

**Acceptance criteria**

Build the reply from the published session, including tabs, activity and notifications. Recheck availability after
cleanup under R-NMG3V. Distinguish checkout lookup failure from Restart failure. Test the reply itself.

**Approach**

Reuse the normal published session projection when constructing Restart's reply. Use the existing successful restart
publication as the source of the reply.

Start with `crates/farhelm-supervisor/src/service/core/direct_agents.rs`, `CONTRACT/sessions-delete.md`.

Reuse the work from PR 06.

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
get the required cold read, push the records, use `queue block agent-run-cleanup --claim <id> --question <file>` and
close under step 12. In a drain, continue with other eligible plans. Never ask in conversation, even to offer optional
work. Put things to know and possible follow-ups in the report. A review or log entry cannot authorize a change. If
scope shrinks, remove the excluded work and its gates.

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
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-agent-run-cleanup-watchdog.json` in the
executing checkout's parent directory, outside records. Log the handles, delivery method, watched paths and status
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
outcome one commit and one draft PR. Use `plan/agent-run-cleanup/<nn>-<short-name>` with the two-digit number below and
base each PR on the preceding bookmark. Restructure corrections in the affected commit, including on resume. Follow root
AGENTS.md for commits, changelog fragments, documentation and validation, and step 8 for the release note. In each
outcome’s own PR remove the finding and its index line, move the outcome to the end of the archive with final Execution,
change ID and bookmark, then amend it with the PR URL. Follow the queue lifecycle. Never edit the plans directory, mark
ready or merge. Before each push verify the claim and push records under step 9.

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

- 01, 02, 03, 05, 06, 07 · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful.
  Preserve the narrow local log-only exception.
- 01 · R-BN9KY — Remote messages and agent text are untrusted. Preserve redaction and prevent unauthorized execution or
  secret delivery.
- All · R-48XTJ — Keep any harness or provider decisions in exhaustive dispatch at the designated owners.
- 01, 02, 03, 04, 05 · R-7NVTN — Use existing recovery and ownership mechanisms. New startup reclamation or process
  ownership markers require specific approval.
- 01, 03, 04 · R-0T985 — Keep account boundaries, accidental guards and the existing concurrent SSH configuration
  exception.
- All · R-Y06B7 — The supervisor owns the session, terminals and direct-agent host. Client and helm loss leave the
  session intact.
- 01, 02, 03, 04, 05, 07 · R-X0VQ2 — Preserve diagnostics for process lifecycle, reconnection and resume.
- 01, 02, 03, 05, 06, 07 · R-K8PV2 — Keep the separate unended direct Error treatment for remote uninstall.
- 01, 03, 04, 05 · R-CZJE4 — Contain failed recovery or cleanup to affected sessions and hosts.
- 01, 02 · R-A9FF3 — Retain private launch and credential files and private socket directories.
- 01, 02, 03, 04, 05 · R-SNEXS — Preserve launch record adoption and the separate permanent agent-host protocol.
- 01, 02 · R-5519D — A supervisor restart must leave running sessions intact.
- 01, 02 · R-4EKRW — Reattach intact sessions when the supervisor returns.
- 01, 02, 03, 05, 06 · R-K6QFQ — Keep one owning connection per host. Never probe a host a runtime still drives via a
  second connection.
- 01, 02, 03, 04, 05 · R-9Q4QD — Validate owner, non-symlink directory and exact 0700 before contacting an agent host.
- 01, 02, 03, 05 · R-NFG8B — An unreadable tag leaves the host unavailable and unreclaimed.
- 01, 02 · R-2BWZ4 — Leave unavailable sockets intact.
- 01, 02, 03, 04, 05 · R-RDTSP — Use the recorded socket, pinned starter and agent-host record type.
- 01, 02, 03, 05 · R-SQ6T4 — Leave failed direct Restart cleanup to its session or the existing deleted-session retry.
- 01 · R-3QJK3 — Retire cleanup only after confirming both scope and host.
- 01, 02 · R-ZS4XF — Keep reclaim safe across database rollback.
- 01, 02 · R-3PDFZ — Never reclaim unreadable hosts.
- 01 · R-4RH4T — Do not add general hardening against same-account filesystem races.
- 01, 02, 04, 05, 06 · R-NNGTQ — Never infer death from unreadability. Keep guarded refusals and the narrower
  unconditional Delete rules.
- 01, 02, 07 · R-NMG3V — Report availability from the published host, distinguishing gone from unreadable.
- 01, 02, 07 · R-R73TB — Distinguish a delivery, lookup or ownership error from failure of the operation at another
  layer.
- 01 · R-569FE — Protect against plausible accidental actions without relaxing the remote-host boundary.
- All · R-N7GHQ — Do not stall terminals, status, listing, host removal or other hosts behind slow work.
- All · R-AHFM9 — Operations on one host do not block other hosts.
- 01, 02, 03, 04, 05 · R-M9NRD — Respect both record formats. Refuse unreadable or corrupt launch records before
  destructive action.
- 01, 02, 03, 05 · R-CKFZJ — Preserve records until session deletion or confirmed host end.
- 01, 03, 04, 05 · R-EEMBV — Refuse a foreign tag without touching the session.
- 01, 03, 04 · R-GPRZM — Preserve separate 60-second settlement, terminal and agent host budgets. Keep unconfirmed
  cleanup retryable and restore any runtime closed by failed Delete.
- 01, 02, 06, 07 · R-N0Z5E — Use runtime status. A failed direct run stays Error even after exit, an unfinished clear
  stays Idle, and an unadopted run is Unknown.
- 01, 02, 07 · R-KS6WW — Keep a missing host distinct from one that answers but cannot yet be read.
- 01, 02, 05, 06 · R-HADPJ — An unreadable checkpoint leaves the host untouched. An unreadable event yields a notice
  without losing the other events.
- 01, 02, 06, 07 · R-ZE9PQ — Use coherent snapshot then live events, correct phase ordering and reattach on replacement.
  Never trim pending asks or held prompts to fit a snapshot.
- 01, 02, 03, 04, 05, 06 · R-KMFRF — Validate Info, host role, session, permissible generation and a real checkpoint. A
  definitive rollback can retain an older host.
- 01, 02, 03, 05, 06, 07 · R-BQ832 — Preserve matched restart target and carried transcript, refusal on uncertainty,
  settlement of all unheld launches before replacement, rollback behavior and surviving tabs.
- 01, 02, 04, 05 · R-BYFGV — Stop keeps the host and transcript. Delete verifies all generations and reopens a runtime
  it closed if teardown fails.
- 01, 02 · R-4TAK1 — Close runtimes on orderly supervisor stop, including late publications, without ending agent hosts.
- 01, 02, 03, 05 · R-45HRB — Do not contact sockets already held during reclaim. Keep unknown evidence and every known
  session's hosts outside orphan cleanup.
- 01 · R-2CQ24 — Keep private paths and files appropriately restricted.
- 01, 02, 05 · R-RRTQ6 — A supervisor restart does not interrupt a live turn.
- 01, 02, 03, 04, 05, 06 · R-6338B — Protect the socket's directory before contact. Same-account trust cannot establish
  that a directory is private.
- 01, 02, 03, 05, 06 · R-P9XSW — Keep one client, use takeover for recovery only and avoid displacing a held active
  runtime.
- 01, 02, 03, 04, 05, 06 · R-BEYC2 — InfoReply describes a point-in-time identity and process sample, never continuing
  proof of a live child.
- 01, 02, 03, 04, 05, 06 · R-D5JYH — Preserve all shipped agent-host wire, journal and process guarantees and golden
  fixtures. Use the existing host.
- 01, 02 · R-K6TGZ — Preserve adoption of existing sessions through supervisor replacement after an app update.
- 01 · R-30NDZ — Match session, role and generation on the host tag.
- 01, 05 · R-NDD3T — An Error can describe a direct agent that still runs.
- 01, 03, 04, 05 · R-QQJMH — Keep agent recovery record-based, separate from terminal discovery.
- 01, 02, 03, 04, 05 · R-ESHTV — Distinguish an unavailable host from a confirmed gone one.
- 01, 02, 03, 04, 05 · R-6JZWR — A new connection displaces its predecessor. Do not reconnect over an active owner.
- 01, 02, 03, 04, 05 · R-T7MEZ — Remove only confirmed gone, rechecked sockets.
- 01, 02, 03, 05 · R-9K9QQ — Distinguish absence from an unsafe directory before contacting anything.
- 01, 02, 03, 05 · R-HQRVS — Never infer gone while a matching live same-user socket process remains.
- 01, 02, 03, 04, 05 · R-263MH — Retain every shipped tag version and fixture.
- 01, 02, 03, 05, 06 · R-PR742 — The helm can keep cached status on Unknown. Do not use stale data as proof to tear down
  a run.
- 01 · R-AZJV7 — Recheck process identity after potentially long waits. No bare pid across unbounded work.
- 01, 02 · R-BY6RJ — Verify start identity and exact socket argument before each host signal.
- 01, 02 · R-QGMNC — A launch record alone without a session row is no basis for ending a running host.
- 01, 02, 03, 05 · R-JNRMR — Preserve spawn exclusion for scans and removal of socket files.
- 02, 03, 04, 05, 06, 07 · R-S6GA7 — Accepted mutations remain server-owned through client loss. Unsent prompts are
  distinct from accepted work.
- 02, 05, 07 · R-RVEBF — Update materialized database representations together in one transaction.
- 02, 05, 06, 07 · R-VVQ91 — Session metadata including captured conversation identity lives durably with its
  supervisor.
- 02, 07 · R-CD77R — Bind session-specific state to its own entry and session.
- 02, 03, 05, 06, 07 · R-1QASV — Maintain the common agent and REST operation and shared refusal vocabulary.
- 02, 03, 06, 07 · R-KC3RE — Keep agent approval and launch-only YOLO checks around the shared operation.
- 02, 03, 06, 07 · R-MBTTZ — Do not label a lost or malformed mutation result as a retry-safe refusal.
- 02, 05 · R-EA1D2 — Do not persist or replay a one-time initial prompt as part of the launch.
- 02 · R-791W0 — Preserve the serialized request digest and its versioned identity.
- 02 · R-H61H7 — Refuse a different request under the same key.
- 02 · R-9XRNS — Match ordinary keyed retries by request as sent, preserving the inherited-spawn and YOLO exceptions.
- 02 · R-ZEPEX — Replay an existing child on a matching eligible spawn retry.
- 02 · R-WS66A — Ordinary interrupted creates cannot relaunch a changed launch, folder or title.
- 02 · R-MPB3Y — Ordinary retries ask again under the existing permissions.
- 02 · R-CZKAR — Keep the distinct previously approved managed-checkout retry rule.
- 02 · R-JDYE1 — Keep create idempotency across GUI and relay retries.
- 02 · R-KY4QV — The exact initial prompt remains part of retry identity.
- 02 · R-Y27QW — The initial ACP prompt is the first protocol turn.
- 02 · R-P62NG — Never repeat the initial prompt on Restart, Clone or Replace.
- 02 · R-JR4XM — Never seed capture from request data.
- 02 · R-A2BX8 — Keep old direct checkpoints readable under their permanent compatibility contract.
- 02 · R-7J8AC — Do not lose ordinary persisted data as a side effect of a compatibility change.
- 02 · R-VQ08N — One intended create gives one session or a clear error.
- 02 · R-J2SY6 — The retry key remains reserved for the session's lifetime.
- 02, 03, 04, 05 · R-30NDZ — Verify session, role and generation against the host tag.
- 02 · R-M8Q1Y — The stored terminal kind determines where to look.
- 02 · R-YZJ61 — Record the verified host socket on confirmation.
- 02 · R-JBGB5 — Retry adopts a matching interrupted launch and starts nothing else.
- 02 · R-FHJE0 — Check the existing publication, record, starter and exact socket before a relaunch.
- 02, 03, 05 · R-02JKD — A missing socket alone cannot prove that a start is gone.
- 02, 05 · R-SC37A — The terminal supersession scan never reclaims direct agent hosts.
- 02, 03, 05 · R-AZJV7 — Never retain a bare process number across asynchronous waits.
- 02, 06 · R-TK73X — Carry the previous transcript with a separator or use the agent's own replay instead.
- 02 · R-H4XZZ — Only accepted reports establish a conversation.
- 02, 07 · R-C0AHZ — Only a definitive relaunch failure restores the previous launch.
- 02 · R-D81RN — The helm owns host registration and cached views. The supervisor is authoritative for live runs.
- 02, 03, 04, 05, 06, 07 · R-GQR9N — Client or helm loss does not end the session. Preserve the single-UI model.
- 02, 06, 07 · R-CZJE4 — Keep ordinary failures local to the affected host or session.
- 02, 03, 04, 05, 06, 07 · R-EMX7P — Management requests on one host may queue behind each other.
- 02, 03, 04, 05, 06, 07 · R-R9RPJ — Keep attachment and terminal I/O off long management waits.
- 02, 03, 04, 05, 06, 07 · R-1QVQG — Do not serialize list or status behind the lifecycle operation.
- 02, 07 · R-MQYER — Hint actual listed changes, including offer, status and lifecycle updates.
- 02, 03, 04, 05, 06 · R-MARCS — Settle every unheld start and rule out a late bind before trusting absence.
- 02 · R-MD34X — Keep the named create identity separate from ordinary launch fingerprints.
- 02 · R-W1XCE — Do not change existing create fingerprint encodings or matchers.
- 02 · R-J3J0B — Keep key reuse checks and supported compatibility exceptions. Never start a second launch on mismatched
  replay.
- 02 · R-NCDCD — Preserve the separately bound one-time prompt on accepted recovery.
- 02 · R-KF45V — Preserve pending versus completed prompt replay checks.
- 02 · R-DS43B — Only settle a failed rollback after confirming absence. Ambiguous launches provide no refusal proof.
- 02 · R-C9BZJ — Recover a pending attempt from its recorded state.
- 02 · R-HSF8C — An empty socket address means unconfirmed, never proof of absence.
- 02 · R-FBJMY — Reconcile using the recorded host kind before confirmation.
- 02, 05, 06, 07 · R-D2PVJ — An aborted relaunch restores kind and address together. Do not conflate the row's
  generation with the host actually running.
- 02 · R-R3VHH — A recovered launch cannot repeat checkout preparation on ambiguous evidence.
- 02 · R-9MZ90 — Never automatically repeat interrupted or uncertain preparation.
- 02 · R-QE606 — The original key reconciles the original allocation and configuration.
- 02 · R-AE47K — Read and adopt all older checkpoint formats. A frozen body change needs a new number and permanent
  golden fixtures beside the old ones.
- 02 · R-FTVTY — Keep runtime and driver fields frozen and strict. Read embedded stream content tolerantly where
  specified.
- 02, 06 · R-650Q4 — Checkpoint input positions before sending. Retry only provably unaccepted bytes. Warn for each
  missing input and never replay a discard on a guess.
- 02 · R-2G0T3 — Answer the displayed option only. Preserve whole pending asks across recovery within eight requests and
  256 KiB encoded. Withdraw on gaps with notice, retaining the first whole post-gap line.
- 02, 05, 06 · R-BWGME — Only a genuine ready-run clear discards held prompts, even on refused opening. Keep counts,
  preserve later work and never repeat the initial prompt. Reset history only for a valid new conversation.
- 02 · R-QNCX4 — Maintain checkpoint order, immediate input checkpoint requests and existing cadence. Keep encoding off
  async workers.
- 02 · R-05KGH — Take snapshot and receiver together. Re-adoption or transcript replacement ends old receivers,
  including the required clear and discard cases.
- 02, 06, 07 · R-K32D7 — Commit conversation under the generation and capture claims. Wait for outstanding capture at
  Restart, suppress stale identity during replay and preserve the no-continuation exception.
- 02, 06, 07 · R-NDD3T — A direct protocol Error may coexist with a live process. Do not infer exit or the user's
  authorization to end a replacement.
- 02, 07 · R-2FVZK — Recover direct-agent status from checkpoint and journal, not screen samples.
- 02, 06, 07 · R-BDDCN — Apply launch error, failed protocol, Stop and exit precedence to the published run. Clearing
  stays Idle.
- 02, 05, 06 · R-0HQSX — Keep the transcript after exit, Stop or protocol failure and replace the prompt editor with
  status.
- 02 · R-VVYHG — Keep the transcript bounded in memory and show gaps.
- 02 · R-RSRBF — Reconnect replays the bounded direct transcript.
- 02, 03, 04, 05, 06 · R-6Z86Z — Check host and process identity independently. A fresh Info only narrows the PID reuse
  window.
- 02 · R-G7KCV — A bounded host journal may trim unread output. Recognize gaps and preserve accepted checkpoints.
- 02 · R-7ZG3F — A checkpoint is committed only on acceptance and identified by its sequence, even at repeated offsets.
- 02 · R-00SKY — Adopt by Info then Read at checkpoint offset, processing retained output and any gap.
- 02, 05, 06 · R-2EFTN — Accepted input survives disconnect. Reconcile accepted and written positions before any retry
  and keep reading control traffic under backpressure.
- 02 · R-MG4R6 — Keep stream fields vendor-neutral, phase distinct from activity and the Restart separator unchanged.
- 02 · R-6A50T — Begin each attach with one bounded snapshot. Keep phase, pending permissions, held prompts, prompt and
  turn adjacency, and load-replay distinctions.
- 02 · R-48NJ4 — Enforce a single initial snapshot, retaining existing protocol-fault handling.
- 02 · R-A70GF — Never resend. Settle a cut-off send from the snapshot, preserve the clear-related uncertainty exception
  and name the first unsent prompt on failure.
- 02, 03, 05, 06 · R-CWTPV — Keep the whole accepted operation on the server task across waits.
- 02 · R-0T985 — Retain same-account accident guards and the specific concurrent SSH configuration exception.
- 02, 06 · R-B9WN9 — Keep the structured editor and protocol behavior confined to direct agents.
- 02, 03, 05, 06, 07 · R-JEEEJ — Ordinary lifecycle actions keep the 20 s reply bound while work continues.
- 02 · R-PS4ZX — Respect the 16 MiB checkpoint slot, bounded transcript and input count and byte budgets.
- 02 · R-KY294 — A replay that only answers still works when sealed.
- 02, 05 · R-BHMV9 — Gate incompatible supervisor wire or relied-on behavior changes, including load-bearing optional
  fields.
- 02 · R-1F0W7 — Never retarget a pending retry to a different launch, directory or supplied title.
- 02 · R-XDD1K — Startup work must tolerate another interruption.
- 02, 05 · R-0P9G7 — An unfinished start cannot be called a clean refusal.
- 02, 05, 07 · R-A6JEC — Apply the required settings before work, keep the named conversation exact and preserve
  capability-based restart offers.
- 02, 05 · R-S4ME6 — Keep pending permission and cancellation holds. Preserve carried tools on mid-turn delivery and
  ignore stale turn replies.
- 02, 07 · R-CWSC0 — Direct conversations resume through the protocol without command placeholders.
- 02, 07 · R-CGZ9J — Use protocol permission, capture and resume evidence.
- 02, 03, 04, 05 · R-4PGFK — Keep the record even when the agent launch failed.
- 02, 07 · R-RZ3CE — Settle starts after consent and before stop. When no host is held, settle every record.
- 02 · R-XJFA6 — Cleanup and resume rules cover single ordinary failures, not an exactly timed supervisor crash or two
  rare faults coinciding (accepted outcomes in detail).
- 03, 06 · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never waives
  specific remote-host safeguards.
- 03 · R-9XTR3 — In a sandbox create the replacement before source removal and never destroy the sandbox on Replace.
- 03 · R-MSM0D — A failed or ambiguous Replace preserves the sandbox and names what is known.
- 03 · R-ZKWC6 — Container Restart and Replace stay in place and any failed Replace preserves the container.
- 03 · R-CGF1W — Session Delete in a sandbox always confirms both possible scopes.
- 03 · R-KDK57 — The environment Delete warning still covers processes and tabs.
- 03 · R-313KE — Keep the container last-session seal and mandatory confirmation.
- 03, 06, 07 · R-NNPK9 — Restart and Replace stay in the source sandbox.
- 03, 06, 07 · R-6P0SX — Keep the full displayed target through waiting cards and confirmations.
- 03 · R-AAJ6Z — Derive the agent Delete guard from the same listing row as the card. Keep it unchanged through
  dispatch.
- 03 · R-WEFWM — An agent Delete must remain within the state disclosed by the card.
- 03 · R-YJHT6 — Without permission to stop, refuse agent Delete of a running program or tab.
- 03 · R-XSZ2K — Agent Delete shares UI teardown and preserves notices.
- 03 · R-G6MD5 — An agent deleting a neighboring session never deletes the environment.
- 03 · R-2Y9AW — Session-only deletion inside the environment never seals.
- 03 · R-3GFG3 — Agent Delete refuses a held target fence promptly. GUI Delete and Replace retain their wait.
- 03 · R-4TE2D — Keep the existing mutation fence ahead of credential checking and destructive work.
- 03, 06, 07 · R-VZZNA — Check the relay path of any changed shared handler.
- 03, 06, 07 · R-JC44E — Bound ordinary host waits, preserving existing accepted operations.
- 03, 06, 07 · R-YFS7C — Only the helm decides client-steering HTTP signals.
- 03, 06, 07 · R-MSEN9 — Only the shown consequence and target are authorized, including skipped confirmation.
- 03, 06, 07 · R-9BG71 — Check the displayed liveness precondition at action time and retain Restart's working-agent
  guard.
- 03, 06 · R-SBZ3E — Refusal does not tear down or auto-prompt. A replacement already created remains and both sessions
  are reported.
- 03, 07 · R-T55JR — Identify what the destructive action would stop.
- 03, 04 · R-A4QZ1 — Keep the limited allowance to reap leftover jobs after main-program exit.
- 03 · R-2K7GT — Deny pending agent requests before Delete and through replacement teardown.
- 03 · R-85V5V — Refuse operations on disconnected hosts and queue nothing there.
- 03 · R-WBB7X — Report a failed delete after Replace's create with both IDs and the correct certainty.
- 03 · R-D3VHJ — Keep teardown and successful cleanup shared with the ordinary delete path.
- 03, 07 · R-WBJ5C — A tab's launch record outlives its host until the end is confirmed.
- 03, 07 · R-06A3M — Unsettled tab records can mean a tab is still present.
- 03 · R-A0APH — Use the session lifecycle claim for Delete's record settlement.
- 03 · R-SQ25T — Delete covers unconfirmed creates' hosts by launch record.
- 03, 04, 05 · R-KQHJK — Pin and recheck child identity before use, including an identified survivor of host loss.
- 03, 04, 05, 06 · R-6EZDQ — Reap the agent tree before relaunch within defined containment limits.
- 03, 04, 05 · R-91B8Y — Teardown covers programs started by the agent regardless of its entry point.
- 03, 04, 05 · R-V41AF — Omit the machine-wide sweep only with complete, verified containment and no surviving roots.
- 03, 04, 05 · R-A2RY0 — Unconfirmed cleanup fails visibly and prevents relaunch.
- 03, 04, 05 · R-TMNM3 — Confirm cleanup under every applicable mechanism.
- 03, 04, 05, 06 · R-NX4XQ — Only brief bounded local work may hold shared terminal locks.
- 03, 04, 05, 06 · R-T7TZV — Never hold terminal traffic across cleanup grace periods or other long work.
- 03, 04, 05, 06 · R-F7JYD — A long wait on a healthy host cannot block another session's input or output.
- 03, 04 · R-K3WPG — Delete ends the session's running agent and tabs and removes stored state after successful cleanup.
- 03, 07 · R-PAD9D — A single Delete showing open tabs asks even with Skip on. Bulk still follows the switch.
- 03, 04 · R-W1MDY — Give live processes their grace before ending hosts. Keep the session until process cleanup is
  confirmed.
- 03 · R-GDF5Z — Hold the expected-detach notice during a committed Delete. Restore the refusal on failure.
- 03, 04 · R-1N89H — Retain a visible retry after partial deletion without rollback.
- 03, 04 · R-QV14R — Permitted partial teardown never excuses an omitted preflight or attachment removal during Stop.
- 03 · R-5ZTSZ — Keep the cleanup failure visible.
- 03 · R-69EG5 — Either permitted viewer state after a failed Delete remains acceptable.
- 03 · R-NGMQG — Reopening a runtime after a failed Delete must never relaunch the agent.
- 03, 04 · R-DCQ1C — Delete must end every recorded host after process cleanup.
- 03, 04 · R-FECXS — Include open tabs in the guard and their pinned children in cleanup. Unreadable is uncertain.
- 03, 05 · R-FDKYK — Recheck absence before removing a leftover socket.
- 03, 04 · R-PEZB3 — Count every verified launch in the guard, pin its child and keep the checked connection through
  shutdown.
- 03 · R-6BWN3 — Defer natural stream verdicts until Delete answers per existing exceptions.
- 03, 04 · R-1P2ZG — An unreadable record or running child that cannot be pinned may keep a session undeletable.
- 03 · R-5HNEH — A guarded environment Delete must finish preflight before its count and seal transaction.
- 03 · R-DMF0C — Keep the environment Delete's agent fence, admission, directory and lifecycle lock order.
- 03, 04 · R-2ABHP — Every Stop still refuses an unconfirmed launch with no main terminal.
- 03, 04 · R-E9QT5 — Use pinned child PID and start identity, rechecked against the process table. Never root at the
  host or a recycled child.
- 03, 04 · R-HBEHS — Missing guessed scope names do not establish containment.
- 03, 04 · R-GVF5A — Combine each launch and tab's scope evidence and keep the sweep where discovery is incomplete.
- 03, 06 · R-YT23K — Enforce named guards even against early input.
- 03, 06 · R-XRNS6 — Destructive consent and launches retiring a session act only on the shown action and consent.
- 03, 05, 06, 07 · R-FYHV7 — Failures or partial lifecycle results stay with the source across selection changes.
- 03 · R-5ET5A — Create before deleting the source. Report both sessions on removal failure and never roll back the
  replacement.
- 03, 04 · R-A24HN — Delete removes attachments and a late failure is visible without rollback.
- 03, 06, 07 · R-BHMV9 — Treat new relied-on supervisor behavior and fields as incompatible even if an older decoder
  would ignore them.
- 03, 06, 07 · R-62WE3 — Once shipped, a protocol version takes only harmless additive changes.
- 03, 06, 07 · R-GHG95 — An additive field must have a harmless decode default and be safe to ignore.
- 03, 06, 07 · R-AF6SM — Refuse incompatible supervisor protocols at handshake before transfer. Build skew alone is
  allowed.
- 03, 06 · R-2ZREY — Preserve each route's refusal when a target changes beyond consent.
- 03, 06 · R-DRQ71 — Keep checks specific to the affected operations. Avoid a generic server precondition protocol.
- 03, 04, 05, 06 · R-W8GJX — Child exit, pipe closure and host termination are separate events.
- 03, 04, 05, 06 · R-QKWRB — Shutdown hangs up only an unreaped child's group and does not wait for survivors.
- 03, 04, 06 · R-KJ5VF — Controls for the same action and target share behavior and pending state.
- 03, 04 · R-VVQ91 — Keep the main run distinct from optional shell tabs and preserve supervisor-owned metadata.
- 03, 04 · R-PQZDH — An agent Delete without stop consent refuses live main programs or tabs. Leftover jobs remain
  distinct.
- 03 · R-CY42M — Keep agent Delete's explicit target and both self-delete refusals.
- 03 · R-3NK5P — Keep Delete notices separate from the stdout success line.
- 03, 06, 07 · R-ZZXEG — Keep taught verbs, options and parsed output compatible with running and resumed agents.
- 03, 04, 05, 06, 07 · R-5519D — Preserve running sessions across supervisor restart and upgrade.
- 03, 05 · R-2BWZ4 — Never treat uncertain hosts as gone or reclaimable.
- 03 · R-GYT7W — Delete removes reservations atomically with the session.
- 03, 04, 05, 06, 07 · R-A2BX8 — New supervisors must continue to accept everything handed to running sessions.
- 03 · R-FG7RX — Refuse self-replacement replay before bookkeeping.
- 03 · R-APG16 — Carry the source deletion notice through replacement.
- 03 · R-WFG7C — A Delete refusal cannot retire a replacement as unaccepted.
- 03 · R-NE49M — Keep Delete and last-session sealing one ordered supervisor operation.
- 03 · R-HGZ4T — Retain the full-authority environment Delete route.
- 03 · R-YKQTS — Serialize per-session bulk Delete on a connected sandbox.
- 03 · R-V1F7P — Keep refusals per row. Never silently escalate to deleting an environment.
- 03 · R-V46F9 — Keep connected bulk environment deletion session by session.
- 03 · R-25VX6 — Preserve distinct whole-environment authorization.
- 03 · R-6EA17 — Respect the 20-second reply limit even while cleanup continues.
- 03 · R-2RM4X — Bind an agent's Delete card and guard to the same live snapshot.
- 03 · R-9EWET — Agent Delete cannot authorize environment destruction.
- 03 · R-068V0 — Save late cleanup notices, and agent Delete notices even on timely replies.
- 03 · R-05VEM — Leave tunnels open on failed deletion.
- 03, 05 · R-KS6WW — Reflect absent hosts or runtimes in terminal_missing.
- 03, 05 · R-NMG3V — Keep missing-session projection consistent with actual host availability.
- 03, 05, 06 · R-BY6RJ — Any signal to a host needs the verified process and exact socket spelling.
- 03, 04, 05, 06 · R-EJ80N — Retain the timed-out scope probe refusal interval.
- 03 · R-HADPJ — Leave unreadable checkpoints and their hosts untouched and Unknown. An unreadable event inside a
  readable checkpoint earns a notice.
- 03, 05 · R-YZJ61 — Verify session and generation, recording the confirmed socket with the row.
- 03 · R-N0Z5E — Use direct runtime status, preserving Unknown before adoption and Error for failed protocol setup.
- 03, 05 · R-VWAAM — Keep unmarked foreground descendants in scope on unscoped hosts.
- 03, 04, 05 · R-EWWP0 — Do not extend cleanup to unidentifiable detached descendants.
- 03, 05 · R-SB991 — Reap a pinned agent surviving hangup and its identifiable descendants.
- 03, 05 · R-M2CHK — Keep the exception for genuinely unidentifiable processes.
- 04 · R-AZJV7 — Only short bounded process-number races are accepted. Revalidate identity across waits.
- 04 · R-0GZCQ — Give an actionable error on failure, preserving existing narrow best-effort cases.
- 04 · R-VWAAM — Include unmarked foreground descendants even without a scope.
- 04 · R-SB991 — Use the verified surviving agent root after host loss.
- 04 · R-M2CHK — Keep accepted limits on unidentifiable detached processes.
- 04, 05, 06, 07 · R-9QPBX — Keep tab records and processes out of Restart's settlement and sweep.
- 04, 05, 06, 07 · R-RS0C3 — Leave open tabs alone across Restart.
- 04 · R-5FYAM — Combine the descendant walk with marker selection.
- 04 · R-2YZEB — Preserve agent, tab and whole-session marker selection. Restart keeps tabs.
- 04 · R-MPCM6 — Revalidate identities without claiming atomicity of the final check and signal.
- 04 · R-W3ZFV — Reap in-tree descendants with hidden environments, retaining the documented detached residual.
- 04 · R-JYC0E — Keep scope-only cleanup only when a live scope is confirmed collected.
- 04 · R-E1ZBH — Keep Stop's lifecycle claim through cleanup, including tabs.
- 04 · R-B6ZV0 — Stop the whole tree before closing tabs within the same lifecycle claim.
- 04, 07 · R-CBH9A — Restart leaves existing shell tabs alive.
- 04 · R-FGZ0Q — Stop keeps attachments.
- 04 · R-NFG8B — Unreadable tags leave hosts unavailable.
- 04 · R-K6QFQ — Reuse the owning connection. No second takeover of the active runtime.
- 04 · R-BY6RJ — Preserve distinct host-signal checks of start identity and exact socket spelling.
- 04, 07 · R-CWTPV — Run accepted teardown and relaunch work on server-owned tasks.
- 04 · R-2BWZ4 — Keep unavailable hosts and their sockets untouched.
- 04 · R-CKFZJ — Retain launch records through startup until confirmed termination or Delete.
- 04 · R-6BWN3 — Hold natural viewer conclusions until the Delete verdict.
- 04 · R-1THJK — Act over an unadopted host connection only with the session's verified tag.
- 04 · R-FDKYK — Recheck goneness before removing a recorded socket.
- 04 · R-EXVER — Stop leaves the host itself running.
- 04, 05 · R-AE47K — Read every old checkpoint and keep all immutable adoption goldens. Version any incompatible
  additions separately.
- 04 · R-569FE — Guard against plausible accidents without weakening explicit safeguards or remote trust boundaries.
- 04 · R-JEEEJ — Keep the helm's bounded wait and distinguish timeout from completion.
- 04 · R-A0APH — Use the session lifecycle claim to exclude its creates during record settlement.
- 04 · R-JTD92 — Uncertain liveness refuses guarded deletion. Keep unconditional terminal-host fallback separate.
- 05, 06, 07 · R-B9YFG — The supervisor revalidates resume eligibility and runs only the stored launch.
- 05, 06 · R-RZ3CE — Check consent, settle unheld starts and refuse uncertainty before stopping the old run.
- 05, 06 · R-VYRDE — Restart launches a fresh agent host.
- 05, 06, 07 · R-K9R36 — Agent Restart resumes and forwards explicit stop consent unchanged. The supervisor rechecks.
- 05 · R-BB0YW — Repeat the working check immediately before stopping, after settle.
- 05 · R-2AHS7 — Refuse to stop newly working agents without consent.
- 05 · R-N0Z5E — Respect runtime status precedence, including failed setup and Unknown before adoption.
- 05, 06, 07 · R-8570K — Restart replaces only the main host and preserves tabs.
- 05, 06, 07 · R-8J5JV — Check the applicable offer before stopping, including named and changed-launch exceptions.
- 05, 06, 07 · R-VE4WN — Revalidate Restart with before destructive work.
- 05, 06 · R-C0AHZ — Restore a previous launch only on definitive relaunch failure.
- 05, 06, 07 · R-JB9SF — Keep plain Restart on the session's own captured target.
- 05, 07 · R-RG0ME — Keep named Restart's exceptions narrow.
- 05 · R-62WE3 — A new variant or non-additive wire change needs a distinct protocol once shipped.
- 05 · R-GHG95 — Treat an optional wire addition as additive only if ignoring it is harmless.
- 05 · R-AF6SM — Fail incompatible supervisor connections before transfer.
- 05, 06, 07 · R-85V5V — Do not enqueue work against an unavailable host.
- 05, 06 · R-PS4ZX — Bound the encoded checkpoint and every producer of pending input. Shed bounded oldest transcript
  evidence first without losing accepted input.
- 05 · R-650Q4 — Checkpoint input positions before dispatch, resend only what the host never accepted, and preserve
  per-input uncertainty and loss notices.
- 05 · R-ZE9PQ — Start with one snapshot, then ReplayComplete and live events. Preserve phase ordering, refresh on clear
  and refuse unavailable attachments before takeover.
- 05, 06 · R-PHAQ3 — Publish Restart with and answer from the replacement launch and snapshot.
- 05, 06, 07 · R-B1H60 — Attempt to end the old host before replying and retain its record if uncertain.
- 06 · R-CRBR1 — A working target needs explicit stop permission. Keep restart preflight distinct from that permission.
- 06 · R-2SRFP — Keep displayed destructive and launch preconditions current.
- 06 · R-BB0YW — Repeat work consent after settlement immediately before stopping the old run.
- 06 · R-J75PP — Detach the viewer at accepted handoff before the old runtime closes.
- 06 · R-75ND8 — Preserve the session's conversation under existing exceptions.
- 06 · R-ZHVGQ — Use the agent's own working status for consent, respecting skipped confirmations.
- 06 · R-2AHS7 — Refuse newly working runs lacking consent before stopping.
- 06 · R-BPTZ2 — Keep the brief conversation overlap separate from consent, held input and durable identity checks.
- 06 · R-RG0ME — Named Restart with still checks stop permission and lifecycle.
- 06 · R-4ANQM — Status decides whether Restart asks before stopping a working agent.
- 06 · R-A6JEC — Named starts and Restarts continue via supported protocol resume or load, never fall back to fresh.
  Guarded precedes other settings. A clear carries the applicable model and effort.
- 06 · R-HCKBW — Hold attachment ownership through input. Cancel acts once per current turn, safely doing nothing if
  none is open.
- 06 · R-S4ME6 — Release held prompts in order only when eligible. Respect permission, cancel and clear holds. Preserve
  running tools across a mid-turn prompt and ignore the old answer.
- 06, 07 · R-E37RX — Use the direct runtime's status, independent of terminal screen sampling.
- 06 · R-3N5WK — Use actual supervisor status for lifecycle checks, independent of the blocked mark.
- 06 · R-6S5D7 — Restart with needs consent for a working agent.
- 06 · R-19H3A — Validate before stopping and leave refused edits available with the reason.
- 06 · R-CYFE7 — Freeze a confirmation's targets, consequences and conditions with its displayed value, preserving
  existing exceptions.
- 06 · R-DT3YT — Bind the action to the shown target, skip preference and command-determining state from its initiating
  control.
- 06 · R-Q543M — Read the stored resolved launch for later operations and preserve its meaning.
- 06 · R-CWSC0 — Direct agents resume by protocol, with no resume command or CLI placeholder.
- 06 · R-AZJV7 — Never persist or carry a bare process number across async work. Recheck its start identity.
- 06, 07 · R-D81RN — Treat the helm's session projection as a cache. The supervisor owns live state.
- 06 · R-X0VQ2 — Preserve useful reconnection, lifecycle and resume diagnostics without logging secrets.
- 06 · R-57JZH — Agent lifecycle verbs keep explicit targets.
- 06, 07 · R-MQNF3 — Preserve the escaped one-line lifecycle confirmation on success.
- 06 · R-9H18Q — Preserve confirmation and skip semantics for bulk Restart/Replace.
- 06 · R-F9K19 — Use the current captured conversation and the live run's ability to resume it.
- 06 · R-H4XZZ — Use only accepted explicit reports, including a direct agent's protocol report.
- 06 · R-12H9H — Use raw supervisor status for lifecycle guards, independent of the blocked display.
- 06 · R-QK3AE — Carry the stored launch shown on a Restart card and reject a mismatch before stopping.
- 06 · R-KQHJK — Pin and recheck the actual child as sweep root, including otherwise unmarked descendants.
- 06 · R-MQYER — Keep actual listing changes observable via existing hints.
- 06 · R-6JZWR — A new host connection takes over. Avoid displacing a runtime during preflight.
- 06 · R-AE47K — Read and adopt every older checkpoint, including format 1 and 2 goldens. Preserve those fixtures and
  give incompatible formats new numbers and goldens.
- 06 · R-KS6WW — Preserve direct host and runtime availability in terminal_missing.
- 06 · R-7NVTN — Stay within the existing approved agent-host reclaim and process controls.
- 07 · R-KJ5VF — Controls for the same target and operation share state and behavior, including any pending
  confirmation.
- 07 · R-3FF5Q — Publish pushed-state changes through the existing shared invalidation boundary.
- 07 · R-7P4ZT — Use the host and session pair. Identical bare IDs on different entries are independent.
- 07 · R-PR742 — The helm may retain only prior status for unknown, replacing the rest of the reply row normally.
- 07 · R-KPMHA — Preserve the normal UI projection of notifications, clear marks and read marks.
- 07 · R-X79PX — Credit actual prompt, answer, cancellation and clear input to the correct session. Mode and setting
  changes alone do not clear blocked.
- 07 · R-F9K19 — Evaluate the actual current restart offer, including a direct run known unable to resume.
- 07 · R-158VX — Keep protocol failure visible as Error even after process exit.
- 07 · R-PHAQ3 — Restart with publishes its replacement launch, snapshot and offer consistently.
- 07 · R-46B1R — Use the shared tab cells on Restart.
- 07 · R-YDVED — Return tabs in creation order excluding exited and gone tabs.
- 07 · R-86HKJ — Record the fresh Restart result before answering.
- 07 · R-TD4PH — Recording failure never reverses a successful mutation.
- 07 · R-B6P9Y — Drop writes under superseded routing claims.
- 07 · R-CP674 — Prevent older refresh results from erasing newer mutation results.
- 07 · R-BP4V9 — Derive the invocation and integration from the stored launch.
- 07 · R-8XQ6X — Use the published session activity timestamp.
- 07 · R-AY3K9 — Keep historical work-start keys without using old launch status.
- 07 · R-DDMCR — Use the current notification projection with at most ten entries and no private generation or kind
  fields.
- 07 · R-2S0ZX — Do not discard retained session notifications at Restart.
- 07 · R-FFRWB — A switch to an unrestricted protocol mode supplies the same run-scoped YOLO evidence as a definite
  footer.
- 07 · R-30RW7 — Preserve the explicit supervisor-restart exception for a saved unrestricted current mode. An actual
  Restart begins a new latch.
- 07 · R-CB51Q — Take the published screen_yolo flag as supplied. An omitted false value clears old evidence.
- 07 · R-E2H8W — Keep ordered window commands and apply their changes before the reply.
- 07 · R-RZT7J — A view opened during Restart sees its completion and reattachment.
- 07 · R-AVZ5E — Settle the acted-on session and attachment on reply.
- 07 · R-9V7NV — Show external session changes automatically.
- 07 · R-GB343 — The direct-agent main view and ordinary terminal tabs remain separate.
- 07 · R-5MTN3 — Keep a single shared definition for GUI and helm message shapes.
- 07 · R-C8037 — Scope sessions to host entry plus bare ID and keep public references qualified.
- 07 · R-E8PAW — Project replies using the captured registry entry even if removal won meanwhile.
- 07 · R-5T2HF — A direct agent's activity comes from its last protocol event with the established unknown-time
  fallback.
- 07 · R-0QZ1T — Preserve stable work-burst ordering and creation-time fallback.
- 07 · R-4NHYT — Use reply status and typed markers for decisions.
- 07 · R-JS9B1 — Different protocol versions exchange only the refusing greeting.
- 07 · R-5V0X2 — Do not add cross-version supervisor message shims or tests exercising obsolete protocols.
- 07 · R-6XCCZ — Keep collection pushes before command replies. Replies do not establish presentation.
- 07 · R-2VW0Z — Carry terminal availability through the cache.
- 07 · R-FGV3A — Leave listings free of capture sweeps and outcome commits.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 02 · R-HQJ57 in `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` (clause 1)

Current wording at planning

> The next start converges from both generations' launch records; only when the row's own generation has nothing does it
> take the newest earlier recorded host, passing over only hosts found gone (rules in detail).

Planned wording for this case

> For terminal hosts the next start takes the newest earlier recorded host only when the row's own generation has
> nothing, passing over only hosts found gone. For a directly integrated agent awaiting confirmation without an address,
> recover only a verified match for the current launch (R-1PMHJ).

#### PR 02 · R-HQJ57 in `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` (clause 2)

Current wording at planning

> An `agent_host` row gets no such convergence: a launching row with no address starts no runtime, and the agent hosts
> its launch records name are ended by the session's next Restart, which settles them first (R-BQ832), or by its Delete
> (R-BYFGV).

Planned wording for this case

> For a launching `agent_host` row without an address, reload and a keyed retry use the current launch record to recover
> and confirm a host whose tag matches the session and launch generation (R-1PMHJ). Never substitute an older run or
> repeat its input. An inconclusive check leaves recovery unresolved. A confirmed address restored after a definitive
> failure keeps its existing meaning. Other recorded hosts remain for Restart or Delete (R-BQ832, R-BYFGV).

#### PR 02 · R-T7E3N in `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (clause 1)

Current wording at planning

> which a restarted supervisor finds again.

Planned wording for this case

> which a restarted supervisor finds again, using the matching launch record for an agent host awaiting address
> confirmation (R-1PMHJ).

#### PR 02 · R-T7E3N in `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (clause 2)

Current wording at planning

> which a restarted supervisor finds again at the socket its session's row recorded (R-1PMHJ).

Planned wording for this case

> which a restarted supervisor finds again using the recorded address or, while confirmation is pending and the address
> is empty, the matching launch record (R-1PMHJ).

#### PR 02 · R-QQJMH in `crates/farhelm-supervisor/src/hosts/CONTRACT.md`

Current wording at planning

> A runtime finds its agent host at the socket its session's row recorded (R-1PMHJ), and only the startup reclaim scans
> the agent directory (R-45HRB).

Planned wording for this case

> A runtime finds its agent host by the recorded address or, while confirmation is pending and the address is empty, by
> the matching launch record (R-1PMHJ). Only the startup reclaim scans the agent directory (R-45HRB).

#### PR 02 · R-1PMHJ in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (clause 1)

Current wording at planning

> A supervisor that starts with an `agent_host` row, and owns the state directory, starts a runtime on the row's
> recorded socket

Planned wording for this case

> Only the state-directory owner adopts an `agent_host` run. Reload and a keyed retry use the confirmed socket or, for
> an unconfirmed launch, its matching launch record under R-HQJ57. Confirm the verified run and resume its runtime
> without repeating input

#### PR 02 · R-1PMHJ in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (clause 2)

Current wording at planning

> the socket the row recorded is the only one it connects to: agent hosts are never scanned for a session.

Planned wording for this case

> the confirmed socket identifies the run. If the address is empty, reload and a keyed retry use the session's recorded
> launch evidence under R-HQJ57. Verify the tag and generation before confirming the socket. Never choose a stale run on
> uncertain evidence, scan agent hosts for a session or repeat its prompt.

#### PR 03 · R-QNMRT in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

Current wording at planning

> A directly integrated agent's agent hosts are found only through its launch records: its runtime is closed first, and
> the agent socket directory is never scanned.

Planned wording for this case

> Before teardown, Delete checks every direct-agent launch record. It keeps the active runtime in place during those
> checks and retains verified connections to the other hosts through cleanup. It never scans the agent socket directory.

#### PR 03 · R-FYA95 in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (clause 1)

Current wording at planning

> After the sweep Delete ends every host at once: `Shutdown`, else the verified signal to the adopted process, never
> whatever now serves the socket.

Planned wording for this case

> After the sweep Delete ends terminal hosts together by `Shutdown` or a verified signal to the adopted process. It
> shuts down verified direct-agent hosts over their checked connections without a signal fallback. It never targets a
> replacement at the socket.

#### PR 03 · R-FYA95 in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (clause 2)

Current wording at planning

> A directly integrated agent's agent host has no adopted process to signal: Delete connects to it, checks that its tag
> names this session, and asks it to shut down over that connection, which hangs up the agent's process group.

Planned wording for this case

> Delete verifies direct-agent hosts before teardown without displacing the active runtime. After the sweep it asks each
> verified host to shut down over the checked connection, which hangs up the agent's process group. There is no signal
> fallback for an agent host.

#### PR 03 · R-1THJK in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

Current wording at planning

> A host with no adopted process is shut down over a new connection only when its tag names the session

Planned wording for this case

> A terminal host with no adopted process is shut down over a new connection only when its tag names the session.
> Direct-agent hosts use R-FYA95

#### PR 03 · R-JTD92 in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

Current wording at planning

> A recorded socket that does not answer usefully: guarded Delete refuses; unconditional Delete signals its known
> process without a sweep root; an unknown process refuses.

Planned wording for this case

> If a recorded terminal host gives no usable answer, guarded Delete refuses. Unconditional Delete signals its known
> process without a sweep root and refuses if the process is unknown. An unreadable agent host always makes Delete
> refuse (R-FYA95).

#### PR 03 · R-75GZX in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

Current wording at planning

> a recorded host that answers nothing gets the verified signal but gives no sweep root

Planned wording for this case

> a recorded terminal host that answers nothing can get the verified signal but gives no sweep root (R-JTD92). An
> unreadable agent host makes Delete refuse (R-FYA95)

#### PR 03 · R-BYFGV in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (clause 1)

Current wording at planning

> Delete closes the runtime, sweeps the processes, then ends every agent host the session's launch records name.

Planned wording for this case

> Delete checks every recorded run before teardown without displacing the active runtime. It sweeps the processes and
> ends the runtime and the verified agent hosts, retaining checked connections through shutdown.

#### PR 03 · R-BYFGV in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (clause 2)

Current wording at planning

> Delete must close the session's runtime before it ends the host, because ending one takes the host over through a new
> connection.

Planned wording for this case

> Preflight uses the active runtime for the host it holds. Keep each other verified agent-host connection for shutdown
> so Delete cannot act on a replacement at the same socket.

#### PR 03 · R-NNGTQ in `crates/farhelm-supervisor/src/hosts/CONTRACT.md`

Current wording at planning

> Exception: an unconditional Delete does not refuse; it ends the host instead (R-JTD92).

Planned wording for this case

> An unconditional Delete may end an unreadable terminal host under R-JTD92. A direct agent host with a foreign or
> unreadable tag stays untouched and Delete refuses (R-FYA95).

### Concern checks

- 01, 02, 04, 05, 07 · R-3BX7G — No. The plan adds no supervisor wire requirement.
- 01, 02, 04, 05 · R-6D400 — Yes. Host evidence, replay or adoption can involve earlier state. Read the terminal host
  SPEC and contract, agent host, supervisor hosts, terminal emulator, running-sessions and durability-and-upgrades. Keep
  old data readable and respect existing ownership.
- 01, 02, 05 · R-ZM4W8 — Yes. Recovery or stored state matters. Compare old and new readers, writes and defaults against
  both store contracts, settings-and-preferences and durability-and-upgrades. Keep independent old data intact.
- 01, 02 · R-QMPWJ — Yes. Check older live sessions against running-sessions, the terminal and agent host contracts,
  supervisor direct_agent and durability-and-upgrades. Missing evidence cannot authorize an action.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- All · No change to taught CLI commands or terminal input and output. Existing command and terminal contracts still
  apply.
- 01 · No new outbound service, credential flow, trust decision or destructive action. Keep existing authority limited
  to the intended target under the security and agent integration contracts.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 02, 03, 04, 05, 06, 07 · No new outbound service, credential flow, trust decision or destructive action. This covers
  existing actions and their preconditions under the consent and interaction rules.
- 03, 06 · R-3BX7G — Depends on the implementation. Resolve before choosing a representation. The supervisor must carry
  or enforce the relevant evidence. Check the protocol, grid, direct_agent and launch contracts, agent-relay,
  agent-credentials and durability-and-upgrades. Update affected fixtures and version incompatible changes.
- 03, 06 · R-6D400 — Depends on the implementation. Resolve before choosing a representation. Host evidence, replay or
  adoption can involve earlier state. Read the terminal host SPEC and contract, agent host, supervisor hosts, terminal
  emulator, running-sessions and durability-and-upgrades. Keep old data readable and respect existing ownership.
- 03, 04, 06, 07 · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains transient.
- 03, 04, 05, 06 · R-QMPWJ — Depends on the implementation. Resolve before choosing a representation. Check older live
  sessions against running-sessions, the terminal and agent host contracts, supervisor direct_agent and
  durability-and-upgrades. Missing evidence cannot authorize an action.
- 07 · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- 07 · R-QMPWJ — No earlier launch needs a retired path or a changed input.

## Release note

No release note needed.

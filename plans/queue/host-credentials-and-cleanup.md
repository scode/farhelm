# Protect host credentials and installations

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/host-credentials-and-cleanup` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Keep secrets on the intended machine, distinguish saving from delivery and refuse unsafe cleanup.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

## Stack in execution order

### PR 01 — Remove old Claude logins from hosts

`trailing-upgrade-leaves-claude-oauth-token-on-host.md` · Implementation and regression coverage

A recipe host may keep passing an old OAuth token to new sessions after upgrading and reconnecting. Confirmed in source.
An interrupted delivery can leave the previous Cleared record. Schema 107 resets only recorded subscriptions, so
unchanged Codex settings can skip the rewrite. Separately, failed cleanup of legacy Claude settings warns and retries
(R-5QXB1).

Refresh affected hosts once, explain when failed cleanup retries and leave existing Codex logins alone.

**Acceptance criteria**

Force one refresh for potentially affected hosts, including already upgraded ones. Test an unrecorded delivery. Clarify
retry timing in R-VRQS8 and user docs. Preserve Codex logins.

**Approach**

Reuse credential delivery's upgrade marker and reconciliation path for one refresh of potentially affected hosts. Use a
forward migration of the delivery stamp that reaches hosts already upgraded beyond schema 107. Leave unrelated
credentials alone. Exercise failed lookup, partial cleanup and eventual reconnection.

Update the upgrade caution in the Tensorlake sandboxes guide. Failed lookup preserves the shared file. Retain the
separate retry for previously marked settings and leave unmarked settings alone.

Start with `crates/farhelm-helm/src/store.rs`, `crates/farhelm-helm/src/provisioning/credential_delivery.rs`,
`crates/farhelm-supervisor/src/service/core/host_launch.rs`, `crates/farhelm-helm/src/credentials/CONTRACT.md`,
`CONTRACT/sessions-restart.md`, `CONTRACT/environments-credentials.md`.

### PR 02 — Which machines may use the Podman exception

`trailing-podman-trust-stance-widened-to-all-hosts.md` · Specification only

Farhelm checks that a container host still reaches the expected account. A broader exception could lead reviewers to
accept sending credentials to a wrong SSH host or sandbox. Confirmed wording. R-4H1R8 extends its exception beyond
Podman. Its summary and the original wording discuss Podman places. No broader decision surfaced. R-569FE and R-BN9KY
still govern remote hosts.

Keep that exception specific to Podman. Leave the separate rule for editing SSH settings during a connection alone.

**Acceptance criteria**

Limit R-4H1R8 to Podman place checks. Preserve R-0T985's existing exception for concurrent SSH configuration edits.

**Approach**

Narrow the Podman exception in place.

Start with `crates/farhelm-helm/src/environment/INTERNALS.md`, `CONTRACT/global.md`.

### PR 03 — The secret in the session launch file

`trailing-launch-spec-summary-denies-bearer-token.md` · Specification only

A reader could treat a session's launch file as safe to print or copy because the launch rules say it carries no bearer
token. Confirmed. The supervisor writes the session token into the private file and passes it to the child (R-SSCZG,
R-FXNS8). R-1N0VC lost the provider credential context of the original rule.

Say which secret is present and warn readers to keep the file private.

**Acceptance criteria**

Narrow R-1N0VC's summary and detail to managed provider credentials and flag the session token explicitly so readers
keep the file private.

**Approach**

Correct the launch file description in place.

Start with `crates/farhelm-supervisor/src/launch/INTERNALS.md`, `crates/farhelm-supervisor/src/launch.rs`.

### PR 04 — Protect mounted drives during Mac uninstall

`trailing-mac-uninstall-mount-guard-off-when-mount-fails.md` · Implementation and regression coverage

When uninstalling from a remote Mac, a failed mount listing can let removal delete files on a volume mounted inside
Farhelm's installation folder. Confirmed. Planning, confirmation and final removal use the same Mac check. It reports
success with no mounts on failure, even with partial output. R-KKKEH describes this only in detail. A test requires it.

Stop uninstall when that check fails, as on Linux. Leave the separate handling of ambiguous folder names alone.

**Acceptance criteria**

Require refusal on a failed listing in R-KKKEH, as Linux does under R-2JS9V. Test both stages and retain separate
handling for ambiguous names.

**Approach**

Check the mount command's exit before consuming output at both Mac cleanup stages.

Use the remote host uninstall path in `crates/farhelm-helm/src/provisioning/macos.rs`. Replace the failed-read success
expectation, check partial output on failure and update the rule's test reference. Keep planning, confirmation and final
removal consistent.

Start with `crates/farhelm-helm/src/provisioning/CONTRACT.md`.

### PR 05 — Forwarded ports on old SSH connections

`trailing-reused-ssh-master-port-forwards-reason-unstated.md` · Specification only

Reopening within a minute can reuse an old SSH connection. Its existing port forwards persist until it closes,
potentially much longer than a minute. Confirmed omission. R-X13TX labels reuse accepted but only ssh.rs explains the
socket length tradeoff. New connections disable forwarding. That protection shipped in v0.22.0, before the v0.23.0
upgrade floor (R-Q1FGJ).

Explain which upgrades could do this and why Farhelm kept the same connection name. New connections already disable this
feature.

**Acceptance criteria**

Explain in R-X13TX that renaming the socket would permanently consume another path character, and qualify which old
connections could carry forwards.

**Approach**

Explain the SSH connection name compromise in place.

Start with `CONTRACT/security.md`, `crates/farhelm-helm/src/ssh.rs`.

### PR 06 — Keep credentials off a replacement machine

`trailing-ssh-creds-adopt-races-save.md` · Implementation and regression coverage

After the app reconnects, adopting a new SSH host identity can overlap a save still running on the helm. The new machine
can receive tokens chosen for the old one. Confirmed by inspection. R-17MA0 orders commands within one connection. Adopt
skips the lock used by Save, which checks only the host entry. A late commit can undo the reset. A late cache update
alone cannot send tokens because delivery rereads the database.

Check which machine you chose when saving. Reject the old save if that machine has changed.

**Acceptance criteria**

Clarify R-M6FBY and R-KRECB. Serialize adoption with saves and reject choices for a superseded identity, preserving
R-NQMYN and R-MXNY1 in either order.

**Approach**

Bind saves to the host identity seen in settings and verify it in the same serialized write as adoption. Carry the
displayed installation identity from the start of editing through the transaction. A host entry can keep its ID when its
machine changes.

Serialize registry and cache publication with adoption and compare the observed identity, including absence. An omitted
guard cannot authorize an unchecked save. Keep network delivery outside the lock.

Start with `crates/farhelm-helm/src/manager.rs`, `crates/farhelm-helm/src/hosts.rs`,
`crates/farhelm-helm/src/provisioning/credential_delivery.rs`.

### PR 07 — Keep credential withdrawals after power loss

`trailing-ssh-creds-save-not-full-sync.md` · Implementation and regression coverage

After you remove a token from an SSH host, a power loss on the helm machine can restore that assignment. Rotating the
token later can send the new value there. Confirmed by inspection. The helm saves the selection with SQLite’s normal WAL
settings. R-ZVRRD accepts losing recent commits on power loss. R-7D4YH protects specific trust revocations but omits
these assignments. An app crash alone preserves them.

Wait for the same disk write guarantee used when removing a host before confirming the change.

**Acceptance criteria**

Include SSH credential saves in R-7D4YH. Require and test full synchronization before acknowledgement, retaining the Mac
drive-cache limit in R-0MBZD.

**Approach**

Use the host removal transaction's synchronization setting for these writes.

Start with `crates/farhelm-helm/src/store.rs`, `crates/farhelm-helm/src/store/CONTRACT.md`.

### PR 08 — Distinguish saved credentials from delivered credentials

`trailing-ssh-creds-reconnect-false-sent.md` · Implementation and regression coverage

If an SSH host reconnects during Save credentials and rejects the change, Host settings can still say it was sent.
Confirmed by inspection. Skipped, cancelled and successful deliveries return the same result. The app infers success
from a later Connected status, as R-KRECB and R-VJ0D4 prescribe. It ignores the separate warning. R-WTKZZ requires
reporting failure.

Report saving and delivery separately. Say “sent” only for a confirmed delivery.

**Acceptance criteria**

Change R-KRECB and R-VJ0D4 to report delivery explicitly. Test failed reconnects and reserve “sent” for confirmed
delivery.

**Approach**

Carry the actual delivery result through the existing save response to settings. Build on the credential save contract
after the host identity check lands. Preserve late-delivery warning behavior.

Propagate the outcome of this selection only. Cancellation, no lease, replacement or a timeout cannot count as positive
evidence. Preserve bounded replies and late warnings.

Use the existing controls and layout. The example below illustrates the agreed information and placement.

```text
Host settings   /   Credentials
Saved. The host hasn’t confirmed delivery.
```

Start with `crates/farhelm-helm/src/hosts.rs`, `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs`,
`crates/farhelm-helm/src/provisioning/credential_delivery.rs`, `crates/farhelm-proto/src/gui_api/CONTRACT.md`.

Reuse the work from PR 06.

### PR 09 — Retry cleanup when taking over a host

`trailing-ssh-creds-takeover-settle-not-retried.md` · Implementation and regression coverage

If credential cleanup fails or times out during Take over, later connections can keep using the previous helm’s files
without warning. Confirmed. The helm clears its retry flag whenever cleanup returns, even on failure. R-VFXDK allows a
bounded attempt. R-QXX9C accepts logging alone locally. On managed hosts stale delivery records can suppress further
writes and the warnings expected under R-WTKZZ and R-JP9V3.

Retry on later connections while the helm runs. Show a warning for managed hosts until cleanup succeeds. Keep local
failures in the log.

**Acceptance criteria**

Require retry on reconnect in R-VFXDK and R-QXX9C while the helm runs. Keep local failures log-only and warn on managed
hosts until reconciled.

**Approach**

Keep unsettled takeover cleanup in existing connection state and retry during existing reconnect work.

Keep the obligation through connection-worker replacement. A skipped write or old stamp cannot clear the warning.
Preserve bounded pre-lease work and do not reuse an approval.

Use the existing controls and layout. The example below illustrates the agreed information and placement.

```text
Host details   /   Credentials
Couldn’t finish removing previous credentials. Farhelm will try again on reconnect.
```

Start with `crates/farhelm-helm/src/manager.rs`, `crates/farhelm-helm/src/credentials/CONTRACT.md`,
`CONTRACT/environments-credentials.md`, `crates/farhelm-helm/src/provisioning/credential_delivery.rs`.

### Validation

For each code change, verify the reported failure and a neighboring valid action with focused regression coverage. Reuse
existing tests where they demonstrate the behavior. The paths above identify evidence, not mandatory edits. Choose
checks per root AGENTS.md, “Tests and validation”, `.agents/validation.md` and `.agents/test-evidence.md`.

For specification-only outcomes, change only the specification and outcome bookkeeping. Check wording against the
existing implementation and related rules. Verify formatting and run `python3 -B scripts/spec-for check`. Skip runtime
tests for these PRs. Block if the decision would require a behavior change.

## Scope changes and blocking

For every code fix in this stack, if execution reveals significant complexity the plan didn’t anticipate, block this
plan through `queue block`. Name the affected outcome, the requirement causing the complexity, why the simpler approach
fails and what decision is needed. Continue the drain with other eligible plans. Judge actual complexity. There is no
line-count gate.

Work unattended. Decide routine forks within the agreed scope and log them. Remove unnecessary machinery. A material
expansion, waived guarantee, missing required behavior or decision reserved for the maintainer without an agreed
fallback goes through step 10 of `plans/.agents/executing.md`. Push consistent work under step 9. Explain the tradeoff,
get the required cold read, push the records, use
`queue block host-credentials-and-cleanup --claim <id> --question <file>` and close under step 12. In a drain, continue
with other eligible plans. Never ask in conversation, even to offer optional work. Put things to know and possible
follow-ups in the report. A review or log entry cannot authorize a change. If scope shrinks, remove the excluded work
and its gates.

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
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-host-credentials-and-cleanup-watchdog.json`
in the executing checkout's parent directory, outside records. Log the handles, delivery method, watched paths and
status location and keep them in handoffs. Reconcile an earlier fresh heartbeat by stopping the recorded monitors
through their handles or the verified sampler pid before starting yours. Ignore other sessions' callbacks.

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
outcome one commit and one draft PR. Use `plan/host-credentials-and-cleanup/<nn>-<short-name>` with the two-digit number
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

- 01, 04, 06, 07, 08, 09 · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful.
  Preserve the narrow local log-only exception.
- All · R-BN9KY — Remote messages and agent text are untrusted. Preserve redaction and prevent unauthorized execution or
  secret delivery.
- 01, 02, 03, 05, 06, 07, 08, 09 · R-48XTJ — Keep any harness or provider decisions in exhaustive dispatch at the
  designated owners.
- 01, 06, 07, 08, 09 · R-RVEBF — Update materialized database representations together in one transaction.
- 01, 03, 06, 08, 09 · R-RCF9H — No storage or delivery of vendor subscription or OAuth credentials. Keep the human
  approval requirement.
- 01, 09 · R-7NVTN — Use existing recovery and ownership mechanisms. New startup reclamation or process ownership
  markers require specific approval.
- 01, 06, 08, 09 · R-CZ971 — Resolve current saved credential values from the selected names.
- 01, 03, 09 · R-MQEMM — Read private launch credentials afresh per new process, tab and Restart.
- 01, 06, 08, 09 · R-GGTZ5 — Credential changes leave running process environments alone.
- 01, 06, 08, 09 · R-D20J7 — None removes the agent's Farhelm-managed entries.
- 01, 08, 09 · R-JGYNP — A failed agent credential lookup preserves both agents' shared file and warns per affected
  agent. GitHub remains independent.
- 01, 06, 07, 08, 09 · R-42X20 — Keep removal best effort, preserve connected pushes and next-connection reconciliation,
  and do not promise cleanup of unreachable former hosts.
- 01, 03, 06, 07, 08, 09 · R-52Y2H — Never return saved catalog tokens and deliver them only to the selected hosts'
  private state.
- 01, 03, 06, 08, 09 · R-4Z3DG — Never extract credentials from agent configuration, log them, proxy them or pass them
  on command lines.
- 01, 03, 09 · R-T0N58 — Preserve unstamped Codex settings and user-owned authentication.
- 01, 09 · R-CVCVV — Run Tensorlake delivery before usability and at token replacement with private uploads.
- 01, 09 · R-CEJ97 — Keep container delivery on the ordinary in-container paths.
- 01, 06, 07, 08, 09 · R-TD045 — Keep credential diagnostics, secrets and request bodies out of logs and unsafe error
  responses.
- 01, 06, 08, 09 · R-HK5RP — Keep normal connection reconciliation, first-pass removal and nonfatal warnings.
- 01, 06, 08, 09 · R-0FYHC — Commit per-file stamps only for known results, retry unknown slots, preserve ordering and
  lease replacement rules.
- 01, 06, 08, 09 · R-HR7TV — Fence delivery record access by entry identity and row kind.
- 01, 06, 08, 09 · R-MPQRS — Serialize delivery per host through completion of noncancellable record writes.
- 01, 09 · R-2TAVV — Cover environment delivery records for both providers.
- 01, 09 · R-QCJBG — Keep connection-scoped credential and tunnel leases.
- 01, 09 · R-64NN4 — Reconcile changed or unknown slots once, preserving successful slots and avoiding repeat work on
  unchanged reconnects.
- 01, 09 · R-JP9V3 — Keep managed hosts usable and show sanitized warnings until the next connection or applicable
  replacement succeeds. No periodic retry.
- 01, 08, 09 · R-B3HPR — Invalidate the host feed and show delivery warnings in host details, rail and attention group.
- 01, 08, 09 · R-6X9Q3 — Order delivery warnings by attempt so old timeouts cannot replace new results.
- 01 · R-Q6YPE — Keep the legacy cleanup and launch-file stamps distinct.
- 01 · R-NKVFJ — A failed launch lookup leaves both agents' file, stamps and settings intact, warns by agent and permits
  GitHub delivery.
- 01 · R-Q15H7 — Use only authorized legacy cleanup stamps and leave unstamped Codex settings alone.
- 01 · R-CN0ND — Do not modify vendor settings without a legacy stamp.
- 01 · R-5QXB1 — Keep failed legacy cleanup pending with the affected agent named and let unaffected slots proceed.
- 01 · R-9VSKP — Keep the accepted unrecorded Claude settings-write gap separate from the managed launch file.
- 01 · R-DVCKE — Preserve the narrow early Tensorlake no-record settings exception.
- 01 · R-FXK33 — Reconcile the shared launch environment before GitHub.
- 01 · R-R87KW — Migration stays database-only and atomic or repeatable.
- 01, 06, 07, 08, 09 · R-KYHFQ — Preserve ordinary SSH choice semantics, adoption's atomic reset and the distinction
  between state-file and home-file stamps.
- 01, 03 · R-A9FF3 — Retain private launch and credential files and private socket directories.
- 01 · R-7J8AC — Do not lose ordinary persisted data as a side effect of a compatibility change.
- 01 · R-S6GA7 — The server owns accepted mutations through completion even if the requesting connection goes away.
- 01, 07 · R-PKF9T — The owning helm retains credential and approval policy. A takeover changes the owner for the whole
  host.
- 01, 07 · R-KT45S — A supervisor's own authority stops at its host. A remote report alone authorizes no wider effect.
- 01, 04, 06, 07, 08, 09 · R-CZJE4 — Keep ordinary failures local to the affected host or session.
- 01, 06, 07, 08, 09 · R-N7GHQ — Do not stall terminals, status, listing, host removal or other hosts behind slow work.
- 01, 06, 07, 08, 09 · R-AHFM9 — Operations on one host do not block other hosts.
- 01, 06, 07, 08, 09 · R-09A25 — Host removal must answer promptly, even if only to say busy.
- 01 · R-3TB7V — Only a prior delivery stamp permits removal of the three legacy Claude settings keys.
- 01 · R-XM628 — Only the earlier endpoint stamp permits the one-time Codex settings cleanup. Preserve unrelated
  settings and sign-in.
- 01, 03, 06, 07, 08, 09 · R-QRTWV — Keep the optional Codex bearer private and available to new sessions and tabs
  through the credential file.
- 01, 03, 06, 07, 08, 09 · R-Q5FB2 — Keep the private 0600 atomic replacement and 1 MiB bound for agent credentials.
- 01, 03, 06, 08, 09 · R-ZCNA5 — Use the fixed Claude and Codex endpoint environment names.
- 01 · R-WPGZ2 — Wait for protocol 87 or later before sending the extended credential file. Do not overwrite a combined
  file in early setup.
- 01, 06, 08, 09 · R-5XH5Y — Remove the owned agent-credentials file on an empty snapshot.
- 01, 03, 09 · R-ZVWEX — Managed endpoint credentials still enter at spawn, including Restart and tabs.
- 01, 03 · R-SQYV8 — Each spawn reads one agent-credentials snapshot.
- 01 · R-FXQYA — Missing snapshots leave ordinary environment intact. Malformed snapshots fail with fixed diagnostics.
- 01, 06, 08, 09 · R-JPHQX — Show Credentials not delivered on affected SSH and environment hosts, with Details.
- 01, 06, 08, 09 · R-EQYJ5 — Use the existing attention problem row for managed hosts' delivery failures.
- 01, 08, 09 · R-2CZJV — Preserve attention precedence for sign-in, active work, problems and available updates.
- 01 · R-T1DS6 — Keep removed token and subscription names refused at decode.
- 01, 06, 08, 09 · R-X0VQ2 — Preserve useful reconnection, lifecycle and resume diagnostics without logging secrets.
- 01, 04, 06, 08, 09 · R-2N1JJ — Keep waits local to the affected host and avoid extra machinery for slowness alone.
- 01 · R-17FTZ — Keep the compare and single remerge before replacing settings.
- 01 · R-9MA1H — Retain the 1 MiB settings read limit.
- 01 · R-FZ8NX — Treat stored-state compatibility independently from protocol changes.
- 01 · R-26B5T — On ordinary SSH hosts only CredentialFileSynced proves application. Handle behind and replaced
  explicitly.
- 01 · R-4FXJF — Use declared helm connections, slot order and later-connection fencing. Keep fixed diagnostics and
  private atomic writes.
- 01 · R-YRX91 — Keep slot-specific limits and order, no arbitrary path or secret in diagnostics.
- 01, 06, 08, 09 · R-231M2 — Use the established credential transport for each host kind.
- 01 · R-VDBMV — Take connection state and live client together.
- 01, 07 · R-GNCXH — Forget retained runtime state and warnings on removal or adoption.
- 02, 04, 06 · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never waives
  specific remote-host safeguards.
- 02, 03 · R-0T985 — Keep account boundaries, accidental guards and the existing concurrent SSH configuration exception.
- 02, 06, 09 · R-KT45S — Treat authority beyond the reporting host as limited to the existing grants.
- 02 · R-EC0HD — Reject new Podman work on a conflicting machine, account or installation, retaining existing routes as
  specified.
- 02 · R-A4AXM — Recorded container cleanup still requires the original machine and account if an SSH alias changes.
- 02 · R-VJVZW — Verify recorded machine and account on the connection doing container creation.
- 02 · R-KWVGX — Verify recorded identity and absence before forgetting a container.
- 02 · R-8HYVR — An unverifiable place leaves status unanswered.
- 02 · R-S51VJ — Keep the older absence check for containers without recorded host identity.
- 02 · R-420ZY — Preserve the Podman limitation that private input may reach the answering route before proof.
- 02 · R-5AQEC — Keep required Podman identity checks in the shell running the command.
- 02 · R-8F68G — Preserve the three listed cached-check exceptions.
- 02, 06, 09 · R-HHDYN — No host can compromise the helm or another host's security or data.
- 02, 05, 06, 09 · R-9TEP1 — Preserve the existing SSH transport and routing.
- 02 · R-PKF9T — Keep policy with the sole owning helm, including across takeover.
- 02 · R-RCF9H — Never deliver vendor subscription or OAuth credentials. Refresh via supported choices only.
- 02 · R-YVY2M — Keep Podman-specific policy at its provider boundary.
- 03 · R-YR3Z7 — Keep GitHub tokens out of launches and command lines.
- 03 · R-7TQEK — Keep the GitHub token out of launch descriptions, host argv and the host environment.
- 03 · R-SSCZG — The private spec carries the session credential and can carry a prompt whose digest alone is stored in
  the row.
- 03 · R-FXNS8 — The per-session token authenticates session requests and belongs in the session's spawn environment.
- 03 · R-QH4C2 — The session token authenticates the asking session and dies with it.
- 03 · R-2CQ24 — Keep private paths and files appropriately restricted.
- 03, 04 · R-KT45S — A supervisor has no authority beyond its own host except for the specific approved grants.
- 03 · R-Y06B7 — The supervisor owns its agents, processes and session state independently of the helm.
- 03 · R-PR8CE — The launch spec is supervisor-private, outside the session-held surface.
- 03 · R-TSAJ6 — Only the child spec carries credentials. Keep the host environment empty.
- 03 · R-SNEXS — Private records follow their own migration rules and are separate from the compatibility surface a
  running session holds.
- 04, 06, 07, 08, 09 · R-S6GA7 — Accepted mutations remain server-owned through client loss. Unsent prompts are distinct
  from accepted work.
- 04 · R-GKP1N — Retain uninstall's home alias exception and refusal of layouts that cannot be distinguished safely.
- 04 · R-D9RM5 — Plan the remote uninstall, preserve the data directory and require confirmation before changes.
- 04 · R-X4H7J — Retain the existing connectivity, installation ownership and lib symlink refusals.
- 04 · R-RZVT2 — Uninstall refusal must still point to removing the host from the list.
- 04 · R-C8FF5 — Keep a partially uninstalled host for retry and preserve the offline retry restrictions.
- 04, 06, 07, 08 · R-MBSGY — Keep the 20 s host reply bound. A late delivery continues after the save, with any late
  failure in the host warning.
- 04 · R-2JS9V — Leave Linux mountinfo failure refusal unchanged.
- 04 · R-3ZEX9 — Recheck the same uninstall plan under the lock at confirmation.
- 04 · R-KZKK4 — Keep Mac service and host shutdown before library removal and host removal last.
- 04 · R-HGJ51 — Retain partial uninstall progress for retry.
- 04 · R-790N1 — Forget a host only after successful uninstall.
- 04 · R-YWXCQ — Preserve symlink refusals at inspection and removal.
- 04 · R-PTQC6 — Use the frozen uninstall paths.
- 04 · R-F8F56 — Keep same-file checks for normalized paths.
- 04 · R-2TYD7 — Propagate command failure through the tagged remote status result.
- 04, 08 · R-9TEP1 — Keep remote supervisor and provisioning traffic on the configured SSH transport.
- 04 · R-TXR86 — Require a successful remote check result even if SSH reports success.
- 04 · R-JWNW2 — Remote uninstall must not mutate unrelated host configuration.
- 04 · R-5SQ6A — Keep remote Mac refusal when a desktop app is installed.
- 04 · R-8P7CR — Validate the loaded launchd job against the planned plist before stopping it.
- 04 · R-7YS6V — Keep remote Mac uninstall separate from local uninstall.
- 05 · R-6HYTC — Retain the macOS socket-length fallback and its interactive sign-in limitation.
- 05 · R-07TAA — New SSH invocations continue overriding forwarding and remote command settings.
- 05 · R-0NXFM — Keep separate supervisor and provisioning master paths.
- 05 · R-G3SZD — Each master decides socket fit independently. Preserve unshared fallback.
- 05 · R-S63TE — Keep the two SSH connection roles and reuse behavior.
- 05 · R-VE1SC — Keep the system socket length limit and unshared fallback.
- 05 · R-Q1FGJ — Retain the v0.23.0 floor when explaining historical connection reuse.
- 05, 06, 09 · R-7RVP9 — Localhost tunnels use the established helm-to-supervisor link, not a new forwarding path.
- 05 · R-R70J7 — New SSH connections disable forwarding and override commands.
- 05 · R-4R937 — Use the existing upgrade floor.
- 06, 08, 09 · R-PKF9T — The owning helm controls host settings and permissions. Take over transfers whole-host
  ownership.
- 06, 08, 09 · R-26B5T — Only the matching sync reply confirms a write. Keep ordering, replacement and failure distinct
  and secret-free.
- 06, 08, 09 · R-VDBMV — Read live client and connection state together. Neither proves an earlier write succeeded.
- 06, 08, 09 · R-RMEXQ — Withdrawn connections close even with outstanding handles.
- 06, 08, 09 · R-Y967T — Retiring a connection must not cancel an accepted mutation.
- 06 · R-NCM7A — Adoption retains the registry UUID, independently of supervisor identity.
- 06 · R-B3258 — Adoption remains an explicit user compare-and-swap.
- 06 · R-3XSY1 — Refuse adoption of a different identity from the one shown.
- 06 · R-JPS6M — The install identity may be unknown until first contact.
- 06 · R-W3F3H — Never silently replace an existing installation identity on contact.
- 06 · R-PHTF0 — Resolve identity uniqueness inside the write transaction.
- 06 · R-S5F87 — Keep identity writes conditional on the dialed configuration at commit.
- 06, 07, 08, 09 · R-WTKZZ — Preserve the explicit ordinary SSH save, private state delivery, 20 s push and nonfatal
  warning in details, rail and attention list.
- 06, 08, 09 · R-GNY02 — Remove only Farhelm's managed GitHub file when clearing a choice.
- 06 · R-KNJ10 — A re-added host has a different UUID. Retarget and adoption keep the entry.
- 06, 07, 08 · R-97TAW — Retain router ownership for authenticated mutations before parsing.
- 06, 07, 08 · R-448M9 — Use existing router ownership without a second whole-handler task.
- 06, 08, 09 · R-3FF5Q — Publish pushed-state changes through the existing shared invalidation boundary.
- 06, 08 · R-JC44E — Bound ordinary host waits, preserving existing accepted operations.
- 06 · R-NQMYN — Adoption resets credential choices, stamps and warnings as well as all five permissions.
- 06 · R-MXNY1 — Keep operations tied to the logical host except the existing named exceptions, including SSH credential
  choices.
- 06 · R-T9NMW — Changing destination alone retains host settings.
- 06 · R-25TBR — Adoption still releases an unused Podman claim and invalidates old checks before publication.
- 06, 07, 08 · R-3W8WF — Validate selected names and kinds in the same immediate write transaction.
- 06, 07, 08 · R-KZ4DG — Commit and push remain owned across an HTTP disconnect.
- 06, 07, 08 · R-VGMBW — Bound delivery from handler start and report late delivery without undoing a committed save.
- 06, 07, 08 · R-G8CKR — Host credentials stay limited to ordinary SSH entries.
- 06, 07, 08, 09 · R-VWMFB — Publish saved selection in commit order and reread stored choices under delivery
  serialization.
- 06, 09 · R-GNCXH — Forget retained runtime state and warnings on removal or adoption before publication.
- 06, 07, 08 · R-FBY6W — Keep only metadata in live selections and delivery records.
- 06, 07, 08, 09 · R-D81RN — The helm owns host registration and cached views. The supervisor is authoritative for live
  runs.
- 06 · R-0T985 — Preserve same-account limits, simple identity checks and the existing exception for deliberate SSH
  reconfiguration during use.
- 06, 08, 09 · R-EAJ19 — Install or remove only the managed GitHub slot atomically, using the existing transport.
- 06, 08, 09 · R-4FXJF — Preserve the declared-helm connection fence, per-slot increasing order, fixed errors and
  durable private file operations.
- 06, 09 · R-J9RA4 — Preserve known identity and approved takeover revision checks.
- 06, 08, 09 · R-QRXHP — Reconnect overlap must preserve distinct per-connection state and authority.
- 06, 08 · R-E2H8W — Keep ordered window commands and apply their changes before the reply.
- 06, 08 · R-YDC47 — Work the helm already accepted continues through a reset.
- 06, 08 · R-KD04V — A whole UI reset drops unsaved state without replay.
- 06, 08 · R-ZAXXN — Report failed saves, restore authoritative values and retain editable drafts where specified.
- 06, 08 · R-9VCZC — Do not automatically replay a failed GUI save.
- 06, 08 · R-F8C4B — Use the existing owners of focus, layers, questions, work, controls, time and host text.
- 06, 08 · R-T2TN6 — Verify GUI behavior without manual interaction.
- 06, 08 · R-T7BJX — For in-process tests flush outside updates and render before querying.
- 06, 08 · R-5MTN3 — Keep a single shared definition for GUI and helm message shapes.
- 06, 08, 09 · R-YRX91 — Honor the two exact slots, redaction, file limits and ordering. Only a successful matching
  receipt proves a slot was synchronized.
- 06, 08, 09 · R-SJNQK — Only the declared owning host connection can send managed credential files.
- 06, 08 · R-43VDK — The embedded window and helm have no version hello. Use the existing action decoder boundary.
- 06, 08 · R-17MA0 — Keep command ordering within one window connection. It supplies no serialization across resets.
- 06, 08 · R-67WK1 — Preserve touched choices across pushes without retargeting them to a different installation.
- 06, 08 · R-P63VN — Keep full credential selection replacement semantics.
- 06, 08 · R-XMES4 — Save through the operation store with the existing resource key.
- 06, 08 · R-68T9A — Report a failed save and never silently retry or present it as saved.
- 06, 08 · R-7P3DR — Busy Save keeps its focus and tab position and ignores presses.
- 06, 08 · R-RY5HT — Keep a single outstanding save per host key.
- 06, 08 · R-4NHYT — Use reply status and typed markers for decisions.
- 06 · R-DRQ71 — Keep checks specific to the affected operations. Avoid a generic server precondition protocol.
- 06 · R-DT3YT — Bind the action to the shown target, skip preference and command-determining state from its initiating
  control.
- 06 · R-TS3VJ — Use the existing presentation signal. A newly drawn frame alone cannot establish that a user saw an
  action.
- 06 · R-2TZ5M — Live state may refuse the shown action, never substitute a different one.
- 06 · R-PFA82 — Bind callbacks, workers and transient state to one UI session. Reset drops them before the new
  snapshot.
- 06, 08 · R-CWTPV — Keep the whole accepted operation on the server task across waits.
- 06, 08, 09 · R-FZTH7 — Only delivery manages its record at runtime except adoption's stamp removal.
- 06 · R-XVWGW — Use newest live leased client. Preserve registration before awaits.
- 06 · R-B4ZQZ — Lease cancellation fences obsolete generations.
- 06, 08 · R-6XCCZ — Keep collection pushes before command replies. Replies do not establish presentation.
- 06, 07, 08, 09 · R-T1DS6 — Continue refusing the retired login types.
- 06, 08 · R-C5M7F — Keep pickers on the metadata-only catalog.
- 06 · R-G9KB0 — Use the target, consent and preconditions of the presented frame, or ignore the input.
- 06, 08 · R-RBT5F — A refresh preserves text, caret and focus.
- 06, 07 · R-JGYNP — Preserve both agents’ last launch credentials on either lookup failure and warn per affected agent.
- 06, 07, 08, 09 · R-NKVFJ — On lookup failure preserve both launch stamps, combined file and legacy settings. Continue
  GitHub.
- 06, 07 · R-6X9Q3 — An old timeout cannot replace a newer delivery result.
- 06, 07 · R-B3HPR — Refresh host details, rail and attention grouping on warning changes.
- 06, 07, 08, 09 · R-WPGZ2 — Only deliver combined credentials after a compatible supervisor connects.
- 06, 07 · R-T15QW — Only report failures relevant to the selected slots.
- 06, 08, 09 · R-S8F1D — No cleanup of unreachable former hosts.
- 07 · R-10W5P — Preserve ordinary registry durability and its power-loss limitation outside the specific stronger
  writes.
- 07 · R-M6FBY — Perform save under the host write lock and deliver after releasing it. Failure leaves choices saved.
- 07 · R-ZVRRD — Keep ordinary read-write sync policy and exceptions outside credential saves.
- 07 · R-0MBZD — Retain the macOS drive-cache limit.
- 07 · R-RCF9H — Do not accept or ship vendor OAuth or subscription credentials. Cleanup of old deliveries is no
  authorization to reintroduce them.
- 07 · R-17MA0 — Retain ordering within each UI connection without assuming it protects overlapping ones.
- 07 · R-CWTPV — Keep accepted multi-step operations server-owned throughout.
- 07 · R-4Z3DG — Keep secrets out of logs, arguments and agent configuration reads.
- 07 · R-CZ971 — Use current catalog values when delivering named choices.
- 07 · R-GGTZ5 — Credential changes leave running processes alone.
- 07 · R-HK5RP — Keep connection reconciliation, including unconfigured SSH hosts, and nonfatal warnings.
- 07 · R-FZTH7 — Keep delivery record access in credential delivery, except the existing adoption reset. Specify a
  migration exception if needed.
- 07 · R-EQYJ5 — Undelivered credentials count in host attention.
- 07 · R-5XH5Y — Unlink the owned file for an empty launch snapshot.
- 07 · R-XVWGW — Hold the connection lease across service and use its newest live client.
- 07 · R-B4ZQZ — A dropped generation cannot authorize a push onto a later one.
- 07 · R-26B5T — Only the applied supervisor reply acknowledges content. Handle replaced, behind and refusal distinctly.
- 07 · R-4FXJF — Preserve connection and order fences per credential slot, private fixed errors and durable application.
- 07 · R-43VDK — UI and embedded helm share the same build. No additional handshake.
- 07 · R-ZAXXN — Report failed saves and respect each editor's rule for keeping or reverting a draft.
- 07 · R-9VCZC — The GUI never retries a failed save automatically.
- 07 · R-68T9A — A failed save is never treated as saved.
- 08, 09 · R-H1KS5 — Keep one connection actor per registry entry.
- 08, 09 · R-XVWGW — Use the newest live lease, preserving cancellation before parking.
- 08, 09 · R-B4ZQZ — A later lease cannot revive a cancelled delivery.
- 08, 09 · R-MWEF5 — Skipped pushes do not supersede a connect-hook failure.
- 08 · R-KT45S — A remote connection cannot authorize another host's credential choices.
- 08, 09 · R-R73TB — Distinguish a delivery, lookup or ownership error from failure of the operation at another layer.
- 08 · R-GNCXH — Discard old delivery state at adoption and removal.
- 08, 09 · R-T15QW — Report only relevant delivery failures.
- 08 · R-KJ5VF — All ways to invoke the same action on a target share state and semantics.
- 09 · R-T95MM — Take over remains an explicit ownership transfer and attempts local credential removal.
- 09 · R-2VEEA — Use the existing shared delivery implementation and the correct host transport.
- 09 · R-Q8FVZ — Retry cleanup without spending takeover approval on a later owner.
- 09 · R-FCR49 — Takeover and link registration stay serialized. Old-owner links retire before new routing.
- 09 · R-FXQYA — Leave an absent snapshot alone and refuse a malformed one with fixed diagnostics.
- 09 · R-SDPP7 — A fixed amount of per-host retry state is acceptable.
- 09 · R-X6A8E — Keep admission ahead of credential reconciliation.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 01 · R-VRQS8 in `CONTRACT/environments-credentials.md`

Current wording at planning

> Upgrading drops saved Claude and Codex login entries and strips them from recipes (switching those agents to None
> without changing snapshots); connected hosts clear Farhelm-managed Claude OAuth tokens on next connect (deferred past
> a failed credential lookup; detail), while any Codex auth.json already on the host stays until signed out in Codex.

Wording approved by the maintainer for this case

> On the next connection, refresh credentials once for recipe hosts that may still have a Farhelm-managed Claude OAuth
> token, including hosts already upgraded and deliveries Farhelm did not record. A failed lookup defers removal until
> the next successful connection. Failed cleanup of previously marked Claude settings warns and retries on reconnect or
> applicable credential replacement. Leave existing Codex logins alone.

#### PR 01 · R-FZTH7 in `crates/farhelm-helm/src/credentials/CONTRACT.md`

Current wording at planning

> is read and written only by the delivery component, except that identity adoption removes its state-file stamps

Planned wording for this case

> is read and written at runtime only by the delivery component, except that identity adoption removes its state-file
> stamps. A schema upgrade may invalidate delivery stamps to force credential reconciliation

#### PR 02 · R-4H1R8 in `crates/farhelm-helm/src/environment/INTERNALS.md`

Current wording at planning

> This stance applies beyond Podman.

Planned wording for this case

> This limit applies only to Podman place identity checks. R-0T985 separately covers concurrent SSH configuration edits.

#### PR 03 · R-1N0VC in `crates/farhelm-supervisor/src/launch/INTERNALS.md` (clause 1)

Current wording at planning

> Beyond R-4Z3DG, credential values reach the terminal host only through stdin for `ChildSpec.env` (an agent host:
> `AgentChildSpec.env`); the launch spec, launch records, logs, host argv and host environment carry no bearer.

Planned wording for this case

> Farhelm sends managed provider credentials only on stdin for `ChildSpec.env` or `AgentChildSpec.env` (R-4Z3DG). The
> launch spec, launch records, logs, host argv and host environment carry no managed provider bearer. Keep the launch
> spec private. It contains the session token (R-SSCZG).

#### PR 03 · R-1N0VC in `crates/farhelm-supervisor/src/launch/INTERNALS.md` (clause 2)

Current wording at planning

> Beyond R-4Z3DG (Farhelm never logs credentials or passes them as command-line arguments): the terminal host receives
> credential values through stdin for `ChildSpec.env`, and an agent host likewise for `AgentChildSpec.env`; `LaunchSpec`
> contains only the nonsecret provider arguments.

Planned wording for this case

> The terminal host receives managed provider credentials through stdin for `ChildSpec.env`, and an agent host likewise
> for `AgentChildSpec.env` (R-4Z3DG). Only nonsecret provider arguments go into `LaunchSpec`. The file also carries the
> session's own token (R-FXNS8). Keep it private.

#### PR 04 · R-KKKEH in `crates/farhelm-helm/src/provisioning/CONTRACT.md`

Current wording at planning

> Mac uninstall's mount check is best effort: it rejects only a mount read unambiguously on or inside the lib directory,
> so an ambiguously named nested mount goes undetected (known gap).

Planned wording for this case

> Mac uninstall refuses a failed mount listing at planning, confirmation and final removal, even if the command produced
> output. On success it refuses mounts unambiguously on or inside the lib directory. Ambiguous, malformed and
> non-absolute lines stay ignored, so a nested mount can go undetected.

#### PR 05 · R-X13TX in `CONTRACT/security.md`

Current wording at planning

> Right after an upgrade, a helm started within a minute of the old one stopping can reuse its shared ssh connection,
> whose port forwards last until it closes (accepted).

Planned wording for this case

> A helm started within a minute of the old one stopping can reuse its shared SSH connection. Only a connection opened
> before Farhelm disabled forwarding in v0.22.0 could carry existing port forwards, which last until that connection
> closes (accepted). Renaming the socket would permanently cost one character of the socket path budget.

#### PR 06 · R-M6FBY in `crates/farhelm-helm/src/credentials/CONTRACT.md`

Current wording at planning

> `PUT /api/hosts/{id}/credentials` replaces an ordinary SSH host's choices under the host write lock, then delivers
> after releasing it

Planned wording for this case

> The host write lock serializes the save with identity adoption. `PUT /api/hosts/{id}/credentials` replaces an ordinary
> SSH host's choices only if the installation identity seen when choosing them still matches the registry at commit. A
> mismatch writes nothing. Delivery follows outside that lock

#### PR 06 · R-KRECB in `crates/farhelm-proto/src/gui_api/CONTRACT.md`

Current wording at planning

> the complete-replacement `SaveHostCredentials` (unknown fields refused; checked like a recipe's choices)

Planned wording for this case

> the complete-replacement `SaveHostCredentials` (unknown fields refused, choices checked like a recipe's), which
> identifies the installation for which the choices were made and is refused if that identity has since changed

#### PR 07 · R-7D4YH in `crates/farhelm-helm/src/store/CONTRACT.md` (clause 1)

Current wording at planning

> Trust-revoking writes run at FULL (EXTRA under a rollback journal) and then restore the prior sync; unrelated
> preference patches stay NORMAL (list in detail).

Planned wording for this case

> Trust-revoking writes, including every save of an ordinary SSH host's credential choices, run at FULL (EXTRA under a
> rollback journal) before acknowledgement and then restore the prior sync. Unrelated preference patches stay NORMAL
> (list in detail).

#### PR 07 · R-7D4YH in `crates/farhelm-helm/src/store/CONTRACT.md` (clause 2)

Current wording at planning

> The writes are host removal, the host command permission, the YOLO setter, both browser-link permission setters, and
> preference patches that set or clear tunnel consent.

Planned wording for this case

> The writes are host removal, every save of an ordinary SSH host's credential choices (including clearing them), the
> host command permission, the YOLO setter, both browser-link permission setters, and preference patches that set or
> clear tunnel consent.

#### PR 08 · R-KRECB in `crates/farhelm-proto/src/gui_api/CONTRACT.md`

Current wording at planning

> `SavedHostCredentials.delivery_failure` is absent both when the change was delivered and when the host was not
> connected, delivery then waiting for its next connection. A client tells the two apart from the returned host's
> connection state, not from the field.

Planned wording for this case

> `SavedHostCredentials` reports delivery separately from the committed selection. Only confirmed delivery of that
> selection counts as sent. Report a failed attempt with its reason and distinguish delivery still awaiting
> confirmation, including a skipped, interrupted or offline attempt. A later connection state proves nothing about this
> delivery.

#### PR 08 · R-VJ0D4 in `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`

Current wording at planning

> A done save words its confirmation from the connection state of the host the reply returns, not from its
> `delivery_failure`, which is also absent when the host was not connected and nothing was sent (R-KRECB).

Planned wording for this case

> Report a committed save separately from its delivery result (R-KRECB). Say sent only on confirmed delivery, show an
> attempted failure's reason and leave pending or unconfirmed delivery explicit regardless of the current connection
> state.

#### PR 08 · R-M6FBY in `crates/farhelm-helm/src/credentials/CONTRACT.md` (clause 1)

Current wording at planning

> `PUT /api/hosts/{id}/credentials` replaces an ordinary SSH host's choices under the host write lock, then delivers
> after releasing it; a failed delivery is reported beside the saved host and never undoes the save.

Planned wording for this case

> `PUT /api/hosts/{id}/credentials` replaces an ordinary SSH host's choices under the host write lock, then delivers
> after releasing it; a failed delivery is reported beside the saved host and never undoes the save. The reply reports
> delivery separately. Only confirmed delivery of the saved choices counts as sent.

#### PR 08 · R-M6FBY in `crates/farhelm-helm/src/credentials/CONTRACT.md` (clause 2)

Current wording at planning

> Delivery is bounded by the host reply bound counted from the handler's start (R-VGMBW) and reads the stored choices
> itself (R-VWMFB) rather than taking them from the request.

Planned wording for this case

> Delivery has the host reply bound from the handler's start (R-VGMBW) and reads the stored choices itself (R-VWMFB). A
> skip, cancellation or later connection alone never confirms that this save reached its destination.

#### PR 09 · R-QXX9C in `CONTRACT/environments-credentials.md`

Current wording at planning

> Taking over this machine's local host, where Farhelm delivers no credentials, removes the GitHub token and API
> endpoint files another Farhelm delivered there, so sessions started there afterwards no longer get them; the removal
> is best effort.

Wording approved by the maintainer for this case

> Cleanup remains best effort on each connection. While this helm keeps running, it retries unfinished cleanup on
> subsequent connections. Local failures are logged only.

#### PR 09 · R-VFXDK in `crates/farhelm-helm/src/credentials/CONTRACT.md`

Current wording at planning

> A connection made through Take over (or, if it ends before this step finishes, the host's next connection while this
> helm process runs and the host stays added) drops the host's state-file stamps before its delivery pass, so the pass
> rewrites or removes both files, or on the local host sends removals of both files; this is best effort and bounded by
> one command timeout, and a failure or timeout is logged without failing the connection.

Planned wording for this case

> After Take over, drop the host's state-file stamps before delivery so it rewrites or removes both files. On the local
> host send both removals instead. Bound each attempt by one command timeout. A failure, interruption or timeout leaves
> the work pending for the next connection while this helm runs and the host stays added. Keep the connection usable.
> Log failures and timeouts, and on managed hosts keep a warning until reconciliation succeeds. Local failures stay
> log-only.

### Concern checks

- All · R-3BX7G — No. The plan adds no supervisor wire requirement.
- All · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- 01, 06, 07 · R-ZM4W8 — Yes. Recovery or stored state matters. Compare old and new readers, writes and defaults against
  both store contracts, settings-and-preferences and durability-and-upgrades. Keep independent old data intact.
- All · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- All · No change to taught CLI commands or terminal input and output. Existing command and terminal contracts still
  apply.
- 01, 02, 03, 06, 07, 08, 09 · No new outbound service, credential flow, trust decision or destructive action. Keep
  existing authority limited to the intended target under the security and agent integration contracts.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 02, 03, 04, 05, 08, 09 · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains
  transient.
- 04 · No new outbound service, credential flow, trust decision or destructive action. This covers existing actions and
  their preconditions under the consent and interaction rules.
- 05 · No new outbound service, credential flow, trust decision or destructive action. No additional authority is
  required.

## Release note

No release note needed.

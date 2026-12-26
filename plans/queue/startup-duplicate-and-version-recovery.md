# Recover at startup when another entry or another Farhelm has this computer

## Goal and decisions

From `TODO.md`, "Plan follow-ups", from plan `app-starts-and-explains`:

- **Make it possible to recover when another entry or another Farhelm has this computer at startup.** Check the local
  host before opening the window (R-JWFRY, R-X4HJ6, R-QPEP8).
  - If the built-in entry is a duplicate, open the app as for a host managed elsewhere. Let Hosts identify the extra SSH
    entry so the user can remove it and choose Retry instead of timing out on every start.
  - On incompatible versions show the other Farhelm's four-character ID when reported. If it comes from an earlier
    connection, say who last managed the host. Explain which side needs updating and warn that changing versions can
    disconnect the other Farhelm. Give recovery steps that don't rely on rebooting. Keep the product rule and draft
    release note accurate about when the window opens and offers Take over.

The maintainer adopted the confident recommendations in
`product-council/decisions/2026-12-26-app-starts-and-explains-review.md`, "Decision", items 2, 3 and 5. Open on a
duplicate so the user can undo a choice made through ordinary controls. Keep the narrower fallback in item 3 for
incompatible protocols. The app still refuses before opening the window, with the recovery advice in the alert. Opening
on version skew was tentative in item 1. Neither recovering from every local service failure nor changing the Mac test
suite is part of this work. Preserve later `## Decisions` over conflicting instructions here.

## Implementation and acceptance

Use one small draft PR, `plan/startup-duplicate-and-version-recovery/01-startup-recovery`. Both fixes turn on the same
startup decision, test fixtures and product promise. The existing host listing carries all the evidence. The work is
local to the desktop startup check and its explanation. Verifying the recovery instructions, particularly on a Mac, is
the main uncertainty. No new state, protocol, service discovery, repair command or window is needed.

1. Extend `await_local_supervisor_until` in `crates/farhelm-desktop/src/lib.rs`. After the existing authenticated host
   check and strict decode, accept `HostStateView::Duplicate` on the reserved row selected by
   `local_host::is_this_machine` alongside Connected and OwnedElsewhere, with the same final child-liveness check. Keep
   the ordinary window and its attention row. The user opens Details or Hosts. Reuse `duplicate_remedy` in
   `crates/gui/farhelm-gui/src/hosts/identity/phase.rs` to name the holding entry, offer removal of the extra ordinary
   SSH entry and Retry, and show just Retry once it is gone. The built-in row remains frozen until explicit recovery.
   Neither steal the claim nor merge settings, remove anything automatically or offer Take over for a duplicate.
2. In `local_supervisor_refusal`, keep VersionSkew an immediate refusal. Give both protocols and builds, the state
   directory, and the existing distinction between a supervisor started this time and one already answering. Use
   protocol order to identify the older side even for dev builds. In both paths show the four-character `other_manager`
   when present. The helm manager can supply the latest refusal or a remembered owner through this same field. Say which
   Farhelm last managed this computer in either case. Make no claim that it remains connected. Without a tag, name
   nobody. Warn that changing versions can disconnect another Farhelm managing the computer, conditionally when unknown.
   Use `local_host::display_identity` for the tag and keep the existing escape for peer builds. Keep peer text out of
   commands and use the existing stderr and native refusal path, including its quoting. Don't append generic helm advice
   that can contradict the local remedy.
3. Give usable steps before the window exists. If the app is older, update it externally through its normal installation
   route (a matching build for source users), then reopen. If the supervisor is older, explain how to get a matching
   one. Correct a mismatched binary override or installation for a just-started supervisor. For an already running one,
   distinguish possibilities without guessing from the presence of an owner. If started by hand, stop it where it was
   launched. For a leftover app process after a lost record, explain how to identify the supervisor for the named state
   directory and quit that process normally. For an SSH-installed background service, give the exact local per-user stop
   steps for the platform and wait for it to exit before reopening so the app can start its own. Verify the target,
   directory, service manager and normal stop procedure against Farhelm's provisioning code and isolated platform
   evidence before prescribing them. Check the Mac user domain and job with `launchctl print` before `bootout` and the
   Linux user unit before a user-level stop. Keep any manual service steps specific to bringing up the app on this
   machine. If identification fails, say how to check further without guessing a process. No reboot, forced or blanket
   kill, remote Mac Update or Uninstall, in-window actions while refused, automatic stop, or promise that stopping a
   service will transfer ownership. Take over requires compatible versions and an eligible host. Never use a live
   installation to verify this.
4. Update nearby comments including `crates/farhelm-desktop/src/local_host.rs` to explain the readiness distinction and
   why the tag is historical evidence. Cite external guarantees by ID. Record both confirmations in their histories as
   specified below. Apply both rule edits below and add R-JWFRY to the desktop manifest's `implements_rules` so the
   duplicate decision routes to its product rule. Keep enforcement references current. While unreleased, correct
   `releasing/changelog.d/app-opens-when-managed-elsewhere.md` in place. Distinguish compatible ownership with Take
   over, the duplicate remedy and incompatible refusal. If it shipped, leave published notes alone and describe the new
   fix under `AGENTS.md`, "Changelog fragments".
5. Update `native_supervisor_refusals_escape_only_peer_fragments` for the app's own skew remedy. Keep exact checks of
   the rendered refusal, Console line and AppleScript argument, distinguishing peer evidence from app-authored text.
   Supply generic remediation and verify it is absent. For a newer supervisor assert the refusal gives app update steps
   and no instructions to stop the newer supervisor. Extend `the_startup_wait_ends_once_the_local_state_is_settled` and
   `a_refusing_local_supervisor_ends_startup_with_its_state_and_remedy`. Prove local Duplicate succeeds immediately, a
   remote duplicate alone never qualifies, compatible ownership still opens and an exited child still fails. Retain
   genuine timeout, HTTP/decode errors and both identity refusals. Exercise both skew directions for reused and spawned
   supervisors, current, remembered and absent tags, invisible and direction controls, version evidence, warnings,
   platform remedies and native quoting. Assert no reboot or unavailable action is suggested. Check the existing Hosts
   duplicate, removal/Retry and manager skew tests against the scenario where the SSH row claimed the computer before
   the local row recorded its identity. Use focused recorded checks per `AGENTS.md`, "Tests and validation". Use
   injected inputs, never changing the test process environment.
6. In this last code PR remove the covered TODO including its assignment. Follow `review_feedback_queue/AGENTS.md` to
   narrow `review_feedback_queue/local-service-fault-hides-remote-hosts.md` for Duplicate, leaving its broader request
   open for skew, identity and other faults. Keep the separate two-removable-entry and database-recovery requests
   intact. Remove or narrow any other feedback actually covered in the same fixing PR.

## Execution and resume

First verify the nearest enclosing Git worktree or jj workspace (including a Git file) has a GitHub remote for
`scode/farhelm`. On mismatch stop before writing anything, including a log. Report that a Farhelm checkout is required.
Never fall back to an enclosing checkout. Paths are relative to the checkout the executing session runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claim, resolve
`cargo xtask records path plan/startup-duplicate-and-version-recovery` and immediately invoke `agent-resumeable` with
the resolved path of its `log.md`. An absent log means fresh work. Otherwise read it all, reconcile reality including
VCS, open PRs, record notes and latest Decisions, and resume per steps 5–7. Follow `plans/.agents/outside-files.md` for
both records, pushes and worker settings. Keep the log current through handoffs.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Delegate no decomposition to a weaker model or lower effort. Consider same-model, same-effort
agents for faster independent work, using separate worktrees or jj workspaces for conflicts. Integrate their work
yourself. Launch natively with explicit model and effort where possible, otherwise through `scode-harness-shellout`.
Exempt the independent gate below and the agents in `plans/AGENTS.md`, "Sub-agents this file requires", including resume
check, Blocked and report cold reads, spec review and final user-facing text review. Keep their prescribed models,
efforts and launch routes.

### Resource watchdog

Immediately after resume setup, before any delegation, run the Deno `scripts/watchdog` bundled beside
`scode-build-goal`'s skill file, resolved with `realpath`. Use
`farhelm-plan-startup-duplicate-and-version-recovery-watchdog.json` in the parent directory of the executing checkout
per `plans/.agents/outside-files.md`, "Files outside the repository", outside records. Log handles, delivery mode,
status and watched paths and carry them in every handoff. Reconcile old monitors first. Stop a previous live sampler by
recorded handle or its verified status PID before starting your own. Ignore old callbacks. Stop owned monitors at close.

Run `observe --status <file>` first and `sample --status <file>` second with one `--path` per checkout root, home,
system temp, status directory and session scratch. Restart with any later worktree or build directory on another
filesystem. Use 60 seconds and defaults. Disk alerts below 5 GiB (quarter capacity below 20 GiB) or below both 10% and
20 GiB. Memory including cgroups alerts below both 10% and 4 GiB. Expect another warning per quarter lost and one
recovery. Run `check --status <file>` on startup and resume, after events, before each workload and at returns, PR
boundaries and handoffs.

- Claude Code uses paired 30-minute Monitors. Act on every line. On expiry rearm both together, observer first, and
  check. Unexpected exit is failure.
- Interactive Codex uses separate `skillette-codex-wake-on-exit` runs via `skillette`, adding `--exit-on-event` to the
  observer. Callbacks arrive at turn end. Acknowledge exit 10, rearm the observer and check. On STALE also stop the hung
  sampler by `wake-on-exit stop`, inspect its stdout log for alerts and replace it. Stop only your own handles.
- Verify each session first with fresh scratch status files the same way at `--interval 5`. Prove ALERT via
  `--synthetic-alert`, exit by killing the test sampler by status PID, and STALE with observer first and
  `--stall-after 2` within two intervals of the missed sample. Stop test runs. For noninteractive Codex, missing
  mechanisms or failed verification, log why and run the sampler in background with the same checks. Never poll on a
  timer or rely on exit alone for alerts.
- Pause launches on ALERT, WORSE, failed check, STALE, ERROR, exit or missing Deno. Free only owned gated worktrees and
  caches, wait for or stop the responsible owned delegate, or restore monitoring, stopping a hung sampler before
  restarting. Check on RECOVERED or FRESH. Resume only after check passes. Log persistent shortage, missing runtime,
  repeated death before first sample or unreadable source as a blocker. Retry persistent monitoring trouble only at the
  next natural boundary. Follow the executor's operational stop and unclaim rules.

### Scope and review

Before substantial departures or another repair round on a repeatedly corrected component, reassess necessity through a
fresh independent review at your model and effort. Reuse an appropriate checkpoint. Supply the request, decisions,
outline, constraints, current diff, proposed departure, why and rejected simpler option, and a private findings path.
Give this charter.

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

Bound delegates to the outline. Have them return unexpected dependencies unimplemented with checks and remaining work.
Remove unjustified machinery. Decide routine forks including in-scope reuse choices after reassessment and log major
choices and alternatives immediately as DECISION. Never ask the maintainer anything in conversation, even an optional
question or offer. Put observations and follow-ups in the report. A material expansion, weaker guarantee or omission
needs a settled fallback or a decision. Pause dependent work, finish independent authorized work and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Neither reviewers nor logs authorize a change. Apply scope
reductions to the work and its gates.

Use `jjstack` for a linear, bite-sized stack from step 6's `main@origin` or this plan's own resumed open PRs only. Stay
on that base through delivery. Restructure any owning PR, including inherited ones, instead of adding corrections above
it. Use `plan/startup-duplicate-and-version-recovery/<nn>-<short-name>`. Follow `AGENTS.md`, "Conventional Commits",
"Changelog fragments" and "Tests and validation". Check claim and push records under step 9 before every bookmark push.
Drafts only. Never mark ready or merge. Never edit `plans/`, `website/src/content/docs/` or `scripts/docs-shots/`. Queue
state moves only through the script.

Before finishing each PR require one fresh-context **opus high** reviewer, independent of this conversation. Give the
runtime checkout root, range or bookmark, goal and criteria, required instructions and a private findings path. Include
the full test-authoring checklist when applicable. Use this charter.

> Check general correctness, bugs, missed cases, broken invariants and behavior against acceptance criteria. Assess
> design fit to the codebase and goal, simpler alternatives and idiomatic code in each language. Report to the named
> file, most severe first, giving file, quoted code, problem and smallest fix. Otherwise edit nothing and touch no VCS
> state.

Resolve findings before proceeding. Done means every draft PR exists, passed its gate and together they satisfy the goal
and latest Decisions. Then finish reviews, deliver the report and close per steps 11–12.

## Spec compliance

### Must honor

- R-STXSN, R-SMCM7, R-F64VS, R-4DGJ9 — Preserve the adopted decisions and distinguish them from the tentative wider
  startup behavior.
- R-PKF9T, R-KT45S, R-7NVTN — Retain one owner and existing authority. No widening of startup cleanup, locks or process
  ownership.
- R-S2AWK, R-Y06B7, R-D81RN, R-7RVP9, R-WYD8B, R-BXZMA — Keep the embedded helm, local supervisor and existing
  communication paths.
- R-07KG1, R-9ET1B, R-8F135, R-PYF94 — Keep the desktop and GUI layering and use the existing wire surface.
- R-0RTR8, R-8EG9Z, R-D7KA1, R-EF11J — Authenticate the startup listing and preserve HTTP failures.
- R-JWFRY, R-FMHRZ, R-SKZ9H, R-K156Q, R-74XK6, R-AGKEP — Preserve the reserved row, single identity claim, safe removal
  and explicit Retry.
- R-QPEP8, R-TNCXY, R-J9RA4, R-6E0GJ, R-DRFP1, R-B3258, R-3XSY1 — Preserve explicit compatible takeover, the limits of
  owner evidence, and distinct identity refusals.
- R-AF6SM, R-KMQPJ, R-3SF5E, R-SRMYE, R-0776A, R-7H7DZ, R-JS9B1, R-5V0X2 — Keep the protocol boundary and actionable
  version evidence. Do not infer incompatibility from build strings.
- R-0GZCQ, R-EF0DR, R-8A7GJ, R-07RYQ, R-ZTSHZ, R-4MRGE, R-BN9KY — Keep refusal output actionable, correctly quoted and
  safe for peer-controlled text.
- R-V1563, R-SY6RS, R-S96Z9, R-C6XH1, R-DQ15M, R-Z1TY7, R-5CNBG, R-8TBZK — Preserve discovery, reuse and the existing
  ownership guard. A protocol refusal never authorizes Farhelm to stop the process.
- R-CDH7S, R-WEQAE, R-99TQH, R-XQ8JT, R-XDD1K — Keep genuine startup waits, process-liveness checks and exit evidence.
- R-AXJCJ, R-FNKWQ, R-HNJRC, R-5SQ6A, R-CAMDZ, R-CK9VV, R-XYJNF, R-6CS4N, R-24ZQJ, R-8P7CR, R-8FMG8 — Keep manual advice
  local to bringing up the app's machine. Respect the installed Mac restriction and the actual user services.
- R-KXYW8, R-GGEHB, R-NX6ZY, R-VN3V4, R-2XVNQ, R-WYK2G, R-N565P, R-5519D — Use the actual platform lifecycle, preserve
  sessions and avoid reboot as recovery.
- R-K25S1, R-5CAC5, R-8QWNH, R-B2P89, R-DPG2Z, R-ZZPTT — Direct an older app to its supported update or build route. Do
  not assume a supervisor downgrade will work.
- R-T9XA9 — Leave published notes alone. Correct the existing draft fragment while it remains unreleased.
- R-NJ35R — Removing an ordinary SSH entry forgets it without uninstalling its supervisor or ending its sessions.
- R-2CT9W — The built-in entry uses local discovery.
- R-8E43S — Hosts does not install a supervisor on this computer.
- R-SD8RV — Use the holding entry’s display name, including its alias.
- R-G048R — Never select a host by its short name.
- R-NEN0F — Preserve identity checks and their precedence once protocols match.
- R-JBJRM — One helm owns the host and all its sessions.
- R-T95MM — Takeover requires explicit user action.
- R-FS03P — Preserve available ownership evidence and allow older peers to omit it.
- R-76AVN — Use the existing native desktop window.
- R-RH35H — Keep the embedded helm serving its own window.
- R-TK8NV — Hosts opens only by user action.
- R-JPHQX — Duplicate and eligible ownership refusals retain the ordinary problem row.
- R-QSNZS — Details reveals the affected host through the existing navigation.
- R-NBDPZ — Keep the existing host evidence, remedies and menu actions.
- R-H9CKS — Do not replay the initial problem cue.
- R-A3JGM — Compatible build differences alone do not constitute protocol refusal.
- R-15A3P — A higher protocol requires updating this Farhelm.
- R-W45YC — Protocol differences remain meaningful when build age is unknown.
- R-TSR6T — Keep desktop Update distinct from remote supervisor Update.
- R-VDBMV — Only Connected has a live client.
- R-F3K7T — Use the existing entry-scoped ownership record and its clearing rules.
- R-GC02T — Preserve tag validation and absence handling on version mismatch.
- R-36WYV — A skewed hello is evidence of presence without confirmed identity.
- R-0WK6P — Linux recovery concerns the user service.
- R-PRQAD — Verify the supervisor’s actual state-directory argument.
- R-9V3WW — The initial UI snapshot does not wait for remote hosts.
- R-85V5V — Opening the window does not permit operations through a duplicate entry.
- R-SCV1R — Cached details remain stale until the host connects.
- R-TRBNN — Preserve the ordinary removal confirmation and refusal handling.
- R-AC1JV — Preserve stderr as the diagnostic stream.
- R-R73TB — Keep HTTP failures distinct from host-state decisions.
- R-0T985 — Preserve the account boundary and existing local safeguards.
- R-569FE — Avoid advising an accidental stop of an unrelated process.
- R-K4WGF — Leave existing build-age decisions unchanged.
- R-KG9RG — Respect the selected versioned program and binary override.
- R-EFNDQ — Keep refusal decisions and formatting testable without native interaction.
- R-F8CXT — Preserve established behavior when another supervisor wins the launch race.
- R-H1T6N — Keep desktop and remote installation ownership separate.
- R-PQN2N — Preserve the ordinary remote provisioning route.
- R-8PRTJ, R-E9WDY — Do not assume ownership guarantees for edited service definitions.
- R-Q8FVZ — An approval cannot authorize takeover of a subsequent owner.
- R-S8TNV — Preserve the supervisor record and its meaning.
- R-JDFW5 — Allow the Linux orderly-stop grace.
- R-WV8T7 — Account for launchd’s configured orderly-stop grace.
- R-QG9WJ — Preserve the app-started supervisor’s detached lifecycle.
- R-GP8GQ — Account for the remote Mac service’s separate lifecycle.
- R-4EKRW — Preserve reattachment when the supervisor returns.
- R-T1RQ1 — Preserve sessions across app restarts.
- R-HECB1 — Preserve the protocol compatibility boundary.
- R-CC2S1 — Opening on a duplicate leaves configuration import blocked until the built-in host connects or its new
  identity is adopted. Removing the holding entry or a failed Retry alone cannot lift that restriction.
- R-VERDV — Do not imply that the desktop installer manages background services.
- R-FCGYX — Do not rely on self-update for source or Linux builds.
- R-231E4 — Leave first-owner acquisition to the existing management connection.
- R-D4WDY — Preserve helm ownership identity across restarts.
- R-QEC6R — Keep the ownership guard's existing scope.
- R-8E8QE, R-CF9KE — Retain the ordinary rail indication of connection state.
- R-72Z0W — Keep one host-management surface and shared actions menu.
- R-01SVB — Keep the helm embedded and serving its own app.
- R-39AY2 — Preserve the aggregated session list and ordinary initial rail selection.
- R-DCX45 — Preserve unavailable sessions and existing removed-filter handling.
- R-Q4HRN — Leave Hosts closed until user action.
- R-XJVWX — Preserve ordinary attention indicators without replaying the initial cue.
- R-E05H7 — Retain full destination evidence in the existing removal dialog.
- R-SJNQK — Keep discovery probes non-claiming.
- R-0FP2B — Preserve ownership records, identity checks and approved takeover revision.
- R-BPV4V — Do not assume a supervisor downgrade can read a newer database.
- R-9X5HR — Preserve normal session aggregation and stale flags.
- R-VBSGD — Use the same pushed host facts for the rail and attention list.
- R-PJQMQ — Leave the no-supervisor remedy separate.
- R-7KPFS, R-9KBGZ — Preserve safe GUI host text and visible compared identities.
- R-43VDK — Do not add version negotiation between the window and its embedded helm.
- R-NGYDM — Helm shutdown leaves sessions running.
- R-BTJAS — Keep the existing attention list visible above sessions when needed.
- R-6KH77 — Keep one ordinary attention row per affected host.
- R-P57RP — Keep the existing owner ID and display tag distinct.
- R-CQRM0 — Keep compatible build age advisory.
- R-X5DJ0 — Preserve connected status independently of build age.
- R-HQCDG — Judge development-build skew by protocol.
- R-RNTF5 — Keep second-launch activation after window opening.
- R-4GQ1R — Keep updater information available before the first frame.
- R-765KA — Read general promises with their applicable narrow exceptions.

### Must change

Apply both edits in PR 01. These are routine wording and behavior changes directly following the TODO and adopted items
2, 3 and 5. The behavior was confirmed, the wording below is proposed. Keep the accepted crash gap. Check the
corresponding histories under `spec-lore/` and align summaries, details and test references together.

**R-X4HJ6** in `CONTRACT/hosts-supported-setup.md`. Current summary and detail:

> The Mac's own supervisor follows the same ownership rule as any host: a second helm must take it over explicitly, and
> while another Farhelm manages it the Mac app still opens and its host row shows that, with Take over.
>
> The Mac runs a normal supervisor. The app opens while another Farhelm manages it, and takes nothing over by itself. If
> the app's registry is lost, the host row offers the same Take over action.

New summary and detail:

> The app checks this computer before opening. It opens for a duplicate entry (R-JWFRY) or compatible ownership refusal
> with Take over (R-QPEP8), never taking over automatically. Incompatible protocols prevent opening and takeover. The
> refusal identifies the older side and last known other Farhelm by short ID when known, warns of possible disconnection
> and gives local recovery steps without rebooting.
>
> The Mac runs a normal supervisor. A second helm must take it over explicitly. Even after losing its registry the app
> offers Take over in Hosts on a compatible ownership refusal. For a duplicate, Hosts names the holding entry so the
> user can remove an extra SSH entry and retry the built-in entry. On protocol mismatch the other Farhelm's
> four-character ID may come from an earlier connection. Changing versions can disconnect that Farhelm.

**R-93MYF** in `crates/farhelm-desktop/INTERNALS.md`. Current summary and detail:

> A crash between spawn and record write leaves a supervisor the app treats as foreign: reused while it answers, not
> replaced on an update until it exits (accepted gap). A refusal over its protocol says that Farhelm may have started it
> and how to end it.
>
> The record is written right after the spawn. Without it the app cannot tell such a supervisor from one started by
> hand. When their protocols do not match, the refusal therefore names both origins: stop it if you started it,
> otherwise reboot the computer, which also ends the programs running in sessions.

New summary and detail:

> A crash between spawn and record write leaves a supervisor the app treats as foreign, reused while answering and never
> replaced on update until it exits (accepted gap). On protocol mismatch, explain how to update an older app. For an
> older supervisor, explain its possible origins and how to stop the identified supervisor locally without rebooting
> (R-X4HJ6).
>
> Without the record the app cannot tell which launch left that process running. If the app is older, update the app
> before reopening it. If the supervisor is older, a manual process can be stopped where it was started. Identify a
> leftover app supervisor by its state directory. An SSH-installed service may restart a stopped process and needs the
> platform's user service manager. The app leaves the choice to the user.

In the same PR, record the following under R-SMCM7, citing the dated council decision above. Distinguish the confirmed
requirements from this plan's narrower fallback and its proposed platform instructions.

- In `spec-lore/HISTORY.md` under R-X4HJ6, record that the maintainer adopted items 2, 3 and 5. A duplicate built-in
  entry must leave Hosts reachable for removing the extra SSH entry and retrying. On incompatible protocols identify the
  older side and the last known other Farhelm if available, warn about disconnection and give non-reboot recovery steps.
  The opening and takeover promises must distinguish those cases.
- In `spec-lore/crates/farhelm-desktop/HISTORY.md` under R-93MYF, record the adoption of item 3's non-reboot recovery
  advice. Reboot ends running sessions and may bring back the incompatible service. This plan keeps the pre-window
  refusal allowed by item 3 and the accepted lost-record gap.

In `crates/farhelm-desktop/CONTRACT.md`, the current desktop manifest pins R-QPEP8 but omits R-JWFRY. Add R-JWFRY
alongside it as a routine routing correction in PR 01.

### Concern checklist

- R-3BX7G and R-6D400 — no wire, hello, version, tag meaning, stream, snapshot, checkpoint or fixture changes.
- R-ZM4W8 and R-QMPWJ — no stored data, defaults, restart survival or running session requirements change. Only
  startup's response to existing evidence changes.
- R-RDJKN and R-C5698 — no site, fetch, feedback, bundle, installer, updater, uninstall layout or publishing change.
- No agent CLI, terminal view, outbound connection, credential, trust, consent, destructive action, provider or harness
  branch changes. Recovery advice performs no operation.
- No public API or schema change. Desktop already claims both sources. Check the narrow manifest pin above and preserve
  the helm, manager, GUI, supervisor, uninstall and packaging boundaries. The website maps the supported setup part to
  Add a remote host and The pieces. Leave page text to docs refresh.

Run the whole-stack spec review once at `plans/.agents/executing.md`, "Executing one plan", step 11. Use
`.agents/spec-compliance-review.md`, "Repeating a review", for subsequent changes. Verified local text and spec fixes do
not restart ordinary review, scope reassessment or unaffected runtime checks. An unlisted rule change needing the
maintainer without a covering Decision is a block. Follow step 11's holistic wording review for the new alert.

## Release note

No release note now; ask during the release.

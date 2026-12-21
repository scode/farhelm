# Idle suspension and shell tabs

## Request

**Wave 2: base idle auto-suspend on the agent, not extra shell-tab child processes.** Stop treating running child
processes in extra shell tabs as an idle auto-suspend inhibitor so a background loop in a shell tab does not keep a
billed sandbox awake; judge session activity from the actual agent sessions (plus active typing, pending approvals, and
host operations). Remove the supervisor shell-tab child-process sampling (`TabInfo.has_running_children`,
`procs::tab_snapshot`, `tab_children_accounted_for`, `shell_idle`) and its Linux `CONFIG_PROC_CHILDREN` dependency, and
update `R-AM9XZ`, `R-0AT2H`, `R-655AB`, and in-app wording to match. Independent of the other Wave 2 plans. From plan
`disposable-auto-suspend`. Effort: `efforts/disposable-environments-and-tensorlake-v1.md`.

Independent of the other Wave 2 plans.

## Maintainer decisions

Allow connected auto-suspend despite extra shell jobs, including unverifiable ones. Supersede only the shell check from
December 20. Retain the December 21 recording decision. Warn that even a quiet foreground command in an extra tab may
pause until Resume.

## Implementation outline and acceptance

Independent. Remove extra shell child checks from the existing helm activity predicate and live recheck for both kinds
of Tensorlake sandbox. A long-running command in an extra tab can freeze. Preserve input resets including extra tabs,
open voice recordings, uploads, pending approvals on the asking host, in-flight operations, fresh complete listings,
Running and Unknown even when blocked, zero-session eligibility and full interval resets. Leave manual Suspend consent,
provider timers, lifecycle, cause, preference and Podman unchanged. Settings → Hosts explains that extra shell commands
can pause until Resume. Update R-AM9XZ, R-0AT2H and R-655AB and affected enforcement with the behavior.

Remove only the dedicated child sampling and its Linux dependency from listing, procs, service and tabs, leaving
ordinary process detection, cleanup and tab identity intact. Remove TabInfo.has_running_children, bump helm-supervisor
protocol to next available version with hello rejection, update fixtures and readers including HTTP and old cached
listings. Retire R-DPFP7 and R-A6F63 in history and remove R-MQYER exception and related references. Test gates, resets
and expiry with a shell job, mixed agents, wire and cache compatibility, hint behavior and Settings copy. Keep each PR
consistent and independently passing. One PR. Preserve shell-session status and all ordinary process detection. Keep
shell searchable in Settings. No legacy negotiation or migration.

Remove the procs R-AM9XZ pin when no longer supplying activity. Pin R-W8CDF in proto for tab identity. Keep the
running-sessions participant. Update manager polling comments, service hints, held and interrupted rows, all TabInfo
literals, HTTP session-list fixture and wire tests. Preserve old cached rows with the removed field. Verify Settings
search, accessibility and the copy about typing and pause.

## Execution

First confirm the nearest Git worktree or jj workspace containing the session directory has a remote for scode/farhelm.
A Git file counts. If it fails, stop before writing anything, including the log. Require a session in the right
checkout, never fall through to an enclosing one.

Follow plans/AGENTS.md and the executor reading list. After claiming and fetching the goal and Decisions per
plans/.agents/executing.md step 5, resolve the working log as log.md in the directory printed by
`cargo xtask records path plan/sandbox-idle-shells`. Invoke agent-resumeable with its resolved absolute path. Missing
means fresh. Otherwise read all of it, reconcile with actual history, open PRs and Decisions and resume via steps 6–7.
Follow plans/.agents/outside-files.md for record pushes. Keep a scannable DECISION entry for each consequential choice,
alternatives and reason.

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. Block on an existing
conflicting mode. No weaker model or lower effort for implementation. Consider native agents at your own model and
effort where useful, isolating concurrent writers in separate workspaces. You own integration and the stack. Use
scode-harness-shellout for unavailable native models. The reviews required by plans/AGENTS.md (resume check, cold reads,
spec and final user-facing text reviews) and the pinned PR reviewer are exempt and keep their own requirements.

### Watchdog

Immediately after the resume protocol, before delegation, resolve the installed scode-build-goal skill’s
scripts/watchdog with realpath. Follow its Resource watchdog instructions in full. Keep
`farhelm-plan-sandbox-idle-shells-watchdog.json` in the executing checkout’s parent outside records. Reconcile a fresh
predecessor by logged handles or its recorded sampler pid before starting yours. Log handles, delivery method, paths and
state at handoff. Watch checkout, home, system temp, status directory and session scratch with repeated --path
arguments. Restart to cover additional worktree or build filesystems. Sample every 60 seconds. Retain defaults (disk
below 5 GiB or a quarter on volumes under 20 GiB, or under both 10% and 20 GiB, memory including cgroup under both 10%
and 4 GiB).

Prove delivery on separate throwaway scratch files each session at --interval 5. Verify --synthetic-alert, a killed
sampler’s exit, and --stall-after 2 with observer first detecting STALE within two missed intervals. Stop the trials.
Run observe then sample with --status on both. In Codex use separate skillette-codex-wake-on-exit runs, observe
--exit-on-event first. Acknowledge owned callbacks, replace an exited observer (10 on event), check the sampler log and
stop and replace a stalled sampler, then check again. In Claude Code use two 30-minute Monitors and rearm both together
on expiry. Without verified delivery run a background sampler with explicit checks. Never poll on a timer.

Run check --status before each workload launch and at natural boundaries, including startup. Pause launches on shortage,
missing Deno or monitoring failure. Act on alerts, reclaim only owned disposable work, stop responsible delegates if
needed and restore failed monitoring. On repeated failure before first sample or persistent read failure log the blocker
and wait for the next natural boundary to retry. Resume launches only after a passing check. Stop owned monitors at
close.

### Scope and review

Before a substantial departure, or another repair round after repeated corrective reviews, have a fresh independent
agent at your model and effort review the request, answers, outline, diff and proposed change, necessity and rejected
simpler alternative. Use this charter.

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

Bound delegates to the agreed outline. Leave unapproved mechanisms out and report dependencies. Decide routine forks
within scope after reassessment. Never log your way into a scope change, weaker guarantee or omission. Continue
independent authorized work. If an unresolved choice needs the maintainer, block per step 10. Never ask anything in
conversation, even optional questions. Put things to know and possible follow-ups in the report.

Use jjstack for a linear stack of small coherent draft PRs from the step-6 main@origin base or this plan’s resumed
stack. Never build on another plan, rebase mid-run, mark ready or merge. Use
`plan/sandbox-idle-shells/<nn>-<short-name>` bookmarks. Restructure corrections into their owning commits including
earlier open PRs. Follow root AGENTS.md for commit messages, changelog fragments, documentation and validation. Remove
the covered TODO in the last code PR. Never edit plans/ or website docs pages or screenshot specs. Check the claim and
push records before every bookmark push per step 9.

For every PR require one fresh-context **Opus 5.5 at high effort**. Give it the resolved checkout root, exact range or
bookmark, acceptance criteria and private findings file. Review for general correctness (bugs, unhandled cases, broken
invariants, behavior against this goal), design fit and simpler alternatives, and idiomatic code. Report most severe
first with file, quoted code, defect and smallest fix. Edit nothing and touch no VCS state. Resolve findings before
moving on.

Done when the open stack achieves this goal, every PR has passed its gates and the latest Decisions are satisfied.
Deliver and close separately under steps 11–12. Leave the effort brief, status, direction, decisions, review section and
new TODOs to plan review. In the delivery report reassess what this increment taught us about per-place readiness,
creation and launcher behavior, outstanding agent selection questions and whether to plan Wave 3 alone, include Settings
work or stop.

## Effort

`efforts/disposable-environments-and-tensorlake-v1.md`

## Spec compliance

Read the linked brief’s Constraints and Wave 2 boundaries, root AGENTS.md and the spec-for results for actual paths and
affected parts. Keep Podman experimental. No later waves, agent installation, new credentials, migration of host
identity or existing CRUD routes, real provider spend or live install work. Update the owning product and module rules,
manifests, enforcement and affected fixtures **in the same PR as each behavior**. Keep shared obligations in the helm
environment contract. Preserve prior history, append confirmed decisions with source and date per R-SMCM7, retire
removed IDs in their owning histories.

Run the step 8 and 11 spec reviews per plans/.agents/executing.md and .agents/spec-compliance-review.md, “Repeating a
review”. Block on any unlisted change needing the maintainer. Verified local text and spec corrections do not restart
ordinary review, scope reassessment or unaffected runtime checks.

### Must honor

- R-48XTJ R-0GR9Q R-H9ZJQ R-C2J4H R-YVY2M keep provider policy exhaustive, wording in environment and environment_ui and
  lifecycle out of the supervisor.
- R-0GZCQ R-KJ5VF R-S6GA7 R-CWTPV R-PPPBX R-3FF5Q keep shared operations consistent, admitted work owned and errors
  visible.
- R-G5W07 R-7P9NS R-Y8JWQ R-SRMYE R-36WYV R-W8CDF R-NCAFY keep fresh status, tab identity, upgrade rejection and
  interrupted-start safety. R-2P4J5 R-G76VW preserve voice holds.
- Sandbox sessions R-4TF9J R-W3T7H R-N0VYH R-VX6TW R-5Y41Z, Tensorlake hosts R-0QQ0X R-JGN2F R-6HA0W R-HBM0E R-V9CHH —
  “Leave manual Suspend consent, provider timers, lifecycle, cause ... unchanged” includes fresh activity prompts,
  user-driven Resume and idle failure logging.
- environment R-0404Z R-4EN7D R-5KNES, preferences R-563PC — “full interval resets” keeps per-host locking, validation
  recheck, attribution, default and Off semantics.
- proto R-BHMV9 R-62WE3 R-GHG95 R-AF6SM, supervisor/service R-3SF5E — “bump ... with hello rejection” preserves
  incompatibility handling.
- supervisor/service R-0XJD7 R-17MFR, session_list R-YC0FY, procs R-T2GB1 — “Remove only the dedicated child sampling”
  preserves listing bounds, rejection and ordinary process attribution.

- Keep raw status distinct from displayed Waiting and cached rows. Preserve listing bounds and manual and grouped
  actions. (R-PHRDP, R-12H9H, R-13BRV, R-PR742, R-39S32, R-MYHGM, R-KS7NC, R-YRP81, R-87FAP)
- Reconcile the prior decision. Reject skew at hello, preserve cached rows, restart continuity and hint timing.
  (R-4DGJ9, R-F64VS, R-0776A, R-7H7DZ, R-HECB1, R-JS9B1, R-5V0X2, R-FZ8NX, R-7J8AC, R-X1JQC, R-5519D, R-R609P, R-ZD6E6,
  R-FGV3A, R-F0JX5, R-H5R6G)
- Use live status for decisions. Keep input and recording holds, agent anchors, tab order and cleanup. (R-9X5HR,
  R-JM7BE, R-F0H4X, R-BDDCN, R-NDD3T, R-3N5WK, R-4MQ7F, R-RVNEP, R-YDVED, R-06A3M, R-690V3, R-A2BX8)
- Keep permanent host formats, main shell status, the existing preference and the Podman exclusion. (R-KMQPJ, R-T1YQK,
  R-A4QZ1, R-CR7XB, R-HXPNJ, R-59V36, R-JTDBW, R-2743Q, R-GP73S, R-GHMEC, R-0Y8GN)
- Keep upgrade guidance, accessible warning, live rechecks under lock, full resets and no automatic Resume. (R-A3JGM,
  R-15A3P, R-R6TZG, R-DMXPN, R-JXX48, R-5T2HF)
- R-66XZH R-906SP R-57NB0 R-X6EM7 keep terminal host formats permanent. R-D2FPQ stops outbound tunnel claims on
  suspension. The retained listeners in R-8K2DW are helm-side localhost listeners.
- R-KT45S R-BN9KY R-569FE R-RCF9H R-X654M R-9TEP1 preserve agent authority, secret handling and outbound boundaries.

### Must change

The maintainer approved the following wording on 2026-12-21. Preserve unchanged clauses and enforcement. The baseline
precedes dependent plans. Compose later additions with earlier edits.

#### R-AM9XZ

Current

> Summary: While connected, Farhelm automatically suspends an idle billed sandbox (session-owned or standalone) after
> the configured timeout (default 30 minutes, adjustable or off in Preferences) and a fresh live check (blocking
> activity and timer resets in detail). After disconnect Tensorlake's idle timeout still applies (30 minutes for session
> sandboxes, 24 hours for standalone on Usage Credits).
>
> ### R-AM9XZ: Idle suspension while connected
>
> An open supervisor connection counts as activity for Tensorlake. Farhelm times the whole host independently, starting
> fresh on helm startup, connection or Resume. Active terminal and direct-agent input resets the clock. A focus event,
> resize, pointer movement without a button or scrolling alone does not. The full interval must pass after blocking
> activity clears. A disconnected host, a failed, pending or incomplete session listing, provisioning, an in-flight
> session mutation (including an attachment upload, launch and single or grouped Stop and suspend) or an approval
> pending for an agent on this host prevents auto-suspend. A pending approval counts on the asking host only. The helm
> checks again with a fresh, complete supervisor listing before suspending. Running and Unknown block, even if the
> session is marked blocked. Waiting, Idle, Exited, Error and Interrupted permit suspension. An extra shell tab blocks
> when it has a running child or the supervisor cannot verify that it has none. Idle tabs and a host with zero sessions
> are eligible. Traffic through outbound or localhost tunnels and file downloads are not activity signals, so a sandbox
> used only through them can be suspended; its tunnel listeners stay and work again after Resume (R-8K2DW). An open
> voice recording counts on the target host just like an upload (R-2P4J5). The desktop app tells the helm when the
> recording opens and ends. Opening the microphone, listening and waiting for a replacement input all block idle
> suspension. The full idle interval starts over when the recording ends or is cancelled. If the window disconnects from
> the helm, is displaced by a newer connection or the app quits, the recording stops counting even if the helm never got
> the end message. The desktop app cancels the recording after ten minutes opening a microphone (including during a live
> switch) or ten minutes paused waiting for a replacement input. This releases the hold and restarts the full idle
> interval (R-2P4J5). Once the first buffer arrives, the recording limit counts audio samples. If the stream then stops
> delivering buffers without reporting an error, the sandbox can stay awake and billing indefinitely until the recording
> ends or the window disconnects (accepted). When the helm goes away the two-minute silence limit still applies
> (R-G76VW). Tensorlake's disconnected fallback is 30 minutes for session sandboxes (R-KGN2Y) and 24 hours on Usage
> Credits for standalone hosts (R-5NZCP, R-V9CHH), even with Farhelm's timer off.

Approved

> Summary: While connected, Farhelm automatically suspends an idle billed sandbox (session-owned or standalone)
> regardless of jobs in extra shell tabs, after the configured timeout (default 30 minutes, adjustable or off in
> Preferences) and a fresh live check (blocking activity and timer resets in detail). After disconnect Tensorlake's idle
> timeout still applies (30 minutes for session sandboxes, 24 hours for standalone on Usage Credits).
>
> ### R-AM9XZ: Idle suspension while connected
>
> An open supervisor connection counts as activity for Tensorlake. Farhelm times the whole host independently, starting
> fresh on helm startup, connection or Resume. Active terminal and direct-agent input resets the clock. A focus event,
> resize, pointer movement without a button or scrolling alone does not. The full interval must pass after blocking
> activity clears. A disconnected host, a failed, pending or incomplete session listing, provisioning, an in-flight
> session mutation (including an attachment upload, launch and single or grouped Stop and suspend) or an approval
> pending for an agent on this host prevents auto-suspend. A pending approval counts on the asking host only. The helm
> checks again with a fresh, complete supervisor listing before suspending. Running and Unknown block, even if the
> session is marked blocked. Waiting, Idle, Exited, Error and Interrupted permit suspension. Input in extra shell tabs
> still resets the timer. Processes in those tabs do not block suspension. A host with zero sessions remains eligible.
> Traffic through outbound or localhost tunnels and file downloads are not activity signals, so a sandbox used only
> through them can be suspended; its tunnel listeners stay and work again after Resume (R-8K2DW). An open voice
> recording counts on the target host just like an upload (R-2P4J5). The desktop app tells the helm when the recording
> opens and ends. Opening the microphone, listening and waiting for a replacement input all block idle suspension. The
> full idle interval starts over when the recording ends or is cancelled. If the window disconnects from the helm, is
> displaced by a newer connection or the app quits, the recording stops counting even if the helm never got the end
> message. The desktop app cancels the recording after ten minutes opening a microphone (including during a live switch)
> or ten minutes paused waiting for a replacement input. This releases the hold and restarts the full idle interval
> (R-2P4J5). Once the first buffer arrives, the recording limit counts audio samples. If the stream then stops
> delivering buffers without reporting an error, the sandbox can stay awake and billing indefinitely until the recording
> ends or the window disconnects (accepted). When the helm goes away the two-minute silence limit still applies
> (R-G76VW). Tensorlake's disconnected fallback is 30 minutes for session sandboxes (R-KGN2Y) and 24 hours on Usage
> Credits for standalone hosts (R-5NZCP, R-V9CHH), even with Farhelm's timer off.

#### R-0AT2H

Current

> Summary: Status decides manual Suspend's activity question and feeds the live auto-suspend check. A wrong reading can
> skip or add that question, or suspend an active session after the idle timeout. Suspend preserves frozen processes.
>
> ### R-0AT2H: Status and suspension
>
> Manual Suspend can ask unnecessarily or skip a question on a mistaken reading. Even a fresh live listing can
> misclassify a working agent as idle. The helm resets the timer on user input, but a quiet active session can still
> freeze. Resume continues the frozen processes (R-S5M76). This risk is accepted. Conversely, a reading stuck at Running
> or Unknown keeps the sandbox running and billing while connected until the reading changes or the user suspends it.

Approved

> Summary: Status decides manual Suspend's activity question and feeds the live auto-suspend check. A wrong reading can
> skip or add that question, or suspend an active session after the idle timeout. Suspend preserves frozen processes.
> Even with correct status, idle suspension can freeze running commands in extra shell tabs until Resume.
>
> ### R-0AT2H: Status and suspension
>
> Manual Suspend can ask unnecessarily or skip a question on a mistaken reading. Even a fresh live listing can
> misclassify a working agent as idle. The helm resets the timer on user input, but a quiet active session can still
> freeze. Resume continues the frozen processes (R-S5M76). This risk is accepted. Conversely, a reading stuck at Running
> or Unknown keeps the sandbox running and billing while connected until the reading changes or the user suspends it.
> The activity check uses session status, including for a shell session. It does not sample jobs in extra tabs.

#### R-655AB

Current

> Summary: Farhelm automatically suspends idle standalone and session-owned Tensorlake sandboxes after the timeout in
> Preferences, unless turned off (blocking activity in R-AM9XZ).
>
> ### R-655AB: Automatic suspension
>
> R-AM9XZ applies to both kinds of sandbox, including a standalone host with no sessions.

Approved

> Summary: Farhelm automatically suspends idle standalone and session-owned Tensorlake sandboxes after the timeout in
> Preferences, unless turned off, even with running jobs in extra shell tabs (blocking activity in R-AM9XZ).
>
> ### R-655AB: Automatic suspension
>
> R-AM9XZ applies to both kinds of sandbox, including a standalone host with no sessions. Typing in those tabs still
> resets the timer.

#### R-QC2AG

Current

> Summary: The helm uses the saved Tensorlake API key as a bearer token only for user actions (detail) and, on
> registered sandboxes, status checks before dialing or while suspended or suspending and idle auto-suspend when enabled
> (R-AM9XZ).
>
> ### R-QC2AG: Tensorlake API calls
>
> At `https://api.tensorlake.ai`, user actions cover Test (list sandboxes), Add host/setup, Delete sandbox (R-ZSN74),
> recipe build, preparation and deletion (R-G6YCY, R-YT976), session launch/Delete, Suspend/Resume and listing/deleting
> leftovers, including completion checks and cleanup on failure.

Approved

> Summary: The helm uses the saved Tensorlake API key as a bearer token only for user actions (detail) and, on
> registered sandboxes, status checks before dialing or while suspended or suspending and idle auto-suspend when enabled
> (R-AM9XZ).
>
> ### R-QC2AG: Tensorlake API calls
>
> At `https://api.tensorlake.ai`, user actions cover Test (list sandboxes), Add host/setup, Delete sandbox (R-ZSN74),
> recipe build, preparation and deletion (R-G6YCY, R-YT976), session launch/Delete, Suspend/Resume and listing/deleting
> leftovers, including completion checks and cleanup on failure.
>
> Meaning of the reference to R-AM9XZ (record in history, no change to the API list) While connected, the helm may use
> the saved Tensorlake API key to auto-suspend either kind of billed sandbox after the configured idle interval even
> when a command is running in an extra shell tab or its activity is unknown. The command freezes until Resume. Input in
> that tab still resets the timer. Keep the fresh complete listing, agent status, recording, approval and operation
> checks, manual consent and disconnected timeouts unchanged.

#### Edits following from settled behavior

Apply each edit with the corresponding implementation step. Current summaries identify the baseline. Keep inherited
edits from prerequisite plans and align details and enforcement.

- R-DPFP7 currently “Since protocol 108, a fresh `SessionList` reports `TabInfo.has_running_children` for each shell
  tab. True includes tabs whose activity the supervisor could not verify.” Remove this promise and its enforcement.
  Retire the ID in proto history, retaining the protocol 108 decision.
- R-A6F63 currently “Only `ListSessions` samples shell children, once off the async runtime across live tabs. It reports
  `has_running_children` for a running direct child or an unverifiable sample (failure cases and races below).
  Single-session replies leave it false.” Remove this promise and its enforcement. Retire the ID in supervisor service
  history.
- R-MQYER currently “The supervisor owes a hint when a listed value changes, except for shell children sampled on demand
  (R-A6F63). Serving a listing never earns a hint.” Replace summary with “The supervisor owes a hint when a listed value
  changes. Serving a listing never earns a hint.” Delete “Changes in shell children alone earn no hint (R-A6F63).”
- R-9HWHF currently “The 30-second backstop poll raises an event only on change. It picks up shell activity sampled on
  demand (R-MQYER), missed hints (bugs) and hints delayed by saturation (accepted gap, R-B18YY).” Delete “shell activity
  sampled on demand (R-MQYER),” from the summary and “Shell children are sampled on demand (R-MQYER), so their activity
  can change between polls without a hint.” from detail.

### Concern checks

- R-3BX7G yes. Proto, grid, direct_agent, launch, agent-relay, agent-credentials and durability-and-upgrades require the
  coordinated wire cut and skew rejection.
- R-ZM4W8 yes. Both store contracts, settings-and-preferences and durability-and-upgrades govern compatible reads,
  scrubbed transfers and restart behavior. Read old cached listings.
- R-6D400 and R-QMPWJ no. No terminal host handshake, stream, adoption, retained executable or conversation change.
  R-RDJKN and R-C5698 no installer, updater, packaging, feedback or release changes. No CLI or agent terminal interface
  changes.
- Yes to the background suspension scope. Manual consent stays fixed. See security R-XJC7V R-QC2AG R-XYM7C and
  environments-credentials. No new destination, credential flow or branch outside the provider or harness maps.

## Release note

No release note needed.

# Keep OpenCode commands in their own session

## Original request

**Keep OpenCode 2.x's tool commands inside their session.** By default an OpenCode 2.x TUI attaches to one per-user
background service (`opencode serve --service`, started by whichever OpenCode needs it first and detached from it), and
that service's `opencode-pty daemon` runs the tool commands of every TUI attached to it. Checked by hand on v2.5.1
outside Farhelm (2026-12-09, no drift run): a second TUI's `sleep 45` ran as a child of the service the first TUI had
started. Under Farhelm, that puts one session's commands in another session's process tree and scope, out of reach of
its own Stop and Delete, the hazard Codex's `--no-daemon` closes (R-ZW5KV). With `--standalone`, the TUI starts a
private `opencode serve --stdio` child and the command ran under it, but that server and its pty daemon call `setsid`,
so check how Stop treats them before relying on it. Likely fix: pass `--standalone` for OpenCode where Codex gets
`--no-daemon` (`farhelm_args` in `crates/farhelm-supervisor/src/agent_kind/mod.rs`), plus a drift check that a tool
command stays in its session.

## Goal and implementation outline

Keep a tool command started from an OpenCode 2.x terminal under the Farhelm session that requested it. Stopping or
deleting that session should reap the command within Farhelm's ordinary cleanup limits. The corresponding action on a
different session must leave it alone. Treat the observation in the request as the hypothesis to exercise in Farhelm. No
change to model selection, permissions, hooks, status, tracking, Restart availability or teardown policy. This plan has
no prerequisite.

Approved decision for `opencode-session-commands`. Apply to new launches under an updated supervisor, including a
one-time named start, wrappers, Replace or inherited copies of older launch definitions, and custom commands declaring
OpenCode. A command that cannot take the flag needs adapting. A vendor rejection after successful exec is an ordinary
exit. Replace can therefore retire the original session even if OpenCode exits at once. Keep the existing Replace
ordering and document that risk. Leave undeclared commands, other generic launches, legacy launches, running processes
and any existing shared service alone. Check the full two-week support window under R-J5SR4 before relying on the flag.
If still-supported releases cannot take it or ordinary standalone tool commands escape the existing teardown, block on
that tradeoff with evidence. Do not silently fall back to shared execution, parse user commands, probe versions in the
product, or broaden cleanup.

### Implementation outline

Build one fix PR with the tests, the rule edits and the routing changes listed in Spec compliance.

Adapt the supervisor's argument expansion rule R-V7NRR for launch harnesses sharing one integration kind.
`LaunchHarness::OpenCode` maps to `AgentKind::Generic`, which has no reporter. Use the stored
`SessionLaunch::agent_type()` at the existing expansion boundary (e.g. carry the explicit declaration with
`FarhelmArgsMode::of`). Put the exhaustive argument decision in `crates/farhelm-supervisor/src/agent_kind/mod.rs`,
update its map and use it in `service/core.rs`'s `with_farhelm_args_using`. Keep the existing per-kind path for reporter
arguments. Where no integration exists, let the harness decision supply arguments or the usual empty value. Correct
stale helper and test documentation assuming an empty expansion whenever there is no reporter. Expand the OpenCode
placeholder once to the single literal word `--standalone` even with hooks off, without creating a reporter,
notification or hook environment. Reuse the same expansion for literal argv and the shell renderer. Keep the helm's
stored words, display, fingerprints, wrapper prefix, selector and literal prompt placement intact. The supervisor sees
even launches copied verbatim from before the fix. No wire, schema or installation change.

Update the OpenCode and custom command pages under `website/src/content/docs/docs/agents/` and clarify the no-reporter
distinction in `website/src/content/docs/docs/how-it-works/agent-hook-injection.md`. Cover flag placement, incompatible
custom arguments, upgrade scope, any observed vendor warning and cleanup limits. Keep the existing model behavior
independent. Follow `AGENTS.md`, "Changelog fragments", and remove only the source TODO in this PR.

## Evidence and acceptance

- Extend the supervisor's `farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting` test and shell-rendering
  cases. Pin actual expansion for fresh and named launches, copied definitions, wrappers, prompts and declared commands,
  including hooks off. Representative cases suffice. Reuse `crates/farhelm/tests/e2e/structured_launches.rs` to check
  the actual argument beside the unexpanded stored launch. Verify no leakage into other Generic launches or undeclared
  commands with the same executable, no duplicate Farhelm insertion, no legacy change, and no effect on Codex or
  registered custom agents.
- Trace Stop and Delete through the existing supervisor teardown and sweep. A new Unix session ID alone does not change
  cgroup membership or parentage. Verify cleanup while the private server, pty daemon and a tool command are alive. Use
  `stop_kills_an_unmarked_child_of_a_reparented_daemon_via_closure_seeding`,
  `a_scope_launched_stop_kills_through_the_cgroup_without_the_marker_sweep` and `delete_kills_the_whole_process_tree` in
  `crates/farhelm/tests/e2e/session_lifecycle.rs` for the portable sweep, Linux scope and Delete. Only extend the
  existing fake-agent cases if they miss a concrete failure. Keep the existing limits on reparented processes without
  readable markers. Confirm unrelated work survives. The main terminal host itself survives Stop and ends on Delete.
- Extend the opt-in OpenCode base case in `crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs` and its
  description in `docs/harness-drift-tests.md`. Use the ordinary real reply as the first session. One session alone
  could be the one that started a shared service and appear to pass an ancestry check. Exercise a real tool command in a
  second OpenCode launch while the first is live, using the existing isolated supervisor, `DriftEnv::in_work` and
  `with_session`, prompt helpers and OpenRouter model configured by the drift suite through `OPENCODE_CONFIG_CONTENT`
  with the launch model unset. This does not require the separate OpenCode model fix.
- Reuse `RECORD_TREE`, `wait_for_chain` and `chain_entries` from the Codex probe with fresh output. Share the root and
  identity checks where they match. Require the command's ancestry to reach the second terminal's pinned live child
  (`child_root()` by PID and start time). Recheck the root after recording. On a scoped launch the command must also be
  in that launch's scope. Accept intermediate Unix session leaders here. Preserve Codex's stricter verdict and negative
  control. Update the Codex-only probe comments and dispatch. Avoid starting a shared OpenCode service as a control.
  Keep the command alive until Stop, check the recorded command and intermediate identities below the root are gone
  after Stop and the first session survives, then clean up owned sessions on all paths. Use bounded waits on evidence,
  reject partial chains and early exits, and never signal by program name. Pin the differing verdicts for nested session
  leaders and a wrong root. Reuse existing tests for a recycled PID and a broken chain.
- Follow `AGENTS.md`, "Tests and validation", including the test authoring checklist and recorder. Run targeted
  supervisor, non-vendor drift helper and lifecycle tests, spec and documentation checks.

The maintainer authorized the executor to run the installed OpenCode base case with
`--no-upgrade --category base --harness opencode` per `docs/harness-drift-tests.md`. It uses the configured OpenRouter
login, can accept workspace trust in the temporary directory and spends real turns. No unattended login, agent upgrades
or touching the live Farhelm. Distinguish unavailable setup from evidence against the fix. If setup is unavailable,
compile the case, run the deterministic checks and report the unverified live behavior. A real containment failure
requires resolution or a block.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/opencode-session-commands` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Continue the same record if already opened during claim setup. If it exists, read it all and reconcile
earlier work with the checkout, open PRs and latest decisions before resuming. Otherwise start fresh. Follow that file's
"When records are pushed". Log consequential choices as **DECISION** when made, including alternatives and reasons.

Use no-workhorse mode. Stop any active galaxy-brain orchestration. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Do not delegate your own work to a weaker model or lower effort. Consider same-model, same-effort
sub-agents when they save time without costing quality. Isolate concurrent writers in separate worktrees or jj
workspaces and integrate their work yourself. Give each a bounded task inside the outline. If it needs a new mechanism,
have it leave that part unbuilt and report the dependency, incomplete work and checks. You own the stack. The resume
check, cold reads and spec reviews under `plans/AGENTS.md`, "Sub-agents this file requires", are mandatory and exempt
from delegation restrictions. Use native fresh contexts for those. For other reviewers use a native fresh context or
`scode-harness-shellout` when the demanded model is unavailable natively.

### Resource watchdog

Immediately after resume setup and before any delegation, including the resume check, start the Deno watchdog. Resolve
`scripts/watchdog` next to the installed `scode-build-goal` skill with `realpath`. Use
`farhelm-plan-opencode-session-commands-watchdog.json` in the parent of the executing checkout as the status file,
outside the record. Log its resolved path, watched paths, delivery mechanism and handles, including run IDs and
directories. Carry the running state through handoffs. On resume reconcile a fresh heartbeat first. Stop earlier
monitors by their logged handles where possible, otherwise stop the confirmed earlier sampler by its recorded pid before
starting your own. Ignore callbacks for runs you did not arm.

Run `sample --status <file>` every 60 seconds using one continuous sampler. Give it a `--path` each for the checkout
root, home, system temporary directory, status file directory and your scratch directory. Restart with any worktree or
build directory on another filesystem added. Missing paths count at the nearest existing parent. Use default alerts for
disk below 5 GiB (a quarter of capacity below 20 GiB) or below both 10% and 20 GiB, and available memory including
cgroup limits below both 10% and 4 GiB. Expect one alert, another per further quarter lost and one on recovery.

- In Claude Code arm `observe --status <file>` first and the sampler second under separate 30-minute Monitors. Treat
  each output line as a notification. Expiry is routine, early exit is failure. Whenever either needs rearming, stop the
  other and rearm both in that order, then check.
- In interactive Codex use the `skillette` skill's `skillette-codex-wake-on-exit` entry for two separate runs. Arm
  `observe --status <file> --exit-on-event` before the sampler since it relays only new events. Then check and continue.
  Callbacks arrive at turn boundaries. The sampler should never exit. Acknowledge callbacks, rearm the observer after
  its exit 10 on an event or newly stale heartbeat (two sample intervals), then check and act. For STALE first stop the
  hung sampler through its own wake-on-exit stop handle, inspect its stdout log for missed alerts and restart it after
  the observer. Use only owned handles.
- Prove delivery each session before the real monitors. Use fresh scratch status files and the same mechanism with
  `--interval 5`. Confirm `--synthetic-alert` delivers ALERT, killing a throwaway sampler by its status pid reports
  exit, and an observer armed before a sampler with `--stall-after 2` reports STALE within two intervals of the missed
  sample. Stop the throwaways. If unavailable (including one-shot Codex) or verification fails, log why and use a plain
  background sampler with boundary checks. Do not poll or lengthen the interval. Process exit alone cannot deliver
  intermediate alerts. Without Deno pause launches until available.
- Run `check --status <file>` before every workload launch including the first on resume, after arming, at delegate
  returns, PR completion and handoffs. On ALERT, WORSE or a shortage pause launches. Free only your gated worktrees and
  owned build leftovers, wait for or stop the responsible delegate. Log a blocker if still short. On STALE, ERROR,
  monitor death, stale heartbeat or unreadable source, pause launches and restore monitoring, stopping a hung sampler
  before replacing it. If a replacement dies before sampling or a source remains unreadable, log a blocker and wait
  until the next natural boundary to retry. FRESH and RECOVERED need only the check. Resume launches only on a passing
  check. Stop owned monitors at close using TaskStop, wake-on-exit stop or the owned fallback process.

### Scope and decisions

Before a substantial departure from the outline, or before another round of repairs to a repeatedly corrected component,
reassess its necessity. Use a fresh reviewer at your own model and effort, reusing a suitable independent checkpoint
where possible. Give it the request, decisions, outline, repository constraints, implementation paths, current diff,
proposed change, why it is needed, the simpler alternative ruled out and a private findings file. Use this charter in
full.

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

Decide routine forks within scope, including close reuse decisions after reassessment. Remove unnecessary machinery
while preserving the agreed behavior. A review or a log entry cannot authorize wider scope, a weaker guarantee or
omitted behavior. Use an agreed fallback or pause dependent work, finish independent work and block under
`plans/.agents/executing.md`, "Executing one plan", step 10. Never ask anything in conversation, even an optional
question or offer. Put useful caveats and possible follow-ups in the report. Later Decisions win. When they narrow
scope, remove the excluded work and its gates.

### Stack and review

Use `jjstack` to build a linear stack of small reviewable draft PRs on `main@origin` or resume this plan's own open PRs
per step 6. Use `plan/opencode-session-commands/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold
corrections into the right PR, including earlier runs' PRs, and avoid intermediate churn. Leave every PR draft and never
merge. Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation". Apply the
"Instructions by path" reading list and the documentation pass. Remove the covered entry from `TODO.md` in the last code
PR. Never edit `plans/` as part of the stack. Only queue commands move its state.

Before finishing each PR, require a single independent fresh-context reviewer on **Opus 5.5 at high effort**. Pin that
model and effort. Supply the executing checkout's root, the PR's exact commit range or bookmark, the acceptance
criteria, the rules that apply, a private findings file and this charter. For changes to tests or fixtures, also supply
the full text of `.agents/test-authoring.md` verbatim.

> Check the PR for correctness (bugs, missed cases, broken invariants and behavior against the acceptance criteria),
> design (fit with the codebase and goal, and whether a simpler design would do) and idiomatic use of each language.
> Write findings to the named file, most severe first. For each, give the file, quote the code, explain what's wrong and
> suggest the smallest fix. Change nothing else and touch no version-control state.

Address the findings before moving on. This gate is separate from the required spec reviews.

The goal is met when the open PRs together meet the acceptance criteria and latest Decisions and each has passed its
gate. Then complete the whole-stack spec review and delivery under steps 11 and 12, including the report and close. The
release note is for release curation only.

## Spec compliance

### Must honor

- R-48XTJ — Keep the harness decision exhaustive and in its mapped home.
- R-JZ3D1 — Keep process observations and cleanup inside the test run.
- R-AZJV7 — Do not carry bare process numbers across unbounded waits.
- R-7NVTN — Add no startup sweep, inter-process lock or ownership marker.
- R-3EAYV — Preserve the Bash command and wrapper paths.
- R-0T985 — Protect ordinary session isolation without promising a new security boundary.
- R-RCF9H — Ship no vendor login.
- R-B6ZV0 — Stop the program tree before tabs, retaining the session and main view.
- R-YXP5M — Preserve Clone's stored choices and command declaration.
- R-QK6P5 — Copy Replace's launch exactly except for guarded recomposition.
- R-5ET5A — Replace still creates before deleting.
- R-FZD2N — Keep the same ordering for Replace with.
- R-K3WPG — Delete the session and its terminals.
- R-W1MDY — Give the program grace and settle cleanup before retiring the row.
- R-1N89H — Leave failed Delete retryable.
- R-RW2D3 — Do not excuse failures affecting another session as incomplete tracking.
- R-J5SR4 — Verify flag support across the two-week window.
- R-VPWKV — Require no vendor configuration change.
- R-H041Z — Retain generic activity readings.
- R-V10HW — No instructions pointer.
- R-WZ1M0 — No blocked-agent instruction.
- R-T520N — Document any resulting vendor warning.
- R-3XDE5 — Keep Restart unavailable without capture and resume support.
- R-4JAN2 — Keep conversation integration requirements unchanged.
- R-C7SQB — Treat the selector as one-time input.
- R-XAP08 — A named OpenCode start still lacks Restart.
- R-S249S — No fallback when capture is absent.
- R-AHMF8 — Leave vendor configuration alone.
- R-H03G0 — Do not infer or repair command layout.
- R-QH23V — Preserve selected agent options.
- R-1R3C6 — Keep the wrapper prefix and agent type.
- R-TG9PR — Keep existing command declaration eligibility.
- R-A5AER — A declared command gets only its harness's capabilities.
- R-RH97X — Undeclared commands stay generic.
- R-FZ2CQ — Preserve reporting and resume eligibility by declared type.
- R-DMGBE — Keep stored commands independent of expansion.
- R-TGTSF — Never store a one-time selector in the launch.
- R-EKYNT — Pass the selector as a literal argument.
- R-ANCKG — No selector on command launches or new managed checkouts.
- R-CY72P — Keep the lack of later Restart clear.
- R-KY4QV — Keep prompt identity on keyed creates.
- R-Y27QW — Append the prompt after expansion.
- R-P62NG — No prompt in the stored launch.
- R-J5W6K — Run command text via noninteractive Bash.
- R-9811D — Keep all other shell source unchanged.
- R-14MQV — Preserve whole unquoted placeholder checks.
- R-9J7NV — Insert each shell argument single-quoted.
- R-4Y697 — Use the single required placeholder on declared commands only.
- R-4YZGR — Preserve direct exec for unwrapped and legacy launches.
- R-C35HY — Quote composed words after raw wrapper text.
- R-Z3TQ4 — Infer no agent type from the command.
- R-SRHNS — Use an argument for launch integration.
- R-ESR6G — Leave custom command flags to their author.
- R-158VX — Keep ordinary post-exec failures Exited.
- R-89FMC — Retain the three launch kinds.
- R-Q543M — Use the resolved stored value.
- R-NQHRB — Preserve raw prefix spelling.
- R-CWSC0 — Leave direct agents without placeholders.
- R-NZB2S — Keep compilation reproducible from selection.
- R-JB7V7 — Derive no resume command.
- R-DHX8N — Keep the final stored argument slot and no OpenCode resume command.
- R-KXBBT — Preserve placement for older copies.
- R-0BF8P — Keep named argv transient.
- R-N7W3Q — Inherit the exact stored launch.
- R-A2BX8 — Continue accepting what running sessions hold.
- R-SNEXS — Keep supervisor state under its own compatibility rules.
- R-ZD671 — Change no session-held spelling.
- R-BP4V9 — Preserve derived display and integration kind.
- R-MD34X — Keep create identity based on the unexpanded launch.
- R-W1XCE — Freeze existing encodings.
- R-NCDCD — Keep prompt binding separate.
- R-AR07K — Keep the stored JSON bound.
- R-1F0W7 — Retry only the agreed stored launch.
- R-K2W85 — Expand in Resume phase for a named start.
- R-TM4A8 — Count transient inputs in request bounds.
- R-F9K19 — Preserve no conversation reporting.
- R-ZW5KV — Keep Codex's leading flag.
- R-FMHBT — Re-expand at spawn only.
- R-Y307A — Preserve Goose's reporter exception.
- R-1555T — Inject nothing for registered custom agents.
- R-JWRWJ — No silent-hook warning for OpenCode.
- R-XBHY2 — Keep generic status sample counting.
- R-6G6MQ — Render from raw Bash source.
- R-9GVWJ — Limit Bash conversion to the launch spec.
- R-TP897 — Use the ordinary path inside containers too.
- R-FXNS8 — Preserve the session credential.
- R-EMBB6 — Preserve marker and environment meanings.
- R-SCDAF — Keep the launched agent in its own scope where available.
- R-JBGB5 — Replay an existing host without relaunching.
- R-KQHJK — Pin the host child with its start identity.
- R-EXVER — Leave the terminal host up after Stop.
- R-DCQ1C — End the terminal host on Delete.
- R-QNMRT — Use only this session's recorded hosts.
- R-PEZB3 — Pin the tagged host's child.
- R-FYA95 — End hosts after the sweep.
- R-8R2J8 — Treat markers as hints.
- R-JGQCF — Keep Stop's guards.
- R-2ABHP — Refuse Stop on terminal-less unconfirmed launches.
- R-TPVZ8 — Keep integration tests on real terminal hosts.
- R-A91E5 — Use a real terminal host in unit tests requiring a terminal.
- R-89EZQ — Keep Codex's leading flag separate from hooks.
- R-RA9ED — Preserve Codex's shared-service avoidance.
- R-07Q6M — Keep that protection for declared Codex commands.
- R-ANBTV — Preserve the agent-only reporter environment.
- R-K84W7 — Preserve legacy hook injection.
- R-7PZ55 — Do not add command-line inference.
- R-XAK2B — Retain legacy launches as stored.
- R-XMAS1 — Preserve legacy argument placement.
- R-ERPMS — Preserve wrapper position before the composed command.
- R-A2100 — Keep the prefix raw and quote Farhelm's words.
- R-EK891 — Preserve original prefix words in records and approvals.
- R-85Y2P — Users are responsible for forwarding arguments.
- R-65SFS — Keep model and effort options unchanged.
- R-BFYED — Keep the existing YOLO default.
- R-58YZZ — Keep the selected harness when typing a model.
- R-G8JK3 — Append literal prompt arguments after both fills.
- R-QCJFR — Require a resume command for silent-hook warnings.
- R-MN1BR — Add no hook warning for a standalone argument.
- R-JW1F1 — Preserve stored command copy semantics.
- R-SG24V — Preserve the named-start fingerprint.
- R-SEM24 — Keep the user-facing command display.
- R-5519D — Keep live sessions running across supervisor changes.
- R-5CS5T — Apply the same behavior locally and remotely.
- R-0776A — Allow each host to update on its own schedule.
- R-JS9B1 — Keep interoperability at a shared protocol version.
- R-PR8CE — Keep the launch spec internal.
- R-6TQQR — Review the session surface against `SHARED/running-sessions.md`.
- R-6EZDQ — Keep session-wide process ownership.
- R-KSHJ6 — No new cleanup pass on ordinary exit.
- R-QVMJE — Cover ordinary accidental detachment.
- R-690V3 — Include ordinary background helpers in teardown.
- R-TC54G — Preserve the exclusions for processes that leave the session.
- R-91B8Y — Keep teardown behavior consistent across actions.
- R-YQ043 — Use the scope where available.
- R-V41AF — Preserve the conditions for omitting the sweep.
- R-VWAAM — Keep unscoped cleanup within ancestry and marker limits.
- R-EWWP0 — A detached unmarked process can escape the portable sweep.
- R-MMTRR — Do not broaden the accepted cleanup limits.
- R-A2RY0 — Fail visibly on unconfirmed cleanup.
- R-TMNM3 — Confirm cleanup for each mechanism used.
- R-M2CHK — Preserve the unidentifiable-process exception.
- R-XEDC6 — Leave existing shared programs attributed to the first starter.
- R-XV11R — Preserve the accepted tmux scope limitation.
- R-S6GA7 — Keep accepted teardown server-owned.
- R-NVVVC — Reap on ordinary teardown.
- R-0GZCQ — Surface launch and cleanup failures.
- R-569FE — Preserve ordinary mistake guards.
- R-HZN54 — Keep the default model.
- R-DZD9X — Preserve model qualification.
- R-Y8VWY — Preserve YOLO and no effort.
- R-ZMSBZ — Preserve generic status and no tracking.
- R-K14V2 — Keep OpenCode without a stored resume or Restart with.
- R-9BQA6 — Keep Cursor generic.
- R-AF6SM — Support compatible mixed builds.
- R-BHMV9 — Require no new peer behavior.
- R-MH24P — Keep the helm's permission validation.
- R-KXF2K — Keep fingerprint bytes.
- R-E8RX5 — Leave stored launches immutable outside Restart with.
- R-8J5JV — Refuse ineligible restarts before stopping.
- R-89YGK — Preserve inherited intent and destination trust.
- R-XX7N9 — Promise no new environment variables.
- R-1K60C — Keep agent Stop's full scope.
- R-XSZ2K — Keep agent Delete on the UI path.
- R-T0VGE — Honor the explicit declaration.
- R-HQ0R3 — Keep named eligibility unchanged.
- R-P3M2C — Copy stored launch unchanged except trust.
- R-FE9CH — Do no cross-host translation.
- R-EA1D2 — Send the initial prompt once.
- R-26DT9 — Preserve OpenCode prompts.
- R-A4QZ1 — Keep leftover background jobs in scope.
- R-9BG71 — Preserve liveness guards.
- R-J8PDG — Keep hooks out of real vendor configuration.

### Must change in the fix PR

Keep the ID and the expansion test for R-V7NRR in `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`. Its current
summary reads

> At spawn `{farhelm_args}` becomes the declared kind's own arguments (asked for a start or a resume and never shown the
> command), and the kind's reporter settings are set on the agent process alone, after inherited reporter variables are
> scrubbed.

Replace it with

> At spawn the supervisor expands `{farhelm_args}` for the declared launch harness and phase (start or resume), without
> inspecting the command. Harnesses sharing an integration kind can require different launch arguments. The kind's
> reporter settings go on the agent process alone, after inherited reporter variables are scrubbed.

The current detail reads

> At spawn the supervisor replaces `{farhelm_args}` with the declared kind's own arguments
> (`AgentIntegration::farhelm_args`, asked for a start or a resume and never shown the command). It puts that kind's
> reporter settings in `LaunchSpec.env`, which the shim sets on the agent process alone, after scrubbing inherited
> reporter variables.

Replace it with

> An argument can be needed even when the integration has no reporter. For example, the OpenCode declaration
> distinguishes it from other harnesses using the generic integration, even in a command the user wrote. The shim puts
> reporter settings from `LaunchSpec.env` on the agent process alone, after scrubbing inherited reporter variables.

Approved new product rule in `CONTRACT/harness-opencode.md` (no current rule). Add a rule ID at execution, update the
part's scope, include the whole promise in the summary and cite the new tests.

> On a host with an updated supervisor, every new OpenCode launch gets `--standalone` through `{farhelm_args}` even with
> hooks off, including named starts, copies of older launch definitions and commands declaring OpenCode. Its tool
> commands run under that session within the ordinary process cleanup limits. A command or wrapper must pass the flag
> where OpenCode accepts it. An incompatible command, wrapper or OpenCode version outside the support window can fail
> visibly. Farhelm neither probes the version nor retries without the flag. Legacy launches, running processes and
> existing shared services keep their old behavior.

Approved addition to R-EM332 in `CONTRACT/agent-integration.md`. The current summary stays unchanged.

> Anything Farhelm attaches to a launch is invisible inside the session whether it works or fails: no terminal output,
> no non-zero exit, no agent-visible error (exceptions in detail).

Current detail

> This covers an agent launch, and a command launch that declares an agent type. Invisible means no output on the
> agent's terminal, no non-zero exit, and no error the agent's own UI can show, both when it works and when it fails.
>
> Exceptions: a line the vendor prints because of a flag Farhelm passes (R-T520N); a custom Codex command that cannot
> accept `--no-daemon` (R-TYPC1); Codex before 0.156.0 refusing that flag (R-0VWHZ); and Farhelm's own instructions
> pointer for the agent (R-ANJE2).

Keep those paragraphs and add this one at the end.

> An OpenCode launch may also fail visibly if a user-supplied command, wrapper or flag is incompatible with
> `--standalone`, or if an OpenCode version outside R-J5SR4’s support window rejects it. Farhelm does not retry without
> the flag.

Correct the R-FKKYZ summary in `crates/farhelm-supervisor/src/service/core/CONTRACT.md` to match its unchanged detail
and R-CWSC0. This is the named-start slot the fix relies on. Keep the current validation.

Current summary

> Before admission a named start's agent-only eligibility, raw selector and bounded executable argv are validated, with
> one whole Farhelm argument slot, no unfilled conversation slot and no placeholder program.

Revised summary

> Before admission a named start's agent-only eligibility, raw selector and bounded executable argv are validated, with
> no unfilled conversation slot and no placeholder program. A terminal agent requires one whole Farhelm argument slot. A
> directly integrated agent requires its unchanged start command with no such slot.

### Routing and boundaries

In the same PR add `harness-opencode` to `implements` in `crates/farhelm-supervisor/src/service/core/CONTRACT.md`. This
is where the supervisor uses the launch declaration for expansion. Add `process-cleanup` to `implements` in
`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` because its argument choice determines which session owns the
commands. Include `launcher-flow` and `hosts-connection` in core's `implements` to cover its existing home expansion
(R-A9P49) and installation identity (R-VDHBP). No behavior change there. Add `harness-opencode` to the custom commands
page mapping in `website/CONTRACT.md` and `process-cleanup` to the OpenCode and custom commands page mappings. The hook
injection page already maps OpenCode. The wrapper guide already requires forwarding all arguments. Recheck routing on
each path separately.

The helm compiler, protocol, GUI, reporters, store and launch shim retain their existing contracts. The supervisor uses
the existing declaration. No new wire type or peer assumption. R-5Y3MN's seven current suggestions and the two older
catalog entries are independent of this change. Leave that question to the model work.

### Planning concerns

- R-3BX7G — No. Same launch declaration and unexpanded arguments travel over the same protocol.
- R-6D400 — No. Terminal host protocol, kinds, checkpoints, replay and adoption stay unchanged.
- R-RDJKN — No. Only documentation changes on the website.
- R-ZM4W8 — No change to what is stored or read back. Checked both store contracts,
  `CONTRACT/durability-and-upgrades.md` and `CONTRACT/settings-and-preferences.md`. The slot always denotes the current
  launch arguments. It gains a word only at spawn. Stored values, preferences and fingerprints stay the same.
- R-QMPWJ — No. Running sessions keep all their interfaces. Old definitions are still accepted and legacy expansion
  stays as it was.
- R-C5698 — No installer, updater, uninstaller or release layout change.
- Cross-version formats and defaults — No schema, wire, stored default or snapshot fixture change. The version of the
  supervisor doing the launch decides what arguments to inject, independently of the helm.
- Restart survival — No. An update leaves live processes alone. Replace starts a new session.
- Installation and site — No layout, bundle or distribution change.
- Agent CLI or terminal — Yes for OpenCode's invocation and command ancestry. Checked `CONTRACT/harness-opencode.md`,
  `CONTRACT/agent-integration.md`, `CONTRACT/session-creation.md`, `CONTRACT/process-cleanup.md` and the supervisor
  integration and launch contracts. No change to the Farhelm CLI agents learn.
- Connections, credentials, trust or destructive actions — No new product action. Stop and Delete use the same
  boundaries. The opt-in test uses the existing vendor and trust setup only on its own workspace.
- Dispatch outside the maps — No. Use the supervisor's named harness decision point. Shared code passes through the
  declaration.

This change to the meaning of a launch argument is semantic. A file format trigger alone cannot detect it. Route the
affected manifests explicitly.

### Execution review

Run the fresh-context spec-compliance reviews per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
before the first push carrying each PR's spec edits and again on the whole stack before delivery, with every shard
covered. Fix and re-review findings, including incomplete coverage. A rule change needing the maintainer that this
section and later Decisions do not approve is a block under step 10.

## Release note

No release note needed.

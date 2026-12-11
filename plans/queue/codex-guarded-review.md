# Use “Approve for you” in Guarded Codex sessions

## Request

**Make Guarded mode for Codex use "approve for you".** Guarded mode for Codex does not seem to use "approve for you"
today, or at least it is not working, so sessions keep ending up in manual approval mode.

## Approved decision and acceptance

Ask Codex to review eligible requests automatically on every newly composed Guarded Codex launch. Keep the
workspace-write sandbox and on-request approval policy. Currently Farhelm chooses both but leaves the reviewer to Codex.
[Codex's approval guide](https://developers.openai.com/codex/agent-approvals-security/) and
[configuration reference](https://developers.openai.com/codex/config-reference/) describe the separate reviewer choice.
The launch override takes precedence over a personal setting for manual review. Reviews can use additional model calls.
Codex can refuse actions or still ask you, and managed policy can restrict reviewers. Promise the choice Farhelm passes,
leaving enforcement and support to the host's Codex. No probing, config edits, new toggle or fallback to weaker
permissions. Preserve ordinary launch failure reporting if Codex rejects the setting.

- Explicit Guarded and a new selection defaulting to it use the same flags for both start and resume. Include New and
  GUI Clone (carrying the source's choices), templates, Replace with, Replace as guarded instead, Restart with a valid
  edit or named conversation, and agent create and ordinary spawn, wherever these compile a Guarded Codex selection.
  Keep named starts and one-time prompts on their existing paths.
- Preserve running sessions and stored commands. Plain Restart uses the saved resume command. Plain Replace, agent clone
  and inherited spawn retain the saved permission arguments, with ordinary trust handling. Keep old keyed requests under
  the existing matching, refusal and recovery rules. When a host requires confirmation before YOLO, the helm must reject
  an agent's copy of an older Guarded launch if either command differs from what this version composes. Keep the exact
  comparison and plain Restart exception. No special cases for old flags.
- Leave YOLO, Custom, other agents and typed commands alone. Preserve workspace trust, wrappers, model, effort, endpoint
  settings, conversation hooks, daemon policy, launch limits and all Farhelm approval and confirmation checks. No new
  persistence, protocol, installed assets, status reader or automatic answers.

## Implementation outline and checks

Use one PR. Apply the spec edits below with the behavior change. The shared flags feed both commands, the GUI's help and
the helm's exact command check. Changing a command later, at execution time, would leave the stored launch and that
check describing something else.

1. Follow `AGENTS.md`, "Code rules", and the module map in `crates/farhelm-supervisor/src/agent_kind/mod.rs`. Extend
   only Codex in `LaunchHarness::guarded_flags` in `crates/farhelm-proto/src/launch.rs` by the two literal arguments
   `-c` and `approvals_reviewer="auto_review"` (quotes included in that one TOML assignment). The existing compiler in
   `crates/farhelm-helm/src/launches.rs` already puts these before `resume`. Confirm they survive alongside other
   overrides in the final invocation. No second list or runtime injection.
2. Update Codex's shared permission explanation in `crates/gui/farhelm-gui/src/permission/words.rs`. Keep the heading
   neutral because it also appears alone on approval cards for older commands. Explain below it that the generated flags
   describe what Farhelm requests on new launches. Preserve the caveats and the separate **Launched with** command
   (including when an older command lacks this override) in hover and accessible text. No parsing a command to infer the
   effective mode. Align the Codex passage in `crates/farhelm/src/agent_instructions.rs` and the Codex page and
   permission table in `website/src/content/docs/docs/agents/`, following `website/AGENTS.md`. Explain the reviewer and
   its limits and how to start with current settings. Remove this TODO and follow `AGENTS.md`, "Changelog fragments".
3. Update the independent expectations in the helm's default, explicit Guarded start/resume and trust tests. Check
   assignment quoting, trust and effort coexistence, ordering before the selector and no change to YOLO and Custom. Use
   the existing host setup in `crates/farhelm-helm/src/yolo_guard.rs` to contrast current and historical commands with
   the same explicit Guarded choice. Cover a mismatch in either command independently. In the GUI's
   `session_list/row_marks_tests.rs`, check current help alongside both a current and an older stored invocation. Keep
   the distinction between the raw flag list and the shell-quoted invocation. Reuse existing checks where sufficient.
   The entry points above share one compiler and need no separate test matrix.
4. Follow `AGENTS.md`, "Tests and validation", and `.agents/test-authoring.md`. Run the relevant focused checks and docs
   checks. Check the override against the current Codex CLI contract, including resume. Follow
   `.agents/real-agent-tui.md` before relying on installed terminal behavior. No real agent turns, upgrades, sign-in or
   edits to user settings. Report any unobserved vendor behavior honestly.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/codex-guarded-review` (`plans/.agents/outside-files.md`, "Files outside the repository").
Continue the same record if already opened during claim setup. If it exists, read it all and reconcile earlier work with
the checkout, open PRs and latest decisions before resuming. Otherwise start fresh. Follow that file's "When records are
pushed". Log consequential choices as **DECISION** when made, including alternatives and reasons.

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
`farhelm-plan-codex-guarded-review-watchdog.json` in the parent of the executing checkout as the status file, outside
the record. Log its resolved path, watched paths, delivery mechanism and handles, including run IDs and directories.
Carry the running state through handoffs. On resume reconcile a fresh heartbeat first. Stop earlier monitors by their
logged handles where possible, otherwise stop the confirmed earlier sampler by its recorded pid before starting your
own. Ignore callbacks for runs you did not arm.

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
per step 6. Use `plan/codex-guarded-review/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold corrections
into the right PR, including earlier runs' PRs, and avoid intermediate churn. Leave every PR draft and never merge.
Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation". Apply the "Instructions by
path" reading list and the documentation pass. Remove the covered entry from `TODO.md` in the last code PR. Never edit
`plans/` as part of the stack. Only queue commands move its state.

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

- R-STXSN — Surface conflicts and follow product rules on observable behavior.
- R-F64VS — Raise conflicts with maintainer decisions.
- R-4DGJ9 — Reconcile related contracts in the same change.
- R-48XTJ — Keep harness choices in the mapped, exhaustive dispatch points.
- R-KT45S — Supervisor assertions carry no extra authority.
- R-PKF9T — One owning helm sets policy.
- R-BN9KY — Keep remote output untrusted and secrets redacted.
- R-0GZCQ — Report actionable launch failures.
- R-ERPMS — Preserve the wrapper prefix for start and resume.
- R-A2100 — Preserve literal quoting through wrapper execution.
- R-BCYZQ — Keep the existing permission names.
- R-QJB3P — Guarded safety checks can refuse or escalate.
- R-53A55 — Guarded remains the default where supported.
- R-QTED7 — Preserve Custom flags as validated, previewed literal words.
- R-RRFDG — Custom counts as YOLO regardless of its flags.
- R-P2C21 — Preserve Custom words on saved launches and edits, clearing them on harness change.
- R-6PJ1J — Missing or unsupported agent permissions still count as YOLO.
- R-N4N6K — The helm owns validation and the model catalog.
- R-RMC2Y — Keep permission memory and clearing rules.
- R-JKY2M — Keep the Guarded protocol floor.
- R-YA7TT — Enforce the host YOLO override before dispatch.
- R-B42JS — Keep the agent ban on command and YOLO launches where the host asks.
- R-F8ZQN — Keep the Guarded alternative for eligible YOLO drafts.
- R-W7PNN — Replace as guarded instead recompiles an eligible saved YOLO choice.
- R-T8V44 — Plain Restart reuses the launch without a new YOLO confirmation.
- R-JW1F1 — Keep saved commands on ordinary Replace, agent clone and inherited spawn.
- R-MHZA5 — GUI Clone, Replace with and Restart with compile selections.
- R-3WWNF — Keep workspace trust in destination policy and Settings.
- R-ZTZX0 — Apply that policy to fresh selections and agent requests.
- R-VP1QF — Apply destination trust to inherited spawn.
- R-WCNA4 — Preserve automatic trust in supported disposable environments.
- R-DAWVX — Keep Settings authority on ordinary and persistent hosts.
- R-6CA7Y — Preserve best-effort Custom trust detection and its limitations.
- R-JRBR8 — Keep saved trust on plain Restart and Replace, recalculate on Guarded conversion.
- R-84Y3C — Never answer workspace trust prompts.
- R-Q301Y — Freeze accepted checkout trust and allow mismatched ordinary retries to refuse.
- R-VBXRE — Templates behave like manual edits.
- R-BHA7C — Store only the resulting launch.
- R-JAC03 — Quick launch goes through New.
- R-Q6GC6 — Recent setups supply their saved choices and placement.
- R-0S4WZ — Remember only successful explicit GUI choices.
- R-HVVWM — Apply agent templates before explicit flags.
- R-64YSH — Validate CLI like GUI without remembered GUI defaults.
- R-HQ0R3 — Keep named starts transient and restricted to supported launches.
- R-9XRNS — Keep keyed matching by request, subject to current policy and inheritance exceptions.
- R-ND66R — Reconcile managed-checkout retries before new cards and recheck YOLO.
- R-WS66A — Preserve current resolution checks for interrupted ordinary creates.
- R-3VCPS — Compare inherited retries after trust normalization.
- R-P3M2C — Agent clone changes only destination trust on a supported stored launch.
- R-FE9CH — No cross-host command translation.
- R-HTJXG — Preserve the shared 64 KiB launch budget and prompt validation.
- R-EA1D2 — Keep one-time prompts out of stored commands.
- R-89YGK — Supervisor supplies the parent's stored launch and helm resolves destination trust.
- R-115XT — The helm resolves ordinary spawn.
- R-B9YFG — Revalidate status and resumability before agent restart of the stored launch.
- R-TFNEP — Keep the agent manual accurate.
- R-8C1PK — Refuse forbidden agent creates, clones and spawns without a card.
- R-KMZV5 — Recheck current host settings at approval.
- R-8TVE4 — Preserve ordinary cards, waivers, plain restart and wrapper exceptions.
- R-6HYAQ — Require exact current command lines for non-YOLO agent launches where the host asks.
- R-H87KX — Preserve separate wrapper consent.
- R-811C1 — Recheck retained managed checkout, command and wrapper approval.
- R-RS4TZ — Keep GUI approval requirements for acting verbs and their existing exceptions.
- R-PQBQ7 — Keep launch card details and YOLO classification.
- R-AWCHE — Use row classification on launch and restart cards.
- R-BT402 — Keep the Guarded mode name on the Permissions chip.
- R-NZB2S — Compile deterministically from the selection.
- R-JB7V7 — The helm composes start and resume together.
- R-DHX8N — Keep the selector and terminal argument slot in order.
- R-KXBBT — Preserve the argument slot's historical position.
- R-0BF8P — Keep named starts out of histories and templates.
- R-7D4TV — Freeze the resolved launch in fresh checkout fingerprints.
- R-XAPXM — Resolve trust before compilation.
- R-HZQNR — Keep the optional trust marker separate and fill it against the final working directory.
- R-B6R2W — Preserve Custom words and selector placement through trust edits.
- R-5JQT6 — Keep named selector validation and slot filling.
- R-6CE4M — Dispatch the resolved launch the card showed.
- R-QK3AE — Check the cached expected launch before stopping a session for plain restart.
- R-P9FQE — Keep exact agent checks before and after the card and at dispatch.
- R-GYDYA — Preserve the direct Allow requirement for agent-supplied wrappers.
- R-PNGFN — Resolve agent edits at the helm, excluding raw command substitution.
- R-791W0 — Preserve the digest input shape.
- R-0Z7AZ — Preserve request fingerprints and pending retry exceptions.
- R-A0RYG — Inherited spawn keeps its resolved-launch fingerprint.
- R-4M20R — Preserve the environment and launch sources for agent clone.
- R-KC3RE — Keep agent approval and YOLO checks on top of shared operations.
- R-M29V6 — Preserve the guards on the Replace as guarded instead request.
- R-95RYK — Render host values as escaped host sentences.
- R-VVCRW — Preserve paragraph tooltip layout without clipping.
- R-XK5ZE — Keep observed mode first in the shield explanation.
- R-DQXPF — Preserve explanatory hover help.
- R-01W00 — Use the same meaning for hover and assistive text.
- R-R6TZG — Keep status, consent and warnings accessible.
- R-07RYQ — Escape host text outside the terminal, including accessible names.
- R-MQEMM — Keep credential loading private and per launch.
- R-4Z3DG — Keep credentials out of arguments, logs and Farhelm configuration reads.
- R-SMCM7 — Confirmation records intent.
- R-569FE — Keep accidental-use protections.
- R-X654M — Add no Farhelm network call.
- R-C3KTG — No GUI dependency on the helm.
- R-07KG1 — Preserve the GUI channel boundary.
- R-8F135 — Keep launch data in the shared protocol.
- R-AF6SM — Compatible builds continue to interoperate.
- R-BHMV9 — Require no new behavior of a peer.
- R-62WE3 — Keep shipped protocol shapes.
- R-89FMC — Keep one resolved launch type.
- R-Q543M — Store resolved launches whole and read them back as given.
- R-JQWJZ — Agent create submits choices.
- R-CDEEH — Preserve launch provenance.
- R-4W7XQ — Keep one source for omitted permissions.
- R-MH24P — Normalize new omissions and validate explicit selections.
- R-Q190K — Stored omissions still count as YOLO.
- R-50PZM — Compile and explain Guarded from the same flag list.
- R-EQTSB — Copy all Guarded flags before Codex resume.
- R-0HJQN — Preserve stored trust choices and omissions.
- R-NQHRB — Keep the raw wrapper on both commands.
- R-2NW45 — Only Custom takes permission words.
- R-KXF2K — Omitted flags keep their serialization.
- R-EC7RJ — Custom words retain their position and validation.
- R-QH23V — Preserve the agent type's choices.
- R-DMGBE — Recompose only on the existing paths.
- R-Q5K2X — Build resume from start choices and the selector.
- R-1R3C6 — Wrappers keep the chosen launch type.
- R-4YZGR — Unwrapped launches keep direct exec.
- R-C35HY — Quote each composed argument after a wrapper.
- R-Z9SJZ — Custom replaces permission flags and counts as YOLO.
- R-Z3TQ4 — Infer nothing from command text.
- R-TGTSF — Never store the one-time selector.
- R-EKYNT — Pass the named selector literally.
- R-T396D — Resume by verified persistent thread ID.
- R-Y27QW — Append the prompt after Farhelm arguments.
- R-P62NG — Never replay the initial prompt.
- R-34SJ0 — Keep the 64 KiB launch limit.
- R-2DHS2 — Preserve retry keys.
- R-J2SY6 — Preserve session and refusal retention.
- R-VQ08N — Never silently duplicate an intended create.
- R-WN0VK — Precondition failures leave no session.
- R-158VX — Preserve Error versus Exited.
- R-75ND8 — Restart resumes the same conversation.
- R-3XDE5 — Offer Restart only when resumable.
- R-2S4A6 — Preserve the locked fields in Restart with.
- R-3VMY2 — Resume only the captured conversation.
- R-SMPC8 — Keep valid historical identities usable.
- R-C7SQB — A named selector is no capture.
- R-K9YVJ — Keep existing capture replacement rules.
- R-AHMF8 — Edit no vendor configuration.
- R-TMZS8 — Respect vendor ownership of saved state.
- R-RA9ED — Keep Codex off the shared daemon.
- R-07Q6M — Command launches keep their daemon flag.
- R-0VWHZ — No Codex version probe.
- R-AFG7P — Keep trust marker expansion.
- R-ZED3J — Trust remains per launch.
- R-V0VJX — Preserve the selected endpoint on start and resume.
- R-QRTWV — Keep the bearer private.
- R-V4SDY — Preserve the scoped hook warning.
- R-40RP3 — Leave project hook behavior unchanged.
- R-V7NRR — Keep per-kind spawn expansion and reporter settings.
- R-B4ZCE — Preserve whole-argument substitutions.
- R-ZW5KV — Keep daemon suppression first in injected arguments.
- R-FMHBT — Stored placeholders still expand at spawn.
- R-J5SR4 — Keep the agent version support window.
- R-VPWKV — Require no setup.
- R-T520N — Document any vendor warning caused by the flag.
- R-ANJE2 — Leave the hook's one-line instructions pointer alone.
- R-ZJ8DX — Full instructions remain on demand.
- R-0776A — Permit mixed builds.
- R-JS9B1 — Same protocol builds interoperate.
- R-5V0X2 — No old-protocol shim.
- R-FZ8NX — Treat persisted compatibility separately.
- R-7J8AC — Lose no stored data.
- R-H7DBX — Preserve upgraded sessions.
- R-XAK2B — Leave legacy commands alone.
- R-QE606 — Reconcile accepted checkouts from frozen configuration.
- R-RAZTM — Keep existing reconciliation refusals.
- R-A2BX8 — Preserve values sessions pass back.
- R-SNEXS — Apply stored-launch rules to supervisor records.
- R-ZD671 — Retain taught spellings and meanings.
- R-V6CP2 — Retire no agent CLI spelling.
- R-6TQQR — Check the running-session surface.
- R-ZZXEG — Keep taught commands and parsed outputs compatible.
- R-0M53W — Preserve the generated manual inventory.
- R-RH61W — Leave permission values closed.
- R-SEM24 — Show the full recorded invocation.
- R-B7Q33 — Keep shield classification.
- R-PE5YE — Name the launch mode in hover and accessible text.
- R-X68AF — Show the actual stored command, mode and caveats.
- R-5TBDD — Keep the launcher's shared help and docs link.
- R-DH80T — Preserve Custom's own command and flags.
- R-X3YRS — Add no Codex screen-based escalation.
- R-9K96Q — Never use observed status for admission.
- R-XF9CS — Restart with edits settings or conversation.
- R-RXD4A — Require an edit or named conversation.
- R-19H3A — Validate before stopping.
- R-EFS5P — GUI Clone opens prefilled New.
- R-33S1Z — GUI Clone remains an independent create.
- R-VXX1F — Replace with uses the editable form.
- R-KAVJ2 — Preserve the common launch path.
- R-65SFS — Keep omitted model and effort flags absent.
- R-KRCHY — Keep rejecting invalid selections.
- R-WB6GW — Keep the verified persistent thread as Codex's resume selector.
- R-AR07K — Count the expanded stored JSON in the existing create and Restart with limit.
- R-1F0W7 — Reject an ordinary interrupted retry that no longer matches the saved launch.
- R-JB9SF — Resume the original conversation on plain Restart.
- R-VE4WN — Validate the new launch and resume eligibility before stopping.
- R-E8RX5 — Change the saved launch only via Restart with.
- R-K2W85 — Run named create as a resume while saving the ordinary launch.
- R-TM4A8 — Count named-start transient arguments in request limits.
- R-H2DPE — Keep CLI edits declarative.
- R-5Z9R4 — Keep the supervisor-supplied launch on inherited spawn.
- R-SCFE9 — Preserve the request-as-sent digests.
- R-Y7NHS — Resolve edited Restart with choices in the helm before dispatch.
- R-58387 — Keep accepted checkout retries bound to their original snapshot.
- R-43TD4 — Compile Replace with as a new create.
- R-2ET33 — Keep guarded replacement trust and bookkeeping.
- R-6G6MQ — Keep composed words quoted after raw wrapper text.
- R-TP897 — Keep direct exec for unwrapped launches.
- R-ZVWEX — Retain existing endpoint injection.
- R-BP4V9 — Display the saved launch, including its historical words.
- R-MD34X — Fingerprint an ordinary create with its resolved launch.
- R-W1XCE — Preserve every existing fingerprint encoding.
- R-J3J0B — Reject changed resolved fingerprints under existing key rules.
- R-C5NQ2 — Preserve accepted checkout identity and resolved configuration.
- R-G2DD6 — Recover a checkout from its saved create mode.
- R-PSRNR — Keep same-host grants separate from the YOLO gate and Restart exemption.
- R-HMFAM — Keep trust separate from permission review on cards.
- R-CZKAR — Keep approved checkout retries bound to the first attempt.
- R-Q07H8 — Use the replacement resume command for Restart with.

### Must change

Apply these edits in the PR that changes the argument list. Check for equivalent wording and mapping corrections already
on main.

In `CONTRACT/launch-agent-options.md`, "R-ANTM3: Guarded flags per harness", change only the Codex clause in the detail.
The summary already refers to the list. Preserve any independent change to the Grok clause whichever lands first.

Current text

> Claude and Grok use `--permission-mode auto`, Codex `-a on-request -s workspace-write`, Muse
> `--permission-profile :auto-review`, Antigravity (TUI) `--mode auto`, and OMP `--approval-mode write`. Antigravity
> (ACP)'s Guarded is a protocol mode the supervisor sets once the agent starts, with no flag (R-X38P6).

Approved text

> Claude and Grok use `--permission-mode auto`, Codex
> `-a on-request -s workspace-write -c approvals_reviewer="auto_review"`, Muse `--permission-profile :auto-review`,
> Antigravity (TUI) `--mode auto`, and OMP `--approval-mode write`. Antigravity (ACP)'s Guarded is a protocol mode the
> supervisor sets once the agent starts, with no flag (R-X38P6).

R-YXP5M in `CONTRACT/sessions-lifecycle.md`, "Summary". Clarify what GUI Clone copies, preserving the rule's detail and
R-MHZA5.

Current text

> Clone carries the source's stored launch verbatim (including omitted default fields), never re-derived by parsing the
> composed command.

Replacement

> Clone prefills the launcher from the source's stored agent choices (including omitted default fields) or command
> fields, never by parsing the composed command.

In `CONTRACT/sessions-lifecycle.md`, "R-QK6P5: What Replace launches", correct the pointer to the existing exception.

Current clause

> recompiles the launch as the session-creation part describes.

Replacement

> recompiles the launch as R-W7PNN describes.

R-N7W3Q in `crates/SHARED/agent-relay.md`, "Summary". Correct the wording to reflect the existing detail's reference to
R-89YGK. Trust can already change when a launch is inherited. This changes no behavior or approval requirement.

Current text

> With `--inherit-agent` the asking session's supervisor substitutes that session's exact stored launch, which the helm
> launches as is.

Replacement

> With `--inherit-agent` the asking session's supervisor substitutes that session's exact stored launch. When the launch
> is eligible to be inherited, the helm reapplies destination workspace trust (R-89YGK), keeping the saved permission
> arguments.

Correct these manifest omissions in that PR.

- Add `launch-agent-options` to the Codex page's `parts` in `website/CONTRACT.md` because the page quotes the Guarded
  flags.
- Add `crates/farhelm-helm/src/launches` to `depends` in `crates/farhelm-helm/src/approvals/CONTRACT.md` because the
  agent check calls that compiler to verify both commands.
- Add `agent-cli-approvals` to `implements` in `crates/farhelm-proto/src/launch/CONTRACT.md` because that module
  supplies the YOLO classification and displayed resume command for approval.

### Concern checks

- R-3BX7G. Yes, new stored launches and requests can carry two more argument values. The wire trigger fired. Checked the
  proto, grid, direct-agent and launch contracts, `crates/SHARED/agent-relay.md`, `crates/SHARED/agent-credentials.md`
  and `CONTRACT/durability-and-upgrades.md`. The argv fields already accept those values. No change to wire shape,
  decode rules, version, persisted format or format fixtures.
- R-6D400. No change to host contracts, negotiation, adoption, replay, snapshots or checkpoints.
- R-RDJKN. No change to app or helm fetches, release endpoints or feedback. The website changes are documentation.
- R-ZM4W8. Yes, Guarded's default command changes, including when compiled from a saved template. Checked the helm and
  supervisor store contracts and the durability-and-upgrades and settings-and-preferences parts manually. This semantic
  effect has no reliable path trigger. The saved selection and stored invocation keep distinct meanings. What survives a
  restart stays the same. An ordinary interrupted retry can be refused if the resolved launch changes.
- R-QMPWJ. No session-held interface changes. Checked `SHARED/running-sessions.md`, the terminal and agent host
  contracts, `CONTRACT/durability-and-upgrades.md` and the host's YOLO guard rules. An old command remains readable even
  where current approval policy refuses an agent's copy. Keep the plain Restart exception. A running session needs no
  new paths, CLI spellings or credentials after upgrade.
- R-C5698. No change to installer, updater, bundle, uninstall or release layout.
- Agent CLI and terminal. Yes, the agent instructions explain the new reviewer and Codex may present fewer prompts.
  Checked the agent-cli-core, agent-cli-launch and harness-codex parts. No Farhelm command syntax, output contract, or
  terminal detection change.
- Trust and connections. Yes, Codex can decide eligible approvals on the user's behalf and may use extra model calls.
  Checked the security, agent-cli-approvals and launch-agent-options parts and the Codex guide above. Farhelm adds no
  connection, credential flow, workspace trust grant or destructive action. The reviewer never decides a Farhelm
  approval.
- Harness and provider branches outside the named places. No. Follow the agent-kind map and use the existing launch and
  UI definitions. These semantic effects are covered by the routed contracts and manual checks. No additional trigger
  needed.

### Execution review

Follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11. Require the independent spec-compliance
review per shard before first pushing the spec change and on the whole stack before delivery. Check the actual edit
against the approved text. Fix and re-review findings and incomplete coverage, blocking when they cannot be resolved in
scope. A rule change needing the maintainer that this section and later Decisions do not approve is a block under
step 10.

## Release note

**New Guarded Codex sessions ask Codex to review eligible actions for you.** This overrides a personal setting for
manual review and keeps the workspace sandbox in place.

# Explain which folder a helper will use

- **Explain when a helper uses an existing folder.** Preserve and test both explicit and later-template folder overrides
  for a checkout template. Correct the manual and rule. Keep rejecting templates that set a host, sandbox or container.
  From plan `agent-command-guidance`. Effort: `efforts/user-experience-tweaks.md`.

## Maintainer choice

Leave farhelm spawn as landed. A folder given directly or by a later template overrides a request for a separate
checkout. The helper can edit shared files there. Hosts requiring approval show the final folder without flagging the
override. Automatic launches skip approval. Templates setting a host, sandbox or container still fail. Correct the
manual and rule and test both overrides.

## Implementation and acceptance criteria

Only the helper folder choice is in this plan. Website hook guidance is separate.

A hostless review template normally requests a new checkout. With an existing folder,
`farhelm spawn --template review --cwd ~/src/api` uses that folder on the asking host. Applying a second template that
sets the folder does the same. Without either override the checkout still needs `farhelm agent create`. If approval is
required it shows the final folder. No separate override warning.

Correct the spawn paragraph in crates/farhelm/src/agent_instructions.rs around line 279. Keep the explanation of
--inherit-agent separate. Say that spawn refuses any template setting a host, sandbox or container. Spawn cannot make a
managed checkout. Supply an existing folder with --cwd or a later template to replace a checkout destination. Reuse the
current generated manual and the existing launch resolver unchanged. It applies the templates then flags before checking
the resulting destination, and its refusal already advises --cwd. No new parsing, state, card, policy, template rewrite
or launcher changes.

In CONTRACT/agent-cli-launch.md R-MA7AJ the current summary is “`spawn` and `agent clone` never request fresh checkouts;
spawn refuses a checkout template.” Proposed summary “`spawn` never creates a managed checkout. It refuses a checkout
destination that remains after applying templates in order and then flags. A later template or `--cwd` may supply an
existing folder instead. Any template setting a host, sandbox or container is still refused. For an ordinary source,
`agent clone` uses an existing folder on the destination host, defaulting to the source path (R-06X43). Sandbox and
container sources follow R-PQX7A.” Qualify the detail heading to cover ordinary clone sources and wire the spawn test
into enforced_by, retaining review for clone. The existing environment exception also applies to the adjacent manual
sentence about clone copying the source directory. Scope it to ordinary sources and point to the existing environment
paragraph. No clone behavior change.

Reuse resolve, template and folder in crates/farhelm-helm/src/agent_launch.rs. With spawn true assert the exact cwd and
no github_repo for both overrides. Keep the existing checkout refusal and create case in
refusals_name_the_template_or_flag_at_fault (the existing override passes spawn false). Include a checkout with a host
plus folder override and assert placement refusal. Retain spawn_advice_preserves_the_templates_environment and
placement_templates_stack_and_the_last_one_decides covering recipes and order. Check the rendered manual locally with
the neighboring instruction tests, without pinning the entire text. No live agent or GUI scenario needed.

### Manual defaults and history

> Clone takes an exact source session ID and copies the stored launch. For an ordinary source, give --host. The folder
> path and title default to the source's. Use --cwd to choose another existing folder on the destination host or --title
> to change the title. Clone takes no repository option. For a sandbox or container source, omit --host and --cwd. The
> copy starts in the new environment's home or its own checkout of the source repository.

Record the decision in the rule's history.

> - 2026-12-28 (R-MA7AJ): the maintainer confirmed that a later template or `--cwd` can replace a checkout with an
>   existing folder for `spawn`. The helper can edit shared files there. When approval is needed the card shows the
>   resulting folder without a separate warning. Source: review of agent-command-guidance in
>   efforts/user-experience-tweaks.md.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/helper-and-hook-guidance`. Follow
`plans/.agents/outside-files.md` for record ownership and pushes. Start fresh only if absent. Otherwise read the whole
log, reconcile it with VCS, open PRs and the latest Decisions and resume at the first unfinished step. Decisions
override earlier instructions.

Start the watchdog below immediately after resume and before delegation. Use no-workhorse mode. Never load, invoke or
follow scode-galaxy-brain or scode-model-routing. If already active, block before dependent work. Never assign your own
work to a weaker model or lower effort. Consider same-model, same-effort subagents when they save time without
sacrificing quality. Separate conflicting writers in worktrees or jj workspaces and integrate their work yourself.
Launch natively when available, otherwise via `scode-harness-shellout`. The independent PR gate and required checks in
`plans/AGENTS.md`, "Sub-agents this file requires" are exempt, including resume, question and report cold reads, spec
compliance, landing and user-facing text reviews. Keep their assigned models.

Build a linear stack of small coherent draft PRs with jjstack from main@origin or this plan's open PRs per steps 6–9.
Use `plan/helper-and-hook-guidance/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
including resumed ones, instead of stacking corrections. Check claim ownership and push records before every bookmark
push. Never mark ready, merge or edit plans/. Only the queue script moves state. Follow root AGENTS.md for commits,
fragments and validation. Leave website docs and screenshots alone.

Before finishing each PR, require one fresh independent **opus high** reviewer (maintainer choice 1), with no author
conversation. Give the checkout root, range or bookmark, goal, relevant instructions including the full test checklist
when applicable, and a private findings file. Review for correctness (bugs, missed cases, invariants and acceptance
criteria), design fit and simpler alternatives, and idiomatic code. Report most severe first with file, quoted code,
problem and smallest fix. Edit nothing else and touch no VCS state. Address findings before moving on.

## Scope and decisions

Before a substantial departure or another repair round on a repeatedly corrected component, have a fresh reviewer at
your own model and effort reassess necessity. Supply the request, choices, outline, constraints, implementation paths,
diff, proposed departure, reason and rejected simpler option. Name a private output file. Reuse a suitable independent
checkpoint. Include this charter.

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

Bound delegates to the outline. Have them leave unexpected mechanisms unbuilt and report dependencies, checks and
omissions. Decide routine forks including close reuse calls within scope after reassessment. Remove needless machinery.
Log major choices and alternatives as DECISION when made. Never ask anything in conversation, even an optional question.
If an expansion, weaker guarantee, omission or required decision lacks an agreed fallback, continue independent work and
block per step 10. Neither review nor logging grants approval. Remove excluded work and checks when scope shrinks. Put
remaining facts and follow-ups in the report.

Done when all acceptance criteria and latest Decisions hold across open, independently reviewed PRs, with the assigned
TODOs removed in the last PR. Then follow steps 11–12 for final checks, report, delivery and close.

## Resource watchdog

Resolve the scode-build-goal skill's scripts/watchdog via realpath. Use
`farhelm-plan-helper-and-hook-guidance-watchdog.json` in the executing checkout's parent, outside records. Sample every
60 seconds with one `--path` each for checkout, home, system temp, status directory and session scratch. Restart to
include any new worktree or build directory on another filesystem. Keep defaults. Alert below 5 GiB free (a quarter on
filesystems smaller than 20 GiB) or below both 10% and 20 GiB, and for available memory including cgroups below both 10%
and 4 GiB. The sampler reports first shortage, each further quarter lost and recovery.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

Leave the brief to plan review. Reassess in the delivery report and recommend what to take on next or whether to stop.
Leave status, direction, existing decisions, review sections and new TODOs to plan review.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Carry every edit below in the PR that changes behavior. Run step 11's whole-stack review once before delivery and apply
`.agents/spec-compliance-review.md`, "Repeating a review". Block for unlisted changes needing maintainer approval.
Verified local text or spec corrections do not restart ordinary review, scope reassessment or unaffected runtime checks.

### Must change

Apply R-MA7AJ as quoted above, including its heading and enforcement. This follows the maintainer’s decision.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-050NV — The same-host permission
- R-06X43 — `farhelm agent clone` and checkouts
- R-0M53W — The manual is generated
- R-115XT — The helm resolves spawn's launch
- R-18PXT — Fleet metadata is data
- R-1Z1R5 — Spawn's fixed host stays strict
- R-25XFK — The spawn grammar
- R-2GDM3 — Help needs nothing beyond the manual
- R-41NWD — The manual reaches nothing
- R-4DGJ9 — Changing a confirmed decision reconciles its detailed contracts
- R-4DWBD — One launch validation
- R-4DZPF — Every new environment asks
- R-4FDET — Spawn keeps its own host
- R-4M20R — Cloning an environment session
- R-5V5T8 — When a card is skipped
- R-5Z9R4 — Inheriting spawns
- R-64YSH — Validated like a GUI launch
- R-6CE4M — The card is the approval
- R-6TQQR — Changes to the surface are reviewed against it
- R-6W088 — The compatibility decision for what sessions hold
- R-765KA — General statements describe ordinary operation
- R-7K4D5 — Create and clone
- R-82KPV — Environment targets in templates
- R-89YGK — Inheriting the asking session's launch
- R-8AECG — Where a create lands
- R-8TVE4 — What passes the YOLO rule
- R-8W6MT — Clone reads its source live
- R-8WQ9G — Creating from inside an environment
- R-8WTW9 — Spawning prepares no VCS state
- R-96QQ9 — What spawn needs
- R-9BKGJ — Where a new-environment launch starts
- R-9XRNS — A keyed retry is matched as sent
- R-A2BX8 — A newer farhelm accepts what sessions hold
- R-A9P49 — How `~` resolves
- R-AZ03K — Clone of a container session
- R-AZKKN — One template application function
- R-B42JS — Agents cannot start YOLO or command launches there
- R-B77ZX — The verb list comes from the CLI
- R-BBQHE — Session-owned origins read only their environment
- R-BE7NZ — Every spawn is a relayed create
- R-D3FC0 — An explicit `--host` overrides only an ordinary host
- R-D5BQ2 — Inherited spawns take no launch flags
- R-DA25B — Environments and places
- R-EPJHB — What a resolved launch needs
- R-EY4Z6 — What a legacy session refuses
- R-F64VS — Conflicts with maintainer-confirmed decisions are raised first
- R-FEC0R — Trusted agent launches pin the canonical directory
- R-FJYK7 — Where each verb creates
- R-FTJJ4 — The creating CLI
- R-FTXSA — An inherited spawn needs the helm
- R-FW951 — Discovery is not a guardrail
- R-GGHZ4 — Templates stack
- R-GQKEJ — VCS neutrality
- R-GYDYA — Agent-supplied wrappers need the direct Allow
- R-H2DPE — What a create sends
- R-HVVWM — Templates first, then flags
- R-JH3ZF — An existing directory, named absolutely
- R-K5YDV — Create and clone preconditions
- R-KC3RE — How far agent verbs equal REST routes
- R-KT45S — Trust in a supervisor is scoped by effect
- R-M69AZ — Launch flags
- R-M6C59 — Conversational help
- R-M77NW — The run-commands-without-asking setting
- R-MENHR — Managed checkouts from the CLI
- R-MKK54 — A working directory always
- R-MT5QX — Checks before relaying a create
- R-MZYZQ — Help needs nothing beyond the manual
- R-N7W3Q — An inherited launch is the session's stored one
- R-NEFS8 — Cloning an environment session from outside
- R-P0J9P — Confinement per verb
- R-P3M2C — Clone copies the stored launch
- R-P9FQE — The agent YOLO rule
- R-PHYNF — Spawn needs the owning helm
- R-PNGFN — The helm composes an agent's launch
- R-PQBQ7 — The launch card
- R-PQX7A — Cloning an environment session
- R-PZPBN — What create and clone require
- R-Q9RWS — What the fold refuses
- R-QFTN1 — Clone creates a new sandbox
- R-RASGT — Working-directory admission
- R-RP52A — The fields a template may set
- R-RQJ4A — A session claim adds no trust
- R-RS4TZ — Acting verbs ask first
- R-RWJSJ — Templates may supply required flags
- R-SMCM7 — What a maintainer-confirmed decision is
- R-STXSN — Product parts govern observable behavior
- R-TFNEP — The manual
- R-TMYWJ — Spawn's usage errors
- R-V8Z4G — Recipe-target templates
- R-WKNSN — One template application
- R-WS66A — Other keyed creates are judged afresh
- R-XC261 — Resolve, ask, recheck
- R-YJGJ9 — Recipe and host in templates
- R-YSDNY — Conversational help
- R-ZD671 — Add beside, never replace
- R-ZTZX0 — The destination's policy
- R-ZZXEG — What agents were taught

### Concerns

- R-3BX7G no wire or stored launch change.
- R-6D400 no host, replay, adoption or checkpoint change.
- R-RDJKN no endpoint, feedback or fetch change.
- R-ZM4W8 no persistence, default, restart or snapshot change.
- R-QMPWJ no retired input, output or path. Older instructions remain accepted.
- R-C5698 no installer, Mac bundle, update or release change.
- Taught CLI yes, opened agent-cli-core R-TFNEP, agent-cli-launch and CLI R-0M53W/R-ZZXEG. Both modules already route
  the relevant parts. Terminal behavior unchanged apart from the manual.
- No outbound connection, credential, trust decision, destructive action, harness or provider branch. No short UI
  operation or overlap to handle.

## Release note

No release note needed.

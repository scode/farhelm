# Refuse conflicting host and sandbox choices

Execute the outcome under `host-option-silently-drops-template-sandbox.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked
to schedule execution of the decisions in #6855. This is the entire scope for this PR.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Confirmed by inspection. Naming a host clears the template’s sandbox or container choice before the launch
  is shown for approval. The general advice for retries can lead an agent to supply a host. A session that otherwise
  satisfies the launch requirements can then start directly on the host. No live launch was attempted.
- Decision: On 2026-12-26 the maintainer chose “Refuse and explain” for “If a template says ‘use a sandbox’ but an agent
  names a host, should Farhelm refuse to start?” A separate host argument conflicts with the requested isolation. Keep
  deliberate changes of destination made by composing templates in order.
- Completion criteria: Update R-V8Z4G, R-RWJSJ and R-ZZXEG where they govern agent launches and retry guidance. Resolve
  the templates in order. If their resulting destination is a sandbox or container, refuse a separate host argument
  before starting anything. Explain how to retry without either the host argument or the retry key. Cover the refusal
  and the case where a later template explicitly replaces an earlier destination.

## Implementation and verification

Check the resolved destination in the agent launch path before applying a separate host override or starting work. Keep
ordered composition and update the CLI guidance. Test both isolation kinds, plain hosts, an explicit later destination
and refusal without side effects. Co-edit the previously taught CLI exception in running-sessions and preserve explicit
host overrides of ordinary hosts.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/preserve-isolation` and invoke `agent-resumeable`
immediately with the absolute path of log.md in that directory. A missing log means a fresh run. Otherwise reconcile it
with the checkout and open PRs and resume. Follow `plans/.agents/outside-files.md`, "Files outside the repository".
Start the watchdog below immediately after resume, before delegating.

Use no-workhorse mode. Stop any active galaxy-brain orchestration. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Never assign your own work to a weaker model or lower effort. Consider same-model, same-effort
agents for independent work when they save time without sacrificing quality. Isolate conflicting work in separate
worktrees or jj workspaces and integrate it yourself. The resume check, cold reads of a block and report, spec review
when required and user-facing text review are exempt per `plans/AGENTS.md`, "Sub-agents this file requires". Keep the
specified review models. Use `scode-harness-shellout` when a required agent is unavailable natively.

Execute only this outcome under `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes". Use
`jjstack` and `plans/.agents/executing.md`, "Executing one plan". Make one draft PR from main@origin or resume this
plan's own PR, never another plan's. Use bookmark `plan/preserve-isolation/01-outcome`. Restructure corrections into
that PR, including work from earlier sessions. Remove the finding and index entry. Graduate the outcome with change ID,
bookmark and then PR URL in the same change per `review_feedback_queue/AGENTS.md`, "Lifecycle". No TODO removal. Never
edit plans directly, publish or merge. Leave website docs pages and screenshot scripts alone. Follow `AGENTS.md`,
"Conventional Commits", "Changelog fragments" and "Tests and validation". The release highlight decision is separate.

Before finishing the PR require one fresh-context **Opus High** reviewer, with no author conversation. Supply checkout
root, commit range or bookmark, goal, findings path in private scratch and this charter. Review general correctness
against acceptance criteria, bugs, missed cases, broken invariants, design fit, simpler alternatives and idiomatic use
of each language. Write findings to that file most severe first, with file, quoted code, problem and smallest fix. Edit
nothing else and touch no VCS state. Resolve findings before finishing.

Before a substantial departure or another repair round after repeated corrections, reassess necessity with a fresh agent
at your model and effort. Reuse a suitable checkpoint. Give it the original request and decisions, outline, diff,
proposed change, why it is needed, the rejected simpler option, and a private findings path. Keep any delegation within
scope. Have agents report unapproved dependencies, checks and incomplete work without building the extra machinery. Use
this charter:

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

Never ask the maintainer anything in conversation. Decide routine forks, including close reuse choices within scope, and
log major decisions as DECISION with alternatives and reasoning. Remove unnecessary machinery. If a guarantee must
weaken, scope expand, required work drop or a maintainer decision is missing, use only an agreed fallback or block per
step 10. Continue independent work. Apply a scope reduction to obligations, code and checks. Neither logs nor reviewers
authorize changes. Include observations and follow-ups in the report. Done means the verified outcome and latest
Decisions are satisfied, its draft PR exists and has passed all applicable gates. Close with the delivery report under
steps 11 and 12.

## Resource watchdog

Use the realpath of `scripts/watchdog` in the installed scode-build-goal skill. Keep
`farhelm-plan-preserve-isolation-watchdog.json` in the parent of the executing checkout, outside the record. Sample
every 60 seconds with one `--path` each for the checkout, home, system temporary directory, status directory and session
scratch. Restart with any additional worktree or build filesystem, measuring missing paths at the nearest existing
parent. Use defaults. Disk alerts below 5 GiB (a quarter on volumes under 20 GiB) or below both 10% and 20 GiB. Memory
including cgroup limits alerts below both 10% and 4 GiB available. Expect another alert per further quarter lost and a
recovery notice.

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

## Spec compliance

**Defer spec review to landing (#6855)** under `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 and
the batch exception. Check the actual work against this plan before each push and delivery. If it follows the plan,
record the deferral in the log and report. If it diverges or you are unsure, run the normal executor reviews. Follow
`.agents/spec-compliance-review.md`, "Repeating a review". Block on any unlisted change needing the maintainer. Verified
local wording fixes do not restart ordinary reviews, scope assessment or unaffected tests.

Checked root triggers in `INTERNALS.md` and cross-cutting concerns. No release site, feedback link, database migration,
installer layout, new outbound connection or new restart dependency. No supervisor or terminal wire, durable format,
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. R-QMPWJ
applies. A resumed agent can present --host with a recipe template. Checked SHARED/running-sessions.md, agent and
terminal host contracts and durability-and-upgrades. Record the exception in R-6W088 and R-ZZXEG. This changes the
isolation decision without changing transport or credentials.

### Must honor

- R-82KPV — Resolve the recipe and place as an environment target, distinct from an installed host identity.
- R-GGHZ4 — Preserve ordered composition and the exception for a command left in place by a later template.
- R-0M53W — Keep the agent instructions local and generate the verb list from clap. Keep local generated command help
  aligned with the actual refusals. Keep the manual local and its verb list generated.
- R-AZKKN — Use the shared ordered template application and name the field on refusal. Use the shared ordered
  application function. Keep one pure ordered template fold. Retain the shared ordered template fold and field refusals.
  Keep the single ordered template application function shared by helm and UI.
- R-1Z1R5 — Spawn still refuses a template placement even if it names the current host. Spawn retains its strict fixed
  host even for a matching template host. Spawn retains strict host matching. Spawn's fixed host still refuses template
  host assignments. Keep spawn’s strict fixed-host rule and distinguish a recipe retry from an ordinary host retry.
- R-PZPBN — A template may supply required values. Name any missing flag at the helm.
- R-4WMR6 — Retain the shared fold's combined YOLO answer, including the explicit command-line answer exception. Combine
  YOLO answers once through the shared template fold. Retain the shared fold for stacked command YOLO answers.
- R-A2BX8 — Preserve the CLI arguments, handoffs and output existing and resumed agents depend on, apart from explicitly
  authorized refusals.
- R-ZD671 — Keep existing flag spellings and meanings outside the approved host and recipe conflict. Preserve existing
  spellings and meanings outside the named refusal.
- R-6DFVM — Keep refusals bounded and escaped on stderr. Keep terminal refusals escaped and bounded, with the remedy
  readable.
- R-HVVWM — Apply named templates in order before flags. Later explicit template placement wins before flag processing.
- R-WKNSN — Compose on an empty launcher using GUI template semantics. Name any refused flag.
- R-4FDET — Spawn stays on its own host and refuses template placement.
- R-1ZFG0 — A keyed fleet create needs an explicit host. A keyed ordinary fleet create still needs a host. Omit both
  flags for the suggested new environment.
- R-WAKXR — A request that no longer resolves cannot replay. Check for an earlier unknown outcome before creating
  afresh. A now-conflicting retry refuses without creating a second session.
- R-KEW1Q — Refuse a key on a new environment launch.
- R-CPHK4 — Only the GUI can author recipe templates.
- R-4DZPF — New environment launches always require a direct user decision.
- R-8WQ9G — Keep the stricter host and recipe template refusals for confined sessions.
- R-7M02H — Keep --recipe exclusive with --host.
- R-MT5QX — The helm decides placement. The supervisor checks bounds and shape.
- R-791W0 — Preserve the stored digest encoding.
- R-66SF7 — Keep the check-before-retry remedy for a lost mutation answer.
- R-KT45S — Arrival on a supervisor connection grants no added authority.
- R-0GZCQ — Explain how to recover at the point of failure. Never dismiss a failed action as if it succeeded.
- R-BN9KY — Treat peer values as untrusted and keep secrets out of diagnostics.
- R-JF35D — Align all mentions of --host versus templates and keyed retries in the same change.
- R-9XRNS — Retain matching by the original request for retries that still resolve.
- R-6CE4M — Resolve before the card and dispatch only the approved placement.
- R-P0J9P — Keep confined origins within their environment and avoid recommending a forbidden new environment to them.
  Preserve session-owned origin confinement before approval. Preserve session-owned origin confinement before any card.
- R-YJGJ9 — Host identity and recipe remain separate representations of one placement. Resolve one placement from the
  host and recipe choices.
- R-64YSH — Name the relevant flag or template field and never supply remembered GUI defaults to CLI requests.
- R-55JHY — A recipe launch never falls through to ordinary creation.
- R-TQM8X — Validate environment and availability before requesting approval. Validate environment launches before the
  approval card.
- R-Q9RWS — Keep atomic application, listing existing places even if an earlier recipe gets overridden. Preserve the
  template fold's refusal conditions.
- R-43XN2 — Keep recipe and place together and separate from ordinary host identity. Never fall through an unavailable
  recipe.
- R-H5QV0 — Respect the separate agent card and launcher sandbox confirmation rules, including size scope.
- R-P9FQE — Retain the exact same eligibility checks before and after approval and at dispatch.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-6W088 (follows the settled decision). Planning baseline — “Old Grok Restart also requires proof of compatibility
  (R-SMPC8).” Proposed wording — “Old Grok Restart also requires proof of compatibility (R-SMPC8). Refuse a separate
  --host when the ordered templates leave a sandbox or container destination, even for an agent taught the old override.
  Explain how to retry without --host or the retry key (R-V8Z4G, R-RWJSJ).”
- R-D3FC0 (follows the settled decision). Planning baseline — “With an explicit `--host`, templates' host fields are
  dropped before applying, so the flag wins even over a reinstalled or removed template host.” Proposed wording —
  “Resolve destination assignments in template order. If the result is a sandbox or container, refuse a separate
  `--host` before approval or launch. Otherwise the flag wins even over a reinstalled or removed template host.”
- R-8AECG (follows the settled decision). Planning baseline — “otherwise `--host`, then a template's install among rows
  not in identity mismatch.” Proposed wording — “otherwise refuse a separate `--host` with a final recipe destination
  (R-D3FC0). For an ordinary host use `--host`, then a template's install among rows not in identity mismatch.”
- R-ZZXEG (follows the settled decision). Planning baseline — “A new retirement is a decision to surface (R-V6CP2).”
  Proposed wording — “This includes refusing a separate `--host` when the ordered templates select a sandbox or
  container, even for an agent taught the old form. Explain how to retry without the host or retry key. A new retirement
  is a decision to surface (R-V6CP2).”
- R-RWJSJ (follows the settled decision). Planning baseline — “an explicit flag wins over a template.” Proposed wording
  — “an explicit flag wins except that a separate `--host` is refused when the templates in order end on a sandbox or
  container. Explain how to create there without `--host` or `--idempotency-key`.”
- R-V8Z4G (follows the settled decision). Planning baseline — “A template whose target is a recipe launches a new
  environment through `--template` when the create names no `--host`; an explicit `--recipe` replaces a template's
  target.” Proposed wording — “Apply named templates in order. If their final target is a recipe, refuse a separate
  `--host` before approval or launch and explain how to create without `--host` or an idempotency key. Without that
  conflict a recipe target launches a new environment. An explicit `--recipe` replaces a template's target.”

## Release note

No release note needed.

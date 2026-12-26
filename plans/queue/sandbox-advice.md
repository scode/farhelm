# Keep the sandbox in launch advice

Execute the outcome under `spawn-recipe-template-advice-drops-sandbox.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked
to schedule execution of the decisions in #6855. This is the entire scope for this PR.

Wait for `preserve-isolation.md` to land first.

## Settled outcome

- Outcome: `fix code`
- Assessment: Confirmed by source inspection. The refusal uses the host message for a recipe too. Following that advice
  can drop isolation. A recipe can be used without naming a host. No runtime reproduction.
- Decision: “What should Farhelm suggest when following its advice could put work at risk?” settled four reports on
  2026-12-26. The maintainer chose “All four messages”. Keep the launch in its sandbox.
- Completion criteria: When a sandbox or container template prevents spawning, explain how to create the session from
  that template without naming a host or supplying a retry key. Keep the separate advice for templates that specify a
  host. Do not change placement behavior here. Check the corrected guidance in the affected paths.

## Implementation and verification

Branch the existing spawn refusal on the resolved template destination. Show how to create without a host or retry key
for a recipe. Compare the refusal with an ordinary host template and verify isolation survives the suggested retry.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/sandbox-advice` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/sandbox-advice/01-outcome`. Restructure corrections into that
PR, including work from earlier sessions. Remove the finding and index entry. Graduate the outcome with change ID,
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
`farhelm-plan-sandbox-advice-watchdog.json` in the parent of the executing checkout, outside the record. Sample every 60
seconds with one `--path` each for the checkout, home, system temporary directory, status directory and session scratch.
Restart with any additional worktree or build filesystem, measuring missing paths at the nearest existing parent. Use
defaults. Disk alerts below 5 GiB (a quarter on volumes under 20 GiB) or below both 10% and 20 GiB. Memory including
cgroup limits alerts below both 10% and 4 GiB available. Expect another alert per further quarter lost and a recovery
notice.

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
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. Preserve the
agent CLI’s sandbox boundary in retry guidance.

### Must honor

- R-82KPV — Resolve the recipe and place as an environment target, distinct from an installed host identity.
- R-GGHZ4 — Preserve ordered composition and the exception for a command left in place by a later template.
- R-0M53W — Keep the agent instructions local and generate the verb list from clap. Keep local generated command help
  aligned with the actual refusals. Keep the manual local and its verb list generated.
- R-ZZXEG — Keep accepting previously taught commands, flags and output except for explicit compatibility decisions.
  Advice changes preserve taught commands and parseable output. Correct advice without retiring flags, aliases or
  machine-readable outputs.
- R-AZKKN — Use the shared ordered template application and name the field on refusal. Keep the single ordered template
  application function shared by helm and UI.
- R-1Z1R5 — Spawn still refuses a template placement even if it names the current host. Reject any placement even if
  equal to the held host. Identify the offending template at refusal. Spawn retains its strict fixed host even for a
  matching template host. Spawn retains strict host matching. Spawn's fixed host still refuses template host
  assignments. Keep spawn’s strict fixed-host rule and distinguish a recipe retry from an ordinary host retry.
- R-PZPBN — A template may supply required values. Name any missing flag at the helm.
- R-A2BX8 — Preserve the CLI arguments, handoffs and output existing and resumed agents depend on, apart from explicitly
  authorized refusals.
- R-ZD671 — Keep existing flag spellings and meanings outside the approved host and recipe conflict. Preserve existing
  spellings and meanings outside the named refusal.
- R-6DFVM — Keep refusals bounded and escaped on stderr. Keep terminal refusals escaped and bounded, with the remedy
  readable.
- R-HVVWM — Apply named templates in order before flags.
- R-WKNSN — Compose on an empty launcher using GUI template semantics. Name any refused flag.
- R-4FDET — Spawn stays on its own host and refuses template placement. Spawn stays on its host. Keep the ordinary-host
  remedy distinct.
- R-CPHK4 — Only the GUI can author recipe templates.
- R-8WQ9G — Keep the stricter host and recipe template refusals for confined sessions.
- R-KT45S — Arrival on a supervisor connection grants no added authority.
- R-0GZCQ — Explain how to recover at the point of failure. Never dismiss a failed action as if it succeeded.
- R-BN9KY — Treat peer values as untrusted and keep secrets out of diagnostics.
- R-P0J9P — Keep confined origins within their environment and avoid recommending a forbidden new environment to them.
  Preserve session-owned origin confinement before approval. Preserve session-owned origin confinement before any card.
- R-YJGJ9 — Host identity and recipe remain separate representations of one placement. Resolve one placement from the
  host and recipe choices.
- R-64YSH — Name the relevant flag or template field and never supply remembered GUI defaults to CLI requests.
- R-48XTJ — Use the existing exhaustive decision homes for harness or provider differences.
- R-55JHY — A recipe launch never falls through to ordinary creation.
- R-TQM8X — Validate environment and availability before requesting approval. Validate environment launches before the
  approval card.
- R-Q9RWS — Preserve the template fold's refusal conditions.
- R-43XN2 — Keep recipe and place together and separate from ordinary host identity. Never fall through an unavailable
  recipe.
- R-H5QV0 — Respect the separate agent card and launcher sandbox confirmation rules, including size scope.
- R-P9FQE — Retain the exact same eligibility checks before and after approval and at dispatch.

### Must change

None. Preserve the existing rules.

## Release note

No release note needed.

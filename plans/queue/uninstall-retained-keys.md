# Explain which keys stay on the host

Execute the outcome under `uninstall-leaves-tokens-unmentioned.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

Wait for `uninstall-local-loss.md` to land first.

## Settled outcome

- Outcome: `fix code`
- Assessment: Confirmed by code inspection. Uninstall keeps the state folder, including any delivered credentials. The
  generic data notice does not warn someone handing over the machine. No live reproduction.
- Decision: On 2026-12-26, “When you import settings or change hosts, what should Farhelm keep?” settled six items. The
  maintainer chose “Explain what changes — Say what disappears here and what stays on the host, including how to clear
  keys. Ask before Adopt or Take over, whichever way you start. Warn about import losses. Medium change.” Make retained
  credentials explicit when uninstalling. Keep R-S8F1D, R-42X20.
- Completion criteria: Name the GitHub and API credentials that may remain on the host. Explain how to clear them before
  uninstalling and mention retained copies in the result. Keep existing retention behavior.

## Implementation and verification

Use the same Uninstall question and result to name potentially retained credential files and explain clearing them
before removal. Check for a host with delivered credentials and avoid displaying secrets. Keep retention unchanged.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/uninstall-retained-keys` and invoke
`agent-resumeable` immediately with the absolute path of log.md in that directory. A missing log means a fresh run.
Otherwise reconcile it with the checkout and open PRs and resume. Follow `plans/.agents/outside-files.md`, "Files
outside the repository". Start the watchdog below immediately after resume, before delegating.

Use no-workhorse mode. Stop any active galaxy-brain orchestration. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Never assign your own work to a weaker model or lower effort. Consider same-model, same-effort
agents for independent work when they save time without sacrificing quality. Isolate conflicting work in separate
worktrees or jj workspaces and integrate it yourself. The resume check, cold reads of a block and report, spec review
when required and user-facing text review are exempt per `plans/AGENTS.md`, "Sub-agents this file requires". Keep the
specified review models. Use `scode-harness-shellout` when a required agent is unavailable natively.

Execute only this outcome under `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes". Use
`jjstack` and `plans/.agents/executing.md`, "Executing one plan". Make one draft PR from main@origin or resume this
plan's own PR, never another plan's. Use bookmark `plan/uninstall-retained-keys/01-outcome`. Restructure corrections
into that PR, including work from earlier sessions. Remove the finding and index entry. Graduate the outcome with change
ID, bookmark and then PR URL in the same change per `review_feedback_queue/AGENTS.md`, "Lifecycle". No TODO removal.
Never edit plans directly, publish or merge. Leave website docs pages and screenshot scripts alone. Follow `AGENTS.md`,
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
`farhelm-plan-uninstall-retained-keys-watchdog.json` in the parent of the executing checkout, outside the record. Sample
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
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. Explain
retained credentials under environments-credentials without changing their lifetime.

### Must honor

- R-R6TZG — Expose the full consequences, warnings, consent, status and unavailable or busy states to assistive
  technology.
- R-07RYQ — Escape host and agent text outside raw terminals, including accessible names.
- R-4PAGG — Start unexpected-risk, credential, import, whole-environment and bulk environment Delete questions on
  Cancel. Keep single connected session deletion distinct.
- R-N9C6S — Combine host values with the app's own words only through HostSentence.
- R-95RYK — Keep full accessible help, escaping any host values in both hover and spoken descriptions.
- R-2JEE1 — Use the shared prompt for GUI questions.
- R-CYFE7 — Freeze each question's targets, consequences and preconditions and bind answers to the presented value.
- R-GYPW2 — Keep fallible answers frozen while pending and show refusals in the question except for defined exceptions.
- R-VJ0D4 — Preserve destination drafts after failed sign-in, freeze credential and tunnel saves across identity changes
  and distinguish saved from delivered.
- R-KRECB — Keep SSH credential choices bound to their opened identity and distinguish replacement from confirmed
  delivery.
- R-XTSRJ — Preserve mutual exclusion between launches and host registry changes.
- R-4FXJF — Preserve the existing credential slot, order and delivery fences. Do not expose contents or claim
  unconfirmed cleanup.
- R-5XH5Y — An empty delivered snapshot removes the managed agent file and its staging copies.
- R-EAJ19 — GitHub token removal concerns the managed token file and staging copies.
- R-D9RM5 — Keep the confirmed remote uninstall plan, named paths and retained host data and hook files. Keep path,
  retained data and hook information in the uninstall plan.
- R-8E8F5 — Success removes cached sessions and the host. Keep the dismissible one-line notice and copyable data path.
  Keep a dismissible one-line success notice naming the data directory.
- R-C8FF5 — Preserve the separate offline retry warning and partial failure handling.
- R-42X20 — Keep next-connection delivery for recipe hosts and best-effort delivery for ordinary connected saves. Recipe
  edits reconcile at reconnect. Connected ordinary SSH host removals get a best-effort push within 20 s.
- R-GGTZ5 — Running processes retain their original environment. Running processes keep their environment.
- R-D20J7 — None removes only managed entries.
- R-4Z3DG — Keep tokens off command lines, readback and logs. No proxy.
- R-JM5AR — Adoption retains entry-bound viewer state. Re-adding a removed entry starts fresh.
- R-NJ35R — Removing an ordinary host leaves the remote machine untouched.
- R-790N1 — Uninstall ends in Remove.
- R-S8F1D — Do not imply that an unreached host lost its delivered files. An unreached host can retain delivered
  credentials. The unreached machine keeps delivered files. Losing reachability or uninstalling can leave delivered
  credential files in the host state directory.
- R-BN9KY — Treat peer values as untrusted and keep secrets out of diagnostics. Keep credentials and sign-in answers out
  of exposed messages, arguments and logs. Keep managed secrets and sign-in input out of diagnostics and untrusted
  surfaces. Protect secrets and treat remote answers and display names as untrusted. Keep managed secrets and sign-in
  answers out of diagnostics and exposed arguments.
- R-X9EF2 — Preserve exclusions during pending launches.
- R-XFTKT — Build the success notice from the client's confirmed plan. The client gets the success notice's facts from
  its held plan. Use the confirmed client plan for the success explanation.
- R-WTKZZ — Keep explicit Save and delivery failure warnings in ordinary SSH host settings.
- R-45V35 — Pin host dialog answers and let very short windows scroll the whole card.
- R-E05H7 — Keep the full destination in the body for shortened headings.
- R-TRNS6 — Render host-supplied dialog titles through escaped host sentences.
- R-NJES0 — Keep controls labelled, helped and roled, including unavailable actions.
- R-MSEN9 — Act only on shown consent, including when a prompt is skipped, with the listed exceptions.
- R-HXPNJ — Never bypass host, Trash, import or independent activity and mixed-selection protections with session Skip.
- R-YNKQ8 — Preserve action-specific initial focus and Cancel exceptions.
- R-RAYAX — Draw host values in question bodies with the host-text element.

### Must change

None. Preserve the existing rules.

## Release note

No release note needed.

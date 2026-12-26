# Start direct template launches from built-in defaults

Execute the outcome under `quick-launch-inherits-last-approvals.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Confirmed by inspection on main at `9657308c3`. Picking a template by name with Command-J starts from
  New’s remembered permission mode. Selecting the agent loads its remembered wrapper command. The template replaces
  these only when it supplies the fields. A template naming an agent can launch directly without either field. A prior
  explicit YOLO choice can therefore carry over even when New never opens. The host’s separate YOLO confirmation still
  applies. No live launch was performed.
- Decision: On 2026-12-26 the maintainer identified this as a bug in direct template launches, independently of the
  other reports in Q4. “That was never intended behavior, so if that is the case, that is an actual bug.” Distinguish a
  fresh launch by name from adding a template to an open form or combining templates in order. The maintainer explicitly
  extended the scope beyond mode and wrapper to every field, including the Emacs-style sequence. “The base launch, prior
  to the first template being applied, needs to be whatever the intrinsic defaults are.” They explicitly required this
  in the product spec. The sequence from outside New uses the same initial values as Command-J. Inside New it edits the
  visible form instead.
- Completion criteria: Specify in the product contract that Command-J and the Emacs-style sequence outside New start
  from intrinsic defaults before the first template. Apply templates in order. An omitted field preserves the result so
  far, never a value sourced from a previous launch. Selecting an agent during application must not reintroduce
  remembered settings. Reconcile R-2ECM7, R-NJ651, R-JAC03, R-CM2KA, R-GGHZ4, R-ATHWC, R-RMC2Y and R-XTM9M. Address the
  current open-session host and folder and recent-folder rules explicitly (R-8X97J and R-FB2G4). Use intrinsic defaults
  for omitted fields, including the agent’s default mode and no remembered wrapper. Preserve the visible New form’s
  choices when applying templates there, explicit template overrides and the host’s usual confirmation checks. Implement
  and test both direct paths with different previous launches, active sessions and history, including explicit YOLO,
  wrapper and folder choices. Verify that later templates override earlier ones and that a partial result opened in New
  still starts from the same base.

On 2026-12-26 the maintainer chose “All direct shortcuts” in response to “Should the lightning button, number shortcuts
and Quick Launch in the switcher start exactly like Command-J?” The confirmed passages below specify the choice.

## Implementation and verification

Use one fresh initial draft for both direct template shortcuts. Resolve intrinsic defaults before the first template,
including any host or folder decision, and prevent agent selection from loading memory again. Preserve the visible form
path. Compare both shortcut paths after different last launches, active sessions and explicit overrides. Cover every
direct shortcut, including the lightning button, digits and switcher. Default to the helm’s machine and the destination
home. Test changing hosts and asynchronous directory selection. Preserve ordered permission composition and
acceptance-time writes.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/fresh-template-base` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/fresh-template-base/01-outcome`. Restructure corrections into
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
`farhelm-plan-fresh-template-base-watchdog.json` in the parent of the executing checkout, outside the record. Sample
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
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. R-ZM4W8
applies to omitted fields. Checked the store contracts, settings-and-preferences and durability-and-upgrades. No
migration. Keep acceptance-time memory writes and host checks.

### Must honor

- R-12PKE — Keep the same prepared draft on a refusal or YOLO question and preserve ordinary launch admission. Keep host
  checks, reveal the same draft on refusal or YOLO and never retry automatically.
- R-WF938 — Keep ordinary New beside an environment on its recipe and place, separate from an intrinsic launch. Ordinary
  New beside an environment retains its recipe and place.
- R-8WRYM — Read fresh templates and bindings from the pushed store, keeping sequence capture semantics.
- R-5RZZ4 — Use the existing danger ordering. Keep first-agent, direct permission and explicit template exceptions
  specific to the banner. Use existing danger ordering. Preserve first-agent and batch exceptions for the banner only.
- R-2456G — Retain the escalation banner, timing and Undo where applicable. Keep the danger banner and Undo for
  automatic escalations.
- R-AZKKN — Use the shared ordered template application and name the field on refusal. Use the shared template
  application function without changing CLI behavior. Use the shared ordered application function. Keep one pure ordered
  template fold. Retain the shared ordered template fold and field refusals. Keep the single ordered template
  application function shared by helm and UI.
- R-4WMR6 — Retain the shared fold's combined YOLO answer, including the explicit command-line answer exception. Never
  replay an individual command YOLO answer over the combined result. Combine YOLO answers once through the shared
  template fold. Retain the shared fold for stacked command YOLO answers.
- R-4W7XQ — Use LaunchHarness::omitted_permission as the only source of intrinsic permissions. Read the harness's own
  omitted mode from the single authoritative source. Use the one omitted-permission definition. Use intrinsic permission
  defaults from the shared source. Use each harness's canonical omitted permission.
- R-53JY9 — Keep the shared harness reconciliation for all selection paths. Use shared agent reconciliation, including
  clearing incompatible choices. Keep reconciliation common to agent choices and templates.
- R-05AM3 — Switching through a default-YOLO harness drops earlier explicit YOLO provenance. Passing through a
  default-YOLO harness drops earlier explicit YOLO provenance. Preserve the permission provenance boundary on agent
  changes. Maintain the boundary between a harness default and explicit YOLO on harness changes.
- R-MWNX1 — Keep the ordinary New form's remembered permissions and the helm's existing memory policy. Keep helm-owned
  memory, discard omitted-mode equivalents, ordinary New still reads it. Ordinary New continues to use remembered
  permission, distinct from fresh shortcuts.
- R-XTSRJ — Preserve mutual exclusion between launches and host registry changes.
- R-9K96Q — Do not base launch permissions or inheritance on observed screen mode.
- R-Z3TQ4 — Use declarations for command permissions and agent type, never command-text inference.
- R-VR614 — Preserve launcher draft switch and prefill rules separately from submitted prompt recovery.
- R-QH23V — Use the selected agent's own valid choices.
- R-ZHT0B — Changing agent type or selecting a shell clears the conversation selector.
- R-QHKAV — Keep accepted shortcuts out of the terminal and preserve plain Ctrl+K off Mac. Accepted template-list chords
  never reach the terminal.
- R-183AG — Retain helm-written launch memory on acceptance.
- R-5KF5P — Bypassing remembered prefixes for this draft does not erase them. Keep existing per-agent prefix writes and
  clears after accepted launches. Keep writing remembered wrappers.
- R-1V5XT — Preserve custom agent wrapper memory for other flows. Keep custom wrapper memory per registration.
- R-48XTJ — Use the existing exhaustive decision sites for harness and provider differences. Use the existing exhaustive
  decision homes for harness or provider differences. Keep harness and provider decisions exhaustive in their designated
  homes. Keep harness and provider decisions in exhaustive dispatch. Use exhaustive harness and provider decision homes
  for any distinctions.
- R-GGHZ4 — Omissions keep the accumulated value. Preserve command-line YOLO combination exceptions.
- R-TQZ9Q — Keep absent distinct from reset and explicit wrapper clear. Distinguish an absent template field from
  explicit null.
- R-SAH4H — Post-launch preference and history writes retain their ordinary meaning.
- R-9H90D — Route all five shortcut origins through one dispatcher. Dispatch template origins and ordered references
  through one dispatcher. Keep one dispatcher for template shortcuts. Use the one template dispatcher and ordered
  references for accepted shortcuts. Keep the common dispatcher with origin and ordered references. Keep one ordered
  dispatcher with distinct shortcut origins.
- R-RH01T — Use New's snapshot and submission path after composition. Share New's snapshot and submission path after
  initializing the correct draft. Use New's same submission path. Keep New's snapshot and launch path after resolving
  the fresh draft. Use New's snapshot and submit path with the fresh initial values.
- R-KP0KP — Apply ordered sequences to an open draft without launching.
- R-Y78T9 — Preserve open-form shortcut ordering, refusal and busy behavior.
- R-QAPWR — A waiting New form alone returns with its draft and no template applied.
- R-4FH5Z — An incomplete result opens New with the same choices and origin-specific banner.
- R-ATB8Q — Select the result only if the user has not moved on.
- R-KJ5VF — Equivalent controls share pending decisions and behavior for the same target.
- R-6PJ1J — Count Custom, missing or unsupported saved modes as YOLO too.
- R-Q9RWS — Keep atomic application, listing existing places even if an earlier recipe gets overridden.
- R-QNDMB — Reseed untouched folders with the applicable default only, never on a history refresh.
- R-EJQPF — Keep installation checks for explicit host and folder pairs.
- R-RHA5A — Treat recipe and place as one choice and reject missing references.
- R-0S4WZ — Only successful explicit GUI choices teach defaults.
- R-DA72H — Record only after host success.
- R-RMC2Y — Preserve permission memory and clearing rules for ordinary New. Fresh direct launches do not read memory.
- R-XTM9M — Keep per-agent wrapper memory writes intact. Do not load it during direct template composition.
- R-53A55 — Guarded is the intrinsic mode wherever supported.
- R-BFYED — Pi, OpenCode and Goose default to YOLO.
- R-8RFZD — Reconcile incompatible choices and clear the previous agent's default on switches.
- R-YA7TT — Keep independent host confirmation checks before dispatch.
- R-NDFEJ — A YOLO launch on an asking host requires confirmation.
- R-GZH60 — Read templates at the press and preserve save ordering. Do not overtake earlier template saves.
- R-X712X — Keep incomplete-template explanations specific to the origin.
- R-TD05W — Resolve the chosen Cmd+J name afresh. Resolve Cmd+J picks afresh, retaining the missing-template fallback.
  Resolve a picked name afresh and preserve behavior for a deleted template. Resolve the picked name afresh and preserve
  the missing-name fallback.
- R-QR5S8 — Refused batches apply no partial edits.
- R-S5F31 — Busy launcher permits no second submission.
- R-G2CDR — Keep waiting forms with their action, target, draft and notice.
- R-2ZPSB — Preserve the existing YOLO answer bindings at dispatch. Keep the host's YOLO confirmation on ordinary launch
  dispatch. Keep YOLO answers bound to the original dispatch. Preserve the original launch dispatch through host
  confirmation.
- R-97RXT — Retain checkout preview consent for marked and numbered shortcuts.
- R-QHP63 — Do not retain an armed preview launch across a changed decision.
- R-43XN2 — Keep recipe and place together and separate from ordinary host identity. Never fall through an unavailable
  recipe.
- R-H5QV0 — Respect the separate agent card and launcher sandbox confirmation rules, including size scope.
- R-9Y3T0 — Preserve ordinary New beside a sandbox and distinguish shortcut placement.
- R-VYHXV — Editing a visible launcher preserves focus or recovers it when the focused control disappears.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-JAC03 (wording confirmed by the maintainer on 2026-12-26). Planning baseline — “A direct quick launch uses New's
  launch path; placement defaults to the open session's original ordinary host if listed, else this machine.” Proposed
  wording — “Every direct template launch (Cmd+J, a sequence outside the launcher, quick switcher, bolt or digit) uses
  New's admission path but starts from intrinsic defaults before its first template. Omitted placement means this
  machine and an omitted folder means the destination's home. No field comes from the open session, history or
  remembered choices, even on agent selection or when the draft opens in New. Use the agent's own default mode and no
  remembered prefix.”
- R-8X97J (wording confirmed by the maintainer on 2026-12-26). Planning baseline — “The launcher's host defaults to the
  open session's install (by recorded identity), else the helm's own host.” Proposed wording — “Fresh direct template
  launches default to the helm's own host. Ordinary New defaults to the open session's install by recorded identity,
  else the helm's own host.”
- R-FB2G4 (wording confirmed by the maintainer on 2026-12-26). Planning baseline — “The create form prefills the folder:
  the selected session's directory on that installation (for a quick launch out of sight, the session open at the
  press), else the newest plain-folder recent setup there, else `~`.” Proposed wording — “A fresh direct template launch
  defaults to `~` on the chosen host, including after a template changes hosts and when the result opens in New.
  Ordinary New uses the selected session's directory on that installation, else the newest plain-folder recent setup
  there, else `~`.”
- R-KQFHG (wording confirmed by the maintainer on 2026-12-26). Planning baseline — “Switching agent types or custom
  agents loads the new agent's remembered prefix over the old one, typed or not; reselecting the same agent keeps the
  prefix.” Proposed wording — “A fresh direct template launch starts with no prefix. Choosing agents while applying its
  templates keeps the prefix set so far unless a template sets or clears it. In an open launcher switching agent types
  or custom agents loads the new agent's remembered prefix over the old one, typed or not. Reselecting the same agent
  keeps the prefix.”
- R-RH01T (follows the settled decision). Planning baseline — “Quick launch uses the same snapshot and submit path as
  New.” Proposed wording — “Quick launch uses New's submission path. Every direct template launch outside New builds its
  snapshot from intrinsic defaults and the ordered templates. In New the sequence edits the visible draft.”
- R-MWNX1 (follows the settled decision). Planning baseline — “The desktop app keeps no local mirror and starts New from
  the helm's remembered word.” Proposed wording — “The desktop app keeps no local mirror. Ordinary New starts from the
  helm's remembered word. Every direct template launch outside New uses intrinsic defaults and keeps that base if it has
  to open New.”
- R-CM2KA (follows the settled decision). Planning baseline — “Quick launch applies a template's edits in the same way
  before starting the agent.” Proposed wording — “Apply the same ordered edits to the intrinsic defaults for a direct
  launch (R-JAC03), without loading remembered values when the agent changes. In an open launcher edit its visible
  draft.”
- R-VBXRE (follows the settled decision). Planning baseline — “except for how YOLO answers combine (R-GGHZ4).” Proposed
  wording — “except for how YOLO answers combine (R-GGHZ4) and the exclusion of remembered choices in direct launches
  (R-CM2KA).”
- R-DSP39 (follows the settled decision). Planning baseline — “Each edit works as it would by hand, except that YOLO
  answers combine per R-GGHZ4.” Proposed wording — “Each edit works as it would by hand, with the YOLO rule in R-GGHZ4
  and no loading of remembered choices during direct launches (R-CM2KA).”
- R-ATHWC (follows the settled decision). Planning baseline — “Absent leaves the current prefix unchanged, including a
  remembered one” Proposed wording — “Absent leaves the current prefix unchanged, including a remembered one already in
  the open launcher. A direct template launch starts without one and never imports a remembered prefix (R-CM2KA)”
- R-2ECM7 (follows the settled decision). Planning baseline — “through the fresh quick-launch path.” Proposed wording —
  “through the fresh quick-launch path from intrinsic defaults (R-JAC03).”
- R-NJ651 (follows the settled decision). Planning baseline — “Sequences compose templates without changing the
  single-chord shortcuts.” Proposed wording — “Sequences outside the launcher start from intrinsic defaults (R-JAC03).
  In the launcher they edit the visible draft (R-KP0KP).”
- R-GGHZ4 (follows the settled decision). Planning baseline — “Fields a template omits keep the launcher's current
  values” Proposed wording — “Fields a template omits keep the draft so far, starting from intrinsic defaults where
  R-JAC03 specifies them”
- R-RMC2Y (follows the settled decision). Planning baseline — “The memory is helm-wide, across every client.” Proposed
  wording — “The memory is helm-wide, across every client. The intrinsic launches in R-JAC03 ignore it and use the
  chosen agent's default unless the templates set a mode.”
- R-XTM9M (follows the settled decision). Planning baseline — “a launch without one clears only that agent's memory.”
  Proposed wording — “a launch without one clears only that agent's memory. The intrinsic launches in R-JAC03 ignore
  prefix memory.”
- R-P2NN2 (follows the settled decision). Planning baseline — “Templates and bindings are read at the press, and so is
  which session counts as open for the default folder of a launch out of sight” Proposed wording — “Templates and
  bindings are read at the press. Intrinsic launches (R-JAC03) wait for the catalog but never use the open session,
  remembered wrappers or history. Only other unseen launches capture the open session at the press and use the following
  defaults”
- R-2TKVM (follows the settled decision). Planning baseline — “Otherwise New's prefill goes into an unseen launcher”
  Proposed wording — “Otherwise the prefill for that origin (R-JAC03) goes into an unseen launcher”
- R-2CBD0 (follows the settled decision). Planning baseline — “a refusal shows New on its prefill with it.” Proposed
  wording — “a refusal shows New with that origin's prefill and the reason.”
- R-01R5P (follows the settled decision). Planning baseline — “remembered defaults, recent setups and a pending checkout
  preview react exactly as to the same edits by hand” Proposed wording — “recent setups and a pending checkout preview
  react as to hand edits, as do remembered defaults except during intrinsic application (R-JAC03)”
- R-56NCB (follows the settled decision). Planning baseline — “Switching agent type loads that type's remembered prefix
  words” Proposed wording — “Outside intrinsic application (R-JAC03), switching agent type loads that type's remembered
  prefix words”
- R-XH3G1 (follows the settled decision). Planning baseline — “a hidden quick launch waits for history on the current
  connection.” Proposed wording — “a hidden launch waits for history on the current connection only if its default uses
  history (R-FB2G4).”
- R-P46SB (follows the settled decision). Planning baseline — “and a hidden quick launch then opens New with an
  explanation instead of launching.” Proposed wording — “and a hidden launch relying on that history then opens New with
  an explanation instead of launching.”

## Release note

No release note needed.

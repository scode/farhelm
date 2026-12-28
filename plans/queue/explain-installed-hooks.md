# Correct the conversation tracking guides

- **Explain what turning off hook setup leaves behind.** In the Grok and terminal Antigravity guides explain that
  installed hooks may still report conversation IDs for Restart until removed on each host. From plan
  `agent-command-guidance`. Effort: `efforts/user-experience-tweaks.md`.

## Maintainer choice

Leave the app as landed. Correct the guides. Turning off conversation hook setup under Settings → Agents stops future
installation and updates. Files already installed for Grok or terminal Antigravity can still tell Farhelm the
conversation ID for Restart until you remove them on each host.

## Implementation and acceptance criteria

Only the conversation hook choice is in this dedicated documentation plan. Helper command work is separate.

Turning off Set up conversation hooks on all hosts at launch after using Grok can still leave Restart available the next
time you launch it. Setup controls installation and updates. Hooks on disk can still report conversation IDs inside
Farhelm and Restart may become available after verification. The user has to remove the files on each affected host.
Preserve the existing paths, including the Grok home override, and the distinction from manually installed hooks
elsewhere.

Use a dedicated docs session per website/AGENTS.md, “Regular changes do not edit docs pages”. Keep this request
separately traceable. A pointer note alone does not fix the guides. Correct Grok’s Setup and Restarting sections
including the hint ending when resumable, Antigravity’s Set up Restart section for terminal mode only, and the common
hook guide’s FARHELM_AGENT_HOOKS paragraph and troubleshooting bullet. The host policy also prevents installation and
updates without silencing persistent callbacks. Keep the per-launch hook case distinct. Antigravity (Farhelm) uses its
protocol. No new removal action, settings text, files on hosts, screenshots or runtime tests. Check the three pages
against the switch-on, never-installed and previously-installed cases, check formatting and links as applicable.

Add harness-grok to the Antigravity guide's [[docs]] parts in website/CONTRACT.md so standalone reviews see R-HR0F4
covering removal of the whole plugin directory.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/explain-installed-hooks`. Follow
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
Use `plan/explain-installed-hooks/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
including resumed ones, instead of stacking corrections. Check claim ownership and push records before every bookmark
push. Never mark ready, merge or edit plans/. Only the queue script moves state. Follow root AGENTS.md for commits,
fragments and validation. This dedicated docs task edits only the named pages and their mapping. Follow
website/AGENTS.md. Leave screenshots alone.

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
`farhelm-plan-explain-installed-hooks-watchdog.json` in the executing checkout's parent, outside records. Sample every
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

Only the website manifest mapping above. No product rule changes.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-07Q6M — `--no-daemon` in command launches
- R-0B625 — Restart with without a captured conversation
- R-0WHNW — The offer explains the lasting change
- R-1DHJ0 — Restart's reason for a reporting agent
- R-1MZQ5 — Hook-setup switches
- R-2XD34 — Antigravity's reports
- R-32V9K — Per-launch hooks leave nothing behind
- R-3325K — Transcript format changes
- R-33B77 — Hook-setup consent on create and Restart
- R-3D40R — Don't ask again
- R-3RSJY — Which Claude hooks Farhelm subscribes to
- R-3S0KP — A failed install and a host policy
- R-3VMY2 — Restart resumes the session's own conversation
- R-3XDE5 — Restart is offered only when it can resume
- R-3ZGTQ — The Antigravity callback's reply
- R-3ZMF0 — Rejection changes nothing
- R-46TP5 — Why Restart is unavailable
- R-4D6R9 — Admitted files are checked at Restart, not polled
- R-4JAN2 — Which harnesses must integrate
- R-4RW2Y — Where the persistent hook files live
- R-4TKCD — A first record Farhelm cannot use
- R-5JTFV — Capture is read-only on vendor records
- R-5JY58 — Grok's pin and ancestor correction
- R-765KA — General statements describe ordinary operation
- R-7ST9B — A named Restart with that cannot report clears the capture
- R-816JY — Outcomes of Restart's exact-target check
- R-8637G — Who may opt in to hook files
- R-8XGJP — A refused report changes nothing
- R-A6JEC — Launch settings and conversations
- R-AHMF8 — The agent configuration Farhelm changes
- R-ANJE2 — The instructions pointer line
- R-AZTQ6 — Grok ordering
- R-B7TTN — Persistent hooks carry no pointer
- R-B8WFP — Grok's two spellings
- R-BJG3D — Grok readiness
- R-BPK4S — No garbled resume
- R-BT97N — The five admission steps
- R-C30Z4 — Instructions without hooks
- R-C7SQB — A selector is a one-time start argument
- R-CB872 — The per-generation setup result
- R-CGZ9J — Waiting and capture over the protocol
- R-CTR2H — Restart with stays reachable
- R-CWSC0 — A direct agent's launch resumes over its protocol
- R-DWXAQ — The hint's actions
- R-DZ94T — What the persistent hook files hold
- R-EM332 — Launch-attached integration is invisible
- R-F9K19 — What a restart offer says
- R-F9NYV — The hook always answers
- R-G0SAA — Command launches that cannot restart
- R-G1VV8 — Record readers verify, never discover
- R-G66Q2 — Tool commands stay in the session that requested them
- R-GB343 — The main surface and its shell tabs
- R-H4XZZ — Identity comes only from the harness's report
- R-HR0F4 — Hook files Farhelm owns
- R-J5WYD — What a Grok callback may select
- R-J9N9H — The first record must be user input
- R-JB9SF — Plain Restart resumes the session's own conversation
- R-JCVYT — Antigravity admission reads one record
- R-JY2D3 — No unreliable heuristics
- R-K9YVJ — A named Restart with keeps the old capture until reported
- R-KPPX6 — Opt-in hook setup for Grok and Antigravity
- R-MDAXG — Set up and launch, Launch without
- R-MJ1HM — Restart's Grok evidence check
- R-QCJ51 — A capture suppresses missing-report warnings but leaves persistent setup failures visible
- R-QXYF0 — OMP's private extension
- R-RA9ED — No shared background server
- R-RFJAV — Named starts open directly
- R-RNA6K — The hint ends with a captured conversation
- R-RQBTB — Plain Restart of old Grok
- R-S249S — No captured identity means no Restart
- R-S2AWK — Hosts
- R-SF10P — The hint for a session without setup
- R-SMPC8 — Stored identities stay usable
- R-T7RS3 — Codex's per-session profile
- R-TMZS8 — Per-launch hooks and the vendor-owned boundary
- R-V10HW — No hook, no pointer
- R-VCH5M — Resume keeps the flags, and waits for a verified conversation
- R-VH2PB — Installed hooks outlive the setting
- R-VPWKV — Agents launch without Farhelm's configuration changes
- R-VY0JW — The introduction is a hook
- R-WBQ3F — Resolution follows the Resume offer
- R-WCS3E — Grok Build 2.x for new launches
- R-X4A5H — Proofs per kind
- R-X7AK4 — Grok lookup failure
- R-XCQ5R — The launcher's setup offer
- R-XX7N9 — The injected environment
- R-YA6QK — A `/new` delivery race
- R-YM7VK — When agent files are read
- R-YMM23 — Per-launch hooks for Muse
- R-YNEAA — Resume needs a proven binding
- R-ZMSBZ — What OpenCode does not integrate
- R-ZWC3B — The Grok corridor

### Concerns

- R-3BX7G no, no wire or stored launch change.
- R-6D400 no, no hosts, adoption, tags, replay or snapshot change.
- R-RDJKN no, no app or helm fetch, feedback or release endpoint change.
- R-ZM4W8 no, no change to persistence, format, defaults or behavior across restart.
- R-QMPWJ no, no moving paths or new restrictions on older sessions or resumed conversations.
- R-C5698 no, no change to installation, updating, removal, bundle or published release material.
- No change to CLI teaching or terminal output. No outbound connection, credentials, trust, deletion action or
  harness/provider code. Existing manual file removal advice stays limited to the owned paths. No new UI operation or
  overlap.

## Release note

No release note needed.

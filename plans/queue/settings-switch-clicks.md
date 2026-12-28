# Settings switch clicks

- **Keep switch explanations safe to copy.** In Settings and Host settings, let only the switch and its short label
  toggle a setting that saves immediately. Make its explanation selectable. From plan `settings-consent` (#6888).

Maintainer chose “Go with the council's opinion where they are confident” on settings-consent. Both decisions were
confident. “Make only the switch and its short label clickable for all immediate saves in global and host settings. Let
people select the explanation.” “Leave the rest alone. No extra confirmation is needed for an intentional click.”

## Reviewed outline and acceptance criteria

One focused GUI PR. Audit the switches by how they save, including those using their own save routes. Keep the folder
trust and conversation hook examples. Apply the same layout (switch beside the short label on the left, wrapping
explanation below) to shared choices including sounds, the App updater, ready checkout, Tensorlake creation, Mac tunnel
consent, Tailscale and all five host permissions. Include every other switch saving immediately in these dialogs. Leave
explicit Save forms like ntfy and custom agents, other controls and other surfaces alone.

Build on settings/card.rs consent_help, Checkbox inline_primary and accessible_description as used in
settings/hook_settings.rs. Share the small layout between Settings and hosts/settings.rs, giving each explanation its
own stable identity. Keep current dynamic wording, accessible names and full descriptions, state, hover help, links,
separate sound previews, search, focus, wrapping and scrolling. Reuse existing selectable text and counted clipboard
actions for keyboard and Edit menu copies, including when a dialog has focus. Clicking, dragging or copying an
explanation never operates the switch or opens its confirmation. Keep text selectable while a save is pending. No
row-wide or blank-area activation. Preserve Space, assistive activation, disabled and busy behavior, the value shown at
press time and rejection of stale presses. Keep existing save routes, timing, failures and closing behavior, including
local automatic updates. Retain existing questions such as the warning before enabling tunnels. No new confirmation,
permission, storage or change to what any switch grants.

In that PR add this sentence to R-2743Q in CONTRACT/settings-and-preferences.md (summary and corresponding detail,
keeping all current obligations), with enforcement references to the new tests. “In Settings and Host settings, only the
switch and its short label are click targets for an immediate switch change. The explanation stays selectable and
copyable without changing the setting, including during a save.” Record the confirmed decision in spec-lore/HISTORY.md.
Preserve security policy. No website page edits.

Exercise real mouse clicks, dragging and copying in GPUI tests in both dialogs, including billing and permissions,
checking no writes or prompts, exactly one intended action on switch, label or Space where enabled, dynamic help, focus,
accessibility, pending and stale presses, refusal, and clipboard precedence including Mac Copy. Check narrow layouts,
separate actions and existing confirmations. Inspect and update affected GUI goldens per repo rules. Remove the TODO in
the last PR. Use the standard plan execution process, no-workhorse, draft PRs, ordinary review per PR and whole-stack
spec review at delivery. No dependency on other plans.

Reuse the existing heading style without requiring trust and hook rows to lose their marks or paragraphs. Keep Play
separate. Check the space around it no longer toggles anything. Exercise the local updater press guard, Host settings
Edit menu Copy and input cancelling a waiting Close. Include the Tensorlake child module when routing.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/settings-switch-clicks`. Follow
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
Use `plan/settings-switch-clicks/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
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
`farhelm-plan-settings-switch-clicks-watchdog.json` in the executing checkout's parent, outside records. Sample every 60
seconds with one `--path` each for checkout, home, system temp, status directory and session scratch. Restart to include
any new worktree or build directory on another filesystem. Keep defaults. Alert below 5 GiB free (a quarter on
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

## Spec compliance

Carry every edit below in the PR that changes behavior. Run step 11's whole-stack review once before delivery and apply
`.agents/spec-compliance-review.md`, "Repeating a review". Block for unlisted changes needing maintainer approval.
Verified local text or spec corrections do not restart ordinary review, scope reassessment or unaffected runtime checks.

### Must change

CONTRACT/settings-and-preferences.md R-2743Q, listed explicitly, no new approval required. The maintainer adopted
confident council decisions for settings-consent, including “Make only the switch and its short label clickable for all
immediate saves in global and host settings.” The additional UI restriction changes no security meaning.

Current summary — “Switches outside forms, the Voice shortcut and microphone choice and the Hosts idle auto-suspend
picker save at once (presets, default and exact custom durations in detail). A click on a switch that saves at once,
here or in a host's settings, does nothing if its value changed by itself after the press began. Forms have one footer
Save and Discard on pages with unsaved changes (the recipe and credential editors' actions too). Checkouts saves folder
then command.”

Current relevant detail — “A click on a switch that saves at once is ignored if the switch changed by itself after the
mouse button went down. The next click acts on the value the switch then shows. Keys and a screen reader's press work as
usual. This covers a host's permission and Tailscale switches too (R-G8CKR), so letting go of the button never grants a
permission the user was removing.”

Proposed summary and detail retain all current text and add “In Settings and Host settings, only the switch and its
short label are click targets for an immediate switch change. The explanation stays selectable and copyable without
changing the setting, including during a save.” Add test references and record the decision against R-2743Q in
spec-lore/HISTORY.md.

### Must honor

- R-2743Q Keep all existing save boundaries, press guards and assistive and keyboard behavior.
- R-569FE Prevent accidental changes while reading or selecting.
- R-KJ5VF Keep equivalent controls consistent.
- R-0GZCQ Keep actionable failures visible subject to existing exceptions.
- R-G9KB0 Use the shown control and honor the accessible press hit test.
- R-YT23K Preserve explicit guards even with early input.
- R-DT3YT Carry the shown state into a request or question.
- R-TS3VJ Wait for presentation.
- R-2TZ5M Live state may refuse, never retarget.
- R-CEG08 Ignore synthesized keyboard clicks.
- R-8AQQD Leave Space with the switch.
- R-R6TZG Expose consent, help, status and unavailable states.
- R-K8WN2 Keep focus on non-control clicks.
- R-8E0C9 Input counts even if focus is unchanged.
- R-W4PPP Keep all scrolling keyboard reachable.
- R-WXCAY Ordinary Tab need only reveal the control.
- R-4J7VJ Preserve hover help.
- R-NJES0 Keep the switch's role, name and help.
- R-SAMRN Key each explanation by domain identity.
- R-C65ZF Handle Mac Copy along the focused dispatch path.
- R-KB6F9 Count clipboard writes through components.
- R-1JGRX A newer copy supersedes a pending file copy.
- R-3FK26 Clipboard failures stay silent.
- R-4YZ96 Copy stays responsive.
- R-F8C4B Reuse the existing UI owners.
- R-VE9DD Use real text for layout-sensitive tests.
- R-9CBSD Use activated in-process windows for focus tests.
- R-A9CWW Let wrapping children shrink.
- R-44AXK Give repeated text items a computed width.
- R-JTDBW Keep help searchable.
- R-2KR14 Keep result reveal and focus handoff.
- R-4YYYY Preserve the narrow layout and independent scrolling.
- R-EV4ZQ Keep pending work and outcomes across sections.
- R-A39SS Follow pushed values and help.
- R-GP73S Restore the saved choice with its adjacent error on refusal.
- R-MX3GK Unsaved choices stay local to the relevant control.
- R-FN7TM Suppress superseded results.
- R-9VCZC Never retry a failed save automatically.
- R-NR1D5 Wait for switch saves unless input cancels the close.
- R-5QYXT Record refusals before resuming close.
- R-FCTN5 Reveal the refused switch and failure when the user waited.
- R-JT9J7 Keep outcomes with their controls.
- R-1VRAE Preserve the spare switch's save fence.
- R-A4C2C Keep the cache disclosures and link.
- R-EPBN2 Keep four independent sounds with separate play buttons.
- R-8BSR6 Leave the ntfy and Blocked agents form together.
- R-WJQWR Keep automatic updates local to the installation.
- R-0CP42 Keep confirmation exclusions in help.
- R-1PRZX A refused opt-out reversal leaves confirmations skipped and says so.
- R-Y3802 Keep both host choices and their current behavior visible.
- R-CST9V Preserve remote update help and save semantics.
- R-TCJM8 Show only the acknowledged sandbox choice.
- R-NM54E Keep the prominent tunnel warning.
- R-Z0J91 Preserve consent and revocation behavior.
- R-6D9A7 Keep tunnel consent Mac-only.
- R-G8CKR Keep all five host permissions.
- R-FDMZZ Preserve the host frame and section scrolling.
- R-48RSY Preserve saves and results on navigation.
- R-VJ0D4 Keep pending host close, input cancellation and refusal handling.
- R-9XYC5 Respect Tailscale's launch exclusion.
- R-4WE27 Keep permission order and scope help.
- R-532BN Display and change each stored permission independently.
- R-X8BGV Keep the link grants distinct.
- R-ZASES Preserve trust scope help.
- R-8WHZV Preserve shared trust links and operations.
- R-VH2PB Keep hook removal paths available.
- R-SMCM7, R-F64VS, R-4DGJ9 — preserve the prior confirmed press guard and record the new decision.
- R-569FE, R-KJ5VF, R-0GZCQ — protect against accidental changes, keep equivalent controls consistent and surface save
  failures.
- R-6R5W6, R-A39SS, R-EJJ1R, R-MX3GK, R-P8E54 — follow pushed state and isolate pending choices.
- R-ZAXXN, R-9VCZC, R-GP73S, R-FN7TM — preserve refusal, rollback, no replay and supersession.
- R-AP3N5, R-4YYYY, R-7GS15, R-9BKQW, R-JAXZF, R-JTDBW, R-2KR14 — keep placement, narrow layout, links, search, focus
  and reveal.
- R-EV4ZQ, R-NR1D5, R-V4FJX, R-32JTB — keep work across sections and respect waiting close and subsequent input.
- R-DT3YT, R-TS3VJ, R-2TZ5M, R-2JEE1, R-CYFE7 — act on presented state, refuse stale presses and keep existing
  questions.
- R-PCB77, R-DBKX9, R-KB711, R-35JH4, R-4PRNS — preserve empty clicks, dismissal and raised tunnel warning.
- R-T3YQ8, R-F4JWS, R-42WBP, R-AXZPT, R-KYSGE — keep normal hover and focus help.
- R-J71VR, R-XBPQ5, R-4XB1H, R-WXCAY, R-BKMZE, R-VWZ6A — reuse focus, reveal and action handling.
- R-9XYC5, R-XTSRJ — keep Tailscale's launch exclusion one-sided.
- R-H800G, R-51HMW, R-ZX8CM, R-XMES4, R-P63VN, R-68T9A, R-TS3PM, R-51X61 — preserve store, save and completion
  semantics.
- R-84MEN, R-J2DFA — leave the ntfy form and shared Always update behavior intact.
- R-ZV6NH, R-6XCCZ, R-898GY, R-17MA0 — preserve sparse ordered writes and pushed state.
- R-P8B0C, R-1MZQ5, R-VX02Y, R-6VNWV — keep the existing trust, hook, spare checkout and tunnel routes and authority.

### Concerns

- R-3BX7G — no peer or wire changes.
- R-6D400 — no terminal or agent host state, adoption or replay changes.
- R-RDJKN — no changed release fetch or feedback behavior.
- R-ZM4W8 — no stored meaning, format, default or restart change.
- R-QMPWJ — no change to running sessions, paths or resumed input.
- R-C5698 — no installer, updater handoff, bundle or publication change. The App switch only changes where a click
  lands.
- Checklist — no compatibility fixture change, no lifecycle change, no packaging or site change, no agent CLI or
  terminal change, no added connection, credential flow, trust decision or destructive action, no new provider or
  harness branch. Existing trust and permission controls have a smaller target. No semantic trigger needed.
- Short UI operations. Keep current busy and press guards. Selection and Copy do not start a competing save. Preserve
  required section changes and close handling. Add no new overlap.

## Release note

No release note needed.

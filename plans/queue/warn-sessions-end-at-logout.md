# Hosts that end sessions at logout

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/warn-sessions-end-at-logout` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/warn-sessions-end-at-logout/` pull requests. If it does not exist,
this is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-warn-sessions-end-at-logout-watchdog.json` in the parent directory of the executing
  checkout (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

Farhelm promises that sessions keep running when you close the app or lose the network. On a Linux host that promise
depends on a setting called lingering. Without it, the system may stop everything the account runs once its last login
ends, and Farhelm's own connection can be that last login. Today host setup says only that the supervisor "starts at
login, not at boot", and nothing checks container hosts at all.

After this work, host setup says plainly when sessions may end at logout and gives the command an administrator can run.
The container check says the same about container hosts, with a button that turns lingering on. Nothing is changed on a
host unless you press it. (Host setup already tries to turn lingering on as a step you confirm; that stays.)

Findings, by their `TRIAGE_OUTCOMES.md` headings: `refused-linger-setup-hides-session-loss.md` and
`container-host-without-lingering-loses-sessions.md`.

## Acceptance criteria

- The setup question for a Linux host says what happens if lingering is refused: the supervisor starts at login instead
  of at boot, and sessions may end when the account's last login ends. Update still asks nothing (R-WXT75); the plan
  text the helm builds for it changes the same way, and its finished run says it as below.
  (`refused-linger-setup-hides-session-loss`)
- When lingering is refused or cannot be turned on, the finished run says the same and shows the command
  `sudo loginctl enable-linger` with the account's name, or with `<account>` when that name is not a plain one. The run
  still completes. (same finding)
- When the check finds lingering off on a usable container host, the New session dialog says so beside the chosen
  container host, before launch, and Settings → Containers says so on that host's row. Launching stays possible.
  (`container-host-without-lingering-loses-sessions`)
- Beside the warning is a button that turns lingering on for that account, with a line saying that it applies to
  everything the account runs there. Only pressing it changes anything; opening New session, Settings or Refresh never
  does. (same finding)
- If turning it on works, the warning goes away. If it is refused, the warning stays, with the reason and the
  administrator's command. If the host does not answer in time, Farhelm says so and carries on. While it runs, the
  button is busy in both places and ignores presses, and a refusal shows in both. (same finding)
- A host where lingering is on, or cannot be read, shows no warning and works as before. (same finding)

## Settled decisions

### Decided by the maintainer

- 2026-12-24, on the question "Must a question or approval show everything you're agreeing to, or say what it isn't
  showing?": "Always show it or say so". The option said: "Host setup and the container check also say when your
  sessions may end at logout, and Farhelm offers to turn that off on a container host, but only if you choose it."
- The ledger's outcomes, both fix spec+code:
  - `refused-linger-setup-hides-session-loss` (R-X1JQC and R-QS055): "Say it, with the administrator's command".
  - `container-host-without-lingering-loses-sessions` (R-8A4M7): "Warn, and offer a button that keeps sessions running
    after logout. The check itself changes nothing, since it runs whenever you open New session".
- 2026-12-24, on the planning page: the warning and its button appear both in New session, under the chosen container
  host, and in Settings → Containers, on that host's row, as sketched there. The exact words still get the text review.

### Repository constraints

- A refused optional step is reported and skipped, never escalated (R-23V6X). Farhelm never runs `sudo`.
- Uninstall leaves lingering as it is (R-EZXJ6).
- Text a host supplies is untrusted, the account name included (R-BN9KY, R-07RYQ).
- Commands for a place Farhelm has verified go through the verified place path (R-31EF2, R-EC0HD).
- New wording in the app gets the user-facing text review (`.agents/user-facing-text-review.md`).

### Planner's choices

- **The wording says "may".** Whether and when processes end depends on the host's login settings and on other logins.
- **Lingering is not a requirement for a container host.** A host without it stays usable, as decided ("Warn").
- **Only a clear "off" warns.** If the setting cannot be read, the helm logs it and shows nothing. A guess would teach
  people to ignore the line.
- **The helm puts the command together, not the app.** It inserts the account name only if that is a plain name (ASCII
  letters, digits, `.`, `_` and `-`, not starting with `-`, at most 64 characters). Otherwise it shows `<account>`. So
  nothing odd can end up in a command people paste after `sudo`. A name is easier to recognize there than a numeric ID.
- **The question before setup does not name the command.** At that point nothing has been refused. It appears with the
  refusal. Fallback: if the text review finds this unclear, add the command there with `<account>`.
- **The button acts at once, with its meaning written beside it.** Pressing it is the choice that was asked for; a
  second question would repeat the same words. The setting removes nothing and can be undone on the host.
- **PR order: host setup first.** It introduces the wording, the command text and the name check the second PR reuses.

## Implementation outline

**Shared pieces (PR 1).** In `crates/farhelm-helm/src/provisioning/backend.rs`, `enable_linger` runs
`loginctl --no-ask-password enable-linger "$(id -un)"`, and `linger_failure_outcome` turns a failure into a degraded
step. Let the shell command print the account name when it fails, pass that through the name check, and add one small
function that returns the administrator's command. Suggested words for the consequence: "The supervisor starts at login,
not at boot, and sessions may end when this account's last login ends, for example when Farhelm disconnects. To prevent
that, an administrator can run: sudo loginctl enable-linger dev".

**Host setup (PR 1).** The question's text is `boot_start_if_enabled` and `login_start_if_refused` in
`provisioning/plan.rs`. The finished run's message is built in `provisioning/service.rs`, which replaces a degraded
linger step's own message with `login_start_if_refused`. Use the step's message there, as for every other step, so the
command reaches the user. Change the simulated backend text to match. Failures of SSH itself stay fatal.

**Container check (PR 2).**

- Read: `probe_inner` in `crates/farhelm-helm/src/environment/podman_probe.rs` already runs a row of read-only commands.
  Add one that prints the account name and `loginctl show-user -p Linger --value` for it. Exactly `no` means off, `yes`
  means on, and anything else, a failed command included, means unknown. It never fails the probe.
- Carry: keep the result in `ReadyPlace` and add an optional field to `ContainerCheckView`
  (`crates/farhelm-proto/src/ui_channel.rs`) holding the administrator's command, present only when lingering reads off.
  It reaches the app through the pushed host entry like the rest of the check.
- Show: a separate note under the launcher's `place_note` (`crates/gui/farhelm-gui/src/launcher/view/placement.rs`), and
  a line on the host's row in `settings/containers.rs`. Put the words and the button in one shared component, so the two
  places cannot drift. Both buttons for a host are one operation (R-KJ5VF): give the operation store
  (`crates/gui/farhelm-gui/src/operations.rs`) a kind of work and a key for it per host, separate from the host's own
  key so that nothing else on the host reads as busy. The store then holds the running state and the last refusal for
  both places, also after Settings closes. While the request runs, draw the button with `Button::busy`, which ignores
  presses and keeps focus, not as disabled, which would give focus up. Adjust the "Plain commands" note in the module
  docs of `settings/containers.rs`. Other Linux container hosts, this machine included, are treated alike.
- Act: a new route next to `/api/hosts/{id}/podman-probe`, for example `POST /api/hosts/{id}/enable-lingering`, with its
  handler in `hosts.rs`. The handler calls `PodmanPlaces::fresh`, as a launch does, and runs the same `enable-linger`
  command as host setup through `PodmanPlaces::command` with the returned row's route and identity, never `None`, so it
  cannot act on a machine that has since been swapped. A place that cannot be confirmed returns that call's own error.
  After success it starts a normal refresh, which clears the warning. A refusal is an ordinary error with a fixed-words
  reason, told apart as `linger_failure_outcome` does (refused, or `loginctl`'s exit status), without the host's stderr
  or setup's words about the supervisor; the warning, which stays, already shows the command.
- Bound: the handler answers within the 20-second host reply bound (`HOST_REPLY_BOUND`, R-JC44E), which covers `fresh`
  too. Past it, it replies that the host timed out and the work carries on. A late success still starts the refresh that
  clears the warning. A late refusal goes to the helm's log, and the warning stays with its command.
- Lane: the new kind of work uses the unordered lane. It waits on the host, and an ordered command would hold up every
  later one, other hosts' included (R-17MA0, R-AHFM9).

NOTE: that sessions really end at logout is read from documentation and a test script, not observed, so every message
says "may". `loginctl`'s manual says lingering keeps the user manager "around after logouts", `logind.conf`'s
`UserStopDelaySec` stops it 10 seconds after the last logout by default, and `scripts/test-provision-centos.sh` turns
lingering on because otherwise "systemd tears the user manager down when the last session ends". No experiment is
needed; say in the report that it was not observed.

No new persistent state and no supervisor change. The new route and the field are between the app and its own helm.

Out of scope: checking lingering on ordinary SSH hosts after setup; a warning for remote Macs; turning lingering off
again; a button for host setup, which already tries; changing how long the shared SSH connection stays open; restarting
sessions that ended.

## Pull requests

1. **`plan/warn-sessions-end-at-logout/01-setup-says-sessions-may-end`** —
   `fix: say when a host may end your sessions at logout`. Finding: `refused-linger-setup-hides-session-loss.md`.
   Carries the shared pieces. Rules: R-X1JQC, R-RGH57, R-QS055. Tests: the exact-words test
   `update_confirmation_names_every_run_step_exactly`; the refused and the otherwise failed linger step in
   `provisioning.rs`, both in the step and in the finished run's message; account names that are not plain fall back to
   `<account>`; `any_remote_linger_failure_degrades_instead_of_failing_the_run`. Update the text in
   `hosts/setup/tests.rs` and re-render the affected goldens in `goldens/hosts.rs`.
2. **`plan/warn-sessions-end-at-logout/02-container-check-warns`** —
   `fix: warn when a container host may end sessions at logout`. Finding:
   `container-host-without-lingering-loses-sessions.md`. Rules: R-8A4M7, R-A7P8K, R-PD32Z, R-7TNT4, R-NR1D5, R-RY5HT,
   and the last clause of R-X1JQC. Add `crates/gui/farhelm-gui/src/store` to `depends` in
   `crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md`, whose section already uses the operation store. Tests
   in `podman_probe.rs`: off, on, unreadable and failing reads, none of which changes usability; no probe ever runs
   `enable-linger`. Helm route tests: success refreshes the check; a refusal returns its reason; an outdated check is
   refreshed first; a changed place identity runs nothing; a host that never answers gets a reply at the bound, and a
   late success still refreshes the check. App tests: the warning and button appear in both places only for "off",
   Launch stays enabled, a press sends one unordered request, a press in one place makes the other place's button for
   that host busy, and a refusal shows its reason in both. Update the exhaustive `ContainerCheckView` fixtures in
   `http_contract_tests.rs` and add a golden for each place.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-23V6X (`CONTRACT/hosts-provisioning.md`): a refused optional step is reported and skipped.
- R-KTTYS (`CONTRACT/hosts-provisioning.md`): the setup question states exactly what setup will do.
- R-A3EK3 (`CONTRACT/hosts-provisioning.md`): nothing Farhelm does needs root; it only names the administrator's
  command.
- R-WXT75 (`CONTRACT/hosts-provisioning.md`): Update asks no question; its finished run carries the warning.
- R-EZXJ6 (`CONTRACT/hosts-provisioning.md`): uninstall leaves lingering alone.
- R-JWNW2 (`CONTRACT/hosts-supported-setup.md`): no incidental host changes; lingering on a container host changes only
  on the user's press.
- R-CNTV1 (`CONTRACT/environments-containers.md`): probes run in the background and only observe.
- R-CWJ7Q and R-DNXMR (`CONTRACT/environments-containers.md`): where a host's container state is shown; an unusable host
  still shows its reason.
- R-KKFCJ (`CONTRACT/environments-containers.md`): container hosting needs no per-host opt-in; the warning blocks
  nothing.
- R-31EF2 and R-EC0HD (`CONTRACT/environments-containers.md`): work on a place needs its verified machine and account.
- R-3B3G0 and R-7SH56 (`CONTRACT/environments-containers.md`): what happens to a container that did stop.
- R-P76PV (`crates/farhelm-helm/src/environment/INTERNALS.md`): container processes run in their own user scope.
- R-07RYQ (`CONTRACT/security.md`) and R-BN9KY: host text is escaped; the account name is checked before it enters a
  command.
- R-5519D (`CONTRACT/durability-and-upgrades.md`), R-CK9VV (`CONTRACT/hosts-supported-setup.md`), R-GQR9N, R-Y06B7,
  R-NGYDM: they stay as general statements (R-765KA); the exception lives in R-X1JQC.
- R-KJ5VF, R-0GZCQ (`CONTRACT/global.md`): both buttons share one state per host, and a refusal shows a concrete reason.
- R-JC44E, R-ZAP99, R-97TAW (`crates/farhelm-helm/CONTRACT.md`), R-S6GA7 (`INTERNALS.md`): the route answers within the
  bound, and once accepted the work finishes even if the app goes away.
- R-17MA0, R-YYTPX (`crates/farhelm-proto/src/gui_api/CONTRACT.md`), R-N7GHQ, R-AHFM9
  (`CONTRACT/host-operation-waits.md`): the button uses the unordered lane; other hosts never wait on it.
- R-V608W, R-XTSRJ (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): turning lingering on neither creates a session nor
  changes the host registry, so it never blocks a launch.
- R-KR9GC: when the warning and its button go away, focus moves to the closest control in the dialog.
- R-5AQEC, R-PPSYS, R-M94MJ: the command always runs with the place's identity proof.
- R-EKE6Y, R-B0FVE, R-HV1DK: checks are background reads on local and ordinary SSH hosts, carried by the pushed entry.
- R-0WK6P, R-GR876, R-4ABD7, R-7FTA7, R-TR2ZQ: setup's optional step, one source for its words, Copy plan's exact text
  and the snapshot preparer's stricter need for lingering.
- R-4MRGE, R-R6TZG, R-4J7VJ: remote text gets no trust in a copyable command; the warning reaches assistive technology
  and the button has hover text.

### Must change

**R-X1JQC**, `CONTRACT/durability-and-upgrades.md`, PR 1. Confirmed by the maintainer: ledger entry
`refused-linger-setup-hides-session-loss.md`, which names this rule.

- Current summary: "Clients and the helm can close, crash or restart freely and sessions keep running, local and remote
  (sandbox idle-timeout exception in detail)."
- New summary: "Clients and the helm can close, crash or restart freely and sessions keep running, local and remote
  (exceptions in detail: sandbox idle timeout, and Linux accounts without lingering)."
- Added to the detail: "On a Linux host whose account does not linger, the system may end the account's processes,
  sessions and containers included, when its last login ends, and Farhelm's own SSH connection can be that login. Host
  setup turns lingering on where it is allowed and says so where it is not (R-QS055); the container check warns about it
  (R-8A4M7)."
- PR 1 leaves out the last clause about the container check; PR 2 adds it.

**R-RGH57**, `CONTRACT/durability-and-upgrades.md`, PR 1. Follows from the settled decision; wording only.

- Current summary ends: "every other component is disposable (sandbox idle exception in R-X1JQC)."
- New summary ends: "every other component is disposable (exceptions in R-X1JQC)."
- Current detail: "Every other component is disposable, with the sandbox idle-timeout exception of R-X1JQC."
- New detail: "Every other component is disposable, with the exceptions of R-X1JQC."

**R-QS055**, `CONTRACT/hosts-provisioning.md`, PR 1. Confirmed by the maintainer: the same ledger entry ("Say it, with
the administrator's command").

- Current summary: "The setup question names the files and the systemd unit or launchd job it will write, and states
  persistence and reboot behavior for the host's OS (details per OS)."
- New summary: "The setup question names the files and the systemd unit or launchd job it will write, and states
  persistence and reboot behavior for the host's OS, and on Linux that sessions may end at logout when lingering is
  refused (details per OS)."
- Current detail: "On Linux it says the supervisor runs persistently and starts at boot, or at login when lingering is
  refused."
- New detail: "On Linux it says the supervisor runs persistently and starts at boot, or, when lingering is refused, that
  it starts at login and that sessions may end when the account's last login ends. A run in which lingering could not be
  turned on repeats that and gives the command an administrator can run (`sudo loginctl enable-linger` with the
  account's name, or with a placeholder when that name is not a plain one)."

**R-8A4M7**, `CONTRACT/environments-containers.md`, PR 2. Confirmed by the maintainer: ledger entry
`container-host-without-lingering-loses-sessions.md` ("Warn, and offer a button").

- Current summary: "A usable container host has rootless Podman 4.9.3 or later, cgroup v2, the systemd cgroup manager
  and a working `systemd-run --user`; new work also needs `sha256sum` and `tr`."
- New summary: "A usable container host has rootless Podman 4.9.3 or later, cgroup v2, the systemd cgroup manager and a
  working `systemd-run --user`; new work also needs `sha256sum` and `tr`. Lingering is not required, but Farhelm warns
  when it is off and turns it on only when the user chooses."
- Added to the detail: "When the check finds a usable host whose account does not linger, the launcher and **Settings →
  Containers** say that sessions there may end when the account's last login ends (R-X1JQC), and offer a button that
  turns lingering on for the account. The check only reads the setting. The button changes it, after verifying the
  machine and account; if the host refuses, the warning stays with the command an administrator can run (its account as
  in R-QS055). A setting that cannot be read shows no warning. Lingering never decides whether a host is usable."
- `enforced_by` gains the new probe and app tests.

The next five follow from the settled decision (the button and the warning), all in PR 2.

**R-A7P8K**, `crates/farhelm-helm/src/environment/CONTRACT.md`.

- Current summary: "Settings → Containers' leftover listing and Delete, and removing a host whose removal deletes its
  machine, answer within the host reply bound; late outcomes show in the next list read or the hosts list (in detail)."
- New summary: "Settings → Containers' leftover listing and Delete, turning lingering on, and removing a host whose
  removal deletes its machine, answer within the host reply bound; late outcomes show in the next list read, the
  container check or the hosts list (in detail)."
- New bullet: "Turning lingering on for a container host replies the same way. A late success shows when the check it
  starts clears the warning. A late refusal is only in the helm's log, and the warning stays."
- `enforced_by` gains the reply-bound test.

**R-PD32Z**, `crates/farhelm-helm/src/environment/CONTRACT.md`.

- Current detail: "the time it was checked, whether a check is running, whether the host is usable, and the reason."
- New detail: "the time it was checked, whether a check is running, whether the host is usable, the reason, and, when a
  usable host's account does not linger, the command an administrator can run to turn that on (R-8A4M7)."

**R-7TNT4**, `crates/farhelm-helm/src/environment/INTERNALS.md`.

- Current summary: "The check caches a timestamped record of Linux, architecture, the absolute Podman path,
  `podman info` and a working transient user scope."
- New summary: "The check caches a timestamped record of Linux, architecture, the absolute Podman path, `podman info`, a
  working transient user scope, and whether the account lingers (on, off or unknown). An unknown answer never fails the
  check."
- `enforced_by` gains the new probe test.

**R-NR1D5**, `CONTRACT/settings-and-preferences.md`.

- Current detail: "Recipe builds and deletes, leftover cleanup and Create SSH key carry on by themselves and do not hold
  it."
- New detail: "Recipe builds and deletes, leftover cleanup, Create SSH key and turning on lingering for a container host
  (R-8A4M7) carry on by themselves and do not hold it."

**R-RY5HT**, `crates/gui/farhelm-gui/src/store/CONTRACT.md`. The summary stays.

- Current detail: "a host's trash, credentials," and "Keeping independent work (tunnels, tabs, trash) on separate key
  kinds".
- New detail: "a host's trash, turning on lingering for a container host (R-8A4M7), credentials," and "Keeping
  independent work (tunnels, tabs, trash, lingering) on separate key kinds".

### Concern answers

- R-3BX7G (supervisor wire): no. No supervisor message changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. The check's result lives in memory, as today. The lingering setting is the host's own.
- R-QMPWJ (running sessions): no. Turning lingering on does not touch running processes.
- R-C5698 (installer and updater layout): no. The setup step exists already; only its words change.
- What another component or version sees: yes, one optional field and one route between the app and its own helm, always
  the same build. Contract: the GUI API's CONTRACT in `crates/farhelm-proto`. The HTTP contract fixture changes with it.
- What survives a restart: no change in Farhelm. With lingering on, more survives a logout.
- Installer, updater, Mac bundle or release site: no.
- CLI surface or what an agent sees: no. The button has no CLI or agent form.
- Outbound connection, credential flow, trust decision or destructive action: yes, narrowly. A new command changes an
  account setting on a host, over an existing connection and only on a press. Contracts: R-JWNW2, R-31EF2, R-8A4M7.
- Per-harness or per-provider branch: no. The code is in the Podman provider's own probe; launcher words belong in the
  exhaustive environment UI module, as `AGENTS.md`, "Code rules", asks.

### Routing

- `scripts/spec-for crates/farhelm-helm/src/provisioning/plan.rs crates/farhelm-helm/src/provisioning/backend.rs crates/farhelm-helm/src/provisioning/service.rs crates/farhelm-helm/src/environment/podman_probe.rs crates/farhelm-helm/src/hosts.rs crates/farhelm-helm/src/lib.rs crates/farhelm-proto/src/ui_channel.rs crates/gui/farhelm-gui/src/launcher/view/placement.rs crates/gui/farhelm-gui/src/settings/containers.rs crates/gui/farhelm-gui/src/environment_ui.rs crates/gui/farhelm-gui/src/operations.rs`
  (one command; two shards)
- `scripts/spec-for --part durability-and-upgrades`
- `scripts/spec-for --part hosts-provisioning`
- `scripts/spec-for --part environments-containers`
- `scripts/spec-for --part settings-and-preferences`
- `scripts/spec-for --part host-operation-waits`

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim c17acf).
>
> ### In short
>
> The work is finished and open as two draft pull requests, and every other review is done. One required step is left:
> the review of the new wording in the app. It has to run on Gemini 4 Neon through Antigravity, and Antigravity is
> signed out on the machine this plan runs on. The repository's rules allow no other model for it, so the plan can't be
> delivered until someone signs in or you waive the review.
>
> ### What the plan is about
>
> Sessions are supposed to keep running when you close the app. On a Linux host that doesn't let an account keep
> programs running after its last login ends (a setting called lingering), they may stop instead. You decided on
> 2026-12-24 that host setup should say so and give the administrator's command, and that New session and Settings →
> Containers should warn about a container host and offer a button that turns the setting on. Both are built.
>
> ### The question
>
> How should the wording get its review? The options:
>
> 1. **Sign in to Antigravity on that machine, and send the plan back** (recommended). Start `agy` there without
>    arguments and follow the sign-in. Any executor can pick the plan up again, so Antigravity has to be signed in on
>    whichever machine does; if you run executors on several, check each. That executor runs the review, applies what it
>    finds and delivers. It is one sign-in, and the wording gets the check you require for everything users read. Later
>    plans that change text need it too.
> 2. **Judge the wording yourself, from the list below, and waive the review for this plan.** That is quicker if the
>    sentences read well to you. The risk is small: a clumsy sentence that a later change can fix. Name any changes you
>    want in your answer.
>
> ### The new wording
>
> `dev` stands for the account's name on the host. If that name has unusual characters, the command shows `<account>`
> instead, for the reader to fill in. The status number varies too.
>
> In the setup question for a Linux host:
>
> - "The supervisor starts at boot if linger succeeds; if lingering is refused, it starts at login, not at boot, and
>   sessions may end when this account's last login ends"
>
> This question doesn't give the administrator's command, because nothing has been refused yet; the command appears if
> the host refuses. The plan left it to the wording review to say whether that is clear enough. If you waive the review,
> that stands unless you ask for the command here too.
>
> In a finished setup or Update that could not turn the setting on (the first sentence can also be "Lingering could not
> be enabled (loginctl exited with status 1)."):
>
> - "Lingering was refused. The supervisor starts at login, not at boot, and sessions may end when this account's last
>   login ends, for example when Farhelm disconnects. To prevent that, an administrator can run: sudo loginctl
>   enable-linger dev"
>
> On a container host, in New session and in Settings → Containers:
>
> - The warning: "Sessions here may end when this account's last login ends, for example when Farhelm disconnects."
> - The button: "Keep sessions running"
> - The button's hover text: "Turn on lingering for this account, so the host keeps its processes running after logout"
> - Beside the button: "Applies to everything this account runs on the host."
> - Under it: "If the host refuses, an administrator can run: sudo loginctl enable-linger dev"
>
> When a press of the button fails, one of these new messages (existing connection and container-check errors can appear
> too):
>
> - "Lingering was refused."
> - "Lingering could not be enabled (loginctl exited with status 1)."
> - "Lingering could not be enabled."
> - "The host did not answer within 20 seconds. Lingering may still be turned on. If it is, this warning goes away."
>
> ### Where the work stands
>
> - #6138: host setup says when sessions may end at logout. Code review and spec review done.
> - #6155: container hosts warn, with the button. Code review and spec review done, and the spec review of both together
>   found nothing left to fix.
>
> What remains after the wording review is to apply its changes, update the affected tests and screenshots, and deliver
> the report. A draft of that report is in the plan's record (`plan/warn-sessions-end-at-logout`).

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The wording review is done, so nobody has to sign in for this plan, and nothing is waived.** The landing monitor's
machine is signed in to Antigravity. The monitor ran the review there as `.agents/user-facing-text-review.md` requires:
on `gemini-4-neon` at `high` effort, over the whole stack as pushed (`21275dc6b..60c8638cd`, #6138 and #6155). Its
findings follow in full. Treat them like the findings of a review you ran yourself: take what is right, keep the
meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Every message must keep saying "may", because nobody has seen sessions end this way.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.

### Findings

1. The notice when the host doesn't answer after a press of **Keep sessions running**
   (`crates/farhelm-helm/src/hosts.rs`).
   - Before: "The host did not answer within {} seconds. Lingering may still be turned on. If it is, this warning goes
     away."
   - After: "The host did not answer within {} seconds. It may still turn lingering on. If it does, this warning will
     disappear."
   - Why: "may still be turned on" can be read as "might already be on".
2. The host setup question, and the plan that **Copy plan** copies (`crates/farhelm-helm/src/provisioning/plan.rs`).
   - Before: "The supervisor starts at boot if linger succeeds; if lingering is refused, it starts at login, not at
     boot, and sessions may end when this account's last login ends"
   - After: "The supervisor starts at boot if lingering succeeds. If lingering is refused, the supervisor starts at
     login instead, and sessions may end when this account's last login closes."
   - Why: it is a long chained sentence, it mixes "linger" and "lingering", "it" is unclear, and "end" repeats.
3. The finished setup or Update that could not turn lingering on (`crates/farhelm-helm/src/provisioning/backend.rs`).
   - Before: "{reason}. The supervisor starts at login, not at boot, and sessions may end when this account's last login
     ends, for example when Farhelm disconnects. To prevent that, an administrator can run: {}"
   - After: "{reason}. The supervisor starts at login, not at boot. Sessions may end when this account's last login
     closes (for example, when Farhelm disconnects). To prevent that, an administrator can run: {}"
   - Why: one sentence with four commas reads better as two.
4. The warning on a container host, in New session and in Settings → Containers
   (`crates/gui/farhelm-gui/src/environment_ui.rs`).
   - Before: "Sessions here may end when this account's last login ends, for example when Farhelm disconnects."
   - After: "Sessions on this host may end when this account's last login closes (for example, when Farhelm
     disconnects)."
   - Why: "here" is vague in New session, and "on this host" fits both places.
5. The hover text of **Keep sessions running** (same file).
   - Before: "Turn on lingering for this account, so the host keeps its processes running after logout"
   - After: "Turn on lingering for this account so the host keeps its processes running after logout"
   - Why: with the comma it reads as a result, not a purpose.

The review also settled the point the plan left to it: the setup question is clear enough without the administrator's
command. Nothing has been refused yet at that moment, and a `sudo` command there could look like one that Farhelm is
about to run. Showing it only once the host refuses is right.

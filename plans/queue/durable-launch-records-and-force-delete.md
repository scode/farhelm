# Durable launch records per host boot, and a warned force-delete for stuck sessions

NOTE: This is the goal file for the plan `durable-launch-records-and-force-delete`, addressed to the session that
executes it. It is instructions for an unattended run, not a spec. The module spec tree stays authoritative, and this
plan changes a rule only through the edits listed in `## Spec compliance`.

The plan depends on no other plan. Its base is `main@origin`, or its own open PRs when it resumes. Two rules govern
everything below: `plans/AGENTS.md` and the `plans/.agents/` files on the executor's reading list, and any
`## Decisions` entry in this file, which wins over whatever it contradicts here.

## Start here

### 1. Check the checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). A checkout
counts as the project when any of its remotes points at `scode/farhelm`, compared by host, owner and name, whatever the
URL form.

Confirm that first. If the nearest checkout is not the project, stop. Do not try an enclosing checkout and do not write
anything, the working log included. Report that the goal has to be started from a checkout of the project.

Below, "the checkout" means the checkout the executing session runs in, and every repository path is relative to its
root.

### 2. Resume or start

The working log is this plan's record, `plan/durable-launch-records-and-force-delete` (`plans/.agents/outside-files.md`,
"Files outside the repository"). After claiming the plan, run this from the checkout root:

`cargo xtask records path plan/durable-launch-records-and-force-delete`

The log is `log.md` in the directory it prints. Invoke the `agent-resumeable` skill with that file's absolute path.

- If `log.md` exists, an earlier session started this work. Read all of it and the record's `notes/`, check it against
  the open `plan/durable-launch-records-and-force-delete/*` PRs and the VCS state, and carry on from there. GitHub is
  authoritative for what was pushed. Do the resume check in `plans/.agents/executing.md`, "Executing one plan", step 7.
- If it doesn't exist, this is a fresh start. Create it.

Never keep a log beside the checkout. Push the record when `plans/.agents/outside-files.md`, "When records are pushed",
says to.

### 3. Execution mode: no-workhorse

The maintainer chose no-workhorse mode for this plan.

- Never send a unit of your own decomposition to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this is
  the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner without
  costing quality. That is your judgment. Concurrent agents that might conflict can work in separate worktrees or jj
  workspaces, placed per `AGENTS.md`, "Agent scratch space", and you merge the results. You own the stack and every PR.
- A sub-agent whose model isn't available natively is launched through `scode-harness-shellout`.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from any rule here
against delegating:

- the resume check;
- the cold read of a Blocked question;
- the cold read of the report;
- the spec-compliance review (one per shard when the routing splits), at your own model;
- the final user-facing text review, which keeps the fixed reviewer that `.agents/user-facing-text-review.md` names.

The per-PR review gate keeps the model and effort demanded under "Review gate". Scope reassessment runs at your own
model and effort.

### 4. Resource watchdog

Start the watchdog right after the resume protocol and before the first delegation, and keep it running until the plan
closes. It is mandatory: a full disk or an out-of-memory kill ends an unattended run with no other signal. Don't write
one of your own. Use the `scode-build-goal` skill's bundled Deno script, `scripts/watchdog` next to that skill's
`SKILL.md`. Find it through the harness's installed skill directory at run time and resolve symlinks. Its module docs
describe each subcommand's output.

**What it watches**

- Status file: `farhelm-plan-durable-launch-records-and-force-delete-watchdog.json` in the parent directory of the
  executing checkout, derived as `scode-build-goal`'s "Placing the files" derives it. It never goes in the record's
  directory.
- Watched paths, each passed to `sample` as `--path`: the checkout root, the home directory, the system temp directory,
  the directory holding the status file, your own scratch directory, and any worktree or build directory you later
  create on another filesystem (restart the sampler with it added).
- Interval: 60 seconds. Alert levels: the script's defaults.

Pass absolute paths to the script, resolved at run time.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification. The observer reports `STALE` once the status file is two sample intervals
old. Keep the two in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first,
then run `check`. An expiry notice is routine. A monitor exit is a monitoring failure.

**Codex.** Use the `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill and follow that entry) for two
separate runs: first the observer, `watchdog observe --status <file> --exit-on-event`, then the sampler with the
arguments above. Then run `check` and keep working.

- The observer goes first because it relays only events recorded after it started. It exits with status 10 and prints
  the event, or reports a heartbeat that went stale. On that callback, acknowledge it, arm a fresh observer, run `check`
  and act.
- After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and
  arm a new sampler.
- The sampler never exits on purpose, so its run wakes you only if it died.
- Stop your own runs only through their handles. The wake-up arrives when the current turn ends, and only in an
  interactive session with a connected client. A `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or verification fails, say so in the log, run the sampler as a
plain background process, and rely on `check` before launches and at boundaries. Don't poll the status file on a timer,
don't lengthen the interval, and don't count a process-exit notification as delivering alerts from a sampler that is
still running. Without `deno` there is no watchdog, which counts as a dead monitor: launches pause until it is
installed.

**Verification.** In each session, before the real monitors, prove the mechanism on new throwaway status files in your
scratch directory with `--interval 5`, run the same way as the real ones:

- a sampler with `--synthetic-alert` delivers an `ALERT`;
- a sampler killed through the `pid` in its status file is reported as an exit;
- a sampler with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed.

Stop the throwaway runs afterwards.

**Acting on it**

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is an instruction to act. Stop launching
  delegates, remove finished worktrees and build caches this run owns, wait for or kill your own delegate most likely
  responsible, and resume launches only once `check` passes. If nothing you own can free enough, log it as a blocker and
  keep launches paused. Never touch another agent's files or processes. `plans/.agents/executing.md`, "Executing one
  plan", says when a shortage that can't be cleared means giving the claim back.
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses launches until monitoring is restored and `check` passes. Stop a hung sampler before starting its replacement,
  so two never write one status file. A sampler that dies again before writing a sample, or a source that stays
  unreadable after a restart, is logged as a blocker and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need nothing beyond a `check`.
- Run `watchdog check --status <file>` before every new workload launch and at natural boundaries (a delegate returning,
  a PR finished, a handoff).

**Lifecycle.** Log the monitor handles, the status file and watched paths, and the delivery mechanism, and carry the
watchdog's state in every handoff note. If the status file's heartbeat is fresh when a session starts, an earlier
session's monitors still run: stop them through the logged handles where that works, otherwise kill the `pid` the status
file names, before starting your own. Ignore callbacks from runs this session did not arm. A resumed session runs
`check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop your monitors
when the plan closes.

## Goal

Today, a power loss moments after a session or tab starts can leave an empty launch record, and that session can then
never be deleted from the app. A chat session whose agent process hangs can end up in the same place. Fix both: stop the
damage from happening, clear what a reboot makes harmless, say plainly what is wrong when Farhelm still refuses, and
give the user a warned way to delete the session anyway.

### What the user gets

1. A power loss right after a session or tab starts no longer leaves an empty or half-written launch record.
2. After a host reboot, Farhelm clears the launch records of earlier boots by itself, damaged ones included, because
   nothing they name can still be running. This covers records written by the new version (see "Limits").
3. When one session's Delete is refused because a saved launch record can't be read, the app shows a warning that starts
   on Cancel. Confirming deletes the session, ends everything Farhelm can identify, and says beforehand that an
   untracked shell may keep running.
4. When one session's Delete is refused because Farhelm can't verify what is still running (a host that stopped
   answering, or a failed chat agent run it can't identify), the same mechanism offers to stop whatever is running and
   delete the session.
5. Refusals that retrying can't fix say what is wrong and what helps, instead of "try again".

**Limits**

- A launch record written before this change has no boot in its name, so startup never clears it. A damaged one is
  recovered with the force-delete warning. Design 2 says why.
- An older Farhelm put back on the same boot doesn't see the new record names. Its startup can end terminal tabs that
  the new version opened, and its Delete can miss a host. Downgrades aren't supported (R-14F9Q), and the maintainer
  accepted this (accepted default 9).
- A refusal that arrives after the 20-second reply bound goes to the notices bell without an offer. The next Delete can
  ask.

**Unchanged:** bulk Delete, Replace and `farhelm agent delete` never offer or use either override. Environment sessions
keep whole-environment Delete as their way out. Foreign hosts, unsafe socket directories, unreadable agent-host tags,
unknown processes and a broken scope manager still refuse with no override.

### Acceptance criteria

1. All four launch writes (session launch spec, terminal agent host record, direct-agent host record, terminal-tab host
   record) fsync the file, publish it without replacing anything, and fsync the directory before the shell or first
   stage that depends on them starts. A write that reports an error starts nothing.
2. A supervisor start that owns the state directory, may write and could read the boot ID clears every launch record
   tagged with another boot, damaged or healthy, before anything reads one. It clears no untagged record, and no session
   that is still running loses its record or its host.
3. A single session's Delete refused over an unreadable record is answered in the app with the force-delete warning.
   Confirming it removes the session and its damaged files, and ends everything Farhelm can identify.
4. A single session's Delete refused only over something Farhelm can't verify, but an unconditional Delete can end, is
   answered with the "can't verify" warning. Confirming it deletes the session. This includes the exited chat session
   whose agent host hangs, and both terminal-session routes in
   `review_feedback_queue/hung-exited-chat-session-undeletable.md`.
5. Everything listed in Design 3 as beyond any override still refuses, before and after confirmation, with a plain
   conflict and no offer.
6. Bulk Delete, Replace, `farhelm agent delete` and environment-session Deletes never offer or send either override.
7. No refusal over a damaged record, or over a state that retrying can't fix, tells the user only to try again. Every
   recovery it names works for whoever reads it.
8. Every edit under `### Must change` is made in the PR it is listed for, and the covered `TODO.md` entry and both queue
   items are gone.

## Requirement sources

The four sources stay separate here so that you and any reviewer can challenge the planner's reading without mistaking
it for the maintainer's words.

### 1. The maintainer's request, verbatim

This is the one `TODO.md` entry the plan covers:

> **Write launch and tab records durably, clear pre-reboot damage automatically, and add a warned force-delete override
> for stuck sessions.** Ship prevention first: write terminal, direct-agent, session, and terminal-tab launch records
> durably (with file and directory fsync) before starting their shells so power loss cannot leave a damaged file behind,
> scope launch records to the host boot so startup clears pre-reboot damage automatically after a reboot when nothing
> from before the reboot can still be running, and explain clearly what is wrong and how to recover for any remaining
> same-boot refusal instead of telling the user to try again
> (`review_feedback_queue/power-loss-makes-session-undeletable.md`). Also add an explicit in-app force-delete override
> for sessions stuck with a damaged record after a clear warning that an untracked shell may keep running — cleaning up
> everything Farhelm can safely identify via scopes and session/tab markers without guessing unidentified processes, and
> sharing the warn-and-confirm override mechanism with other wedged sessions that currently refuse deletion (such as
> `review_feedback_queue/hung-exited-chat-session-undeletable.md`). From plans `restored-backup-keeps-newer-work` and
> `tab-closes-ask-and-report`.

It asks explicitly for durable terminal, direct-agent, session and terminal-tab launch records; records scoped to the
host boot, with pre-reboot damage cleared at startup; same-boot refusals that say how to recover; an in-app force-delete
with an untracked-shell warning that never guesses at unidentified processes; and one warn-and-confirm mechanism shared
with other wedged sessions.

### 2. The maintainer's decisions

- **Mode:** no-workhorse.
- **Review gate:** `opus` at `high` effort, one fresh-context agent per PR.
- **Release note:** none needed. That means no highlight in the release notes. It does not waive changelog fragments.
- **Spec changes:** the maintainer authorized every spec update that follows from this plan. That covers each edit under
  `### Must change`, the ones marked **[maintainer-confirmed]** included. A rule change that isn't listed there and
  meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", still blocks.
- **Defaults:** the planner proposed the ten choices below and the maintainer accepted all of them as proposed. They are
  settled. Don't reverse one silently.

1. **Environment sessions get no force-delete and no override.** Whole-environment Delete already removes them. A
   session on a standalone sandbox host, or a retired containerized one, is ordinary and gets both.
2. **A failed chat agent run that can't be identified gets the "can't verify" warning.** The TODO asks to share the
   mechanism with other wedged sessions, and this one is a listed dead end. Stop, Replace and bulk Delete stay blocked.
3. **The boot goes in the record's file name**, in the one existing directory.
4. **Launch records from before this change are not cleared after a reboot.** A damaged one needs the force-delete
   warning.
5. **"Reboot the host" is advised only for records a reboot will clear.**
6. **Two warnings, not one.** A hung host has a known process, so warning about an untracked shell there would be false.
7. **The Settings help for Skip session confirmations names the new warnings.**
8. **Bulk Delete, Replace and the agent CLI are left out.**
9. **Putting an older Farhelm back on the same boot can end terminal tabs the new version opened, and is accepted.** The
   older build doesn't see the new record names, so its startup treats those tabs' hosts as orphans and ends their
   shells, and its Delete can miss a host. Downgrades aren't supported (R-14F9Q). The alternative is a database schema
   step that makes older builds refuse to start (R-BPV4V). It costs a migration, and going back would then not work at
   all. R-W79B6 requires disclosing this possible loss, so repeat it in the report.
10. **After Cancel, the refusal stays on the session**, since it names the damaged record.

### 3. Binding repository constraints

- The rules under `### Must honor` in `## Spec compliance`. The ones that shape this design most:
  - startup sweeps need approval (R-7NVTN) and may not end live sessions (R-ZS4XF, R-QMPWJ);
  - destructive requests carry what the user was shown as a precondition (R-9BG71);
  - settling a record can end a first stage (R-MARCS), so a refusal over consent must come first (R-SBZ3E);
  - a supervisor affects only its own host (R-KT45S), and the helm never acts on supervisor prose (R-BN9KY);
  - an error names an action that works for whoever reads it (R-0GZCQ).
- `AGENTS.md`, for code rules (no per-harness or per-provider branches in shared code), tests and validation, commit
  titles, changelog fragments, scratch space, the live-install fence and sharing the machine.
- `plans/AGENTS.md`, "Editing rules": code PRs never touch `plans/`, user-facing docs pages or `scripts/docs-shots/`.
- `review_feedback_queue/AGENTS.md`, "Lifecycle": the PR that fixes a queued item removes it.

### 4. Implementation choices the planner made

These aren't requirements in themselves, and "Scope reassessment" can revisit them as long as the sources above still
hold.

- One new private-file tier inside the existing staged-write path, rather than a second durable-write helper.
- One path builder and one lookup for record names in the supervisor's `launch.rs`, replacing direct path construction.
- Clearing in one place, `load_and_reconcile`, rather than in the existing launch-directory sweep.
- Two typed error kinds, and one helm-only header per kind, because the marker lookup goes by header name.
- `force_damaged_records` as its own field rather than a new `DeleteGuard` value, because Replace and agent approvals
  share that type.
- Reusing environment Delete's ask-again path in the app instead of building another.
- The order in which Design 3 classifies refusals.

## Implementation outline

**What exists.** Nothing in the covered entry had landed when this was planned. All four launch writes use the
non-syncing `write_private_file`: `core/host_launch.rs:732`, `core/direct_agents.rs:1904`, `core/host_tabs.rs:709` and
`service/core.rs:16787`. An unconditional Delete can already end a hung host, but no client sends one for a row that
shows an ended agent.

**What the work reuses.** The staged-write path and its fault seam in `crates/farhelm-common/src/files.rs`, the
launch-file name parser and the seven existing listings of `launch/`, the boot-ID block in `load_and_reconcile`, the
scope enumeration and marker sweep, `DeleteGuard::Unconditional`, the `HelmMarker` headers, and environment Delete's
`AskAgain` prompt path with the existing `Question` prompt.

**What is new.** One write tier, a boot tag in `.host` file names, one startup clearing step, one request field, two
error kinds, two headers, and two warnings. There is no new directory, no schema migration and no new background task.

**What drives the cost.** Most of the risk is in two decisions: which refused Deletes may be overridden, and never
clearing the record of a session that still runs. That is where tests matter most. The planner's rough guess, which
nobody measured and which is not a target, was 800 to 1,100 changed lines outside tests, 1,100 to 1,600 lines of tests
and about 300 lines of spec text.

Line numbers in this file were read when the plan was written and will drift. Within the supervisor, `core/` means
`crates/farhelm-supervisor/src/service/core/` and `service/` means `crates/farhelm-supervisor/src/service/`.

**Environment session** has the spec tree's meaning: a session whose sandbox or container was created for it (R-DA25B,
R-KZ5JW). A session on a standalone sandbox host that the user added, and a retired containerized session, are not
environment sessions. Their Delete is the ordinary one, so they get everything this plan adds.

## Design

### Design 1: Durable writes

`crates/farhelm-common/src/files.rs` gains `Tier::DurablePublication` (file fsync, no-clobber `link`, directory fsync)
with `write_durable_private_file_sync` and async `write_durable_private_file`, re-exported beside `write_private_file`
in `crates/farhelm-supervisor/src/lib.rs`. It extends `write_staged` and `FaultSeam`. `write_private_file` and its other
callers stay as they are, including the test that it never syncs.

All four launch writes switch to it, the `.json` launch spec included because the TODO names session records. No
directory helper is added: `launch/` is already created 0700 and its parent fsynced at startup
(`service/core.rs:6855-6870`).

A failure in the final directory fsync leaves the published file in place although the write reports an error. Each
caller must therefore treat an error as "may have been published" and run its existing cleanup, and must not start or
feed the first stage. Check all four callers for this.

The module docs of `files.rs` are the contract for its tiers, and the change makes them wrong. Rewrite them: four tiers,
with durable publication covering a session launch's `.json` spec and every `.host` record, and why a power loss makes
the fsyncs necessary. `write_private_file` keeps the atomic-publication tier for the spare builder's spec. Correct the
docs on `Tier::fsyncs_file` and `Tier::fsyncs_dir`.

### Design 2: Boot-tagged record names

New `.host` records stay in the single `<state>/launch/` directory:

- agent and direct-agent hosts: `<id>.<generation>.boot-<tag>.host`
- terminal tabs: `<id>.tab-<tab id>.boot-<tag>.host`

`<tag>` is the first 32 lowercase hex digits of the SHA-256 of the host's boot id. The boot has to be in the name
because a damaged file has no readable contents. Hashing it keeps an odd boot id from shaping a path. `.json`, `.status`
and the other launch files keep their names.

`crates/farhelm-supervisor/src/launch.rs`:

- `parse_launch_file_name` accepts the optional `.boot-<32 lowercase hex>` before `.host` only, and returns the same id
  and owner as today. A malformed tag is not recognized as one of ours.
- A small helper returns a record name's boot tag.
- One path builder makes the name for a write: tagged when the boot id was read, untagged when the host reports none or
  it can't be read.
- One lookup finds an existing record for a launch or tab: the current boot's tagged name, then the untagged name. Only
  "not found" moves on to the next name. Any other error is unresolved, never absent.
- When this start could not read the boot id, a tagged record may exist whose name can't be derived. The lookup then
  lists `launch/` for that launch's or tab's records. More than one match is unresolved, never absent.

The seven places that list `launch/` keep listing one directory and need no second scan: `service/session_hosts.rs:738`,
`core/host_handover.rs:997`, `core/host_tabs.rs` (`tab_records`), `core/host_reclaim.rs:684`,
`core/direct_agents.rs:4806`, and `service/launch_artifacts.rs` (`remove_for_session_fail_closed` and `sweep_dir`).

Callers that build a record's path directly move to the builder or the lookup:

- `core/host_launch.rs:732,1082`
- `core/host_tabs.rs:469,1188`
- `core/host_restart.rs:1024,1200`
- `core/host_handover.rs:1150,1156,1353,1488,1493,1603`
- `core/direct_agents.rs:318,588,1904,2496,3055-3062`
- `service/launch_artifacts.rs:467,533,625`

Grep for `artifacts.host()`, `.host()` on `LaunchArtifacts` and `tab_host_record_path` again when executing, since these
line numbers will drift.

A new write must also refuse when an untagged record of the same launch exists. Today's no-clobber link gives that
protection only for an identical name.

**Clearing.** It happens in one place, `load_and_reconcile`, right after the boot-id block (`service/core.rs:7352-7445`)
and before anything reads a launch record. Conditions: `hosts.owns_state_dir`, `may_write`, and a boot id that was read
(`Ok(Some(_))`). It unlinks each regular file in `launch/` whose parsed record name carries a boot tag other than the
current one.

- It does not depend on `rebooted`. A crash just after `record_boot` commits would otherwise make the next start skip
  it, and a restored older database would otherwise make it run against the wrong evidence.
- It never follows a symlink. A failure is logged and retried on the next start.
- `sweep_launch_dir` is untouched.

**Untagged records are never cleared at startup.** Don't clear them when `rebooted` is true either. That can end live
sessions: upgrade on boot B while sessions from the old version run, restore a `supervisor.db` last used on boot A, and
`rebooted` reads true. The records go, the startup reclaim no longer knows those sessions, and it ends their terminals
(R-ZS4XF, R-QMPWJ). Leaving untagged records alone removes that case without probing live hosts. The same goes for
staged `.host.tmp-*` files, which no reader treats as a record and which Delete already removes with their session.

**A pending failed-Restart cleanup needs no code change, only a test.** Once a pre-reboot record is cleared,
`is_agent_launch_record` is false for the missing file, so `retry_pending_scope_cleanups` takes the terminal branch for
either kind of agent, and `settle_failed_restart_host` returns `Gone` for a missing record
(`core/host_restart.rs:1024-1040,1200-1206`). The sweep then runs and the obligation retires. This relies on that branch
order, so pin it.

### Design 3: Which refusals can be overridden

`still_alive_for_delete` (`service/core.rs`, about 15274-15440) currently runs `check_failed_run`, `terminal.probe()`
and the direct agent's liveness check before `session_hosts(...)`. Returning an override kind from those checks would
sometimes offer an override that then refuses, or hide a damaged record behind an unresponsive host and leave the user
going round in circles. So an override kind is returned only after the session's hosts were classified.

**Settling is not free, so two kinds of answer come before it.** Settling a record waits for its first stage and then
ends it (R-MARCS), and a consent refusal may stop nothing of the session's live agent (R-SBZ3E).

- _Certain step 1 answers return at once, as plain `Conflict`_: a host the runtime found foreign or can't read the tag
  of (`undeletable_direct_host`, first as today), a failed run whose identity changed, and an agent that the terminal or
  runtime reads as alive when the request doesn't cover it.
- _A launch that was never confirmed and has no terminal_ (`terminal_less_launch_may_be_live`), when the request needs
  the agent ended, is classified by reading only. Check the socket directories and read and decode its records, but
  settle nothing and contact no host. A refused or uncheckable directory is `Conflict`, an undecodable record is
  `DeleteNeedsForce`, and anything else is `DeleteNeedsUnconditional`. It can't be plain `Conflict`, because a fresh
  Delete can keep failing there. A Restart that fails ambiguously republishes the session as launching with no terminal
  (`republished_terminal`, `service/core.rs:3681-3695`), and it then lists as a provisional unknown
  (`service/status.rs:765`). The helm keeps the previous status for one of those (R-PR742, `merged_status` in
  `crates/farhelm-helm/src/session_cache.rs`). If that was "exited", the row goes on sending a guard that needs the
  agent ended, and every Delete is refused again. The planner read this from the code and did not run it. A blocker that
  only settling would find makes the confirmed Delete refuse, which Design 6 already covers.

Every other uncertain answer waits. Run the socket-directory check, settle the session's hosts, and classify everything
found in this order:

1. **Anything no override can clear** returns plain `ErrorKind::Conflict`: a foreign tag (R-EEMBV), a refused or
   uncheckable socket directory (R-9K9QQ), an unreadable agent-host tag (R-FYA95), a host whose process is unknown
   (R-JTD92), a startup placeholder that no record names and that fails its tag check (R-DMQQK), a broken scope manager
   (R-EJ80N), a launch directory that can't be listed whole, an agent or tab that is verifiably alive when the prompt
   didn't cover it, and a failed run whose identity changed. A request that names no run (`FailedRun::Unknown`) while
   the supervisor does identify one, or no longer shows that Error, also belongs here: a fresh Delete carries the right
   guard.
2. **A `.host` record that can't be read or decoded** returns `ErrorKind::DeleteNeedsForce`, for guarded and
   unconditional Deletes alike.
3. **Otherwise**, when `DeleteGuard::Unconditional` can end everything in the way, return
   `ErrorKind::DeleteNeedsUnconditional`. This covers:
   - an unreadable main terminal;
   - a direct agent whose runtime is still retrying its host;
   - one whose runtime gave up on a host that is still this session's (`Stopped::NewerCheckpoint` and
     `Stopped::Unusable`, where `delete_ends_host()` is true);
   - unreadable recorded hosts and held tabs with a known process;
   - a tab whose socket is gone while its adopted process still runs;
   - a failed run the supervisor itself can't identify, whatever run the request names.

A placeholder left by a damaged record belongs to step 2, not step 1. Conditions that only teardown can discover (a
process that survives SIGKILL, another user's process) still fail then, as today.

**Keep unconditional consent explicit.** `teardown.rs` reads "no checked hosts" (`found.is_none()`) as the consent to
signal the process serving a socket (R-FYA95, R-JTD92). An unconditional Delete that now settles its hosts earlier must
carry that consent separately, or it stops ending such hosts.

### Design 4: Force-delete

`ControlMsg::DeleteSession` gains `force_damaged_records: bool`, default false and omitted when false. It requires
`DeleteGuard::Unconditional`; any other guard is `InvalidRequest`. It stays separate from `DeleteGuard`, which Replace
and agent approvals share.

When set, Delete:

- skips only records that can't be read or decoded, logging each path;
- skips a startup placeholder left by such a record, without signalling anything;
- calls `units.require_sweep()`, so the session-wide marker sweep always runs beside the scope enumeration;
- checks, pins and ends every readable or held host as usual, and fails closed on everything in step 1 above;
- removes the damaged files with the session's other launch files before the row goes.

It never scans a socket directory. `DeleteSessionOrSeal` gets no such flag. It answers with the same typed kinds,
because both Deletes share `prepare_session_delete`, but nothing overrides them there.

### Design 5: From supervisor to prompt

The two error kinds are typed on the wire. The helm turns them into two separate helm-only headers, one per
`HelmMarker`, because `ui_channel::markers` looks each marker up by its own header name:

- `x-farhelm-delete-confirm-unconditional`, `HelmMarker::DeleteConfirmUnconditional`
- `x-farhelm-delete-confirm-force`, `HelmMarker::DeleteConfirmForce`

Both carry the value `confirmation-required`. They are attached only from a typed cause made by the ordinary
`DELETE /api/sessions/{id}` handler, never from a bare `ErrorKind` in `http_error`. The unconditional marker is dropped
when the request was already unconditional (forced included), and the force marker when it was already forced. Only a
refusal answered within the 20-second reply bound can carry one (R-JEEEJ).

In the app, `AskAgain` moves from `environment_delete.rs` to `delete.rs` and is passed to `delete::begin` for asked and
unasked Deletes. `Work::Delete(DeleteGuard)` does not change. The force flag lives in `delete::Frozen` and the command
builder. Unlike the environment path, opening an override warning does not call `operations.forget`: the refusal stays
on the session, because it may be the only place that names the damaged record.

### Design 6: Prompt wording (meaning fixed, final words settled in the wording review)

- **Can't verify:** Farhelm can't verify what is still running in this session. Deleting it stops any running agent or
  shell, closes all its open terminal tabs, and deletes the session. It must not say that a host isn't answering, since
  an unidentifiable failed run can sit behind a host that answers.
- **Damaged record:** a saved launch record of this session can't be read. Deleting it stops any running agent or shell
  and closes all open terminal tabs that Farhelm can identify, and deletes the session. An untracked shell or host
  process may keep running.

Both start on Cancel, are for one session, keep the managed-checkout line, are never skipped by Skip session
confirmations, and don't open if the user has moved on. They are asked from the row or header where Delete was pressed:
anchored there when that control is drawn, centered otherwise (a row scrolled out of view, a header button hidden while
Delete runs). The refusal stays on the session while the warning is open and after Cancel. A confirmed override that is
refused again shows the refusal and asks nothing more.

Keep both texts short. An anchored question has room for roughly a dozen lines, and only the quoted session title gives
way when the text is longer (R-66F7N). That is an estimate, so PR 4 tests it with a managed checkout. If the title is
squeezed out, shorten the wording.

### Design 7: Refusal wording

The supervisor doesn't know whether a request came from the app, Replace or an agent, nor whether it runs in a sandbox
(R-PHRDP). So its text must be true for all of them:

- **Over a damaged record** it names the record's path and says Farhelm can't tell whether what it started still runs.
  It keeps today's "update Farhelm on this machine if a newer one wrote it".
- **The way out** goes on a `DeleteSession` refused with either override kind, and on a Restart or tab Close refused
  over a damaged record: "Deleting this session on its own in the Farhelm app may offer to delete it anyway. If it's in
  a sandbox or container created for it, delete that whole sandbox or container from Hosts instead." It says "may"
  because Restart and tab Close can't see what else is in the way.
- **A reboot** is offered only over a damaged record whose name carries a boot tag, saying that it doesn't help a
  session in a container, whose boot ID is the outer machine's.
- **`DeleteNeedsUnconditional`** says what couldn't be verified, then the way out. It never only says to try again, so
  the "Check the session and try again" that `prepare_session_delete` appends goes too. This covers
  `retrying_host_refusal` when used for Delete, `untold`, `unreadable_agent_host`, the main terminal's failed probe, an
  unconfirmed launch and an unidentifiable failed run. The same helpers keep their wording for Stop and Restart, and for
  an unsafe or uncheckable socket folder. The "delete the session again and confirm ending the agent" text for a runtime
  that gave up stays, since it already works.
- **A plain `Conflict`** names what is in the way and never mentions the offer. "Check the session and try again" stays
  for refusals that a fresh row fixes.
- **`DeleteSessionOrSeal`** gives the cause only. `crates/farhelm-helm/src/sessions/sandbox.rs`, which knows the session
  is in an environment, adds from the typed kind that deleting the whole sandbox or container from Hosts removes it.

Other texts to correct:

- `core/host_restart.rs:617` and `core/direct_agents.rs:3862-3873`: no "try again" when the cause is a damaged record.
- `core/host_tabs.rs`, `UnreadableTabRecord` close refusal: it currently says that deleting the session won't work
  either.
- `core/host_tabs.rs`, `unreadable_tab_way_out`: with a known peer, use the plain "Deleting the session may end it"
  instead of asking the user to restart an ended session first.
- `core/direct_agents.rs`, `stopped_direct_refusal` (about 819): replace the "deletion is blocked" caveat with ". If the
  session shows Error, delete it on its own in the Farhelm app, or, if it's in a sandbox or container created for it,
  delete that whole sandbox or container from Hosts".
- `core/direct_agents.rs`, `unproven_end_stop_refusal` (about 1236): on an Error row, no longer say that deletion is
  blocked. Name Restart where it is offered, and the same two ways to delete. Correct its docstring, which cites R-1P2ZG
  for the old claim.
- `crates/gui/farhelm-gui/src/environment_ui.rs:1978`, `skip_session_confirmations_help()`: name the new warnings among
  what is never skipped.

## PR stack

Bookmarks are `plan/durable-launch-records-and-force-delete/<nn>-<name>`. The stack lands as a whole. PR 2's refusals
and rule texts mention an app override that PR 4 adds, so PR 2 must not land alone. Say so in PR 2's description.

Changelog fragments follow `AGENTS.md`, "Changelog fragments". The settled release-note answer means no highlight; it
does not waive fragments. Each spec edit under `### Must change` goes in the PR shown there.

### PR 1: `01-durable-boot-tagged-launch-records`

- Design 1 and Design 2, the tier docs in `files.rs` included.
- Module docs that repeat the untagged record names: `launch.rs` (artifact paths and `parse_launch_file_name`),
  `core/host_handover.rs`, `core/direct_agents.rs`, `core/host_tabs.rs`, `core/host_reclaim.rs`,
  `service/session_hosts.rs` (also on its directory listing) and `service/launch_artifacts.rs` (`sweep_dir`). Replace
  the literal `.host` names with citations of R-RDTSP (launches) and R-WBJ5C (tabs), keeping each file's local reason
  for reading the record. Where a doc says startup keeps every host record, cite R-CKFZJ instead.
- Manifest: in `crates/farhelm-supervisor/src/launch/CONTRACT.md`, add `crates/farhelm-supervisor/src/installation` to
  `depends` (`launch_artifacts.rs` already uses it) and `R-M2A6W` to `implements_rules` (a mistake in its name parser
  could clear a live session's record). Add `R-M2A6W` to `implements_rules` in `service/sweep/CONTRACT.md` too.
- Tests:
  - `files.rs`: order of write, file fsync, link and directory fsync; no-clobber; a failure injected at each step.
  - Name parsing: tagged and untagged agent and tab names round-trip; malformed tags are rejected; a staged tagged name
    still belongs to its session.
  - A reboot clears damaged and healthy tagged agent, direct-agent and tab records of the earlier boot before the reload
    reads any.
  - A crash after `record_boot` and before clearing: the next start still clears.
  - A same-boot restart or upgrade keeps current tagged and untagged records.
  - Same-boot upgrade plus an older boot's restored `supervisor.db`, with a live terminal host and a live agent host
    known only by untagged records: both records stay and neither host is reclaimed (R-ZS4XF).
  - Unreadable boot id: nothing is cleared, and a live tagged record is still found.
  - A new write refuses when an untagged record of the same launch exists.
  - A pending failed-Restart cleanup, terminal and direct, whose record was cleared by a reboot retires instead of
    failing at every start.
  - `sweep_launch_dir_keeps_every_host_record` also covers tagged names.
  - Many existing tests build untagged names by hand and need a look: in `crates/farhelm/tests/e2e/`, `host_tabs.rs`,
    `host_terminals.rs`, `host_creates.rs`, `host_restarts.rs`, `host_relaunches.rs`, `host_reclaim.rs`,
    `direct_agents.rs`, `create_idempotency.rs`, `session_lifecycle.rs` and `tab_lifecycle_edges.rs`; in the supervisor,
    `core/host_handover.rs`, `service/launch_artifacts.rs`, `service/core.rs` and `core/tests/`.

### PR 2: `02-delete-override-protocol-and-force-delete`

- Design 3, 4 and 7, except the environment wording (PR 3) and the Settings help text (PR 4).
- `crates/farhelm-proto/src/lib.rs`: the field, both `ErrorKind` variants, and a `PROTOCOL_VERSION` bump to one past the
  number on the stack's base (119 to 120 when this was planned). If another plan takes the same number, the landing
  monitor renumbers at its rebase. Rename the version pin test, and extend `stop_and_delete_json_shapes_are_pinned` and
  `stop_and_delete_roundtrip_through_frames`.
- The new variants break exhaustive matches, so these come in this PR to keep it compiling:
  - `crates/farhelm-helm/src/lib.rs`: 409 arms in `helm_status` and `supervisor_reply_status`, each with its own
    reasoning (R-CMWST, R-R73TB). `http_error` attaches nothing for a bare kind.
  - `crates/farhelm-helm/src/client.rs`: pass `force_damaged_records`, false everywhere for now.
  - `crates/farhelm-helm/src/agent_requests.rs`: `agent_delete` translates both kinds to `Conflict`, text unchanged.
  - `crates/farhelm-supervisor/src/store.rs`: add both kinds to `every_reservation_outcome_shape_round_trips`.
- Manifest: `R-A2RY0` in `implements_rules` of `crates/farhelm-proto/CONTRACT.md`.
- Tests:
  - A damaged record alone, agent and tab, gives `DeleteNeedsForce`, also when the main terminal is a placeholder that
    would fail its probe first.
  - A damaged record beside a hung host gives `DeleteNeedsForce`, and one forced Delete then ends the host and removes
    the session.
  - A hung host, a damaged record or a failed run the supervisor can't identify, each beside a step 1 blocker, gives
    plain `Conflict`. Over a damaged record beside a foreign-tagged host, the refusal doesn't mention the offer.
  - Each of these gives `DeleteNeedsUnconditional`, and an unconditional Delete then succeeds: a hung terminal host, a
    retrying direct agent, a runtime that gave up with `NewerCheckpoint` or `Unusable`, an unreadable held tab, a
    gone-socket tab with a live process, an unconfirmed launch with no terminal, and a failed run the supervisor can't
    identify.
  - An ended-agent Delete refused over an unconfirmed launch with no terminal leaves the recorded first stage running.
  - An `unknown` run check over a run the supervisor does identify gives plain `Conflict`.
  - An unconditional Delete still signals a host that its runtime never adopted
    (`an_unconditional_delete_signals_a_stopped_host_its_runtime_never_adopted`).
  - Force with any other guard is `InvalidRequest`.
  - Force still refuses a foreign tag, a refused socket directory and a broken scope manager; it runs the marker sweep
    and removes the damaged files.
  - Refusal texts for tagged and untagged records and for each `DeleteNeedsUnconditional` cause. `DeleteSession`,
    Restart and tab Close name both ways out, and `DeleteSessionOrSeal` names neither.
  - Update the existing tests that pin the old advice or kind:
    - `a_tab_with_a_damaged_record_names_it_and_sends_nobody_to_delete` (`crates/farhelm/tests/e2e/host_tabs.rs:1217`),
      whose name becomes wrong;
    - `a_tab_host_with_an_unreadable_tag_is_ended_by_the_delete_its_close_names`
      (`crates/farhelm/tests/e2e/host_tabs.rs:1287`), assertion and docstring;
    - `a_refused_close_advises_only_a_delete_that_would_end_the_tab` (`core/host_tabs.rs:1924`);
    - `a_refused_host_s_guarded_delete_names_the_delete_that_works` (`core/tests/direct_agents.rs:9396`), expected kind
      only;
    - the "deletion is blocked" assertions in `core/tests/direct_agents.rs` (about 2282, 2357, 3096, 5477 and
      7464-7469), among them `a_restart_refused_over_another_runs_host_says_delete_is_blocked_too`, whose name becomes
      wrong, and `an_ended_agents_stop_needs_proof_that_a_chat_agent_ended`. Judge each case: foreign hosts stay
      blocked.
  - The `enforced_by` lists of R-06A3M, R-M9NRD, R-JTD92 and R-BQ832 follow any rename.
  - Agent Delete reports `Conflict` with the supervisor's text and never forces.
  - A bare override kind maps to 409 with no marker header.

### PR 3: `03-helm-delete-override-route`

- `crates/farhelm-proto/src/http.rs` and `ui_channel.rs`: the two headers and markers, in `HelmMarker::ALL`.
- `crates/farhelm-helm/src/sessions.rs`: `?force_damaged_records=true`, refused with 400 before routing or approval
  denial when combined with any liveness flag, `failed_run` or an environment-Delete flag; the typed cause and marker
  rules of Design 5.
- `crates/farhelm-helm/src/sessions/sandbox.rs`: the environment wording of Design 7, chosen by the typed kind and never
  by the supervisor's text (R-BN9KY).
- Manifest: `R-A2RY0` in `implements_rules` of `crates/farhelm-helm/src/sessions/CONTRACT.md`. Correct that file's stale
  summary-size allowance while adding the rule.
- Tests:
  - Each refused flag combination, `failed_run` included, with pending approvals left alone. Extend
    `a_guarded_environment_delete_is_refused_before_anything_is_asked` to the new flag on both environment routes.
  - Forwarding; each marker emitted once and suppressed at its own level.
  - No marker from Replace, agent Delete, environment Delete or another route. An environment Delete refused with
    `DeleteNeedsForce` gives the environment advice.
  - A session on a standalone sandbox host gets the marker and can be force-deleted; one on a session-owned host can't.
  - A refusal that arrives after the reply bound goes to the notices bell with no marker.
  - `each_helm_marker_header_reaches_the_reply_and_nothing_else_does` pins one header per marker once both are in `ALL`.

### PR 4: `04-gui-delete-override-warnings`

- `crates/gui/farhelm-gui/src/session_list/delete.rs`, `session_list/environment_delete.rs`, `session_pane/header.rs`
  and `environment_ui.rs`: Design 5, Design 6 and the Settings help text.
- Manifest: `R-A2RY0` in `implements_rules` of `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`. Only this module
  shows the warning that the exception depends on.
- Tests in `menu_tests.rs`, `header_tests.rs` and `settings/tests.rs`:
  - Both warnings open from the row, the header and the Delete shortcut, from asked and unasked Deletes, and with Skip
    session confirmations on.
  - They start on Cancel, keep focus on an empty-space click, and return focus as other prompts do on Escape and Cancel.
  - They say what is stopped and closed. The force warning also names the untracked shell or host process. The other
    never claims an unanswering host.
  - They keep the managed-checkout line, and an anchored force warning over a managed checkout still shows the quoted
    title.
  - A row scrolled out of view gets the warning centered.
  - A session on a standalone sandbox host gets the warning. An environment session never does.
  - Nothing opens when the user has moved on, or in bulk Delete or Replace, and the refusal stays visible. Cancel leaves
    the refusal on the row.
  - A second refusal asks nothing more. Each confirmation sends exactly the escalated request.
  - The Settings help names the new warnings.
- `TODO.md`: as the last code PR, remove the one entry this plan covers, "Write launch and tab records durably, clear
  pre-reboot damage automatically, and add a warned force-delete override for stuck sessions", with its `Plan:` line.
  Nothing of it is retained.
- Review queue: this PR completes the fix for both queued items, so it owns their removal. Delete
  `review_feedback_queue/power-loss-makes-session-undeletable.md` and
  `review_feedback_queue/hung-exited-chat-session-undeletable.md` with their `review_feedback_queue/INDEX.md` entries.
  Two other queue files, `terminal-process-errors-look-like-host.md` and
  `replace-creates-before-unremovable-source-check.md`, mention the second one by name. Reword those mentions so they
  don't point at a deleted file, and leave the findings themselves alone. If either item turns out to be only partly
  fixed, narrow its file to what remains instead of deleting it, and say so in the report.
- The user-facing text review is not part of this PR's gate. It runs once over the whole stack, at step 11.
- Optional: a short pointer in `website/docs-notes.d/`, naming the two pages whose lists of what still asks will be
  incomplete (`using/settings.md` and `using/stop-restart-resume.mdx`). No page under `website/src/content/docs/`
  changes.

## How to work

### PR discipline

- Use the `jjstack` skill to build one linear stack of small, reviewable PRs, on the base `plans/.agents/executing.md`,
  "Executing one plan", step 6, sets up. Bookmarks are `plan/durable-launch-records-and-force-delete/<nn>-<short-name>`.
- Every PR stays a draft. Never mark one ready and never merge.
- Don't rebase onto `main@origin` between PRs or before delivery. The landing monitor does that once. If `main` moves in
  a way that matters, note it for the report and keep building on the step-6 base.
- Code added in one PR and deleted in a later one means the stack was shaped wrongly. Restructure the owning PR instead
  of stacking a correction on top. That applies to all of the plan's open PRs, including ones an earlier run built.
- Before every push of a plan bookmark, do what step 9 of that section says, the claim check included.
- Never edit `plans/`. Never edit pages under `website/src/content/docs/` or anything under `scripts/docs-shots/`. This
  plan doesn't change the public custom-agent contract, so its docs-page exception doesn't apply.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Changelog fragments follow `AGENTS.md`,
  "Changelog fragments". Choose and report checks per `AGENTS.md`, "Tests and validation", and the files it names.
  Follow those sections as they stand when you run.

### Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent on `opus` at `high` effort. That is
an explicit demand from the maintainer for that model and effort, not a unit to pick a model for. Launch it natively
when the harness offers that model, otherwise through `scode-harness-shellout`, which owns the launch mechanics. "Fresh
context" means it starts with none of this session's conversation.

Its prompt carries the checkout's root (filled in at run time), the commit range or bookmark to review, this goal file,
a findings file in your scratch directory, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

When the PR changes tests or their fixtures, also give the reviewer the full text of `.agents/test-authoring.md`, as
`AGENTS.md`, "Tests and validation", requires.

Resolve the findings before moving on. On a PR that also needs the spec-compliance review, finish this gate first, so
code fixes don't invalidate a completed spec review.

### Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review at your own model and effort.
Give it the maintainer's request, the decisions, the outline, the current diff and the proposed departure: what changed,
why it is necessary, and which simpler alternative was ruled out. Give it this charter in full, and name a private
findings file:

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

- Signs of such a departure here: a per-boot directory, a schema migration, probing live hosts at startup, a third
  override kind, a second prompt path in the app, a new parser or recovery protocol, or a new mechanism doing an
  existing one's job. These are examples, not a blacklist.
- A close reuse-versus-duplication call that planning didn't foresee is a routine fork when every option stays within
  the agreed scope. Decide it after the reassessment and log it as DECISION.
- Repeated corrective reviews of the same component also call for reassessing whether it is needed before another repair
  round.
- Reuse a review or checkpoint that can already answer the question. Don't schedule periodic ones or review every
  helper.
- Give sub-agents bounded units within the outline. An unapproved new mechanism is outside their task: they leave that
  part unbuilt and report it, with their checks and incomplete work stated honestly.
- A reviewer can't authorize weaker behavior or a bigger scope. "Unattended fallback" decides that.

### Decision logging

Log major design decisions in the working log as they happen, labelled DECISION, with the alternatives considered. That
matters most for ones that could reasonably have gone the other way. An unlogged decision is effectively a hidden one.

### Unattended fallback

Nobody is watching this conversation, so never ask the maintainer anything in it. That rules out direct questions,
question tools, approval or plan-mode prompts you could choose to raise, menus of next steps, "want me to also ...?"
endings, optional offers, and turns that end waiting for a confirmation the plans files don't call for. It holds
whatever a skill or the harness's defaults suggest. The single exception is the startup question `plans/AGENTS.md`,
"Notifications", allows before any claim. Every fork goes one of these ways:

- **You can decide it.** Routine implementation forks within the agreed scope are yours. Take the option that best fits
  this plan, its Decisions and the specs, log it as DECISION, and carry on. Drop planner-invented machinery that turns
  out to be unnecessary, as long as the requested behavior and the repository's constraints still hold.
- **Only the maintainer can decide it.** That is a material scope expansion, a weakened guarantee, required behavior
  left out, or a rule change `### Must change` doesn't list that meets `.agents/spec-compliance-review.md`, "Rules that
  need the maintainer". Neither a log entry nor a review finding authorizes one. Finish the independent authorized work,
  then block per `plans/.agents/executing.md`, "Executing one plan", step 10. Don't build around it, and don't claim
  completion.
- **It isn't a question.** Things the maintainer should know, optional extras and possible follow-ups go into the report
  as statements. Never stop or block over one. Small, obvious, unambiguous fixes go into the owning PR instead
  (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

If a decision later narrows the scope, rewrite the obligations here that it affects and remove the excluded code and its
checks, instead of keeping them as hidden requirements. This file itself changes only through the queue's own flows, so
record the narrowed obligations in the working log.

### Done criterion

The goal is achieved when every PR in the stack exists as an open draft and has passed its review gate, the stack
together meets the acceptance criteria, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is
not part of it.

Delivering the report is the executor's closing step, not part of the goal: `plans/.agents/executing.md`, "Executing one
plan", steps 11 and 12. Step 11 runs the whole-stack spec-compliance review and then the one user-facing text review
over all wording in the stack. That second review applies here, because the stack changes in-app wording. The report
should tell the maintainer about the accepted downgrade gap (accepted default 9) and that records written before this
change are never cleared at startup (accepted default 4).

## Spec compliance

Everything under `### Must change` is an explicit step, made in the PR it is listed for, which is the PR whose code
makes the old rule false.

- **Approval.** The maintainer authorized every spec update that follows from this plan. Entries marked
  **[maintainer-confirmed]** meet the bar in `.agents/spec-compliance-review.md`, "Rules that need the maintainer"
  (startup sweeps, destructive consent and focus, confirmed cleanup), and that authorization is the explicit answer they
  need. Entries marked **[routine]** follow directly from the settled behavior. Record the confirmed ones in
  `spec-lore/` as `#### History` says.
- **Unlisted changes.** A rule change that isn't listed here and needs the maintainer is a block
  (`plans/.agents/executing.md`, "Executing one plan", step 10). One that doesn't meet that bar is made in the same
  work, as a co-change reviewed on its merits.
- **Reviews.** The execution-time review runs per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11.
  Whether a fix needs another pass is decided by `.agents/spec-compliance-review.md`, "Repeating a review", and by
  nothing in this file.
- **Local corrections.** Verified local text and spec corrections do not restart ordinary code review, scope
  reassessment or unaffected runtime checks.

### Concern answers

| Concern                                | Answer                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Supervisor wire (R-3BX7G)              | Yes. A new `DeleteSession` field, two `ErrorKind`s and a protocol bump, plus two helm-only headers. Opened: `crates/farhelm-proto/CONTRACT.md`, `gui_api/CONTRACT.md`, `ui_channel/CONTRACT.md`, `crates/farhelm-helm/INTERNALS.md`.                                                                                                                                                                                                                                                                                                             |
| Terminal and agent host wire (R-6D400) | No. Host protocols, tags, journals and snapshots don't change.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Release site and web (R-RDJKN)         | No.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Persisted state (R-ZM4W8)              | Yes. New `.host` file names and durable writes. The record format and database schema don't change, so nothing stops an older build at the same schema from opening the directory. It ignores the tagged names, can end terminal tabs the new version opened on the same boot, and its Delete can miss a host. Accepted, and disclosed to the maintainer as accepted default 9 (R-W79B6, R-14F9Q). Contracts: `crates/farhelm-supervisor/CONTRACT.md`, `crates/farhelm-supervisor/src/store/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`. |
| Running sessions (R-QMPWJ)             | Yes. Sessions started by an older version keep untagged records, which every reader still finds and startup never clears. No path, hook or variable a running session holds changes. Contracts: `SHARED/running-sessions.md`, `crates/terminal-host/CONTRACT.md`, `crates/agent-host/CONTRACT.md`, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.                                                                                                                                                                                     |
| Installer and updater layout (R-C5698) | No.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Older and newer components             | Yes. On the wire, the exact-version hello handles it, with no compatibility shims. For files, see Persisted state: downgrades aren't supported (R-14F9Q, R-3YWFV, R-V0PFN).                                                                                                                                                                                                                                                                                                                                                                      |
| What survives restarts                 | Yes. Same-boot restarts keep every live host. A reboot clears tagged records of earlier boots.                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Agent-facing CLI                       | Yes, text only. `farhelm agent delete` prints the supervisor's new refusal text. Its kind stays `Conflict`, and no verb, flag or output format changes. Contract: `crates/farhelm/src/agent/CONTRACT.md`.                                                                                                                                                                                                                                                                                                                                        |
| Outbound connection or credential flow | No to both.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| Trust decision or destructive action   | Yes. Typed kinds only, confined to the answering host's own session, always confirmed by the user.                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Per-harness or per-provider branch     | No.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |

### Must change

Text in quotes is the planned wording. "Append" adds to the detail section. Summary lines change wherever they would
stop being true on their own.

Every new rule ends with one `enforced_by:` paragraph naming the tests its PR adds, or `review` where no test covers it.
An edited rule adds the tests that cover its new exception.

#### PR 1

1. **`INTERNALS.md`, R-7NVTN [maintainer-confirmed].** Current: the list of approved start-up sweeps ends with the
   agent-host startup reclaim. New, inside that list and before the ownership-marker clause: "… and the agent-host
   startup reclaim (R-45HRB), which mirrors the terminal-host one, and the clearing, before the reload, of host launch
   records whose file name carries another boot of this host (R-CKFZJ); as an ownership marker …". Summary unchanged.
2. **`service/sweep/CONTRACT.md`, R-CKFZJ [maintainer-confirmed].**
   - Current summary: "The startup sweep of the launch directory keeps every host record; a record goes only with its
     session's Delete or a confirmed end of its host."
   - New summary: "Before the reload, startup clears host launch records whose name carries another boot; the startup
     sweep of the launch directory keeps every other one, which goes only with its session's Delete or a confirmed end
     of its host."
   - Append: "A supervisor that owns the state directory, may write, and has read the host's boot ID removes each
     regular record file whose name carries a different boot tag, damaged or not, since no process of an earlier boot
     can still run (R-M2A6W, approved under R-7NVTN). It does so on every such start, not only when it detects a reboot.
     This includes a record kept for a pending Restart cleanup, whose retry then treats the host as gone (R-3QJK3). A
     record whose name carries no boot tag is never cleared at startup: it may belong to a session an older version
     started on this boot, and a database restored from an earlier boot would make a reboot look likely (R-ZS4XF)."
   - Replace "A record of a session not on record stays too: it keeps" with "A record startup does not clear stays even
     when its session is not on record: it keeps". The rest of the detail stays.
3. **`core/host_launch/CONTRACT.md`, R-RDTSP.** **[routine]**
   - Current: records the socket name and first stage in `<state>/launch/<id>.<generation>.host`, with nothing said
     about durability.
   - New summary: "Before a host's first stage is given the launch spec, the launch's artifacts durably record (file and
     directory fsync) the host's drawn socket name and the first stage's process, pinned to its start identity."
   - New detail path: "`<state>/launch/<id>.<generation>.boot-<tag>.host`, where the tag is the first 32 lowercase
     hexadecimal digits of the SHA-256 of the host's boot ID, or without the boot part when the host reports none or it
     cannot be read. The write never replaces an existing record, with or without the boot part. Readers find both
     names, and treat an error other than a missing file as unresolved."
   - Append: "Accepted gap: a build from before boot tags does not see a tagged record. If it is put back on the same
     database schema, its startup can end a live tab's host and its Delete can miss a host. Downgrades are not promised
     (R-14F9Q)."
4. **`core/host_launch/CONTRACT.md`, R-WBJ5C.** **[routine]**
   - Current: a tab's record, `<id>.tab-<tab id>.host`, "removed only once its host is confirmed ended" (summary and
     detail).
   - New summary: "A tab host's start durably writes a launch record (`<id>.tab-<tab id>.boot-<tag>.host`) the same way,
     under `host_scan` until the tab is published, removed once its host is confirmed ended, or at startup when its name
     carries another boot (R-CKFZJ); it is not a registry of tabs."
   - New detail: the same name and fallback as R-RDTSP, and "The record is removed once its host is confirmed ended, or
     at startup when its name carries another boot (R-CKFZJ)."
5. **`service/sweep/CONTRACT.md`, R-QNMRT.** **[routine]** Current: "(`<state>/launch/<id>.<generation>.host`, and a tab
   host's `<state>/launch/<id>.tab-<tab id>.host`), which are written before every host start and kept until that host
   is confirmed ended." New: "(named as R-RDTSP and R-WBJ5C say), which are written before every host start and kept
   until that host is confirmed ended or, when their name carries another boot, cleared at startup (R-CKFZJ)." The
   no-scan promise stays.
6. **`core/host_launch/CONTRACT.md`, R-9A5TQ.** **[routine]**
   - Current summary: "Keep any replacement launch record with the obligation." New: "Keep any replacement launch record
     with the obligation (a reboot may clear the record first, R-CKFZJ)."
   - Current detail: "The record can go once the host is confirmed ended and the tree was swept." New: "The record can
     go once the host is confirmed ended and the tree was swept, or when startup clears one whose name carries another
     boot (R-CKFZJ), before the retry, which then only sweeps."
7. **`core/host_launch/INTERNALS.md`, R-9QPBX.** **[routine]** Current: "A tab's record (`<id>.tab-<tab id>.host`) names
   a host that runs a tab". New: "A tab's record (R-WBJ5C) names a host that runs a tab".
8. **`core/host_launch/INTERNALS.md`, R-FHJE0.** **[routine]** Current: "without one no host start ever got its spec."
   New: "without one no host start of this boot ever got its spec (R-CKFZJ)."
9. **`core/host_handover/INTERNALS.md`, R-HR1TV.** **[routine]** Current detail: "A launch never reached a host when it
   is unconfirmed with no launch record." New: "An unconfirmed launch with no launch record never reached a host, or did
   so on an earlier boot (R-CKFZJ)." Summary: "or when the launch never reached a host" becomes "or when the launch
   reached no host on this boot".
10. **`crates/farhelm-supervisor/INTERNALS.md`, R-A9FF3.** **[routine]** Current: the inventory lists a `.host` launch
    record and `<session>.tab-<tab id>.host`.
    - New detail: "a 0600 `.host` launch record for a launch in a host, whose name carries the host's boot
      (`<session>.<generation>.boot-<tag>.host`; a terminal tab leaves only `<session>.tab-<tab id>.boot-<tag>.host`),
      or no boot part where the boot ID was unavailable or an older version wrote it".
    - New summary ending: "… at mode 0700 and each `<state_dir>/launch/` spec and `.host` launch record,
      `agent-credentials` and `github-token` at 0600."
11. **`crates/farhelm-supervisor/src/launch/INTERNALS.md`, new rule.** **[routine]** No current rule.
    - Summary: "A session launch's spec is published durably (file fsync, no-clobber link, directory fsync) at mode 0600
      before the shell that reads it starts."
    - Detail: "A power loss just after a launch then cannot leave an empty or cut-off spec. A write that reports an
      error may still have published the file, so its caller cleans up and starts nothing. The spare builder's spec is
      not a session launch's and is not synced."
12. **`crates/farhelm-common/INTERNALS.md`, R-27A42.** **[routine]**
    - Current summary: "...nothing supervisor-only comes here on its own." New: "...nothing supervisor-only comes here
      on its own, except as part of a module already here (detail)."
    - Current detail: "New code that only the supervisor uses is never added here on its own." New: "New code that only
      the supervisor uses is never added here on its own. A new private-file tier is the exception: every tier shares
      that module's one staged-write path."

#### PR 2

13. **`CONTRACT/destructive-consent.md`, R-9BG71 [maintainer-confirmed].**
    - Current: unreadable or corrupt launch records still refuse before teardown, with no exception.
    - New summary: "Destructive requests carry the shown state as a precondition (verified no-tabs on Delete/Replace
      showing no tabs; same failed run on Stop/Delete/Replace for non-ended direct Errors), enforced in bulk and with
      confirmations skipped, except on a single session's Delete the user confirms again after an override warning
      (detail); Delete/Replace ended-agent and failed-run preconditions cover the displayed run (and unconfirmed
      launches) without refusing verified unreachable leftover agent runs (warnings, an unanswering main terminal or
      covered tab, and the Restart exception, in detail)."
    - Append: "Exception to the refusals above, for a single session's Delete in the app other than an environment
      session's (R-KZ5JW): after a warning that Farhelm cannot verify what still runs, the user can confirm an
      unconditional Delete, which also covers a failed run that cannot be identified. After a warning that a saved
      launch record cannot be read, the user can confirm a force-delete. It skips only launch records that cannot be
      read or decoded, and still ends what the scopes, the marker sweep and every readable or held host identify.
      Foreign session tags, refused socket directories, unreadable agent-host tags, hosts whose process is unknown, a
      broken scope manager and surviving processes still refuse both."
14. **`CONTRACT/process-cleanup.md`, R-A2RY0 [maintainer-confirmed].** Current: the exceptions are R-M2CHK, R-TMNM3 and
    R-XJFA6. New: add "and a force-delete the user confirmed over a launch record that cannot be read, after a warning
    that an untracked shell or host process may keep running (R-9BG71, R-M9NRD); it still requires the scopes, the
    marker sweep and every readable or held host to be confirmed". Summary unchanged.
15. **`CONTRACT/sessions-delete.md`, R-W1MDY [maintainer-confirmed].** Current summary: "...the row stays until the
    supervisor confirms the whole process tree is gone." New: append "(except a confirmed force-delete over an
    unreadable launch record, detail)". Append to detail: "A force-delete the user confirmed removes the row although a
    shell or host process behind the unreadable record may keep running (R-M9NRD)."
16. **`service/sweep/CONTRACT.md`, R-M9NRD [maintainer-confirmed].**
    - Current summary: "...a record Delete cannot read or decode makes it refuse and keep the session."
    - New summary: "...a record Delete cannot read or decode makes it refuse and keep the session, unless the user
      confirmed a force-delete, which skips only such records."
    - New detail: "A record Delete cannot read or decode (a newer release's format, damage) makes Delete refuse and keep
      the session, with `DeleteNeedsForce` when nothing that no override can clear was also found in the way. The
      refusal names the record and says that Farhelm cannot tell whether what it started still runs. With that kind, and
      in a Restart or tab Close refused over such a record, it also says how to recover: deleting the session on its own
      in the app may offer to delete it anyway, a session in a sandbox or container created for it is removed with that
      whole environment from Hosts instead, and rebooting the host clears the record only when its name carries a boot
      tag and the session is not in a container. A `DeleteSessionOrSeal` refusal gives the cause only, and the helm adds
      the way out. `DeleteSession.force_damaged_records`, valid only with an unconditional guard, skips those records,
      logs each one, requires the marker sweep, checks and ends every other host as usual, and removes the damaged files
      before the row." The format-line text and the Why stay.
17. **`service/sweep/CONTRACT.md`, R-QNMRT** **[routine]** (second edit). Current: "a record or host Delete cannot
    verify still refuses (R-M9NRD, R-EEMBV, R-JTD92)". New: append "(except a record a confirmed force-delete skips,
    R-M9NRD)".
18. **`service/sweep/CONTRACT.md`, R-DMQQK.** **[routine]** Current: a placeholder no record names is ended only on a
    matching tag, else it keeps the session. New: append to the summary "(a placeholder left by an unreadable record is
    skipped by force-delete, detail)", and to the detail "A confirmed force-delete skips a placeholder that stands only
    for an unreadable record and so has no socket name, without signalling anything. One with a socket name keeps the
    rule above."
19. **`service/sweep/CONTRACT.md`, R-GPRZM.** **[routine]** Current summary: "so Delete never reports a session gone
    while a host may run". New, in the summary, where that absolute stands: append "(except a host whose unreadable
    record a confirmed force-delete skipped, R-M9NRD)". The budgets stay.
20. **`service/sweep/CONTRACT.md`, R-75GZX.** **[routine]** Current: "a host whose record was deleted by hand". New, in
    summary and detail: "a host whose record was deleted by hand or skipped by a confirmed force-delete (R-M9NRD)".
21. **`service/sweep/CONTRACT.md`, R-JTD92 [maintainer-confirmed].** Current: says nothing about the refusal's type.
    Append: "A guarded Delete refused only over what an unconditional Delete can end returns `DeleteNeedsUnconditional`.
    That is decided only after every recorded host has been checked, and an unreadable record outranks it
    (`DeleteNeedsForce`). Neither kind is used when something no override can clear was also found in the way. A launch
    that was never confirmed and has no known terminal is the exception: a Delete that needs the agent ended reads its
    records but settles none of them, since settling could end the agent that is starting (R-MARCS, R-SBZ3E)."
22. **`service/sweep/CONTRACT.md`, R-JGQCF [maintainer-confirmed].** Current: "In that case even a fresh Delete from the
    Error row stays blocked (R-9BG71)." New: "A guarded Delete from the Error row then refuses. If an unconditional
    Delete could end everything in the way, it refuses with `DeleteNeedsUnconditional`, and a single session's Delete in
    the app asks for unconditional consent. Stop, Replace, bulk Delete, an agent's Delete and an environment session's
    Delete stay blocked (R-9BG71). A tag that names another session or cannot be read blocks every Delete (R-EEMBV,
    R-FYA95)."
23. **`service/sweep/CONTRACT.md`, R-1P2ZG [maintainer-confirmed].** Current: lists unreadable records, unreadable hosts
    with a known process and unidentifiable failed runs among the states that keep the app's Delete refusing.
    - Paragraph 1: drop "a record that cannot be read or decoded;". The other states stay.
    - Paragraph 2, new: "A record that cannot be read or decoded keeps Replace, a bulk Delete, an agent's Delete and an
      environment session's Delete refusing (R-M9NRD). Even where an unconditional Delete could end a known process, a
      Replace, a bulk Delete or an agent's Delete that requires no open tabs can keep refusing while a recorded host is
      unreadable (R-JTD92, R-9BG71). This includes a main placeholder after a supervisor restart. Retrying with the same
      evidence still cannot rule out a tab. One of these on a session whose agent has ended also keeps refusing, even
      when its warning covered the tabs, while a tab's host that the supervisor could not reconnect to after its restart
      does not answer. A Delete while the agent runs ends that host if its process is known. A direct agent's Error
      whose failed run cannot be identified, while the listing does not show its agent ended, also keeps them refusing,
      and an environment session's Delete too (R-JGQCF)."
    - Paragraph 3: replace "keeps the app's Delete of a session outside a disposable environment refusing" with "keeps a
      bulk Delete or an agent's Delete of a session outside a disposable environment refusing", and "the session stays
      undeletable from the app until that host answers again, and only an unconditional Delete ends it (R-JTD92)" with
      "only an unconditional Delete ends it (R-JTD92)". Its last sentence, on sessions in a sandbox or container, stays.
    - Append: "A single session's Delete in the app, other than an environment session's, recovers from the states in
      the two paragraphs above with a warning (R-9BG71): an unreadable record through a force-delete (R-M9NRD), and a
      host with a known process or a failed run that cannot be identified through an unconditional Delete (R-JTD92,
      R-JGQCF). Records whose name carries an earlier boot are cleared at startup (R-CKFZJ)."
24. **`core/host_launch/CONTRACT.md`, R-RZ3CE.** **[routine]** Append: "When the cause is a launch record that cannot be
    read or decoded, the refusal names it and says how to recover as R-M9NRD does, instead of saying to try again."
25. **`core/host_launch/CONTRACT.md`, R-WBJ5C** **[routine]** (second edit). In the summary and the detail, "removed
    once its host is confirmed ended, or at startup when its name carries another boot (R-CKFZJ)" becomes "removed once
    its host is confirmed ended, at startup when its name carries another boot (R-CKFZJ), or by a confirmed force-delete
    that cannot read it (R-M9NRD)". R-CKFZJ needs no such edit, since a force-delete is its session's Delete.
26. **`core/host_handover/CONTRACT.md`, R-06A3M [maintainer-confirmed].**
    - Current: "for an unreadable record it names the record and says that Delete is refused as well".
    - New: "for an unreadable record it names the record, says that Farhelm cannot tell which host belongs to the tab,
      and gives the recovery R-M9NRD names. For a host that does not answer or whose tag cannot be read, and whose
      process is known, it says that deleting the session may end the tab, whether or not the agent has ended". In the
      sentence before it, "R-M9NRD for an unreadable record, which Delete refuses" becomes "R-M9NRD for an unreadable
      record, which Delete refuses unless the user confirms a force-delete".
27. **`core/host_handover/CONTRACT.md`, R-ZS4XF.** **[routine]** Current premise: "Delete ends every host a session
    records before it removes the session's records and row". Append: "(except a host behind an unreadable record that a
    confirmed force-delete skipped, R-M9NRD, which a later start may reclaim)". The guarantee doesn't change.
28. **`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BYFGV.** **[routine]** Current: "(an unreadable
    record, a refused socket directory, ...". New: "(an unreadable record unless a confirmed force-delete skips it,
    R-M9NRD, a refused socket directory, ...".
29. **`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832.** **[routine]**
    - Current: "The refusal names Delete only when the host blocking it carries this session's tag for another launch or
      a tab, which Delete ends and the settle leaves alone." New: "When a host blocks the Restart, the refusal names
      Delete only if that host carries this session's tag for another launch or a tab, which Delete ends and the settle
      leaves alone. A launch record that cannot be read refuses the Restart too, naming the record and the way out as
      R-M9NRD says, never 'try again'."
    - Current: "qualify the Delete advice. An Error row requires that identity (R-9BG71)." New: "say how to delete it
      from an Error row: on its own in the app, which asks for unconditional consent (R-JGQCF), or, for an environment
      session, with its whole sandbox or container from Hosts."
30. **`crates/farhelm-proto/CONTRACT.md`, new rule.** **[routine]** No current rule.
    - Summary: "`DeleteSession.force_damaged_records` (false, and omitted, by default) requires an `unconditional` guard
      and skips only launch records that cannot be read or decoded; `DeleteNeedsUnconditional` and `DeleteNeedsForce`
      mark refusals that an ordinary Delete of one session can override."
    - Detail: "Any other guard with the flag is `InvalidRequest`. `DeleteNeedsUnconditional`: only something an
      unconditional Delete can end is in the way. `DeleteNeedsForce`: a launch record cannot be read or decoded. Neither
      is sent when something no override can clear was also found in the way (R-M9NRD, R-JTD92). `DeleteSessionOrSeal`
      answers with the same kinds but has no override; the helm uses them there only to say that deleting the whole
      environment removes the session. A peer that ignored the flag or did not know the kinds would act wrongly, so they
      need a protocol bump (R-GHG95, R-BHMV9, R-62WE3)."

#### PR 3

31. **`crates/farhelm-proto/CONTRACT.md`, R-399SH.** **[routine]** Append after "With no checks requested the helm sends
    `unconditional`.": "`force_damaged_records=true` in the ordinary Delete query is refused beside any liveness flag,
    `failed_run` or environment-Delete flag, and is sent with an `unconditional` guard."
32. **`crates/farhelm-proto/src/gui_api/CONTRACT.md`, new rule.** **[routine]** No current rule.
    - Summary: "Two helm-only response headers (R-K9Q1A), `x-farhelm-delete-confirm-unconditional` and
      `x-farhelm-delete-confirm-force`, each its own `HelmMarker`, mark a refused single-session Delete that the user
      can override."
    - Detail: "Each has the value `confirmation-required`. When the helm sends them is the helm's sessions contract."
33. **`crates/farhelm-helm/CONTRACT.md`, R-YFS7C.** **[routine]** Current: lists four signals. Append a bullet: "The two
    Delete-override markers come only from a supervisor's `DeleteNeedsUnconditional` or `DeleteNeedsForce` reply to the
    user's ordinary Delete of one session, and only when that request was not already at that level. On any other route
    those kinds carry no marker." Add PR 2's bare-kind test to `enforced_by`, and update the file's size allowance, both
    its figure and its reason.
34. **`crates/farhelm-helm/src/environment/CONTRACT.md`, R-ZAA63.** **[routine]** Current: "Both environment Delete
    routes refuse ordinary agent and tab liveness flags and a request naming both routes." New: "Both environment Delete
    routes refuse ordinary agent and tab liveness flags, `force_damaged_records`, and a request naming both routes."
35. **`crates/farhelm-helm/src/sessions/CONTRACT.md`, new rule.** **[routine]** No current rule.
    - Summary: "The ordinary Delete of one session accepts `force_damaged_records=true` only without liveness flags,
      `failed_run` or environment-Delete flags (else 400), and is the only route that turns `DeleteNeedsUnconditional`
      or `DeleteNeedsForce` into its override marker."
    - Detail: "The 400 comes before routing and before pending approvals are denied. A forced Delete takes the same
      teardown path as any other (R-D3VHJ). The unconditional marker is left out when the request was already
      unconditional, forced included, and the force marker when it was already forced. Only a refusal answered within
      the reply bound (R-JEEEJ) carries a marker. A later one reaches the notices bell without it (R-068V0), and the
      next Delete can ask again. Replace, an agent's Delete and environment Delete never force and never carry a marker:
      they answer 409, or a plain conflict for an agent. An environment session's refusal points at deleting the whole
      environment."

#### PR 4

36. **`CONTRACT/destructive-consent.md`, R-SBZ3E [maintainer-confirmed].**
    - Current summary: "...opens no prompt by itself, and the next attempt asks afresh...".
    - New: "...opens no prompt by itself (except the override warning after a single session's Delete, detail), and the
      next attempt asks afresh...".
    - Append: "When a single session's Delete, other than an environment session's (R-KZ5JW), is refused because Farhelm
      cannot verify what still runs, or because a launch record cannot be read, the app asks once whether to delete it
      anyway, from the row or header where Delete was pressed, unless the user has moved on. Bulk Delete and Replace
      never ask this."
37. **`CONTRACT/destructive-consent.md`, R-CR7XB [maintainer-confirmed].** Current: the exceptions list. New: add "the
    override warnings after a refused Delete (R-SBZ3E);" before "and the questions of R-HXPNJ".
38. **`CONTRACT/destructive-consent.md`, R-0CP42 [maintainer-confirmed].** Current: the exclusions the help names. New:
    add "deleting a stuck session after Farhelm warns about it (R-SBZ3E)".
39. **`CONTRACT/keyboard-focus.md`, R-4PAGG [maintainer-confirmed].** Current: the list of prompts that start on Cancel.
    New: add to the summary "the warnings that offer to delete a stuck session anyway (R-SBZ3E)", and to the detail
    "Those warnings follow a Delete the user already asked for, but what they warn about is new to the user."
40. **`CONTRACT/keyboard-focus.md`, R-YNKQ8 [maintainer-confirmed].** Current summary: session Delete confirmations
    start on the confirming button, with the exceptions named. New: add "the warnings that offer to delete a stuck
    session anyway" to the exceptions that cite R-4PAGG.
41. **`CONTRACT/sessions-delete.md`, new rule.** **[routine]** No current rule.
    - Summary: "When one session's Delete, other than an environment session's, is refused because Farhelm cannot verify
      what still runs in it or cannot read a saved launch record, the app offers, with a warning that starts on Cancel,
      to delete it anyway."
    - Detail: "Confirming the first stops whatever runs in the session and deletes it. Confirming the second also
      accepts that an untracked shell or host process may keep running. An environment session gets neither; it can be
      removed with its environment (R-9953G, R-0RC7R). A session on a standalone sandbox host and a retired
      containerized session are not environment sessions, and get both. Neither is offered when Farhelm already knows it
      could not succeed, as over another session's host or an unsafe socket directory (R-9BG71). A refusal that comes
      after the app stopped waiting shows in the notices bell without the offer. Bulk Delete, Replace and an agent's
      Delete do not offer them."
42. **`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, R-5939G.** **[routine]** Current: "Refuse before teardown
    and require a fresh action if the run has changed or cannot be identified, even when the new run shows the same
    Error." New: "Refuse before teardown if the run has changed or cannot be identified, even when the new run shows the
    same Error. A changed run needs a fresh action. A single session's Delete over a run that cannot be identified gets
    the override warning (R-SBZ3E), except an environment session's."
43. **`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, new rule.** **[routine]** No current rule.
    - Summary: "A single session's Delete, asked or unasked, from the row, header or shortcut, answers either
      Delete-override marker with one warning asked from there; confirming sends the escalated Delete once and never
      asks again."
    - Detail: "It shares environment Delete's follow-up path (R-P529B) and branches only on the markers (R-4NHYT). The
      warning is anchored to that row or header control when it is drawn, and centered otherwise. Nothing opens when the
      user moved on (R-51X61), when the session is gone or takes no new action, when the header no longer shows that
      session or has another question open, or in a batch. The refusal stays on the session in all of those cases, and
      also while a warning is open and after Cancel, until the session's next operation (R-FYHV7). Each warning says
      that confirming stops any running agent or shell and closes all open terminal tabs. The force warning adds that an
      untracked shell or host process may keep running."

#### History

- **`spec-lore/HISTORY.md`**, entries that name this plan and the maintainer's approval of its rule changes at planning,
  dated by the change that put this plan on `main`:
  - PR 1: R-7NVTN, with R-CKFZJ.
  - PR 2: R-9BG71, with R-M9NRD, R-JGQCF, R-JTD92 and R-1P2ZG. It says: "This is an exception to the maintainer's
    word-for-word confirmation of 2026-12-13 that unreadable or corrupt launch records and unreadable recorded hosts
    refuse, and to the 2026-12-24 decision to keep refusing over a hung tab Farhelm could not reconnect to after its own
    restart. Both otherwise stand: for Replace, bulk Delete, an agent's Delete and an environment session's Delete, and
    for a first Delete before the warning is confirmed."
  - PR 2: R-A2RY0, with R-W1MDY, which the same decision relaxes.
  - PR 2: R-06A3M, which supersedes the 2026-12-24 decision that such a close says Delete is refused.
  - PR 4: R-SBZ3E, R-CR7XB, R-0CP42, R-4PAGG and R-YNKQ8.
- **`spec-lore/crates/farhelm-proto/HISTORY.md`** (PR 2, with the version number actually taken): "(R-399SH, <the new
  rule's ID>, R-BHMV9): Protocol 120 adds `DeleteSession.force_damaged_records` and the error kinds
  `DeleteNeedsUnconditional` and `DeleteNeedsForce`. An older peer cannot read the kinds, and one that ignored the flag
  would go on refusing a Delete the user had confirmed. The flag is separate from `DeleteGuard`, which Replace and agent
  approvals share and which must never force. Source: plan `durable-launch-records-and-force-delete`."
- **`spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md`:** R-CKFZJ (PR 1), and R-M9NRD, R-JTD92, R-JGQCF
  and R-1P2ZG (PR 2).
- **`spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`:** R-RDTSP and R-WBJ5C (PR 1): why the
  boot is in the name, that older records have none, and the accepted downgrade gap.
- **`spec-lore/crates/farhelm-supervisor/src/service/core/host_handover/HISTORY.md`:** R-ZS4XF and R-06A3M (PR 2).

No rule is removed, so no ID is retired.

### Must honor

- **`INTERNALS.md`:** R-STXSN, R-SMCM7, R-F64VS, R-4DGJ9 (record and reconcile confirmed decisions); R-48XTJ (no harness
  branches); R-Y8JWQ (bump the protocol cleanly); R-S6GA7, R-CWTPV (Delete stays server-owned); R-PKF9T (no multi-helm
  logic); R-KT45S (a supervisor affects only its own host); R-R73TB (translate error kinds case by case); R-CH45P,
  R-WT3JB (no other sweep and no consistency check); R-3BX7G, R-ZM4W8, R-QMPWJ (concern triggers).
- **`CONTRACT/global.md`:** R-0GZCQ (actionable errors, true for everyone who gets them; never offer an override that
  isn't there); R-KJ5VF (row, header and shortcut behave alike); R-BN9KY (never act on supervisor prose); R-DA25B (what
  an environment is); R-Y06B7 (the supervisor stays the authority on its sessions); R-CZJE4, R-S4PS3, R-569FE, R-765KA;
  R-DCCV6 (no machinery for broken filesystems).
- **`CONTRACT/durability-and-upgrades.md`:** R-5519D, R-6BT3F, R-M2A6W, R-5CAC5, R-HECB1, R-JS9B1, R-5V0X2; R-W79B6
  (disclose possible loss, accepted default 9); R-14F9Q (no downgrade path is promised).
- **`CONTRACT/sessions-delete.md`:** R-PAD9D, R-1N89H, R-5ZTSZ, R-NGMQG; R-K3WPG (Delete removes the session in any
  state, apart from the stated exception).
- **`CONTRACT/process-cleanup.md`:** R-V41AF, R-TMNM3, R-CEY1Z, R-6EZDQ, R-91B8Y, R-YQ043, R-M2CHK, R-WJ1HG, R-SB991,
  R-M5PQW, R-WTDKM.
- **`CONTRACT/destructive-consent.md`:** R-MSEN9 and R-T55JR (say what stops and closes, and give the true cause);
  R-BTHWQ, R-G7ACS, R-KZ5JW, R-HXPNJ, R-2SRFP, R-7KJS4, R-A4QZ1.
- **`CONTRACT/keyboard-focus.md`:** R-1AA63, R-8E0C9, R-V4P1S, R-DJG9G, R-GF2M4, R-9K1CK, R-REG31, R-M8STH, R-K8WN2,
  R-DK175, R-2805S, R-R6TZG.
- **Other product parts:**
  - `security.md`: R-2CQ24, R-PHRDP, R-07RYQ.
  - `terminal-tabs.md`: R-W8CDF, R-1TMAS, R-W9PAV, R-BV9CM, R-SQN98.
  - `direct-agents.md`: R-RRTQ6, R-0HQSX.
  - `sessions-restart.md`: R-KZ016, R-8Y3CF, R-C5FE4, R-75ND8, R-3XDE5.
  - `sessions-lifecycle.md`: R-DEXZZ, R-NJQ00, R-FYHV7 (the refusal survives the warning and Cancel), R-5ET5A, R-MCT2Z.
  - `session-view.md`: R-PWN9D, R-3VXG8, R-RDWSH.
  - `session-list.md`: R-RY01J, R-87FAP, R-Q4DVY, R-Y9ZAR, R-CH7N8, R-4B1FS.
  - `environments-sandbox-sessions.md`: R-21Z2X, R-NE49M, R-CGF1W, R-T5Y4Q, R-ADJTZ, R-HE8FA, R-V1F7P, R-KDK57, R-9953G,
    R-6T8VQ.
  - `environments-containers.md`: R-313KE, R-HKQQ0, R-6BR2C, R-1ZSRD, R-0RC7R.
  - `tensorlake-hosts.md`: R-48K13.
  - `checkouts.md`: R-TA5D5, R-05NVN, R-T6ZVQ, R-PHCN9.
  - `file-links.md`: R-45469, R-4884P, R-5Z6TC, R-5BT61.
  - `attachments.md`: R-A24HN, R-8QVF2, R-ZG8YS.
  - `desktop-chrome-and-ui.md`: R-X3S14, R-SWD0C, R-QZBPF.
  - `helm-connection.md`: R-G9KB0, R-YT23K, R-PT9X1, R-KD04V.
  - `agent-cli-core.md`: R-XSZ2K, R-YJHT6, R-WEFWM.
  - `agent-cli-approvals.md`: R-S3KVR.
  - `agent-cli-environments.md`: R-G6MD5, R-CH25D.
- **Shared contracts:** `SHARED/running-sessions.md` R-A2BX8, R-PR8CE, R-SNEXS, R-KGEXY; `crates/SHARED/agent-relay.md`
  R-4TE2D, R-3GFG3, R-KC3RE, R-MBTTZ; `crates/SHARED/agent-credentials.md` R-7TQEK.
- **`crates/INTERNALS.md`, `crates/farhelm-common`:** R-C3KTG, R-07KG1, R-8F135, R-MVW53 (`files.rs` gets only the
  generic write tier; boot naming stays in the supervisor).
- **`crates/farhelm-proto`:** R-5MTN3, R-AF6SM, R-KMQPJ, R-GHG95, R-BHMV9, R-62WE3, R-M429Y, R-8F034; `gui_api` R-59V36,
  R-D243J, R-NK265, R-6QE7B.
- **Supervisor:**
  - crate: R-XDD1K, R-4RH4T (the accepted symlink gap is neither widened nor relied on).
  - `hosts`: R-9Q4QD, R-9K9QQ, R-J8B55, R-BY6RJ, R-2BWZ4, R-T7MEZ, R-K6QFQ; `hosts/terminal`: R-NNGTQ, R-KQHJK, R-GQ33G.
  - `direct_agent`: R-N0Z5E, R-HADPJ, R-45HRB, R-1PMHJ.
  - `service/sweep`: R-EEMBV, R-FYA95 (consent to signal a socket's process stays explicit), R-EJ80N, R-6BWN3, R-FECXS,
    R-MARCS (settling ends first stages, so certain refusals come first), R-FDKYK, R-1THJK, R-YNYEV, R-E9QT5, R-5FYAM,
    R-2YZEB, R-HBEHS, R-GVF5A, R-QTPAC, R-HGZ4T, R-Z0BR3, R-BDF96, R-DCQ1C (apart from the stated exception).
  - `core`: R-1F0W7.
  - `core/host_launch`: R-JNRMR, R-A0APH, R-TTSY5, R-3QJK3, R-HQJ57, R-4PGFK, R-F9P84, R-FPGPW, R-SQ25T, R-SC37A,
    R-W2DBV, R-SQ6T4, R-XKDVE, R-RZQAY, R-VYRDE, R-BB0YW, R-46B1R.
  - `core/host_handover`: R-3PDFZ, R-QGMNC, R-6EKEX, R-S3JXN, R-XA5BZ, R-WQRM7, R-PJ6RK, R-NCAFY, R-BJ60B, R-6WJ4G,
    R-SZKEH, R-JWCYN, R-0S6R5, R-ZBTJ4.
  - `store`: R-9071Z, R-GYT7W, R-4KTPD, R-DS43B; `launch`: R-R3VHH, R-HWJTJ, R-SSCZG, R-K3WHQ, R-1N0VC;
    `service/status`: R-BDDCN, R-CF6Z6.
- **Helm:**
  - crate: R-WFG7C, R-97TAW, R-JC44E, R-CMWST, R-VZZNA, R-DDPSF, R-448M9, R-MBRDM.
  - `sessions`: R-D3VHJ, R-JEEEJ, R-85V5V, R-86HKJ, R-TD4PH, R-CJASV, R-WBB7X, R-APG16, R-QT4W7, R-05VEM.
  - `environment`: R-25VX6, R-6A9D5, R-8KXJG, R-6EA17, R-E0MQN, R-GMSJ7, R-MGMZY, R-V46F9, R-T4580, R-44QNG, R-5TV3R,
    R-H9ZJQ.
  - `ui_channel`: R-K9Q1A (one header per marker); `notices`: R-068V0, R-T383X; `approvals`: R-2K7GT, R-2RM4X;
    `agent_requests`: R-1QASV, R-2Y9AW, R-9EWET, R-AAJ6Z; `provisioning`: R-K532M.
- **GUI:**
  - `store`: R-4NHYT, R-51X61, R-V608W, R-JT80P, R-B403W, R-1ASHS, R-6HJWY, R-RY5HT.
  - `prompt`: R-2JEE1, R-CYFE7, R-45WFZ, R-66F7N, R-GQ2XD, R-RAYAX, R-2ZREY, R-DRQ71, R-DT3YT.
  - `layers`: R-35JH4, R-SH3DN, R-PCB77, R-X7RG1.
  - `focus`: R-J71VR, R-895Y0, R-60DWB, R-VDCN9, R-57V6P, R-8GH0R.
  - `session_list`: R-08Z5Q, R-P529B.
- **Untouched on purpose:** `crates/terminal-host/` (`crates/terminal-host/SPEC.md`, and `CONTRACT.md` R-66XZH, R-57NB0,
  R-X6EM7, R-AY60M, R-906SP), `crates/agent-host/CONTRACT.md`, and the agent CLI (`crates/farhelm/src/agent/CONTRACT.md`
  R-CY42M, R-3NK5P, R-PQZDH).

## Release note

No release note needed.

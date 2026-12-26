# Container host identity, template disabling, deletion guards, and build status follow-ups

You are the executor of the Farhelm plan `container-host-and-lifecycle-follow-ups`. This file is your goal. It runs
unattended, under `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". Where this file and those
files describe the same mechanics (claims, pushes, blocking, delivery, closing), those files govern. An entry in this
plan's `## Decisions` section, if one exists, wins over anything it contradicts here.

## Goal

Finish eight small follow-ups from two landed plans, `trust-stays-with-its-machine` and
`containers-leave-nothing-behind`, as a linear stack of four draft PRs. For someone using Farhelm, the result is:

- Launch templates never silently start containers on a machine other than the one they were made for, in two more
  cases: a settings import that finds an entry is really this computer, and a container host without Farhelm whose
  address now reaches a different machine or account.
- The Adopt warnings say what happens to container templates and recent container setups.
- Template summaries name the real container host, or say "on an unavailable host", never an internal number.
- A container that is being deleted is not started again behind the user's back, and can't be suspended or resumed.
- Messages about failed launches, interrupted image builds, busy hosts and **Forget this host** are true and say what to
  do.

### Acceptance criteria

The keys (`pf-022` and so on) are labels used only inside this plan. `TODO.md` does not contain them; find each entry
there by its bold title, quoted under "Covered TODO entries, verbatim".

1. `pf-022`: on hosts that can hold containers (SSH hosts and this computer), both the Adopt menu help and the
   identity-mismatch notice always say that accepting the new machine disables container templates that use the host and
   clears its recent container setups. Sandboxes, containers and unrecognized kinds keep today's text.
2. `pf-023`: every surface that shows a container target's destination phrase names the host as the user knows it, or
   says "on an unavailable host". No internal host number appears there.
3. `pf-025`: importing settings disables container templates that point at an SSH host entry whose identity was stripped
   because it matched this computer, and leaves every other imported host's templates enabled.
4. `pf-026`: when a check finds a different machine or account at the saved address of an unused SSH container host with
   no recorded Farhelm identity, that host's container templates are disabled, its recent container setups are cleared
   and it stops being the last container host used. This is one transaction at FULL sync, and the feed is bumped.
5. `pf-074`: an environment the helm knows is marked for deletion gets no automatic start, including one scheduled
   before the mark, and refuses Suspend and Resume. Retry and status checks work as before.
6. `pf-075`: a newly created container that is not running reports its state, and Podman's reason if there is one,
   without advice to use Resume. An already existing container keeps that advice.
7. `pf-076`: Settings → Recipes and the new-session launcher both report an interrupted container build, preparation or
   Rebuild as unfinished work, never as "Not built", while build dates and edit notices stay.
8. `pf-078`: **Forget this host** points to **Host settings** when a new address can be verified, the late-Podman-reply
   test proves that a late reply is dropped, and busy refusals say "This host is busy" with no number.
9. Every spec edit listed under "Must change" is made in the PR it is assigned to, and the queue items and `TODO.md`
   entries are cleaned up as this file says.

## Checkout check

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` or `.jj` directory).
Before anything else, confirm that one of its remotes points at `scode/farhelm`; an SSH and an HTTPS URL for it count
the same, with or without `.git`. Never try an enclosing checkout when the nearest one fails. If the check fails, stop,
write nothing, the log included, and report that the goal has to be started from a checkout of `scode/farhelm`.

Every repository path in this file is relative to the root of the checkout the executing session runs in. The code
descriptions below come from reading the code during planning. Find things by name, and check them against the code you
have, since `main` may have moved.

## Resume protocol and working log

The working log is the `plan/container-host-and-lifecycle-follow-ups` record. After winning the claim, run
`cargo xtask records path plan/container-host-and-lifecycle-follow-ups` from the checkout root. `log.md` in the
directory it prints is the log, and `notes/` beside it holds what a later holder needs. The rules for the record,
including when it is pushed, are in `plans/.agents/outside-files.md`. Never keep a log beside the checkout.

Right after the checkout check, invoke the `agent-resumeable` skill with that `log.md`:

- If the log holds earlier work, or open `plan/container-host-and-lifecycle-follow-ups/*` PRs exist, read all of it and
  resume where it left off, checking it against reality (VCS state, open PRs, `## Decisions`) with the resume check of
  `plans/.agents/executing.md`, "Executing one plan", step 7. GitHub is authoritative for what was pushed.
- If there is no log, or it holds nothing beyond your own claim-opening entry, and there are no such PRs, this is a
  fresh start.

After a compaction, read the log first, then this file and the instruction files that govern unfinished work.

## Execution mode: no-workhorse

The maintainer chose no-workhorse mode explicitly.

- Never send a unit of your own decomposition to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`, at any point. If galaxy-brain is already
  active in this session, this is the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine. Consider them when they are likely to finish sooner without costing
  quality, at your judgment. Agents that might conflict can use separate worktrees or jj workspaces placed where
  `AGENTS.md`, "Agent scratch space", allows, and you merge the results back. You own the stack and every PR.
- A sub-agent whose model is not available natively is launched through `scode-harness-shellout`.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires". They are exempt from the
restrictions above and are never routed through galaxy-brain:

- the resume check;
- the cold read of a Blocked question, and the cold read of the report;
- the spec-compliance review, one reviewer per shard;
- the final user-facing text review, fixed to `gemini-4-neon` at `high` through Antigravity
  (`.agents/user-facing-text-review.md`).

The first three run read-only, with fresh context, on your own model. The review gate below keeps the model and effort
it demands. Scope reassessment runs at your own model and effort.

## Resource watchdog

Starting this is mandatory. Do it right after the resume protocol and before the first delegation or slow build. A full
disk or an out-of-memory kill otherwise ends an unattended run with no signal. Use the watchdog bundled with the
`scode-build-goal` skill, `scripts/watchdog` beside that skill's `SKILL.md`. Resolve its location at run time, with
symlinks resolved (`realpath`), and record it in the log. Its module docs describe the output of each subcommand. Write
no watchdog of your own.

**What it watches**

- Status file: `farhelm-plan-container-host-and-lifecycle-follow-ups-watchdog.json` in the parent directory of the
  executing checkout, derived as `scode-build-goal`, "Placing the files", derives it. Never put it in the record's
  directory.
- Watched paths, each passed to `sample` as `--path`: the checkout root, the home directory, the system temporary
  directory, the directory holding the status file, your scratch directory, and any worktree or build directory you
  later create on another filesystem (restart the sampler with it added). Resolve them to absolute paths when you start
  it.
- Interval: 60 seconds. Never lengthen it to save turns.
- Alert levels: the script's defaults. A filesystem under 5 GiB free (or under a quarter of its size, for one smaller
  than 20 GiB), or under 10% free while also under 20 GiB. Memory, any cgroup limit included, under 10% available while
  also under 4 GiB. A shortage is reported once, again each time it loses another quarter, and once when it recovers.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, then
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every printed line is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the status
file is two intervals old. Keep the two in step: when either is re-armed or restarted, stop the other and arm both
again, observer first, then run `check`. An expiry notice is routine. A monitor exit is a monitoring failure.

**Delivery in Codex.** Load the `skillette` skill and follow its `skillette-codex-wake-on-exit` entry. Arm
`watchdog observe --status <file> --exit-on-event` first, then the sampler, as two separate runs, then run `check` and
keep working. The observer exits with status 10 and prints the event on the first new event or on a heartbeat going
stale. On that callback, acknowledge it and arm a fresh observer. After a `STALE`, also stop the hung sampler with
`wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new one. Then run `check` and act. Stop only
this session's own runs, through their handles. Wake-ups arrive at turn ends, and only in an interactive session with a
connected client; a `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or it fails verification, say so in the log, run the sampler as a
plain background process, and rely on `check` before launches and at boundaries. Do not poll the status file on a timer,
and do not count a process-exit notification as delivering alerts from a sampler that is still running. Without `deno`
there is no watchdog, which counts as a dead monitor: launches pause until it is available.

**Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status files
in your scratch directory with `--interval 5`, run the same way as the real ones. A sampler with `--synthetic-alert`
must deliver an `ALERT`. A sampler killed through the `pid` in its status file must be reported as an exit. A sampler
with `--stall-after 2`, watched by its own observer armed first, must produce `STALE` within two intervals of the missed
sample. Stop the throwaway runs afterwards.

**Acting on it**

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is an instruction to act. Stop launching
  delegates and builds, remove finished worktrees and build caches this run owns, wait for or stop the delegate most
  likely responsible, and resume only once `check` passes. Stay within `AGENTS.md`, "Sharing the machine with other
  agents": never touch another agent's files or processes. If nothing you own frees enough, log it as a blocker, keep
  launches paused and follow `plans/.agents/executing.md` for a disk alert that cannot be cleared.
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses new launches until monitoring is restored and `check` passes. Stop a hung sampler before restarting it, so two
  never write the same status file. A sampler that dies again before writing a sample, or a source still unreadable
  after a restart, is logged as a blocker and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need only a `check`.
- Run `watchdog check --status <file>` before every new workload launch and at natural boundaries (a delegate returning,
  a PR finished, a handoff).

**Lifecycle.** Log the monitor handles, the status and watched paths, and the delivery mechanism, and carry the running
state in every handoff note. If the status file's heartbeat is still fresh at session start, an earlier session's
monitors are still running: stop them through the logged handles, or else through the `pid` in the status file, before
starting your own. Ignore callbacks from runs this session did not arm. A resumed session runs `check` before its first
launch. Stop your monitors when the plan closes.

## Requirement sources

Keep these four kinds apart. A reviewer may challenge the fourth against the first three.

### 1. Covered TODO entries, verbatim

`pf-022`:

- **Mention disabled container templates and cleared recent container setups in Adopt warnings.** Update the shared
  Adopt warning wording used in both the Adopt menu help text and host-mismatch notices so hosts that can run containers
  (SSH hosts and this computer, not sandboxes or containers) unconditionally state that accepting a new machine also
  disables any container templates using that host and clears its recent container setups. Note related open queue items
  `review_feedback_queue/adopt-breaks-templates-and-recents.md` and
  `review_feedback_queue/adopt-drops-sessions-without-asking.md` when planning. From plan
  `trust-stays-with-its-machine`.

`pf-023`:

- **Show "on an unavailable host" and real container host names in template summaries.** Everywhere a container
  template's destination phrase appears (the template list, quick launch picker, and new-session launcher), display an
  unavailable or removed container host plainly as "on an unavailable host" instead of "on host 0", and pass the current
  host list into template summaries so working container hosts show their actual names instead of internal host numbers.
  Addresses `review_feedback_queue/container-template-summary-shows-host-number.md`. From plan
  `trust-stays-with-its-machine`.

`pf-025`:

- **Disable container templates when settings import strips a self-matching host's identity.** When importing a settings
  bundle strips a remote container host entry's recorded Farhelm installation identity because that entry matched this
  computer, disable container templates pointing at that stripped entry (matching how import already strips that entry's
  permissions, saved credentials, and tunnels). Leave container templates enabled for imported hosts that never had a
  recorded identity, such as container hosts without Farhelm installed or hosts never connected before export. From plan
  `trust-stays-with-its-machine`.

`pf-026`:

- **Disable container templates when a container host without Farhelm changes machine or user account.** On a container
  host over SSH without Farhelm installed, when Farhelm detects a different Linux machine or user account at that
  address while no containers or images remain there, disable that host's container templates and clear its recent
  container setups (written durably at FULL sync, bumping the feed), matching Adopt. From plan
  `trust-stays-with-its-machine`.

`pf-074`:

- **Skip automatic container startup and refuse Suspend and Resume while a container is marked for deletion.** Whenever
  a container is marked for deletion (whether deletion is in progress or failed, including after a Farhelm restart),
  skip automatic startup—rechecking right before starting under the host lock so an already-scheduled start cannot slip
  through—and refuse Suspend and Resume while marked for deletion. Keep Retry available and keep background status
  checks running as today. From plan `containers-leave-nothing-behind`.

`pf-075`:

- **Drop misleading "use Resume" advice when a newly created container exits on launch.** When a newly created container
  is not running on launch (and Farhelm immediately deletes it), report only its observed state (such as exiting before
  becoming ready) alongside any specific reason Podman gave, without telling the user to use Resume. Keep Resume advice
  when launching runs into an already-existing container from an earlier attempt that Farhelm keeps instead of deleting.
  From plan `containers-leave-nothing-behind`.

`pf-076`:

- **Report incomplete preparation instead of "Not built" after an interrupted container recipe build.** Fix the recipe's
  host status line in both Settings → Recipes and the new-session launcher so an interrupted build whose software image
  already exists (built but preparation never finished) reports incomplete preparation instead of "Not built; builds on
  first launch", never contradicting build timestamps or edit notices, while keeping the rebuild notice when you edit
  the recipe. Closes `review_feedback_queue/interrupted-container-build-says-not-built.md`. From plan
  `containers-leave-nothing-behind`.

`pf-078`:

- **Point Forget this host to Host settings, tighten the late-Podman-reply test, and drop internal host numbers from
  busy errors.** Handle three small container-host follow-ups together: - Add a sentence inside **Forget this host**
  pointing to changing the host's address in **Host settings** if the machine only moved, whenever Farhelm recorded the
  machine's identity from an earlier connection and can verify a new address. - Tighten
  `a_podman_check_in_flight_is_withdrawn_with_the_host` so it actually releases the stalled Podman reply after Forget
  and proves the late reply is dropped. - Replace internal host-number wording ("host 2 is busy") with "This host is
  busy" (closing `review_feedback_queue/busy-host-refusals-use-internal-number.md`). From plan
  `containers-leave-nothing-behind`.

### 2. Maintainer decisions

These are settled. Do not reverse them silently.

- The run is no-workhorse, and the review gate is `opus` at `high` effort, one fresh-context reviewer per PR.
- The plan gets no release note. This does not replace changelog fragments.
- The plan depends on no other plan.
- All spec updates that follow from this plan are authorized. That covers every edit listed under "Must change".
- The maintainer accepted the following defaults as the planner proposed them:
  1. **`pf-026` covers only SSH container hosts with no recorded Farhelm identity** (`host_identity IS NULL`). The TODO
     says "without Farhelm installed", so a wider version was dropped. Three things stay as they are, and the rules now
     say so:
     - A host with a recorded Farhelm identity keeps its templates until a new identity is adopted, even if Podman
       answers there from another machine.
     - Changing the address or the Tailscale setting in Farhelm is the user's own choice. It drops the recorded machine,
       so nothing is disabled.
     - An entry with no recorded machine has nothing to compare, for example after another entry for the same machine
       took over its unused record.
  2. **`pf-074` refuses Suspend and Resume on every environment marked for deletion, sandboxes included.** The app
     already hides both actions there, so only direct API clients see a difference. A containers-only refusal would need
     a new provider policy method to preserve an action the app does not offer.
  3. **"Marked for deletion" means that the helm knows the environment is sealed** (`ConnectionManager::is_sealed`): the
     state shown as Deleting, or as failed with Retry, restored after a restart. Two cases are not covered and behave as
     today:
     - A seal the helm has not read yet (`R-GEPV5`). Starting or resuming such a machine is how the helm learns of it.
     - A failed whole-environment Delete of something never sealed. It returns to its ordinary state (`R-0Z07M`,
       `R-AJ1SR`), so a container that Podman had already stopped can still get its one automatic start.
  4. **`pf-076` covers every interrupted container build**, not only the case where an image exists but was never
     prepared. The queue item it closes is about a build cut off before any image exists, and `R-M56KF` promises to show
     an interrupted build "for every recipe". So a first build, a preparation and a Rebuild over a working image all say
     so.
  5. **No status promises that a launch will finish the work.** After an interruption, launches and Rebuild can be
     refused for up to 15 minutes, so that promise would often be false when read.
  6. **An open template editor can undo the disabling, and that is accepted.** If the helm disables a template while its
     editor is open, Save (or Undo of a delete) writes the old host back. `R-RDBA3` says no concurrency check on
     template writes is wanted, and `R-TY8RF` and `R-Z9S77` accept the same kind of overwrite.
  7. **"probe again" becomes "start the check again"** in the used-plan refusal, so the busy-wording queue item closes
     completely.
  8. **The unavailable-host phrase changes everywhere** the shared destination wording is used, sidebar and Hosts
     included, not only in templates.
  9. **The recipe line's "Previous image cleanup is unfinished" becomes "Cleanup from an earlier build is unfinished"**,
     because after an interrupted first build there is no previous image.
  10. **Once the prepared image is stale, a Rebuild interrupted while preparing shows the stale reason and the cleanup
      note.** Telling the two apart would need a new stored field.

### 3. Binding repository constraints

- Before changing behavior, run `scripts/spec-for` on the paths and read what it lists (`AGENTS.md`, "Farhelm agent
  instructions"). The module spec tree is authoritative.
- Dispatch over host kinds and providers is exhaustive and stays in its named homes (`AGENTS.md`, "Code rules";
  `R-48XTJ`, `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`).
- Recipe and host names are host text in their own runs, never concatenated into app prose (`R-07RYQ`, `R-BHA03`,
  `R-N9C6S`).
- Trust-revoking writes commit at FULL sync (`R-7D4YH`), and related stored facts change in one transaction (`R-RVEBF`).
- HTTP types shared by the helm and the GUI live once in farhelm-proto (`R-5MTN3`), with `#[serde(default)]` on new
  fields. No helm–supervisor wire message or protocol version changes.
- Queue items are removed or narrowed, with their index line, in the PR that addresses them
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Changelog fragments follow `AGENTS.md`,
  "Changelog fragments". Validation follows `AGENTS.md`, "Tests and validation", and the files it names.
- `TODO.md` loses the covered entries in the last code PR (`plans/.agents/planning.md`; `AGENTS.md`, "TODO.md and
  FLAKES.md").

### 4. Planner-proposed implementation choices

Everything under "Implementation outline" that is not required by the three sources above, including suggested texts,
helper names and the PR split. These were reviewed for scope and against the specs. You may replace one with something
simpler that keeps the behavior, and log it as DECISION.

## Implementation outline

Four small PRs, estimated from reading the code at 280 to 450 changed lines without tests and spec text. The estimate is
not a target. The work extends existing paths and adds no subsystem, table, schema version or protocol version. The only
new field on a shared type is one defaulted boolean.

Mechanisms to reuse, not rebuild:

| Need                                                 | Existing mechanism                                                                              |
| ---------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Disable a host's container templates                 | `park_container_templates` (helm store), already used by Adopt                                  |
| Clear recent container setups and the last-used host | `environment_history::forget_container_host`, already used by Adopt                             |
| Recognize an imported entry that is this computer    | `BundleSshHost::collides_with`; `remap_target` already parks a target whose host maps to `None` |
| Durable trust-revoking write                         | `farhelm_common::db::with_full_sync`                                                            |
| Know that a deletion is pending or failed            | `ConnectionManager::is_sealed`, restored at startup before any actor runs                       |
| One text source for Adopt's effects                  | `phase::adopting_resets(kind)`                                                                  |
| Which hosts can hold containers                      | `HostKind::holds_containers`, already exhaustive                                                |
| Name a target's host                                 | the lookup inside `launch_target_label`, extracted and shared                                   |

### PR 1: `01-container-template-disabling` (`pf-025`, `pf-026`)

**`pf-025`, in `crates/farhelm-helm/src/store/config_bundle.rs`**

- `collides_with` is already false for hosts without a recorded identity, and `remap_target` already parks a container
  target on `Place::PodmanHost(0)` when its host maps to `None`.
- In `apply_contents`, collect the source IDs of colliding hosts and pass `imported_template` a host mapping that
  returns `None` for those. Leave the mapping used for checkout overrides alone, since those still belong to the
  inserted row.
- The comment on `imported_template` says a place parks when its host did not travel. Add the stripped-identity case.

**`pf-026`, in `crates/farhelm-helm/src/store/podman.rs`, `store.rs`, `store/environment_history.rs` and
`environment/podman_probe.rs`**

- In `claim_podman_place_with_twin`, define the revocation condition as: the row is an SSH host,
  `host_identity IS NULL`, and the recorded place identity exists and differs from the observed one.
- Evaluate it inside `self.conn.call`, before the transaction opens, because SQLite's sync level cannot change inside a
  transaction. The connection lock makes this race-free. Run the transaction inside `with_full_sync` only when the
  condition holds, so unchanged checks cost no extra sync.
- Call both helpers in the same transaction on both branches that commit a moved claim: the `Owned` replacement and the
  settled twin release. `PlaceClaim::Changed` (containers, images or helpers remain) still commits nothing.
- Hosts with a recorded Farhelm identity, and this computer, keep today's claim behavior.
- In `PodmanPlaces::refresh`, after the result is stored, `drop(refreshing)` explicitly while `_published` is still
  held. The locals otherwise drop in the opposite order, so an invalidation can revoke the permit between the commit and
  the announcement and swallow the feed bump. Say in a comment why the order matters.
- Add no flag and no second `announce()` call. `Refreshing::drop` documents why announcing earlier is wrong, and a flag
  would change about 20 call sites.
- An explicit address edit (`change_ssh_destination`) or Tailscale change (`set_ssh_tailscale`) already deletes the
  unused claim, so neither is seen as a move. No code change there.
- `park_container_templates` and `forget_container_host` both say they run only for an adoption, and the first also logs
  "by a host adoption". Correct all three.

**Fragments.** `releasing/changelog.d/container-templates-stay-with-the-old-machine.md` says that templates on container
hosts without Farhelm are unchanged, which this PR makes false. If that work is still unreleased, edit that fragment.
Check `import-this-machine-as-remote.md` there too.

**Tests**

- An import parks container templates on a self-matching host, and keeps those on every other imported host, including
  one that never had an identity.
- A moved claim on an SSH host with no recorded Farhelm identity parks templates and clears recent setups and the
  last-used host, on both the `Owned` and settled twin branches, at FULL sync.
- An unchanged check stays at NORMAL sync, and a host still holding resources is untouched.
- A moved claim on a host with a recorded Farhelm identity leaves its templates and recent setups alone.
- After the user edits such a host's address, a check that finds another machine leaves its templates and recent setups
  alone.
- A check that moved a claim bumps the feed once when it ends, after its result is stored, in addition to the bump when
  it started (`R-PD32Z`).

**Spec edits:** items 1 to 11 under "Must change".

### PR 2: `02-adopt-warnings-and-template-summaries` (`pf-022`, `pf-023`)

Paths here are under `crates/gui/farhelm-gui/src/` unless they say otherwise.

**`pf-022`, in `hosts/identity/phase.rs`, `hosts/identity/phase/tests.rs`, `hosts/menu.rs`, `hosts/menu/tests.rs` and
`session_pane/unavailable_tests.rs`**

- In `adopting_resets`, build the clause list from `offers_credentials()` and `holds_containers()`. It must read
  correctly after both "This resets its" and "Adopting resets this host's". Suggested texts, subject to the text review:
  - SSH: "permissions to ask, clears its saved credentials and configured outbound tunnels, disables any container
    templates that use it and clears its recent container setups"
  - This computer: "permissions to ask, disables any container templates that use it and clears its recent container
    setups"
  - Sandboxes, containers and unrecognized kinds: unchanged.
- The doc comment on `adopting_resets` lists what Adopt resets. Extend it and cite `R-43XN2` and `R-9E7MH`.
- Hover help is cut at eight lines on a 280 px card (`R-AVV1M`). Check the SSH text as drawn, since the lost part would
  be the end of the warning.
- Extend `adopts_help_says_what_adopting_resets_on_this_kind_of_host`, which `R-NQMYN` cites.
  `session_pane/unavailable_tests.rs` pins the whole notice and changes too.

**`pf-023`, in `environment_ui.rs`, `templates/summary.rs`, `templates/rows.rs`, `templates/dialog.rs`, their tests,
`session_list/environment_tests.rs`, and one comment in `crates/farhelm-helm/src/environment/mod.rs`**

- `target_label` and `target_sentence` say "an unavailable host" when no name is known.
- Extract a private `place_name(target, hosts)` helper from `launch_target_label` and share it with template summaries.
- Add one helper that returns a target's phrase as separate app-word and host-text runs, and make `target_sentence` fold
  over it. That leaves two copies of the phrase instead of adding a third.
- Define the run type in `environment_ui.rs`, and have `summary.rs` map it onto its own `Part`. The settings module owns
  `environment_ui.rs` and has no dependency on templates, so returning the templates type would add a module dependency
  for one enum.
- `summary::parts` takes the current host list. `rows.rs` and `dialog.rs` pass it from the pushed store. In template
  summaries and `target_sentence`, "on an unavailable host" is app words, never host text.
- `target_label` still joins recipe, app words and host name into one string, which the launcher draws as host text.
  That predates this plan (`R-N9C6S`). Leave it.
- Comments: `templates/summary.rs` says a summary never changes with the host list; replace that with the local reason
  only (names are resolved through `environment_ui`, citing `R-48XTJ` and `R-C2J4H`). `target_label` and
  `launch_target_label` say an unnamed place reads `host <id>`; correct both. `LaunchStepNames::at` in
  `environment/mod.rs` compares itself to the launcher's label; end that sentence at `host <id>`. Its behavior does not
  change.

**Queue items.** Remove `review_feedback_queue/container-template-summary-shows-host-number.md` and its `INDEX.md` line.
Narrow `review_feedback_queue/adopt-breaks-templates-and-recents.md` and
`review_feedback_queue/adopt-drops-sessions-without-asking.md`: drop only the remarks that the Adopt texts omit
container templates and recent container setups. Both items stay open for their main issues, so keep their index lines
true. If either has been triaged by the time you run, follow `review_feedback_queue/AGENTS.md`, "Lifecycle", for its
ledger entry.

**Tests:** Adopt help and notice per host kind; exact app-word and host-text runs for a named and an unavailable host;
template rows and dialog use live host names.

**Spec edits:** no rule text changes.

### PR 3: `03-deleting-environment-guards-and-launch-exit` (`pf-074`, `pf-075`)

**`pf-074`, in `crates/farhelm-helm/src/environment/lifecycle.rs`, `manager.rs` and a comment in
`tensorlake/lifecycle.rs`**

- Add one `is_sealed` check in `target()` in `environment/lifecycle.rs`, refusing with a non-retryable `Conflict`.
  `change_with_manager` already calls `target()` before returning `HostBusy`, and `change_locked` calls it first under
  the provisioning lock. So this one check covers the busy case, the locked recheck, HTTP Suspend and Resume,
  Stop-and-suspend and automatic start. The refusal must not carry the host-busy header.
- Refusal text (`R-0GZCQ`), subject to the text review: "This environment is being deleted, so it can't be suspended or
  resumed. If the deletion failed, use Retry in Hosts."
- In `manager.rs`, do not spawn the automatic start when the host is sealed. If an already-scheduled start comes back
  with an error and the host is now sealed, record no start failure and do not retry. Without this, the error arm would
  save the refusal as a failed start.
- A seal reported after `target()` but before the provider call needs no further check. A stopped container has no
  running supervisor that could report a new seal, so an automatic start cannot meet it. A Suspend that overlaps a new
  seal is harmless, because deletion waits for the lock and then proceeds.
- Retry, deletion and background status checks do not use this path. Idle auto-suspend already skips sealed listings.
- Comments:
  - `is_sealed` in `manager.rs`: remove "Suspend and Resume are refused as busy while destruction holds the provisioning
    lock" and "After a failed destruction, an API client can still send either". Keep the rest to local seal and lock
    behavior and cite `R-3B3G0`, `R-JXX48` and `R-GF2WF`.
  - `target` in `lifecycle.rs`: "Only the host kind decides eligibility." becomes "The host kind and the seal decide
    eligibility (R-865W8)."
  - `bounded` in `tensorlake/lifecycle.rs` lists the local refusals. Replace that sentence with: "Refusals that come
    before anything changes are local and answer as before, except Resume on a suspending sandbox, which needs one
    status read first (R-865W8 lists them)."

**`pf-075`, in `crates/farhelm-helm/src/environment/podman.rs`, `Podman::create`,** when the container is not running:

- Podman gave a reason: unchanged ("the container is {status}, not running: {reason}").
- Newly created, no reason: "the container is {status}, not running".
- Already existed: unchanged, including the Resume advice.

**Fragments.** Check `stopped-container-start.md` and `container-start-reason.md`.

**Tests**, in the two changed helm files, `crates/farhelm-helm/src/tensorlake/hosts_tests.rs` and
`crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs`:

- A sealed stopped container is not started, with the deletion pending, failed, and restored after a restart.
- A start scheduled before the seal is refused, records no failure and is not retried.
- Suspend and Resume are refused without the busy header and without provider I/O, both while deletion holds the lock
  and after it failed, for a container and a sandbox.
- An environment whose whole Delete failed without a known seal still accepts Suspend and Resume.
- Grouped Stop-and-suspend reports the refusal as a failed suspend when the seal lands after the last Stop succeeded. A
  host already marked for deletion is still refused at admission with a 409 and nothing is stopped (`R-H0WDZ`,
  `R-85V5V`). Do not loosen admission to reach the first case.
- Retry and status checks still work.
- A new container that exits says nothing about Resume; an existing one still does.

**Spec edits:** items 12 to 17 under "Must change".

### PR 4: `04-build-status-forget-hint-busy-wording` (`pf-076`, `pf-078`)

**`pf-076`, in `RecipeBuilds::place_view` (`crates/farhelm-helm/src/environment/build.rs`), container places.** When
nothing is running and no failure is recorded, set `reason` to the first that applies:

1. "Preparation incomplete" when an image is recorded but no prepared image is.
2. "Build interrupted" when no image is recorded but a build or preparation start is (`build_started_at` or
   `prepare_started_at`). A Rebuild records its images only when both are ready, so a first Rebuild cut off while
   preparing leaves only the preparation start.
3. "Rebuild interrupted" when both images are recorded and either a build start is recorded, or a preparation start is
   recorded while the prepared image is still fresh. Append ". New sessions use the previous image." under the same
   conditions as today's failed-Rebuild text (base supported, host available, prepared image fresh). `ready` does not
   change. This comes before a freshness reason, as a failed Rebuild does.

"New sessions use the previous image" is about the kept image. A launch returns a fresh image before it looks at
leftover helpers, so the 15-minute wait does not apply to it.
`review_feedback_queue/interrupted-container-work-blocks-retries.md`, which describes that wait, stays open.

- **Unsupported base:** emit the same statuses there. In `settings/recipes/places.rs::image_line`, when the base is
  unsupported and the line already shows a `reason`, add `provider.recipe_base_unsupported()` after it, the way an
  unavailable host's reason is added. A line with no `reason` still shows only that message.
- **Launcher order:** in `launcher/view/placement.rs`, read `build.unavailable_reason` before `build.reason`. The
  reverse order contradicts `R-2D97P`, and the new statuses would make that visible.
- **Cleanup note:** in `environment_ui.rs`, "Previous image cleanup is unfinished" becomes "Cleanup from an earlier
  build is unfinished".
- **Comment:** `RecipePlaceView::reason` in farhelm-proto becomes "Build failure, interrupted or incomplete work, or
  artifact freshness. None of these expresses place availability."
- **Known limits,** both still showing the cleanup note: the stale-image case in accepted default 10, and a stop between
  publishing a renewed preparation and clearing its helper, which the line calls a Rebuild.
- The queue item also suggests showing when the build was interrupted. That needs a new field and the TODO does not ask
  for it. Leave it out and say so in the report.

**`pf-078`**

- **Forget hint:** add `#[serde(default)] pub can_verify_new_address: bool` to `ForgetHostOffer`
  (`crates/farhelm-proto/src/environment.rs`). Set it from `claim.is_some()` in
  `crates/farhelm-helm/src/environment/forget_host.rs::offer`, the same condition `hosts.rs::confirm_new_address`
  requires. `hosts/forget.rs` in the GUI adds one sentence, in words only, when it is true.
- **Late-reply test:** in `crates/farhelm-helm/src/environment/forget_host/tests.rs`, replace the endless stall in
  `a_podman_check_in_flight_is_withdrawn_with_the_host` with a gate that signals "reached" and waits for "release".
  After Forget succeeds, release a valid Podman reply, wait for the check to end, and assert that nothing was stored for
  the host. Keep the test's name, which `R-6MRBP` cites.
- **Busy wording:**
  - `crates/farhelm-helm/src/hosts.rs::provision_lock_or_busy`: "This host is busy with another operation, …", rest
    unchanged.
  - `ProvisioningRequestError::Busy`: "This host is busy with another operation, such as a setup, update or uninstall;
    try again after it finishes". Drop its `HostId` payload, which nothing would read any more. That touches the
    constructors in `provisioning/service.rs` and `provisioning/tensorlake_add.rs` and one pattern in
    `provisioning/automatic.rs`.
  - `ProvisioningRequestError::UnknownPlan`: "…has already been used; start the check again".
  - Update the pinned strings in the GUI crate's `hosts/remove/tests.rs`, `hosts/remedies/tests.rs`,
    `hosts/setup/tests.rs`, `hosts/update/tests.rs` and `hosts/uninstall/tests.rs`.
- Two other refusals keep the "probe" wording, one in `provisioning/tensorlake_add.rs` and one in `store.rs`, which also
  shows a host number. Neither the TODO nor the queue item names them. Leave them and mention them in the report.

**Fragments.** Check `forget-gone-container-host.md`.

**Queue items and `TODO.md`.** Remove `review_feedback_queue/interrupted-container-build-says-not-built.md` and
`review_feedback_queue/busy-host-refusals-use-internal-number.md` with their `INDEX.md` lines. This is the last code PR,
so it also removes all eight covered entries from `TODO.md`, by the bold titles quoted above. No remainder is kept, and
no new entry is added.

**Tests**

- Each interrupted state in Settings (`settings/recipe_place_tests.rs`) and the launcher
  (`launcher/environment_view_tests.rs`), with a build date and an edit notice, including a first Rebuild cut off while
  preparing.
- A Rebuild cut off in its build stage and in its preparation stage, over a usable pair, stays ready and says so.
- The unavailable reason wins in the launcher, and an unsupported base shows its own message beside the interrupted
  status.
- The Forget sentence with and without a recorded machine; `ForgetHostOffer` decodes without the new field; the
  tightened late-reply test.

**Spec edits:** items 18 to 22 under "Must change".

### Reference pictures

The cleanup note changes `settings-recipes-places` in light and dark. PR 2's Adopt text probably changes the
identity-mismatch card drawn by `goldens/session_pane.rs`. In each PR that changes a picture, run a full
`scripts/check-gui-goldens.py --update`, look at every changed picture, then run `scripts/gui-goldens.py publish`
(`plans/AGENTS.md`, "Trivial fixes go in the work, not the report"). Never edit a hash in
`crates/gui/farhelm-gui/tests/goldens.txt` by hand.

## Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review of it, at your own model and
effort. Give the reviewer the verbatim TODO entries, the maintainer decisions, the outline, the relevant repository
constraints, the current diff and the proposed departure: what changed, why it is necessary, and which simpler
alternative was ruled out. Signs of such a departure include a new stored field or schema version, a compatibility
layer, a recovery protocol, a mechanism that does the job of an existing one, or a generalization the outline did not
plan. These are examples, not a blacklist. Repeated corrective reviews of the same component also call for reassessing
whether it is needed before another repair round. Do not schedule periodic reviews or send every helper through one.
Reuse an existing review checkpoint that can answer the question.

The reviewer's charter, in full:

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

Name that private findings file, in your scratch directory, in the prompt. A close reuse-versus-duplication call that
planning did not foresee is yours to decide after the reassessment when every option stays within the agreed scope; log
it as DECISION. The reviewer cannot authorize weaker behavior or wider scope.

Give any sub-agent a bounded unit within the outline. A new mechanism the outline does not contain is outside its task:
it leaves that part unimplemented and reports the dependency, with its checks and incomplete work stated honestly.

## PR discipline

- Build a linear stack with the `jjstack` skill, one reviewable PR per commit, in the order above. The bookmarks are:
  - `plan/container-host-and-lifecycle-follow-ups/01-container-template-disabling`
  - `plan/container-host-and-lifecycle-follow-ups/02-adopt-warnings-and-template-summaries`
  - `plan/container-host-and-lifecycle-follow-ups/03-deleting-environment-guards-and-launch-exit`
  - `plan/container-host-and-lifecycle-follow-ups/04-build-status-forget-hint-busy-wording`
- The base is the one set up in `plans/.agents/executing.md`, "Executing one plan", step 6: `main@origin`, or this
  plan's own open PRs on a resume. Never another plan's PRs. Stay on it. Do not rebase onto `main@origin` between PRs,
  because `main` moved, or before delivery. The landing monitor owns that rebase. If `main` moved in a way that affects
  the stack, note it for the report.
- Every PR stays a draft. Never mark one ready and never merge.
- When a PR needs correcting, amend and restructure it, including one an earlier run built. Do not add a correction on
  top, and do not add code in one PR that a later one deletes.
- Before every push of a plan bookmark, do what `plans/.agents/executing.md`, "Executing one plan", step 9 says: confirm
  that the queue line still carries your claim id, and push the records first.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit pages under `website/src/content/docs/` or anything under `scripts/docs-shots/`. The one docs-page
  exception, `custom-agent-contract.md`, does not apply here, since no custom-agent contract changes. The
  `website/CONTRACT.md` edit listed below is routing, not docs prose. You may add a short factual line to
  `website/docs-notes.d/container-host-changes.md` for behavior a docs refresh could miss.
- Commit messages, changelog fragments and validation follow the `AGENTS.md` sections named under "Binding repository
  constraints", as they stand when you run. Several of these changes may amend unreleased work. Those edit the existing
  fragment instead of adding a second entry.
- Fold small, obvious, unambiguous fixes into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not the
  report").

## Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent on `opus` at `high` effort. This is
an explicit demand for that model and effort. Never substitute another, and never replace it with a swarm. Launch the
reviewer natively, or through `scode-harness-shellout` when your harness cannot reach that model. The reviewer runs no
skill and carries this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

"Fresh context" means that it starts with none of your conversation. Its prompt therefore names the repository root (the
root of your checkout, filled in at run time), the commit range or bookmark to review, the findings file in your scratch
directory, and the goal text that applies: the PR's part of the outline, the acceptance criteria and the maintainer
decisions. For the changed tests, also give it the full text of `.agents/test-authoring.md` verbatim (`AGENTS.md`,
"Tests and validation").

Address what it finds before moving on. Finish this review and its fixes before launching the PR's spec-compliance
review, so code fixes do not invalidate that one.

## Decision logging

Log major design decisions in the working log as they happen, each with a scannable DECISION label, the alternatives
considered and the reason. Log above all the ones that could reasonably have gone another way. The maintainer will ask
for them later, and an unlogged decision is a hidden one.

## Unattended fallback

Nobody watches this run. Never ask the maintainer anything in conversation: no direct question, no question or approval
prompt from the harness, no offer of more work, no menu of next steps, and no turn that ends waiting for a confirmation.
This holds whatever a skill or a harness default suggests. A question asked there is answered by nobody and leaves the
plan stalled. Every fork goes one of two ways:

- **Decide it.** Routine implementation forks within the agreed scope are yours. Take the option that best fits this
  plan, its Decisions and the specs, log a consequential one as DECISION, and carry on. Remove machinery the planner
  proposed when the requested behavior and the repository constraints hold without it.
- **Block.** A material scope expansion, a weakened guarantee, an omitted required behavior, or a rule change that needs
  the maintainer and is not listed below needs a fallback already agreed here or the maintainer's decision. A log entry
  or a review finding is not authorization. Finish the independent authorized work first, then block as
  `plans/.agents/executing.md`, "Executing one plan", step 10, describes. A block is the only way a question reaches the
  maintainer. Do not notify about it yourself.

Things the maintainer should know and possible follow-ups go into the report as statements. They are never a reason to
stop, ask or block. If a Decision reduces the scope, remove the excluded code and its checks rather than keeping them as
hidden requirements.

## Done criterion

The goal is reached when every PR in the stack exists as an open draft and has passed its review gate, and the latest
`## Decisions` entry, if there is one, is satisfied. Merging is not part of it. Delivering the report, after the
whole-stack checks of `plans/.agents/executing.md`, "Executing one plan", step 11, is your closing step.

This plan changes user-visible wording, so step 11's single user-facing text review applies, over the whole stack. The
wording suggested in the outline is subject to it. If it changes a text that a rule quotes, keep the rule and the code
in step.

## Spec compliance

The maintainer authorized all spec updates that follow from this plan, so no wording was put to them one rule at a time.
Every edit below is covered by that authorization. Each is marked:

- **maintainer-confirmed**: it changes what a trust rule means, or states a choice or accepted gap among the defaults
  the maintainer accepted (numbered under "Maintainer decisions");
- **routine**: it follows directly from the TODO entries or the settled behavior.

How to use this section:

- Each edit is an explicit step of the PR it is listed under, the PR whose code makes the old rule false.
- The execution-time review is `plans/.agents/executing.md`, "Executing one plan", steps 8 (qualifying PRs) and 11 (the
  whole stack before delivery). PRs 1, 3 and 4 edit spec files and qualify. PR 2 plans no spec edit, so apply step 8's
  screen for code-only PRs to it. Whether a fix needs another review pass is decided by
  `.agents/spec-compliance-review.md`, "Repeating a review".
- Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
  checks.
- A rule change not listed here that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the
  maintainer") is a block. One that does not is made as an ordinary co-change in the PR that needs it.
- The new tests of each PR become `enforced_by` entries of the rules they verify, beside the existing entries.
- History entries for rules that carry a maintainer confirmation record this plan's approval (`R-SMCM7`), dated by the
  planning PR that put this file on `main`.
- Run `python3 -B scripts/spec-for check` before creating or updating each PR (`AGENTS.md`, "Tests and validation").

### Must change

"Summary" is the rule's line under `## Summary`; "detail" is its own section. Text not quoted stays as it is.

**PR 1**

1. **`R-43XN2`**, `CONTRACT/environments-sandbox-sessions.md`. Maintainer-confirmed (default 1).
   - Current summary: "Templates store an immutable recipe name and place apart from host identity; missing recipes or
     non-home Folder recipes are inapplicable, and so are a container host's templates once a new identity is adopted
     for it (a reinstall included), until the user picks a container host again."
   - New summary: "Templates store an immutable recipe name and place apart from host identity; missing recipes or
     non-home Folder recipes are inapplicable. So are a container host's templates after a new identity is adopted for
     it (a reinstall included), after a configuration import strips its identity for matching this computer's (R-CC2S1),
     or after a check finds another machine or user account than the one recorded, at the saved address of an unused SSH
     container host with no recorded Farhelm identity. That lasts until the user picks a container host again, or an
     editor opened earlier saves the old one back (R-TSDZ2)."
   - Current detail, second paragraph: "When the user adopts a new identity for a container host, that host's container
     templates lose their place in the same step: they name no host, stay listed and are refused when applied until the
     user picks a container host for them. A container host without a Farhelm installation has no identity to adopt, so
     its templates keep naming its entry."
   - New detail, replacing that paragraph:

     > A container host's templates lose their place in the cases below. They then name no host, stay listed and are
     > refused when applied until the user picks a container host for them.
     >
     > - The user adopts a new identity for that host. The templates change in the same step.
     > - A configuration import strips an SSH host's recorded identity because it matched this computer's (R-CC2S1).
     >   Every other imported host keeps its templates, including one that never had a recorded identity.
     > - A check finds a different Linux machine or user account than the one recorded, at the saved address of an SSH
     >   container host with no recorded Farhelm identity, while no containers, images or helpers remain there. Changing
     >   the address or the Tailscale setting in Farhelm is the user's own choice and disables nothing (R-T9NMW).
     >
     > Accepted gaps: a host with a recorded Farhelm identity keeps its templates until a new identity is adopted for
     > it, even if another machine answers for Podman there in the meantime. A host with no recorded machine and account
     > has nothing to compare, so its templates stay enabled.

   - History, `spec-lore/HISTORY.md`: one entry for `R-43XN2`, `R-9E7MH`, `R-505C2`, `R-DVF7R` and `R-TSDZ2`. It records
     that hosts without a recorded Farhelm identity are now covered, replacing the rule's former sentence that such a
     host "has no identity to adopt, so its templates keep naming its entry"; that `R-505C2`'s 2026-10-10 decision
     stands and gains this case; that `R-TSDZ2`'s accepted overwrites, confirmed on 2026-10-21 for agent and
     command-line edits, now include this one; and that the maintainer approved it with this plan.
2. **`R-9E7MH`**, `CONTRACT/environments-containers.md`. Maintainer-confirmed (default 1).
   - Current summary: "Recent setups keep the recipe, container host, explicit agent and repository-or-home intent after
     Delete, until a new identity is adopted for that host (R-505C2); applying one creates a fresh environment."
   - New summary: "Recent setups keep the recipe, container host, explicit agent and repository-or-home intent after
     Delete, until a new identity is adopted for that host (R-505C2) or a check finds another machine or user account at
     its saved address, in the case R-43XN2 describes; applying one creates a fresh environment."
   - Current detail, fourth sentence: "Adopting a new identity for a container host removes its recent container setups
     and forgets it as the last container host used (R-505C2)."
   - New detail, replacing it: "Adopting a new identity for a container host removes its recent container setups and
     forgets it as the last container host used (R-505C2). So does a check that disables its templates because the
     machine or user account changed (R-43XN2)."
   - History: in the `R-43XN2` entry.
3. **`R-505C2`**, `CONTRACT/hosts-connection.md`. Maintainer-confirmed (default 1).
   - Current summary: "The New session dialog's default host and recent setups stay tied to the install the user saw;
     they do not follow the entry to a new identity, except that New, once open, keeps its host entry (accepted, in
     detail)."
   - New summary: that text, followed by "An unused SSH container host with no recorded Farhelm identity also loses its
     recent container setups, and its place as the last container host used, when a check finds another machine or
     account than the one recorded at its saved address."
   - Current detail: no text about hosts without a recorded identity.
   - New detail, after the first paragraph: "An SSH container host with no recorded Farhelm identity has its recorded
     machine and account to go by instead. When a check finds a different Linux machine or user account at its saved
     address, while no containers, recipe images or helpers remain there, Farhelm clears its recent container setups and
     forgets it as the last container host used. Changing the address or the Tailscale setting in Farhelm clears neither
     (R-T9NMW). R-43XN2 lists the accepted gaps."
   - History: in the `R-43XN2` entry.
4. **`R-DVF7R`**, `CONTRACT/launcher-flow.md`. Routine: it narrows an accepted gap to match `R-43XN2`.
   - Current summary: "A host that never identified itself is compared by row id alone, so its replacement by another
     identity-less install goes unnoticed (accepted gap)."
   - New summary: "A host that never identified itself is compared by row id alone, so its replacement by another
     identity-less install goes unnoticed (accepted gap), except for the container templates and recent container setups
     of an unused container host (R-43XN2, R-9E7MH)."
   - Current detail, first sentence: "R-8X97J's comparison protects exactly the installs that have a recorded identity."
   - New detail, replacing it: "R-8X97J's comparison protects exactly the installs that have a recorded identity. The
     separate check of a container host's machine and account (R-31EF2) covers only that host's container templates,
     recent container setups and place as the last container host used."
   - History: in the `R-43XN2` entry.
5. **`R-TSDZ2`**, `CONTRACT/templates.md`. Maintainer-confirmed (default 6).
   - Current summary: "GUI saves of launch templates and number-key bindings are last-write-wins against agent and CLI
     edits; the resulting overwrites are accepted (cases in detail)."
   - New summary: "GUI saves of launch templates and number-key bindings are last-write-wins against agent and CLI
     edits, and a template save or Undo also against the helm disabling a container host's templates meanwhile
     (R-43XN2); the resulting overwrites are accepted (cases in detail)."
   - Current detail: "Undo of a delete restores the copy the Templates dialog had loaded rather than the one deleted."
   - New detail, inserted after that sentence: "A template opened in the editor, or deleted, before the helm disabled
     its container host's templates (R-43XN2) can get that host back the same way, from a save or from Undo."
   - History: in the `R-43XN2` entry.
6. **`R-CC2S1`**, `CONTRACT/durability-and-upgrades.md`, detail only. Maintainer-confirmed: an import revokes more.
   - Current, second paragraph: "(an imported SSH host whose identity matches this machine's loses its outbound tunnels
     along with its identity, grants and saved credential choices, R-YQD2C)."
   - New: "(an imported SSH host whose identity matches this machine's loses its outbound tunnels along with its
     identity, grants, saved credential choices and container templates' place, R-YQD2C, R-43XN2)."
   - Current, fourth paragraph: "(an imported SSH host whose identity matches this machine's arrives without its
     identity, permission grants, saved credential choices or outbound tunnels, R-YQD2C)."
   - New: "(an imported SSH host whose identity matches this machine's arrives without its identity, permission grants,
     saved credential choices or outbound tunnels, and container templates pointing at it are disabled; every other
     imported host's templates follow it, including those of a host that never had a recorded identity, R-YQD2C,
     R-43XN2)."
   - Current, later in the fourth paragraph: "that host would keep its permission grants, saved credential choices and
     outbound tunnels."
   - New: "that host would keep its permission grants, saved credential choices, outbound tunnels and enabled container
     templates."
   - History, `spec-lore/HISTORY.md`: one entry.
7. **`R-YQD2C`**, `crates/farhelm-helm/src/store/CONTRACT.md`. Maintainer-confirmed: the module side of `R-CC2S1`.
   - Current summary, in part: "arrives unpinned with its permission grants, credential choices and outbound tunnels
     cleared;"
   - New: "arrives unpinned with its permission grants, credential choices and outbound tunnels cleared and container
     templates pointing at it disabled;"
   - Current detail, in part: "and a container place whose host did not travel points at host 0, which no registry row
     ever has, so it stays inapplicable (R-RHA5A)."
   - New: "and a container place whose host did not travel, or whose SSH host had its identity stripped for matching
     this machine's, points at host 0, which no registry row ever has, so it stays inapplicable (R-RHA5A, R-43XN2).
     Every other imported host's container templates follow it, including a host that never had a recorded identity."
   - History: `spec-lore/crates/farhelm-helm/src/store/HISTORY.md`.
8. **`R-7D4YH`**, same file, detail only. Maintainer-confirmed: it adds a trust-revoking write.
   - Current, in part: "The writes are host removal, forgetting a gone container host with everything recorded there
     (R-S6JK2), identity adoption, every save of an ordinary SSH host's credential choices or outbound tunnels".
   - New: after "identity adoption," insert "a container host check that finds another machine or user account than the
     one recorded, at the saved address of an SSH host without a recorded Farhelm identity, and so replaces or releases
     its unused Podman place claim (which disables its container templates and clears its recent container setups,
     R-43XN2, R-9E7MH),". Releasing a claim because the user edited the address stays at NORMAL.
   - History: `spec-lore/crates/farhelm-helm/src/store/HISTORY.md`.
9. **`R-96VWX`**, `crates/farhelm-helm/src/environment/INTERNALS.md`. Maintainer-confirmed (default 1, its accepted
   gap).
   - Current summary: "A host entry with no containers, image records or helpers can replace its own claim."
   - New summary: "A host entry with no containers, image records or helpers can replace its own claim. On an SSH host
     with no recorded Farhelm identity, replacing it because a check found another machine or account at the saved
     address also disables the host's container templates and clears its recent container setups, at FULL sync
     (R-7D4YH)."
   - Current detail: "Beyond R-H69T6 (a claim that still holds containers, images or helpers stays in place for
     cleanup): for example, after the entry's destination moved."
   - New detail, replacing it:

     > Beyond R-H69T6 (a claim that still holds containers, images or helpers stays in place for cleanup): for example,
     > after the user's SSH configuration sends the same destination to another machine. The claim, the templates, the
     > recent setups and the last-used container host change in one transaction, and the feed is bumped (R-3FF5Q).
     >
     > Editing the entry's address or its Tailscale setting deletes the unused claim, so the next check records a new
     > one and leaves templates and recent setups alone (R-T9NMW).
     >
     > Accepted gap: an entry with no recorded claim, such as one whose claim the verified owner took (R-7X33P), has
     > nothing to compare, so reaching another machine later disables nothing.

10. **`R-B42MP`**, same file. Routine.
    - Current summary: "A settled Podman twin refusal releases the entry's prior unused claim if machine or account
      changed; a provisional collision keeps the old claim while ownership is checked."
    - New summary: "A settled Podman twin refusal releases the entry's prior unused claim if machine or account changed,
      with the same effects as replacing it (R-96VWX); a provisional collision keeps the old claim while ownership is
      checked."
    - Detail: text unchanged. The settled-twin test becomes its `enforced_by`.
11. **`website/CONTRACT.md`**, routing manifest, not a rule. Routine.
    - Current: the `[[docs]]` entry for `website/src/content/docs/docs/using/manage-hosts.mdx` does not list
      `"environments-containers"` in `parts`, although the page describes behavior `R-9E7MH` and `R-S6JK2` govern.
    - New: add `"environments-containers"` to that entry's `parts`.

**PR 2:** no rule text changes. `R-NQMYN` keeps its text, and only its cited test grows.

**PR 3**

12. **`R-3B3G0`**, `CONTRACT/environments-containers.md`. Maintainer-confirmed (default 3).
    - Current summary: "When a container host's Podman reports a container Stopped (reboot, external stop, OOM kill),
      the helm attempts one automatic start, whether or not Farhelm is connected on that host. A start refused because
      the host is busy does not count."
    - New summary: "When a container host's Podman reports a container Stopped (reboot, external stop, OOM kill), the
      helm attempts one automatic start, whether or not Farhelm is connected on that host, unless the helm knows that
      the container is sealed for deletion (R-GF2WF). A start refused because the host is busy does not count."
    - Current detail: no exception for deletion.
    - New detail, as last paragraphs:

      > A container the helm knows is sealed is not started automatically, whether its deletion is in progress or
      > failed, and also after a helm restart once the seal is saved (R-TDR5H). This is checked again under the host
      > lock right before starting, so a start that was already scheduled cannot slip through. Status checks and Retry
      > go on as usual.
      >
      > A container whose seal the helm has not read still starts, which lets the helm read it. Known gap: a failed
      > Delete of a whole container that was not known to be sealed returns it to its ordinary state (R-0Z07M), so if
      > Podman had already stopped it, it can be started once.

    - History, `spec-lore/HISTORY.md`: one entry with `R-GF2WF`.
13. **`R-GF2WF`**, `CONTRACT/environments-sandbox-sessions.md`. Maintainer-confirmed (defaults 2 and 3). This is the
    product home of the refusal for both providers; containers inherit it through `R-ADKGZ`.
    - Current summary: "A sealed sandbox permanently refuses every new session and run from any source, with or without
      a helm (list in detail)."
    - New summary: that text, followed by "Once the helm knows of the seal, it also refuses to Suspend or Resume the
      sandbox."
    - Current detail: lists what the seal refuses, without Suspend or Resume.
    - New detail, appended: "Once the helm knows of the seal, it refuses Suspend and Resume too, whether the deletion is
      in progress or failed, and also after a helm restart once the seal is saved (R-TDR5H). Retry and status checks go
      on. A seal the helm has not read yet blocks neither (R-GEPV5)."
    - History: in the `R-3B3G0` entry.
14. **`R-JXX48`**, `crates/farhelm-helm/src/environment/CONTRACT.md`. Routine: the module side of `R-3B3G0`.
    - Current summary: "From Stopped, ProviderKind::on_stopped permits one automatic start for Podman, whose Stopped
      answer shows that the container host can be used, and requires manual Resume for Tensorlake. A start refused
      because another operation holds the host is not the attempt; the next status check tries again. A failed start
      shows its reason and offers Resume, with no timed retry. Suspended environments never auto-resume."
    - New summary: after its first sentence, insert "An environment the helm knows is sealed (marked for deletion) never
      starts automatically, rechecked under the host's provisioning lock."
    - Current detail, in part: "Podman's `AutoStartOnce` allows one attempt (R-3B3G0)."
    - New detail, inserted after that sentence: "An environment the helm knows is sealed gets none, whether its deletion
      is pending or failed, and also after a helm restart once the seal is saved (R-TDR5H). The lifecycle path checks
      the seal again under the provisioning lock, and a scheduled start refused for it records no failure and is not
      retried."
    - History, `spec-lore/crates/farhelm-helm/src/environment/HISTORY.md`: one entry with `R-865W8`.
15. **`R-865W8`**, same file. Routine: the module side of `R-GF2WF`.
    - Current summary: "Tensorlake refusals before anything changes are local and immediate, except Resume on a
      suspending sandbox, which needs one status read (R-WM8R9); a container host first checks its container over SSH,
      inside the bound."
    - New summary: "A host that is not an environment, that the helm knows is sealed (marked for deletion) or that is
      busy refuses Suspend and Resume locally and at once for every provider, and so does Tensorlake without an account
      key. Resume on a suspending sandbox needs one status read (R-WM8R9), and a container host otherwise first checks
      its container over SSH, inside the bound."
    - Current detail: "Tensorlake's local refusals are a busy host, a host that is not an environment, and no account
      key. Resume on a suspending sandbox is refused after one status read, which can meet the reply bound if Tensorlake
      is slow."
    - New detail, replacing it: "Not being an environment and being known to be sealed are checked before the busy
      refusal, so neither carries the busy header and a waking launch does not retry on them (R-A4G88). The seal is also
      checked under the provisioning lock. Resume on a suspending sandbox is refused after one status read, which can
      meet the reply bound if Tensorlake is slow."
    - History: in the `R-JXX48` entry. It adds to the 2026-12-24 decisions on refusing Resume on a suspending sandbox,
      which stay in force.
16. **`R-WM8R9`**, `crates/farhelm-helm/src/tensorlake/CONTRACT.md`. Routine.
    - Current summary: "Suspend and Resume on a sandbox already at the target state succeed; Resume on a suspending
      sandbox is refused at once with the reason; conflicts are reconciled by reading status."
    - New summary: "Suspend and Resume on a sandbox already at the target state succeed, Resume on a suspending sandbox
      is refused at once with the reason, and conflicts are reconciled by reading status. A sandbox the helm knows is
      sealed refuses both locally before any of this (R-865W8)."
    - History: `spec-lore/crates/farhelm-helm/src/tensorlake/HISTORY.md`, with the same note on the 2026-12-24
      decisions.
17. **`R-MQH4Q`**, `CONTRACT/tensorlake-hosts.md`, summary only; the rule has no detail text. Routine: it records what
    the app and the rule's own cited test already do, and accepted default 2 relies on it.
    - Current summary: "Hosts offers **Suspend** for Tensorlake hosts unless suspended, suspending or resuming (even
      with the supervisor unreachable); **Resume** is in the menu and the suspended row."
    - New summary: "Hosts offers **Suspend** for Tensorlake hosts unless suspended, suspending, resuming or shown as
      being deleted, a failed deletion waiting for Retry included (even with the supervisor unreachable); **Resume** is
      in the menu and the suspended row."
    - History: none, since behavior does not change.

**PR 4**

18. **`R-S6JK2`**, `CONTRACT/environments-containers.md`, detail only. Routine: it states the `pf-078` hint.
    - Current: "The question says which, and that the machine may still exist."
    - New, inserted after that sentence: "When Farhelm recorded the host's machine and account from an earlier
      connection, and so can verify a new address, it also points to changing the address in **Host settings** if the
      machine only moved."
    - History, `spec-lore/HISTORY.md`: one entry with `R-1Q83D`, recording that the maintainer approved both with this
      plan.
19. **`R-1Q83D`**, `CONTRACT/environments-recipes.md`, detail only. Routine.
    - Current: "A container host's warning also shows beside an old-image or failure text."
    - New: "A container host's warning also shows beside an old-image, unfinished-work or failure text."
    - History: in the `R-S6JK2` entry.
20. **`R-Y8CT1`**, `crates/farhelm-helm/src/environment/CONTRACT.md`. Maintainer-confirmed (defaults 4, 5 and 10).
    - Current summary, in part: "keeping a refusal apart from build failure and freshness."
    - New: "keeping a refusal apart from build failure, interrupted or incomplete work, and freshness."
    - Current detail, first sentence: "Keeping the refusal separate lets an unavailable row still explain both its build
      failure and its artifact freshness."
    - New detail, inserted after that sentence: "On a container host with no job and no recorded failure, unfinished
      work is a status of its own: a recorded image that was never prepared is reported as incomplete preparation, a
      recorded build or preparation start without a recorded image as an interrupted build, and a Rebuild cut short over
      a prepared image as an interrupted rebuild, which leaves readiness unchanged. A base that can no longer run there
      does not hide it (R-M56KF). None of them promises that a launch or Rebuild will finish the work, because a retry
      can be refused for a while after an interruption. Accepted: once the prepared image is stale, a Rebuild cut short
      while preparing cannot be told apart from an ordinary renewal, so the stale reason and the pending cleanup show
      instead."
21. **`R-2D97P`**, `CONTRACT/launcher-flow.md`, detail only. Routine.
    - Current: "such as a failed build or an outdated prepared image (R-0YRVA, R-CNX5B), which takes the place of ready
      and builds on first launch."
    - New: "such as a failed build, incomplete preparation, an interrupted build or an outdated prepared image (R-0YRVA,
      R-CNX5B), which takes the place of ready and builds on first launch."
22. **`R-M56KF`**, `CONTRACT/environments-recipes.md`. Routine: the text does not change.
    - Current and planned text: "The list shows a running or interrupted build and pending cleanup for every recipe."
      `pf-076` makes this true for container hosts, whether or not the current base can run there. Do not narrow it: the
      maintainer confirmed that promise on 2026-12-13.
    - Edit: add the new `place_view` and Settings tests to its `enforced_by`.

### Must honor

**Root and global**

- `R-48XTJ`, `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`, `R-QDM1V`: exhaustive host-kind and provider dispatch in the named homes,
  with provider wording in `environment_ui.rs`.
- `R-RVEBF`: claims, templates, recent setups and the last-used host change in one transaction.
- `R-7NVTN`: no new or widened start-up sweep or inter-process lock.
- `R-S6GA7`, `R-CWTPV`: automatic starts and Suspend/Resume stay on server-owned tasks under the host lock.
- `R-R73TB`: the sealed refusal is typed and distinct from a retryable busy one.
- `R-STXSN`, `R-4DGJ9`, `R-F64VS`, `R-SMCM7`: module and product rules state the same `pf-026` scope, change together,
  and record the approval in history.
- `R-KJ5VF`, `R-0GZCQ`, `R-569FE`, `R-BN9KY`, `R-KT45S`, `R-765KA`: shared wording across surfaces, true and actionable
  errors, intact trust boundaries, conservative summaries.

**Host text and GUI**

- `R-07RYQ`, `R-ZTSHZ`, `R-7KPFS`, `R-BHA03`, `R-V21EK`, `R-N9C6S`, `R-95RYK`, `R-TRNS6`: names are separate escaped,
  isolated runs in template summaries and `target_sentence`, and app words there are never host text.
- `R-G5AX6`, `R-45WQF`, `R-SD8RV`, `R-PBV73`, `R-FP9RZ`, `R-G048R`, `R-3YMM2`, `R-6KH77`:
  `<recipe> container on <host>`, using the host's alias or display name, never as a key.
- `R-ZXYFC`, `R-N5DJ6`, `R-66XHN`, `R-7TM3J`, `R-42F0M`, `R-3MAZA`, `R-5D77E`, `R-PQZHY`, `R-H800G`: one shared template
  row and summary path, reading hosts from the pushed store.
- `R-N5PTQ`, `R-82KPV`, `R-94924`, `R-BKGDB`, `R-2DQ0C`, `R-12PKE`, `R-CD1K3`, `R-RHA5A`, `R-5QZ93`, `R-Q6GC6`,
  `R-Q9RWS`, `R-QR5S8`, `R-AZKKN`, `R-A4RH6`, `R-V8Z4G`, `R-YJGJ9`: a parked template stays listed and is refused with
  nothing applied.
- `R-RDBA3`, `R-TY8RF`, `R-Z9S77`: template saves stay last-write-wins, with no concurrency check.
- `R-8X97J`, `R-WF938`, `R-JAC03`, `R-4B1P8`: default host and placement rules are unchanged, and an address edit does
  not evict the default.
- `R-9BKQW`: the **Host settings** pointer is words only.
- `R-MSEN9`, `R-4PAGG`, `R-R6TZG`, `R-CYFE7`, `R-TRBNN`, `R-RAYAX`, `R-45V35`, `R-E05H7`, `R-7G71N`: Forget starts on
  Cancel, stays bound to what it showed, and stays readable by screen readers.
- `R-NFHE1`, `R-4NHYT`: the GUI branches on status and markers, not on the reworded prose.
- `R-08Z5Q`, `R-EQYJ5`, `R-VFSWX`, `R-NBDPZ`, `R-1AZV3`, `R-JPHQX`, `R-9Z36J`, `R-2CZJV`, `R-K8ZS0`: session actions,
  refusal notices and attention rows for deleting hosts stay as they are.
- `R-NQMYN`: its text stays, and its cited test grows with the Adopt wording.
- `R-AVV1M`: the Adopt help fits its eight lines.
- `R-E733N`: launch step names are unchanged.

**Hosts, import and store**

- `R-NEN0F`, `R-NQMYN`, `R-MXNY1`, `R-B3258`, `R-3XSY1`, `R-DRFP1`: Adopt's resets, guards and advice per host kind.
- `R-T9NMW`: an address edit alone changes no template, recent setup or setting.
- `R-JWFRY`, `R-K156Q`, `R-H3RQE`, `R-ZXKT0`, `R-G12EN`, `R-17698`, `R-NJ35R`, `R-X4H7J`, `R-RZVT2`: duplicate refusals,
  confirmed addresses, Remove and Uninstall are unchanged; the Forget hint shows only when a new address can be
  verified.
- `R-GTD84`, `R-5YFKT`, `R-818J3`, `R-D49ES`, `R-YDKKK`, `R-XQSR9`, `R-X423Y`, `R-DRTZS`, `R-JPS6M`, `R-3F6RH`,
  `R-GRY51`, `R-KYHFQ`, `R-F3K7T`: import validation, consent, lock order and bundle format are unchanged.
- `R-ZVRRD`, `R-0MBZD`, `R-GTAAP`, `R-10W5P`: the prior sync level is restored after the write, and first contact and
  ordinary checks stay at NORMAL.
- `R-W79B6`, `R-S5M76`, `R-DJ6DB`: no unannounced data loss, and deletion semantics unchanged.
- `R-H69T6`, `R-EC0HD`, `R-31EF2`, `R-KWVGX`, `R-A4AXM`: a claim still holding resources is never replaced or released,
  and cleanup needs the recorded machine and account.
- `R-A6CS7`, `R-7X33P`, `R-A7PQ3`, `R-6ZS6K`: who may claim a place, and when, is unchanged.
- `R-3FF5Q`, `R-SHJD9`, `R-ZE775`, `R-6XCCZ`, `R-PD32Z`, `R-25TBR`: checks announce their start and end, and one that
  moved a claim bumps the feed.

**Lifecycle and deletion**

- `R-A4G88`, `R-VQZWW`, `R-MQ2SJ`, `R-H7CQF`, `R-6J06Y`, `R-HPPWE`, `R-B4C16`, `R-ETMN8`, `R-0762X`, `R-X9EF2`: only the
  provisioning-lock refusal carries the busy header, and a waking launch ends at once with the reason on any other
  refusal.
- `R-BN33Z`, `R-F4FQM`, `R-H63QD`, `R-7K26T`, `R-RPQZ1`, `R-MQN38`, `R-SQRNA`, `R-H0WDZ`, `R-85V5V`, `R-B2QVC`,
  `R-WC0FH`, `R-G5ZC9`, `R-8SEYK`, `R-XZHA5`, `R-RTG00`, `R-VD530`, `R-5KNES`, `R-43KJ4`, `R-4EN7D`, `R-0404Z`,
  `R-655AB`, `R-AM9XZ`, `R-5A7X4`: reply bounds, tagged outcomes, Stop-and-suspend admission and order, idle suspension
  and live connections.
- `R-CCZG5`, `R-KND66`, `R-QNYE5`, `R-5Y41Z`, `R-N0VYH`, `R-D683N`, `R-JNWNQ`, `R-BNK7N`, `R-DJ308`, `R-W3T7H`,
  `R-HE14H`, `R-VX6TW`, `R-4TF9J`, `R-MJRF6`: ordinary Suspend, Resume and Stop and suspend behave as before.
- `R-C8CWB`, `R-QS05Z`, `R-9D4GG`, `R-9JJ4R`, `R-8KXJG`, `R-ZAA63`, `R-6JWHW`, `R-9WKD8`, `R-5PPA5`, `R-E8182`,
  `R-TKV17`, `R-J8BDP`, `R-SQ5AE`, `R-HH78C`, `R-4S0RT`, `R-TDR5H`, `R-TQ7SN`, `R-3XMAB`, `R-ADKGZ`, `R-NGMQG`,
  `R-1N89H`, `R-QV14R`, `R-5ZTSZ`: seals survive restarts, failed deletions stay visible with Retry, and status checks
  go on.
- `R-GEPV5`, `R-0Z07M`, `R-AJ1SR`, `R-ZSN74`, `R-8ZHNE`, `R-48K13`, `R-TDZ5G`, `R-3575J`: an unread seal stays a known
  gap, and a failed Delete of an unsealed environment leaves it in its ordinary state.
- `R-8HXRD`, `R-Y79SG`, `R-Z0ZFC`, `R-7N8FT`, `R-EKMKD`, `R-4KYSS`, `R-3R5N9`, `R-DMR7M`, `R-SKZ9H`, `R-MBSGY`,
  `R-WP8W5`, `R-C4QBW`, `R-67TBP`: sandbox lifecycle, connection states and setup refusals otherwise unchanged.
- `R-A7P8K`, `R-A5HE0`, `R-7X33P`, `R-6MRBP`, `R-TXBF3`, `R-EKE6Y`: Forget's bound, lock order, recheck and withdrawal
  of late checks.

**Launch, recipes and provisioning**

- `R-RQ73C`, `R-0NTQR`, `R-4WPC7`, `R-S8H3A`, `R-S1AE1`, `R-ESEV3`, `R-0H0EZ`, `R-27AG8`, `R-XNR62`: a failed new
  container is discarded, its message still leads with "Not launched.", and a kept stopped container keeps its Resume
  advice.
- `R-SM6K2`, `R-E8CPJ`: recent setups still carry recipe and place.
- `R-CWJ7Q`, `R-0YRVA`, `R-6ECXQ`, `R-CNX5B`, `R-Y88XN`, `R-M56KF`, `R-7Y32C`, `R-JGP9G`, `R-S3PE0`, `R-88WM4`,
  `R-3PHWN`, `R-C9QCN`, `R-TPV1Z`, `R-JG8M4`, `R-88QNM`, `R-8N111`, `R-MAV0X`, `R-R00XY`: refusals stay apart from build
  state, a working image pair stays ready after an interrupted Rebuild, and an interrupted build shows for every recipe.
- `R-E7GT6`, `R-WNNMX`, `R-3DFT8`, `R-JKZ38`, `R-VSMGA`, `R-VBYPY`, `R-1927H`, `R-P2A7C`, `R-T3ZJC`: Tensorlake's own
  build status is untouched.
- `R-5MTN3`, `R-WVPRC`, `R-NKEZ1`, `R-5S7YT`, `R-BHMV9`, `R-62WE3`: shared types stay single-sourced, with typed
  readiness and `changed_since_built` kept.
- `R-GHG95`: no helm–supervisor wire change, so no protocol bump.
- `R-V1P6N`, `R-AJH9F`, `R-09A25`, `R-FPR86`, `R-320WH`, `R-0YV8G`, `R-HDW0V`, `R-5PK8W`, `R-39HEM`, `R-ZXJSR`: busy
  refusals stay prompt and say to try again, setup plans stay single-use, and a busy host consumes no automatic attempt.
- `R-VZZNA`, `R-M0J81`: an approved agent host removal reads the reworded refusal, and agents never see host numbers as
  names.

### Concern answers

Reassess each against the actual diff.

- `R-3BX7G` (supervisor wire): **no**. `ForgetHostOffer` is helm–GUI HTTP JSON.
- `R-6D400` (terminal and agent host wire): **no**.
- `R-RDJKN` (release site and web): **no**.
- `R-ZM4W8` (persisted state): **yes**. Templates are parked and recent setups cleared in stored rows, with no schema or
  format change. Opened the store CONTRACT, `CONTRACT/durability-and-upgrades.md`,
  `CONTRACT/settings-and-preferences.md` and the environment INTERNALS.
- `R-QMPWJ` (running sessions): **no**.
- `R-C5698` (installer and updater layout): **no**.
- Wire, format or default change: **yes**. One defaulted field on `ForgetHostOffer` and the stored changes above. No
  contract in farhelm-proto changes, because no rule there lists that type's fields. No snapshot fixture pins it.
- What survives a restart: **yes**. Seals restored at startup now also block starts, Suspend and Resume, and interrupted
  builds are described correctly after a restart. Opened the manager and environment CONTRACT and INTERNALS.
- Installer, updater, Mac bundle or release site: **no**.
- Agent-facing CLI or terminal: **yes**, wording only. An agent whose approved host removal meets a busy host reads
  "This host is busy…" instead of the host's number, because `hosts::remove_host_checked` takes the same lock. No
  command, flag or output format changes. Covered by the agent_requests CONTRACT.
- Outbound connection, credential, trust decision or destructive action: **yes**. `pf-025` and `pf-026` revoke trust in
  more cases, `pf-022` discloses more, `pf-074` blocks actions on a deleting environment, and `pf-078` adds a safer
  alternative to Forget without changing its guards. Opened `CONTRACT/security.md`, `CONTRACT/destructive-consent.md`,
  `CONTRACT/environments-containers.md`, `CONTRACT/environments-sandbox-sessions.md`, `CONTRACT/hosts-connection.md` and
  the store CONTRACT.
- Per-harness or per-provider branch outside its homes: **no**.

## Release note

No release note needed.

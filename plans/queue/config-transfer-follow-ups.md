# Configuration transfer follow-ups: quit cleanup, sticky identity refusal, and outcomes that are seen

NOTE: This is the goal for one unattended run, not a design document. The module spec tree stays authoritative over
anything here, except for the rule changes this file lists under "Spec compliance". If this file has a `## Decisions`
section, its latest entry wins over anything in the body it contradicts.

You are the executing agent. You run this plan as `plans/.agents/executing.md`, "Executing one plan", describes, and the
step numbers below are that section's.

## The goal

Finish three follow-ups from plan `config-transfer-is-safe`, as a linear stack of three draft PRs. When they land,
someone running Farhelm sees this:

1. Quitting Farhelm during a configuration export, an import or an import check no longer leaves a private working copy,
   which can hold saved credentials, in Farhelm's data folder.
2. Once Farhelm has seen this machine's own host report a changed or duplicate identity, a failed **Retry** no longer
   lifts the refusal to import. An ordinary outage with no known conflict still allows imports.
3. In **Settings → Export & import**, an export's progress and result appear in the Export card and an import's in the
   Import card, and they scroll into view. A failed export nobody has seen marks **Export & import** in the Settings
   list, and Close, Discard and Save all keep Settings open for it.

Expect roughly 350-500 lines of code outside tests, and more test code than that. Treat this as a sense of scale, not a
target. PR 1 and PR 2 are small. PR 3 carries the risk, because it changes every way out of Settings.

This plan depends on no other plan.

## Before you start

### The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing your working directory (a `.git` file counts as well as a `.git` directory). Your first action
is to confirm that one of its remotes points at `scode/farhelm`, comparing host, owner and name, so that SSH and HTTPS
URLs for it both match. Never try an enclosing checkout after the nearest one fails.

If it is not a checkout of the project, stop there. Write nothing, the log included, and report that the goal has to be
started from a checkout of `scode/farhelm`.

Every project path in this file is relative to the root of the checkout the executing session runs in. Read the state of
that checkout and of `main` yourself when you start: this file records none of it as fact. Function and file names are
what the code used when the plan was written. If one has moved, find it by the role described here.

### Working log and resuming

The working log is this plan's record, `plan/config-transfer-follow-ups`. After you win the claim, run
`cargo xtask records path plan/config-transfer-follow-ups` from the checkout root; the log is `log.md` in the directory
it prints. `plans/.agents/outside-files.md`, "Files outside the repository" and "When records are pushed", govern the
record. Never create a log beside the checkout.

Right after the checkout check and the claim, invoke the `agent-resumeable` skill with that log's path. If the log
already exists, read all of it and resume where the last holder stopped, checking it against GitHub, the open
`plan/config-transfer-follow-ups/*` PRs and the VCS state, and run the resume check of step 7. If it does not exist,
this is a fresh start. Either way you never start over on work that is already pushed.

### Execution mode: no-workhorse

The maintainer chose no-workhorse mode. Nothing you split off from your own work goes to a weaker model or a lower
effort than your own. Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` during this goal. If
galaxy-brain is already active when you start, this is the maintainer's instruction to stop it.

Sub-agents at your own model and effort are fine. Consider them when they are likely to finish the work sooner without
costing quality, such as independent investigations in parallel. Concurrent agents that could conflict may use separate
worktrees or jj workspaces, whose results you merge back. You still own the stack and every PR. Give a sub-agent a
bounded unit within the outline below. A mechanism the outline does not have is outside its task: it leaves that part
unbuilt and says so in its report, with checks and incomplete work stated honestly.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the rule above:

- the resume check (step 7);
- the cold read of a Blocked question (step 10) and of the report (step 11);
- the spec-compliance review (steps 8 and 11);
- the one final user-facing text review (step 11), which runs on the model `.agents/user-facing-text-review.md` fixes
  and no other.

Two more reviews exist to be independent of you: the review gate, at the model and effort demanded below, and scope
reassessment, at your own model and effort. Launch any of these as a native sub-agent, or through
`scode-harness-shellout` when your harness cannot run the needed model natively.

### Resource watchdog

This is mandatory. Start the watchdog right after the resume protocol and before the first delegation, and keep it
running until the plan closes. A full disk or an out-of-memory kill otherwise ends an unattended run with no signal.

Use the Deno script `scripts/watchdog` bundled with the `scode-build-goal` skill. Find that skill's directory at run
time through your harness's skill mechanism, resolve symlinks, and write no watchdog of your own. The script's module
docs describe each subcommand's output.

**What it watches**

- The status file is `farhelm-plan-config-transfer-follow-ups-watchdog.json` in the parent directory of the executing
  checkout, derived as `scode-build-goal`, "Placing the files", derives it. It never goes in the record's directory.
- Pass each of these to `sample` as `--path`: the checkout root, the home directory, the system temporary directory, the
  directory holding the status file, your own scratch directory, and any worktree or build directory you later create on
  another filesystem (restart the sampler with it added).
- The interval is 60 seconds, with the script's default alert levels.

**Delivery**

- **Claude Code:** run `watchdog observe --status <file>` under one Monitor and
  `watchdog sample --status <file> --path <dir>...` under a second, both at the maximum timeout. Arm the observer first,
  then the sampler, then run `check`. Whenever you re-arm or restart either, stop the other and arm both again in that
  order. An expiry notice is routine. A monitor exit is a monitoring failure.
- **Codex:** arm `watchdog observe --status <file> --exit-on-event`, then the sampler, as two separate runs through the
  `skillette-codex-wake-on-exit` mechanism, then run `check` and carry on. The observer exits with status 10 on an event
  or a stale heartbeat. On that callback, acknowledge it and arm a fresh observer. After a `STALE`, also stop the hung
  sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new sampler. Then run `check`
  and act on it. Stop this session's runs only through their handles.
- **Fallback:** when the harness has neither mechanism, or it fails verification, say so in the log, run the sampler as
  a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status file on a
  timer or lengthen the interval. A process-exit notification does not deliver alerts from a sampler that is still
  running. Without `deno` there is no watchdog at all, which counts as a dead monitor: launches pause until it is
  available.

**Verification.** In each session, before arming the real monitors, prove the mechanism on throwaway status files in
your scratch directory with `--interval 5`, run the same way as the real ones. A sampler with `--synthetic-alert` has to
deliver an `ALERT`. A sampler killed through the `pid` in its status file has to be reported as an exit. A sampler with
`--stall-after 2`, watched by its own observer armed first, has to produce `STALE` within two sample intervals of the
sample it missed. Stop the throwaway runs afterwards.

**Acting on it**

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is an instruction to act: launch nothing new,
  remove finished worktrees and build caches this run owns, wait for or stop your delegate most likely responsible, and
  resume launches only once `check` passes. Never free space at another agent's expense. If nothing you own can free
  enough, log the shortage as a blocker and keep launches paused. A disk alert that cannot be cleared is a reason to
  give the claim back, as the paragraphs after step 12 describe.
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses launches until monitoring is back and `check` passes. Stop a hung sampler before starting another, so that two
  never write one status file. A sampler that dies again before writing a sample, or a source still unreadable after a
  restart, is logged as a blocker and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need only a `check`.
- Run `watchdog check --status <file>` before every new workload launch and at natural boundaries: a sub-agent
  returning, a PR finished, a handoff.

**Lifecycle.** Record the monitor handles, status file, watched paths and delivery mechanism in the log, and carry the
watchdog's state in every handoff note. If the status file's heartbeat is still fresh when a session starts, an earlier
session's sampler is running: stop it through the logged handles where that works, otherwise through the `pid` the
status file names, before arming your own. Ignore callbacks from runs this session did not arm. A resumed session runs
`check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop your monitors
when the plan closes (step 12).

## Where the requirements come from

These four sources are kept apart on purpose. A reviewer may challenge the planner's choices, the last group, and you
may drop one that turns out to be unnecessary. Only the maintainer changes the first three.

### The TODO entries, verbatim

From `TODO.md`, "Plan follow-ups":

> - **Clean up private export and import working copies on ordinary Quit.** Track active configuration export, import,
>   and import-inspection working directories in Farhelm's private data folder and remove them on ordinary Quit
>   (matching how partial export files in the chosen folder are cleaned up on quit, so temporary copies holding
>   credentials are never left behind), and add a test verifying that the real quit handler invokes that cleanup. From
>   plan `config-transfer-is-safe`.

> - **Keep refusing configuration imports across failed Retry attempts after a local identity conflict.** Once Farhelm
>   has observed this machine's local host report a changed or duplicate identity, keep refusing configuration imports
>   across failed **Retry** attempts until this machine's local host connects again or the conflict is resolved, while
>   still allowing imports during an ordinary offline outage with no known identity conflict. From plan
>   `config-transfer-is-safe`.

> - **Keep export outcomes inside the Export card and block every Settings close route over an unseen export failure.**
>   In Settings → Export & import, place export progress and results inside the Export card (and import's inside the
>   Import card) and scroll them into view when they change. Mark Export & import in the Settings list on an unseen
>   export failure (treating an error hidden behind the unsaved-changes prompt or scrolled out of view as unseen), and
>   make every route out of Settings—Close, Discard, and Save—reveal an unseen export failure before closing while
>   applying Save or Discard to other Settings edits independently. Closes
>   `review_feedback_queue/export-result-below-fold.md`. From plan `config-transfer-is-safe`.

### Decisions the maintainer made

Do not silently reverse any of these.

- The mode is no-workhorse, and the review gate is one Opus agent at high effort.
- The maintainer authorized every spec update that follows from this plan. That covers the edits listed under "Must
  change". It does not cover an unlisted rule change that needs the maintainer.
- The work needs no release note. Each PR still leaves the changelog fragment `AGENTS.md`, "Changelog fragments", asks
  for.
- The maintainer accepted these defaults as proposed:
  1. **The remembered conflict ends when Farhelm restarts.** An import while this machine's host is still unreachable is
     allowed then, as it is today. Keeping it would need a database column and would block offline imports across
     restarts, and the TODO entry says nothing about restarts.
  2. **A different identity reported from another protocol version refuses nothing.** That is today's behavior, and
     `R-NEN0F` says such a report only keeps automatic updates away. The current import rules overstate this, and the
     new texts correct them.
  3. **Removing the other entry of a duplicate does not lift the refusal by itself.** This machine's host still has to
     connect, or have its new identity adopted. It still reports an identity other than the recorded one, so an SSH host
     in the file could be this machine and go unrecognized.
  4. **Tracking the private working copies is a small type of its own**, separate from the similar one for downloads.
  5. **After a closing Save, a user who has moved on is not pulled to the failure.** Settings stays open, the mark
     stays, and the next Close shows it.
  6. **Only export failures get the new guard.** A failed import check still shows only on its own page. The TODO entry
     names only exports.
  7. **If an export started under the unsaved-changes question is still out when Discard is pressed**, today's behavior
     stays: Settings waits, and a failure shows its page with the drafts kept.
  8. **A failed export covered by an agent approval card counts as unseen**, and importing a configuration does not
     clear it. Both follow from the entry's "treating an error hidden … as unseen".

### Binding repository constraints

- No start-up sweep, lock file or ownership marker for what a crash or force-quit leaves behind (`R-7NVTN`, `R-CH45P`).
- Quit cleanup runs on the main thread inside GPUI's quit budget and never panics (`R-345Y1`, `R-PYF94`).
- No comparison, `matches!` or wildcard arm over harnesses or providers in shared code (`AGENTS.md`, "Code rules"). Keep
  `HostKind::config_bundle_role()` (`R-48XTJ`).
- Tests never change their own process's environment.
- `.agents/test-authoring.md` applies to every test change, and its full text goes verbatim to the reviewer. Run the
  sleep checker on changed Rust tests (`AGENTS.md`, "Tests and validation").
- The live install, frozen material and other agents' processes are off-limits (`AGENTS.md`).

### Choices the planner proposed

Everything under "Implementation outline" and in the PR sections that the three groups above do not require is a planner
choice, with its reason beside it. The planner had a scope review and two spec-compliance passes run on drafts of it.

## Implementation outline

No new subsystem, schema, wire format or dependency. Each part extends something that exists:

- **Quit cleanup** extends the desktop app's existing quit handler, next to the cleanup of native downloads and of
  partial export files. It adds one small process-wide registry behind the helper that already creates every bundle
  working directory. That registry has the same shape as `NativeStaging` in `crates/farhelm-helm/src/downloads.rs` and
  repeats roughly 35-40 lines of it. Sharing the instance would make bundle work wait on a Downloads publication, which
  holds that lock during file operations on the user's drive. Sharing the type would need an escape hatch for that lock
  and changes to `downloads.rs` and its tests, to save about 25 lines. `ExportStaging` is in another crate and tracks
  files.
- **The sticky refusal** adds one in-memory field to the host actor's existing status, set and cleared where that status
  is already published. The existing import guard asks it instead of the current state.
- **Export & import** splits the existing outcome line in two, and reuses the existing section mark, close checks and
  scrolling. The one new mechanism is a paint observer that says whether the failure line was really visible. The
  existing visibility helper follows only focusable controls, and the button can be visible while the line under it is
  cut off, so it cannot answer that.

What drives the cost is the promise in PR 3 that no way of closing Settings hides an unseen failed export, combined with
Discard now being able to leave Settings open.

## Scope reassessment

Before implementing a substantial departure from the outline, have a fresh-context sub-agent at your own model and
effort review it with the charter below. Give it the TODO entries, the maintainer's decisions, the outline, the current
diff and the proposed departure: what changed, why it is necessary, and which simpler alternative was ruled out. A new
parser, registry, recovery protocol or compatibility layer can signal such a departure. So can a new mechanism that does
the job of an existing one, or a generalization the outline did not plan. These are examples, not a blacklist. Repeated
corrective reviews of the same component also call for reassessing whether it is needed before another repair round.
Reuse a review checkpoint that can already answer the question, and do not schedule periodic reassessments.

The charter, in full:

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
it as DECISION. A reviewer cannot authorize weaker behavior or a wider scope.

## PR discipline

- Build a linear stack with the `jjstack` skill, one commit, bookmark and PR per change. Bookmarks are
  `plan/config-transfer-follow-ups/<nn>-<short-name>`, as named in each PR section below.
- The base is the one step 6 sets up: `main@origin`, or this plan's own open PRs when resuming, never another plan's
  PRs. Once it is set, stay on it. Never rebase onto `main@origin` between PRs or before delivery. If `main` moves in a
  way that affects the stack, note it for the report and carry on; the landing monitor does the one careful rebase.
- PRs are drafts. Never mark one ready and never merge.
- Do not create churn. When an earlier PR of this plan needs correcting, restructure that PR instead of correcting it on
  top, including PRs an earlier run built.
- Before every push of a plan bookmark, follow step 9: check that the spec review still holds, confirm that the queue
  line still carries your claim id, and push the records first.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and the check entries of
  `.agents/validation.md` that apply, as they stand when you run.
- Never edit `plans/`. Plan state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one exception for docs pages,
  `custom-agent-contract.md`, does not come up here, because no custom agent command changes. The docs note in PR 2 is
  under `website/docs-notes.d/`, which is allowed.
- Slow builds and tests run where the maintainer's settings say (step 8).

## Review gate

Before you finish any PR, one fresh-context agent reviews its changes. This is an explicit demand for the model `opus`
at `high` effort: a single agent, not a swarm, and never another model or effort in its place. "Fresh context" means it
starts with none of your conversation, which is what makes the review independent.

It runs no skill, so its prompt carries this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also gives the checkout's root, the commit range to review, the file in your scratch directory the findings
go to, this file with its Decisions, and the full text of `.agents/test-authoring.md`. The reviewer has no other
context.

Address what it finds before moving on. Finish this gate and its fixes before launching the PR's spec-compliance review,
so that code fixes do not invalidate that one. A finding is not authorization to widen the scope. If Opus at high effort
cannot be reached, carry on with work that does not depend on the review and try again. If that is all that is left,
block.

## The stack

### PR 1: `plan/config-transfer-follow-ups/01-quit-cleanup-bundle-scratch`

Covers the first TODO entry. Today `scratch_dir` in `crates/farhelm-helm/src/store/config_bundle.rs` makes a temporary
directory that nothing tracks. It is the only helper that makes one, called by `export_config_bundle_as` and
`load_bundle`. The quit handler in `crates/farhelm-desktop/src/lib.rs` is an inline closure with no test, and it does
not clean these up.

**In `crates/farhelm-helm/src/store/config_bundle.rs`:**

- Add `ConfigBundleStaging(Mutex<Option<Vec<Weak<tempfile::TempDir>>>>)` and one process-wide static.
- `create(parent)` works under the lock, recovering a poisoned one. It refuses with "Farhelm is quitting" once closed,
  drops dead weak entries, creates `.config-bundle-*` in `parent`, and records it before returning an `Arc<TempDir>`.
  Pass `.permissions(Permissions::from_mode(0o700))` to `tempfile::Builder`, as `downloads.rs` does, in place of the
  later `set_permissions`.
- `cleanup()` takes the list, which closes admission, then removes each live directory. It ignores `NotFound` and logs
  other errors.
- `scratch_dir` goes through the static, so export, inspection and import are all covered. An internal variant takes a
  registry, for unit tests.
- Export `cleanup_config_bundle_scratch()` through `crates/farhelm-helm/src/lib.rs`, beside `cleanup_native_downloads`.
- Fix the comments this makes stale. The module docs' last paragraph becomes: "The scratch directories live beside
  `helm.db` in the private state directory. R-JVDBW says when they are removed." `scratch_dir`'s says: "removed on drop,
  or by [`cleanup_config_bundle_scratch`] on Quit".

**In `crates/farhelm-desktop/src/lib.rs`:**

- Extract the inline closure into `desktop_on_quit(quit_socket, helm_shutdown, quit_frame) -> Box<dyn FnOnce()>`, which
  `run()` uses directly.
- Keep the order: retire the second-launch socket on Linux, request helm shutdown, clean up downloads, clean up bundle
  scratch (new), clean up partial exports, flush the window frame.
- Cite `R-TV26A`, `R-JVDBW` and `R-NVVVC` beside `R-BX66A` in the comment. Do not restate the store's contract there.

**Tests:**

- Unit tests with a registry of their own. An export directory and a load directory are removed while their `Arc`s are
  still held, which is what a quit that skips destructors looks like. Creation after cleanup is refused. A second
  cleanup does nothing.
- One desktop test in a child process, following `desktop_loopback_client_ignores_an_ambient_proxy`, because closing the
  static is permanent. Start a real embedded helm and check that export and inspection work. Call the real
  `desktop_on_quit` with a **separate** `HelmShutdown`, so that the embedded helm keeps running. Then check that:
  - the separate shutdown fired and the frame was flushed;
  - the helm still answers an unrelated request;
  - export and inspection now fail with the fixed HTTP 500 text. The internal "Farhelm is quitting" reason stays in the
    log (`R-TD045`), so do not look for it in the response.

**Specs and changelog:**

- Change `R-JVDBW` and `R-TV26A` as listed under "Must change", with the new tests in `enforced_by`. The desktop quit
  test goes on both.
- `crates/farhelm-helm/CONTRACT.md` is already over its size budget with an allowance. Extend that allowance's reason to
  name `R-TV26A`'s quit duty and correct the amount it states. Do the same for the amount in its summary allowance if
  the edit makes it false.
- Extend `releasing/changelog.d/quit-during-config-export.md`. If it has shipped by then, add a new fragment instead.
  That goes for the fragments in PR 2 and PR 3 too.

### PR 2: `plan/config-transfer-follow-ups/02-sticky-local-identity-conflict`

Covers the second TODO entry. Today `outdated_local_identity` in `crates/farhelm-helm/src/config_routes.rs` reads only
the host's current state, so a Retry's `Connecting` and `Unreachable` lift the refusal. Its docstring describes that as
intended, so it changes with the code.

**In `crates/farhelm-helm/src/manager.rs`:**

- Add `unresolved_identity_conflict: Option<String>` to `ActorStatus`: the _recorded_ identity that a mismatch or
  duplicate was observed against. It is in memory only, with no schema change.
- Set and clear it in `publish_refresh`'s existing `send_modify`, after the hold and overtaken checks:
  - `IdentityMismatch { recorded, .. }` sets it to `recorded`;
  - `Duplicate` sets it to the row's recorded identity, when there is one;
  - `Connected` clears it;
  - every other state leaves it alone. That includes `VersionSkew { identity_unexpected: true }`, on purpose
    (`R-NEN0F`).
- `RefusalPublication` gains `recorded_identity: Option<String>`. The `Duplicate` arm publishes through
  `publish_refresh` directly, as the version-skew arm does, and fills it from `row.host_identity`. `set_refusal` and the
  skew arm pass `None`. Neither function gains a parameter.
- `adopt` clears it in its `send_modify`, **before** the early return for a retired actor, because the store has already
  replaced the identity.
- `carry_host_status` copies it when the entry UUID and kind match, the row is not `reconfigured`, and **the remembered
  identity equals `replacement.row.host_identity`**. Do not compare the two rows' identities: `record_first_contact`
  writes the database without updating `ActorHandle.row`, so the old handle can still hold `None` and the conflict would
  be lost. Its docstring names the carried conflict and this reason.
- Extract the handle lookup and entry checks of `state_for_registry_row` into a private `actor_for_registry_row`, used
  by it and by the new method.
- Add `has_unresolved_identity_conflict_for_row(&HostRow) -> bool`: true when the row has a recorded identity and the
  remembered conflict equals it. It needs no fallback on the current state, because outside a hold only
  `publish_refresh` publishes a mismatch or a duplicate, and it records the conflict in the same update.
- Removing the other entry of a duplicate clears nothing.

**In `crates/farhelm-helm/src/config_routes.rs`:** `outdated_local_identity` asks the new method. Rewrite its docstring,
citing `R-CC2S1` and `R-YQD2C` rather than restating them.

**Stale comments.** Three comments say that this machine's host reports, or is known to report, another identity than
the recorded one. Each becomes "this machine's own host having an unresolved identity conflict", fitted to its sentence:

- `crates/farhelm-helm/src/store/config_bundle.rs`, module docs, the `extra_blockers` list;
- `crates/farhelm-helm/src/config_routes.rs`, `live_blockers`;
- `crates/farhelm-proto/src/gui_api/config_bundle.rs`, `LocalHostUnidentified`. This is a comment only; the type does
  not change.

**Tests** (in `config_routes_tests.rs`, or in `manager.rs` where a retired actor is needed):

- Mismatch, supervisor down, Retry, `Unreachable`: inspection and import still refuse with `LocalHostUnidentified` and
  replace nothing. Once the host connects under its recorded identity, both work.
- Mismatch, supervisor down, then adopt **while the mismatch is still shown**, then `Unreachable`: both work. `adopt`
  refuses any other state (`NotAwaitingAdoption`), so it cannot come after the failed Retry.
- Duplicate, supervisor down, Retry, `Unreachable`: both still refuse. Remove the other entry and press Retry with the
  supervisor still down: both still refuse. Once the host connects, both work.
- A local host that started with no recorded identity learns one, meets a conflict, retires and is revived by Retry into
  `Unreachable`: still refused.
- A local host on another protocol version that reports another identity does not start the refusal.
- `an_import_goes_through_while_this_machine_is_only_unreachable` keeps passing.

**Specs, docs note and changelog:**

- Change `R-CC2S1`, `R-YQD2C` and `R-818J3` as listed under "Must change", with the new tests in `enforced_by`.
- Add dated history entries in `spec-lore/HISTORY.md` (for `R-CC2S1` and `R-818J3`) and
  `spec-lore/crates/farhelm-helm/src/store/HISTORY.md` (for `R-YQD2C`): "The import refusal over this machine's changed
  or duplicate identity now outlasts a failed Retry and ends only when the host connects or its new identity is adopted.
  It does not outlast a restart. A report from a host on another protocol version does not start it (R-NEN0F). The
  maintainer authorized the change with the plan. Source: plan `config-transfer-follow-ups`." (`R-SMCM7`)
- In `website/docs-notes.d/import-needs-this-machine-known.md`, add one sentence saying that a failed Retry does not
  lift the refusal.
- Extend `releasing/changelog.d/import-waits-for-this-machine.md`.

### PR 3: `plan/config-transfer-follow-ups/03-export-card-outcomes-and-close-guard`

Covers the third TODO entry, and is the plan's last code PR. Today `Transfer::render` draws one shared `status_line`
below the Import card, and only `ask_to_close` looks at an unseen failure, and only at a refused page Save. The files
are under `crates/gui/farhelm-gui/src/settings/`, plus `settings.rs` beside that directory.

**Outcomes in their cards (`transfer.rs`):**

- Split `OUTCOME_ID` into `EXPORT_OUTCOME_ID` and `IMPORT_OUTCOME_ID`, and `outcome` into an export and an import one.
  Draw each line, and its progress text, in its own card under its button. Remove the shared line.
- `panel_failed`, `not_utf8` and `not_connected` report to the card that started the work.
- Starting an import resets only the import's outcome. The export's line and `unseen_export_failure` stay.
- When either line changes, scroll it into view, but only while Export & import is shown and search is inactive.
  Generalize `show_import_outcome` to `show_transfer_outcome(Control)` over the existing `CloseScroll`. Scrolling moves
  no focus.
  - An export's line also needs Settings to be the top layer.
  - An import's line keeps today's condition, with no layer check. An import can be refused while its own question is
    still open, and the reason has to be in view after **Cancel** (`R-818J3`).
- `settled` names the Export button for an export and the Import button for an inspection or import. Update its comment,
  citing `R-FCTN5`.

**The unseen export failure (`settings.rs`, `editing.rs`, `frame.rs`, `custom_agents.rs`):**

- Add `unseen_export_failure: bool` to `SettingsDialog`, separate from `unseen_refusal`. The two can exist together,
  they count as seen under different conditions, and their words differ.
- Every export failure sets it. Only these clear it:
  - a new export starting, which also replaces the line;
  - the failure line painted wholly inside the page's visible area (or its top, if it is taller than that area), with
    nothing drawn over it, while Export & import is shown, search is inactive, Settings is the top layer, and no closing
    Save is running.
- An import does not clear it. `configuration_replaced` drops `unseen_refusal` because it drops that refusal's page, but
  Export & import and its export line stay.
- Measure the line with a `canvas` paint observer. Defer the update out of paint, since a notify there is dropped
  (`R-6A4K7`).
- An agent approval card is drawn over Settings but is not a layer (`R-YNWCW`, `R-0FVHQ`), so the top-layer check misses
  it. Give the line a hitbox, and ask `layers::pointer_covers` after the frame, when the deferred update runs.
- The closing-Save condition matters. The question closes when **Save** is pressed, so the page underneath is uncovered
  while the saves run. Without the condition the mark could clear and Settings could close before anyone read the error.
- The section row shows the existing `!` for either kind of failure. For Export & import the accessible state is "export
  failed", and the help is "An export on the Export & import page failed. Open it to see why." Clicking the marked row
  also scrolls to the failure. Schedule that scroll after `show`, which clears pending scrolls.
- `show_unseen_export_failure` shows the page, leaves search, and scrolls to the Export button with the line under it.

**Every way out of Settings (`editing.rs`):**

- **Close and Escape (`ask_to_close`).** After the existing check for a refused page Save, and before the question or
  the close, an unseen export failure shows its page and Settings stays open. With both present, each close shows one.
- **Discard.** The existing order stands: a new or changed draft is shown first, and work still out is waited for.
  Otherwise, with an unseen export failure, discard the listed drafts and show the failure instead of closing.
- **Save (`finish_loop`).** The existing order stands: missed hosts first, then the checks for remaining edits, work
  still out and leftover Deletes, then `finish_close`'s check for a newer dialog (`R-56SP9`). When one of those keeps
  Settings open, it alone decides what is shown, and the failure waits for a later close. If they would let Settings
  close but an export failure is unseen, stay open with the saves applied. Show the failure only if the user has not
  moved on since the loop's latest close press (`focus::has_moved_on`). If they have, leave their page, search and focus
  alone. The mark stays, and the next Close shows the failure.
- `finish_loop` needs no branch for a refused page Save. `unseen_refusal` is set only for a loop that a page's own Save
  started, and a closing Save cannot finish with one set.

**Discarding while Settings stays open.** Discard used to rely on the dialog going away. Add `discard_all_edits`, called
only from the Discard branch above, where every current draft is already known to be an approved one. It acts only on
`self.edits(cx)`, the drafts the question listed. An editor with no unsaved edits, or a recipe whose Delete is out,
stays open with its confirmation or its work (`R-NS0X3`, `R-H6N07`). For the listed drafts:

- forms use `Edit::discard`;
- a custom agent editor restores its saved values in place, and keeps its own Delete confirmation;
- `Recipes` and `Credentials` get a quiet `discard_editor` that drops the open editor without moving focus to their
  hidden pages;
- `key_conflict` is reset, as `discard_page` does.

`TensorlakeKey::discard` also closes its own open question:
`if matches!(self.check, KeyCheckStep::Asking(_)) { self.set_check(KeyCheckStep::None, cx); }`. Without it the key would
go while its question stayed and kept both key forms locked. Keep the condition: `set_check` also writes the check both
key forms share, so an unconditional reset could release the other form's question.

**Manifests:**

- In `custom_agents/CONTRACT.md`, `implements_rules = ["R-G9KB0", "R-07RYQ"]`. That module draws custom agent names,
  which are host text, including in the hover help this PR edits.
- The Settings `INTERNALS.md` is close to its 20 KB budget, and the `R-6EQWQ` detail alone is likely to take it over.
  Add this allowance to `CONTRACT.md` beside it only if the file ends up over budget, because `scripts/spec-for check`
  refuses an allowance that is not needed:

  ```toml
  [[allowance]]
  file = "INTERNALS.md"
  kind = "size"
  reason = "what counts as seeing a failed export, and how each close route treats it (R-6EQWQ), took the file just past the 20 KB budget; one reviewable promise per rule, not folded to fit"
  ```

**Tests** (mostly in `transfer_tests.rs`):

- Progress and results appear in their own card. With credentials included, export progress and failure are wholly
  visible at the default and `720×560` window sizes.
- An import refused under its own question: after **Cancel** at `720×560`, the reason is wholly visible. Extend
  `a_refusal_before_any_change_keeps_drafts_and_records_the_reason` or add a test.
- A failure on another page, or behind search, marks the row and moves nothing. Close shows it, and the next Close
  closes.
- A failure behind the unsaved-changes question stays unseen, including when Export & import is the page underneath.
  After **Keep editing** with the line below the fold, it stays marked until it is scrolled into view.
- A failure painted under an approval card stays marked, and a Close pressed then keeps Settings open. Once the card is
  answered and the line is uncovered, the mark goes.
- A failure nobody has seen survives a completed import: the row is still marked, and Close shows the failure.
  `a_successful_import_takes_an_unseen_refusals_mark_away` stays as it is for page Saves.
- **Discard** drops a form draft, a new custom agent, and an open recipe or credential editor that also has an
  unanswered Delete confirmation. Settings stays open on the failure, and the next Close closes without asking.
- **Discard** while an unrelated recipe's Delete is out keeps that recipe's editor and edits. An unedited editor keeps
  its unanswered Delete confirmation.
- **Discard** with an open Tensorlake key question drops the key and the question, and unlocks both key forms.
- **Save** applies the other edits and stays open on the failure. The next Close closes.
- **Save** with both a credential replacement that missed hosts and an unseen failed export: Settings stays on the
  Credentials overview, and a later close shows the export failure.
- **Save**, then moving to another section or to search before it finishes: the edits are saved, Settings stays open,
  nothing is pulled away, the mark remains, and the next Close shows the failure.
- A refused page Save and a failed export, both unseen: two closes show one each.
- Update existing uses of `OUTCOME_ID`, and `a_failed_export_that_stops_a_close_is_scrolled_into_view` for the Export
  button.
- Run `scripts/check-gui-goldens.py`. The idle page should not change. If a rendered golden scene changes on purpose,
  update it as `plans/AGENTS.md`, "Trivial fixes go in the work, not the report", describes.

**Specs, cleanup and changelog:**

- Change `R-5YFKT`, `R-NS0X3`, `R-MBG7X`, `R-2805S`, `R-FCTN5` and `R-6EQWQ` as listed under "Must change", with the new
  tests in `enforced_by`.
- Add one dated entry in `spec-lore/HISTORY.md`: "(R-5YFKT, R-NS0X3, R-MBG7X, R-2805S): a failed export that nobody has
  seen keeps Settings open, whether the user closes, discards or saves; the other edits are still discarded or saved.
  Until then only a failure met by a waiting close was shown, and it could be missed. A notice outside Settings was
  considered and left out, because Settings already waits for a running export. Failed import checks keep their old
  behavior. Because Discard can now leave Settings open, R-2805S says which open questions go with the discarded edits.
  Source: plan `config-transfer-follow-ups`, following the review of plan `config-transfer-is-safe`."
- Extend `releasing/changelog.d/import-returns-to-its-page.md`, or add a fragment if the entry reads better on its own.
- Do the TODO and review-queue cleanup below.

**User-facing text.** This PR changes in-app wording, so the stack gets the final text review of step 11. Ask it to
judge Discard's hover help, "Close Settings without saving your changes", which is not the whole story when an unseen
failed export keeps Settings open.

### TODO and review-queue cleanup

The last code PR, which is PR 3, removes all three TODO entries this plan covers, whole, with whatever plan reference
they carry by then:

- "Clean up private export and import working copies on ordinary Quit."
- "Keep refusing configuration imports across failed Retry attempts after a local identity conflict."
- "Keep export outcomes inside the Export card and block every Settings close route over an unseen export failure."

PR 3 also fixes the queued review finding, so it deletes `review_feedback_queue/export-result-below-fold.md` and its
entry in `review_feedback_queue/INDEX.md`. If what you build leaves part of that finding open, narrow the item instead.
The same goes for any other queued item a PR of this plan turns out to fix: the PR that fixes it removes or narrows it.
Read `review_feedback_queue/AGENTS.md` first. Add no TODO entries; leftovers go in the report.

## Acceptance criteria

1. On ordinary Quit, the private working directories of an export, an import and an import inspection still running are
   removed, and new ones are refused. A test goes through the real quit handler and fails if it stops calling the
   cleanup.
2. After this machine's host has been seen with a changed or duplicate identity, inspection reports the blocker and an
   import is refused through any number of failed Retries, until the host connects or its new identity is adopted. An
   outage with no conflict seen since Farhelm started still allows an import.
3. Export progress and results are in the Export card and import's in the Import card, wholly visible when they change
   with nothing over the page.
4. A failed export stays marked in the Settings list until its line has really been in view or a new export starts.
   Until then Close, Escape, Discard and Save all leave Settings open, with Save's and Discard's effect on the other
   edits applied.
5. Every edit under "Must change" is in the PR named for it, and `python3 -B scripts/spec-for check` passes on each PR.
6. The three TODO entries and the queued review finding are gone.

## Decision logging

Log major design decisions in the working log as they happen, each labelled DECISION, with the alternatives considered.
That matters most for one that could reasonably have gone the other way. The maintainer will ask for them later, and an
unlogged decision is effectively a hidden one.

## When something is not settled

Nobody watches this run. A question asked in conversation is one nobody answers, so you never ask the maintainer
anything there: no direct question, no harness question tool, no approval or plan-mode prompt, no optional offer or menu
of next steps closing a turn, and no turn that ends waiting for a confirmation. That holds whatever a skill or a harness
default suggests. `plans/AGENTS.md`, "Unattended means no questions", is the rule.

Every fork goes one of two ways:

- **You decide it.** Routine implementation forks within the agreed scope are yours. Take the option that best fits this
  plan, its Decisions and the specs, log it as DECISION, and carry on. You may drop planner-proposed machinery that
  turns out to be unnecessary, as long as the TODO entries, the maintainer's decisions and the repository constraints
  still hold.
- **It is a block.** A material scope expansion, a weakened guarantee, an omitted required behavior, or a rule change
  that needs the maintainer and is not listed below needs a decision only the maintainer can make. Finish the
  independent authorized work, then block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. A
  review finding or a decision log is not authorization. Do not notify about a block; the landing monitor picks it up.

Things the maintainer should know, optional ideas and possible follow-ups go into the report as statements. A small,
obvious fix goes into the owning PR instead (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

If a Decisions entry reduces the scope, rewrite what this file still asks for and remove the excluded code and its
checks, rather than keeping them as hidden requirements.

## Done criterion

The goal is reached when every PR of the stack exists as an open draft and has passed its review gate, and the latest
Decisions entry, if there is one, is satisfied. Merging is not part of it.

Delivering the report is your closing step after that, with the whole-stack spec-compliance review and the user-facing
text review before it (step 11). The report tells the maintainer about the limits this plan keeps on purpose: a crash or
force-quit can still leave a private copy behind, a restart forgets the identity conflict, and a different identity seen
on another protocol version refuses nothing.

## Spec compliance

`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, check the stack against this section. All three PRs
edit spec files, so each gets the step-8 review before the push that first carries the edit.
`.agents/spec-compliance-review.md`, "Repeating a review", decides whether any pass is repeated.

A rule change this section does not list is a block if it meets `.agents/spec-compliance-review.md`, "Rules that need
the maintainer". Any other unlisted edit is made in this work as that file says. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment or unaffected runtime checks.

### Must change

Each edit is a step of the PR named with it. The maintainer authorized all of them along with the plan.
"Maintainer-confirmed" marks the two trust rules, whose change of meaning needed the maintainer and rests on that
authorization and on the accepted defaults 1 to 3. "Routine" marks edits that follow directly from the TODO entries and
the accepted defaults.

**1. `R-JVDBW`, `crates/farhelm-helm/src/store/INTERNALS.md` (PR 1). Routine.**

- Current summary: "Configuration export holds the live connection only for `VACUUM INTO`; bundle copies live in private
  scratch directories beside `helm.db`, removed when the operation ends and never swept at start-up."
- New summary: "Configuration export holds the live connection only for `VACUUM INTO`; bundle copies live in private
  scratch directories beside `helm.db`, removed when the operation ends or on ordinary Quit (which refuses new ones),
  and never swept at start-up."
- Current detail: "and are removed when the operation ends. A crash can leave one behind; only an explicit export or
  import creates them, so no start-up sweep is added (R-CH45P, R-7NVTN)."
- New detail: "and are removed when the operation ends. Ordinary Quit can skip destructors, so the app's quit path
  removes the active ones, for an export, an import or an import's inspection, and refuses new ones (R-NVVVC). A crash
  or force-quit can still leave one behind; only an explicit export or import creates them, so no start-up sweep or lock
  is added (R-CH45P, R-7NVTN)."

**2. `R-TV26A`, `crates/farhelm-helm/CONTRACT.md` (PR 1). Routine.**

- Current: says nothing about Quit. The summary ends: "bundle bodies are capped at 64 MiB."
- New summary ending: "bundle bodies are capped at 64 MiB; the embedding app's quit path must remove the private copies
  of a transfer still running (detail)."
- Detail, new last paragraph: "A hard exit runs no destructors, so the app embedding the helm calls
  `cleanup_config_bundle_scratch` when it quits. That removes the private copies of an export, inspection or import
  still running, which may hold credentials, and refuses new ones (R-JVDBW, R-NVVVC)."

**3. `R-CC2S1`, `CONTRACT/durability-and-upgrades.md` (PR 2). Maintainer-confirmed: a trust rule, made stricter.**

- Current summary ends: "and while Farhelm knows that this host's identity no longer matches the recorded one."
- New summary ending: "and, once Farhelm since it started has found this host, on the same protocol version, with a
  changed identity (R-NEN0F) or one that another entry holds (R-JWFRY), until it connects again or its new identity is
  adopted, failed Retries included (detail)."
- Current detail: "It is also refused, and says so, until this machine's own host has connected to this Farhelm once,
  and while Farhelm knows that this host's supervisor reports a different identity than the recorded one."
- New detail: "It is also refused, and says so, until this machine's own host has connected to this Farhelm once. The
  same goes once Farhelm, since it started, has found on the same protocol version that this host's supervisor reports a
  different identity than the recorded one (R-NEN0F), or one that another entry holds (R-JWFRY). Neither a failed Retry
  nor removing the other entry lifts that refusal, only this host connecting again or the user adopting its new
  identity. On another protocol version the reported identity is unconfirmed and refuses nothing (R-NEN0F). An ordinary
  outage with no such conflict found since Farhelm started still allows an import, also after a restart while this host
  stays unreachable."
- The sentences after it ("This machine's entry in Hosts says what it needs; …") stay.

**4. `R-YQD2C`, `crates/farhelm-helm/src/store/CONTRACT.md` (PR 2). Maintainer-confirmed: a trust rule, made stricter.**

- Current summary ends: "or this machine's own identity not being recorded or being known to differ from what its
  supervisor reports block it (detail)."
- New summary ending: "or this machine's own identity not being recorded or having an unresolved conflict seen in this
  helm run on the same protocol version (changed or duplicate, failed Retries included) block it (detail)."
- Current detail: "It also refuses while this machine's own row has no recorded identity, or while the helm knows that
  its supervisor reports a different one (R-NEN0F, R-K156Q), because an SSH host in the bundle that is this same machine
  could then not be recognized and would keep its trust (R-CC2S1)."
- New detail: "It also refuses while this machine's own row has no recorded identity, or once this helm run has frozen
  its host as an identity mismatch or a duplicate (R-NEN0F, R-K156Q), until that host connects again or its new identity
  is adopted, because an SSH host in the bundle that is this same machine could then not be recognized and would keep
  its trust (R-CC2S1). A failed Retry, a revived actor or removing the other entry of a duplicate does not lift that
  refusal. On another protocol version the reported identity is unconfirmed and refuses nothing (R-NEN0F). The conflict
  is remembered in memory only, so a helm restarted while the host stays unreachable allows an import, as in any
  ordinary outage."

**5. `R-818J3`, `CONTRACT/settings-and-preferences.md` (PR 2). Routine.**

- Current summary ends: "or this machine's own host never having connected to this Farhelm or being known to report a
  different identity (R-CC2S1), withholds the confirming answer."
- New summary ending: "or this machine's own host never having connected to this Farhelm or having an unresolved
  identity conflict (R-CC2S1), withholds the confirming answer."
- Current detail: "This machine's own host never having connected to this Farhelm, or being known to report a different
  identity (R-CC2S1), may need Take over or another step in Hosts. It clears once that host connects, also while the
  question is open, but …"
- New detail: "This machine's own host never having connected to this Farhelm, or having an unresolved identity conflict
  (R-CC2S1), may need Take over or another step in Hosts. It clears once that host connects or its new identity is
  adopted, also while the question is open, but …"

**6. `R-5YFKT`, `CONTRACT/settings-and-preferences.md` (PR 3). Routine.**

- Current: says nothing about where progress and results appear, or about a failed export nobody has seen.
- Summary, add before "A destination or file chosen after": "Each card shows its own progress and results, and a failed
  export nobody has seen marks the page in the section list and keeps Settings open (R-NS0X3, R-MBG7X)."
- Detail, add before `Why:`: "An export's progress and result appear in the Export card under its button, an import's in
  the Import card under its own, and each scrolls into view when it changes while the page is on screen with nothing
  over it (the import's also under its own question). A failed export counts as seen only once its line has been in view
  with nothing over it: not on another page, under search results, behind a question or an approval card, or scrolled
  out of view. Until then, or until a new export starts, Export & import is marked in the section list, and no way of
  closing Settings closes it."

**7. `R-NS0X3`, `CONTRACT/settings-and-preferences.md` (PR 3). Routine.**

- Current summary ends: "(page shown, a failed page Save that is shown first, and the exception for a recipe being
  deleted, in detail)."
- New summary ending: "(page shown, an unseen failed page Save or export that is shown first, Discard staying open for
  an unseen failed export, and the exception for a recipe being deleted, in detail)."
- Current detail: "One thing comes before the question: when a page's Save was refused after the user moved on, its form
  kept no unsaved edit and the page has not been on screen since, a close shows that page with its error instead of
  asking or closing. The next close goes on as usual."
- New detail: "Two failures come before the question: a page's Save refused after the user moved on, when its form kept
  no unsaved edit and the page has not been on screen since, and a failed export nobody has seen (R-5YFKT). A close
  shows that page with its error instead of asking or closing, one failure per close. Once they have been seen, the next
  close goes on as usual."
- Detail, add after the sentence about **Discard** and an export still out: "If an export failed unseen by the time
  **Discard** is pressed, with no such work out and no draft new or changed since the question opened (R-7HPJ6), the
  listed edits are discarded and Settings stays open on that failure."

**8. `R-MBG7X`, `CONTRACT/settings-and-preferences.md` (PR 3). Routine.**

- Current summary: "A saving close sends saves one at a time; the first failure, a credential replacement that missed
  hosts while closing, two different unsaved Tensorlake keys, or a Tensorlake key whose save has to ask first (R-QAZZH)
  keep Settings open (details)."
- New summary: "A saving close sends saves one at a time; the first failure, a credential replacement that missed hosts
  while closing, two different unsaved Tensorlake keys, a Tensorlake key whose save has to ask first (R-QAZZH), or a
  failed export nobody has seen keep Settings open (details)."
- Current detail: names no failed export.
- Detail, add before "The close does not resume by itself.": "A failed export nobody has seen (R-5YFKT) keeps it open
  once the saves are done, and they stand. Settings then shows that failure, unless something else named here or in
  R-56SP9 keeps it open first, or the user moved on since the close was last asked for (R-V4P1S). The page, search and
  focus then stay as that leaves them, and a later close shows it."

**9. `R-2805S`, `CONTRACT/keyboard-focus.md` (PR 3). Routine.**

- Current summary ends: "(Settings Save and configuration import exceptions in detail)."
- New summary ending: "(Settings unsaved-changes and configuration import exceptions in detail)."
- Current detail: "… away when the save starts (**Keep editing** leaves it open), and a configuration import that may
  have replaced the configuration takes every such footer confirmation away with its form (R-5YFKT)."
- New detail: "… away when the save starts (**Keep editing** leaves it open). Choosing **Discard** in one closes a
  discarded recipe or credential editor together with its unanswered Delete confirmation, and drops a Tensorlake key's
  open question with the key (R-MBG7X), also when Settings stays open for a failed export (R-NS0X3). A custom agent's
  editor then stays, with its confirmation, because it is a page of its own. A configuration import that may have
  replaced the configuration takes every such footer confirmation away with its form (R-5YFKT)."

**10. `R-FCTN5`, `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (PR 3, detail only). Routine.**

- Current: "and a failed export or inspection on Export & import reveals the Import button from there, with the outcome
  line under it."
- New: "and on Export & import a failed export reveals the Export button from there and a failed inspection the Import
  button, each with its card's outcome line under it."

**11. `R-6EQWQ`, `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (PR 3). Routine.**

- Current summary: "A page Save refused after the user moved on moves no page, search or focus unless a waiting close
  shows it. If its form is clean, the unseen page is marked and a close shows it first."
- New summary: "A page Save refused after the user moved on, or an export that fails out of view, moves no page, search
  or focus unless a close shows it. A clean form's refusal and a failed export mark their page until seen, and a close
  shows them first (what counts as seen, and Discard and Save for exports, in detail)."
- Detail: replace "This rule covers page Saves only; which page" with "For a page Save, which page".
- Detail: replace "Drawing the page takes the mark away, and so does an import." with "Drawing the page takes a refused
  page Save's mark away, and so does an import."
- Detail, add at the end: "A failed export is remembered apart from a refused page Save, so neither hides the other.
  Drawing its page is not enough to clear it: the failure line has to be painted wholly inside the page's visible area
  (its top, when it is taller), with Export & import shown, no search results, other layer or approval card over it
  (R-YNWCW), and no closing Save running. A new export, which replaces the line, clears it too. A configuration import
  does not, because the line stays on the page. Close and Escape, Discard after dropping the listed edits, and a closing
  Save once its saves are done all stay open for it. They scroll to it as R-FCTN5 says, except that a closing Save
  leaves it for a later close when something else keeps Settings open first (R-MBG7X, R-56SP9) or the user has moved on
  (R-V4P1S, R-51X61)."

**Manifests, not rules.** Routine: the allowance reason in `crates/farhelm-helm/CONTRACT.md` (PR 1); `R-07RYQ` in
`implements_rules` of `crates/gui/farhelm-gui/src/settings/custom_agents/CONTRACT.md` (PR 3); the `size` allowance in
`crates/gui/farhelm-gui/src/settings/CONTRACT.md` if it is needed (PR 3).

### Must honor

- **Root `INTERNALS.md`:** clean up on the quit path (`R-NVVVC`); add no sweep, lock or marker (`R-7NVTN`, `R-CH45P`);
  exhaustive kind dispatch (`R-48XTJ`); import stays router-owned (`R-S6GA7`, `R-CWTPV`); what a supervisor reports
  gains no wider authority (`R-KT45S`); HTTP statuses stay chosen case by case (`R-R73TB`); product and module rules
  change together, with their history (`R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`); read the persisted-state contracts
  (`R-ZM4W8`).
- **`CONTRACT/global.md`:** every failure is surfaced, one behind an approval card included (`R-0GZCQ`); all ways of
  closing agree (`R-KJ5VF`); non-UTF-8 paths are refused by name (`R-039HR`); secrets, trust and evidence (`R-BN9KY`,
  `R-569FE`, `R-0T985`); Quit leaves the supervisor and sessions alone (`R-Y06B7`, `R-D81RN`, `R-GQR9N`); a failed
  removal is logged, with no recovery machinery (`R-DCCV6`); summaries stay compatible with their detail (`R-765KA`).
- **`CONTRACT/durability-and-upgrades.md`:** never risk `helm.db` (`R-5CAC5`); no machinery for exactly timed crashes
  (`R-XJFA6`).
- **`CONTRACT/settings-and-preferences.md`:** `R-NR1D5`, `R-7HPJ6`, `R-56SP9`, `R-T2QB1`, `R-EV4ZQ`, `R-2KR14`,
  `R-4YYYY`, `R-JAXZF`, `R-V4FJX`, `R-32JTB`. In particular, Close and Discard still wait for work that is out, and
  Discard touches only listed, approved drafts.
- **`CONTRACT/destructive-consent.md`:** the import question, its digest and its pre-change refusals (`R-D49ES`,
  `R-HXPNJ`, `R-MSEN9`); closing still waits for the Skip session confirmations save, and a refusal keeps Settings open
  (`R-1PRZX`).
- **`CONTRACT/security.md`:** private scratch directories and fixed refusal texts (`R-GTD84`, `R-2CQ24`, `R-Y02XN`);
  escaped host text (`R-07RYQ`); the Tensorlake key stays out of replies and logs (`R-XYM7C`); only the app's own
  credential reaches the routes (`R-HPHZ9`, `R-PDQWA`).
- **`CONTRACT/attachments.md`:** Quit is prompt and still cleans up interrupted work (`R-WP6AH`, `R-ZBSXP`).
- **`CONTRACT/keyboard-focus.md`:** nothing is pulled away after moving on (`R-V4P1S`, `R-8E0C9`, `R-1AA63`, `R-DJG9G`,
  `R-GF2M4`); roles, names and announcements (`R-R6TZG`, `R-AMCX3`); focus and Tab in the dialog and its questions
  (`R-4PAGG`, `R-YNKQ8`, `R-DK175`, `R-FSJA7`, `R-1Q5TH`, `R-K8WN2`, `R-KR9GC`, `R-W4PPP`, `R-A06TZ`).
- **`CONTRACT/desktop-chrome-and-ui.md`:** minimum window size (`R-A373P`); help beside the list (`R-4J7VJ`, `R-NPQ44`,
  `R-QTZK0`, `R-01W00`); an unseen failure does not block Quit, and the window frame is still saved (`R-W8J6F`,
  `R-PQG7D`).
- **`CONTRACT/hosts-connection.md`:** changed and duplicate identities, with a different identity on another protocol
  version only keeping automatic updates away (`R-NEN0F`, `R-JWFRY`, `R-NQMYN`); ownership (`R-T95MM`, `R-QPEP8`); the
  last failure and the local host's remedy (`R-FNM4N`, `R-8E43S`).
- **Other product parts:** `R-39HEM` (automatic updates); `R-G9KB0`, `R-F15FJ` (helm connection); `R-H6N07` (recipe
  drafts); `R-4G1V6`, `R-87W6Z`, `R-JTP60`, `R-1TKV9` (credentials); `R-QAZZH` (Tensorlake key); `R-75NAZ`, `R-FN3SH`
  (alert settings).
- **`crates/INTERNALS.md`:** `R-C3KTG`, `R-07KG1`, `R-9ET1B`, `R-PYF94`, `R-FXRS8`, `R-WKWRY`.
- **`crates/farhelm-desktop`:** `R-SY6RS`, `R-RAW9Z`, `R-9ZXFW`, `R-345Y1`, `R-RHD38`, `R-SQDGV`, `R-EFNDQ`.
- **`crates/farhelm-helm`:** `R-97TAW`, `R-TPNGF`, `R-DRTZS`, `R-3FF5Q`; store `R-YDKKK`, `R-XQSR9`, `R-7D4YH`,
  `R-WK3VG`, `R-3F6RH`, `R-GBCK3`; credentials `R-TD045`, `R-GNCXH`; manager `R-AGKEP`, `R-2K0SM`, `R-B3258`, `R-3XSY1`,
  `R-SKZ9H`, `R-K156Q`, `R-VHDXM`, `R-VDBMV`, `R-NGYDM`, `R-VW8VG`, `R-JPS6M`, `R-W3F3H`, `R-PHTF0`, `R-S5F87`,
  `R-VW8GB`, `R-Y54PP`, `R-FMHRZ`, `R-DG7E9`, `R-H7FQC`, `R-E8182`, `R-PM4WD`.
- **Client and protocol:** `R-BX66A`, `R-EKDXV`, `R-NBRS5`, `R-X423Y`.
- **GUI internals:** `R-1CA9Z`, `R-T2TN6`, `R-4K6V3`, `R-8MRC4`, `R-G645K`, `R-6A4K7`, `R-SAMRN`, `R-RQX27`, `R-VE9DD`,
  `R-T7BJX`.
- **GUI Settings:** `R-4ZHP5`, `R-4EZSC`, `R-YBFYG`, `R-2JC9M`, `R-JT9J7`, `R-6Z0H7`; recipes and credentials `R-TTVXZ`,
  `R-80DKA`, `R-JS8ZS`, `R-PEX44`, `R-C5M7F`, `R-FJKDA`.
- **GUI components:** `R-7KPFS`, `R-BHA03`, `R-95RYK`, `R-NJES0`, `R-XWXS5`, `R-ZXHK1`, `R-GN61V`, `R-KNSJK`, `R-4QMTF`.
- **GUI focus:** `R-J71VR`, `R-XBPQ5`, `R-V4D20`, `R-895Y0`, `R-RW94D`, `R-4XB1H`, `R-MGT79`, `R-8GH0R`.
- **GUI layers:** `R-3G09N`, `R-X7RG1`, `R-DBKX9`, `R-KB711`, `R-D2GV0`, `R-F4JWS`, `R-8EQFY`; approval cards draw over
  Settings and are not a layer (`R-YNWCW`, `R-0FVHQ`, `R-GZTRS`).
- **GUI prompt:** `R-2JEE1`, `R-CYFE7`, `R-4S1GB`, `R-GYPW2`, `R-PT006`, `R-70PPJ`, `R-QBE86`, `R-0G28N`, `R-45WFZ`.
- **GUI store:** `R-51X61`, `R-PFA82`, `R-1ASHS`, `R-67WK1`, `R-68T9A`, `R-J76YW`, `R-6HJWY`, `R-7P3DR`, `R-XTSRJ`.

### Planning checklist of concerns

- **Supervisor wire (`R-3BX7G`), terminal or agent host (`R-6D400`), release site and fetches (`R-RDJKN`), older
  sessions (`R-QMPWJ`), installer or bundle layout (`R-C5698`):** no.
- **Persisted state (`R-ZM4W8`), and what survives a restart:** yes, narrowly. Scratch directories in the state
  directory go on ordinary Quit. No schema, bundle format or default changes. The conflict memory ends with the process.
  Contracts opened: store CONTRACT and INTERNALS, `durability-and-upgrades`, `settings-and-preferences`, `R-NVVVC`,
  `R-7NVTN`, `R-BX66A`, `R-SY6RS`, `R-345Y1`.
- **Wire, protocol or snapshot formats; agent CLI or terminal output:** no. The `farhelm-proto` edit is a comment.
- **Connections, credentials, trust or destructive actions:** yes. The work tightens credential cleanup and the import
  trust guard, and adds no connection or destructive action. Contracts opened: `security`, `destructive-consent`,
  `hosts-connection`, `R-CC2S1`, `R-YQD2C`, `R-TV26A`.
- **Per-harness or per-provider branches:** no.
- **Co-change:** `cleanup_config_bundle_scratch` is a new public item of `farhelm-helm`, and a contract changes with it:
  `R-TV26A` gives the embedding app the duty to call it. `R-JVDBW` alone would not do, because it is in the store's
  INTERNALS, which routing does not show to someone editing the desktop app.

## Release note

No release note needed.

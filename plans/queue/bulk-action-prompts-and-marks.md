# Bulk confirmation wording, kept marks, lost-status Replace prompts and named sandboxes in bulk Delete

These are instructions for the session that executes this plan, unattended, under `plans/AGENTS.md` and
`plans/.agents/executing.md`. The slug is `bulk-action-prompts-and-marks`. If this plan has a `## Decisions` section,
its latest entry wins over anything here that it contradicts.

## Goal

Three small follow-ups to Farhelm's confirmation prompts, all in the desktop app's GUI. Nothing changes in the wire
protocol, a database, the supervisor or the helm.

- **Prompts read as whole sentences (TODO A).** Every row of the bulk Delete, Stop, Restart/Replace, and Stop and
  suspend questions says in a complete sentence what happens to that session. The top bar's Restart question and the
  interrupted session card's Replace question no longer end in a colon with nothing after it.
- **Skipped sessions stay marked (TODO B).** A session that bulk Restart/Replace skips because it changed while waiting
  its turn keeps its selection mark, so the user can try it again.
- **Lost-status Replace asks, and bulk Delete names what it destroys (TODO C).** Replace asks before acting on a session
  whose status Farhelm has permanently lost, even with **Skip session confirmations** on. The bulk Delete question, its
  confirm button and the help on the greyed-out bulk buttons name sandboxes or containers specifically.

### Acceptance criteria

1. Every bulk consequence, for every action and every session state, is a complete statement that ends in a period, with
   no trailing colon and no question. None says that a failed directly integrated agent "has ended", that a failed
   session "never started", or that an ended agent is being stopped.
2. The top bar's Restart question says what Restart stops, that the conversation resumes and that terminal tabs stay
   open. The interrupted card's Replace question ends in a period. Prompts that print the quoted session title on the
   next line keep their colon.
3. A Restart/Replace row skipped at its turn because it changed while waiting keeps its mark, in batches that asked and
   batches that did not. Completed, failed and busy rows, and rows held back by a host change, still clear with the
   batch. Selection changes the user makes while the batch runs are preserved.
4. With confirmations skipped, single-session Replace asks on a permanently lost status from the row menu, the top bar
   and the interrupted card, and bulk Restart/Replace asks once when it would replace such a session. Restart never asks
   because of an unknown status, and a session merely waiting for its first status never forces a question.
5. With confirmations on, bulk Restart/Replace still leaves out a lost-status session it would have to replace, with its
   line pointing to that session's own Replace.
6. The setting's help names a permanently lost status for both deleting and replacing.
7. When a bulk Delete destroys whole sandboxes or containers, its title, confirm button and button help name exactly
   those, singular or plural, counting each host once. A connected environment is never named as destroyed outright. The
   words follow live when a session drops out, and wrap without clipping in a small window.
8. The help on the greyed-out bulk buttons names what is being deleted, and says so when a deletion has failed, pointing
   to Hosts to retry, instead of claiming it is still running.
9. The rule, manifest and history edits under "Must change" are in the PRs named there, and the TODO and review-queue
   cleanup under "TODO and review-queue cleanup" is done.

## Before any work

### Checkout

The project is the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj workspace
containing the session's working directory (a `.git` file counts as well as a directory). Confirm first that one of its
remotes points at `scode/farhelm`, compared by host, owner and name, whether the URL is SSH or HTTPS. Never try an
enclosing checkout after the nearest one fails. If it is not the project, stop before the resume protocol, write nothing
(the log included), and report that the goal has to be started from a checkout of the project. Every project path in
this file is relative to the root of the checkout the executing session runs in.

### Working log and resuming

The working log is `log.md` in the plan's record, `plan/bulk-action-prompts-and-marks`. After claiming the plan, find
its directory with `cargo xtask records path plan/bulk-action-prompts-and-marks`, and follow
`plans/.agents/outside-files.md`, "Files outside the repository" and "When records are pushed". Never create a log
beside the checkout.

Right after the checkout check, invoke the `agent-resumeable` skill with that log's resolved path. If the log already
holds entries, or the plan has open `plan/bulk-action-prompts-and-marks/*` PRs, this is a resume: read the whole log,
check it against GitHub and version control, and carry on from there rather than starting over
(`plans/.agents/executing.md`, "Executing one plan", steps 5 to 7). Otherwise it is a fresh start.

### Dependencies

`bulk-delete-fixed-warnings.md` and `failed-agent-delete-replace-words.md` have already landed on `main`, so no queue
`(after ...)` dependency is needed. Both edited the same functions and rules, so build on what they left:

- `bulk-delete-fixed-warnings.md` pins a fixed warning band above the rows of bulk Delete and bulk Stop, starts bulk
  Delete on Cancel whenever a sandbox or container session is listed, and adds per-provider wording to
  `crates/gui/farhelm-gui/src/environment_ui.rs`.
- `failed-agent-delete-replace-words.md` removes "has ended" from the Delete and Replace wording of a failed directly
  integrated agent, in `delete::consequence`, `replace::replaced_program` and `R-5939G`.

The symbols, test names and current rule texts in this file were read while planning, before both had landed. Read the
code and rules as they stand on your base. Where a quoted text has moved on, keep what the other change added and make
the same change of meaning. If that needs a design decision, it is a block.

## Execution mode: no-workhorse

The maintainer chose this mode.

- Send no unit of your own decomposition to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this
  file is the maintainer's explicit instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner without
  costing quality. Concurrent agents that might conflict can work in separate worktrees or jj workspaces, placed per
  `AGENTS.md`, "Agent scratch space", whose results you merge back. You own the stack and every PR.
- Give sub-agents bounded units within the implementation outline. A new mechanism the outline does not have is outside
  their task: they leave that part unbuilt and report it, with checks and incomplete work stated honestly.
- These sub-agents are exempt from the rules above, because `plans/AGENTS.md`, "Sub-agents this file requires", demands
  them. Launch each the way that section says:
  - the resume check;
  - the cold read of a Blocked question, and the cold read of the report;
  - the spec-compliance review;
  - the final user-facing text review, which is fixed to its own named model.
- The review gate below keeps the model and effort it demands. Scope reassessment runs at your own model and effort.
- A sub-agent whose model is not available natively is launched through the `scode-harness-shellout` skill.

## Resource watchdog

Start the watchdog right after the resume protocol and before the first delegation, and keep it running until the plan
closes. This is mandatory: a full disk or an out-of-memory kill ends an unattended run with no signal. Use the Deno
script `scripts/watchdog` bundled with the `scode-build-goal` skill. Resolve its real path (symlinks followed) from the
skill's directory at run time, and write no watchdog of your own.

- **Status file.** `farhelm-plan-bulk-action-prompts-and-marks-watchdog.json` in the parent directory of the executing
  checkout, derived as `scode-build-goal`, "Placing the files", derives it. Never put it in the record's directory
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- **What it watches.** Pass each of these to `sample` as `--path`: the checkout's root, the home directory, the system
  temporary directory, the directory holding the status file, your own scratch directory, and any worktree or build
  directory you later create on another filesystem (restart the sampler with it added). Sample every 60 seconds, at the
  script's default alert levels. It reports a shortage once, again each time another quarter is lost, and once on
  recovery.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every printed line is a notification, and a quiet sample prints nothing. The observer prints `STALE` once the status
  file is two intervals old. Whenever either is re-armed or restarted, stop the other and arm both again, observer
  first, then run `check`. An expiry notice is routine. A monitor exit is a monitoring failure.
- **Codex.** Through the `skillette-codex-wake-on-exit` mechanism (load `skillette` and follow that entry), arm
  `watchdog observe --status <file> --exit-on-event` and then the sampler, as two separate runs, then run `check` and
  keep working. The sampler never exits on purpose, so its run wakes you only if it dies. The observer exits with status
  10 on the first new event or stale heartbeat. On that callback, acknowledge it and arm a fresh observer. After a
  `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a
  new one. Then run `check` and act. Stop only your own runs, through their handles. Callbacks arrive when a turn ends
  and only in an interactive session with a connected client, so a `codex exec` session uses the fallback.
- **Fallback.** If the harness has neither mechanism, or verification fails, say so in the log, run the sampler as a
  plain background process, and rely on `check` before launches and at natural boundaries. Do not poll the status file
  on a timer, lengthen the interval, or treat a process-exit notification as delivering alerts from a sampler that still
  runs. Without `deno` there is no watchdog, which counts as a dead monitor: launches pause until it is installed.
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in your scratch directory with `--interval 5`, run the same way as the real ones: a sampler with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two intervals
  of the sample it missed. Stop the throwaway runs afterwards.
- **Acting on it.**
  - On a shortage (`ALERT`, `WORSE`, or `check` reporting a resource short), act: launch no new delegates, remove
    finished worktrees and build caches this run owns, wait for or stop the delegate most likely responsible, and resume
    launches only once `check` passes. If nothing this run owns frees enough, record it in the log as a blocker and keep
    launches paused. Never clean up another agent's files or processes (`AGENTS.md`, "Sharing the machine with other
    agents").
  - On a monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable
    source), pause new launches until monitoring is restored and `check` passes. Stop a hung sampler before starting
    another, so that two never write one status file. If a sampler dies again before writing a sample, or a source stays
    unreadable after a restart, log a blocker and do not retry before the next natural boundary.
  - `RECOVERED` and `FRESH` need only a `check`.
  - Run `watchdog check --status <file>` before every new workload launch and at natural boundaries (a delegate
    returning, a PR finished, a handoff).
- **Lifecycle.** Record the monitor handles, the status and watched paths, and the delivery mechanism in the log, and
  the watchdog's running state in every handoff note. If the heartbeat is still fresh when a session starts, stop the
  earlier session's monitors through their logged handles, or else by the `pid` in the status file, before starting your
  own. Ignore callbacks from runs this session did not arm. A resumed session runs `check` before its first launch. Stop
  your monitors when the plan closes (`plans/.agents/executing.md`, "Executing one plan", step 12).

## Requirement sources

### 1. The request: covered TODO.md entries, word for word

**TODO A**

> **Fix dangling colons and incomplete consequence wording in bulk confirmation rows and two titleless prompts.**
> Rewrite bulk Restart/Replace, Delete, and Stop confirmation rows together so every row is a complete sentence stating
> what happens to that session—with no dangling colons (such as "Delete anyway:" or "Restarting resumes the
> conversation:") and no nested questions (such as "Stop this session?")—using one shared way of writing bulk
> consequence statements so future bulk dialogs do not copy the bug while keeping the underlying running-agent and
> open-tab checks shared. Fix the same trailing colon on the two single-session prompts that omit a trailing title:
> Restart in the top bar and Replace on the interrupted session card. Closes
> `review_feedback_queue/bulk-delete-rows-end-mid-sentence.md` and resolves the dangling-colon part of
> `review_feedback_queue/restart-question-omits-what-stays.md` (close or narrow that entry depending on whether the
> extra Restart context is included). From plan `always-ask-before-hidden-loss`.

**TODO B**

> **Keep selection marks on sessions skipped while waiting their turn in bulk Restart/Replace.** When a session changes
> while waiting behind earlier sessions in a confirmed bulk Restart/Replace and Farhelm skips it with a "Try again"
> note, keep its selection mark—matching sessions that change while the confirmation dialog is open and matching bulk
> Stop's waiting skips—while preserving selection changes made while the batch runs. Align `R-Q4DVY`'s detail text with
> its summary ("Skipped rows keep their marks"). Leave failed-row mark clearing to
> `review_feedback_queue/failed-bulk-rows-lose-their-marks.md`. From plan `always-ask-before-hidden-loss`.

**TODO C**

> **Make Replace ask on permanently lost status even with confirmations skipped, and name sandboxes/containers in bulk
> Delete.** Make both single-session Replace everywhere and bulk Restart/Replace (whenever any marked session would be
> replaced) ask before acting on a session whose status Farhelm has permanently lost, even when **Skip session
> confirmations** is turned on, and update that setting's help text to match Delete. In the same small follow-up, update
> the bulk Delete confirmation title, confirm button, and disabled-button hover help on the marked bar while sandboxes
> or containers are being deleted to name sandboxes, containers, or sandboxes and containers specifically based on what
> the action will destroy outright (using singular or plural as appropriate, wrapping cleanly in small windows, and
> updating if a session drops out while the dialog is open). From plan `bulk-actions-cover-what-you-see`.

### 2. The maintainer's decisions

Settled. Do not silently reverse one.

1. **One plan covers all three TODOs**, in no-workhorse mode, with the review gate below and no release note.
2. **Spec updates.** The maintainer authorized every spec update that follows from this plan. That covers the edits
   under "Must change", and nothing that is not listed there and needs the maintainer.
3. **All of the plan's proposed defaults were accepted as proposed:**
   - **Replace asks on a permanently lost status even with confirmations skipped**, as TODO C requests. This only adds a
     question. No guarantee weakens.
   - **With confirmations on, bulk Restart/Replace keeps leaving out a session whose status is permanently lost** and
     that it would replace (`R-HEN3Y`). It asks once when confirmations are skipped (`R-4B1FS`). The rejected
     alternative was to admit those sessions into one bulk question, for the reason the maintainer gave for open tabs on
     2026-12-24: people who want confirmations should not get less than people who turned them off. That reason does not
     carry over. Restart/Replace is offered only when a session has ended or lost its terminal
     (`SessionInfo::bulk_startable`), and where it is offered for a directly integrated agent whose later launch cannot
     be read, the supervisor refuses the bulk Replace before creating anything (`check_bulk_replace`, `R-M429Y`). The
     user would confirm and then be refused. The one exception found is a terminal agent whose unreadable host later
     goes away. TODO C is still met: it asks for the question whenever a marked session would be replaced, and a session
     left out would not be.
   - **The top bar's Restart question gains the missing context**, for example: "The agent is working. Restart stops it
     and its processes, then resumes this conversation. Terminal tabs stay open." `R-75ND8` and `R-RS0C3` make it true,
     and it lets `restart-question-omits-what-stays.md` close entirely.
   - **The help for environments being deleted distinguishes a failed deletion from a running one** and points to Hosts
     to retry. `R-RY01J` requires a true explanation, and this plan rewrites that text anyway.
4. **Failed rows keep losing their marks.** TODO B leaves that to its own review-queue entry.

### 3. Binding repository constraints

- **Provider wording** (`AGENTS.md`, "Code rules"; `R-48XTJ`, `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`): every provider noun,
  singular or plural phrase and help string lives in `crates/gui/farhelm-gui/src/environment_ui.rs`, through exhaustive
  `ProviderKind` dispatch. `session_list/bulk.rs` never branches on a provider and never hardcodes "sandbox" or
  "container".
- **Same operation, same behavior** (`R-KJ5VF`): Replace from the row menu, the top bar and the interrupted card shares
  `replace::begin`. The marked bar and the marked right-click menu share `DrawnAction::unavailable()` and
  `bulk::question`.
- **Destructive consent:** keep every guard (`DeleteGuard`, `SessionStopRequest`, `stop_if_running`, `failed_run`), live
  rewording and raw-status read. A session merely waiting for its first status after a supervisor restart never forces a
  question. Restart never asks on an unknown status.
- **Truthful wording** (`R-T55JR`, `R-A4QZ1`, `R-5939G`): never claim that an ended agent is stopped, that a failed
  directly integrated agent "has ended", or that a failed session "never started". A directly integrated agent's `Error`
  whose listing shows its agent ended is worded as an agent that failed, without claiming that it may still run, has
  ended or never started. One with `agent_ended == false` is worded as failed and possibly still running.
- **Wrapping** (`R-VE9DD`, `R-A9CWW`, `R-GN61V`): small-window wrapping is tested with the real text system.
- **Docs pages** (`website/AGENTS.md`, "Regular changes do not edit docs pages"): edit nothing under
  `website/src/content/docs/` or `scripts/docs-shots/`. A short pointer note in `website/docs-notes.d/` is optional:
  `settings.md`, `session-list.mdx` and `stop-restart-resume.mdx` do not say that Replace, or a permanently lost status,
  still asks with confirmations skipped.
- **Everything else** follows the instruction files as they stand when you run: `AGENTS.md` ("Conventional Commits",
  "Changelog fragments", "TODO.md and FLAKES.md", "Tests and validation", "Frozen material"), and the files `AGENTS.md`,
  "Instructions by path", names for the paths you touch.

### 4. Choices the planner proposed

Planned means, not requirements from the request. Remove one that turns out to be unnecessary, and log why.

- Three PRs, one per TODO.
- A minimal `pub(super)` `BulkStatement` newtype around `SharedString` in `session_list/bulk.rs`, with a constructor
  checked through `debug_assert!` and unit tests, used by `bulk::Target.consequence` and
  `bulk_environment::Row.consequence`. It is TODO A's "one shared way of writing bulk consequence statements". It is not
  a sentence builder.
- The help on disabled buttons while environments are being deleted comes from `DrawnAction::unavailable()`, so bulk
  Delete, bulk Stop, the bar and the right-click menu agree.
- The button help of a bulk Delete with only connected environments stays one static constant, moved from `bulk.rs` to
  `environment_ui.rs`.

## Implementation outline

Expect three small PRs, about 300 to 450 changed lines without tests. The tests will likely be larger than the product
code. The effort is in keeping the consent rules and per-provider wording consistent. Nothing here needs new persistent
state, a new subsystem or a new dependency. Unless a full path is given, files are under `crates/gui/farhelm-gui/src/`.

### Existing mechanisms to reuse, for TODO A

- **`session_list/bulk.rs`** (`Target::frozen_as`, `Target::starting`, `consequences`, `Rows::render`): bulk rows draw
  the title first and the consequence last, so each consequence must stand alone. Add `BulkStatement` here.
- **`session_list/bulk_environment.rs`:** change `Row.consequence` from `String` to `BulkStatement`, built with
  `stop::bulk_consequence(row)`, so the bulk **Stop and suspend?** question stops showing nested questions.
- **`session_list/delete.rs`** (`consequence(row)`, `with_tabs(verb, tabs, agent)`): the single-session question puts
  the quoted title on the next line, so it keeps its colon. Extract one private status-clause helper shared by the
  single-session text and the bulk statement. Only `SessionStatus::Exited { .. }` differs: a complete statement replaces
  "Delete anyway:", for example "The {program} has already ended; deleting removes the session." Keep the failed-agent
  wording that `failed-agent-delete-replace-words.md` landed.
- **`session_list/stop.rs`:** keep `consequence(row)`, whose questions single Stop still uses, and add
  `bulk_consequence(row) -> BulkStatement` beside it. Both share `shows_agent_ended` and `program_word`. Examples:
  "Stopping ends the {program} and its processes.", "Stopping closes 1 terminal tab.", and, with no tabs and an ended
  agent, the status-neutral "Stopping cleans up any remaining processes." (`R-T55JR`, `R-NDD3T`). Container sessions
  still append `environment.ui.stop_help()`.
- **`session_list/restart.rs`:** rewrite `CONSEQUENCE` with the added context. `bulk_consequence(row, stop_if_running)`
  returns `BulkStatement`, every arm ending in a period.
- **`session_list/replace.rs`:** `question(...)` leaves the quoted title out for `Surface::Card`, so the card and bulk
  rows get a statement ending in a period, while `Surface::Row` and `Surface::Header` keep the colon before the title.
  Share `replaced_program` and `delete::with_tabs`.
- **`environment_ui.rs` and `session_list/environment_delete.rs`:** add
  `ProviderUi::bulk_session_delete_consequence(self)` and `Asked::bulk_lane_consequence(&self) -> BulkStatement`. They
  open with "Deleting removes this session and its checkout." and share the rest of the warning, the Tensorlake
  recipe-base exception included, with `session_delete_consequence` through one private helper. `whole_delete_warning()`
  and `also_deleted_whole()` are already complete statements.

### Existing mechanisms to reuse, for TODO B

- `SessionList::advance` in `session_list/bulk.rs` leaves a row's key in `Batch::targets` when `changed_since_press`
  skips it with `CHANGED_WHILE_WAITING`, so `finish_batch` clears its mark. The `exclude_stop` branch already keeps a
  mark by removing the key from `Batch::targets`. Share that through a small `Batch::keep_mark` helper and call it in
  the `changed_since_press` branch too.
- `finish_batch`'s `marks.revision()` check still preserves selection changes made while the batch runs.
- Busy rows, rows held back by a host change, and rows dropped after an environment Delete's 504 keep clearing with the
  batch.

### Existing mechanisms to reuse, for TODO C

**Lost-status Replace asks**

- `delete::always_asks(row)` is already `asks_despite_skipping(row) || status_lost_for_good(row)`. Move `replace::begin`
  and `DrawnStart::capture` (the latter for rows that get a Replace) from `asks_despite_skipping` to it. Fold
  `asks_despite_skipping` into it or make it private, so Delete and Replace cannot drift apart. `status_lost_for_good`
  keeps reading the raw status and the authoritative flag (`R-12H9H`, `R-8F034`).
- Rows that get a Restart never make the press ask, and `How::of` does not change.
- `skip_session_confirmations_help()` in `environment_ui.rs` names a permanently lost status for both deleting and
  replacing. Its docs cite `R-CR7XB`, not `R-A2A3P`, whose part the settings module does not implement.

**Bulk Delete words and disabled-button help**

- In `environment_ui.rs`:
  - One private counter of distinct hosts per provider (for example `ProviderCounts`) that deduplicates
    `(i64, ProviderKind)` pairs through an exhaustive match and yields the noun phrase and its plurality ("sandbox",
    "sandboxes", "container", "containers", or a combination such as "sandboxes and container"). First inspect the
    provider-presence helper that `bulk-delete-fixed-warnings.md` landed, and reuse or extend it rather than adding a
    second way to aggregate providers.
  - `bulk_whole_delete_words(session_count, whole_hosts) -> BulkDeleteWords` with title, answer and help, for example
    "Delete marked session and whole sandbox?" with "Delete session and sandbox", and "Delete marked sessions and whole
    sandboxes and containers?" with "Delete sessions, sandboxes, and containers". Pass only `target.whole()` hosts.
  - `bulk_deleting_unavailable(session_count, deleting_hosts) -> String`, where `deleting_hosts` yields
    `(host, provider, failed)`. All running: the named sandboxes or containers are being deleted. All failed: deleting
    them failed, and to open Hosts to retry. A mix: both. Follow the wording of `session_deleting_help(failed)`.
  - The static button help for a bulk Delete with only connected environments.
- In `session_list/environment.rs`, extend the existing `Deleting` value with `ui: ProviderUi` and `failed: bool`, both
  of which `Environment::deleting` already knows.
- In `session_list/bulk.rs`:
  - `words()` takes the whole-delete title, answer and help from `bulk_whole_delete_words`. Live rewording already runs
    through `reword_bulk_question`, `question` and `words`.
  - `Exclusion::Deleting` carries the `Deleting` value instead of only its help text. Change all three places that build
    it: `Target::stop_exclusion`, `DrawnAction::capture`, and the press-time check, which reads
    `environment::of_key(..).and_then(Environment::deleting)` instead of `deleting_reason`. No host ID is added, since
    `DrawnTarget.target.host` holds it.
  - `DrawnAction::unavailable()` returns `Option<String>` or `Option<Cow<'static, str>>`. Running and failed deletions
    count as one kind of reason, so by themselves they never produce the mixed-exclusion text. When deletions mix with
    `RequiresSuspend` or `Unresolved` on Stop, the static `MIXED_STOP_EXCLUSIONS` stays, reworded so it is also true of
    a failed deletion, for example "is being deleted or failed to delete".
- **Wrapping:** `DialogFrame` wraps titles and answers, and `Button` does not force one line. Change either only if the
  layout test shows clipping.

### PR stack

1. **`plan/bulk-action-prompts-and-marks/01-bulk-and-titleless-prompt-wording` (TODO A)**
   - The wording work above: `BulkStatement`, the rows of bulk Delete, Stop, Restart/Replace, and Stop and suspend, the
     top bar's Restart question, and the interrupted card's Replace question.
   - Tests in `delete.rs`, `stop.rs`, `restart.rs`, `replace.rs`, `bulk_tests.rs`, `bulk_start_tests.rs`,
     `bulk_environment_tests.rs` and `lifecycle_tests.rs` under `session_list/`, and in `session_pane/card_tests.rs` and
     `session_pane/header_tests.rs`. One unit test covers every bulk consequence arm: it ends in a period, not a colon,
     and has no question mark. It includes directly integrated agents' `Error` rows with `agent_ended` both true and
     false, and asserts that neither says "has ended".
   - Close two review-queue entries (see "TODO and review-queue cleanup").
2. **`plan/bulk-action-prompts-and-marks/02-keep-marks-on-waiting-skips` (TODO B)**
   - Keep the mark of a Restart/Replace row skipped by `changed_since_press`.
   - Update the docs this makes false: `confirm_bulk`, `Batch::targets`, and the "A finished batch clears its own
     targets" and "Focus and marks" bullets in the module docs of `bulk.rs`.
   - Must change item 9 (`R-Q4DVY`).
   - Tests in `session_list/bulk_start_tests.rs`: a row skipped with `CHANGED_WHILE_WAITING` keeps its mark while
     completed siblings clear theirs, in asked and unasked batches; selection changes made while the batch runs are
     preserved; failed and busy rows, and a row held back by a host change, still clear with the batch.
3. **`plan/bulk-action-prompts-and-marks/03-lost-status-replace-and-bulk-delete-env-names` (TODO C)**
   - Both halves of TODO C, as outlined above.
   - Must change items 1 to 8 and 10 to 12.
   - Reconcile every comment and docstring this makes false: those saying that a lost status asks only on Delete, or
     that a skipped Replace or Restart/Replace asks only about tabs, and those quoting the old bulk Delete title, answer
     or help. Cite `R-CR7XB` and `R-4B1FS` instead of restating them. The known places are:
     - `session_list/bulk.rs`: the module docs "Asks only about tabs" and the two references to that heading, "Never
       ends a running agent unasked", "Always asked" and "Being deleted"; `StartTarget::asks`; `words`;
     - `session_list/replace.rs`: the module docs, `begin`, and `SessionList::replace`;
     - `session_list/delete.rs`, and `skips_questions` in `session_list/menu.rs`;
     - `session_pane/card.rs`: the module docs' Restart and Replace bullet, and `SessionPane::replace_from_card`. That
       bullet's "no agent process is left" is too strong under `R-6EKEX`, and you may correct it while there;
     - `skip_session_confirmations_help` in `environment_ui.rs`, and the docs of the affected tests.
   - Tests in `lifecycle_tests.rs`, `bulk_start_tests.rs` and `bulk_tests.rs` under `session_list/`,
     `session_pane/header_tests.rs`, `session_pane/card_tests.rs` and `settings/transfer_tests.rs`:
     - With confirmations skipped, single-session Replace asks on a permanently lost status from the row menu, top bar
       and interrupted card, also when the session is blocked. A provisional unknown stays unasked, and so does Restart
       (`R-CYAAA`, `R-ZHVGQ`).
     - With confirmations skipped, bulk Restart/Replace asks once when it would replace a lost-status session, and
       Confirm sends the Replace with the batch marker and the drawn row's guard. A lost-status session that would be
       restarted, marked beside an ordinary one that would be replaced, asks nothing. A possibly running session with an
       open tab makes the press ask.
     - With confirmations on, a lost-status session that would be replaced is left out with its line.
     - Bulk Delete titles, buttons and button help for sandbox-only, container-only and mixed batches, singular and
       plural, counting several sessions of one host once and naming only whole-resource hosts. A batch holding every
       listed session of a connected sandbox does not name the sandbox.
     - Disabled-button help on the bar and in the marked menu for running, failed and mixed deletions, for one and both
       providers, and for deletions mixed with an unresolved host on Stop. Keep the test name
       `the_bars_stop_and_delete_are_unavailable_while_every_marks_environment_is_being_deleted`, which `R-4S0RT` cites.
     - A session dropping out rewords title, button, button help and the fixed warning band together, with focus on the
       same control (`R-DAVT7`).
     - A real-text-system layout test at the minimum window width (720 px) with the longest mixed title and button.
   - Update GUI goldens if an existing scene shows the changed text (`plans/AGENTS.md`, "Trivial fixes go in the work,
     not the report").
   - Changelog: if `lost-status-delete-asks.md`, `replace-asks-about-open-tabs.md` or
     `bulk-replace-asks-about-open-tabs.md` is still under `releasing/changelog.d/`, its change is unreleased, so extend
     it for the Replace half (`AGENTS.md`, "Changelog fragments"). The environment names and the failed-deletion help
     get a fragment of their own.
   - The rest of the TODO and review-queue cleanup.

### TODO and review-queue cleanup

- PR 3 is the plan's last code PR and removes all three covered entries from `TODO.md`. Find them by their bold titles,
  quoted under "Requirement sources".
- The PR that fixes a queued item removes the item's file and its line in `review_feedback_queue/INDEX.md`, or narrows
  the file if the fix turns out partial (`review_feedback_queue/AGENTS.md`, "Lifecycle"):
  - PR 1: `bulk-delete-rows-end-mid-sentence.md` and `restart-question-omits-what-stays.md`.
  - PR 3: `failed-environment-deletion-called-running.md`.
- `failed-bulk-rows-lose-their-marks.md` stays in the queue.

## Stack and PR discipline

- Use the `jjstack` skill for a linear stack of small, reviewable PRs. If something needs correcting, restructure the PR
  that owns it instead of adding a correction on top, PRs from an earlier run of this plan included. Do not add code in
  one PR and delete it in a later one.
- Bookmarks are `plan/bulk-action-prompts-and-marks/<nn>-<short-name>`.
- The stack's base is `main@origin` as step 6 of `plans/.agents/executing.md`, "Executing one plan", sets it up, or this
  plan's own open PRs on a resume, never another plan's PRs. After that step, do not rebase onto `main@origin`, neither
  mid-stack nor before delivery. The landing monitor does the one careful rebase.
- PRs stay drafts. Never mark one ready and never merge.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Before every push of a bookmark, do what step 9 of `plans/.agents/executing.md`, "Executing one plan", says.
- Commit messages, changelog fragments and validation follow `AGENTS.md`, "Conventional Commits", "Changelog fragments"
  and "Tests and validation", as they stand when you run.

## Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent on `opus` at `high` effort. This is
the maintainer's explicit demand for that model and effort. Do not substitute another model, a different effort or a
swarm. Launch it natively, or through `scode-harness-shellout` when your harness cannot reach the model natively. Fresh
context means that it starts with none of your conversation.

The reviewer has only its prompt. Give it this charter in full, the root of the checkout, the commit range or bookmark
to review, this file (for the goal and its acceptance criteria), the file its findings go to, and the test-authoring
text that `AGENTS.md`, "Tests and validation", says an independent reviewer of test changes gets:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on. On a PR that also gets a spec-compliance review, finish this gate and resolve
its findings first.

## Scope reassessment

Before implementing a substantial departure from the implementation outline, get a fresh-context review of it, at your
own model and effort. Signs of such a departure include a new parser, registry, recovery protocol or compatibility
layer, a new mechanism that does the job of an existing one, and a generalization the outline did not plan. These are
examples, not a list of forbidden things. Repeated corrective reviews of the same component also call for reassessing
whether it is needed before another round of repairs. Reuse a review or checkpoint that can already answer the question.
Do not schedule periodic reviews or review every helper.

Give the reviewer the request, the maintainer's decisions, the outline, the current diff and the proposed departure:
what changed, why it is necessary, and which simpler alternative was ruled out. Name the private file for its findings,
and give it this charter in full:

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

A close choice between reuse and duplication that planning did not foresee is a routine fork when every option stays
within the agreed scope: decide it after the reassessment and log it as a DECISION. A reviewer cannot authorize weaker
behavior or a larger scope. The boundary is the one under "Decisions and questions while unattended".

## Decisions and questions while unattended

Nobody watches this run, so a question asked in conversation goes unanswered and stalls the plan. Never ask the
maintainer anything there: no question tool, no approval or plan-mode prompt, no offer of extra work, no menu of next
steps, and no turn that ends waiting for a confirmation. A skill or harness default that says to ask does not change
that.

Each fork goes one of two ways:

- **Decide it and log it.** Settle routine implementation forks within the agreed scope by what best fits this plan, its
  Decisions and the specs. Log consequential ones in the working log with a scannable DECISION label and the
  alternatives you considered, since the maintainer will want to revisit them. Drop machinery the planner proposed when
  the requested behavior and repository constraints hold without it.
- **Block.** A material scope expansion, a weakened guarantee, omitted required behavior, or an unlisted rule change
  that needs the maintainer is theirs to decide, and nothing here agrees to one in advance. Neither a review finding nor
  a log entry authorizes it. Pause only the work that depends on it, finish and push the independent work that is
  consistent, then block as `plans/.agents/executing.md`, "Executing one plan", step 10, says.

Things the maintainer should know, optional ideas and possible follow-ups are neither questions nor blocks. They go into
the report as statements. If a later decision reduces the scope, remove the excluded code and checks instead of keeping
them as hidden requirements.

## Done criterion

The goal is achieved when every PR of the stack exists as an open draft and has passed its review gate, and the latest
`## Decisions` entry, if there is one, is satisfied. Merging is not part of it.

Delivering the report is the executor's closing step, not part of the goal. The whole-stack spec-compliance review, the
user-facing text review (this stack changes in-app wording, so it runs), the report and the delivery follow
`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12.

## Spec compliance

The execution-time reviews are those of `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review", decides whether one is repeated. PRs 2 and 3 edit spec files,
so each gets the step-8 review.

A rule change that is not listed under "Must change" and that meets `.agents/spec-compliance-review.md`, "Rules that
need the maintainer", is a block. Any other unlisted rule edit the work needs is made in the same work, as that section
says.

Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks.

**Planned paths for routing:**

- in `crates/gui/farhelm-gui/src/session_list/`: `bulk.rs`, `bulk_environment.rs`, `delete.rs`, `replace.rs`,
  `restart.rs`, `stop.rs`, `environment.rs`, `environment_delete.rs`, `menu.rs` (docs only)
- in `crates/gui/farhelm-gui/src/session_pane/`: `card.rs`, `card_tests.rs`, `header_tests.rs`
- `crates/gui/farhelm-gui/src/environment_ui.rs`
- `crates/gui/farhelm-gui/src/settings/transfer_tests.rs`
- `website/CONTRACT.md`

**Affected product parts:** `destructive-consent`, `session-list`, `sessions-delete`, `sessions-restart`,
`session-view`, `session-status-row`, `environments-sandbox-sessions`, `environments-containers`, `agent-integration`.

### Must honor

- **`CONTRACT/destructive-consent.md`:**
  - `R-MSEN9`, `R-9BG71`, `R-SBZ3E`, `R-7KJS4`: an answer or a skipped press authorizes only what the screen showed.
    Every guard, refusal and the late-tab gap stay.
  - `R-T55JR`, `R-A4QZ1`: name what is stopped. Never say that an ended agent is stopped or that an ended program still
    runs.
  - `R-KZ5JW`, `R-HXPNJ`, `R-1PRZX`: environment Deletes and non-session questions are never skipped. Turning the switch
    off takes effect once saved.
  - `R-MVW5B`, `R-FMMJV`, `R-X4PSX`: rows keep status, title, full host, consequence, checkout line, both
    connected-environment outcomes, one whole-resource Delete per host, the container's plain-Stop note, and Stop's
    exclusions with kept marks, together with the fixed warning band of bulk Delete and bulk Stop that
    `bulk-delete-fixed-warnings.md` adds.
  - `R-G7ACS`, `R-WDCMN`, `R-849X5`: live in-place rewording (title, confirm button and its help, together with the
    fixed warning band) never gains targets. Dismissal keeps marks. Confirm focuses the marked count.
- **`CONTRACT/session-list.md`:**
  - `R-RY01J`: every disabled bulk Stop or Delete gets a true explanation, a failed deletion included.
  - `R-3VDST`, `R-KS7NC`: the marked menu acts and explains as the bar does. Stop and suspend keeps its per-host
    targets.
  - `R-3V5KZ`, `R-CH7N8`, `R-QJK5S`, `R-T6SEX`, `R-E517W`: Restart/Replace eligibility, Restart before Replace,
    exclusions, waiting and skip lines, progress and focus.
  - `R-XDAA9`, `R-YRP81`, `R-7VQSH`, `R-87FAP`, `R-JB2D0`, `R-Y9ZAR`, `R-PTEYX`, `R-83Z5B`: batch pacing, row-local
    failures, automatic selection, and only displayed marks counting.
- **`CONTRACT/sessions-delete.md`:** `R-PAD9D`: Delete names the live program or open tabs and always asks when a tab is
  open.
- **`CONTRACT/sessions-restart.md`:** `R-ZHVGQ`, `R-2AHS7`, `R-75ND8`, `R-RS0C3`, `R-C5FE4`, `R-1B2H0`: Restart asks
  only about a working agent, never about an unknown status. It resumes the conversation and leaves tabs open. Card and
  shell offers stay.
- **`CONTRACT/session-view.md`:** `R-PWN9D`, `R-GG433`, `R-RDWSH`, `R-ZW3YM`, `R-S4T8H`, `R-5Z5D9`, `R-S63QS`: anchored
  questions, Escape and Cancel behavior, when the card shows, and offline refusals.
- **`CONTRACT/sessions-lifecycle.md`:** `R-94YRK`, `R-CBH9A`, `R-P1BHA`: single Stop's question wording, tabs outliving
  Restart, and Replace's inline question.
- **`CONTRACT/session-status-row.md`:** `R-NDD3T`, `R-2FVZK`, `R-CYAAA`, `R-3N5WK`, `R-ZXCRA`, `R-ZKTPS`, `R-RSKP3`:
  truthful status words, a provisional unknown kept apart from a lost status, Restart unasked on unknown, and lifecycle
  checks reading the raw status.
- **`CONTRACT/durability-and-upgrades.md`, `CONTRACT/agent-integration.md`:** `R-W0R12`, `R-2DFP2`, `R-4ANQM`: the
  card's Restart is one click, its Replace asks inline, and Restart's asking rule stays.
- **`CONTRACT/environments-sandbox-sessions.md`:** `R-NNPK9`, `R-9XTR3`, `R-MSM0D`, `R-SQ92G`, `R-21Z2X`, `R-CNY1E`,
  `R-CGF1W`, `R-NZZMZ`, `R-KDK57`, `R-T5Y4Q`, `R-HE8FA`, `R-0KDNY`, `R-4S0RT`, `R-HE14H`, `R-YKQTS`, `R-F6ZZ7`,
  `R-V1F7P`, `R-5Y41Z`, `R-JNWNQ`, `R-N0VYH`, `R-CCZG5`: Replace stays in the sandbox. Every Delete row states both
  outcomes in full. Only a whole-sandbox Delete is named as destroying the sandbox, and nothing infers the last session.
  No escalation. Stop and suspend keeps its scope, checks and order.
- **`CONTRACT/environments-containers.md`:** `R-ADKGZ`, `R-ZKWC6`, `R-313KE`, `R-HKQQ0`, `R-TCVAF`, `R-HH78C`,
  `R-19PR4`, `R-XNR62`, `R-BNK7N`, `R-D683N`, `R-6BR2C`, `R-SKATX`: containers follow the same contract. A failed Delete
  stays visible with its reason and Retry. Plain Stop leaves the container running. Retired sessions support Delete
  only.
- **`INTERNALS.md` and `crates/farhelm-helm/src/environment/CONTRACT.md`:**
  - `R-48XTJ`, `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`: provider wording only in exhaustive dispatch in `environment_ui.rs`.
  - `R-V46F9`, `R-QPZ8A`, `R-7GYHB`: whole Deletes coalesce and are counted by host ID.
  - `R-WC0FH`, `R-G5ZC9`, `R-H0WDZ`: Stop policy and order.
- **`session_list/CONTRACT.md` and `session_pane/CONTRACT.md`, under `crates/gui/farhelm-gui/src/`:**
  - `R-5939G`: its guards and failed-run pinning, and, for directly integrated agents' Errors whose agent is shown
    ended, "failed" wording that does not claim that the agent may still run, has ended or never started.
    `failed-agent-delete-replace-words.md` changes this rule. This plan does not.
  - `R-12H9H`: lifecycle checks read the raw status.
  - `R-08Z5Q`, `R-M9ES0`, `R-M29V6`, `R-GR8HA`, `R-WCVME`, `R-GX1XF`, `R-P529B`: shared availability, Stop's recheck at
    dispatch, and request shapes.
  - `R-A8JR4`, `R-CA47T`: card Restart stays unconfirmed. Card Replace asks inline through `replace::begin`.
  - `R-SH1ET`, `R-FPE95`: accessible names and descriptions.
- **Prompt, component, layer and focus rules** (`prompt/CONTRACT.md`, `components/CONTRACT.md` and `layers/CONTRACT.md`
  under `crates/gui/farhelm-gui/src/`, `crates/gui/farhelm-gui/INTERNALS.md`, `CONTRACT/desktop-chrome-and-ui.md`,
  `CONTRACT/keyboard-focus.md`): `R-2JEE1`, `R-CYFE7`, `R-DT3YT`, `R-45WFZ`, `R-BW9DK`, `R-DAVT7`, `R-MND9D`, `R-0Q647`,
  `R-16YDR`, `R-GN61V`, `R-NJES0`, `R-7KPFS`, `R-BHA03`, `R-95RYK`, `R-TRNS6`, `R-XWXS5`, `R-AVV1M`, `R-VVCRW`,
  `R-6E7NY`, `R-VE9DD`, `R-A9CWW`, `R-A373P`, `R-4J7VJ`, `R-R6TZG`, `R-YNKQ8`, `R-4PAGG`: prompts freeze and reword
  together without moving focus. Help stays short. Host values are escaped. Assistive technology gets the text. Bulk
  Delete starts on Cancel whenever any listed target is a sandbox or container session, connected or whole-resource, and
  ordinary Replace starts on Confirm, as `bulk-delete-fixed-warnings.md` leaves these rules.
- **`crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-helm/src/session_list/CONTRACT.md` and the supervisor status
  contracts:** `R-399SH`, `R-M429Y`, `R-8F034`, `R-PR742`, `R-N0Z5E`, `R-6EKEX`, `R-CF6Z6`: guards, the distinction
  between an authoritative and a provisional status, and the supervisor's refusal of a bulk Replace it cannot verify. No
  text promises otherwise. `R-PR742` stays true as written and needs no edit.
- **Root rules:** `R-KJ5VF`, `R-0GZCQ`, `R-765KA`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`: one policy per operation, visible
  errors, truthful history, and every citing rule and comment reconciled.

### Must change

Every item is an explicit step in the PR it names. "Maintainer-confirmed" items govern destructive-action consent, and
the maintainer's authorization of this plan's spec updates approves them. "Routine" items follow directly from the TODOs
and settled decisions, and the same authorization covers them. An ellipsis in a quote marks text that stays as it is.

1. **`R-CR7XB`** (`CONTRACT/destructive-consent.md`, detail and `enforced_by`; PR 3; maintainer-confirmed)
   - **Current:** "...any session Delete (single or bulk) while a target's status is unknown because the supervisor
     refused its agent's host for good (R-N0Z5E, R-A2A3P) or cannot read a later launch's host (R-6EKEX); a Replace,
     single or bulk, that would close an open terminal tab;..."
   - **New:** "...any session Delete (single or bulk) while a target's status is unknown because the supervisor refused
     its agent's host for good (R-N0Z5E, R-A2A3P) or cannot read a later launch's host (R-6EKEX); a Replace, single or
     bulk, of a session whose status is lost in either of those ways, or that would close an open terminal tab;..."
   - The Replace clause is separate so that it does not reach a lost-status session that Restart/Replace would only
     restart. In `enforced_by`, replace the two tests this inverts (`a_lost_status_does_not_make_replace_or_restart_ask`
     and `with_confirmations_skipped_a_lost_status_does_not_make_the_press_ask`) with their new names, and add the new
     Replace tests, including the one that keeps Restart unasked.
2. **`R-0CP42`** (`CONTRACT/destructive-consent.md`, detail; PR 3; maintainer-confirmed)
   - **Current:** "...deleting or replacing a session with open terminal tabs (R-PAD9D, R-CR7XB), deleting a session
     whose status Farhelm has lost for good (R-CR7XB), deleting a sandbox or container session (R-KZ5JW)..."
   - **New:** "...deleting or replacing a session with open terminal tabs or whose status Farhelm has lost for good
     (R-PAD9D, R-CR7XB), deleting a sandbox or container session (R-KZ5JW)..."
3. **`R-BTHWQ`** (`CONTRACT/destructive-consent.md`, summary, detail and `enforced_by`; PR 3; maintainer-confirmed)
   - **Current summary:** "Bulk Stop and Delete ask once if any target needs it, unless confirmations are skipped;
     environment Delete, bulk Delete or Replace of any target with open terminal tabs, and bulk Delete of any target
     whose status is lost for good (R-CR7XB) always ask. Resume never asks. Suspend and Stop and suspend ask once for
     skips, activity, uncertainty or unskipped tab warnings."
   - **New summary:** "Bulk Stop and Delete ask once if any target needs it, unless confirmations are skipped;
     environment Delete, and bulk Delete or Replace of any target with open terminal tabs or whose status is lost for
     good (R-CR7XB) always ask. Resume never asks. Suspend and Stop and suspend ask once for skips, activity,
     uncertainty or unskipped tab warnings."
   - **Current detail:** "...So does Restart/Replace when it would replace a session with an open terminal tab
     (R-4B1FS). A non-excluded bulk Delete target whose status is lost for good (R-CR7XB) forces one too."
   - **New detail:** "...So does Restart/Replace when it would replace a session with an open terminal tab or whose
     status is lost for good (R-4B1FS, R-CR7XB). A non-excluded bulk Delete target whose status is lost for good
     (R-CR7XB) forces one too."
4. **`R-9H18Q`** (`CONTRACT/sessions-restart.md`, summary and `enforced_by`; PR 3; maintainer-confirmed)
   - **Current:** "Replace keeps its confirmation unless session confirmations are skipped and the session shows no open
     terminal tab; the marked bar's Restart/Replace asks once when a session it would replace shows an open terminal
     tab, and otherwise replaces unasked only sessions that show nothing that may still be running, or any when
     confirmations are skipped."
   - **New:** "Replace keeps its confirmation unless session confirmations are skipped, the session shows no open
     terminal tab, and its status is not lost for good (R-CR7XB); the marked bar's Restart/Replace asks once when a
     session it would replace shows an open terminal tab or has its status lost for good, and otherwise replaces unasked
     only sessions that show nothing that may still be running, or any other when confirmations are skipped."
5. **`R-3VXG8`** (`CONTRACT/session-view.md`, detail and `enforced_by`; PR 3; maintainer-confirmed)
   - **Current last sentence:** "Replace, from the top row or the card, still asks while the session has an open
     terminal tab."
   - **New last sentence:** "Replace, from the top row or the card, still asks while the session has an open terminal
     tab or permanently lost status."
6. **`R-A2A3P`** (`CONTRACT/session-status-row.md`, summary, detail and `enforced_by`; PR 3; maintainer-confirmed)
   - **Current summary:** "A session with no cached status stays unclassified during the post-restart gap (known gap).
     One whose status is lost for good (the supervisor refused its agent's host for good, or cannot read a later
     launch's host) also shows none, and its Delete always asks (blocked, Error and restart cases in detail)."
   - **New summary:** "A session with no cached status stays unclassified during the post-restart gap (known gap). One
     whose status is lost for good (the supervisor refused its agent's host for good, or cannot read a later launch's
     host) also shows none, and its Delete and Replace always ask (blocked, Error and restart cases in detail)."
   - **Current detail, second paragraph:** "A session whose status is unknown because the supervisor refused its agent's
     host for good (R-N0Z5E) also shows no status, unless it is blocked and reads as waiting (R-ZXCRA). As its agent may
     still be running, its Delete asks even with session confirmations skipped (R-CR7XB). A refused session that has
     failed keeps showing Error and follows the ordinary Delete rules. After a supervisor restart, a refused session
     counts as merely waiting for its status until the new supervisor refuses its host again. The same holds for a
     session whose later launch has a host the supervisor cannot read (R-6EKEX): it shows no status unless it is
     blocked, and its Delete asks."
   - **New detail, second paragraph:** "A session whose status is unknown because the supervisor refused its agent's
     host for good (R-N0Z5E) also shows no status, unless it is blocked and reads as waiting (R-ZXCRA). As its agent may
     still be running, its Delete and Replace ask even with session confirmations skipped (R-CR7XB). A refused session
     that has failed keeps showing Error and follows the ordinary Delete and Replace rules. After a supervisor restart,
     a refused session counts as merely waiting for its status until the new supervisor refuses its host again. The same
     holds for a session whose later launch has a host the supervisor cannot read (R-6EKEX): it shows no status unless
     it is blocked, and its Delete and Replace ask."
7. **`R-4B1FS`** (`CONTRACT/session-list.md`, summary and `enforced_by`; PR 3; routine)
   - **Current:** "Restart/Replace runs on the click with no question, unless a session it would replace shows an open
     terminal tab: then one question covers the whole press, whether or not session confirmations are skipped. Each
     request is the row's unasked one (Restart with an unasked click's consent, Replace with the displayed row's Delete
     guard)."
   - **New:** "Restart/Replace runs on the click with no question, unless a session it would replace shows an open
     terminal tab (whether or not session confirmations are skipped) or permanently lost status (when session
     confirmations are skipped, R-HEN3Y): then one question covers the whole press. Each request is the row's unasked
     one (Restart with an unasked click's consent, Replace with the displayed row's Delete guard)."
8. **`R-HEN3Y`** (`CONTRACT/session-list.md`, summary, detail and `enforced_by`; PR 3; routine)
   - **Current summary:** "Restart/Replace leaves out a row whose Replace would end an agent that may still be running,
     with a line pointing to its own Replace, unless session confirmations are skipped; an open terminal tab does not
     leave a row out, but makes the press ask (R-4B1FS)."
   - **New summary:** "Restart/Replace leaves out a row whose Replace would end an agent that may still be running, with
     a line pointing to its own Replace, unless session confirmations are skipped (and even then a row whose status is
     permanently lost asks first, R-4B1FS); an open terminal tab does not leave a row out, but makes the press ask
     (R-4B1FS)."
   - **Current detail:** "A row whose Replace would end an agent that may still be running is left out with a
     not-started line pointing to its own Replace. With Skip session confirmations on, such a row is sent."
   - **New detail:** "A row whose Replace would end an agent that may still be running is left out with a not-started
     line pointing to its own Replace. With Skip session confirmations on, such a row is included, and the press asks
     first if the row shows an open terminal tab or its status is permanently lost (R-4B1FS)."
   - The "Why" paragraph stays.
9. **`R-Q4DVY`** (`CONTRACT/session-list.md`, summary, detail and `enforced_by`; PR 2; routine)
   - **Current summary, last sentence:** "Skipped rows keep their marks."
   - **New summary, last sentence:** "Skipped rows keep their marks (which rows count as skipped: detail)."
   - **Current detail, last sentence of the first paragraph:** "A row that the bulk Stop host check excludes at dispatch
     (R-X4PSX) leaves the batch and keeps its mark."
   - **New detail, in its place:** "A row that the bulk Stop host check excludes at dispatch (R-X4PSX), or a bulk
     Restart/Replace row skipped at its turn because it changed while waiting (R-4B1FS, R-T6SEX), leaves the batch and
     keeps its mark. A row not sent for another reason (the row is busy, a host change is in flight, or an environment
     Delete is still running there) counts as refused and clears with the batch."
   - It needs no history entry: the 2026-12-20 confirmation already says that skipped rows stay marked.
10. **`R-4MQ7F`** (`CONTRACT/agent-integration.md`, summary and detail; PR 3; routine, `R-4DGJ9`)
    - **Current summary, second sentence:** "It affects Restart, Suspend and Delete prompts (R-4ANQM, R-0AT2H, R-CR7XB),
      ..."
    - **New:** "It affects Restart, Suspend, Delete and Replace prompts (R-4ANQM, R-0AT2H, R-CR7XB), ..."
    - **Current detail, second sentence:** "A wrong status can affect whether Restart, Suspend or Delete asks, ..."
    - **New:** "A wrong status can affect whether Restart, Suspend, Delete or Replace asks, ..."
11. **`website/CONTRACT.md`** (no rule ID, manifest honesty; PR 3; routine)
    - **Current:** the `[[docs]]` entry for `website/src/content/docs/docs/using/session-list.mdx` has no
      `"destructive-consent"` in its `parts`.
    - **New:** add `"destructive-consent"` to that array, so that a docs refresh picks these changes up. The page itself
      is not edited.
12. **`spec-lore/HISTORY.md`** (no rule ID of its own, `R-SMCM7`; PR 3; routine)
    - **Current:** no entry for this decision.
    - **New:** an entry dated 2026-12-26, when this plan's rule texts were settled, citing `R-CR7XB`, `R-0CP42`,
      `R-BTHWQ`, `R-9H18Q`, `R-3VXG8`, `R-A2A3P`, `R-4B1FS`, `R-HEN3Y` and `R-4MQ7F`. It says:
      - Replace of a session whose status is lost for good now asks even with session confirmations skipped, alone and
        in Restart/Replace of marked sessions. Before, only Delete asked. Restart still does not ask.
      - With confirmations on, such a session is still left out of Restart/Replace. The plan chose this, for the reason
        under "The maintainer's decisions", and the maintainer approved it with the plan.
      - It extends the 2026-12-24 entry on `R-CR7XB`, `R-0CP42`, `R-BTHWQ` and `R-A2A3P`, which otherwise stands.
      - Source: TODO C and the maintainer's approval of plan `bulk-action-prompts-and-marks` with its rule texts. Name
        the TODO by its title, and record no answer to a question that was not asked.

### Planning checklist of concerns

- **Root INTERNALS triggers `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`:** No. Nothing outside the
  GUI changes, request bodies stay the same, and the setting's stored value and default do not change. An older cached
  unknown status still reads as provisional, which does not ask.
- **What an older or newer component sees, snapshot fixtures:** No.
- **What survives a restart, or what a running session needs after an update:** No.
- **Installer, updater, Mac bundle, release site:** No.
- **CLI surface, or what an agent sees in its terminal:** No.
- **Outbound connection, credential flow, trust decision or destructive action:** Yes, destructive consent. Opened, in
  `CONTRACT/`: `destructive-consent.md`, `session-list.md`, `sessions-delete.md`, `sessions-restart.md`,
  `session-view.md`, `session-status-row.md`, `sessions-lifecycle.md`, `environments-sandbox-sessions.md`,
  `environments-containers.md`, `agent-integration.md` and `global.md`; and the `session_list`, `session_pane` and
  `prompt` module contracts under `crates/gui/farhelm-gui/src/`. Path routing and `--part destructive-consent` caught
  it.
- **Per-harness or per-provider branch:** Yes, provider wording, kept in its designated home,
  `crates/gui/farhelm-gui/src/environment_ui.rs`. Opened `INTERNALS.md` (`R-48XTJ`) and
  `crates/farhelm-helm/src/environment/CONTRACT.md`. Routing caught it.

## Release note

No release note needed.

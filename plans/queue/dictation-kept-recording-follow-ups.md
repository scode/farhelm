# Kept dictation recordings: five follow-ups

Five fixes to how Farhelm on a Mac handles dictated speech it has kept: which microphone menus start recording again,
double-clicks and the notice's button names, a clear warning when audio may be missing, deletions that survive Quit, and
Cancel while continuing a kept recording.

This file is the goal for one unattended run. It is self-contained and self-resumeable: the same file starts the work or
resumes it, depending on what the plan's record and GitHub show.

## Goal

Build a linear stack of five draft PRs, one per TODO entry below, that together make all of this true for someone using
Farhelm:

- Choosing a microphone in Settings or the session bar saves the preference and switches a recording that is live. It
  never starts recording again on an idle kept recording. Only that recording's own **Mic** menu (when a microphone
  problem stopped it) or **Continue** does.
- The second click of a double-click on **Discard**, **Continue** or **Send** never acts on another recording that moved
  into the same spot. One deliberate **Discard** still acts at once. The notice's **Dismiss** is called **Hide notice**
  and is visibly set apart from **Discard**.
- A recording recovered after a crash, or after a part of it couldn't be saved, says plainly that the end or a part may
  be missing, on its bar and in its window notice. While dictating, a failed save shows a warning at once.
- A recording that was discarded or delivered just before an ordinary Quit doesn't come back at the next start, within
  the short time Quit has. Quit doesn't wait for uploads and doesn't get noticeably slower.
- **Cancel** or **Escape** while continuing a kept recording drops only the audio added since, and the kept recording is
  back as it was. During a first recording they still discard all of it, and **Discard** still deletes a kept recording
  whole.

The per-PR sections under "The PR stack" hold the detailed acceptance criteria.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing the session's working directory (a `.git` file counts as well as a `.git` directory). A checkout is one of
the project when any of its remotes points at that repository.

First action: confirm that the nearest checkout is one of the project. If it is not, stop before the resume protocol,
write nothing (the working log included), don't try an enclosing checkout, and report that the goal has to be started
from a checkout of `scode/farhelm`. Every project path in this file is relative to that checkout's root, called "the
checkout the executing session runs in" below. Nothing here records the state of the checkout the plan was written in.
Read commits, bookmarks and `main` yourself.

## Rules this run works under

`plans/AGENTS.md` ("Executor" reading list) and `plans/.agents/executing.md`, "Executing one plan", govern the run,
including the claim, the setup, the pushes, blocking, delivery and the close. Where a skill's default differs, they win.
Read them as they stand when you execute.

### Resume protocol and working log

The working log is `log.md` in the plan's record, `plan/dictation-kept-recording-follow-ups`. Find its directory with
`cargo xtask records path plan/dictation-kept-recording-follow-ups`, run from the checkout root after claiming the plan.
`plans/.agents/outside-files.md`, "Files outside the repository", says how records work and "When records are pushed"
when to push them.

Right after the checkout check and the claim, invoke the `agent-resumeable` skill with that `log.md`:

- If the log exists, an earlier session started this plan. Read all of it and the record's `notes/`, compare it with
  reality (the plan's open PRs, the bookmarks, the Decisions), and carry on from there instead of starting over. GitHub
  is authoritative for what was pushed. Do the resume check of `plans/.agents/executing.md`, "Executing one plan",
  step 7.
- If it doesn't exist and the plan has no open PRs, this is a fresh start.

Never keep a log beside the checkout or in the repository. After a compaction, re-read the log, this file and the
instruction files that govern unfinished work.

### Execution mode: no-workhorse

The maintainer chose no-workhorse mode explicitly.

- Send no unit of your own work to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this
  goal is the maintainer's express instruction to stop it.
- Sub-agents at your own model and effort are fine when they are likely to finish sooner without costing quality.
  Whether to use them is your call. Concurrent agents that might conflict can work in separate worktrees or jj
  workspaces whose results you merge back. You own the stack and every PR.
- The review gate keeps the model and effort demanded below. Scope reassessment runs at your own model and effort.
- Launch a sub-agent whose model your harness can't start natively through the `scode-harness-shellout` skill.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the rules
above:

- the resume check;
- the cold reads of a Blocked question and of the report;
- the spec-compliance review (one per shard when its routing is split);
- the final user-facing text review, at the model that `.agents/user-facing-text-review.md` hard-codes.

The first three run as fresh-context, read-only native sub-agents at your own model. This stack changes user-visible
wording, so the fourth runs once over the whole stack, at `plans/.agents/executing.md`, "Executing one plan", step 11.

### Resource watchdog

Mandatory. Right after the resume protocol and before the first delegation, start the watchdog bundled with the
`scode-build-goal` skill, and keep it running until the plan closes. An unattended run that fills the disk or runs out
of memory dies without a word. Write no watchdog of your own.

**What it watches**

- The script is `scripts/watchdog` next to that skill's `SKILL.md`. Find the skill's directory at run time through your
  harness and resolve symlinks. Its module docs describe each subcommand. It needs `deno`.
- The status file is `farhelm-plan-dictation-kept-recording-follow-ups-watchdog.json` in the parent directory of the
  executing checkout, derived as that skill's "Placing the files" section says. It never goes in the record's directory.
- Pass each of these to `sample` as its own `--path`: the checkout's root, the home directory, the system temp
  directory, the directory holding the status file, your scratch directory, and any worktree or build directory you
  later create on another filesystem (restart the sampler with it added).
- The interval is 60 seconds. Keep the default alert levels: a filesystem under 5 GiB free (or under a quarter of its
  size, if smaller than 20 GiB), or under 10% free while also under 20 GiB; memory, cgroup limits included, under 10%
  available while also under 4 GiB. It reports a shortage once, again each time another quarter is lost, and once on
  recovery.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification. The observer reports `STALE` once the status file is two intervals old. Keep
the two in step: when either is re-armed or restarted, stop the other, arm both again, observer first, and run `check`.
An expiry notice is routine. A monitor exit is a monitoring failure.

**Codex.** Load the `skillette` skill and follow its `skillette-codex-wake-on-exit` entry for two separate runs: first
the observer, `watchdog observe --status <file> --exit-on-event`, then the sampler with the arguments above. Then run
`check` and keep working. The observer goes first because it relays only events recorded after it started. It exits with
status 10 on the first event or on a heartbeat going stale. Acknowledge that callback and arm a fresh observer. After a
`STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new
one. Then run `check` and act. The sampler wakes the session only if it dies. Stop only your own runs, through their
handles. Callbacks arrive when a turn ends, and only in an interactive session with a connected client. A `codex exec`
session uses the fallback.

**Fallback.** If the harness has neither mechanism, or it fails verification, say so in the log, run the sampler as a
plain background process, and rely on `check` before launches and at boundaries. Don't poll the status file on a timer,
don't lengthen the interval, and don't take a process-exit notification for delivery of alerts. Without `deno` there is
no watchdog, which counts as a dead monitor: launches pause until it is installed.

**Verification.** In each session, before the real monitors, prove the mechanism on throwaway status files in your
scratch directory with `--interval 5`, run the same way as the real ones: a sampler with `--synthetic-alert` delivers an
`ALERT`; a sampler killed through the `pid` in its status file is reported as an exit; a sampler with `--stall-after 2`,
watched by its own observer armed first, produces `STALE` within two intervals of the sample it missed. Stop the
throwaway runs afterwards.

**Acting on it**

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is an instruction to act. Stop launching
  delegates, remove worktrees and build caches this run owns and no longer needs, and wait for or stop the delegate most
  likely responsible. Resume launches only when `check` passes. If nothing this run owns can free enough, log it as a
  blocker and keep launches paused. A disk alert that can't be cleared is a reason to give the claim back
  (`plans/.agents/executing.md`, the paragraphs after step 12).
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses launches until monitoring is back and `check` passes. Stop a hung sampler before starting another, so that two
  never write the same status file. If a sampler dies again before writing a sample, or a source stays unreadable after
  a restart, log it as a blocker and retry only at the next natural boundary.
- `RECOVERED` and `FRESH` need nothing beyond that `check`.
- Run `watchdog check --status <file>` before every new workload launch and at natural boundaries (a delegate returning,
  a PR finished, a handoff).

**Lifecycle.** Log the monitor handles, the status and watched paths and the delivery mechanism, and carry them in every
handoff note. If the status file's heartbeat is fresh when a session starts, an earlier session's monitors still run:
stop them through the logged handles, or else through the `pid` in the status file, before starting your own. Ignore
callbacks from runs this session didn't arm. A resumed session starts its own watchdog and runs `check` before its first
launch, because an alert already delivered isn't repeated. Stop the watchdog when the plan closes, whether it delivered,
blocked or gave its claim back.

### PR discipline

- Use the `jjstack` skill. One change, one bookmark and one PR per numbered PR below, stacked linearly. Bookmarks are
  `plan/dictation-kept-recording-follow-ups/<nn>-<short-name>`, with the names given below.
- The base is `main@origin`, or this plan's own open PRs on a resume, never another plan's PRs
  (`plans/.agents/executing.md`, "Executing one plan", step 6). Once it is set up, stay on it. Don't rebase onto
  `main@origin` between PRs, because `main` moved, or before delivery. The landing monitor does the one rebase.
- PRs stay drafts. Never mark one ready and never merge one.
- Before every push of a bookmark, do what step 9 of that file says, the claim check included.
- If a PR of this stack needs correcting, restructure that PR instead of stacking a correction on top. That covers PRs
  an earlier session built. Don't add code in one PR that a later one deletes.
- Commit messages and PR titles, changelog fragments, and the choice of validation follow `AGENTS.md`, "Conventional
  Commits", "Changelog fragments" and "Tests and validation", and the files those sections name, as they stand when you
  execute.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit pages under `website/src/content/docs/` or anything under `scripts/docs-shots/`. This work doesn't change
  the custom-agent contract, so its exception doesn't apply.
- Keep personal data, host names and local paths out of commits, PRs, Blocked questions and the report
  (`plans/AGENTS.md`, "Public-repo hygiene").

### Review gate

Before finishing any PR, have its changes reviewed by one single fresh-context agent on **`opus` at `high` effort**.
This is an explicit demand of the maintainer for that model and effort, not a unit to pick a model for. Launch it
natively or through `scode-harness-shellout`, whose harness files own the launch mechanics. It runs no skill and no
swarm. "Fresh context" means that it starts with none of your conversation.

Its prompt gives the root of the checkout, the commit range or bookmark to review, this goal file, the file its findings
go to, and this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

For changed tests and fixtures, also give the reviewer `.agents/test-authoring.md` verbatim, as `AGENTS.md`, "Tests and
validation", requires. Address what the review finds before moving on, and finish it before launching a PR's
spec-compliance review.

### Decision logging

Log major design decisions in the working log as they happen, under a scannable `DECISION` label with the alternatives
you considered, above all those that could reasonably have gone another way. An unlogged decision is a hidden one.

### Unattended fallback

Nobody watches this run. Never ask the maintainer anything in conversation: no direct question, no question tool, no
approval or plan-mode prompt, no optional offer or menu of next steps, and no turn that ends waiting for a confirmation.
Every fork goes one of two ways:

- **It is yours to decide.** Routine implementation forks within the agreed scope: take the option that best fits this
  plan, its Decisions and the specs, log it as a `DECISION`, and carry on. Remove planner-invented machinery that turns
  out to be unnecessary when the requested behavior and the repository's constraints still hold.
- **It is a block.** Only the maintainer can decide a material scope expansion, a weakened guarantee, an omitted
  required behavior, or an unlisted rule change that `.agents/spec-compliance-review.md`, "Rules that need the
  maintainer", covers. Neither a review finding nor a log entry authorizes one. Finish the independent authorized work,
  then block per `plans/.agents/executing.md`, "Executing one plan", step 10. That is the only way a question reaches
  the maintainer.

Things the maintainer should know, optional ideas and possible follow-ups go into the report as statements. They are
never a reason to stop, ask or block. If a later Decision reduces the scope, rewrite the active obligations and remove
the excluded code and checks. Don't send a notification for a block or a delivery (`plans/AGENTS.md`, "Notifications").

### Done criterion

The goal is achieved when all five PRs exist as an open, linear stack, each has passed its review gate, and the latest
`## Decisions` entry of this file, if any, is satisfied. Open means not merged. Delivering the report is your closing
step under `plans/.agents/executing.md`, "Executing one plan", steps 11 and 12, not part of the goal.

## Where the requirements come from

The four sources below differ in weight. A reviewer may challenge the planner's choices. Nobody but the maintainer can
change the first two, and the specs hold the third.

### 1. The TODO entries, verbatim

These are in `TODO.md`, under `## Plan follow-ups`. The `pf-` numbers are this plan's labels and don't appear there.

**`pf-057`**

> - **Stop Settings and session-bar microphone menus from auto-continuing an idle kept recording.** Choosing a
>   microphone in Settings or the session bar should only save your preferred microphone (and switch an already-live
>   recording). Only the kept recording bar's own **Mic** button or **Continue** should start recording again on an idle
>   kept recording. Update the product rule and test that currently expect Settings to restart an interrupted recording.
>   From plan `keep-dictated-speech`.

**`pf-058`**

> - **Ignore the second click of a double-click on kept-recording controls and distinguish Dismiss from Discard.**
>   Ignore the second click of a double-click (`first_click_only(true)`) on **Discard**, **Send**, and **Continue** in
>   the kept recording bar and on **Discard** and **Send** in kept-recording window notices so another recording sliding
>   into the same spot is never deleted or sent by accident, while keeping a single deliberate Discard immediate. Also
>   rename **Dismiss** on kept-recording window notices (for example to **Hide notice**) and visually separate it from
>   **Discard** so hiding a notice is not confused with permanently deleting speech. From plan `keep-dictated-speech`.

**`pf-059`**

> - **Warn clearly when a kept dictation recording may be missing audio.** Reword the recovery message on the kept
>   recording bar and window notice for recordings recovered after closing without a clean stop so it warns plainly that
>   the ending may be missing (without attempting to write a new marker to a full disk). Also warn while actively
>   dictating if saving audio to disk fails, and remember that save failure even if disk space frees up before a normal
>   stop so an ordinary stop reason (such as switching sessions) cannot hide that part of the recording was not saved.
>   From plan `keep-dictated-speech`.

**`pf-060`**

> - **Finish pending local dictation deletions on ordinary Quit.** Make deliberate Discard and completed dictation
>   delivery survive an immediate ordinary Quit so a just-discarded or just-sent recording does not reappear as unsent
>   on next start. Remove audio samples before metadata, ensure queued background writes cannot recreate a deleted
>   recording, and settle pending local deletions during ordinary Quit without waiting on unfinished network uploads or
>   noticeably delaying Quit. From plan `keep-dictated-speech`.

**`pf-061`**

> - **Make Cancel and Escape while continuing a kept recording drop only newly added audio.** When you click
>   **Continue** on a kept recording and then press **Cancel** or **Escape**, drop only the audio added since
>   **Continue** and return to the kept recording instead of deleting the entire recording. Keep **Discard** on the kept
>   bar deleting the whole recording, and keep **Cancel** and **Escape** during a first, uninterrupted recording
>   discarding all of it. On 2026-12-25 the maintainer adopted the council's reserved recommendation for this change,
>   revising the earlier approved plan rule (`R-2P4J5` / `keep-dictated-speech`). From plan `keep-dictated-speech`.

### 2. Maintainer decisions

Settled at planning. Don't reverse them silently.

- `pf-061` was adopted on 2026-12-25, as its entry says.
- No-workhorse mode, and the review gate on `opus` at `high` effort.
- The spec updates that follow from this plan are authorized, as listed under "Must change".
- The planner's proposed defaults were accepted as proposed, among them these user-visible ones:
  - The renamed button is **Hide notice**. It stays rightmost, where other notices have **Dismiss**, with a thin divider
    between it and **Discard**.
  - Cancel and Escape restore the kept recording however it was continued, by **Continue** or by the **Mic** menu on its
    bar.
  - The missing-audio warning also appears on the notice for a recording whose session is gone, and it stays after the
    recording is continued.
  - While the same Farhelm is still running after a failed save, it says only that the recording isn't saved, because
    nothing is missing yet.
  - A deletion that fails or runs out of time during Quit is only logged, and the next start offers the recording again.
  - After a cancelled continuation, a notice the user had hidden can appear again, because the recording stopped again.
  - The double-click guard covers exactly the five buttons the TODO entry names, not the live recording's own **Send**.
- This plan depends on no other plan.

### 3. Binding repository constraints

- The module spec tree. Before you change anything, run `scripts/spec-for` on the paths the PR touches, read its
  must-read list in full, and read the detail of the rules your work touches. "Must honor" below lists the rules found
  at planning.
- `AGENTS.md`, above all "The live install is off-limits", "Sharing the machine with other agents", "Agent scratch
  space", "Code rules", "Frozen material" and "Tests and validation".
- `.agents/test-authoring.md`, `.agents/test-evidence.md` and `.agents/validation.md`.
- GPUI gives quit handlers at most 200 ms, blocks the main thread meanwhile, and polls nothing on it. PR 4 is shaped
  around that.

### 4. Choices the planner proposed

These are the planner's, with reasons. A simpler design that keeps the first three sources whole may replace one, after
the scope reassessment below if the departure is substantial.

- Five PRs, one per TODO entry, so that each can be reviewed alone. PR 5 needs PR 4's writer.
- A border on the slot of **Hide notice** instead of a divider element, which could be left alone at the end of a
  wrapped line.
- An optional `incomplete` field in the saved description, instead of writing "no reason" after a failed write. The
  cheaper variant would later claim that Farhelm closed when it didn't, and would lose a host's error text (`R-0GZCQ`).
- Quit applies queued writes that stand ahead of a removal instead of skipping them. They belong to other recordings,
  since the deleted recording's own are skipped by its ID. At most one recording is live and queues about ten small
  appends a second. Skipping them would throw away speech the user is keeping and needs another flag shared with the
  writer. The 200 ms limit applies either way.
- One kind of change for a cancelled continuation, also when no audio had arrived, so that there is one path to count,
  finish and test. It costs one look at the file's length after a click on Cancel.
- Quit waits for the writer's own task. A separate completion channel isn't needed.

## Implementation outline

Everything is in the desktop GUI crate, `crates/gui/farhelm-gui/src/`. Code paths below are relative to that directory
unless they start elsewhere. There is no protocol, database, helm, supervisor or installer change.

**What it builds on.** `voice/recordings.rs` already has one app-wide holder of undelivered speech, a queue of changes
and one writer that applies them in order. `voice/files.rs` has the versioned description, the reasons a recording
stopped (`Stopped`) and a deletion that already removes the samples before the description. `voice/overlay.rs` draws the
live indicator, the kept bar and the microphone menu, `voice/notice.rs` the window notice through
`components/banner.rs`, and `voice/controller.rs` owns the microphone. `first_click_only` exists already. Extend these.
Build no second queue, writer, store or notice type.

**What is new.** One optional field in the description, one opt-in method on the banner, one kind of queued change, an
opaque checkpoint for a continuation, a set of deleted IDs and a count of unfinished removals. The writer moves from the
main thread to the background executor.

**Size.** Medium. About 400 to 600 lines without tests, specs and comments, and at least as many lines of tests. These
are estimates, not targets.

| PR | Lines without tests | What drives it                                                 |
| -- | ------------------- | -------------------------------------------------------------- |
| 1  | 30-50               | Threads one ID through the menu and deletes `choosing_for`     |
| 2  | 30-50               | Five one-line guards, one banner option, one golden            |
| 3  | 120-170             | One optional field, the live warning and its height budget     |
| 4  | 110-160             | The writer moves to the background executor; Quit waits for it |
| 5  | 110-170             | Checkpoint and revert                                          |

PR 4 carries most of the risk, and PR 5 depends on it.

### Scope reassessment

Before implementing a substantial departure from this outline, get a fresh-context review at your own model and effort.
A new store, recovery protocol or compatibility layer can signal such a departure, and so can a new mechanism that does
the job of an existing one, or a generalization this outline didn't plan. These are examples, not a blacklist. Repeated
corrective reviews of the same component also call for reassessing whether it is needed before another repair round. Use
an existing review or delegation checkpoint when it can answer the question. Don't review every helper.

Give the reviewer the TODO entries, the maintainer's decisions, this outline, the current diff and the proposed
departure (what changed, why it is necessary, which simpler alternative was ruled out), a private file in your scratch
directory for its findings, and this charter in full:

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

A close call between reuse and duplication is yours when every option stays within the agreed scope: decide it after the
reassessment and log it as a `DECISION`. Anything beyond that falls under "Unattended fallback". Give sub-agents bounded
units within this outline. A new mechanism it doesn't have is outside their task: they leave that part unbuilt and
report it, with their checks and what is incomplete.

## The PR stack

In every PR:

- Make each spec and history edit that "Must change" assigns to it, in the same PR as the code that makes the old rule
  false. Update each edited rule's `enforced_by` with the tests named here.
- Edit the unreleased fragment `releasing/changelog.d/voice-dictation.md` in the same commit instead of adding a second
  one, since this amends unreleased work (`AGENTS.md`, "Changelog fragments"). If a stable release has shipped it by the
  time you execute, follow that section for released work.
- Give new code, private helpers and tests the documentation a reader needs to understand why they are there.

### PR 1, `01-mic-menus-no-auto-continue` (`pf-057`)

**Code**

- `voice/overlay.rs`: replace `continues: bool` on `Picker::Kept` with `continues: Option<RecordingId>`, set to the
  drawn recording's ID when its reason is a microphone problem (`Stopped::microphone`). Pass it through `open_menu`,
  `Menu` and `save` to `controller::switch`. `Picker::Details` and `Picker::Recording` pass `None`. The ID is the
  recording the menu was drawn for, so a menu opened for one recording can't continue the next one (`R-G9KB0`).
- `settings.rs` (`save_choice`): pass `None`.
- `voice/controller.rs`: delete `choosing_for`. Besides the two callers above, two places in `session_pane/tests.rs` use
  it: the `choose_input` helper and `voice_a_choice_continues_only_the_recording_it_was_made_for`. `switch` keeps its
  own checks.
- Comments: `switch`'s doc links to `choosing_for`. Replace that sentence with "`about` is the kept recording whose bar
  the menu was opened from, if any (R-PPJJJ)." Update the doc of `Stopped::microphone` in `voice/files.rs` to name the
  kept bar.

**Tests**

- Update `voice_settings_switches_the_live_microphone_after_save`: a live recording still switches, and an idle kept one
  stays idle.
- Cover the session bar, the live indicator's menu and the kept bar.
- Turn `voice_a_choice_continues_only_the_recording_it_was_made_for` into the stale-menu test: open recording A's menu,
  let recording B, which a microphone problem stopped, take its place, and choose a device. B doesn't continue.

**Done when** only the kept bar's own **Mic** menu and **Continue** start an idle kept recording again, a microphone
choice in Settings or the session bar still switches a live one, and `choosing_for` is gone.

### PR 2, `02-double-click-and-hide-notice` (`pf-058`)

**Code**

- Put `.first_click_only(true)` on exactly five buttons: `voice-discard`, `voice-continue` and `voice-kept-send` on the
  kept bar, and Discard and Send in the window notice. **Open session**, **Hide notice** and **Mic** stay unguarded. A
  single deliberate Discard stays immediate.
- `voice/notice.rs`: rename **Dismiss** to **Hide notice**. It stays in the rightmost slot, where every other banner has
  its Dismiss.
- `components/banner.rs`: add an opt-in `pub(crate) fn separate_action(mut self)`. It puts `.border_l_1()`, a border
  color from theme tokens and `.pl(...)` on the existing wrapper of `self.action`, and only when there are lead actions.
  This is the pattern `components/radio_group.rs` uses for its own dividing border. Only the notice of a session that
  still exists uses it. The notice of a session that is gone has no **Hide notice**.

**Tests and golden**

- Double-click on the kept bar and in both kinds of notice with a second recording behind the first: the second one is
  untouched.
- The renamed button hides the notice and keeps the recording.
- Update the `kept_recording_notices` golden, look at the change, and publish it as `plans/AGENTS.md`, "Trivial fixes go
  in the work, not the report", describes for GUI goldens.

**Done when** the five buttons ignore the later clicks of a double-click, a single click works as before, and the notice
shows **Hide notice** set apart from **Discard**.

### PR 3, `03-missing-audio-warnings` (`pf-059`)

Two different facts must not be mixed up:

- _Not saved in this run._ A write failed, but every sample is still in memory and Send uploads all of it. Say only that
  it isn't saved and that quitting loses it. The bar and the notice already do (`saved`).
- _May be missing._ A later start read a recording from disk that lacks its ending or a part. Only the description that
  start read can say so.

**Code**

- `voice/files.rs`:
  - Reword `Stopped::Closed` to say that the end may be missing, for example "Farhelm closed while you were recording,
    so the end may be missing."
  - Add `#[serde(default)] pub incomplete: bool` to `Description`. The version stays 1.
  - `read_one` also sets `incomplete` when it turns a missing reason into `Stopped::Closed`. A later Continue and an
    ordinary stop then can't hide the gap, and `incomplete` is the only thing a surface has to look at.
  - `Stopped::sentence(maybe_uploaded, incomplete)` adds the missing-audio words, except for `Closed`, which already has
    them. One shared phrase serves the notice of a gone session, which shows no reason.
- `voice/recordings.rs`: once a write for a recording has failed, the writer sets `incomplete` on every description it
  writes for it afterwards. Nothing clears it. `Kept` and `Waiting` carry `incomplete` from the description in memory,
  so it is set only for a recording that a start found. Add `is_saved`.
- `voice/notice.rs`: both kinds of notice warn, with a host's words still isolated from ours (`R-V21EK`).
- `voice/controller.rs`: add `Status.not_saved`, computed in `status(cx)` through `is_saved`. Both surfaces already
  watch the recordings, so a failed write redraws them today.
- `voice/overlay.rs`: an amber line in the live indicator, as an element of its own with `Role::Status` and
  `Live::Polite`. It isn't part of the readiness words, so those aren't announced again.
- The height budget (`composer_room`) grows only while the line shows:
  - Beside a question no live form may become taller than the 66 px that `composer_room` documents, since this warning
    stays until the recording ends.
  - During a hold (64 px today) the cancel hint and the warning share one line's height, which scrolls if they don't
    fit. Both stay exposed to assistive technology.
  - The hands-free form is 57 px today, so a 17 px line of its own doesn't fit either. Put a short form of the warning
    in a row that is already there, with the full words in its hover help and accessible name.
  - If a taller form turns out to be necessary, show that the request, its answers and the draft still fit at 720×560
    with the largest text size (`R-F20D9`).

Write no marker to a full disk, and retry nothing (`R-DCCV6`).

**Tests**

- `version_one_descriptions_stay_readable` also covers a description without the field.
- A write fails, the disk recovers, and the user switches sessions: this run says "not saved" and claims no gap. After
  reopening the folder, the bar and the notice say that a part may be missing.
- A recording found without a reason still warns after Continue and an ordinary stop.
- The notice for a gone session warns in both cases. A host's error stays isolated.
- The live warning is announced once and doesn't repeat readiness.
- `composer_room` with the warning in all live forms, including `asking`, a held modifier and `not_saved` together.
- NOTE: without a recordings folder every recording counts as not saved (`R-37E83`), and most GUI tests open none. They
  will now show the warning. Give them a folder where the warning isn't the point.

**Done when** a recovered recording with a gap says so on the bar and in both notices and keeps saying so, a failed save
warns during dictation, and nothing claims a gap while all the audio is still in memory.

### PR 4, `04-quit-pending-deletions` (`pf-060`)

NOTE: The writer is a main-thread task today (`cx.spawn` in `Recordings::open`), and only each single file operation
runs in the background. A quit handler that waited for it would wait the full 200 ms and still delete nothing, because
the main thread is blocked meanwhile. The writer has to move first.

**Code** (`voice/recordings.rs` unless named)

- Run the writer's whole loop, starting with `folder.read()`, as one task on GPUI's background executor, held in
  `_writer`. It never touches `App`. It sends what it found at the start, each first failed write and each failed
  deletion over a channel to a small foreground task (also held), which calls `offer` and `not_saved` or posts the
  notice. The writer already logs every failure itself, so during Quit, when the foreground task can't run, the log has
  it.
- Reading still comes before any write, and there is still one writer that applies changes in order.
- `take` remembers the deleted ID in a set shared with the writer. The writer skips anything still queued for that ID
  except its deletion, and forgets the ID afterwards, so that a deletion doesn't wait behind the recording's own writes.
- Count the removals that are queued and not finished (`pending_removals`). Raise the count before queueing and take it
  back if queueing fails, so that a holder without a folder never waits. Lower it exactly once per removal, whether it
  was applied, skipped or failed.
- `quit(cx)` stays as it is: synchronous, and it only marks that Farhelm is quitting. It must not close the queue.
  `quit_when_closed` in `desktop.rs` calls it before the shutdown begins, and a delivery can still finish in between.
  That call doesn't change.
- Add `finish_deletions_on_quit(cx) -> impl Future<Output = ()>`. It calls `quit(cx)` and closes the queue. With no
  pending removal it is ready at once. Otherwise it takes the writer's task and waits for it. The writer stops as soon
  as the queue is closed and no removal is pending.
- `quit_handler` in `bootstrap.rs`: return that future, after the existing calls in their existing order (`R-ZD3T1`).
- Never wait for an upload.
- Comments: the sentence "never at quit" in the module doc, and the doc of `upload_unattended`, whose last sentence
  becomes "Then nothing starts, and the recording stays for the next start." The reason set there no longer always
  reaches the disk.

**Tests**

- Discard, and separately a completed delivery, behind queued writes and followed directly by `TestAppContext::quit()`,
  leaves neither file. Don't call `run_until_parked()` between the removal and the check. It runs foreground tasks, so
  the test would pass with today's writer too.
- Set a fixed budget with `set_block_on_ticks`. The test scheduler otherwise gives a timed wait a random number of
  steps, from 0 to 1000, and a correct drain would sometimes fail.
- Without a folder, and with nothing pending, Quit ends at once.
- `quit(cx)` followed later by `finish_deletions_on_quit(cx)` works, with a deletion in between.
- An unfinished upload doesn't hold Quit up.
- A deletion that fails during Quit: Quit ends in time, and the next start offers the recording.

**Done when** a discarded or delivered recording is gone from disk after an immediate Quit, no queued write can bring it
back, and Quit waits for nothing else.

### PR 5, `05-cancel-continue-reverts-new-audio` (`pf-061`)

**Code**

- `recordings::resume` returns an opaque `Continuation` (fields private to `recordings.rs`): the number of samples, the
  reason, `uploaded` and `maybe_uploaded` from before Continue. `Capture` holds it, also across a live microphone
  switch. Send and every interruption drop it, so they keep old and new audio as today. Both **Continue** and the kept
  bar's **Mic** go through `reopen`, so both get it.
- `controller::cancel` calls `recordings::revert(id, checkpoint, cx)` if there is one, and otherwise `take` as today.
- `revert` cuts the samples in memory, restores the three fields, and sets `dismissed = false` and `news = true` as any
  stop does. Without that, a notice the user had hidden would stay hidden although the recording stopped again.
- `revert` queues one `Change::Revert { samples, description }`, also when no audio had arrived. The writer shortens
  `<id>.pcm` if it is longer than that, and then writes the description. It never lengthens a file, since one that is
  already shorter lost its tail to a failed write. The change counts in `pending_removals`, so Quit waits for it as for
  a deletion. The writer still skips it for a deleted ID. After a failed write it is applied like any description, with
  `incomplete` set, and clears neither `incomplete` nor the failure.
- `Status.continuing` changes the help of **Cancel** to "Discard newly added audio and return to the kept recording". A
  first recording keeps today's text.
- Comments: the doc of `controller::cancel`. In `append`, after "The host's copy ends where the last take did.", add "A
  cancelled continuation restores what this clears (R-37E83)."

**Tests**

- Cancel and Escape while continuing: with and without new audio, after a live microphone switch, and when continued
  from the bar's **Mic**. The old length, reason, `uploaded` and `maybe_uploaded` are back in memory and on disk. This
  updates `voice_discarding_deletes_the_recording_from_disk`.
- Continue, new audio, Cancel behind a queued write, then `quit()` directly (same rules as PR 4's tests), then reopen
  the folder: the recording is as it was before Continue.
- Upload without delivery, Continue, new audio, Cancel, Send: no second upload. Put it in `session_pane/tests.rs`, so
  that the plan touches nothing in the terminal module.
- Hide the notice, Continue, Cancel, switch away: the notice is back.
- After an earlier failed write, revert neither lengthens the file nor clears `incomplete`.
- An interruption while continuing keeps old and new audio. Cancel and Escape during a first recording, also after a
  live microphone switch, and Discard on the bar still delete everything.

**Housekeeping, in this PR because it is the stack's last code PR**

- Remove all five covered entries from `TODO.md`, `## Plan follow-ups`: the ones quoted above as `pf-057` to `pf-061`.
  Leave the neighboring entry about verifying the rewritten Mac microphone capture live on a real Mac. This plan doesn't
  cover it.
- Optionally add one line to `website/docs-notes.d/voice-recordings-are-kept.md`: while continuing a kept recording,
  Escape and Cancel drop only the new audio (`R-2P4J5`). Its current sentence reads as if they always discard
  everything.

**Done when** Cancel or Escape on a continued recording returns the earlier one unchanged, in memory, on disk and after
an immediate Quit, and the five TODO entries are gone.

### Review feedback queue

Planning found no item in `review_feedback_queue/` that this plan fixes. If a PR does fix one, that same PR removes the
item, or narrows it if the fix is partial, following `review_feedback_queue/AGENTS.md`.

### For the report

- The second click of a double-click on **Continue** may land on the live indicator's own **Send**, which takes the
  bar's place. The TODO entry names five guarded buttons and this isn't one of them, so it stays out. Mention it if the
  buttons turn out to overlap.
- After a failed write in audio that is then cancelled, the kept recording still says "not saved" and later "may be
  missing", although the kept part is whole. That is cautious, only a disk failure gets there, and it is accepted
  (`R-DCCV6`).

## Spec compliance

The execution-time review is the one in `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11. When to
repeat it is decided by `.agents/spec-compliance-review.md`, "Repeating a review". Every PR here edits a spec file, so
every PR gets the step 8 review.

A rule change that isn't listed here and that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that
need the maintainer") is a block. Any other unlisted edit is made and reviewed on its merits as an explicit co-change.
Verified local corrections to text and specs don't restart ordinary code review, scope reassessment or unaffected
runtime checks.

### Must honor

**Root rules**

- `R-NVVVC`: clean up on the quit path, with work that can run while the main thread is blocked.
- `R-7NVTN`, `R-CH45P`: no start-up sweep, lock or ownership marker.
- `R-4DGJ9`, `R-F64VS`, `R-SMCM7`, `R-STXSN`: reconcile every rule and history entry that depends on a changed decision.
- `R-QDBET`, `R-5HAG9`, `R-YNDD0`: Rust only, `tracing` for failures.
- `R-0GZCQ`: show every failed save. A removal that fails during Quit may only log, as `R-3J7J9` and `R-37E83` will
  state.
- `R-DCCV6`: no retries, no disk recovery, no marker on a full disk.
- `R-KJ5VF`: Discard and Send behave the same on the bar and in the notice.

**Dictation, keyboard and settings**

- `R-6VHWT`: a held modifier's cancel gesture still discards its recording. Typing stays live hands-free.
- `R-MC1DX`, `R-D30DP`, `R-27FD6`, apart from the wording listed below: the ten-minute automatic send, the ten-second
  close limit, the second-copy warning, reuse of the host's copy, and the Enter and draft guards.
- `R-Y35VV`, `R-REG31`, `R-DK175`: Escape and its half-second guard while continuing, no keys for a kept recording,
  focus back after the microphone menu.
- `R-R6TZG`, `R-AMCX3`: every new warning is exposed. The live one is announced once. Notices are announced by their
  words only.
- `R-GP73S`, `R-MX3GK`, `R-2743Q`, `R-ZAXXN`, `R-9VCZC`, `R-FN7TM`: microphone saves, their failures and superseded
  results as today.

**Connection, durability, uploads and security**

- `R-G9KB0`: menus and buttons act only on the recording they were drawn for.
- `R-2N7QS`, `R-TQH4R`, `R-EYM56`: a connection reset keeps recordings and their warnings, and isn't a Quit.
- `R-KD04V`, `R-J76YW`, `R-F15FJ`, `R-ZX8CM`, `R-YT23K`, `R-XRNS6`, `R-97RYH`, `R-B403W`: menus close on a reset, the
  microphone stays a helm preference, act only on a confirmed save, no lost-reply machinery.
- `R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-CC2S1`: the format stays readable both ways, nothing the user kept is lost,
  recordings stay out of exports.
- `R-WP6AH`, `R-W5BYY`, `R-ZBSXP`: wait for no upload or request at Quit.
- `R-PHJV3`: queue every removal at once. Quit only finishes them, inside 200 ms.
- `R-AM9XZ`, `R-APDH7`: release the sandbox hold when a continuation is cancelled, and take none for saving a
  preference.
- `R-07RYQ`, `R-2CQ24`: escape host text. Files stay 0600 in a 0700 folder, also after shortening.
- `R-WDP2K`: the recordings folder keeps its place and owner, without a lock.
- `R-D864S`, `R-TQJ0F`: voice preferences keep their shape and validation.

**Surfaces**

- `R-F20D9`, `R-Q52B9`: request, answers and draft still fit with the new warning, also during a hold.
- `R-ZXHK1`, `R-V21EK`, `R-N9C6S`, `R-95RYK`, `R-NJES0`, `R-CEG08`: theme tokens, isolated host text, updated golden,
  accessible names, click behavior.
- `R-48FS7`, `R-M97AP`, `R-V5WP6`, `R-PNXHJ`, `R-X7RG1`, `R-AVV1M`: the notice center owns the notices, existing styles,
  Escape order, short help.
- `R-54985`, `R-60DWB`, `R-8GH0R`, `R-C6Q1P`: dictation stays out of the key-capture slot, and menus return focus.
- `R-VZAZZ`, `R-W8J6F`, `R-4J7VJ`, `R-7WYCK`, `R-RKT1Z`, `R-SWD0C`, `R-8SP9C`, `R-1W0T8`: dictation only on macOS, one
  quit path, hover help on changed buttons, existing button tiers, unchanged shortcut list.
- `R-F7DP1`, `R-0Y33Y`, `R-PFA82`, `R-67WK1`, `R-P63VN`, `R-XMES4`, `R-X11XS`, `R-14JB5`, `R-E29QB`, `R-B37QE`,
  `R-8XZ82`, `R-46MDH`: bottom-bar button, interaction reporting, reset ownership, Escape before clearing marks, no
  terminal composer, full session keys.

**Code**

- `R-ZD3T1`: keep the order of bootstrap's calls when its quit handler gets something to wait for.
- `R-8MRC4`, `R-4K6V3`, `R-G645K`, `R-WKWRY`: run the writer on GPUI's background executor as a held task. No threads,
  sleeps, detached tasks, `unwrap` or `expect`. Clippy stays clean.
- `R-WJQ5D`, `R-EX0PX`, `R-QSGV2`: input lookup, audio format and limit, and modifier tracking as they are.

### Must change

"Maintainer-confirmed" means that the maintainer decided that change itself. "Routine" means that it follows directly
from the TODO entry named, and is covered by the maintainer's authorization of the spec updates in this plan. Only the
text quoted as current changes. The rest of each rule stays. No rule is added or removed, so no ID is minted or retired.

**1. `R-PPJJJ`** (`CONTRACT/voice-dictation.md`, PR 1, `pf-057`). Routine.

- Summary. Current: "Choosing a microphone then continues it hands-free." New: "Choosing a microphone from the kept
  recording's bar then continues it hands-free; Settings and the session bar only save the choice and switch an
  already-live recording."
- Detail. Current: "Only choosing a microphone or pressing Continue resumes it, hands-free." New: "Only choosing a
  microphone from the kept recording's bar or pressing Continue resumes it, hands-free. Settings and the session details
  bar only save the choice and switch an already-live recording."

**2. `R-3J7J9`** (`CONTRACT/voice-dictation.md`, PRs 1 to 5, all five entries). Routine.

- PR 1, detail. Current: "Choosing a microphone continues it too, but only if a microphone problem stopped it
  (R-PPJJJ)." New: "Choosing a microphone on its bar continues it too, but only if a microphone problem stopped it
  (R-PPJJJ)."
- PR 2, detail:
  - Current: "with Open session, Discard and Dismiss". New: "with Open session, Discard and, set apart from it, Hide
    notice".
  - Current: "Dismiss discards nothing." New: "Hide notice discards nothing."
  - Current: "comes back even after a Dismiss, and can't be dismissed". New: "comes back even after Hide notice, and
    can't be hidden".
  - Current: nothing about double-clicks. Add: "Discard acts at once. The later clicks of a double-click on Discard,
    Continue or Send, on the bar or in a notice, do nothing (R-6V6DF)."
- PR 3, summary. Current: "Its session shows why it was kept, its length, Send, Continue and Discard." New: "Its session
  shows why it was kept, its length, Send, Continue and Discard, and warns plainly if it was recovered and audio may be
  missing."
- PR 3, detail. Current: "If the disk can't take the recording, go on in memory and say that quitting loses it." Keep it
  and add after it:

  > A later start has only what was saved. If Farhelm closed before the recording stopped, or a part couldn't be saved,
  > the bar and the window notice (also the one for a session that is gone) say plainly that the end or a part may be
  > missing. A normal stop afterwards, or Continue, doesn't take that warning away. A disk that takes nothing more can't
  > record that a part is missing, so then the warning may be absent (accepted, R-DCCV6).

- PR 4, detail. Current: "Then delete the copy on this computer." Keep it and add after it:

  > Quit still finishes deleting what was discarded or delivered, in the short time it has and without waiting for
  > uploads (R-WP6AH). A deletion that fails or takes longer then goes unmentioned, since the window is closing, and the
  > next start offers the recording again (R-37E83).

- PR 5, detail. Current: "It hides the notice until the recording stops again or Farhelm restarts." Keep it and add
  after it: "Cancelling a continuation counts as stopping again."

**3. `R-6V6DF`** (`CONTRACT/keyboard-focus.md`, PR 2, `pf-058`). Routine.

- Summary, in the list of what the later clicks of a double-click don't do. Current: "close no further tab (R-Z8SP5) and
  reach nothing under the file status line". New: "close no further tab (R-Z8SP5), discard, continue or send no kept
  recording (R-3J7J9) and reach nothing under the file status line".

**4. `R-EF4P7`** (`CONTRACT/voice-dictation.md`, PR 3, `pf-059`). Routine.

- Current: the rule says nothing about a failed save while recording, in summary or detail.
- Summary. Add: "If saving audio to disk fails while recording, warn and announce it once without disturbing readiness."
- Detail. Add: "If the recording can't be saved to disk while it goes on, show an amber warning in the indicator that
  quitting loses it, without resizing the terminal. Expose it as a status of its own (`Role::Status`) and announce it
  once, without announcing readiness again."

**5. `R-37E83`** (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`, PRs 3 to 5, `pf-059` to `pf-061`). Routine.

- PR 3, detail. Current: "Neither a chunk nor a write redraws anything." New: "Neither a chunk nor a successful write
  redraws anything. The first failed write does, so that the indicator and the bar can warn."
- PR 3, detail. Current: "After a failed write, stop appending to that recording's file, so that a gap can't pass for
  continuous speech, and report the recording as not saved." Keep it and add after it: "Descriptions written after that
  say that the recording is incomplete, and so does a start for one without a reason. Nothing clears that, so that a
  later start can warn (R-3J7J9). The field is optional: an older app ignores it."
- PR 4, summary, whole. Current:

  > One app-wide holder owns undelivered recordings, their files and their uploads, and outlives views and connection
  > resets. The host supplies the folder. Files are 0600 in a 0700 folder: a versioned description, written first and
  > deleted last, and raw samples, appended off the main thread about every 100 ms. Quit writes nothing extra. Start
  > reads them, deletes nothing and sends nothing.

  New:

  > One app-wide holder owns undelivered recordings, their files and their uploads, and outlives views and connection
  > resets. The host supplies the folder. Files are 0600 in a 0700 folder: a versioned description, written first and
  > deleted last, and raw samples, appended off the main thread about every 100 ms. A queued write never brings back
  > audio that was thrown away or delivered. Quit saves nothing extra. It only finishes removing such audio, as far as
  > GPUI's 200 ms allow and without waiting for uploads. Start reads the files, deletes nothing and sends nothing.

- PR 4, detail. Current: "One writer applies the queue in order." Keep it and add after it: "It runs off the main
  thread, because GPUI blocks that thread while it waits for quit handlers."
- PR 4, detail. Current: "If a deletion fails, a window notice says that the recording will be offered again at the next
  start." Keep it and add after it: "During Quit only the log says so, because the window is closing."
- PR 5, detail. Current: "until more audio is added". New: "until more audio is added and kept".
- PR 5, detail. Current: nothing about a cancelled continuation. Add: "Cancelling a continuation (R-2P4J5) cuts the
  samples back to their earlier length before it writes the earlier description back. In the other order, a crash could
  leave a host copy named for audio it doesn't have. Never lengthen a file that is already shorter: a failed write left
  it so. Quit finishes this like a deletion."
- PR 5, module overview above the summary. Current: "unless the recording was continued". New: "unless more audio was
  kept on the recording".

**6. `R-06NS4`** (`crates/gui/farhelm-gui/src/voice/INTERNALS.md`, PR 4, `pf-060`). Routine.

- Summary. Current: "Quit stops even pending opens without waiting. Audio already saved is kept." New: "Quit stops even
  pending opens without waiting for permission, native cleanup or uploads. Audio already saved is kept, except what was
  thrown away or delivered (R-37E83)."
- Detail. Current: nothing about removals. Add: "What Quit still removes from disk is in R-37E83."

**7. `R-2P4J5`** (`CONTRACT/voice-dictation.md`, PR 5, `pf-061`). Maintainer-confirmed: adopted on 2026-12-25.

- Summary. Current: "Only Cancel, plain Escape while recording (after keyboard capture, focus-taking layers and the
  half-second guard; also cancel any sidebar drag or Shift sweep), Discard and a held modifier's cancel gesture
  (R-6VHWT) throw speech away." New: the same sentence, with this added after "throw speech away": "; while continuing a
  kept recording, Cancel and plain Escape drop only the newly added audio and return to the kept recording".
- Detail. Current:

  > Cancel, or plain Escape while recording, discards the recording without uploading and closes the microphone. For a
  > continued recording that includes what was kept before. Discard throws away a kept one (R-3J7J9), and the cancel
  > gesture of a held modifier an open one (R-6VHWT).

  New:

  > Cancel, or plain Escape while recording, closes the microphone without uploading. It discards the whole recording
  > unless this is a continuation of a kept one (by Continue or the microphone choice on its bar). Then it drops only
  > the audio added since, also across a live microphone switch, and the kept recording is back as it was, with its
  > reason and what is known about a copy on the host. Quit doesn't bring dropped audio back, within the limits R-3J7J9
  > gives for a deletion. Discard throws away a kept recording whole (R-3J7J9), and the cancel gesture of a held
  > modifier an open one (R-6VHWT).

**8. `R-22S1P`** (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`, PR 5, `pf-061`). Routine.

- Summary. Current: "only cancellation discards the audio already received." New: "only cancellation discards audio: all
  of a first recording, or only the newly added audio while continuing a kept one, which it returns to."
- Detail. Current: "Only cancellation discards the audio already received." New: "Only cancellation discards audio
  already received: all of it on a first recording, or only the newly added audio while continuing a kept one (by
  Continue or the microphone choice on its bar), which it returns to (R-2P4J5, R-37E83)."

**9. `R-D30DP`** (`CONTRACT/voice-dictation.md`, PR 5, `pf-061`). Routine.

- Summary. Current: "without uploading again unless the recording was continued." New: "without uploading again unless
  audio was added to the recording since."
- Detail. Current: "If the user continued the recording since, the host's copy lacks the new part, so that Send uploads
  the whole recording again." New: "If the user has added audio since, the host's copy lacks the new part, so that Send
  uploads the whole recording again. Audio dropped by Cancel or Escape doesn't count (R-2P4J5)."

**10. `R-27FD6`** (`CONTRACT/voice-dictation.md`, PR 5, `pf-061`). Routine.

- Detail. Current: "or uploads the whole recording again if the user has continued it (R-D30DP)." New: "or uploads the
  whole recording again if the user has added audio since (R-D30DP)."

**11. `R-MC1DX`** (`CONTRACT/voice-dictation.md`, PR 5, `pf-061`). Routine.

- Detail. Current: "until audio is added or the recording goes to another session." New: "until audio is added and kept
  (R-2P4J5) or the recording goes to another session."

**12. The voice module's manifest** (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`, PR 2, `pf-058`). Routine.

- Current: `implements_rules` doesn't list `R-6V6DF`. New: add `"R-6V6DF"` to it.

**13. The summary allowance for `CONTRACT/voice-dictation.md`** (`CONTRACT/index.md`, PRs 1 and 3). Routine.

- Current reason: "the summary of R-EF4P7, in the wording the maintainer approved with plan screen-readers-hear-changes,
  takes the part 126 bytes past the 5.0 KB summary cap". PR 1 already makes the number wrong.
- PR 1, new reason: "the summaries name every exception that would make them false on their own (what throws speech
  away, what starts a microphone), which takes the part past the 5.0 KB summary cap".
- PR 3: add "what may be missing" to the list in its parentheses.

**14. History.** Routine.

- `spec-lore/HISTORY.md`: PR 1 (`R-PPJJJ`, `R-3J7J9`), PR 2 (`R-3J7J9`, `R-6V6DF`), PR 3 (`R-3J7J9`, `R-EF4P7`), PR 4
  (`R-3J7J9`; say that Quit's 200 ms limit the promise), PR 5 (`R-2P4J5`, `R-3J7J9`, `R-D30DP`, `R-27FD6`, `R-MC1DX`; it
  narrows the 2026-12-24 entry "Only Escape, Cancel or Discard throws speech away").
- `spec-lore/crates/gui/farhelm-gui/src/voice/HISTORY.md`: PR 3 (`R-37E83`), PR 4 (`R-37E83`, `R-06NS4`), PR 5
  (`R-22S1P`, `R-37E83`).
- Source: only `pf-061` records a maintainer decision of its own, on 2026-12-25. For PRs 1 to 4 name the council's
  recommendation (`product-council/decisions/2026-12-25-keep-dictated-speech-review.md`) and the approval of this plan.
  Don't claim a separate confirmation.

### Concern answers

**Triggers in the root `INTERNALS.md`**

- `R-3BX7G` (supervisor wire), `R-6D400` (terminal and agent hosts), `R-RDJKN` (release site), `R-QMPWJ` (sessions from
  older builds), `R-C5698` (installer and updater): no. Nothing in those areas changes.
- `R-ZM4W8` (persisted state): yes. A recording's `<id>.json` gains an optional field, and its `<id>.pcm` can get
  shorter. Opened: `CONTRACT/durability-and-upgrades.md`, `CONTRACT/voice-dictation.md`,
  `crates/gui/farhelm-gui/src/voice/CONTRACT.md` (`R-37E83` covers the format), `crates/farhelm-desktop/CONTRACT.md` and
  both store contracts. No database or preference changes.

**Path-independent concerns** (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts")

1. What an older or newer component sees: yes. `incomplete` is optional in both directions. An older app that rewrites a
   description drops it, which is acceptable under `R-FZ8NX`. The `kept_recording_notices` golden changes.
2. What survives a restart: yes. Discarded and delivered recordings, and audio dropped by a cancelled continuation, stay
   gone after an ordinary Quit, within GPUI's 200 ms. This needs PR 4's background writer and PR 5's counted revert. A
   missing part is still reported after a restart. Opened: `R-NVVVC`, `R-7NVTN`, `R-PHJV3`, `R-06NS4`.
3. Installer, updater, Mac bundle, release site: no.
4. The CLI, or what an agent sees in its terminal: no.
5. Outbound connection, credential flow, trust decision, destructive action: yes, narrowing only. Two menus no longer
   open a microphone, double-clicks discard and send less, Cancel deletes less, and Discard is more reliable. Opened:
   `R-G9KB0`, `R-6V6DF`, `R-Y35VV`, `R-06NS4`.
6. A per-harness or per-provider branch: no.

Reassess each answer against the actual diff, as the review requires.

## Release note

No release note needed.

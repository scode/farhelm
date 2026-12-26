# Let ordinary file uploads finish across session switches

You are the executing agent for this plan. It is self-contained and self-resumeable: the same file starts the work or
resumes it, depending on what the plan's record and its open PRs show. Its slug is `background-file-uploads`. It depends
on no other plan.

## Goal

Today, opening another session cancels a file that is still uploading, along with every file waiting behind it. Make
ordinary file uploads go on in the background when the user switches to another session or tab, and keep the result for
their return: the path in a terminal, the attached file in a chat. Never type into a terminal the user isn't looking at.

What the user gets:

- Switching to another session or tab no longer cancels a file's upload. Files queued behind it go on in order.
- In a terminal, a path that arrives while the user is elsewhere is shown in the upload strip and never typed. If the
  user is back before the upload ends, the path is typed at the cursor as usual.
- In a chat, the file becomes a removable chip on the kept draft, whether or not the chat is on screen.
- An upload that fails while its terminal or chat isn't shown, or is dimmed under the unreachable-host card, posts a
  notice that stays until dismissed.
- A connection reset, Delete, Replace, a retired session, a closed or exited shell tab, and the recovery card still cut
  uploads off, and each cut-off upload is reported once. Quit still cuts uploads off at once and reports nothing.
- Dictated recordings behave as they do today.

### Acceptance criteria

1. Every behavior in the list above holds, for terminals, shell tabs and chats, and the deterministic tests of step 5
   cover it.
2. No path is typed, and no prompt is sent, into a terminal or chat the user has left, including when a new view
   attaches before the old one is dropped.
3. Each upload that finishes, fails or is cut off (other than by Quit) is reported exactly once: a path typed or shown,
   one chip, one strip line, or one notice.
4. An upload is ended because its session is gone only on proof that it is gone. A filtered list whose query hasn't been
   answered is not proof.
5. Quit waits for no upload and starts none.
6. Every rule under `### Must change` reads as planned, in the PR whose code makes the old text false, and
   `python3 -B scripts/spec-for check` passes.
7. The covered `TODO.md` entry and the review-queue item are gone, and the PR has its changelog fragment.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). Never try
an enclosing checkout after the nearest one fails.

Your first action is to confirm that this checkout has a remote pointing at `scode/farhelm`, over SSH or HTTPS, with or
without `.git`. If it doesn't, stop before the resume protocol, write nothing (the working log included), and say that
the goal has to start from a checkout of the project.

"The checkout the executing session runs in" means that checkout. Every project path in this file is relative to its
root. Read its state (commit, bookmarks, where `main` is) when you start. This file records none of it.

## Resume protocol and working log

The working log is `log.md` in the plan's record, `plan/background-file-uploads`. After claiming the plan, run
`cargo xtask records path plan/background-file-uploads` from the checkout root. It prints the record's directory. Right
after the checkout check, invoke the `agent-resumeable` skill with the absolute path of the `log.md` in that directory.

- If the log exists, read all of it and resume where the last session stopped, checking it against version control and
  the open `plan/background-file-uploads/*` PRs. GitHub is authoritative for what was pushed. Don't start over.
- If it doesn't exist, this is a fresh start and the skill creates it.

Never create a log beside the checkout. The record's rules (who writes it, when it is pushed, what goes in `notes/`) are
in `plans/.agents/outside-files.md`, "Files outside the repository" and "When records are pushed". Setup, claims,
pushes, blocking and closing follow `plans/.agents/executing.md`, "Executing one plan".

## Execution mode: no-workhorse

The maintainer chose this mode explicitly.

- Send no unit of your own decomposition to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this is
  the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine. Consider them when they are likely to finish the work sooner at the
  same quality. Concurrent agents that might conflict can work in separate worktrees or jj workspaces, placed per
  `AGENTS.md`, "Agent scratch space", whose results you merge back. You own the stack and every PR.
- Give a delegate a bounded unit within the outline. A new mechanism the outline doesn't plan is outside its task: it
  leaves that part out and reports the dependency, with its checks and incomplete work stated honestly.
- When a model isn't available as a native sub-agent type, launch it through `scode-harness-shellout`.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the rule
against delegating to another model or effort. None of them is routed through galaxy-brain:

- the resume check;
- the cold reads of a Blocked question and of the report;
- the spec-compliance review, one reviewer per shard;
- the final user-facing text review, hard-coded to `gemini-4-neon` at `high` through Antigravity.

The review gate and the scope reassessment below are independent reviews, not units of your decomposition. The gate runs
at the model and effort it demands, and scope reassessment at your own.

## Resource watchdog

Mandatory. Start it right after the resume protocol and before the first delegation, and keep it running for the whole
run. It is the Deno script `scripts/watchdog` bundled with the `scode-build-goal` skill. Resolve its path at run time
from that skill's base directory, with symlinks resolved. Its module docs describe each subcommand. Write no watchdog of
your own.

- **Status file.** `farhelm-plan-background-file-uploads-watchdog.json` in the parent directory of the executing
  checkout, derived as `scode-build-goal`, "Placing the files", derives it. Never put it in the record's directory. Pass
  it as an absolute path.
- **What it watches.** Pass each of these to `sample` as `--path`: the checkout root, the home directory, the system
  temporary directory, the directory holding the status file, your own scratch directory, and any worktree or build
  directory you later create on another filesystem (restart the sampler with it added). The interval is 60 seconds. Keep
  the script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, for one smaller than
  20 GiB), or under 10% free while also under 20 GiB; and memory, any cgroup limit included, under 10% available while
  also under 4 GiB. It reports a shortage once, again each time another quarter is lost, and once on recovery.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout of 30 minutes.
  Every line is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the status file is
  two intervals old. Whenever either is re-armed or restarted, stop the other and arm both again, observer first, then
  run `check`. An expiry notice is routine. A monitor exit is a monitoring failure.
- **Codex.** Through the `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill and follow that entry),
  arm `watchdog observe --status <file> --exit-on-event` first and then the sampler, as two runs, then run `check` and
  keep working. The observer exits with status 10 on the first event recorded after it started, or when the heartbeat
  goes stale. On that callback, acknowledge it and arm a fresh observer. After a `STALE`, also stop the hung sampler
  with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new sampler. Then run `check` and
  act. Stop your own runs only through their handles. Wake-ups arrive at turn ends, and only in an interactive session
  with a connected client. A `codex exec` session uses the fallback.
- **Fallback.** When the harness has neither mechanism, or verification fails, say so in the log, run the sampler as a
  plain background process, and rely on `check` before launches and at boundaries. Don't poll the status file on a
  timer, don't lengthen the interval, and don't count a process-exit notification as delivering alerts from a sampler
  that is still running. Without `deno` there is no watchdog, which counts as a dead monitor: launches pause until it is
  installed.
- **Verification.** In each session, before starting the real monitors, prove the mechanism on throwaway status files in
  your scratch directory with `--interval 5`, run the same way as the real ones. A sampler with `--synthetic-alert`
  delivers an `ALERT`. A sampler killed through the `pid` in its status file is reported as an exit. A sampler with
  `--stall-after 2`, watched by its own observer armed first, gives `STALE` within two intervals of the sample it
  missed. Stop the throwaway runs afterwards.
- **Acting on a shortage** (`ALERT`, `WORSE`, or `check` reporting a resource short). Stop launching delegates, remove
  gated worktrees and build caches this run owns, wait for or kill the delegate most likely responsible, and resume
  launches only once `check` passes. When nothing you own can free enough, log the shortage as a blocker, keep launches
  paused, and follow `plans/.agents/executing.md`, "Executing one plan", for a disk alert that can't be cleared.
- **Acting on a monitoring failure** (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an
  unreadable source). Pause launches until monitoring is restored and `check` passes. Stop a hung sampler before
  starting another, so that two never write one status file. A sampler that dies again before writing a sample, or a
  source still unreadable after a restart, is logged as a blocker and not retried before the next natural boundary.
  `RECOVERED` and `FRESH` need only a `check`.
- **When to check.** Run `watchdog check --status <file>` before every new workload launch and at natural boundaries: a
  delegate returning, a PR finished, a handoff.
- **Lifecycle.** Log the monitor handles, the status and watched paths, and the delivery mechanism, and carry them in
  every handoff note. When the heartbeat is still fresh at the start of a session, an earlier session's monitors are
  running: stop them through the logged handles, or else kill the `pid` in the status file, before starting your own.
  Ignore callbacks from runs this session didn't arm. A resumed session runs `check` before its first launch. Stop your
  monitors when the plan closes.

## Requirement sources

Keep these apart. A reviewer may challenge the planner's choices (source 4), but not sources 1 to 3.

### 1. The covered TODO entry, verbatim

> - **Let ordinary file uploads finish across session switches.** Downloads and dictated voice recordings now survive
>   switching sessions, while ordinary file uploads are still cancelled on switch
>   (`review_feedback_queue/session-switch-cancels-running-upload.md`). Let ordinary file uploads finish in the
>   background across session switches, keeping the uploaded path (or the attached file in chat sessions) waiting when
>   you return without typing into an unattended terminal — or fall back to a clearer cancellation notice if background
>   uploads turn out unexpectedly costly. From plan `files-arrive-whole`.

The review-queue item it cites, `review_feedback_queue/session-switch-cancels-running-upload.md`, is covered too.

### 2. Maintainer decisions

Settled. Don't silently reverse any of them.

- **Mode:** no-workhorse. **Review gate:** a single fresh-context `opus` agent at `high`. **Release note:** none.
- **Spec edits:** the maintainer authorized every spec update that follows from this plan, so each entry under
  `### Must change` is approved.
- **Defaults:** the maintainer accepted all of these as proposed.
  1. Build real background uploads, not the cancellation-notice fallback. The TODO allows the fallback only at
     unexpected cost, and the work is GUI-only and fits in one PR.
  2. A failure while the user is elsewhere posts a dismissible notice right away. This follows the maintainer's
     2026-12-24 decision for downloads (R-9XT34). Several failures at once mean several notices. The rejected
     alternative was to hold the failure in the strip until the user returns. It is quieter, but it would still need the
     notice whenever the session can no longer show its strip.
  3. Waiting paths use the existing passive upload strip. No Copy or Insert buttons, no new layout (R-QGTVP).
  4. If the user returns before an upload ends, its path is typed at the cursor as usual. R-FSQB0 checks the terminal
     when the transfer completes, and a file's path never sends Enter.
  5. The PR carries a changelog fragment even though the plan has no release note. "No release note needed" means no
     highlight and says nothing about the full list (`releasing/.agents/changelog.md`, "Plans' release notes").

### 3. Binding repository constraints

- The module spec tree, through the rules listed in `## Spec compliance`.
- `AGENTS.md`, above all "Conventional Commits", "Changelog fragments", "Code rules", "Tests and validation", "Frozen
  material" and "The live install is off-limits", and the files it names for the paths you touch.
- `.agents/test-authoring.md` for tests, supplied verbatim to the independent reviewer.

### 4. Planner-proposed implementation choices

Each one serves the requirement named with it.

- **An active-only `SessionUploads` map, `HashMap<UploadTarget, Entity<Attachments>>`, in `UiSession`.** Uploads have to
  outlive their view. An entry exists only while ordinary uploads run or wait, so there is no weak or strong entry state
  and nothing to track for idle views.
- **Reuse `Attachments`, `Carried` and the strip.** They already hold the queue, the lines that wait for a surface, and
  their display. This plan changes who owns a queue, not how it works.
- **Not `Operations::run`.** Uploads need an order per terminal or chat, shared turns with recordings, a slot count and
  the `Carried` handover, which a store keyed for one request at a time doesn't give.
- **Not `SessionPane::park`.** Parking a terminal set would hold terminal streams open across switches (R-SXBM3).
- **A new `Notice::UploadFailed`,** modeled on the existing `Notice::DownloadEnded`, because an ended upload and an
  interrupted one say different things (R-EDBS2, R-632BV).

## Implementation outline

Medium size, about 300 to 550 changed lines outside tests. That is a guide to the scope, not a target. The effort is in
upload lifetime and ordering inside the GUI: overlapping views, the handoff of recordings, proof that a session is gone,
and Quit. The helm, the supervisor, the protocol and persisted state don't change.

The plan is one PR, `plan/background-file-uploads/01-uploads-outlive-switches`, titled
`feat(gui): let file uploads finish across session switches`. If it has to be split to be reviewable, log that as a
DECISION. Every PR must then leave the rules true for what it ships, and the last one does the TODO cleanup.

Code paths below are under `crates/gui/farhelm-gui/src/`.

### Step 1. Uploads that outlive their view

Files: `terminal/attachments.rs`, `terminal/attached.rs`, `terminal/set.rs`, `direct_agent/view.rs`, `session.rs`,
`voice/recordings.rs`.

- **Keys.** `UploadTarget { session, tab: Option<String> }` with the full session key (R-VQKYV, R-B37QE), and
  `SurfaceKind { Terminal, DirectAgent }`.
- **Registration.** `UiSession` owns `SessionUploads`. Register an `Attachments` while an ordinary file, image or text
  upload runs or waits. Remove it when those drain, or on `hand_over`.
- **Lookup.** `Attachments::for_target` returns the active entity for the target, or makes a fresh unregistered one. If
  the active entity has the other `SurfaceKind` (a placeholder terminal replaced by a chat once the session's row
  arrives), `hand_over` it first, so that its upload is reported as cut off, as today, and never silently displaced from
  the map.
- **Shown state.** `Attachments` tracks `attached_view: Option<EntityId>` and `shown: bool`. `shown` is true only while
  mounted, not hidden and not inert. Update it on mount, on tab show and hide, in `set_inert` and on detach.
- **Unshown terminals start hidden.** A terminal made while another tab is shown, or in a set that isn't shown, starts
  with `hidden = true`, cleared only when it is drawn as the shown one (R-7HFD2, R-5H8MK).
- **Attach (`attach_view(view_id, cx)`).**
  - If another view is still attached, first run its detach steps below, so that its recordings leave the queue before
    the new view can receive an `Uploaded`. A view can outlive a session switch while the last frame still holds it.
  - Terminals attach when made. A chat attaches in `render`, after `ensure_composer` has read the kept draft, together
    with its `Uploaded` subscription, so that a chip is neither added twice nor missed.
- **Only the attached view acts.** `detach_view` from a view that is no longer attached does nothing. A view's
  `Uploaded` subscriber and its calls to `Attachments::leave` are ignored unless it is the attached view.
- **Detach (`detach_view(view_id, cx)`), for the attached view:**
  - Clear `attached_view` and `shown`.
  - Move waiting recordings to `recordings::upload_unattended` (only those still `recordings::uploading`). Waiting files
    keep their order.
  - Take a running recording out of the queue and call `recordings::leave` with its reason. Its slot is free again. Then
    call `self.next(cx)`, so that a file waiting behind it starts.
  - **While `recordings::quitting(cx)` holds, start nothing.** Hand recordings over as today, skip `self.next(cx)`, and
    let the remaining uploads drop with the UI session (R-W5BYY, R-WP6AH). `desktop.rs` and `bootstrap.rs` both set that
    flag before the views are released.
  - Drop refusal lines, which belong to the view.
  - If ordinary uploads run or wait, keep the entry. Otherwise move the remaining lines to `Carried` and drop it.
- **Recording results.** `Attachments::recording_ended` takes the `RecordingId` and returns before touching
  `self.running` unless the running item is that recording. Then it takes the item, and delivers only if a view is
  attached. A late result can therefore never remove a file or a newer recording, nor reach a returning view (R-3J7J9,
  R-D30DP, R-27FD6).

### Step 2. What still cuts an upload off

Files: `session.rs`, `terminal/attachments.rs`, `terminal/set.rs`, `session_pane.rs`, `session_list.rs`,
`session_list/delete.rs`, `session_list/replace.rs`, and `session_pane/card.rs` if the observer for sessions that aren't
open lives there.

Each path below except Quit calls `hand_over`, which reports through `Carried`: on the shown surface, or in a notice.

- **Reset.** `session::retire` retires `SessionUploads` strictly after `voice.retire(cx)`, so that
  `recordings::cut_uploads` has taken queued recordings back before a queue is given up. Interruptions of sessions that
  aren't open become notices at once. The open session keeps its tab-restore routing (R-P79B4).
- **Session gone.** `attachments.rs` watches the current store and the session list's records, and interrupts all of a
  session's targets when either holds:
  - `session::listing_proves_gone(collections, &session)`; or
  - the session list has recorded the session as gone and the store holds no row for it.
- **The session list's record.**
  - `SessionList::settle` records the open session whenever its own `gone` verdict holds, before it changes the
    selection. That verdict already combines the complete listing, `absent_while_named` with `serves_named`, this
    window's own Delete, and the guard for a Replace in flight. `attachments.rs` must not call `absent_while_named`
    itself: it can't see the list's query, and without that an unanswered query would cancel the upload of a session
    that exists (R-269TH, R-G9MQX).
  - Keep this record beside `DeletedHere`, in its own per-UI-session set, so that an external verdict never feeds back
    into the list's own selection rule. Record a key once, not on every settle, and drop it when a listing carries the
    session again.
  - Delete keeps recording through `delete::record_deleted_here`. `replace.rs::settle` calls it for the source right
    after it sees `Outcome::Done`, before the reply is decoded and before the early return for a source that is no
    longer selected (R-H7K1G, R-WBB7X).
  - The observer reads both sets through a new accessor that doesn't notify (`try_global` and `PerSession::read`). Never
    use `deleted_here` there: it reads through `update_default_global`, which queues a notification on every call, so an
    observer of that global would run without end.
- **Retired session.** Interrupt all of its targets when `session_list::retired::is(row)` holds (R-BNSTJ).
- **Shell tab gone.** Interrupt `(session, Some(tab))` when the session's row is present and no longer lists the tab
  (R-1TMAS, R-X6VMT). `TerminalSet::follow_tabs` keeps a synchronous path for a mounted set.
- **Recovery card.** Interrupt only `(session, None)` when `card::shows_row` holds, which honors a just-restarted
  session (R-BQP53). Listed shell tabs keep their uploads (R-S4T8H). `card.rs`'s `Follow` reports only on the open
  session, so `SessionPane` needs its own store observer for other sessions with active uploads. `TerminalSet::set_card`
  keeps a synchronous path for a mounted set.
- **True reason for a recording.** For the recovery card and a retired session, call
  `Attachments::leave(Undelivered::AgentEnded)` immediately before `hand_over`, whichever path gets there first.
  Otherwise a recording still in a mounted queue would say that the user switched away (R-3J7J9).
- **Quit.** The UI session goes and its uploads with it, with no wait and no report. Nothing new starts (see Detach in
  step 1).

`session_list` must not depend on `terminal`. The records above keep the dependency in its present direction.

### Step 3. What happens when an upload ends

Files: `terminal/attachments.rs`, `terminal/attached.rs`, `direct_agent/view.rs`, `drafts.rs`, `notices.rs`,
`main_view.rs`.

- **Terminal, nobody attached.** Add the existing "uploaded to" line with a new switched-away reason
  (`LANDED_WHILE_AWAY`). Type nothing. When the ordinary uploads drain, move the lines to `Carried`.
- **Terminal attached but hidden.** `attachment_uploaded` withholds typing and calls `not_typed` with the same reason.
- **Terminal shown.** As today: typed at the cursor unless the terminal isn't ready, isn't attached, or its agent is
  waiting (R-FSQB0).
- **Chat attached (mounted or parked).** As today: `Uploaded` becomes a chip, and the draft follows.
- **Chat, nobody attached.** `drafts::append_attachment` adds the chip after those already in the kept draft, and leaves
  the text, the recordings and their indices, and the menu's pick alone (R-04EA0, R-F8PMQ). If the draft is full, which
  the slot count should prevent, report it as a visible failure.
- **Slots.** A returning chat counts uploads still running, because it shares their `Attachments` (R-PRYFD).
- **Failure while not shown.** Post `Notice::UploadFailed` with the file name, the session title captured when the file
  was offered, the reason, and whether the file may have been uploaded (R-632BV). Host text stays in `HostText` and
  `HostSentence`. Each failure has its own banner identity and stays across resets until dismissed. Don't repeat it in
  the strip. This covers a folder refused after the user left. It never applies to dictated recordings (R-MC1DX).

### Step 4. Specs, docs in code, bookkeeping

- Apply every edit under `### Must change`, in the PR whose code makes the old rule false.
- In every rule edited, update `enforced_by` in the same commit: drop or replace a test whose assertion changed, and add
  the new test that covers the added behavior. `a_failure_and_a_cut_off_upload_outlive_their_terminal` asserts that
  leaving cancels the request, which this plan reverses.
- Update comments that become false, citing rule IDs instead of restating rules. Put the two orderings that the rules
  leave out (voice before uploads at a reset, the draft read before subscribing) in the code's docs, with their reasons.
  The places:
  - `terminal/attachments.rs`: the module docs, `Carried`, `Attachments`, `hand_over`.
  - `session.rs`: the module docs' list of what a reset ends, and `transfers`.
  - `session_list/delete.rs`: "This window's own Delete is evidence", `record_deleted_here`, `DeletedHere`.
    `session_list/replace.rs`: `settle`.
  - `session_pane.rs`: `prune_parked`, `report_unmounted_uploads`.
  - `terminal/attached.rs`: the "uploads stop with the terminal" comment in `retire`, `attachment_uploaded`, and what
    `hidden` means for a terminal never shown.
  - `direct_agent/view.rs`: the carried-lines comment, `uploaded`, and the comment in `retire`.
  - `drafts.rs`: the "Prompt drafts" module docs.
  - The docs of tests whose expectation flips.
- Update the lines in `docs/gpui/parity/terminal.md` that describe the cut-off on leaving or name changed tests.
- **TODO cleanup.** The last code PR (here, the only one) removes the covered `TODO.md` entry, "Let ordinary file
  uploads finish across session switches", its plan assignment included.
- **Review-queue cleanup.** The PR that fixes it deletes
  `review_feedback_queue/session-switch-cancels-running-upload.md` and its line in `review_feedback_queue/INDEX.md`, per
  `review_feedback_queue/AGENTS.md`. The product council's decision record that mentions the item stays as it is.
- Add the changelog fragment (`AGENTS.md`, "Changelog fragments").
- Run `python3 -B scripts/spec-for check`, and run the routing again after the manifest edits, which add routes.
- Never edit pages under `website/src/content/docs/` or `scripts/docs-shots/`. This plan doesn't touch the custom-agent
  contract, the one exception. An optional pointer note in `website/docs-notes.d/` is fine for what a docs writer could
  miss: a path that arrives while the user is away is shown, not typed.

### Step 5. Deterministic GPUI tests

Follow `.agents/test-authoring.md`.

- **Terminal switch and return.** The upload goes on, a second file follows in order, and the path is shown and not
  typed. Returning mid-upload shows `Attaching …` and types the path at the end.
- **Shell tabs.** An upload survives a session switch. A tab never yet shown gets no typed path. A closed or exited tab
  ends its upload, also while its session isn't mounted. Closing a tab of the open session reports in the strip and
  posts no notice.
- **Chat.** A file finishing with no view becomes one removable chip on return, also after the agent closed. Slots count
  running uploads. A parked chat adds no second chip. A form doesn't open by itself on return while an upload runs
  (R-YC4WY).
- **Overlapping views, for a terminal and a chat.** The new view attaches while the old one is alive. The earlier
  recording is kept, nothing is typed or sent by itself, a recording sent from the new view is still delivered, an
  ordinary file is handled once, and the old view's late drop changes nothing.
- **Dictation with files.** A file behind a running recording starts when the user leaves, and isn't dropped when that
  recording ends. A second recording after the return is unaffected. A reset with a file ahead of a queued recording
  starts no unattended upload.
- **Recording's reason.** The recovery card applies while a recording uploads with a file behind it: the kept recording
  says that the agent ended.
- **Quit.** With a recording uploading and a file behind it, nothing starts. Extend
  `quitting_starts_no_upload_for_a_queued_recording`.
- **Tests that stand in for leaving.** `a_recording_waits_its_turn_and_outlives_the_terminal`,
  `a_running_voice_upload_finishes_without_its_terminal` and `quitting_starts_no_upload_for_a_queued_recording` call
  `hand_over`, which now means cancellation. Move them to the detach path, or they stop covering what their rules cite
  them for.
- **Session gone (R-269TH).** An upload in a filtered-out session survives a quick-switcher return while the query
  naming it is unanswered (model: `a_quick_return_to_a_session_is_not_undone_by_the_query_it_overtook`). Once that query
  is answered without the session, the upload is interrupted once, although the selection moves in the same update.
  Delete and Replace under a filter settle without repeated observer runs. A Replace that finishes after the selection
  moved still ends its source's upload.
- **Other cut-offs.** The recovery card ends only the main surface's upload, mounted or not. A retired session ends all
  of its uploads. A reset reports active and background uploads once. Equal bare IDs on two hosts stay apart (R-B37QE).
- **Failure notices.** One for each kind of "not shown": another session, a parked chat, a hidden tab, a dimmed surface.
  Two failures of one file give two notices, dismissed one by one. `Notice::UploadFailed` joins
  `every_window_notice_is_announced_in_its_own_words` (R-AMCX3).
- Update the existing tests that assert that a switch cancels an upload, so that they cover the cut-offs that remain.

### Paths and product parts, for routing

- **Code**, under `crates/gui/farhelm-gui/src/`: `terminal/attachments.rs`, `terminal/attached.rs`, `terminal/set.rs`,
  `direct_agent/view.rs`, `drafts.rs`, `session.rs`, `session_pane.rs`, `session_pane/card.rs` (conditional),
  `session_list.rs`, `session_list/delete.rs`, `session_list/replace.rs`, `voice/recordings.rs`, `notices.rs`,
  `main_view.rs`, and the test files beside them.
- **Specs:** `CONTRACT/attachments.md`; `crates/gui/farhelm-gui/CONTRACT.md`; and under `crates/gui/farhelm-gui/src/`,
  `terminal/INTERNALS.md`, `direct_agent/INTERNALS.md`, `layers/CONTRACT.md`, `store/CONTRACT.md`,
  `session_list/CONTRACT.md` and `voice/CONTRACT.md`.
- **History:** `spec-lore/HISTORY.md`, and `HISTORY.md` under `spec-lore/crates/gui/farhelm-gui/src/` for `store`,
  `terminal` and `direct_agent`.
- **Product parts:** `attachments`, `direct-agents`, `session-view`, `notifications-notices`, `terminal-tabs`,
  `voice-dictation`.

Other queued plans, `keep-typed-messages` and `recent-agent-views`, also change the chat view and its drafts. This plan
doesn't touch parking and relies only on `PromptDraft::attachments`. The landing monitor absorbs ordinary overlap in
`direct_agent/view.rs` and `drafts.rs`.

## Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review at your own model and effort.
Give it the verbatim TODO, the maintainer decisions, the outline, the current diff, and the proposed departure: what
changed, why it is necessary, and which simpler alternative was ruled out. Name a private findings file in the prompt.
Its charter, in full:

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

- A new parser, registry, recovery protocol or compatibility layer can signal such a departure, and so can a mechanism
  that does the job of an existing one or a generalization the outline didn't plan. These are examples, not a blacklist.
- Repeated corrective reviews of the same component also call for reassessing whether it is needed, before another
  repair round.
- A close reuse-versus-duplication call is a routine fork when every option stays within the agreed scope: decide it
  after the reassessment and log it as DECISION.
- Reuse a review or delegation checkpoint that can already answer the question. Don't schedule periodic reviews or
  review every helper.
- The reviewer can't authorize weaker behavior. The boundary in "Forks, decisions and blocks" applies.

## PR discipline

- Build the stack with the `jjstack` skill. Bookmarks are `plan/background-file-uploads/<nn>-<short-name>`.
- PRs are drafts. Never mark one ready and never merge one. The landing monitor does that.
- The base is the one `plans/.agents/executing.md`, "Executing one plan", step 6, sets up: `main@origin`, or this plan's
  own open PRs on a resume. Never another plan's PRs. After that, never rebase onto `main@origin`, neither mid-stack nor
  before delivery. If `main` moves in a way that matters, note it for the report.
- Restructure the PR that needs correcting instead of adding a correction on top, PRs from an earlier run included. No
  code is added in one PR and deleted in a later one.
- Before every push of a plan bookmark, follow step 9 of the same section: the spec-review trigger, your claim id in
  `queue status`, then the records, then the bookmark.
- Never edit `plans/`. The plan's state moves only through the queue script. Never edit `website/src/content/docs/`.
- Titles and commit messages follow `AGENTS.md`, "Conventional Commits". Fragments follow `AGENTS.md`, "Changelog
  fragments". Choose and report checks by `AGENTS.md`, "Tests and validation", and the files it names.
- Fold small, obvious, unambiguous fixes into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not the
  report").

## Review gate

This is an explicit demand: before finishing any PR, have its changes reviewed by a single fresh-context agent on `opus`
at `high` effort. Don't substitute another model or effort, and don't use a swarm. Launch it as a native sub-agent, or
through `scode-harness-shellout` when your harness can't reach that model natively. That skill owns the launch
mechanics.

Fresh context means that the reviewer starts with none of your conversation. The prompt must therefore carry the repo
root (filled in at run time), the commit range or bookmark, this goal file and its `## Decisions`, the full text of
`.agents/test-authoring.md`, the findings file in your scratch directory, and this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address what it finds before moving on. Finish this gate and its fixes before launching the spec-compliance review of
the same PR, so that code fixes don't invalidate a finished spec review.

## Forks, decisions and blocks

You run unattended. Nobody reads your conversation, so never ask the maintainer anything there: no direct question, no
question tool or approval prompt you could choose to raise, no closing offer, no menu of next steps, and no turn that
ends waiting for a confirmation. This holds whatever a skill or the harness suggests. The one exception is the startup
question about a missing notification topic, before any claim (`plans/AGENTS.md`, "Notifications").

Every fork goes one of two ways:

- **Decide and log.** Settle routine implementation forks within the agreed scope yourself, by what best fits this plan,
  its `## Decisions` and the specs. Write consequential ones in the working log under a scannable DECISION label, with
  the alternatives considered, as they happen. Remove planner-invented machinery that turns out to be unnecessary when
  the requested behavior and the repository constraints still hold.
- **Block.** A material scope expansion, a weakened guarantee, omitted required behavior, or a rule change that needs
  the maintainer and isn't covered here is the maintainer's to decide. Neither a review finding nor a log entry
  authorizes it. Finish the independent authorized work, then block per `plans/.agents/executing.md`, "Executing one
  plan", step 10. A block is the only way a question reaches the maintainer.

The TODO's fallback, a clearer cancellation notice, isn't yours to switch to on cost alone: the maintainer accepted
building background uploads. If they prove unexpectedly costly, block with the concrete tradeoff.

Things the maintainer should know, optional ideas and genuine follow-ups go into the report as statements. They are
never a reason to stop, ask or block. A `## Decisions` entry on this plan wins over anything here that it contradicts.
When one reduces the scope, drop the excluded code and its checks too.

## Done criterion

The goal is met when every PR of the plan exists as an open draft and has passed its review gate, together they meet the
acceptance criteria, and the latest `## Decisions` entry, if any, is satisfied. Merging isn't part of it.

Delivering is your closing step, not part of the goal: the whole-stack spec-compliance review, the single user-facing
text review (this plan adds a notice and a strip reason, so it applies), the report with its cold read, and the close,
per `plans/.agents/executing.md`, "Executing one plan", steps 11 and 12.

## Spec compliance

The execution-time review runs per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and repeats only
as `.agents/spec-compliance-review.md`, "Repeating a review", says. While the plan is one PR, one review commissioned
for both steps can satisfy both, as step 8 describes. A rule change that isn't listed here and meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections don't restart ordinary code review, scope reassessment or unaffected runtime checks.

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): **no**. The existing upload request is reused.
- `R-6D400` (terminal and agent hosts): **no**. No host change, and no stream kept across switches.
- `R-RDJKN` (release site and feedback): **no**.
- `R-ZM4W8` (persisted state): **no**. Everything added is in memory.
- `R-QMPWJ` (sessions from older builds): **no**. No session path or launch changes.
- `R-C5698` (installer and updater): **no**.
- Wire message, version, persisted format, default or fixture: **no**.
- What survives a restart, or what a session needs after an update: **no**. Uploads end with the UI session. Opened
  `CONTRACT/attachments.md`, `CONTRACT/durability-and-upgrades.md` and
  `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`.
- Installer, updater, Mac bundle, release site: **no**.
- CLI surface, or what an agent sees in its terminal: **yes, input only**. A path is withheld from a terminal that isn't
  shown. Opened R-FSQB0, R-PGWZB, R-D30DP, R-KAMR0 and R-QGTVP.
- Outbound connection, credential, trust decision or destructive action: **no**.
- Per-harness or per-provider branch: **no**. Dispatch is on terminal or chat surface (R-48XTJ).

### Must honor

- **Root and global**
  - `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`: keep part and module specs aligned, and earlier maintainer decisions
    intact.
  - `R-48XTJ`, `R-S6GA7`, `R-CWTPV`, `R-CH45P`, `R-NVVVC`, `R-7NVTN`: no harness branches, no server-side change,
    bounded in-memory state, clean quit, no sweep or lock.
  - `R-0GZCQ`, `R-KJ5VF`: every failure is visible, and treated alike wherever the surface isn't shown.
  - `R-BN9KY`, `R-039HR`, `R-07RYQ`: host text stays isolated; non-UTF-8 paths stay refused.
  - `R-X0VQ2`, `R-CZJE4`, `R-2N1JJ`, `R-7RVP9`, `R-X654M`, `R-VVQ91`, `R-GQR9N`: no new connection, host coupling or
    lost logging.
- **Attachments and downloads**
  - `R-PGWZB`, `R-E2PP7`, `R-ZQQ17`, `R-ZT4FW`, `R-DMFXM`, `R-9A5T9`, `R-6KW0W`, `R-MV5XQ`, `R-Q3Z6C`, `R-5VAXZ`,
    `R-3N6VC`, `R-FGZ0Q`, `R-49MEY`, `R-KJ9BA`, `R-254X4`, `R-80P3Q`, `R-EMQZT`, `R-ZG8YS`: one upload pipeline, with
    today's refusals and storage.
  - `R-PRYFD`: 32 slots per prompt, uploads still running included; an offer over budget is refused whole.
  - `R-632BV`, `R-EH4TX`, `R-Z73JE`: say truthfully whether the file may have been uploaded.
  - `R-A24HN`: Delete removes attachments and doesn't wait for uploads.
  - `R-WP6AH`, `R-W5BYY`, `R-ZBSXP`: Quit is prompt and starts nothing, a waiting file included.
  - `R-9XT34`, `R-X7G70`, `R-TPNGF`: downloads stay as they are.
- **Dictation**
  - `R-MC1DX`, `R-3J7J9`, `R-2P4J5`, `R-37E83`, `R-22S1P`, `R-06NS4`: recordings stay with their holder, get no ordinary
    upload notice, and are kept with the true reason.
  - `R-D30DP`, `R-27FD6`: nothing is typed or sent after the user left, also when the new view attaches before the old
    one is dropped.
  - `R-EF4P7`: the strip doesn't move or resize the recording indicator.
- **Chats**
  - `R-GB343`, `R-P2FZ3`, `R-MQKCY`, `R-YC4WY`, `R-ATSYP`, `R-TVR0D`, `R-QHC43`, `R-0HQSX`: running uploads count as
    editor content; chips survive `/clear` and a closed chat; shell tabs stay ordinary terminals.
  - `R-CZFGC`, `R-A70GF`, `R-67S0N`, `R-F8PMQ`, `R-7Q1B1`, `R-40VYY`, `R-04EA0`: parking, the kept draft and its
    recordings stay intact.
  - `R-MQ6EB`, `R-Q6JN1`, `R-C8037`: wire shapes unchanged.
- **Session view, tabs, list**
  - `R-269TH`, `R-G9MQX`, `R-ZA9CQ`, `R-GBEB2`, `R-KFDYW`: end uploads only on proof that the session is gone. A
    filtered list counts only for the open session, once the helm has answered the query naming it.
  - `R-H7K1G`, `R-5ET5A`, `R-WBB7X`: a successful Replace ends its source's uploads, selected or not.
  - `R-K3WPG`, `R-PAD9D`, `R-P529B`: Delete isn't held up and asks nothing about uploads.
  - `R-SXBM3`, `R-0BN45`: hold no terminal stream for an upload.
  - `R-5H8MK`, `R-7HFD2`: a tab not yet shown starts hidden and gets no path.
  - `R-S4T8H`, `R-ZW3YM`, `R-BQP53`, `R-75PZX`: the recovery card ends only the main surface's upload and honors a
    just-restarted session.
  - `R-WHJ9X`, `R-08DR0`, `R-58N4A`, `R-48MNQ`: no failure is visible only behind the unavailable card.
  - `R-5Z5D9`, `R-9V7NV`: queue no lifecycle work, and follow outside changes.
  - `R-HD5JQ`, `R-PKGSY`: Tab order and steady-state height stay.
  - `R-1TMAS`, `R-X6VMT`: a shell tab's upload ends once the window's list shows the tab gone.
  - `R-W9PAV`, `R-W8CDF`, `R-F9MX6`, `R-GWJA3`, `R-KGT1P`, `R-T9ZRX`, `R-DKAHM`: a refused close ends nothing, and an
    upload changes neither the shown tab nor focus.
  - `R-VQKYV`, `R-B37QE`: key uploads by the full session key.
  - `R-FPE95`, `R-1WSEW`: session list rules stay as they are.
- **Environments**
  - `R-BNSTJ`, `R-6BR2C`: a retired session ends all its uploads.
  - `R-AM9XZ`: an upload counts as activity on a sandbox, watched or not.
- **Connection and lifetime**
  - `R-EYM56`, `R-2N7QS`, `R-TQH4R`, `R-KD04V`, `R-HTCR3`, `R-PT9X1`, `R-YDC47`: a reset abandons uploads and reports
    them by file name.
  - `R-X1JQC`, `R-T1RQ1`: uploads live no longer than one UI session.
  - `R-PFA82`, `R-XC6EG`, `R-30C28`, `R-XBJDM`, `R-TA0MY`, `R-EKCCH`, `R-J76YW`, `R-1ASHS`, `R-51X61`, `R-V608W`:
    uploads live under the UI session and end through its one retirement path.
  - `R-FYHV7`, `R-NJQ00`: results survive a switch and block nothing.
- **Notices, waits, status, focus**
  - `R-FVDZW`, `R-7GGBZ`, `R-MQG5A`: window banners only.
  - `R-48FS7`, `R-M97AP`, `R-PNXHJ`, `R-35JH4`, `R-85PA5`: post through the notice center, in an existing style.
  - `R-AMCX3`, `R-R6TZG`, `R-W4PPP`, `R-A06TZ`, `R-1AA63`, `R-GF2M4`, `R-J71VR`, `R-57V6P`, `R-895Y0`, `R-C6Q1P`,
    `R-8GH0R`: notices are announced and move no focus.
  - `R-3N5WK`, `R-ZXCRA`, `R-KAMR0`: ignore the blocked mark when judging waiting, and never clear it by unattended
    typing.
  - `R-1QVQG`, `R-AHFM9`, `R-09A25`: no new waits.
  - `R-CQ5K5`, `R-BGYHC`, `R-S1K6J`, `R-F6GJV`: terminal core unchanged.
- **Strip and carried lines**
  - `R-QGTVP`, `R-GJ3JZ`, `R-8D3PZ`, `R-2K6VH`, `R-QYD9H`, `R-A84PB`, `R-WZMRH`: the strip stays passive, bounded,
    scrollable and reachable.
  - `R-P79B4`, `R-NQFDG`, `R-Z88Y9`, `R-G4KWT`, `R-DVRZ1`: carried lines wait for tab restoration.
- **GUI code rules**
  - `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-V21EK`, `R-N9C6S`, `R-KNSJK`: component and host-text rules.
  - `R-4K6V3`, `R-8MRC4`, `R-G645K`, `R-T5EXY`, `R-HSMRA`, `R-RQX27`: no detached task, clock, sleep or `unwrap`; test
    rules.
- **Helm, supervisor, client**
  - `R-APDH7`, `R-EKDXV`, `R-NBRS5`, `R-PAHYP`, `R-5ZBG8`, `R-M1NZM`, `R-Y967T`, `R-PRFPG`, `R-AR0S4`, `R-61HN9`,
    `R-69QAJ`, `R-YWXPG`, `R-T9M0P`, `R-97TAW`: transfer routes and services unchanged.

### Must change

Every entry is **routine**: it follows directly from the TODO, R-9XT34 or the settled design, and none changes a
security rule, a global principle or an approval-gated rule. No wording was put to the maintainer line by line; the
maintainer authorized the spec updates with the plan. The failure notice behind R-EDBS2 is a default the maintainer
accepted. No rule is removed, so no ID is retired.

#### 1. `CONTRACT/attachments.md`

**R-FSQB0** (routine), current summary:

> An upload must not block the terminal or prompt editor: typing continues, and the path is inserted at the cursor
> position current when the transfer completes (or becomes a chip on the next prompt). If the terminal can't take it
> then (its agent reads waiting, its program has ended, or it is unavailable or not connected), the path is shown and
> not typed.

New summary:

> An upload must not block the terminal or prompt editor: typing continues, and the path is inserted at the cursor
> position current when the transfer completes (or becomes a chip on the next prompt, also while the chat isn't shown).
> If the terminal can't take it then (its agent reads waiting, its program has ended, it is unavailable or not
> connected, or the user is on another session or tab), the path is shown and not typed.

Detail, add after "A path that was shown is not typed later.":

> A path that finished while the user was on another session is shown when they come back. An upload that is still
> running when they come back is inserted as if they had never left.

**R-DYVZK** (routine), current summary:

> An upload cut off by leaving its session gets a notice that stays until dismissed, naming the file and, if titled, the
> session; one notice per interruption (detail). A dictated recording is kept instead (R-MC1DX).

New summary:

> Switching to another session or tab doesn't cut off a file's upload. An upload that something else cuts off, other
> than Quit (detail), is reported once: in the terminal or chat shown for its session, or else in a notice that stays
> until dismissed, naming the file and, if titled, the session. A dictated recording is kept instead (R-MC1DX).

Current detail:

> The notice names the file and the session (the session when a nonempty title is available) and stays until dismissed.
> Separate interruptions each get a notice, even if they name the same file in the same session. If the open session
> settles without a terminal, or on its recovery card, the window also shows its pending upload interruptions. A
> dictated recording leaves no such notice. Leaving its session doesn't cut off its upload, and the recording is kept,
> with the reason (R-MC1DX, R-3J7J9).

New detail, replacing it:

> An upload is cut off when its session is deleted, replaced, retired or otherwise proven gone, when its shell tab
> closes or the tab's shell exits, when the recovery card takes the place of the main terminal or chat it was started
> in, and when the window resets. An upload started in a shell tab that stays listed goes on under the recovery card
> (R-S4T8H). Quit cuts uploads off too and reports nothing (R-W5BYY).
>
> Both reports say whether the upload was sent. The notice names the file and the session (the session when a nonempty
> title is available) and stays until dismissed. Separate interruptions are each reported, even if they name the same
> file in the same session. If the open session settles without a terminal, or on its recovery card, the window shows
> its pending upload interruptions. A dictated recording leaves no such report. The recording is kept, with the reason
> (R-MC1DX, R-3J7J9).

**R-EDBS2** (routine), current summary:

> Upload failures must be visible, and those shown in an upload strip are announced to assistive technology; an
> attachment must never disappear silently.

New summary:

> Upload failures must be visible, and those shown in an upload strip are announced to assistive technology. If an
> upload fails while the terminal or chat it was started in isn't the one shown, or is dimmed under the unreachable-host
> card, a notice that stays until dismissed names the file and, if titled, the session, and says why it failed and
> whether the file may have been uploaded. An attachment must never disappear silently.

Detail, add as a second paragraph:

> A failure reported in a notice is not repeated in the strip. A failure that the strip already showed stays there when
> the user leaves. A dictated recording's failure is shown with the recording instead (R-MC1DX).

#### 2. `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`

**R-6YTCT** (routine), current summary:

> A reset abandons the request of an upload it cut off, and nothing retries it. A dictated recording's upload is
> abandoned the same way, but its holder keeps the recording and no interruption notice is left (R-MC1DX). Shown
> attachment failures and pending upload interruptions survive the reset and go to the restored terminal; interruptions
> with no terminal to take them become window notices, so the user sees each once (conditions in detail). A direct
> agent's surface takes them as a terminal does.

New summary:

> An ordinary upload belongs to the UI session, not to the terminal or chat it was started in, and goes on when that is
> left (what cuts it off: R-DYVZK). A reset abandons the request of an upload it cut off, and nothing retries it. A
> dictated recording's upload is abandoned the same way, but its holder keeps the recording and no interruption notice
> is left (R-MC1DX). Attachment failures and untyped paths already shown, and pending upload interruptions, survive the
> reset and go to the restored terminal; interruptions with no terminal to take them become window notices, so the user
> sees each once (conditions in detail). A direct agent's surface takes them as a terminal does.

Detail, new first paragraph:

> Uploads are kept by the session's full key (R-B37QE) and its tab, so two hosts' sessions with the same ID never share
> any. A terminal or chat made again for the same key finds the uploads still running, in their order. A dictated
> recording leaves with its holder instead (R-37E83), and a file queued behind it then starts.

Detail, further edits:

- "The terminal's shown attachment failures and pending upload interruptions survive a reset in `Carried`
  (`attachments.rs`)." becomes "The terminal's shown attachment failures, untyped paths and pending upload interruptions
  survive a reset in `Carried` (`attachments.rs`). Shown failures and untyped paths also wait there after the user
  leaves the session."
- After "so the user sees them once.", add "Interruptions of sessions that aren't open become notices at the reset."
- "still prunes its already-shown failures" becomes "still prunes its already-shown lines".

#### 3. `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

**R-1S9PD** (routine):

- Summary: "Drafts share 32 attachment slots across chips and in-flight uploads;" becomes "Drafts share 32 attachment
  slots across chips and in-flight uploads, those started before the user left and came back included;". The rest of the
  summary stays.
- Detail: "Beyond R-PGWZB, each surface has its own uploads." becomes:

> Beyond R-PGWZB, a chat's uploads are its own and go on when the user leaves it (R-6YTCT). One that finishes while no
> view of the chat is open adds its chip to the kept draft (R-F8PMQ), after the chips already there, so that each
> recording stays with its own chip (R-04EA0). Each finished upload makes exactly one chip, however the finish and the
> opening of a new view fall.

#### 4. `crates/gui/farhelm-gui/src/store/CONTRACT.md`

**R-6HJWY** (routine), current summary:

> Task handles are stored under the operation that owns them, not held by views or detached, except that an app-wide
> owner holds the wait for Settings → Export & import's Save or Open panel (R-YBFYG).

New summary:

> Task handles are stored under the operation that owns them, not held by views or detached, except that the UI
> session's upload queues hold ordinary uploads (R-6YTCT), the recordings holder holds dictated ones (R-37E83), and an
> app-wide owner holds the wait for Settings → Export & import's Save or Open panel (R-YBFYG).

Current detail:

> The handle sits in the operation store, under the key of what the work acts on. The wait for the Save or Open panel of
> Settings → Export & import sits with an app-wide owner instead (R-YBFYG).

New detail:

> The handle sits in the operation store, under the key of what the work acts on. An ordinary upload's handle sits in
> its queue under the UI session instead, because the uploads of one terminal or chat run one after another and take
> turns with its recordings (R-6YTCT). A dictated recording's upload sits with the recording (R-37E83). The wait for the
> Save or Open panel of Settings → Export & import sits with an app-wide owner (R-YBFYG).

**R-1ZM6T** (routine), current title: "Dropping a waiter cancels nothing but a save". Current summary:

> Dropping a waiter never cancels work the helm accepted, except a save into Downloads, which ends with a reset
> (detail).

New title: "Dropping a waiter cancels nothing but a save or an attachment upload". New summary:

> Dropping a waiter never cancels work the helm accepted, except a save into Downloads or an attachment upload, whose
> waiting task owns the transfer (detail).

Detail, add at the end:

> An attachment upload's task owns its transfer the same way, a dictated recording's included, so a reset abandons it
> (R-6YTCT), and so does anything else that cuts it off (R-DYVZK).

**R-B403W** (routine), detail only:

- Current: "the reset abandons its request, its outcome cannot be told, and the session's new agent terminal reports it
  (R-6YTCT); retrying is the user's."
- New: "the reset abandons its request, its outcome cannot be told, and the session's restored surface or a window
  notice reports it (R-6YTCT); retrying is the user's."

#### 5. `crates/gui/farhelm-gui/src/layers/CONTRACT.md`

**R-V5WP6** (routine), current summary:

> The banners for an interrupted upload, for a download that reports in a notice (R-9XT34), for a refused tab close and
> for a host command (R-1AZV3) carry host text as `HostText`, or as a `HostSentence` already built from it, and draw it
> in a `HostSentence`.

New summary:

> The banners for an interrupted upload, for an upload failure that reports in a notice (R-EDBS2), for a download that
> reports in a notice (R-9XT34), for a refused tab close and for a host command (R-1AZV3) carry host text as `HostText`,
> or as a `HostSentence` already built from it, and draw it in a `HostSentence`.

Detail, insert before "A download's banner carries":

> An upload failure's banner carries the file name, the session title captured when the file was offered, and the
> failure's reason the same way.

**R-53H0K** (routine, no detail text), current summary:

> The banners for an interrupted upload, for a download that reports in a notice (R-9XT34) and for a refused tab close
> stay posted across resets until dismissed.

New summary:

> The banners for an interrupted upload, for an upload failure that reports in a notice (R-EDBS2), for a download that
> reports in a notice (R-9XT34) and for a refused tab close stay posted across resets until dismissed.

**R-HNHN8** (routine), current summary:

> Each upload interruption, each download that reports in a notice (R-9XT34) and each refused tab close has its own
> banner identity.

New summary:

> Each upload interruption, each upload failure that reports in a notice (R-EDBS2), each download that reports in a
> notice (R-9XT34) and each refused tab close has its own banner identity.

Detail, after "Each upload interruption,", insert "each upload failure that reports in a notice,".

#### 6. Manifests, `implements_rules` (routine)

- `crates/gui/farhelm-gui/src/store/CONTRACT.md`: add `R-FSQB0`, `R-DYVZK`, `R-PRYFD`.
- `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`: add `R-DYVZK`. No `depends` on `terminal`.
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md` and `crates/gui/farhelm-gui/CONTRACT.md`: add `R-EDBS2`, `R-632BV`.
  Both already list `R-DYVZK`.

#### 7. `crates/gui/farhelm-gui/src/voice/CONTRACT.md`, introduction (routine, no rule ID)

Current paragraph:

> The holder also owns a sent recording's upload and what comes of it (R-MC1DX), so that leaving a view loses nothing.
> The attachment queue of the view that sent it gives it its place, and counts it. Once the host has the file, that view
> decides whether the prompt can go in, and tells the holder. Until it does, the holder keeps the recording. If the view
> goes away before the upload's turn came, the holder uploads without a queue, except when Farhelm is closing or the
> connection was reset (R-6YTCT). The host's path is remembered with it, so that the next Send to that session needs no
> second upload unless the recording was continued.

New paragraph:

> The holder also owns a sent recording's upload and what comes of it (R-MC1DX), so that leaving a view loses nothing.
> The surface's attachment queue gives it its place while the view that sent it is mounted, and counts it. Once the host
> has the file, that view decides whether the prompt can go in, and tells the holder. Until it does, the holder keeps
> the recording. That queue can outlive the view for ordinary files (R-6YTCT), but a recording leaves it as soon as the
> view goes. If its turn hadn't come, the holder then uploads it without a queue, except when Farhelm is closing or the
> connection was reset. The host's path is remembered with it, so that the next Send to that session needs no second
> upload unless the recording was continued.

#### 8. `enforced_by` in every rule above (routine)

As step 4 says. R-FSQB0, R-DYVZK, R-1S9PD, R-V5WP6 and R-HNHN8 gain behavior that no cited test covers. R-EDBS2 cites a
test whose assertion this plan reverses. The overlapping-view tests join R-D30DP and R-27FD6, and the two session-gone
tests join R-269TH. The text of those three rules doesn't change.

#### 9. History (routine, dated on the day of the change)

`spec-lore/HISTORY.md`, "Attachments, file links and downloads":

> - DATE (R-FSQB0, R-DYVZK, R-EDBS2): an ordinary file's upload goes on after a switch to another session or tab, as
>   downloads and dictated recordings already did, with its path shown or its chip in the draft when the user returns.
>   It used to be cancelled, with a notice. The maintainer asked for this in a TODO entry. A failure while the user is
>   away reports in a notice, following the maintainer's 2026-12-24 decision for downloads (R-9XT34); the maintainer
>   accepted that default with the plan. Holding the failure in the session's strip until the user returns was the
>   alternative. Source: TODO entry from the review of plan `files-arrive-whole`, review finding
>   `session-switch-cancels-running-upload.md`, plan `background-file-uploads`.

`spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md`:

> - DATE (R-6HJWY, R-1ZM6T): the rules now name uploads. Uploads were never in the operation store, and dropping their
>   task always ended the transfer. Their queue needs an order, shared turns with recordings and a slot count, which a
>   store keyed for one request at a time doesn't give. Source: plan `background-file-uploads`.

The `terminal` and `direct_agent` histories get one line each (R-6YTCT; R-1S9PD), saying that uploads used to end with
their view and citing the plan.

## Release note

No release note needed.

## Decisions

### 2026-12-26: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-26 (claim fe8fc2).
>
> When an upload finishes while you're on another session or tab, should the path have the same Copy button as other
> paths Farhelm shows without typing? Either way, Farhelm would never type the path later.
>
> The background upload plan says “Waiting paths use the existing passive upload strip. No Copy or Insert buttons, no
> new layout.” Both plans were queued together. The file transfer change has since landed. The current rule for a path
> the terminal can't take says “the path is shown instead of typed and stays until dismissed, with a Copy button except
> while the terminal is dimmed as unavailable” (R-FSQB0). The strip also promises “An uploaded path that was shown
> rather than typed has a Copy button and stays until dismissed” (R-QGTVP).
>
> I recommend keeping the existing strip unchanged, including Copy and Dismiss. Add “or the user is on another session
> or tab” to the reasons to show a path in the first rule and keep the second rule as written. This gives you the same
> way to recover a long path however it got there. The alternative is to add “except for paths that arrived while the
> user was elsewhere” to both Copy guarantees. That honors the plan's literal wording but leaves those paths to be
> transcribed by hand. Neither option adds an Insert button.

The maintainer's answer:

The landing monitor answered this on the maintainer's behalf (`plans/.agents/landing.md`, "Answering blocks"), and took
the executor's recommendation.

A path that arrives while the user is on another session or tab is shown in the same strip as every other path that
Farhelm shows instead of typing. It gets the same **Copy** and **Dismiss** buttons, and it stays until it is dismissed.
As with the other paths, **Copy** is missing while the terminal is dimmed as unavailable. There is still no Insert
button and no new layout, and Farhelm never types that path later.

Why: the plan's default was to reuse the existing strip as it is. When the plan was written, the strip had no buttons.
The change about file transfers has since given it **Copy** and **Dismiss**. Leaving **Copy** out for these paths alone
would add a special case, and the user would have to copy a long path by hand.

For the rules, start from the text on main. In the rule on uploads that don't block typing (R-FSQB0), add "the user is
on another session or tab" to the reasons why a path is shown instead of typed, and keep the promise about **Copy**. The
rule on the strip (R-QGTVP) stays as it is. This replaces the words "No Copy or Insert buttons" in the plan's third
default and anything in the plan that repeats them. The changelog fragment and the tests should describe the strip with
**Copy**.

If the maintainer changes their mind later, that is a follow-up and no reason to stop this plan.

# Active downloads list with progress, Cancel and unseen results

These are instructions to the session that executes this plan, unattended. A later entry in this file's `## Decisions`
wins over anything in the body that it contradicts.

## Goal

Give Farhelm one compact, keyboard-accessible Downloads list that can be opened from any session or tab. It shows every
running download with its progress and a Cancel button, and it keeps the finished and failed results that the user may
have missed until they have been seen. It stays out of the way when there is nothing to show.

### Acceptance criteria

1. While a download runs, the navigation rail's footer has a Downloads button, below the notices bell and above the
   metered hosts count and Hosts. With nothing running or waiting, and the list closed, the button is absent.
2. The list names each running download's file and session and shows the bytes received. When the total is known, it
   shows the total and a thin progress bar.
3. Cancel ends that download only, from any session or tab, at once and without asking. No partial file is left behind.
   Once the whole file has arrived, the row says "Saving…" and has no Cancel.
4. A failed download's line in a terminal or chat names the file.
5. A download that ends out of view, or under the unreachable-host card, still gets its top banner, and is not repeated
   in the list.
6. A result that got no banner and may have been missed waits in the list: a saved file under its final numbered name,
   or a failure with its file and reason. It goes only once the user closes the list after it was in view, or when it
   moves to a banner.
7. Waiting results survive a reconnect to the helm, but not quitting the app. Running downloads still end with either.
8. The list and its Cancel buttons work by keyboard and by pointer, in both themes and both rail widths, with the whole
   rail footer in view at the smallest supported window size.
9. Every rule edit in `## Spec compliance` is in the PR whose code makes the old text false.

## Requirement sources

The four sources below have different weight. The first two are what was asked for and decided. The third binds every
change in this repository. The fourth is the planner's proposal, which a reviewer may challenge and which you may
simplify while the first three still hold.

### 1. The request: covered TODO, verbatim

> - **Show a compact active-downloads list with progress, Cancel, and unseen finished results.** Downloads now continue
>   after switching sessions or closing a tab, leaving no way to see whether a transfer is progressing or hung, or to
>   cancel it from another session. Add one compact, keyboard-accessible list of active downloads reachable from any
>   session or tab — showing each file's name, source session, progress (bytes received, plus total size when known),
>   and a Cancel button — staying out of the way when nothing needs attention. Also retain unseen finished and failed
>   download results in the list (including final numbered filenames and which file failed) until seen
>   (`review_feedback_queue/download-result-fades-unseen.md`; council majority 2–1, with the minority alternative of
>   keeping the list strictly to active downloads and pausing the five-second in-session fade until the window is
>   active). From plan `files-arrive-whole`.

### 2. Maintainer decisions

These are settled. Do not reverse them silently.

1. **Banners stay, and the list holds the rest** (the council majority's option, chosen by the maintainer). A background
   download still gets its top banner. The list keeps unseen finished and failed results that got no banner, such as one
   that ended in the open terminal while Farhelm was unfocused, or one that another result replaced. These results
   survive a reconnect to the helm. `R-9XT34` and `R-TQH4R` change accordingly. Two alternatives were turned down: a
   list of running downloads only, with the fade paused while Farhelm is inactive, and a list that replaces the banners.
2. **Layout, agreed on a visual mockup.**
   - The Downloads button sits in the navigation rail's footer, below the notices bell and above Metered hosts and
     Hosts. It is absent when nothing is active or waiting. It shows the number of running downloads, or a red badge
     when a failed download is waiting.
   - The list opens as a popover. A running download has a progress bar and Cancel when its size is known, the bytes
     received and Cancel when it isn't, and "Saving…" without Cancel at the end. A waiting saved file shows its final
     numbered filename. A waiting failure has a red edge and names the file and the reason. Every row names its session.
3. **Spec updates.** The maintainer authorized every spec update that follows from this plan. The edits under
   `### Must change` are covered. A rule change that is not listed there, and that meets
   `.agents/spec-compliance-review.md`, "Rules that need the maintainer", still blocks.
4. **Execution mode:** no-workhorse. **Review gate:** Opus at high effort. Both are described below.
5. **Release note:** none needed. See the last section.

### 3. Binding repository constraints

- The module spec tree is authoritative. The rules this work has to keep are listed under `### Must honor`.
- `AGENTS.md`, for everything it governs: "Conventional Commits", "Changelog fragments", "Code rules", "Tests and
  validation", "The live install is off-limits", "Sharing the machine with other agents", "Agent scratch space" and
  "Frozen material".
- `plans/AGENTS.md`, "Editing rules" and "Public-repo hygiene", and `plans/.agents/executing.md`, "Executing one plan".
- The helm and the desktop app are always one build (`R-43VDK`), so the download answer can change on both sides at
  once.

### 4. Planner-proposed implementation choices

Each serves the requirement in parentheses. The outline below says how.

- The helm streams progress events on the existing download request. Nothing in the repository streams JSON today, and
  the UI channel must not carry transfers (progress; `R-NBRS5`, `R-EKDXV`).
- Running downloads move out of the operation store into a store of their own. Dropping work never cancels it there,
  except for downloads, and teaching it progress, listing and cancelling for one kind of work would blur that rule for
  all the others (Cancel from any session).
- A separate `publishing` event ends the offer to cancel. A received count equal to the total proves nothing, because a
  file can change while it is read (Cancel leaves nothing half done).
- Progress arrives at most every 100 ms per download, and the window redraws for it at most ten times a second in total
  (`R-YHQG8`).
- Closing the list clears what was in view. There is no Dismiss button on each row, which keeps the list compact ("until
  seen").
- Sizes use decimal units, as the file preview does.
- While the list is open, the button stays even if the last entry goes, so that focus has a place to return to. With
  nothing left, the list says "No active downloads". This only delays the agreed absence until the list closes.
- How the agreed badge fits each rail width: expanded, the row shows "Downloads", the running count and, while a failure
  waits, a red "N failed" beside it. Collapsed, the red badge with the number of failures takes the count's place. With
  only saved results waiting, the button has no count, and its hover help says how many files were saved.
- A file that was saved but could not be opened, although the click asked for that, counts as saved. Its row says it was
  not opened, in the words of the existing `DownloadEnd` sentence.
- A session with an empty title is left out of its row, as in today's banner.
- A result that ended while a dialog was open over the window counts as one the user may have missed. The settled answer
  names its cases as examples, and a success would otherwise fade behind Settings with no banner ("until seen").
- Cancel ignores the later clicks of a double-click, since the next row's Cancel can move under the pointer (Cancel ends
  that download only).

## The checkout

This goal runs in a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). Your first
action is to confirm that one of its remotes points at that repository. If none does, stop: write nothing, the working
log included, do not try an enclosing checkout, and report that the goal has to start from a checkout of
`scode/farhelm`.

Every project path in this file is relative to that checkout's root. Read its current state (base commit, bookmarks,
open PRs) when you start, and never assume the state it had when this plan was written.

## Resume protocol

The working log is this plan's record, `plan/active-downloads-list`. After the claim, run
`cargo xtask records path plan/active-downloads-list` from the checkout root. The log is `log.md` in the directory it
prints, and `notes/` there holds what earlier holders left (`plans/.agents/outside-files.md`, "Files outside the
repository"). Never create a log beside the checkout.

Right after the checkout check, invoke the `agent-resumeable` skill with that log file's path, resolved at run time.

- If the log exists, read all of it, compare it with GitHub and the open `plan/active-downloads-list/*` PRs, and resume
  where the earlier session stopped. Follow `plans/.agents/executing.md`, "Executing one plan", steps 1 and 5 to 7, the
  resume check included. GitHub is authoritative for what was pushed.
- If it does not exist, this is a fresh start. Create it.

Push the records when `plans/.agents/outside-files.md`, "When records are pushed", says to.

## Execution mode: no-workhorse

The maintainer chose this mode explicitly.

- Do not send any unit of your own work to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this is
  the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner at the
  same quality. Agents that might conflict can use separate worktrees or jj workspaces, and you merge the results. You
  own the stack and every PR. Give each delegate a bounded unit within the outline. A mechanism the outline does not
  have is outside its task: it leaves that part undone and reports it, with its checks and unfinished work stated
  honestly.
- The review gate runs at the model and effort named below. Scope reassessment runs at your own.
- When a model is not available as a native sub-agent, launch it through the `scode-harness-shellout` skill.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires". They are exempt from the rules
above and are not routed through galaxy-brain:

- the resume check;
- the cold read of a Blocked question;
- the cold read of the report;
- the spec-compliance review, one reviewer per shard;
- the final user-facing text review, on the model that `.agents/user-facing-text-review.md` fixes.

## Resource watchdog

This is mandatory. Start it right after the resume protocol and before the first delegation, and keep it running for the
whole run.

**Script and files.** Use the `scode-build-goal` skill's bundled `scripts/watchdog`, found at run time next to that
skill's `SKILL.md`, with symlinks resolved. Do not write one of your own. The status file is
`farhelm-plan-active-downloads-list-watchdog.json` in the parent directory of the executing checkout, derived as
`scode-build-goal`, "Placing the files", derives it. It never goes in the record's directory.

**What it watches.** Pass each of these to `watchdog sample` as `--path`: the root of the executing checkout, the home
directory, the system's temporary directory, the directory holding the status file, your own scratch directory, and any
worktree or build directory you later create on another filesystem (restart the sampler with it added). Sample every 60
seconds. Keep the script's default alert levels:

- a filesystem with under 5 GiB free (or under a quarter of its size, if it is smaller than 20 GiB), or under 10% free
  while also under 20 GiB;
- memory, including any cgroup limit, with under 10% available while also under 4 GiB.

It reports a shortage once, again each time the resource loses another quarter, and once when it recovers.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout of 30 minutes.
Each line they print is a notification. A quiet sample prints nothing. The observer prints `STALE` once the status file
is two intervals old. Whenever you re-arm or restart either one, stop the other and arm both again, observer first, then
run `check`. An expiry notice is routine. A monitor that exits is a monitoring failure.

**Codex.** Load the `skillette` skill and use its `skillette-codex-wake-on-exit` mechanism for two separate runs: first
the observer, `watchdog observe --status <file> --exit-on-event`, then the sampler with the same arguments as above.
Then run `check` and go on working.

- The observer goes first because it relays only events recorded after it started. It exits with status 10 on the first
  event, or when the heartbeat goes stale. On that callback, acknowledge it and arm a new observer, then run `check` and
  act.
- After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and
  arm a new sampler.
- The sampler never exits on purpose, so its callback means it died.
- Stop only this session's own runs, through their handles. Wake-ups arrive when a turn ends, and only in an interactive
  session with a connected client. A `codex exec` session uses the fallback.

**Fallback.** If the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, do not lengthen the interval, and do not count a process-exit notification as delivering alerts from a
sampler that is still running. Without `deno` there is no watchdog at all: launches pause until it is installed.

**Verification.** In each session, before starting the real monitors, prove the mechanism on throwaway status files in
your scratch directory with `--interval 5`, run the same way as the real ones:

- a sampler with `--synthetic-alert` delivers an `ALERT`;
- a sampler killed through the `pid` in its status file is reported as an exit;
- a sampler with `--stall-after 2`, watched by an observer armed first, produces `STALE` within two intervals of the
  sample it missed.

Then stop the throwaway runs.

**Acting on alerts.** Run `watchdog check --status <file>` before every new workload launch and at natural boundaries (a
delegate returning, a PR finished, a handoff).

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) means act now. Launch nothing new, remove
  finished worktrees and build caches that this run owns, and wait for or stop the delegate most likely responsible.
  Launch again only once `check` passes. If nothing this run owns can free enough, log a blocker and keep launches
  paused. A disk alert that cannot be cleared follows `plans/.agents/executing.md`, "Executing one plan", on giving a
  claim back.
- A monitoring failure (`STALE`, `ERROR`, a monitor's exit, or `check` failing on the heartbeat's age or an unreadable
  source) pauses launches until monitoring is back and `check` passes. Stop a hung sampler before starting another, so
  that two never write one status file. If a sampler dies again before writing a sample, or a source stays unreadable
  after a restart, log a blocker and wait for the next natural boundary before trying again.
- `RECOVERED` and `FRESH` need only that `check`.

**Lifecycle.** Log the monitor handles, the status file, the watched paths and the delivery mechanism, and carry the
watchdog's state in every handoff note. If the status file's heartbeat is still fresh when a session starts, an earlier
session's monitors are running: stop them through the logged handles where that works, and otherwise end the `pid` the
status file names, before starting your own. Ignore callbacks from runs this session did not arm. A resumed session runs
`check` before its first launch, because the sampler does not repeat an alert. Stop your monitors when the plan closes.

## Implementation outline

### What exists

Downloads already outlive a session switch and a closed tab, and one that ends out of view posts a top banner. The
operation store holds them as `Work::Download`. The host already reports the file's size when it opens the file, and it
accepts an abort. There is no list, no progress and no Cancel, and the failure line does not name its file.

This plan runs after `file-transfer-errors-and-banners.md` has landed. That plan changes the same download code and
builds the neutral banner that this one keeps. It also edits rules that this plan edits; see `### Must change`.

### Streamed answer (PR 1)

- `POST /api/sessions/{id}/files/download` with `save_to_downloads: true` always answers with newline-delimited
  `DownloadProgressEvent` JSON (`application/x-ndjson`). With `false` it relays the bytes as today. The request already
  tells the two apart, so add no `Accept` header, no second JSON reply and no fallback in the client.
- A refusal up to and including `begin_download` stays an ordinary HTTP error. Once the host has opened the file, the
  helm answers 200 and streams:
  - `progress`, with `received` and `total`: one at once with `received: 0`, then at most one every 100 ms, and the
    final count. Nothing is triggered by a byte count.
  - `publishing`, once the whole file has arrived and before the helm puts it in place.
  - exactly one outcome. `saved` carries the fields of today's `DownloadReply`, and a failed opening stays inside it.
    `error` carries `status` and `message`, and is sent only after the helm has tried to remove what it staged. A host
    error already waits for `save.cleanup().await`, and a cleanup that fails is still named in the message. A failed
    local write (`write_chunk`) consumes the save today and only schedules the removal, so make it wait for the removal
    too.
- `http_error` in `crates/farhelm-helm/src/lib.rs` returns a finished response. Split out the step that picks the status
  and words, and use it for both `http_error` and the `error` event, so that there is no second mapping table. The
  headers that steer the client do not apply to the event.
- The response body owns the save, never a detached task, so that dropping the request ends it.
- Change `Transfers::download` in place. It returns the `Transfer<SavedDownload>` and an opaque
  `DownloadProgressUpdates` that exposes no `tokio` type. A line over `ANSWER_MAX_BYTES`, or one that cannot be decoded,
  is `BadReply`. A stream that ends without an outcome is `Lost`. An `error` event is `Refused`.
- Its one production caller is `terminal/files/download.rs`. Adapt it in PR 1 so that the tree builds. It ignores
  progress until PR 2.

### Download store (PR 2)

- `store/downloads.rs` holds the running saves. `UiSession` owns it and retires it. `Work::Download` and
  `OpKey::new_download` go away.
- The store applies progress from all its transfers together, at most ten times a second. The rail follows only the
  counts, not the bytes, so progress never redraws the session list.
- Cancel drops the entry's transfer. It is offered until `publishing` arrives. From then on the helm finishes putting
  the file in place even if its request is dropped, so the row says "Saving…" and has no Cancel. A cancelled download
  posts no banner.
- On Cancel, the `FileLinks` that started the save forgets it. If the status line shows progress, it goes through the
  existing `status_left`: "Copying…" if the copy runs, "Downloading…" if another save runs, otherwise nothing. An
  outcome that is showing stays, and a line the user put away stays away.
- The failure line names its file through `DownloadEnd::sentence`, with `Some((&file, None))`.
- Banners and the five-second fade do not change in this PR.

### The list and its button (PR 2)

- `layers/downloads.rs` holds `DownloadsButton` and `DownloadsPanel`.
- `SessionList::render` reads one `has_downloads` per frame and gives it to both `host_rail::Look` and `FootParts`
  through `foot_height(has_billing, has_downloads)`, so that the two halves of the rail agree.
- The list opens through `layers::open_popover` with the mark of the press, as a popover that lets Tab through. Focus
  starts on the panel, so a stray Enter cancels nothing. When a focused Cancel goes away, focus goes to the panel
  (`R-RW94D`), not to another row's Cancel.
- A running row shows the file, the session, the bytes received (with the total when known), the bar when the total is
  known, and Cancel. Clamp the bar's ratio to 0-1, since a file can grow while it is read. The bar adds nothing for a
  screen reader beside the byte text. Cancel's hover help names the file. Cancel ignores the later clicks of a
  double-click (`Button::first_click_only`), since the next row's Cancel can move under the pointer. Keep the bar
  inline, not as a new shared component.
- When the list closes with nothing left, the button goes. Focus returns as `R-DK175` says, and goes home only when the
  button itself held it. A close by Tab or by a press elsewhere returns no focus (`R-6Z885`). `focus::return_to` already
  does this.
- Reuse `list_panel`, `hairline`, `window_cap` and `entries_stop` (its accessible name becomes a parameter), and
  `entry_frame` with `new: true` for a waiting failure only, because that draws a red edge.
- Move `format_size` to `components/size.rs`, with a small test of its own. The test
  `sizes_and_tiers_use_decimal_boundaries_including_the_exact_limit` stays in `terminal/files/tests.rs`, where `R-QYD9H`
  and `R-PEJ30` name it. Do not merge it with the trash list's size text, which uses binary units.
- The rail notices list stays separate. It draws records the helm keeps, and these are the window's own transfers.

### Waiting results (PR 3)

- A download that ends out of view, or under the unreachable-host card, gets its banner as today and is not in the list.
- The list keeps a result that got no banner when either
  - Farhelm's window was inactive when it ended, or
  - a dialog (Settings, say) was open over the window when it ended, or
  - another result kept it off the status line, or replaced it there before it had faded or been pressed away.
- When the unreachable-host card goes up, the failure on the line and each one it replaced move to banners, as today,
  and leave the list. No result is ever in both places.
- Closing the list removes the results that were in view while it was open. One below the fold stays until it has been
  scrolled to, and one that arrived after the last drawn frame stays. Only a close by the user counts. A reset closes
  the list too, and removes nothing. Judge whether a row is in view from the scroll handle's item bounds, as
  `direct_agent/view.rs` does.
- Waiting results are plain data in `store/downloads.rs`, kept outside `UiSession`, with no task, subscription or
  callback. That is how they survive a reset. The common case needs it: a download ends, the Mac sleeps, and waking
  resets the connection. They are app-wide state, so the bootstrap installs them (`R-TNE41`), beside `notices::install`
  and `local_state::install`, and they are read through `bootstrap::installed` (`R-BEBA1`), never created on first use.
- A waiting failure gives the button its red badge. The button's hover help and accessible name give the numbers of
  running, saved and failed downloads.
- A cancelled download leaves no result.

### Size and uncertainty

Three PRs of high complexity. The effort is in the streamed answer, in moving saves to their own store without losing a
report, and in a keyboard-accessible list in the rail. There is no supervisor protocol, database, installer or CLI
change.

## Scope reassessment

Before you implement a substantial departure from this outline, have a fresh-context review done at your own model and
effort. Give it the TODO, the maintainer's decisions, any `## Decisions`, the outline, the current diff, and the
proposed departure: what changed, why it is necessary, and which simpler alternative was ruled out. A new parser,
registry, recovery protocol or compatibility layer can signal a departure. So can a new mechanism that does the job of
an existing one, or a generalization the outline did not plan. These are examples, not a blacklist. Repeated corrective
reviews of the same component also call for this before another round of repairs. Reuse an existing review or checkpoint
that can answer the question, rather than scheduling periodic ones or reviewing every helper.

A close call between reuse and duplication that the outline did not foresee is a routine fork when every option stays
within the agreed scope: decide it after the reassessment and log it as DECISION. Otherwise "Unattended fallback" below
applies.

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

Name that private file in the prompt, in your scratch directory. A reviewer cannot authorize weaker behavior.

## PR discipline

- Build a linear stack with the `jjstack` skill. Bookmarks are `plan/active-downloads-list/<nn>-<short-name>`.
- Every PR stays a draft. Never mark one ready, and never merge.
- The base is the one that `plans/.agents/executing.md`, "Executing one plan", step 6 sets up: `main@origin`, or this
  plan's own open PRs on a resume, never another plan's PRs. Stay on it. Do not rebase onto `main@origin` in the middle
  of the stack or before delivery. The landing monitor does that rebase. If `main` moves in a way that matters, note it
  for the report.
- Before each push of a plan bookmark, follow step 9 there, including the check that the claim is still yours.
- When a PR needs correcting, restructure it rather than adding a correction on top. That covers this plan's PRs from
  earlier runs too. Code added in one PR and deleted in a later one means the stack has the wrong shape.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one exception there, `custom-agent-contract.md`,
  does not apply, because the custom-agent contract does not change.
- Commit messages, PR titles, changelog fragments and validation follow `AGENTS.md`, "Conventional Commits", "Changelog
  fragments" and "Tests and validation", and the files those sections name, as they stand when you run.
- Small, obvious fixes go into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

## The stack

### PR 1: `refactor(helm): stream progress while saving a download`

Bookmark `plan/active-downloads-list/01-stream-progress`.

- **Code:** `crates/farhelm-proto/src/file_transfers.rs`, `crates/farhelm-helm/src/downloads.rs`,
  `crates/farhelm-helm/src/lib.rs`, `crates/farhelm-helm-client/src/transfers.rs`,
  `crates/farhelm-helm-client/src/lib.rs`, `crates/farhelm-helm-client/src/fake/transfers.rs`,
  `crates/gui/farhelm-gui/src/terminal/files/download.rs`.
- **Tests:**
  - every event against its literal JSON;
  - success; a host error halfway, with staging gone before `error` is sent; a failed local write, which waits for the
    same removal before `error` is sent; a supervisor `Unauthorized` arriving as 502;
  - the throttle; `publishing` before `saved`; a relay that is still plain bytes;
  - `cancelled_desktop_save_removes_staging_and_aborts_the_host` keeps its name, which two rules cite. It now drops the
    response body, with the host silent after its first chunk;
  - dropping the body during publication leaves the whole file and no staging folder;
  - in the client: an oversized line, a stream that ends early, an `error` event, a dropped transfer. Update the three
    existing tests that call `Transfers::download`, `crates/farhelm-helm-client/tests/real_helm.rs` included.
- **Comments that become false:** in `file_transfers.rs`, the NOTE about helms and desktop apps of different releases.
  Its opening becomes: "NOTE: The helm and the desktop app that share these types are always one build (R-43VDK), so the
  format may change on both sides at once. The tests below pin the literal JSON so that a change is deliberate." Also
  the text on `FileRequest` about answering a `DownloadReply` and about a client of another release, and the docs of
  `download_file` and its module. The same reason is in the docs of the tests that pin these bodies: they pin the
  literal JSON so that a change is deliberate, not because another release reads it (R-43VDK). Those tests are
  - in `file_transfers.rs`, `every_body_decodes_from_and_encodes_to_its_literal_json` and
    `optional_fields_may_be_left_out`;
  - in `crates/farhelm-helm/src/downloads.rs`, `stat_routes_and_returns_fresh_host_evidence`,
    `native_open_uses_only_published_allowlisted_save_and_preserves_failures` and
    `desktop_save_uses_unique_names_and_cleans_a_failed_transfer`;
  - in `crates/farhelm-helm-client/src/transfers/tests.rs`, `stat_posts_the_path_and_decodes_the_hosts_evidence` and
    `download_bytes_asks_for_a_relay_and_answers_the_body_exactly`.
- **Specs:** items 1 to 3 under `### Must change`.
- **Changelog:** no fragment. Nothing changes for a user.

### PR 2: `feat(gui): list running downloads with progress and cancel`

Bookmark `plan/active-downloads-list/02-downloads-list`.

- **Code,** under `crates/gui/farhelm-gui/`: `src/store.rs`, `src/store/downloads.rs`, `src/session.rs`,
  `src/operations.rs` and every exhaustive match over `Work` (`src/operations_tests.rs`, `src/session_list/outcome.rs`,
  `src/hosts/progress.rs`, `src/hosts/status.rs`), `src/terminal/files.rs`, `src/terminal/files/download.rs`,
  `src/terminal/files/copy.rs`, `src/components/mod.rs`, `src/components/size.rs`, `src/layers.rs`,
  `src/layers/downloads.rs`, `src/notices_bell.rs`, `src/rail_notices.rs`, `src/session_list.rs`,
  `src/session_list/host_rail.rs`, `src/assets.rs`, `assets/icons/download.svg` (Farhelm's own drawing), and the
  goldens.
- **Tests:**
  - progress, with an unknown total, a total of 0, and more received than the total;
  - the redraw cap, and a rail that does not redraw while the counts stay the same (`render_count.rs`), also across a
    reset;
  - Cancel from another session and for a chat's download; no Cancel once `publishing` has arrived; Cancel with a copy
    running, another save running, both at once (the line then says "Copying…"), a copy's or a save's failure showing, a
    success showing, and a line put away; and no banner after any of them;
  - a double-click on a Cancel with another running download below it, which ends one download;
  - the file named on the failure line, in terminals and chats;
  - the list's keyboard walk, Escape and scrolling, a focused row ending, and the last row ending while the list is
    open;
  - focus return when the list closes with nothing left: to the control that held focus before it opened, home when the
    button itself held it, and nowhere new after a press elsewhere;
  - rail order, both rail widths, and the whole footer in view at 720 by 560 with Metered hosts shown;
  - hostile file names and session titles stay escaped;
  - banners unchanged.
- **Comments that become false:** in `transfers.rs`, "so only a reset or Quit abandons one", since Cancel does too (keep
  the sentence about a file the GUI never hears about). In `operations.rs`, the text about downloads. In
  `terminal/files/download.rs`, that the operation store holds the save, and that the terminal's own line names no file.
- **Specs:** items 4 to 23.
- **Changelog:** amend `releasing/changelog.d/downloads-finish-in-background.md` if it is still unreleased. Otherwise
  add a fragment.

### PR 3: `feat(gui): keep download results until they are seen`

Bookmark `plan/active-downloads-list/03-unseen-results`. This is the last code PR.

- **Code,** under `crates/gui/farhelm-gui/`: `src/store/downloads.rs`, `src/session.rs`,
  `src/terminal/files/download.rs`, `src/layers/downloads.rs`, `src/bootstrap.rs`, `src/local_state.rs` and `src/lib.rs`
  (comments only), `src/layers.rs` if it has to answer whether a dialog is open, `src/notices.rs` if the rows need its
  wording, and the goldens.
- **Tests:**
  - a save that ends with the window inactive waits; one that ends in view in an active window does not;
  - a save that ends with Settings open over its terminal waits;
  - a quick save replaced by a second one waits, and so does a success behind a failure;
  - two saves of one name give two entries;
  - two failures in view and then the unreachable-host card: two banners and an empty list;
  - closing removes only results that were in view; a late result stays; a reset with the list open removes none, and
    the results are still there after it;
  - a waiting failure gives the button its red badge and is in its accessible name, in both rail widths;
  - a saved file that could not be opened says so and has no red edge.
- **Comments that become false:** in `src/local_state.rs` and `src/lib.rs`, that the selected session's id is "the one
  piece of window state" that outlives a reset. Say that it outlives one, and cite `R-TQH4R` for the rest.
- **Specs:** items 24 to 32.
- **Changelog:** amend the fragment PR 2 wrote or amended.
- **TODO cleanup:** remove the covered entry, "Show a compact active-downloads list with progress, Cancel, and unseen
  finished results.", from `TODO.md`. It is the only entry this plan covers.
- **Review-queue cleanup:** narrow these three items and their lines in `review_feedback_queue/INDEX.md`. Read
  `review_feedback_queue/AGENTS.md` first. Reread the items too, since the plan before this one works nearby. If one has
  nothing left, remove it.

  | Item                                    | This plan fixes                       | What stays queued                                                                        |
  | --------------------------------------- | ------------------------------------- | ---------------------------------------------------------------------------------------- |
  | `download-result-fades-unseen.md`       | a result that fades unseen            | opening, revealing or copying the saved path                                             |
  | `download-has-no-progress-or-cancel.md` | the name, size, progress and a Cancel | "Copying…" names no file; a read that hangs on a stalled network mount has no time limit |
  | `download-failure-names-no-file.md`     | the download's failure line           | the "Copy failed:" line, unless it has been fixed by then                                |

- **Optional:** a short pointer in `website/docs-notes.d/`, only for something a docs writer could miss from the diff
  and `CONTRACT/`.

New comments cite `R-ESSR9` and `R-9XT34` for the guarantees and keep only the local reason, such as why the save is not
spawned.

## Review gate

Before you finish a PR, have its changes reviewed by **`opus` at `high` effort**. This is an explicit demand for that
model and effort, not a unit to choose a model for. The reviewer is a single agent with a fresh context and none of this
session's conversation. Launch it as a native sub-agent, or through the `scode-harness-shellout` skill when your harness
cannot run that model natively. It is not a swarm.

Its charter, in full:

> review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt carries that charter and names the root of the executing checkout, the commit range or bookmark under review,
this plan's acceptance criteria and `## Decisions`, and the findings file in your scratch directory. For test changes,
also give it what `AGENTS.md`, "Tests and validation", says the reviewer gets.

Address what it finds before you move on. On a PR that needs a spec-compliance review, finish this gate first
(`plans/.agents/executing.md`, "Executing one plan", step 8).

After the last PR, the whole-stack spec-compliance review runs, and then the user-facing text review, because this stack
adds wording to the app (step 11 there).

## Decision logging

Log each major design decision in the working log as it happens, under a scannable DECISION label, above all those that
could reasonably have gone the other way. Say what the alternatives were. A decision that is not logged is a hidden one.

## Unattended fallback

Nobody is watching this run. Never ask the maintainer anything in conversation: no direct question, no question tool or
approval prompt you could choose to raise, no offer of more work, no menu of next steps, and no turn that ends waiting
for a confirmation. This holds whatever a skill or the harness suggests. A question asked there would only stall the
plan.

Every fork goes one of two ways:

- **You decide it.** Routine forks within the agreed scope are yours. Take the option that best fits this plan, its
  `## Decisions` and the specs, log it as DECISION, and carry on. Drop planner-invented machinery you find unnecessary,
  as long as the requested behavior and the repository's constraints still hold.
- **It is a block.** That is a decision only the maintainer can make: a material widening of scope, a weakened
  guarantee, a required behavior left out, a rule change that needs the maintainer and is not covered below, or a
  conflict that needs a design choice. No fallback of that kind was agreed for this plan. Finish the independent work
  first, and pause only what depends on the answer. Then block as `plans/.agents/executing.md`, "Executing one plan",
  step 10, describes. A review finding or a log entry is not an authorization.

Things the maintainer should know, optional ideas and possible follow-ups go into the report, as statements. None of
them is a reason to stop.

If a decision narrows the scope, rewrite the obligations here that it affects, and remove the excluded code and checks
rather than leaving them as hidden requirements.

## Done criterion

The goal is achieved when every PR of the stack exists, open and unmerged, and has passed its review gate, and the
latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's closing step, not
part of this goal.

## Spec compliance

Five reviewers checked the draft of this plan against the module spec tree, and their lists are joined here. The
maintainer then settled the open question. Five reviewers checked this file after that answer, and their repairs are
included.

How to use this section:

- Execution-time reviews follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11.
  `.agents/spec-compliance-review.md`, "Repeating a review", decides whether a follow-up needs another pass.
- Each edit under `### Must change` is a step of the PR it is listed under.
- A rule change that is not listed here and that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that
  need the maintainer") is a block. Any other unlisted edit is made in the same work and reviewed on its merits.
- Verified local corrections to text or specs do not restart ordinary code review, scope reassessment or unaffected
  runtime checks.

To route the planned work, run `scripts/spec-for` on the code paths listed under each PR, and `scripts/spec-for --part`
for `file-links`, `hosts-ui`, `desktop-chrome-and-ui`, `keyboard-focus`, `notifications-notices`, `helm-connection`,
`session-view` and `direct-agents`.

### Must change

Each item is marked **confirmed** (the maintainer decided it) or **routine** (it follows from the settled behavior).
Their authorization of spec updates covers all of them.

`NEW-CLIENT`, `NEW-LIST`, `NEW-BUTTON` and `NEW-STORE` stand for rules that do not exist yet. Give each a real ID when
you write it, and use that ID wherever the text below has the placeholder. Each new rule gets one `enforced_by`
paragraph that names tests of its PR. An edited rule that gains a promise also cites the new test for it (`R-ESSR9`,
`R-9XT34`, `R-6V6DF`, `R-TQH4R`). When a test that an edited rule cites moves or changes its name, update the citation
in the same PR.

The current texts are those on `main` when this plan was written. `file-transfer-errors-and-banners` lands first and
also edits `R-1ZM6T`, `R-6HJWY`, `R-X7G70` and `R-CZFGC`, mostly to add file-contents copies. For those four, both
versions are given. Other plans edit `R-CZFGC`, `R-X7RG1` and `R-6V6DF` too, in other clauses. If the landed text
differs from what is quoted, keep what the other plan added and make the same change of meaning.

#### PR 1

1. **`R-X1SRH`** (`crates/farhelm-proto/src/gui_api/CONTRACT.md`), routine
   - Current summary: "File-transfer JSON bodies are `farhelm_proto::file_transfers` types shared by helm and helm
     client."
   - New summary: "File-transfer JSON bodies and a save's streamed events are `farhelm_proto::file_transfers` types
     shared by helm and helm client."
   - Current detail: "The stat and download JSON bodies and the attachment upload's answer are these types, so neither
     side restates the other's."
   - New detail: "The request and stat bodies, the events of a save into Downloads and the attachment upload's answer
     are these types, so neither side restates the other's."
2. **`R-ESSR9`** (`crates/farhelm-helm/src/sessions/CONTRACT.md`), routine
   - Current summary: "A `save_to_downloads` request stages in the desktop's Downloads filesystem, privately where that
     filesystem has file permissions, and publishes only after successful EOF."
   - New summary: the same, followed by "Once the host has opened the file, the helm answers 200 with a stream of
     events; only the last event, never the status, says whether the file was saved."
   - Current detail: "The desktop supplies its platform Downloads directory to the embedded helm. The reply returns the
     destination path as JSON."
   - New detail, first paragraph: "The desktop supplies its platform Downloads directory to the embedded helm. A refusal
     before the stream starts is an ordinary HTTP error. After that the body is newline-delimited
     `DownloadProgressEvent` JSON (`application/x-ndjson`): progress, one `publishing` event once the whole file has
     arrived, and exactly one outcome. That is `saved`, with the destination path and any opening outcome (R-NQW57), or
     `error`, sent only after the helm has tried to remove what it staged (R-KE4A4), with the status and words an
     ordinary refusal would have had (R-CMWST). A body that ends without either did not report a save. The total is the
     size the host reported on opening and may prove wrong, since the file can change while it is read (R-2G1PC)."
   - New detail, second paragraph: "Accepted gap: dropping the request once publication has begun does not stop it. The
     complete file stays in Downloads and nothing reports it."
3. **`NEW-CLIENT`**, beside `R-EKDXV` (`crates/farhelm-helm-client/CONTRACT.md`), routine
   - Current: no current rule.
   - New summary: "A save into Downloads reports its progress as it runs, and only the helm's `saved` event completes
     it: a stream that ends early or can't be read is a failed transfer. Dropping the transfer cancels it unless the
     helm has begun to publish the file (R-ESSR9)."
   - New detail: "The helm's stream is R-ESSR9's. Progress reaches the GUI through a type of this crate, so the GUI
     needs no async runtime (R-APDH7, R-S6WTM). A save has no deadline (R-PRFPG), so a stalled one stays open until its
     transfer is dropped."

#### PR 2

4. **`R-9XT34`** (`CONTRACT/file-links.md`), first part, routine: Cancel and the file's name come from the TODO
   - Current summary: "Download status shows at the top of that terminal: success fades after a few seconds; a failure
     stays until the next click or download there, or moves to a notice when the unreachable-host card goes up. A
     download goes on after its session is left or its tab closed (Quit and a window reset still end it). If the
     terminal or chat it was started in isn't the one shown when it ends, or is dimmed under that card, a notice that
     stays until dismissed names the file and, when it has a nonempty title, the session, and says where the file was
     saved or why it failed."
   - New summary: "a failure stays until" becomes "a failure names the file and stays until", and "(Quit and a window
     reset still end it)" becomes "(Cancel in the downloads list, which reports nothing, Quit and a window reset still
     end it)". The rest stays word for word.
   - New detail, last paragraph: "A cancelled download reports no outcome, neither on the line nor in a notice. What the
     line says then is R-GJ3JZ's."
5. **`NEW-LIST`** (`CONTRACT/file-links.md`), confirmed: the layout and contents come from the agreed mockup
   - Current: no current rule.
   - New summary: "One list, reachable by pointer and keyboard from any session or tab, shows every running download
     with its file, session, bytes received (and the total when known) and, until the whole file has arrived, a Cancel
     that leaves no partial file behind."
   - New detail: "The session is left out when its title is empty. Cancel acts at once, without asking, and only on its
     own download. The later clicks of a double-click cancel nothing more, since the next row can move under the pointer
     (R-6V6DF). Cancel is offered until the whole file has arrived. After that the row says "Saving…", and the save
     finishes and is reported. The total is what the host reported, and a file that changes while it is read can pass
     it. Accepted gap: a Cancel pressed just as the file finishes arriving can leave the finished file in Downloads with
     nothing said."
   - The file's `scope` line gains "the downloads list and Cancel".
6. **`NEW-BUTTON`**, beside `R-K8ZS0` (`CONTRACT/hosts-ui.md`), confirmed: the place, absence and count come from the
   agreed mockup
   - Current: no current rule.
   - New summary: "While the downloads list (NEW-LIST) has an entry or is open, the rail shows a Downloads button
     between the notices bell and the metered count, with the number of running downloads if there are any; otherwise
     the button is absent. Its hover help and accessible name say how many are running."
   - New detail: "The button has a label when expanded (R-S9E1X)."
7. **`NEW-STORE`**, beside `R-1ZM6T` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`), routine
   - Current: no current rule.
   - New summary: "Running saves into Downloads belong to the UI session's download store, not to the terminal or chat
     that started them. Cancel or a reset ends them, and neither removes a saved file."
   - New detail: "The store is `crates/gui/farhelm-gui/src/store/downloads.rs`. Each save is its own entry, so two saves
     of one name are two entries. Ending one drops its transfer, and the helm removes what it staged (R-KE4A4). Cancel
     is withdrawn once the helm reports the whole file received, because the helm finishes putting a file in place even
     when its request is dropped. Accepted gap (R-ESSR9): once the helm has the whole file, dropping the request no
     longer stops the save. A Cancel pressed before the window hears of that can leave a saved file that nothing
     reports. A reset at any time after it can leave one that only the generic notice covers (R-97RYH)."
8. **`R-1ZM6T`** (same file), routine
   - Current on `main`: heading "Dropping a waiter cancels nothing but a save"; summary "Dropping a waiter never cancels
     work the helm accepted, except a save into Downloads, which ends with a reset (detail)."; detail "A waiter is a
     view, a completion, or a reset retiring the store; dropping one sends no cancel for work the helm accepted. A save
     into Downloads is different: its waiting task owns the HTTP transfer (R-TPNGF), so a reset that drops the task ends
     the save, and the helm removes what it staged (R-KE4A4)."
   - As the earlier plan leaves it: the heading ends "but a save or a contents copy"; the summary ends "except a save
     into Downloads, which ends with a reset, and a file-contents copy, whose read ends with its terminal or chat
     (detail)."; and the detail adds "A file-contents copy's task owns its transfer the same way, but the terminal or
     chat holds it through its file links (R-6HJWY) and cancels the read when it goes (R-NY7J3)."
   - New heading: "Dropping a waiter cancels nothing but a contents copy".
   - New summary: "Dropping a waiter never cancels work the helm accepted, except a file-contents copy, whose read ends
     with its terminal or chat; saves into Downloads live in the UI session's download store, where Cancel or a reset
     drops the transfer (detail)."
   - New detail: "A waiter is a view, a completion, or a reset retiring the store; dropping one sends no cancel for work
     the helm accepted. A save into Downloads is not operation-store work: its entry in the download store owns the HTTP
     transfer (R-TPNGF), so Cancel or a reset ends the save, and the helm removes what it staged (R-KE4A4). A
     file-contents copy's task owns its transfer too, but the terminal or chat holds it through its file links (R-6HJWY)
     and cancels the read when it goes (R-NY7J3)."
9. **`R-RY5HT`** (same file), detail, routine
   - Current: "... and host adds (numbered, since neither has its ID yet), saves into Downloads (numbered, since each is
     independent), a session's tunnels, ..."
   - New: remove "saves into Downloads (numbered, since each is independent), ". The rest stays.
10. **`R-6HJWY`** (same file), routine
    - Current summary on `main`: "Task handles are stored under the operation that owns them, not held by views or
      detached, except that an app-wide owner holds the wait for Settings → Export & import's Save or Open panel
      (R-YBFYG)." The earlier plan adds a second exception: "and that a terminal's or chat's file links hold the read of
      their contents copy, which ends with that terminal or chat (R-X7G70)".
    - New summary: "under the operation that owns them" becomes "under the operation or download that owns them". Both
      exceptions stay.
    - Current detail, first sentence: "The handle sits in the operation store, under the key of what the work acts on."
    - New first sentence: "The handle sits in the operation store, under the key of what the work acts on, or in the
      download store, under its save." The rest stays.
11. **`R-1ASHS`** (same file), routine
    - Current summary: "The operation stores are app-level and outlive the views that start work."
    - New summary: "The operation stores and the download store outlive the views that start work."
    - Current detail: "The operation stores are `crates/gui/farhelm-gui/src/operations.rs`. Work started from a view
      settles after the view is gone."
    - New detail: "The operation stores are `crates/gui/farhelm-gui/src/operations.rs`, and the download store is
      `crates/gui/farhelm-gui/src/store/downloads.rs`. Work started from a view settles after the view is gone."
12. **`R-F8C4B`** (`crates/gui/farhelm-gui/INTERNALS.md`), table row, routine
    - Current: "Pending work (the operation stores) and the store"
    - New: "Pending work (the operation stores), downloads and their waiting results, and the store". The row lands
      whole in PR 2.
13. **`R-GJ3JZ`** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), first part, routine
    - Current summary: "Saves and the copy share one status line: a success never replaces a showing failure; progress
      returns when an outcome leaves mid-run; a refused click clears it; a click on it only puts it away."
    - New summary: "Saves and the copy share one status line: a success never replaces a showing failure; progress
      returns when an outcome leaves mid-run; cancelling a save puts a progress line back to what still runs and leaves
      a showing outcome alone; a refused click clears the line; a click on it only puts it away."
    - Detail, added after "again rather than going blank.": "Cancelling a save changes the line only if it shows
      progress. It then says "Copying…" if the copy runs, "Downloading…" if another save runs, and otherwise goes."
    - Detail, current: "A progress line put away this way stays away until a save or copy starts or ends."
    - Detail, new: "A progress line put away this way stays away until a save or copy starts, or ends other than by
      being cancelled."
14. **`R-X7G70`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), routine
    - Current summary on `main`: "Closing a terminal abandons its file check; an unfinished save goes on and reports in
      a notice (R-9XT34)." As the earlier plan leaves it: "Closing a terminal abandons its file check and cancels its
      contents copy, which a notice reports (R-NY7J3); an unfinished save goes on and reports in a notice (R-9XT34)."
    - New summary: in either version, "an unfinished save goes on and reports in a notice (R-9XT34)" becomes "an
      unfinished save goes on until it ends or is cancelled, and reports as R-9XT34 says".
    - Current detail: "The operation store holds running saves, so a save outlives its terminal but not a reset or Quit,
      after which the helm removes what it staged."
    - New detail: "The download store holds running saves, so a save outlives its terminal but not a Cancel, a reset or
      Quit, after which the helm removes what it staged." Sentences the earlier plan added stay.
15. **`R-6Z885`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), routine: the notices panel already contradicts it
    - Current summary: "A popover may take focus without trapping Tab (the tunnel list); leaving it closes it."
    - New summary: "A popover may take focus without trapping Tab (list panels such as tunnels, notifications and
      downloads); leaving it closes it."
    - Current detail, opening: "A popover may take focus without trapping Tab (`Popover::tab_through`), for the
      product's tunnel list: it starts on its first control and Escape returns focus to where it was before the popover
      opened"
    - New detail, opening: "A popover may take focus without trapping Tab (`Popover::tab_through`), for the product's
      list panels: focus starts where the opener says, on the first control or on the panel itself so that a stray Enter
      presses nothing, and Escape returns focus to where it was before the popover opened". The rest stays.
16. **`R-85PA5`** (same file), routine
    - Current summary: "Session-row bells, the rail's notices panel and the status chimes are not notice-center
      surfaces."
    - New summary: "Session-row bells, the rail's notices and downloads panels and the status chimes are not
      notice-center surfaces."
    - Detail, added after "with no notice-center step.": "The rail's downloads panel isn't one either: it draws the
      window's own downloads from the download store, not records the helm keeps."
17. **`R-04M12`** (`CONTRACT/desktop-chrome-and-ui.md`), routine
    - Current summary: "Menu, dropdown, notification-list and tunnel-list help shows just outside the panel (right, else
      left) with a notch; else above or below."
    - New summary: "Menu, dropdown, notification-list, downloads-list and tunnel-list help shows just outside the panel
      (right, else left) with a notch; else above or below."
    - Detail: "actions in the notification and tunnels lists" becomes "actions in the notification, downloads and
      tunnels lists".
18. **`R-N5WFK`** (`crates/gui/farhelm-gui/src/layers/INTERNALS.md`), routine
    - Current summary: "Sidebar and rail help go right only; menus, selects and the two panels try right, then left."
    - New summary: "Sidebar and rail help go right only; menus, selects and the notification, downloads and tunnels
      panels try right, then left."
    - Detail: "the notification and tunnels panels try the right and then the left" becomes "the notification, downloads
      and tunnels panels try the right and then the left".
19. **`R-CZFGC`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), detail, routine: a cancelled download reports
    nothing
    - Current on `main`: "A download that ends while the chat isn't shown reports in a notice (R-9XT34)." As the earlier
      plan leaves it: "A download that ends while the chat isn't shown, or a contents copy that fails or is cancelled
      then, reports in a notice (R-9XT34, R-NY7J3)."
    - New: in either version, "A download that ends while the chat isn't shown" becomes "A download that finishes or
      fails while the chat isn't shown". The rest stays.
20. **`R-X7RG1`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), detail, routine: the notices panel is already
    missing from it
    - Current: "or the tab-through tunnel list, R-HW2AY"
    - New: "or a tab-through list panel, R-6Z885, R-HW2AY". The summary stays.
21. **`R-6V6DF`** (`CONTRACT/keyboard-focus.md`), summary, routine: it applies the recorded decision of 2026-12-24 that
    stray input is ignored
    - Current: "close no further tab (R-Z8SP5) and reach nothing under the file status line or refused-click explanation
      that the first click put away (R-GJ3JZ)."
    - New: "close no further tab (R-Z8SP5), cancel no further download (NEW-LIST) and reach nothing under the file
      status line or refused-click explanation that the first click put away (R-GJ3JZ)." The detail stays.
22. **Manifests and introductions,** routine: `crates/gui/farhelm-gui/src/store/CONTRACT.md` and
    `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` gain `NEW-LIST` in `implements_rules`. The `store` manifest
    already has `R-9XT34`, and `layers` implements both product parts. The introductions and the manifest `summary`
    lines name the new code: in `store`, the download store (`crates/gui/farhelm-gui/src/store/downloads.rs`); in
    `layers`, the rail's downloads panel (`crates/gui/farhelm-gui/src/layers/downloads.rs`).
23. **`spec-lore/HISTORY.md`,** routine. Don't record the accepted gaps, the button staying while the list is open, or
    how the badge fits each rail width as confirmed by the maintainer: those are the planner's (`R-SMCM7`).
    - Progress and a cancel button, which the decision of 2026-12-24 left out, are now wanted (`R-9XT34`, `R-1ZM6T`,
      `R-X7G70`). Quit still ends a download.
    - The maintainer agreed the list and its button on a mockup (`NEW-LIST`, `NEW-BUTTON`): a Downloads button below the
      notices bell and above Metered hosts and Hosts, absent when nothing is active or waiting, with the running count;
      and a popover whose rows name the file and session, with progress and Cancel while a download runs and "Saving…"
      without Cancel at the end.
    - The decision of 2026-12-24 that stray input is ignored now also covers a double-click on Cancel (`R-6V6DF`,
      `NEW-LIST`).

#### PR 3

24. **`R-9XT34`**, second part, **confirmed by the maintainer**
    - Current: the summary and detail as PR 2 left them. Detail: "a success that finishes while a failure shows is not
      shown."
    - New summary, added at its end: "A result that got no notice and that the user may have missed (cases in detail)
      waits in the downloads list (NEW-LIST)."
    - New detail: "is not shown" becomes "is not shown there". New last paragraph: "A result waits in the downloads list
      when it gets no notice and Farhelm's window was inactive or a dialog was open over it when it ended, or another
      result kept it off the line or replaced it there before it had faded or been pressed away. A failure that moves to
      a notice when the card goes up leaves the list. A cancelled download leaves no result there either."
25. **`NEW-LIST`**, confirmed: waiting results come from the same answer and the mockup
    - Current: as PR 2 left it.
    - New summary, added at its end: "Results that wait there (R-9XT34) stay until the user closes the list after they
      came into view."
    - New detail, added: "A waiting result names the file and, when it has a nonempty title, the session, and says where
      the file was saved or why it failed. One that was never scrolled into view, or that arrived after the list was
      last drawn, stays for next time. A close that the user didn't make, such as a window reset's, removes none.
      Waiting results survive a window reset (R-TQH4R) but not Quit."
26. **`NEW-BUTTON`**, confirmed: the red badge comes from the mockup
    - Current: "Its hover help and accessible name say how many are running."
    - New: "A waiting failure gives it a red badge, which takes the running count's place when the rail is collapsed,
      and its hover help and accessible name say how many are running, saved and failed."
    - New detail, added: "The red badge gives the number of failures. It stands beside the running count when the rail
      is expanded and takes its place when the rail is collapsed. With only saved results waiting, the button shows no
      count."
27. **`NEW-STORE`**, detail, routine
    - Current: "so two saves of one name are two entries."
    - New: "so two saves of one name are two entries with two results." Added: "Results that wait for the user (R-9XT34)
      are finished data kept outside the UI session, with no task, subscription or callback."
28. **`R-TQH4R`** (`CONTRACT/helm-connection.md`), **confirmed by the maintainer**
    - Current summary: "A reset keeps the selected session by id if it still exists, and the app remembers the last
      terminal chosen in each session. Kept dictated recordings stay too (R-3J7J9)."
    - New summary: "A reset keeps the selected session by id if it still exists, and the app remembers the last terminal
      chosen in each session. Kept dictated recordings (R-3J7J9) and the results of ended downloads that wait in the
      downloads list (R-9XT34) stay too."
29. **`R-PFA82`** (`crates/gui/farhelm-gui/src/store/CONTRACT.md`), routine: it follows from item 28
    - Current summary, ending: "except the wait for Settings → Export & import's Save or Open panel (R-YBFYG)."
    - New ending: "except the wait for Settings → Export & import's Save or Open panel (R-YBFYG) and the waiting results
      of ended downloads, which are finished data with no task (R-TQH4R)."
    - New detail, added: "Waiting results of ended downloads also stay outside this owner. A transfer still running ends
      with the reset (R-1ZM6T)."
30. **`R-GJ3JZ`**, second part, detail, routine
    - Current: "A hidden success's work is still done: the file is in Downloads, or the contents are on the clipboard;"
    - New: "A hidden success's work is still done: the file is in Downloads and its result waits in the downloads list
      (R-9XT34), or the contents are on the clipboard;"
31. **Manifests,** routine
    - `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` gains `R-9XT34` in `implements_rules`, since its rail is
      where a waiting result can be reached.
    - `crates/gui/farhelm-gui/src/store/CONTRACT.md`, the reason on the `local_state.rs` claim. Current: "(from session)
      the reset's one survivor (selected session id); belongs in store/session/local_state.rs". New: "(from session) the
      selected session's id, which survives a reset; belongs in store/session/local_state.rs".
32. **`spec-lore/HISTORY.md`,** routine: record the maintainer's answer. It extends the decision of 2026-12-24 on how a
    background download reports its end (`R-9XT34`), and it adds a survivor to the window reset decided on 2026-11-12
    (`R-TQH4R`). The mockup also settled the red badge and what a waiting row shows (`NEW-LIST`, `NEW-BUTTON`). Two
    alternatives were turned down: a list of running downloads only, with the fade paused while Farhelm is inactive, and
    a list that replaces the banners. The limits in item 23 on what to call confirmed apply here too, and so does the
    dialog case in `R-9XT34`, which the planner drew from that answer.

### Must honor

- **`CONTRACT/file-links.md`:** `R-M10FN`, `R-N7S0F`, `R-XRKHP`, `R-NY7J3`, `R-1JGRX`, `R-PEJ30`, `R-FAC96`, `R-KBW56`,
  `R-M5XPE`, `R-FAJVX`, `R-EDXZZ`, `R-3RJ9Q`, `R-4NRBB`, `R-6NG78`, `R-MCW64`, `R-XH6XQ`, `R-TYWK4`, `R-E25N5`,
  `R-6WGM2`, `R-45469`, `R-4884P`, `R-5Z6TC`, `R-5BT61`: what a click does, its limits and its trust boundary do not
  move, and no partial file is left.
- **`CONTRACT/hosts-ui.md`:** `R-K8ZS0`, `R-RAXFJ`, `R-S9E1X`, `R-JNBM8`, `R-8NRSF`, `R-F1PHB`, `R-2G9MF`, `R-Q4HRN`,
  `R-JB20V`, `R-1AZV3`, `R-BTJAS`, `R-6SPBZ`, `R-236HN`: the rail's order, widths and reachable footer.
- **`CONTRACT/notifications-notices.md`:** `R-MQG5A`, `R-ZHGRB`, `R-HN20X`, `R-K4XZ4`, `R-FVDZW`, `R-BBQ36`, `R-7GGBZ`:
  the bell stays first, and downloads are not the helm's notices.
- **`CONTRACT/desktop-chrome-and-ui.md`:** `R-VZAZZ`, `R-7WYCK`, `R-4J7VJ`, `R-01W00`, `R-2PSBB`, `R-WN3S5`, `R-PFT7C`,
  `R-8NA14`, `R-SNKGA`, `R-A373P`, `R-RKT1Z`, `R-NPQ44`, `R-G530C`, `R-QTZK0`, `R-XJFST`, `R-SWD0C`, `R-VJJZA`,
  `R-WDYX3`, `R-8SP9C`, `R-DQXPF`.
- **`CONTRACT/keyboard-focus.md`:** `R-R6TZG`, `R-1AA63`, `R-8E0C9`, `R-V4P1S`, `R-GF2M4`, `R-Y35VV`, `R-S0XCJ`,
  `R-9K1CK`, `R-REG31`, `R-RPNXY`, `R-JM7S7`, `R-DK175`, `R-KR9GC`, `R-2805S`, `R-ZQ9X6`, `R-2J825`, `R-W4PPP`,
  `R-A06TZ`, `R-HHRNV`, `R-AMCX3`: only a press opens the list, nothing steals focus, and everything is reachable by
  keyboard.
- **`CONTRACT/helm-connection.md`:** `R-97RYH`, `R-E830M`, `R-HTCR3`, `R-PT9X1`, `R-J5DDH`, `R-SWM7Z`, `R-2N7QS`,
  `R-EYM56`, `R-KD04V`, `R-D7EJM`, `R-G9KB0`, `R-5NHH8`, `R-NX2GG`, `R-RH35H`: running saves end on a reset under its
  notice alone, a stalled one gets no deadline, and Cancel acts on the row that was shown.
- **Other product parts:** `R-WHJ9X`, `R-08DR0`, `R-PKGSY`, `R-81NFE`, `R-F7DP1`, `R-HD5JQ`
  (`CONTRACT/session-view.md`); `R-Z6HX9`, `R-TVR0D`, `R-GB343`, `R-0HQSX` (`CONTRACT/direct-agents.md`); `R-VQKYV`,
  `R-B37QE`, `R-6P0SX` (`CONTRACT/session-identity.md`); `R-WP6AH`, `R-W5BYY`, `R-ZBSXP` (`CONTRACT/attachments.md`);
  `R-N7GHQ`, `R-R9RPJ`, `R-1QVQG`, `R-AHFM9` (`CONTRACT/host-operation-waits.md`); `R-X1JQC`, `R-0776A`, `R-5V0X2`
  (`CONTRACT/durability-and-upgrades.md`); `R-07RYQ` (`CONTRACT/security.md`).
- **`CONTRACT/global.md`:** `R-0GZCQ` (at every PR), `R-765KA`, `R-KJ5VF`, `R-039HR`, `R-BN9KY`, `R-2N1JJ`, `R-DCCV6`,
  `R-CZJE4`, `R-S4PS3`, `R-7RVP9`, `R-X654M`.
- **Root `INTERNALS.md`:** `R-S6GA7`, `R-CWTPV`, `R-NVVVC`, `R-7NVTN`, `R-CH45P`, `R-QDBET`, `R-5HAG9`, `R-48XTJ`,
  `R-R73TB`, `R-WT484`, `R-973H7`, `R-F64VS`, `R-4DGJ9`, `R-SMCM7`, `R-STXSN`, `R-3BX7G`.
- **Helm:** `R-PAHYP`, `R-5ZBG8`, `R-6D2GZ`, `R-2G1PC`, `R-SH24Q`, `R-KE4A4`, `R-4AXJE`, `R-B22TF`, `R-20RCH`,
  `R-WS0GA`, `R-NQW57`, `R-JVN9Q`, `R-31V1J`, `R-BC6W2` (`sessions`); `R-T9M0P`, `R-97TAW`, `R-TPNGF`, `R-KSKBX`,
  `R-Q2CWP`, `R-DDPSF`, `R-YFS7C`, `R-CMWST`, `R-08Y9D` (one client, so one form of reply); `R-JZJ55`, `R-SHJD9`
  (`ui_channel`); `R-5NSZ7`, `R-99B7G`, `R-M53EJ`, `R-7K7FY`, `R-PRFPG`, `R-MCZDY`, `R-Y967T` (`client`).
- **Supervisor `service`:** `R-FVFVW`, `R-VRBXS`, `R-TN67E`, `R-BRQB7`.
- **Helm client, protocol and desktop:** `R-APDH7`, `R-EKDXV`, `R-NBRS5`, `R-5SWCC`, `R-VBSZ0`, `R-VJ8GN`, `R-59V36`,
  `R-CS7NM`, `R-5MTN3`, `R-43VDK` (no path for a helm of another build), `R-S6WTM`, `R-MMSW3`, `R-4K6V3`, `R-8MRC4`,
  `R-G645K`, `R-WTHDF`, `R-SAMRN`, `R-44AXK`, `R-A9CWW`, `R-RQX27`, `R-HSMRA`, `R-6A4K7`.
- **GUI crate:** `R-TNE41`, `R-BEBA1`: the bootstrap installs the waiting results, which live outside the UI session.
- **GUI `store`:** `R-XC6EG`, `R-TA0MY`, `R-J76YW`, `R-B403W`, `R-30C28`, `R-XBJDM`, `R-PQZHY`, `R-H800G`, `R-NY4Y2`,
  `R-KDK16`, `R-SQRTQ`, `R-0M22M`, `R-TS3PM`, `R-51X61`, `R-V608W`, `R-JT80P`, `R-XTSRJ`.
- **GUI `layers`:** `R-3G09N`, `R-MRDFC`, `R-DBKX9`, `R-KB711`, `R-SH3DN`, `R-Z0P6X`, `R-9B0KF`, `R-HW2AY`, `R-PKRA3`,
  `R-35JH4`, `R-YXHDK`, `R-D2GV0`, `R-F4JWS`, `R-AXZPT`, `R-GXHZE`, `R-S87Y5`, `R-EEJDD`, `R-MGBQ4`, `R-GZTRS`,
  `R-YNWCW`, `R-EN4P4`, `R-CXNA1`, `R-3Q60E`, `R-X6MVG`, `R-48FS7`, `R-M97AP`, `R-PNXHJ`, `R-J9MZ8`; also `R-V5WP6`,
  `R-53H0K` and `R-HNHN8`, which stay true because the banners stay.
- **GUI `terminal`, `direct_agent` and `session_list`:** `R-2K6VH`, `R-QYD9H`, `R-8D3PZ`, `R-FS5ZT`, `R-5Q508`,
  `R-WZMRH`, `R-04JD0`; `R-67S0N`; `R-SH1ET`, `R-VBSGD`, `R-1WSEW`, `R-DKCFE`.
- **GUI `components` and `focus`:** `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-V21EK`, `R-N9C6S`, `R-95RYK`, `R-NJES0`,
  `R-KNSJK`, `R-2ZY9Q`, `R-PQ114`, `R-Q56DY`, `R-N004A`, `R-4QMTF`, `R-8AQQD`, `R-ZXHK1`, `R-BN6N3`, `R-BB5SS`,
  `R-CEG08`, `R-YHQG8` (no redraw above ten a second), `R-XNP4W`, `R-2HHWP`, `R-S3PJN`, `R-3Z621`, `R-5EKBR`, `R-MWZE0`,
  `R-7KSHE`; `R-J71VR`, `R-XBPQ5`, `R-GTEKC`, `R-57V6P`, `R-895Y0`, `R-FZ5CF`, `R-RW94D`, `R-MGT79`, `R-60DWB`,
  `R-4XB1H`, `R-8GH0R`, `R-C6Q1P`, `R-QA2VK`.

### Concern answers

- **Root triggers** `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: no to all. The host already
  reports the size and accepts an abort. Nothing is stored on disk.
- **What an older or newer component sees:** no. The changed answer is between the app and the helm it embeds, which are
  always one build (opened: `R-43VDK`, `R-RH35H`). The tests that pin the literal JSON change on purpose.
- **What survives a restart:** no. Waiting results live in the running app. They outlast a window reset, not Quit.
- **Installer, updater, Mac bundle or release site:** no.
- **The CLI surface, or what an agent sees in its terminal:** no.
- **An outbound connection, credential flow, trust decision or destructive action:** no. Cancel discards only bytes that
  were never published (opened: `CONTRACT/file-links.md`).
- **A per-harness or per-provider branch in shared code:** no.

## Release note

No release note needed.

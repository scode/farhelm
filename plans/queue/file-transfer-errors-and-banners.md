# File transfer errors, a neutral download banner, upload strip controls and copy notices

You are the executing agent for the plan `file-transfer-errors-and-banners`. This file is your goal. It is written for
an unattended run under `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". Where this file and
those files describe the same step, follow them as they stand when you run.

## Goal

Make file transfers in Farhelm's desktop app say what really happened, and make the messages about them usable:

1. A copy of a remote file's contents that is cut short says that the file could not be read to the end, instead of
   blaming the connection to the helm.
2. A Mac can save to a Downloads folder on a drive that keeps macOS's download mark in a companion file, which is
   refused today.
3. A background download that worked reports in a neutral top banner, so that red means something went wrong.
4. A large upload that the host refuses, before the first byte or partway, shows the host's reason and says that the
   file was not uploaded.
5. The upload strip over a terminal, and its counterpart in a direct agent's chat, has a Copy button on each uploaded
   path that was shown instead of typed, and one Dismiss for its messages.
6. The message about a dropped folder speaks only of that folder.
7. A contents copy that is cut off because the user left the session, or that fails out of view when its host drops
   away, reports in a notice.

### Acceptance criteria

- **Cut-short copy.** A contents copy whose body ends early after a success status reads "Copy failed: the file could
  not be read to the end — the host may have disconnected. Try again." The clipboard is unchanged. A copy that fails to
  reach the helm keeps today's words.
- **Mac downloads.** A save to a drive with a companion mark file takes the name with a marked empty file and renames
  the complete file over it, with no trial hard link. An I/O error while looking for the companion refuses the save. If
  the saved file doesn't carry the mark after the rename, or that can't be told, the file is removed and the save is
  refused with a reason.
- **Neutral banner.** A background download that was saved, and opened if that was asked for, uses the neutral style in
  both themes, with text and buttons at a contrast of at least 4.5:1. Failures, refusals, downloads that were saved but
  failed to open, and every other top banner stay red.
- **Refused large upload.** An upload refused before its first byte or partway, repeated many times over real loopback
  at a size well beyond the socket buffers, always gives the host's exact reason and the not-uploaded outcome. The
  client doesn't read the rest of a large file.
- **Upload strip.** Copy puts the raw path on the clipboard. A shown path survives later uploads, session switches and a
  window reset until it is dismissed or its session is gone. Dismiss clears every standing message, leaves `Attaching …`
  alone and stays in reach while the lines scroll. Both buttons work from the keyboard. A drag that starts on the strip
  outside the buttons still selects terminal text.
- **Dropped folder.** A folder dropped with ordinary files leaves the files uploaded, and its message claims nothing
  about them.
- **Copy notices.** Leaving during a contents copy posts one red notice that names the file and, when it has a title,
  the session, and says that the copy was cancelled and nothing was copied. A copy that fails out of view or under the
  unreachable-host card gives its reason in such a notice. No late copy overwrites newer clipboard text.
- The specs, tests, changelog fragments, `TODO.md` and the review feedback queue match what was built, as "PR stack" and
  `## Spec compliance` say.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace that contains the session's working directory (a `.git` file counts as well as a `.git` directory). It
counts as the project when any of its remotes points at `scode/farhelm` on GitHub, over SSH or HTTPS.

Your first action is to confirm that. If the nearest checkout is not one of the project, stop before the resume
protocol, write nothing, the log included, and report that the goal has to start from a checkout of `scode/farhelm`.
Never try an enclosing checkout instead. Every project path in this file is relative to the root of the checkout the
executing session runs in.

## Resume protocol

The working log is the plan's record, `plan/file-transfer-errors-and-banners`. After you hold the claim, run
`cargo xtask records path plan/file-transfer-errors-and-banners` from the checkout root. The log is `log.md` in the
directory it prints, and `notes/` beside it holds what earlier holders left (`plans/.agents/outside-files.md`, "Files
outside the repository"). Never create a log beside the checkout.

Right after the checkout check and the claim, invoke the `agent-resumeable` skill with the absolute path of that
`log.md`, resolved at run time.

- If the log exists, an earlier session started this work. Read all of it and resume where it left off. Check it against
  reality first: the VCS state, the open `plan/file-transfer-errors-and-banners/*` PRs and the latest `## Decisions`
  entry, with GitHub authoritative for what was pushed. Do the resume check of `plans/.agents/executing.md`, "Executing
  one plan", step 7. Don't start over.
- If it doesn't exist, this is a fresh start. Create it through the skill.

Push the records when `plans/.agents/outside-files.md`, "When records are pushed", says to.

## Execution mode

The mode is **no-workhorse**, by the maintainer's explicit choice.

- No unit of your own decomposition goes to a weaker model or a lower effort than yours.
- Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already
  active, this is the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish the work sooner
  without costing quality. Whether to use them is your call. Concurrent agents that might conflict can work in separate
  worktrees or jj workspaces, placed per `AGENTS.md`, "Agent scratch space", and you merge the results. You own the
  stack and every PR.
- Give a sub-agent a bounded unit within the outline, and name the instruction files that govern it. A new mechanism
  that the outline doesn't have is outside its task. If it finds that one is needed, it leaves that part unbuilt and
  says so in its report, with its checks and unfinished work stated honestly.
- A sub-agent whose model isn't available natively is launched through the `scode-harness-shellout` skill.

These sub-agents are required and exempt from the rule against delegating your work (`plans/AGENTS.md`, "Sub-agents this
file requires"). None is routed through galaxy-brain:

- the resume check;
- the cold read of a Blocked question, and the cold read of the report;
- the spec-compliance review, one reviewer per shard;
- the final user-facing text review, which runs on `gemini-4-neon` at `high` effort via Antigravity and on no other
  model. This plan changes in-app wording, so it applies.

The first three kinds run as fresh-context, read-only native sub-agents on your own model. The scope reassessment review
below also runs at your own model and effort. The review gate keeps the model and effort it names.

Slow builds and tests run where the maintainer's settings for the slot say (`plans/.agents/outside-files.md`, "The
maintainer's settings").

## Resource watchdog

Starting the watchdog is mandatory. Do it right after the resume protocol and before the first delegation or slow build,
and keep it running until the plan closes. A full disk or an out-of-memory kill would otherwise end the run with no
signal. Use the script the `scode-build-goal` skill bundles as `scripts/watchdog`, next to that skill's `SKILL.md`.
Resolve its location at run time, with symlinks resolved. Don't write a watchdog of your own. The script's module docs
describe each subcommand's output.

**What it watches**

- The status file is `farhelm-plan-file-transfer-errors-and-banners-watchdog.json` in the parent directory of the
  executing checkout, derived as `plans/.agents/outside-files.md`, "Files outside the repository", says. It never goes
  in the record's directory.
- Pass each of these to `sample` as a `--path`, resolved at run time: the root of the executing checkout, the home
  directory, the system temporary directory, the directory that holds the status file, and your own scratch directory.
  When you later create a worktree or build directory on another filesystem, restart the sampler with it added.
- The interval is 60 seconds, with the script's default alert levels: a filesystem under 5 GiB free (or under a quarter
  of its size, for one smaller than 20 GiB), or under 10% free while also under 20 GiB; and memory, any cgroup limit
  included, under 10% available while also under 4 GiB. It reports a shortage once, again each time another quarter is
  lost, and once when it recovers.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes). Each
printed line is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the status file is
two sample intervals old. Keep the two in step: when either is re-armed or restarted, stop the other, arm both again
with the observer first, then run `check`. An expiry notice is routine. A monitor that exits is a monitoring failure.

**Delivery in Codex.** Through the `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill and follow that
entry), arm `watchdog observe --status <file> --exit-on-event` first and then the sampler, as two separate runs. Then
run `check` and go on working. The sampler never exits on purpose, so its run wakes you only if it dies. The observer
exits with status 10 and prints the event on the first event recorded after it started, or when the heartbeat goes
stale. On that callback, acknowledge it and arm a fresh observer. After a `STALE`, also stop the hung sampler with
`wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new sampler. Then run `check` and act. Stop
only this session's own runs, through their handles. The wake-up arrives at the end of a turn, and only in an
interactive session with a connected client. A `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at natural boundaries. Don't poll the
status file on a timer, don't lengthen the interval, and don't count a process-exit notification as delivering alerts
from a sampler that is still running. Without `deno` there is no watchdog. That counts as a dead monitor, so launches
pause until it is installed.

**Verification.** In each session, before the real monitors, prove the mechanism on throwaway status files in your
scratch directory with `--interval 5`, run the same way as the real ones: a sampler with `--synthetic-alert` delivers an
`ALERT`; a sampler killed through the `pid` in its status file is reported as an exit; and a sampler with
`--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample intervals of the sample
it missed. Stop the throwaway runs afterwards.

**Acting on it**

- A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to act. Stop
  launching delegates and heavy work, remove finished worktrees and build caches that this run owns, wait for or kill
  the delegate most likely responsible, and resume only once `check` passes. If nothing this run owns can free enough,
  record the shortage in the log as a blocker and keep launches paused. `plans/.agents/executing.md`, "Executing one
  plan", says how a claim is given back when a disk alert can't be cleared.
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on the heartbeat's age or an unreadable
  source) pauses launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after
  stopping a hung one, so that two never write the same status file. A sampler that dies again before writing a sample,
  or a source that stays unreadable after a restart, is logged as a blocker and not retried before the next natural
  boundary.
- `RECOVERED` and `FRESH` need nothing beyond that `check`.
- Run `watchdog check --status <file>` before every heavy launch and at natural boundaries: a delegate returning, a PR
  finished, a handoff.

**Lifecycle.** Record the monitor handles, the status file, the watched paths and the delivery mechanism in the log, and
the watchdog's state in every handoff note. If the heartbeat is still fresh when a session starts, an earlier session's
monitors are still running. Stop them through the logged handles where that works, otherwise kill the `pid` the status
file names, and only then start your own. Ignore callbacks from runs this session didn't arm. A resumed session runs
`check` before its first launch, because the sampler doesn't repeat an alert it already delivered. Stop the monitors
when the plan closes.

## Requirement sources

Three kinds of requirement follow, and they carry different weight. The TODO entries and the maintainer's decisions are
what was asked for. The repository constraints bind every change. The planner's choices are ways to meet the first two,
and a reviewer may challenge them. The `pf-` labels are this plan's own shorthand. `TODO.md` doesn't carry them.

### The TODO entries, verbatim

All seven come from `TODO.md`, `## Plan follow-ups`.

**`pf-068`**

> **Fix the error message when copying a remote file's contents to the clipboard is cut short.** When copying a file's
> contents from a remote host fails partway through after transfer begins, report that the file could not be read to the
> end, note that the host may have disconnected, and tell the user to try again—leaving the clipboard unchanged and
> keeping the helm-connection error when reaching the local helm itself fails. Closes
> `review_feedback_queue/cut-short-copy-blames-helm.md`. From plan `config-transfer-is-safe`.

**`pf-080`**

> **Use the reserve-and-replace fallback for Mac downloads to drives with companion download-mark files.** When a Mac's
> Downloads folder sits on a network drive that supports hard links while storing macOS's download mark in a separate
> companion file, Farhelm currently downloads the whole file and then refuses to save it because hard-linking leaves the
> companion file behind. Route those drives straight to the existing reserve-and-replace fallback used for exFAT and FAT
> drives, remove the fragile trial-link probe, and treat I/O errors when checking for a companion file as errors rather
> than silently bypassing the check. Note the caveats: this extends the brief empty-file overwrite window between
> reserving the name and replacing it to shared network drives (only a program overwriting that exact name without
> checking can lose a file, and a crash at that instant can leave an empty file), and whether AppleDouble companion
> files keep the download mark across rename on SMB/NFS has not been verified on a real Mac; keep refusing if the mark
> does not hold. From plan `files-arrive-whole`.

**`pf-081`**

> **Add a neutral top-banner style for successful background downloads.** Successful background downloads (including
> downloads that saved and opened cleanly) currently use the red alert top-banner style, training users to ignore real
> alerts. Add one reusable neutral (non-error) top-banner style with readable text and buttons in both themes for
> successful completion notices, while keeping failures, refusals, and downloads that saved but failed to open in the
> existing red alert style. Leave other top banners alone. From plan `files-arrive-whole`.

**`pf-083`**

> **Deliver the host's real refusal reason when a large upload fails before or partway through transfer.** When a large
> upload is refused early or mid-stream (for example because the host's disk fills up), dropping the unread request body
> closes the local loopback connection while the client is still writing, turning the host's refusal and "not uploaded"
> outcome into a misleading lost-connection or "couldn't confirm" message
> (`review_feedback_queue/refused-large-upload-hides-reason.md`). Fix the client/helm transfer path so early and
> mid-stream refusals reliably deliver the host's actual reason and not-uploaded outcome for uploads of any size. From
> plan `files-arrive-whole`.

**`pf-084`**

> **Add a Copy button for shown-only uploaded paths and a Dismiss control for the attachment strip.** When Farhelm shows
> an uploaded file's remote path in the strip floating over a terminal instead of typing it in (such as while an agent
> waits on a question or after a terminal program ends), the strip has no Copy button, its text cannot be selected
> (dragging selects terminal text underneath), later uploads replace earlier paths, and nothing dismisses it. In one
> coordinated change, add a keyboard-accessible Copy button on shown-only uploaded paths and a Dismiss control for
> messages in that strip, keep shown-only paths visible across later uploads and session switches until dismissed, and
> keep drag-to-select working on the terminal underneath (`review_feedback_queue/uploaded-path-cannot-be-copied.md`,
> `review_feedback_queue/attachment-failure-line-cannot-be-dismissed.md`). From plan `files-arrive-whole`.

**`pf-085`**

> **Fix the mixed dropped-folder message so it does not claim nothing was uploaded.** Dropping ordinary files alongside
> a folder uploads the files while skipping the folder, yet the error strip falsely says nothing was uploaded
> (`review_feedback_queue/dropped-folder-says-nothing-uploaded.md`). Reword the message when files were also dropped so
> it speaks only of the skipped folder. From plan `files-arrive-whole`.

**`pf-086`**

> **Report when switching sessions or losing a host cancels a file-contents copy.** Copying a remote file's contents to
> the clipboard is currently dropped silently if you switch sessions or the host becomes unreachable mid-read, leaving
> stale clipboard contents with no word (`review_feedback_queue/session-switch-drops-contents-copy-silently.md`). Post a
> clear notice naming the file instead of failing silently, without letting a late copy overwrite newer clipboard text.
> From plan `files-arrive-whole`.

### Decisions the maintainer made at planning

Do not reverse these.

- **Mode and review gate.** No-workhorse mode, and one Opus high reviewer on every PR.
- **Spec updates.** The spec updates that follow from this plan are authorized with it. `## Spec compliance` says what
  that covers and what still blocks.
- **Layout, agreed on a visual preview:**
  - A completed background download has a neutral, non-error top banner, in the dark and the light theme, that contrasts
    with the existing red alert banner.
  - The upload strip floats over the terminal as it does today and scrolls internally. One Dismiss serves the whole
    strip and stays in reach while the lines scroll. Each uploaded path that was only shown has a Copy button.
  - The dropped-folder message has the form "`src/` is a folder — only files can be attached, so it wasn't uploaded". It
    speaks only of the skipped folder when ordinary files were dropped with it.
- **Order.** The plan depends on no other plan.
- **Highlight.** The plan gets no release highlight. Each PR still leaves the changelog fragment `AGENTS.md` asks for.

### Binding repository constraints

- The rules under `## Spec compliance`, `### Must honor`.
- `AGENTS.md`: "Conventional Commits", "Changelog fragments", "Frozen material", "Code rules", "TODO.md and FLAKES.md",
  "Tests and validation", "The live install is off-limits", "Sharing the machine with other agents", "Agent scratch
  space", "Claude Code shell commands" and "Instructions by path". Read each file a path entry names before you touch
  that path. For this plan that includes `review_feedback_queue/AGENTS.md` and `.agents/validation.md`.
- `plans/AGENTS.md`, "Editing rules", "Trivial fixes go in the work, not the report" and "Public-repo hygiene".
- `.agents/test-authoring.md` for every new or changed test.

### Choices the planner made

The planning page showed the main ones as defaults, and they stand with the plan. They are still implementation choices:
if one turns out to be unnecessary, drop it, as long as the TODOs, the maintainer's decisions and the rules hold.

1. **A Mac save checks the mark again after the rename**, and removes the file if the mark is gone. The TODO says to
   keep refusing if the mark doesn't hold, and only a check afterwards can tell. The cost is that on a drive that drops
   the mark, the file is in Downloads without it between the rename and the removal, and a crash or force-quit in that
   moment can leave it there. Today such a drive gets no file at all.
2. **For a refused upload, the helm discards the rest of the body and the client stops sending.** HTTP/2 is ruled out:
   the TODO doesn't ask for it, and it would change what the loopback guard accepts (`R-A4NRA`, `R-FV91W`, both security
   rules).
3. **Leaving a session still cancels a contents copy, and now says so.** Finishing it in the background would need a way
   to cancel that the operation store doesn't have, and would widen the known gap where a late copy replaces something
   copied in another app.
4. **One Dismiss clears the whole strip.** Dismissing an error therefore also clears an uploaded path that hasn't been
   copied yet.
5. **Copy notices are red**, cancellations included. The neutral style is only for downloads that worked.
6. **The neutral banner reuses the existing neutral button**, which makes it about 2 px taller than the red banner.
7. **The folder message has one wording**, whatever else was dropped, so nothing has to know the rest of the drop.
8. **A chat kept running out of view isn't kept longer for a copy.** If its prompts settle first, the copy is cancelled
   and the notice says so.

## Implementation outline

The plan is four small PRs, about 550 to 750 lines outside tests. There is no protocol, database, installer or CLI
change. Most of the difficulty is in the desktop UI: focus, clicks and scrolling on the upload strip, and copy notices
that must stay silent on a window reset. The outline names existing code as it stood at planning. Check the names
against the checkout. In this section, `terminal/`, `direct_agent/`, `components/`, `goldens/` and bare GUI file names
are under `crates/gui/farhelm-gui/src/`.

### `pf-080`: Mac downloads on companion-mark drives

Today `publish` in `crates/farhelm-helm/src/downloads.rs` marks the staged file, tries a throwaway hard link, and
refuses the save when a companion file exists and the link worked. `Path::exists` hides I/O errors.

- Remove the trial link. After marking the staged file, look for its companion with `Path::try_exists`. An I/O error
  refuses the save.
- When there is a companion, publish by reserve-and-replace. `StagedStream::publish_on_any_drive`
  (`crates/farhelm-common/src/files.rs`) has one production caller, so give it a parameter that skips the hard-link
  attempt. It keeps its name loop, reservation, marking of the reserved name and cleanup.
- After the rename on such a drive, check that the saved path still carries `com.apple.quarantine`. If it doesn't, or
  the check fails, remove the saved file and refuse. The check and the removal run while `NativeStaging`'s lock is held,
  before `drop(owners)`, so that Quit can't fall between them (`R-NVVVC`).
- The three Mac-specific steps (set the mark, look for the companion, check the mark afterwards) stay private to
  `downloads.rs` and are injected together where `mark` is injected today. `farhelm_common::files::FaultSeam` gains
  nothing, because `files.rs` never makes these calls.

### `pf-083`: the reason for a refused large upload

Today the upload route answers and drops the unread body. The connection closes with bytes still arriving, and the
client usually sees the broken connection instead of the answer.

- **Helm** (`crates/farhelm-helm/src/uploads.rs`): `upload_attachment` keeps hold of the body. When `relay_body` fails,
  a small task goes on reading and discarding the body while the answer goes out. It ends when the body ends or errors,
  or when no bytes arrive for `CLIENT_UPLOAD_STALL_TIMEOUT`. The task holds only the body, never the upload guard or the
  host's activity claim. This covers refusals before the first byte and partway.
- **Client** (`crates/farhelm-helm-client/src/transfers.rs`): `upload` ends its body stream as soon as it has read the
  answer (`take_until` on a signal that also fires when the transfer is dropped), so a large file isn't read to its end.
- Everything else stays: plain HTTP/1.1, the same headers, one `reqwest` client, the loopback guard.
- Remove the `NOTE` on `TransferError::upload_outcome` about early refusals that become `Lost`.
- Accepted limit: a refusal from a layer in front of the route (the credential check, the loopback guard) isn't drained
  and can still read as lost. Those are not refusals by the host.

Both halves are needed. A throwaway probe outside the repository, on Linux loopback with the locked `axum`, `hyper` and
`reqwest` versions, measured refusals before the first byte and partway:

| Approach                                          | Reason arrived | Reason lost | Most bytes sent      |
| ------------------------------------------------- | -------------- | ----------- | -------------------- |
| Today's shape, 256 MiB                            | 2              | 98          | 13 MiB               |
| HTTP/1.1, helm drains, 256 MiB                    | 100            | 0           | 103 MiB when sampled |
| HTTP/1.1, helm drains, client stops, 2 GiB        | 400            | 0           | 100 MiB              |
| HTTP/1.1, helm drains, client doesn't stop, 2 GiB | 10             | 0           | all 2 GiB            |

The probe did not run on a Mac or in Farhelm's own code. PR 2's repeated loopback tests are the check there.

### `pf-068`: cut-short copy

- Add `TransferError::BodyCutShort(String)`. Only `Request::DownloadBytes` produces it, by mapping the `Lost` that
  `read_capped` returns after `check_status` succeeded. `upload_outcome()` reads it as `Unknown`. `export_config` and
  `read_answer` keep `Lost`.
- `FileLinks::read` (`terminal/files/copy.rs`) logs the cause with `tracing::warn!` and shows the sentence in
  "Acceptance criteria".

### `pf-081`: neutral banner

- `components::Banner` gets a tone: the red alert (default) or neutral. Neutral uses existing theme colors, and its
  buttons are the existing `Tier::Neutral` with `.compact()`, so there is no new button tier. The tone is applied at
  render, so that the builder's order doesn't matter.
- `main_view.rs` uses it only for `DownloadEnd::Saved` when no open was asked for, or when the file was opened.
- The contrast is pinned in both themes, and the `ended_download_notices` golden gains a case for a file that was saved
  and opened.

### `pf-084`: Copy and Dismiss on the upload strip

- `Line.refusal: bool` in `terminal/attachments.rs` becomes a kind:
  - a refusal, which `live()` clears and which isn't carried;
  - a failure, which a later successful upload supersedes and which is carried;
  - a landed line, which holds the uploaded path as `HostText`, survives later uploads, and is carried with its path
    across session switches and resets. It goes only by Dismiss or when its session is proved gone.
- Each landed line has a `components::copy_button` that copies the path's raw value. The line shows the path escaped.
  The button's id comes from the line's number.
- One **Dismiss** clears every standing line and leaves `Attaching …` alone. It is drawn only while there is something
  to clear, and sits outside the scrolling part. Its hover help says more than its label, such as "Dismiss upload
  messages".
- An inert strip draws no controls. In a direct agent's chat the buttons use `Button::on_dark(true)`, because the
  transcript is dark in both themes.
- **Mouse.** Only the buttons stop the press. A press anywhere else on the strip still goes through `strip_press`, so a
  drag selects terminal text and a click does nothing. `Attachments::covers` uses the outer strip's bounds. In a
  terminal the buttons use `keeps_focus_on_press`, so that a click leaves the keyboard where it was on Linux as on a
  Mac.
- **Keyboard.** The scroller opts in to `focus::scroll_region`, so that Tab brings an off-screen Copy into view.
  `components::scroll_from_controls` goes on the box around both the scroller and Dismiss, so that the page keys work
  from every control. The strip keeps its `Role::Status` scroll stop. When Dismiss removes the focused control, focus
  goes home through the focus coordinator.

### `pf-085`: dropped folder

`DIRECTORY_TEXT` becomes `" is a folder — only files can be attached, so it wasn't uploaded"`. The tests in
`terminal/attachments/tests.rs` and `direct_agent/tests.rs` that pin the old sentence follow. The messages about an
interrupted upload also say "nothing was uploaded". They are true and stay as they are.

### `pf-086`: a cut-off copy says so

The copy stays owned by the terminal's `FileLinks`, and leaving still cancels it. What is new is that the user is told.

- **Leaving** means another session, a closed tab, a deleted session, or anything else that takes the terminal or chat
  away. When the owning `AttachedTerminal` or `DirectAgentView` is released, it cancels a copy in flight. If there was
  no newer clipboard write since the copy started, it posts a red notice naming the file and, if it has a title, the
  session, saying that the copy was cancelled and nothing was copied. File name and title are captured at the click.
- **The trigger is the owner's release, not that of `FileLinks`.** The popover of an open file display can keep
  `FileLinks` alive after its owner (see the `on_screen` field's doc in `terminal/files.rs`), and until it lets go the
  read could still finish and write the clipboard.
- **Host lost.** A copy that fails while its terminal or chat isn't shown, or is dimmed under the unavailable card,
  posts a red notice with the reason. A copy failure already on the status line when the card goes up moves to a notice
  through the path downloads use: `Status.failed` and `Status.replaced` in `terminal/files/download.rs` hold either
  kind.
- **Chats kept alive out of view** (`R-CZFGC`) go on with their copy while they are kept, and so do their shell tabs.
  The session pane lets such a chat go as soon as its submitted work settles, whether or not a copy is running, and that
  doesn't change. A failure, or the chat being let go before the copy ends, posts the notice.
- **Silent cases.** A copy replaced by a newer one, a success out of view, a window reset or displacement (the reset's
  own notice covers it) and Quit post nothing. `AttachedTerminal::retire` and `DirectAgentView::retire` tell `FileLinks`
  to drop the copy quietly first, as `Attachments` already does.
- No late write is possible after leaving, because the owner drops the read as it goes. `R-1JGRX` is unchanged.
- `operations.rs` is not touched.

### Left out on purpose

- The "Insert path" action that `review_feedback_queue/uploaded-path-cannot-be-copied.md` suggests. The TODO asks only
  for Copy.
- Guarding against a double-click on Dismiss, whose second click lands on the terminal, as `R-6V6DF` treats fresh input
  today. It can select a word, and a completed selection copies (`R-TASG4`), so it can replace a path the user has just
  copied. Name it in the report as a possible follow-up.
- Configuration import, which can lose an early refusal the same way. Name it in the report as a possible follow-up.
- User-facing docs pages.

## Scope reassessment

Before you implement a substantial departure from the outline, have a fresh-context sub-agent at your own model and
effort review it with the charter below. Give it the TODO entries, the maintainer's decisions and any `## Decisions`
entry, the outline, the current diff and the proposed departure: what changed, why it is necessary, and which simpler
alternative was ruled out. Name a private findings file in your scratch directory in the prompt.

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

Examples of a departure here are moving the contents copy into the operation store, switching the local connection to
another HTTP version, a second banner component or a new button tier, a second list for the strip's messages, or a new
`FaultSeam` method. They are examples, not a blacklist. Repeated corrective reviews of the same component also call for
this review before another round of repairs. If an existing review or delegation checkpoint can answer the question, use
that one. Don't schedule reassessments periodically or for every helper.

A close call between reuse and duplication that planning didn't foresee is a routine fork when every option stays within
the agreed scope: decide it after the review and log it as DECISION. Otherwise the boundary in "Unattended fallback"
applies.

## PR discipline

- Build a linear stack of reviewable PRs with the `jjstack` skill. Bookmarks are
  `plan/file-transfer-errors-and-banners/<nn>-<short-name>`, with the names in "PR stack".
- The base is `main@origin`, or this plan's own open PRs on a resume, set up once at step 6 of
  `plans/.agents/executing.md`, "Executing one plan". It is never another plan's PRs. Stay on that base. Never rebase
  onto `main@origin` between PRs or before delivery, because the landing monitor owns that rebase. If `main` moves in a
  way that affects the stack, note it for the report.
- PRs stay drafts. Never mark one ready, and never merge.
- When a PR needs correcting, restructure it instead of adding a correction on top. That holds for all of this plan's
  own open PRs, including ones an earlier run built. Code added in one PR and removed in a later one means the stack
  should have a different shape.
- Before every push of a plan bookmark, do what `plans/.agents/executing.md`, "Executing one plan", step 9, says,
  including the check that the queue line still carries your claim id.
- Never edit `plans/`. The plan's state moves only through its script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one exception, `custom-agent-contract.md`,
  doesn't apply here. A gotcha that a docs writer could miss may go in `website/docs-notes.d/` as a short pointer note,
  under `website/AGENTS.md`, "Regular changes do not edit docs pages".
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Changelog fragments follow `AGENTS.md`,
  "Changelog fragments". Choose, run and report checks by `AGENTS.md`, "Tests and validation", and the files it names.

## PR stack

Each PR updates its specs in the same change, with the texts in `## Spec compliance`, `### Must change`, and removes the
queue files it closes together with their lines in `review_feedback_queue/INDEX.md`. New tests go into the `enforced_by`
of the rules they pin, and a renamed test is renamed there too.

**Changelog fragments.** Some of this plan amends work that had not been released at planning. Per `AGENTS.md`,
"Changelog fragments", edit the earlier fragment when it is still in `releasing/changelog.d/` and its change is still
unreleased, and add a new one for the rest. The PRs below name the fragments that planning found to become untrue. Check
again when you build.

**Comments** cite a rule instead of restating it: `R-SH24Q`, `R-4NRBB` and `R-NVVVC` in `downloads.rs` and `files.rs`,
and `R-632BV` and the new upload-refusal rule in `uploads.rs` and `transfers.rs`. The mapping from `Lost` to
`BodyCutShort` says why it is safe at that one place (`R-R73TB`). Each PR also corrects the existing comments it makes
false, as listed.

### PR 1: `01-mac-companion-downloads`

`fix(helm): save Mac downloads on drives with companion mark files` (`pf-080`)

- **Code:** `crates/farhelm-common/src/files.rs`, `crates/farhelm-helm/src/downloads.rs`.
- **Tests:**
  - the hard link is skipped when asked, and taken names and cleanup still work;
  - an I/O error on the companion check refuses the save;
  - a mark that is missing after the rename removes the file and refuses;
  - Quit during that check waits for the removal;
  - `a_mark_kept_apart_from_the_file_is_never_left_behind` is rewritten for the new route. If it is renamed, the
    `enforced_by` of `R-4NRBB` follows.
- **Comments made false:** the doc comment on `publish` in `downloads.rs`, which describes today's refusal; the module
  docs of `files.rs`, where a drive without hard links is the only case; and the docs of `publish_on_any_drive`.
- **Specs:** `R-4NRBB`, `R-M10FN`, `R-SH24Q`, `spec-lore/HISTORY.md`.
- **Fragment:** `fixed`. `mac-download-mark.md` says that saving to such a network drive is expected to fail, and
  `downloads-without-hard-links.md` names the drives that have the short empty-file window. State the caveats: that
  window now applies to these drives too, and the behavior on SMB and NFS is unverified on a real Mac.

### PR 2: `02-upload-refusals-and-cut-short-copy`

`fix: report why large uploads and file copies were cut short` (`pf-083`, `pf-068`)

- **Code:** `crates/farhelm-helm/src/uploads.rs`, `crates/farhelm-helm-client/src/transfers.rs`,
  `crates/gui/farhelm-gui/src/terminal/files/copy.rs`, and any other exhaustive match on `TransferError`.
- **Tests:**
  - large uploads refused before the first byte and partway, over real loopback and repeated, each give the exact reason
    and `NotPublished`;
  - the client stops well short of the file's end;
  - a client that goes quiet ends the drain;
  - a dropped upload still aborts on the host;
  - `an_early_refusal_of_a_large_upload_fails_truthfully_either_way` is tightened to accept only the refusal, and
    renamed. Its stub has to drain as the helm does;
  - a cut-short contents copy gives `BodyCutShort`, a connection lost before the answer gives `Lost`, and a cut-short
    export keeps `Lost`.
- **Comments made false:** the `transfers.rs` module docs on what `TransferError` keeps apart, the `NOTE` on
  `upload_outcome`, and the doc of `download_bytes` ("comes back as [`TransferError::Lost`]").
- **Specs:** `R-VBSZ0`; the new upload-refusal rule and the size allowance of the contract it goes in; the cut-short
  sentence of `R-NY7J3`; `R-632BV` (`enforced_by` only).
- **Fragment:** `fixed`. `attachment-upload-outcome.md` ends by saying that the app can still miss the answer when a
  large file fails partway.
- **Queue files removed:** `refused-large-upload-hides-reason.md`, `cut-short-copy-blames-helm.md`.

### PR 3: `03-neutral-banner-and-copy-notices`

`feat(gui): add a neutral download banner and report cut-off file copies` (`pf-081`, `pf-086`)

- **Code**, under `crates/gui/farhelm-gui/src/`: `components/banner.rs`, `theme.rs` (contrast tests), `notices.rs`,
  `main_view.rs`, `terminal/files.rs`, `terminal/files/copy.rs`, `terminal/files/download.rs`, `terminal/attached.rs`,
  `direct_agent/view.rs`, `session_pane.rs` (module docs only) and `goldens/foundations.rs`. Update and publish
  `crates/gui/farhelm-gui/tests/goldens.txt` with the golden scripts, after inspecting the changed scenes
  (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").
- **Tests:**
  - the tone for every way a download can end, and the contrast in both themes;
  - a copy notice on a session switch, a tab close, a session delete, a failure behind another tab, a failure in a
    dimmed terminal and a dimmed chat, and a failure in a kept chat;
  - a kept chat whose work settles while its copy still runs posts one cancellation notice;
  - leaving with the file display still open leaves the clipboard as it was and posts one notice;
  - a standing copy failure moves to a notice when the card goes up;
  - nothing is posted on a reset, a displacement or a replacement, or after a newer clipboard write;
  - the new notice is announced in its own words.
- **Comments made false:** `components/banner.rs` ("The red band"); the banner doc in `main_view.rs` that cites
  `R-M97AP`; `dimmed` in `terminal/files/download.rs` ("only downloads promise a notice"); the `terminal/files.rs`
  module docs on which endings use a notice; the docs of `FileLinks::on_screen`, `FileLinks::copying` and `copy`; and
  the `session_pane.rs` module docs ("a transfer started in it finishes rather than being cut off by the switch"), which
  should only cite `R-CZFGC`.
- **Specs:** `R-M97AP`, `R-V5WP6`, `R-53H0K`, `R-HNHN8`, `R-NY7J3`, `R-X7G70`, `R-CZFGC`, `R-6HJWY`, `R-1ZM6T`, and the
  manifest of `crates/gui/farhelm-gui/CONTRACT.md`.
- **Fragment:** `changed`.
- **Queue file removed:** `session-switch-drops-contents-copy-silently.md`.

### PR 4: `04-upload-strip-controls`

`feat(gui): add copy and dismiss to the upload strip` (`pf-084`, `pf-085`)

- **Code**, under `crates/gui/farhelm-gui/src/`: `terminal/attachments.rs`, `terminal/attached.rs`,
  `direct_agent/view.rs`, `components/button.rs` (docs only).
- **Tests:**
  - Copy puts the raw path on the clipboard and counts as a clipboard write;
  - a landed path survives later uploads, switches, a reset and the recovery card taking the main tab's place, until it
    is dismissed, and is announced when it appears;
  - Dismiss leaves `Attaching …` running, in terminals and chats, and focus goes home;
  - in a terminal, a click on a button moves no focus and starts no selection, while a drag from the strip's text still
    selects;
  - Tab reveals an off-screen Copy, and the page keys scroll from Dismiss;
  - an inert strip has no controls;
  - Dismiss's hover help differs from its label;
  - a folder dropped with a file uploads the file and mentions only the folder.
- **Comments made false:** the `terminal/attachments.rs` module docs on how long a line stays; the docs of the
  shown-path wording, `Strip` and `Carried`; and the list of buttons that may use `Button::keeps_focus_on_press`.
- **Specs:** `R-QGTVP`, `R-PQ114`, `R-6YTCT`, `R-7Q1B1`, `R-FSQB0`, `R-EDBS2`, `spec-lore/HISTORY.md`.
- **Fragment:** `added`.
- **Queue files removed:** `uploaded-path-cannot-be-copied.md`, `attachment-failure-line-cannot-be-dismissed.md`,
  `dropped-folder-says-nothing-uploaded.md`.
- **`TODO.md`:** this is the last code PR. Remove all seven entries quoted under "The TODO entries, verbatim". Nothing
  of them is retained.

If a PR ends up fixing only part of a queued item, narrow that item's file to what remains instead of removing it, and
say in the report what was left and why.

**Other plans.** `keep-typed-messages.md` and `recent-agent-views.md` also edit `R-CZFGC`, in other sentences. That
overlap doesn't hold this plan back. Whichever lands later keeps all the edits. Mention it in the report if either has
landed or has open PRs by then.

## Review gate

Before finishing any PR, have its changes reviewed by one fresh-context agent on **`opus` at `high` effort**. That is an
explicit demand for the model and the effort, not a unit to choose a model for. Launch it as a native sub-agent, or
through the `scode-harness-shellout` skill when your harness can't reach that model natively. It starts with none of
this session's conversation.

The prompt names the root of the executing checkout (filled in at run time), the commit range or bookmark to review, the
file the findings go to, this goal's acceptance criteria, requirement sources and `## Decisions` (if any), and the full
charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

When the PR changes tests or fixtures, also supply `.agents/test-authoring.md` verbatim, as `AGENTS.md`, "Tests and
validation", requires.

Address what the review finds before moving on. This gate comes before a PR's spec-compliance review, as
`plans/.agents/executing.md`, "Executing one plan", step 8, says.

## Decision logging

Log major design decisions in the working log as they happen, each with the label DECISION and the alternatives
considered, above all those that could reasonably have gone another way. The maintainer will ask for them later, and an
unlogged decision is a hidden one.

## Unattended fallback

Nobody watches this conversation. Never ask the maintainer anything in it: no direct question, no harness question tool,
no approval or plan-mode prompt that you choose to raise, no closing offer of more work, no menu of next steps, and no
turn that ends waiting for a confirmation. Every fork goes one of two ways.

- **You decide it.** Routine implementation forks within the agreed scope are yours. Take the option that best fits this
  plan, its `## Decisions` and the specs, log it as DECISION, and go on. Remove machinery the planner proposed when it
  turns out to be unnecessary and the requested behavior and the rules still hold.
- **It is a block.** A material expansion of scope, a weakened guarantee, an omitted required behavior, or a rule change
  that needs the maintainer and isn't covered under `## Spec compliance` is the maintainer's to decide. A review finding
  or a logged decision doesn't authorize it. Go on with independent authorized work first. When what is left waits on
  the decision, block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes: push what is
  consistent, write the question, have it cold-read, and run the queue script's `block`.

These fallbacks are already agreed:

- If the probe's result for `pf-083` doesn't hold in Farhelm's own code, adjust the drain and the client's stop within
  the same design. Switching HTTP versions or changing the loopback guard is a block.
- No real Mac and no SMB or NFS drive is expected to be available. Test the Mac steps through the injected functions,
  state plainly in the fragment and the report what was not seen on a Mac, and go on.

Things the maintainer should know and possible follow-ups go into the report as statements, never as questions. If a
`## Decisions` entry reduces the scope, rewrite the active obligations and remove the excluded code and checks.

## Done criterion

The goal is achieved when every PR in the stack exists and has passed its review gate, and the latest `## Decisions`
entry, if there is one, is satisfied. The PRs stay open drafts. Delivering the report is not part of the goal: it is
your closing step, with the reviews that come before it (`plans/.agents/executing.md`, "Executing one plan", steps 11
and 12).

## Spec compliance

The planning review covered this plan's draft, in shards, against the module spec tree. The lists below join every
shard's entries. The execution-time review is the one in `plans/.agents/executing.md`, "Executing one plan", steps 8
and 11. `.agents/spec-compliance-review.md`, "Repeating a review", alone decides whether a fix needs another pass.
Verified local corrections to text and specs don't restart ordinary code review, scope reassessment or unaffected
runtime checks.

The maintainer authorized the spec updates that follow from this plan, so every entry under `### Must change` is
covered. A rule change that isn't listed there and that needs the maintainer (`.agents/spec-compliance-review.md`,
"Rules that need the maintainer") is a block. An unlisted change that doesn't meet that bar is an ordinary co-change in
the PR that makes it necessary.

Each entry is marked:

- **Maintainer-confirmed**: the change widens an accepted gap or changes a security rule, and rests on the maintainer's
  authorization. The planning page said in plain words that on a drive that drops the mark, a saved file is there
  unmarked for a moment and a crash can leave it.
- **Routine**: the change follows directly from the TODO entries, the settled behavior or what the code already does.

### Must honor

- **`CONTRACT/security.md`**: `R-GTD84` (a cut-short export is never written), `R-G4T33`, `R-0RTR8`, `R-PDQWA` (the
  loopback guard and what it refuses, untouched), `R-07RYQ`, `R-2CQ24`.
- **`CONTRACT/file-links.md`**: `R-1JGRX` (a newer copy wins), `R-9XT34`, `R-EDXZZ`, `R-3RJ9Q`, `R-S05N7`, `R-6WGM2`,
  `R-45469`, `R-KBW56`, `R-XRKHP`, `R-4884P`.
- **`CONTRACT/attachments.md`**: `R-9A5T9`, `R-PGWZB`, `R-PRYFD`, `R-ZQQ17`, `R-49MEY`, `R-DYVZK`, `R-8QVF2`, `R-EH4TX`,
  `R-Z73JE`, `R-E2PP7`, `R-254X4`, `R-80P3Q`, `R-WP6AH`, `R-W5BYY`, `R-ZBSXP`.
- **`CONTRACT/helm-connection.md`**: `R-97RYH`, `R-2N7QS`, `R-EYM56` (a reset posts only its own notice), `R-RH35H`,
  `R-01SVB`, `R-HTCR3`, `R-PT9X1`, `R-SWM7Z`, `R-TQH4R`, `R-KD04V`, `R-D7EJM`, `R-G9KB0`, `R-E2H8W`, `R-E830M`,
  `R-J5DDH`, `R-NX2GG`.
- **`CONTRACT/keyboard-focus.md`**: `R-V4P1S`, `R-R6TZG`, `R-AMCX3` (announce the words, never the buttons), `R-1AA63`,
  `R-GF2M4`, `R-6V6DF`, `R-Y35VV`, `R-W4PPP`, `R-A06TZ`, `R-HHRNV`, `R-S0XCJ`, `R-QTNR6`.
- **`CONTRACT/desktop-chrome-and-ui.md`**: `R-4J7VJ` (hover help says more than the label), `R-RKT1Z`, `R-0TGP5`,
  `R-M5CSB`, `R-SWD0C`, `R-7WYCK`, `R-QTZK0`, `R-2PSBB`, `R-XJFST`.
- **Other product parts**: `CONTRACT/voice-dictation.md` `R-MC1DX`, `R-D30DP`, `R-27FD6`; `CONTRACT/direct-agents.md`
  `R-P2FZ3`, `R-Z6HX9`, `R-TVR0D`, `R-GB343`, `R-Q52B9` (strip controls keep the size of the app's controls);
  `CONTRACT/session-view.md` `R-WHJ9X`; `CONTRACT/terminal-core.md` `R-G77EW`, `R-E29QB`, `R-7BF1B`, `R-BGYHC`;
  `CONTRACT/notifications-notices.md` `R-FVDZW`, `R-7GGBZ`.
- **`CONTRACT/global.md`**: `R-0GZCQ`, `R-KJ5VF`, `R-BN9KY`, `R-DCCV6`, `R-039HR`, `R-7RVP9`, `R-X654M`, `R-9TEP1`,
  `R-X0VQ2`, `R-2N1JJ`, `R-CZJE4`, `R-765KA`.
- **`INTERNALS.md`**: `R-NVVVC` (cleanup on the Quit path), `R-7NVTN`, `R-CH45P`, `R-R73TB`, `R-YNDD0`, `R-AC1JV`,
  `R-F64VS`, `R-4DGJ9`, `R-SMCM7`, `R-STXSN`, `R-QDBET`, `R-5HAG9`, `R-WT484`, `R-8YPZK`, `R-973H7`, `R-Y8JWQ`,
  `R-S6GA7`, `R-CWTPV`. Also `R-HECB1`, `R-JS9B1`, `R-5V0X2` in `CONTRACT/durability-and-upgrades.md`.
- **`crates/farhelm-helm/CONTRACT.md`**: `R-A4NRA`, `R-FV91W` (both untouched), `R-YFS7C`, `R-T9M0P`, `R-B9YV9`,
  `R-D7KA1`, `R-EF11J`, `R-97TAW`, `R-TPNGF`, `R-EZEH0`, `R-KSKBX`. Its `INTERNALS.md`: `R-448M9`, `R-PPPBX`, `R-CMWST`,
  `R-89PE4`.
- **`crates/farhelm-helm/src/sessions/`**: `R-ESSR9`, `R-KE4A4`, `R-4AXJE`, `R-2G1PC`, `R-PAHYP`, `R-5ZBG8`, `R-6D2GZ`,
  `R-B22TF`, `R-20RCH`, `R-WS0GA`, `R-NQW57`, `R-JVN9Q`, `R-31V1J`, `R-93WEZ`, `R-BC6W2`.
- **Other helm modules and the supervisor**: `R-4EN7D` (`environment`; discarding a body must not keep an idle host
  awake); `R-JZJ55` (`ui_channel`); `R-5NSZ7`, `R-99B7G`, `R-M53EJ`, `R-7K7FY`, `R-PRFPG`, `R-MCZDY` (`client`);
  `R-AR0S4`, `R-61HN9` (no upload size cap), `R-69QAJ`, `R-YWXPG`, `R-FVFVW`, `R-VRBXS`, `R-TN67E`, `R-BRQB7`
  (supervisor `service`).
- **`crates/farhelm-helm-client/CONTRACT.md`**: `R-EKDXV`, `R-APDH7`, `R-VJ8GN`, `R-NBRS5`, `R-BX66A`, `R-5SWCC` (no
  per-request deadline in the GUI), `R-GTBE3`.
- **Shared crates**: `R-MVW53`, `R-27A42` (`farhelm-common`); `R-399SH` (`farhelm-proto`); `R-X1SRH` (`farhelm-proto`
  `gui_api`); `R-07KG1`, `R-M19G2`, `R-PYF94`, `R-WKWRY` (`crates/INTERNALS.md`); `R-4K6V3`, `R-8MRC4`, `R-S6WTM`,
  `R-MMSW3`, `R-G645K` (`crates/gui/INTERNALS.md`); `R-SAMRN` (`farhelm-gui` `INTERNALS.md`).
- **`components/CONTRACT.md`**: `R-7KPFS` (host text is `HostText` from decoding on), `R-3K9DF`, `R-BHA03`, `R-N9C6S`,
  `R-95RYK`, `R-V21EK`, `R-NJES0`, `R-XWXS5`, `R-KNSJK`, `R-2ZY9Q`, `R-N004A`, `R-4QMTF`, `R-8AQQD`, `R-ZXHK1`,
  `R-CEG08`, `R-KB6F9`.
- **`focus/CONTRACT.md`**: `R-4XB1H` (Tab reveals off-screen controls), `R-J71VR`, `R-GTEKC`, `R-C6Q1P`, `R-8GH0R`,
  `R-QA2VK`, `R-R3P45`.
- **`layers/CONTRACT.md`**: `R-48FS7`, `R-PNXHJ`, `R-PKRA3`, `R-2B4KQ`, `R-F4JWS`, `R-AXZPT`, `R-GXHZE`.
- **`store/CONTRACT.md`**: `R-PFA82`, `R-XC6EG`, `R-J76YW`, `R-B403W`, `R-30C28`, `R-XBJDM`, `R-1ASHS`, `R-TS3PM`,
  `R-RY5HT`, `R-V608W`, `R-XTSRJ`, `R-JT80P`. No operation kind is added, so all stay true as written.
- **`terminal/`**: `R-WZMRH`, `R-FS5ZT`, `R-9JKZT`, `R-5Q508`, `R-GJ3JZ` (status-line precedence), `R-2K6VH`, `R-8D3PZ`,
  `R-P79B4`, `R-VM954`, `R-DVRZ1`.
- **`direct_agent/` and `voice/`**: `R-67S0N`, `R-F20D9`, `R-99F5K`, `R-40VYY`, `R-1S9PD`, `R-NFHM0`, `R-37E83`.

The `components`, `focus`, `layers`, `store`, `terminal`, `direct_agent` and `voice` modules are under
`crates/gui/farhelm-gui/src/`.

### Must change

Every edit is an explicit step of the PR it is listed under. Where only part of a rule is quoted, the rest of the rule
stays as it is.

#### PR 1

**`R-4NRBB`** (`CONTRACT/file-links.md`), summary and detail. **Maintainer-confirmed** (security rule).

- Current summary: "On a Mac, the desktop app sets the macOS quarantine flag on every file it saves, before the file's
  contents appear under its saved name; a save whose file can't be marked fails and says why."
- New summary: "On a Mac, the desktop app sets the macOS quarantine flag on every file it saves, before the file's
  contents appear under its saved name; a save whose file can't be marked, or loses the mark while it is put in place,
  fails and says why. Exception: a drive that drops the mark as the contents arrive shows them unmarked until Farhelm
  removes them, or for good after a crash or force-quit at that moment (detail)."
- Current detail: "A drive that has hard links but keeps the mark in a file beside the saved one counts as one that
  can't hold it, since a link leaves that file behind, so every save there fails."
- New detail: "A hard link leaves the mark behind on a drive that keeps it in a file beside the saved one, so a save
  there takes its name as on a drive without hard links (R-SH24Q). The empty file under that name is marked before the
  contents replace it, and the save then checks that the mark is still there. If it isn't, the saved file is removed and
  the save fails. A save also fails when Farhelm can't tell whether the drive keeps the mark apart. Exception: if such a
  drive drops the mark as the contents arrive, they are there unmarked until they are removed, and a crash or force-quit
  in that moment can leave them. Whether SMB and NFS drives keep the mark through this has not been checked on a real
  Mac."

**`R-M10FN`** (`CONTRACT/file-links.md`), detail. **Maintainer-confirmed** (widened accepted gap). The summary stays
true.

- Current: "Where the Downloads drive has no hard links, a crash or force-quit while the finished file is put in place
  can leave an empty file under the saved name."
- New: "Where the Downloads drive has no hard links, or on a Mac keeps the download mark in a separate file (R-4NRBB), a
  crash or force-quit while the finished file is put in place can leave an empty file under the saved name."

**`R-SH24Q`** (`crates/farhelm-helm/src/sessions/CONTRACT.md`), summary and detail together. **Maintainer-confirmed**
(widened accepted gap).

- Current end of the summary: "Without hard links, the name first appears as an empty file (detail, with one accepted
  gap)."
- New end: "Without hard links, or on a Mac drive that keeps the download mark in a separate file, the name first
  appears as an empty file (detail, with one accepted gap)."
- Current detail: "Where the Downloads filesystem refuses hard links, the save creates the free name as an empty file,
  going on to the next name if it is taken, and renames the complete file over it. Quit never falls between the two
  steps. Accepted gap: a file that another program puts at that name between them is replaced, or removed if the rename
  or, on a Mac, marking the name as downloaded (R-4NRBB) fails."
- New detail: "Where the Downloads filesystem refuses hard links, or on a Mac keeps the download mark in a separate file
  (R-4NRBB), the save creates the free name as an empty file, going on to the next name if it is taken, and renames the
  complete file over it. Quit never falls between those steps, nor before the check of the mark that follows on such a
  Mac drive and the removal if it fails. Accepted gap: a file that another program puts at that name meanwhile is
  replaced, or removed if the rename, marking the name as downloaded or that check fails."

**`spec-lore/HISTORY.md`**. Record the maintainer's confirmation of the three edits above, with this plan as its source.
It supersedes the 2026-12-25 entry on `R-4NRBB`, which was an executor's reading, and extends the two 2026-12-24
confirmations on `R-4NRBB` and on `R-M10FN` with `R-SH24Q`.

#### PR 2

**`R-VBSZ0`** (`crates/farhelm-helm-client/CONTRACT.md`), summary and detail. **Routine.**

- Current end of the summary: "a body that ends early is a lost connection, never a short file."
- New end: "a body that ends early after a success status is reported as cut short, never as a short file."
- Current end of the detail: "A file over the cap is `TransferError::TooLarge`, and a body that ends early is a lost
  connection, never a short file."
- New end: "A file over the cap is `TransferError::TooLarge`. A body that ends early after a success status is
  `TransferError::BodyCutShort`, never a short file, and a connection lost before the answer stays
  `TransferError::Lost`."

**New rule** (`crates/farhelm-helm/src/sessions/CONTRACT.md`, beside `R-5ZBG8`). **Routine.** No current rule. Mint its
ID when you build the PR. That module owns `uploads.rs`, and the helm client reaches it through its wire dependency, so
a change to either half is shown the rule.

- Heading: "Refused uploads still deliver their reason"
- Summary: "An upload refused by the helm's upload route before its whole body has arrived still delivers the refusal,
  with its status, words and not-published mark, whatever the upload's size. While the helm discards the rest, it keeps
  neither the host's upload open nor the host awake."
- Detail: "Closing a connection that still has unread bytes can cost the client the answer. So the helm answers at once
  and goes on discarding the body until the client ends it or sends nothing for a minute, and the client stops sending
  once it has the answer, so a large file isn't read to its end. The client's half is in
  `crates/farhelm-helm-client/src/transfers.rs`. A refusal from a layer in front of the route (the credential check, the
  loopback guard) is not covered and can still read as a lost connection."
- `enforced_by`: PR 2's helm test that a client that goes quiet ends the drain, its repeated early and partway refusal
  tests, and `review`.
- The size allowance in that file's front matter says "54 rule summaries come to 8.2 KB". Change it to the count with
  the new rule (55 at planning) and the size `scripts/spec-for check` reports.

**`R-NY7J3`** (`CONTRACT/file-links.md`), detail. **Routine.**

- Current: no text on a cut-short read.
- Add: "A copy whose file stops arriving partway says that the file could not be read to the end and that the host may
  have disconnected, never that the connection to the helm was lost."

**`R-632BV`** (`CONTRACT/attachments.md`), `enforced_by` only. **Routine.**

- Current: names `an_early_refusal_of_a_large_upload_fails_truthfully_either_way`.
- New: names the test under its new name. The rule's text is unchanged.

#### PR 3

**`R-M97AP`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), summary and detail. **Routine.**

- Current summary: "Notice surfaces keep today's look; a new notice is added only where the product requires one."
- New summary: "Notice surfaces keep their existing looks: a top banner is the red alert, except that a background
  download that was saved, and opened if that was asked for, uses the neutral style. A new notice is added only where
  the product requires one."
- Current detail: "The notice surfaces look as they do today. A new notice is added only where the product requires one,
  and each is drawn in an existing style."
- New detail: "A background download that was saved, and opened if that was asked for, uses the neutral top-banner
  style. Failures, refusals, downloads that were saved but not opened although that was asked for, and every other top
  banner use the red alert style. A new notice is added only where the product requires one, and each is drawn in one of
  the existing styles."

**`R-V5WP6`** (same file), summary and detail. **Routine.**

- Current summary: "The banners for an interrupted upload, for a download that reports in a notice (R-9XT34), for a
  refused tab close and for a host command (R-1AZV3) carry host text as `HostText`, or as a `HostSentence` already built
  from it, and draw it in a `HostSentence`."
- New summary: "The banners for an interrupted upload, for a download that reports in a notice (R-9XT34), for a
  file-contents copy that reports in a notice (R-NY7J3), for a refused tab close and for a host command (R-1AZV3) carry
  host text as `HostText`, or as a `HostSentence` already built from it, and draw it in a `HostSentence`."
- Current detail on downloads: "A download's banner carries the file name, the session title captured at the click, and
  the saved path or the failure's reason the same way."
- New detail: keep that sentence and add after it: "A file-contents copy's banner carries the file name, the session
  title captured at the click, and any failure reason the same way."

**`R-53H0K`** (same file), summary. **Routine.**

- Current: "The banners for an interrupted upload, for a download that reports in a notice (R-9XT34) and for a refused
  tab close stay posted across resets until dismissed."
- New: "The banners for an interrupted upload, for a download (R-9XT34) or file-contents copy (R-NY7J3) that reports in
  a notice, and for a refused tab close stay posted across resets until dismissed."

**`R-HNHN8`** (same file), summary and detail. **Routine.**

- Current summary: "Each upload interruption, each download that reports in a notice (R-9XT34) and each refused tab
  close has its own banner identity."
- New summary: "Each upload interruption, each download (R-9XT34) or file-contents copy (R-NY7J3) that reports in a
  notice, and each refused tab close has its own banner identity."
- Current detail: "Each upload interruption, each download that reports in a notice, and each refused tab close has its
  own banner identity, so identical wording neither hides a new one nor lets one Dismiss withdraw both."
- New detail: "Each upload interruption, each download or file-contents copy that reports in a notice, and each refused
  tab close has its own banner identity, so identical wording neither hides a new one nor lets one Dismiss withdraw
  both."

**`R-NY7J3`** (`CONTRACT/file-links.md`), summary and detail. **Routine.**

- Current summary: "Copy status reads "Copying…", then "Copied to clipboard" (fades) or "Copy failed:" with a reason
  (stays until next click); a copy refused for a clipped or covered disclosure says it cannot copy, and a cancelled one
  says it was skipped without falsely claiming a newer copy succeeded (R-1JGRX)." It and its detail describe only the
  status line.
- The summary adds: "A copy cut off because its terminal or chat went away, or failing where its status isn't in view,
  reports in a notice (detail)."
- The detail adds: "A copy ends with its terminal or chat. Whatever takes that away while the window stays connected,
  such as opening another session, closing the tab or deleting the session, cancels the copy, and a notice that stays
  until dismissed names the file and, when it has a nonempty title, the session, and says that nothing was copied. A
  chat kept running out of view goes on with its copy, and so do its shell tabs, but only for as long as it is kept
  (R-CZFGC). Letting it go cancels the copy with the same notice. A copy that fails while its terminal or chat isn't the
  one shown, or is dimmed under the unreachable-host card (R-WHJ9X), gives the reason in such a notice, and a copy's
  failure that is on the line when that card goes up moves to one, as a download's does (R-9XT34). No notice follows a
  copy that succeeds out of view, one that a newer clipboard write or copy had already cancelled (R-1JGRX), or one that
  a window reset or Quit ends."

**`R-X7G70`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), heading, summary and detail. **Routine.**

- Current heading: "File checks end with their terminal, saves don't"
- New heading: "File checks and contents copies end with their terminal, saves don't"
- Current summary: "Closing a terminal abandons its file check; an unfinished save goes on and reports in a notice
  (R-9XT34)."
- New summary: "Closing a terminal abandons its file check and cancels its contents copy, which a notice reports
  (R-NY7J3); an unfinished save goes on and reports in a notice (R-9XT34)."
- Current detail: "The operation store holds running saves, so a save outlives its terminal but not a reset or Quit,
  after which the helm removes what it staged."
- New detail: keep that sentence and add: "The file links hold a contents copy's read, and their terminal or chat
  cancels it when it goes, since an open file display can keep the links alive a little longer. A reset retires them
  first, so that a copy it ends posts no notice of its own (R-EYM56)."

**`R-CZFGC`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), detail. **Routine.**

- Current: "The pane holds the whole set, so whatever else the user started in it carries on out of view as it would on
  screen: its shell tabs stay attached, and a download, a Cmd-click save that then opens the file, or a contents copy
  that then writes the clipboard finishes rather than being cut off by the switch. A download that ends while the chat
  isn't shown reports in a notice (R-9XT34)."
- New: "The pane holds the whole set, so whatever else the user started in it carries on out of view as it would on
  screen: its shell tabs stay attached, and a contents copy goes on, and then writes the clipboard, for as long as the
  set is kept. A copy still reading when the set is dropped is cancelled. A download or a Cmd-click save goes on whether
  or not the set is parked. A download that ends while the chat isn't shown, or a contents copy that fails or is
  cancelled then, reports in a notice (R-9XT34, R-NY7J3)."

**`R-6HJWY`** (`crates/gui/farhelm-gui/src/store/CONTRACT.md`), summary and detail. **Routine**: the code already works
this way, and without the edit the new `R-X7G70` text would contradict this rule.

- Current summary: "Task handles are stored under the operation that owns them, not held by views or detached, except
  that an app-wide owner holds the wait for Settings → Export & import's Save or Open panel (R-YBFYG)."
- New summary: "Task handles are stored under the operation that owns them, not held by views or detached, except that
  an app-wide owner holds the wait for Settings → Export & import's Save or Open panel (R-YBFYG), and that a terminal's
  or chat's file links hold the read of their contents copy, which ends with that terminal or chat (R-X7G70)."
- Current detail: "The handle sits in the operation store, under the key of what the work acts on. The wait for the Save
  or Open panel of Settings → Export & import sits with an app-wide owner instead (R-YBFYG)."
- New detail: keep both sentences and add: "A terminal's or chat's file links hold the read of their contents copy,
  which ends with that terminal or chat (R-X7G70)."

**`R-1ZM6T`** (`crates/gui/farhelm-gui/src/store/CONTRACT.md`), heading, summary and detail. **Routine.**

- Current heading: "Dropping a waiter cancels nothing but a save"
- New heading: "Dropping a waiter cancels nothing but a save or a contents copy"
- Current summary: "Dropping a waiter never cancels work the helm accepted, except a save into Downloads, which ends
  with a reset (detail)."
- New summary: "Dropping a waiter never cancels work the helm accepted, except a save into Downloads, which ends with a
  reset, and a file-contents copy, whose read ends with its terminal or chat (detail)."
- Current detail: ends with the sentence on a save into Downloads, whose waiting task owns the HTTP transfer.
- New detail: keep it and add: "A file-contents copy's task owns its transfer the same way, but the terminal or chat
  holds it through its file links (R-6HJWY) and cancels the read when it goes (R-NY7J3)."

**Manifest of `crates/gui/farhelm-gui/CONTRACT.md`**. **Routine.**

- Current: `implements_rules` doesn't name `R-NY7J3`.
- New: add `"R-NY7J3"` after `"R-9XT34"`, because `main_view.rs` draws the copy notice.

#### PR 4

**`R-QGTVP`** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), summary and detail together. **Routine.**

- Current summary: "A terminal's attachment messages cover a bounded part of it and scroll past that, with every line
  reachable by pointer and by keyboard unless the terminal is inert (R-W4PPP). A click on them opens no link, selects no
  text under them and is not passed to the program; a drag that starts or ends there is the terminal's."
- New summary: "A terminal's attachment messages cover a bounded part of it and scroll past that, with every line and
  control reachable by pointer and by keyboard unless the terminal is inert (R-W4PPP). Copy and Dismiss act on a click.
  A click elsewhere on the messages opens no link, selects no text under them and is not passed to the program, and a
  drag that starts outside those buttons or ends on the messages is the terminal's."
- Current detail: "So it scrolls, and has neither a count nor a dismiss button."
- New detail: "So it scrolls and has no count, and a line goes only when it no longer applies or the user dismisses it.
  An uploaded path that was shown rather than typed has a Copy button and stays until dismissed. One Dismiss clears
  every message and leaves an `Attaching …` line alone. An inert terminal draws neither button."
- In the detail's third paragraph, "A click there is on a message" becomes "A click outside the buttons is on a
  message".

**`R-PQ114`** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), detail. **Routine.** The summary stays true.

- Current: "A press on a terminal's upload strip doesn't take focus either, so a click or a selection drag that starts
  there leaves the terminal focused."
- New: "A press on a terminal's upload strip doesn't take focus either, on its text or on its Copy and Dismiss buttons,
  which Tab still reaches, so a click or a selection drag that starts there leaves the terminal focused."

**`R-6YTCT`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), heading, summary and detail. **Routine.**

- Current heading: "Carried attachment failures and upload interruptions"
- New heading: "Carried attachment messages and upload interruptions"
- Current summary sentence: "Shown attachment failures and pending upload interruptions survive the reset and go to the
  restored terminal; interruptions with no terminal to take them become window notices, so the user sees each once
  (conditions in detail)."
- New summary sentence: "Shown attachment failures, uploaded paths that were shown rather than typed, and pending upload
  interruptions survive the reset and go to the restored terminal; interruptions with no terminal to take them become
  window notices, so the user sees each once (conditions in detail)."
- Current detail, first paragraph: "The terminal's shown attachment failures and pending upload interruptions survive a
  reset in `Carried` (`attachments.rs`)."
- New: "The terminal's shown attachment failures, uploaded paths that were shown rather than typed (with what their Copy
  buttons need), and pending upload interruptions survive a reset in `Carried` (`attachments.rs`)."
- Current detail on pruning: "A complete listing that proves the session gone still prunes its already-shown failures
  when a terminal's attachments check the store."
- New: "A complete listing that proves the session gone still prunes its already-shown failures and paths when a
  terminal's attachments check the store."
- Current last sentence of the detail: "While the recovery card is shown in the main tab's place (R-S4T8H), of either
  kind of agent, interruptions become window notices and shown failures wait for the next surface."
- New: "While the recovery card is shown in the main tab's place (R-S4T8H), of either kind of agent, interruptions
  become window notices, and shown failures and paths wait for the next surface."

**`R-7Q1B1`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), detail. **Routine.** "Omit these stops and
controls while inert" already covers the inert surface.

- Current: "Permission details and the upload strip have no focusable content."
- New: "Permission details have no focusable content. The upload strip keeps its named stop beside its Dismiss button
  and the Copy button of an uploaded path, and Page Up, Page Down, Home and End scroll it from those (R-4QMTF)."
- Current: "the voice indicator's controls while it shows, and the upload strip's stop while it shows, before reaching
  "Transcript"."
- New: "the voice indicator's controls while it shows, and the upload strip's buttons and stop while they show, before
  reaching "Transcript"."

**`R-FSQB0`** (`CONTRACT/attachments.md`), summary and detail. **Routine.**

- Current end of the summary: "If the terminal can't take it then (its agent reads waiting, its program has ended, or it
  is unavailable or not connected), the path is shown and not typed."
- New end: "If the terminal can't take it then (its agent reads waiting, its program has ended, or it is unavailable or
  not connected), the path is shown instead of typed and stays until dismissed, with a Copy button except while the
  terminal is dimmed as unavailable."
- Current detail: "A path that was shown is not typed later."
- New detail: "A path that was shown is not typed later. It stays through later uploads and session switches until the
  user dismisses it or its session is gone (R-6YTCT)."

**`R-EDBS2`** (`CONTRACT/attachments.md`), summary and detail. **Routine.**

- Current summary: "Upload failures must be visible, and those shown in an upload strip are announced to assistive
  technology; an attachment must never disappear silently." It says nothing on dismissing.
- The summary adds: "The user can dismiss the messages in an upload strip."
- Current first sentence of the detail: "Each failure or refusal line in a terminal's or a directly integrated agent's
  upload strip is announced politely when it appears."
- New: "Each failure, refusal or shown path in a terminal's or a directly integrated agent's upload strip is announced
  politely when it appears." Shown paths are announced today, and this keeps that true once they are a kind of their
  own.
- The detail adds: "Dismissing them doesn't cancel or hide an upload in progress."

**`spec-lore/HISTORY.md`**. **Routine.** Record that the shown path of `R-FSQB0` now has a Copy button and stays until
dismissed, which extends the maintainer's decisions of 2026-12-24 that such a path is shown.

### Concern answers

- **Root triggers** `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: **no** to all. There is no change
  to the supervisor or agent-host wire, the release site, stored state, running sessions or the installer.
- **What an older or newer component sees**: **no**. Requests and answers keep today's form, and both ends ship in one
  app (`R-01SVB`).
- **What survives a restart**: **no**. The carried strip lines and the notices live in the running app only.
- **Installer, updater, Mac bundle, release site**: **no**.
- **CLI surface, or what an agent sees in its terminal**: **no**.
- **Outbound connection, credential flow, trust decision or destructive action**: **yes**, for `pf-080`: the Mac
  download mark and the overwrite window. Contracts opened: `CONTRACT/file-links.md`,
  `crates/farhelm-helm/src/sessions/CONTRACT.md`, `CONTRACT/global.md`. `pf-084` writes a host's path to the clipboard
  only on a click (`R-KB6F9`, `R-BN9KY`).
- **Per-harness or per-provider branch**: **no**.

Reassess each answer against the actual diff, and look into every new "yes".

## Release note

No release note needed.

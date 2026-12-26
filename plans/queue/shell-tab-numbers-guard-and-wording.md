# Stable shell tab numbers, a question after a shell exits, and clearer tab-close wording

This file is the goal for one unattended run. You, the executing agent, build it as a linear stack of three draft PRs.
It is self-contained: you have none of the planning conversation. It is also resumable: the same instructions start the
work or pick it up again, depending on what the working log and GitHub show.

- Slug: `shell-tab-numbers-guard-and-wording`
- Runs after: nothing. This plan depends on no other plan.
- Planned against `main` at `b24bb245b`. Line numbers here are from that commit and only help you find the code.

## Goal

1. **A shell tab keeps its number for life.** Closing Terminal 1 no longer turns Terminal 2 into Terminal 1, and a
   supervisor restart does not renumber tabs. If a tab's shown name changes anyway while its close question is open, the
   question goes away unanswered.
2. **A failed close says which tab, what went wrong and what to do.** The message names the tab as the user sees it, in
   plain words. Where Farhelm knows, it also says whether it keeps trying, the user has to close the tab again, or
   something else is needed. Advice to delete or restart the session appears only where that would work. Tooltips beside
   the recovery card describe what is really there.
3. **The close-tab shortcut asks once after a shell exits by itself.** When another shell tab takes the place of one
   that went on its own and the shortcut is the very next input, Farhelm asks once, even with Skip session confirmations
   on. Closing several tabs in a row through Farhelm stays fast.

### Acceptance criteria

- With Terminal 1, 2 and 3 open, closing Terminal 1 leaves Terminal 2 and Terminal 3 with their names, and the next new
  tab is Terminal 4. The numbers survive a supervisor restart. With no tabs left, the next one is Terminal 1.
- Two listed tabs never show the same name, and none is ever "Terminal 0".
- Answering "Close Terminal 2?" can never end a shell now labelled otherwise. The question stays open when only its
  place in the strip changes.
- Tabs, cached rows and hosts from older Farhelm versions keep working, with no protocol bump and no database schema
  change.
- No failed close, Stop summary or window notice written by this build shows an internal tab ID, "reaped" or "terminal
  host". Each names the tab, and none promises an automatic retry that will not happen.
- An unreadable tab's refusal advises waiting when contact may return, a newer Farhelm when a newer version started the
  tab, and Delete or Restart only where the session offers it and it would work.
- Beside the recovery card, the main tab's help describes the recovery view for all three session types without
  promising Restart, and disabled **New terminal** says truthfully whether the session can run again.
- After a shown shell tab goes on its own and reveals another, the close-tab shortcut pressed next asks once on macOS
  and Linux with confirmations skipped. It does not ask after a close made through Farhelm, and × buttons never do
  because of this guard. Settings help says so.
- Every rule edit under "Must change" is made in the PR that makes the old text false.

## Requirement sources

Keep these four sources apart. A reviewer may challenge the planner's choices; the first three bind.

### 1. The request: covered `TODO.md` entries, verbatim

All three are under `## Plan follow-ups`.

**Entry A (the question after a shell exits, PR 3)**

> - **Ask before closing a newly shown shell tab right after the previous shell tab exited on its own.** On both Mac and
>   Linux, even when Skip session confirmations is turned on, ask once before closing the newly revealed shell tab when
>   the previous shell tab disappeared on its own (for example after typing `exit`) and the close-tab shortcut is the
>   very next input, while keeping consecutive closes fast when you closed the previous tab through Farhelm's own close
>   shortcut or close button. Update Settings help to describe that distinction, and coordinate with
>   `review_feedback_queue/key-after-shell-exit-hits-next-terminal.md`. From plan `always-ask-before-hidden-loss`.

**Entry B (wording, PR 2)**

> - **Fix unreachable-tab, recovery-card, and failed-close wording across Close, Stop, and tab tooltips.** Combine the
>   tab-close wording cleanups into one pass (which can land without waiting for Close's behavioral change):
>   - For unreachable tabs where Farhelm cannot verify the terminal, advise waiting a moment and trying again when loss
>     of contact may pass (`Unavailability::may_pass`, noting Farhelm keeps trying to reconnect), reserving
>     session-delete advice for lasting failures while warning that deleting the session ends the agent too
>     (`review_feedback_queue/unreadable-tab-close-advises-session-delete.md`).
>   - Check whether the session actually offers **Restart** (covering plain shells, custom commands, and non-resumable
>     agents) before advising Restart, never advise deleting an ended non-restartable session "while it's running",
>     apply the same corrected advice to Stop's failed tab-close summary, and advise using a newer version of Farhelm
>     when the tab was started by a newer version.
>   - Update the main-tab hover tooltip in both the tab strip and all-tabs menu across all three session types (regular
>     agent, experimental agent, plain shell) so whenever the recovery card stands in its place, hovering describes the
>     recovery view rather than a missing terminal without promising Restart (and check the disabled **New terminal**
>     tooltip beside a non-restartable session's recovery card).
>   - Replace raw 36-character internal tab IDs and "reaped" jargon in failed-close messages, Stop failure summaries,
>     and sticky window notices with the tab's familiar name, plain language, and a clear statement of whether Farhelm
>     keeps retrying cleanup automatically or whether you need to close the tab again
>     (`review_feedback_queue/failed-tab-close-names-internal-id.md`). From plan `tab-closes-ask-and-report`.

**Entry C (stable numbers, PR 1)**

> - **Give shell tabs stable lifetime numbers and guard open close questions against renumbering.** Assign each shell
>   tab a stable number for its lifetime (surviving restarts) so closing an earlier tab never shifts later tabs' numbers
>   and human tab names in sticky notices stay unambiguous
>   (`review_feedback_queue/shell-tabs-renumber-when-one-closes.md`). If stable numbering lands separately, immediately
>   withdraw any open close question whose tab's displayed number changes in the interim so confirming "Close Terminal
>   2?" can never end the shell now labeled Terminal 1 (`review_feedback_queue/close-question-names-renumbered-tab.md`).
>   From plan `tab-closes-ask-and-report`.

### 2. Maintainer decisions

The maintainer accepted every default below as proposed and authorized the spec updates that follow from this plan. Do
not silently reverse any of them.

1. **A new tab takes the number after the highest one in use, and numbering starts again at 1 once the session has no
   tabs.** The strip then reads in ascending order and no database change is needed. If the highest-numbered tab closes,
   the next new tab reuses its number, even if an old notice still names it. Rejected: the lowest unused number (it puts
   Terminal 1 to the right of Terminal 3) and a counter in the supervisor's database (a one-way schema change beyond the
   request).
2. **No Dismiss button for the red line under the tabs in this plan.** Entry B does not ask for one, and sessions' red
   error lines need the same control. Designing both together avoids a one-off.
3. **The Skip session confirmations exception is approved.** Entry A asks for this exact behavior, and it adds a
   question rather than removing one.
4. **Clicking a tab's × still follows the switch**, also right after a shell exits. The user aimed at that tab.
5. **Going back to an older Farhelm:** tabs opened by the new build show as unavailable in an older supervisor, which
   can't read the new tag. Their shells keep running (`R-NFG8B`), and the tabs return once the newer build runs again.
   Agents are unaffected.
6. **Shell tabs already open at the update have no stored number**, so their names can still shift until they close.
7. **The lead-in is "Problem closing Terminal 2" in both places a failed close shows.** "Couldn't close" would be untrue
   when the host merely timed out and the close may still go through.
8. **A rare duplicate number is accepted.** If a tab can't be read after a supervisor restart and another is opened
   meanwhile, both can hold the same number. The older tab keeps it, and the newer one shows another until the older one
   closes.
9. **A tab closed through Farhelm does not cause the post-exit question, even when that close was refused just before
   the tab went.** If the tab goes more than a few seconds after the refusal, Farhelm asks once.
10. **Mixed versions can disagree about a tab's number.** An older app numbers tabs by position, so a Stop notice from a
    newer supervisor can name a number that app does not show, and an older supervisor can still put its internal ID in
    a reason. Updating both ends this, and no action depends on the number.

Process decisions: no-workhorse mode, the Opus high review gate, and no GUI mockup (there is no new layout or
component).

### 3. Binding repository constraints

- The module spec tree. The rules this work must keep or change are listed under `## Spec compliance`.
- `AGENTS.md`, for conventional commits, changelog fragments, validation, scratch space, shared machines, the live
  install and code rules. Follow it as it stands when you run.
- `crates/terminal-host/SPEC.md`, "Change policy": running hosts outlive every release.
- `plans/AGENTS.md` and `plans/.agents/executing.md`, for how the run is claimed, reviewed, blocked and delivered.

### 4. Planner-proposed implementation choices

The numbering function shared by the supervisor and the app, tag version 2 for numbered tabs only, typed detection of a
newer version, who adds the tab's name to a message, the single takeover slot, and the PR split. Each has its reason
under `## Implementation outline`. You may replace one with something simpler that still meets sources 1 to 3; log it as
a DECISION, and use the scope reassessment below when it is a substantial departure.

## Starting and resuming

### The checkout

The goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory; a `.git` file counts as well as a `.git` directory. Your first
action is to confirm that one of that checkout's remotes points at `scode/farhelm`, over SSH or HTTPS. Never try an
enclosing checkout after the nearest one fails. If it is not the project, stop before the resume protocol, write nothing
(the log included), and report that the goal has to be started from a checkout of `scode/farhelm`. Every project path in
this file is relative to the root of the checkout the executing session runs in.

### Resume protocol

The working log is the `plan/shell-tab-numbers-guard-and-wording` record's `log.md`. After the claim, find its directory
with `cargo xtask records path plan/shell-tab-numbers-guard-and-wording`, run from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"). Never create a log beside the checkout.

Right after the checkout check, invoke the `agent-resumeable` skill with that `log.md`'s absolute path. If the log
exists, read it and resume where the previous session left off, checking it against reality (version-control state, open
`plan/shell-tab-numbers-guard-and-wording/*` PRs, the plan's `## Decisions`) instead of starting over. If it does not
exist, this is a fresh start. Keep the log for the whole run. Push the record when `plans/.agents/outside-files.md`,
"When records are pushed", says to.

## Execution mode: no-workhorse

The maintainer chose no-workhorse mode. No unit of your own work goes to a weaker model or a lower effort than your own.
Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this is
the maintainer's express instruction to stop it.

Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner without
costing quality. That is your call. Concurrent agents that might conflict can work in separate worktrees or jj
workspaces whose results you merge back. You own the stack and every PR. Give each delegate a bounded unit within the
outline; unapproved new mechanisms are outside its task. If one turns out to be needed mid-unit, the delegate leaves
that part unimplemented and reports it, with checks and incomplete work stated honestly.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the rule above.
They run as that section says and are never routed through galaxy-brain:

- the resume check;
- the cold read of a Blocked question, and the cold read of the report;
- the spec-compliance review, one reviewer per shard, on your own model;
- the final user-facing text review, whose model and effort `.agents/user-facing-text-review.md` fixes. This plan
  changes in-app wording, so that review runs, once, at the end of the plan.

The review gate keeps the model and effort demanded below. The scope reassessment runs at your own model and effort.
When a model is not available as a native sub-agent, launch it through `scode-harness-shellout`.

## Resource watchdog

This is mandatory. Right after the resume protocol, and before the first delegation, start the watchdog that ships with
the `scode-build-goal` skill, and keep it running for the whole run. A full disk or an out-of-memory kill would
otherwise end the run with no signal. Do not write a watchdog of your own.

- **Script and status file.** The script is `scripts/watchdog` in the `scode-build-goal` skill's own directory. Find
  that directory at run time and resolve symlinks, so the path is the same whichever harness runs the goal. It needs
  `deno`. The status file is `farhelm-plan-shell-tab-numbers-guard-and-wording-watchdog.json` in the parent directory of
  the executing checkout, derived as `scode-build-goal`, "Placing the files", derives it. Never put it in the record's
  directory. Pass the script absolute paths.
- **What it watches.** Pass each of these to `sample` as `--path`: the root of the executing checkout, the home
  directory, the system temporary directory, the directory holding the status file, your scratch directory, and any
  worktree or build directory you later create on another filesystem (restart the sampler with it added). Sample every
  60 seconds, with the script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, for
  one smaller than 20 GiB), or under 10% free while also under 20 GiB; memory, including any cgroup limit, under 10%
  available while also under 4 GiB. It reports a shortage once, again each time another quarter is lost, and once on
  recovery.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old. Whenever either is re-armed or restarted, stop the other and arm both again,
  observer first, then run `check`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Through the `skillette-codex-wake-on-exit` mechanism (load `skillette` and follow that entry), arm
  `watchdog observe --status <file> --exit-on-event` first and then the sampler, as two separate runs; then run `check`
  and keep working. The sampler never exits on purpose, so its run wakes you only if it dies. The observer exits with
  status 10, printing the event, on the first event recorded after it started or on a heartbeat going stale. On that
  callback, acknowledge it and arm a fresh observer. After a `STALE`, also stop the hung sampler with
  `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new one. Then run `check` and act. Stop
  your own runs only through their handles. Only an interactive session with a connected client receives the wake-up; a
  `codex exec` session uses the fallback.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer or lengthen the interval. A process-exit notification does not deliver alerts from a sampler that is
  still running. Without `deno` there is no watchdog, which counts as a dead monitor: launches stay paused.
- **Verification.** In each session, before the real monitors, prove the mechanism on throwaway status files in your
  scratch directory, with `--interval 5` and run the same way as the real ones. A sampler run with `--synthetic-alert`
  delivers an `ALERT`. A sampler killed through the `pid` in its status file is reported as an exit. A sampler run with
  `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample intervals of the sample
  it missed. Stop the throwaway runs afterwards.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting one) is an instruction to act: stop
  launching delegates, remove finished worktrees and build caches the run owns, wait for or stop the delegate most
  likely responsible, and launch again only once `check` passes. A monitoring failure (`STALE`, `ERROR`, a monitor exit,
  or `check` failing on heartbeat age or an unreadable source) pauses launches until monitoring is restored and `check`
  passes. Stop a hung sampler before starting another, so two never write the same status file. A sampler that dies
  again before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not
  retried before the next natural boundary. `RECOVERED` and `FRESH` need only a `check`. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries (a delegate returning, a
  PR finished, a handoff). When nothing the run owns can clear a shortage, or the watchdog can't be restored, log it as
  a blocker and give the claim back as `plans/.agents/executing.md`, "Executing one plan", describes for an operational
  failure. Do not ask anyone.
- **Lifecycle.** Record the monitor handles, the status file, the watched paths and the delivery mechanism in the log,
  and carry the watchdog's state in every handoff note. If the heartbeat is still fresh when a session starts, an
  earlier session's monitors are still running: stop them through the logged handles, or else through the `pid` in the
  status file, before starting your own. Ignore callbacks from runs you did not arm. A resumed session runs `check`
  before its first launch, because an alert already delivered is not repeated. Stop the monitors when the plan closes.

## Implementation outline

The work extends what is there. No database schema change, no protocol bump, no new subsystem, no new timer.

| Need                                     | Existing mechanism to build on                                                                                |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| A number that survives restarts          | The client tag each terminal host keeps for life (`R-30NDZ`, `R-263MH`)                                       |
| The number in the app                    | `TabInfo` on the existing session list, decoded tolerantly (`R-GHG95`, `R-W8FW7`)                             |
| Withdrawing a question                   | The `Subject::when` closure in `ask_to_close`                                                                 |
| Newer-version detection                  | The typed `UnreadableTag`, now thrown away as a string at two sites                                           |
| Is the agent running, is Restart offered | `status::entry_info`, `agent_known_ended()`, `restart_offer.can_restart()`, `restart_compatibility_refusal()` |
| Can the session run again (app)          | `session_list::restart::offered`, `launcher::entry::restart_with_unavailable`                                 |
| The tab's name in tooltips               | `main_tab_words`, used by both the strip and the all-tabs menu                                                |
| Late refusals                            | `refused_closes` and `RefusedTabClose`                                                                        |
| The guard after a tab goes               | `main_took_over` and `Mark` in `TerminalSet`                                                                  |

The cost is in a permanent tag format, one numbering rule used on both sides, and the many branches of refusal wording.
New persistent state is limited to version 2 of the tag and one optional wire field.

### 1. Stable tab numbers (PR 1)

**The tag** (`crates/farhelm-supervisor/src/hosts/tag.rs`)

- `HostRole::Tab` gains `number: Option<NonZeroU32>`, and `TAG_VERSION` becomes 2.
- Agents and unnumbered tabs still encode version 1. Only a numbered tab encodes version 2, so an older build can read
  everything else.
- `decode_v2` accepts the tab role only. A version 2 agent tag was never written, so it is malformed. So is a number
  of 0.
- Version 1 decoding and `crates/farhelm-supervisor/tests/fixtures/host-tag/v1/` do not change. Add permanent `v2/`
  golden files for a scoped and an unscoped tab, claimed in `[[owns]]` of the hosts CONTRACT and in `mixed` of the
  supervisor CONTRACT.
- `write_golden_fixtures` writes each version's fixtures into that version's directory. Today it writes `v1_fixtures()`
  into `golden_dir(TAG_VERSION)`, which would put version 1 bytes into the permanent `v2/` directory (`R-263MH`).
- Tests that hardcode 2 as the unknown version use `TAG_VERSION + 1`: in `hosts/registry/tests.rs` (near line 359),
  `hosts/tag.rs` (near 390) and `service/core/tests/direct_agents.rs` (`versioned(2)`, near 3189).

**The wire type** (`crates/farhelm-proto/src/lib.rs`). `TabInfo` gains `number: Option<u32>`, defaulted on decode and
omitted when absent. It is not `NonZeroU32`, because serde would then reject a 0 and with it the whole session list.

**One numbering rule, in one place.** A function in `farhelm-proto` takes a session's listed tabs in order and returns
the number each one shows. The app's labels and the supervisor's messages both call it.

1. A tab with a positive number shows it. If two tabs claim the same number, the first in the list keeps it and the
   later one counts as unnumbered. A number of 0 counts as absent.
2. An unnumbered tab starts from its place in the list, counted from 1, and takes the first number from there that no
   other tab shows.

With no numbers at all this gives today's labels exactly. When a restart leaves Terminal 2 readable and Terminal 3
temporarily unreadable, it gives 2 and 3, where plain position would show "Terminal 2" twice.

**Supervisor state** (`service/core/host_tabs.rs`)

- `HostTab` carries the number. `adopt_tab` reads it from the tag, `after_retry` keeps it alongside the creation stamp
  and scope, and `tab_info` reports it.
- A new tab's number is one more than the highest of every number stored in the session's tab cell (hidden tabs still
  being cleaned up included) and every number the listed tabs show.
- It is chosen under the lifecycle claim that already serializes opens.

**The app** (`crates/gui/farhelm-gui/src/terminal/set.rs`)

- `Tab` stores its number, and `listed_tabs` and `follow_tabs` carry `TabInfo` rather than ids. The "unchanged" early
  return must compare numbers too; otherwise a tab that learns its number is never relabelled.
- The strip, the all-tabs list, tooltips and questions take the label from the shared rule instead of
  `tab_label(index)`.
- `ask_to_close`'s `Subject::when` also fires when the tab's label no longer equals the one the question was asked with.
  Element ids stay keyed by tab id (`R-SAMRN`).

### 2. Wording (PR 2)

**Recognizing a newer version.** `Unavailability::UnreadableTag` carries the typed `UnreadableTag` instead of a string;
its two production construction sites are in `service/core/host_handover.rs` and `service/core/host_tabs.rs`.
`Unavailability::from_newer_version()` is true only for a version above the one this build knows:

- tag: `UnknownVersion(v)` with `v > TAG_VERSION`;
- connection: `UnsupportedVersion(v)` with `v > terminal_host::protocol::PROTOCOL_VERSION`;
- saved screen: `UnknownVersion(v)` with `v > farhelm_terminal_emulator::FORMAT_VERSION`.

Version 0 is corruption, not a newer Farhelm.

**What a refused close of an unreadable tab advises.** The order matters, and the first match wins.

1. **Unreadable saved record:** keeps its current message, which says Delete won't work either (`R-M9NRD`), apart from
   the internal ID. A record in a newer release's format gets this message too; no newer format exists yet, so telling
   them apart is not worth code.
2. **Newer version** (tag, connection or saved screen): use a newer version of Farhelm.
3. **May pass:** wait a moment and close the tab again; Farhelm keeps trying to reconnect. This must come before the
   check for an adopted process. Today that check runs first, which is why a tab that lost contact briefly advises
   deleting the session.
4. **Lasting:** name Delete only where it would end this tab, as the rules on your base decide.
   - While the session's main program runs, say that deleting the session ends it too. Call it the shell for a Bash or
     Zsh session (`entry.info.launch.is_shell()`) and the agent otherwise (`R-8TXJ4`, `R-94YRK`).
   - Where only a Delete during a run works and the main program has ended, advise Restart first if the session offers
     it. Otherwise give no Delete or Restart advice and say only that closing can't end this terminal. Don't say that
     nothing can: Restart with… may be available (`R-0B625`), and Delete in a sandbox or container still ends it
     (`R-1P2ZG`).
   - Reasons that get no advice today (`Unidentified` and an unknown process) still get none.

**Whether the agent runs and Restart is offered.** On this rare path, call `status::entry_info(entry)`, which production
already uses, and read `agent_known_ended()` and `restart_offer.can_restart()`. Also require
`launch.restart_compatibility_refusal()` to be empty, as the restart check in `service/core.rs` does. Do not un-gate the
test-only helpers `session_status_now` and `session_restart_offer`. Stop passes "the agent has ended" explicitly,
because the terminal's exit record can lag right after a Stop.

**Who retries.** Every close whose cleanup failed says so. A failure the helm answers itself keeps the helm's text.

| Failure                                                                                                                                  | Who retries                                                                                                                                         |
| ---------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tab unreadable, may pass                                                                                                                 | The user closes it again; Farhelm only reconnects                                                                                                   |
| Tab unreadable for a lasting reason, a newer version or an unreadable record                                                             | Nobody; the message gives the advice above instead                                                                                                  |
| First cleanup step failed, shell still running, and no earlier close got as far as ending the terminal (`end_failed` unset)              | The user closes it again                                                                                                                            |
| First cleanup step failed, but the shell had exited or an earlier close had already got as far as ending the terminal (`end_failed` set) | Farhelm keeps trying                                                                                                                                |
| Ending the terminal, or the cleanup after it, not confirmed                                                                              | Farhelm keeps trying                                                                                                                                |
| Helm's 20-second timeout                                                                                                                 | Neither; its text already says the request is still being carried out                                                                               |
| Host not connected, or its connection lost                                                                                               | Nothing is queued for a host that was not connected (`R-85V5V`). After a lost connection the outcome is unknown. The helm's text says what happened |

A live tab whose first cleanup step fails twice in a row stays in the third row: `close_host_tab` leaves it unmarked on
purpose, so promising a retry would be false (`R-W9PAV`). The fourth row matters for Stop, which also closes tabs whose
shells have exited and which the strip no longer shows. Telling the user to close such a tab again would be impossible
to follow.

**Naming the tab**

- Close errors from the supervisor carry the cause and the next step, with no tab name, internal ID, "reaped" or
  "terminal host". Most of `Unavailability`'s own texts say "the terminal host" and are inserted into these errors, so
  they need user-facing wording too.
- The app adds `Problem closing Terminal 2:` in the line under the strip and `Problem closing Terminal 2 in <session>:`
  in the window notice. That also covers the helm's timeout, whose text names no tab.
- `RefusedTabClose` captures the label when the close starts and falls back to "a terminal tab". The session title and
  the reason stay `HostText` in a `HostSentence` (`R-V5WP6`).
- The supervisor formats Stop's summary, so row notes, the notices bell and `farhelm agent stop` show the same text.
  Names are computed from the visible tabs before any tab is closed. A hidden tab without a number is "a closing
  terminal tab". Each tab is named once.
- The refused Delete in `service/session_hosts.rs` (`untold`) names the tab through the shared numbering function, over
  the session's listed tabs, when the tab has a stored number, and says "a terminal tab" otherwise. The stored number
  alone could name the wrong tab when two tabs hold the same one.
- Raw IDs stay in the log.

**Tooltips beside the recovery card** (`crates/gui/farhelm-gui/src/terminal/set.rs`)

- `main_tab_words` takes `card`. With the card in place, the main tab's help describes the recovery view for all three
  session types and never promises Restart. The experimental agent's help keeps "(experimental)", which explains its
  chip. Labels and the `exp` chip stay. The strip and the all-tabs menu both use it.
- Disabled **New terminal** keeps "until this session is running again" when `session_list::restart::offered(row)` is
  true or `launcher::entry::restart_with_unavailable(key, cx)` is `None`. Otherwise it says that the session's terminal
  has ended and can't be restarted. With no row to read, it keeps today's text. Both checks are needed: the first alone
  is false for an agent that offers only Restart with….

### 3. Asking after a shell exits (PR 3)

- `main_took_over: Option<Mark>` becomes one slot holding what took over, `Main` or `ShellTabAfterExit`, together with
  the mark. The two can't both apply, so one slot removes the need to clear one when setting the other.
- `cmd_w_follows_a_tab` and `just_lost_shown_tab` look only at `Main` and leave the other variant alone. On a Mac, the
  first runs before `close_shown`.
- `follow_tabs`, when the shown tab has vanished:
  - The main tab takes over: `Main`, as today.
  - Another shell tab takes over, no close of the vanished tab is in flight (`closing(...)`), and `refused_closes` holds
    no entry for it: `ShellTabAfterExit`. Read `refused_closes` before `post_refused_closes` removes the entry. A close
    that ended the shell but couldn't confirm the cleanup is refused just before the push that drops the tab, and it is
    still the user's own close.
  - Another shell tab takes over while Farhelm's own close is in flight or was just refused: nothing.
  - Accepted: the question is asked when the tab goes later than `REFUSED_CLOSE_KEPT` (3.5 seconds) after the refusal or
    timeout, or after a 404, which means the tab was already gone.
- When the close reply arrives before the list update, `close_tab` has already moved the choice. It arms `Main` as today
  and never `ShellTabAfterExit`.
- `choose` clears `ShellTabAfterExit`.
- `close_shown` checks and refreshes the mark at its start, before any refusal, so a press ignored because the new tab
  is not on screen yet does not use up the question (`R-M0DN7`). When the guard is active, it asks even if confirmations
  are skipped.
- The × buttons don't consult the guard.
- Settings help in `crates/gui/farhelm-gui/src/environment_ui.rs` gains this exception, on both platforms, and says that
  closing several tabs in a row through Farhelm stays unasked. The Mac sentence about deleting the session (`R-X3S14`)
  is already there; keep the two distinguishable. The text stays inside the exhaustive provider match (`R-48XTJ`).
- Add no timer and no hook for `review_feedback_queue/key-after-shell-exit-hits-next-terminal.md`. That finding is about
  Ctrl+D and Enter reaching the next terminal, not about the close-tab shortcut. This is all the coordination Entry A
  needs.

### Overlap with other plans

None of these is a dependency.

- `close-and-delete-frozen-shell-tabs` changes which unreadable tabs Close and Delete can end. It touches the same
  function (`unreadable_tab_way_out`) and the same rule (`R-06A3M`), and leaves general wording to this plan. PR 2 has
  an explicit step for it.
- `late-action-bell-notifications` touches the refusal lines under the tab strip, and `recent-agent-views` changes how
  `terminal/set.rs` keeps sessions attached. The landing monitor's rebase settles whichever lands second.

## The PR stack

### PR discipline

- Use the `jjstack` skill. Three PRs, one per section below, in this order. Bookmarks are
  `plan/shell-tab-numbers-guard-and-wording/<nn>-<short-name>`.
- The base is `main@origin` as set up in `plans/.agents/executing.md`, "Executing one plan", step 6, or this plan's own
  open PRs on a resume. Never build on another plan's PRs. Once the base is set, stay on it: never rebase onto
  `main@origin` between PRs or before delivery. The landing monitor does that rebase.
- PRs stay drafts. Never mark one ready and never merge.
- Restructure the stack instead of stacking a correction on top. That covers PRs an earlier run of this plan built. Code
  added in one PR and removed in a later one means the stack was shaped wrong.
- Never edit anything under `plans/`. Never edit `website/src/content/docs/` or `scripts/docs-shots/`. This plan does
  not change the custom-agent contract, so the one docs-page exception does not apply. No note in
  `website/docs-notes.d/` is planned, since the rule changes already tell a docs refresh what changed.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Each PR's changelog fragment follows
  `AGENTS.md`, "Changelog fragments". Validation follows `AGENTS.md`, "Tests and validation", and the files it names.
- Before every push of a plan bookmark, do what `plans/.agents/executing.md`, "Executing one plan", step 9 says.
- Fold small, obvious, unambiguous fixes into the owning PR, per `plans/AGENTS.md`, "Trivial fixes go in the work, not
  the report".
- Read `review_feedback_queue/AGENTS.md` before touching the queue files named below.

### PR 1: `feat: keep shell tab numbers for the life of the tab`

- **From the request:** Entry C, both the stable numbers and the withdrawal of an open close question.
- **From repository rules:** `R-263MH`, `R-NFG8B`, `R-GHG95`, `R-W8FW7`. Version 1 tags, older cached rows and older
  peers keep working.
- **Planner choices:** the shared numbering function, and version 2 for numbered tabs only.
- **Code:** outline section 1, plus the `TabInfo` literals in `farhelm-proto`, `farhelm-helm`, `farhelm-gui` and
  `crates/farhelm-supervisor/src/service/connection.rs`.
- **Spec steps:** "Must change" items 3, 9, 10, 11, 13, 14 and 15. Mint the two new rule IDs with
  `python3 -B scripts/spec-for new-id --count 2`. Also: `implements_rules` in `crates/farhelm-proto/CONTRACT.md`, the
  `enforced_by` of `R-263MH` and `R-57NB0`, and `[[owns]]` and `mixed` for the new fixtures.
- **History:** the hosts and `host_launch` module histories under `spec-lore/crates/farhelm-supervisor/src/`;
  `spec-lore/HISTORY.md` for the numbering decision and for `R-2805S`; and
  `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md` for `R-GQ2XD`. The last two share this entry:
  > - <date> (R-2805S, R-GQ2XD): an open terminal tab close question also closes, unanswered, when the tab's shown name
  >   changes, since "Close Terminal 2?" could otherwise come to name another tab. Source: the `TODO.md` entry "Give
  >   shell tabs stable lifetime numbers and guard open close questions against renumbering" and approval of plan
  >   `shell-tab-numbers-guard-and-wording`.
- **PR text:** one sentence saying that `crates/terminal-host/CONTRACT.md` changes only a test citation and the host
  program does not change. `crates/terminal-host/SPEC.md`, "Change policy", asks for a justification of every change to
  that crate.
- **Comments**, citing the new tab rule and `R-30NDZ` instead of restating them:
  - `crates/farhelm-proto/src/lib.rs`: `TabInfo` stops saying that labels come from list order. In `TabOpened`, replace
    "a client deriving positional labels (or racing another client's opens) reads" with "a client that needs the tab's
    place in the strip, or the name of a tab without a stored number, reads". In
    `session_list_tabs_decode_in_order_through_parse_control`, order matters because the strip lists tabs in it and a
    tab without a stored number takes its name from its place.
  - `hosts/tag.rs`: the docs of `TAG_VERSION` and `encode`, the layout table, and the docs of
    `an_unknown_version_is_unreadable`. Agents and unnumbered tabs still write version 1. The module doc's "written only
    once every supported reader understands it" becomes: "New fields mean a new version. A build that does not know a
    version keeps the host and shows its terminal as unavailable (R-NFG8B, R-X6EM7), so a release that writes a new
    version accepts that for anyone who goes back to an older one."
  - `service/core/host_tabs.rs`: the module doc, `HostTab::placeholder` and `after_retry`.
  - `terminal/set.rs`: the module docs ("each named by its place"), `tab_label`, `DrawnTab` and `ask_to_close`.
- **Parity doc:** `docs/gpui/parity/terminal.md` (near line 955) names the close-question test this PR replaces.
- **Review queue:** remove `review_feedback_queue/shell-tabs-renumber-when-one-closes.md` and
  `review_feedback_queue/close-question-names-renumbered-tab.md`, with their `INDEX.md` lines.

### PR 2: `fix: say which terminal could not be closed and what to do`

- **From the request:** Entry B, all of it.
- **From repository rules:** `R-M9NRD` and `R-EEMBV` (no Delete advice where Delete refuses), `R-6GBV1` (terminal hosts
  are not user-facing), `R-G7VND` and `R-X7A0R` (tab labels and the `exp` chip).
- **Planner choices:** typed newer-version detection; the app adds the tab's name for Close and the supervisor adds it
  for Stop.
- **First step:** before writing the advice, read `R-9BG71`, `R-JTD92`, `R-1P2ZG`, `R-KW9AD` and `R-06A3M` as they stand
  on this stack's base, and advise only what those rules say works. If `close-and-delete-frozen-shell-tabs` had already
  landed by then, drop the advice it made false ("while the agent runs" and "restart it first" above all) and keep the
  rest of this plan's wording. If it had not, write the advice as planned; that plan updates it with its behavior.
- **Code:** outline section 2.
- **Spec steps:** "Must change" items 6, 7, 8 and 12. `depends` gains `crates/gui/farhelm-gui/src/launcher` in
  `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` and `crates/farhelm-supervisor/src/service/status` in
  `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`.
- **History:** `spec-lore/HISTORY.md`, which holds the 2026-12-24 confirmations of `R-06A3M` and `R-W9PAV` that this PR
  replaces in part:
  > - <date> (R-W9PAV, R-PHXYW, R-S4T8H, R-06A3M): the maintainer asked that a failed Close or Stop name the tab as the
  >   user sees it, say in plain words who retries where that is known, and advise waiting, a newer Farhelm, Delete or
  >   Restart only where that works, and that the main tab's hover help describe the recovery card while it stands
  >   there. This replaces the Close advice in the 2026-12-24 R-06A3M entry, except for a damaged record, and the
  >   R-W9PAV summary approved the same day. When a refusal becomes a window notice, and what Close retries, are
  >   unchanged. Source: the `TODO.md` entry "Fix unreachable-tab, recovery-card, and failed-close wording across Close,
  >   Stop, and tab tooltips" and approval of plan `shell-tab-numbers-guard-and-wording`.
- **Comments:**
  - `unreadable_tab_way_out`'s docstring explains the local order and cites `R-06A3M`, `R-9BG71`, `R-JTD92`, `R-1P2ZG`,
    `R-EEMBV` and `R-M9NRD` instead of restating Delete's contract.
  - `close_host_tab_under_claim` ("only Delete ends such a host") and the docs of the advice test.
  - `Unavailability::UnreadableTag` in `hosts/terminal.rs`, once it carries the typed error.
  - `terminal/set.rs`'s module docs, which quote the lead-in "Close tab: ", and `RefusedTabClose` in `notices.rs`, which
    now carries the tab's name.
  - `crates/farhelm/tests/e2e/host_tabs.rs`: the docs of
    `an_unreadable_tab_host_at_restart_is_listed_refused_and_deleted` and
    `a_tab_host_with_an_unreadable_tag_is_ended_by_the_delete_its_close_names`.
- **Review queue:** remove `review_feedback_queue/unreadable-tab-close-advises-session-delete.md`. Narrow
  `review_feedback_queue/failed-tab-close-names-internal-id.md` to its one remaining request, dismissing the red line,
  with a pointer to `review_feedback_queue/action-error-line-cannot-be-dismissed.md`. Update `INDEX.md` for both.

### PR 3: `fix(gui): ask before closing the tab shown after a shell exits`

- **From the request:** Entry A, on Mac and Linux.
- **From repository rules:** `R-X3S14` (the Mac's question before Delete is unchanged), `R-M0DN7`, `R-48XTJ`.
- **Planner choice:** one takeover slot.
- **Code:** outline section 3.
- **Spec steps:** "Must change" items 1, 2, 4 and 5.
- **History:** one `spec-lore/HISTORY.md` entry that records the maintainer's confirmation (`R-SMCM7`):
  > - <date> (R-CR7XB, R-0CP42, R-453WA, R-X3S14): the maintainer decided that, on macOS and Linux and even with Skip
  >   session confirmations on, the close-tab shortcut asks once when it is the very next input after a shown shell tab
  >   disappeared on its own and revealed another shell tab. Closes that follow one made through Farhelm's own shortcut
  >   or close button, and clicks on a tab's close button, stay unasked. The Mac's question before Delete is unchanged.
  >   Source: the `TODO.md` entry "Ask before closing a newly shown shell tab right after the previous shell tab exited
  >   on its own" and approval of plan `shell-tab-numbers-guard-and-wording`.
- **TODO.md:** this is the last code PR, so it removes all three covered entries, A, B and C, from `## Plan follow-ups`,
  whole, with nothing retained. Run `python3 -B scripts/todo-picker.py check` afterwards.
- **Review queue:** leave `review_feedback_queue/key-after-shell-exit-hits-next-terminal.md` as it is.

## Tests

Read `.agents/test-authoring.md` before writing tests and give its full text to the reviewer of any PR that changes
tests or fixtures. Each test's docstring says what it specifies and why it matters.

- **Tag:** version 2 golden files; 0 and a version 2 agent tag are malformed; version 1 goldens untouched. The hand-run
  fixture writer puts each version in its own directory.
- **Wire:** `TabInfo` round-trips with a number in `SessionList` and `TabOpened`; an absent number decodes to `None` and
  is omitted; an older cached row in the helm's database still decodes; `open_tab` lists the number at once (`R-86HKJ`).
- **Numbering rule:** all unnumbered gives today's labels; mixed tabs never share a label; 0 is treated as absent; a
  duplicate goes to the first tab, and the second shows it once the first is gone.
- **Supervisor:** numbers survive a restart; a new tab goes above hidden tabs; numbering starts at 1 when none remain;
  `readoption_learns_a_tab_placeholders_tag_and_keeps_known_metadata_on_failure` also covers the number.
- **Close question:** withdrawn when an unnumbered tab shifts or a placeholder learns its number; stays open when an
  earlier numbered tab closes. This replaces `a_close_question_closes_its_own_tab_after_the_strip_renumbers`.
- **Refusal advice:** extend `a_refused_close_advises_only_a_delete_that_would_end_the_tab` with each branch, including
  a tab that was adopted and lost contact, version 0, an ended session that can't restart, an ended session that offers
  only Restart with… (the text doesn't claim that nothing can end the terminal), and a running Bash or Zsh session (the
  text says shell, never agent).
- **Refused Delete:** with two tabs holding the same number and the newer one unreadable, it uses the number the strip
  shows.
- **Stop:** no ID or jargon in the summary; a hidden unnumbered tab does not shift visible names; an exited tab is never
  described as needing another close.
- **Main tab's tooltip:** beside the recovery card, for all three session types, in the strip and the all-tabs menu.
- **New terminal's tooltip:** restartable agent; agent offering only **Restart with…**; old Grok or retired Cursor with
  a cached Resume offer; plain shell.
- **Post-exit question:** asks once on both platforms after an exit, and still asks after an ignored press; stays
  unasked after Farhelm's own closes in both reply orders, and after a close refused with a 500 whose tab a push then
  drops; × stays unasked; another key press or click ends the guard. Rewrite
  `when_another_tab_takes_over_cmd_w_closes_it_unasked` to close the first tab through Farhelm.
- **Settings help:** extend `the_skip_confirmations_help_names_configuration_import`, which enforces `R-0CP42`, to
  require the new exception.

Every new or changed rule's `enforced_by` names these tests by the names they get. Besides the narrow suites, run
`python3 -B scripts/spec-for check` and the test-sleep checker as `docs/test-sleep-check.md` sets it up. Update GUI
goldens only where a rendered scene changes on purpose.

## Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent. This is an explicit demand for model
`opus` at `high` effort. Launch it as a native sub-agent when your harness can run that model at that effort, and
otherwise through `scode-harness-shellout`. It is not a swarm. Address what it finds before moving on. Finish this gate
before starting the PR's spec-compliance review, so that code fixes do not invalidate it.

The reviewer has no other context, so the prompt gives it the repository root (filled in at run time), the commit range
or bookmark to review, this goal file with its `## Decisions`, the file its findings go to, the full text of
`.agents/test-authoring.md` when the PR changes tests or fixtures, and this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

"Fresh context" means the reviewer starts with none of your conversation. That is what makes it independent of the
author.

## Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review with the charter below, at your
own model and effort. A new parser, registry, recovery protocol or compatibility layer can signal such a departure. So
can a mechanism that does the job of an existing one, or a generalization the outline did not plan. These are examples,
not a blacklist. Repeated corrective reviews of the same component also call for reassessing whether it is needed before
another repair round. Reuse an existing review checkpoint when it can answer the question, and don't review every helper
this way.

Give the reviewer the request, the maintainer's decisions, the outline, the current diff, and the proposed departure:
what changed, why it is necessary, and which simpler alternative was ruled out. Name the private findings file in the
prompt. The charter, in full:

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

A close reuse-versus-duplication call that stays within the agreed scope is yours to decide after the reassessment; log
it as a DECISION. The reviewer cannot authorize weaker behavior or a wider scope.

## Decision logging

Log major design decisions in the working log as they happen, each with a scannable `DECISION` label and the
alternatives considered, above all those that could reasonably have gone another way. An unlogged decision is a hidden
one.

## When something is unclear: nobody is watching

This run is unattended. Never ask the maintainer anything in conversation: no direct question, no harness question tool,
no approval or plan-mode prompt you could avoid raising, no optional offer or menu of next steps, and no turn that ends
waiting for a confirmation. A question asked there is one nobody answers, and the plan stalls. Every fork goes one of
two ways:

- **You decide it.** Routine implementation forks within the agreed scope are yours. Take the option that best fits this
  goal, its `## Decisions` and the specs, log it as a DECISION and carry on. Drop planner-invented machinery that turns
  out unnecessary when the requested behavior and the repository's rules still hold.
- **It is a block.** A material scope expansion, a weakened guarantee, a dropped required behavior, or a rule change
  that needs the maintainer and is not covered here cannot be settled by a log entry or a review finding. Finish the
  independent authorized work first. When what remains waits on that decision, block as `plans/.agents/executing.md`,
  "Executing one plan", step 10 describes.

Things worth knowing, optional ideas and possible follow-ups are neither. They go into the report as statements.

If a later decision reduces the scope, rewrite the active obligations and remove the excluded code and checks. A
`## Decisions` entry wins over anything in this file that it contradicts.

## Done criterion

The goal is achieved when all three PRs exist as a linear stack of open drafts that together meet the acceptance
criteria, each has passed its review gate, and the latest `## Decisions` entry, if there is one, is satisfied. Merging
is not part of the goal. The whole-stack reviews and delivering the report are the executor's closing steps
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12).

## Spec compliance

The draft of this plan was reviewed twice against the module spec tree, by five shards each time, and no shard reported
incomplete coverage. The lists below join every shard's entries.

During execution, `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, say when the spec-compliance
review runs, and `.agents/spec-compliance-review.md`, "Repeating a review", says when a pass is finished and whether a
fix needs another one. Verified local text and spec corrections do not restart ordinary code review, scope reassessment
or unaffected runtime checks. A rule change that is not listed here and that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block.

### Must honor

**Consent and tabs**

- `R-MSEN9`: a close applies only to the tab its question named.
- `R-T55JR`, `R-9BG71`, `R-SBZ3E`, `R-2SRFP`, `R-C8Q6V`, `R-HXPNJ`, `R-KZ5JW`: consent wording, Delete's guards and the
  switch's other exclusions do not change.
- `R-W8CDF`, `R-1TMAS`, `R-X6VMT`, `R-BV9CM`, `R-Z8SP5`, `R-HGHZ2`, `R-K22R4`, `R-F9MX6`, `R-GWJA3`, `R-C1C20`,
  `R-XEHXG`, `R-R870F`, `R-DKAHM`, `R-M0DN7`: tabs survive supervisor restarts, have no rename, exit silently, fall back
  in opening order, and shortcuts ignore frames not yet shown.
- `R-X3S14`: the Mac still asks before Delete when the main tab or card takes over.

**Session view and lifecycle**

- `R-G7VND`, `R-ZW3YM`, `R-3VXG8`, `R-CTR2H`, `R-1DHJ0`, `R-46TP5`, `R-5H8MK`, `R-7HFD2`: labels and recovery card
  actions stay; an unavailable Restart does not hide Restart with….
- `R-0B625`, `R-GAJC1`, `R-FYHV7`, `R-B6ZV0`, `R-94YRK`, `R-CBH9A`, `R-DEXZZ`: restart offers, Stop order and late
  notices stay.
- `R-RQBTB`, `R-FYFY9`, `R-HPYP7`, `R-BW23J`: old Grok and retired Cursor sessions are never treated as restartable.
- `R-8TXJ4`, `R-SGY7M`, `R-T1YQK` (`CONTRACT/harness-shells.md`): a Bash or Zsh session has no agent and no
  conversation, so text about it says shell, not agent. `R-1B2H0` (`CONTRACT/sessions-restart.md`): its Restart actions
  are always unavailable.
- `R-BDDCN`, `R-CF6Z6`, `R-Q543M`: status and launch are read as stored, and a direct agent's Error counts as ended only
  on evidence.
- `R-X7A0R`, `R-GB343`, `R-MVNCQ`, `R-CZFGC`: experimental agents keep the `exp` chip and are not named.
- `R-RY01J`, `R-87FAP`, `R-KS7NC`, `R-H7KEC`: bulk Stop notes and shortcut scope stay.

**App surfaces**

- `R-4J7VJ`, `R-01W00`, `R-04M12`, `R-RKT1Z`, `R-SJJ3S`, `R-QZBPF`, `R-SSWX3`, `R-MMHRX`, `R-8SP9C`, `R-1W0T8`: hover
  help is accurate and placed as today; layout and other shortcuts do not change.
- `R-07RYQ`, `R-7KPFS`, `R-BHA03`, `R-95RYK`, `R-NJES0`: host text stays escaped; the tab's name is built from a checked
  number.
- `R-R6TZG`, `R-AMCX3`, `R-S0XCJ`, `R-KE5VJ`, `R-DK175`, `R-9K1CK`, `R-J71VR`, `R-C6Q1P`, `R-VWZ6A`, `R-BKMZE`,
  `R-17VXP`, `R-R94TA`, `R-VDCN9`: focus, repeat and screen-reader behavior.
- `R-JTDBW`, `R-G9KB0`, `R-YT23K`: Settings search and on-screen checks.
- `R-2JEE1`, `R-CYFE7`, `R-K0WA9`, `R-DT3YT`, `R-TS3VJ`, `R-2TZ5M`, `R-PT006`, `R-45WFZ`, `R-SAMRN`, `R-35JH4`:
  questions open only on the user's own press, stay frozen, target tabs by id, and are withdrawn rather than reworded.
- `R-V5WP6`, `R-53H0K`, `R-HNHN8`, `R-SH3DN`, `R-AVV1M`, `R-VVCRW`, `R-KYSGE`, `R-AXZPT`, `R-F4JWS`, `R-GXHZE`,
  `R-48FS7`, `R-M97AP`, `R-GJKXH`: notices and tooltips keep their owners, identity and lifetime. A question whose tab
  only moves stays open.
- `R-A84PB`, `R-YW245`, `R-CVYYR`, `R-NQFDG`, `R-Z88Y9`: attach, reveal, the all-tabs menu and restoration; restoration
  never arms the post-exit question.
- `R-08Z5Q`, `R-M9ES0`, `R-VFSWX`, `R-5939G`, `R-P529B`, `R-A8JR4`, `R-CA47T`, `R-BQP53`, `R-H800G`, `R-1ASHS`,
  `R-4NHYT`: action availability, the pane and the store; no branch parses display text.

**Wire, helm and storage**

- `R-GHG95`, `R-62WE3`, `R-BHMV9`, `R-5MTN3`, `R-399SH`, `R-RTG00`, `R-2VD3M`, `R-PSX9S`, `R-HJEGZ`, `R-89FMC`: the
  field is additive and display only. Identifying a tab by its number would need a protocol bump. Attach outcomes are
  told apart by code, never by wording.
- `R-W8FW7`, `R-WK3VG`, `R-3F6RH`, `R-YC0FY`, `R-2VW0Z`, `R-PR742`: older cached rows decode, and withdrawn restart
  offers stay withdrawn.
- `R-TPNGF`, `R-MBRDM`, `R-YFS7C`, `R-VZZNA`, `R-3FF5Q`, `R-CMWST`, `R-85V5V`, `R-JEEEJ`, `R-Y967T`, `R-86HKJ`,
  `R-TD4PH`, `R-B2QVC`, `R-M6373`: helm routing, refusals, timeouts and recording. Nothing is queued for a disconnected
  host.
- `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`, `R-8SEYK`, `R-H0WDZ`, `R-G5ZC9`, `R-F4FQM`, `R-WC0FH`, `R-4EN7D`: provider help and
  Stop and suspend.
- `R-068V0`, `R-T383X`, `R-G5W07`, `R-K8PV2`, `R-CDXWB`, `R-HHDYN`: notices, idle tracking, uninstall checks and trust
  in remote hosts.
- `R-1QASV`, `R-6DFVM`, `R-1K60C`, `R-S1HJ8`, `R-57JZH`, `R-MQNF3`, `R-3NK5P`, `R-PQZDH`: `farhelm agent stop` and
  Delete keep their contracts.

**Supervisor and terminal hosts**

- `R-263MH`, `R-57NB0`, `R-NFG8B`, `R-2BWZ4`, `R-X6EM7`, `R-AY60M`, `R-66XZH`, `R-906SP`, `R-65S99`, and the client tag,
  size and change-policy sections of `crates/terminal-host/SPEC.md`: version 1 is permanent, the tag stays opaque to the
  host, and an unreadable tag never loses a host.
- `R-SS40A`, `R-V4D35`: the creation time stays the only tab order, and whether a tab has its own scope still comes from
  its tag.
- `R-N3SAM`, `R-VTYRT`: snapshot formats and their typed errors stay.
- `R-NNGTQ`, `R-JTD92`, `R-FECXS`, `R-M9NRD`, `R-EEMBV`, `R-1P2ZG`, `R-FYA95`, `R-DMQQK`: Delete's behavior does not
  change here, and advice never exceeds it.
- `R-MQYER`, `R-YDVED`, `R-KW9AD`, `R-7KBNE`, `R-W9XEF`, `R-WBJ5C`, `R-P4JPM`, `R-7FHN1`, `R-EJ80N`, `R-R9KTJ`,
  `R-E1ZBH`, `R-46B1R`, `R-6EKEX`, `R-WQRM7`, `R-HVSQB`, `R-5W1TM`, `R-NCAFY`: listing hints (a tab that learns its
  number owes one), close order, retries, Stop's tab closes and re-adoption.
- `R-A2BX8`, `R-SNEXS`: running sessions keep working.
- `R-6GBV1`: no "terminal host" in user-facing text.
- `R-0776A`, `R-JS9B1`, `R-5V0X2`, `R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-K25S1`: mixed versions interoperate and rollback
  effects are surfaced.

**Global**

- `R-0GZCQ`, `R-BN9KY`, `R-S4PS3`, `R-CZJE4`, `R-Y06B7`, `R-D81RN`, `R-VVQ91`: failures are actionable, data from hosts
  is not trusted, and the supervisor owns the number.
- `R-KJ5VF`, `R-765KA`: controls for one action behave alike, except for the post-exit question that `R-453WA` states
  for the shortcut.
- `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-48XTJ`, `R-Y8JWQ`, `R-S6GA7`, `R-R73TB`, `R-JF35D`: specs move
  together, confirmations are recorded, dispatch stays exhaustive, wire shapes stay natural and no command changes.

### Must change

The maintainer authorized every edit below. **Maintainer-confirmed** marks the edits that carry a decision the
maintainer made: a consent rule, an accepted default, or wording confirmed earlier that this plan replaces. **Routine**
marks edits that follow directly from the settled behavior. Text not quoted as changing stays as it is.

1. **`R-CR7XB`** (`CONTRACT/destructive-consent.md`, detail; PR 3). Maintainer-confirmed (consent rule).
   - _Current:_ "Exceptions: an environment session's Delete (R-KZ5JW); any session Delete (single or bulk) while a
     target has an open terminal tab (R-PAD9D, the sessions-delete part); any session Delete (single or bulk) while a
     target's status is unknown because the supervisor refused its agent's host for good (R-N0Z5E, R-A2A3P) or cannot
     read a later launch's host (R-6EKEX); a Replace, single or bulk, that would close an open terminal tab; the Mac's
     `Cmd+W` right after a shown terminal tab went (R-X3S14); and the questions of R-HXPNJ."
   - _New:_ insert before "and the questions of R-HXPNJ": "on macOS and Linux, the close-tab shortcut (`Cmd+W` /
     `Ctrl+Shift+W`) pressed as the very next input after a shown shell tab disappeared on its own (such as after typing
     `exit`) and revealed another shell tab, while closes that follow one made through Farhelm's own close shortcut or
     close button, and clicks on a tab's close button, stay unasked (R-453WA);"
   - `enforced_by` gains the post-exit question test.
2. **`R-0CP42`** (`CONTRACT/destructive-consent.md`, detail; PR 3). Maintainer-confirmed (consent rule).
   - _Current:_ "... deleting a session whose status Farhelm has lost for good (R-CR7XB), deleting a sandbox or
     container session (R-KZ5JW), and, on a Mac, the `Cmd+W` pressed right after a shown terminal tab went (R-X3S14)."
   - _New:_ "... deleting a session whose status Farhelm has lost for good (R-CR7XB), deleting a sandbox or container
     session (R-KZ5JW), on a Mac, the `Cmd+W` pressed right after a shown terminal tab went (R-X3S14), and, on macOS and
     Linux, the close-tab shortcut pressed right after a shown shell tab exits on its own and reveals another shell tab,
     contrasted with closing several tabs in a row through Farhelm, which stays unasked (R-453WA)."
3. **New rule: stable tab numbers** (`CONTRACT/terminal-tabs.md`; PR 1). Maintainer-confirmed (the numbering default).
   - _Current:_ no current rule.
   - _New summary:_ "Each shell tab is named Terminal N by a number it keeps for life, across supervisor restarts and
     other tabs' closes; a new tab takes the number after the highest in use, starting again at 1 when none remain. Tabs
     without a readable number get one no other listed tab shows (cases in detail), and an open close question is
     withdrawn when its tab's name changes (R-MSEN9)."
   - _New detail:_ "Numbers in use include those of hidden tabs whose cleanup is still being retried. A tab opened by an
     older build has no stored number, and the number of a tab that can't be read after a supervisor restart is unknown
     until it can be. Such a tab is numbered from its place in the list, skipping numbers other tabs show, so its name
     can change. A tab opened while another's number is unknown can be given the same number; the older tab then keeps
     it, and the newer one shows another number until the older one goes (accepted). A number is free again once its tab
     is gone, so a new tab can take it while an earlier notice still names it (accepted)."
   - `enforced_by`: the shared numbering rule's test in `crates/farhelm-proto/src/lib.rs`;
     `test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_learns_a_tab_placeholders_tag_and_keeps_known_metadata_on_failure`;
     the restart test in `crates/farhelm/tests/e2e/host_tabs.rs`; the withdrawal test in
     `crates/gui/farhelm-gui/src/terminal/set/tests.rs`; `review`.
4. **`R-453WA`** (`CONTRACT/terminal-tabs.md`; PR 3). Maintainer-confirmed (states the same consent exception).
   - _Current summary:_ "`Cmd+W` (macOS) / `Ctrl+Shift+W` (Linux) closes the shown shell tab as its close button does,
     asking under that button (scrolled into view if needed) unless session confirmations are skipped."
   - _New summary:_ "`Cmd+W` (macOS) / `Ctrl+Shift+W` (Linux) closes the shown shell tab as its close button does,
     asking under that button (scrolled into view if needed) unless session confirmations are skipped, and even then
     asking once when it is the very next input after a shown shell tab disappeared on its own and revealed this one
     (R-CR7XB)."
   - _Detail, added:_ "A shell tab disappears on its own when it goes in any way other than by a close from this
     window's shortcut or close button: its shell exits, a Stop ends it, or another window closes it. Any other key
     press or click ends this, and a press ignored because the revealed tab was not on screen yet (R-M0DN7) does not.
     Closing a tab through Farhelm's own shortcut or close button does not cause the question, even if that close was
     refused or timed out a few seconds before the tab went; if the tab goes later than that, the question is asked
     (accepted). Clicking the revealed tab's close button follows the switch. Why: the press was most likely meant for
     the tab that went."
   - `enforced_by` gains the post-exit question test.
5. **`R-X3S14`** (`CONTRACT/desktop-chrome-and-ui.md`, detail; PR 3). Maintainer-confirmed (states the same consent
   exception).
   - _Current:_ "When the shown shell tab goes and the main terminal, or the recovery card standing in for it, takes its
     place, a Cmd+W pressed before any other key press or click asks before deleting, even with Skip session
     confirmations on. A Cmd+W that did nothing because the main terminal or the card was not on screen yet (R-M0DN7)
     does not end this. Why: the press was meant for the tab, and it would end the session unasked." Its `enforced_by`
     names `when_another_tab_takes_over_cmd_w_closes_it_unasked`, which today simulates a shell exiting.
   - _New:_ append "When another shell tab takes over instead, Cmd+W closes that tab under R-453WA, and with Skip
     session confirmations on it asks only if the previous tab disappeared on its own." Keep `enforced_by` in step with
     the rewritten test's name. The question before Delete does not change.
6. **`R-W9PAV`** (`CONTRACT/terminal-tabs.md`; PR 2). Maintainer-confirmed (replaces wording confirmed on 2026-12-24).
   - _Current summary:_ "A tab close that cannot confirm its host ended or its leftovers reaped (cases in detail) says
     what it could not confirm, keeps the tab (hidden once its host is confirmed ended, R-YDVED) and retries on its own,
     backing off to about a minute apart; a user's close that fails while the shell still runs is reported and retried
     only by the user."
   - _New summary:_ "A failed tab close names the tab as the user sees it, not by an internal ID, and says in plain
     language what went wrong and, where Farhelm knows, whether it keeps trying, the user should close the tab again or
     something else is needed; if the tab or session has left view, a window notice says so (timeouts, older hosts and
     other exceptions in detail). A close that cannot confirm its host ended or its leftovers reaped keeps the tab
     (hidden once its host is confirmed ended, R-YDVED) and retries on its own, backing off to about a minute apart; a
     user's close that fails while the shell still runs is retried only by the user."
   - _Detail, added:_ "For a tab Farhelm cannot read, the advice follows the cause: when contact may return, wait a
     moment and close it again while Farhelm keeps trying to reconnect; when its tag, protocol or screen format is newer
     than this version of Farhelm reads, use a newer version; when its saved record cannot be read, the message says
     that Delete is refused as well (R-M9NRD); otherwise delete the session only where that would end the tab, saying
     that it ends a running agent, or the main shell of a Bash or Zsh session, too, and restart first only where the
     session offers Restart. Where none of these would help, the message says at most that closing cannot end the
     terminal. When the helm answers instead of the host, because the host is not connected (R-85V5V), its connection
     was lost or it did not answer in time, the message gives that reason and makes no promise about retrying; after a
     timeout it says that the close is still being carried out. A host that still runs an older Farhelm may name the tab
     by its internal ID in its own words (accepted)."
   - This also repairs an older gap: the summary never mentioned the window notice.
7. **`R-PHXYW`** (`CONTRACT/sessions-lifecycle.md`; PR 2). Routine.
   - _Current summary:_ "A tab that cannot be closed does not stop Stop from closing the others; the reply names the
     failed tabs and the client shows that notice, or, if a plain Stop in the app had already timed out, the rail's
     notices bell does."
   - _New summary:_ "A tab that cannot be closed does not stop Stop from closing the others; the reply names the failed
     tabs as the user sees them (mixed versions in detail), with the reasons and advice of R-W9PAV, and the client shows
     that notice, or, if a plain Stop in the app had already timed out, the rail's notices bell does."
   - _Detail, added first:_ "Tabs are named as they were when Stop was pressed. A tab already hidden, with no number of
     its own, is described rather than numbered. The advice counts the agent as ended. An older app can show a tab under
     another number than the notice gives it (<the ID of the wire rule in item 13>), and an older host may still name
     tabs by internal ID (accepted)."
8. **`R-S4T8H`** (`CONTRACT/session-view.md`; PR 2). Routine.
   - _Current summary:_ "While the recovery card applies, the pane never attaches the agent's terminal or direct-agent
     surface. The card takes only the main tab's place: listed shell tabs stay usable in the tab strip, where New
     terminal is unavailable. With none listed the card shows alone, without the strip." There is no detail prose.
   - _New summary:_ "While the recovery card applies, the pane never attaches the agent's terminal or direct-agent
     surface. The card takes only the main tab's place: listed shell tabs stay usable in the tab strip, where the main
     tab's hover help describes the recovery view without promising Restart, and New terminal is unavailable, its
     tooltip saying whether the session can run again. With none listed the card shows alone, without the strip."
   - _Detail, added:_ "The main tab's help is the same in the strip and the all-tabs list, for agent, experimental agent
     (naming no agent, R-48XTJ) and plain shell sessions, and its label stays (R-G7VND). The session can run again when
     Restart or Restart with… is available."
   - `enforced_by` gains the two tooltip tests.
9. **`R-30NDZ`** (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`; PR 1). Routine.
   - _Current summary:_ "A host's client tag records the session, the role (agent with launch generation, or tab with
     tab id and own-scope flag) and the spawn time in nanoseconds."
   - _New summary:_ "A host's client tag records the session, the role (agent with launch generation, or tab with tab
     id, own-scope flag and, from tag version 2, its stable number) and the spawn time in nanoseconds."
   - _Current detail:_ "The client tag records the session, the role (agent with its launch generation, or tab with its
     tab id and whether it runs in its own scope) and the spawn time in nanoseconds, which orders a session's tabs
     without new persistence. The layout is in `crates/farhelm-supervisor/src/hosts/tag.rs`."
   - _New detail:_ "The client tag records the session, the role (agent with its launch generation, or tab with its tab
     id, whether it runs in its own scope and, from version 2, its stable number) and the spawn time in nanoseconds,
     which orders a session's tabs without new persistence. A version 1 tab tag carries no number. Agents, and tabs
     without a number, are still written as version 1, so that an older build can read them; version 2 is only for a
     numbered tab, and its number is never zero. The layout is in `crates/farhelm-supervisor/src/hosts/tag.rs`."
   - `enforced_by` here, on `R-263MH` (same file) and on `R-57NB0` (`crates/terminal-host/CONTRACT.md`) gains the
     version 2 golden test. Those two rules' text does not change.
10. **`R-BWNEN`** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, summary; PR 1). Routine.
    - _Current:_ "A tab host's tag names the session, the tab, whether it runs in its own scope, and a creation time
      never at or below the session's newest tab's."
    - _New:_ "A tab host's tag names the session, the tab, its stable number (one above the highest the session's tabs
      hold or show, hidden ones included, or 1 with none), whether it runs in its own scope, and a creation time never
      at or below the session's newest tab's."
    - `enforced_by` gains the numbering test (a new tab goes above hidden tabs; numbering starts at 1 when none remain).
      The current entry covers only the creation time.
11. **`R-NN9S9`** (`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`; PR 1). Routine.
    - _Current summary:_ "A tab re-adoption checks the cell still holds that exact tab handle with no failed close; a
      tab runtime that ran keeps its stamp, scope and adopted process through retries, a startup placeholder learns its
      stamp and scope from the tag, and an `Unidentified`, `UnreadableTag` or `UnreadableTabRecord` startup placeholder
      is never retried (details in detail)."
    - _New summary:_ "A tab re-adoption checks the cell still holds that exact tab handle with no failed close; a tab
      runtime that ran keeps its stamp, scope, stable number and adopted process through retries, a startup placeholder
      learns its stamp, scope and stable number from the tag, and an `Unidentified`, `UnreadableTag` or
      `UnreadableTabRecord` startup placeholder is never retried (details in detail)."
    - _Current detail sentence:_ "A tab runtime that ran keeps its creation stamp and scope through retry outcomes,
      while a startup placeholder learns both from the recovered host's tag."
    - _New detail sentence:_ "A tab runtime that ran keeps its creation stamp, scope and stable number through retry
      outcomes, while a startup placeholder learns all three from the recovered host's tag (a version 1 tag has no
      number)."
12. **`R-06A3M`** (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, detail; PR 2; summary
    unchanged). Maintainer-confirmed (replaces most of the advice confirmed on 2026-12-24; what was decided about a
    damaged record stands).
    - _Current:_ "So the refused close names a Delete only where, going by that tab alone, it would end the tab, and
      does not promise that it will, since Delete also refuses over another record of the session that it cannot read
      (R-M9NRD); for an unreadable record it names the record and says that Delete is refused as well."
    - _New:_ "So the refused close names the remedy that fits the cause. For an unreadable record, damaged or in a newer
      release's format, it names the record and says that Delete is refused as well (R-M9NRD). For a tag, protocol or
      snapshot version newer than this build's it advises a newer version of Farhelm. Where the cause may pass (R-WQRM7)
      it advises waiting and closing again. Otherwise it names a Delete only where, going by that tab alone, it would
      end the tab, says that Delete ends a running agent (or main shell) too, advises Restart first only where the
      session offers it, and never promises that Delete will succeed, since Delete also refuses over another record of
      the session that it cannot read (R-M9NRD). With neither to advise, it says at most that closing cannot end the
      terminal, never that nothing can: Restart with may still be available (R-0B625), and the Delete of a session in a
      sandbox or container may still end it (R-1P2ZG)."
    - If `close-and-delete-frozen-shell-tabs` is already in this stack's base, apply these changes to its version of the
      sentence.
13. **New rule: the tab number on the wire** (`crates/farhelm-proto/CONTRACT.md`, "Session fields"; PR 1). Routine.
    - _Current:_ no current rule.
    - _New summary:_ "`TabInfo.number` is a tab's stable number, optional and omitted when absent, so replies from older
      supervisors and older cached rows still decode without a protocol bump (R-GHG95, R-W8FW7); zero counts as absent,
      and no request names a tab by number."
    - _New detail:_ "Decoding accepts zero rather than failing, since one bad value would otherwise reject the whole
      session list. The supervisor and the app derive shown numbers through one shared function, so a Stop's notice
      names tabs as the strip does when both run the same version of it on the same tabs. Otherwise a name in the notice
      can differ from the strip's (accepted): an older helm ignores the field and numbers tabs by position, and a tab
      without a stored number is named from a list that may have changed. That costs only a word in a message, because
      Close and attach use the tab's ID."
    - `enforced_by`: the wire round-trip test and the shared numbering rule's test, both in
      `crates/farhelm-proto/src/lib.rs`.
    - Manifest: add `R-1TMAS` and the new `CONTRACT/terminal-tabs.md` rule to `implements_rules`.
14. **`R-2805S`** (`CONTRACT/keyboard-focus.md`; PR 1). Routine.
    - _Current summary:_ "Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the
      thing it is about is gone, a session's or group's sidebar menu or a host's menu would show different items or
      shift them within it, an anchored question's anchor goes, or the connection to the helm resets (Settings Save and
      configuration import exceptions in detail)."
    - _New summary:_ "Nothing closes a dialog, menu, popup list or confirmation it did not open, except when the thing
      it is about is gone, a session's or group's sidebar menu or a host's menu would show different items or shift them
      within it, an anchored question's anchor goes, the tab a close question names is renamed, or the connection to the
      helm resets (Settings Save and configuration import exceptions in detail)."
    - _Detail:_ "Two more things close a question the user has not answered." becomes "Three more things close a
      question the user has not answered.", and that paragraph ends with: "And a terminal tab's close question closes
      when the tab's shown name changes, so that the name it asked about never comes to mean another tab (R-MSEN9)."
    - `enforced_by` gains the test that replaces `a_close_question_closes_its_own_tab_after_the_strip_renumbers`.
15. **`R-GQ2XD`** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`; PR 1). Routine.
    - _Current summary:_ "An anchored question closes on a press outside it, its anchor and any menu opened over it,
      which nothing vetoes, when its subject is gone, and when its anchor goes. A press on its anchor does not close
      it."
    - _New summary:_ "An anchored question closes on a press outside it, its anchor and any menu opened over it, which
      nothing vetoes, when its subject is gone, when its anchor goes, and, for a terminal tab's close question, when the
      tab's shown name changes. A press on its anchor does not close it."
    - _Detail_, inserted before "It does not move to the middle of the window": "A terminal tab's close question also
      closes, unanswered, when the tab's shown name changes, although the tab and the anchor are still there (R-2805S)."
    - `enforced_by` gains the same test as item 14.

### Concern answers

- **Supervisor wire (`R-3BX7G`): yes.** An additive `TabInfo` field. Opened `crates/farhelm-proto/CONTRACT.md` and
  `CONTRACT/durability-and-upgrades.md`. The lead reviewer checked the trigger's other contracts and found no tab rule
  the field breaks.
- **Terminal and agent host wire (`R-6D400`): yes.** A new tag version inside the opaque tag; the host's own protocol
  does not change. Opened the hosts, `hosts/terminal`, `host_launch` and `host_handover` contracts and
  `crates/terminal-host`.
- **Release site and web (`R-RDJKN`): no.**
- **Persisted state (`R-ZM4W8`): yes.** Rows the helm caches gain an optional field. No schema change in either
  database. Opened both store contracts and `session_list/INTERNALS.md`.
- **Running sessions (`R-QMPWJ`): yes.** Tabs already running have no number and keep working. Opened
  `SHARED/running-sessions.md`.
- **Installer and updater (`R-C5698`): no.**
- **What survives a restart: yes.** Numbers do, through the tag.
- **CLI surface or what an agent sees: no contract change.** `farhelm agent stop` shows clearer words when a tab fails
  to close.
- **Outbound connection, credentials, trust, destructive action: yes, destructive action.** One added question and one
  safer withdrawal. No guard is weakened.
- **Per-harness or per-provider branch: no.**

## Release note

No release note needed.

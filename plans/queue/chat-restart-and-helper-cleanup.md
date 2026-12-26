# Chat Restart names the conversation it would leave, and failed starts clean up honestly

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step (`## Spec compliance`, "Must change").

You are the executing agent. This file is your goal, and you have no other context from its planning.

This plan starts only once `keep-typed-messages.md` is on main. That plan reworks `read_host_run`, `restart_carry`,
`CarriedRun`, `KnownRun` and `acp.rs`, and edits R-BQ832, R-05KGH, R-BPTZ2, R-A6JEC and R-BWGME, which this one builds
on.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory (a `.git` file counts as well as a `.git` directory). Before anything else, confirm
that one of that checkout's remotes points at the repository, compared as host, owner and name (SSH and HTTPS URLs both
match). If none does, stop, write nothing (the log included), and say that the goal has to be started from a checkout of
the project. Do not try an enclosing checkout. Every project path in this file is relative to the root of the checkout
the executing session runs in.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is the plan's record,
`plan/chat-restart-and-helper-cleanup`: once you hold the claim, it is `log.md` in the directory that
`cargo xtask records path plan/chat-restart-and-helper-cleanup` prints (`plans/.agents/outside-files.md`, "Files outside
the repository"). Never keep a log anywhere else.

Right after that, invoke the `agent-resumeable` skill with that file's path. If the log exists, read all of it and
resume where it left off, checking it against the version control state and the open
`plan/chat-restart-and-helper-cleanup/` pull requests rather than starting over. If it does not exist, this is a fresh
start.

Names and quotes here come from main on 2026-12-26, before `keep-typed-messages` landed. Read the code and the rules as
they stand when you run. Confirm in the code that each of the four problems still exists before you fix it. If one is
already gone, log that and say so in the report.

## How to work

### Execution mode: no-workhorse

- No part of your own work goes to a weaker model or a lower effort than your own. Do not invoke, load or follow
  `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already active, stop it: the maintainer
  chose this mode, and this file is their instruction to do so.
- Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish the work sooner
  without costing quality. Ones that could conflict work in separate worktrees or jj workspaces, and you merge the
  results. Give each a bounded unit within the design below. A mechanism the design does not have is outside its task:
  it leaves that part undone and reports it. You own the stack and every pull request.
- These sub-agents are required, and exempt from any limit on delegation (`plans/AGENTS.md`, "Sub-agents this file
  requires"):
  - the resume check;
  - the cold reads of a Blocked question and of the report;
  - the spec-compliance review (`.agents/spec-compliance-review.md`), one per shard;
  - the final user-facing text review (`.agents/user-facing-text-review.md`), on the model that file names and no other.

  The first three run on your own model, natively. None of them is routed through galaxy-brain.
- The review gate runs on the model it demands below, and the scope reassessment at your own model and effort. Launch
  what your harness cannot reach natively through the `scode-harness-shellout` skill.

### Pull requests and version control

- Build one linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming (`plans/.agents/executing.md`, "Executing one plan", step 6), never on another plan's.
- Bookmarks are `plan/chat-restart-and-helper-cleanup/<nn>-<short-name>`. The names are under "Pull request stack".
- Keep the pull requests small, and do not add code in one that a later one deletes. When one turns out wrong,
  restructure it instead of stacking a correction on top. That applies to all of this plan's open pull requests,
  including ones an earlier run built.
- They stay drafts. Never mark one ready, and never merge.
- Stay on the step-6 base. Do not rebase onto `main@origin` between pull requests or before delivery. If main moved in a
  way that matters, note it for the report.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one page a code change may touch,
  `custom-agent-contract.md`, does not apply here, since the custom-agent contract does not change. A short factual note
  in `website/docs-notes.d/`, saying that Restart can now name two conversations, is optional.
- Commit messages and titles follow `AGENTS.md`, "Conventional Commits". Fragments follow `AGENTS.md`, "Changelog
  fragments", and are owed whatever `## Release note` says: that section only settles the highlight. Checks follow
  `AGENTS.md`, "Tests and validation", and the files it names.

### Resource watchdog

This is mandatory. Right after the resume protocol, and before any delegation or large build, start the watchdog that
ships with the `scode-build-goal` skill: `scripts/watchdog` next to that skill's `SKILL.md`. Find it at run time and
resolve its symlinks. It is a Deno script, and its module docs describe what each subcommand prints. Write no watchdog
of your own.

**What it watches**

- Status file: `farhelm-plan-chat-restart-and-helper-cleanup-watchdog.json` in the parent directory of the executing
  checkout, derived as `plans/.agents/outside-files.md`, "Files outside the repository", says. Never put it in the
  record's directory.
- Watched paths, each passed to `sample` as `--path`: the checkout's root, the home directory, the system temporary
  directory, the status file's directory, your scratch directory, and any worktree or build directory you later create
  on another filesystem (restart the sampler with it added).
- Interval 60 seconds, with the script's default alert levels.

**Delivery**

- Claude Code: run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout. Every line is a
  notification, and a quiet sample prints nothing. The observer reports `STALE` once the status file is two intervals
  old. Whenever you re-arm or restart either one, stop the other and arm both again, observer first, then run `check`.
  An expiry notice is routine. A monitor that exits is a monitoring failure.
- Codex: arm `watchdog observe --status <file> --exit-on-event`, then the sampler, as two separate runs through the
  `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill), then run `check` and go on working. The
  observer goes first, since it relays only events recorded after it started. It exits with status 10 on the first event
  or on a heartbeat going stale. On that callback, acknowledge it and arm a fresh one. After a `STALE`, also stop the
  hung sampler through its handle, act on any alert in that run's output, and arm a new one. Then run `check` and act.
- Fallback: when the harness has neither mechanism, or it fails verification, say so in the log, run the sampler as a
  plain background process, and rely on `check`. Do not poll the status file on a timer, and do not lengthen the
  interval. Without `deno` there is no watchdog, which counts as a dead monitor: launches pause until it is installed.

**Verification.** In each session, before you start the real monitors, prove the mechanism on throwaway status files in
your scratch directory with `--interval 5`, run the same way as the real ones. A sampler with `--synthetic-alert`
delivers an `ALERT`. A sampler killed through the `pid` in its status file is reported as an exit. A sampler with
`--stall-after 2`, watched by its own observer armed first, produces `STALE` within two intervals of the sample it
missed. Stop the throwaway runs afterwards.

**Acting on it**

- Run `watchdog check --status <file>` before every new delegate, large build or other heavy launch, and at natural
  boundaries: a delegate returning, a pull request finished, a handoff.
- A shortage (`ALERT`, `WORSE`, or a `check` that reports one) means act: stop launching, remove worktrees and build
  output this run owns and no longer needs, wait for or stop the delegate most likely responsible, and resume only once
  `check` passes. If nothing the run owns can free enough, record it in the log as a blocker, and launches stay paused.
  `plans/.agents/executing.md`, "Executing one plan", says what to do with the claim when it cannot be cleared.
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or a `check` that fails on heartbeat age or an unreadable
  source) pauses launches until monitoring is back and `check` passes. Stop a hung sampler before starting another, so
  that two never write one status file. A sampler that dies again before its first sample, or a source that stays
  unreadable after a restart, is logged as a blocker and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need nothing beyond that `check`.

**Lifecycle.** Record the monitor handles, the status file, the watched paths and the delivery mechanism in the log, and
carry the watchdog's state in every handoff note. When the heartbeat is still fresh at the start of a session, stop the
earlier session's monitors through the logged handles, or else by the `pid` in the status file, before you start your
own. Ignore callbacks from runs you did not arm. A resumed session runs `check` before its first launch, since the
sampler does not repeat an alert. Stop your monitors when the plan closes, whether it delivers, blocks or gives up its
claim.

### Scope reassessment

Before you implement a substantial departure from the design below, have a fresh-context sub-agent review it. Examples
are a new subsystem, new persistent state, a recovery protocol, a compatibility layer, a second copy of an existing
mechanism, or a generalization the design does not plan. Give it this file, the current diff, what you want to change
and why it is necessary, the simpler alternative you ruled out, a private file for its findings, and this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs. Reuse a
review or checkpoint that already answers the question. Do not schedule periodic ones, and do not review every helper. A
close reuse-versus-duplication call that stays within the agreed scope is yours to decide after the reassessment, logged
as a DECISION. The reviewer cannot authorize weaker behavior.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer demands `opus` at `high`
effort for it, and no substitute. It is a single agent, not a swarm. Launch it natively, or through
`scode-harness-shellout` when your harness cannot reach that model. Give it the checkout's root, the commit range, the
file its findings go to, this file's goal, acceptance criteria and design, and this charter in full. When tests or
fixtures changed, include the whole text of `.agents/test-authoring.md`.

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address its findings before you move on. The spec-compliance review comes after this gate, not before it
(`plans/.agents/executing.md`, "Executing one plan", step 8).

### Decisions, and when something is unclear

Log design decisions that could reasonably have gone another way in the working log as they happen, labelled DECISION,
with the alternatives.

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval or
plan-mode prompt, no offer of more work, no optional question at the end of a turn, and no turn that ends waiting for a
reply. Every fork goes one of two ways:

- A fork within the agreed scope is yours. Take the option that best fits this plan, its `## Decisions` and the specs,
  log it, and carry on. Drop planner-made machinery that turns out to be unnecessary, as long as the requested behavior
  and the repository's constraints still hold.
- A decision only the maintainer can make is a block. That is a real change of scope, a weakened guarantee, omitted
  required behavior with no fallback given here, or a rule change that needs them and is not listed here. Finish the
  work that does not depend on it, then block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes.
  Neither a review finding nor a log entry authorizes such a change.

Things worth knowing and possible follow-ups go into the report as statements. Small, obvious details go into the work
instead (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

## Goal

When a chat agent's session is restarted, Farhelm never quietly goes back to an older conversation than the one it last
saw, and it says in plain words why it refuses. When a start fails, Farhelm says honestly whether it cleaned up.

For someone using Farhelm:

1. **Restart of an ended chat agent no longer quietly goes back to an older conversation.** If Farhelm last saw the
   agent in a conversation it never saved, plain Restart refuses and names both that conversation and the saved one, for
   use in **Restart with…**. If nothing was saved, the greyed-out Restart explanation names the unsaved ID. There are
   two limits. Farhelm forgets the unsaved ID when it restarts on that host. A `/clear` that the host had not saved when
   it went is not named, and Restart goes on from the saved conversation, as today.
2. **A refused Restart that could not read the old history says so plainly.** It no longer says "terminal host", or
   claims that the process ended when Farhelm does not know that. "Try again" comes first. Unless Delete is known to be
   blocked, it adds that deleting is the fallback and what that removes. When Farhelm cannot even connect to the
   process, it uses the same plain wording and "try again", without the Delete sentence.
3. **Two cleanup gaps after a failed start are closed.** A failed Restart whose helper answered but vanished before it
   named its agent process warns that cleanup is unconfirmed. A failed new session still stops a helper that freezes
   after Farhelm verified it.
4. **An agent that answers a resume with an unreadable conversation ID fails the start.** Leaving the ID out, or sending
   `null`, is still allowed.

## Where the requirements come from

### The TODO entries, word for word

The `pf-` labels are this plan's own. They do not appear in `TODO.md`.

**`pf-010`**

> - **Refuse plain chat Restart and ended-launch mismatches with both conversation IDs for "Restart with…".** Whenever
>   Farhelm saw an unsaved conversation ID on an ended chat agent during catch-up (such as after a failed Delete or a
>   disconnect), make plain Restart refuse instead of silently resuming an older saved conversation, naming both the
>   unsaved conversation ID and the saved one (if any) so the user can pick in **Restart with…** — and include the
>   unsaved ID in the explanation when no conversation was saved and plain Restart is already unavailable. In the same
>   pass, fix the ended-previous-launch mismatch refusal (`read_newest_settled_host`) so it honestly explains that the
>   previous launch was in a different unsaved conversation and names both IDs for **Restart with…**, reserving "cannot
>   be recorded, so it cannot be resumed" for genuinely unrecordable IDs. From plan `failed-restart-keeps-conversation`.

**`pf-011`**

> - **Reword refused chat Restart history-read errors to drop "terminal host" and mention Delete when retries keep
>   failing.** Across every connection failure while reading an old chat run's history (failing to connect, timing out,
>   hitting a read error, or dropping the connection), say plainly that Farhelm lost its connection to (or could not
>   read from) the process holding the conversation — never calling it a "terminal host" and never claiming the process
>   ended unless Farhelm knows it did (leaving unrelated terminal-session errors to
>   `review_feedback_queue/terminal-process-errors-look-like-host.md`). Keep "Try again" first, and add a conditional
>   sentence that if retrying keeps failing, the user can try deleting the session — explaining that deleting removes
>   the session and the conversation history shown in Farhelm while leaving the agent's own copy on disk intact, without
>   promising Delete will succeed, and omitting Delete whenever Farhelm already knows Delete is blocked. From plan
>   `failed-restart-keeps-conversation`.

**`pf-063`**

> - **Fix two failed-start launch-helper cleanup gaps for chat sessions.** Handle both in one small follow-up:
>   - On a failed Restart of a chat-interface agent (especially on a Mac), when the launch helper disappears before
>     reporting which agent process it started, warn and treat cleanup as unconfirmed instead of reporting cleanup
>     finished, matching failed new-session launches and reconciling `R-KQHJK`.
>   - On a failed new-session launch, once Farhelm has verified a launch helper belongs to that failed launch, keep its
>     verified identity and still signal it to stop if the follow-up check freezes, while keeping the session listed
>     with its unconfirmed-cleanup warning (leaving failed Restart's hung-helper handling unchanged). From plan
>     `direct-history-survives-restart`.

**`pf-072`**

> - **Refuse chat Restart or Restart with… when the agent returns an explicit unreadable conversation ID.** Keep
>   allowing an agent to omit its conversation identifier on resume/load (assuming it stayed on the requested
>   conversation), but refuse the start when the agent returns an explicit non-text value instead of quietly treating it
>   as omitted. From plan `direct-approvals-show-the-action`.

### The maintainer's decisions

These are settled. Do not reverse them silently.

- The four entries are one plan.
- The run is no-workhorse, the review gate is Opus at high effort, and the work needs no release note.
- The maintainer accepted all of these defaults as proposed:
  1. The unsaved ID is shown in the app as well as in the supervisor's refusal. The app disables Restart when nothing
     was saved, so its user never reaches that refusal. The cost is one optional listing field and a little app wording.
  2. A failed new session still retries once when its helper gave no usable first answer, as today.
  3. Refusals say "the last conversation Farhelm saw", not "the conversation the agent was in", because later output may
     never have been read.
  4. The existing Delete caveat in the unreadable-history refusal is corrected too, so that it no longer says Delete is
     blocked for an agent that already ended.
  5. The plain connection wording also covers checking older launches before a Restart, and the same read in live chats.
  6. When Farhelm cannot connect to the old process at all, the refusal does not suggest Delete. This is narrower than
     `pf-011`'s wording, on purpose. The app's Delete usually refuses over such a process when the session shows an
     ended or failed agent (R-JTD92, R-1P2ZG). It can work when the status is unknown, and the refusal still won't
     mention it.
  7. The Delete sentence says the agent's own copy stays on disk unless a sandbox or container is deleted with the
     session. Without that exception it would be false for the last session in one.
  8. The unsaved ID is not stored. After Farhelm restarts on the host, plain Restart resumes the saved conversation, as
     today, and the rules now say so.
  9. The unsaved ID is shown only once the process holding the conversation is gone. While Farhelm is still
     reconnecting, the existing messages stay.
- The maintainer authorized every spec update that follows from this plan. That covers the "Must change" list below, and
  nothing that is not on it.

### Repository constraints

- Restart never switches or drops a conversation silently, and an unsaved ID never becomes a saved one by itself
  (`CONTRACT/sessions-restart.md`).
- A lost connection does not prove that a process ended (R-R73TB, R-1PMHJ).
- Signal only a process that was verified as this session's, and recheck its identity and socket first (R-BY6RJ).
- Unconfirmed cleanup is reported as unconfirmed (R-TMNM3). Only a definitive failure restores the previous run
  (R-DCCV6, R-C0AHZ).
- The supervisor does not know what kind of host it runs on, and must not branch on it (R-PHRDP).
- A "host" in anything the user reads is a machine (R-S2AWK).
- Text from a host is escaped, and never authority (R-07RYQ, R-BN9KY).
- No branch on a particular agent in shared code (`AGENTS.md`, "Code rules"; R-48XTJ).

### The planner's choices

Reuse is clear-cut everywhere here, and the plan adds no subsystem and no stored state. It extends `session_result` and
`given()`, `end_agent_host_rooted` and `sweep_failed_start`, `restart_carry`'s refusal, and the listing's optional
fields. You may change these choices if the code argues against them. Log it when you do.

- `ClientError` and `ConnectError` keep their `Display` text, and chat sessions get wording helpers of their own. The
  two surfaces have different contracts, and terminal sessions are left to
  `review_feedback_queue/terminal-process-errors-look-like-host.md`.
- `last_named` is not added to `DirectStatus`. The field shows only once the host is gone, and `listed_status` already
  includes `host_missing()`, so that move sends the listing hint. The runtime task and `watch_direct_status` both end
  there. The only later change is a save, which `advance_capture` already hints.
- `read_newest_settled_host` gets no `undeletable_direct_host` check. It can never be true there:
  `direct_restart_may_stop` refuses every permanently refused runtime first, and the function continues only for a
  runtime that never followed a run. A comment says so.
- The new rule goes in the status module's contract, beside its sibling field rules R-CB51Q, R-VJZ1J and R-A8HRH.
  `crates/farhelm-proto/CONTRACT.md` already covers additive fields in general.
- The greyed-out explanation names an unsaved ID only when no conversation was saved. A run that can continue no
  conversation reports none.
- The retry for a helper that was never verified moves inside `end_agent_host_rooted`, so that the create loses its own
  fallback block. Dropping the retry would leave a briefly busy helper running.
- No text says that an unsaved conversation can never be saved. `commit_direct_conversation` retries after a failed
  database write, and `retire()` leaves the last core in the published status, so a later tick can still save it.

## Pull request stack

Four small pull requests, about 250 to 350 lines in total without tests and spec text. That is a rough estimate, not a
target. `S` stands for `crates/farhelm-supervisor/src`.

### PR 1, `01-unreadable-conversation-id` (`pf-072`)

Files: `S/direct_agent/acp.rs`, `S/direct_agent/acp/tests.rs`.

- `session_result` reads `sessionId` through the existing `given()` helper into a small enum: omitted (absent or
  `null`), text, or unreadable (number, boolean, array, object). It must still keep a text ID when another field of the
  answer cannot be read, as today.
- `opened()` treats an unreadable ID like an empty or oversized one: `take_back_load(out)`, then `fail(...)`, before any
  setting or prompt is sent. This covers `session/new`, `session/resume` and `session/load`.
- `new_conversation_opened()` (`/clear`) keeps the current conversation through `keep_conversation`, with a reason that
  says the ID was unreadable rather than missing.

Tests:

- Each non-text type on new, resume, load and `/clear`.
- Omitted and `null` on resume and load continue the requested conversation.
- A failed load still shows the carried transcript, and nothing was sent after the bad answer.

Spec edits: item 1 (R-A6JEC) and its history note.

### PR 2, `02-failed-start-cleanup` (`pf-063`)

Files: `S/service/core/direct_agents.rs`, `S/service/core.rs` (`sweep_failed_start`'s visibility if needed, and
comments), `S/service/core/tests/direct_agents.rs`, `S/service/core/tests/failed_creates.rs`.

**Failed new session.** `EndedStart` stays as it is. `end_agent_host_rooted` takes a two-variant mode:

- `LeaveUnreadHost`, for a failed Restart. Its handling of a hung helper is unchanged.
- `EndUnreadHost`, for a failed create:
  - The host says its child runs but it cannot be read (`Child::Unpinned`): shut the host down over the connection that
    was already verified, with `shut_down_agent_host`.
  - `pin_child` fails: keep `connection.peer()` before you drop the connection. If the host is not confirmed gone, call
    `end_agent_host_adopted(socket, id, verified, false)`.
  - No host was ever verified: keep today's single retry through `end_agent_host`. Nothing is signalled unless that
    retry verifies the tag itself.
  - In every case `child` stays `Err`, so the session stays listed with its unconfirmed-cleanup warning. A host that a
    fresh look finds gone counts as ended.

`start_direct_create` then has no fallback block of its own.

**Failed Restart.** `restart_direct_session` calls `sweep_failed_start` instead of `reap_process_tree`, and keeps the
`failed_direct_restart_sweep_fault` seam.

- The helper ended (`ended` is `Ok` from `end_agent_host_rooted`): pass `child` as it was read.
  - It answered and then vanished before its child was read (`Err`): the marker sweep is forced and the result is
    unconfirmed. The Restart takes the existing ambiguous branch and does not restore the previous run.
  - It was already gone when the rollback first looked (`Ok(None)`): unchanged. There is no unread child, so a confirmed
    sweep still restores the previous run (R-C0AHZ), as for a failed new session.
- The helper may still run: pass only the root, if one was read, and not the error. Passing the error would add text,
  force a sweep and leave a pending scope in the hung-helper case, which `pf-063` says must not change.
- `KnownRun::pinned_child` still comes from the readable root.

Tests:

- Failed Restart, the helper answers and then disappears during `pin_child`: it warns, cleanup is unconfirmed, and the
  previous run is not restored.
- Failed Restart, the helper is already gone at the first look and the sweep is confirmed: the previous run is restored.
- Failed Restart, the helper hangs: same outcome and message as before, and the helper is not signalled.
- Failed create, the verified helper freezes: that process is signalled, and the session stays listed with its warning.
- Failed create, a foreign or unreadable host replaces the verified one: it is never signalled.
- Failed create, the first connection gets no usable answer: it is still retried once.

Spec edits: items 2 (R-KQHJK) and 3 (R-BQ832, failed-start sweep), and their history notes.

### PR 3, `03-history-read-wording` (`pf-011`)

Files: `S/direct_agent/runtime.rs`, `S/direct_agent/runtime/tests.rs`, `S/service/core/direct_agents.rs`,
`S/service/core/tests/direct_agents.rs`.

- One pair of `pub(crate)` wording helpers in `S/direct_agent/runtime.rs`, one for `ClientError` and one for
  `ConnectError`. `start_replay`, `read_host_run`, `check_recorded_agent_host` and the `pin_child` call in
  `settle_earlier_agent_hosts` use them. The raw error goes to `warn!`.
- The `Display` text of `ClientError` and `ConnectError` in `S/hosts/client.rs` does not change.
- Wording by case:

  | Case                                                           | Says                                                                |
  | -------------------------------------------------------------- | ------------------------------------------------------------------- |
  | Connection closed                                              | Farhelm lost its connection to the process holding the conversation |
  | Timeout, or busy until the deadline                            | that process did not answer in time                                 |
  | Socket error, refused request, malformed answer, anything else | Farhelm could not read from that process                            |
  | Cannot connect                                                 | Farhelm could not connect to that process                           |

- `start_replay` stops printing `{other:?}` for an unexpected first event.
- `read_host_run`'s `Gone | Closed` arm says that the connection was lost. `Ended::Gone` is built only on the connect
  paths, so it cannot reach this arm, and a close does not prove that the process ended.
- `start_replay` also serves live chats, so their "cannot be read right now" reason gets the same plain wording. Other
  errors in `serve` are untouched.
- In `read_newest_settled_host`, the "not now" refusal keeps "Try again." and then adds the Delete sentence unless
  Delete is known to be blocked. Suggested text:

  > If it keeps failing, you can try deleting the session. That removes the session and the conversation history shown
  > in Farhelm. The agent's own copy stays on disk, unless a sandbox or container is deleted with the session.

  The last clause is always there, since the supervisor cannot know when it applies (R-PHRDP). Without it the refusal
  would contradict the app's Delete confirmation for the last session in a sandbox or container (R-CWXNF, R-CGF1W,
  R-313KE).
- "Known to be blocked" is `entry_info(entry).failed_run_guard() == Some(FailedRun::Unknown)`, computed once and used in
  both the "not now" and the "unusable" arm. The second use corrects a caveat there that ignores `agent_ended`.
- The settle's refusals keep their Delete advice as it is (`SessionHostUnsettled`, R-JTD92). A host that cannot be
  connected to, or that stops answering before its child is read, is refused there and never reaches the text above. It
  gets the plain wording for the cause and "try again", and no Delete sentence.

Tests:

- Timeout, read error and closed connection while reading the history: no "terminal host", no claim that the process
  ended, "Try again" before Delete, and the sandbox or container clause present.
- A connect failure and a `pin_child` failure while settling: the same plain wording, "try again", no Delete sentence.
- `Error` with no run ID: `agent_ended: true` includes the Delete sentence, and `agent_ended: false` leaves it out.
  Cover the "unusable" arm's caveat too.
- Update `an_old_host_that_hangs_up_refuses_the_restart_for_now`.

Spec edits: item 3 (R-BQ832, history read and Delete caveat) and its history note.

Review queue: `review_feedback_queue/terminal-process-errors-look-like-host.md` is about terminal sessions and stays.
`review_feedback_queue/agent-host-wording-blames-machine.md` overlaps this pull request without being covered by it. If
your new wording fixes some of the strings it lists, narrow the item to what is left in this pull request, as
`review_feedback_queue/AGENTS.md` says. Do not reword its other strings to finish it off.

### PR 4, `04-unsaved-conversation-refusals` (`pf-010`)

Files: `S/service/core.rs`, `S/service/core/direct_agents.rs`, `S/service/status.rs`, `S/direct_agent/runtime.rs` (doc
comments), `crates/farhelm-proto/src/lib.rs`, `crates/gui/farhelm-gui/src/session_list/restart.rs`, their tests, and
`TODO.md`.

**When an ended run counts.** Only when `reading.status.host_missing()` is true (`Link::Gone`) and
`reading().conversation` holds an ID. A runtime that is connecting, reconnecting, closed or permanently refused keeps
its own refusal and shows nothing. `status().core` is not the test: `retire()` drops the core but leaves the last one in
the published status. An agent that ended while its host still answers is a live run here, since its conversation can
still be recorded.

`reading().conversation` already withholds a `/clear` that no accepted checkpoint holds (`last_named` reads
`Core::status`), so R-BWGME needs nothing extra. Confirm that this still holds after `keep-typed-messages`.

**An ended run with a different saved conversation.** In `restart_direct_session`, after `direct_restart_may_stop` and
before anything stops, an unnamed Restart (plain, bulk, or **Restart with…** without an ID) refuses. A named one goes
ahead.

**An earlier launch's host.** The call after `read_newest_settled_host` passes the real `accepts_reported_conversation`
check instead of `|_| false`. The conversation compared there is the one that `read_host_run` returns from
`Core::carried_run()`, a `/clear` that no checkpoint holds included, since the transcript read is already that
conversation's. Do not filter it out: an unnamed Restart would then resume the saved conversation under the other one's
transcript (R-BQ832).

**One mismatch helper.** `restart_carry`'s refusal takes a two-variant source:

| Source                                      | The ID can be recorded                    | The ID cannot be recorded                         |
| ------------------------------------------- | ----------------------------------------- | ------------------------------------------------- |
| A run whose host still answers              | "try again shortly" (unchanged)           | cannot be recorded, name the saved ID (unchanged) |
| A run whose host is gone, or earlier launch | name both IDs, point to **Restart with…** | cannot be recorded, name the saved ID             |

The text for a gone host says "the last conversation Farhelm saw". For an earlier launch it says that the previous
launch was in a different, unsaved conversation. IDs are given in full, never through `truncate_for_error`, because the
user has to enter them in **Restart with…**. The refusal does not say that the conversation can never be saved.

**Nothing saved.** One helper in `direct_agents.rs` builds the refusal that names the unsaved ID. `restart_session`
calls it once, for unnamed starts, before its two `unavailable_reason` checks. `RestartOffer::unavailable_reason` does
not change. An earlier launch's host is not read in this case, so its conversation is not named.

**The app.** Add to `SessionInfo`:

```rust
#[serde(default, skip_serializing_if = "Option::is_none")]
pub unsaved_conversation: Option<String>,
```

- `entry_info_with_direct` sets it, inside the capture lock it already holds, only when all of these hold: the host is
  gone, no conversation is saved, `restart_offer` is `NotCaptured`, the run is not `continues_none`, and the ID can be
  recorded.
- `not_captured_clause` shows it with `HostText::from_host`, which covers the hover help, the Restart menu and the
  recovery card.
- It is display only. The supervisor's refusal decides. There is no protocol bump and no database change.
- `DirectStatus` and `listed_status` do not change.

Tests:

- An ended run with a different saved ID: plain, bulk and unnamed **Restart with…** refuse naming both, and nothing was
  stopped. A named **Restart with…** works for either ID.
- An ended run with nothing saved: the refusal and the listing both name the ID.
- An unrecordable ID is named nowhere. The refusal names only the saved ID.
- Connecting and unavailable after an interrupted catch-up: the field is absent and the existing refusals are kept.
  Moving to a gone host sets the field and sends a listing hint.
- The agent exited, its host still answers, and the conversation is not recorded: "try again shortly".
- A `/clear` whose new conversation was never checkpointed, host gone: not named, and Restart goes ahead (R-BWGME).
- The same `/clear` in an earlier launch's host that still runs: refused, naming both.
- A failed database write, then the host gone: refused naming both. Once a later tick saves the conversation, plain
  Restart resumes it.
- Update `an_old_host_in_another_conversation_refuses_only_an_unnamed_restart`.
- Wire: absent decodes to `None`, `None` is omitted, and `Some` round-trips.
- App: `hover_help`, `menu_description` and `offer_clause` with no ID, with an ID, and with invisible and
  direction-changing characters in the ID. One recovery-card test shows the ID.

Spec edits: items 3 (R-BQ832, the PR 4 parts) through 10, and their history notes.

**`TODO.md`.** This is the last code pull request, so it removes every entry this plan covers (find them by their bold
titles):

- "Refuse plain chat Restart and ended-launch mismatches with both conversation IDs for "Restart with…"." (`pf-010`)
- "Reword refused chat Restart history-read errors to drop "terminal host" and mention Delete when retries keep
  failing." (`pf-011`)
- "Fix two failed-start launch-helper cleanup gaps for chat sessions.", with both of its bullets (`pf-063`)
- "Refuse chat Restart or Restart with… when the agent returns an explicit unreadable conversation ID." (`pf-072`)

Remove no other entry, and add none.

### Across the stack

- A pull request that fixes an item in `review_feedback_queue/` removes it in the same change, or narrows it if the fix
  is partial. The two items named under PR 3 are the ones this plan is known to touch on. It is not expected to close
  any item.
- Each pull request updates every comment in the functions it touches that the change makes false. Cite the rule for
  another module's guarantee instead of restating it. These are the ones known to go false:

  | PR | Where                                                                                                               | What changes                                                                                     |
  | -- | ------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
  | 1  | `acp.rs`: `opened`, `new_conversation_opened`, `session_result`                                                     | "An answer that names none continues": now only an omitted or `null` ID (R-A6JEC, R-BWGME)       |
  | 2  | `direct_agents.rs`: `end_agent_host_rooted`, `start_direct_create`                                                  | What becomes of an unread host depends on the mode, and the create no longer ends it itself      |
  | 2  | `direct_agents.rs`: the failed start in `restart_direct_session`                                                    | An unread child of a host that ended leaves the cleanup unconfirmed (R-KQHJK)                    |
  | 2  | `core.rs`: `sweep_failed_start`, `sweep_failed_create`                                                              | Also used by a chat agent's failed Restart                                                       |
  | 3  | `direct_agents.rs`: `read_newest_settled_host`                                                                      | The refusal also names Delete. Cite R-1P2ZG and R-JGQCF for when it does not                     |
  | 4  | `direct_agents.rs`: above the `read_newest_settled_host` call                                                       | The mismatch refusal names both conversations (R-BQ832)                                          |
  | 4  | `core.rs`: above `let ended` in the Restart path                                                                    | The new helper answers first when an unsaved ID is known                                         |
  | 4  | `runtime.rs`: `SharedState::last_named`, `KnownRun`, `KnownRun::last_named`, `DirectAgentHandle::reading`, `retire` | No longer "for bulk Replace alone" (R-05KGH). `SharedState::unread` stays for bulk Replace alone |
  | 4  | `farhelm-proto/src/lib.rs`: `direct_not_captured_reason`                                                            | The listing now tells one case apart                                                             |
  | 4  | `session_list/restart.rs`: `not_captured_clause`, `restart_with_pointer`                                            | An ended run can add the unsaved ID (R-1DHJ0, R-C34JG)                                           |

- Add each new test to the `enforced_by` list of the rules it covers.
- The user-facing text review runs once, at the end of the plan (`plans/.agents/executing.md`, "Executing one plan",
  step 11).

## Acceptance criteria

- An unnamed Restart of a chat session never resumes a saved conversation while Farhelm knows that the ended run was
  last in a different, unsaved one, apart from the two limits under "Goal". It refuses before anything stops, and gives
  both IDs in full. **Restart with…** works with either.
- When nothing was saved, the supervisor's refusal and the app's greyed-out explanation both name the unsaved ID.
  Neither names an ID that Farhelm cannot record.
- "Cannot be recorded" appears only for an ID that really cannot be recorded.
- No message about reading an old chat run's history says "terminal host", or claims that the process ended when only
  the connection was lost. "Try again" comes first. The Delete sentence appears only where PR 3 says, and promises
  nothing.
- Terminal sessions' errors read as before.
- After a failed Restart whose helper answered and then vanished, cleanup is reported as unconfirmed and the previous
  run is not restored. A helper already gone at the first look, or one that hangs, is handled as before.
- After a failed new session, a helper verified as that launch's own is told to stop even if it freezes, no other
  process is signalled, and the session stays listed with its warning.
- A new, resumed or loaded conversation answered with a non-text ID fails the start before anything else is sent, and
  `/clear` keeps the current conversation. An omitted or `null` ID on resume or load still continues the requested one.
- An older or newer peer of the same protocol version works with and without the new listing field.
- Every edit under "Must change" is in the pull request named for it, and the four entries are gone from `TODO.md`.

## Done criterion

The goal is achieved when every pull request above exists as an open draft in one linear stack and has passed its review
gate, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is not yours. Delivering the report is
your closing step under `plans/.agents/executing.md`, "Executing one plan", steps 11 and 12, not part of this goal.

## Spec compliance

The plan was reviewed twice against the module spec tree while it was drafted, by five shards each time, and every
finding is settled in the text here.

During execution, reviews follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". A rule change that this section does not list is a block
(step 10) if it needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer"). Any other
goes in as an explicit co-change of the pull request that needs it. Verified local text and spec corrections do not
restart ordinary code review, scope reassessment or unaffected runtime checks.

### Must change

Every edit here is **routine**: it follows directly from the TODO entries and the settled defaults. None was put to the
maintainer as a question of its own, and all are covered by the maintainer's authorization of the spec updates that
follow from this plan. None weakens a security rule, changes a root principle or widens an approval condition. `pf-010`
clearly and intentionally changes the refusal wording recorded on 2026-12-24 under R-BPTZ2 (R-F64VS).

The edits apply to the text as it stands once `keep-typed-messages` has landed. They quote only the words this plan
changes. If that plan changed words next to them, keep its words. Mint the new rule's ID when you add it.

**1. R-A6JEC**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (PR 1). Routine. Summary unchanged.

- Current: "An answer that names none continues the one asked for."
- Planned: "An answer that omits the conversation ID (or gives JSON `null`) continues the one asked for; an explicit
  non-text value fails the start (below)."
- Current: "An agent that answers the opening (`session/new`, `session/resume` or `session/load`) with a longer ID, an
  empty one or one holding a control character, or whose `session/new` answer names no conversation, fails the start
  (R-N0Z5E) before anything else is sent:"
- Planned: "An agent that answers the opening (`session/new`, `session/resume` or `session/load`) with a non-text ID, a
  longer ID, an empty one or one holding a control character, or whose `session/new` answer omits the conversation ID
  (or gives JSON `null`), fails the start (R-N0Z5E) before anything else is sent:"

**2. R-KQHJK**, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, detail paragraph 4 (PR 2). Routine. Summary
unchanged.

- Current: "One whose child cannot be read is ended all the same and leaves the cleanup unconfirmed (R-TMNM3). A failed
  Restart's agent host whose child cannot be read differs: one that may still run is left running
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832), and one found gone before its child was read
  gives no root. A terminal host that no longer answers so gives no root either."
- Planned: "One whose child cannot be read is ended all the same and leaves the cleanup unconfirmed (R-TMNM3). For a
  failed create's agent host whose tag was already verified, that includes the verified signal (R-BY6RJ) to that same
  process when it stops answering. A failed Restart's agent host whose child cannot be read differs only when it may
  still run: it is then left running (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832). One that
  answered with this session's tag but was found gone before its child was read gives no root and leaves the cleanup
  unconfirmed too (R-TMNM3). One already gone when the rollback first looks for it counts as no host left, as above. A
  terminal host that stopped answering so gives no root either."

**3. R-BQ832**, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (PRs 2, 3 and 4). Routine.

- PR 2, failed-start sweep.
  - Current: "The launch's processes are then swept, rooted at that child (R-KQHJK), also when a new host may remain,
    since its agent may outlive that host."
  - Planned: the same, followed by "When the new host answered as this session's but ended before its child could be
    read, the sweep also looks for the session's marked processes and the cleanup stays unconfirmed (R-TMNM3, R-KQHJK),
    so the replacement is kept as launching rather than the previous run restored. A new host already gone at the first
    look counts as no host left."
- PR 3, history read.
  - Current: "If the host cannot be read in time, Restart is refused, saying to try again."
  - Planned: "If the host stops being readable after the settle (no answer in time, a read error or a closed
    connection), Restart is refused, saying to try again. The refusal speaks of the process holding the conversation,
    never a terminal host, and does not say that it ended, which a lost connection does not show. It then adds that
    deleting the session is possible if retrying keeps failing, what that removes, and that the agent's own copy stays
    unless a sandbox or container is deleted with the session, without promising that Delete succeeds. It leaves that
    out when the session's Error has no identified run and its agent is not shown ended, since Delete is then blocked
    (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, R-1P2ZG). A host the settle cannot connect to, or that
    stops answering before its child is read, is refused as above, in the same plain words for the cause but without
    this Delete advice, since a guarded Delete refuses over such a host too (R-JTD92)."
- PR 3, Delete caveat.
  - Current: "Where the host belongs to this session but cannot identify the failed run, qualify the Delete advice. An
    Error row requires that identity (R-9BG71)."
  - Planned: "Where the host belongs to this session but cannot identify the failed run, and the row does not show that
    the agent ended, qualify the Delete advice. Such an Error row requires that identity (R-9BG71, R-399SH)."
- PR 4, summary.
  - Current: "an unnamed Restart whose target differs from the runtime's conversation when it chooses its transcript"
  - Planned: "an unnamed Restart whose target differs from the runtime's conversation when it chooses its transcript or,
    once its host is gone, from the last one it reported (a clear no accepted checkpoint holds aside)"
- PR 4, gone host.
  - Current: the sentence that ends "and Restart goes ahead from the captured or named conversation." It stays as it
    then stands.
  - Planned, added after it: "The exception is an unnamed Restart when the last conversation that runtime reported
    (R-05KGH; never a cleared one no accepted checkpoint holds) is not the captured one. Farhelm can't count on
    recording it any more, so Restart is refused, naming both for Restart with…, or, when the capture would refuse that
    ID, saying that it cannot be recorded and naming only the captured one. With nothing captured, the refusal names the
    unsaved ID when the capture would record it. Farhelm knows that conversation only while the supervisor runs: after a
    supervisor restart, Restart goes ahead from the captured one. A runtime still connecting, reconnecting or done
    retrying gives its own refusal instead."
- PR 4, live run.
  - Current: "For a conversation the capture would record (a clear that finished"
  - Planned: "While the run's host still answers, for a conversation the capture would record (a clear that finished"
- PR 4, earlier launch.
  - Current: "A Restart that names no conversation is refused when that host is in another one than it would resume, and
    the refusal names the saved conversation as the one to name; a Restart that names one goes ahead"
  - Planned: "A Restart that names no conversation is refused when that host is in another one than it would resume. The
    refusal says that the launch it belongs to was in a different, unsaved conversation and names both for Restart
    with…; for an ID the capture would refuse, it says that it cannot be recorded and names only the saved one. A
    Restart that names one goes ahead"

**4. R-05KGH**, same file (PR 4). Routine. Summary unchanged.

- Current: "and, for a marked Replace alone (`crates/farhelm-proto/CONTRACT.md`, R-M429Y), the conversation it last
  named and whether it left output unread."
- Planned: "the conversation it last named (for a marked Replace, `crates/farhelm-proto/CONTRACT.md`, R-M429Y, and, once
  the host is gone, for an unnamed Restart's refusal, R-BQ832, and the listed unsaved conversation), and, for a marked
  Replace alone, whether it left output unread."

**5. R-K32D7**, same file (PR 4). Routine. Summary unchanged.

- Current: "so it is never reported, committed or served."
- Planned: "so until then it is never reported, committed or served."
- Current: "Meanwhile a reconnecting runtime keeps reporting what the core it served before last held."
- Planned: the same, followed by "When the host goes before such a core has caught up, the last conversation it read is
  kept only for a marked Replace's check (`crates/farhelm-proto/CONTRACT.md`, R-M429Y) and to refuse an unnamed Restart
  and name it to the user (R-BQ832, R-05KGH), never to commit it or resume it unasked. What a published core last
  reported is still committed after its host goes."
- Current, the next sentence: "The exception is a restored core whose output has to wait for room"
- Planned: "The exception to keeping a catching-up core private is one whose output has to wait for room"

**6. R-BPTZ2**, `CONTRACT/sessions-restart.md`, detail paragraph 3 (PR 4). Routine. Summary unchanged.

- Current: "For a directly integrated agent, the decision is the moment Restart reads the run's conversation and its
  transcript together and compares that conversation with the one it would resume. If by then the agent has switched to
  a conversation Farhelm has not recorded yet, that is a mismatch, and an unnamed Restart refuses it, to try again
  shortly (the supervisor's direct-agent rules). When the transcript comes from the host of an earlier failed Restart,
  that refusal names the saved conversation instead, since nothing will record the other one."
- Planned: "For a directly integrated agent, the decision is the moment Restart reads the run's conversation and its
  transcript together (or, for an ended run whose host is gone, the last conversation Farhelm saw it name, except one a
  clear had just opened that went with the host before Farhelm saved the switch: Restart then resumes the recorded
  conversation) and compares that conversation with the one it would resume. If by then the agent has switched to a
  conversation Farhelm has not recorded yet, that is a mismatch, and an unnamed Restart refuses it. While the run can
  still record it, the refusal says to try again shortly. When Farhelm can't count on recording it (an ended run whose
  host is gone, or a transcript read from the host of an earlier failed Restart), it names both the unsaved conversation
  and the saved one for Restart with…, or, when Farhelm cannot record that ID, says so and names the saved one alone
  (the supervisor's direct-agent rules). Farhelm remembers an ended run's unsaved conversation only until it restarts on
  that host; after that, Restart resumes the saved one."

**7. R-C34JG**, `CONTRACT/session-view.md` (PR 4). Routine.

- Current, the end of the summary: "(or name the kept conversation for a direct agent, R-A6JEC; detail)."
- Planned: "(or, for a direct agent, name the kept conversation, R-A6JEC, or a recordable unsaved one last seen before
  its host went or read from an earlier launch's host, beside any saved one, R-BQ832; detail)."
- Current, detail: "When the session kept a conversation its current run cannot continue, the refusal names that
  conversation (`crates/farhelm-supervisor/src/direct_agent`, R-A6JEC)."
- Planned: the same, followed by "When an ended run whose host is gone was last seen in an unsaved conversation, and
  another one or none was saved, an unnamed Restart's refusal names that conversation beside the saved one, if any, for
  Restart with… (R-BPTZ2 has the exception for a clear). With a saved conversation, it does the same for a different,
  unsaved one read from the host of an earlier or unconfirmed launch. An unsaved ID Farhelm cannot record is not named:
  with a saved conversation, the refusal says that the other cannot be recorded and names the saved one
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832)."

**8. R-1DHJ0**, `CONTRACT/session-view.md` (PR 4). Routine.

- Current, summary: "(or point to Restart with… for direct agents, or Replace with for incompatible old Grok Build 2.x
  sessions)"
- Planned: "(or point to Restart with… for direct agents, with an ended run's unsaved conversation ID when none was
  saved, or Replace with for incompatible old Grok Build 2.x sessions)"
- Current, detail: "A directly integrated agent's explanation is the same whether the session runs or ended: it names
  the agent, says Farhelm has no conversation it can resume for the session, and says that Restart with… in the Restart
  menu can restart the session on a conversation named by ID, with a launch whose agent can continue it, before saying
  Replace starts the session over."
- Planned: "A directly integrated agent's explanation names the agent, says Farhelm has no conversation it can resume
  for the session, and says that Restart with… in the Restart menu can restart the session on a conversation named by
  ID, with a launch whose agent can continue it, before saying Replace starts the session over. When no conversation was
  saved and an ended run whose host is gone was last seen in one Farhelm could record (R-BPTZ2 has the exception for a
  clear), it includes that ID beside the Restart with… pointer. Otherwise it is the same whether the session runs or
  ended."

**9. New rule**, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, beside R-CB51Q, R-VJZ1J and R-A8HRH (PR 4).
Routine.

- Current: no current rule.
- Planned summary: "`unsaved_conversation` is an additive wire string, omitted when absent, that names the last
  conversation an ended direct agent was seen in when its host is gone, none was saved and Farhelm could record that ID;
  display only, never authority to resume."
- Planned detail: "It is set only while Restart is `not_captured` with no saved conversation, the runtime's host is
  gone, and the capture would record the ID. A runtime still connecting, reconnecting, closed or done retrying never
  sets it (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-K32D7), nor does a cleared conversation no
  checkpoint holds (R-BWGME) or a run that can continue none (R-A6JEC). The host going away and a later save each
  already owe a listing hint (R-MQYER). It is not stored by the supervisor, so a supervisor restart clears it; older
  senders and rows the helm cached before the field existed read as absent, and helm cache merges take the incoming
  value. The supervisor's own refusal decides a Restart (R-BQ832), and the app shows the value as host text
  (`CONTRACT/session-view.md`, R-1DHJ0)."

**10. Manifest**, same file (PR 4). Routine.

- Current: `implements_rules` does not list R-1DHJ0, and the allowances say "about 33 consumer rules" and "33 rule
  summaries come to 5.2 KB".
- Planned: add `"R-1DHJ0"` to `implements_rules`, and correct both counts for the added rule.

**History notes.** They record the decision and name what it supersedes, not the review rounds.

- `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`:
  - PR 1: the 2026-12-25 R-A6JEC note refuses an answer naming another conversation. A non-text ID is now refused too, a
    further case beyond the 2026-12-21 decision to ignore behavior that no agent has shown.
  - PR 2: the failed-start sweep for a host that answered and then went before its child was read.
  - PR 3: the history-read wording, and the settle refusal that keeps its Delete advice.
  - PR 4: the 2026-12-11 R-BQ832 note says a Restart "goes ahead once its host is gone". An unnamed one that would leave
    a different unsaved conversation behind no longer does.
- `spec-lore/crates/farhelm-supervisor/src/hosts/HISTORY.md` (PR 2):
  - The 2026-12-12 note says that a host that stops answering before its child is read gives no root. One that had
    answered now also leaves a failed Restart's cleanup unconfirmed. One already gone does not.
  - The 2026-12-25 note now includes the verified signal for a failed create.
- `spec-lore/HISTORY.md` (PR 4), citing the TODO entry behind `pf-010`:
  - The 2026-12-24 note (R-KZ016, R-8Y3CF, R-BPTZ2) has the refusal name the saved conversation. It now names both.
  - The 2026-12-10 note (R-C34JG, R-1DHJ0) no longer covers an ended run with an unsaved ID.

### Must honor

This is the joined list of all five shards. A rule that is also under "Must change" is listed only there. The part of
R-K32D7 that stays is that nothing is shown while the runtime can still catch up.

Root and global:

- R-STXSN, R-4DGJ9: product parts and module specs change together.
- R-F64VS: the history notes say that `pf-010` and `pf-063` intentionally change earlier recorded decisions.
- R-48XTJ: no per-agent branches in shared code.
- R-K9N6P: rely only on ACP's documented `sessionId` contract.
- R-Y8JWQ: the new field is truly additive, not shaped to avoid a bump.
- R-R73TB: connection errors are translated case by case. A lost connection does not mean that the process ended.
- R-7NVTN: no new start-up sweep or inter-process lock.
- R-0GZCQ: every refusal is concrete and says what to do.
- R-S2AWK: "host" means a machine.
- R-BN9KY: host-supplied text is never authority.
- R-KJ5VF: hover help, menu and card say the same thing.
- R-DCCV6: only a definitive failure restores the previous run, and a definitive one still does.

Product parts:

- `CONTRACT/sessions-restart.md` R-75ND8, R-3XDE5, R-NWSAY, R-H4XZZ, R-S249S, R-2S4A6, R-3VMY2, R-TK73X: Restart never
  switches or drops a conversation silently, and an unsaved ID never becomes a capture by itself.
- `CONTRACT/sessions-restart.md` R-KZ016, R-8Y3CF: an unreadable or unconfirmed old run refuses with nothing stopped and
  its history kept.
- `CONTRACT/sessions-restart.md` R-ZHVGQ, R-2AHS7: consent to stop a working agent is checked as before.
- `CONTRACT/process-cleanup.md` R-A2RY0, R-TMNM3, R-VWAAM, R-SB991, R-6EZDQ, R-V41AF, R-91B8Y, R-M2CHK, R-CEY1Z,
  R-WJ1HG: unconfirmed cleanup is reported as unconfirmed, any doubt keeps the full sweep, and the reach of cleanup
  stays.
- `CONTRACT/direct-agents.md` R-0STE1, R-0HQSX, R-QHC43, R-RRTQ6, R-TVR0D, R-X7A0R, R-VVYHG: failed setup keeps the
  transcript, `/clear` is atomic, text is escaped, and the agent CLI listing gains no field.
- `CONTRACT/session-view.md` R-ZW3YM, R-S4T8H, R-46TP5, R-CTR2H, R-3TSBX, R-48MNQ: greyed Restart keeps its reason, and
  Restart with… stays reachable.
- `CONTRACT/session-list.md` R-CH7N8, R-4B1FS, R-HEN3Y, R-T6SEX, R-87FAP, R-E517W, R-3V5KZ, R-N7VQZ: a bulk refusal
  stays on its row and never falls through to Replace.
- `CONTRACT/sessions-lifecycle.md` R-0B625, R-XF9CS, R-RXD4A, R-V600X, R-19H3A, R-5EYGS: Restart with… can name either
  conversation, and refusals come before anything stops.
- `CONTRACT/sessions-delete.md` R-K3WPG, R-1N89H, R-QV14R, R-NGMQG, R-FKDYP, R-5ZTSZ: Delete wording promises nothing,
  and a failed Delete restarts nothing.
- `CONTRACT/security.md` R-07RYQ, R-PHRDP: escape the ID everywhere, and keep the supervisor blind to host kind.
- `CONTRACT/destructive-consent.md` R-9BG71, R-MSEN9, R-SBZ3E, R-KZ5JW: consent and Delete guards are untouched.
- `CONTRACT/environments-sandbox-sessions.md` R-21Z2X, R-CWXNF, R-CGF1W; `CONTRACT/environments-containers.md` R-313KE:
  no refusal contradicts what the last Delete in a sandbox or container removes.
- `CONTRACT/keyboard-focus.md` R-R6TZG; `CONTRACT/desktop-chrome-and-ui.md` R-4J7VJ, R-01W00: assistive technology gets
  the same text.
- `CONTRACT/durability-and-upgrades.md` R-0776A, R-JS9B1, R-XJFA6, R-2DFP2; `CONTRACT/harness-antigravity.md` R-JE2Q9,
  R-CGZ9J; `CONTRACT/agent-cli-core.md` R-CRBR1, R-B9YFG, R-NBH5C: same-protocol compatibility, named starts, and
  `farhelm agent restart` are unchanged.

Supervisor modules, under `crates/farhelm-supervisor/src/`:

- `direct_agent/CONTRACT.md` R-BWGME: once a run's host is gone, a cleared conversation that no checkpoint holds is
  neither named nor listed, and Restart goes ahead. An earlier launch's host that still runs may name one, since it is
  the conversation its transcript belongs to (R-BQ832).
- `direct_agent/CONTRACT.md` R-N0Z5E, R-AE47K, R-HADPJ, R-ACCKR, R-KS6WW: a failed start stays failed, checkpoint
  formats and unreadable checkpoints are untouched, and prompts that a gone run held are still named.
- `direct_agent/INTERNALS.md` R-1PMHJ, R-BYFGV, R-KMFRF: permanent refusals never prove liveness, Stop and Delete
  teardown is unchanged, and the previous host stays adoptable after a failed Restart.
- `hosts/CONTRACT.md` R-BY6RJ, R-J8B55, R-ESHTV, R-HQRVS, R-BXHPM, R-NFG8B, R-2BWZ4, R-BTB50, R-0P9G7, R-M7PMV, R-SCC4F,
  R-K6QFQ: signal only a verified process, rechecking its identity and socket, and never connect to a host that a
  runtime holds.
- `hosts/terminal/CONTRACT.md` R-NNGTQ, R-8570K, R-T7E3N, R-NJAEC: foreign and unreadable hosts are never touched.
- `service/CONTRACT.md` R-MQYER, R-FGV3A, R-R609P: every listed change sends a content-free hint, and listing is
  read-only.
- `service/core/CONTRACT.md` R-F9K19, R-8J5JV, R-VE4WN, R-RG0ME, R-C0AHZ, R-8G7M0, R-JB9SF: offers keep their meaning,
  named starts bypass them, and only a definitive failure restores.
- `service/core/host_launch/CONTRACT.md` R-SQ25T, R-VYRDE, R-RZ3CE, R-BB0YW, R-9A5TQ, R-KTME5, R-NKQG2, R-SBF9G, and its
  `INTERNALS.md` R-FPGPW, R-3ZX8N, R-RZQAY, R-ZWW0Y, R-SQ6T4: ambiguous failures, earlier-host settling and deleted-row
  scope cleanup are unchanged, and a failed Restart of a session that still exists records no pending cleanup.
- `service/status/CONTRACT.md` R-CF6Z6, R-BDDCN: `agent_ended` and status precedence.
- `service/sweep/CONTRACT.md` R-FYA95, R-JTD92, R-MARCS, R-EEMBV, R-1P2ZG, R-JGQCF: verified shutdown, and the exact
  conditions that block Delete.
- `store/CONTRACT.md` R-DS43B, R-N0C8H, R-C927G, R-FVQNC: a kept failed session is not proof of refusal.
- `crates/agent-host/CONTRACT.md` (from the root) R-FNSZQ, R-W8GJX, R-QKWRB, R-2EFTN, R-D5JYH: the agent host does not
  change.

Wire, helm, CLI and app:

- `crates/farhelm-proto/CONTRACT.md` R-GHG95, R-BHMV9, R-62WE3, R-5MTN3, R-M429Y, R-399SH, R-8F034: the field is
  optional and advisory, bulk Replace checks stay intact, and the Delete guard follows `agent_ended`.
- `crates/farhelm-helm/src/session_list/CONTRACT.md` R-YC0FY, R-BW23J, R-2VW0Z, R-PR742; in the same crate,
  `src/ui_channel/CONTRACT.md` R-EH422, R-6XCCZ, `src/sessions/CONTRACT.md` R-Y7NHS, R-86HKJ, R-JEEEJ, R-WBB7X, and
  `src/agent_requests/CONTRACT.md` R-1QASV, R-Y95TV, R-MTH87: the helm passes the field and the refusals through
  unchanged, and the agents' listing gains nothing.
- `crates/farhelm-helm/src/environment/CONTRACT.md` R-C8CWB, R-H82M3: who decides that a sandbox's or container's last
  session is gone is unchanged.
- `crates/SHARED/agent-relay.md` R-6DFVM, R-KC3RE; `crates/farhelm/src/agent/CONTRACT.md` R-NW1CY, R-RMDS0, R-K9R36: CLI
  refusals are escaped and capped, and discovery output is unchanged.
- `SHARED/running-sessions.md` R-A2BX8, R-SNEXS; `crates/terminal-host/CONTRACT.md` R-66XZH, R-906SP, R-57NB0, R-MAH6H,
  R-X6EM7; `crates/terminal-host/SPEC.md`: running hosts and the terminal host are untouched.
- `crates/gui/farhelm-gui/src/components/CONTRACT.md` R-7KPFS, R-BHA03, R-95RYK, R-V21EK, R-N9C6S: the ID is a host part
  of a `HostSentence`, never formatted into a string.
- In `crates/gui/farhelm-gui/src/`: `session_list/CONTRACT.md` R-08Z5Q, R-5939G; `session_pane/CONTRACT.md` R-A8JR4,
  R-CA47T, R-BQP53; `direct_agent/CONTRACT.md` R-67S0N, R-F20D9 and its `INTERNALS.md` R-51AQN: there is one
  availability decision, and card and chat behavior are unchanged.
- `crates/INTERNALS.md` R-C3KTG, R-07KG1, R-8F135, R-WKWRY; `crates/gui/INTERNALS.md` R-4K6V3, R-8MRC4, R-G645K: crate
  layering and app code bans.

### Concern answers

- **R-3BX7G, supervisor wire: yes.** One optional field on `SessionInfo`, decoded tolerantly, with no protocol bump.
  Contract: `crates/farhelm-proto/CONTRACT.md`.
- **R-6D400, terminal and agent host wire: no.**
- **R-RDJKN, release site and web: no.**
- **R-ZM4W8, persisted state: yes, minor.** The helm caches `SessionInfo` JSON in `session_cache`. Rows cached before
  the field existed read as absent, and old helms ignore the field. No schema change.
- **R-QMPWJ, running sessions: yes.** Restart and opening behavior change for running agents. Checkpoints and running
  hosts stay readable. Contracts: `SHARED/running-sessions.md` and the direct-agent specs.
- **R-C5698, installer and updater layout: no.**
- **What survives a restart: no change.** The unsaved ID lives in supervisor memory only.
- **The CLI surface agents are taught, or what an agent sees in its terminal: no.**
- **An outbound connection, credential flow or trust decision: no.**
- **A destructive action: yes.** PR 2 signals a verified helper after a failed create. That still needs a prior tag
  check for that session plus an identity and socket recheck, so no guard is weakened. Contract:
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (R-BY6RJ).
- **Per-agent or per-provider branches: no.**

## Release note

No release note needed.

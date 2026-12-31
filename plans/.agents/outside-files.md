# Plan records

Where executors and the landing monitor keep their own state, and where each plan's working log lives: in records,
reached through the records tool. Executors, drainers, the landing monitor and the planner read this before their first
action, and the plan reviewer reads it for the monitor's status line (`plans/AGENTS.md`, "Flows and reading lists").

## Files outside the repository

Executors and the landing monitor keep their logs and notes as records in a separate git repository, `agent-records`,
and reach them only through the records tool, `cargo xtask records`, run from the root of their own checkout. The tool's
job is to keep these instructions stable: they name records, never a repository, a URL, a token or a git command.
`.agents/agent-records.md` describes the repository, the host files and the tool for anyone who needs more.

Each executor checkout, and the landing monitor's, is a slot listed in `~/.fh-records/config`. The tool finds its slot
from the checkout it runs in, keeps one clone of the repository per slot, and refuses to push a record the slot may not
write. A checkout that is not a slot cannot run an executor or the monitor: stop and tell the maintainer.

- `cargo xtask records path <name>` brings the record up to date with its last push and prints its directory. Write in
  that directory as you work, the way you would write any local file; that copy is the live one, and anything that needs
  to see what an agent is doing right now looks there.
- `cargo xtask records push <name>... -m <message>` commits the named records together and pushes them. It never
  force-pushes, and when another slot pushed first it retries on its own. `-m` is one line saying what is about to
  happen (`claim <slug>`, `push plan/<slug>/02-retry-loop`), never report text.
- When `cargo xtask records` (or `cargo xtask`) exits 2 (a usage error: bad arguments or a malformed record name), the
  tool rejected the command line before reading config or touching the clone. Fix the command line
  (`cargo xtask records --help`) and rerun it once before proceeding; if the corrected invocation still exits 2, treat
  it as an operational failure below. Likewise, if `cargo` fails because you ran it from a subdirectory instead of the
  checkout root, rerun from the checkout root.
- When `path` or `push` fails with exit 1 (the operation failed or was refused: remote error, token, config, conflicting
  edit, or permission), or `cargo` fails to build `xtask`, do not take the step it came before. Notify
  (`plans/AGENTS.md`, "Notifications": one line naming the slug, or the monitor), keep any claim where it is, and stop
  the flow. This holds even when the error's `what to do` line says to run the command again later: the tool has already
  done that, and the line is for the maintainer and for resuming. A failed push leaves the clone as it was, so once the
  cause is fixed the flow carries on from the same step.
- `path`, `push` and plain `settings` normally take seconds, but can take over half an hour while the records repository
  is failing: after a temporary failure the tool waits 5 to 15 minutes by itself and tries once more, and says so on
  stderr. That is not a failure yet: do not notify, and do not start a second one. Start these commands the normal way.
  When one announces the wait, keep that same process and check on it at the longest interval the harness allows. If a
  command timeout or anything else kills it, run it again once; if that one is killed too, treat it as exit 1.
- After a call that waited, repeat any check you made before it, above all that the claim is still yours
  (`queue claim-check <slug> --claim <id>`), before the step the check was for. Someone may have released the claim
  meanwhile.
- When `path` or `push` prints `records: set aside local edits to <path> ...`, another slot changed a file this slot had
  unpushed edits to (normally leftovers from a claim this slot no longer holds). Record the line in the executor log;
  the saved copy is where the line says, for the maintainer.

The records:

- `executor`: the slot's own executor log, `log.md` in the directory `path executor` prints. Read it first after any
  start, compaction or resume. It records the flow in progress; the current claim's slug and claim id; the verb it is
  about to run or last ran on that claim (`claiming`, `blocking`, `delivering`, `unclaiming`); the watcher's task handle
  and baseline commit while monitoring; the reasoning behind each pick; and each plan's closing entry. Only this slot
  writes it, and the tool trims it ("Trimmed logs" below).
- `plan/<slug>`: the plan's working log, `log.md`, per the goal file's resume protocol, and a `notes/` directory beside
  it. Run `path plan/<slug>` right after winning the claim; that is how a new holder gets the earlier holders' log and
  notes. Whoever holds the plan's claim writes it, a later claimer reads all of it, and nothing writes it once the claim
  has ended. Each holder opens its claim with an entry naming its slot and claim id, and records after each push the
  commit pushed for each bookmark. An instruction the maintainer gives in conversation about what this plan should
  build, or how, goes here too, as soon as they give it, in their words. Orders to this executor alone, such as to stop,
  give the plan back or use other workers, stay in the executor log, or the next holder would follow them too. This log
  is never trimmed and the next holder reads all of it, while your executor log is trimmed and never reaches them. The
  instruction holds until it is carried out, the plan lands, a later Decision replaces it, or the maintainer withdraws
  it. `notes/` holds anything a later claimer needs that is not log text (resume-check findings, drafts of a Blocked
  question or report): the previous holder's scratch directory is never available to the next. Slugs are never reused,
  so an old record can never be mistaken for a new plan's.
- `landing`: the monitor's own log, `log.md`, read first after any start, compaction or resume
  (`plans/.agents/landing.md`, "Starting and resuming"). There is one, because one monitor runs at a time. It starts
  with a `## Status` section holding one line, `running, last checked <UTC time>` or `stopped <UTC time>: <reason>`,
  which the monitor rewrites on every wake and which a review session reads. Then come `## Monitor state`, for
  everything that has to stay in the log, and `## History`, spelled exactly so, whose entries the tool trims. The state
  records the landing claim in progress (slug, claim id, and the verb it is about to run or last ran: `starting`,
  `blocking`, `stopping`, `recording`), the PRs of that plan merged so far, the watcher's task handle and baseline
  commit, whether the maintainer chose to run without notifications, and the claim ids and plans it has already notified
  about. Only the monitor writes it. A new log starts with all three sections.
- `round/<n>`: one landing round's text files (`plans/.agents/landing.md`, "A landing round"), written by the monitor.

Plans written before records existed tell the executing session to keep their log as `farhelm-plan-<slug>-log.md` in the
parent directory of the checkout. That location is gone: the `plan/<slug>` record is the plan's working log whatever its
goal file says, and no log is ever created beside the checkout. The resource watchdog's status file is not a record and
stays beside the checkout as `farhelm-plan-<slug>-watchdog.json` (the parent directory, derived the way
`scode-build-goal`'s "Placing the files" section derives it), never inside a record's directory: it carries a pid and is
rewritten every minute, and its fixed place lets a resumed session find an earlier session's sampler.

## Trimmed logs

After a push, the tool cuts an executor's or the monitor's `log.md` to about its newest 100 KB once its history is over
200 KB. The monitor's keeps everything above `## History`. The cut leaves a note in the log that starts with
`NOTE: The records tool trimmed older entries here`, and `push` prints `records: trimmed older entries from <path>`.

When `push` prints that line, do this before your next step, a queue verb you just logged included. It goes out with
your next push.

- An executor adds an entry headed `State after trim <commit>`, with the first 12 characters of the commit the note
  names, from what it knows now: the flow in progress, whether it keeps monitoring, and its reading list; its scratch
  directory; the claim in progress, with its slug, claim id and the verb it is about to run or last ran; the watcher and
  remote workers in progress; the choice to run without notifications, if the maintainer made it; and any other
  instruction from the maintainer that still applies. Those last until the maintainer stops the flow, through every wait
  and every further drain, or until the plan or time they were given for is over. One that belongs in the plan's log
  (above) and is missing there is copied there, but only while you hold the claim. If the verb you are about to run ends
  the claim, push `plan/<slug>` and `executor` again before running it, since nothing may write the plan's log
  afterwards.
- The monitor brings `## Monitor state` up to date. Add what it still needs and has only under `## History`, looking in
  the old log for anything on this list that was cut: running counts, `cross full` lines, classes of change that always
  get full reviews, blocks left for the maintainer, what it has notified about, and pending TODO entries. Delete what is
  finished, expired or superseded, but always keep the `- Landing claim in progress:` line, even when it says none, and
  the choice about notifications. An instruction from the maintainer goes only when it was carried out, when the plan,
  round, session or time it was given for is over, or when a later instruction, a setting or an instruction file
  replaced it. When unsure, keep it. The push has already saved the old text in the records' history. After a compaction
  or resume, do this again if you cannot tell whether it was done for the newest note.

An executor does not otherwise search the old log for facts to rescue: most of what looks like a standing rule in there
has since been dropped. The exception is an executor that, after a compaction or resume, finds the note with no
`State after trim` entry below it that names the same commit (one that names another belongs to an earlier trim). It
writes that entry before its next step, and looks up in the old log only what the entry lists and the live log lacks,
going back no further than the last `State after trim` entry there, or else the start of the current flow. The note
names the file on the host that trimmed it, which you may read but never change, and the commit that has it. If the file
is missing, or on another host, read the commit in a clone of your own (`.agents/agent-records.md`, "Reading records").
Notes from older versions of the tool ask for an entry headed `Carried forward`. Ignore that request, whenever the note
was written. An entry with that heading counts as a `State after trim` for the commit it names.

A rule for every executor, or one meant to outlast the current flow, does not live in an executor's log. It belongs in
the repository's instruction files or in the maintainer's settings (below). When the maintainer gives an executor such a
rule in conversation, follow it until they stop the flow, and tell them in the reply that it ends there unless it is
added to those.

`records: the push succeeded, but ...` with exit 0 is about a failed trim. The push counts, and there is nothing to do.

## The maintainer's settings

The maintainer steers the executors and the landing monitor through settings kept beside the records, so that nobody has
to message each agent. `cargo xtask records settings` prints what applies to this slot: `paused`, `boats`, `boat_size`
and `test_worker`. An executor reads them before every pick (`plans/.agents/executing.md`, "Executing one plan", step 2)
and the monitor before every round (`plans/.agents/landing.md`, "A landing round"); write what they said in the log.
They hold for that whole plan or round: a change made meanwhile waits for the next reading. A resumed plan or round
reads them again, since the earlier reading may be gone. A failure is an operational failure like one of `path`: do not
pick or start the round.

- `paused = true`: claim no new plan and start no new round. Work already claimed or under way, including what a resume
  finds in the log, is finished first, pushes and landing included. Then:
  - When monitoring ("and keep monitoring", "monitor for complete plans"), wait on `cargo xtask records settings wait`
    instead of the plans watcher, run in the background the same way (`plans/.agents/watching.md`, "Drain and keep
    monitoring"). Write to the log that the slot is paused (the monitor in its Status line, as
    `running, last checked <UTC time> (paused by the settings)`) and push that record, then start the wait and record
    its task handle in the log in place of the watcher's. It is now the watcher whose exit you act on, and the one to
    start again after a compaction or resume that finds it gone. Its exits:
    - 0, printing `unpaused`: run the next drain or round from its first step.
    - 1: the settings could not be read for about an hour, or something needs fixing. Notify and stop monitoring.
    - 128 or more, without `unpaused`: something else killed it. Start it again once; if that one is killed too, notify
      and stop monitoring.

    A harness that has to wait in the foreground passes `--max-wait <seconds>`, shorter than its own command timeout.
    Exit 10 then means still paused: run it again. A single failed look can end such a wait with exit 1, and a stalled
    repository can hold a look until the timeout kills it, so run it again after either of those too, but notify and
    stop monitoring at the sixth in a row.

    An agent already asleep on the plans watcher when the pause is set stays there. It has nothing in hand, and it reads
    the settings when it next wakes.
  - Otherwise (a drain without monitoring, or one round), stop and report that the settings pause this slot.
  - A request from the maintainer in this session for one named plan ("execute plan X") runs despite the pause.
- `test_worker = true`: run the slow builds and test suites of the plan or round on the SSH test worker, per
  `.agents/test-worker.md`, rather than locally. On a host with no `~/.farhelm-test-worker`, note that in the log and
  carry on without it, with no notification.
- `boats = <n>`, above 0: up to `<n>` boats of the size `boat_size` names (`--budget <n> --type <size>`) take the slow
  builds and tests, per `.agents/boat.md`, with this slot's own `--scratch`. If the `boat` CLI is missing or signed out,
  or boat refuses the size, note it in the log and carry on without boats. Delete them (`down`) before waiting for new
  work or a pause to end, when the flow stops, and when a new reading names another size or fewer boats, 0 included: a
  run uses the boats the pool already has whatever the budget says, and old ones of another size count against it.

Both of these are instructions, not offers: with either one set, the plan's or round's slow builds and tests run
remotely from the first one on, without anyone asking again.

- Slow means a build, lint or test command that would take more than about two minutes here, given what the local
  `target/` holds now: usually a cold or optimized build, or clippy or the tests of a large crate. When unsure, count it
  as slow. Once a tree is warm on the worker or boat, build there, small rebuilds included, since the local `target/`
  falls behind. Formatters and source-only checks stay local.
- Before the first such command, read `.agents/test-worker.md`, `.agents/boat.md` or both, as the settings give you, in
  full. Lease a boat before the first command that will run on one, and keep it for the rest of the plan or round,
  reviews included, renewing the lease before it runs out or taking a new one after; `.agents/boat.md`'s advice to
  delete a pool that idles for 25 minutes applies only when the SSH test worker is taking the work instead. Release the
  lease before `down`, which otherwise refuses.
- Write in your slot's own log (`executor`, or `landing` for the monitor), never only in the plan's, the rule itself
  ("slow builds and tests run on the boat"), so that a compaction does not turn it into a mere permission, and the
  pool's `--scratch` path and each lease's id and expiry. After a compaction or resume, run `status` on that scratch and
  use this checkout's unexpired lease if it shows one, before taking another. A scratch path or lease that another slot
  recorded is not yours: leave it alone.
- Your own lease or running command does not make a boat or the SSH test worker unavailable. Wait for the command to
  finish, or use the other kind of worker if you have both. When a `gui`, `rust` or `docs` run, or a sub-agent working
  in another checkout, needs the boat your lease holds, release the lease first and take a new one afterwards. Tell such
  a sub-agent to release its own lease when it finishes, and do it yourself if it did not.
- A slow command runs locally only when no remote worker can be had, when `.agents/boat.md` or `.agents/test-worker.md`
  says it stays local, when it is the local build of a `rust` or `gui` run `.agents/boat.md` justifies, or when the
  result depends on this machine (reproducing a failure seen only here). Convenience or a warm local tree is not a
  reason. Log the reason before it starts, once per cause; what those files keep local needs no entry. Run every side of
  a benchmark comparison on the same kind of machine, and log which.
- When no remote worker can be had, do not hold up the work (beyond the wait `.agents/test-worker.md` gives an
  unreachable one): run the command locally, and try again at the next slow one if the cause may pass (no free boat
  start, a worker busy with another checkout's run).

With both the test worker and boats, use the worker first, since it costs nothing, and boats for what it cannot do: when
it is busy or unavailable, for x86_64-only behavior, or to spread one large test run. With neither, everything runs
locally. Whatever those two files say stays local does so regardless.

The worker and boat settings are the maintainer's request for remote workers that those files require, and their whole
standing answer: they replace any older standing request, for or against, in a log or earlier in the conversation. A
message the maintainer sends about the plan or round in hand wins for that plan or round. Tell sub-agents that build or
test what applies. Only the maintainer changes settings; an agent does so only when asked in its session
(`.agents/agent-records.md`, "Settings").

## When records are pushed

Push the records right before anything that changes GitHub, so the pushed copy never lags behind what GitHub shows. If
the GitHub step then fails, the record holds an intent with no effect, which the next resume reconciles against GitHub,
the same way the executor log's verb is written before the verb runs. An executor pushes:

- before `queue claim`: `executor` alone, since there is no plan record to write yet;
- before every other queue verb on its claim (`unclaim`, `block`, `deliver`) and before every push of a plan bookmark:
  `plan/<slug>` and `executor` together, except for an `unclaim` at the re-check before the plan's record was opened
  (`plans/.agents/executing.md`, "Executing one plan", step 4), which pushes `executor` alone. The push before `block`,
  `deliver` or `unclaim` carries the plan log's last entry from this claim: whatever happens after it (the verb's
  outcome, the close) goes to the executor log only;
- once more after closing a plan (`plans/.agents/executing.md`, "Executing one plan", step 12): `executor` alone, which
  carries the closing entry and the cleared claim.

The landing monitor's pushes are in `plans/.agents/landing.md`. Records hold free-form logs and notes only: plan state
lives on GitHub main and nowhere else. Absolute paths in records are fine, since they never reach the public repository;
the rules in `plans/AGENTS.md`, "Public-repo hygiene", apply to anything copied from a record into a Blocked question, a
report or landing notes.

# Deflake run: agent instructions

Read `deflake/SPEC.md` first; it says what this is for and what the rules in this file protect. This file is the
protocol. "Start a deflake run" and "start a deflake run and repeat until I say stop" both mean exactly this procedure.
`deflake/SPEC.md` holds the requirements, chiefly that the agent never polls and only takes a turn when
`deflake/bin/deflake wait` returns.

After a compaction or resume, re-read every file in your role's reading list before your next action. Do that reading in
the turn you already have: the one the compaction or resume happened in, or the next one a returning `wait` gives you.
Never end a `wait` early, call `status` or `events`, or take an extra turn to make room for it; re-reading is never a
reason for an extra wake.

## Reading lists

### Running a deflake run ("start a deflake run", "start a deflake run and repeat until I say stop")

Before running `deflake/bin/deflake start`, read these in full:

- `deflake/AGENTS.md`
- `deflake/SPEC.md`
- `AGENTS.md`, "TODO.md and FLAKES.md" and "Conventional Commits" (root, already in context for agents started at the
  checkout root)
- `.agents/todo.md`
- the header of `FLAKES.md`, and `.agents/test-evidence.md`
- the `jjstack` skill

Phase files: on deciding to make a fix PR for a `deterministic` failure, read `AGENTS.md`, "Tests and validation" and
"Changelog fragments", `releasing/.agents/changelog-fragments.md`, `releasing/EDITORIAL_GUIDANCE.md`, and
`.agents/validation.md`, before the fix; if the fix changes tests, also `.agents/test-authoring.md`.

Keep a working log in the records, at `farhelm/flows/deflake/<checkout>/log.md` in the checkout's attended clone, where
`<checkout>` is the checkout directory's name. Before creating or writing it, read `.agents/agent-records.md`, "Attended
flows' logs", which says how to set up the clone, when to push, and what to do when either fails. It records that a
deflake run is the active flow (and whether in repeat mode), this reading list, the session's scratch directory, the
events acknowledged and the PRs made so far. After any compaction or resume, read it first. Update it in the same turn
that handles each event, before calling `wait` again; never take an extra turn just to write it. It is never committed
to this repository.

Fence: act only when `deflake/bin/deflake wait` returns; never poll; no narrow reproduction for a classified flake;
never open a PR for review or merge one.

### Changing the deflake tooling (before changing `deflake/bin/deflake`, `deflake/AGENTS.md`, or the recorder interfaces the driver depends on)

Validate changes to the driver, the recorder interfaces it depends on, or the loop, waiting, or event-handling behavior
in `deflake/AGENTS.md` with the end-to-end procedure in `deflake/EVAL.md`, a few minutes with a low-power delegate.
Routine non-behavioral edits to `deflake/AGENTS.md` (such as updating reading-list paths, cross-references, or wording
clarifications that do not alter the protocol) do not require `deflake/EVAL.md`; validate them with the usual doc checks
(`dprint check`, `scripts/check-agents-md.py`) per `AGENTS.md`, "Tests and validation". Read `deflake/EVAL.md` and
`deflake/SPEC.md` in full before making a behavioral change. Raise the driver's base floor when its phases, preparation
steps or required recorder interface make older bases incompatible. When changing the deflake sweep's phases, update
`.agents/validation.md` and `.agents/run-all-tests.md` in the same change.

Fence: validate driver changes and behavioral changes to `deflake/AGENTS.md` with `deflake/EVAL.md` before calling them
done.

## Before starting

- Confirm the checkout has no active jjstack (an empty working copy on main, or a stack the user has said to build on).
  The flake PRs go on a linear stack; if one already exists, they go on top of it, and say so.
- Fetch and make sure local `main` is at origin's main. The sweep runs against `main` unless the user names another
  base. The driver refuses a base missing the current sweep's prerequisite commit. Relay that refusal and stop.
- Do NOT prebuild anything, run gates, or read test files. The driver prepares its own worktree.
- Only one sweep can run on the machine at a time. If `start` reports that another daemon holds the lock, another
  agent's sweep is running; tell the user and stop rather than waiting for it or stopping it.

## The loop

Start the driver from the checkout root. Add `--repeat` only when the user asked for repeat mode.

```
deflake/bin/deflake start
deflake/bin/deflake start --repeat
```

Then block on `deflake/bin/deflake wait`. This is the entire waiting protocol, and it is where the inference budget is
saved: you do not check status, tail logs, look at the run directory, read the background command's output file, or
otherwise spend a turn until `wait` returns. How to block depends on the harness:

- If the harness can run a command in the background and notify you when it exits (Claude Code's `run_in_background`),
  run `wait` that way and do nothing until the notification arrives. If that notification contains only the exit code,
  read the completed command's output once to receive its event text. The prohibition in `deflake/AGENTS.md`, "The
  loop", applies while `wait` is still running; a completed command's event output is what the loop handles next.
- Otherwise run `wait` in the foreground with the largest tool timeout the harness allows.

Either way, set the harness's tool timeout to its maximum and leave `--max-wait` at its default of 540 seconds, which
fits under a 600 second tool timeout with room for the process to exit cleanly; a longer `--max-wait` risks the harness
killing `wait` before it can print, which leaves you with no exit code to act on. When `wait` returns 3 (limit passed,
nothing new), call it again immediately and without comment; that one call per limit period is the only permitted
polling. Do not run `start` and `wait` in the same shell command line: `start` returns at once and `wait` is a separate
call.

`wait` exits 0 with an event printed, 3 when the limit passed with nothing to do, 4 when the run is over and every event
is acknowledged, and 1 when there is no current run for this checkout (you have not started one, or you are in the wrong
checkout). `status` and `events` exist for when the user asks, not for the loop.

## Handling an event

Every event is answered with `deflake/bin/deflake ack <id>` once handled, then `wait` again. Events:

**`failure` with verdict `flake`.** The test failed in the sweep and passed at least once in the classification reruns.
Do a light investigation only: read the excerpt and, if needed, the retained evidence directory it names. Do not climb
the narrow-test ladder, do not repeat runs, do not look for a fix. Then make one PR that records it:

- A `TODO.md` entry under `## Deflake`, in the file's existing style, naming the test and its file, what was observed,
  the run ids of the sweep failure and the reruns, and a one-line hypothesis if the excerpt supports one. If `TODO.md`
  already has an entry for this test (search it by test name first), do not add a second one: append this run's evidence
  to the existing entry in one sentence instead.
- A dated `FLAKES.md` entry per that file's header: observation paragraph, evidence fields, `Class:` and `Cause:` lines.
  A guessed cause is `Cause: hypothesis`; no idea is `Cause: unknown`.
- The `deflake/known-flakes.txt` line, in the exact form the event's `test` field prints, followed by two spaces and a
  `# <slug>` comment where the slug is a few kebab-case words a reader can use to find the TODO entry (the entries have
  no formal handles). An existing line for the test means the exclusion was not in effect when the sweep started; keep
  the line and say so in the record.

**`failure` with verdict `deterministic`.** Failed every rerun. Decide quickly from the excerpt whether the cause is
clear AND the fix is small and low-risk (a wrong assertion, a missing prerequisite, a renamed symbol). If so, make the
fix PR with the usual per-PR gates for that change. If not (needs a design decision, is a lot of work, or carries risk),
record it in `TODO.md` under the bucket that fits (a product bug goes in `## Tricky bugs`, not Deflake) with the
evidence paths, and continue. Either way do not stop the sweep and do not rerun the sweep.

**`failure` with verdict `unclassified`.** Classification did not establish a pass or three actual failures. For a
per-test id, the daemon stopped early or a rerun's report was missing, unreadable, or did not name that test as failed.
Read the rerun reasons and evidence; report runner or evidence problems as tooling problems, rather than recording them
as flakes. If the daemon stopped before classification, record the original failure with `Cause: unknown` and say
classification did not happen. For a `phase` id on a nextest phase it means the battery failed without naming a test
(build error, recorder refusal, runner timeout), and the driver deliberately does not rerun a whole battery to classify
that: read the phase log's tail, and treat it as an environment or tooling problem to report to the user, not as a flake
to record.

**`failure` on a `phase` id of a monolithic battery** (doctests, install.sh, CentOS, JS). The whole battery was rerun
three times, so the verdict means what it does for a test, and the flake and deterministic rules in `deflake/AGENTS.md`,
"Handling an event", apply unchanged: when the excerpt names the failing test or scenario, record or fix that. Two extra
outcomes are specific to whole batteries. A deterministic failure is often an environment problem (a missing package, a
tool below its floor); when it is, tell the user what is missing rather than filing a PR. And a battery that cannot run
on this host at all can be kept out of every sweep with a `phase <name>` line in `deflake/known-flakes.txt`, paired with
a TODO.md entry like any other exclusion.

**`stalled`.** No output for the stall window. Look at the named log's tail once. If it is a legitimately long step (a
cold cargo build, the CentOS musl build, a 20 minute e2e module), ack and wait. If it is wedged, `stop` the run, tell
the user, and end.

**`sweep-finished`.** One run is complete. Report the flakes found (the event lists them) and the PRs made. In repeat
mode the next sweep is already running; ack and wait. Otherwise ack, and `wait` will return 4: the deflake run is over.

**`prepare-failed`, `daemon-error`, `daemon-died`, `known-flakes-unreadable`, `phase-error`, `cleanup-failed`.** These
are tooling problems, not test results. (`cleanup-failed` means the driver could not delete the sweep tree's build
outputs when the run ended, for the reason it names; the run's other events stand, and the disk space and that reason
are what need reporting.) Read the named log, ack the event, and if `status` says the daemon is still alive run
`deflake/bin/deflake stop`. Then end the deflake run: tell the user what happened, with the log's relevant lines quoted,
and do not call `wait` again. A `phase-error` is the one exception: the daemon survives it and moves to the next phase,
so ack it, report it in your final summary, and keep waiting.

## PRs

Use the jjstack skill. One PR per recorded flake and one per deterministic fix, on one linear stack, in the order the
events arrived. Never open a PR for review or merge one; the maintainer does that. Commit messages follow the repo's
Conventional Commit rules: `docs: record <test> as a flake` for a record, `fix:`/`test:` for a fix. Run the finishing
gates that cover each PR's own diff; a record-only PR needs only `dprint check`.

## Stopping

"Stop" from the user means `deflake/bin/deflake stop`, then a final report: sweeps completed, flakes found, PRs made,
the stack's bookmarks, and anything unacknowledged.

Wherever this file says to run `stop`, give it the harness's largest tool timeout, as for `wait`: after stopping the
running phase the daemon deletes the sweep tree's build outputs, and `stop` waits up to 540 seconds for that.

## Keeping known-flakes.txt honest

Outside deflake runs, this applies to every agent touching `TODO.md`: when a Deflake entry is removed because the flake
was fixed or dismissed, remove its `deflake/known-flakes.txt` line in the same PR. The file is read by the sweep as an
exclusion list, so a stale line is a test that never runs again.

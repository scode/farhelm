# Keep the bullet and age with the reply

The maintainer asked about “the bullet points with essentially an empty line” in 0.48.0-rc.14 and asked to schedule a
fix. Several progress replies between folded tool calls each had a gray dot and age, an empty line, then text. Leading
newlines explain that layout in the current renderer. The example below is synthetic. We don't know the original bytes.

## One implementation PR

1. Reproduce in the existing direct-agent transcript tests with two replies separated by work. Feed an open turn a
   newline, another newline, then `Static checks passed.`, including a split inside the sentence. Neither prefix draws a
   row, a bullet or an age. The first text gets one bullet at once. Once the block is complete, its known age belongs on
   that same row. A subsequent reply starts afresh. Compare incremental updates with rebuilding the same history on
   reattachment.
2. In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, reuse `reply_into`, the existing layout lines,
   `ReplyBlocks` and table recognition. Work on the accumulated reply, leaving the source and all deltas intact. After
   fence and table classification skip only leading unquoted `Place::Text` rows outside tables that are empty or all
   ASCII spaces, while `first` is still true and before consuming the mark. Leave trailing rows alone. Keep source line
   numbers, table offsets, delimiter detection and pending state intact. The caller already assigns timing to the first
   emitted row if there is one. Preserve that path, latest chunk time (even trailing whitespace), undated suppression,
   hover and accessibility. No new parser, timer, persistent state or harness branch.
3. In the same PR add a rule under The transcript in the direct-agent GUI INTERNALS (allocate an unused ID at execution,
   summary and matching detail with regression test reference). Use the text under Must change.

   This leaves a deliberately blank code row or a quote rule in place even at the edge. Keep existing paragraph and
   inter-item spacing, user prompts, thoughts, notices and tool output. Leave the host history, bounds, stream, activity
   and work grouping alone, including the exception for a local input refusal. An all-padding block remains a reply
   event like a fence-only block. Do not invent a completion row.
4. Cover spaces, tabs, CRLF (a lone CR or U+0085 still escapes visibly), whitespace-only completion, internal paragraph
   breaks and trailing blanks, an indented line, quoted and fenced blank lines, a heading and a table first after
   padding. Check the table's row range, copying and age without losing its header or last row. Verify no phantom rows
   in cached layout, new-line counts or selection when a zero-row reply grows and confirm a possible table header
   followed by a spaces-only pending delimiter still counts once. Use existing transcript and GUI tests, with real text
   where layout matters. Preserve follow/scroll anchoring and the viewport cache. Check for stale assertions, including
   the fence test cited by the product spec. Keep that coverage and the existing test name. Use existing targeted
   direct-agent tests, GUI lints, spec checks and applicable golden checks per repository instructions. No live sessions
   or vendor turns.
5. Remove the assigned TODO and follow the repository's changelog and validation rules. No prerequisite plan. Keep this
   shared fix independent of adding another harness.

## Execution

First verify the nearest enclosing Git worktree or jj workspace (including a .git file) has a remote for GitHub
`scode/farhelm`. Never try an outer checkout if this fails. Stop without writing anything, including a log, and report
the wrong checkout. Paths in this plan are relative to the checkout the executing session runs in.

After claiming, resolve `log.md` under `cargo xtask records path plan/direct-agent-reply-spacing` per
`plans/.agents/outside-files.md`, “Files outside the repository”. Invoke `agent-resumeable` immediately with the
resolved absolute log path. Start fresh if absent. Otherwise read the entire log, reconcile it against the checkout,
open PRs and latest decisions and resume per `plans/.agents/executing.md`, “Executing one plan”. Start the resource
watchdog below right after that protocol and before delegating.

Farhelm requires no-workhorse mode. Stop any active galaxy-brain orchestration. Never load, invoke or follow
`scode-galaxy-brain` or `scode-model-routing`. Never delegate implementation to a weaker model or lower effort. Consider
same-model, same-effort parallel help where it saves time without sacrificing quality. Isolate concurrent writers in
separate worktrees or jj workspaces and integrate their work yourself. Use native agents where available and
`scode-harness-shellout` for unavailable models. Keep the named PR reviewer at the selected model and effort. The resume
check, cold reads of a block or report, spec review and applicable user-facing text review are exempt per
`plans/AGENTS.md`, “Sub-agents this file requires”.

Use `jjstack` for one small draft PR on the step 6 base, `main@origin` or this plan's own open PRs on resume. Use
`plan/direct-agent-reply-spacing/01-first-line`. Keep any stack linear. Restructure corrections into the owning change
including on resume. Never build on another plan, rebase mid-run, mark ready, merge or edit `plans/`. Use only the queue
script for state. Follow steps 8–12 including the claim and records checks before each push. Follow root `AGENTS.md`,
“Conventional Commits”, “Changelog fragments” and “Tests and validation”. Leave website docs and screenshot scripts
alone.

## Independent review

Before finishing each PR require one fresh-context **Opus High** agent with no author conversation. Give it the
execution checkout root, exact range, private findings file, the goal and decisions, applicable instructions and full
test-authoring checklist. Have it check correctness, bugs, missed cases, invariants, acceptance criteria, fit to this
design and codebase, simpler alternatives and idiomatic Rust. Report most severe first with file, quoted code, problem
and smallest fix. Write only the findings, touching no VCS state. Resolve findings before spec review.

Before departing substantially from this outline or repairing the same component repeatedly, reassess its necessity with
a fresh agent at your own model and effort. Reuse a suitable checkpoint. Supply the request, decisions, outline, current
diff, proposed departure, why needed, simpler alternative ruled out and private findings path. Use this charter.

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

Keep delegates within the outline. Have them leave unapproved mechanisms unbuilt and report dependencies, checks and
gaps when they return. Decide routine forks including close reuse calls within scope, logging major choices as DECISION
with alternatives. Drop unnecessary machinery. Respect later scope reductions by removing excluded code and checks.
Never ask in conversation, even optionally. Continue independent work and block under step 10 for a required decision
without a settled fallback, including an expansion, weaker guarantee or omitted behavior. A review or log entry cannot
authorize one. Put information and optional follow-ups in the report. Done means all acceptance criteria and latest
Decisions are satisfied and every draft PR exists and has passed its gates. Deliver the report as the closing step.

## Resource watchdog

Resolve the installed `scode-build-goal` skill's `scripts/watchdog` with `realpath` and run it with Deno. Put
`farhelm-plan-direct-agent-reply-spacing-watchdog.json` in the executing checkout's parent per “Placing the files”,
outside the record. Sample every 60 seconds with a separate `--path` for checkout, home, system temporary directory,
status directory and own scratch. Restart to add any worktree or build directory on another filesystem. Missing paths
use the nearest existing parent. Defaults alert below 5 GiB free (a quarter on filesystems smaller than 20 GiB) or below
both 10% and 20 GiB, and for memory including cgroups below both 10% and 4 GiB. Alerts repeat on each further quarter
lost and once on recovery.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

## Spec compliance

Follow `plans/.agents/executing.md`, “Executing one plan”, steps 8 and 11 and `.agents/spec-compliance-review.md`,
“Repeating a review”. Commission a combined spec review after ordinary review for the one PR on the exact base and final
candidate including current decisions and full plan reconciliation. Block on any unlisted rule change that needs the
maintainer. Verified local wording and spec repairs do not restart ordinary review, scope reassessment or unaffected
runtime checks.

### Must honor

- R-P2FZ3 keep the gutter, bottom alignment and boundaries between work and replies.
- R-F20D9 keep the local refusal exception, activity and completion semantics.
- R-3WY57 age only completed visible blocks with known times, from their final chunk.
- R-Z6HX9 preserve styled content and displayed copy including visible metadata.
- R-PW8TS keep table recognition, partial tails, header, ranges and replay.
- R-TVR0D escape all displayed agent text.
- R-67S0N preserve the difference between layout tabs and table tabs.
- R-07RYQ keep hidden controls visible.
- R-BN9KY treat agent text as untrusted.
- R-BHA03 use the host text renderer.
- R-VVYHG preserve retained history and gaps.
- R-Q76YA preserve the reader's anchor and count only appended logical rows.
- R-9AFFA preserve cache identity, heights, bounds and selection across ticks.
- R-W4Y0S retain fold choices by source.
- R-NFHM0 invalidate moved link hits and presses as layout changes.
- R-NZ6AQ keep selection and table copy tied to displayed rows.
- R-KB6F9 keep tracked clipboard writes.
- R-S3PJN share one clock handle.
- R-6JJR1 keep the existing age refresh schedule.
- R-SAQ39 show the hover in local time.
- R-Y3VKS read one zone per draw and pin offsets in time tests.
- R-ECEWD retain session age buckets.
- R-R6TZG keep times accessible.
- R-48XTJ stay harness independent.
- R-8MRC4 avoid private clocks, sleeps and threads.
- R-WKWRY keep Clippy clean.
- R-G645K avoid callbacks that unwrap or expect.
- R-T2TN6 verify the behavior automatically.
- R-VE9DD use real text for layout assertions.
- R-T7BJX flush and draw before GUI queries.
- R-RQX27 exercise production rendering in tests.

### Must change

Routine addition following directly from the requested layout. No current rule. Add the following under The transcript
in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` with a fresh ID at execution.

> Omit ordinary blank lines at the start of each assistant reply as displayed, including while it grows. These are
> unquoted prose lines outside tables and fenced code that are empty or contain only ASCII spaces after line layout.
> Preserve interior and trailing blank lines and indentation. Put the reply mark and any age on the first retained row.
> A reply with no retained row shows neither and still counts as a reply for grouping and turn completion.

### Planning concerns

- R-3BX7G no message, fixture, version, field or default changes.
- R-6D400 no adoption, checkpoint or cross-build replay change.
- R-RDJKN no release site or feedback traffic.
- R-ZM4W8 no persisted state or restart changes.
- R-QMPWJ no changed input acceptance or session paths.
- R-C5698 no installer, updater, bundle or publication changes.
- No CLI or terminal change. No new outbound connection, credential flow, trust decision, destructive action or
  per-harness/provider branch. R-8DCBW concerns dialogs and does not apply.

No public API, schema or shared contract changes. Existing module and website mappings suffice.

## Release note

No release note needed.

# Measure long chats while a reply is growing

## Request

- Measure reuse of formatted chat history and timing information during streaming replies and ship only if it saves
  substantial work, stays simple and preserves behavior. See the brief for comparisons and safeguards. From plan
  `measure-codex-input`. Effort: `efforts/direct-agent-experience.md`.

### Agreed scope

Compare 400 and 8,000 entries, including tables and reading further up. Ship in this step only if reusing unchanged
replies saves substantial work, stays simple and preserves selection, position, memory use and immediate updates.
Otherwise stop at the measurements. One huge reply may still be slow. Fixing that rare case would require handling
formatting that changes earlier text. Maintainer said “Ship if successful, I guess.”

## Implementation outline and acceptance checks

Extend the existing matched rendering replay with a full rebuild as reference. Compare unchanged formatted replies and
timing work against a small reuse experiment at both history sizes. Keep updates immediate and rebuild changed content,
including corrections. Reverse typing-only order. Check tables, scrolling away from the end, selection, timestamps,
memory and prompt approvals. Record results and outstanding questions in the brief. Ship only for substantial repeatable
savings with simple code and equivalent behavior, otherwise leave production untouched.

Follow the linked effort brief. Preserve existing contracts except for explicit changes needed for this request. Update
each affected rule with its implementation. Use narrow regression checks. Remove the covered TODOs in the final PR.

Use the matched rendering tests, existing counters, Geometry and Clocks. Start with reuse of a stable prefix while the
last reply grows. Reparse the entire changed reply. Use the current full computation as reference and fallback for
uncertain validity. Include actual timing inputs, rollback, changing widths, stream switches and offscreen updates.
Compare optimized runs with real text in both reading modes and check memory after the workload in comparable fresh
processes. Preserve selection and live view state in the comparison. Report CPU separately from display latency. No
batching, parser redesign or second history.

Record findings and open questions under a dedicated heading naming this plan in the linked brief in one PR. Run
`python3 -B scripts/todo-picker.py check`. Leave status, direction, existing decisions, review sections and new TODOs to
plan review. Reassess the effort in the report and recommend how much to do next or whether to stop. Stay within the
agreed follow-up.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a
remote for the Farhelm project on GitHub, scode/farhelm. Never try an enclosing checkout on failure. If wrong, stop
before writing anything, even a log, and report that this needs a Farhelm checkout. All project paths are relative to
the root of the checkout the executing session runs in.

Immediately invoke `agent-resumeable` with the resolved absolute path of log.md in the record
`plan/reuse-chat-formatting` returned after claiming by `cargo xtask records path plan/reuse-chat-formatting`. Follow
`plans/.agents/outside-files.md`, "Files outside the repository". Start fresh if absent. Otherwise read the entire log,
check the actual checkout, GitHub PRs and Decisions, and resume from verified progress.

### Resource watchdog

Immediately after resume setup, before delegation, start the Deno watchdog from scripts/watchdog beside the installed
scode-build-goal skill, resolved with realpath. Use `farhelm-plan-reuse-chat-formatting-watchdog.json` in the executing
checkout's parent, outside the record. Follow that skill's “Resource watchdog” procedure throughout. Log handles,
delivery method, status and watched paths, and preserve running state across handoffs. On resume reconcile a fresh
heartbeat first. Stop the old sampler by recorded handles where possible, otherwise by its recorded pid, before starting
yours. Ignore callbacks you didn't arm.

Pass each watched directory to sample with --path. Include the checkout root, home, system temporary directory, status
directory and session scratch. Restart to include new build directories or worktrees on other filesystems. Sample every
60 seconds. Keep default alerts for disk under 5 GiB free (one quarter for volumes smaller than 20 GiB), or under both
10% and 20 GiB, and memory including cgroups under both 10% and 4 GiB. Expect one notice per shortage, further quarter
lost and recovery.

Prove delivery each session with separate disposable scratch status files and --interval 5. Verify ALERT with
--synthetic-alert, an exit after killing the test sampler by its recorded pid, and STALE within two missed intervals
using --stall-after 2 with observer armed first. Stop test runs. Use the same mechanisms for tests and real runs.

- Claude Code uses two 30-minute Monitors. Start `watchdog observe --status <file>` before
  `watchdog sample --status <file> --path <dir> ...`. Treat every line as a notice. On expiry or restart stop the pair
  and rearm together in that order, then check. Actual exit is failure.
- Interactive Codex uses the skillette skill's codex-wake-on-exit procedure for two separate runs, observer first with
  --exit-on-event, then sampler as above. Check and continue. Callbacks arrive at turn ends. Acknowledge and rearm the
  observer on exit 10. On STALE stop the hung sampler through wake-on-exit stop, handle any alert in its stdout.log and
  restart it. Sampler exit is failure. Check again. Use only owned handles.
- Without reliable delivery (including one-shot Codex or failed verification), log why and run the sampler in the
  background with explicit checks. Never poll on a timer or increase the interval. Without Deno pause launches pending
  installation.

Run `watchdog check --status <file>` before each launch including the first, after arming and on returns, PR completion
and handoffs. On ALERT, WORSE or shortage stop launches, remove only owned disposable caches and gated worktrees, wait
for or stop the responsible owned delegate. On ERROR, STALE, exit or failed monitoring pause launches and restore the
pair, stopping any hung sampler first. A second death before sampling or a source still unreadable after restart waits
until the next natural boundary. Log unresolved shortages or monitoring failures as blockers. Resume only on passing
check, including after FRESH or RECOVERED. Stop owned monitors at close using TaskStop or wake-on-exit stop as
applicable.

### Implementation and review

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. If galaxy-brain is
already running, block before dependent work. Never delegate your own work to a weaker model or lower effort. Consider
same-model, same-effort agents where faster without losing quality, in isolated worktrees or jj workspaces if necessary.
Own integration and the stack. Required independent reviews remain exempt, including the resume check, blocked question
and report cold reads, spec review and final wording review under `plans/AGENTS.md`, "Sub-agents this file requires".
Launch natively or use scode-harness-shellout when a requested model is unavailable natively.

Before a substantial departure from the outline or another round of repeated corrections to one component, reassess
necessity with a fresh reader at your model and effort. Reuse a suitable independent checkpoint. Supply request,
decisions, outline, diff, proposed departure, reason and simpler alternative ruled out. Give bounded assignments.
Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and omissions at handoff. Supply this
charter and a private findings path.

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

Follow `plans/.agents/executing.md`, "Executing one plan", including setup, claim checks, records pushes, tests,
delivery and close. Using jjstack, make a linear stack of small coherent draft PRs from main@origin or this plan's own
open stack on resume. Stay on the step 6 base. Use `plan/reuse-chat-formatting/<nn>-<short-name>` bookmarks. Restructure
earlier PRs, including inherited ones, to avoid churn and corrections on top. Never mark ready or merge. Never edit
plans/ directly. Use the queue script for transitions. Follow root AGENTS.md for commit wording, changelog fragments,
documentation and validation. Leave website documentation and screenshot scripts alone. Remove all covered TODOs in the
last PR.

Before finishing each PR, require one fresh-context Opus high reader with none of your conversation. Give it the
checkout root, exact range or bookmark and a private findings file. Review general correctness, bugs, missed cases,
invariants, acceptance criteria, design fit and simpler alternatives, and idiomatic use of each language. Report most
severe first with file, quoted code, problem and smallest fix. Edit nothing else and touch no VCS state. Address
findings before moving on.

Never ask the maintainer anything in conversation, including optional offers. Log consequential decisions as DECISION
with alternatives as they arise. Settle routine forks in scope, including close reuse choices after reassessment. Remove
needless machinery. For expanded scope, weakened guarantees or omitted requirements use only an agreed fallback.
Otherwise continue independent authorized work and block dependent work under step 10. Neither reviews nor logging
confer approval. On a reduction remove excluded work and its gates. Put caveats and possible follow-ups in the report.

Done when the open PRs collectively meet the acceptance criteria, each has passed review and the latest Decisions are
satisfied. Step 11 review and report delivery and step 12 close follow.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 for the whole stack and
`.agents/spec-compliance-review.md`, "Repeating a review". Block on any unlisted change requiring maintainer approval.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks.

### Must honor

- R-9AFFA Preserve trim, revisions, cache and occurrence retirement, exact geometry, sparse table budgets, reach,
  accessibility and driver coverage. Keep scheduling equivalent and skip idle rescans.
- R-Z072P Put the mark and age on the first retained row only.
- R-W4Y0S Keep folds by their existing identities through changes and replay.
- R-Q76YA Preserve the surviving logical row, inset, following, gap and new-line count through reflow and updates.
- R-NZ6AQ Match selection invalidation and copy what was drawn, including visible times.
- R-NFHM0 Invalidate stale hits, presses, reveals and checks on replacement, withdrawal or changed geometry.
- R-7Q1B1 Preserve table focus and scrolling when controls change.
- R-K1HWE Keep the presentation-based answer guard independent of transcript clocks.
- R-F20D9 Preserve grouped rows, updates by item ID, disconnection behavior and one clock for the entire surface.
- R-XJGTX Reflow with the shared terminal text size.
- R-67S0N Keep escaped host sentences, including table tabs.
- R-99F5K Require current, presented disclosure for the exact web label occurrence.
- R-P2FZ3 Keep local immediate updates and recompute affected groups on corrections.
- R-3WY57 Use latest actual observations, omit unknown times and expose current values without announcing ticks.
- R-Z6HX9 Update Markdown, heights, accessible text, links and copy together offscreen too.
- R-PW8TS Preserve live table recognition, sizing, pan, pinned headings and completion semantics.
- R-TVR0D Keep every agent value escaped.
- R-Q52B9 Preserve text sizes including secondary text.
- R-N40W8 Show requests immediately and retain the 400 ms guard from eligible presentation.
- R-0HQSX Keep ended transcripts readable.
- R-VVYHG Respect bounds and output gaps.
- R-MG4R6 Never fill absent observation times or use them as approval identity.
- R-5B6V2 Honor keyed nonconsecutive revisions, interleaving, replacement and withdrawal.
- R-6A50T Respect snapshot cuts, run identity, missing timestamps and independent waiting actions.
- R-B37QE Keep viewer state separate across host entries.
- R-6JJR1 Return to 30-second ages after the last live count even in inactive windows.
- R-43P5B Use shared seconds for live counts.
- R-S3PJN Keep one handle and uncached drawing, no private timers.
- R-SCPF4 Keep second counts on the one-second clock.
- R-7SK9F Read wall time through its owner.
- R-Y3VKS Read the zone once per draw and pin it in tests.
- R-SAQ39 Show timestamp hovers in viewer local time.
- R-Z07QC Use the instant's own offset.
- R-2HHWP Keep guard deadlines independent of activity and motion.
- R-KYSGE Refresh new hover help without changing an already showing tooltip.
- R-BN9KY Treat agent output as untrusted.
- R-07RYQ Keep hidden characters escaped, including accessible text.
- R-7KPFS Retain typed host text.
- R-BHA03 Draw through the escaping and isolation element.
- R-KB6F9 Keep clipboard writes tracked.
- R-RBT5F Keep draft, caret and focus through refresh.
- R-R6TZG Preserve accessible status and consent text including when accessibility starts late.
- R-G9KB0 Keep actions bound to the presented target.
- R-YT23K Preserve explicit guards against early input.
- R-TS3VJ Distinguish drawn frames from presented frames.
- R-K9N6P Use only established projected observations, no inferred provider behavior.
- R-48XTJ Keep the renderer harness-independent.
- R-5HAG9 Keep the desktop runtime Rust-only.
- R-6HKFY Run one benchmark harness at a time in a checkout.
- R-WKWRY Keep clippy clean.
- R-T2TN6 Verify rendering automatically.
- R-8MRC4 Use GUI time sources, no thread, sleep or direct system clock.
- R-G645K Avoid unwrap and expect in callback paths.
- R-1CA9Z Retain shared owners for app-wide concerns.
- R-4K6V3 Detach no tasks.
- R-6ZC3N Add no ban exceptions in the feature.
- R-F8C4B Use the established components for clock and host text.
- R-6A4K7 Request redraws in updates, never rely on prepaint notifications.
- R-T7BJX Drain outside updates and present before inspecting.
- R-VE9DD Use real text for layout evidence.
- R-RQX27 Inject any comparison mode. Keep test-only counters observational.
- R-5P4TJ Measure optimized builds.
- R-HSMRA Use ordered fake channels and executor timers under deterministic scheduling.
- R-N05K3 Use GPUI seeded scheduling for asynchronous tests.
- R-Z2PG9 Withdraw restricted previews everywhere in the same update, including offscreen, copy and accessible text.
- R-CZFGC Keep parked updates bounded without visible clocks, drawing or input.

### Must change

The following edits follow from settled behavior. Make each in the same PR as its implementation.

If shipping timing reuse, update R-9AFFA in direct_agent/INTERNALS.md. No rule edit for measurements alone.

Summary, replace “Rebuild rows on generation bumps, reusing unchanged index entries.” with “Refresh rows on generation
bumps, reusing unchanged index entries. Keep the same rows, time widths, next width changes and clock cadence a full
rebuild would give. Recheck all times when the wall clock moves back or the stream comes or goes. Otherwise, with no
model change or width change due, scan no timed rows for widths or cadence.”

Detail, replace “Read all of them again after a model change, when the wall clock was set back, and when the stream
comes or goes, since work still open shows no time without one.” with “After a model change the widths, next width
changes and clock cadence must agree with a fresh reading at the same instant. Recheck all times when the wall clock
moves back or the stream comes or goes, since work still open shows no time without one.”

### Concerns

Drawing and measurement only. No delay to collect more events.

No supervisor message or protocol changes (R-3BX7G), host wire or adoption changes (R-6D400), release site changes
(R-RDJKN), persisted format, defaults or restart changes (R-ZM4W8), new requirements on running sessions or older
checkpoints (R-QMPWJ), installer, bundle or update layout changes (R-C5698). No new connections, credential flows, trust
decisions, destructive actions or harness or provider branches. No agent CLI or terminal change.

## Release note

No release note needed.

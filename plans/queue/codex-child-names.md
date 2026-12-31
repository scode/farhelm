# Show Codex task names above the prompt

The maintainer agreed to prefer the task path over the random nickname, remove one leading `/root/`, retain nested names
and use the supplied assignment on hover. See the effort's "Pinned subagents without child history". Codex 0.180.0's
generated v2 Thread.source uses subAgent.thread_spawn.agent_path. It can be null. The separate agentNickname is random.
The activity item has agentPath. Neither a path nor a nickname proves identity.

This plan runs after `context-after-compact.md`. Both edit R-ZE9PQ, R-P2FZ3 and R-F20D9. The current texts quoted below
are from before that work landed. If it reworded one, keep its meaning and make the same change to the new wording.

## Supervisor

In codex/children.rs use the existing child record. Today activity loses after linkage and thread metadata overwrites
earlier paths. A usable path from verified thread metadata, or from an activity item naming that thread, always sets the
label, before or after linkage. Nickname with role, nickname alone or role alone sets it only while it is still the
numbered fallback. So both orders work and a late reply without a path never replaces one. Never show an unlinked child.
Keep the label through reconnect, adoption and follow-up. Clear it with the existing identity. A superseded lookup may
still establish missing ancestry and supply the name. Only its status is stale. If two paths for one child ever differ,
the latest to arrive wins.

Save nothing new. An adopted row keeps its old label until a path next arrives. The checkpoint format does not change.
No new wire fields, lookups, polling, child history or changes to decision routing. Keep existing IDs, state, timing,
selection, order, overflow, incomplete flags and assignment lifetime. Leave Claude's subagent names alone. They come
from a different driver and have no task path. Leave the transcript's `Subagent started · <path>` row as Codex reported
it.

Remove one leading `/root/`, before the existing UTF-8 byte limit, and show the rest as supplied. Ignore a path that is
`/root` or has nothing but whitespace before or after that removal. Treat host text as untrusted display data. Do not
parse it as a file or link. For example, `/root/review` becomes `review`, `/root/ui/review` stays distinct as
`ui/review`, and `/root/fb1` becomes `fb1`. Do not guess what short names mean. Update R-ZE9PQ's nickname-first wording
and the desktop pinned-row contract in the implementation.

## Desktop and acceptance

Keep the three compact rows and current inline assignment. Add a passive hover on each live pinned row showing the
supplied name and, when present, assignment using the existing escaped HostText path. Use help in paragraphs (R-VVCRW),
clipped only by the window's height. Keep the full accessible name independent of hover. No invented assignment or child
fetch. No pointer interception, clicks, focus change, scrolling change, or row height change. Drop the hover when its
row disappears or the view disconnects, and never carry it over to another child. No other timer or transcript work.

Codex and Claude share these rows, so the hover is the same for both. Claude's assignment text can include its latest
progress, which changes every few seconds. Closing the hover on every change would make it unreadable. Leave a waiting
or showing hover with the words it started with, as other hover help does (R-KYSGE), and use the latest text the next
time. Never branch on the harness here.

Test both event orders, missing, invalid and conflicting data, identical leaves, delayed metadata, hostile and overlong
Unicode, assignment absent or retired, and isolation from unrelated threads. Adopt a checkpoint in the current format
whose child has a nickname label and one with a raw `/root/` label, and check that a later path replaces each. Check
that `/root/` followed by spaces leaves a nickname alone, that an item on a child's thread naming its own subagent
renames only that subagent, and that a superseded lookup carrying the only path names the row without changing its newer
status or clock. Exercise the real driver to row projection. In pinned_time GUI tests cover narrow layouts, hover
content, a progress update under a resting pointer, stale removal, escaped controls, accessible labels, stable keys,
running clocks and overflow. Run targeted recorded tests and appropriate lint, spec, formatting and changelog checks. No
real vendor turns. Keep this one focused fix PR if feasible. Remove the assigned TODO on completion.

## Implementation details

Verify the released schema at execution. Test current and provisional names through a real driver projection. Keep
assignment and label within their existing separate 256-byte limits. The label also reaches new child permission titles
and the warning about work continuing after clear. Keep captured requests stable, including their thread IDs. Test both
consumers without giving labels authority.

Use ordinary with_hover_help on the stable row, no focus handle or redundant description. Key the help by the row's
existing ID. Test pending and visible help across removal, a row taken by another child, disconnect and reattachment.
Preserve usual tooltip placement, delay and pointer motion rules. Neither timer ticks nor new text retire help.

Give the rows no help while a permission request or a form waits (`transcript.ask()`, `question_waits()`, which includes
a form put away), or while the surface is inert. The rows sit right above all of these, so help could cover them. Call
`with_hover_help` for every drawn row in every frame and pass `None` then. Don't also call `withdraw_hover_help` for a
row that is still drawn. The tracker would undo it in that frame, and the help couldn't come back under a resting
pointer. The old card goes with the ordinary cleanup, one frame later, which is fine because a new request takes no
answer for its first 400 ms (R-N40W8). Don't measure what the help would cover or change `HelpClearance` or the shared
tooltip.

Remember which rows had help in the last frame. When one is no longer drawn, a disconnect or close included, call
`withdraw_hover_help` for its ID in that same frame, as `StripFit::replace` does. Otherwise the old card paints once
more. Do this before the early return for a view without rows. Test the first painted frame after a disconnect, and
after one update that both displaces the hovered row and brings a request (a hidden fourth child starting to wait). With
the row still drawn, test that a waiting and a showing card are gone once a request or form arrives or the surface goes
inert, and that help returns under a pointer that never moved once that ends.

Use `HoverHelp::paragraphs` with the name as one `HostSentence` and any assignment as a second, each with its own ID,
built from the same escaped values as the row. Pass `describe` false and no focus handle. `pinned_subagents` needs the
window and context for this. Its one caller has both. Leave the shared tooltip's width and clipping alone. Use real text
for geometry. Check a 256-byte name with a 516-byte assignment (Claude joins two 256-byte texts) in a narrow window, and
the full accessible name.

Apply all three contract edits below alongside the corresponding code. Record the naming decision per R-SMCM7. Keep
current protocol version.

## Running this plan

First confirm the nearest Git worktree (including a .git file) or jj workspace containing the session belongs to
`scode/farhelm`. All project paths start there. On mismatch stop without writing even a log or trying an outer checkout.
The goal must start inside the project. Resolve the absolute path to log.md in the directory printed by
`cargo xtask records path plan/codex-child-names` and immediately invoke `agent-resumeable` on it. Start fresh only if
absent. Otherwise read it all, reconcile with the claim, open PRs, checkout and latest decisions and resume where work
stopped. Follow `plans/.agents/executing.md`, "Executing one plan", including the independent resume check.

### Resources

Immediately after resume and before delegating, start your own resource monitors. Resolve the scode-build-goal skill's
scripts/watchdog with realpath. Put farhelm-plan-codex-child-names-watchdog.json in the executing checkout's parent
directory outside the record. Sample every 60 seconds with a --path each for checkout, home, system temporary directory,
status directory and session scratch. Restart with added worktrees and build paths on other filesystems. Use default
alerts for free disk below 5 GiB (a quarter on volumes below 20 GiB) or below both 10% and 20 GiB, and available memory
including cgroups below both 10% and 4 GiB. Expect another alert per further quarter lost and one on recovery.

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

### Scope and review

Work directly in no-workhorse mode. Never activate, load or follow scode-galaxy-brain or scode-model-routing. Stop any
active routing under the required planning override. No lower model or effort for implementation. Same-model,
same-effort helpers are fine where useful, with separate workspaces for concurrent writers. The resume, blocked question
and report readers, spec and wording reviews required by `plans/AGENTS.md`, "Sub-agents this file requires", and the
designated PR reviewer are exempt. Use scode-harness-shellout for unavailable native models.

Before a substantial departure or repeated repairs, have a fresh reader at your own model and effort reassess the need.
Give them the request, decisions, outline, diff, proposed change, motivation, simpler alternative ruled out and a
private findings path. Apply this charter.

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

Keep delegates within the outline. Return unapproved dependencies unimplemented with checks and gaps at handoff. Log
consequential choices and alternatives as DECISION. Remove unnecessary machinery while meeting the goal. Never ask in
conversation, even for optional work. Decide routine forks and log them. For expanded scope, weakened guarantees,
missing required evidence without an agreed fallback or a required authorization, continue independent work then block
under step 10. Reviews and log entries grant no permission. Put context and follow-ups in the report.

Use jjstack for a linear stack of small drafts on main@origin or this plan's own resumed PRs per step 6. Use
`plan/codex-child-names/<nn>-<short-name>`. Keep that base through delivery. Correct the owning PR even on resume.
Follow step 9 before each push. Never edit plans, website docs or screenshot scenarios, mark ready or merge. Apply root
AGENTS.md "Tests and validation", "Conventional Commits" and "Changelog fragments".

Before finishing each PR, require one fresh Opus High reviewer. Give the checkout root, range, acceptance criteria,
private findings file and verbatim test-authoring checklist where applicable. Review correctness, missed cases,
invariants, design fit, simplicity and idiomatic code. Report in descending severity with file, quoted code, problem and
smallest fix. Change nothing else or VCS state. Resolve findings before moving on.

Finish when all drafts together satisfy the evidence requirements and latest Decisions and pass review. Then follow step
11 for the whole stack and delivery. Reassess the effort in the report with a recommendation to proceed, narrow or stop.
Leave Status, direction, prior decisions, Review of codex-child-names and new TODOs to plan review.

Leave the effort brief to plan review. Reassess whether clipped or terse labels still need improvement in the delivery
report.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- R-K9N6P Use only the provider's documented fields for their intended display purpose.
- R-48XTJ Keep harness decisions in the Codex driver.
- R-569FE Defend against hostile agent output.
- R-BN9KY Treat supervisor and agent text as untrusted.
- R-D2MYX Require confirmed spawning before showing child work. Fetch no child history.
- R-N0Z5E Keep waiting, confirmed background work and incomplete tracking independent.
- R-ZE9PQ Preserve ancestry checks, stale-read fencing, three-row selection, assignments, clocks and live/snapshot
  consistency.
- R-PS4ZX Bound children and commands to 64 each and each label and assignment to 256 bytes.
- R-AE47K Keep all old formats readable with permanent goldens and real runtime adoption.
- R-HADPJ Refuse unreadable checkpoints safely without touching the host.
- R-FTVTY Keep frozen driver decoding strict and embedded stream decoding tolerant.
- R-2G0T3 Keep exact verified thread, turn and item for child decisions and preserve pending requests.
- R-BWGME Retire rows and decision origins on clear while naming and counting continuing work.
- R-A2BX8 Accept the session surface an earlier build supplied.
- R-6TQQR Review checkpoint changes against running-session compatibility.
- R-02TNB Keep the host's checkpoint opaque.
- R-D5JYH Preserve the host protocol, journal and limits.
- R-JS9B1 Preserve interoperability within the helm–supervisor protocol version.
- R-07RYQ Escape hidden characters including in accessible names.
- R-TVR0D Escape assignments and names everywhere.
- R-67S0N Use the host-text renderer and its layout conventions.
- R-7KPFS Use HostText for host values.
- R-BHA03 Keep shared escaping and isolation.
- R-V21EK Preserve direction isolation through wrapping.
- R-N9C6S Combine host and app text only through HostSentence.
- R-95RYK Use host sentences for hover and corresponding accessible text.
- R-MG4R6 Keep roster keys separate from authority. An assignment can carry or consist of a progress report.
- R-6A50T Replace the entire roster on attach and updates.
- R-77XBE Preserve unique positive keys and bounded text.
- R-7KWMV Keep at most three visible rows.
- R-3WY57 Preserve each child's own elapsed interval.
- R-N40W8 Preserve linked-child permission attribution and guards.
- R-YC4WY Leave an open form, its actions and Answer alone.
- R-3VV6W Leave the context reading's help as it is.
- R-WHJ9X Keep the surface dimmed and inert under the unreachable card. Its rows then give no hover help (R-F20D9).
- R-SMCM7 Record as the maintainer's decision only the task name without `/root/`, nested names, the fallback to the
  nickname and the assignment on hover. Put it in `spec-lore/HISTORY.md` and the supervisor module's history, citing
  R-P2FZ3 and R-ZE9PQ. The hover's other limits are this plan's choices.
- R-9AFFA Keep roster updates independent of transcript rows.
- R-7Q1B1 Add no tab stop.
- R-R6TZG Keep status accessible independently of hover.
- R-3G09N Use the layer manager.
- R-F4JWS Show one tooltip.
- R-KYSGE A redraw never changes help that waits or shows. A control drawn without help loses it, and gets it back under
  a resting pointer as if newly hovered.
- R-FF25S Restart the delay on pointer movement while waiting.
- R-7WYCK Use normal hover timing.
- R-2PSBB Use ordinary placement.
- R-SAMRN Key by domain identity.
- R-VE9DD Use real text for wrapping and clipping tests.
- R-S3PJN Keep one shared clock handle.
- R-QHC43 Keep the warning about work continuing after clear.
- R-42WBP Share tooltip ownership with focus.
- R-AVV1M Clip all help to the window height less eight pixels. The 280-pixel width and eight-line limit are for short
  help only.
- R-VVCRW Keep paragraph help within 440 pixels without a line clamp.
- R-GXHZE Keep shared placement.
- R-S87Y5 Ensure hover placement sees current bounds.

### Must change

These follow the settled task-name and hover behavior.

- R-ZE9PQ in the supervisor direct agent contract follows the maintainer’s task name preference. In the summary after
  “Show up to three linked workers and an overflow count outside history.” add “Name a Codex worker by its task path
  without one leading `/root/`, keeping nested names (sources and fallbacks in detail).” In the detail's “Codex
  children” paragraphs replace “Use the nickname, role or fallback path, and show an assignment only for a single
  recipient spawned by the root.” with “Name a child by its task path once verified thread metadata or an activity item
  naming that child supplies one, even in a late lookup whose status is stale. The latest path wins. Remove one leading
  `/root/` before bounding the name and keep nested names. Ignore a path that is `/root` or has nothing but whitespace
  before or after that removal. Until then use the nickname with the role if both fit, the nickname, the role or a
  stable number. A nickname or role replaces only the number. Accepted gap: a row adopted from an older build keeps its
  saved name until a path arrives. Names establish no identity. Show an assignment only for a single recipient spawned
  by the root.” Add test citations with implementation.
- CONTRACT/direct-agents.md R-P2FZ3. In the summary after “Pin live subagents above the activity line, with an overflow
  count. Claude's rows can include reported progress.” add “Name Codex's by task path when available, without one
  leading `/root/` and keeping nested names. Hover shows a row's name and any known assignment or progress, except while
  a request or form waits.” In the detail's “Pin up to three linked subagents” paragraph add after “The last tool it
  reported may already have finished.” “For Codex use the task path as the name when available (R-ZE9PQ). Remove one
  leading `/root/` and keep nested names. Hovering over a row shows its name and any supplied assignment or progress
  without opening the child. It shows nothing while a request or form waits.” Add test citations with implementation.
- crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md R-F20D9. Replace “Pin subagents above the line.” with “Pin
  subagents above the line on a live, open surface. Show the escaped name and any assignment inline, on passive hover
  and in full to assistive technology. Give these rows no hover help while the surface is inert or a permission request
  or form waits, and drop a row's help with the row (detail).” After “exposes both in full to assistive technology.” add
  “Show the hover text in paragraphs, clipped only by the window's height (R-VVCRW, R-AVV1M). Give no hover help while
  the surface is inert or a permission request or form waits, including a form put away. Drop pending and visible help
  when one arrives, and bring it back afterwards as R-KYSGE says. When a row disappears, even on a disconnect, drop its
  help in the same frame and never carry it over to another child. New text and clock ticks leave help that waits or
  shows alone (R-KYSGE). Hover adds no focus stop, click action or change to scrolling or row height.” Keep the rest of
  the paragraph. Add test citations with implementation.

Follow execution step 11 for whole-stack review and .agents/spec-compliance-review.md "Repeating a review". Block on any
unlisted change needing the maintainer. Verified local text and spec repairs do not restart ordinary review, scope
reassessment or unaffected runtime checks.

### Concerns

- R-3BX7G no new wire semantics, label stays opaque.
- R-6D400 yes, R-ZM4W8 yes, R-QMPWJ yes for older host checkpoints. Inspected terminal-host, agent-host, supervisor
  hosts, direct_agent, terminal emulator, stores, running-sessions, durability-and-upgrades and settings boundaries.
  Only the supervisor reads this opaque checkpoint. Older checkpoints keep their labels, no format change.
  Running-session path trigger present. No new dependency needed.
- R-RDJKN no website fetch. R-C5698 no install, updater, bundle or published layout change.
- No CLI, agent terminal, credentials, outbound connection, destructive operation, new trust decision or shared
  harness/provider branch. Short UI operations not applicable, hover launches no work.

## Release note

No release note needed.

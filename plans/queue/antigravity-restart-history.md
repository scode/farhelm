# Recover Antigravity history on Restart

## Outcome

After a host reboot, Restart should show the earlier messages Antigravity can return and let the user continue the same
conversation. Today a user can receive an answer about yesterday's work yet see only today's messages. Fix this now
independently of the shared SQLite history roadmap. One plan, one focused supervisor PR including specs, coverage and a
fix fragment. No new durable message store, client, wire or application settings. No change to terminal agents, Codex or
Claude, recall policy, trimming, paging, unrelated permission work or normal reconnect.

## Implementation and acceptance

1. Trace service/core/direct_agents.rs restart_carry and carry_at_close. Use LaunchPlan.restart including Restart with a
   selected ID, not a named first launch. In direct_agent.rs initial_checkpoint inspect the final CarriedRun.transcript
   before appending warnings. Match events exhaustively. A prompt, reply, thought, tool call or settled request or form
   counts as conversation. Metadata, plans, gaps, notices including errors and checkout output, exits, separators and
   the prompt record alone don't. Never repurpose CarriedRun::has_history. Leave the unreadable existing host refusal
   and clear races intact. Scope method choice to the ACP driver, never a harness switch in shared code. Save the choice
   and fallback phase across adoption before initialize, mid-load and mid-resume. Follow the checkpoint rule below. Do
   not reissue journaled calls.
2. For that case only, if loadSession is true, open the exact saved ID with session/load even when resume is offered.
   Use the existing open_with and load machinery, directory, MCP list and adapter metadata. With resume only, resume.
   With neither, fail as today. Keep resume first and today's fallback for carried history and named first launches. New
   chats and /clear keep session/new. With only load, preserve current behavior. Do not request both in parallel or
   resume after success, even on empty replay.
3. For any error reply to that first load, if resume is offered, discard partial replay, restore the set-aside
   transcript and warnings and resume the exact ID once. Clear replay-only calls, requests and temporary state before
   continuing. Audit Rehydrate::Failed which currently assumes the run ended. Invalidate stale viewer snapshots. Warn
   once only when resume reaches readiness before dispatching held input. Say any earlier messages could not be shown.
   If both fail give just the combined failure. Save the first error bounded on the fallback call like
   LoadSession.after_resume, never bounce to load if resume fails, report both failures. Wrong or malformed ID, lost
   output or agent exit remain failures, never grounds for switching IDs. No automatic prompt retry. If a preferred load
   ends without success or an explicit error reply (including a hang, exit, lost stream or wrong or malformed ID), let
   the next user Restart use resume first while the supervisor retains evidence of that interrupted attempt for that ID.
   Do not add a wall-clock timeout or a new database. A later reboot can lose this evidence. After an explicit error
   from both, ordinary retries remain possible. If a preferred load succeeds with no conversation content, show a single
   informational notice that Antigravity returned no earlier messages. Use the replay transcript before adding local
   warnings. Never claim deletion or completeness.
4. Use existing replay isolation. Publish the replay once on success with warnings once, no duplicate carry or extra
   separator. Preserve retained prompt warnings, Up recovery for undelivered messages, truncation and gap semantics.
   Never treat historical requests, permissions, config changes, tool activity, prompts or timestamps as current
   authority, live work, new delivery or fresh time. Keep Guarded and model checks, cancel old requests, gate queued
   input until setup completes. Exercise pending input, disconnect and a second Restart before the reply. No stale
   partial history on failure.
5. Test with the existing scripted ACP peer and real restart path. Create and capture an ID, remove the old runtime as
   after reboot, reopen from persisted selection with both capabilities. Assert exact outbound order and identity,
   previous prompt and reply visible once, continued next turn in the same conversation. Contrast warm Restart, warnings
   only, named start, new chat, load-only, resume-only, neither and failed warm resume. Include clean rejection then
   successful/failed resume, partial replay then rejection, mismatched IDs, empty replay, supervisor adoption before
   initialization and mid-load, permission replay, clear, truncation and ordinary live turn. Verify accepted old
   checkpoints. Run focused tests with the repository recorder and applicable static checks.
6. Scripted evidence is required. Verify against a disposable real conversation first only with separate explicit
   authorization for vendor turns and an isolated supported setup. Otherwise record that live replay is unverified,
   without blocking the scripted fix. No upgrades, production sessions or private history. A demonstration must
   establish earlier user and assistant text, never just model recall. If actual replay is incompatible, surface the
   limitation and reassess before claiming success. Follow the official ACP session setup and load semantics. No private
   protocol.

Use Opus High for independent implementation review.

Extend crates/farhelm/tests/e2e/direct_agents.rs restart_after_reboot_keeps_the_viewers_model_and_effort to assert load
once, no resume, original prompt and answer once and saved settings intact. Teach
crates/farhelm-fixtures/src/fake_acp.rs to return the test exchange via isolated fixture state without changing
defaults. Exercise errors and empty replay in the existing driver harness. Cover a warning-only failed start then retry,
a user Restart interrupting replay and adoption between fallback send and answer. Keep warm restart coverage. A
never-prompted chat and Restart just after clear also try load if available. Verify conditional wording, and no warning
left after a failed fallback and successful retry. Exclude turn markers, refusals, queue, phase, pending and subagent
updates from the conversation test. Use the existing adapter for any harness name. Run the required user-facing text
review before delivery. Already restarted sessions with newer messages stay as they are. State this in delivery and
changelog.

### Interrupted replay

Keep the ID of an interrupted preferred load in driver state, CarriedRun and Recovery independently of pending calls,
including read_host_run until ready for that ID. Do not carry it across a clear or apply it to a different target. Track
it through restart_decision, carried_run, finish_host_read including an exit during replay, recovery and carry_at_close.
Keep the decided evidence wherever that branch keeps the decided transcript. When retrying by resume, warn once at
readiness before dispatch that the previous attempt to show history was interrupted. If that resume fails, retain the
ordinary load fallback. Phrase carried notices as past events so they remain true after a successful retry. Test
interrupted load → resume with warning → Restart without new content → load again, and both methods failing then
successful retry. Include a named cold Restart and preserve a_named_restart_with_resumes_the_named_conversation
unchanged. Update the reboot test's explanation when reversing both assertions. Report the possibility of an older gap
after chatting on the retry.

## Execution

Start in the checkout the session began in. Confirm its nearest worktree or jj workspace belongs to scode/farhelm before
writing anything. Stop on mismatch. Use repository-relative paths. Resolve log.md under the directory from
`cargo xtask records path plan/antigravity-restart-history`. Immediately use agent-resumeable there, reading the
existing log in full and reconciling the claim, open PRs and latest decisions before continuing. Follow
`plans/.agents/executing.md`, "Executing one plan", including its independent resume check.

### Resource checks

After resume and before delegation use the scode-build-goal skill's scripts/watchdog resolved with realpath. Place
farhelm-plan-antigravity-restart-history-watchdog.json in the executing checkout's parent directory outside the record.
Sample every 60 seconds with a --path for the checkout, home, system temporary directory, status directory and session
scratch. Restart the sampler with additional paths for worktrees and build directories on other filesystems. Use the
default alerts for less than 5 GiB free (a quarter of smaller volumes) or under both 10% and 20 GiB, and available
memory including cgroups below both 10% and 4 GiB. Expect a further alert on each quarter lost and on recovery. Record
all handles and paths in the log.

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

### Delivery

Work in no-workhorse mode. Never load or follow scode-galaxy-brain or scode-model-routing. No delegation to weaker
models or lower effort. The resume, blocked-question and report readers, spec review and wording review required under
`plans/AGENTS.md`, "Sub-agents this file requires", and the designated PR review are exempt. Use separate workspaces for
concurrent writers. Use scode-harness-shellout for unavailable native reviewers.

Before any substantial departure or another round of repeated corrective reviews, give an independent fresh reader the
request, decisions, outline, diff, proposed change, reason and simpler alternative ruled out. Name a private findings
file and give this charter.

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

Remove unjustified complexity. Keep helpers within the outline and have them flag unapproved dependencies without
building them. Record consequential decisions with alternatives as DECISION in the log. Never ask in conversation.
Settle routine choices and log them. If scope, weaker guarantees, required evidence or authorization needs a decision,
finish independent work then block under step 10. Reviews do not authorize changes. Put follow-ups in the report.

Use jjstack on main@origin or this plan's resumed stack, per step 6. Use bookmarks
`plan/antigravity-restart-history/<nn>-<short-name>`. Correct the original PR even on resume. Follow step 9 before each
push. Keep PRs draft through delivery. Never mark ready or merge. Do not edit plans, website docs or screenshot
scenarios. Follow AGENTS.md for validation, commits and changelog. Remove the covered TODO in the final code PR.

Before finishing each PR require one fresh-context Opus High reviewer. Supply the range, goal, private findings path and
verbatim test-authoring checklist where applicable. Review correctness, unhandled cases, invariants, acceptance
criteria, design fit, simpler approaches and idiomatic code. Write findings in descending severity with file, quoted
code, issue and smallest fix. Edit nothing else or VCS state. Address findings before proceeding.

Finish when every draft exists, meets the goal and latest Decisions and passes review. Complete step 11 for the whole
stack and delivery. Report what replay actually restored and recommend the next scope. Leave the brief, Status,
direction, decisions, Review of antigravity-restart-history and new TODOs to plan review.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- Same conversation, never a fresh one: R-75ND8, R-3XDE5, R-3VMY2, R-H4XZZ, R-0ASFV, R-NWSAY.
- What Restart carries, and unreadable hosts: R-BQ832, R-BPTZ2, R-KTME5, R-8Y3CF, R-KZ016.
- Prompt record, undelivered list, warnings once, no resend: R-ACCKR, R-650Q4.
- Replayed requests, forms and calls are not live: R-2G0T3, R-FW5K0, R-5B6V2, R-3WY57, R-6A50T.
- Guarded before the first turn: R-3CZP5. `/clear` uses `session/new`: R-BWGME.
- Viewers reattach, bounds hold: R-ZE9PQ, R-PS4ZX.
- Checkpoint discipline: R-HADPJ, R-FTVTY. Failed starts: R-N0Z5E. Named starts: R-JE2Q9, R-CGZ9J.
- No history store, so these stay true: R-VVYHG, R-8D35C.
- Keep existing harness routing and event boundaries under R-K9N6P, R-48XTJ, R-CWSC0 and R-0GZCQ. Preserve the existing
  replay recall limitation (R-A70GF).

- R-75ND8, R-3VMY2: Restart preserves and continues exactly the session's own conversation.
- R-3XDE5, R-0ASFV, R-NWSAY: never a fresh start or another conversation in place of a failed continuation.
- R-H4XZZ, R-S249S, R-K9YVJ: identity only from the accepted opening reply. A failed attempt leaves the capture alone.
- R-TK73X: warm Restart keeps the transcript above one separator. An interrupted or failed load gives back the set-aside
  transcript. Unready runs' warnings show once below the newest separator. Undelivered messages carry without a
  transcript.
- R-RG0ME: a warm named Restart with… keeps the carried transcript and resumes the named ID.
- R-KZ016, R-8Y3CF: refuse, with nothing stopped, while the old conversation exists but cannot be read.
- R-BPTZ2: conversation and transcript stay a consistent pair across a racing clear.
- R-ZHVGQ, R-2AHS7: consent before stopping work, rechecked at close.
- R-A2BX8: every checkpoint an older build wrote stays adoptable.

### Must change

Routine edits covered by the maintainer's request, each with a `spec-lore` history entry.

**R-A6JEC summary** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`)

- Current: "A named start continues by resume or load or fails (uncontinuable runs capture nothing new …)"
- Proposed: "A named start or Restart continues by resume or load or fails. A Restart with no conversation to carry
  tries load first when available, except after an interrupted attempt (detail). " Keep the existing failure conditions.

**R-A6JEC detail**

- Current: "…continues it by `session/resume` when the agent advertises that, and otherwise, or when the resume fails,
  by `session/load`."
- Proposed: keep it and append: "The exception is a Restart whose carried transcript holds no conversation content from
  any conversation, as after a reboot. When the agent advertises load, it loads first even if resume is offered, so the
  earlier messages show. If the agent answers that load with an error and offers resume, drop any partial replay, resume
  the same conversation once and warn at readiness that any earlier messages could not be shown. Notices, warnings, a
  separator and the prompt record are not conversation. The choice is made when the run is created and survives
  adoption. A run never returns to the method it tried first. Only on a Restart with no conversation content to carry,
  say once if a successful replay holds no conversation content."
- Limit "a failed load's included" and the failed-run wording around it to a load that ends the run.
- Keep the "one tried last fails" and other-conversation sentences.

- **R-TK73X summary**, after "…replay of the conversation.": "When nothing of a conversation is left to carry, as after
  a reboot, Antigravity (Farhelm) asks the agent for that replay if it can load (refused, empty and unfinished replays
  in detail)."
- **R-TK73X detail**, first edit: "When its protocol can resume the conversation and the previous run's transcript holds
  conversation content, that transcript stays and…"
- **R-TK73X detail**, second edit: "When it can only load the conversation, or the transcript holds no conversation
  content and it can load, the agent replays…"
- **R-TK73X detail**, add: "The replay may be incomplete. On a Restart with no conversation content to carry, Farhelm
  says when the agent returned no earlier messages. If the agent refuses it but can resume, the conversation continues
  without its earlier messages, with a warning. If Farhelm still knows the previous attempt to load this conversation
  was interrupted, the next Restart resumes first where the agent can, with a warning at readiness that any earlier
  messages are not shown, so that a load that hangs cannot keep the user out of the conversation."
- **R-KZ016 detail:** "the next Restart has no old transcript to carry (see R-TK73X for Antigravity replay)".
- **R-8Y3CF detail**, append: "A directly integrated agent's transcript is lost with its host too (see R-TK73X for
  Antigravity replay)."
- **R-A6JEC detail**, add: "An interrupted preferred load includes exit, lost output or an unusable or wrong ID. Fail
  that attempt. When Farhelm retains this evidence for the same ID, resume first if possible and warn only upon
  readiness. Clear the evidence at readiness or an ordinary load answer."

- R-TK73X: "A run whose host is gone hands on only what it says about its prompts and whether its attempt to load the
  conversation was cut short (R-KTME5)."
- R-A6JEC: "When the host is gone, only the prompts and an unfinished load are accounted for (R-KTME5)."
- R-KTME5 summary, last sentence: "Its prompt record, undelivered list and any unfinished load of the conversation
  survive the loss of its host while the supervisor still holds them."
- R-KTME5 detail, after the prompt-record sentence: "It also carries the ID of a conversation whose load that run never
  finished, so the next Restart can resume it first (R-A6JEC). A supervisor restart or reboot after the host is gone
  loses this."

**R-AE47K summary and detail**

- Current: "Write format 14…" and "This build writes format 14."
- Proposed summary. "Format 14 adds optional run-scoped permission history. Write format 15, which adds the load-first
  choice, the attempted load and bounded error on fallback, and the ID of an interrupted preferred load. Refuse these
  under earlier headers even if false or null. Keep all previous readers."
- Detail. This build writes format 15. Formats 11 through 15 can name Codex. Earlier checkpoints keep resume first.
  Check raw field presence in object and positional encodings, restore bounds on errors and reject ACP-only state for
  unrelated drivers. Check ranges ending at 13 against state_fits_format and make ongoing limits explicit. Retain all
  previous goldens. Verify module ownership of v14 and claim new goldens. Link both sets of tests from the rule. If 15
  is taken use the next free number throughout.
- Record product changes in spec-lore/HISTORY.md and module changes in the corresponding direct_agent and host_launch
  histories.

Link the new reboot and fallback tests from R-TK73X and the host loss test from R-KTME5. Keep the existing choice of
replacement on load and carry on resume in the rule history. Update stale module and restart comments and enforcement
links with the code.

### Concern checks

- Wire or protocol: no.
- Persisted format: yes, checkpoint 15.
- Restart or running sessions: yes, adoption during opening. Old checkpoints keep resume first.
- Installer or updater: no.
- CLI or agent-visible: no CLI change. The agent sees load where it saw resume.
- Outbound, credentials, trust, destructive actions: no.
- Per-harness branch: no, if kept in the ACP driver.
- Short UI operation: no new action.

## Release note

No release note needed.

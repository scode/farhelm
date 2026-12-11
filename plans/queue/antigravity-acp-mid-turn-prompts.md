# Plan: send prompts to Antigravity (ACP) while a background command holds its turn open

This is a plan in Farhelm's planning queue (`plans/AGENTS.md`). It is a goal file written for an unattended run: the
session that executes it has none of the planning conversation's context, so everything it needs is here or in the files
this plan names.

## The goal

A prompt typed in an Antigravity (ACP) session must reach the agent even while a turn is open, instead of sitting
`queued` until the turn ends. Today it can sit there indefinitely: `agy acp` answers `session/prompt` only once every
background command the agent started has exited, so a turn that started a long-running server (or a blocking wait on the
user) never ends from Farhelm's point of view, and the desktop app's local prompt queue never drains. Escape only drops
the queued prompt.

Make Farhelm send a prompt to Antigravity (ACP) at once while a turn is open, in the supervisor's ACP driver (for
prompts typed in the desktop app and for prompts other agents deliver) and in the desktop app's prompt queue. Whether an
agent takes a prompt mid-turn is a per-harness answer; every other ACP agent keeps today's queueing.

Acceptance criteria:

- In an Antigravity (ACP) session, a prompt typed while a turn is open and no permission request is pending goes to the
  agent at once: it shows as `sending…` and then as sent, never `queued`, and the agent receives it as a
  `session/prompt` while the earlier prompt is still unanswered.
- A prompt another agent delivers (R-D4659) to such a session goes to the agent at once too, rather than waiting in the
  supervisor's queue behind the open turn. (`farhelm agent prompt` is turned off at the helm, R-JWP00, so this is shown
  by supervisor-level tests only; nothing in this plan turns the verb back on.)
- The earlier turn ends in the transcript when the new prompt goes out, as a finished turn, and the tool calls it left
  running (a background command) are not marked cancelled: they stay running and finish under the new turn when the
  agent reports them. The session never reads Idle between the two turns, so no turn-finished sound or alert fires.
- While a permission request is pending, a prompt typed or delivered waits as today (locally in the app; a delivered one
  is refused while the agent waits on the user, as R-D4659 already says).
- Any other agent behaves exactly as today (local queue in the app, supervisor queue for delivered prompts), and so does
  a session whose state predates this change until its next start or Restart.
- The spec tree and the docs pages tell the truth afterwards, with the approved product rule texts (see
  `## Spec compliance`).
- The TODO.md entry "Stop queueing prompts behind Antigravity (ACP)'s background commands" is removed by the stack's
  last code PR.

## Background the executor needs

This was diagnosed by hand on 2026-12-10, outside Farhelm, by speaking ACP to a throwaway `agy acp` (version 1.5.28):

- Holding: asked to start `sleep 40` in the background and reply, the agent replied (`STARTED`) at about 12 s, then woke
  itself when the command finished at about 47 s, wrote a follow-up, and only then (about 50 s) answered the prompt with
  `end_turn`.
- A second prompt while the first is held, agent idle: agy at once answered the first prompt with `stopReason`
  `end_turn`, handled the second (`SECOND`), and kept the background command running; the command's completion and the
  agent's follow-up arrived inside the second turn, which agy answered only after that.
- A second prompt while the agent is still generating (about 4 s in): agy at once answered the first prompt `end_turn`
  (with no usage block) and carried on, handling both requests in one continued run.
- `session/cancel` while a background command holds the prompt: agy reported the command's tool call `failed` ("Command
  was terminated by signal or canceled"), answered the prompt `cancelled`, and the `sleep` process was gone.
- A command's `tool_call` carries `rawInput` with `CommandLine`, `IsDaemon` (false for the `sleep`) and
  `WaitMsBeforeAsync` (500). Daemon commands were not studied.
- Not probed: what agy does with a new `session/prompt` while one of its permission requests is pending. This plan
  avoids depending on it (see Decisions).
- `agy acp` 1.5.28 answers `initialize` with `agentInfo` `{"name":"Antigravity ACP Server","version":"1.5.28"}` and
  `protocolVersion` 1, also when asked for 2.

ACP version 1 does not define a prompt sent while another is unanswered
(https://agentclientprotocol.com/protocol/prompt-turn says only that once a turn completes the client may send another),
so this is Antigravity's own behavior, which is why it is a per-harness capability rather than a change for every ACP
agent. An open-source client that drives `agy acp`, T3 Code, makes the same choice from the same observation (it notes
that 1.5.0 steers a running turn with the next prompt and that 1.4 queued it). ACP version 2 (in preview) fixes this in
the protocol; TODO.md's mid-term entry "Adopt ACP v2's prompt lifecycle and background work once harnesses ship it"
tracks that and is out of scope here.

## Decisions

Settled by the maintainer on the planning questions page (2026-12-10), or by the planner from a repository rule where
marked:

- **The rule changes are approved** with the texts in `## Spec compliance`: the direct-agents rule R-ATSYP gains the
  mid-turn exception, and the Antigravity part gains a rule that Antigravity (ACP) takes prompts mid-turn.
- **Turn header and session status stay as they are.** While only a background command holds Antigravity's prompt open,
  the turn header keeps showing the turn as working, the session row keeps showing Running, and no turn-finished sound
  or alert fires. This is an accepted gap recorded in the new Antigravity rule's detail. Inferring that the agent is
  really idle is a separate TODO entry ("Plan follow-ups": "Show an Antigravity (ACP) turn held only by background
  commands as idle"), not this plan's work.
- **Escape is unchanged.** With an empty editor and nothing queued, Escape (and Ctrl+C) cancels the running turn, and
  for Antigravity that also ends the agent's background commands. With prompts no longer queueing, that is nearly always
  what Escape does in such a session; the new Antigravity rule's detail says so.
- **No version check** (planner, from R-J5SR4 in `CONTRACT/agent-integration.md`: a harness version is supported only
  until a newer release has been out two weeks, and no code supports older ones). Antigravity's adapter says yes for
  every version; the older behavior (1.4 queued, per T3 Code) is long outside the support window.
- **Nothing goes mid-turn while a permission request is pending** (planner, from the spec-compliance review): a viewer's
  prompt then waits in the app's local queue (and the driver queues one that reaches it), and a delivered prompt is
  refused as R-D4659 already says. Nobody has checked what agy does with a prompt during a pending request, and the user
  answers the ask bar first anyway.
- **A turn with a cancel already sent keeps queueing** (planner): agy answers a cancel promptly and the turn ends as
  cancelled, so the next prompt goes after it and the transcript never calls a cancelled turn finished.
- **An uncertain turn (after an output gap) takes a prompt mid-turn like any other** (planner): ending it locally is
  what a cancel already does for it (R-2G0T3), and its late answer is ignored either way.
- **No protocol bump, unless the spec rules require one** (planner, from the spec-compliance review): the new flag is an
  optional field skipped when false, which an older receiver ignores harmlessly, so by R-GHG95 it is additive. A desktop
  app and a supervisor on different builds then fall back to today's queueing. Decide under R-GHG95 and R-BHMV9 and log
  the DECISION; bump only if they show the field is not additive.
- **No release-note highlight** (maintainer): Antigravity (ACP) is experimental. The PRs still leave their changelog
  fragments.
- **Review gate: gpt-6.2-sol at high effort** (maintainer), see `## Review gate`.

## Requirement sources

Keep these apart; a reviewer may challenge the planner's reading of the request, not only check the plan against it.

1. The maintainer's request (2026-12-10), after the diagnosis above: do the short-term option, "a per-harness 'accepts a
   prompt mid-turn' flag for Antigravity", with Farhelm sending prompts right away instead of queueing them. The TODO.md
   entry "Stop queueing prompts behind Antigravity (ACP)'s background commands" is its record, including its "Points to
   settle" sentence (the turn header, output with no prompt open, Escape), which the Decisions above settle. The
   maintainer asked that an ACP drift-test system be a separate Near term TODO entry, not part of this plan. Their
   answers on the questions page are the Decisions marked as theirs.
2. Binding repository constraints: the module spec tree (see `## Spec compliance`); `AGENTS.md`, "Code rules" (per-
   harness behavior lives in the places `crates/farhelm-supervisor/src/agent_kind/mod.rs`'s module docs map, here the
   ACP adapter trait in `crates/farhelm-supervisor/src/direct_agent/antigravity.rs`, R-CR9TC, R-48XTJ); the stream's
   events name no protocol or vendor (R-MG4R6); checkpoints stay readable forever (R-AE47K, R-FTVTY); R-J5SR4's support
   window.
3. Planner proposals, each with its reason, in the outline below and the Decisions marked as the planner's.

## Implementation outline

The existing path to extend is the supervisor's ACP driver (`crates/farhelm-supervisor/src/direct_agent/acp.rs`), its
per-harness adapter trait `AcpAdapter` (`crates/farhelm-supervisor/src/direct_agent/antigravity.rs`), the direct-agent
stream types (`crates/farhelm-proto/src/direct_agent.rs`), and the desktop app's direct-agent view
(`crates/gui/farhelm-gui/src/direct_agent/view.rs`, its "Prompts and the queue" module docs and `can_send`).

- **The capability.** A new `AcpAdapter` method says whether the agent takes a prompt while one is unanswered.
  Antigravity's adapter says yes, with no version check (Decisions). No `kind == X` or `matches!` over harnesses
  anywhere (`AGENTS.md`, "Code rules").
- **Where the answer lives.** A flag in the advertised session metadata (`SessionMeta` in
  `crates/farhelm-proto/src/direct_agent.rs`, a `#[serde(default)]` bool skipped when false, named without any protocol
  or vendor word, R-MG4R6). The driver sets it when the session opens and reads its own decision back from the meta,
  with no second copy as a separate driver-state field. The meta already reaches viewers as `SessionMetaUpdated` and in
  every snapshot, and survives supervisor restarts in the checkpoint's tolerantly read part (R-FTVTY), so no frozen
  checkpoint field changes, the format-1 golden blobs stay byte-identical (never regenerate them, R-AE47K), and an older
  checkpoint restores with the flag off (that run keeps queueing until its next start). If the spec rules show this home
  is wrong, choose another that keeps R-AE47K and R-FTVTY, and log the DECISION. Protocol version: see Decisions.
- **The driver.** When the flag is on, the session is ready, a turn is open, no permission request is pending and no
  cancel has been sent on the turn, a prompt (a viewer's `SendPrompt` or a delivered one) is sent at once instead of
  joining the queue. In the same driver step, so no Idle is ever observed in between (R-N0Z5E): the open turn ends as
  `end_turn` with its prompt's request dropped (its later answer is then an answer to nothing, which the driver already
  ignores), its running tool calls carry over into the new turn instead of being reported cancelled (today's `end_turn`
  marks them cancelled and clears the list: give it a variant or parameter, not a second turn-ending function), and the
  new prompt's `UserPrompt` and `TurnStarted` follow. Every send is checkpointed with its input position first, as any
  send is (R-650Q4). Prompts still waiting in the supervisor's queue (startup, a pending permission, a cancel) go out in
  order, oldest first, before any newer prompt, and once the flag allows it they all go, not one per turn end: today
  `send_queued` sends one per call and the initial-prompt startup step never calls it, so check both paths.
- **The desktop app.** When the session metadata carries the flag and no permission request is pending, `can_send` no
  longer waits for the running turn nor for the gap between `UserPrompt` and `TurnStarted`; it still sends one prompt at
  a time and waits for each to come back as `UserPrompt`, so order holds and no prompt is ever resent (R-A70GF). Escape,
  Ctrl+C and the reattach settling of a prompt in flight are unchanged. Check what the editor's hint and queue count
  say.
- **The fake agent.** The fake ACP agent (`crates/farhelm-fixtures/src/fake_acp.rs`) already holds a turn with a running
  command (`run` with `await` or `slow`). It lacks agy's handling of a `session/prompt` that arrives while another is
  open (today it runs the second nested and answers it before the first): teach it to answer the open prompt `end_turn`
  at once and carry on under the new one, keeping a command it left running alive into the new turn, behind a flag so
  other tests keep today's behavior. Supervisor tests (`crates/farhelm-supervisor/src/direct_agent/acp/tests.rs` and the
  runtime tests), a pinned stream sample with the flag set (`crates/farhelm-proto`), the desktop app's view tests
  (`crates/gui/farhelm-gui/src/direct_agent/tests.rs`) and, where it adds evidence, one end-to-end test in
  `crates/farhelm/tests/e2e/direct_agents.rs` cover it. No test against the real agent: the ACP drift-test system is a
  separate TODO.md entry.
- **Output with no prompt open.** Out of scope (the TODO entry's "Points to settle"): an agent that wakes with no prompt
  open (a finished daemon command, say) keeps today's handling. Check that this change does not make it worse and say
  what you found in the report, including that a daemon command outliving a turn's answer still shows as cancelled.
- **Specs and docs.** The edits `## Spec compliance` lists, each in the PR whose code makes the old text false, and the
  docs pages that become untrue: `website/src/content/docs/docs/using/work-in-a-session.mdx` ("Send prompts": the
  `◌ queued` wording, the queue count, Escape), `website/src/content/docs/docs/using/keyboard-shortcuts.mdx` (the
  Antigravity (ACP) table's Enter and Escape rows), and `website/src/content/docs/docs/agents/antigravity.md` (a caveat
  that a turn held only by background commands still shows as working). Read `website/AGENTS.md` before editing them;
  incidental docs edits start no preview and name the changed pages.

Suggested stack (the executor may reshape it, per PR discipline below): first the stream field, the adapter capability
and the driver change with the fake agent and supervisor tests, and the supervisor and proto spec edits; then the
desktop app's change with its tests, the product rule edits, the GUI spec edits, the docs pages, and the TODO.md
removal. Each PR leaves its changelog fragment.

## Scope reassessment

Before implementing a substantial departure from the outline above (a new subsystem, a new state machine for turns, a
second queue, a heuristic for detecting that the agent is idle, a change to how Escape or the session status works,
anything the Decisions put out of scope), run a fresh-context review at your own model and effort with this charter,
supplying the request, the Decisions, the outline, the current diff, and the proposed departure (what changed, why it is
necessary, which simpler alternative was ruled out):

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

A close reuse-versus-duplication call the plan did not foresee, with every option inside the agreed scope, is a routine
fork: decide it after the reassessment and log it as a DECISION. Repeated corrective reviews of the same component also
require reassessing whether it is needed before another repair round.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing the session's working directory (a `.git` file counts as well as a `.git` directory; the innermost one, and
an enclosing checkout is never tried after the nearest one fails). First confirm that one of its remotes points at
`scode/farhelm` (host, owner and name; SSH and HTTPS forms match, with or without `.git`). If not, stop before the
resume protocol, write nothing, and say to start the goal from a checkout of the project. Every project path in this
file is relative to that checkout's root.

## Resume protocol and the working log

The plan's working log is the record `plan/antigravity-acp-mid-turn-prompts`: after claiming the plan, run
`cargo xtask records path plan/antigravity-acp-mid-turn-prompts` from the checkout root, and the log is `log.md` in the
directory it prints (`plans/.agents/outside-files.md`, "Files outside the repository"). Right after the checkout check,
invoke the `agent-resumeable` skill with that log's absolute path. If the log exists, read it and resume where the
previous holder left off, cross-checking it against GitHub (the plan's open `plan/antigravity-acp-mid-turn-prompts/*`
PRs) rather than starting over; if it does not exist, this is a fresh start. Never create the log anywhere else.

## Execution mode

No-workhorse mode. No unit of your own decomposition goes to a weaker model or a lower effort than your own, and you
never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active when the
run starts, ask how to resolve that conflict before any dependent work (this mode was the default, not an explicit
choice); since you run unattended, that question is a block. Sub-agents at your own model and effort are fine and worth
considering when they are likely to finish the work sooner without costing quality (independent investigations,
implementation split across agents); concurrent agents that might conflict can run in separate jj workspaces whose
results you merge back. You own the stack and every PR. A sub-agent whose model is not available as a native sub-agent
type is launched through `scode-harness-shellout`.

The sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names are exempt from any no-delegation reading and
are not routed through galaxy-brain: the resume check, the cold reads of a Blocked question and of the report, and the
spec-compliance review (`.agents/spec-compliance-review.md`), which runs on every PR that edits a spec file before the
push that first carries the edit, and on the whole stack before delivery. The review gate and the scope reassessment are
not units of your decomposition either: the review gate keeps the model and effort demanded below, and the scope
reassessment runs at your own model and effort.

## PR discipline

Build a linear stack of reviewable PRs with the `jjstack` skill, based on `main@origin` (or, when resuming, on this
plan's own open PRs rebased onto it per `plans/.agents/executing.md`, "Executing one plan"; never another plan's PRs).
Bookmarks are `plan/antigravity-acp-mid-turn-prompts/<nn>-<short-name>`. PRs stay drafts: never mark one ready and never
merge. Err on the side of bite-sized PRs, but no churn: code added in one PR and deleted in a later one means the stack
should have been shaped differently. Within a run, a PR that needs correcting is restructured rather than corrected on
top, including PRs an earlier run built. Never edit anything under `plans/`; the plan's state moves only through the
queue script, as `plans/.agents/executing.md` describes. Commit messages and PR titles follow `AGENTS.md`, "Conventional
Commits"; each PR adds the changelog fragment `AGENTS.md`, "Changelog fragments", asks for. Validation follows
`AGENTS.md`, "Tests and validation", `.agents/validation.md` and `.agents/test-evidence.md`; test changes follow
`.agents/test-authoring.md`, whose full text goes verbatim to the reviewer of any PR that changes tests. Run
`python3 -B scripts/spec-for check` before creating or updating a PR that edits a spec file or adds, moves or deletes a
file. The last code PR removes the TODO.md entry "Stop queueing prompts behind Antigravity (ACP)'s background commands".

## Review gate

Before finishing any PR, delegate a review of its changes to a single fresh-context agent on gpt-6.2-sol at high effort,
as an explicit demand for that model and effort (the maintainer's choice). Launch it through `scode-harness-shellout`,
since that model is not a native sub-agent type of a Claude Code session (natively, if the executing harness offers it).
Its prompt names the root of the checkout you run in, the commit range or bookmark to review, the file its findings go
to, and carries this charter in full, since the reviewer has no other context:

> Review the changes in the given range for general correctness (bugs, unhandled cases, broken invariants, wrong
> behavior against the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the
> goal, and whether a simpler shape would), and idiomatic code for the languages involved. Report findings to the named
> file, most severe first, each with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and
> touch no version-control state.

Address what it finds before moving on. If the model is unreachable at run time, that is a block, not a reason to pick
another reviewer.

## Resource watchdog

Right after the resume protocol, and before the first delegation, start the `scode-build-goal` skill's watchdog to watch
memory and disk for the rest of the run, and act on it. It is mandatory: a full disk or an OOM kill ends a run
mid-implementation with no signal beyond a dead delegate.

- **What it watches.** The script is `scripts/watchdog` in the `scode-build-goal` skill's directory, resolved with
  `realpath` at run time. The status file is `farhelm-plan-antigravity-acp-mid-turn-prompts-watchdog.json` in the parent
  directory of the checkout you run in (derived as that skill's "Placing the files" derives the parent directory), never
  inside the record's directory; nothing creates it before the sampler does. Pass each watched path to `sample` as
  `--path`: the checkout's root, the home directory, `/tmp`, the directory holding the status file, your scratch
  directory, and any worktree or build directory the run later creates on another filesystem (restart the sampler with
  it added). Interval 60 seconds; the script's default alert levels.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout. Keep the two in
  step: whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`.
  An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event`, then the sampler with the same arguments as above,
  as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill and follow that
  entry), then run `check` and keep working. On the observer's callback, acknowledge it and arm a fresh observer; after
  a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a
  new one; then run `check` and act.
- **Acting on it.** An `ALERT` or `WORSE` line, or `check` reporting a resource short, is an instruction to act: stop
  launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill the delegate most
  likely responsible, and resume launches only once `check` passes again; if nothing the run owns frees enough, log the
  shortage as a blocker with launches paused. A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing
  on heartbeat age or an unreadable source) pauses new launches until monitoring is restored and `check` passes; stop a
  hung sampler (its Monitor, its wake-on-exit run, or the `pid` in the status file) before restarting it. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Verification.** In each session, before starting the real monitors, prove the mechanism on throwaway status files in
  your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler killed
  through its status file's `pid` is reported as an exit; a sampler with `--stall-after 2`, watched by its own observer
  armed first, produces `STALE` within two intervals. Stop the throwaway runs afterwards.
- **Fallback.** Without either mechanism, or when verification fails, say so in the log, run the sampler as a plain
  background process, and rely on `check` before launches and at boundaries. Do not poll the status file on a timer.
  Without `deno` there is no watchdog at all: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles, the status and watched paths, and the delivery mechanism in the log, and
  carry the watchdog's running state in every handoff note. When the status file's heartbeat is fresh at the start of a
  session, an earlier session's monitors are still running: stop them through the logged handles, or kill the `pid` the
  status file names, before starting your own. Run `check` before the first launch of a resumed session. Stop the owned
  monitors when the goal is done.

## Decision logging

Log major design decisions in the working log as they happen, under a scannable DECISION label, with the alternatives
considered, especially decisions that could reasonably have gone another way. The maintainer will ask for them later.

## Unattended fallback

You run unattended: you never ask the maintainer anything in conversation, not even an optional question or an offer of
more work, and use no harness question tool. Every fork is either decided and logged, or it is a block. Resolve routine
implementation forks within the agreed scope and log consequential ones as DECISION. Remove unnecessary planner-invented
machinery when the requested behavior and the repository constraints still hold. A material scope expansion, a weakened
guarantee, an omitted required behavior, or a rule change that needs the maintainer and that `## Spec compliance` and
`## Decisions` do not approve is a block: write the question per `plans/.agents/maintainer-writing.md` and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. A review finding or a decision log is not authorization.
Things the maintainer should know, optional extras and possible follow-ups go into the report's "things you should know"
and "open questions and possible follow-ups" sections, as statements.

## Done criterion

Every PR of the stack exists as an open draft and has passed its review gate, and the latest `## Decisions` entry, if
any, is satisfied. Delivering the report is the executor's closing step, not part of the goal; merging is the landing
monitor's.

## Spec compliance

The spec-compliance review ran at planning (2026-12-10) as two reviewers: shard 1 of
`scripts/spec-for crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/antigravity.rs crates/farhelm-proto/src/direct_agent.rs crates/gui/farhelm-gui/src/direct_agent/view.rs`,
and the lead, on that command's shard 2 together with `scripts/spec-for --part direct-agents`. Both reported "needs the
maintainer" for the two product rule changes below, which the maintainer approved on the questions page; every other
finding was fixed in this plan (the version gate dropped for R-J5SR4, mid-turn sending held while a permission request
is pending, the docs pages named, the spec edits listed). The execution-time review is required on every PR that edits a
spec file and on the whole stack before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). A
rule change this section does not list, if it needs the maintainer, is a block.

### Must change

Each edit is an explicit step in the PR whose code makes the old text false.

1. **R-ATSYP** (`CONTRACT/direct-agents.md`, root product part; maintainer-confirmed, so R-F64VS and R-4DGJ9 apply).
   Approved by the maintainer, 2026-12-10. Current summary: "Prompts typed while the agent works queue locally and are
   sent in order when the turn ends; `Esc` in an empty editor cancels the running turn or drops the last queued prompt."
   Approved summary, word for word: "Prompts typed while the agent works queue locally and are sent in order when the
   turn ends, except to an agent that takes a prompt mid-turn (its harness part says which), which gets each one at
   once, in order, ending its open turn there; `Esc` in an empty editor cancels the running turn or drops the last
   queued prompt." The detail section may add, without changing that meaning, that which agents take a prompt mid-turn
   is their harness part's, and that a prompt sent at once cannot be taken back with `Esc`. Reconcile its detailed
   contracts elsewhere in the tree (R-4DGJ9).
2. **New rule in `CONTRACT/harness-antigravity.md`**, "Antigravity (ACP)" section (root product part; mint an ID with
   the repository's rule-ID tooling). Approved by the maintainer, 2026-12-10, word for word. Summary: "Antigravity (ACP)
   takes a prompt while a turn is open: the prompt ends the open turn as finished, and commands the agent left running
   keep running into the new turn." Detail: "While only commands the agent left running hold its turn open, the session
   shows the turn as working and Running (accepted gap). Cancelling the turn, with Escape or Ctrl+C, also ends those
   commands. While a permission request is pending, a prompt waits as for any agent."
3. **R-D4659** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, module rule). Summary: a delivered prompt is
   sent at once to an agent that takes a prompt mid-turn and whose session is open (its open turn ends), otherwise
   queued behind a running one as today; the refusals (past 16 prompts or 128 KiB, while the agent waits on the user,
   has ended, or cannot be read) stay. Detail: replace the "The agent's own composer would queue a prompt typed during a
   turn" rationale with one that holds for both kinds of agent, and say the queue also holds prompts that arrive while
   the session is still starting. Add the missing "(Dormant: R-JWP00)" marker the review found.
4. **A module rule for what happens to the open turn** (same file, a new rule beside R-D4659 or a detail paragraph of
   it): when the adapter says the agent takes a prompt mid-turn and the session is ready, a viewer's or a delivered
   prompt is checkpointed and sent at once (R-650Q4); the open turn ends there as `end_turn` in the same step as the new
   one starts; its running tool calls stay running and finish under the new turn rather than being reported cancelled;
   the open prompt's later answer is ignored; nothing goes mid-turn while a permission request is pending or after a
   cancel was sent; an uncertain turn (R-2G0T3) takes one like any other; prompts that arrive while the session starts
   still queue and go, oldest first, when it is ready. Record the uncertain-turn and cancel-sent answers here or in
   R-2G0T3's detail.
5. **R-E4NJS** detail (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`): the runtime queues a prompt behind a
   running turn when its agent takes none mid-turn (R-D4659); that queue is still not a delivery receipt. Summary
   unchanged.
6. **R-MG4R6** detail (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`): the vocabulary gains whether the agent
   takes a prompt while a turn is open, which the supervisor's adapter decides rather than the protocol. The field's
   name contains no protocol or vendor word.
7. **R-F20D9** detail (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): a prompt typed while a turn runs shows as
   queued until it goes; to an agent that takes a prompt mid-turn it goes at once and shows `sending…` until it comes
   back. Summary unchanged.
8. **R-P8XKC** detail (same file): Enter sends the editor's text as one prompt, or queues it while a turn runs and the
   agent takes no prompt mid-turn (or a permission request is pending). Keep the editor's hint true.
9. **R-89Q4W** summary and detail (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): the oldest queued prompt
   goes out only while the attachment is live, the surface usable, the agent not ended, no prompt in flight and none
   held by the supervisor, and, unless the session's metadata says the agent takes a prompt mid-turn (and no permission
   request is pending), no turn running and none of ours relayed without its turn's start; one prompt in flight at a
   time still keeps the order. Also update the view's "Prompts and the queue" module docs.
10. **Docs pages** that become untrue (not rules, but named by the review's blast radius):
    `website/src/content/docs/docs/using/work-in-a-session.mdx`,
    `website/src/content/docs/docs/using/keyboard-shortcuts.mdx`, and a caveat on
    `website/src/content/docs/docs/agents/antigravity.md`.

### Must honor

- R-48XTJ, R-CR9TC, R-MVNCQ and `AGENTS.md`, "Code rules": the capability is an `AcpAdapter` answer; shared code and the
  GUI read a neutral flag and never compare harnesses.
- R-MG4R6: the flag's name and meaning name no protocol or vendor.
- R-AE47K, R-HADPJ, R-FTVTY: no frozen checkpoint field changes; the format-1 goldens and their views stay
  byte-identical and are never regenerated; any new frozen driver state would be a new format.
- R-650Q4: write-ahead checkpoint before every send, mid-turn included.
- R-N0Z5E, R-5SAXR: no Idle observed between the locally ended turn and the new one, so no turn-finished sound.
- R-2G0T3, R-CGZ9J, R-N40W8: pending permission requests stay true to what the agent asks; mid-turn sending is held
  while one is pending.
- R-6A50T: `UserPrompt` and `TurnStarted` only when a prompt goes to the agent; held prompts appear in every snapshot.
- R-7KWMV, R-77XBE: bounds unchanged.
- R-GHG95, R-BHMV9, R-62WE3, R-W3HK1, R-HECB1, R-5V0X2: the field is additive (no bump) unless those rules show
  otherwise, in which case a plain protocol bump with no compatibility shim; log which.
- R-A70GF, R-PXT0D, R-48NJ4, R-67S0N: one prompt in flight per viewer, never resent, everything escaped.
- R-ZE9PQ, R-HCKBW, R-5AZYG, R-ZD519: snapshots, refusals and the lifecycle claim through delivery unchanged.
- R-6Z7RJ and R-D4659's refusals: a delivered prompt is still refused while the agent waits on the user, has ended, or
  cannot be read, and past 16 prompts or 128 KiB.
- R-DBDAA and R-ATSYP's Esc clause: Escape and Ctrl+C unchanged.
- R-J5SR4: no code for agent versions outside the support window.
- R-JWP00: agent prompt stays turned off at the helm; the delivered-prompt path is tested at the supervisor level.
- R-B9WN9: raw terminal mode untouched; the direct surface stays experimental.

### Concern answers (planning checklist)

- Older or newer component sees something different: yes. The direct-agent stream's session metadata gains an optional
  flag (R-3BX7G; proto CONTRACT and its direct_agent child opened). Skipped when false, so the pinned JSON shapes and
  the checkpoint goldens are unchanged; add a pinned sample with the flag set.
- What survives a restart: yes. The flag survives supervisor restarts in the checkpoint's tolerant metadata (R-6D400,
  R-ZM4W8, R-QMPWJ; agent-host CONTRACT summary and the supervisor direct_agent CONTRACT opened). A session from before
  the change restores with the flag off and queues until its next start or Restart; a downgrade loses only the flag.
- Installer, updater, Mac bundle, release site (R-RDJKN, R-C5698): no.
- CLI surface agents are taught, or what an agent sees in its terminal: no.
- Outbound connection, credential flow, trust decision or destructive action: no new one. A mid-turn prompt does not end
  background commands (verified on agy 1.5.28); Escape's existing cancel does, unchanged and now stated in the new
  Antigravity rule.
- A per-harness branch outside the places "Code rules" names: no; the capability is an adapter method and the GUI reads
  a neutral flag. The fake ACP agent's new behavior is test-only.

## Release note

No release note needed.

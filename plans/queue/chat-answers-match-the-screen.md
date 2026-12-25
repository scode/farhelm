# Answers in the chat view

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

This plan starts only once `direct-agent-viewport-rendering.md` is on main: both change the chat view's code, its tests
and its rule file.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/chat-answers-match-the-screen` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/chat-answers-match-the-screen/` pull requests. If it does not
exist, this is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-chat-answers-match-the-screen-watchdog.json` in the parent directory of the executing
  checkout (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

In Farhelm's own chat view, a key or click acts only on what the user has seen. `/clear` never empties a conversation
that has just connected or reconnected and is not on screen yet. A late Allow never approves a newer request that reuses
an old number. The arrow keys always reach a permission request's answers. An answer outside the window cannot be given
until it is brought into view. A session from an older Farhelm that lost output, or may have, no longer offers Allow on
details that may be outdated.

Findings covered, by their headings in `TRIAGE_OUTCOMES.md`: `trailing-enter-clear-acts-on-unseen-reconnect.md`,
`trailing-clear-click-admitted-under-reconnect-card.md`, `stale-allow-approves-reused-request-id.md`,
`history-walk-blocks-permission-arrows.md`, `trailing-permission-option-off-window-counts-shown.md` and
`trailing-old-checkpoint-output-gap-ignored.md`.

## Acceptance criteria

- After a connect or reconnect, Farhelm's `/clear` does nothing until a frame showing the connected conversation has
  been on screen, uncovered. This holds for Enter on the highlighted row, Enter after an arrow pick, and `/clear` typed
  in full with the menu closed. The draft and its attachments stay, a note says why, and the next fresh Enter after that
  frame runs it. (`trailing-enter-clear-acts-on-unseen-reconnect.md`)
- A click on `/clear` that begins before such a frame runs nothing, also when the only frame drawn over the new
  connection was under the reconnecting card. (`trailing-clear-click-admitted-under-reconnect-card.md`)
- An answer, prompt, cancel or other input sent on an attachment made before the supervisor rebuilt its connection to
  the agent is refused and changes nothing. A take-back sent on one also changes nothing, but stays silent, as today. A
  prompt refused this way comes back to the user as any refused or cut-off prompt does.
  (`stale-allow-approves-reused-request-id.md`)
- After output was lost, a new permission request gets a number that no request in the lost output had, apart from the
  cases R-5B6V2 accepts, where the refusal above still keeps an old answer from reaching it. (same finding)
- Up never stops on a sent message that had only files and no text. With such a message in the conversation, Up and Down
  still move between a permission request's answers. A note about a returned prompt that had only files names or counts
  it and its files, but never says that it is in the history or that Up recalls it.
  (`history-walk-blocks-permission-arrows.md`)
- A permission answer whose button is partly or wholly outside the window's visible area is not given by a key or a
  click. The key press scrolls the button into view, sideways as well as up and down, and a fresh press then answers.
  (`trailing-permission-option-off-window-counts-shown.md`)
- When Farhelm takes over a chat session saved by an older version whose current run lost output, a waiting permission
  request keeps its title but offers only refusal, with a warning, and requests about tool calls Farhelm cannot vouch
  for are declined until the agent finishes its next answer. The same holds when the saved history was cut short, so
  that a loss in the current run cannot be ruled out. A session whose current run is saved whole and shows no loss keeps
  its Allow. (`trailing-old-checkpoint-output-gap-ignored.md`)

## Settled decisions

### The maintainer's decisions

- For the first four findings: "Ignore stray input everywhere" (2026-12-24): "a press counts only for what it began on".
  And: "As a principle, it is clearly correct. The only reason we would not fix something like this is if the
  consequences are tiny and it's a ton of complexity to actually make it completely correct." If one of these turns out
  to need a lot of complexity for a tiny consequence, block and bring it back.
- The agreed fixes are: "Run /clear only over a conversation that has been shown", for keys and clicks with the same
  check; "Refuse input from before the reconnect and don't reuse numbers"; "Leave file-only messages out of the Up
  history".
- For the off-window answer: "Always show it or say so" (2026-12-24), with "Require the answer to be inside the window,
  and scroll it into view".
- For older saved sessions: "Accept six, fix the outdated approval" (2026-12-24): Farhelm "withholds Allow when an older
  chat session lost output". "Treat such sessions as having lost details".
- 2026-12-24, on the planning page: withhold Allow also when an older session's history was cut short, so that Farhelm
  cannot tell whether output was lost. Long sessions that lost nothing pay this too, once.

### Repository constraints

- An answer applies only to the displayed request on the same connection, after the existing 400 ms guard (R-N40W8 in
  `CONTRACT/direct-agents.md`). Nothing here loosens the guard.
- Input acts on the frame shown or is ignored (R-G9KB0 in `CONTRACT/helm-connection.md`), and "shown" means a frame that
  went up, not one that was drawn (R-TS3VJ in `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`).
- Input is never sent again (R-PXT0D), and a take-back from before a rebuild is a silent no-op (R-HCKBW, R-ACCKR in
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`).
- Saved checkpoint formats are frozen and golden files are never regenerated (R-AE47K in the same file).

### The planner's choices

- The view keeps one record of which connection was last on screen, and both `/clear` fixes read it. A rule per path
  would leave typed `/clear` uncovered.
- Only Farhelm's `/clear` gets the check for keys. `/model` and `/effort` discard nothing, and the finding is about the
  loss.
- R-5NHH8 and R-XRNS6 stay as they are. They say that some early input may act, and R-YT23K keeps the guards the spec
  names.
- Refusing old input is done with a counter inside the supervisor, not a new field on the wire. The supervisor already
  knows which attachment an input came on. Prompts delivered by other agents are not tied to an attachment and keep
  their current path.
- For older saved sessions, a recorded loss anywhere in the current run counts, even if a later turn finished, because
  the saved turns do not show whether the agent really answered. The cost, once per old session, is Allow withheld for
  at most one more turn, and the tool calls running at the update shown as cancelled. Output lost before the agent
  started counts too.
- When a long conversation has dropped its oldest part and no Restart separator is left, Farhelm cannot tell whether the
  current run lost output, so it withholds Allow as if it had, at the same cost.

Agreed fallbacks:

- If the main row's scroll position cannot be reached from the chat view through per-window state, pass the handle down
  through the session pane and terminal set instead.
- If another plan has already put an equivalent "which connection was shown" record in the view, extend that one.

## Implementation outline

**`/clear` over a shown conversation.** In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, add a record of the last
shown connection next to `escape_frame`. A render of a surface that is live, not inert and without the reconnect card
registers a `when_shown` callback (`crates/gui/farhelm-gui/src/prompt.rs`) while the record does not hold
`self.connection` yet. The callback sets the record only if the view still has that connection live and uncovered, since
a covered redraw may have gone up in the frame's place (R-TS3VJ). Otherwise the next uncovered frame tries again. An
`ActionFrame` marks its snapshot without such a check, so it does not fit here. The record is never cleared: the count
only goes up, so an older one cannot match. `run_slash` is the single place `/clear` is dispatched. It refuses the
new-conversation command there unless the record equals `self.connection`, through the existing `refuse` path, which
keeps the draft and shows a note. `Slash::press` in `slash.rs` takes the same record in place of `shown_over`, which
reads a menu frame that may have been under the card and can then go. `Frame::connection` stays: `SlashMenu::recorder`
needs it before it admits a frame.

**Input from before a reconnect.** In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, count each installation
of a core in `SharedState`. `attach` returns the current count with the snapshot. `DirectInput` in
`crates/farhelm-supervisor/src/service/direct_stream.rs` keeps it, and viewer input carrying an older count is refused
under the same state lock that delivers it, except a retraction, which is dropped without a refusal. In `acp.rs`,
`on_gap` also advances `next_permission` by `GAP_CALL_STRIDE`, as it does `next_call` and `next_question`, and the
comments on the stride name permission requests too.

**File-only messages.** `history_entries` in `view.rs` skips an entry whose text is blank. That covers sent, held,
in-flight and handed-back prompts alike. The notes (`before_quote`, `more_unsent_text`, `others_unsent_text`) offer Up
only when a prompt they speak for has text, and say "in the prompt history" only of those.

**Answers outside the window.** `RenderedAsk::whole` also requires the button's snapped bounds to lie inside the visible
part of the window. The row that scrolls sideways is `main-shell` in `crates/gui/farhelm-gui/src/main_view.rs`; give it
a tracked `ScrollHandle` kept in per-window state. When an answer key is refused because the button is not whole, scroll
the options as today, and call `scroll_to_item` on the row's handle for `main-pane`. The pane always fits the window, so
that brings the button in; compute no distances. Leave the general focus reveal in `focus.rs` vertical-only.

**Older saved sessions.** When `checkpoint.rs` restores formats 1 to 6, look in the transcript after the last Restart
separator for an `OutputGap` or an `OutputLost` notice, or, with no separator left, for `earlier_omitted`, and tell the
driver. `on_restored` in `acp.rs` then takes the branch it already takes for an uncertain turn: `lose_tool_state`, and
dropping the waiting requests' details with `DETAILS_OUTDATED`, whose words become "may have been lost" so that they fit
every case. The turn itself is not marked uncertain. Formats 7 and later record the loss themselves.

No new persistent state, wire message or subsystem. Out of scope: Escape's own shown-frame record across reconnects, the
second-Enter and moving-button findings (separate plans), and approvals that hide text.

## Pull requests

1. **`plan/chat-answers-match-the-screen/01-clear-key-needs-shown-chat`**:
   `fix(gui): run /clear only over a conversation on screen`
   - Finding: `trailing-enter-clear-acts-on-unseen-reconnect.md`.
   - Adds the shown-connection record and the check in `run_slash`.
   - Rules: R-51AQN and R-QHC43.
   - Tests: a keyboard twin of `a_click_over_a_reconnect_in_an_unshown_frame_runs_nothing`, with one case each for the
     default highlight, an arrow pick and typed `/clear` with the menu closed. Each checks that nothing is sent, the
     draft and chips stay, and Enter works after the next shown frame. One case has the only frame under the reconnect
     card. One draws an uncovered frame for a key and covers the surface before it goes up: `/clear` still waits after
     the cover goes, until a frame is shown.
2. **`plan/chat-answers-match-the-screen/02-clear-click-needs-shown-chat`**:
   `fix(gui): ignore a /clear click begun under the reconnect card`
   - Finding: `trailing-clear-click-admitted-under-reconnect-card.md`.
   - Moves the click check to the same record.
   - Rules: R-51AQN.
   - Tests: a press after the card goes but before an uncovered frame is shown runs nothing on release; a press after
     that frame runs. The existing click-over-reconnect tests still pass.
3. **`plan/chat-answers-match-the-screen/03-refuse-input-from-old-attachment`**:
   `fix(supervisor): refuse chat input sent before a reconnect`
   - Finding: `stale-allow-approves-reused-request-id.md`.
   - Adds the installation count and the number stride.
   - Rules: R-HCKBW and R-2G0T3.
   - Tests: an Allow sent through an attachment made before a re-adoption is refused while the same request number
     waits, and that request stays pending. A retraction through one gives no refusal and no warning. A gap makes the
     next permission number differ from every one before it. A delivery from another agent still arrives after a
     re-adoption.
4. **`plan/chat-answers-match-the-screen/04-skip-file-only-history`**:
   `fix(gui): leave file-only messages out of the Up history`
   - Finding: `history-walk-blocks-permission-arrows.md`. Also removes the queued finding
     `trailing-escape-retracts-during-empty-history-walk.md`, whose only cause is an empty entry in the walk; first
     confirm that no other blank entry can be reached, and if one can, narrow the finding instead.
   - Rules: R-F8PMQ, R-A70GF and R-1S9PD, one clause each.
   - Tests: with a file-only message sent and a request waiting, Up then Down moves the highlighted answer and Enter
     answers the highlighted one. Up from a draft goes straight to the older text message. A refused files-only prompt
     beside a draft leaves a note that names its files and doesn't offer Up; with a text prompt beside it, the note
     offers Up for that one. Replace `ctrl_c_over_an_empty_recalled_entry_keeps_the_walk`, whose premise is gone, and
     its citation in the rule.
5. **`plan/chat-answers-match-the-screen/05-answer-inside-window`**:
   `fix(gui): require a permission answer to be inside the window`
   - Finding: `trailing-permission-option-off-window-counts-shown.md`.
   - Rules: R-K1HWE.
   - Tests: in a window narrower than sidebar plus pane, `y`, `n`, a digit and Enter answer nothing and scroll the row
     until the button is whole; a second press answers. A click on the visible sliver answers nothing. In a wide window
     nothing changes.
6. **`plan/chat-answers-match-the-screen/06-old-session-lost-output`**:
   `fix(supervisor): withhold Allow after an older session lost output`
   - Finding: `trailing-old-checkpoint-output-gap-ignored.md`.
   - Rules: R-AE47K and R-2G0T3.
   - Tests: a format 6 checkpoint with a certain turn and a gap in its current run restores with the waiting request
     refusal-only and one warning, and restoring what it then saves warns no more. The same with `earlier_omitted` set
     and no separator. With a separator and no loss after it, `earlier_omitted` set or a gap before the separator
     changes nothing. Keep `an_older_certain_turn_keeps_its_tool_calls` for a session saved whole without a loss, and
     correct its comment, which says only the uncertain mark records a loss. The golden files are inputs and are not
     edited; build the variants from them in the test.

All six are `fix` and each carries its own changelog fragment. For PR 3 and PR 6, say in the fragment that the case was
rare.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-N40W8, `CONTRACT/direct-agents.md`: answers apply only to the shown request on the same connection, after the guard.
- R-QHC43, `CONTRACT/direct-agents.md`: `/clear` discards waiting prompts at once and without a confirmation; a refused
  `/clear` discards nothing.
- R-ATSYP, `CONTRACT/direct-agents.md`: what the Enter, Up and Escape keys do in the editor.
- R-P8XKC, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: what Enter runs with the menu closed, `/clear`
  included.
- R-G9KB0, `CONTRACT/helm-connection.md`: input acts on the frame shown, or is ignored.
- R-YT23K, same file: guards the spec names hold against early input. R-5NHH8 and R-XRNS6, same file: the general
  allowance, unchanged.
- R-P2EH0, same file, and R-7Q1B1, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: a permission option must be
  shown before a key takes it.
- R-DBDAA, same INTERNALS file: Escape and Ctrl+C, unchanged here.
- R-TS3VJ, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`: shown, not drawn. The menu's own check of the connection its
  rows were drawn over stays.
- R-3WZ1J, `CONTRACT/desktop-chrome-and-ui.md`: the pane keeps its floor and a narrower window scrolls sideways.
- R-ACCKR, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: a take-back quoting an ID from before a rebuild
  matches nothing.
- R-D4659, same file: another agent's prompt has no attachment and still arrives after a rebuild.
- R-ZE9PQ, same file, and R-05KGH, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`: how viewers are served and
  kept consistent.
- R-6A50T, `crates/farhelm-proto/src/direct_agent/CONTRACT.md`: input reaches only the run its snapshot named.
- R-5B6V2, same file: tool call IDs across lost output.
- R-HADPJ, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: an unreadable checkpoint is left alone.
- R-FTVTY, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`: frozen and tolerant parts of a checkpoint.

### Must change

Every edit follows from the settled decisions above. R-K1HWE, R-AE47K, R-2G0T3 and R-HCKBW are about approvals, and each
edit makes them stricter.

- **R-51AQN**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (PR 1).
  - Current: "A built-in (`/clear`, `/model <choice>`, `/effort <choice>`) runs only while the surface is live and
    connected (not ended, failed, lost or inert) and the agent is ready, and is never queued as a prompt is: while it is
    not, the draft stays and a note says why."
  - Planned, added after it: "Farhelm's `/clear` also runs, by key or click, only once a frame showing the current
    connection's conversation has been on screen (R-G9KB0, R-TS3VJ), uncovered by the reconnect card or the inert veil.
    Until then the draft and chips stay, and a key press gets a note saying why. R-5NHH8's allowance for early input
    doesn't apply, because `/clear` discards waiting prompts (R-YT23K)."
- **R-QHC43**, `CONTRACT/direct-agents.md` (PR 1).
  - Current: "(and refuses without discarding while starting or disconnected)"
  - Planned, in the summary: "(and refuses without discarding while starting, disconnected, or until the connected
    conversation has been on screen)"
  - Current: "While the agent starts or the app is not connected, the app refuses Farhelm's `/clear` and nothing is
    discarded;"
  - Planned: "While the agent starts, while the app is not connected, and after each connect or reconnect until the
    conversation has been on screen uncovered (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, R-51AQN), the app
    refuses Farhelm's `/clear` and nothing is discarded;"
- **R-51AQN**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (PR 2).
  - Current: "and the frame last shown must have been drawn over the transcript of the attachment the click would act
    on."
  - Planned: "and the conversation of the attachment the click would act on must have been on screen uncovered, by the
    same check as `/clear`'s below; a frame drawn under the reconnect card does not count."
- **R-HCKBW**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (PR 3).
  - Current: "Hold the attachments lock from ownership check through delivery;"
  - Planned, in the summary: "Hold the attachments lock from ownership check through delivery, and refuse input from an
    attachment made before the runtime last rebuilt its state from a checkpoint (a retraction from one does nothing,
    silently);"
  - Current: "so a viewer displaced by a takeover cannot answer the winner's permission request."
  - Planned, added after it: "Input from an attachment made before the runtime last rebuilt its state from a checkpoint
    is refused under that same hold, even when the run is the same, since the viewer acted on what the earlier state
    showed. A retraction from one is a silent no-op instead (below)."
- **R-2G0T3**, same file (PR 3).
  - Current: "a gap in a ready session retires unanswered mode and setting changes with a warning,"
  - Planned, in the summary: "a gap steps the count request IDs come from; a gap in a ready session retires unanswered
    mode and setting changes with a warning,"
  - Current: "so it is withdrawn with a notice."
  - Planned, added after it: "A gap also steps the count that request IDs come from, as it does for tool calls and with
    the same accepted cases (R-5B6V2), so a request after a gap does not take the number of one lost in it. An answer
    sent before a rebuild is refused whatever its number (R-HCKBW)."
- **R-F8PMQ**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (PR 4).
  - Current: "A history walk shows entries without touching the kept draft;"
  - Planned: "A history walk shows entries without touching the kept draft, and leaves out an entry with no text or only
    blank text, such as a prompt that had only files, since it would look like an empty editor;"
  - Its `enforced_by` list drops the test PR 4 replaces and cites the new one.
- **R-A70GF**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (PR 4).
  - Current: "The prompt history keeps text alone, so the note says how many attached files did not come back,"
  - Planned, inserted before it: "A prompt that had files but no text has nothing for the history to recall (R-F8PMQ): a
    note still names or counts it and its files, but never says that it is in the history or that Up recalls it."
- **R-1S9PD**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (PR 4).
  - Current: "(a walk's entry can read empty while the draft it set aside does not, R-F8PMQ)"
  - Planned: "(the editor then shows an entry, not the draft the walk set aside, R-F8PMQ)". Two comments on `put_back`
    in `view.rs` give the same old reason and change with it.
- **R-K1HWE**, same file (PR 5).
  - Current: "Require the target button wholly visible and presented in the options viewport of an uncovered, active
    view for all shortcuts above, editor Enter, a focused button's Enter or Space, and clicks."
  - Planned: "Require the target button wholly visible, both in the options viewport and inside the window's visible
    area, and presented in an uncovered, active view for all shortcuts above, editor Enter, a focused button's Enter or
    Space, and clicks."
  - Current: "Consume an otherwise valid answer key for a partly or wholly hidden option and scroll to it without
    answering."
  - Planned, added after it: "Where a narrow window cuts it off (R-3WZ1J), scroll the main row sideways too."
- **R-AE47K**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (PR 6).
  - Current: "Adopting formats 1–6 starts with `tool_state_lost` absent, unless the open turn is marked uncertain, which
    counts as an output gap and withholds approval of the requests waiting there (R-2G0T3). Accepted gap: they record no
    other loss."
  - Planned: "Adopting formats 1–6 starts with `tool_state_lost` absent, unless one of these holds: the open turn is
    marked uncertain; the current run's part of the transcript (after the last Restart separator) holds an output gap or
    an `OutputLost` warning; or earlier events were dropped and no Restart separator is left, so that part may be
    incomplete. Each engages the lost-tool-state guard, retires the running calls and withholds approval of the requests
    waiting there, as an output gap does (R-2G0T3). The adoption itself marks no turn uncertain and retires no setting
    change. Accepted gap: a message these formats ignored, or a running call they stopped tracking, without such a row
    is not detected."
- **R-2G0T3**, same file (PR 6).
  - Current: "or from a format 3 to 6 one whose open turn is marked uncertain, whose details are dropped, R-AE47K"
  - Planned: "or from a format 3 to 6 one whose open turn is marked uncertain or whose current run lost output, or may
    have, whose details are dropped, R-AE47K"

### Concern answers

- R-3BX7G (supervisor wire): no. No message, field or version changes. A refused input uses the refusal that exists.
- R-6D400 (terminal and agent host wire): yes, for adoption only. PR 6 changes how checkpoints of formats 1–6 are
  adopted. No host frame, client tag or child spec changes, and the format written stays the same. Contracts: R-AE47K,
  `crates/agent-host/CONTRACT.md`, `crates/terminal-host/SPEC.md`, `SHARED/running-sessions.md`.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no in the sense of helm and supervisor stores. The agent host's checkpoint is covered under
  R-QMPWJ.
- R-QMPWJ (running sessions): yes. PR 6 changes how checkpoints of formats 1–6 are adopted, and PR 3 changes the next
  saved permission number, a plain counter that every format already holds. Contract: R-AE47K.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no. The format written and the protocol version are unchanged. A PR 3 number is
  an opaque ID to the app.
- What survives a restart, or what a running session needs after an update: yes. Running sessions from older versions
  are adopted as in PR 6, without being restarted (R-AE47K, R-2G0T3).
- Installer or updater layout, Mac bundle, release site: no.
- The CLI surface agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: yes. Approvals (R-N40W8, R-K1HWE,
  R-2G0T3, R-HCKBW) and `/clear`'s discard (R-QHC43) are only narrowed.
- A per-harness or per-provider branch outside the allowed places: no.

### Routing

```
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/slash.rs crates/gui/farhelm-gui/src/main_view.rs
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/checkpoint.rs crates/farhelm-supervisor/src/service/direct_stream.rs crates/farhelm-supervisor/src/service/handlers.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part keyboard-focus
python3 -B scripts/spec-for --part helm-connection
python3 -B scripts/spec-for --part durability-and-upgrades
python3 -B scripts/spec-for expand R-51AQN R-QHC43 R-K1HWE R-F8PMQ R-A70GF R-1S9PD R-N40W8 R-AE47K R-2G0T3 R-HCKBW R-ACCKR R-6A50T R-G9KB0 R-YT23K R-TS3VJ
```

## Release note

No release note needed.

# Stop first, then clear

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

This plan starts only once `chat-answers-match-the-screen.md` is on main, as `held-keys-stay-put.md` and
`questions-need-a-fresh-click.md` already are: they change what a key press, `/clear` and an answer count for, and this
one builds on that. It is the first of three plans that replace the way messages are handled in the chat view.
`keep-typed-messages.md` and `slash-menu-keeps-the-pick.md` follow it.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/stop-first-then-clear` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/stop-first-then-clear/` pull requests. If it does not exist, this
is a fresh start.

Read the effort brief `efforts/direct-agent-slash-and-clear.md` before the first change: it has the diagnosis this plan
rests on. Line numbers and quotes here are from main at `230cbcdb1`. Read the code as it stands, since other plans land
in between.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine where they finish the
  work sooner at the same quality. Ones that could conflict work in separate worktrees or jj workspaces, and you merge
  the results. You own the stack and every pull request. Launch a model you cannot reach natively through
  `scode-harness-shellout`.
- The reviews this file and the plans flow require are exempt from that rule: the review gate, the scope reassessment
  (at your own model and effort), and the sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists, the
  spec-compliance review among them.
- Build one linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. Use the bookmarks given under "Pull requests". When a pull request turns out wrong,
  restructure it instead of stacking a correction on top. Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Leave the effort brief to the plan review: its `Status:`, direction, decisions, the
  `## Review of stop-first-then-clear` section and any new TODO entry. In your delivery report, reassess the effort
  instead: what the work showed, and how much to take on next, or that it should stop.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-stop-first-then-clear-watchdog.json` in the parent directory of the executing checkout
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the current diff, what you want to change and why, and the simpler alternative you
ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs. This
effort exists because such rounds went on for weeks: a third correction to the same piece means that its shape is wrong.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal,
acceptance criteria and design, and this charter in full. When tests or fixtures changed, include the whole text of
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

In Farhelm's own chat view, the user can always stop the agent with the keyboard, and `/clear` starts a new conversation
or does nothing at all.

> - **Let Escape always stop a chat-view agent, and make `/clear` refuse instead of discarding.** In the Farhelm
>   interface, `/clear` on a busy agent throws away every waiting message and leaves the old conversation open. Make it
>   refuse and lose nothing, and make Escape reach idle from every state a user can be in: with a draft typed, a form
>   open, a permission request waiting, or a setting change or `/clear` the agent never answered. Say so when the agent
>   does not stop. Effort: `efforts/direct-agent-slash-and-clear.md`.

## Acceptance criteria

- `/clear` on an agent that is working, waiting for an answer, or holding messages does nothing. The draft stays, no
  waiting message is lost, and one line says what is in the way and what to press. `/clear` on an idle agent with
  nothing waiting works as today, with one Enter.
- From every state below, pressing Escape again and again (with the keyboard in the message box or in the form) makes
  the agent idle, after which `/clear` works, as long as the agent honors a stop:
  - a turn running, with or without a draft, attachments or an upload in the message box;
  - messages waiting behind a turn;
  - a form waiting, open or put away, with or without messages waiting;
  - a permission request waiting, during a turn or between turns;
  - a model, effort or mode change that the agent has not answered;
  - a `/clear` that the agent has not finished. One case is left: a Guarded conversation that the agent has named but
    not finished setting up. Giving up there could leave an agent that acts without asking. The app then says that
    Restart ends it.
- Escape never throws away the draft. The text of a message taken back while the message box holds something is under
  Up, and a note says so and how many files to add again. A message that had only files is not under Up (R-F8PMQ). The
  note names it and its files, and doesn't offer Up.
- One press does one thing, and acts only on what the frame on screen showed.
- A stop aimed at a turn that has just ended does not stop the next one, from any key or button.
- With a form waiting, Ctrl+C clears a draft and does nothing else, as today.
- A stop never ends a turn, a change or a request between turns that was not on screen, except the turn of the user's
  own message still on its way. Stopping a turn also withdraws whatever that turn has asked.
- After a stop, the activity line says that the agent is stopping. If the same turn is still running ten seconds later,
  it says that the agent has not stopped and that Restart ends it.
- No text in the app, the rules or the comments still says that `/clear` discards messages.

## Settled decisions

### The maintainer's

- 2026-12-24, on `/clear` refusing on a busy agent: "That's okay as long as we're talking about the kind of busy where I
  can simply hit Escape enough and it becomes unbusy. The user has to be able to be like, 'Stop doing shit. I want to
  clear right now,' but it is totally fine that I can't just /clear without first canceling in-flight work."
- 2026-12-24, on the question form: "Agree with your recommendation around the question form and escapes." The
  recommendation: the first Escape puts the form away, and the next one stops the agent, which withdraws the question.
- 2026-12-23: no second Enter for a menu command.
- 2026-12-24, in the triage of the rest of the review queue: what Escape would act on is tied to the current connection
  and cleared when the view goes inert or loses its connection. The outcomes named in this file are in
  `TRIAGE_OUTCOMES.md`, and each is assigned to this plan. Meet their completion criteria through this design. A size
  gate in one of them was meant for a fix of its own and does not apply here.
- 2026-12-24, on the planning page. The choices in quotes are the ones shown there:
  - Escape refuses a waiting permission request without the 0.4-second guard: "Approve". Approved text for R-N40W8: "…
    after a 400 ms guard, except that Escape's stop, which can only refuse, acts on the request shown without it".
  - A Guarded `/clear` whose new conversation never finishes its setup: "Accept: Restart ends it". Escape does nothing
    there.
  - The stopping line, the ten seconds and the words of the refusal: "Looks right". Shown were `Stopping · 3s`, then
    `Still running · Restart ends it · 12s` in the warning tone, and "The conversation was not cleared: the agent is
    still working. Press Escape until it stops, then try again." with `/clear` still in the message box.

### Repository constraints

- A key or click acts on the frame shown or not at all (R-G9KB0, R-TS3VJ), and a held key acts once.
- Dictation takes Escape first (R-Y35VV, R-6VHWT). An input method's composition takes it before the app does.
- Nothing is sent to the agent twice (R-PXT0D).
- A Guarded conversation never goes on without confirmation of its asking mode (R-3CZP5).
- A changed message needs a new protocol version once the current one has shipped (R-GHG95, R-BHMV9).
- New second counts use the shared clock (R-SCPF4).
- Never compare particular agents in shared code (`AGENTS.md`, "Code rules").

### The planner's choices

- `/clear` does not stop the agent by itself. The maintainer accepted having to stop it first, and one command that also
  cancels work would bring back a command with two meanings.
- Every stop names the thing it is aimed at, and the host does nothing when that is gone. A stop that means "whatever is
  in the way" would also cancel a permission request that arrived a moment ago, or a setting change that is about to be
  confirmed. For the same reason the host now shows an unanswered setting change or `/clear`, which the app cannot see
  today.
- An Escape that finds nothing to stop sends nothing, so it closes a tooltip as today and does not count as attention.
- Ctrl+C with a form waiting stays as the maintainer confirmed it on 2026-12-23. The later answer was about Escape.
- The stopping state lives in the app, by turn number. It is lost when the view reattaches, where the turn's running
  time still shows. Putting it on the wire would add a state for one line of text.

### Verified on a real agent

Antigravity 1.6.4 on 2026-12-24, each case once: one `session/cancel` ended a turn waiting on a foreground command in 26
ms, and a turn kept open by a background command in 38 ms. Both commands were gone, and `session/new` right after
succeeded. Answering any one permission request with `cancelled` ends the agent's whole turn.

## Design

### Host: `/clear` never discards

`AcpDriver::clear` in `crates/farhelm-supervisor/src/direct_agent/acp.rs` becomes: refuse when
`new_conversation_refusal` gives a reason, otherwise open the new conversation. `new_conversation_refusal` also refuses
while prompts wait, after the reasons it has. `DiscardCounts`, `opening_discards`, the notice they build and its copy in
`new_conversation_opened` go. `Effects::queue_removed` and the withheld publishing stay, since take-backs need them.
`warn_about_lost_input` and the texts in `runtime.rs` stop mentioning a discard.

The reasons, as the user reads them after "The conversation was not cleared: " (adjust the wording in the text review,
keep what each says to do):

| In the way                      | Words                                                                                                                                |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| a turn, or waiting prompts      | the agent is still working. Press Escape until it stops, then try again                                                              |
| a permission request            | the agent is waiting for a permission answer. Answer it or press Escape, then try again                                              |
| a form                          | the agent is waiting for an answer to its question. Answer it or press Escape, then try again                                        |
| an unanswered setting change    | the agent has not confirmed a setting yet. Try again, or press Escape to stop waiting                                                |
| a clear under way               | a new conversation is already being started. Press Escape to give up on it                                                           |
| a clear that cannot be given up | the agent has not finished setting up the new conversation. Restart ends it. With messages waiting: take them back with Escape first |
| starting, failed or ended       | as today                                                                                                                             |

Where Restart is not offered (R-3XDE5), the words name Stop instead, here and in the activity line. Until
`keep-typed-messages` lands, Restart is refused while a clear holds messages, which is why that row mentions them.

### Wire: a stop names its target

`DirectAgentInput::Stop { target }` takes the place of `CancelTurn`. Each target is decided in one driver step. One that
is gone does nothing, silently. Before that, `DirectAgentHandle::viewer_input` refuses, with a notice, all input from an
attachment made before the runtime last rebuilt its state, except a retraction (R-HCKBW). That stays, for every stop
too.

| Target                      | Effect                                                                                                                                                                                                                                                                                                            |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Turn(n)`                   | cancels turn `n` if it is open. `n` is the number that `TurnStarted` and the snapshot's `ActiveTurn` carry                                                                                                                                                                                                        |
| `Prompt { id, if_waiting }` | cancels the turn that this prompt started, if it is open. `id` is the app's `prompt_id`. It is for a prompt whose turn the app has not seen yet. If the prompt waits in the queue, `if_waiting` says what to do: `Nothing`, or `Turn(n)`, which cancels the older turn that the frame showed, if it is still open |
| `Request(id)`               | with no turn open, answers that one permission request as cancelled, and then sends what waited, as a user's answer does                                                                                                                                                                                          |
| `Pending(id)`               | gives up on the unanswered change that the host showed under this ID                                                                                                                                                                                                                                              |

`RetractQueued` stays as it is. `keep-typed-messages` folds it in.

`DirectAgentOutput::PendingChanged { pending }`, and the same field in the snapshot, say what the host waits for between
turns: nothing, or an `id` with `Settings` or `Clear { can_give_up }`. The ID is the highest `PendingRpc::id` among the
unanswered ones, which already only grows and is in the checkpoint, so a stop aimed at an answered change cannot hit the
next one. `DriverView` computes the pending change from the driver's state, and `Core` sends the message whenever it
differs from the last, as it does for the phase. A setting sent during a turn is still unanswered when the turn ends, so
changes of settings alone are not enough to go by. It is live only: the transcript neither keeps nor accepts it.

### Host: the targets

- `Turn` in `acp.rs` gets the ID of the prompt that started it, in memory only, so that no checkpoint format changes
  here. A turn restored from a checkpoint has none, and is stopped by its number.
- `Turn(n)` with a restored conversation ID that is too long is refused as today (`refuse_overlong_conversation`), and
  its text goes on naming `/clear` and Replace. `Request` and `Pending` need no conversation ID and work there.
- `Pending` on settings: `retire_setting_changes` for every request whose ID is not above that one, with the reason as
  an argument, since its warning says today that output was lost. A switch to a mode that does not ask still counts as
  made.
- `Pending` on a clear goes by how far it is, as `clear_cut_short` does for lost output:
  - The agent has not named the new conversation: back to the old one, with words that say the user gave up. Then send
    what waited, as `keep_conversation` does (`clear_cut_short` leaves that to its caller; after `keep-typed-messages`
    only other agents' messages wait there). A late answer finds no request and is ignored. The agent may then hold a
    conversation that Farhelm never addresses, as after lost output today.
  - It has named it, and the run is not Guarded: ready in the new conversation, with the warning that its model or
    effort may not be the earlier ones.
  - It has named it, and the run is Guarded: nothing, through the whole setup. An answer about the model or effort can
    still report that the mode has changed (R-3CZP5), and nobody would read it. `can_give_up` was already false.
- Giving up asks for a checkpoint at once, as every change that a user makes does. A driver rebuilt from an older
  checkpoint shows the change as pending again.
- The runtime's `on_input` refuses a stop while the agent is not reading its input, as today. The refusal says so.

`crates/farhelm-helm/src/attention.rs` classifies inputs by tag. `stop` takes the place of `cancel_turn` there and stays
user input. Bump `PROTOCOL_VERSION`, and update the wire samples, the helm client's fakes and
`crates/farhelm/tests/e2e/real_agent_capture/drift/acp_mid_turn_prompt.rs`.

### App: what Escape does

All in `crates/gui/farhelm-gui/src/direct_agent/view.rs` and `view/question_dock.rs`. One fresh press does the first
that applies:

1. what comes before the editor's own keys today: dictation, an input method, an open command menu. A second tap within
   half a second of the one that closed that menu goes nowhere (R-REG31). Nothing arms that guard for this menu today,
   which was harmless while a draft held Escape back. Unless `launcher-environments-explain` has landed and does it,
   have `close_taking` in `crates/gui/farhelm-gui/src/layers.rs` call `focus::note_closing(false, …)` when Escape closes
   this menu, and no other layer that takes no focus (PR 2);
2. put an open form away, whether or not it has been entered (`dock.engaged`; today `dock_dismissed` handles only one
   that has not). A focused text field in it is left first, as today;
3. take back the newest waiting prompt that the frame on screen showed, if it is still the newest. A prompt of the
   user's own that is still on its way is newer, so step 4 comes first then. The draft, its chips and uploads under way
   no longer hold this back. `put_back` already leaves a note when the editor is not empty, and the prompt's text, if it
   has any, goes to the prompt history. A prompt that had only files is named in the note alone (`recallable`, R-F8PMQ);
4. stop the first of these that the frame showed: the user's own newest prompt still on its way (`Prompt`, with
   `if_waiting: Nothing`, so that the next press takes it back), the open turn (`Turn`), a permission request between
   turns (`Request`), a pending change (`Pending`). An agent that takes prompts mid-turn starts a new turn for the
   prompt on its way, which is why that one comes first. A second press while the same prompt still shows as on its way
   goes to the next target: its refusal can have been lost (R-A70GF), and it must not block the stop;
5. nothing to stop: send nothing, and let the key go on to tooltips and focus help.

The editor offers Escape to its owner only while it is empty (`TextInput::on_escape_when_empty`,
`crates/gui/farhelm-gui/src/components/text_input.rs`), so it needs a hook that also runs with text in it. That hook is
a `capture_action`, which runs before Kit's own handler, so the new one must check `is_composing` first, as
`dock_escape` does, and a key the owner does not claim goes on, as today. Other fields keep today's behavior. Once the
form is away, focus is back in the editor. `Answer →`, `Minimize` and `Stop turn` on the activity line (`dock_controls`)
stay focusable outside it: Escape there does the same as in the editor. Today it reaches nothing there. Give their
container a focus handle, and check it where the view handles `actions::Dismiss`, with the held-key check that the
editor's path has. With the keyboard in the transcript, Escape does what it does today.

`escape_frame` holds what the frame showed. Extend `EscTarget` with the targets above, and keep its rule: a target that
is gone makes the press do nothing, and the press still counts as the editor's (R-X7RG1). The `question_waits()` guard
in `escape` goes. The one in `interrupt` stays.

`escape_frame` is captured today without the connection and is not cleared when the surface is covered or goes inert.
Turn numbers start again after a Restart, so an old `Turn(1)` could hit the new run. Pass the connection as the offer,
and clear the frame in `stream_changed`, in `set_inert(true)` and when a render is covered. PR 1 does this, since it is
the first to send turn numbers.

`interrupt` (Ctrl+C) clears a draft's text as today. With no text it sends `Prompt` or `Turn`, in the order Escape has,
with `if_waiting: Turn(n)` when an older turn is shown: that turn is what the user wants stopped if the new message only
waits, as today. It does not touch requests, pending changes or waiting messages. `Stop turn` in `dock_controls` passes
the turn its line was drawn for.

`cancel_on_start` stays for a launch's first prompt, which has no ID yet, and sends the number of the `TurnStarted` it
waited for. For every other prompt on its way, `Prompt(id)` goes out at once: do not arm a pending stop for it, since
`cancel_on_start` is spent on the next output, which is the prompt's own echo.
`both_keys_cancel_before_and_after_the_prompt_echo` pins what works today. Keep it.

A pending change is drawn in the activity line, as the last thing it can show, once it has lasted a second by the shared
clock: that Farhelm waits for the agent to confirm a setting, or that a new conversation is being started. Escape acts
on it only when it is drawn. For one that cannot be given up, the line adds after ten seconds that Restart ends it. An
Escape on it sends nothing and shows that at once.

The refusal of `/clear` in `run_slash` checks what the app can see (a turn, waiting prompts, a permission request, a
form, a pending change, a message still on its way) with the host's words, before anything is sent, and keeps the draft.
The host stays the authority for what changed meanwhile. Its refusal arrives after the editor was emptied, as today's
plain warning, which the app cannot tell from any other. So add `DirectAgentOutput::ClearRefused` with the sentence,
only to the viewer that sent the command (PR 3). A `/clear` from an attachment older than a rebuild never reaches the
driver, so `ClearRefused` comes from `Refused::naming` in `crates/farhelm-supervisor/src/service/direct_stream.rs` too,
as `PromptRefused` does. If `direct-transcript-reads-right` has landed, the refusal is that plan's `InputRefused` notice
rather than a plain warning. `ClearRefused` then replaces it for a clear, and the app still makes an item of the kind
`InputRefused` from it, so that it does not split a reply that is still arriving. In R-HCKBW the new clause goes in
before "and is an `InputRefused` notice otherwise", and R-MG4R6's sentence about a refused input without an ID excepts a
clear. The sentence is host text and is drawn escaped (`clear_refusal` holds a fixed string today). Do not send the
command through `put_back`: its `read_back` would turn it into a message for the agent. The app puts the command back
into an empty editor, or under Up as a command that was typed.

### App: a stop that does not work

A stop can be lost: the agent ignores it, is not reading its input, or has closed it (the driver drops an undelivered
cancel, `on_undelivered` in `acp.rs`, and the turn stays open). The user needs the way out in each case.

Keep `stopping`: what the press named and when the user first asked, set by the press itself, also when the host then
refuses the input. A press that named a prompt, or that waits for a launch's first turn, has no turn number yet. It
takes that of the prompt's turn when it starts, and the line shows from the press on. Repeated presses keep the first
time. It ends with the turn or the attachment.

`activity_state` shows `Stopping` while the turn is open, ahead of the operation and of a request or form of that turn,
since those could otherwise hide the way out. After ten seconds it shows `Still running · Restart ends it`, in the
warning tone. Where Restart is not offered (R-3XDE5), it names Stop instead. The view does not know that today: take it
from the session row's `restart_offer` in `follow_store`. Both keep the turn's time. The change at ten seconds comes
from the shared one-second clock the line already uses for the turn's time, and both limits are measured with the
executor's clock, which tests can advance. Check that it still ticks for a turn whose time is not shown (an uncertain
turn).

The mark moves while the agent is stopping, and is steady once the line says that it still runs, and for a pending
change. Both lines, the refusals and the change at ten seconds reach assistive technology (R-R6TZG).

### Not in this plan

What becomes of a message when an agent ends, restarts or loses its connection (`keep-typed-messages`), the slash menu
(`slash-menu-keeps-the-pick`), and a clear that prepares the new conversation in the background (a later TODO entry).

## Pull requests

1. **`plan/stop-first-then-clear/01-stop-names-its-turn`**: `fix: stop only the turn the user saw`
   - `Stop` and `PendingChanged`, the host's side of every target, and the app sending `Turn` and `Prompt`. Escape's
     order is unchanged here.
   - Finding: `ctrl-c-interrupts-next-queued-turn.md`, whose outcome in `TRIAGE_OUTCOMES.md` names this plan. The
     maintainer first accepted this case, and on 2026-12-24 approved fixing it here instead. That is the authority for
     closing the entry as a fix. Do its bookkeeping as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute
     triage outcomes", says.
   - Outcome: `trailing-escape-frame-reuse-across-reconnect-and-overlays.md`, all three of its cases.
   - Tests, host: `Turn` naming an ended turn changes nothing with a queued prompt's turn open. `Prompt` right after a
     send stops that prompt's turn, also when it split a running one, and changes nothing for one that waits or has
     ended. `Request` between turns cancels that request alone and releases the prompt behind it. A second request that
     arrived later still waits. `Pending` retires an unanswered setting change with its own words, after which `/clear`
     opens. The ID of an answered change changes nothing for the next one. A setting sent during a turn shows as pending
     once the turn is over. An unrestricted mode switch retired this way shows as made and latches. `Pending` on a
     clear, for each of its three stages: with a message held for it in the first, and with a late answer after it. An
     over-long restored conversation ID: `Turn` is refused, `Request` works.
   - Tests, app: both keys and Stop turn send the target shown. A turn replaced between frame and press is not stopped.
     Escape between a send and its echo stops the agent. Escape before the first frame shown does nothing after a
     reconnect to a restarted supervisor that uses the same number for another prompt, after the reconnect card goes
     with a turn running, and after the view was inert.
2. **`plan/stop-first-then-clear/02-escape-reaches-idle`**: `fix(gui): let escape stop the agent from any state`
   - The order above, the pending change in the activity line, and the stopping line.
   - Tests: a table over (draft none, text, chips, upload) × (nothing, a waiting prompt, a form open, a form put away, a
     permission between turns, a pending setting, a pending clear) × (turn open or not) presses Escape until idle, and
     checks each press's one effect and that the draft is unchanged. A held Escape acts once. With a turn running, a
     second Escape within half a second of the one that closed the command menu does nothing, and one after that stops
     the turn. A press over a frame not yet shown does nothing. With no turn open, a permission request that arrives
     between the frame and the press still waits. Escape and Ctrl+C right after a send whose prompt goes to the queue. A
     press after a prompt's refusal was lost still reaches the turn. An idle Escape sends nothing. The stopping line at
     0, 9 and 10 seconds with a test clock, after a stop that named a turn and one that named a prompt, for an uncertain
     turn too, and after the host refused the stop.
   - The tests that pin the old behavior change with the rules. Among them:
     `escape_and_ctrl_c_never_stop_a_turn_that_waits_on_a_form` (its Ctrl+C half stays),
     `a_retraction_meets_a_draft_typed_meanwhile`, `files_added_meanwhile_keep_a_retraction_out_of_the_editor`,
     `escape_with_chips_or_an_upload_and_nothing_queued_still_cancels`.
3. **`plan/stop-first-then-clear/03-clear-refuses`**: `fix: make /clear refuse instead of discarding messages`
   - The host's refusal, the app's local refusal, the menu row's description ("Start a new conversation"), and every
     sentence that mentions the discard. After it, search the spec tree, the code and `TODO.md` for the old meaning.
   - Removes this plan's `TODO.md` entry.
   - Tests, host: with a turn, a waiting prompt, a permission, a form, a setting change or a clear in the way, `/clear`
     gives a refusal, the queue is unchanged, and no checkpoint is asked for. Tests, app: each reason keeps the draft
     and sends nothing. A refusal from the host puts `/clear` back into an empty editor, and under Up as a typed command
     otherwise. End to end: a busy `/clear` keeps the waiting message, which the agent then gets; Escape twice and
     `/clear` opens a new conversation.
   - The `enforced_by` list of a rule cites some of these tests. Update it in the same pull request.
   - Tests to rewrite or remove: `a_clear_discards_only_prompts_waiting_at_each_request`,
     `a_busy_clear_discards_without_ending_the_turn`, `a_clear_is_refused_unless_the_session_is_idle_and_ready`,
     `a_discard_refreshes_the_queue_and_keeps_the_question`,
     `a_fresh_transcript_keeps_only_the_openings_discard_counts`,
     `huge_advertised_settings_after_a_clear_reach_viewers_and_keep_its_discard_count`,
     `a_replacement_warns_about_an_unrecorded_discard`, `a_replayed_opening_keeps_the_lost_discard_warning`,
     `a_late_clear_reply_cannot_release_a_prompt_held_for_a_retry`, `the_clear_menu_warns_about_discard_before_the_cut`,
     `a_host_discard_count_at_the_bottom_stays_clear_of_an_upload_failure`,
     `clear_goes_out_past_a_waiting_form_and_a_prompt_does_not`, `clear_leaves_the_count_to_the_host` and
     `a_clear_discards_the_queue_for_good_and_keeps_its_viewer`. Where one also guards something that stays (checkpoint
     order, the notice's place), keep that part on a take-back.

Each carries its own changelog fragment. PR 1's fits in one line. PR 3's says that `/clear` used to discard waiting
messages and now asks to stop first.

At the end of the plan, run the user-facing text review (`.agents/user-facing-text-review.md`), since the refusals and
the activity line are new wording.

## Done

Every pull request listed above exists as an open draft and has passed its review gate, and the latest `## Decisions`
entry in this file, if there is one, is satisfied. Delivering the report is your closing step, not part of the goal.
Merging is not your job.

## Effort

`efforts/direct-agent-slash-and-clear.md`

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Where a rule changes by the maintainer's decision, the same pull request adds one dated entry to that rule's
`HISTORY.md` under `spec-lore/`: the rule IDs, what was decided, and the date (2026-12-24 unless this file gives
another). Where the history already records a confirmation or a choice this replaces, the entry says so (R-SMCM7,
R-4DGJ9). Five are replaced here: the text approved word for word on 2026-12-13 (R-ATSYP, R-QHC43) that `Esc` takes a
prompt back "in an empty editor" and that `/clear` "discards on the host alone" (the queue's place on the host stays),
the choice of 2026-12-24 to accept `ctrl-c-interrupts-next-queued-turn.md` (R-HCKBW), Escape not stopping a turn while a
form waits (2026-12-23; the part on Ctrl+C stays), Escape taking a prompt back only "with the editor empty"
(2026-12-12), and `/clear` discarding waiting prompts "without confirmation, even if the new conversation is refused or
fails" (2026-12-11, and kept in the R-QHC43 entry of 2026-12-24 from `chat-answers-match-the-screen`; that entry's other
part, the refusal until the conversation has been on screen, stays).

### Must honor

- R-G9KB0, `CONTRACT/helm-connection.md`, and R-TS3VJ, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`: input acts on
  the frame shown.
- R-Y35VV and R-6VHWT: dictation takes its keys first. R-MJM9P: an idle Escape goes on to focus help. R-RPNXY and
  R-2P4J5: one layer per Escape. R-REG31: the guard against a key meant for something else.
- R-3XDE5 and R-S249S, `CONTRACT/sessions-restart.md`: when Restart is offered. R-ZHVGQ and R-2AHS7: what it asks.
  R-QNCX4: input is saved at once. R-AM9XZ and R-4DZA6: what counts as activity, by the tag alone. R-R6TZG: status
  reaches assistive technology.
- R-WSGMQ: an approval card over the pane. A stop must not answer it.
- R-3CZP5, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: a Guarded conversation never goes on without its
  asking mode. R-PS4ZX, same file: backpressure refuses input.
- R-SCPF4 and R-3WY57: the shared clock.
- R-GHG95, R-BHMV9 and R-62WE3, `crates/farhelm-proto/CONTRACT.md`: protocol versions. R-BXCXR: one sample per message.
- R-PXT0D: input is never resent. R-7SXR6, `CONTRACT/harness-antigravity.md`: stopping ends carried commands.
- R-YT23K, `CONTRACT/helm-connection.md`: the guard that `/clear` got from `chat-answers-match-the-screen` stays, also
  though it no longer loses waiting messages.

### Must change

The current texts are from before `chat-answers-match-the-screen.md`, `held-keys-stay-put.md` and
`questions-need-a-fresh-click.md`. Read them again and keep what those plans added.

- **R-HCKBW**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (PR 1).
  - Current: "A cancel names no turn. The runtime applies it to whichever turn is open when it handles the input, which
    may be a newer one than the viewer has seen."
  - Planned: "A stop names what the viewer saw, and does nothing once that is gone: a turn by its number; the turn of a
    prompt by the prompt's ID, or an older turn it names if that prompt still waits; one permission request with no turn
    open, which is answered cancelled; or a pending change by the ID it was shown under, which gives up on unanswered
    mode and setting changes (R-2G0T3) or on a conversation clear (R-BWGME). It acts on no other turn, prompt, change or
    request between turns. Stopping a turn still answers that turn's requests and forms cancelled (below)."
  - Current: "With no turn open, a cancel is accepted and changes nothing: nothing reaches the agent and no warning is
    raised. The desktop relies on this to send an interrupt before it knows whether a turn has started (R-DBDAA)."
  - Planned: "A stop with nothing to act on is accepted, reaches no agent and raises no warning. One from an attachment
    made before the runtime last rebuilt its state is handled as above instead."
  - Also: "a cancel to an agent that has ended" becomes "a stop to an agent that has ended".
  - PR 3, detail: "the clear when it was one (`ClearRefused`)," goes in before "and is a plain warning otherwise", and
    the summary names it too.
  - Summary: "cancel acts at most once per open turn" becomes "a stop acts only on the turn, prompt, permission request
    or pending change it names, at most once (detail)".
- **R-2G0T3**, same file (PR 1). Summary: to "a gap in a ready session retires unanswered mode and setting changes with
  a warning" add "as does a stop that names them (R-HCKBW)". Detail: the same where it says that a gap retires them, and
  "would refuse every later `/clear` until Restart" gains "or until the user stops waiting for it (R-HCKBW)".
- **R-3CZP5**, same file (PR 1). Beside "lost output left a switch the user asked for unanswered (R-2G0T3)" add "or the
  user stopped waiting for its answer (R-HCKBW)". Nothing becomes less strict: the switch still counts as made.
- **R-A6JEC**, same file (PR 1). "A failed Guarded setup or setup cut short by lost output or broken stdin never makes
  that update." becomes "A failed Guarded setup or setup cut short by lost output, broken stdin or a stop that gave up
  the clear (R-HCKBW) never makes that update." "requests retired on lost output (R-2G0T3) save nothing" becomes
  "requests retired on lost output or by a stop (R-2G0T3, R-HCKBW) save nothing". Current: "a prompt, a cancel, a mode
  or a setting is refused afterwards, saying why, while a permission answer and a conversation clear, which do not name
  the conversation, still work". Planned: "a prompt, a stop aimed at a turn, a mode or a setting is refused afterwards,
  saying why, while a permission answer, a stop aimed at a permission request or a pending change (R-HCKBW) and a
  conversation clear, which do not name the conversation, still work".
  `a_restored_conversation_past_the_bound_refuses_a_cancel_and_takes_a_permission_answer` changes with it.
- **R-650Q4**, same file (PR 1). Added: "Giving up on a pending change asks for a checkpoint at once. A runtime rebuilt
  from an older one shows the change as pending again."
- **R-PS4ZX**, same file (PR 1). "the session opening or a finished conversation clear releases them" gains "or one
  given up", and among the causes that release held prompts "a cancel" becomes "a stop, one that gives up a clear
  included".
- **R-ZE9PQ**, same file (PR 1). "Phase, queue and turn uncertainty changes are live only. The snapshot supplies all
  three" becomes "Phase, queue, pending-change and turn uncertainty changes are live only. The snapshot supplies all
  four". Detail: "What the host waits for between turns never gives way in a snapshot."
- **R-S4ME6**, same file (PR 1). "(answered, taken back by the agent, or withdrawn by an output gap or the turn's end)"
  gains "cancelled by a stop (R-HCKBW)".
- **R-BWGME**, same file (PR 1). After "Its transcript, settings and captured conversation remain, apart from notices."
  add: "A stop that names the clear ends it the same way while the agent has not named the new conversation. Prompts
  held for it go to the old conversation, and a late answer is ignored. The agent may keep a conversation Farhelm never
  addresses. After that point it ends in the new conversation, with a warning about model and effort, unless the run is
  Guarded. Then the stop does nothing, and the user is told that Restart ends it, or Stop where Restart isn't offered
  (R-3XDE5), after taking back any waiting message."
- **R-BWGME**, same file (PR 3).
  - Summary, current: "`/clear` on a ready run always discards held prompts, reporting their counts once a checkpoint
    holds the discard, and opens a fresh conversation (resetting the transcript and detaching viewers to attach again)
    only when idle, never resending the initial prompt."
  - Planned: "`/clear` opens a fresh conversation (resetting the transcript and detaching viewers to attach again) only
    on a ready, idle run that holds no prompt, never resending the initial prompt. Otherwise it is refused with the
    reason and changes nothing."
  - Detail, first paragraph: everything from "On a ready run, including a clear in progress" to "holding the discard
    (R-650Q4)." becomes "It never removes a prompt from the queue."
  - Detail, second paragraph: planned "The input is refused, naming what is in the way and how to get past it, while a
    turn runs, prompts wait, a permission request or a form (R-FW5K0) is pending, a mode or setting change is
    unanswered, another clear is under way, or the session is not ready. What waits for the user goes on waiting. Taking
    the waiting prompts back and then stopping gets past all of them on a ready run (R-HCKBW), except a Guarded clear
    whose new conversation is being set up, a turn of a run whose conversation ID is too long to send (R-A6JEC), and an
    agent that does not read or honor the stop."
  - "unless another clear discards it or the run fails" becomes "unless the run fails". "Keep discard counts from this
    opening in this runtime, including a further discard during opening, and report each input missing" becomes "Report
    each input missing". "a queued prompt or a discard may have been lost" becomes "or a queued prompt may have been
    lost". "No discarded prompt is restored and there is" becomes "There is".
- **R-650Q4**, same file (PR 3). Every "discard" of a clear goes from the summary and the detail, leaving the
  retraction: the summary's "a `/clear`'s discard or a retraction is shown" becomes "a retraction is shown", and
  "uncheckpointed live-core discards or retractions" becomes "uncheckpointed live-core retractions". In the detail, "a
  conversation clear's discard (R-BWGME) or a retraction (R-HCKBW)" becomes "a retraction (R-HCKBW)", "prompts discarded
  or taken back" becomes "prompts taken back", "Never repeat a discard or a retraction" becomes "Never repeat a
  retraction".
- These sentences (PR 3; the first eight in the same file, the last two in `INTERNALS.md` beside it):

  | Rule            | Current                                                                                                        | Planned                                                                    |
  | --------------- | -------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
  | R-D4659 summary | "unless discarded by `/clear` or retracted"                                                                    | "unless retracted"                                                         |
  | R-D4659 detail  | "unless a subsequent clear discards it (R-BWGME) or a viewer takes it back"                                    | "unless a viewer takes it back"                                            |
  | R-S4ME6         | "excludes any discarded by a later clear (R-BWGME) or taken back by a viewer"                                  | "excludes any taken back by a viewer"                                      |
  | R-S4ME6         | "A later clear can discard, or a viewer take back, any of these prompts while still queued (R-BWGME, R-HCKBW)" | "A viewer can take back any of these prompts while still queued (R-HCKBW)" |
  | R-PS4ZX         | "a conversation clear's discard counts and warnings (R-BWGME, R-650Q4)"                                        | "a conversation clear's warnings (R-650Q4)"                                |
  | R-HCKBW         | "(sent to the agent, discarded, dropped, or restored under a fresh id)"                                        | "(sent to the agent, dropped, or restored under a fresh id)"               |
  | R-ZE9PQ         | "A `/clear`'s discard and a retraction reach viewers as queue updates"                                         | "A retraction reaches viewers as a queue update"                           |
  | R-ACCKR         | "taken back, discarded by a clear, or dropped"                                                                 | "taken back, or dropped"                                                   |
  | R-05KGH         | "(a clear's discard or a retraction)"                                                                          | "(a retraction)"                                                           |
  | R-4TAK1         | "including a queue discard or a retraction"                                                                    | "including a retraction"                                                   |

  In R-650Q4, "A warning about a lost clear must not advise repeating it without checking what is now queued" goes too.
- **R-119V8**, `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (PR 3).
  - Summary, planned: "A viewer's `new_conversation` input asks the driver to open a fresh conversation (R-BWGME); it
    carries no fields."
  - Detail, planned: "`new_conversation` is the user's `/clear`. The message carries no field and says nothing about how
    a conversation is started, so each protocol driver in the supervisor decides whether and how its agent can, and
    refuses the input otherwise (R-HCKBW)."
  - Line 130 and line 257 of that file name the discard too.
- **R-MG4R6**, same file. PR 1: "cancel the turn" becomes "stop what the viewer was shown: a turn, a prompt's turn, a
  permission request or a pending change (R-HCKBW)", and summary and outputs gain the pending change. PR 3: they gain
  the refused clear, and "discard waiting prompts and ask for a fresh" conversation becomes "ask for a fresh" one.
- **R-1RGP7**, `crates/farhelm-proto/CONTRACT.md` (PR 3). Added: "A refused clear is named to its sender too. If that
  refusal is dropped, the conversation stays as it is and the command is not given back."
- **R-6A50T**, same file as R-MG4R6: the snapshot also gives the pending change (PR 1). The list of messages that a
  transcript refuses gains `PendingChanged` (PR 1) and `ClearRefused` (PR 3), its summary the pending change, and "The
  first four of those" is corrected.
- **R-QHC43**, `CONTRACT/direct-agents.md` (PR 3).
  - Summary, current: "Farhelm's `/clear` discards all waiting prompts atomically on the host without confirmation,
    which its menu row warns about, reporting one count of discarded prompts and attachment references once persisted,
    even if a fresh conversation is refused or fails (and refuses without discarding while starting, disconnected, or
    until the connected conversation has been on screen). It starts a fresh conversation only when idle and ready
    (limits and recovery in detail)."
  - Planned: "Farhelm's `/clear` starts a fresh conversation only when the agent is ready and idle, no message waits and
    the connected conversation has been on screen. Otherwise it changes nothing, keeps the draft where the app can tell,
    and says what is in the way (detail)."
  - Detail: the first three paragraphs become: "While the agent starts, works, waits for an answer or holds messages,
    while a message is on its way, while a setting change is unanswered, while another clear is under way, while the app
    is not connected, or, after each connect or reconnect, until the conversation has been on screen uncovered
    (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, R-51AQN), Farhelm's `/clear` is refused. Nothing is lost,
    and a line says what is in the way. Escape ends a turn, takes back a waiting message, refuses a request, puts away a
    form, and gives up on an unanswered setting change or on a clear (except one that is setting up a new Guarded
    conversation), as long as the agent honors a stop (R-ATSYP). Otherwise the running agent is asked for a fresh
    conversation. Only once it names a valid new one does Farhelm clear the transcript and update the conversation
    Restart resumes when the agent supports continuing. Farhelm never retries the command on a guess. Uploaded files
    stay on the host, and chips still in the editor stay there."
- **R-ATSYP**, `CONTRACT/direct-agents.md` (PR 2; the `/clear` sentences in PR 3).
  - Summary, current: "`Esc` in an empty editor retracts the newest queued prompt back into the editor (ignoring a stale
    press if it already started) or cancels the running turn when nothing is queued, one action per fresh press
    (`Ctrl+C` and edge cases in detail). The built-in `/clear` discards waiting prompts atomically on the host as
    described in R-QHC43." and "While a form waits (R-YC4WY), Enter keeps the draft and says why, and neither Escape nor
    Ctrl+C stops the turn."
  - Planned: "`Esc` takes back the newest queued prompt shown (into the editor, or, if the editor holds anything, its
    text, if any, into the prompt history), and with none, or with a newer prompt of the user's own still on its way,
    stops the agent, whatever the editor holds and also while a form waits, one action per fresh press (`Ctrl+C` and
    edge cases in detail)." and "While a form waits (R-YC4WY), Enter keeps the draft and says why, Escape puts an open
    form away before it does anything else, and Ctrl+C doesn't stop the turn."
  - Detail, second paragraph: its opening "With the editor empty (no text, no attachments and no upload under way),"
    goes. The paragraph's last cases become: "When no prompt is shown queued, or a newer one of the user's own is still
    on its way, Escape stops the agent: the turn of that prompt first, otherwise the turn shown, and never a later one.
    A second press while the same prompt still shows as on its way goes on to what else is shown. If that prompt waits
    by then, the press does nothing, and the next one takes it back. With no turn it refuses the permission request
    shown, or gives up on a setting change or a `/clear` that the app shows as unanswered. The draft stays as it is
    throughout." Of the sentence on a press that does nothing, only the clause ", and so does a press while the newest
    prompt shown is still on its way to the host's queue (...)" goes. "A press whose prompt already went to the agent
    does nothing and never cancels the turn" stays.
  - Detail, the paragraph on `/clear`: "The built-in `/clear` discards on the host alone (R-QHC43). It never recalls a
    prompt already taken for delivery, and later prompts follow whichever conversation it leaves." becomes "The built-in
    `/clear` leaves the queue alone (R-QHC43). Later prompts follow whichever conversation it leaves."
  - Detail, the paragraph on forms (its "`/clear` still goes out (R-QHC43)" stays until PR 3): from there to "only the
    Stop turn button does it." becomes "Prompts the host already holds stay held. Escape puts an open form away, then
    takes back what is queued, then stops the turn, which withdraws the question. Ctrl+C clears the draft's text and
    otherwise does nothing."
  - Added at the end of the detail: "After a stop the activity line says that the agent is stopping, and once the same
    turn has run ten seconds more, that it has not stopped and that Restart ends it, or Stop where Restart isn't offered
    (R-3XDE5)."
- **R-N40W8**, same file (PR 2). Summary, current: "keys and clicks act only on the shown request and option on the
  current connection after a 400 ms guard". Added there: "except that Escape's stop, which can only refuse, acts on the
  request shown without it (R-ATSYP)". Detail, after "The 400 ms guard applies to both keys and clicks.": "Escape's stop
  refuses the request shown without it (R-ATSYP)."
- **R-K1HWE**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (PR 2). Added: "Escape's stop is not an answer key
  and waits for no guard, but needs a fresh press and the request shown on this connection."
- **R-6V6DF**, `CONTRACT/keyboard-focus.md` (PR 2), as `held-keys-stay-put` left it: the same exception where it says
  that a press right after a send does not answer a waiting request.
- **R-0STE1**, `CONTRACT/direct-agents.md` (PR 2). After "and no prompt is on its way to it (`Sending`, R-P2FZ3)" add:
  ", and no setting change or `/clear` has gone unanswered for a second (R-ATSYP)".
- **R-P2FZ3**, same file (PR 2). Before "For a ready agent a pending permission request comes first" add: "Once the user
  has asked to stop the open turn, the line says so ahead of everything else, and after ten seconds that the turn is
  still running and that Restart ends it, or Stop where Restart isn't offered (R-3XDE5) (R-ATSYP)." That sentence then
  begins "Otherwise, for". The list of what it shows ends with "and then a setting change or `/clear` unanswered for a
  second". Where a steady mark is described, add the two steady states from the design.
- **R-KAMR0**, `CONTRACT/session-status-row.md`, **R-8XZ82**, `CONTRACT/notifications-alerts.md`, and **R-X79PX**,
  `crates/farhelm-helm/src/session_list/CONTRACT.md` (PR 1). "cancelling the turn" becomes "stopping what the surface
  shows (a turn, a permission request, or an unanswered setting change or conversation clear)". In R-X79PX "cancel"
  becomes "stop".
- **R-X7RG1**, `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (PR 2). Current: "A direct-agent prompt editor with no
  text keeps every Escape aimed at a prompt it shows waiting, …; only an idle press, with nothing queued shown or
  waiting and no turn to interrupt, goes on (R-DBDAA)." Planned: "A direct-agent prompt editor, whatever it holds, keeps
  every Escape that takes back a prompt, stops something, puts a form away or finds its target gone (a stale press), and
  every held repeat of one, so such a press neither closes a tooltip nor puts focus help away; only an idle press, with
  nothing shown that a stop would end, goes on (R-DBDAA). `Answer →`, `Minimize` and `Stop turn` on its activity line do
  the same." **R-MJM9P**, same file: "or by a direct-agent prompt editor" gains "or those buttons".
- **R-17VXP**, `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (PR 2). "Escape in an empty editor" becomes "Escape in the
  editor".
- **R-YC4WY**, `CONTRACT/direct-agents.md` (PR 2). Current: "Escape leaves the text field first and puts the form away
  next, and never stops the turn." Planned: "Escape leaves the text field first and puts the form away next. A further
  press is the editor's (R-ATSYP)."
- **R-DBDAA**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (PR 1 for the turn, PR 2 for the rest).
  - Summary, planned: "Beyond R-ATSYP, once past the guard and active dictation (R-Y35VV), a fresh press of Escape puts
    an open form away, then stops the turn of a newer prompt of the user's own still on its way, or else takes back only
    the newest host-queued prompt shown, restoring it on confirmation, or with none shown stops what is shown: the open
    turn, or with no turn a permission request or a pending change (a stale press is a no-op). Ctrl+C clears draft text
    first and otherwise stops the turn, except while a form waits. A stop names its target. Only one for a launch's
    first prompt waits for that turn's start (detail)."
  - Detail: the paragraphs that begin "Escape in an empty editor", "An editor with no text keeps every Escape" and "A
    live prompt during startup" (now about a launch's first prompt alone), those on an editor that is not empty, on
    "Interrupt acts on whatever turn the supervisor has open" and on "While a form waits" are rewritten to the design
    above. The paragraphs on frames, take-backs and reattaching stay, without "or a clear discarded it" (PR 3).
- **R-F20D9**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (PR 2): the activity line shows, for an open turn
  the user has asked to stop, that it is stopping, and after ten seconds that it has not stopped, ahead of the current
  operation and of a request or form of that turn. The order in its summary and detail becomes: a turn being stopped, a
  request, a form, the current operation, `Sending`, a change unanswered for a second. "For an idle, ready agent it is
  not drawn" and "Else the agent is idle and ready" gain that last case. "Use `every_second` while showing any running
  count" gains "and while a pending change or a stop waits to show or to change its line". "is working with no request
  or form waiting or shows `Sending`" becomes "is working with no request or form waiting, shows `Sending`, or says that
  the agent is stopping (not once it says that it still runs)". Where Restart isn't offered the line names Stop
  (R-3XDE5). PR 3: "is discarded" goes.
- **R-51AQN**, `INTERNALS.md` beside it (PR 2). "until the next edit; the draft is not empty, so it never retracts a
  queued prompt or cancels the turn (R-DBDAA)." becomes "until the next edit; that press only closes the menu, and a
  further one is the editor's (R-DBDAA) once the half second of R-REG31 is over."
- **R-51AQN**, `INTERNALS.md` beside it (PR 3). Current: "A running turn does not hold a built-in back; the supervisor
  refuses to open a new conversation mid-turn but still discards prompts it holds (R-BWGME). The menu row names that
  loss. The host discards its queue and reports the count (R-QHC43); the app keeps no count of its own, and its
  uncertain-send note stays visible across stream refreshes separately from upload notices." Planned: "`/clear` is
  refused with the draft kept while the app sees a turn, a message on its way, waiting prompts, a permission request, a
  form or a pending change (R-QHC43), and the supervisor refuses what the app cannot see. `/model` and `/effort` are not
  held back by a running turn. The uncertain-send note stays visible across stream refreshes separately from upload
  notices." And: "With a form waiting, `/clear` runs and" becomes "With a form waiting, `/clear` is refused, and". In
  what `chat-answers-match-the-screen` added, "because `/clear` discards waiting prompts (R-YT23K)" becomes "because
  `/clear` ends the conversation on screen (R-YT23K)". Detail, added: "A `/clear` the host refuses after the editor was
  emptied goes back into an empty editor as the command it was, or under Up."
- **R-P8XKC**, `CONTRACT.md` beside it (PR 3). "Farhelm's own commands still run." becomes "`/clear` is refused the same
  way (R-QHC43). `/model` and `/effort` still go to the host, which refuses them."
- **R-A70GF**, `CONTRACT.md` beside it (PR 2): the accepted gap "If the prompt was on its way to the host's queue,
  Escape does nothing meanwhile (R-ATSYP)" becomes "Escape's next press then goes to what else is shown (R-DBDAA)". (PR
  3): in "a clear discarded it" (line 150) and "An outstanding send predating a dispatched `/clear` could itself have
  been discarded" (line 176), the discard goes. A send that a reattach cannot account for stays uncertain for the reason
  that the transcript was replaced.
- **R-QFDQ8**, `crates/farhelm-helm/src/session_list/INTERNALS.md` (PR 1): `stop` in place of `cancel_turn` in its list
  of tags, "whatever its target, which the path doesn't read".

### Concern answers

- R-3BX7G (supervisor wire): yes. PR 1 replaces the cancel input and adds the pending change, PR 3 adds the refused
  clear, and each bumps `PROTOCOL_VERSION`. Contracts: R-GHG95, R-BHMV9, R-62WE3, R-MG4R6, R-HCKBW.
- R-6D400 (terminal and agent host wire): no. Nothing that a checkpoint holds changes form.
- R-RDJKN (release site and web), R-C5698 (installer and updater layout): no.
- R-ZM4W8 (persisted state): no.
- R-QMPWJ (running sessions): yes, in one way. A session started by an older version may hold waiting prompts,
  unanswered setting changes or an over-long conversation ID. The new refusals and stops apply to it unchanged.
- What an older or newer component sees: a peer of another protocol version is refused at the hello, as after any bump.
- What survives a restart: nothing new.
- The CLI surface agents are taught, or what an agent sees in its terminal: no.
- An outbound connection or credential flow: no. A trust decision: yes. A stop can refuse a permission request between
  turns, which only denies, and can retire an unanswered switch of the permission mode, which still counts as made.
  Contracts: R-N40W8, R-3CZP5, R-2G0T3.
- Destructive action: `/clear` loses less than before. Escape now stops work in states where it did nothing.
- A per-harness or per-provider branch outside the allowed places: no.

### Routing

```
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/service/direct_stream.rs crates/farhelm-proto/src/direct_agent.rs crates/farhelm-helm/src/attention.rs
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/slash.rs crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs crates/gui/farhelm-gui/src/components/text_input.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part harness-antigravity
python3 -B scripts/spec-for --part sessions-restart
python3 -B scripts/spec-for --part session-status-row
python3 -B scripts/spec-for --part notifications-alerts
python3 -B scripts/spec-for --part keyboard-focus
```

## Release note

No release note needed.

## Decisions

### 2026-12-26: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-26 (claim 296c5b).
>
> ### What is done
>
> This plan makes Escape stop the agent in an Antigravity (Farhelm) session from every state but one, and makes `/clear`
> refuse on a busy agent. Until now `/clear` on a busy agent threw away every waiting message and still left the old
> conversation open. The one state left is the one you accepted: while a `/clear` in Guarded mode is still setting up
> its new conversation, only Restart or Stop ends it.
>
> All of it is built, in three draft pull requests: [#6721](https://github.com/scode/farhelm/pull/6721/changes),
> [#6722](https://github.com/scode/farhelm/pull/6722/changes) and
> [#6723](https://github.com/scode/farhelm/pull/6723/changes). The tests pass, and the code reviews and the
> spec-compliance review are finished. The delivery report is drafted.
>
> ### What is missing
>
> Every plan that changes text a user meets gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account. So nobody has done that review for these
> texts:
>
> - When `/clear` is refused, it stays in the message box and a line says why. Each reason follows
>   `The conversation was not cleared: `
>   - `the agent is still working. Press Escape until it stops, then try again.`
>   - `the agent is waiting for a permission answer. Answer it or press Escape, then try again.`
>   - `the agent is waiting for an answer to its question. Answer it or press Escape, then try again.`
>   - `the agent has not confirmed a setting yet. Try again, or press Escape to stop waiting.`
>   - `a new conversation is already being started. Press Escape to give up on it.`
>   - `the agent has not finished setting up the new conversation. Restart ends it.` With messages waiting it goes on:
>     `Restart ends it, once you have taken the waiting messages back with Escape.`
>   - Where only Stop is offered, that last one ends with `Stop ends it.` or, with messages waiting,
>     `Stop ends it. Take the waiting messages back with Escape first to keep them.`
> - The line above the message box can now say `Stopping`, and after ten seconds `Still running · Restart ends it`. For
>   something the agent hasn't answered it says `Waiting for the agent to confirm a setting` or
>   `Starting a new conversation`, the latter with ` · Restart ends it` when Escape can't give up on it. A narrow pane
>   shows `Restart ends it`, `Setting unconfirmed` or `New conversation`. Where only Stop is offered, the line names
>   Stop.
> - After you give up on something with Escape, the conversation shows one of these:
>   - `The conversation was not cleared: Farhelm stopped waiting for the agent to start a new one; it goes on as before`
>   - `Farhelm stopped waiting for the new conversation to be set up; its model or effort may not be the ones the conversation had before`
>   - `Farhelm stopped waiting for the agent's answer, so whether the agent made this change is unknown: setting model to pro`
> - The command menu describes `/clear` as `Start a new conversation`.
> - Four existing texts changed in part:
>   - The hover text of a session's YOLO shield:
>     `YOLO observed: the agent switched to a mode that can act without asking (or was asked to switch, and Farhelm saw no answer).`
>     The end used to be `(or was asked to switch before some output was lost).`
>   - After a lost connection:
>     `The connection to the agent's host was lost. Prompts taken back from the queue may still be sent. Check the current queue.`
>     It used to say `Prompts discarded by /clear or taken back from the queue`.
>   - After a `/clear` was lost with the connection, the warning ends with
>     `Check the conversation before using /clear again.` It used to say `Check the conversation and queue`.
>   - After lost output:
>     `some of the agent's output was lost, so whether the agent made this change is unknown: setting model to pro`. It
>     used to say `whether it made`.
>
> On the planning page you saw the stopping line, the line after ten seconds and the first refusal, and said "Looks
> right". The rest is new to you.
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer.** The review
>    covers all three pull requests, commits `c06780f56..94df70102`. Earlier plans that stopped for the same reason were
>    settled this way, on the machine of the agent that lands the plans. The next agent to take this plan applies the
>    findings and delivers. This needs nothing from you as long as that machine is still signed in. Otherwise it costs
>    you one sign-in to Antigravity, on that machine or on the one this plan ran on.
> 2. **Accept the wording as it is above, as an exception to that rule for this plan only.** The next agent delivers
>    without the review, and the report says so. The risk is that a sentence reads worse than it could until someone
>    rewords it. Most of these texts only explain. Two matter more: the lines that say to take waiting messages back
>    before Restart or Stop, since someone who misreads them can lose those messages, and the shield's hover text, which
>    says that the agent may act without asking.
>
> Recommendation: the first. If no machine is signed in and that can't change for a while, the second is reasonable:
> until this plan lands, `/clear` goes on throwing waiting messages away, and the plan `keep-typed-messages` waits for
> it.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`c06780f56..94df70102`, #6721 #6722 #6723). Its findings follow in full. The list below says which to take. Keep the
meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Take findings 1, 2, 7, 9 and 13 as they are.
- Findings 3 to 6: take the points (say what Restart or Stop is for, put the steps in order, say "queued prompts"), but
  use one pattern for all four. After "the agent has not finished setting up the new conversation. ":
  - Restart offered: "If it doesn't finish, use Restart."
  - only Stop offered: "If it doesn't finish, use Stop."
  - Restart offered, prompts queued: "If it doesn't finish, take the queued prompts back with Escape, then use Restart."
  - only Stop offered, prompts queued: "If it doesn't finish, take the queued prompts back with Escape to keep them,
    then use Stop."
- Finding 8: take it only for the line about a new conversation. The short form of "Still running · Restart ends it" (or
  Stop) stays "Restart ends it" (or "Stop ends it"), because the maintainer accepted those words on the planning page.
- Findings 10 and 11: take them, and change the two matching warnings for lost output the same way, so that each pair
  still reads alike: "Some of the agent's output was lost while the new conversation was being set up. Its model or
  effort may not match the previous conversation." and "The conversation was not cleared: some of the agent's output was
  lost before it answered. This conversation continues."
- Finding 12: take it. Start the lost-output sentence with a capital, as proposed.
- The texts quoted in this plan's design give way to these. Changelog drafts may keep "waiting messages", since the
  release rewrites them.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **`/clear` refusal — waiting on permission**

- **Location**: `crates/farhelm-proto/src/direct_agent.rs:208` — Antigravity (Farhelm) chat view -> `/clear` refusal
  (below editor or transcript notice)
- **Before**: `"the agent is waiting for a permission answer. Answer it or press Escape, then try again."`
- **After**: `"the agent is waiting for permission. Answer the request or press Escape, then try again."`
- **Why**: `"it"` in `"Answer it"` points grammatically to `"a permission answer"` (you answer a request, not an
  answer); naming the request removes the broken pronoun reference and reads more plainly.

2. **`/clear` refusal — another `/clear` already in progress**

- **Location**: `crates/farhelm-proto/src/direct_agent.rs:217` — Antigravity (Farhelm) chat view -> `/clear` refusal
  (below editor or transcript notice)
- **Before**: `"a new conversation is already being started. Press Escape to give up on it."`
- **After**: `"a new conversation is already being started. Press Escape to stop waiting."`
- **Why**: `"give up on it"` has an unclear `"it"` and is inaccurate during non-Guarded setup after the new conversation
  has opened (Escape keeps the new conversation and only stops waiting for setup); `"stop waiting"` also matches
  `ClearObstacle::Setting` and the resulting notices.

3. **`/clear` refusal — Guarded new conversation setting up (Restart offered, no queued prompts)**

- **Location**: `crates/farhelm-proto/src/direct_agent.rs:222` — Antigravity (Farhelm) chat view -> `/clear` refusal
  (below editor or transcript notice)
- **Before**: `"the agent has not finished setting up the new conversation. Restart ends it."`
- **After**:
  `"the agent has not finished setting up the new conversation. Wait for setup to finish, or Restart the agent."`
- **Why**: `"it"` in `"Restart ends it"` points to `"the new conversation"`, which is false (Restart restarts the agent
  and resumes that conversation), and omits that waiting for setup to finish is also an option (spec: `R-BWGME`).

4. **`/clear` refusal — Guarded new conversation setting up (Stop only, no queued prompts)**

- **Location**: `crates/farhelm-proto/src/direct_agent.rs:226` — Antigravity (Farhelm) chat view -> `/clear` refusal
  (below editor or transcript notice)
- **Before**: `"the agent has not finished setting up the new conversation. Stop ends it."`
- **After**:
  `"the agent has not finished setting up the new conversation. Wait for setup to finish, or Stop the agent."`
- **Why**: `"it"` in `"Stop ends it"` points to `"the new conversation"` instead of the running agent, and omits that
  waiting for setup to finish is also an option (spec: `R-BWGME`).

5. **`/clear` refusal — Guarded new conversation setting up (Restart offered, queued prompts waiting)**

- **Location**: `crates/farhelm-proto/src/direct_agent.rs:231-232` — Antigravity (Farhelm) chat view -> `/clear` refusal
  (below editor or transcript notice)
- **Before**:
  `"the agent has not finished setting up the new conversation. Restart ends it, once you have taken the waiting messages back with Escape."`
- **After**:
  `"the agent has not finished setting up the new conversation. Press Escape to take back queued prompts first, then Restart the agent."`
- **Why**: Puts the steps in chronological order (Escape before Restart), fixes `"Restart ends it"` pointing to
  `"the new conversation"`, and uses `"queued prompts"` to match the `queued` row suffix, `N queued` counter, and
  existing chat-view notices instead of `"waiting messages"` (spec: `R-BWGME`).

6. **`/clear` refusal — Guarded new conversation setting up (Stop only, queued prompts waiting)**

- **Location**: `crates/farhelm-proto/src/direct_agent.rs:238-239` — Antigravity (Farhelm) chat view -> `/clear` refusal
  (below editor or transcript notice)
- **Before**:
  `"the agent has not finished setting up the new conversation. Stop ends it. Take the waiting messages back with Escape first to keep them."`
- **After**:
  `"the agent has not finished setting up the new conversation. Press Escape to take back queued prompts first so they are not lost, then Stop the agent."`
- **Why**: Data-loss risk — Stop immediately drops queued prompts without refusing, so putting `"Stop ends it."` first
  invites clicking Stop before reading the warning; chronological order with `"queued prompts"` also removes the `"it"`
  ambiguity and matches existing chat-view vocabulary (spec: `R-BWGME`).

7. **Activity line — Guarded new conversation setting up with exit named**

- **Location**: `crates/gui/farhelm-gui/src/direct_agent/view.rs:664-665` — Antigravity (Farhelm) chat view -> activity
  line above message box
- **Before**: `"Starting a new conversation · Restart ends it"` and `"Starting a new conversation · Stop ends it"`
- **After**: `"Starting a new conversation · Restart if stuck"` and `"Starting a new conversation · Stop if stuck"`
- **Why**: `"Restart ends it"` / `"Stop ends it"` right after `"Starting a new conversation"` reads as ending the new
  conversation rather than recovering a stuck agent, and `"if stuck"` stays accurate when Escape triggers this line
  before setup has timed out (spec: `R-F20D9`).

8. **Activity line (narrow pane) — shortened exit labels**

- **Location**: `crates/gui/farhelm-gui/src/direct_agent/view.rs:676-679` — Antigravity (Farhelm) chat view ->
  narrow-pane activity line
- **Before**: `"Restart ends it"` and `"Stop ends it"`
- **After**: `"Restart if stuck"` and `"Stop if stuck"`
- **Why**: When the narrow pane strips `"Still running"` or `"Starting a new conversation"`, `"Restart ends it"` /
  `"Stop ends it"` stands alone with no antecedent for `"it"` (spec: `R-F20D9`).

9. **Activity line (narrow pane) — shortened `/clear` status**

- **Location**: `crates/gui/farhelm-gui/src/direct_agent/view.rs:681` — Antigravity (Farhelm) chat view -> narrow-pane
  activity line
- **Before**: `"New conversation"`
- **After**: `"New conversation…"`
- **Why**: Without a verb or ellipsis beside the static dot, `"New conversation"` reads as a static state/heading rather
  than an in-progress wait; `"…"` matches `"Connecting…"` and `"Starting…"` on the same surface (spec: `R-F20D9`).

10. **Conversation warning — Escape stopped waiting during new-conversation setup**

- **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:3336-3337` — Antigravity (Farhelm) chat view ->
  warning notice in transcript
- **Before**:
  `"Farhelm stopped waiting for the new conversation to be set up; its model or effort may not be the ones the conversation had before"`
- **After**:
  `"Farhelm stopped waiting for the agent to finish setting up the new conversation. Its model or effort may not match the previous conversation."`
- **Why**: Replaces stiff semicolon-chained passive phrasing
  (`"to be set up; ... the ones the conversation had before"`) with two plain active sentences that echo
  `"setting up the new conversation"` from the refusal.

11. **Conversation warning — Escape stopped waiting before a new conversation opened**

- **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:3340-3341` — Antigravity (Farhelm) chat view ->
  warning notice in transcript
- **Before**:
  `"The conversation was not cleared: Farhelm stopped waiting for the agent to start a new one; it goes on as before"`
- **After**:
  `"The conversation was not cleared: Farhelm stopped waiting for the agent to start a new one. This conversation continues."`
- **Why**: `"it"` in `"start a new one; it goes on as before"` follows `"a new one"` and `"the agent"` rather than
  `"The conversation"`, and the notice chains three clauses with a colon and semicolon.

12. **Conversation warning — unanswered setting or mode change retired (Escape or lost output)**

- **Location**: `crates/farhelm-supervisor/src/direct_agent/acp.rs:3099`, `3692`, `5753` — Antigravity (Farhelm) chat
  view -> warning notice in transcript
- **Before**:
  - Output lost: `"some of the agent's output was lost, so whether the agent made {which} is unknown: {retired}"`
  - Escape gave up:
    `"Farhelm stopped waiting for the agent's answer, so whether the agent made {which} is unknown: {retired}"`
- **After**:
  - Output lost:
    `"Some of the agent's output was lost, so Farhelm cannot tell whether the agent made {which}: {retired}"`
  - Escape gave up:
    `"Farhelm stopped waiting for confirmation and cannot tell whether the agent made {which}: {retired}"`
- **Why**: The output-lost notice starts lowercase (`"some..."`), both variants use stiff passive voice
  (`"whether ... is unknown"`), and `"stopped waiting for confirmation"` aligns with `"confirm a setting"` /
  `"Setting unconfirmed"` instead of using `"answer"` (which elsewhere in the chat view means the user's answer to a
  permission request or question).

13. **YOLO shield hover and screen-reader text — protocol-observed YOLO**

- **Location**: `crates/gui/farhelm-gui/src/session_list/row_marks.rs:192-194` — Session list -> YOLO shield hover help
  and accessible description
- **Before**:
  `"YOLO observed: the agent switched to a mode that can act without asking (or was asked to switch, and Farhelm saw no answer)."`
- **After**:
  `"YOLO observed: the agent switched to a mode where it can act without asking (or was asked to switch, and Farhelm never received confirmation)."`
- **Why**: Fixes `"a mode that can act without asking"` so it states plainly that the agent acts without asking, and
  replaces protocol-level `"saw no answer"` with `"never received confirmation"` to agree with `"confirm a setting"` in
  the chat view while still covering both lost output and Escape (spec: `R-X3YRS`, `R-XK5ZE`).

### Spec rules and changelog fragments referencing these phrases

If the accepted wording fixes above are applied, check these companion texts in the range for lockstep alignment:

- **Spec rules quoting or mirroring changed phrases**:
  - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`, lines 664–665 and 682): quotes
    `` `Restart ends it` ``, `` `Stop ends it` ``, `` `New conversation` ``, `` ` · Restart ends it` ``, and
    `` ` · Stop ends it` ``.
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-BWGME`, line 1752): says
    `"Restart ends it, or Stop where Restart isn't offered (R-3XDE5), after taking back any waiting message"`.
  - `CONTRACT/session-status-row.md` (`R-X3YRS`, lines 373–374) and `crates/gui/farhelm-gui/src/harness/CONTRACT.md`
    (`R-XK5ZE`, lines 65–66): say `"that Farhelm saw no answer to"`.
  - `CONTRACT/direct-agents.md` (`R-QHC43`, lines 924–929): uses `"waiting message"` / `"holds messages"` and
    `"gives up on an unanswered setting change or on a clear"` (prose summary, not verbatim UI quotes).
- **Changelog fragments in the range**:
  - `releasing/changelog.d/agent-clear-refuses.md` and `releasing/changelog.d/agent-escape-reaches-idle.md` use
    `"waiting message(s)"` (while `releasing/changelog.d/agent-stop-names-its-turn.md` uses `"queued message"`), and
    `agent-escape-reaches-idle.md` says `"tells you what ends it"` and `"gives up on a setting change or /clear"`.
    Aligning them with `"queued prompt(s)"` / `"stop waiting"` is optional since release curation rewrites fragments,
    but worth noting if you update them now.

# The slash menu keeps what you picked

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

This plan starts only once `keep-typed-messages.md`, `menus-act-on-what-you-chose.md` and
`approvals-show-hidden-text.md` are on main. The first moves the prompt history and what is known of each sent message
to where this plan keeps a draft's meaning. The other two change shared menu and escaping code that this plan builds on.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/slash-menu-keeps-the-pick` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/slash-menu-keeps-the-pick/` pull requests. If it does not exist,
this is a fresh start.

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
  `## Review of slash-menu-keeps-the-pick` section and any new TODO entry. In your delivery report, reassess the effort
  instead: what the work showed, and how much to take on next, or that it should stop.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-slash-menu-keeps-the-pick-watchdog.json` in the parent directory of the executing checkout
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

In Farhelm's own chat view, Enter always runs the command that the screen says it runs. A command that the user picked
stays picked until they change it.

> - **Rebuild the chat view's slash menu so that a pick stays a pick.** The menu works out what Enter means from the
>   draft's text, the agent's current command list and the last few frames, and its rule needs about 3,400 words of
>   exceptions. Record what the draft is (typed text, a picked command, or a message sent before) beside its text, keep
>   the rows still while the menu is open, and use one check for Enter, Tab and a click. Effort:
>   `efforts/direct-agent-slash-and-clear.md`.

Today the menu keeps no record of what a draft means. It guesses, from text that can name Farhelm's `/clear`, the
agent's own `/clear`, or a message sent an hour ago. Eleven findings of December 2026 were one of those guesses being
wrong. This plan replaces the guesses, and deletes the bookkeeping behind them.

## Acceptance criteria

- One Enter runs the highlighted command, also right after typing it fast.
- What the user picked with the arrows, Tab or a click is what Enter runs, after the menu was hidden or closed by
  something other than Escape, after a reconnect, after switching sessions and back, and after Ctrl+C and Up.
- While the draft is a picked command and the menu is not drawn, the prompt strip shows a pill that names the command
  and whose it is.
- The rows, their order and the highlight never change by themselves while the menu is open. Typing filters them. One
  exception: agent commands that arrive after the menu opened appear below the rows shown, once.
- A picked command runs only while the draft still says it. `/clear` picked and then ` the build cache` typed after it
  is a message, and `/model Pro` picked and then changed to another model does not set Pro.
- Pressing Tab on the agent's own `/clear`, then Escape, then Enter runs the agent's.
- A picked command that the agent isn't listing is refused with a note, and the draft and the pick stay. It is never
  sent as text, and nothing else runs in its place.
- Typing a command's whole name highlights that command, ahead of a longer one that starts the same way.
- A bare `/` highlights `/model`, not `/clear`.
- A message sent before, brought back with Up or taken back, goes to the agent as a message, even if it reads `/clear`,
  until its first word is edited. The same holds for a dictated message, whatever spaces the draft held before.
- Text that the user typed and never picked works as today: `/clear`, `/model <choice>` and `/effort <choice>` are
  Farhelm's, and any other text goes to the agent as it was typed.
- The rule for the menu (R-51AQN) is at most a quarter of its present length.

## Settled decisions

### The maintainer's

- 2026-12-24: "I also agree to do the rebuild of the menu, not just the freeze." What was put to them: freezing the rows
  stops them from moving under a key press, but not the menu guessing what a draft means after it closes. The rebuild
  records that.
- 2026-12-23: no second Enter for a command picked from the menu.
- 2026-12-24, in the triage of `recalled-agent-clear-runs-farhelm-clear.md`: accept it as it is, with the reason in the
  rule. This plan fixes it instead, since the recorded pick covers it without extra work.
- 2026-12-24, in the triage of the rest of the review queue: input that lands while the menu changes is refused, not
  reinterpreted, and a hint is shown only when it is true. The outcomes named in this file are in `TRIAGE_OUTCOMES.md`,
  and each is assigned to this plan. Meet their completion criteria through this design. A size gate in one of them was
  meant for a fix of its own and does not apply here.
- 2026-12-24, on the planning page. The choices in quotes are the ones shown there:
  - The pill below the message box that names a picked command and whose it is: "Looks right". Shown was
    `Antigravity /clear` ahead of the model and effort.
  - Enter on `/cl` after the menu went away: "Open the menu again". The next Enter runs the highlighted row.
  - Agent commands with a space or invisible characters in the name: "Don't list them". Approved text for R-QHC43: "An
    agent command whose name holds a space, a control character or an invisible or direction-changing character isn't
    listed; it can still be typed, as far as its characters can be (accepted gap)."
  - The order of Farhelm's commands: "/model first", then `/effort`, then `/clear`.

### Repository constraints

- A key or click acts on the frame shown (R-G9KB0, R-TS3VJ), with the sub-second window of R-5NHH8 accepted.
- Agent text is escaped wherever it is drawn (R-TVR0D, R-67S0N). A command's name goes back to the agent as the agent
  spelled it.
- The menu never takes focus (R-RWZ0K), and never covers a waiting request (R-N40W8).
- Never compare particular agents in shared code (`AGENTS.md`, "Code rules").

### The planner's choices

- The record is on the draft, not on the menu. The draft is what is kept, recalled and restored, so everything that
  brings a draft back brings its meaning along.
- Moving the highlight with an arrow is a pick. The finding above exists because it was not.
- The highlight that the menu starts with is not a pick. If the menu goes away before Enter, the draft is still typed
  text.
- The pill is in the prompt strip, not a color in the text. The editor can draw its text in one color only.
- An agent's command whose name holds a space, a control character or an invisible or direction-changing character is
  not listed. None is in the lists that Farhelm's tests hold. They cost about half of the rule on recalled names. Such a
  command can still be typed, as far as its characters can be. The test is the display one of R-99X1Y,
  `farhelm_proto::text::needs_spelling_out` over the whole name, plus a space. It is not `is_presentation_unsafe`, the
  narrower one that refuses text. An emoji selector inside a real emoji (R-07RYQ) doesn't make a name odd, nor does a
  literal `<U+`.
- With no room for the menu, Enter goes by the draft, as today, so `/cl` goes out as a message there.
- A frozen list may offer a command that the agent has withdrawn. It is refused when it runs, not removed while the user
  aims at it.

## Design

`V` is `crates/gui/farhelm-gui/src/direct_agent`.

### What a draft is

A new type beside the draft's text, in the editor's state, in `drafts::PromptDrafts` and in every entry of the prompt
history. Name it so that it cannot be confused with `slash::Origin`, which says whose a menu row is.

| Kind                 | Set by                                                                                                                                   | Enter with the menu closed                                                                      |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Typed                | typing and pasting; a typed `/clear` that the host refused and that comes back (`stop-first-then-clear`). A picked one comes back Picked | runs Farhelm's `/clear`, `/model x` or `/effort x` if the text is one, otherwise sends the text |
| Picked(row, written) | an arrow or a click onto a row; Tab, which also writes the row into the draft (`written`)                                                | runs the row, if it is still offered                                                            |
| Message              | Up onto a sent message, a message given back or taken back, a voice preamble that supplies the draft's first word (R-27FD6)              | sends the text as a message                                                                     |

`row` is Farhelm's command, a choice by its setting and choice ID, or an agent's command by its raw name.

What ends a kind. In each case the draft becomes Typed, and the highlight goes back to the default for the new text:

| Kind                                      | Ends when                                                                                                        |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Picked, not written into the draft by Tab | any edit of the draft                                                                                            |
| Picked and written, an agent's command    | an edit touches its name. What follows the name is the command's argument and can change freely                  |
| Picked and written, Farhelm's command     | an edit touches its name, or anything but spaces follows it                                                      |
| Picked, a choice                          | any edit of the draft                                                                                            |
| Message                                   | an edit touches its first word (from the very start, leading white space included, to the end of the first word) |

- An edit touches a word also when it puts the same word back. Comparing texts can't see that, so the hook
  `TextInput::on_paste` and the selection it gives stay: a paste whose selection starts inside the word touches it. The
  exception that `pasted_over` makes for names that need no escaping goes with it.
- Text added to the end of the name with no white space in between touches the name: `/review` written by Tab and `x`
  typed is `/reviewx`, a Typed draft.
- A pick by arrow or click over a partial word, such as `/cl`, runs its row only while the draft stays as it is.
  Otherwise the text and what Enter does could say different things.
- An edit after `/model ` or `/effort ` in a Typed draft lists the choices, as today. In a Message no menu opens until
  the first word is edited.
- Escape on the menu gives up a pick that is only a highlight. A command that Tab wrote into the draft stays picked, as
  the history of 2026-12-13 decided.
- An outside press, the pane being hidden or covered, a reconnect, no room, Ctrl+C, a history walk and switching
  sessions leave the kind as it is.
- When the draft goes to the history (Ctrl+C, or leaving a walk), its kind goes along. Sent messages come from the
  transcript, the undelivered list and the outbox, and are a Message.
- Whether a recording's text range survives is not this record's business (R-04EA0).

Equal names: typed text means Farhelm's command. A pick means the row picked.

### The rows

`slash::entries` is read once when the menu opens, and kept for that opening: Farhelm's commands, the agent's, and each
setting's choices with the current one marked. Typing filters the kept rows. If the agent's section was empty at the
opening and the agent then sends it, it is filled once, below the rows shown and without moving the highlight. That
needs a menu that stayed open: with nothing to show, `/model ` closes it as today. A changed list is used from the next
opening.

The highlight is held by the row, and starts at the first of: a pick, a row whose name is exactly what was typed
(Farhelm's first), the current choice, the first row. `Builtin::ALL` becomes `/model`, `/effort`, `/clear`, which
settles the bare `/`. When nothing matches, the menu closes, and the draft keeps its kind.

The menu closes on Escape, an outside press, when the surface goes inert, hidden or closed, and on another attachment's
snapshot. It opens as today, on the user's own edit of a one-line `/` draft. In addition, Enter opens it, and does
nothing else, when all of these hold: the draft is Typed, Enter would run no complete command (it would send a message,
only fill in `/model `, or refuse an unknown choice such as `/model p`), rows of the last menu still match it (as with
`/cl`), that menu went away by anything but Escape, there is room for it, and no form waits. A draft whose first word is
exactly an offered command's name, Farhelm's or the agent's, goes out at once, so that a whole command never needs a
second Enter. The opening carries the key's mark (R-35JH4).

### One check

One function decides for Enter, Tab and a click whether a row may run. It replaces `in_view`, `hold_unseen_default`,
`moved_default_*`, `shown_again`, `unseen_pick_held`, `presented_rows` and the lost pick.

1. The menu shown on screen is this opening's, for this draft and this attachment, and shows the row highlighted (for a
   click: under the pointer) and wholly in view. A row taller than the menu counts as in view when its top edge is. A
   row that the arrows picked may be out of view, as today (R-P2EH0).
2. No frame of this menu has been shown yet for this draft: Enter and Tab go by the frame drawn for the key, as today
   (R-5NHH8), so that `/clear` and Enter typed fast works. A frame shown for this draft without the menu, for lack of
   room, counts as one shown: Enter then goes by the draft until the menu itself has been on screen, which for a part of
   a command means that the menu opens ("The rows"). What `chat-answers-match-the-screen` added stays as it is: `/clear`
   from a key, and every click, wait until the conversation has been on screen after a connect or a reconnect. For
   `/clear` that check is in `run_slash` with its note.
3. For a click: press and release on the same row of the same opening with the draft unchanged, no scroll or move of the
   menu in between, and the 400 ms since its lower edge last moved (`ASK_GUARD`).
4. The agent still offers the command or choice.

While the frame on screen still shows the menu, but it has closed or lost its room by something other than the user's
own key or press, Enter does nothing until a frame without it has been shown.

If 1 fails for a key, the key scrolls the row into view and does nothing else. If 4 fails, a note says that the agent
isn't listing this command right now. The draft and the pick stay, so Enter works once it is back: after a reconnect or
a `/clear` the list can be missing for a while (R-ZE9PQ, R-BWGME). `/clear` keeps its own checks from the plans before
this one.

### What shows a pick

A pill at the start of the prompt strip while the draft is Picked and the menu is not drawn: the origin mark, whose
command it is, and the name, for example `Antigravity /clear` or `Farhelm /clear`. For a choice it is
`Farhelm /model Pro`. The pill is host text, escaped, cut before the settings are, and in the accessible name of the
editor's strip. It stands beside the settings, unlike the key hint, which is hidden while the strip shows a setting and
also beside a pill.

The strip is drawn before the menu's popover learns in `prepaint` that it has no room, so the pill and the key hint can
follow a moment later. That was accepted in triage (`trailing-slash-menu-hide-missing-redraw.md`): add nothing for it.
The key hint says what Enter and Tab do only while a row is highlighted, and otherwise only that Esc closes.

### What must be gone at the end

`Completed` and its `intact`, `keeps_menu_closed`, `pasted_over`, `restored`, `fallback`; `LostPick`, `MovedDefault`,
`unseen_pick`, the four readings of a returned prompt (`put_back`, `put_back_draft`, `reading`, `first_word`,
`advertised_name`, `possible_name`), and the note states of a refused pick. What stays: escaping what is drawn, an agent
choice's name and ID included, matching a typed choice by its escaped ID, the row's origin mark and pill, the section
headers, the anchor, the click's frame record, and what makes a second Escape within half a second of closing the menu
go nowhere (R-REG31).

A returned message comes back exactly as it went out, and goes out so again: a user's own joined emoji must not turn
into codes. One exception keeps today's protection, since replayed history holds text that the agent supplied: when the
first word begins with `/` and holds a character that is drawn escaped (R-99X1Y), that word comes back escaped, and goes
out as shown. The one text that Farhelm writes in escaped form is a choice's ID, which the pick knows raw.

## Pull requests

1. **`plan/slash-menu-keeps-the-pick/01-what-a-draft-is`**: `fix(gui): remember which command a draft was picked from`
   - The kind, everywhere a draft is kept, recalled or given back, Enter with the menu closed, and the pill. The menu
     itself still reads live rows. Enter that opens the menu again comes here too: without it, deleting `LostPick` would
     send `/cl` to the agent. `Completed`, `LostPick` and the four readings of a returned prompt go here, since the kind
     replaces them. Two records side by side would be worse than either.
   - Outcome: `recalled-agent-clear-runs-farhelm-clear.md`. The maintainer first accepted this case, and on 2026-12-24
     approved the rebuild that fixes it. That is the authority for closing the entry as a fix. Do its bookkeeping as
     `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", says.
   - Tests: a table over (Typed, Picked Farhelm's, Picked agent's, Picked choice, each picked by arrow and by Tab,
     Message) × (Enter, an edit of the first word, the same word pasted over it, an edit after it, Escape, outside
     press, hidden, reconnect, Ctrl+C and Up, a history walk and back, session switch), with `/clear` offered by both.
     `x` typed right after a `/review` that Tab wrote, and ` foo`, `ear` and a space after `/cl` with a row picked by
     arrow. `/cl`, `/model ` and `/model p` after an outside press. A preamble of `/clear` put before spaces. A `/clear`
     that the host refused comes back and runs. A replayed `/name` with a hidden character comes back with it visible. A
     pick over an empty list that then fills. `/clear` picked, then ` the build cache`. `/model Pro` picked, then
     changed. Tab onto the agent's `/clear`, Escape, Enter. A sent message with a joined emoji comes back unchanged. The
     agent withdraws the pick and Enter is refused. The pill's words and accessible name, also at 320 px and the largest
     text.
2. **`plan/slash-menu-keeps-the-pick/02-rows-stay-still`**: `fix(gui): keep the slash menu still while it is open`
   - The kept rows, exact name first, the order of a bare `/`, the one check, odd names not listed, and the other
     deletions.
   - Outcomes: `enter-on-closing-choice-menu-sends-command.md`, `exact-command-name-loses-to-longer-one.md`,
     `enter-follows-unshown-menu-visibility.md`, `trailing-enter-sends-fragment-when-default-withdrawn.md` and
     `trailing-status-line-hints-highlighted-row-when-none.md`.
   - Removes this plan's `TODO.md` entry.
   - Tests: the agent adds, removes, reorders and re-marks rows while the menu is open, and nothing moves. Commands that
     arrive late fill an empty section once. `/review` with `/review-pr` listed first. `/clear` and Enter with no frame
     in between runs once. The menu loses its room, or closes on a new snapshot, and Enter before the next frame sends
     nothing. The key hint with no row highlighted. Room for the menu returns as Enter is pressed: the draft decides,
     not a row that was never seen. The agent withdraws the highlighted default just before the first Enter: nothing is
     sent, and the draft and its files stay. Enter and Tab on a default scrolled out of view. A click after the menu
     moved. `/cl` after a covered pane: Enter opens the menu and sends nothing. With no room, or a form waiting, it
     doesn't. `/review` in full after the same: one Enter sends it. `/clear` after an outside press: one Enter runs it.
     A name with a space, a tab, U+202E or a zero-width character is not listed, and runs as text when typed.

These findings have a `discard` outcome. This work happens to remove most of them, and their records stay as they are:
`trailing-browse-after-escape-keeps-dismissed-pick.md`, `trailing-resent-typed-prompt-upgraded-to-command.md`,
`trailing-reopened-choice-menu-unhighlighted.md`, `trailing-slash-menu-hide-missing-redraw.md` and
`trailing-slash-command-folds-prefix-into-recording.md`.

Most of the slash menu's tests (about 130, listed under R-51AQN) pin an exception that goes. For each, decide whether
the user behavior it guards is still promised. If it is, keep the test in the new terms. If not, remove it, and list the
removed ones with one reason per group in the report. Do not keep a mechanism so that a test passes.

Both carry a changelog fragment. At the end of the plan, run the user-facing text review
(`.agents/user-facing-text-review.md`).

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Effort

`efforts/direct-agent-slash-and-clear.md`

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request adds one dated entry to the `HISTORY.md` under `spec-lore/` of the rules it changes: the rule IDs,
that the maintainer chose the rebuild on 2026-12-24, and for `recalled-agent-clear-runs-farhelm-clear.md` that this
replaces the decision of the same day to accept it, and on R-QHC43 that an odd name is no longer listed, which replaces
"rather than left out". The entry on R-51AQN also says that it replaces the choice of 2026-12-22 about which closings
give a pick up, and that a returned `/model` offers its choices again only once its first word is edited. That a command
Tab completed survives Escape (2026-12-13) and that a user's own joined emoji is not escaped (2026-12-14) stay.

### Must honor

- R-ZE9PQ and R-BWGME, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: when the agent's list can be missing.
  R-07RYQ, `CONTRACT/security.md`: hidden characters.
- R-QHC43, `CONTRACT/direct-agents.md`: what the commands do, and that a row says whose it is.
- R-G9KB0 and R-5NHH8, `CONTRACT/helm-connection.md`; R-TS3VJ, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`; R-YT23K,
  `CONTRACT/helm-connection.md`: guards that the rules name hold against early input.
- R-P2EH0: an arrow's pick runs out of view. R-9GM3R: hover never moves the highlight. R-JARBF: the menu's room.
  R-RWZ0K, R-9B0KF, R-35JH4, R-44AXK: popovers.
- R-N40W8 and R-K1HWE: the 400 ms guard and the waiting request. R-YC4WY: the menu and an open form are never up
  together.
- R-Y35VV and R-6VHWT: Escape during dictation leaves the menu open.
- R-99X1Y, R-RC5MA, R-X9JFN and R-BHA03. R-TS3VJ's detail cites the slash menu's shown rows as its example: check that
  it still fits.
- R-TVR0D, R-67S0N, R-N9C6S: escaping, and app words kept out of host sentences.
- R-04EA0 and R-Q6JN1: recordings' ranges. R-X7A0R: `· exp` on the strip.
- R-48XTJ, R-AVK7G and R-KZ1EX: the origin marks and their colors.

### Must change

The current texts are from before the plans that this one waits for. Read them again and keep what those plans added.

- **R-51AQN**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: rewritten, in PR 1 for the draft's kind and in PR
  2 for the rest.
  - Summary, planned: "Beyond R-QHC43, every draft carries what it is: typed text, a row the user picked from the menu
    (arrow, Tab or click), or a message (sent before, or dictated, R-27FD6). Enter goes by that, menu open or not, until
    an edit makes it say something else (detail). Escape on the menu gives up a pick that is only a highlight, not a
    command Tab wrote. No other way of closing the menu does. The never-focus popover opens on the user's own edit of a
    one-line `/` draft, or, where there is room, on Enter over a typed part of a command whose menu went away by
    anything but Escape, and keeps its rows for as long as it is open (late agent commands are added below, once), tells
    Farhelm's rows from the agent's by mark, header, pill and accessible prefix, and highlights the pick, else the exact
    name, else the current choice, else the first row. An open menu keeps a form from opening in the editor's place
    (R-YC4WY). One check holds Enter, Tab and a click to the row on screen (detail). A pick the agent has withdrawn is
    refused and never replaced. Escape during dictation cancels dictation and leaves the menu open. Farhelm's commands
    never queue, and `/clear` keeps chips."
  - Detail: "What a draft is", "The rows" and "One check" from this file as the rule's text, and from the present detail
    only the passages on focus, opening place, origin marks, headers, hover (R-9GM3R), the 512 entries at a computed
    width (R-44AXK), that `/clear` follows the newest rows (R-Q76YA), the 400 ms, when Farhelm's commands are held back,
    the form, the check that `/clear` waits for the conversation to have been on screen
    (`chat-answers-match-the-screen`), and the refusals of `/clear` that keep the draft (`stop-first-then-clear`).
- **R-P8XKC**, `CONTRACT.md` beside it.
  - Summary, planned: "Enter sends the prompt (completed attachments alone count), runs what the draft is (Farhelm's
    command, a picked row, or a prompt that came back, R-51AQN), runs the open menu's row, or answers a waiting request
    when empty; Shift+Enter breaks the line unless dictation takes it (R-6VHWT)." and then its last two sentences as
    they are.
  - Detail: the passage from "Enter has three other meanings" to "typed unless Farhelm wrote its name (R-51AQN)."
    becomes: "Enter has three other meanings. While the slash-command menu is drawn it runs the highlighted row, or
    holds back as R-51AQN says. Over a typed part of a command whose menu went away by anything but Escape, it opens the
    menu again and does nothing else, where there is room. While a form waits, Enter says so instead (R-YC4WY).
    Otherwise it goes by what the draft is (R-51AQN): a picked row runs, a prompt that came back or was dictated goes to
    the agent, and typed text that is one line and exactly `/clear`, or `/model` or `/effort` with or without a value
    (trailing spaces aside), runs that command. Any other typed text, a built-in's name with a line break (U+2028 and
    U+2029 included) or with spaces before its slash included, is sent as typed."
  - Detail: "there only while the strip has neither a setting nor a queued prompt to show" gains "nor a picked command".
    "Its unchanged leading name has the same protection as a put-back prompt." (on a preamble) becomes "It is a message
    (R-51AQN)."
- **R-F8PMQ**, `INTERNALS.md`: "with the command name Farhelm wrote into the draft and the slash-command menu's pick
  over it" becomes "with what the draft is (R-51AQN)". The detail's first sentence, from "with the agent command name
  Farhelm wrote into it" to "while the draft is still the text it was picked over", becomes the same words. In the
  detail, a draft that goes to the prompt history keeps what it is, in place of "without … a lost slash-menu pick". "its
  intact command record and its lost pick", "pasting over a shown entry's escaped command name" and "with its intact
  completed command record" each become "what the draft is".
- **R-A70GF**, `CONTRACT.md` beside it: "when an edit—or a paste over an escaped command name, whether or not the text
  changes—ends a history walk onto a recalled entry" becomes "when an edit of the recalled entry, whether or not it
  changes the text, ends the history walk".
- **R-04EA0**, `INTERNALS.md`: "Putting a prompt back can escape its command name, and sending can turn the name back to
  its raw form (R-51AQN). Move the range by the same amount each time." becomes "Putting a prompt back can escape its
  first word (R-3K9DF). Move the range by the same amount." In the summary, "including escaping a command name ahead of
  it" becomes "including escaping a first word ahead of it (R-3K9DF)".
- **R-3K9DF**, `crates/gui/farhelm-gui/src/components/CONTRACT.md` (PR 2). "A command name is sent raw only when Farhelm
  wrote it into the editor (…); otherwise it is sent as shown." and "where Farhelm has no record of where an older
  prompt's name ends, every such character the name could hold goes in escaped" become: "A direct agent's prompt editor
  shows a completed choice's ID escaped and uses the raw one its draft's kind records (R-51AQN). A picked command goes
  out by its raw name, which holds no such character, since names that do aren't listed (R-QHC43). A prompt that comes
  back is exactly what went out, except that a first word that begins with `/` and holds such a character comes back
  escaped and goes out as shown, since the agent can have supplied it. Typed and pasted text stays literal." The
  detail's quoted passage is replaced whole, with "its name is still intact and the agent still advertises it", "or a
  command name in a prompt put back there (its whole name, words after a space included), goes in escaped" and "Typing
  or pasting the same spelling anew is never such a selection." The summary's sentence on this becomes the first two
  sentences of the new text.
- **R-F20D9**, `CONTRACT.md` beside R-51AQN's (PR 1), in the prompt strip's order: "While the draft is a picked command
  and the menu isn't drawn, a pill naming it comes first, and no key hint is shown. It is cut before any value." It
  opens the strip's paragraph, and the summary's "fits its pane by moving labels above values, then cutting values"
  gains "after a picked command's name".
- **R-QHC43**, `CONTRACT/direct-agents.md`. Summary: "(`/clear`, `/model`, `/effort`)" becomes "(`/model`, `/effort`,
  `/clear`)", and the sentence on the strip names the pill. Detail: "An agent command whose name holds a space, a
  control character or an invisible or direction-changing character isn't listed; it can still be typed, as far as its
  characters can be (accepted gap)." "An unrecognized `/command` submitted with `Enter` is forwarded as a normal
  prompt." gains ", except that Enter over a typed part of a command whose menu went away by anything but Escape opens
  the menu again (R-51AQN)". The summary gains "A picked command the agent isn't listing is refused, never replaced."
  Add after "Esc closes the menu without clearing the draft or cancelling a turn.": "A row the user picked stays picked
  when the menu goes away by anything else, and when the draft is brought back, and the strip then names it and whose it
  is. If the agent isn't listing it, Enter says so and sends nothing." Add to the paragraph on the strip: "While the
  draft is a picked command and the menu isn't drawn, the strip starts with that command."
- **R-27FD6**, `CONTRACT/voice-dictation.md` (PR 1). "Even a preamble of `/clear` must never dispatch a built-in
  command" gains ": the draft counts as a message until the user edits its first word (R-51AQN)".
- **R-67S0N**, `CONTRACT.md` beside it: "completions and restored command names enter the editor escaped" becomes "a
  completed choice's ID enters the editor escaped". Detail: "Tab puts a command or choice in the editor in its escaped
  spelling, never raw" becomes "Tab puts a choice in the editor in its escaped spelling, never raw", and its paragraph
  on a prompt put back becomes "A prompt put back is what went out, except for a first word R-3K9DF escapes."
- **R-TVR0D**, `CONTRACT/direct-agents.md`: check that "Every piece of host or agent text in the surface … is escaped"
  still holds with that exception. It is meant to.

### Concern answers

- R-3BX7G, R-6D400, R-RDJKN, R-ZM4W8, R-QMPWJ, R-C5698: no. This is app code only, and its state is in memory.
- What an older or newer component sees, what survives a restart, installer, updater, release site, outbound
  connections, credentials: no.
- The CLI surface agents are taught, or what an agent sees in its terminal: no. The agent's command names go to it as
  before.
- Destructive action: yes. `/clear` ends a conversation. The plan narrows when it runs. Contracts: R-QHC43, R-YT23K,
  R-5NHH8.
- A per-harness branch outside the allowed places: no. The pill takes its words from the map R-48XTJ describes.

### Routing

```
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/slash.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs crates/gui/farhelm-gui/src/drafts.rs crates/gui/farhelm-gui/src/components/text_input.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part helm-connection
python3 -B scripts/spec-for --part voice-dictation
```

## Release note

No release note needed.

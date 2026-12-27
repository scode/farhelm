# Follow-ups after rebuilding the chat slash menu to remember picked commands

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of slash-menu-keeps-the-pick
- Commit: 1b297ea01c96fb5b24594d992a8e4e094121290e
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

In Farhelm's chat view, the slash command menu was rebuilt so Farhelm remembers whether your draft is a command you
picked from the menu, plain text you typed, or a recalled or dictated message. When the menu is closed, a label below
the text box names the command you picked and whether it belongs to Farhelm or the agent. If the agent stops offering a
command you picked, Farhelm refuses to run it without losing your draft or attached files. Typing a bare `/` now
highlights `/model` first, exact command names beat longer matches, open menu rows stay still while you read them,
pressing Enter reopens the menu over an unfinished typed command when there is room if the menu closed on its own
(rather than via Escape), and agent commands containing spaces or invisible characters are hidden.

Three follow-up questions came out of reviewing these changes:

1. **Enter or Tab doing nothing silently when a missing picked command comes back while the menu is open:** Suppose you
   pick an agent's command from the slash menu (for example, the agent's own `/clear`), the agent temporarily stops
   offering that command while still offering others, and you edit your draft so the slash menu reopens while it is
   gone. The menu lists only what is available at that moment (such as Farhelm's own `/clear`) and highlights nothing.
   While your picked command is still missing, pressing Enter tells you the agent is not offering that choice right now.
   Because open menu rows stay still once opened, your saved command does not reappear in the list if the agent offers
   it again before you close the menu; instead, the unavailability warning vanishes, and pressing Enter or Tab does
   nothing at all and shows no message until you press Escape (closing the menu so Enter runs your saved command) or
   choose another listed row. Nothing is sent or lost. While the menu is open, the picked-command label is hidden, and
   whenever the session's settings bar is showing below the text box (the usual case), the "Esc closes" hint is hidden
   too, leaving nothing on screen telling you to press Escape first. Should Farhelm leave this behavior as it is, fix it
   so Enter and Tab never silently do nothing here (and never run an unshown command), or defer it for later review?
2. **Typing `/model` or `/effort`, pressing Escape, and pressing Enter adding a trailing space without opening
   choices:** If you type `/model` or `/effort`, press Escape to close the slash menu, and then press Enter, Farhelm
   fills in `/model ` or `/effort ` with a trailing space without opening the list of models or effort levels. Pressing
   Enter again keeps the same text and still opens nothing, no matter how many times you press Enter. You only get the
   choice list back by editing the text (such as pressing Backspace or typing a letter). Nothing is sent or lost,
   whereas completing `/model` with Tab, pressing Escape, and then pressing Enter does open the choice list. Should
   Farhelm leave this behavior as it is, fix it so pressing Enter on bare `/model` or `/effort` opens the choice list
   even after an earlier Escape, or defer it for later review?
3. **Anything else needed after these slash-menu changes:** Beyond items 1 and 2 (and excluding later work already
   planned separately for Codex chat support and preparing a fresh conversation in the background during `/clear`), does
   anything else in these changes need a fix, follow-up, or decision?

## As the user

1. I complete the agent's `/clear` with Tab, then the agent briefly stops offering it while keeping its other commands,
   and I edit my draft so the slash menu reopens. I see only Farhelm's own `/clear` with nothing highlighted, and
   pressing Enter warns that my choice is not available right now. Moments later the agent offers its `/clear` again and
   that warning disappears. I assume I can try again now, so I press Enter—or Tab—and nothing happens at all. Because
   the only row on screen is Farhelm's `/clear` (which starts a fresh conversation), I do not want to guess blindly, and
   nothing on screen tells me that pressing Escape and then Enter will run my saved command.
2. I type `/model`, press Escape out of habit or to read the conversation behind the menu, and then decide I do want to
   switch models and press Enter. A trailing space appears and nothing opens. I press Enter again and again, and still
   nothing happens. I assume `/model` is broken, with no hint that deleting the space would bring the list back.
3. In everyday chat use, typing `/`, picking a command, getting interrupted, and coming back to press Enter runs the
   exact command I picked or explains why it cannot, and the menu never jumps under my finger while open. If I read
   Farhelm's website guides before the next website update, they still describe the old `/clear` behavior (saying
   `/clear` throws away queued messages while the agent is busy) and the old command order, though Farhelm itself now
   refuses `/clear` with an explanation instead of discarding queued messages.

## Decision

1. **Enter or Tab doing nothing silently when a missing picked command comes back while the menu is open — tentative
   (recommendation):** Fix this in a follow-up so Enter and Tab never silently do nothing here and never run a command
   that is not shown on screen. By a 2–1 majority, the recommendation is to keep the open menu rows still and have Enter
   or Tab show a brief message saying your saved command is available again and that pressing Escape followed by Enter
   runs it (or you can pick a listed row). One dissenting view favored having Enter or Tab refresh the open menu with
   your picked command highlighted so the next Enter runs it. Leaving the silent dead key alone was turned down because
   clearing the earlier warning makes it look like the command is ready while leaving you with no clue why Enter and Tab
   stopped responding. Running the unshown command directly on Enter was turned down because the only visible row may be
   a different command with the same name (such as Farhelm's own `/clear`), so keys must never run something not shown
   on screen.
   - _Limits:_ Under the majority recommendation, running the restored command still takes two keys (Escape, then Enter)
     and the restored command does not appear inside the already-open menu (avoidable by refreshing the open menu on
     Enter/Tab or running the saved command immediately, though running immediately risks executing an unshown command
     and refreshing adds another way open rows can change; small because reaching this state requires the agent to drop
     your picked command while keeping other commands, you reopening the menu during that gap, and the command returning
     before you close the menu).
2. **Typing `/model` or `/effort`, pressing Escape, and pressing Enter adding a trailing space without opening choices —
   confident:** Fix this in a follow-up so pressing Enter on bare `/model` or `/effort` (with or without trailing
   spaces) opens the choice list even after an earlier Escape, while keeping Escape's existing meaning for incomplete
   typed commands (such as `/cl`, which still sends as text) and keeping recalled messages distinct from typed commands.
   If the agent offers no choices, an interactive question from the agent is currently open, or the chat pane is too
   small to fit the list, Farhelm explains why instead of silently doing nothing. Leaving this alone or deferring it was
   turned down because typing `/model`, pressing Escape, and pressing Enter is ordinary keyboard use, submitting bare
   `/model` or `/effort` with no value has no other meaning than asking for choices, and nothing tells you that editing
   the text would wake the list up.
   - _Limits:_ The choice list still cannot open when the agent has no choices, an interactive question from the agent
     is open, the chat pane is too small to fit the list, or you pressed Up to recall a past bare `/model` or `/effort`
     from message history (where Farhelm keeps Up and Down browsing history instead of opening the choice list, though
     editing the recalled text or typing a value after a space still works). Lack of room or unavailable choices is
     necessary; leaving history browsing active instead of opening the choice list on a recalled bare `/model` or
     `/effort` is avoidable (by ending history browsing on Enter) and small because few users recall a bare `/model` or
     `/effort` from history.
3. **Anything else needed after these slash-menu changes — confident:** Nothing else needs to happen beyond items 1 and
   2. Adding a separate follow-up to update Farhelm's website guides was turned down because website guide updates are
   already handled on the normal documentation update cycle rather than per code change, and the remaining case where
   typing `/c` and pressing Enter while the menu is open selects and runs `/clear` (starting a fresh conversation) is
   already tracked separately.
   - _Limits:_ Website guides remain out of date until the next documentation update (avoidable by updating them
     immediately; small because Farhelm itself now refuses `/clear` with a reason instead of discarding queued messages,
     so following the older guide loses nothing). Also, if you type `/mo` right before a fresh session finishes loading
     its model list, the models arrive while the menu is open, and you press Tab (which normally opens the model choices
     immediately, like Space or Enter), the menu instead closes showing `/model ` and its picked-command label until one
     Enter press opens the choices (avoidable by letting Tab open choices for value commands once models have arrived;
     small because it requires Tab timed during initial startup and one Enter opens the list).

## Why

Both Q1 and Q2 leave the user pressing Enter and getting no response with no explanation on screen, directly colliding
with the maintainer's 2026-12-24 principle against silent failures (`2026-12-24-no-silent-failures.md`) and, for Q2,
with the 2026-12-24 ruling that closed model lists should reopen cleanly rather than requiring a text edit
(`model-list-does-not-reopen.md`).

On Q1, when the agent restores the withdrawn command, `DirectAgentView` clears `PICK_WITHDRAWN_TEXT` (`view.rs:10367`),
while the picked-command pill stays hidden while the menu is open (`prompt_strip.rs:1007`) and the `Esc closes` hint is
hidden whenever settings occupy the strip (`prompt_strip.rs:1002`). Meanwhile `DirectAgentView::slash_target`
(`view.rs:5142-5166`) drops `Target::Unhighlighted` silently, so both `submit` (`view.rs:3843-3845`) and
`complete_slash` (`view.rs:5433-5437`) return with no feedback. Although reaching this state is narrower than the brief
first suggested—because an initially empty agent section still populates on arrival, requiring a partial withdrawal with
a matching row still shown—the fix is only a handful of lines in `view.rs` beside Q2's fix and removes the awkward
`"If the menu is open and nothing is highlighted, press Escape first."` caveat from
`releasing/changelog.d/slash-relisted-pick-refused.md`. Keeping open rows frozen honors `R-51AQN` and avoids running a
refreshed row if a user taps Enter twice, while the minority's refresh-on-Enter/Tab approach avoids adding a new notice
string and saves the Escape detour.

On Q2, `dismiss_slash` (`view.rs:5044-5053`) sets `self.slash.draft.reopen = false` on Escape, and `run_slash` in the
`Run::Fill` arm (`view.rs:5214-5229`) gates `offer_choices` on `draft.reopen || draft.kind.pick().is_some()`. That makes
Tab-completed `/model` reopen after Escape while identically spelled typed `/model` loops forever on `Run::Fill` with
`offer_choices == false` (`submit` at `view.rs:3849-3869`). Removing that `reopen` gate for bare `/model` and `/effort`
in `Run::Fill` (and setting `reopen = true`) is a few lines in `view.rs` with no new state, while `slash.rs:779` already
handles refusals when no choices exist.

On Q3, inspecting commits `9d0cfc453` (#6812) and `52dfe9ad3` (#6821) confirms the rebuild met all acceptance criteria:
old state-guessing structures (`Completed`, `LostPick`, `MovedDefault`, etc.) are deleted, `R-51AQN` shrank below a
quarter of its prior length, and `/c` + Enter is already tracked in
`review_feedback_queue/bare-slash-enter-runs-clear.md`. Regular code and plan PRs are fenced off from editing
`website/src/content/docs/` (`website/AGENTS.md`), and the dedicated docs-refresh workflow already reads `CONTRACT/`
updates (`R-QHC43`) and `releasing/changelog.d/` (`slash-draft.md`, `slash-rows.md`, `slash-relisted-pick-refused.md`
are all present at `1b297ea01`). The minor timing quirk C noticed (`complete_slash` passing `may_open = false` at
`view.rs:5448` if models arrive while `/mo` is open and the user presses Tab) leaves an explicit `Farhelm /model` pick
ready for one Enter and needs no separate follow-up.

## Where the members differed

- **Q1 (chair correction to script readout):** The council script reported Q1 as "agreed, all confident" because all
  three members picked Option B with `confident` and `small` limits in both rounds. **The chair corrected Q1's outcome
  to `tentative`** because members agreed that Enter and Tab must never silently do nothing and must never run an
  unshown command, but split 2–1 on the visible behavior after round 2. In round 1, A favored having Enter or Tab
  refresh the open menu with the picked command highlighted, while B and C favored keeping open menu rows frozen
  (`R-51AQN`) and showing a brief notice explaining to press Escape and then Enter (or pick a listed row). In round 2, A
  switched to B's brief-notice approach (arguing that both cost two keypresses and repeated Enter taps could run a newly
  refreshed row before the user reads it), while C switched to A's round-1 refresh-on-Enter/Tab approach (arguing it
  avoids an Escape detour and a new refusal message while keeping rows frozen against asynchronous updates). Thus the
  final split was 2–1: A and B for keeping rows frozen with a brief notice, C for refreshing the open menu on Enter/Tab.
- **Q2:** All three members agreed from round 1 with confidence on Option B (fixing bare `/model` and `/effort` after
  Escape so Enter opens the choice list), so Q2 did not go to round 2.
- **Q3:** In round 1, A and C picked Option A (nothing else needed beyond Q1–Q2), while B picked Option B (`avoidable`
  limit) solely to include the outdated website guides (_Work in a session_, _Antigravity_, and _Keyboard shortcuts_) in
  the next documentation refresh. In round 2, after verifying `website/AGENTS.md` and confirming that the contract
  updates and all three changelog fragments are in place for the normal docs-refresh workflow, B joined A and C on
  Option A (3–0 confident, `small` limits). The best argument for Option B was that the website's `/clear` text stays
  misleading until the next docs refresh runs, which all three judged already covered by the standard docs workflow and
  mitigated by Farhelm's in-app refusal message.

## Members' answers

### Q1: A, first answer

#### As the user

I completed the agent's own `/clear` with Tab, the agent stopped offering it for a moment, and I opened the menu again
meanwhile. My command is in the box, nothing in the list is highlighted, and Enter does nothing. The hint says "Esc
closes", so I'd probably get out with Escape. It is very rare, but a dead Enter key feels like a hang. I'd want Enter to
do something I can see.

#### Decision

Enter and Tab should never do nothing here. Once the agent offers my command again, Enter or Tab refreshes the list with
my command highlighted, and the next Enter runs it.

#### Why

The rows are frozen so they don't move under my finger. That doesn't justify ignoring a key I pressed on purpose.

The case is rarer than the brief suggests. If the agent's whole list was missing, as after a reconnect or a fresh
conversation, the open menu fills in and highlights my pick. The dead key needs an agent that drops my command but keeps
others, while the menu still shows a matching row. Rarity alone would justify leaving it. But the fix is tiny and fits
in one small change with Q2, and the maintainer wants silent failures fixed unless the fix is very complex.

I prefer refreshing to running the pick at once. The only visible row can be Farhelm's `/clear` while my pick is the
agent's, so the screen should show which one will run.

#### What the user would still run into

One extra Enter in this rare state. Running the pick at once would remove it, at the cost of running something not
shown. A typical user won't meet it.

#### Doubts

Running the pick at once is also defensible, since Escape then Enter already does that.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I completed the agent's own `/clear` with Tab, and the agent stopped offering it for a moment. I reopened the menu, saw
only Farhelm's `/clear` with nothing highlighted, and was told that my choice wasn't available. Then that message went
away. Now Enter and Tab do nothing, and nothing on screen tells me why. I'd want to know how to run my command without
starting a new conversation by mistake.

#### Decision

Keep the open list as it is. Enter or Tab shows a short message: my command is available again, and Escape followed by
Enter runs it. Picking a listed command still works too.

#### Why

The user gets a clear way forward, and the list keeps the promise that it doesn't change while it is open.

The message matters more than I first allowed. The earlier warning clears itself when the command returns, which looks
like "try again now". The label naming my pick is hidden while the menu is open, and the "Esc closes" hint is hidden
whenever the settings are showing, which is most of the time.

The change is a few lines beside Q2's fix. The draft release note's advice about pressing Escape can then go.

#### What the user would still run into

They have to press Escape before Enter. Reopening the list with fresh rows would avoid that, but it isn't worth another
way for the list to change. A typical user will never reach this state.

#### Doubts

None.

#### What changed

I now prefer the message to refreshing the list. Both cost two key presses, so refreshing saves nothing. Someone tapping
Enter repeatedly to retry could also have the refreshed row run before they had read it. A message can't run anything.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I picked the agent’s `/clear`, and the agent temporarily stopped offering it. I see Farhelm’s own `/clear` in the menu,
with nothing highlighted. I try Enter again when the warning disappears. Nothing happens. I’m reluctant to experiment
because the other command starts a fresh conversation.

#### Decision

Keep the menu still. When the original choice becomes available again and nothing is highlighted, have Enter and Tab
explain that Escape closes the menu and Enter then runs the saved choice.

#### Why

The disappearing warning suggests the problem has cleared. I need to know how to proceed, especially when the only
visible command has a different effect.

Farhelm already distinguishes a withdrawn choice from an available choice missing from the open menu. The latter reaches
a deliberate silent return. Giving that case an explanation is inexpensive and preserves the rule that keys act on what
the user saw.

The existing “Esc closes” hint appears only when the settings and queue leave room for it. Even then, it doesn't explain
what survives dismissal. The explanation should be available independently of that hint.

#### What the user would still run into

The user must close the menu before running the saved choice. Reopening the menu with fresh rows on an explicit keypress
could remove that step, but would introduce another way for the list to change. The extra step matters little because
the command must disappear, the menu must reopen over the missing pick, and the command must return during that opening.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I completed the agent’s `/clear` with Tab. The agent stopped offering it, and I reopened the menu. Now the warning has
disappeared, but the only visible command is Farhelm’s own `/clear`. Enter and Tab do nothing. I want to know how to run
my original choice without accidentally starting a fresh conversation.

#### Decision

Keep the menu rows frozen. When the saved choice becomes available again, Enter or Tab should explain that Escape closes
the menu and Enter then runs the saved choice.

#### Why

The user needs a visible response and a safe way forward. The existing “Esc closes” hint doesn't explain what happens to
the pick, and it disappears altogether when the settings occupy the strip.

Refreshing on Enter would make the restored command visible. That is useful, but it introduces another circumstance in
which the open list changes and another meaning for Enter and Tab. A short explanation preserves the existing behavior
of all three keys.

The availability check already distinguishes this case from a choice the agent still isn't offering.

#### What the user would still run into

Running the restored command requires Escape followed by Enter. Refreshing on the first keypress could save one
keystroke. The extra step is small because this requires a partial withdrawal of the agent’s commands, reopening the
menu while the pick is absent, and its return during that opening.

#### Doubts

None.

#### What changed

A correctly points out that an initially empty agent section can fill itself, making this rarer than I first described.
That strengthens the case for the simpler notice. C’s observation about the missing hint reinforces the need for
independent feedback.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I picked an agent's `/clear` command, then edited my draft while the agent temporarily stopped offering it. The slash
menu opened showing Farhelm's `/clear` with nothing highlighted. When I pressed Enter, Farhelm told me the agent wasn't
offering that choice right now. A moment later the agent offered its `/clear` again, and that warning vanished. Now
there is no warning, no picked-command label, and (in a normal session with settings visible) no hint telling me to
press Escape. I press Enter—or Tab—and nothing happens at all. I would wonder if the app stopped responding.

#### Decision

Fix this in a follow-up so pressing Enter or Tab when the open menu has nothing highlighted never fails silently: show a
brief message explaining to press Escape to close the menu or pick a listed command, without running anything unshown or
changing the frozen rows.

#### Why

When the command returns, Farhelm actively clears the withdrawn-command warning (`view.rs:10367`) while hiding both the
picked-command pill (`prompt_strip.rs:1007`) and the `Esc closes` hint whenever settings appear on the strip
(`prompt_strip.rs:1002`), leaving the user clueless. Running the invisible command directly would violate "keys act on
what was on screen", whereas showing a short notice keeps open rows frozen and satisfies the maintainer's ruling against
silent failures (`2026-12-24-no-silent-failures.md`). Even though reaching this takes a narrow sequence (a Tab-completed
agent command withdrawn while another agent command remains and a prefix-mate matches, reopened mid-withdrawal, then
restored while open), the fix is roughly ten lines in `view.rs:5163` right beside Q2's fix and removes the release-note
caveat.

#### What the user would still run into

The restored command still won't appear inside the already-open menu; the user must press Escape or pick a listed row.
That is avoidable by mutating open rows, which would defeat freezing open menus, and small because the notice tells the
user exactly what key to press.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I completed an agent's `/clear` with Tab, then edited my draft while the agent temporarily stopped offering it. The
slash menu opened showing Farhelm's `/clear` with nothing highlighted, and Enter told me the agent wasn't offering that
choice right now. A moment later the agent offered its `/clear` again and the warning disappeared, leaving no warning,
no picked-command pill, and (when settings show) no hint to press Escape. When I press Enter or Tab, I want Farhelm to
respond clearly rather than acting frozen—and never to silently run a command that isn't shown on screen.

#### Decision

Fix this in a follow-up so pressing Enter or Tab here never does nothing: once the agent offers the saved command again
while the menu has nothing highlighted, Enter or Tab refreshes the open menu with that picked command highlighted, so
the next Enter runs it cleanly.

#### Why

Refreshing on the user's explicit Enter or Tab press is better for the user than showing a notice telling them to press
Escape first: it takes two keys (`Enter` to see the restored command highlighted, `Enter` to run it) instead of reading
an awkward workaround and pressing `Esc` then `Enter`, and works naturally for Tab too. It still honors the purpose of
`R-51AQN`—rows never shift asynchronously under a user's finger, only in response to an explicit key when nothing is
highlighted, matching how `Slash::change` (`slash.rs:1135–1148`) already starts a fresh `Opening` on a user gesture when
the old catalog doesn't match. It never runs an unshown row, adds zero new refusal strings or clearing states, removes
the release-note caveat, and rides cleanly alongside Q2's tiny fix in `view.rs`.

#### What the user would still run into

The user presses Enter once to refresh and see the restored command highlighted, then once more to run it. Running it
immediately would avoid the extra press at the risk of executing a command that wasn't visible while Farhelm's `/clear`
was on screen; this is avoidable and small because reaching this state requires a rare multi-step sequence.

#### Doubts

None.

#### What changed

Adopted Member A's refresh-on-Enter/Tab mechanism over my round-1 brief notice. A's approach eliminates the awkward
Escape detour and avoids adding a new refusal message and clearing lifecycle, while preserving frozen rows against
background updates and keeping keys bound to what is shown on screen.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I type `/model`, press Escape because the menu is in my way or out of habit, then decide I do want to change the model
and press Enter. A space appears and nothing else happens, however often I press Enter. I'd think the command was
broken. I want the list of models.

#### Decision

Enter on `/model` or `/effort` with no value always opens the list of choices, even after Escape. If the list can't open
because a question is waiting or the pane is too small, Farhelm says so.

#### Why

Escape means "close this menu now". Pressing Enter afterwards on a complete command is a new, clear request, and these
commands have no other meaning without a value. Nothing is sent as text either way, so nothing is protected by refusing.

It also behaves differently from a near-identical case for a reason I couldn't guess: if Tab wrote `/model `, Escape and
then Enter does open the list. Two or three ordinary keystrokes reach the broken case, and the way out (edit the text)
isn't suggested anywhere.

I checked the code, and the loop is real. The change is small and local. Escape should keep its meaning for unfinished
text such as `/cl`, where Enter then sends it as typed.

#### What the user would still run into

In a very small pane the list can't be shown, so I'd have to type the model's name or enlarge the pane. A list does need
some room, and most people won't hit this.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I type `/model`, dismiss the menu to look at the conversation, then decide to change models after all. Enter adds a
space. Another Enter appears to do nothing. I have no reason to guess that deleting the space will bring the choices
back.

#### Decision

Enter on a typed `/model` or `/effort` without a value should open the available choices, including after Escape. Keep
the existing behavior for sending ordinary messages and completing partial commands.

#### Why

Escape dismissed the previous menu. Pressing Enter on a complete settings command is a fresh request to use it. There is
no competing action the user could reasonably be asking for here.

Farhelm already opens the choices after Escape when Tab completed the command. The distinction between completing
`/model` with Tab and typing the remaining letters is invisible once the menu closes.

The command handler already distinguishes a missing value from a complete choice, an unavailable setting and an ordinary
message. Let the missing-value case request the list directly. Preserve the distinction between a typed command and a
recalled message that happens to contain the same words.

#### What the user would still run into

An agent may offer no choices, or a waiting question may prevent a change. Say why. Where the pane cannot fit the list
or the arrows are being used to browse history, explain how to reach the choices instead of repeatedly inserting the
same space. The user can still type a value directly.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I type `/model` or `/effort`, press Escape to get the slash menu out of the way, and then press Enter to choose a model
or effort level. Farhelm adds a space to make `/model ` and nothing opens. I press Enter again, and again, and nothing
happens—no choice list, no message. I would think the command is broken and never guess that pressing Backspace or
typing a letter is required to wake the list up.

#### Decision

Fix this in a follow-up so pressing Enter on bare `/model` or `/effort` (with or without trailing spaces) opens the
choice list even after an earlier Escape.

#### Why

Typing `/model`, pressing Escape, and pressing Enter is ordinary keyboard use. Submitting bare `/model` or `/effort`
when the agent offers choices has no other meaning than asking for the choice list; Escape dismissed the command menu,
not the user's later request to pick a model. Today `dismiss_slash` (`view.rs:5045`) clears `draft.reopen`, and
`Run::Fill` (`view.rs:5214`) checks `draft.reopen || draft.kind.pick().is_some()`, leaving Enter a silent dead key
forever (`slash.rs:779` already returns a refusal if no choices exist). Removing that `reopen` gate in `Run::Fill` (and
setting `reopen = true`) is a few lines in `view.rs` with zero added state and aligns directly with
`2026-12-24-no-silent-failures.md` and `model-list-does-not-reopen.md`.

#### What the user would still run into

If the pane has no room for the menu, a question form is waiting, or the user pressed Enter on a bare `/model` recalled
during a history walk, the choice list still won't open (typing a value after `/model ` still works). Lack of room is
physical; keeping history-walk arrows for history rather than ending the walk on bare `/model` is avoidable by ending
the walk on Enter, and small because few users set aside and recall a bare `/model`.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I type `/`, pick a command, get interrupted, come back and press Enter. The command I picked runs, or I'm told it isn't
available. The list doesn't move while I read it. That is what I'd want, and beyond the two cases above I found no
ordinary sequence that breaks it.

#### Decision

Nothing else needs to happen because of these changes.

#### Why

I read the report, the menu's rules and the code that decides what Enter, Tab and a click do. Refused commands keep the
draft and files, and late commands are added without moving the highlight.

Two things nearby are still wrong, and both already have a route:

- Typing `/c` and Enter on the way to the agent's `/compact` starts a new conversation. It is in the feedback queue as
  high priority, correctly narrowed by this work.
- The website still says that `/clear` throws away waiting messages, and it doesn't mention that Enter can reopen the
  menu. The docs refresh goes through everything that landed since the last one, so it should pick this up.

When Q1 is fixed, the draft release note that says to press Escape first should change with it.

#### What the user would still run into

The website is out of date until the next docs refresh. Nothing fundamental requires that, but the in-app behavior is
safer than what the page describes, so nobody loses anything by believing it. The `/c` case remains until its own
triage.

#### Doubts

I read the code and tests but ran nothing.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I type `/`, pick a command, get interrupted, come back and press Enter. The command I picked runs, or I'm told that it
isn't available. If I look up `/clear` on the website, I read that it throws away waiting messages, try it, and Farhelm
refuses and says what is in the way.

#### Decision

Nothing else needs to happen because of these changes. The website pages get corrected in the next docs refresh, which
already covers them.

#### Why

Beyond Q1 and Q2, I still find nothing in the menu that needs work.

The docs refresh reads everything that landed since the last one, along with the product rules and the draft release
notes. Its instructions say that most changes need no extra note. The changes to the menu, `/clear` and Escape are all
recorded there, so a follow-up from this review would only repeat work that is already routed.

#### What the user would still run into

- The website is out of date until that refresh. Bringing the refresh forward would remove this. Someone who believes
  the page tries `/clear` and is refused with a reason, so nothing is lost.
- Member C found that pressing Tab on `/model` in the moment its choices first arrive can leave the list closed. One
  Enter opens it.

#### Doubts

If no docs refresh is expected before the next stable release, it would be worth asking for one. That is a question of
release timing and not a leftover of this plan.

#### What changed

Nothing. Member B is right that the `/clear` text is the most misleading part, and that waiting messages could stay
queued against the reader's intention. But Farhelm's refusal tells them so at that moment, and the correction B asks for
already happens under the existing process.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I look up how to abandon a task with several messages waiting. The guide says `/clear` immediately discards them, even
while the agent is working. I try it and Farhelm refuses. I need to know how to take those messages back before the
agent gets to them.

I also use the keyboard shortcuts page to learn what Enter will do when I start typing a command and switch away.

#### Decision

Include the slash menu and the changed behavior of `/clear` and Escape in the next documentation refresh. I found no
additional change to the menu itself that warrants scheduling from this review.

#### Why

The consequences of following the old instructions are more important than the outdated command order. Someone relying
on `/clear` to discard waiting messages could leave work queued that they intended to withdraw.

I checked the current guides. Both _Work in a session_ and _Antigravity_ still describe discarding queued messages. The
former also says every unrecognized command is sent as a prompt. The keyboard shortcuts page still lists `/clear` first.

A single documentation follow-up can cover the new order, how to take back messages and stop the turn, which picks
survive Escape, and when Enter reopens a partial command. The code and tests otherwise support the principal promises of
the rebuild. The `/c` default already has its own finding.

#### What the user would still run into

Until the refresh, users consulting those pages can receive materially wrong advice. Bringing the documentation
correction forward would remove that exposure.

#### Doubts

None.

Option: B Confidence: confident Limits: avoidable

### Q3: B, final answer

#### As the user

I pick a command, switch sessions and come back. The draft still tells me whose command I picked. Enter runs it or
explains why it cannot. That is the behavior I want.

If I consult the website, however, I still get incorrect instructions about clearing waiting messages and incomplete
commands.

#### Decision

Nothing additional needs scheduling under this plan beyond Q1 and Q2. Let the existing documentation refresh cover the
changed behavior.

#### Why

The important question is whether the discrepancies will reach the people updating the guides. I checked the
documentation workflow and the relevant release fragments. The refresh already reads the product contracts and release
fragments, which explicitly describe the new command order, partial-command reopening, saved picks and refusal to
discard waiting messages.

There is no hidden interaction here that requires a separate pointer for the documentation writer.

The remaining `/c` default issue already has a feedback item. The late-arriving settings case C identified leaves an
explicitly completed command ready for Enter, which is a reasonable outcome for Tab.

#### What the user would still run into

The guides remain inaccurate until the refresh. Someone consulting them could misunderstand what happens to waiting
messages, although the refusal itself explains that the clear did not proceed. An earlier documentation refresh would
shorten that interval. I wouldn't create a separate work item for it.

#### Doubts

None.

#### What changed

I initially treated the documentation discrepancy as untracked work. A and C identified the existing workflow, and the
chair’s evidence confirms that it already receives the information needed to correct these pages. That changes my
recommendation.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

Using the rebuilt slash menu, bare `/` starts on `/model` instead of `/clear`, exact names beat longer matches, open
rows stay still while I choose, a pill names my picked command when the menu is closed, withdrawn picks stay in my draft
with their files and tell me why they didn't run, and recalled or dictated messages stay messages until I edit their
first word. Beyond Q1 and Q2, nothing feels surprising or missing in everyday use.

#### Decision

Nothing else needs to happen for this plan beyond the Q1–Q2 follow-ups and the effort-level work handled in Q8.

#### Why

Checking commits `9d0cfc453` and `52dfe9ad3` against the plan's acceptance criteria shows the rebuild met its goals
cleanly: all old guessing structures (`Completed`, `LostPick`, `MovedDefault`, etc.) are gone, `R-51AQN` shrank below a
quarter of its prior length, Wayland dropped pastes and Undo of appended voice instructions were caught and fixed, and
the remaining `/c` + Enter finding is already tracked in `review_feedback_queue/bare-slash-enter-runs-clear.md`. The
website's slash-command and shortcut pages wait for the standard docs refresh (`website/docs-notes.d/README.md`).

#### What the user would still run into

If you type `/mo` in the brief moment before a fresh session reports its models, models arrive while the menu is open,
and you press Tab instead of Space or Enter, the menu closes leaving `/model ` and the `Farhelm /model` pill until you
press Enter (`complete_slash` passes `may_open = false` at `view.rs:5448`). Avoidable with a one-line check for value
built-ins, and small because it requires timing Tab during initial metadata arrival and one Enter opens the list.
Website docs also lag until the next docs refresh (avoidable, small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

With the rebuilt slash menu, bare `/` highlights `/model`, exact names win over longer prefixes, open rows stay still
while I choose, a pill names my picked command when the menu closes, withdrawn commands refuse safely without losing my
draft or files, and recalled or dictated messages stay messages until I edit their first word. Beyond Q1 and Q2, nothing
in the menu feels broken or missing.

#### Decision

Nothing else needs to happen for this plan beyond the Q1–Q2 follow-ups and the effort-level work in Q8.

#### Why

Commits `9d0cfc453` and `52dfe9ad3` met every acceptance criterion, deleted all old state-guessing structures, and
shrank `R-51AQN` below a quarter of its former length. Member B's sole reason for Option B—updating the _Work in a
session_, _Antigravity_, and _Keyboard shortcuts_ website guides—is already handled by the repository's normal workflow:
`website/AGENTS.md` fences code PRs off from editing `website/src/content/docs/`, and the dedicated docs-refresh flow
already inspects `git log`, `CONTRACT/` updates (`R-QHC43`), and `releasing/changelog.d/` (`slash-draft.md`,
`slash-rows.md`, `slash-relisted-pick-refused.md` are all in place). Scheduling an extra Q3 follow-up just to tell the
docs refresh to do its standard job adds overhead without changing the outcome.

#### What the user would still run into

Website guides lag behind `main` until the next docs refresh runs (avoidable, small: the app itself is safer than the
old `/clear` wording, refusing instead of discarding). Also, pressing Tab on `/mo` when models arrive while the menu is
open closes the menu into the `Farhelm /model` pill until Enter (`view.rs:5448`, avoidable and small).

#### Doubts

None.

#### What changed

Held Option A. Member B confirmed no code change is needed beyond Q1–Q2, and the verified `website/AGENTS.md` workflow
shows the docs refresh already covers these contract and changelog changes without a separate Q3 follow-up.

Option: A Confidence: confident Limits: small

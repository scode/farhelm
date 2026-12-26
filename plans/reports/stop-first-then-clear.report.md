### What this was about

This plan is about stopping the agent and starting over in Farhelm's own chat view, which Antigravity (Farhelm) sessions
use. What a user met before:

- `/clear` on a busy agent threw away every waiting message, those from other agents included, and still left the old
  conversation open.
- Escape often did nothing: with a draft in the message box, with an attachment there while a message waited, while the
  agent waited for an answer to its question, or for a setting change or `/clear` that the agent never answered. That
  last state showed nowhere, and only Restart ended it.
- A stop named no turn. Pressed just as a turn ended, it stopped the next queued message instead, along with the
  commands the agent had left running.
- When the agent ignored a stop, nothing said so.

You decided that `/clear` may refuse on a busy agent as long as pressing Escape often enough always gets it idle, that
the first Escape puts a question away and the next one stops the agent, and that Escape may refuse a waiting permission
request at once, without the short guard that the answer keys have.

### Things you should know

- **`/clear` now starts a new conversation or changes nothing.** When something is in the way, it stays in the message
  box and a line says what that is and what to press. On an idle agent it works as before, with one Enter.
- **Each press of Escape does one thing, and only to what is on screen.** It puts an open question away, takes back a
  waiting message, stops the turn, refuses a permission request, or gives up on an unanswered setting change or
  `/clear`. The draft stays throughout.
- **In one case only Restart gets the agent idle, as you accepted.** Once a `/clear` in Guarded mode has its new
  conversation but the agent hasn't finished setting it up, Escape does nothing and the line says `Restart if stuck` (or
  `Stop if stuck`, where Restart isn't offered). Giving up there could leave an agent that acts without asking.
- **There is a second exception, which you have not seen before: while an agent approval card waits, Escape doesn't
  refuse a permission request that waits with no turn running.** The card can cover the request, so you would refuse
  something you can't see. Answer the card, and Escape works again. A running turn can still be stopped meanwhile. The
  spec-compliance review found the problem and I decided on this way out.
- **A turn in a restored conversation whose ID is too long to send can't be stopped with Escape either.** That was so
  before.
- **All of this depends on the agent honoring a stop.** If it is still running ten seconds after you asked, the line
  above the message box says so and names Restart, or Stop where Restart isn't offered.
- **Giving up on a setting change leaves its outcome unknown.** The conversation then shows a warning that says so. If
  it was a switch to a mode that acts without asking, Farhelm treats it as made and shows the YOLO shield.
- **Ctrl+C is unchanged with a question open:** it clears the draft and doesn't stop the agent.
- **Where the work goes beyond the plan or decides something it left open:**
  - While the agent is connected, a stop's line comes before what the agent is doing or waiting for, `Starting…`
    included. Before a turn has started it stays at `Stopping`, since nothing is known to run.
  - A `/clear` that the host refuses after the message box was emptied comes back into it, also beside attachments. If
    you have typed something else by then, it is under Up.
  - If you send a message, press Escape before the agent has it, and then use `/clear`, the app lets `/clear` through.
    Otherwise a message whose refusal got lost would block `/clear` until the next reconnect. If the message did arrive,
    the host refuses `/clear`, and nothing is lost.
  - The new states of the line are announced to screen readers.
- **The work now sits on a newer `main`.** I moved it there before applying the wording findings. In the meantime `main`
  had gained its own guard against a quick second Escape after the command menu closes, so I dropped mine. A second
  press within half a second still stops nothing.
- **Another finished plan that hasn't landed, `screen-readers-reach-controls`, touches neighboring text** in the same
  files. I expect merge work there, not design work.

### Open questions and possible follow-ups

- **The effort behind this plan (ending the stream of bugs in how the chat view queues, sends, stops and clears
  messages, `efforts/direct-agent-slash-and-clear.md`): I recommend going on with `keep-typed-messages`. It is planned
  but on hold, so it starts only once you take it off hold. I would plan nothing further ahead yet.** That plan makes
  the host keep one record of what became of each message, so that the app no longer has to guess. What the work showed:
  - The effort blamed three things that Farhelm guessed instead of knowing: what a stop is aimed at, what became of a
    message, and what the text in the message box means. The first is gone: every stop names its target and does nothing
    once that is gone. With the discard gone too, a mistimed `/clear` no longer costs a message.
  - What became of a message is now the largest thing the app still guesses. When the host refuses a message and the app
    doesn't hear of it, the app goes on showing it as being sent. Escape and `/clear` each needed a special condition
    for that, which `keep-typed-messages` should make unnecessary and remove.
  - I found no reason to abandon the direction. `slash-menu-keeps-the-pick`, which rebuilds the command menu around what
    the user picked, is planned too and starts by itself after `keep-typed-messages`. I suggest leaving it queued. The
    `/clear` that sets up the new conversation in the background isn't planned. I would leave it until then, and until
    Codex in the chat view, which the effort puts first.
- **A stop pressed while disconnected is dropped without a word, and a message sent after a slow stop waits without a
  reason.** I left it because this plan covers what a stop does, not what a lost connection or a waiting message shows.
  No plan covers it. I suggest a task of its own.
- **In ordinary use nothing on screen names a way to stop a turn.** Escape works, but on screen only a refused `/clear`
  says so. I left it because a button or a hint is a new control that this plan doesn't describe. It also needs a task
  of its own.
- **Four older warnings still end in "it goes on as before".** They appear when an agent refuses to start a new
  conversation, or answers without naming one that Farhelm can use. The wording review and the landing monitor replaced
  that ending in the two warnings beside them, because "it" is unclear there. I left these four because the review
  didn't name them, and any wording beyond its findings would have needed another review. I suggest changing them the
  next time that text is touched.
- **Three pages of the docs website are out of date.** The Antigravity page and the page on working in a session still
  say that `/clear` discards queued prompts, and the Keyboard shortcuts page says that Escape takes back a message or
  stops the turn only with an empty message box. I left them because plans like this one don't edit the docs pages. The
  next docs refresh should correct all three.
- **An agent that is asked for a new conversation and then given up on may keep one that Farhelm never uses.** The plan
  accepts this, and lost output already led to it before. I left it because the agent offers no known way to take the
  request back. The background `/clear` would be the place to look at it again.

### The PRs

- PR1 ([#6721](https://github.com/scode/farhelm/pull/6721/changes)): a stop names the turn, message, permission request
  or unanswered change that was on screen, and does nothing once that is gone.
- PR2 ([#6722](https://github.com/scode/farhelm/pull/6722/changes)): Escape gets the agent idle from every state except
  those named above, and the line above the message box says when it is stopping, when it doesn't stop, and when a
  change is unanswered.
- PR3 ([#6723](https://github.com/scode/farhelm/pull/6723/changes)): `/clear` refuses on a busy agent and says what is
  in the way.

### Checks

Run now, on Linux, after the move to the newer `main` and with the new wording in:

- `cargo nextest run --locked --workspace --exclude farhelm-desktop`, limited to the whole libraries of the app, the
  protocol and the helm's client, the chat view's host side in the supervisor, the helm's attention and session list,
  and the end-to-end files `direct_agents` and `direct_viewer`: 7336 passed and 2 failed, run
  `0f19be6c-b9b9-4b8a-9ee1-4edf48b1ef2a`. The two failures were tests that still looked for a phrase the wording review
  had replaced. I corrected those two lines. No other code changed after this run.
- The host side's tests again on the final code: 589 passed, run `72c2b291-57f4-485a-ba55-6a5cd5e1b900`.
- The libraries of the app and the protocol and the chat view's host side on PR1 alone (7155 passed, run
  `d1dffa63-7361-46b1-8152-085d2cfab7da`) and on PR2 alone (7172 passed, run `7b6cf946-130c-44fd-b9d3-a93e9905709c`).
- One end-to-end test did nothing, because it needs zsh and the test machine has none. It tests a command that runs
  before the agent starts, which this plan doesn't touch. The end-to-end tests don't run the app's chat view.
- `python3 scripts/check-gui-goldens.py` (all reference pictures drawn again and compared): all match, run
  `bbc674dc-1c06-42f6-a4a0-8d166eba24ea`.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` on each pull request, and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` on the top one: clean. On the top one that was before the two
  corrected test lines.
- `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/check-test-sleeps.py`, `python3 scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`
  and `cargo fmt --check`: no errors.

While the work was being built, before that move, 10 other runs had failing tests. They were new tests with a wrong
setup or old tests of the behavior this plan changes, apart from one real mistake, which was fixed: holding Escape with
the command menu open did nothing. The working log lists them.

Reused:

- 16 deliberate mistakes, put into the code one at a time to see whether the tests notice: each made a test fail. I did
  this before the move to the newer `main` and did not repeat it, since the new wording changes no logic, and the move
  changed none of this work's logic except the guard named above. None is in a commit. The list is in the plan's working
  log (`plan/stop-first-then-clear`).

Skipped:

- A real Antigravity. These checks spend paid turns and run only when asked for. The planning already tried on a real
  one that a stop ends a turn and that a new conversation opens right after. Giving up on a setting change or a `/clear`
  was not tried on a real agent.
- macOS. This machine runs Linux.
- The helm's, installer and other suites as a whole. Outside the chat view and the host code behind it, only three
  things changed: the names of a few protocol messages, the hover text of the YOLO shield, and how the shared text field
  passes on Escape. The suites above cover those.

### Review outcome

- **Code review of each pull request** by a fresh Opus agent at high effort: 1 finding in PR1, 5 in PR2 and 4 in PR3,
  two of medium and eight of low severity. All are fixed.
- **Spec-compliance review of the whole stack:** reviewed, then verified by a second review of the changes, then
  corrected locally. The first pass found one real fault, that Escape could refuse a permission request hidden by an
  approval card, and the wording of five rules, which said too much or too little. The second pass found the fix right
  and two of its rule sentences too broad. I corrected those without a third pass, since they only had to say what the
  code does. PR1 also had a review of its own before that. After the move to the newer `main`, a further reviewer
  checked only how this work fits the rules that `main` had changed meanwhile. It found that the move broke nothing, one
  rule sentence that still described the old wording, and one older sentence that promised a warning the app leaves out
  on purpose. I corrected both without another pass. Nothing needed your decision.
- **User-facing text review:** done, on Gemini 4 Neon at high effort. The landing monitor ran it, because Antigravity is
  signed out where this plan ran, and decided which findings to take. It had 13 findings and I applied all of them.
  Eight are as the reviewer proposed, among them the shield's hover text. The monitor had me change two more warnings to
  match two of these. Five are in the form the monitor chose: the four `/clear` refusals about a new conversation that
  is still being set up, which now follow one pattern ("If it doesn't finish, use Restart."), and the short form of the
  line above the message box, where `Restart ends it` after `Still running` stays because you accepted it on the
  planning page.

This work settles four findings of the review queue: Ctrl+C stopping the next message (PR1), Escape acting on a turn
from before a reconnect (PR1), a blocked `/clear` deleting waiting messages (PR3), and the `/clear` row in the command
menu hiding that it starts a new conversation (PR3). It narrows three others. Two are follow-ups above: nothing on
screen names a way to stop a turn, and a stop pressed while disconnected is dropped without a word. The third is that
`/` and Enter run `/clear` on an idle agent. I left it because the plan `slash-menu-keeps-the-pick` already changes
that: a bare `/` will highlight `/model`. That finding is no longer in the queue's highest bucket, since no message is
lost any more.

### Landing

#### What else landed

Four plans landed together in this round.

- Before this one: `accept-six-edge-cases` (#6735 to #6738) and `tests-gui-sessions` (#6729 to #6733).
- After it: `direct-agent-reply-spacing` (#6742). It works on the same chat view, on how replies are drawn. Nothing in
  how a stop works depends on that.

Since this plan was last moved to a newer main, main had gained the six plans of the round before this one (#6649 to
#6720, with gaps), and a documentation note on the interface toolkit (#6741). It also gained two small fixes in the app:
later clicks of a double-click no longer answer permission requests, forms and approval cards (#6734), and the warning
about importing settings stands at the top of its question (#6739). Three of these meet this plan:

- **`screen-readers-hear-changes`** (#6660 to #6670) found out what makes a screen reader speak up by itself, and made
  that a rule. This plan's new lines did not follow it. See the next section.
- **The fix for double-clicks** (#6734) and this plan both change the rule about keys and clicks on a permission
  request. I joined them by hand (#6722): the later clicks of a double-click are ignored, and Escape may refuse at once.
- **`screen-readers-reach-controls`** (#6651 to #6659) added an Escape that only brings the focus back into a dialog. I
  joined its text with this plan's about Escape (#6722). Such an Escape never reaches the message box, so it stops
  nothing.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all four plans against each other and against what main gained. They found two mistakes, and I fixed
both:

- **A screen reader never spoke the new lines about a stop** (#6722). That is `Stopping`,
  `Still running · Restart ends it`, and the lines about a setting or a new conversation that the agent hasn't
  confirmed. You could only hear them by moving to the line. They are now spoken when they appear or change, without the
  running time beside them, which would otherwise be read out every second. The two tests that should have noticed
  looked at the wrong thing, and now check that the words are spoken.
- **A `/clear` that the host refuses made a voice recording in the message box look like an ordinary file** (#6723). It
  needs a recording left beside the text, that text replaced with `/clear`, and a refusal that comes from the host
  because the agent became busy at that moment. The next message then showed an attachment instead of `Voice prompt`.
  Now the recording stays one, and a new test covers it.

With both fixes taken out, all three tests fail. A fifth reviewer then read the fixes, and found that the first was not
finished: stopping a turn that has a form open would have made a screen reader say `Stopping` twice, because the form's
buttons go away at that moment. I corrected that (#6722), and one more new test fails without the correction. A last
reviewer read the correction and found nothing to fix.

Three texts in the plan's PRs changed as well. Two findings in the review queue still said that `/clear` deletes waiting
messages (#6723). They no longer do, and they left the queue's highest bucket: the one about the command menu being
silent to screen readers is now in the second, and the one about picking the agent's own `/clear` is in the last, where
triage had already put it. The rule about these lines now says how they are spoken (#6722).

No words on screen changed in the landing's fixes, so the wording review was not repeated.

#### What changed in the report

- **"The new states of the line are announced to screen readers."** This became true only with the fix above.
- **"Another finished plan that hasn't landed, `screen-readers-reach-controls`"**: it has landed, and so has
  `screen-readers-hear-changes`.
- **"It is planned but on hold"**, about `keep-typed-messages`: you have taken it off hold. It was waiting only for this
  plan, so an executor can start it now.
- **"It narrows three others"**, about findings in the review queue: it is five now, with the two above.
- The test results in the report, the pictures and the deliberate mistakes are from before the landing's rebase. The
  results below are from after it. I did not repeat the deliberate mistakes, apart from the two fixes above.
- The PRs are no longer drafts.

#### Leftovers

The executor's six follow-ups still stand, with the reasons given in the report. In short: a stop pressed while
disconnected is dropped without a word, nothing on screen names a way to stop a turn, four older warnings end in "it
goes on as before", three pages of the docs are out of date, and an agent may keep a new conversation that Farhelm never
uses. Those are five. The sixth, which stands first in the report, is the recommendation to go on with
`keep-typed-messages`.

From the landing's reviewers. I left these alone:

- **When the app itself refuses `/clear`, a screen reader doesn't speak the reason.** You can read the line by moving to
  it. No rule asks for more, and other lines beside the message box behave the same. Nothing tracks it.
- **After a refused `/clear`, one rare loss of the connection leaves a message only under a warning.** You send a
  message, press Escape before the agent has it, use `/clear`, and the host refuses that. If the connection then drops
  before the message arrived, the message is named in the warning instead of coming back into the empty message box.
  Nothing tracks it. `keep-typed-messages` rebuilds this part, so I didn't change it here.
- **When the agent has ended or can't take messages any more, a screen reader doesn't speak the line that says so.** Nor
  does it speak the line shown while a conversation is still loading. The reason is the same as for the lines I fixed.
  Comments in the code claim that both are spoken. That was so before this plan, which doesn't touch those lines, and
  nothing tracks it.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 9400c79d. Merging gives
the commits new ids. While I was checking, main also gained #6753, which lets agents compare the reference pictures on a
rented machine. While the round was landing came the product council's opinions on earlier plans (#6755) and new buttons
on your plan review page (#6756). They change only scripts, instructions for agents and records, none of which these
plans touch, so I repeated nothing for them. One run is from an earlier state of the round, ac8ad8e0. Between that and
9400c79d, the landing changed only the app's code and tests, the text of a rule, the explanation for the size of a rule
file, and review records.

On the test worker (Linux on arm64), all on 9400c79d:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6310 passed, and the 19 others
  are ignored by design (run 18a575e1-5731-48df-86de-d769e80c3b43).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run d97f13dc-1c22-4980-b852-fe56a8a0df62). Every
  step of the second passed (run 30519fbc-fd9e-468d-a2fd-2eb9a075bbfd).

Also there, the tests for the landing's own fixes to `stop-first-then-clear`, each with its fix taken out: the first
three failed (run 1e309b80-c1d9-48d9-84f6-2416da72fbc0), and so did the fourth (run
c52b9a64-86a8-4f51-9395-65c421114d65). That is what they are for.

On a rented cloud machine (Linux on x86_64):

- On the earlier state, ac8ad8e0: all tests except the app's,
  `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7671 passed, and the 180 others are ignored by design
  (run a8c05a7f-2a1c-4387-ab8b-4712b2ad5bd9). The end-to-end tests are among them, also the one that builds a real
  container image. One of those that passed checked nothing, because it needs zsh and the machine had none.
- A first attempt ended while it was still compiling, probably because the machine ran out of memory (run
  791fe527-2c47-4e20-9c02-3425cf4da603). It says nothing about the tests. The run above was built in smaller steps.

On the development machine, all on 9400c79d:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  4b3115c0-c45c-43af-b5ed-117be385d939).
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98 passed (run
  0fdf4a47-e586-45eb-a9d4-6d786d335c7b).
- These passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 13 commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) on the changed files names only one file, which main already had unformatted.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The tests of the installer. The round changes nothing that they cover.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase.
- The project's own on-demand CI. Landing does not require it.

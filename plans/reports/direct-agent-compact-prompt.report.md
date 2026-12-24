## What this was about

This concerns sessions that use Farhelm's own interface, such as Antigravity (Farhelm). In a tall window a short
conversation stood at the top while you typed at the bottom, so the answer and your next message were far apart. Around
a one-line draft there were three ruled rows: a line that said `Ready`, the editor, and the settings under it. A setting
was shown without its name, so "Default" didn't say which setting was at its default.

Your TODO entry asked for the approved [prompt animation](https://snippets.scode.org/s/farhelm-prompt/) and the design
in the effort brief. Both are now built:

- **A short conversation stands right above the prompt.** Spare room goes above it. Once the conversation fills the
  window, it scrolls as before.
- **The settings are on the prompt's top edge, each with its label:** Model, Effort and Permissions, in that order, and
  only those that the agent reports. The number of queued prompts and `· exp` are at the far end.
- **A green line joins the settings to your draft.** It is dim until the agent is ready and green from then on, also
  while the agent works. The `Ready` line is gone: when the agent is idle, there is no activity line. A screen reader
  still finds the word "Ready" there.
- **A steady green block marks where you type,** in the shape of the one in Farhelm's wordmark.

One question went to you during the work: what to show where a long line wraps exactly at the insertion point. The
landing monitor answered it on your behalf, and the first point below is about that.

## Things you should know

- **The green block relies on one function that the editor component hides from its documentation.** Where a long line
  wraps, only that function says whether the insertion point is at the end of the upper row or the start of the lower
  one. The monitor allowed it for this one purpose, and TODO.md's "Plan decisions to revisit" has an entry about it.
  Farhelm uses exactly version 1.1.0 of GPUI Component, so this can only change when someone updates it. If the function
  is gone, Farhelm doesn't build. If it answers differently, a new test fails, but only when the desktop app's tests are
  run for that update. If they aren't, the block could stand on the wrong row at a wrap, like a second cursor. A comment
  at the call says to run that test. The main alternative was to keep the editor's thin blinking stroke at that one
  point. The editor's own thin green stroke stays under the block, so if the function gives no answer you still see
  where you are.
- **The slash command menu now ignores clicks for 0.4 seconds after something moves it.** The plan didn't ask for this.
  With the `Ready` line gone, an open menu moves by about one row when a turn starts or ends. A click meant for `/model`
  could then land on `/clear`, which discards queued prompts without asking and, once the turn has ended, starts a new
  conversation. New permission requests already have the same wait. It applies whenever the whole menu moves, for
  example when a request arrives, when the connection drops, or when your draft wraps onto another line. The keyboard
  isn't affected. If you don't want this wait, taking it out is a small follow-up.
- **Your place in the conversation can shift a little when a turn ends.** The activity line takes its room from the
  conversation when a turn starts and gives it back when the turn ends. If you had scrolled up by less than the height
  of that line, nearly two lines of text, the end of the turn can bring you back to the newest lines.
- **In a short conversation, new output and opening a heading move the text above up,** because the conversation stands
  on the prompt. If a link or a heading moves between press and release, the click does nothing.
- **A link that opening or closing any heading brings under the pointer can't be clicked until you move the pointer.**
  Until now that held only for tool calls, groups and answered questions. This fixes a queued review finding, in which a
  double-click on a thought, a recording or `… N more lines` could open a link, so I removed the finding from the queue.
- **The reconnecting card can cover rows of a short conversation.** The card stays in the middle of the pane as before,
  and the rows now reach further down than they did in the same short conversation.
- **With a permission request up in a very low window, the settings can be smaller than the design says.** The design
  has their values follow the terminal's text size. Where the labels stand above the values and the pane is too low for
  the usual spacing, the values are now at most 13 px. At the normal text size they are no larger than that anyway. At
  the largest size in the smallest pane, the warnings and the request otherwise overlapped by 13 px, so I gave the
  request the room.
- **A question form can be slightly taller or shorter than before.** It may take 84 percent of what the settings line
  leaves of the pane. It used to be four fifths of the whole pane. With the settings on one line at the normal text
  size, that is a little more in a pane higher than about 500 px and a little less in a lower one.
- **The key hint ("Enter sends …") shows only when the agent reports no settings and nothing is queued,** as before. In
  the narrowest pane, 320 px, it is now cut off after "Shift+Enter ne…".

### Compared with the animation

I compared the pinned animation with rendered pictures of Farhelm: the Opening, Working, Typing, Multiline and Finished
scenes, wide and narrow. Three scenes of ours, each wide and narrow, cover the five: an idle agent before the first
prompt, a running turn with a two-line draft (for Working, Typing and Multiline), and a finished turn whose answer is
longer than the pane. The order, labels, colors, chevrons, pointed end, thin rule, green line and block match. At the
normal text size the settings take 24 px on one line. From 430 px down, or when they don't fit, the labels go above the
values and it is 37 px. If the values still don't fit, the longest are cut with `…`, and the labels never are. The full
value is then available to screen readers but not on screen. In a wide pane with a one-line draft, the prompt takes at
least 10 px less than before.

The Scrollback scene has no picture. A test drives it instead: it scrolls up while the agent writes, types, and checks
that neither the draft nor the text being read moves, then returns to the newest lines. Returning from a question has no
picture either. A test opens a question over the prompt and puts it away again: the settings stand alone while it is
open, and the prompt with its green line comes back afterwards.

These differences remain, all on purpose except the last:

- The text uses Farhelm's real font and its usual indent of two characters. The animation indents the draft a little
  more.
- There are 6 px between the last line and the prompt, where the animation has 14.
- The green line ends at the middle of the draft's first line, as in the animation. The written design says at its
  baseline.
- `· exp`, the notice that this interface is experimental, and the real activity text and times are shown. The animation
  leaves them out or shortens them.
- The button that takes you back down says `↓ N new lines`, where the animation says `↓ Latest`.
- In the narrow pictures of the running and of the finished turn, the draft wraps to three rows. Only the first two
  show, without the block, so the narrow comparison covers the block only in an empty prompt. The pictures put the draft
  in before the pane has a size. The limit of two rows in a low pane is older than this work, so I left it. A test types
  and moves through a longer draft in a two-row field, and there the field scrolls and the block stays in view.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **Four findings waiting in the review queue touch these parts.** Two look resolved on main already: lost rules for the
  slash menu and the old settings line, and a `/clear` with large text that could push the editor out of view. The other
  two still seem to apply, but name parts that this work changed: a key hint that names the highlighted row when none is
  highlighted, and a missing redraw when the slash menu is hidden. I left all four, because they weren't part of this
  plan and haven't been triaged. They stay in the queue.
- **The larger effort, making Farhelm's own interface easy to follow (`efforts/direct-agent-experience.md`): continue,
  and plan nothing more for now.** Nothing in this work argues against the direction. The next three parts are already
  planned, each waiting for the one before: table columns that adapt to later rows (being built now), drawing only the
  rows in reach, and Codex (Farhelm). I would let them run first, because the Codex work starts by checking what the
  current Codex releases really do, and that should decide how far ahead to plan. The plan for drawing only the rows in
  reach already counts the spare room above a short conversation.
- **One point to watch in the Codex plan: nothing on the prompt would say what the keys do.** With Codex, Enter is meant
  to add to the running turn, and Ctrl+Enter to queue. The key hint only shows when an agent reports no settings, and
  Codex will report some. That plan adds a Queue action while the agent is busy and lists the rule about the hint as one
  to update, but doesn't say how a user learns the keys. I recommend that the action names its key. I left it, because
  it belongs to that plan and an executor can't change another plan. Nothing carries this over unless you ask for it.

## The PRs

- [#6106](https://github.com/scode/farhelm/pull/6106/changes): a short conversation stands on the prompt, and a click on
  something that moved does nothing.
- [#6107](https://github.com/scode/farhelm/pull/6107/changes): the labeled settings, the green line, the block, no
  `Ready` line, and the wait after the slash menu moves. It also removes the TODO entry.

As you decided, there is no separate release note. The changelog entry for the release agent is written, and nine
entries of unreleased work that described the old layout now match the new one. The PRs were moved onto a newer main
twice: early on, as you asked in that session, and when the work resumed after the answer.

## Checks

Run now, on this machine, through the test recorder, on the final version, all without a failure:

- The Farhelm interface and the text field: 865 tests,
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/) | test(/^components::tests::text_input::/)'` (run
  `c6e68483-2d55-44ed-abfa-98fc76ede222`). Those that check the block and the layout draw with the app's real fonts,
  without a window on a screen.
- The comparison of all the app's reference pictures, `python3 scripts/check-gui-goldens.py`: nothing looks different
  (run `0d0f9d32-aa8b-4fe4-a985-8f43b8528934`). This work changed only pictures of the Farhelm interface. Every changed
  one was looked at when it was made, except the light ones of #6107: a script checked that they differ from the dark
  ones only in the frame around the pane.

Also run now, through the recorder: deliberately broken versions of the changed code, to see that the tests notice.

- On the final version: values never shortened (run `ef5a7501-884f-4591-b31c-3f7e948c1a7e`), and their width measured
  wrongly (`55163ad2-1d95-4c5d-bb80-b61ca87ba1ca`). Both were caught. The same 201 tests passed on the unbroken code
  (`190b6701-4f99-44dc-944a-5e308fa77e86`).
- On slightly earlier versions: no wait after the menu moves (`6a76f34a-1917-4fca-986a-247a3caa506c`), a wait after
  every change of the menu's place or size (`7d417905-b8e9-493f-9976-d7a87811a856`), clicks accepted after the
  connection dropped (`8c80c51e-1b8f-4a77-aac4-05bf3d557f71`), and six wrong ways to place the block at a wrap, among
  them the hidden function giving no answer (`7eac943d-7905-4aa1-8d9c-0d05485ba325`) or a different one
  (`a7fc579a-f87e-4b0f-9575-d3f2784034f3`). The other four are `7a4af4f8-d830-4e17-8143-b6ede967d9d3`,
  `70c401a4-de7d-4982-a101-f6d8b309076c`, `c2ad2504-e7b8-4485-ae49-4a9b935af8e0` and
  `aa5f7ee1-e061-49b8-a280-d3d1862b4c94`. All were caught.
- One break wasn't noticed at first: shortening every value once one has to be (`704751f8-a36e-41c0-a018-f53b9471c650`).
  I made the test stricter, and it then caught it (`0b655dee-07a2-4705-bff4-01c3302e53c7`).

Earlier runs that failed, all during this work. Some found real defects, now fixed: a heading that moved while it was
pressed still opened (run `2bde38d7-6849-47ba-9cde-db84ec9b984f`), a value that fits could be shortened, and the overlap
of 13 px described above (both on the rented machine). Existing tests failed where they expected text at the top of the
pane (12, run `fea78bb8-ca78-42d8-a535-0cdea6d3702e`) or clicked in the slash menu right after it had moved (5, run
`5a26ee81-3a30-47ad-b88c-83d0333be840`), and I changed those tests. The other failures were wrong assumptions in the new
tests or a trial I dropped. The last was in the full run before the final one (864 of 865, run
`da385661-c728-4018-aad9-21ffaaff3be4`). No failure is unexplained.

Run now, outside the recorder, so without run ids: `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
`cargo fmt --all --check`, the test sleep check, the changelog format check, the TODO list check and
`python3 -B scripts/spec-for check`. No errors.

Reused: the run of #6106 on its own, 851 tests and clippy on a rented Linux machine, without a failure (run
`12037b9a-8bea-4b5e-a700-226ac17564a2`). Since then #6106 has only been moved onto a newer main, when the work resumed
after the answer to the question, and its change is the same line for line. The final run above includes it. The
reference pictures of #6106 alone were made and looked at when it was built. I didn't compare them again after the move,
since nothing in the desktop app's interface code had changed on main.

Not covered: nothing was tried with a real agent, in a running app or on a Mac. The comparison with the animation was
made from pictures. The conversation, settings and requests in the tests are made up.

Skipped: the app's end-to-end smoke test, because it never opens a session with the Farhelm interface. The tests of the
server and of the program that runs the agents, because nothing in them changed except rule text and one comment. The
tests of the rest of the app, because the shared text field looks the same unless it is asked for the block, and the
pictures of the other screens show no difference.

## Review gate

- Code review (a fresh Opus reviewer at high effort for each PR, and another for #6107 after the question was answered):
  1 medium and 1 low finding on #6106; 1 medium and 5 low, then 1 medium and 4 low on #6107; and four optional remarks
  in all. The last medium one was the click on a slash menu that has just moved, described above. All are fixed but one
  low finding, which I accepted and documented: in a narrow pane the very first frame can show the settings on one line
  before the labels go above the values. That is seldom seen, because there are no settings to show until the agent's
  first state arrives. The fixes weren't sent back to a reviewer, so no code reviewer has read the slash menu's wait or
  the new way a value's width is measured. The tests above cover both.
- Spec-compliance review: reviewed, then corrected locally. Each PR was reviewed on its own first. The review of #6107
  is what raised the question about the wrapped line. After the answer, two new reviewers read both PRs together. They
  found no behavior that breaks a rule and nothing that needs your decision. The slash menu's wait is a rule change that
  the plan didn't list. Both judged it routine, because it only refuses more clicks, and one noted that on a stricter
  reading a new click guard would have needed your approval first. Three texts were wrong: the rule on the slash menu
  gave a wrong reason for its click wait, two rules named the wrong text size for the queue count, and several changelog
  entries of unreleased work still described the old layout. All are fixed, the rules in the reviewers' own words. One
  of the two saw some of my unfinished edits by accident: to the settings line's code and tests, and to the slash menu's
  rule. Part of its finding on that rule is therefore not independent, but the other reported the same without having
  seen them. Both read the version before my last code change, to how a value's width is measured. No rule changed with
  it, and the pictures were identical after it.
- User-facing text review: clean. Gemini 4 Neon read every new, changed or moved word on screen and for screen readers
  and had no findings.

### Landing

#### What else landed

This was the only plan in its round. Since the executor last moved it onto a newer main, main gained only planning files
and lines in `TODO.md`: three newly written plans for Farhelm's own interface and the state of the queue. No code
changed, and moving the plan onto main left its own changes exactly as they were. Two of the three new plans, on table
columns and on drawing only the rows in reach, build on the code this plan changes. A reviewer checked all three against
it and found nothing that conflicts: the parts of the code that the table plan names still exist, the plan for drawing
only the rows in reach already counts the spare room above a short conversation, and the Codex plan fits with the
`Ready` line being gone.

#### The landing's review

The spec-compliance review was not repeated. It was complete on the executor's finished work with nothing left open, no
other plan landed with this one, main gained only planning files and lines in `TODO.md`, and the plan's own changes
stayed the same.

The report says that no code reviewer had read two parts: the wait after the slash menu moves, and the new way a value's
width is measured. So a new reviewer read the code of both PRs, those two parts with special care. It worked by reading
and ran nothing. It found no bug that needs a fix, and nothing in the report that isn't true. The landing changed
nothing.

I also looked at three of the new reference pictures: a running turn in a wide pane, and an agent before the first
prompt and a finished turn in narrow ones. They look the way the report describes.

#### Leftovers

- **Nothing on screen shows that the slash menu is ignoring clicks.** For 0.4 seconds after the menu moves, a click on a
  command does nothing, and the menu looks the same as always. A permission request that ignores clicks for the same
  reason dims its buttons meanwhile. The report describes the wait but not this. I left it because it is a choice about
  how the menu should look: dimming would show the wait, but the whole menu would also flicker each time a turn starts
  or ends while it is open. I would leave it as it is unless clicks that do nothing bother you.
- **The number of queued prompts or the `· exp` under it may lose up to a pixel of height** in the lowest panes at the
  smallest text size, when the two stand one above the other. The reviewer calculated this by hand and nobody has seen
  it. I left it because it is too small to matter.
- **Two pages of the user docs are out of date**, the one on Antigravity and "Work in a session". They still describe
  the `Ready` line and the settings under the editor. They stay that way until the next docs refresh, because code
  changes may not edit them. The executor left a note for that refresh, but the report doesn't mention it.

The executor's leftovers still stand:

- Four older findings about these parts stay in the review queue, because they weren't part of this plan and haven't
  been triaged. Two of them look resolved already.
- The narrow reference pictures of a running and of a finished turn don't show the green block, because the draft in
  them is longer than the two rows that fit. That limit is older than this plan. A test covers the block in such a field
  instead.
- Nothing on the prompt would tell a Codex (Farhelm) user what Enter and Ctrl+Enter do. The executor recommends that the
  Queue action names its key, but couldn't change another plan. Nothing carries this over unless you ask for it.

#### Checks

Checks run now, on the plan as it landed (commit 9fbaff36).

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5232 passed, and the 4 others
  are ignored by design (run 216f0b4d-e835-4271-a786-0767f3f08801). They include the 865 tests that the executor ran,
  and cover the rest of the app too, which the executor left out.
- The tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  4f77b56f-e10a-4f07-b7e3-a25e0ff5e338).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.

On the development machine, these passed: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
`python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`, and `dprint check` (Markdown formatting)
on the documents the plan changes. `python3 scripts/gui-goldens.py fetch` got every reference picture the plan names
from where they are published.

Reused: the executor's comparison of all the app's reference pictures (run 0d0f9d32-aa8b-4fe4-a985-8f43b8528934), made
on commit 752b8899. It still counts because the app's code and the list of pictures are the same there as in what
landed.

Skipped:

- The tests of the helm, the supervisor and the `farhelm` command, and the end-to-end tests. The plan changes only rule
  text and one comment there.
- The desktop app's end-to-end tests. They never open a session with the Farhelm interface.
- A real agent, because its turns use up a paid account and such tests run only when you ask for them. A running app
  with a Farhelm interface session, because no automated test opens one, and the unit tests and pictures already draw
  this interface with the app's real fonts. Anything on a Mac, because none was available. The executor tried none of
  the three either.
- On-demand CI. Landing does not require it.

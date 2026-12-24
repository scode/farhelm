## What this was about

When an agent's reply holds a table, Farhelm draws it as columns, in sessions where Farhelm draws the conversation
itself, today Antigravity (Farhelm). The columns' widths came from the first three rows and then stayed. If those rows
were not typical, the table looked wrong for good. In the table that made you ask for this, the first three workers had
names of up to seven characters. Four later ones had 29, and each of those was broken into five lines while there was
unused room on the right.

You asked for widths that adapt as rows arrive: use the free room first, move columns while the table is still arriving
only when it clearly helps, choose the final widths when the table is complete, keep the reader's place, and look the
same when the conversation is opened again. This stack does that, following the brief you approved.

The same table in a wide window, shortened here. Before:

```
Worker   Plan                   On plan for                       State
w-north  adaptive-table-widths  about 2 hours and 15 minutes now  Reviewing the parser change, then ...
w-south  link-menu              about an hour                     Building.
echo     reply-links            an hour                           Testing.
(swift-
river-
otter-
lane)
```

After:

```
Worker                         Plan                   On plan for                       State
w-north                        adaptive-table-widths  about 2 hours and 15 minutes now  Reviewing the parser ...
                                                                                        up again
w-south                        link-menu              about an hour                     Building.
echo (swift-river-otter-lane)  reply-links            an hour                           Testing.
```

## Things you should know

- **In your example the names get their room in two steps.** At the width you measured, which has room for 168
  characters, the first long name takes the unused room as it arrives. Its column grows from 7 to 25 characters, which
  saves three lines. The next two rows change nothing. The fourth long name moves the columns once more, and all four
  names then fit on one line each. The sentence in the last column gives up four characters for that and wraps onto a
  second line. The whole table goes from 26 lines to 11, and completing it changes nothing further.
- **In a narrower window the gain is smaller.** With the app's pane 920 pixels wide, which has room for 103 characters,
  the four names go from five lines each to three, not to one. The first follow-up below says why.
- **While a table arrives, its columns move rarely.** A move has to save at least two lines and a tenth of the table's
  height, or at least two lines in the row that just came and one overall. After a move at row 6 the next can come at
  row 9 at the earliest, after one at row 9 at row 14, and so on. Rows that arrive together count as one step. A single
  character too wide for its column, such as some emoji, still widens it at once. These are the thresholds from the
  brief, and they are easy to change.
- **The final widths depend only on the rows and the width of the pane.** So a table looks the same after you reopen the
  conversation as it did when it finished. That also holds for a table that was cut off, by a cancelled turn or by
  output Farhelm lost.
- **Columns hold still while you use the table.** While you select rows or press a link, no table's columns move. While
  you drag a table's scrollbar or pan it, by trackpad, wheel or keyboard, its own columns don't. They move, if they
  still need to, once you let go, or 0.2 seconds after the last step of a pan.
- **New: when the Farhelm window loses focus, a selection you are still dragging, or a link you are still pressing, is
  dropped.** This applies only where Farhelm draws the conversation, not in terminals. The brief asks only that the
  columns are released then. I ended the gesture too. Columns are held for as long as such a gesture lasts, and another
  window can swallow the release that ends it. A selection you had finished stays.
- **Resizing the window doesn't make columns jump back and forth.** The first change of width gives the table its best
  columns at once. While you keep dragging, the way the columns share the room stays the same, and the best way is
  chosen again 0.2 seconds after you stop.
- **Very long tables wait for the end.** Past 128 rows or 64 KiB of text, a table that is still arriving only grows its
  columns into unused room. Anything that would take room from another column waits until the table is complete. This
  bounds the time spent choosing widths for each new row, not the time to draw the table, and it is the limit the brief
  set.
- **Two small departures from the plan's outline.** The plan wanted the memory of a sideways swipe cleared when its
  table goes away. I kept it, because clearing it would make the rest of the swipe scroll the conversation up or down.
  It can't affect another table. The plan also named another way to notice that nothing has changed. Mine has the same
  effect with less to keep track of, and a test checks that redraws without news do no sizing work.
- **One library is now used directly.** The app already contained it (`icu_segmenter`, which decides where text may
  wrap). The sizing uses the same one so that the lines it counts are the lines that are drawn. The app gains no new
  third-party code.

### What it costs

I timed an optimized build before and after the change, on the same rented Linux machine, with your example's columns in
a pane as wide as the one you measured. Times are in milliseconds, the middle value of 25 steps (7 for the 2,000-row
table and the one with 512 columns). Completion and opening happen once, so those are single measurements. I ran each
version once, so a difference of up to a fifth or so says little, and neither do the small tables, where a few
milliseconds are a large part. That includes opening small tables, which I don't believe got faster.

| Before → after              |    9 rows |   40 rows |  200 rows |    2,000 rows | 2,000 rows in 512 columns |
| --------------------------- | --------: | --------: | --------: | ------------: | ------------------------: |
| Redraw with nothing new     | 0.9 → 0.9 | 3.9 → 4.3 |   47 → 42 |     448 → 495 |                 295 → 317 |
| New row that moves nothing  | 3.9 → 2.3 |    10 → 7 |   52 → 46 |     551 → 534 |                 273 → 323 |
| New rows, ever longer names | 5.2 → 8.7 |   21 → 15 |   54 → 54 |     560 → 547 |                not tested |
| The table completes         | 4.1 → 8.5 |   24 → 39 |   56 → 63 |     590 → 594 |                 267 → 324 |
| Opening the conversation    |   26 → 11 |   48 → 22 | 133 → 109 | 1,149 → 1,051 |                 687 → 714 |

In the last column of that table every row has a single value, to see what mostly empty tables cost.

- **The sizing itself costs little.** A redraw with nothing new measures no row and chooses no widths, however long the
  table is. A new row is measured once, and the widths are looked at once. Completion measures no row again. The one
  place where I'd suspect a real cost is the table with 512 columns, where a new row and completion took about 50 ms
  longer. I propose nothing for it, because replies hardly ever hold such a table.
- **A step in which the columns move draws the pane twice.** The second time is with the new widths. The slowest of the
  steps with ever longer names shows it: 112 ms at 200 rows (64 before) and 1.1 seconds at 2,000 rows (0.6 before). The
  completion of the 40-row table was such a step too. It happens rarely, for the reason above.

### A table arriving, row by row

This is your example in the optimized build, one row at a time. The widths are in characters, in the order Worker, Plan,
On plan for, State. The heights are in pixels, from the top of the heading to the bottom of the newest row. "Past the
view" means that the table was taller than the pane, so there was no full height to measure.

| Row          | Widths before | Height before | Widths after   | Height after |
| ------------ | ------------- | ------------: | -------------- | -----------: |
| 1            | 7, 21, 32, 82 |            50 | 7, 21, 32, 82  |           50 |
| 2            | same          |          74.5 | same           |         74.5 |
| 3            | same          |            99 | same           |           99 |
| 4            | same          |         123.5 | same           |        123.5 |
| 5            | same          |           148 | same           |          148 |
| 6, long name | same          |         246.5 | 25, 21, 32, 82 |          191 |
| 7, long name | same          |           345 | same           |          234 |
| 8, long name | same          |         443.5 | same           |          277 |
| 9, long name | same          | past the view | 29, 21, 32, 78 |        264.5 |
| complete     | same          | past the view | same           |        264.5 |

- **Following the output.** The view was at the very end after each of the ten steps, also after row 9, where the table
  gets shorter.
- **Scrolled up.** With 60 lines of text above the table and the view a little way up in them, the widths and heights
  were the same as when following. The first line in view stayed the same one at exactly the same place through all ten
  steps, and the button for new lines counted from 1 to 10. I have this trace only for the new version, because my
  measuring code failed at that point on the old one.
- **Pane draws.** Two for the first row, before as well as after, two for rows 6 and 9, where the columns move, and one
  for each of the remaining steps.

## Open questions and possible follow-ups

- **In narrower windows, one long value among the first three rows can keep room that later long names need more.** In
  the example "about 2 hours and 15 minutes now" is the only long value in its column. The brief says that the widths of
  the first three rows count as if two rows had needed them. So this one value keeps its full room, although a single
  row needs it, and the names, whose width four rows need, get no more weight than it does. I kept to the brief, because
  this is one of its explicit rules. It is left over because changing it needs your decision. I estimated the effect
  with a small model of this one table. The numbers are lines for the whole table, heading included. The room includes
  the gaps between the columns. 168 characters is the window you measured, and 103 is a pane 920 pixels wide:

  | Characters of room | First rows only (before) | As built | Counting only widths that two rows need |
  | -----------------: | -----------------------: | -------: | --------------------------------------: |
  |                 80 |                       29 |       26 |                                      18 |
  |                 92 |                       28 |       21 |                                      14 |
  |                103 |                       28 |       20 |                                      13 |
  |                120 |                       27 |       16 |                                      12 |
  |                150 |                       26 |       15 |                                      11 |
  |                168 |                       26 |       11 |                                      11 |

  The options are to leave it, where a finished table is never taller than it was before this change, or to count a
  width only when at least two rows really need it. The second would probably help tables like this one in most windows,
  but it could squeeze a column whose first rows were typical, and I only have numbers for one table. I recommend it as
  a small plan of its own that first compares both on the seven example tables you approved for the first version, and
  on the brief's example of what can go wrong: 40 rows with short keys and long explanations, whose explanations must
  not get narrower because two long keys follow.
- **None of this was tried on a Mac or with a trackpad.** Left over because I worked on Linux, and the tests send
  made-up swipes. The thing to look for is whether a column ever moves under your fingers right after a swipe. I
  recommend a short look the next time you use a build with it, and no plan for it.
- **Long tables are as slow to redraw as before.** Every redraw lays out the whole table, visible or not: a little over
  40 ms at 200 rows and close to half a second at 2,000. Left over because the plan "Keep long conversations and tables
  responsive", which is already queued and waits for this one, is about exactly that. These numbers support it.

**What this means for the direct agent effort**, the sessions where Farhelm draws the conversation itself. Nothing here
argues against its direction, and I'd go on. This completes tables in replies as the brief describes them, apart from
the follow-ups above. The widths are chosen in the desktop app from the text alone, so tables from Codex sessions of
this kind should need nothing extra. That is untested, because there are none yet.

The next steps of the effort are already planned: the compact prompt, the plan for long conversations, and experimental
Codex (Farhelm), which waits for both. So for the next sitting I recommend planning at most the small width follow-up,
if you want it, and otherwise nothing more for this effort until the Codex plan has delivered. It settles what a second
kind of agent can report, and planning richer Codex activity or Claude sessions before that would be guesswork. The
measurements above are a reason to keep the plan for long conversations ahead of Codex, as it is queued now. The
decision is yours, at review.

## PRs

- [#6110](https://github.com/scode/farhelm/pull/6110/changes): choosing a table's widths by counting how many lines it
  would take, not yet used by the app.
- [#6111](https://github.com/scode/farhelm/pull/6111/changes): using it as rows arrive, when a table completes and when
  the pane is resized, with the holds, the written rules and the release note.

## Checks

Tests, `cargo clippy`, the measurements and the pictures ran on a rented Linux machine, the other checks on the machine
I work on.

On the version that is up in the PRs:

- The desktop app's tests for these sessions, for text wrapping and for counting redraws,
  `cargo nextest run -p farhelm-gui --lib --locked -E 'test(direct_agent) + test(host_text) + test(render_count)'`: 897
  run, all passed (run `50bb2d8d-b86f-4020-ad49-f2c694027bb9`).
- `cargo clippy -p farhelm-gui --all-targets --locked -- -D warnings`: clean.
- The third-party notices are current (`dependency-notices --check`) and the licenses and sources are allowed
  (`cargo deny`), because the app now names one library directly.
- `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py`, the test-sleep check,
  `python3 -B scripts/todo-picker.py check`, `python3 releasing/check-changelog.py format` and `cargo fmt --check`
  passed. After them only two sentences in the written rules changed, which the others don't read. I repeated
  `spec-for check`, and `dprint check` for the two files.

The same tests on the first PR alone: 887 run, all passed, `cargo clippy` clean (run
`0e757d5b-9f0e-4d56-b0d5-61005de02e5f`).

On the same versions with temporary measuring code added, which is in no PR:

- The timings before (run `3a23fcaa-4878-4f43-91fb-7aa04c569a5b`) and after (run
  `75b98ae1-6271-4913-b688-28a10ec0ecab`), and the row by row trace after (run `4e487f3d-56e2-409b-86be-f1bee2805341`).
  The trace before (run `0235e7fa-e334-471a-89e4-4f8ca50ffa69`) counts as failed: the part that follows the output
  finished, and then my measuring code stopped with an error.
- Pictures of your example in a pane 1440 and 920 pixels wide, before and after, in light and dark. The reference
  pictures of tables that the app already has, rendered on the same machine, are identical to the pixel before and
  after. So no reference picture changes.

Reused: none.

Failed while I was writing it, always because of a mistake in a new test, never in the app:

- Two tests with wrong expectations, 2 of 82 (run `5653459d-88f6-4fce-ae0a-3cb0a8924ac6`).
- The test for links below a table that gets shorter, 1 of 896 (`64d940a0-42dd-4347-819d-2b9ce9f754d7`) and 1 of 897
  (`f7151f88-f3a4-47ee-b383-0c6a7d0331dd`). It clicked in the wrong place. `cargo clippy` also reported one error next
  to the first of these two runs, which is fixed.
- The test for columns holding still under a press, 1 of 897 (`3cd51b22-9e82-48e5-87b7-5569731f2441`), 1 of 897
  (`67eb5119-8b69-458b-b337-0697eabcc472`) and 1 of 61 (`74da6a0c-1f62-4f47-a263-c775ef0f69b6`). Its setup was wrong.

Two runs of earlier versions passed: all 897 (`93bec9d0-05ca-4536-b466-913f9010afc2`), and the 61 table tests alone
(`0dc8bf75-ce36-4a10-929d-34a474dd507a`).

Not a clean pass: `dprint check` reports some Markdown files as not formatted. It reported the same ones before this
change, which doesn't touch them.

Skipped:

- The desktop app's other tests. The change touches only sessions where Farhelm draws the conversation and the text
  wrapping they share with the rest of the app, and I ran the tests for both.
- The tests of the host side, the helm, the command line and the end-to-end tests, because only the desktop app changed.
- Installer, provisioning and docs site tests, for the same reason.
- The real Antigravity. A real turn costs vendor usage and is only done when you ask for it, and nothing about how
  Farhelm talks to it changed.
- A Mac, for the reason under the follow-ups.

## Review gate

Each PR had an independent code review by an Opus agent at high effort, and all findings are fixed:

- First PR: three findings. The serious one: a table with very large cells and fewer than three rows would have crashed
  the app once the second PR used this code. The others were a line missed when counting in columns of 100 characters or
  more, and a small cleanup.
- Second PR: four findings. The serious one: a table cut off by lost output never got its final widths, so it could look
  different after reopening. The others: panning with the keyboard didn't hold the columns, two of the holds could have
  been removed without any test failing, and a comment was out of date.

There was no second code review of these fixes. The tests cover them, except the comment and the cleanup.

**Spec compliance.** Reviewed, then corrected, and the corrections checked by me without another review. The second PR
was checked against Farhelm's written rules on its own, with two findings, both fixed: four new tests now measure text
with the real font, and the rule about links under a moving table now mentions a window that loses focus. Then two
independent reviewers checked the whole stack, with nothing left out. They found two places where my rule text said
something other than what you approved, and I put in the wording they proposed. The first PR alone needed no such check,
since the app doesn't use its code yet. These checks raised no question for you. The one decision for you about how
tables behave is the first follow-up above.

**Wording.** Skipped, because no text in the app changed.

**Scope.** The plan asks for a second look at the approach if the work departs from it substantially or needs repeated
rounds of fixes. Neither happened.

### Landing

#### What else landed

This was the only plan in its round. While it was being built, main gained the redesigned prompt of the same sessions
(plan `direct-agent-compact-prompt`, #6106 and #6107), which the executor's work and tests didn't include. Apart from
that, main gained only planning files and triage records.

The two plans meet in one place. Since the redesign, a conversation shorter than the pane stands on the prompt, so each
new row moves everything above it up. If you are pressing a link at that moment, the press ends, because the link is no
longer under the pointer. The link then doesn't open, and you have to click it again. That comes from the redesign, not
from this plan.

#### The landing's review

Two reviewers shared the written rules between them, checked the plan on top of the redesign and read its code and tests
for bugs. One of them also traced how the two plans work together: a press or a selection while rows arrive, a table
that gets shorter in a short conversation, and the end of a turn. They worked by reading and ran no tests. They found no
bug in the app and nothing in the rules that needs you.

They found one problem, in a test, and it failed when I ran it. The test presses a link in a short conversation and
expects the table's columns to hold still while a row arrives. That was right before the redesign. The landing changed
two things in #6111:

- That test now uses a conversation that fills the pane, where a new row doesn't end the press.
- A new test covers the short conversation, in the rarer case where the press has no selection going on beside it: the
  new row ends the press, the columns then move, and letting go of the button opens nothing.

The first change is what the reviewer wrote, and the second is what they suggested. I checked both myself and didn't
have them reviewed again. No code of the app changed.

#### What changed in the report

- **"While you select rows or press a link, no table's columns move" has an exception.** In a conversation shorter than
  the pane, a new row ends a link press, and then the press no longer holds the columns. Most of the time they still
  wait until you let go, because pressing the mouse button also starts a selection, and that goes on.
- **The compact prompt has landed.** So Codex (Farhelm) now waits only for the plan about long conversations.
- **The timings, the row by row trace and the pictures of your example are from before the redesign.** I didn't repeat
  them. The redesign changes neither the width of the pane nor how widths are chosen, so I expect the same widths. Where
  the trace says "past the view" can differ now, because the redesign changed how much height the conversation has.

#### Leftovers

The landing leaves nothing new behind. The executor's leftovers still stand:

- In narrower windows, one long value among the first three rows can keep room that later long names need more. The
  brief asks for exactly this, so changing it needs your decision. The executor recommends a small plan that compares
  both ways first.
- Nobody has tried this on a Mac or with a trackpad, because none was available. The thing to look for is a column that
  moves under your fingers right after a swipe.
- Long tables are as slow to redraw as before. The plan about long conversations, which waited for this one, is about
  that.

#### Checks

Checks run now, on the plan as it landed (commit 12850fab), except where a line says otherwise.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5254 passed, and the 4 others
  are ignored by design (run 09b7be92-8fa5-42a7-aa9c-998a843cf688). They include the tests that the executor ran, and
  cover the rest of the app too, which the executor left out.
- The same tests before the landing's fix (commit cc0e925a): 1 of 5253 failed, the one described above (run
  9f9ca736-2fbd-423d-9e56-8b5d32e6c733).
- The tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  3349e750-4c5e-4824-b5c9-dc77e5403e1c).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all matched (run
  0b4eee97-383b-42e1-9610-4332f453037f). This ran on commit cc0e925a. It still counts, because only tests and a list of
  tests changed after it.
- The changed test and the new one, `cargo nextest run --locked -p farhelm-gui --lib` limited to those two; both passed
  (run 94d439f0-4a62-44d8-a473-a94901d70a6f).
- These passed on commit 12850fab: `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`,
  `cargo fmt --all --check`, `python3 -B scripts/spec-for check` and `python -B scripts/check-test-sleeps.py` with the
  isolated interpreter. `dprint check` (Markdown formatting) passed on the one document that the fix changed.
- These passed on commit cc0e925a, and the fix changed nothing they read: `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/test-gui-agent.py`, and `dprint check` on the other
  documents that the plan changes.

Reused: the executor's checks of the third-party notices and licenses, which ran on the plan's PRs before the landing
moved them onto the current main. The plan's changes to the app's dependencies are the same as then, and main hasn't
changed any since.

Skipped:

- The timings and the row by row trace. The redesign changes neither how widths are chosen nor how a table is drawn.
- The tests of the helm, the supervisor and the `farhelm` command, and the end-to-end tests. The plan changes only the
  desktop app, and the app's own end-to-end tests never open a session where Farhelm draws the conversation.
- The real Antigravity, because its turns use up a paid account and such tests run only when you ask for them.
- Anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.

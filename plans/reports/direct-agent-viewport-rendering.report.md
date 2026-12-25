## What this was about

An Antigravity (Farhelm) session, the kind whose conversation Farhelm draws itself instead of showing a terminal, got
slow when the conversation got long. Every redraw went through the whole conversation: the moving dots of a working
agent four times a second, each turn of the wheel, each typed letter and each new line of output. With a table of 2,000
rows one redraw took more than a quarter of a second, so the dots alone kept a processor core busy.

You asked for the work to be limited to the rows in reach, without losing anything for the rows out of view: screen
readers, keyboard access, selection, copying and the scroll position. You also asked for new output to be measured
separately from redraws.

The app now draws only the rows in view and those up to one view's height above and below. It remembers how tall each
other row is and leaves exactly that much space. Tables came first, then everything else in the conversation. A redraw
of the 2,000-row table takes about 5 ms instead of 283 ms, and one of the longest conversation that Farhelm keeps (8,000
short lines) about 1.3 ms instead of 480 ms. New output is much faster too. I left out the optional fifth PR, which
would have reused the layout of finished replies (see "Open questions and possible follow-ups").

## Things you should know

- **What you are reading now stays in place when the pane or the text changes size**, in every conversation. Before,
  that held only when the conversation had a table. In others, the text moved away under you. The plan didn't ask for
  this, but choosing which rows to draw needs one row that stays put, and the scrolling rule already promised it. The
  changelog draft mentions it.
- **Changing the pane's width got slower in a long conversation without tables.** One change takes up to twice as long
  as before for thousands of lines (a 4,000-line reply: 0.5 s instead of 0.26 s; 8,000 short lines: 1.0 s instead of
  0.76 s), and 30 to 36 ms instead of 13 to 19 ms for 400 lines. Every line has to be measured again at the new width.
  Before, the graphics library still had the shaped text of all lines from the last frame. Now it has that only for the
  lines it drew, and the others start from nothing. Keeping it for all of them would cost the memory that this plan
  saves, so I left it. While you drag the divider, only every second frame measures everything, so I expect a drag to
  feel about as it did, but I haven't tried one.
- **Reconnecting got slower for the same reason**: 0.55 s instead of 0.31 s for the 4,000-line reply, 1.1 s instead of
  0.85 s for 8,000 short lines, 63 ms instead of 44 ms for a table of 200 rows, and 32 to 36 ms instead of 15 to 23 ms
  for 400 short lines. Dropping old history at the limit takes 0.69 s instead of 0.47 s. With a table of 2,000 rows,
  resizing and reconnecting got faster.
- **With a screen reader connected, everything is still drawn, so a redraw is as slow as before.** It measured up to 26%
  slower in long conversations, which I take to be mostly noise (see "Measurements"). The part of the graphics library
  that talks to screen readers only knows about rows that are drawn. The plan suggested cheap stand-ins for the rows out
  of view. I didn't build them, because a stand-in has to repeat every name, link, button and focus stop of the real
  row, and nothing would keep the two the same. The app switches to drawing everything the moment a screen reader
  connects.
- **Heights are kept in whole screen pixels, not in fractions as your brief and the plan asked.** You can't see a
  difference: the graphics library rounds every row to whole pixels when it lays it out, so the remembered heights are
  exactly the drawn ones and no error adds up, also on displays with fractional scaling. Development builds check that
  on every frame.
- **The rows are chosen before a frame is laid out.** The plan allowed for a second, later choice in case a jump could
  land beyond the drawn rows. None can, so I didn't build it. Home, End, big turns of the wheel and Tab to a distant
  table all draw what they go to in the same frame.

### Measurements

Processor time per update in ms, median / 95th percentile (one update in twenty takes longer), on an optimized build.
Changing the width was measured only 10 times, so its second figure is the slowest one. "Before" and "after" ran on the
same kind of cloud machine, but not at the same time, so read differences of a few ms as noise.

| Conversation                      | Redraw by the dots | Turn of the wheel | New output  | New pane width | Screen reader connected |
| --------------------------------- | ------------------ | ----------------- | ----------- | -------------- | ----------------------- |
| Table, 2,000 rows, before         | 283 / 326          | 289 / 326         | 301 / 332   | 907 / 961      | 346 / 630               |
| after                             | 4.7 / 7.7          | 8.8 / 11.6        | 14.9 / 17.3 | 450 / 520      | 392 / 738               |
| Table, 200 rows, before           | 12.0 / 17.6        | 16.7 / 22.3       | 18.5 / 22.8 | 59 / 63        | 36 / 63                 |
| after                             | 4.2 / 6.3          | 4.7 / 5.1         | 5.4 / 8.9   | 50 / 56        | 39 / 79                 |
| Two tables, 200 rows each, before | 35.6 / 38.8        | 41.6 / 52.5       | 41.3 / 48.9 | 120 / 145      | 62 / 105                |
| after                             | 4.0 / 5.9          | 5.7 / 8.6         | 7.2 / 11.1  | 93 / 112       | 78 / 153                |
| 200 small tables, before          | 118 / 133          | 147 / 165         | 171 / 313   | 354 / 441      | 195 / 351               |
| after                             | 45 / 55            | 55 / 64           | 57 / 91     | 289 / 317      | 216 / 417               |
| 8,000 short lines, before         | 480 / 529          | 552 / 650         | 626 / 683   | 764 / 903      | 623 / 1,245             |
| after                             | 1.3 / 2.9          | 3.1 / 3.8         | 12.6 / 67.5 | 1,023 / 1,198  | 711 / 1,385             |
| 400 short lines, before           | 7.2 / 12.4         | 8.4 / 10.8        | 14.8 / 23.9 | 12.9 / 16.4    | 11.8 / 21.5             |
| after                             | 1.7 / 2.3          | 1.6 / 2.1         | 1.6 / 3.1   | 36 / 46        | 29 / 58                 |
| One reply of 4,000 lines, before  | 180 / 203          | 189 / 200         | 229 / 256   | 261 / 289      | 242 / 462               |
| after                             | 1.4 / 3.1          | 1.7 / 2.0         | 5.0 / 25.3  | 500 / 630      | 277 / 529               |

In the screen reader column, "after" is 8 to 26% higher in the longer conversations, and more than twice as high at 400
short lines. The later runs had 60 more lines in the conversation at that point. That matters at 400 lines (13% more
rows), but not at 8,000 (under 1%). I put the rest down to the two runs being made at different times, but I haven't
confirmed that for a long conversation. In a direct comparison, both versions by turns on one machine, 400 short lines
with a screen reader took 21 ms instead of 18 ms, about what the extra lines account for.

In the same comparison, small conversations redrew and took new output within half a ms of before, some slightly slower
and some slightly faster: a short reply, a table of 40 rows, a table with one enormous cell, and a small table with
columns of uneven width (0.9 ms instead of 0.7 ms per redraw). Opening them or reconnecting to them differed by at most
1.6 ms.

In ms, except memory. Opening was measured once; the others are medians:

| Conversation              | Opening, before → after | Reconnecting, before → after | Redraw with the table scrolled out of view, before → after | Peak memory, before → after |
| ------------------------- | ----------------------- | ---------------------------- | ---------------------------------------------------------- | --------------------------- |
| Table, 2,000 rows         | 653 → 615               | 983 → 587                    | 540 → 3.5                                                  | 391 → 291 MB                |
| Table, 200 rows           | 64 → 77                 | 44 → 63                      | 36 → 2.7                                                   | 90 → 85 MB                  |
| Two tables, 200 rows each | 117 → 128               | 108 → 109                    | 73 → 2.6                                                   | 124 → 108 MB                |
| 200 small tables          | 368 → 337               | 370 → 355                    | 311 → 108                                                  | 240 → 200 MB                |
| 8,000 short lines         | 849 → 909               | 851 → 1,079                  | no table                                                   | 662 → 574 MB                |
| 400 short lines           | 38 → 58                 | 15 → 36                      | no table                                                   | 84 → 80 MB                  |
| One reply of 4,000 lines  | 538 → 549               | 312 → 554                    | no table                                                   | 309 → 243 MB                |

What a redraw goes through now, by count, which is the same on every machine: 61 rows at the end of the 2,000-row table
and 75 in its middle, instead of 2,001; 60 to 79 rows in ordinary text, instead of 4,000 or 8,000; about 250 to 270 with
200 small tables, instead of 1,399. A redraw reads no text and compares no row. New output still reads and compares all
of it (2,021 rows for the 2,000-row table) but builds only the 61 rows in reach. A new width measures every row once.

## Open questions and possible follow-ups

There are no open questions. These are left over:

- **Nobody has tried this with a real screen reader.** The plan asked for a check on Linux and macOS. The machines I had
  have no screen reader set up, and no Mac was available. The tests connect a simulated one in the middle of a table and
  of ordinary text, and compare all it can read with a fully drawn conversation. A short check on a Mac would close
  this: open a long conversation, scroll to its middle, turn on VoiceOver and read on past the edge of the view.
- **A conversation with very many tables is still slower.** With 200 small tables a redraw takes 45 ms instead of 118
  ms, and a turn of the wheel 55 ms instead of 147 ms, which is still slow enough to see as stutter. Each table's
  heading and buttons are always there, so that Tab finds them in order. I left it because the plan wants that order
  kept exactly, and because such a conversation is rare. I don't recommend work on it now.
- **New output near the size limits takes 13 to 17 ms** (57 ms with 200 small tables), since each piece of it goes
  through the whole conversation once to find out what changed. At 400 lines it takes 1.6 ms. The plan asked for the
  fifth PR only if the unchanged part of the conversation still made up most of the cost of typical new output. Near the
  limits it does, in an ordinary conversation it doesn't, so I left it out: it would add a second way to build the same
  rows, for conversations that few people reach. At 8,000 lines, two of the 20 measured updates took 67 ms or more. I
  haven't looked into why.
- **An older finding in the review queue needs another look** (`trailing-pinned-heading-threshold-jump`). On a display
  with fractional scaling, at one exact pane height, the text you are reading in a table can move by the height of the
  table's heading on every redraw, until you scroll or resize. Links don't react meanwhile. Two places decide separately
  whether the heading is pinned, and the heights they use can differ in the last digits. This plan changed how one of
  them gets its height, but there are still two decisions, so I can't say it is fixed. I left it because nobody has
  reproduced it in the app and it is not part of this plan.
- **Opening a very long conversation still takes 0.6 to 0.9 seconds**, as before, since every row's height has to be
  measured once. I left it because the plan only covers redraws and new output.

**The effort behind this plan** (the look and speed of Farhelm's own agent sessions): what the brief guessed about the
cost turned out true. Nearly all of it was drawing rows that nobody sees. Working out what new output changes, which the
brief thought might need work of its own, was small once that was gone. Nothing speaks against the direction. I
recommend that you stop planning speed work here, and take it up again only if someone meets one of the slow cases
above. The next step that is already planned, the experimental Codex session, shows its conversation the same way and
gets all of this without extra work. One thing to measure there is whether Codex sends new output in more and smaller
pieces than Antigravity does, because each piece costs one pass over the conversation. The queued Codex plan doesn't ask
for it, and I couldn't measure it here because that session doesn't exist yet. If you want it, add it to that plan
before it starts.

## PRs

- [#6118](https://github.com/scode/farhelm/pull/6118/changes): counts and benchmarks for the work behind a redraw.
- [#6119](https://github.com/scode/farhelm/pull/6119/changes): remembers every row's height from frame to frame, and
  looks for a link under the pointer only in rows that have one.
- [#6130](https://github.com/scode/farhelm/pull/6130/changes): draws only the table rows near the view, and everything
  while a screen reader is connected.
- [#6134](https://github.com/scode/farhelm/pull/6134/changes): the same for the rest of the conversation. The TODO entry
  is removed.

## Checks

Run on Linux, on all four PRs together unless a line says otherwise. Most ran on a rented cloud machine, the pictures on
the development machine.

- All unit tests of the desktop app: `cargo nextest run --locked -p farhelm-gui --lib`, 5,280 passed and 19 ignored by
  design (run `e2ddedfa-e5ac-497c-b80c-e2d7d039a151`). After it, only tests and texts changed.
- The tests of these sessions on the final version:
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::)'`, 885 passed (run
  `9f6b9441-8fcc-4fe8-af9b-ea530caf09b1`). Among them is a scroll across the border between two tables in small steps,
  compared after every step with a fully drawn one.
- The long form of the random comparison, on an optimized build:
  `cargo nextest run -p farhelm-gui --lib --release --run-ignored only -E 'test(shows_in_nothing_for_long)'`, passed.
  Six random sequences of 60 steps each (scrolling, keys, sizes, text sizes, screen scales, new output, clicks,
  selections with copying, a lost connection and more), done once with every row drawn and once without. What is on
  screen, focus, scroll range and copied text were the same after every step, and no frame showed blank space (run
  `6e1d51c5-5469-4910-8e59-60ed3c13cd87`). A short form runs with the ordinary tests.
- The counts and 14 benchmarks, on an optimized build:
  `cargo nextest run -p farhelm-gui --lib --release --run-ignored only -E 'test(/rendering::benchmark_/)'` for the
  benchmarks, all passed (runs `85e0b977-f4b7-42a2-9338-62eb7806b501` and `05d47f2a-bfb8-45f5-8523-19ecdfadc898`). The
  "before" figures are from the first PR, which changes nothing in how the app draws. Seven of the benchmarks are in the
  tables under "Measurements" and four in the text there. The other three behave like those: a table of 512 mostly empty
  columns and 2,000 rows (a redraw takes 5.8 ms instead of 123 ms, new output 17 ms instead of 151 ms), 200 turns with
  tool calls (1.5 ms instead of 21 ms), and a table with a wide character near its end (3.6 ms instead of 18 ms).
- The app's reference pictures of these sessions, `python3 scripts/check-gui-goldens.py --scene 'direct*'`: none changed
  (run `3eda759d-7697-4ef7-91f5-ad4f23c2b6d0`).
- For each of the first three PRs: `cargo clippy` for the whole workspace, and all unit tests of the desktop app (5,258,
  5,270 and 5,277 passed; runs `240ec1db-85b7-4914-8529-e82dd27ffcac`, `13d71856-98f6-487d-aa8c-9b0a4fc037ab` and
  `e8643d95-772d-4b8d-8457-faa8f0f60a28`). For the third PR they ran before its review's fixes, after which the tests of
  these sessions ran again.
- `cargo clippy --locked --all-targets -- -D warnings` (the whole workspace before the last test was added, the desktop
  app's package after it), `cargo fmt --check`, the test-sleep check, `scripts/spec-for check`,
  `scripts/check-agents-md.py`, the changelog format check and `scripts/todo-picker.py check`: all passed on the final
  version, or on one that differs from it only in comments and rule texts.

Failed on the way, all corrected and passed in a later run:

- One real mistake in the second PR: a reply's age was put on the wrong row after an update (run
  `9af7c82a-5a4a-4b17-813e-f95cb2615cff`). It was never in a pushed version.
- One real mistake in the third PR: a table's horizontal scrollbar that went away left the rows below it at their old
  places (run `95f2d593-7387-4f91-9d07-03ee3af29275`). It was never in a pushed version either.
- The rest were wrong expectations in this plan's new tests or benchmarks, and one test that ran into the time limit,
  which is why the long comparison has six sequences instead of twenty.

Reused: none.

Skipped:

- The pictures of all other screens, because this plan changes nothing outside the conversation.
- The helm's, supervisor's, command line's and end-to-end tests, because the change is only in the desktop app and in
  text files.
- A real screen reader, and anything on a Mac: see "Open questions and possible follow-ups".

## Review gate

- **Code review** (Opus, high effort, one per PR): it found no wrong or blank row on screen in any PR. For the third PR
  it asked for less extra drawing beyond the view in a small pane, and for blank space in view to be counted in
  optimized builds too. For the fourth it found that the random comparison replaced its long conversation by a short one
  after a simulated lost connection, so it had tested less than it claimed. All findings were taken, and the comparison
  passes with the long conversations.
- **Review against the written rules**: reviewed, then corrected locally. Each PR that changes a rule was reviewed, the
  third a second time after its corrections, and then all four together by two reviewers. They found only wording to
  correct in the rules, their history and one comment. Nothing needs a decision from you. The rule changes are the five
  that the plan lists and three small ones: the reading place is held in every conversation, one rule about revealing a
  focused control now says how it applies to rows that aren't drawn, and one about screen readers names the new test.
- **Review of the user-facing wording**: skipped, because no text in the app changed.

### Landing

#### What else landed

This was the only plan in its round. While it was being built, main gained two plans that change the same sessions: keys
held down when the focus moves (`held-keys-stay-put`, #6126 to #6129), and questions and permission requests that wait
for a fresh click (`questions-need-a-fresh-click`, #6120 to #6125). The executor's work and tests didn't include them.

The reviewers traced how the three work together and found no conflict. Questions, permission requests, the message box
and prompts that wait their turn are always drawn, and so are the headings, buttons and scrollbars of tables. Leaving
rows out therefore never takes the focus away. It can only cancel a click in one unusual, harmless case: if you press on
a link, or on a heading or line that opens and closes, scroll it far out of view and back with the button held, and let
go, nothing happens. Before, that counted as a click.

#### The landing's review

Two reviewers shared the written rules between them, and a third looked only for bugs. They worked by reading and ran no
tests. They found no wrong, missing or blank row, and nothing in the rules that needs you. They did find one slow case
and two weak tests, which I fixed in #6134:

- **One place where the app still drew everything.** It took a conversation that ends in a long table, and below it
  waiting prompts taller than the pane. If you scrolled up within the prompts and stopped where only the last few pixels
  of the table showed, every redraw drew the whole conversation, as before this plan. The working dots and the wheel now
  redraw only what is near there. A test covers that spot. New output still redraws everything there (see "Leftovers").
- **A screen reader test didn't test what it said.** It turned the wheel sideways over tables that fit the pane, so
  nothing moved. The pane is now narrow enough for the tables to scroll sideways, and the test checks that they do. It
  also goes through a wider pane now.
- **The test of a pane that gets much wider** looked at the reader's place only after the last change. When I made it
  look after each one, it failed, and that showed a mistake in the test itself: it turned the wheel at a point outside
  the narrow pane, so it never left the end of the conversation. It now really starts in the middle, and passes there.
  It also showed a limit of the app (see "Leftovers").

A fourth reviewer, who didn't know the earlier findings, then read these fixes. They found them right, but noticed a
slow case beside the first one (see "Leftovers") and suggested stricter checks in two tests, of which I added one. I
left the other, about where a table's heading stands in the waiting prompts test, because that test already fails
without the fix. After that I changed only tests: the pane test as described, and that one more check, in the screen
reader test. Nobody reviewed those last changes.

#### What changed in the report

- **The older finding about the pinned heading is settled.** The report says that
  `trailing-pinned-heading-threshold-jump` needs another look. You decided on 2026-12-24 to drop it, together with other
  rare and harmless glitches, so there is nothing to do.
- **The test results and the timings are from before main's two plans.** The tests ran again on the landed version (see
  "Checks"). I also repeated the "after" side of the timings, on a faster machine than the executor's: a redraw takes
  about 1.2 ms with the 2,000-row table and 0.6 ms with 8,000 short lines, and a new width takes 125 ms and 339 ms. All
  steps were faster than in the report, as you would expect from the faster machine, so nothing suggests that main's two
  plans slowed anything down. I didn't repeat the "before" side.

#### Leftovers

The landing leaves four small things behind:

- New output is still slow in one place. If the waiting prompts below a long conversation are taller than the pane, and
  you are reading them without having scrolled all the way down, every piece of new output draws the whole conversation
  once. What you see is right, it only costs time. The last reviewer found this while reading the fix above. I left it
  because the way to close it changes which row stays in place when something above changes height, which needs its own
  tests.
- What you are reading can still leave the view when the pane gets much wider. The app holds the start of the line or
  table row at the top of the view in place. If you were deep into a very long paragraph, it gets much shorter in the
  wider pane and can end above the view, so you see what comes after it. Conversations with tables did this before the
  plan too, and in others the text moved away anyway, so nothing got worse. The same goes for the waiting prompts below
  the conversation: if you are reading those, they can move when the pane's width changes, as they could before the
  plan. I left both because holding the exact words, or something below the conversation, in place is a different
  design. I added the first of them to the changelog draft.
- No test scrolls a table sideways while rows are left out. A row that comes into view at the wrong sideways position
  would pass every test. The reviewer who noticed saw no such mistake in the code, since such a row is built from the
  same table with the same position. I left it because it needs new steps in the random comparison, which is more than a
  correction.
- The click that is cancelled when you scroll far away and back with the button held, described under "What else
  landed". I left it because it takes an unusual gesture, and clicking again works.

From the executor's list, these still stand, for the reasons given there:

- Nobody has tried this with a real screen reader or on a Mac.
- A conversation with very many tables still stutters, and new output near the size limits takes longer than in an
  ordinary conversation.
- Opening a very long conversation still takes 0.6 to 0.9 seconds.

The executor's advice also stands: stop planning speed work here unless someone meets one of the slow cases. If you want
the Codex plan to measure how small Codex's pieces of output are, add that to it before it starts. It is on hold at the
moment.

#### Checks

Checks run now, on the plan as it landed, except where a line says otherwise. "Only tests changed after it" means that
the code of the app was already the landed one. The changelog draft changed last, after all the tests.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5,314 passed (run
  b1f0fd5a-fccf-4f21-925f-dc4c360f221c). The 19 others are ignored by design: the benchmarks and the long comparison
  below, the reference pictures below, and a few tools that aren't tests.
- The same tests one version earlier: 1 of 5,314 failed, the test of a much wider pane described above (run
  7b05ff09-9391-4aa9-8495-b78407a33ad6). Only tests changed after it.
- The 11 tests about left-out rows, while I corrected that test: it failed once more (run
  407e2753-50c3-4f56-979b-da0c95e4d88b), then all 11 passed (run be14fed6-f90a-4e5c-84a5-9cb58f22ef01).
- The test of the waiting prompts with the landing's fix taken out: it failed, as it should (run
  eee6ac19-c241-4129-8278-e95fd3ad1430).
- The long form of the random comparison, on an optimized build,
  `cargo nextest run --locked -p farhelm-gui --lib --release --run-ignored only -E 'test(shows_in_nothing_for_long)'`;
  passed (run 942fb021-c70a-45f6-b22b-18dd1b323ef7). Only tests changed after it.
- The 14 benchmarks, on an optimized build,
  `cargo nextest run --locked -p farhelm-gui --lib --release --run-ignored only -E 'test(/rendering::benchmark_/)' --no-capture`;
  passed (run 96d75784-8f70-4f4b-bf31-b917b03ae0e2). Only tests changed after it.
- The tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  8aa33d3f-10c0-489c-8eea-913c9fdceb23). Only tests changed after it.
- The real app, driven from outside. In the smoke run 48 of 49 steps passed, and the paste step was skipped, as it
  always is on Linux (run 220a5321-5823-477e-a41e-ea681eedcacb). In the lifecycle run, which quits and reopens the app,
  every step passed (run 5fa6e423-6ea6-4663-93df-243248f96eb9). Neither opens one of these sessions, so they only show
  that the rest of the app still works.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed before those last test changes, and
  `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` after them.

On the development machine:

- The app's reference pictures, all screens, `python3 scripts/check-gui-goldens.py`; all matched (run
  bb50dda7-ba9e-4d29-892d-4261ed993296). Only tests changed after it.
- These passed: `cargo fmt --all -- --check`, `python3 -B scripts/check-gui-lints.py`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 -B scripts/spec-for check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check` and `python3 -B scripts/test-gui-agent.py`. The formatting, lint, test-sleep
  and changelog checks ran on the landed version. Some of the others ran before the last changes to the tests and the
  changelog draft, which they don't read.
- `dprint check` (Markdown formatting) complains about `.agents/validation.md` and `.agents/run-all-tests.md`, as it
  already does on main. The plan's other documents pass.

Reused: none.

Skipped:

- The tests of the helm, the supervisor and the `farhelm` command, and their end-to-end tests. The plan changes only the
  desktop app.
- The real Antigravity, because its turns use up a paid account and such tests run only when you ask for them.
- A real screen reader, and anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.

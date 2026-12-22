### What this was about

When an Antigravity (ACP) agent answered with a Markdown table, the pane showed its source, pipes and all. In the reply
you reported, the summary wrapped under the date, so you couldn't scan the plan names or tell which PRs belonged to
which plan. You asked for columns at every width, never stacked records, with all columns moving together and scrolling
past a table still feeling like scrolling the main view. The column titles were to stay in view only if that didn't get
in the way.

Replies now draw tables as columns. Values wrap inside their column first. When that isn't enough, the table goes wider
than the pane and you move it sideways with a trackpad, Shift and the wheel, the scrollbar under it, or Left and Right
after tabbing to it. Arrows at its edges show where there is more. A line above each table has its number of rows and,
once the table is complete, a "Copy table" button. Up, Down, Page Up and the rest always scroll the conversation, also
with a table focused.

The titles do stay in view. I kept them because they don't change how the wheel or a trackpad scrolls. In a test, one
long simulated gesture down across two tall tables and back leaves the conversation at the same place after every event
as the same gesture over plain lines does. Page Up and Page Down can move a little less, as described below.

### Things you should know

- **Nobody has tried the scrolling on a real trackpad or a Mac.** I had neither, so all input was synthetic, sent to the
  real drawing code and to the app on Linux. The thresholds are guesses. A movement has to be 1.5 times as far sideways
  as down, and at least 6 px sideways, before a table moves. If tables feel sticky or slide too easily, say so in your
  review. Those two numbers are quick to change.
- **Large tables make the pane slow, about three times as slow as the same text without a table.** The pane redraws the
  whole conversation whenever anything in it changes, so a table costs this for as long as it is in the conversation,
  also when it is scrolled out of view. On an optimized build, one redraw took 26 ms for a 40-row table (8 ms as plain
  text), 129 ms for 200 rows (44 ms) and 0.86 s for 2,000 rows (0.27 s). A mostly empty table of 512 columns and 2,000
  rows took 0.58 s. The machine was busy, so take these as rough. A few dozen rows are fine. With hundreds, scrolling
  will stutter, and the moving dots alone, at four redraws a second, take about half of the app's time during a turn.
  With thousands the app can't keep up during a turn. The effort brief asked for large replies to stay responsive, and
  these don't. Drawing only the visible rows would fix it, but it changes how all of the conversation is drawn, so I
  left it as a question below.
- **Column widths are settled by the titles and the first three rows.** A long value further down wraps instead of
  moving columns you are already reading. The widths follow the study you approved, except that a column of
  comma-separated items, such as PR numbers, gets two more characters. Without them, four PR links wrapped as one, one
  and two instead of two and two.
- **Titles that take more than a quarter of the pane's height scroll away with their table**, since the rows matter more
  then. A page up or down can be shorter while titles or a scrollbar are in view, so that no row passes behind them
  unseen. The plan said held titles change nothing about how the conversation moves. I departed from that for the page
  keys only, because otherwise a page could skip rows you never saw.
- **"Copy table" copies what you see, as tab-separated text.** That includes the titles and columns out of view. A link
  whose destination isn't shown copies only its label. For a table narrower than the pane, the button is at the table's
  right edge, not the pane's. For a wide one it stays in view.
- **Dragging a selection up onto titles that are held in view ends at the first row below them.** Otherwise a few pixels
  too far would copy every row above the view. A drag that starts on the titles does take the table from its top.
- **Only links that are completely in view can be clicked in a table**, because an address with its end cut off could
  look like a different one. A link that the table itself brought under a resting pointer, by moving sideways or
  changing its layout, waits until you move the pointer. Scrolling up or down works as before.
- **A row with more values than there are titles stays as the agent wrote it**, across the pane, and the table goes on
  after it. That is what the brief settled, but it can look like a mistake.
- **A swipe that starts over ordinary text can move a table that scrolls under the pointer.** I left it that way because
  preventing it would also stop some deliberate swipes. It's another thing to try on a trackpad.

The same drawing should work for direct Codex and Claude, since it starts from the reply's text alone. I checked the
vendors' pages on 2026-12-22. Antigravity's protocol, Codex and Claude all deliver a reply as text in pieces, and
Antigravity's says that clients should draw it as Markdown. Codex and Claude mark the end of a reply explicitly, which
would let "Copy table" appear a little earlier. Now it appears once something follows the table or the turn ends.

To see it, `python3 scripts/gui-goldens.py fetch`, run on main once this has landed, downloads the app's reference
pictures to `target/gui-goldens/refs/linux/`. `direct-agent-table` is the reported kind of reply in a normal window, and
`direct-agent-table-compact` is a wide table in the 720×560 window, moved sideways, with its titles held in view. Both
exist in light and dark. There is no "before" picture in there, because the old look never had such a scene. I compared
both versions in the app with a scripted agent, using a list of 15 plans with four PR links in one cell. Before, it was
wrapped source text. After, it matches the [interaction](https://snippets.scode.org/s/reply-tables/) and
[width](https://snippets.scode.org/s/table-widths/) studies, apart from the two extra characters and these choices of
mine: the line above the table, which holds the reply's mark and age if the reply starts with the table, and blank
space, without a mark, for values the agent left out at the end of a row.

### Open questions and possible follow-ups

I recommend stopping here for this pane until you have looked at the whole of it. The effort brief
(`efforts/direct-agent-experience.md`) asks for that look before direct Codex is planned, and with this every piece it
waited for has been built. Nothing I found speaks against the direction. The one real surprise was how much of the work
went into input rather than drawing. How it feels on a real trackpad is one of the two remaining doubts. The other is
speed with large tables. So I would plan the next step only after you have used the pane for a while on your trackpad,
with a real Antigravity session. I only used a scripted agent, because a real turn spends your account's usage. The next
step could then be a single small plan for whatever that look turns up. Direct Codex would come after it, and I wouldn't
plan it before then.

- **Should long conversations and large tables become cheaper to draw?** You could leave it, since the table you
  reported was far smaller than the ones that stutter. You could have only the rows in view drawn, which fixes the cost
  but hides the rest from screen readers unless that is solved too. Or a small plan could first measure what else can be
  saved. I recommend leaving it until your look at the pane, and starting with the measuring if you often get tables of
  more than about a hundred rows. I left it out because it changes how plain text is drawn too, which this plan didn't
  cover.
- **A "Copy Markdown" button is still open.** You deferred it. It needs a decision about link destinations that a row
  doesn't show. I would wait until someone misses it.
- **Some limits are guesses that only use can settle**, so I left them where they are: how clearly sideways a movement
  has to be (1.5 times as far as down, as the plan suggested, and 6 px, which is my number), how tall held titles may be
  (a quarter of the pane, as the plan suggested), and the narrowest a column gets (6 characters, or 20 for sentences, as
  in the width study). Each is a small change.
- The user docs don't mention tables yet. Code plans don't edit those pages. The changelog entry and the specs already
  describe tables for whoever refreshes them, so I left no separate note.

### The PRs

- [Find tables in replies](https://github.com/scode/farhelm/pull/5922/changes)
- [Size and wrap their columns](https://github.com/scode/farhelm/pull/5924/changes)
- [Add the sideways scrollbar and the keyboard control](https://github.com/scode/farhelm/pull/5927/changes)
- [Decide which wheel events move a table](https://github.com/scode/farhelm/pull/5928/changes)
- [Let a row of the conversation hold several cells](https://github.com/scode/farhelm/pull/5932/changes)
- [Keep the reader's place by each row's own position](https://github.com/scode/farhelm/pull/5933/changes)
- [Draw tables as columns](https://github.com/scode/farhelm/pull/5940/changes), the first one that changes what you see
- [Keep the column titles in view](https://github.com/scode/farhelm/pull/5951/changes)

### Checks run, reused and skipped

Runtime commands ran through `python3 scripts/record-test-run.py`. The ids are its run ids. The tip is `4b5a2eb85272`.

Run now:

- The whole desktop app library suite passed on the finished stack except for the last review's fixes:
  `cargo nextest run --locked -p farhelm-gui --lib`, 4866 passed and 4 are ignored by design (210a49fd). After those
  fixes, the 1133 tests of the direct session pane, its shared controls and text helpers, and the session pane passed at
  the tip (baa6afa1). I didn't repeat the whole suite, because those fixes touch only the direct session pane and one
  shared text helper, which these tests cover. They cover text arriving in every possible split, live against replayed
  replies, what gets copied, links, keyboard order, what the app tells screen readers, resizing, and a table with 512
  columns and 2,000 mostly empty rows.
- The own tests of the shared code that finds links in text, `cargo nextest run --locked -p farhelm-grid-model`, 139
  passed (da517093).
- The scroll comparison you wanted is one of the desktop app's tests. One gesture goes down across two tall tables and
  back, with uneven steps, sideways drift and reversals. Two purely sideways events are left out over the plain lines,
  since those would scroll there. After every event the conversation is exactly where the same gesture over plain lines
  leaves it. That holds over the cells, the held titles and the scrollbar, and at three sideways positions.
- `python3 scripts/check-gui-goldens.py` matched for every scene of the app before the last fixes (98d867a3), and for
  all direct session scenes at the tip (2a7da10f), the only ones those fixes could change. The stack adds four pictures
  and changes no others.
- `cargo fmt --all -- --check`, `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` and the same for the
  library alone, `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check` and `dprint check` on the changed spec files passed. The spec check has only
  its existing warnings.

Reused:

- The runs of the real desktop app with a scripted agent, before and after, at 1280×800 and 720×560, in dark and light
  and with larger text. I looked at those pictures myself. They show the last PR at `4f906b8f698f`. The fixes since then
  are about where the text stays when the pane is resized or redrawn, what a click does after the table has moved, and
  what screen readers are told. None of that shows in a still picture.
- The measurements above. They come from the last PR's first version (`cc1a4a6a37bc`), and the fixes since then don't
  change how much is drawn.

Failed on the way:

- New tests found two real problems in the new code, both fixed: Shift+Tab from the editor skipped the conversation in
  the real window, and the clickable box of a wrapped link was off. Two more, about resizing and redrawing near held
  titles, came up while I tested the fixes for what the spec review found (below).
- The other failures were wrong assumptions in new tests. None was in a test that existed before, and none looked like a
  flake.

Skipped:

- A real trackpad, a Mac and a real screen reader, because I had none of them.
- A real Antigravity turn, because the plan rules out vendor usage.
- The supervisor and end-to-end suites, because only the desktop app changed.
- On-demand CI, because a delivery doesn't ask for it.

### The review gate's outcome

- **Code review.** Opus reviewed each of the eight PRs. I fixed what it found, apart from the swipe that starts over
  ordinary text, described above. The most serious findings were a very long value that took far too long to measure, a
  link with its end cut off that could still be clicked next to right-to-left text, and a drag that went a few pixels
  too far onto the held titles and copied dozens of rows out of view.
- **Spec review.** The three PRs that change spec text were reviewed one by one, then the whole stack was reviewed in
  full and three more times for what the fixes had changed. The last of those was clean. After it I closed one small gap
  in the code that it had pointed out, with a test (a click interrupted by moving the table and by pressing another
  mouse button). No finding needed a decision from you, and everything that had to be fixed was. The reviews found real
  problems with titles held in view. The row being read could end up hidden behind them when the pane was resized, or
  jump on a redraw near a table's end. The rest was mostly wording that promised slightly more than the code does. The
  specs gained one new rule, on how tables look, scroll and hold their titles (R-PW8TS), and the nine existing ones the
  plan listed changed. A tenth, which the plan didn't list, now says that its fixed side for hover help is about the
  terminal's scrollbar only, because a table's lies along the bottom (R-G7PMY). The new rule adds four things to the
  plan's text: the limit of a quarter of the pane, the shorter page, where a drag onto held titles ends, and when a
  sideways move ends, including that a swipe that began over ordinary text can move a table.
- **Wording review.** Gemini 4 Neon read all new wording once and had one finding, which I took. A screen reader's name
  for a table had a stray comma, or ended in "Table:", when a column had no title.

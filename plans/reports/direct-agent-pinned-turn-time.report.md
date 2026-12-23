### What this was about

In an Antigravity (Farhelm) session, one line above the prompt editor shows what the agent is doing. The time the turn
has taken stood at the far right of that line, away from the spinner, where it was easy to miss. Nothing outside an
opened row said how long the current command had been running, so one that hung looked like one that had just started.

This is one step of the larger effort to make Antigravity (Farhelm) sessions easy to follow
(`efforts/direct-agent-experience.md`). You settled the new line in its brief on 2026-12-22 and at planning on
2026-12-23. It is built as you approved it:

```text
⠋ Sending
⠙ Working (0s)
⠹ Working (12s) · Thinking
⠸ Working (1m 5s) · run cargo test
⠼ Working (1m 6s) · run cargo test (6s)
⠴ Working (1m 38s) · run cargo test (38s) (+2 more) · plan 3/7
◆ Waiting for your answer · turn 1m 42s · plan 3/7
⠦ Working (2m 5s) · run cargo test (1m 5s) · plan 3/7
● Ready
```

These frames come from a test that plays one turn on a controlled clock and compares each line word for word.

### Things you should know

- **The format of the time changed on this line only**, as you approved, from `1:05` to `1m 5s`. Opened tool calls,
  approval waits and dictation in the same pane still show `1:05`. Reply ages and the time on finished work didn't
  change either.
- **What the second time means.** It is how long the tool call named on the line has been open, counted from when
  Farhelm first saw it. That includes any time it waited for your approval, so a command you left waiting for a minute
  shows more than a minute as soon as it starts. It appears at 6 seconds.
- **The call's time can jump.** When several calls are open, the line names the one the agent reported on last, and the
  time is always that call's own. So when the line switches to another call, the time can suddenly go up or down. A call
  left over from an earlier turn can show a longer time than the turn.
- **Lost output removes the times.** Farhelm can miss some of the agent's output, for example when it comes faster than
  Farhelm can keep it. It can then no longer tell how long the turn or the call has been open, so it leaves the times
  out instead of guessing. A call that starts afterwards gets its time as usual, and so does the next turn. The times
  are also hidden while the app isn't connected to the session.
- **In a narrow pane the line gives things up in a fixed order.** A long title is cut first. Then `Working` goes,
  leaving the spinner and the turn's time, or `Waiting for your answer` becomes `Waiting`. Then the call's time goes,
  and only then does the text get smaller. In the narrowest pane (320 px) with other calls open and a plan showing, the
  text is a little smaller than the rest of the pane. Before, the text kept its size there and the title was cut to
  `read s…`. Now it reads `read src…`. That was my choice, since the plan only asks for a readable start of the title:
  the text now shrinks when fewer than 8 characters of the title would fit, where the old line waited until fewer than 5
  would.
- **One odd case follows from that order.** At a few pane widths there is room for `Working` but not for the time of a
  call that has run for over a minute. The line then shows neither, because it has already dropped `Working` when it
  finds that the call's time doesn't fit. I left it because you approved the order, and the turn's time stays in view.
- **Screen readers** can read each time by itself ("Turn elapsed 1m 5s", "Current tool elapsed 6s"). They always hear
  the full status, also when a narrow pane shows less of it, and the ticking isn't announced.
- **The Antigravity docs page** still says that a turn's time reads like `1:05`, and doesn't mention the call's time.
  Plans don't edit docs pages. The next docs refresh will see this change by itself, so I left no note.
- The plan has no release note of its own. I extended the draft entry about this line, which hasn't been released yet.

#### How it looks, before and after

I rendered the pane with made-up conversations before and after the change, at 1020 px and 320 px, at the normal and the
largest text size, and compared them side by side.

- **1020 px, normal text:** the same words, with `Working (37s) · ` in front and the call's time after its title. The
  far right of the line is now empty.
- **1020 px, largest text:** everything still fits in the pictures. A turn or call that has run for hours doesn't, and
  then the line shortens as described above.
- **320 px, normal text:** a request that used to read `Waiting for your… · plan 0/3 0:25` now reads
  `Waiting · turn 25s · plan 0/3`, with nothing cut. A running command reads `(37s) · run npm… (15s) · plan 0/3`.
- **320 px, largest text:** `(4s) · Thinking` fits at full size. With a command and a plan the text gets smaller, as it
  did before.

In the reference pictures that the desktop app's screenshot test compares against, 64 changed, and only inside this
line. Four more are new: a command that has been running for 15 seconds, at both widths, light and dark. All are
published to the private repository that holds these pictures. The scenes are named `direct-agent-…`, and the new ones
`direct-agent-running` and `direct-agent-running-compact`.

### Open questions and possible follow-ups

Nothing here needs a decision before you approve.

**What this says about the effort.** The brief's plan is to finish the pane for Antigravity first, let you judge the
combined result, and only then connect Codex, and possibly Claude, the same way. Nothing I found speaks against that.
All the times this needed were already in what the session sends the desktop app, so nothing had to change in the helm,
the supervisor or the Antigravity connection. A Codex or Claude session drawn by Farhelm would get the same line if it
reports when turns and calls start. I recommend this:

- **Next: only the plan that is already queued**, `direct-agent-antigravity-questions`, which lets you answer the
  agent's questions in the pane. It was waiting for this one. I don't recommend planning more until it has landed,
  because your look at the combined result comes next and may change what is worth building.
- **Then your walkthrough on a Mac.** For this plan, watch the line during a real turn with several tools running at
  once. That is where the call's time jumps, and pictures can't show whether it is distracting. If it is, the smallest
  change would be to leave the call's time out while more than one call is open. The cost is that a hung command would
  no longer stand out while others run beside it. I recommend keeping the time unless the jumping bothers you.
- **After that, measure again how much CPU a long conversation uses**, before planning a fix for it. Farhelm redraws the
  whole conversation four times a second while the agent works. An earlier plan measured about 70% of a CPU core at 400
  entries, and scrolling stutters when there are large tables. Finished work now folds into one row, so the cost may be
  lower than it was. This change adds no redraws while a turn has a known time, because the turn's time already redrew
  the pane every second. When only the turn's time is unknown, a running call now causes one redraw a second. The
  spinner already causes four.

I left these because what comes next in the effort is your call.

### The PRs

- [#6050](https://github.com/scode/farhelm/pull/6050/changes): moves the turn's time next to the status and shows how
  long the current tool call has been open, with the written rules, reference pictures, changelog and TODO.md updated.

### Checks

Run on Linux and passed. After these runs I only reworded two sentences in the written rules and corrected a rule number
in a test comment, and ran the rule check again:

- The desktop app's tests for this kind of session,
  `cargo nextest run -p farhelm-gui --lib --locked -E 'test(/^direct_agent::/)'`: 751 passed (run
  `18d48ea2-0ef6-4c10-b828-e6b016990331`).
- The screenshot comparison of the whole desktop app, `python3 scripts/check-gui-goldens.py`, against the newly
  published pictures: no differences (run `97e5870e-108d-4c79-8e76-4bd1f8897ab9`).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --check`, the test-sleep check,
  `scripts/spec-for check`, the changelog format check and `scripts/todo-picker.py check`.

Run on earlier versions:

- The same tests failed twice while I was writing them. Three of 750 failed in the first run
  (`acdfd76a-c40c-48ec-8cd3-ea2158d2ebf5`), and two of 19 in the second (`35cba86e-dfb7-4f1e-8c13-6d155d6e3896`). All
  five were wrong expectations in tests I had written or changed, not mistakes in the app, and I corrected the tests.
  All 750 then passed three times (`2ce79abc-a643-4bf4-8348-c6ac880f44ac`, `b804c1d0-7197-462c-9c3f-c284f8b90f41` and
  `a088ac95-a4ce-47d7-95bc-6c1863f41ded`). I added one more test after that, for empty, very wide and multi-line titles,
  which the brief asks to check.
- The new reference pictures come from a full render before the code review (`7da89c0d-d8ca-4072-a7d5-995a66d46739`).

Failed on purpose:

- To check that the tests notice mistakes, I ran the new ones and two older ones, 16 in all, against three broken copies
  of the app, each with several deliberate mistakes. This was before the code review, which then made two tests
  stricter. The mistakes included a wrong threshold, the wrong call's time, a missing `turn` label, padded times, and a
  line that shortens in the wrong order. 7, 10 and 4 tests failed, as they should (runs
  `1e196fea-ecbf-44e3-97f4-a0d0d98c2615`, `8ee05e90-e31a-4bc3-bfc9-bb5968cc5e39` and
  `6bf7bf9c-5194-443c-9d96-0c752f775265`). One of the mistakes went unnoticed: ignoring that the app has lost its
  connection to the session. A second safeguard that was already there hides the times in that case.

Not a clean pass: `dprint check` reports six Markdown files as not formatted. It reported the same six before this
change, which doesn't touch them.

Reused: nothing.

Skipped: the helm, supervisor, installer and end-to-end tests, because the change is only in how the desktop app draws
this line. I didn't look at it on a Mac or with the real Antigravity. The plan asked for made-up conversations only,
since real turns cost money.

### Review gate

- The code review (a fresh Opus reviewer at high effort) found no bug and four small points. I made two tests stricter,
  corrected a comment and removed a leftover test hook. One of the points was the odd case above, where I changed only
  the comment. While fixing these I also added the test for unusual titles, on my own account.
- The spec-compliance review covered the whole change and found it clean. It suggested four optional touch-ups. I made
  three: the two sentences and the rule number mentioned under Checks. I checked those myself, without another review.
  The fourth is about the docs page above.
- The user-facing text review (Gemini 4 Neon, high effort) covered the line, its shortened forms and the screen reader
  labels, and found nothing to change.

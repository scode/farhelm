### What this was about

In an Antigravity (Farhelm) session, one question can make the agent think and call tools dozens of times. Each thought,
command and edit took a row of its own, so the question scrolled out of sight and the answer came below a long list.

You approved [an interactive mockup](https://snippets.scode.org/s/farhelm-work-groups/) in which all of that work is one
quiet row that starts closed. At planning you also settled how its times are written (`48s`, `1m 03s`, `1h 02m`), that
whatever you rejected starts open inside it, and that a turn with neither work nor an answer says `Turn complete`. This
plan built that for the desktop app.

### Things you should know

What you see now:

- Everything the agent does between two pieces of conversation is one row, such as `13 reads · 2 commands · 1 failed`.
  The failures are amber. The row never opens by itself, not even for a failure.
- When the turn ends normally, the row becomes `Worked for 48s · 1 failed command`. If the agent wrote something in the
  middle of the turn, or asked for approval, the work is divided into two or more rows, and the last one ends with
  `Turn 48s`. A call that never reported back adds `1 unfinished`.
- A turn that failed, was cancelled, was refused or hit a limit still says so in a row of its own, and its work keeps
  the counts.
- A turn that ended normally no longer has a row of its own, unless it had neither work nor an answer. Then it says
  `Turn complete`. A plain answer without any work shows no turn time at all.
- Clicking the row shows everything in it, in order. Failures, cancelled commands and calls you rejected start open
  there. Everything else starts closed, including running commands and edits, which used to start open.
- Requests for approval stay above the editor and are never part of the row.
- Opening the row stops the conversation from following new output, so that what you are reading stays put. Closing it
  at the bottom, going to the newest rows, or sending a prompt makes it follow again.

What building it turned up:

- An existing bug, now fixed: a click on `↓ N new lines` also reached the row behind that button and could fold it. Text
  behind the button showed through as well. An open row at the bottom of the pane would have made both common.
- This also fixes a finding from the review queue: a read or search you had rejected could be counted into a group of
  successful ones. I removed the entry.
- Selected text inside open work survives when the row above it changes its counts. Without this, you could hardly copy
  an error while the agent was still working. That was my decision, not yours, and it's recorded in the spec history.

Limits:

- Antigravity doesn't mark which of its messages are progress notes and which are answers. Every message therefore stays
  visible and divides the work around it, where your mockup folds progress notes in. The effort's brief already settled
  this, since guessing from the wording is ruled out.
- After part of the history was lost or cut away, the row counts only the calls that are left and may leave out the
  turn's time. It says `partial` when its beginning was cut away. Farhelm shows only what it can still prove, so I
  didn't estimate the rest.
- For the same reason, `Turn complete` doesn't appear when output was lost or the turn's start was cut away. What is
  missing may be what the turn did. The rule you confirmed at planning didn't mention this case, and now it does.
- The `↓ N new lines` button can cover part of the failure count when an open row sits at the very bottom of the pane. I
  saw this in the narrowest pane at the largest text size. Scrolling down a line shows it again. I left it because where
  that button goes is a design choice, and it has always covered what is behind it.
- In a session started by a much older Farhelm, two calls can share one ID. If you rejected one of them and the other
  failed, the row doesn't count that failure. I left it because current sessions give every call its own ID.
- The Antigravity page and "Work in a session" in the docs still describe the old layout. Plans don't edit docs pages,
  so I left a note for the next docs refresh.

#### Comparison with your mockup

I compared the real desktop rendering with the mockup, wide (1020×700) and narrow (320×420), dark and light. I also
played the example turn live with simulated events: working, retry, opening the work, closing the failed command, the
answer arriving, the end of the turn, and reattaching with the work still open. That run was repeated at the largest
text size. The rows, their order, their colors and what moves all match, apart from the differences below.

The pictures are permanent scenes in the desktop app's image tests. Their names start with `direct-agent-`, and each
also has a narrow version ending in `-compact`:

| Mockup frame | Scene          |
| ------------ | -------------- |
| Submit       | `sending`      |
| Working      | `work-live`    |
| Thinking     | `thinking`     |
| Retry        | `work-retry`   |
| Expanded     | `work-open`    |
| Answer       | `work-done`    |
| Clean        | `work-clean`   |
| Plain reply  | `work-chat`    |
| Turn failed  | `work-failure` |

One more scene, `work-split`, isn't in the mockup. It shows a turn divided by a message and an approval.
`scripts/gui-goldens.py fetch` downloads the pictures: on #6039 they show the old layout, on #6047 the new one. The
pictures of the live run are in this plan's record, `plan/direct-agent-compact-work-groups`, under `notes/`.

These differences from the mockup are expected:

- The mockup's Subagents frame has no picture. Antigravity doesn't report which subagents are running, so there is no
  list of them, and the calls that start them count as `2 tool calls`.
- Rows inside the open work keep Farhelm's own wording and details, such as `exit unknown` for a command whose exit code
  Antigravity doesn't report.
- In a narrow pane the counts shorten to a total, such as `21 calls`, so that the failure count stays readable.

#### Speed

Measured on an optimized build with 400 finished calls of 60 output lines each (about 1.8 MB), old and new alternating
over five rounds. The numbers include the test harness's own checks of every frame, so only the comparison means
anything:

| Work closed                 | Before | After   |
| --------------------------- | ------ | ------- |
| Rows drawn                  | 3080   | 1       |
| Working out the rows        | 12 ms  | 0.05 ms |
| One redraw, nothing changed | 520 ms | 0.9 ms  |
| One update and its redraw   | 1.07 s | 1.9 ms  |

Closed work isn't laid out at all. Opening it brings the old cost back for as long as it is open.

### Open questions and possible follow-ups

Nothing here needs a decision before you approve.

**What this says about the effort.** The transcript now matches what you approved, as far as Antigravity's signals
allow. I found no reason to change the direction or the order. Two later pieces look smaller now: the redraw work,
because closed work no longer adds to it, and grouping repeated subagent calls, because they are hidden until someone
opens the work. I recommend this:

- **Next: two plans in one sitting.** Both are fully specified and already in TODO.md. The first moves the turn's time
  next to the working indicator and shows how long the current tool has run. It is small and can start now. The second
  answers Antigravity's questions in the pane. It is much larger, because it changes what the helm and the supervisor
  send each other and what a session saves. Queue it after the first, as the brief asks.
- **Then your walkthrough on a Mac**, before any Codex work. For this plan, try opening work while the agent is still
  writing, which I can't judge from pictures. Earlier plans left dictation with a real microphone, panning tables on a
  trackpad, how long paths are shortened, and how completed, failed and rejected commands look.
- **Leave the redraw cost of long conversations until after that walkthrough**, and measure it again first. What remains
  is long answers, large tables and opened work, which may justify a smaller change than the one the brief asks for.
- **Leave out grouping repeated subagent calls** unless the walkthrough shows that it matters.

I left all of these because what comes next in the effort is your call.

### The PRs

- [#6039](https://github.com/scode/farhelm/pull/6039/changes): tests and pictures of the old layout, to compare against.
- [#6043](https://github.com/scode/farhelm/pull/6043/changes): works out the groups, their counts and their times, not
  shown yet.
- [#6045](https://github.com/scode/farhelm/pull/6045/changes): lets the conversation handle groups inside groups, not
  shown yet.
- [#6047](https://github.com/scode/farhelm/pull/6047/changes): turns it on, with the written rules, pictures, changelog
  and TODO.md updated.

### Checks

Run on this change (the tests through the test recorder):

- The desktop app's tests of the direct agent pane and of the terminals around it
  (`cargo nextest run -p farhelm-gui -E 'test(direct_agent::) + test(terminal::set::)'`): 866 passed, run
  `2e9d69ca-fac1-4c77-bc9f-4314b77a1f96`. This is the delivered version.
- The direct agent pane's tests on each earlier PR (`cargo nextest run -p farhelm-gui -E 'test(direct_agent::)'`): 690
  passed on #6039 (`c5caa713-7a5b-4d8b-9751-1b9b3e1a8cfa`), 709 on #6043 (`f2be7d87-9ce4-4718-8ec8-632d65a749e9`) and
  714 on #6045 (`73f2d618-8e49-4776-9015-1f0fb7b243d8`).
- The desktop app's image comparisons: a full capture for the baseline on #6039
  (`scripts/check-gui-goldens.py --update`, run `c4c5ea9d-24dc-4314-a81d-2178931ac953`), a comparison on #6045 that
  found no change (`scripts/check-gui-goldens.py`, run `7c671899-1999-4f8f-89ba-19bbdb92cbe8`, before its review's
  fixes, which a still picture can't show), and a full capture on #6047 (run `b16edb80-8105-4f55-b4ba-c8bb297490ea`),
  which changed 116 pictures, all of the direct agent pane and all intended. A full comparison of the delivered version
  passed (run `921cace5-9a75-4f7b-a620-de3620c396d8`).
- The live run and the speed measurement above, with throwaway code that isn't part of the PRs. They didn't go through
  the test recorder, so they have no run IDs.
- Source checks, all passed: `cargo fmt --all -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
  `dprint check` on the changed documents, `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format`,
  `scripts/spec-for check`, `scripts/todo-picker.py check` and `scripts/check-agents-md.py`.

Test runs that failed along the way came from unfinished work in this plan: tests written for the old layout, mistakes
in new tests, and bugs in this change that were fixed before review. None was a flaky test.

Reused: none from outside this plan.

Skipped:

- The rest of the desktop app's tests, because the change is limited to the direct agent pane.
- The helm, supervisor and web suites, because none of their code changed.
- Tests against a real Antigravity, because the plan excludes them. They spend paid turns, and nothing about how Farhelm
  talks to it changed.
- A run on a real Mac, because this change adds no code that only runs on a Mac.

### Review gate

- Code review of each PR (opus, high effort): nothing of high severity in any of them. #6039 had one medium and five low
  findings, #6043 two medium and five low, #6045 four low, #6047 two medium and two low. Two low ones on #6043 are left:
  the shared-ID limit above, and a request for a changelog entry about calls in those same old sessions, which seemed
  too narrow to announce. All others are fixed. The solid background behind the `↓ N new lines` button came after these
  reviews and was checked by tests and pictures only.
- Spec-compliance review: #6047 was reviewed on its own, and then all four PRs together by a fresh reviewer. Nothing
  needed your decision. They found three places where the new rule text was wrong. It promised `Turn complete` even when
  output was lost, and `1 unfinished` even after the agent is gone. It also said that cutting the history drops your
  choice to open or close a call, but Farhelm keeps that choice in case the agent reports the call again. The app
  already behaved correctly in all three, so I corrected the text, added a test for the last one, and checked it locally
  without another review.
- User-facing text review (Gemini 4 Neon, high effort): clean.

### Landing

#### What else landed

This plan landed alone. Two code changes reached main after the version it was built on, both for sessions with this
agent:

- While one of Farhelm's own approval dialogs is open, a permission request from the agent takes no answer
  (`approval-cards-cover-ask-bar`, #6044). It changes the same view as this plan, but not the same behavior. A waiting
  request is never part of the new row, so the two don't affect each other.
- When a message from the agent is damaged, Farhelm cancels later permission requests whose details may have been in it
  (`lost-tool-details`, #6035). That doesn't change the new row, but reviewing the two together turned up a gap with
  damaged messages, described under Leftover.

The rest were documents, among them a refresh of the docs pages (#6042). The rebase had one conflict, in the file that
records why the written product rules changed. Both sides had added an entry, and I kept both. No code conflicted.

#### The landing's review

One reviewer checked the rebased change against the specs, and another looked for bugs and for clashes with what had
reached main. Neither found anything that had to be fixed in the code. They worked by reading and ran no tests. I also
looked at the new pictures of the closed, open, divided and failed work, wide and narrow, and saw nothing wrong.

I made two small text fixes and checked them locally, without another review:

- The plan's note for the next docs refresh pointed to another note, which the refresh had deleted. I removed that
  sentence. The pages still describe the old layout, so the note itself is still needed.
- An older unreleased changelog entry promises a time for every turn. This plan's entry now says that an answer that
  took no work no longer shows one. I left the older entry as it is, because the two are edited together when the
  release notes are written.

The landing changed no text in the app, so no wording review was needed.

Two things in the executor's report are out of date. The two plans it recommends writing next are already written and in
the queue: the turn's time next to the working indicator (`direct-agent-pinned-turn-time`), and answering Antigravity's
questions in the pane (`direct-agent-antigravity-questions`). Its test runs were made before the rebase, and the ones
under Checks replace them.

#### Leftover

The landing found one gap. When a message from the agent is damaged, Farhelm usually shows a notice, though not every
time if it keeps happening. It doesn't treat the message as lost output, so what the report says about lost output
doesn't apply here. The row can then say something slightly wrong:

- If the damaged message was the one saying that a call had finished, and you send another prompt during the turn, the
  row can say `1 unfinished` for a call that did finish.
- If it was the turn's only answer, the pane can say `Turn complete` as if there had been none.

I left it because the choice is yours: accept it in the written rules, or have Farhelm treat a damaged message as lost
output. It needs no decision before you approve. I'd accept it: I expect it to be rare, though nobody has measured it,
and it only affects wording. Treating it as lost output would also remove turn times and `unfinished` counts that are
still right.

The executor's other open points still stand: your walkthrough on a Mac, the redraw cost of long conversations, and
grouping repeated subagent calls. The executor left them because what comes next in the effort is your call, and I left
them for the same reason. The limits it lists also stand, for the reasons it gives.

#### Checks

Checks run now, on Linux, on commit bb56e5f5, which is the rebased plan. The two text fixes came after these runs. They
touch only the changelog entry and the docs note, so I repeated only the checks of the changelog, `TODO.md` and the
specs.

- The desktop app's whole library suite, `cargo nextest run -p farhelm-gui --lib`; 5078 passed, and the 4 others are
  ignored by design (run 0a401372-3d92-464e-8fcd-0e648b8a3bef).
- The reference pictures, `python3 scripts/check-gui-goldens.py`; all matched the ones the plan published (run
  047d95c9-6bf3-4992-a3a4-e96029d4f64f).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py` with the
  isolated interpreter, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`
  and `dprint check` (Markdown formatting) on the documents this plan changes passed.

Reused: the executor's speed measurement, its live run of the example turn and its comparison with your mockup. They
were made before the rebase. Main has since changed the same view (#6044), but only how it handles a waiting permission
request while an approval dialog is open, which none of the three covered.

Skipped:

- The helm, supervisor, end-to-end and installer tests. The plan changes only how the desktop app draws the
  conversation.
- A test with the real Antigravity. The plan excludes it, and nothing about how Farhelm talks to it changed.
- A Mac. The plan adds nothing that runs only there. The walkthrough the executor recommends would cover it.
- On-demand CI. Landing does not require it.

## What this was about

Farhelm draws the conversation itself in Antigravity (Farhelm) sessions. Six findings from reviewing that chat view had
one theme: a key or click could act on something you had not seen. As far as is known, nobody has run into any of them.
You decided on 2026-12-24 that a press counts only for what it began on, that an answer has to be inside the window, and
that Farhelm withholds Allow when an older session lost output.

What could go wrong, and what happens now (the first point covers two findings, the key and the click):

- **`/clear` could empty a conversation you hadn't seen yet.** That happened when you pressed Enter on it, or clicked
  it, just as the session connected or reconnected. It also threw away the prompts waiting there. Now `/clear` runs only
  once the conversation has been on screen, without the "Reconnecting" card over it. Until then your draft and files
  stay, and after a key press a note says "Command not sent. The conversation was not on screen yet. Try again."
- **A late Allow could approve a different request.** Farhelm on the host can lose its connection to a running agent and
  pick it up again a moment later, while the app stays attached. No routine operation is known to cause that; it takes a
  fault, such as an agent connection that stops answering. If much of the agent's output was lost in between, a new
  request could get the number of the one still on your screen. An Allow already on its way for the old one then
  approved the new one. Now Farhelm refuses anything sent from a view that is older than such a reconnect. It also skips
  ahead in the numbers after lost output, so that they aren't used twice.
- **The arrow keys could stop reaching a permission request's answers.** Up stopped on an earlier message that had only
  files and no text. The editor then looked empty, but the arrows went on moving through the history. Up now skips such
  messages. The notes about messages that came back unsent no longer say that Up recalls one that had only files.
- **A key could give an answer whose button was outside the window.** That took a small window with a very wide sidebar.
  Now the whole button has to be inside the window. The first key press scrolls it into view, and a second one answers.
  A click on the visible strip of such a button does nothing, so with the mouse you scroll sideways or widen the window
  first.
- **After an update, a session from an older Farhelm could offer Allow with outdated details.** That took a loss of some
  of the agent's output before the update. Now the waiting request can only be refused, and a warning says why.

## Things you should know

- **Very long sessions lose Allow for a while after the update, even if they lost no output.** You chose that when this
  was planned: once a session has dropped its oldest history, Farhelm can't tell whether anything was lost. A request
  waiting during the update can then only be refused. Until the agent finishes its next answer, Farhelm also declines
  new requests by itself when they are about work the agent began before the update. Work that was running shows as
  cancelled, although the agent carries on with it. This happens once, and only to a session that keeps running while
  its host is updated from a version older than v0.48.0-rc.12.
- **Farhelm v0.47.0 and the v0.48.0 release candidates up to rc.6 recorded lost output only as an ordinary warning.**
  The plan didn't know that, and its rule would have missed the loss in exactly those sessions. Farhelm now recognizes
  that warning by its text. The rule has one more clause for it than the plan listed (R-AE47K). It only makes approvals
  stricter.
- **The window keeps its sideways position through a reconnect.** In a window too narrow for the sidebar and the
  session, it used to jump back to the left. This is a side effect of how the scrolling to an answer works, and I kept
  it because it seems better.
- **The note about `/clear` stays until you type, run a command or the agent exits.** The conversation usually appears
  together with the note. If the note went away with that, nobody could read it.
- **The warning about a declined request is softer.** It now says that some of the agent's output "may have been lost".
  It used to say that output was lost, which isn't certain for a session that only dropped its oldest history.
- **A click on `/clear` that comes too early does nothing and shows no note.** The menu stays open, so you can click
  again.
- **Your own prompts are not lost when Farhelm refuses them from an old view.** They come back to you as unsent, like
  any other refused prompt, and the refusal says "Farhelm reconnected to the agent before your view updated, so nothing
  was sent. Check what the session shows now and try again." Prompts that other agents send are not tied to a view and
  still arrive.
- **Taking back a queued prompt from such an old view does nothing, and no message says so.** The prompt stays in the
  queue and goes to the agent when its turn comes. Once the view has updated, you can take it back as usual. That is how
  it worked before, and the plan kept it.

### Rules that changed

None of these loosens anything. The first five were in the plan:

- `/clear` waits, by key or click, until the conversation has been on screen (R-51AQN, R-QHC43).
- Input from a view older than the last reconnect to the agent is refused with a message. Taking back a queued prompt
  from one has no effect either, but without a message (R-HCKBW). Request numbers skip ahead after lost output
  (R-2G0T3).
- Up leaves out messages without text, and the notes say so (R-F8PMQ, R-A70GF, R-1S9PD).
- An answer's button has to be inside the window, and a refused key scrolls to it (R-K1HWE).
- Sessions saved by an older version count as having lost output if their history shows it or can't rule it out
  (R-AE47K, R-2G0T3).

Three edits go further than the plan's wording, to keep the rules in step with what it decided:

- Sessions saved by the oldest versions count the ordinary warning as lost output, as described above (R-AE47K).
- The product rule on the editor's keys, and the chat view's rule on taking a prompt back with Escape, now say that a
  returned prompt's text goes to the history "if it has any" (R-ATSYP, R-DBDAA).
- The short versions of two rules now mention messages without text, as their long versions do (R-F8PMQ, R-A70GF).

## Open questions and possible follow-ups

There are no open questions. These are left over:

- **Questions an agent asks in a form can still be answered with a button that is partly outside the window.** It takes
  the same small window with a very wide sidebar. The plan covers only permission requests, and a form's answers approve
  nothing, so I left it. The scrolling added here could be reused. I recommend it only if someone runs into it.
- **A session that was already updated to v0.48.0-rc.12 is not covered by the fix for older sessions.** rc.12 saved it
  in a newer form, in which Farhelm records lost output directly, but it didn't notice a loss from before that update. A
  request about work from before the loss can therefore still offer Allow with outdated details. I left it because the
  plan covers only sessions saved in the older forms. It takes a session that lost output, went through the update to
  that release candidate and is still running without a Restart. I recommend leaving it.
- **The effort brief on commands in the chat view still lists the two `/clear` problems as open**
  (`efforts/direct-agent-slash-and-clear.md`). Only you change what a brief says about its direction and decisions, so I
  left it alone. I recommend marking both as fixed when you next edit it.
- **The docs pages don't mention that `/clear` waits, or that Up skips messages without text.** Code changes don't edit
  those pages, so this is for the next docs refresh. I left no note for it, since nothing on those pages is wrong.

## The PRs

- [#6168](https://github.com/scode/farhelm/pull/6168/changes): `/clear` from the keyboard waits until the conversation
  has been on screen.
- [#6169](https://github.com/scode/farhelm/pull/6169/changes): a click on `/clear` waits for the same.
- [#6170](https://github.com/scode/farhelm/pull/6170/changes): input from a view older than the last reconnect to the
  agent is refused, and request numbers skip ahead after lost output.
- [#6171](https://github.com/scode/farhelm/pull/6171/changes): Up skips messages without text, and the notes about
  unsent messages say what really came back.
- [#6172](https://github.com/scode/farhelm/pull/6172/changes): an answer's button has to be inside the window.
- [#6173](https://github.com/scode/farhelm/pull/6173/changes): no Allow after an older session lost output, or may have.

## Checks

The tests and the linter ran on a rented Linux machine, the tests through the repository's recorder.

- **The app's whole library test suite, on the final code:** all 5324 tests that ran passed, 19 more are benchmarks and
  picture tools that only run by hand (`c98b906b-ace3-473d-9743-6dc59054b75c`;
  `cargo nextest run -p farhelm-gui --lib`).
- **The supervisor's tests for these sessions and for attaching to them, on the final code:** all 528 passed
  (`8380f95f-d5b1-4035-9fbc-d7ca85edaeeb`; `cargo nextest run -p farhelm-supervisor`, filtered to them).
- **The linter over both, on the final code:** clean (`cargo clippy --all-targets -- -D warnings`).
- **The end-to-end tests of these sessions, just before the wording review:** all 34 passed
  (`a2611f41-1512-464f-a32f-526b3371ade2`; `cargo nextest run -p farhelm`, filtered to them). One of them skipped the
  part that needs the zsh shell, which that machine doesn't have. This work doesn't touch that part. After this run,
  only wording changed: messages, comments and one sentence of a rule.
- **The repository's own checks, locally:** rules (`scripts/spec-for check`), instructions, test delays, changelog
  fragments and formatting. All pass, except that the formatter names eight files that were already unformatted on main.

After the final test runs, only comments, one sentence of a rule and the triage archive changed, whose entries now link
to these PRs.

Two runs failed on the way, and both causes are fixed:

- `64c35be1-9f7e-4ebe-9736-c241bebf453c`: one test compares what Farhelm saves with a frozen example file. The request
  number saved after lost output is now different on purpose. The file stays as it is, and the test now expects exactly
  that difference. The format has not changed.
- `87a7bba7-ec02-4145-81a5-17759650176c`: the supervisor's tests didn't build, because a few lines of the last PR had
  been lost while I moved them.

Reused: none.

Skipped:

- **The app's reference screenshots:** none of them shows a changed note. The only change to the window's layout code is
  that Farhelm now knows how far the window is scrolled sideways, which draws the same until something scrolls.
- **Tests on a Mac:** this run had only Linux machines. Nothing here depends on the operating system.
- **The rest of the helm's and supervisor's tests:** the helm's code didn't change, and the supervisor's changed only
  for these sessions.

## Reviews

- **Code review:** one fresh reviewer per PR. The most important finding was the lost lines in the last PR, which also
  failed the build above. The others were smaller, such as a note about `/clear` that stayed after the agent had exited.
  All are fixed.
- **Rules review of each PR:** the first two were clean. The other four needed small corrections to rules or to the
  lists that say which rules a part of the code follows. All are in the PRs.
- **Rules review of the whole stack:** reviewed clean after those corrections. A few edits followed, among them the test
  that compares against the frozen example (the example itself is unchanged) and the wording below, and a second review
  of just those edits was clean too. From its optional notes I took one: a rule and three comments still said that
  messages without text go to the history. That fix changes only wording and was checked locally.
- **Review of the wording users see:** five suggestions. I took three as they were: the refusal quoted above, the count
  of messages with and without text, and one linking word. From the other two, both about warnings after lost output, I
  took the simpler words but not the capitals and shorter sentences, because the other warnings in these sessions are
  written the same way.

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

### Landing

#### What else landed

This plan landed first in its round. After it came `failed-restart-keeps-conversation` (#6140, #6154 and #6163), which
brings a chat session's history back after a failed Restart, and `deletes-spare-what-you-use` (#6164 to #6166), which
stops three kinds of delete from taking too much.

The first of these changes the same piece of code: the place where Farhelm on the host takes up an agent's conversation
again. This plan counts each time that happens there, so that Farhelm can refuse input from an older view. The other
plan notes there that Farhelm has caught up with the agent. I kept both, and reviewers of both plans checked the result.

Main had gained more since this plan was built. Pasted text loses hidden control characters (#6141), a settings flag is
refused among Claude's custom permission flags (#6142), and proxy passwords stay hidden in container errors (#6143).
Questions name what you would lose (#6144, #6145, #6146 and #6148), and approval cards and other shown text spell out
hidden characters and say how much they hide (#6150 to #6153). Farhelm warns when a Linux host may end your sessions at
logout (#6138 and #6155), and removed credentials stay removed (#6136, #6137, #6149, #6158 and #6159). The rest were
records of decisions, plans and review findings (#6161, #6162, #6167 and #6174). The reviewers found no place where one
of these upsets this plan. The rebase met no conflict in the plan's code.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no bug that has to be fixed and nothing that needs a decision from you.

I made two small corrections in the drafts for the release notes. One said that Farhelm "ignores" an answer from an old
view, but Farhelm refuses it with a message. The other said that every very long session loses Allow for a while after
the update. That holds only when Farhelm no longer has the point where the session was last restarted, or when some
output was lost since. The report has the same inaccuracy, under "Very long sessions lose Allow for a while after the
update". I took both from the reviewers' remarks. The three reviewers who later read all of the round's landing fixes
found both corrections right.

#### What changed in the report

- The report's test results are from before the rebase. The results below are from after it, with all three plans
  together.

#### Leftovers

From the landing's reviewers. I left all three alone:

- **When Farhelm refuses input from an old view, the message that says so may not appear.** The view is about to
  reconnect, and in about half of such cases it does that before the message gets through. Nothing wrong is approved,
  and a refused prompt still comes back as unsent. But a cancelled turn, a changed setting or a `/clear` then has no
  effect, and you aren't told, although the report says that a refusal comes with a message. This is new with this plan:
  before, Farhelm passed such input on to the agent. I left it because it takes the rare reconnect that this plan is
  about, the view shows the current state right after, and a fix would change how messages and reconnects are ordered.
- **A message that holds nothing but an invisible character can still stop the arrow keys,** the way a message with only
  files did. I left it because nobody writes such a message on purpose, and it was so before.
- **`/clear` counts the conversation as seen even when a very wide sidebar leaves only a strip of it inside the
  window.** I left it because the plan's rule asks only that the conversation was drawn without the "Reconnecting" card
  over it, and it was so before.

The four leftovers in the executor's report still stand, with the reasons given there: forms with a button partly
outside the window, sessions already updated to v0.48.0-rc.12, the effort brief that still lists the two `/clear`
problems, and the docs pages.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit 74b3acc8. Merging gives
the commits new ids on main, which has meanwhile gained planning documents, review findings and triage decisions. The
tests ran on three commits. Commit bdc51389 has all three plans without the landing's fixes. Commit 48c4bdc9 adds them:
two error messages, two reference pictures, the setup of some tests and two drafts for the release notes. Commit
74b3acc8 only takes a period out of an error message, and out of the test that expects it, and corrects a comment.

On the test worker (Linux on arm64):

- The unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`,
  twice:
  - on commit bdc51389, 5365 passed and one failed (run 657b7a8d-91e0-40ec-a18d-8b5b7f2e3232). The failure is the one
    about ready checkouts and test logs that the landing fixed in `deletes-spare-what-you-use`;
  - on commit 48c4bdc9, all 5366 passed, and the 15 others are ignored by design (run
    28ed6910-f7f4-49b3-ae43-7551d47e37b0).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` on commits bdc51389 and 48c4bdc9, and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` on commit bdc51389; all passed.
- On commit 74b3acc8, the unit tests around its last changes,
  `cargo nextest run --locked -p farhelm-helm -p farhelm-supervisor --lib -E 'test(/^(tensorlake|launch|spare_checkouts)::/)'`;
  298 passed (run c7c4e64a-4302-45ec-bd4f-0f53183f3d03).
  `cargo clippy --locked -p farhelm-helm -p farhelm-supervisor --all-targets -- -D warnings` passed too.
- These ran on commit bdc51389. They still count, because the landing's fixes don't touch what they cover:
  - the unit tests of the desktop app and of the terminal's data model,
    `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5391 passed, and the 19 others are ignored
    by design (run 2688a7c4-cf4f-4ddf-86b3-769998d62662);
  - the tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
    eff738ea-6554-49d0-ae89-212cdc602574);
  - 253 end-to-end tests of listings, agents' requests, new sessions, restarts, chat sessions, starting and stopping,
    duplicate hosts and checkouts,
    `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(agent_listing_real_stack|agent_relay|host_creates|host_restarts|host_relaunches|restart_with_resume|restart_under_concurrency|direct_agents|direct_viewer|session_lifecycle|structured_launches|merged_hosts|github_checkouts)::/)'`;
    all passed. One of them skipped the part that needs zsh (run 31fa1b36-22d3-40d4-a3ea-e832f4f4f259).

I also started one more run of the supervisor's tests on commit bdc51389 and stopped it, because the run on 48c4bdc9
replaced it.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update`, on commit bdc51389. Only the question
  for deleting a session in a sandbox had changed, in light and dark (run d4002957-633c-470a-9322-a4c35fbb9d68). I
  looked at both and published them.
- These passed on commit 74b3acc8, except the check of the desktop app's own lint rules (`check-gui-lints.py`), which
  ran on 48c4bdc9: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/test-gui-agent.py` and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the Markdown files that the plans change, except the archive of triage
  decisions, which fails on main too.

Skipped:

- Real Antigravity and Tensorlake accounts, because they cost money. The tests use stand-ins for both. For the chat
  sessions a real agent also can't be made to fail at a chosen moment.
- The real app, driven from outside. Unit tests cover the changed keys and clicks, and reference pictures the changed
  question.
- The three tests that install or uninstall a real Farhelm. They skipped themselves in both runs of the unit tests and
  count as passed there, because the built program wasn't where they look for it. The plans don't change installing or
  uninstalling.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.

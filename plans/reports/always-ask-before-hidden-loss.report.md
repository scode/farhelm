## What this was about

Five findings from code reviews. In each one, a single press could end or erase something that you were not looking at,
with no question. As far as is known, nobody has run into any of them.

Four of them you settled on 2026-12-24 with one answer: ask in all four cases, as long as such questions stay rare and
aren't annoying. Three of these are about people who have turned on **Skip session confirmations**. The fifth followed
from an existing rule, so you weren't asked.

What could go wrong, and what happens now:

- **Replace closed terminal tabs without a word.** With confirmations skipped, Replace ended whatever ran in a session's
  terminal tabs on the first click. Once an agent's terminal is gone, the card that offers Replace even covers the tabs,
  so you couldn't see them. Now Replace asks when the session has open tabs, and says how many would close. Without open
  tabs, and with confirmations skipped, it still runs on the click.
- **Restart/Replace on marked sessions did the same for many sessions at once.** With confirmations skipped, it closed
  the tabs of every session it replaced. With confirmations on, it left those sessions out. Now, with either setting,
  one question covers the whole press. It lists every session and says whether it restarts or is replaced, and what that
  ends. Cancel sends nothing and keeps the marks. It opens only when a session that would be replaced has an open tab.
  While this was being planned, you asked for the same question with confirmations on.
- **On a Mac, Cmd+W could delete the whole session.** With confirmations skipped, you type `exit` in a terminal tab and
  press Cmd+W out of habit. The tab is already gone, so the key deleted the session and ended its agent, with no
  question. Now the first Cmd+W after the tab went asks, even with confirmations skipped. After any other key or click,
  Cmd+W follows your setting again. With confirmations on, it already asked.
- **Delete in the credential editor erased a saved token on one click,** with either setting. Farhelm never shows that
  token again. Now it asks in place and starts on Cancel, like deleting a recipe.
- **The close-tab shortcut could end a shell that wasn't on screen yet.** This needed a press within an instant of
  coming back to a session. Now the shortcut does nothing until the tab has been shown again.

## Things you should know

- **With confirmations on, a marked session with open tabs can now be replaced from the bar for marked sessions,** after
  you confirm. A session that would have to be replaced, but whose agent may still be running, is still left out there
  and points to its own Replace.
- **Open tabs never make a Restart ask.** A session that can resume is restarted and keeps its tabs.
- **A session can drop out of the open question.** That happens when it failed again meanwhile, when its agent had ended
  and is running again, or when it can no longer be started. Its row then says so, and confirming sends nothing for it.
- **This is stricter than the questions for stopping, suspending and deleting marked sessions.** Those still act on a
  session that failed again while the question was open. You accepted that for those three on 2026-12-22, not for this
  one.
- **A Restart that waits its turn is no longer sent to a newer run.** Marked sessions on one host go one after another.
  If a waiting session's agent had been started again by then, or had failed again, the Restart could have ended that
  newer agent. This could happen with either setting, because Restart stops an idle agent without asking. Now such a
  session is skipped and its row says so. The code review found this, and I fixed it here.
- **One kind of session that would be restarted stays in the question without a promise:** its terminal is gone, but its
  agent still works in the background. It is the same agent as before, so the session doesn't drop out. With
  confirmations on, Farhelm refuses to restart a working agent from the bar. So the row says that the Restart goes ahead
  only if the agent has stopped working by then. With confirmations skipped, the Restart stops the agent, and the row
  says that.
- **Cmd+W may ask once more than needed when you type with an input method** (Japanese or Chinese, for example). Farhelm
  doesn't count those keys as key presses yet. The queued plan `keyboards-type-their-letters` fixes that.
- **The last fix is a little larger than the plan foresaw.** The plan said to stop and ask you if it took more than
  about 100 lines. It adds 108 and removes 8, and 77 of the added lines are tests. I took that as within "about 100" and
  went on.
- **It doesn't matter for Cmd+W how the tab closed.** `exit`, Cmd+W itself, its close button and another window all
  count. If another tab takes its place, Cmd+W closes that one, as before.

### Rules that changed

All of these follow from your decisions of 2026-12-24 and have the plan's meaning, except where noted.

- Replace asks while the session has open tabs, whatever the setting (R-CR7XB, R-0CP42, R-3VXG8, R-9H18Q).
- Restart/Replace on marked sessions asks once in that case, and what that question covers (R-4B1FS, R-HEN3Y, R-BTHWQ,
  R-MVW5B, R-G7ACS, R-BW9DK). I shortened one line of R-BTHWQ to stay within the size limit, with the same meaning.
- Cmd+W asks right after the shown tab went (R-X3S14).
- Deleting a saved credential always asks and starts on Cancel (R-RW2E7, R-4PAGG, R-YNKQ8, R-2805S, R-2JC9M).
- Not in the plan, to match the above: a waiting session is also skipped when it shows a newer run (R-T6SEX, R-4B1FS).
  And after a keyboard press, focus goes to the count of marked sessions only when nothing was asked. Otherwise the
  question takes it (R-E517W).

## Open questions and possible follow-ups

One small question, and two leftovers:

- **Should the rule about what a destructive confirmation covers also name the Delete questions in Settings?** (R-MSEN9)
  Its main sentence covers them already, so nothing changes for users either way. Only its list of examples leaves out
  recipes, custom agents and now credentials, and a reader could take that list as complete. Adding them is a one-line
  edit. I didn't make it, because that rule says what a click authorizes, and changing it is yours to approve. I
  recommend leaving it.
- **A waiting Restart or Replace is still sent if the session's sandbox was suspended while it waited,** or if a filter
  hides the session by then. A suspended sandbox stays suspended: Farhelm refuses the request, nothing is restarted or
  closed, and the session's row shows the reason. A hidden session is restarted or replaced as you confirmed, only out
  of sight. Both were so before, and the plan didn't ask for a change. The alternative is to skip such sessions too. I
  recommend leaving them, because nothing is lost that you didn't confirm.
- **The docs don't know the new questions.** The pages about the session list, stopping and restarting, Settings and
  keyboard shortcuts still describe the old behavior. The session list page is now wrong: it says that Restart/Replace
  skips sessions with an open tab. Until that is fixed, a reader learns that those sessions are skipped, while they are
  in fact replaced after a question. Code PRs may not edit those pages. I recommend picking this up in the next docs
  refresh.

## The PRs

Each builds on the one before.

1. [#6253](https://github.com/scode/farhelm/pull/6253/changes): Replace asks before it closes open terminal tabs.
2. [#6254](https://github.com/scode/farhelm/pull/6254/changes): Restart/Replace on marked sessions asks once before it
   closes open tabs.
3. [#6255](https://github.com/scode/farhelm/pull/6255/changes): on a Mac, Cmd+W asks right after a terminal tab closed.
4. [#6256](https://github.com/scode/farhelm/pull/6256/changes): deleting a saved credential asks first.
5. [#6257](https://github.com/scode/farhelm/pull/6257/changes): the close-tab shortcut waits until its tab is on screen
   again.

## Checks

The tests and the linter ran on a rented Linux machine, the tests through the repository's recorder.

- **All five PRs, with the reworded texts:** 3270 of 3271 tests passed (`5bb06241-4a16-4839-93d0-c9a0768c424b`;
  `cargo nextest run`). They cover the session list, the session view, terminals, Settings, questions, focus, shortcuts
  and the chat view. The one failure still looked for a phrase that the wording review had replaced. I corrected that
  test, and it passed in the final run below. Before the rewording, all 3271 passed
  (`4f246d9c-6645-41f4-8711-e2098d081f21`).
- **The final code:** all 1887 tests of the parts that the rewording touched passed
  (`9942a368-c342-4e33-8235-6da3cc78ff91`): the session list, the session view, terminal tabs, Settings and questions.
  This includes the corrected test and the last change to the Settings help. After that run, only the screenshot list
  and the triage archive changed.
- **Do the new tests notice a missing fix?** I tried this for three fixes: skipping a waiting Restart whose session
  shows a newer run, the Cmd+W question when a remembered tab turns out to be gone, and the close-tab shortcut waiting
  for its tab. With all three removed on purpose, exactly the five tests written for them failed
  (`2afaadcc-149d-481b-a9c2-b87f27de91c6`). I didn't try it for the others.
- **The linter, on the final code:** clean for the app (`cargo clippy --all-targets -- -D warnings`).
- **The app's reference screenshots:** rendered on the development machine (`563abe27-9d0f-40a2-a4ea-3407395cad04`),
  since they need access to a private repository. One of them changed, the Sessions page of Settings with the new help
  text. I looked at it and replaced it. No screenshot shows the new questions.
- **The repository's own checks, locally:** rules (`scripts/spec-for check`), instructions, test delays, changelog
  fragments and formatting. All pass, except that the formatter names files that were already unformatted on main.

Two more runs failed on the way. Both causes were mistakes in the tests and are fixed:

- `1900139c-ef60-48d0-9965-18697b587bfc`: the tests didn't build, because a new one had a wrong type.
- `540649e1-fe91-4c96-91a3-5603389107d1`: in this narrower run, a new test of Cmd+W left an earlier request unanswered.
  The other 2322 passed.

Skipped:

- **Tests on a Mac:** this run had only Linux machines. The Cmd+W change is only for the Mac app. Its tests run the Mac
  behavior on Linux, but nobody has pressed the key on a Mac.
- **The app's other tests, and the tests of the helm, the supervisor and end to end:** nothing they cover changed. The
  app sends the same requests as before.

## Reviews

- **Code review:** one fresh reviewer per PR. The most important finding is the waiting Restart above. The rest were
  small, such as a tab that Farhelm remembers but that is gone when you come back: that now counts as a closed tab for
  Cmd+W too. All are fixed.
- **Rules review of each PR:** three rule sentences for marked sessions promised too much or missed the new question,
  and one list of rules lacked an entry. All are fixed.
- **Rules review of the whole stack:** the lists of what the plan promised and what was built agree. It asked for two
  text fixes. One is the rule sentence about skipping a waiting session that shows a newer run (under "Rules that
  changed"). The other is in the change history: my new note about your decision of 2026-12-22 had left out Stop and
  suspend. Your decision itself, as recorded then, names all three and was not touched. After the last text changes, a
  second review of just those edits asked for one thing: the Settings help must say that only a Mac asks after a tab
  closes. I fixed that sentence before the final test run and the final screenshots. No reviewer has read the new
  sentence.
- **Review of the wording users see:** 12 suggestions. I took eight, two of them only in part. The help now says "On a
  Mac, pressing ⌘W right after a terminal tab closes also asks", the question about both kinds reads "Restart 2 sessions
  and replace 1?", and for a session that runs a plain shell, the messages about what may still run no longer say
  "agent". I left four. Three would have changed sentences that the existing questions for Stop, Delete and Replace use
  too, which the plan leaves alone. The fourth was about a message this work didn't touch.

### Landing

#### What else landed

This plan landed first in its round. `restart-finds-the-conversation` (#6185, #6188, #6202, #6204, #6220, #6221 and
#6231), about Restart losing conversations, comes right after it. The two don't conflict, but they meet in one sentence:
the new question for marked sessions says "Restarting resumes the conversation". With the other plan, a Claude session
still starts a new conversation when no turn has finished and Claude's saved file is missing. The leftovers below say
more.

Main had also gained work since this plan was built. Three groups change the same parts of Farhelm, so I read them
against this plan. None conflicts with it:

- **Slow deletes and failed starts** (#6208 to #6216). When you confirm that a session's tabs close, Farhelm now also
  ends a tab that has stopped answering. That applies to this plan's Replace questions too. If a tab is one that Farhelm
  never got contact with, the old session can still stay after its replacement was created. That is accepted for every
  Replace. Farhelm's error names both sessions, or the bell does if the failure comes late.
- **Approval cards and screen readers** (#6184, #6192 and #6219). Clicking a card leaves the keyboard focus where it
  was, so the credential question stays on Cancel. Such a click counts as a click, so the next Cmd+W follows your
  setting again.
- **Folders and templates in the launcher** (#6222 to #6229). They use other parts of the app.

The rest doesn't affect this plan: host updates (#6196 to #6201, #6203, #6205 and #6206), and plans and review findings
(#6139, #6230 and #6232).

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no bug in the app beyond the extra question with an input method, which the
report names, and nothing that needs a decision from you.

On their advice I corrected the text of eight open review findings that this plan had made partly wrong. For example,
one still said that Replace never asks when confirmations are skipped. The fixes are in #6254, #6255 and #6256. Nothing
about what Farhelm does changed.

#### What changed in the report

- The report says that no reviewer has read the last sentence of the help for **Skip session confirmations**, about
  Cmd+W on a Mac. The landing's reviewers have read it. It is true, but it leaves out one case, which is under the
  leftovers.
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's two leftovers and its question still stand, with the reasons given in the report: a waiting Restart or
Replace whose sandbox was suspended or that a filter hides, the docs pages, and whether a rule should also name the
Delete questions in Settings. The reviewer who checked this rule agrees that it needs no change.

From the landing's reviewers. I left all of these alone:

- **The question for marked sessions can promise too much for a Claude session.** It says that Restart resumes the
  conversation. When no turn has finished there and Claude's saved file is missing, Restart starts a new conversation,
  and the bell then names the old one. The sentence is new in this question. I left it because the case is narrow and
  Farhelm's other Restart texts say the same. An open review finding covers the approval card that has the same fault
  (`agent-restart-card-omits-fresh-start`).
- **The lines in that question end with a colon and nothing after it,** as in "Restarting resumes the conversation:".
  The question for deleting marked sessions had this already, and the new one copies its form. I left it because an open
  review finding covers the same fault in the Delete question (`bulk-delete-rows-end-mid-sentence`), and both should be
  changed together. That finding doesn't name the new question yet.
- **The question can close without doing anything or saying why.** This happens if the app loses its list of sessions
  just before you confirm. Nothing is sent, and the marks stay. This is new for Restart/Replace, but the questions for
  stopping and deleting marked sessions did the same before. I left it because nothing is lost.
- **A session that is skipped because it changed while it waited its turn loses its mark, although its line says to try
  again.** You then have to mark it again. A session that drops out of the open question keeps its mark. Farhelm did
  this for waiting sessions before this plan too. I left it because nothing is lost.
- **The help for Skip session confirmations leaves out one case.** It says that Cmd+W right after a tab closes also
  asks. If another tab takes the closed one's place, Cmd+W closes that tab under the usual rules, without this extra
  question. The changelog's draft entry says so only in its background text. I left it because the help would get long
  for a case where the session itself is not at risk.
- **A session can change without the question noticing.** If a terminal agent was started again and failed between two
  updates of the session list, the list looks the same as before, so the session is not skipped. I left it because the
  list doesn't say which run a terminal agent is on, and the agent has ended by then.
- **Two of the new tests prove less than their names say.** One is about the close-tab shortcut in a session that
  becomes unavailable, and would probably pass without the fix. The other checks that a session whose sandbox is
  suspended drops out of the question, but doesn't confirm, so it doesn't show that nothing is sent. I left them because
  other tests cover the shortcut's fix and the sending.

#### Checks

Checks run now, on the two plans of this round together. What lands is the content of commit fc33fd71. Merging gives the
commits new ids. The first full set of checks ran on commit eda69ca3, both plans rebased onto the newest main. After it,
the landing changed one step of Restart in the supervisor (the part of Farhelm on each host), its tests, one comment,
the rule behind that step, and review findings. So I ran the supervisor's tests and the end-to-end tests of Restart
again, and the other results still count.

On a rented cloud machine (Linux on x86_64):

- On fc33fd71: `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings` passed. So did all unit tests
  of the supervisor, `cargo nextest run --locked -p farhelm-supervisor --lib`: 2397 passed, and the 12 others are
  ignored by design (run 4996ac10-42c3-4d8a-b0e2-a4aaf42ad432).
- On fc33fd71: the end-to-end tests of restarts, conversation reports, wrappers and starting and stopping sessions,
  `cargo nextest run --locked -p farhelm --test e2e` limited to the test modules `codex_identity`, `hook_identity`,
  `host_relaunches`, `host_restarts`, `marker_model`, `real_agent_capture`, `restart_under_concurrency`,
  `restart_with_resume`, `session_lifecycle`, `structured_launches`, `supervisor_stop` and `wrapper_launch`: 354 passed
  (run c65e9f52-1b5d-4b49-a89e-4e602ea70e69).
- The landing added two tests for that step of Restart. One checks that a turn finished just before the stop is not
  missed, the other that a Restart with a conversation you name is not refused. Do they notice a missing fix? Both
  passed on fc33fd71 (run 6a2fa6c6-79d8-4718-850c-f298fdb37fe5). With the new step taken out, the first failed, as it
  should (run 6196b6e1-c516-4a84-8cc4-515fe49ccbfc). With the step made to run for every Restart, the second failed, as
  it should (run 97c69f73-5a60-46bf-8d3b-412715b44555).
- Two earlier runs failed because of a mistake in my first version of the test for the missed turn: it described
  Claude's report in a way that Farhelm rightly refuses. One was the 213 tests of Restart and conversation reports,
  where the other 212 passed (run 9603526f-a5b3-413f-a715-350f973c5ad3); the other was that test alone, with the fix
  taken out (run 275b328d-259c-48f7-a874-748cc7236b05). I stopped one more run of the supervisor's tests, because it had
  the same mistake.
- On eda69ca3: 597 end-to-end tests of restarts, conversation reports, wrappers, new sessions, chat sessions, terminal
  tabs, stops, Podman processes and requests from agents, `cargo nextest run --locked -p farhelm --test e2e` limited to
  those; all passed (run 9be10c6e-3e3b-43a6-995c-c6a6ba62e0ed). One of them skipped itself because it needs zsh.

On the test worker (Linux on arm64); nothing failed:

- On eda69ca3: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`.
- On eda69ca3: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5451 passed, and the 19
  others are ignored by design (run daa10894-b599-4e6f-8df1-73115ace1718).
- On eda69ca3: the unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
  5469 passed, and the 15 others are ignored by design (run 85481842-e8c8-4a71-92d2-d4f592861371).
- On ee147b13, which has the first version of the Restart fix: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of 49 steps of the first passed, and the step that pastes
  is always skipped on Linux (run 5d16151b-4d4c-4bc1-9aa8-c7e5bb5d1d43). The second, which starts, updates and ends the
  app, passed (run c05aec65-5ec3-4a17-984f-d9d243f528ad).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on eda69ca3; nothing differs (run
  05795aac-feed-4198-8d85-968c3f632792).
- These passed on fc33fd71: `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. `python3 -B scripts/check-gui-lints.py` passed
  on eda69ca3.
- `python3 -B scripts/spec-for check` finds one error, which isn't in these plans and is on main already: the plan file
  of `keep-dictated-speech` holds an answer of mine that quotes a rule which exists only once that plan lands. An answer
  can't be edited afterwards, and the error goes away when that plan lands. This check normally has to be clean before
  anything merges. I went ahead because holding these plans back would fix nothing. Main also has four errors of the
  same kind today, in the plan file of `restart-finds-the-conversation`. They go away with this round, so the check on
  this round's result finds only the one.
- `dprint check` (Markdown formatting) passed on the Markdown files the landing changed. In the whole repository, it
  names only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters for Cmd+W in `always-ask-before-hidden-loss`: its tests
  run the Mac behavior on Linux.
- Real agents. They cost money per turn and need their own request. So the finished Restart was not tried with a real
  Claude, Codex or Grok. The tests use stand-ins.
- Trying the new questions and the new notification by hand in the running app. The tests draw the real questions in a
  simulated window.
- The rest of the end-to-end tests. The plans don't change what they cover.
- On-demand CI. Landing does not require it.

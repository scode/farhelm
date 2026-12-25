## What this was about

Nine findings of the whole-codebase review, all about closing a terminal tab or about tabs next to a session in trouble.
On 2026-12-24 you decided five of them in triage, through four answers that each covered many findings: stray input is
ignored everywhere (the double press), a failed action always says so (the failure that ran out of the window and the
one that went with its tab), untrue messages and advice are corrected (the damaged record), and nothing of yours is left
running out of reach (the recovery card). The four marked below were recorded without asking you, because an existing
rule already required the behavior.

- Pressing a tab's close button twice left two copies of the question, and each had to be answered.
- The close question could stay open after its tab had gone (recorded without asking).
- The reason a close failed ran out of the window on one long line, and a screen reader could not read it (two findings;
  the second was recorded without asking).
- When a close failed and the tab left the tab strip anyway, the reason went with it. This is the usual way a close
  fails: the shell has ended, but Farhelm could not confirm that the programs it started have ended too. Farhelm keeps
  retrying that cleanup by itself, before and after this change.
- New terminal stayed available while a Replace waited for an answer about YOLO mode. Opening a tab then could make the
  confirmed Replace vanish without a word (recorded without asking).
- A tab whose saved record is damaged told the user to delete the session, and that Delete was refused too. By the time
  this plan ran, another plan (`deletes-finish-or-say-why`, #6213) had removed that advice. The message still did not
  say what was wrong, or that Delete would be refused as well.
- After Farhelm reconnected to an agent's terminal, the session list could take up to 30 seconds to show it (recorded
  without asking).
- When an agent's terminal was lost, the recovery card, which offers Restart and Replace, covered the whole session.
  Shell tabs that were still running could not be reached, although the card's Replace would end them.

## Things you should know

- **Two sentences of a rule you approved are different now** (R-W9PAV, on failed closes). The first promises less than
  you approved. The second admits a message where you approved silence. Both now match what the app does. I made these
  changes while building and did not stop for you, because neither changes your triage decision that a failed action
  always says so: the first follows from an existing rule (a lost connection gives no report on an action whose answer
  never came, R-2N7QS), and the second describes what the strip already showed. If you want either original promise,
  that is a follow-up.
  - The rule promised a notice for every failed close whose answer the window never got to show. If the window loses its
    connection while the close is on its way, you see only the usual notice about the lost connection. You are not told
    whether the close failed, or that something the shell started may still be running. The rule now states this
    exception.
  - The rule said that a close refused because the tab was already gone, or because Farhelm no longer knows its session
    or host, "is not reported". There is never a window notice for it. But if the window still lists the tab when the
    answer comes, "Close tab: ..." shows under the tab strip, as before, and the rule now says so.
- **Some rules changed that the plan did not list.** Two state what these fixes do: a second press on a tab's close
  button does nothing while its question is open (R-Z8SP5), and beside the recovery card New terminal's help gives the
  reason instead of the shortcut (R-C1C20). The rest ask for nothing new. One writes down what every question that hangs
  from a control already did: pressing that control again does not close the question (R-GQ2XD). One adds the two texts
  that screen readers can now read to the list of what the tests check (R-R6TZG). One says that Farhelm does not keep
  trying to reconnect to a tab whose record is damaged, or that a newer Farhelm started, which it did not do before
  either (R-NN9S9). Others only had their wording brought in line with the recovery card's new place.
- **Closing a tab.** A second press on the close button is ignored and the question stays open. The question goes away
  when its tab does, whether it was asked from the tab itself or from the list of all tabs. A failure wraps inside the
  pane, and a screen reader can read it. It can also read the notice for a tab beyond the 32 that a session can show.
  The change that closes a question with its tab is in code that the host, session and approval dialogs share. The code
  review found that it changes nothing for them.
- **A failure that outlives its tab** becomes a notice at the top of the window that stays until dismissed. It appears
  when the tab has gone, or the user has left the session, before the failure arrives or within 3.5 seconds after it. A
  failure that stayed readable under the strip for longer is not repeated.
- **New terminal** is refused, by button and by shortcut, whenever the session's other actions are: during a request, an
  open question of the session, or a change to its environment. A confirmed Replace that finds the session busy now says
  on the session that it was not started.
- **Tabs Farhelm has lost touch with**, for example after it restarted. Closing such a tab is refused, and the message
  says why. If the tab's saved record is damaged, the message now names the record, with its path, and says that Delete
  won't work either. For other such tabs the advice depends on the cause:
  - Where deleting the session normally ends the tab, the message says that it may. It used to promise it, but a damaged
    record of another tab in the session makes Delete refuse.
  - Where the tab's terminal does not answer, it says to try deleting the session while it's running. A tab started by a
    newer Farhelm than the one now running, as after going back a version, gets this advice too. It used to get none.
  - Where Farhelm cannot tell whose terminal it is, there is no advice, as before.

  The plan wanted "may end it" for all of these. That would have sent some users to a Delete that refuses. The message
  for a new tab that failed to open and could not be cleaned up now also says that Delete may end what is left, where it
  used to promise it.
- **Reconnecting.** The session list updates at once when an agent's terminal is back or is found gone. One exception:
  if the agent ended while Farhelm was away from its terminal, the list updates a moment later. Updating at once would
  show the ended session as running.
- **The recovery card** now takes only the place of the agent's own tab. The strip and the shell tabs keep working, and
  New terminal's help says that no shell tab can be opened until the session is running again. A shell on screen when
  the agent's terminal goes stays on screen. Without shell tabs the card stands alone, as before. Replace on the card
  still ends the shell tabs, and still asks first. Switching to a shell tab while that question is open closes it, and
  nothing is replaced.
- **Cmd+W on a Mac beside the card.** When the last shell tab goes and the card takes its place, a Cmd+W pressed before
  any other key or click asks before it deletes the session, even with Skip session confirmations on.
- **Sizes.** Four fixes are much larger than triage estimated. In added lines: the recovery card about 1,250 instead of
  200, the notice for a failed close about 600 instead of 90, the damaged record about 250 instead of 40, and the second
  press on the close button about 130 instead of 35. Roughly half of each is tests. None of the four had a limit. The
  four fixes with a limit of about 100 lines, tests included, came out between 78 and 102 added lines. These counts
  leave out the changelog, triage and review-queue records, so the PR pages show more.

## Open questions and possible follow-ups

- **A session with a damaged tab record still can't be closed or deleted from the app.** The message now says so, but
  the only way out is to repair or remove the record by hand. The plan left a repair out on purpose: Farhelm has none,
  and removing the record could leave a shell running that nothing tracks. The review queue already has an item about
  one likely cause, a power loss just after a tab is opened, with a proposed fix
  (`power-loss-makes-session-undeletable.md`). Nothing new needs to be filed.
- **The message for a tab that does not answer still doesn't say that waiting may help.** Farhelm keeps trying, and
  often has the tab back within a minute, but the message only suggests deleting the session. This was so before this
  plan and is not one of its findings, so I left it. The review queue already has it
  (`unreadable-tab-close-advises-session-delete.md`).
- **The two changed sentences on failed closes** ("Things you should know", first item). I recommend keeping both. Going
  back to either original promise would be new work, which I left out because the changed sentences describe what the
  app does under rules you already have.

## The PRs

- [#6337](https://github.com/scode/farhelm/pull/6337/changes): pressing a tab's close button twice asks once.
- [#6338](https://github.com/scode/farhelm/pull/6338/changes): the close question goes when its tab goes.
- [#6339](https://github.com/scode/farhelm/pull/6339/changes): a failed close wraps, and screen readers can read it.
- [#6340](https://github.com/scode/farhelm/pull/6340/changes): a failed close whose tab has gone is reported as a
  notice.
- [#6341](https://github.com/scode/farhelm/pull/6341/changes): New terminal is refused while a YOLO question is open.
- [#6342](https://github.com/scode/farhelm/pull/6342/changes): closing a tab with a damaged record names the record and
  says that Delete is refused too.
- [#6343](https://github.com/scode/farhelm/pull/6343/changes): the session list updates once an agent's terminal
  reconnects.
- [#6344](https://github.com/scode/farhelm/pull/6344/changes): shell tabs stay usable beside the recovery card.

## Checks

Run on a rented Linux machine:

- `cargo clippy --locked --all-targets -- -D warnings` for the three crates touched (app, supervisor, command line):
  clean on the final code.
- `cargo nextest run --locked -p farhelm-gui` on the app's final code, for the session list, terminal, session view,
  host, approval and dialog tests: 2181 of 2181 passed (run `3d3010a5-9604-4a8b-8dbf-a741237b4181`).
- `cargo nextest run --locked -p farhelm-supervisor -p farhelm` on the final code, for terminal hosts, shell tabs,
  reconnecting and list updates, end to end ones included: 143 of 143 passed (run
  `1add2dc1-3f33-48d1-a6ce-8d9cd408c200`).
- An earlier, wider run of the app's tests, which adds notices, attachments, chat and dictation: 2614 of 2614 passed
  (run `453e9049-2d2d-42f0-ae74-7ac31fadf9cf`). Since then only message texts, comments, rule texts and one test
  changed, so I didn't repeat those groups.

Run on the machine this plan ran on: `scripts/check-gui-goldens.py`, the app's full screenshot comparison, passed with
no picture changed (run `8ad2de6a-9d6c-4821-af75-4308976218ab`). It ran before the last changes to message texts, none
of which is in a picture. Formatting, the changelog format and the check on waits in tests passed. The check of the rule
files reported one error, which is not from this plan: on the version of main these PRs are built on, the plan
`keep-dictated-speech` cites a rule that did not exist yet (R-3J7J9). That plan has landed since and added the rule, so
the error should go when these PRs are rebased.

Earlier runs failed on lints, on mistakes in this work's own tests, on two tests that expected a message's old words,
and on one real bug in the recovery card fix: a shell tab beside the card did not connect until it was chosen again. All
were fixed.

Skipped:

- **Anything on a real Mac**, because none was available to this run. The Mac's Cmd+W is tested on Linux with the Mac's
  shortcuts switched on.
- **A real screen reader.** The tests check what the app hands to one, not what it reads aloud.
- **The rest of the test suite**, because these changes don't reach what it checks, apart from the shared dialog code,
  which the host, approval and dialog tests above cover.

## The review gate's outcome

- **Code review:** each PR had one review by a fresh Opus agent at high effort. Every finding was fixed in its own PR.
  The most serious was on the recovery card (#6344): when the last shell tab and the agent's terminal went in the same
  update, the next Cmd+W could delete the session without asking.
- **Rules review, PR by PR:** all eight were reviewed. #6338 was clean. #6343 was clean too, but I added a test to it
  afterwards, so it was reviewed again, as were #6337, #6340, #6341 and #6342 after their fixes. What those second
  reviews found was wording, which I corrected without a third. #6339 only had a test fixed, which the review of the
  whole stack covers. The finding that mattered was on #6342: I had left out the advice for a tab started by a newer
  Farhelm, which your plan asked for. It is in now, with a test. #6344 had one full review, and its findings were
  wording too.
- **Rules review of the whole stack:** reviewed clean, final rule texts included. It found nothing that had to stop for
  your approval, the two changed sentences above included. A shorter review of the wording and test changes made after
  it was clean too. After that I changed only one more message (the one for a new tab that failed to open) and some test
  comments, and did not have them reviewed again.
- **Review of the texts users read** (Gemini 4 Neon): seven wording fixes, all taken.

### Landing

#### What else landed

Seven plans landed together in this round. `approval-cards-tell-everything` (#6280, #6291, #6300, #6306, #6319 and
#6321) and `bulk-actions-cover-what-you-see` (#6308 to #6315, #6317 and #6318) came before this one.
`templates-apply-what-they-show` (#6292 to #6299), `agents-start-behind-wrappers` (#6358 to #6367),
`status-follows-the-agent` (#6372 to #6375 and #6377 to #6383) and `checkout-spares-never-block` (#6326 to #6332) come
after it.

`bulk-actions-cover-what-you-see` meets this plan. It also makes a confirmed action say so when the session is busy. I
kept its version, which covers every action, and the tests of both plans.

Main had also gained work since this plan was built, and I read it against this plan. One part mattered a lot:

- **Dictation** (#6180, #6187, #6217 and #6244). Main now keeps what you said when a recording is cut short. This plan
  was built before that, and threw the recording away when the recovery card took the agent's place. I merged the two by
  hand in #6344: the recording is kept, and its notice says that it stopped because the agent ended.

Smaller meetings, merged with both sides kept:

- **Notices at the top of the window** (files sent, downloaded and dropped (#6281 to #6290) and export and import of
  settings (#6260 to #6267)). The notice for a failed close stands beside main's new ones (#6340).
- **What happens to a session's terminals when you open another one** (the files work, and conversation history (#6258,
  #6259, #6268, #6273, #6274 and #6277)). Main had rewritten that code, and this plan's card uses the new form (#6340
  and #6344).

The rest doesn't conflict with this plan: the chat view and its messages (#6246, #6248, #6252, #6269, #6271, #6275,
#6278 and #6279), permission requests of Antigravity (Farhelm) sessions (#6247, #6249 to #6251, #6270, #6272 and #6276),
containers (#6234 to #6243, and #6307), the template editor (#6302 to #6305), sandbox setup (#6190, #6194, #6207, #6218,
#6233 and #6245) and a record of a flaky test (#6385). All else was bookkeeping of plans.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. Nothing needs a decision from you. They found two bugs where this plan meets main's
dictation. I fixed both, each with a new test that fails without the fix (#6344):

- **A Send button that sent nothing.** When the session of a kept recording is gone, for example deleted, a notice
  offers to send the recording to the session you have open. If that session showed the recovery card beside shell tabs,
  the button could still be enabled though there was no agent to send to. Pressing it only took you to the card, without
  a reason. The recording was kept. The button is now disabled in that case, and its help says to open a session with a
  running agent.
- **A wrong reason, much later.** If the connection broke while you dictated, you moved to a shell tab, and then the
  recovery card came, the notice's reason could still change from "disconnected" to "suspended" when you suspended that
  host later. It now stays.

I added a third test, for a recording that the card cuts short beside shell tabs, and made these small corrections:

- The rule about when the session list updates at once left out the exception that the report describes under
  "Reconnecting" (#6343).
- Two changelog entries claimed too much. The one about a failed close now says that the notice comes if you leave
  before you could read the reason. The one about damaged records now describes the change since the last stable release
  (#6340 and #6342).
- One open review finding quoted the old message (#6342). It stays open.
- A check that did nothing any more is gone, and two comments are right again (#6341 and #6344).

Four more reviewers then read the fixes of the whole round without having seen the first reviews. They found no bug in
the code and no broken rule. After that, only wording changed in this plan: the description of #6341 no longer claims
something that another plan now does.

No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- **The recovery card and dictation.** The report doesn't mention it. As described above, a recording that the card cuts
  short is kept.
- "A confirmed Replace that finds the session busy now says on the session that it was not started": that is still so,
  but the code for it now comes from `bulk-actions-cover-what-you-see`. This plan adds a test, and refuses New terminal
  meanwhile.
- The report says that the rules check has one error, about a rule from dictation. That is gone: the check reports no
  errors.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report.

From the landing's reviewers. I left all of these alone:

- **The Agent tab's help beside the recovery card** still says "Show the session's agent terminal", though a click shows
  the card. It is new with this plan. I left it because the click does what one expects, and new words on screen need a
  wording review of their own.
- **"Restart it first if it has ended" can't always be followed.** The refusal for a tab that doesn't answer says so
  also in a session that has no Restart, such as a plain shell. Main had this advice already, and this plan shows it in
  more cases. I left it for the same reason.
- **No advice for a tab whose terminal answers badly while you close it.** Delete could end it, but the message doesn't
  say so. It takes an unlucky moment, was so before, and the rule allows it (R-06A3M).

#### Checks

Checks run now, on the seven plans of this round together. What lands is the content of commit 1959c969. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe. The lints and
unit tests ran with all of them, on commit b0ec903a. After that only these changed: the index of the review findings,
two of the findings, two changelog entries, a comment, and one test of the real app. So those results still count.

On the test worker (Linux on arm64):

- On b0ec903a: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On b0ec903a: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5744 passed, and the 19
  others are ignored by design (run f2445cf4-c4ba-42f2-b0cd-85e412b41bf2).
- On b0ec903a: the unit tests of the helm, the supervisor (the part of Farhelm on each host), the `farhelm` command and
  the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5925 passed, and the 15 others are ignored by design (run 30e51b9f-54b9-4581-81b9-0e629397392f).
- The first try of these, with the fixes still in progress, failed in the first lint because of two unused imports,
  which I removed. The unit tests passed in that try too: 5740 of the app (run ebef9e19-128a-400e-a8e6-d7cf59783ef6) and
  5924 others (run 95cb2898-04f1-4b5f-98c2-20f4a81383b7).
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit c2b9d779,
  which has the app's final code. The second, which starts, updates and ends the app, passed (run
  b74d5649-a020-4dfe-ae7a-5cbf6f349bb6). Of the first, 47 of 49 steps passed, the step that pastes is always skipped on
  Linux, and one failed (run d3d8df34-c9ff-407c-8378-7d40079af935). That is the step about the list's order, which the
  notes of `status-follows-the-agent` explain. With the step corrected, on 1959c969, 48 of 49 steps passed, all but the
  one that pastes (run 99f6d508-4cf5-4531-b14d-12db22cd01e2).

On a rented cloud machine (Linux on x86_64):

- On commit 699923bd, before the fixes: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 660 passed, and the 114
  others are ignored by design or left out by that selection (run 931ae0c7-e110-44a6-a485-f9a6312eafea). One of the 660
  checked nothing, because it needs zsh and the machine had none. I didn't repeat them after the fixes, which change the
  desktop app and how one kind of session dates its activity. The unit tests above cover both.
- On b0ec903a: the test that builds a real container image and runs containers with a real Podman,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`; it passed (run
  679a3969-bbd0-4ef7-a6ae-66cbdd8386dc). So did the helm's 12 tests about forgetting a host (run
  759aa804-9393-40ac-8a25-c87a7f2858f1).
- With all the fixes: the five new tests of the landing and one older test beside them passed (run
  f1437e70-4d77-44aa-91c9-adab8b3c8f0b). Then I took out each fix by itself, and the test for it failed as it should:
  the age after lost output (run 35b55256-b2f5-4577-a2ed-49bd48e5570d), the banner about permissions (run
  274dff36-1604-46a1-99ce-bf43def3feae), the reason in a kept recording's notice (run
  ae5f1e99-b7d1-427b-b7c4-2f3e96b7ff98), and Send beside the recovery card (run 99b8a31e-6a75-4bd9-9b72-7f695bf85f4f).
  The fifth new test covers a case that already worked.
- While I fitted the plans to main, a compile check failed on a test that used a state main had dropped. I fixed the
  test.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on c2b9d779; nothing differs from the plans' own
  new pictures (run 41cfb169-3129-4adc-8970-adfce33f5440).
- These passed on 1959c969: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) names only `TRIAGE_OUTCOMES_ARCHIVE.md` among the changed files, which fails on
  main too.

Skipped:

- Anything on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real `sudo`, a real memory shortage and a real sleeping computer, for the plans about them. Tests imitate these.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- On-demand CI. Landing does not require it.

## What this was about

Eleven findings in the review queue about the texts, cards and questions around a session, and about a few presses and
keys in the sidebar. In each, the app said something untrue, dropped what you did without a word, or did something other
than what the control showed. You decided on 2026-12-24 to fix them. All eleven are done.

**A question or an answer that got lost**

- **Stop.** You press Stop on a session's row, and the question can open in the middle of the window. If a filter hid
  the row before you confirmed, confirming closed the question and sent nothing, and the agent ran on. The Stop is now
  sent. If Farhelm can't send it, that question stays open and says why.
- **Replace without approvals.** Some hosts ask before a session starts without approvals. After Replace on a session's
  row, that question sits on the row and holds back every other action of the session. If a filter hid the row, its
  group was collapsed or Hosts was opened, the question was gone from the screen and the open session's buttons stayed
  unavailable. It now moves to the top of the open session, or onto its recovery card (the card shown when a session was
  interrupted or its terminal is gone), and back to the row afterwards. If the keyboard is on one of its answers, it
  stays there, so an Enter meant for Cancel can't reach the agent.
- **Suspend.** When Stop and suspend stops a session but its sandbox or container keeps running, the row offers Suspend
  beside the message. The recovery card showed the message without the button. It now has the button.

**Texts that were untrue or unhelpful**

- After a failed deletion of a session's sandbox or container, the card over the session named a Retry button that isn't
  there. It now says to open Hosts to retry. Its heading said that the host was being deleted. It now says "Session
  unavailable — delete failed".
- The hint about conversation tracking sounded as if something had broken. It now says that tracking isn't turned on for
  this session, and the help of "Don't show again" says that it also hides the session launcher's setup prompt for that
  agent, and that you can turn both back on in Settings.
- Hovering over a host on the navigation rail now shows its connection state beside a waiting sign-in, for example
  "Connected; waiting for sign-in".
- If a host with a newer Farhelm reported a version with right-to-left letters, the words of its hover help could appear
  out of order. They now stay in order, on the navigation rail and in Hosts.

**Presses and keys in the sidebar**

- While a Restart waited for its host, the spinner on the session's row stood still, as if Farhelm had hung. It now
  turns.
- In Rename and New group, a long text below the name, such as the reason for a refusal, could not be scrolled from the
  keyboard. Tab now reaches it, and the arrow and page keys scroll it.
- Holding Escape a little too long while cancelling a drag no longer clears the marked sessions.
- The button that expands or collapses the navigation rail could do the opposite of its label, right after an earlier
  choice could not be saved or on a quick second press. It now does what the label said.

## Things you should know

- **A returning question can move the list.** If the keyboard is on one of the question's answers when its row comes
  back, the list scrolls so that the row is in view. It may scroll although the row would have been visible anyway,
  because right after such a change the list knows the heights of its rows only roughly. Without the keyboard in the
  question, the list stays where it is.
- **The recovery card can now scroll.** In a small window it was too short for the question about approvals: the last
  two answers were below its edge, and Enter on one of them would still have worked, unseen. This was already so when
  you pressed Replace on the card itself. The card now scrolls to the answer that has the keyboard, and by mouse wheel
  and page keys. When everything fits, it looks as before.
- **The screenshots caught a fault that the tests had missed.** When a question returns to its row, the list scrolls to
  it. My first version cut off the last answer if the row was taller than the list. It is fixed, and has a test now.
  Going through such a row with Tab now also scrolls each control into view.
- **Three findings leave a shorter item in the review queue.** They had gained later notes that you have not triaged, so
  I removed what is fixed and kept these:
  - The tracking hint doesn't say that setup helps only sessions started afterwards. Its × says that it hides the hint
    for this session, but the hint returns when Farhelm is reopened.
  - Hosts and the list of hosts that need attention still say only "Waiting for sign-in" for a connected host.
  - While a question about approvals is open, the session's unavailable buttons say to wait for an action, though only
    an answer frees them. The question can also be on a row that is scrolled out of view, and a Replace of several
    sessions can leave several questions open.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **One card still names a Retry button it doesn't have.** If a sandbox or container that is a host of its own can't be
  deleted, the card over a session there still says "Choose Retry to try deleting it again". Retry is in Hosts. This
  plan fixed the sentence only for a session's own sandbox or container, as the finding described it. For the other case
  only the heading changed. An item in the review queue (`session-card-names-absent-controls`), not triaged yet, covers
  all such sentences on this card and proposes one button to Hosts, so I left the rest to it and noted this case there.
- **Stop and suspend can still close without a visible reason.** Its question can also open in the middle of the window.
  If another request for the session is running when you confirm, the question closes, and the reason is only on the
  session's row and, if that session is open, at its top or on its card. If the row is hidden and another session is
  open, you don't see it. The finding was about the plain Stop, so I left this as outside the plan. It would need the
  same change. It is not in the review queue or in TODO.md, so it needs a follow-up from you if you want it fixed.
- **The card can briefly show the Suspend message without the button.** That happens when the session has already left
  the list while its card is still up. The button needs the session's entry, so there is nothing to act on. I see
  nothing to do here.

## The PRs

- [#6600](https://github.com/scode/farhelm/pull/6600/changes): the failed-deletion card and the tracking hint.
- [#6601](https://github.com/scode/farhelm/pull/6601/changes): the version in a host's hover help.
- [#6602](https://github.com/scode/farhelm/pull/6602/changes): five small sidebar fixes, namely Rename's text, the
  spinner, the held Escape, the navigation rail's button, and the sign-in words.
- [#6603](https://github.com/scode/farhelm/pull/6603/changes): Suspend on the recovery card.
- [#6604](https://github.com/scode/farhelm/pull/6604/changes): a confirmed Stop is sent, or says why not.
- [#6605](https://github.com/scode/farhelm/pull/6605/changes): the question about approvals follows the open session.

## Checks run, reused and skipped

This plan ran in two sittings. The first built the six PRs and stopped at the wording review. The second moved them onto
the `main` of 2026-12-25, applied the wording findings, and ran these on the result:

- All tests of the desktop app (`cargo nextest run --locked -p farhelm-gui`, on a remote worker): 5931 passed (recorder
  run `49730181-ee0a-4bf5-9e89-03bd9903a765`). 19 are left out of such runs on purpose, mostly benchmarks and the
  pictures below. After it, only the line breaks of one review queue item changed.
- All reference pictures, compared in full: all match (recorder run `0b9187f0-ad1f-4a37-a97b-231e209e4d3c`).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`, `scripts/spec-for check` and the changelog check:
  passed.

Reused from the first sitting. The behavior they cover did not change since; in the code of the Stop question and of the
failed-deletion card, only the words did, and the full run above covers those:

- For the fixes of behavior, I broke the code on purpose and saw the named tests fail. The run ids are in the plan's
  working log (`plan/session-pane-cards-offer-help`).
- The tracking hint's two pictures are the only ones this plan changes (recorder run
  `d22ff5db-b51e-45d1-a5bf-aef1099178d4`). I looked at them and published them.

Runs that failed without a deliberate break, all corrected since:

- `530dcc3e`, `07af0db6`: one wrong expectation each in a new test.
- `0910f521`: four tests. One showed a real fault, that a question returning to a far row lost the keyboard focus. Three
  were mistakes in the new tests.
- `ae647d15`: did not compile.
- `6be13e75`, `0e3debe7`: the tests did not compile after the move onto the newer `main`, which had added a field that
  one new test did not set.
- `99b5e45e`: my check whether the question fits the recovery card in the smallest window. It didn't, and the card
  scrolls now.

Skipped: the tests of the helm, the supervisor and the installer, because only the desktop app changed.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): two must-fix findings, one in #6600 and one in
  #6605, both fixed. Everything else is fixed too, apart from the point about Stop and suspend above and two minor
  suggestions, below. The later scrolling changes in #6605 had two more reviews. They found four things worth fixing,
  and all four are fixed. One was the recovery card: I had measured that the question didn't fit it (run `99b5e45e`) and
  meant to leave that for later, and the review showed that Enter could then act unseen. I left out two of their smaller
  suggestions about this scrolling, which the reviewer called optional: one needs a very short window together with
  exact timing, the other several messages open above the list at once. I did not repeat the code review after the move
  onto the newer `main`. The conflicts were in docs, lists and imports, and one new test needed a field that `main` had
  added. The only new code is what the wording review led to: separate words for the Stop question and the row's note,
  and the heading of the card after a failed deletion. Tests cover both.
- **Spec-compliance review:** the five PRs that edit a rule file and then the whole stack. Small corrections came out of
  the reviews of single PRs. The whole stack was reviewed clean in all three parts. The scrolling changes that came
  after it had two more reviews. These led to one correction: the rule about cards that hold the keyboard focus said
  that the recovery card doesn't scroll (`R-Q56DY`). It now says that when such a card can be taller than its space, the
  area around it scrolls, also with the page keys, Home and End. This rule is about how the app is built, not what it
  promises, and the plan had not listed it, so you have not seen this wording yet. The last review found nothing else to
  fix. I did not repeat it after the move onto the newer `main`: of the rules that `main` had changed since, the plan
  touches on one, about answers that can fail (`R-GYPW2`), and what was added there is about removing a sandbox. The
  wording changes were checked locally against the same rules. Four rules have the wording you approved on 2026-12-24:
  where the question about approvals shows (`R-1QBY8`), where Suspend shows (`R-CCZG5`), which host a confirmed Stop
  checks (`R-M9ES0`), and when a replaced session counts as gone (`R-WCVME`). Six more changed as the plan listed them,
  because they follow from your decisions: the Tab order in Rename (`R-SA17S`, `R-XTJN0`), a held Escape after a drag
  (`R-7PYY6`), Suspend in the open session (`R-VFSWX`), where a Replace's question asks (`R-E517W`), and what the
  confirmed Replace reads (`R-GR8HA`).
- **The review of on-screen wording** ran at the request of the agent that lands the plans, on a machine where the
  reviewing tool was signed in. The reviewer was Gemini Neon at high effort, over all six PRs as they stood then. It had
  eight findings. That agent decided on your behalf which to take, and I applied its decision:
  - Taken: the help of the tracking hint's "Don't show again", and the heading of the card after a failed deletion (both
    under "Texts" above).
  - Taken, partly in shorter words than proposed: five texts of the Stop question that stays open. Four now say that the
    session wasn't stopped, for example "This session wasn't stopped. Close this dialog and use Stop and suspend
    instead." The fifth, for a sandbox or container that is being deleted, only gained its final period. The note on the
    session's row and the hover help keep their words.
  - Not taken: new words for the tracking hint itself. This plan had settled both sentences, and they are true.
  - Four changelog drafts now use the settled names, such as "navigation rail" and "setup prompt".

  The review was not run again, because these changes came from it.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole`
  (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to #6599).
- After it: `menus-and-help-stay-clear` (#6582 to #6589); `tests-direct-agent` (#6620 to #6623);
  `rules-terminal-and-agents` (#6606 to #6619); `rules-hosts-and-app` (#6624 to #6637); `rules-sessions-and-launching`
  (#6638 to #6647); `trash-counts-and-warnings` (#6671 to #6674 and #6681); `rules-reach-their-code` (#6691 to #6695).

Three of the other plans meet this one:

- `launcher-environments-explain` lets a key answer a question in a scrolling dialog only when its whole button is in
  view. That now also holds for the question about approvals on the recovery card. This plan's card already scrolls to
  the answer that has the keyboard, so the two fit.
- `trash-counts-and-warnings` changes when a scrolling text keeps the focus. It doesn't change this card.
- `rules-sessions-and-launching` describes what happens to a tab opened during such a question; see its note.

Main had gained most of the round before this one (#6474 to #6545, with gaps). I joined some comments and one rule by
hand (#6602). While I checked the round, main also gained #6706 and #6709, which record reviews, TODO entries and
opinions of the product council, and #6708, which corrects the words of one refusal about configuration imports. The
rest that main gained is a change for dictation apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found no broken rule and no bug that this plan brought. Nothing needs a decision from you.

I corrected one comment, which said that a question doesn't offer Stop and suspend although for a container it does
(#6604). Three fresh reviewers then read all the corrections that the landing made after the first reviews. They had
nothing to add here. No new words appear on screen because of the landing, so the wording review was not repeated.

#### What changed in the report

- "Of the rules that `main` had changed since, the plan touches on one" was true of the executor's own move. Main and
  this round have changed more of them since. The reviewers found no conflict.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. One is still recorded nowhere else: **Stop
and suspend can close without a visible reason** when another request for the session is running. The landing's three
reviewers looked at it, by reading the code or the report. It was so before this plan. It needs a follow-up from you if
you want it fixed.

From the landing's reviewers. I left it alone, because nothing wrong is sent and it needs three things at once:

- **A Stop can give the less helpful of two reasons.** A filter hides the session's row, its sandbox is being deleted,
  and another request is running. The question then says that another operation was in progress and to try again, and
  doesn't name the deletion.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 97ee7bdf, on top of
what main gained while I checked: #6706, #6708, #6709 and bookkeeping of plans. None of the runs below includes those.
#6708 changes only the words of one refusal and its release entry, in files that this round doesn't touch, and no test
of this round quotes that refusal. Merging gives the commits new ids. "The fixes" below are the landing's own, made
after the first reviews. The notes of these plans describe them. One changes what the app does: which addresses in the
terminal are links. The others change comments, tests, the text of rules and a release entry.

On the test worker (Linux on arm64):

- On commit 97ee7bdf: the tests of the terminal's text model, which decides what is a link,
  `cargo nextest run --locked -p farhelm-grid-model`; 146 of 146 passed (run 637bdbdd-33d7-4e9e-97b9-5a5afe043dc3).
- With two deliberate mistakes in the code for links, the test of long addresses fails, as it should (runs
  3d98059c-7906-46dc-9b0e-85c280919ad9 and 3b6d55fd-c655-4e52-a670-2d9931561665). Without them it passes (run
  3cf6c1b8-050f-4e43-b61f-ef664f92f0b8).
- On commit 47c68c16, which differs from 97ee7bdf only in one rule, one comment, that test and a release entry: all unit
  tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6130 passed, and the 19 others are
  ignored by design (run 013cdbc8-bc8f-41b2-9c54-97d67a5c85d1).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 520ba46e,
  before the fixes. Of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  685bef50-75a9-4ad2-b864-46ef9cbc7436). Every step of the second passed (run 008b01e3-709c-48aa-b35e-154db50634a0).
  Neither has a step about links.

On a rented cloud machine (Linux on x86_64), on commit c279e0b3, before the fixes. Outside the app, they change only
comments and the text of rules, and the text model was tested again as said above:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7624 passed, one failed,
  and the 180 others are ignored by design (run 9cffc016-b91c-4562-8e9c-b70d12e53c11). The end-to-end tests are among
  them, also the one that builds a real container image. One of those that passed checked nothing, because it needs zsh
  and the machine had none.
- **The one failure is a fault in a test, not in this round's work.** The test is
  `github_checkout_dispatch_paths_preserve_authority_and_require_configuration`. It lets the program that keeps a
  session's terminal refuse to start, and checks that Farhelm reports the refusal. Its stand-in for that program
  sometimes ends before Farhelm can look at it, and Farhelm then gives another reason. I ran the test 400 times as it is
  on main, and it failed 164 times. With a stand-in that first reads what Farhelm sends it, it failed in none of 400.
  The ids of these two runs were not kept. No plan of this round changes that test or its stand-in, so I left it. After
  the round I will record it in FLAKES.md and TODO.md, with that fix.

Two earlier runs, while I fitted the plans to main, had failures of my own making, which are fixed. Two of 965 tests
around the joined code still expected what one side alone did, and once the app's tests did not compile (runs
9fa8524a-dd8a-4690-8b5f-ea2dffbc37a2 and c42300e3-dc5a-44ad-a435-68b7d02a28d0). All of these tests are in the later run
of the app's tests above.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit 47c68c16, which differs from 97ee7bdf as said above: the tests of the app, of the desktop program around it,
  of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6506
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51871181232.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 65dd9589, before the fixes. Nothing
  differs from the plans' own new pictures (run 3f81641f-3660-445e-9721-e84383eb42fc). The fixes don't change how
  anything is drawn.
- These passed on 97ee7bdf: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The first of them also passed at each of the
  round's 118 commits.
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app, passed on commit
  753e20b1, an earlier state of the round. Since then the tool has not changed, and in the app's own code only comments,
  rule text and one test have.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- The tests of the installer. Of what they cover, the round changes only a comment.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.

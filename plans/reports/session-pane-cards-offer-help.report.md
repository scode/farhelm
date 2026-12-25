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

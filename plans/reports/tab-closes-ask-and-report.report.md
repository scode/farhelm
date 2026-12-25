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

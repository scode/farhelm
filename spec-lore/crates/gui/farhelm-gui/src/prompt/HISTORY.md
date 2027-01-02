# History: crates/gui/farhelm-gui/src/prompt

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2027-01-02 (R-6DWQA, R-GQ2XD, R-PT006) The agent can change without a word of the warning changing. Following status
  and tabs on the same agent is safe. Following another agent would let the old answer stop it.

- 2026-12-29 R-2TZ5M, R-BW9DK — The Hosts questions before Suspend and Delete name the sessions found after the press.
  Delete opens immediately so Cancel works throughout the read, then rewords once in place. See the
  `filtered-host-session-rename-refresh` answer in `hosts-panel-provisioning`.

- 2026-12-28 (R-6DWQA; R-169ME follows): the maintainer chose to keep the launcher's warning about the original session
  in view while an inline question is answered. In a window too small for that, a changed warning is brought into view.
  Source: triage outcome `trailing-launcher-replace-hidden-tab-warning.md`.

- 2026-12-28 (R-BTVHC) The maintainer kept Cancel as the starting answer on the two new-host confirmations in plan
  `safe-approval-return`. Returning from an approval card to Cancel could lose writing still recoverable after Continue.
  Back can restore a sandbox name, and a refusal can bring back an SSH destination and alias. The maintainer chose a
  neutral destination for that return.

- 2026-12-26 (R-TRBNN) The maintainer closed the gap that left SSH Remove showing progress forever on late failure.
  Confirmed Forget also hands off to the host row after 20 seconds and clears the earlier refusal. The maintainer
  adopted Q2 and Q3 in `product-council/decisions/2026-12-26-host-commands-do-not-wait-review.md`.

- 2026-12-26 (R-2805S, R-GQ2XD): an open terminal tab close question also closes, unanswered, when the tab's shown name
  changes, since "Close Terminal 2?" could otherwise come to name another tab. Source: the `TODO.md` entry "Give shell
  tabs stable lifetime numbers and guard open close questions against renumbering" and approval of plan
  `shell-tab-numbers-guard-and-wording`.
- 2026-12-26 (R-45WFZ) A waiting confirmation's answers become available again without changing a word. They wait for a
  presented frame so a press aimed at a disabled button cannot start a session. Source: plan
  `menu-escape-focus-and-waiting-forms`, TODO `pf-020`.
- 2026-12-26 (R-45WFZ): the rule now also names something its owner puts beside an inline question that the user must
  see first. It follows from the exception to R-5BEXS approved on 2026-12-24: "Launch without" waits until the line
  about a dropped template is on screen. Source: plan `launcher-finds-agents-and-models`.
- 2026-11-15 (R-HJR7J, R-VMEW7): the move to Cancel after a refusal came in as the port of the old host remove dialog's
  behavior; source: I0138.6.
- 2026-11-16 (R-HJR7J, R-53Q3V): the maintainer directed that a refusal not take focus back from a user who moved on,
  with presses on the question itself not counting; the product rule on moving on does not record the departure (open
  question on both rules); source: I0138.4, I0138.6.
- 2026-12-08 (R-HJR7J, R-53Q3V): the maintainer decided that any key press or click inside Farhelm since the answer was
  pressed counts as moving on before a refusal, including presses on the question's backdrop or empty space, an Escape
  or Close the busy question held, and macOS clicks that focus nothing, so the refusal then does not move focus to
  Cancel; this settles the open question between P0379.1 and I0138.4, I0138.5, and replaces the 2026-11-16 direction;
  the code still moves focus to Cancel while focus stayed on the answer pressed; source: maintainer decision 2026-12-08
- 2026-12-08 (R-GQ2XD): the maintainer decided that an anchored question closes when its anchor goes, even while its
  subject remains (a tab close question under the all-tabs button closes when that button hides), settling the open
  question between P0394.1 and I0138.11; source: maintainer decision 2026-12-08
- 2026-12-08 (R-PT006): decided that a connection reset closes a centered question, mid-attempt too and while its
  subject and opener remain, settling the open question between P0394.1 and I0138.12; source: resolved on the
  maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-08 (R-TS3VJ, R-2TZ5M): decided that the tab close chord ignores a press aimed at a tab drawn but not yet
  shown, or gone, even while its close button is enabled, settling the open question between P0239.4 and I0129.2,
  I0129.3; the code still acts on the current tab (queue item trailing-close-tab-shortcut-acts-on-unshown-tab.md);
  source: resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-13 (R-0Q647, R-DK175, R-WDCMN): the maintainer decided that dismissing the bulk Stop and Delete question
  returns focus to where it was before it opened, whether the marked bar or the marked menu asked it, instead of to the
  marked bar's menu as the old app's Cancel did; Confirm still moves focus to the marked count. The old return had been
  kept on purpose by the focus-return change, but R-DK175 allowed no exception for it and R-0Q647 gave no reason;
  source: the maintainer's planning answers of 2026-12-13 for the `settings-dialogs-and-focus` plan (triage outcome
  `trailing-focus-return-change-loose-ends.md`).
- 2026-12-22 (R-VMEW7): the maintainer decided that after a refusal the answers other than Cancel wait until a frame
  showing the refusal is on screen, and approved the rule's wording; Cancel and Escape still act at once. Until then the
  answers were re-armed as soon as the refusal arrived, so an Enter pressed while the question still looked busy could
  retry the action or run "Remove, don't ask again". Where focus goes after a refusal is unchanged (the 2026-12-08
  decision on R-HJR7J and R-53Q3V); source: the maintainer's planning answers of 2026-12-22 for the
  `refused-fallible-prompt-presentation-wait` plan (triage outcome
  `trailing-refused-fallible-prompt-rearms-unpresented.md`).
- 2026-12-22 (R-6DWQA): the maintainer chose to freeze the failed run in Replace with's YOLO and hook-setup questions so
  that they match plain Replace's own question. This narrows the exception to R-CYFE7 rather than ending it: the rest of
  the source warning stays live, because it visibly changes with the source; source: triage outcome
  `trailing-replace-with-silently-rebinds-failed-run.md`, question 4.
- 2026-12-22 (R-45WFZ, R-GYPW2): the maintainer decided that every question's answers other than Cancel wait until the
  question is on screen, and approved the wording. No question opts out, because none needed to. Before, only six
  questions opted in, besides reworded questions, inline questions whose live warning or launch changed, and refusals;
  source: the maintainer's planning answers of 2026-12-22 for the `act-on-shown-frame` plan.
- 2026-12-24 (R-45WFZ): the maintainer decided that the second click of a double-click never answers a question, as part
  of "Ignore stray input everywhere". The 2026-12-22 wait doesn't cover it, since the question is already on screen when
  that click comes. That Cancel ignores it too, so that the question stays up to be read, was the plan's choice; source:
  triage outcomes `double-click-launch-answers-its-warning.md` and `double-click-delete-session-deletes-sandbox.md`,
  executed by the `questions-need-a-fresh-click` plan.
- 2026-12-24 (R-45WFZ): by the same decision, a click counts only for the words it was pressed on, so one held while the
  question changes its words answers nothing. Until then the release decided, and such a click answered the new words,
  as in the old app. Cancel still takes it. Source: triage outcome `trailing-reworded-question-held-press-confirms.md`,
  executed by the `questions-need-a-fresh-click` plan.
- 2026-12-24 (R-BW9DK): the bulk question for Restart/Replace, which the maintainer decided on that day, can be reworded
  in place like the others. Source: triage outcome `trailing-bulk-replace-skipped-confirm-closes-tabs.md`, executed by
  the `always-ask-before-hidden-loss` plan.
- 2026-12-24 (R-GYPW2): the maintainer approved that a refused host removal that offers to forget the entry is replaced
  by that question. Until then only the import question could give way after a failed answer. Source: triage outcome
  `replaced-tensorlake-key-forgets-live-sandboxes.md` ("Close them all, and remember which key each sandbox belongs
  to"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-TRBNN): follows from the same decision. The host remove confirmation used to show every refusal itself.
  One that offers to forget the entry now replaces it with that question. If the user has moved on, the first question
  stays, because a late result may open nothing then (R-V4P1S). Source: triage outcome
  `replaced-tensorlake-key-forgets-live-sandboxes.md`, plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-930QX, R-VMEW7): the maintainer decided, by following the council's opinion on ignoring stray input,
  that a key press answers an inline question only when the button is fully visible, judged after a pending scroll is
  applied. Until then one visible pixel was enough. A question on a session's row keeps the list's own, weaker check
  (the maintainer's answer to the planning question). That Cancel and the link keep the older check was the plan's
  choice, approved with the wording. For keys on a Cancel wholly out of view this narrows "Cancel and Escape still act
  at once" of 2026-12-22; Escape is unchanged. Source: triage outcome
  `trailing-scrollable-question-drawn-bounds-clipping.md` and the planning answers for `launcher-environments-explain`.
- 2026-12-24 (R-53Q3V): the maintainer approved adding R-VMEW7's condition to R-53Q3V: a fresh Enter retries only once
  the refusal is on screen. The app already waited, but R-53Q3V read as if Enter worked at once, so the wait could have
  been removed as a mistake. Source: triage outcome `trailing-r-53q3v-omits-refusal-wait.md`, plan
  `rules-terminal-and-agents`.
- 2026-12-26 (R-2TZ5M): the host removal question reads the host's phase and build as it opens. The menu stopped
  comparing those fields so a connection attempt would no longer drop a Remove press. The snapshot that admitted the
  press can therefore hold an old phase. Source was the maintainer's `TODO.md` entry and planning decision for
  `sidebar-width-drag-and-read-state`.

## Earlier behavior

- undated (R-CYFE7): the old GUI's largest bug class was an action that ran on state the user was not shown; frozen
  confirmations are the structural fix; source: I0128.1.
- undated (R-BW9DK): before rewording in place, the bulk Stop and Delete question was closed and re-asked, which moved
  focus back to the starting answer on every listing change and could take focus out of an approval card beside the
  dialog; source: I0137.7.
- undated (R-TRBNN, R-VMEW7): the host remove confirmation ports the old dialog (`HostRemoveDialog` in the old hosts
  settings dialog at reference commit `24bc0580`), which stayed up through its request with the helm's refusal, and
  whose refusal moved focus to Cancel "so the refusal can be dismissed with Enter or Escape"; source: I0138.13.
- undated (R-2ZREY): the per-route refusals of a target changed since its prompt came in with commit `6aef8dc2`; source:
  I0126.3.

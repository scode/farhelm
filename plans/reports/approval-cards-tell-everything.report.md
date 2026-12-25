# Approval dialogs say everything the action does

## What this was about

When an agent asks Farhelm to do something that needs your permission, Farhelm shows an approval dialog. The review
queue held eight findings about these dialogs:

- **Delete left out the managed checkout.** When an agent asked to delete the last session in a managed checkout, the
  checkout's folder moved to the trash, and the dialog didn't mention it. Farhelm's own Delete question does.
- **Restart left out the fresh start.** Restarting a Claude session can start a new conversation, when Claude has saved
  none for it. The dialog showed only the command that resumes.
- **A template kept an old safety answer.** A launch template stores whether its commands bypass safety checks. An agent
  could replace the resume command without answering that again, so an old "no" covered a command nobody had judged.
- **A failed answer looked like nothing happened.** Farhelm sometimes can't accept the button you press, for example
  **Always allow** when the host now runs another Farhelm installation. The dialog then stays open and gives the reason,
  but the reason could be below the visible part of a long dialog.
- **The keyboard went back to the agent.** After you opened another waiting request with Enter, the next Tab or Enter
  went to the terminal.
- **A line about a tunnel stayed too long.** "Another tunnel action is already in progress" stayed after the tunnel
  warning had closed, and could hide the reason why an answer failed.
- **Two findings about one text.** The dialog for removing a host explained it in other words than Farhelm's own Remove
  question.

On 2026-12-24 you decided that every question shows the whole action and what it leads to or says what it can't show,
that whatever is refused is reported where you acted, that a message goes away with what it is about, and that
everything works with only the keyboard. You also approved the new rule texts, and that Farhelm may refuse the template
change even from agents that learned it was allowed.

The plan applied this to the eight findings, and all are settled. Two other keyboard gaps with approval dialogs remain,
see the open questions.

## Things you should know

- **Agents that are already running can be refused once.** An agent that learned that a template's resume command can be
  changed alone now gets a message that says which option to add. It can repeat the change at once. You approved this.
- **Every Claude Restart shows both commands**, not only one that would start fresh. Farhelm decides after the old agent
  has stopped, so it can't know earlier. The start command's box is named "start command (runs only if no saved
  conversation is found)".
- **A fresh start is rarer now than when this plan was written.** Another plan has landed since. If no saved
  conversation is found and Farhelm never saw Claude finish a turn in that conversation, Restart starts a new
  conversation and notifies you. If Claude did finish a turn, Restart runs the resume command, and when Claude can't
  find the conversation it says so and exits. The dialog's "runs only if" is still true, because the start command never
  runs when a saved conversation is found. The dialog doesn't mention that the resume command can fail. I left that out
  because the dialog does show the command that runs, Claude reports the failure in the session, and Farhelm still knows
  the conversation. I recommend leaving it so.
- **The help on every command and prompt box changed.** When you point at such a box in an approval dialog, it now says
  "Scroll to read in full" instead of repeating the box's name. Screen readers still get the box's name.
- **The keyboard lands on the dialog's Copy ID button** after you open another waiting request with the keyboard, so
  another Enter approves nothing. Opening a request with the mouse doesn't move the keyboard. The one exception is when
  the keyboard was already on that request in the list: then it goes to Copy ID too.
- **Delete doesn't say whether this is the checkout's last session.** It uses the sentence of Farhelm's own question:
  the checkout stays while another session uses it, and its folder moves to the trash with the last one. Sessions can
  come and go while the dialog waits, so it states both cases.
- **The reason for a failed answer moved** to the end of the dialog's text, right above the buttons. The dialog scrolls
  to it once, and then you can scroll away. If you switch to another request and back while the reason still stands, the
  dialog opens at the reason. In a very small window only part of it may fit, and the line above the buttons says that
  there is more.
- One sentence of the approved rule about how a long approval dialog scrolls is worded differently from the text you
  saw. It now reads "The line that says how much more there is is pinned with the answers" instead of "That line is
  pinned with the answers", because another change had reworded it. The meaning is the same (R-ZGZWJ).
- None of this is proposed as a highlight of the release notes. The PRs have the usual draft changelog entries.

## Open questions and possible follow-ups

None of these needs an answer now.

- **After you answer a request and the next one opens, the keyboard still goes to the terminal.** Your next Enter can
  then submit something to the agent there. A queued finding covers this
  (`answered-approval-sends-focus-to-terminal.md`). Left over because it is a separate finding that you haven't triaged;
  this plan covers only requests you open yourself. Its fix can now use the same target, Copy ID. I recommend triaging
  it soon, because the next key can reach an agent.
- **No key takes you from a terminal, or from another open dialog, to a waiting request.** This plan fixed what happens
  once the keyboard is on a request in the list, which Tab reaches from the rest of the window. Getting there from a
  terminal or a dialog without a mouse is still not possible, so this part of your decision that everything works with
  only the keyboard isn't met yet. An unanswered request is refused after nine minutes. A queued finding covers this
  (`no-shortcut-reaches-approval-cards.md`). Left over because which shortcut to add is a product decision. I recommend
  triaging it with the one above, since both are about reaching these dialogs without a mouse.
- **Creating a template with a resume command and no launch command still asks for no safety answer.** Left over because
  your decision covers changes only: a new template has no older answer that could be wrong. You can leave it, or
  require the answer there too. That would be a small change, but would refuse one more thing that running agents may
  have learned. I recommend leaving it: such a template starts nothing until it is given a launch command, and that
  needs the answer.

## The PRs

- [#6280](https://github.com/scode/farhelm/pull/6280/changes): the tunnel line goes away with its warning, and removing
  a host is explained in the words of Farhelm's own Remove question.
- [#6291](https://github.com/scode/farhelm/pull/6291/changes): opening a waiting request with the keyboard keeps the
  keyboard on it.
- [#6300](https://github.com/scode/farhelm/pull/6300/changes): the dialog scrolls to the reason for a failed answer.
- [#6306](https://github.com/scode/farhelm/pull/6306/changes): Delete says what happens to a managed checkout.
- [#6319](https://github.com/scode/farhelm/pull/6319/changes): a Claude Restart shows the start command too.
- [#6321](https://github.com/scode/farhelm/pull/6321/changes): changing a template's resume command needs a safety
  answer.

## Checks run, reused and skipped

Two agents worked on this plan. The first built and tested it. The second moved it onto the current main, put in the
wording review's corrections and tested again. The move changed nothing in what the pull requests do.

Run on the top of the stack, with all six pull requests and the wording corrections in, on a rented Linux machine:

- The desktop app's tests of approval dialogs, keyboard focus, layered dialogs, questions, hosts and the session list,
  the supervisor's tests of what differs between agent types, the helm's tests of agent requests, approvals and
  templates, and the command line's tests of help and instructions: 2126 passed (recorder run
  `98b63bc9-0346-46ed-9b9e-9c6ad1cfaaab`).
- `cargo clippy` with warnings as errors for the five crates the plan changes.

Nothing failed or was skipped. After these runs only three texts changed, none of which the app shows: the test comment
that the repeated Restart review found, one line in the part of the specification about the session list, and the
changelog draft for Restart, which now also mentions the new help on the boxes.

Run on the development machine: `cargo fmt`, `scripts/check-test-sleeps.py`, `scripts/spec-for check` and
`releasing/check-changelog.py format`. All passed. The last two ran again after those three changes.

Reused from the first agent, who ran them on the pull requests as they were before the move to the current main (commits
`10b222853..51df557f7`):

- For each pull request, the fix or a part of it was switched off once, and its tests failed as they should. Since then
  only wording changed in the code those checks covered (the wording review's six corrections), and the tests passed
  again with it.
- The screenshot comparison of all approval dialog scenes found no difference, as expected: no scene shows a Delete, a
  Claude Restart or a failed answer. It wasn't repeated: since then only the name of the Restart box and the help on the
  boxes changed on screen, and the help shows only while you point at a box.

Skipped:

- Trying the dialogs by hand on a Mac. The tests press the real buttons and keys in the app's own test window, but
  nobody has looked at the new Delete, Restart and failed-answer texts on a screen.
- Restarting a real Claude session. This plan didn't change when Restart starts fresh, only what the dialog says about
  it.
- The browser end-to-end, installer and provisioning tests, and the rest of the unit tests, because the plan doesn't
  touch what they cover.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) found one fault that a user could notice: in a
  very small window, Copy ID could stay out of view after the keyboard moved to it. That is fixed. The other findings
  were about tests that could not fail or missed a case, inaccurate comments, and one entry of the review queue.
  Counting that fault, there were four on the first PR, six on the second, four on the third, none on the fourth, one on
  the fifth and two on the sixth. All were taken except the last kind: a reviewer noted that the queued entry about the
  keyboard after an answer refers to another entry, which this plan settled and removed. It was left as written, because
  queue entries describe the code as it was reviewed. The fixes were tested, but not sent through another code review.
- The spec-compliance review of each PR found no broken rule. The first, third and fourth PR were clean. On the second
  and fifth it asked for one small text correction each, made without repeating the review. On the sixth it found that
  one part of the specification was missing references to three rules about custom agents that already applied to it.
  They were added, and a review of the whole stack covered that. That review found nothing to correct. No finding needed
  a decision from you.
- After the move to the current main, the part of that review about Restart was repeated for the fifth pull request,
  because another plan had changed the conditions under which Restart starts a new conversation. It found one comment
  that still described the old behavior, which was corrected without another review. A second review compared the whole
  stack with the other rules that had changed on main. It found one missing reference: the part of the specification
  about the session list now names the rule about the checkout sentence, since the approval dialog uses that sentence
  too. A third, small review of that addition found nothing to correct.
- The review of on-screen wording was run by the landing monitor (Gemini Neon at high effort, over all six pull
  requests), because the first agent couldn't use Antigravity and the plan had stopped for that. It had six findings,
  and all were taken as written: the name of the new Restart box, the help on the boxes, and four texts for agents about
  the safety answer, which now all say "that choice" instead of "the answer". The review wasn't repeated, because no
  other on-screen wording changed.

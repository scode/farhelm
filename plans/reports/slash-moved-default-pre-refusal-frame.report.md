### What this was about

In an Antigravity (ACP) session, typing `/` opens a menu of commands with one highlighted, and Enter runs it. The agent
can change its command list at any moment. If it swaps the highlighted command just before the user presses Enter,
Farhelm refuses the key and says "That command is no longer shown. Choose again."

That refusal could be undone too early. If the agent put the first command back at once, Farhelm compared it with a
picture of the menu from before the refusal, decided the user had seen it, and removed the note. A quick second Enter
then sent the command, with any attached files, while the screen could still show the other command and "Choose again".
Tab, which writes the highlighted command into the editor, had the same problem.

At triage you decided to fix the code and the written rule: only a menu drawn after the refusal, and actually shown,
should count. It is a rare race, found in code review; nobody is known to have hit it.

### Things you should know

- **What the user sees now.** After such a refusal, Enter and Tab do nothing until the screen has caught up, which is
  normally the next frame. Then the note goes by itself and the keys work as usual. At worst the user presses the key
  once more.
- **A second case is fixed too.** Review found that if the agent withdrew every matching command right after the
  refusal, a quick second Enter sent the unfinished text in the editor (such as `/a`) to the agent, with the attached
  files. It now waits in the same way. Once the empty menu has been on screen, Enter sends the text as typed, as it
  always has.
- **The code departs slightly from the plan's wording.** Suppose the user had seen an empty menu just before the
  refusal, and the menu is empty again after it. Followed to the letter, the plan would have left "Choose again"
  standing beside "No matching command" until the user did something. The note now goes by itself there as well.
- **The rule on the menu's keys gained two short clauses** the plan did not list, for these empty-menu cases (R-51AQN):
  one makes Enter wait until the emptied menu has been shown, the other lets the note go once it has. They follow from
  your triage decision and only make the guard stricter, so neither needed your approval.
- **The PR extends an existing changelog entry**, although the plan called for no release note. The entry describes the
  refusal itself, which is not released yet.
- **Overlap with unlanded work.** The plan that makes clicks on this menu wait for a shown menu (#5971) edits the same
  file and the same rule. The two changes do not conflict in behavior; whichever lands second has text to merge.

### Open questions and possible follow-ups

- **The first Enter can still send unfinished text.** Suppose the user sees a command highlighted, the agent withdraws
  every matching command, and Enter arrives before the screen updates. No refusal has happened yet, so Enter reads the
  editor as typed and sends, say, `/a` with the attached files. This was so before this plan. It was left because the
  current rule says Enter reads the text as typed when no command is highlighted, and changing that is your decision,
  outside what you triaged. I recommend a small follow-up that refuses this Enter with the same "Choose again" note. The
  cost is an occasional extra key press; the alternative is to leave it as it is.

### The PRs

- #5998: after "Choose again", Enter and Tab wait for a menu drawn since then and shown. The only PR.

### Checks

Run on the final code (only comments, the rule history and the changelog changed afterwards):

- All 691 tests of the view that shows ACP sessions such as Antigravity's, through the test recorder: all pass (run
  `bf0602b5-f9d9-4c2f-8b74-e6ccf0610e32`). Three of them are new: the first command put back, every command withdrawn,
  and the note over an empty menu.
- Lint, formatting, the GUI lints, the test-delay check, the changelog format check and the spec tree check: all pass.

Run to show that the new tests catch the problems, each with part of the fix taken out. In each run only the new test
for that part failed, as it should:

- without the wait on the keys (run `12a0a27d-4065-48bf-819a-09872dba9465`) and with the old check on the note (run
  `d2208aa4-0703-4ab5-96b1-77d8d19c4ad3`), both on an earlier version of the fix;
- with the plan's literal wording (run `4bcc79a0-e389-4265-b370-942ee6fb88cb`);
- without the wait over an emptied menu (run `86acfb40-c162-4f4d-9d41-4f27ebf790cf`).

Two other runs failed because of a mistake in one new test while it was being written, not in the product (runs
`edd008e8-cfc9-46bc-b8a7-c8690c14feca` and `9666cc7f-70b1-43c2-80be-0d447a427f80`).

Skipped: other test suites, since only this view changed, and a real Antigravity session, where the race cannot be
timed.

### Review outcomes

- **Code review:** two passes, the second after the empty-menu fix. Nothing serious; two small findings and some comment
  and wording fixes, all applied.
- **Check against the product rules:** the first review found the second case above and a wrong date in the rule
  history. After both were fixed, a second, narrower review was clean. Comments, the rule history and the changelog were
  then corrected without another review.
- **Wording review:** skipped, because no text in the app changed.

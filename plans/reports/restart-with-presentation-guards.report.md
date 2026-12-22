### What this was about

Restart with stops a session's agent and starts it again with settings you edited. While the agent is working, the
button says "Stop and restart", and pressing it is your agreement to stop the agent.

That agreement could cover something you had not seen. The button is refused while nothing has changed yet, or while
another action on the same session is running. If a template then applied, or the other action finished, a Space or
Enter already on its way could land before the screen showed the button as ready, and it stopped the working agent. In
the same way, a click made just after a template applied could restart the agent with the template's settings before
they were shown. Replace with already protected against both.

In triage you chose to fix this and four related findings ("Fix all 5"). This plan covers only this one; the other four
have plans of their own. On 2026-12-22 you also decided that Restart with should ignore a press aimed at an offer the
user hasn't been shown, as Replace with does, and that the written rule should say so.

A press in Restart with now counts only if the button was already ready on screen and no template has applied since. A
press that comes too early does nothing, and the next one works as usual.

There is one exception, which is not new and which Replace with has too. If you press Enter to pick an option in the
form, and that pick is what makes the restart possible, it still picks the option and restarts at once. That can stop a
working agent, but only when the dialog was already showing that it would. Enter on an option that was already picked
gets no exception and waits like any other press.

### Things you should know

- The rule about input that arrives before the screen catches up (R-XRNS6) now names Restart with. The plan listed no
  rule change, so this edit rests on your 2026-12-22 decision, which asked for it.
- The TODO entry "Act only on what the window has shown" no longer mentions Restart with. Its other two parts, the
  confirmation dialogs and bulk Stop and suspend, stay because they are outside this plan.
- The same protection applies when you use Restart with on an idle agent. It is still restarted without the "Stop and
  restart" wording, but a press that comes too early could send settings you had not seen there too, so it is ignored.
- The fix also covers the launcher's question about setting up Restart for an agent (asked for Grok Build, for example).
  Restart with cannot open that question today, because it keeps the agent type fixed, so no test covers that part. It
  is there so that Restart with and Replace with stay alike.
- The plan named the Replace with test file for the new tests. They are next to the other Restart with tests instead.

### Open questions and possible follow-ups

None.

### PRs

- [#5942](https://github.com/scode/farhelm/pull/5942/changes): Restart with ignores a press until what it would do is on
  screen. It also updates the rule, removes the review finding from the queue and archives its triage record.

### Checks

- Run on the final code: all 725 launcher tests, passing (recorder run `5fec953c-9e24-4b04-8227-1064ddf7bb79`). Six of
  them are new: four for early key presses and two for early clicks.
- Run earlier: 1,266 tests, covering template launches and the shared prompt code as well as the launcher, passing
  (recorder run `6f75701f-1d43-4916-a558-2742832f2dd6`). They still count, because only a comment changed in the fix
  since then.
- Run: the six new tests with the fix taken out. All six fail as they should, because the early press restarts the agent
  (recorder runs `cc8d3a22-1717-4fbd-befd-619eefbd7ad9`, `49b1d3fc-2ed3-4c3f-9fdb-eccfe8d30044` and
  `5b3233e0-ba58-4cdd-84ed-8ce7aa9e9ac9`).
- Run, all passing: `cargo fmt --all --check`, `cargo clippy -p farhelm-gui --all-targets --locked -- -D warnings`,
  `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format`, `scripts/spec-for check`,
  `scripts/check-agents-md.py` and `scripts/todo-picker.py check`. The tests ran with
  `cargo nextest run -p farhelm-gui --lib --locked`, filtered to the areas named above.
- Skipped: the desktop app's picture comparisons, because nothing drawn changed; the helm, supervisor, browser and
  installer tests, because nothing outside the desktop app changed.

### Review gate

- Code review (opus, high): no defect in the fix or its design. It suggested one more test, for Enter on a choice that
  is already made, and a comment. Both were added.
- Spec-compliance review: the first pass found that the rule still named only Replace with, although you had asked for
  the change. The rule was updated, and a test for an idle agent was added. A full second review was clean. It suggested
  naming two more of the new tests beside the rule, which was done and checked locally.
- User-facing text review: skipped, because no text in the app changed.

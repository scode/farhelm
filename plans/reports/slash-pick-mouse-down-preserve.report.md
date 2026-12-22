### What this was about

In a directly integrated agent session (Antigravity (ACP), for example), typing `/` opens a menu of commands. Some
commands exist twice under one name: `/clear` can be the agent's own command, or Farhelm's, which starts a new
conversation. If you type `/clear`, highlight the agent's one with the arrow keys and leave the session before pressing
Enter, Farhelm is meant to remember which one you had highlighted (your "pick"). When you come back and press Enter, it
asks you to choose again instead of running its own `/clear`.

Leaving with a mouse click broke that. The menu closes when you press the mouse button, but the switch to the other
session or shell tab only happens when you release it. If the screen was redrawn in between, which happens in most
ordinary clicks, Farhelm took the closed menu as you deciding against the pick and forgot it. Pressing Enter after
coming back then ran Farhelm's `/clear`, which started a new conversation and discarded any queued prompts.

In triage you decided that only Escape, or editing the draft, gives up the pick. This plan does that.

### Things you should know

- Any click outside the menu now keeps the pick, not only one that takes you to another session or tab. Farhelm can't
  tell a click that means "leave" from one that means "close this menu". So if you highlight the agent's `/clear`, click
  elsewhere in the same session to close the menu, and press Enter on the untouched draft, Farhelm asks you to choose
  again. Once the menu is closed, only editing the draft clears that; Escape gives up the pick only while the menu is
  open. Picks that can't be confused with Farhelm's `/clear` are not affected: Enter acts on the draft as before.
- One rare case goes the other way: if you press Escape and the session is switched away before the screen is next
  redrawn, the pick can be kept although you gave it up. When you come back, Farhelm asks you to choose again, and
  `/clear` does not run by itself. This was already so. The plan expected the fix to close this gap, but it does so for
  a switch to a shell tab and not for every switch to another session. I left the rest because the outcome is the safe
  one and costs one edit.
- Menus can now be told when Escape closed them, as dialogs already could. Only the slash menu uses this, so no other
  menu behaves differently.
- Six rules changed, using the wording the plan gave. Three describe the slash menu's pick (R-51AQN, R-P8XKC, R-F8PMQ),
  and three say when a menu or dialog is asked before it closes (R-DBKX9, R-KB711, R-X7RG1).
- The plan said no release note is needed. The PR still carries a changelog fragment, because the repository asks for
  one with every fix, and a note in it for the release agent says the plan asked for none.

### Open questions and possible follow-ups

- Another open review finding is about the same menu: if you press Escape, walk the prompt history before the screen is
  redrawn, then switch to another session and back, the given-up pick returns and Farhelm asks you to choose again
  (`trailing-browse-after-escape-keeps-dismissed-pick.md` in the review queue). The finding still uses code names this
  PR removed and still counts a click outside the menu as giving up the pick. I left it because it is a separate finding
  you have not triaged, written against an older version of the code. Whoever triages it should check it against the new
  code first.

### PRs

- [#5957](https://github.com/scode/farhelm/pull/5957/changes): the fix, its tests and the six rules. It also removes the
  review finding from the queue and archives its triage record.

### Checks

- Run, all passing: the desktop app's tests for direct agent sessions, menus and dialogs, and the session pane (999
  tests, run `60f271b6-842d-4ed1-be98-3ef8ac43928c`). Two are new. One presses the mouse outside the menu, draws a
  frame, releases, switches away and comes back, for both a session switch and a tab switch. It clicks a stand-in button
  and makes the switch itself, rather than clicking a real session row or tab. The other checks which ways of closing a
  popover run its hook.
- Also run, all passing: `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `scripts/spec-for check`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py` and
  `releasing/check-changelog.py format`. `dprint check` passes for the Markdown files this PR edits except the triage
  archive, which has older entries that main already has unformatted. Those are frozen, so I left them.
- Reused: none.
- Skipped: every helm, supervisor, browser and installer test, because only the desktop app changed. The desktop app's
  screenshot comparison, because nothing it draws changed.

### Review gate

- Code review (opus, high): no defects in the code. Four small findings about comments and test descriptions, all fixed.
- Spec-compliance review: reviewed clean. Only the archived triage record changed afterwards, to add the PR link.
- User-facing text review: skipped, because no text in the app changed.

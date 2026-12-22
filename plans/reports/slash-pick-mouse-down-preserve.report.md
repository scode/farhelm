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

### Landing

#### What else landed

This plan landed together with nine other small fixes, in this order: interrupted clicks on terminal links
(`terminal-non-left-outside-press-cancel`, #5966), link and file previews that must be on screen first
(`osc8-file-disclosure-presentation-wait`, #5965), the pause before a permission request takes an answer
(`ask-bar-covered-guard`, #5961), the slash menu's pick after a mouse click (`slash-pick-mouse-down-preserve`, #5957),
Tab in the slash menu (`slash-tab-unseen-moved-default`, #5960), hidden carriage returns (`layout-lines-keep-lone-cr`,
#5962), agent commands that share an ID (`acp-duplicate-call-id-isolation`, #5958), malformed diffs
(`acp-diff-non-string-text-reject`, #5959), unreadable command details (`acp-malformed-tool-call-field-parse`, #5963)
and the size of an imported configuration file (`config-bundle-unpack-oom-cap`, #5969). Since the oldest of these
branched, main had also gained tables in agent replies (`direct-agent-reply-tables`, #5922 to #5951) and three fixes to
held clicks and look-alike command names (#5954, #5955, #5956).

The slash menu fix that landed just before this round (#5956) lets go of a click held on the menu when you switch away.
It and this plan changed the same paragraph of the menu's spec and the same history file. I kept both plans' rules. The
next plan in the round, about Tab, uses the same menu, and the two agree.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another checked how the ten plans and the
recent changes on main work together. Both found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 10eb10f8,
called the landed version below. The commits on main have other IDs.

On the landed version:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4966 passed in all (runs 758880ac-18b5-4d58-ab99-001f1ce7ca22 and 4b456ea0-1723-4337-8029-8090f27dcd47).
  The 4 other tests in the suite are ignored by design.
- The new test for an opened line that becomes a table's heading row, with its fix taken out on purpose: it fails, as it
  should (run 69d18d2b-5de1-4527-bb56-d991ee7784f2).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, on a boat sandbox, passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fixes, which changed the app's code in one place (how an opened line of a table is
remembered) and otherwise only texts:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2557 passed (run e8a91eec-4e6e-4bfa-92b6-f392003fb2ee). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2337 passed (run
  4c7a5a7c-fc8f-4d0b-92e8-e7c7f0ee8802). The 2 others are ignored by design.
- The desktop app library suite as it was then: 4965 passed (runs 4cd4e951-3d52-46c5-8831-31c2fb4efcc8 and
  f844f191-db68-4208-aa2f-6afe59fa7c3d).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py --scene '*direct*'`, which compares every direct session scene with its
  reference picture: all match (run 756c1fbe-2df5-4618-883a-537e30b5b897).

These were not repeated, because the last code change affects only which lines of a reply stay open, and the desktop
suite covers that.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The end-to-end, installer and provisioning tests, because the changes are inside the desktop app, the part that runs
  directly integrated agents and the reading of a configuration file, and the library suites cover those.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to send malformed data on request.
- On-demand CI. Landing does not require it.

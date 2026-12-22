# A click on a link counts only after its preview has been on screen

## What this was about

When you hover some links in a session, Farhelm shows a small preview next to the pointer before you click:

- a link whose text a program chose, which can differ from its address: the preview shows the real address, with a
  warning when the text looks deceptive;
- a file path: the preview shows which file on which host it is. A click then downloads it, and Cmd-click (Ctrl-click on
  Linux) also opens the download;
- a `localhost` address in a remote session, on a Mac: the preview offers to open it through a tunnel.

The preview is the safeguard, so a click should count only once you could have seen it. Only the tunnel preview worked
that way. When you press a key, such as Cmd or Ctrl for the click, while the window has changes waiting to be drawn, the
app prepares the new picture before it handles the key. The other two previews counted as seen at that point, although
nothing had reached the screen yet. A click right after the key could open a disguised address before its warning
appeared, or download and open a file you had not been told about. The moment in which this can happen is very short,
about one screen redraw, on both Mac and Linux.

You decided in triage to fix all of these the same way: every link and file preview has to have been on screen before a
click counts.

What changed:

- **A link with a preview** opens only if the preview was already on screen when you pressed the button. An earlier
  click opens nothing and shows the existing "Can't open link" message. A preview that appears while the button is held
  down does not rescue the click.
- **A file path** is downloaded, opened or copied only under the same condition. A click before that does none of these
  and shows no message, and the same goes for a quick second click. (An early copy click can still extend a text
  selection; see below.) This applies to terminals and to the replies of agents shown without a terminal.
- Clicking a file path whose preview is cut off by the window's edge or covered by another panel still shows the message
  saying why nothing was downloaded, whether or not the preview had been on screen, because waiting would not make it
  readable.

## Things you should know

- **An early click on a link gets the existing message**, "Can't open link: the full link preview isn't visible. Enlarge
  the window and hover again." The advice to enlarge the window does not fit this case, but hovering again does. The
  tunnel preview already used this message for early clicks. It is a leftover because better wording is a text choice
  your decision did not cover.
- Copying a file's contents is a Cmd+Shift-click (Ctrl+Shift-click on Linux), and Shift also extends a text selection. A
  copy click that comes too early is treated as a click on ordinary text: if text is selected, the selection stretches
  to the click. Before this change, that already happened to a click made before the app had prepared the preview.
- Web addresses printed as plain text have no preview (except the tunnel one), so clicks on them are unchanged.
- One related gap is still open: any of these previews that is covered or cut off the first time it is shown, and later
  uncovered, still counts as seen. A click right after it is uncovered could open the link or download the file before
  you could read the preview. I left it out because you decided it separately and it has its own plan,
  `tunnel-hint-covered-presentation-wait`, which was waiting for this one.
- Five of the product's written rules now say what is described under "What changed".
- The plan asked for no release note. This is a fix users can notice, so there is a changelog fragment.
- No wording in the app changed.

## Open questions and possible follow-ups

No question needs an answer. One possible follow-up is separate wording for a click that was merely too early (the first
point above). I recommend leaving it: the case is rare, and hovering again, which the message asks for, is what helps.

## The PRs

- [#5965](https://github.com/scode/farhelm/pull/5965/changes): makes every link and file preview wait until it has been
  on screen, with tests and the matching rule changes, and removes the finding from the review queue.

## Checks

Run on Linux, on the final code. Only one comment in the app's source changed after the test, screenshot and
`cargo clippy` runs, which cannot affect their results.

- The desktop app's tests for terminals, agent replies, dialogs and pop-ups, and the session pane: 1388 passed (run
  `b9ba2a0b`). Seven of those tests are new. They draw a preview without showing it, click, and check that nothing
  opens, downloads or is copied and what the user is told. Three of them, one each for links, file paths in a terminal
  and file paths in an agent's reply, then show the preview and check that a click works.
- All seven new tests were also run with parts of the fix taken out or weakened, in different ways. Each time, the tests
  covering that part failed, as they should.
- Screenshot comparison of the scenes that draw link and file previews: no differences (runs `e70dc8a3` and `ca0af891`).
- `cargo clippy` for the desktop app, formatting, the check for fixed sleeps in tests, the changelog format check, and
  the check that rule files and citations are well formed: clean.

Skipped:

- The rest of the test suite. The change is confined to clicks on links and file paths that have a preview.
- A try in the running app. The moment this is about lasts one screen redraw, which cannot be hit reliably by hand; the
  tests hold the app in exactly that state.

## Reviews

- Code review (one fresh Opus reviewer at high effort): it found one real mistake, now fixed with tests. A quick second
  click on a file path, still before the preview was on screen, wrongly told you to enlarge the window. It also found
  that my explanation of the cause was wrong: only a key press makes the app prepare a picture early, not a mouse click.
  The texts that said so are corrected.
- Spec-compliance review: one reviewer. I fixed what it found, and since that was only text, it did not need a second
  review. The behavior and all five rule changes match what you decided. Two texts needed fixing: a code comment that
  left out the exception for cut-off or covered previews, and another item in the review queue, about outdated rule
  text, that this change settles in part. That item now lists only what remains: one rule's short summary leaves out a
  condition its full text states, and the rule for links in agents' replies is out of date. I left both because they
  concern rules this plan did not change.
- User-facing text review: skipped, because no text shown in the app changed.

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

Reply tables were added to main after this plan branched, and links in them go through the same check. The rebase had a
conflict there. I resolved it so that a link inside a table also waits until its preview has been on screen. The plan
about interrupted clicks (#5966), which landed just before this one, changes the same clicks and agrees with this one.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another checked how the ten plans and the
recent changes on main work together. They raised two things. One is a suggestion about a message, under Leftover below.
The other was two outdated size figures in the terminal's spec file, which record why one of its files is over the size
limit. The plan about interrupted clicks (#5966) had made that file longer. I corrected both, and a second, fresh review
of the landing's fixes was clean.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Leftover

**An early click on a link still says "Enlarge the window and hover again", which is only half right.** The executor's
report raises this too. The cross-plan reviewer suggested a message of its own for this case, such as "the link preview
had not appeared yet". I left it alone because it is a choice of wording outside what your decision covered, and
hovering again does help.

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

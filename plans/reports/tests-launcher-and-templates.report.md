### What this was about

This plan settles twelve findings from code reviews. One is about the app. After a quick launch, Farhelm opens a dialog
with the new session's name selected, so that you can type a better one over it. If an agent or a command renamed the
session while that dialog was open, the field took over the new title but the selection was lost. What you typed was
then added to the title instead of replacing it. In triage you decided that what you see and choose must stay as it is,
so this is fixed.

The other eleven were about tests in the launcher, the templates and the app's shared parts. Some tests could not fail
when the behavior they guard broke, and some behavior had no test or picture. You decided to repair the ones that guard
real behavior with an obvious fix, and to build no new test machinery.

### Things you should know

- **The suggested name stays selected.** When a new title arrives and the whole old one was selected, the whole new one
  is selected. Typing `fix` and pressing Enter then names the session `fix`. If you had already moved the caret, the new
  title is shown but not selected, and what you type is added to it. The ordinary Rename dialog is unchanged.
- **Nothing else in the app changes.** I added a short changelog entry for the naming dialog, as every fix gets one. The
  plan asked for no further release note.
- **The repaired tests can fail now.** I put 22 deliberate mistakes into the code, one at a time, and each made the test
  meant for it fail. They cover:
  - a checkbox that reacts while it is unavailable;
  - wrong bindings for the Delete, Rename and quick switcher shortcuts;
  - a refused template shortcut that changes something anyway, and a second quick-launch press that starts a second
    preparation;
  - a checkout hint shown for an ordinary folder in Replace with;
  - the wrong message for an invalid wrapper prefix in a template;
  - the check for broken pop-ups no longer running after a simulated key press;
  - the `neon` search picking the wrong Antigravity;
  - a launch on a sleeping host that keeps answering that it is busy, which should give up after one minute but never
    does, or measures that minute wrongly.
- **Eight pictures changed or are new.** Four now show the Experimental badge on the highlighted row. Four are new, a
  light and a dark one each of the Custom permission flags block and of the sidebar divider with its keyboard focus
  ring. No other picture changed, and all are in the private picture storage.
- **One picture less of the badge at rest.** In the wide launcher the Experimental recent setup is now shown
  highlighted, so no picture there shows its normal amber badge any more. The plan asked for exactly this picture, and
  the narrow launcher's picture still shows an amber badge on a recent setup.
- **The rules changed as planned, with two small additions.** The rule for the naming dialog says what happens when a
  new title arrives. One rule about pop-ups moved, word for word, to the file where people who change that code are
  pointed. Five rules name the new tests. The additions: the naming dialog's rule also names a test for the case where
  you moved the caret, and the rule file of the launcher's search code now lists the existing rule about which
  Antigravity a model name picks.

### Open questions and possible follow-ups

- **Text still being composed can be lost.** If you type a name with an input method (for Japanese or Chinese, say) and
  the session is renamed before you confirm the characters, the new title replaces them. This was so before and also
  happens in the ordinary Rename dialog. I left it because the fix belongs in the text field code that all these fields
  share, which this plan ruled out changing.
- **The picture comparison page can't be built at the moment.** `scripts/test-gui-screenshot-batch.py` fails the same
  way on main without this work: 102 scenes that other work added, mostly of the direct agent view, are missing from the
  list of scenes. Until they are added, the script that builds the page for comparing pictures
  (`scripts/gui-screenshot-batch.py`) refuses to run. The ordinary picture check is not affected. The two scenes added
  here are in the list. I left the rest because each needs a written title and has nothing to do with this plan. It
  needs a task of its own.

### The PRs

- [#6529](https://github.com/scode/farhelm/pull/6529/changes): keep the suggested name selected when the title changes.
- [#6530](https://github.com/scode/farhelm/pull/6530/changes): three template tests: refused shortcuts, a second press,
  and the message shown when a template's wrapper prefix is invalid.
- [#6531](https://github.com/scode/farhelm/pull/6531/changes): the `neon` search, and Replace with for an ordinary
  folder.
- [#6532](https://github.com/scode/farhelm/pull/6532/changes): the unavailable checkbox, the shortcut tests, and the
  check for broken pop-ups that tests run after each simulated key press, with the moved rule.
- [#6533](https://github.com/scode/farhelm/pull/6533/changes): the one-minute limit on a busy host.
- [#6534](https://github.com/scode/farhelm/pull/6534/changes): pictures of the Experimental badge on a highlighted row.
- [#6535](https://github.com/scode/farhelm/pull/6535/changes): pictures of the flags block and the divider's focus ring.

### Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm-gui --lib` (the app's whole library suite): 5748 passed, 19 skipped because
  they are marked to run only on request. Run `1dbd0a41-e315-4625-8d62-170fee9ac418`. This run was before the fixes that
  followed the code review. Those changed only tests, comments and picture scenes, so I ran only the affected modules
  again (next item).
- The same command limited to the modules those changes touch: 847 passed. Run `7a463c7b-7623-414e-8ac6-5df87b0a6053`.
- The 22 deliberate mistakes, each a recorded run of its own; the results are in the plan's working log
  (`plan/tests-launcher-and-templates`). The ones for the tests I changed after the code review were repeated. None is
  in a commit.
- `python3 scripts/check-gui-goldens.py --update` (all pictures drawn again) on the finished scenes: only the eight
  pictures named above differ. Run `c931ab24-f9fe-4500-ab85-f265197a1340`.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` on the finished stack: clean. Each PR by itself also lints
  clean; after that run only a comment, one line in a rule file's header and links in the triage records changed.
- `python3 -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format` and `python3 scripts/check-agents-md.py`: no errors.
- `python3 -B scripts/test-gui-screenshot-batch.py`: 46 of 47 passed. The one failure is the same on main without this
  work (see the follow-ups).

Reused: nothing from before this plan.

Skipped:

- macOS. The one change to the app does nothing specific to a platform, and the pictures are kept for Linux only.
- The end-to-end, installer and other suites. The one behavior that changed is inside the naming dialog, which the app's
  library suite covers.
- The review of user-facing text, because no wording in the app changed.

### Review outcome

- **Code review, one independent reviewer per PR:** no bug in the changes. The reviewers found one medium problem (a
  test's description no longer said why its setup matters) and several small ones, all in tests, comments and
  descriptions. All are fixed in the PR they belong to. The one thing they noticed in the app is the input method gap
  described above. The fixes had no second code review; I ran the affected tests and deliberate mistakes again.
- **Review against the written rules:** the four PRs that edit a rule file and the whole stack were reviewed. The review
  of #6531 asked for two small fixes: the rule file of the launcher's search code now lists the rule about which
  Antigravity a model name picks, so that whoever changes the search is pointed to it (it was missing before this plan),
  and one test comment now names its rules instead of repeating them. A second review of those fixes was clean, and so
  were the others. No rule change needs your approval beyond what the plan lists.

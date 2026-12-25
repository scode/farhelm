## What this was about

Eight findings from code reviews about one of the project's own tools, the rule lookup (`scripts/spec-for`). Nothing
changes in the app. Reviewing agents use the tool in two ways: it lists which of the project's rules apply to a change,
and it checks the rules and their wiring for mistakes. In each finding it told the reviewer something wrong, or left
something out with at most a small hint. In most of them, the cost was that a change could be reviewed without a rule
that applies to it. The others gave false warnings, or let a reference to outdated rules pass.

You settled these findings on 2026-12-24 with one answer for 52 findings. The question was "How much should be spent on
faults in the maintainer's own tools?", and you chose "Fix what gives a wrong result, touches your own settings or gets
stuck, drop the rest". All eight are fixed.

**Follow-up reviews.** After a review, the author fixes what it found, and the tool lists what a second reviewer has to
read for that fix. That list had four faults:

- **A file that now needs more careful reading didn't say so.** When a fix turned a file from "scan the rule titles"
  into "read the summary", only the note at the top of the list named it. The file's own line looked like one the first
  review had covered. It is now marked "newly routed" on its line as well.
- **Some rules were missing.** When a fix gave a file a new reason to be read, the list could leave out the very rule
  that the reason was about. Some reasons also appeared twice, once marked as new and once not. The list now has every
  rule that the whole change needs from that file, and each reason once.
- **An edited module description was shown as it was before the edit.** This happened when the same fix also moved a
  file out of that module. The list now shows the current text.
- **A small note could hide that a module needed another look.** Whether a second review may wait until the final one
  depends on the tool saying that nothing new has to be read. If a fix added a changelog entry or a docs note and also
  changed a rule that the same module depends on, the tool said so wrongly, and the second review could be put off until
  the final one. That one would still have covered the edit. The tool now names the module. A fix that adds only the
  note still counts as nothing new.

**The checks.** These also had four faults:

- **A mistyped argument looked like a clean result.** If you gave the check for a change a file name instead of a
  commit, it answered with no warnings. It now stops with an error.
- **Taking rules away from a module hid the warnings about it.** If a change removes a group of rules from a module's
  description, code there may still cite those rules. The check for that change only counted these warnings. It now
  shows them.
- **Some references to the retired rule book went unnoticed.** Code must not cite the old rules, which are kept only as
  an archive. In the directories that still have an old rule file of their own, the check also let citations of the
  archived root one pass. It now reports them. There are none today.
- **Two common file names caused false warnings.** A rule about a user's `config.toml`, or about any `manifest.json`,
  was taken to mean an unrelated file in this repository. Those warnings are gone.

## Things you should know

- **On the main this was built from, the full check gives 376 warnings instead of 377, and still no errors.** Other
  plans change these numbers too. Three false warnings are gone: two about `config.toml` (R-T7RS3, R-TMZS8) and one
  about `manifest.json` (R-YDKKK). Two new ones appeared, and both are true (see the next section).
- **Any edit to a module's description now shows all its warnings of this kind, old ones too.** They are the ones about
  code that cites rules the module doesn't list. The reviewer has to tell the new ones from the old. For the module with
  the `farhelm` command (`crates/farhelm`) that was 69 warnings on the same main. The plan chose this over the
  alternative, which would have shown every warning about the module.
- **A rule about a file under `.cargo/`, in the review queue or among the test fixtures must now write the file's
  path.** With only the bare name, the check says nothing. A rule that says `.cargo/config.toml` in full is still
  checked.
- **A follow-up list can show a rule without its older reason.** If the first review already had that rule, the list
  still includes it, but may give only the reason that is new. In some of these cases the old tool did print the older
  reason. The older reasons are still listed when the whole change asks for a closer reading of the file than the fix
  alone does. The plan asked for this, and the tool's own description says so.
- **The mark "(base mapping)" in a follow-up list can be untrue for the whole change.** It says that a reason comes only
  from the module descriptions as they were before. The tool works that out for the files the fix changed. So the mark
  can stay on a reason that the rest of the change still gives. The file and its rules are listed either way, and the
  instructions for reviewers already say not to conclude from such a mark that a link between two modules is gone. The
  tool did this before, too, somewhat more often. I left it because none of the eight findings is about it, and an
  attempt to correct it made other marks wrong (see the review gate). The tool's description now says what the mark
  means.
- **Two more labels in a follow-up list can mislead.** "Newly routed" says that the file needs a new look, not that the
  reason beside it is new: an older main reason can carry it too. The tool's description says so. And in rare cases a
  reason that is gone lacks its "(base mapping)" mark: 3 entries in 300 random histories, against 13 before this plan. I
  left that because none of the eight findings is about it. The files are listed either way.
- **One part of a finding has no real case.** A deleted rule could lose its text when two lists were merged. The plan
  found no way to get there with a command, because a file with a deleted rule is always listed with its summary. The
  merged code handles it, and a direct test covers it.

## Open questions and possible follow-ups

Nothing here has to be decided now. The first item is the only open one that nothing else tracks: the three queued
findings wait for your triage, and the last two you have already dropped.

- **Five rules mention the install script, but someone who edits the script isn't given them to read.** Two of these
  warnings are new: how the script hands the locked part of an install to Farhelm itself (R-C9Q55), and which checksum
  file downloads are checked against (R-XK6S0). They didn't appear before because a test copy of the script made its
  name ambiguous. The other three were already reported. One matters in the same way: Mac app updates work only in the
  one place the script installs to (R-PVVC8). The remaining two hardly concern someone who edits the script: one only
  lists it among the setups that get best-effort support (R-HNJRC), and one names it only to say that it doesn't apply
  to it (R-Q86B5). The check for a change to the script does print all five as warnings, so a reviewer can still find
  them. I left them because the fix belongs in the module descriptions, and this plan changes none. No queued finding or
  plan covers them, so they stay as they are unless you ask for a follow-up. I would ask for one only for the first
  three.
- **Three related findings about this tool are still queued, waiting for your triage.** They were recorded at your
  request on 2026-12-24, while this plan was being written, and the plan says to leave that code as it is, so I did:
  - Listing the rules for a branch that is named like a folder still fails with an error
    (`spec-for-diff-fails-on-folder-named-branch.md`). The check command had the same problem, and there it is now
    fixed.
  - Removing a dependency from a module's description still hides the warnings it causes
    (`spec-for-hides-dropped-dependency-warning.md`). It is the same gap as the one fixed here for groups of rules, and
    the same small fix would do.
  - Asking about several parts of the product in one command answers only for the last one
    (`spec-for-keeps-only-last-part.md`).
- **Two findings about this tool stay dropped,** as you decided with the same answer. If a change makes a rule required
  reading and a later fix undoes that, the follow-up list doesn't mention it. And the check for undeclared links between
  modules can mistake test-only Rust code for shipped code, or the reverse, and so miss a warning or give a wrong one.

No TODO entry carries any of these.

## The PRs

- #6429: the four faults in the checks.
- #6430: the first three faults in follow-up lists.
- #6431: a note no longer hides a module that needs another look.

## Checks

Run now, on this machine. These are scripts that take seconds, so they ran directly and have no run ids:

- The tool's own tests (`python3 -B scripts/test-spec-for.py`): all passed on the final version, 226 on #6429, 232 on
  #6430 and 234 on #6431, each with that PR's own version.
- The new and changed tests against the tool as it was before each PR: they failed, as they should, and they cover all
  eight findings.
- The tool's check of the real repository (`python3 -B scripts/spec-for check`): 0 errors, 376 warnings.
- A script that a reviewer wrote to compare follow-up lists on random small repositories: 120 histories on the three PRs
  together, with no missing rule, no newly routed file without its mark, and no reason given twice. It counted the
  untrue "(base mapping)" marks described above. That was before the addition that was taken out again; the code is the
  same now.
- The instruction file check (`python3 -B scripts/check-agents-md.py`): 0 errors.

Skipped: every other test suite, because the PRs change only this tool, its tests and the triage records. No user-facing
text review, because no wording in the app changed.

## Review gate

- **Code review** (Opus at high effort, fresh context): one reviewer per PR, each of whom ran the tool and its tests.
  - #6429: no fault in the tool, one promised behavior that no test covered, and one test that could have passed for the
    wrong reason.
  - #6430: one fault, a reason that could still appear twice, once as dropped and once as new. Its reviewer also found a
    sentence in the tool's description that promised too much, and a test that didn't check its own starting point.
  - #6431: one case where the tool would wrongly ask for a new review, which no file in the repository can cause today,
    a part of the fix that no test covered, and a test that didn't check its starting point.
  - All of it is fixed. The correction to #6430 was reviewed once more. No code reviewer has read the other corrections,
    but the tests and the random comparison ran with them.
- **One addition made and taken out again.** The check of this report found the untrue "(base mapping)" mark described
  above. I added code to #6430 against it, and two reviewers each found that the addition mislabeled other reasons. The
  plan asks for a fresh look at the design before a second repair, and that reviewer advised taking the addition out. I
  did.
- **Spec-compliance review**: reviewed, then corrected without another review. One reviewer read the three PRs together,
  and confirmed that no rule had to change. It found one untrue sentence in the tool's description, about which reasons
  a follow-up list shows, and I took its wording. A second reviewer, who read the addition, found that wording still
  untrue in one case, and the sentence now has the second reviewer's wording. The reviewer who looked at the design
  supplied one more sentence, about "(base mapping)". The code is again the same as in the first of these reviews, and
  nobody has reviewed the final description since. No finding needed you. Both reviewers were new to the work and used
  my own model (Opus).

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521).
- After it: `tests-end-to-end` (#6461 to #6467); `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests`
  (#6483 to #6488); `voice-stops-and-sends` (#6477 to #6482); `keyboards-type-their-letters` (#6497 to #6501);
  `terminal-scrolls-and-draws` (#6512 to #6520); `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502
  to #6506); `tests-host-setup` (#6522 to #6528); `tests-gui-hosts-and-settings` (#6507 to #6511);
  `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store` (#6536 to #6539, #6541, #6543 and #6545).

None of the other plans changes this tool or its tests. The round's other changes to the written rules pass its stricter
checks.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts. Main had
gained approval dialogs (#6280, #6291, #6300, #6306, #6319 and #6321), actions on several sessions (#6308 to #6315,
#6317 and #6318), closing terminal tabs (#6337 to #6344), launch templates (#6292 to #6299), agents started through
wrappers (#6358 to #6367), session status and alerts (#6372 to #6375 and #6377 to #6383), ready checkouts (#6326 to
#6332) and the twelve plans of the round before this one, on what launches say, the message box, SSH sign-in,
uninstalling, reconnecting, host settings, how the app starts, app updates, the release tools and three sets of tests
(#6301 to #6459, with gaps). Otherwise main gained only bookkeeping: plans, and entries in the TODO.md list of decisions
to revisit.

#### The landing's review

One reviewer checked this plan against the written rules and read its code and tests for bugs. One more read all fifteen
plans and what main gained against each other. They worked by reading. They found no broken rule, no bug, and nothing
that needs a decision from you. I changed nothing in this plan apart from bookkeeping where both sides had added
entries. The landing's own reviews already used the new tool. The landing made small fixes in other plans of the round.
None touches this plan. No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- The numbers of warnings have moved with main. The tool now gives 374 warnings instead of 375 without this plan, where
  the report says 376 instead of 377. For the `farhelm` command's code it is 71 instead of the report's 69. The same
  three false warnings are gone, and the same two right ones are new.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. The one to know: five rules that mention
the install script are not shown to someone who changes that script. The landing's reviewers added none.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 4c05e318. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe. They change
tests, comments, a note for developers about key mapping, the text of two rules and six open review findings, and
nothing that the product does.

On the test worker (Linux on arm64):

- On commit 4c05e318: the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`; 2615 passed, and 2 are
  ignored by design (run f1775559-e625-4229-a3fd-d70027a0a030). The corrected test of leftover Tensorlake machines also
  passed by itself (run 5b8bd20e-d721-4c7b-ac16-da474a0d2bc9).
  `cargo clippy --locked -p farhelm-helm -p farhelm-gui --all-targets -- -D warnings` passed.
- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm:
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed. So did all unit tests of the desktop app,
  `cargo nextest run --locked -p farhelm-gui --lib`; 5929 passed, and the 19 others are ignored by design (run
  8d54142b-2b49-4050-add9-f85bd370827b). The tests around most of the fixes outside the app passed as well, 69 of 69
  (run fe7de3b8-4094-4bf4-aad7-bbdaab9b0e78). That selection was meant to include the corrected test of leftover
  Tensorlake machines and missed it, which the reviewers noticed. The run above covers it.
- On commit abd4010b, before the last fixes: the app's unit tests; 5928 passed and one failed, with 19 ignored by design
  (run 15f9c514-993c-48c5-b190-efffb6f9f57c). That is the test about the two forms for the Tensorlake key, which the
  notes of `host-commands-do-not-wait` explain. I corrected the test, and it passed in the later run above.
- Also on abd4010b: the unit tests of the supervisor (the part of Farhelm on each host) and of the code they share; 3101
  passed, and 13 are ignored by design (run c9e4076b-f8b1-496a-b3e9-f9abf2a34b05).
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. These results still count: in this code the later
  fixes change only comments and one test, which is among the 69 above.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 6cf66b85,
  before the last fixes: of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  930e6a37-426f-478c-98d8-21c19a566307). Every step of the second passed (run 89721dee-3135-40e3-afb5-490033be0b37).

On a rented cloud machine (Linux on x86_64), before the last fixes. The end-to-end tests and "all other test programs"
ran on commit abd4010b, the first run of the helm's tests on an earlier state, and the rest on commit 6cf66b85. The
later changes to what these runs cover are only to tests, comments, documentation and the text of rules, so the results
still count:

- All end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 665 passed, and the 114
  others are ignored by design or left out by that selection (run 3a6d1425-0b54-4c78-9c19-f4fa3df2d106). One of the 665
  checked nothing, because it needs zsh and the machine had none.
- That container test, `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed
  (run ac2c4a0b-6d89-4c39-80a2-6c381dededa1).
- All other test programs, among them those of the two small programs that keep agents and terminals running:
  `cargo nextest run --locked --workspace` without the end-to-end tests, the app, the desktop program and the unit tests
  of the helm, the supervisor and the shared code; 1022 passed, and the 52 others are ignored by design or left out on
  purpose, as said (run 9dd0e115-a568-4c9e-a873-576dc650aa62).
- The desktop program around the app, `cargo nextest run --locked -p farhelm-desktop`, 202 of 202 (run
  f9f9302f-2336-42a2-ac0e-4f47045efaf4), and its lints, with and without the feature that lets agents drive it.
- The tests of the outside code that Farhelm carries with changes of its own, the terminal emulator and the window
  toolkit, all passed (runs 5276e7bb-2607-428a-97b1-7e89c7a7b397, 12da6ab7-e0be-4829-8941-8e73a54a9bfc,
  44ab9b1c-b477-479f-b281-d4c85f56224b, fa96bc3b-8c0d-4d92-904f-32766f8a9d44 and f0e668ad-14f6-462a-99ef-de90eb2a3cc6).
- While I fitted the plans to main, a first run of 121 of the helm's tests had one failure (run
  7e196384-fb7f-48c0-92fd-9a652d6562ff). I had written the wrong word into a test that I adapted. It is fixed, and
  passed in the later run of the helm's tests.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm: the
  tests of the app, of the desktop program around it, of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6299
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51847653919.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 2c911ec3, before the last fixes.
  Nothing differs from the plans' own new pictures (run cd2b2ffd-cffa-4c0f-a31d-d451bafd135c). The fixes don't change
  how anything is drawn.
- These passed on 4c05e318: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- The tests of the project's own tools that this round changes: the rule lookup, `python3 scripts/test-spec-for.py`, 234
  passed (run 5fb5f8a9-7ad5-444b-879b-f7ff37f0dbad); the runner of the checks with real agents,
  `python3 scripts/test-run-harness-drift.py`, 35 passed (run 2050201d-a661-4018-a8bb-c44d6ce62c49); and
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) on the changed files names only files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account and a Mac that can be restarted, for the plans about them. Tests imitate the first.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.

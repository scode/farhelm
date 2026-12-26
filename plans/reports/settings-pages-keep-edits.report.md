## What this was about

Some messages in Settings were untrue, or stayed on screen after what they described was over. A save that failed could
also pull you back to its page while you were typing somewhere else. This plan settles eleven findings from code
reviews. In triage you decided on 2026-12-24 that an untrue message gets the smallest correction that makes it true,
that a message goes away with what it is about, and that your last choice wins while focus and typed text stay put. That
covers nine findings. A custom agent's Discard followed the council's opinion, which you accepted that day. The key
result was recorded without asking you, from your decision of 2026-11-24 about results whose key was replaced.

What changes for a user:

- **Notifications.** The footer said "Switches save right away", which is untrue for the switches of Blocked agents and
  ntfy alerts. It now names the cards that do, and the ones that wait for Save.
- **Checkouts.** The page said that changes from the command line or an agent show there right away. They don't, and it
  no longer says so.
- **Deleting a credential.** The form says "Deleting…" instead of "Saving…".
- **Discard.** For the file types and the voice preamble, it also removes the error of the failed save. "Saved" no
  longer comes back after you discard a later edit of the ntfy alerts, the file types or a checkout setting. That also
  holds in a host's own settings.
- **Closing Settings with Save.** A change you discard before its turn is skipped, the others are saved, and Settings
  closes. A discarded checkout setting or Tensorlake key used to stop it without a reason.
- **Custom agents.** Discard does nothing while the agent is being saved or deleted. A press right after Save used to
  put the old values back under the running save.
- **A failed save after you moved on.** Settings stays on the page you are on, with your search, focus and typed text.
  The error waits on its own page.
- **Two different Tensorlake keys.** The Tensorlake key can be changed on two pages, Credentials and Tensorlake. If you
  type a different key on each and close with Save, Settings asks which one you want. That message used to stay after
  you had emptied one field or made the keys the same. Now it goes away.
- **The result of a Tensorlake key test, save or clear.** "The key works." could stay on one of those pages after the
  key was replaced on the other. The result now goes away when the key changes there.
- **After a configuration import.** No old error stays beside an imported switch, idle time, appearance or link choice.

## Things you should know

- **A new red "!" in the list of pages.** A checkout folder or post-clone command that could not be saved is dropped, so
  its page has no unsaved-changes dot, and Settings could close without telling you. The list therefore marks Checkouts
  in red until you look at the page. Its hover help says "A save on the Checkouts page failed. Open it to see why." If
  you close Settings first, it shows the error instead, and the next Close closes, or asks about other unsaved changes.
  The other pages keep the text you typed and so their dot, and get no mark. The plan chose this. The triage entry had
  left a mark optional.
- **When you wait.** If you press nothing after Save, a failure still takes you to its page, as before.
- **Size of one fix.** The triage entry about key results says to stop and ask you if it goes over about 100 lines. It
  has 106 changed lines, 84 added and 22 removed, with its tests and rule text. I read that as about 100, and the agent
  that lands the plans agreed when it answered this plan's question.
- **A recipe being deleted.** If you close with Save while a recipe with unsaved changes is being deleted, Settings now
  skips that recipe and can close. If the deletion then fails, the recipe stays and those changes are lost. Before,
  Settings stayed open on the recipe. I accepted this because an ordinary Close during such a deletion already drops the
  changes without asking.

## Open questions and possible follow-ups

None that need you now. These are left over:

- This plan adds one rare case where Settings stays open without a reason. You start a Tensorlake key Test, save a key
  on the other page while it runs, and press Close. If the Test then fails and the save succeeds, Settings stays open,
  but the Test's error is already hidden because the key has changed. Before, the error was shown. I left it because a
  fix with its test would go well past the size limit above. The plan `host-commands-do-not-wait`, which is finished and
  waits to land, blocks the second key page during a Test, so the case can't happen once it lands.
- Settings can now close right after a key Test failed, if you discard that key's typed text while a closing Save runs.
  The error is on screen only briefly. I left it because a failed switch already behaves this way then, and no rule
  promises a stop.
- After Discard, the ntfy form and the checkout fields can still say that another change was already saving. The
  decision named only the file types and the voice preamble, so I left the other two alone.
- The Tensorlake page, and partly the Notifications and agent pages, still say that changes made elsewhere show there
  right away, although some of their settings are only read when the page opens. The finding covered Checkouts only.
- Search results still show "Switches save right away" for switches that wait for Save. The finding covered the
  Notifications page only.
- After a credential is replaced, its form says "Saving…" for up to 20 seconds more while the new token is sent to the
  hosts that use it. The finding mentions this, but the decision covers only deleting.
- In the list of hosts that need attention, the error of a failed "Always update" (which turns automatic host updates
  on) may stay after an import. A reviewer saw this in the code, and nobody has reproduced it. It is outside Settings,
  which is all this plan covers.

## The PRs

- [#6540](https://github.com/scode/farhelm/pull/6540/changes): the Notifications footer, the Checkouts remark and
  "Deleting…".
- [#6542](https://github.com/scode/farhelm/pull/6542/changes): Discard removes a failed save's error and an old "Saved".
- [#6544](https://github.com/scode/farhelm/pull/6544/changes): closing with Save skips a change you discarded meanwhile.
- [#6546](https://github.com/scode/farhelm/pull/6546/changes): a custom agent's Discard waits for its save or deletion.
- [#6547](https://github.com/scode/farhelm/pull/6547/changes): a failed save no longer pulls you back, and the red "!".
- [#6548](https://github.com/scode/farhelm/pull/6548/changes): a key's result goes away when the key is changed on the
  other page.
- [#6549](https://github.com/scode/farhelm/pull/6549/changes): the message about two keys goes away once they no longer
  differ.
- [#6550](https://github.com/scode/farhelm/pull/6550/changes): a configuration import takes old errors away.

## Checks run, reused and skipped

The plan was built, stopped for the wording review, and was then moved onto the newer `main`. None of the files of the
Settings dialog had changed there, and the move left every changed line of this plan as it was. A host's own settings
had changed, and they share the checkout field this plan corrects. I compared the two changes and found no
contradiction, and the tests of host settings are in the run below. Afterwards only the help of the red "!" changed. Run
after that, and passed:

- The 1081 desktop app tests of settings, hosts, checkouts, unsaved edits and running operations:
  `cargo nextest run -p farhelm-gui` with a filter for those tests, run `0e0aa00d-95d3-4a8d-a106-917bcd592951`.
- Every reference picture of the app: `scripts/check-gui-goldens.py`, run `968fbf4d-a22b-48a0-9fb2-40861443f6f7`. This
  plan changes two scenes, Notifications and the two Tensorlake keys, and adds one of the red "!". I looked at the three
  when I published them, before the move.
- `cargo clippy -p farhelm-gui --all-targets --locked -- -D warnings`, and `cargo check -p farhelm-gui --all-targets` of
  every PR on its own.
- `cargo fmt --all --check`, `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  the changelog check.

Reused from before the move. Since then only the help of the red "!" and the one test that quotes it changed. That test
passed in the run above, but was not tried again with the code broken:

- The new tests with the code they guard broken on purpose, in five sets. Every failure was an expected one. Runs
  `3d6785c8-e4cc-41a0-ae1d-e03f9ca05b22`, `5403d0b2-7acb-48a9-88e0-cb6d3aa79100`,
  `ba499ef0-ffda-4c64-b205-48ed061f5bc1`, `c0c780ed-a6f4-42ce-bf64-d76dd049da40` and
  `2667eafd-5339-4259-b773-6bf3e75902ab`.

Before the move, five tests failed in all and one run did not compile. Each was a mistake in this plan's own new tests,
corrected since.

One check fails, on `main` as well (`scripts/test-gui-screenshot-batch.py`, last run before the move): the list of
screenshot scenes lacks 102 older scenes. I left it, since none of them is from this plan. The scene this plan adds is
listed.

Skipped: the desktop app's other 4824 tests, because they cover parts this plan does not change, such as the launcher
and the terminal; and every other test suite, because this plan changes no code outside the desktop app. The app was not
started by hand, because the tests draw the real Settings dialog.

## The review gate's outcome

- Code review of each PR, done before the move and the new help text, and not repeated for them: nothing rated high, and
  some findings rated medium. The corrections got no second review, because they are the reviewers' own smallest fixes;
  I broke the corrected code on purpose again to see its tests fail. All findings are fixed except five that are listed
  as leftovers above: the rare key case, the "already saving" line after Discard, the remark about changes made
  elsewhere, the search results' footer and "Saving…" after a credential is replaced.
- Review against the product's rules, of the four PRs that change a rule and of the whole stack: one summary sentence of
  the new rule was too broad. It was corrected without another review of that PR, because only words changed, and the
  review of the whole stack that followed was clean. After the move I compared the rules that had changed on `main` with
  this plan's: none of them concerns what it changes, so that review was not repeated. The rule about Skip session
  confirmations changed only in the words you approved on 2026-12-24.
- Review of on-screen wording: the agent that lands the plans ran it over all eight PRs, on the model the rules
  prescribe, because that model's tool was signed out where this plan ran. It made one finding, which I took. The help
  of the red "!" said "on this page" while another page is open beside it, so it now names the page.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561).
- After it: `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole` (#6573, #6574 and #6576 to #6581);
  `launcher-environments-explain` (#6591 to #6599); `session-pane-cards-offer-help` (#6600 to #6605);
  `menus-and-help-stay-clear` (#6582 to #6589); `tests-direct-agent` (#6620 to #6623); `rules-terminal-and-agents`
  (#6606 to #6619); `rules-hosts-and-app` (#6624 to #6637); `rules-sessions-and-launching` (#6638 to #6647);
  `trash-counts-and-warnings` (#6671 to #6674 and #6681); `rules-reach-their-code` (#6691 to #6695).

Three of the other plans meet this one:

- `rules-terminal-and-agents` writes down that closing Settings while a recipe is being deleted drops that recipe's
  unsaved edits. This plan builds the same (see "A recipe being deleted" in the report). Both changed the rule on
  closing Settings (R-NS0X3), and it now names both exceptions.
- `rules-reach-their-code` moves the rule about the two Tensorlake key forms to another file. The text is this plan's
  newer one.
- `rules-sessions-and-launching` writes down that a choice being saved applies nowhere else until it is saved. That
  agrees with this plan.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps), and seven PRs of the round
before that one. `host-commands-do-not-wait` and `replaced-key-keeps-sandboxes` had changed the same code for saving and
for the Tensorlake key, so I joined four of the PRs by hand (#6544, #6547, #6548 and #6550). A page's Save now does
both: it asks about a typed key that belongs to another Tensorlake account, and leaves you on your page when something
fails after you moved on. While I checked the round, main also gained #6706 and #6709, which record reviews, TODO
entries and opinions of the product council, and #6708, which corrects the words of one refusal about configuration
imports. The rest that main gained is a change for dictation apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found no broken rule, no bug, and nothing that needs a decision from you. They read the joined parts with
particular care.

Main and this plan had both added to one file of rules about Settings, and together they were over its size limit. I
shortened five of the summaries there without changing what they say (#6550). My first version of the joined code left
one new test out of step with main. I fixed that before the reviews. The landing made small fixes in other plans of the
round. None changes this plan. No new words appear on screen because of the landing, so the wording review was not
repeated.

#### What changed in the report

- **The first open point is gone.** The report describes a rare case in which Settings stays open without a reason, and
  says it can't happen once `host-commands-do-not-wait` lands. That plan has landed. While a Test of a Tensorlake key
  runs, the other page for the key can't be used.
- "None of the files of the Settings dialog had changed there" was true of the executor's own move, not of the landing's
  rebase, as said above.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's other leftovers still stand, with the reasons given in the report. A reviewer named one limit that the
report doesn't: if you close Settings with Save, go on typing elsewhere, and a save is refused, Settings still jumps to
the refused page and takes the keyboard focus. Your text is kept. The plan left this out on purpose and covers only a
page's own Save. It is in the review queue as `refused-close-save-pulls-user-back.md`, waiting for triage.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 97ee7bdf, on top of
what main gained while I checked: #6706, #6708, #6709 and bookkeeping of plans. None of the runs below includes those.
#6708 changes only the words of one refusal and its release entry, in files that this round doesn't touch, and no test
of this round quotes that refusal. Merging gives the commits new ids. "The fixes" below are the landing's own, made
after the first reviews. The notes of these plans describe them. One changes what the app does: which addresses in the
terminal are links. The others change comments, tests, the text of rules and a release entry.

On the test worker (Linux on arm64):

- On commit 97ee7bdf: the tests of the terminal's text model, which decides what is a link,
  `cargo nextest run --locked -p farhelm-grid-model`; 146 of 146 passed (run 637bdbdd-33d7-4e9e-97b9-5a5afe043dc3).
- With two deliberate mistakes in the code for links, the test of long addresses fails, as it should (runs
  3d98059c-7906-46dc-9b0e-85c280919ad9 and 3b6d55fd-c655-4e52-a670-2d9931561665). Without them it passes (run
  3cf6c1b8-050f-4e43-b61f-ef664f92f0b8).
- On commit 47c68c16, which differs from 97ee7bdf only in one rule, one comment, that test and a release entry: all unit
  tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6130 passed, and the 19 others are
  ignored by design (run 013cdbc8-bc8f-41b2-9c54-97d67a5c85d1).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 520ba46e,
  before the fixes. Of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  685bef50-75a9-4ad2-b864-46ef9cbc7436). Every step of the second passed (run 008b01e3-709c-48aa-b35e-154db50634a0).
  Neither has a step about links.

On a rented cloud machine (Linux on x86_64), on commit c279e0b3, before the fixes. Outside the app, they change only
comments and the text of rules, and the text model was tested again as said above:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7624 passed, one failed,
  and the 180 others are ignored by design (run 9cffc016-b91c-4562-8e9c-b70d12e53c11). The end-to-end tests are among
  them, also the one that builds a real container image. One of those that passed checked nothing, because it needs zsh
  and the machine had none.
- **The one failure is a fault in a test, not in this round's work.** The test is
  `github_checkout_dispatch_paths_preserve_authority_and_require_configuration`. It lets the program that keeps a
  session's terminal refuse to start, and checks that Farhelm reports the refusal. Its stand-in for that program
  sometimes ends before Farhelm can look at it, and Farhelm then gives another reason. I ran the test 400 times as it is
  on main, and it failed 164 times. With a stand-in that first reads what Farhelm sends it, it failed in none of 400.
  The ids of these two runs were not kept. No plan of this round changes that test or its stand-in, so I left it. After
  the round I will record it in FLAKES.md and TODO.md, with that fix.

Two earlier runs, while I fitted the plans to main, had failures of my own making, which are fixed. Two of 965 tests
around the joined code still expected what one side alone did, and once the app's tests did not compile (runs
9fa8524a-dd8a-4690-8b5f-ea2dffbc37a2 and c42300e3-dc5a-44ad-a435-68b7d02a28d0). All of these tests are in the later run
of the app's tests above.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit 47c68c16, which differs from 97ee7bdf as said above: the tests of the app, of the desktop program around it,
  of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6506
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51871181232.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 65dd9589, before the fixes. Nothing
  differs from the plans' own new pictures (run 3f81641f-3660-445e-9721-e84383eb42fc). The fixes don't change how
  anything is drawn.
- These passed on 97ee7bdf: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The first of them also passed at each of the
  round's 118 commits.
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app, passed on commit
  753e20b1, an earlier state of the round. Since then the tool has not changed, and in the app's own code only comments,
  rule text and one test have.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- The tests of the installer. Of what they cover, the round changes only a comment.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.

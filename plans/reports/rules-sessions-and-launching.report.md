### What this was about

Fourteen review findings said that Farhelm's written rules about launching, restarting, deleting and listing sessions no
longer matched the app, contradicted each other, or left out a gap you had accepted. On 2026-12-24 you decided to accept
five gaps and write down why, and to correct the other nine rules. This plan does both. The app behaves exactly as
before: only rule texts, their history, comments, one test check and test descriptions changed.

### Things you should know

**The gaps the rules now accept, with the reasons**

- **A folder can end up on another machine.** The launcher ties a folder to its machine when it comes from a host's
  history, from a template that names the host, or, in New, from the open session. A Clone's own folder, one you browsed
  to or typed, and one from a template that names no host aren't tied. If the host's entry comes to mean another machine
  while the launcher is open, Launch uses the same path there, if it exists. The rules for New's preselected host now
  say the same: once New is open, it follows its host entry. The reason: accepting a new machine keeps the entry one and
  the same host.
- **Words after a bare `--` in Custom flags are sent again on every Restart.** The reason: they are your own words, and
  Farhelm passes them on without interpreting them. Nobody tried what each agent does with them then, so the rule says
  only that an agent may take them as a new message or refuse to resume.
- **Restart can stop the agent and then refuse.** That happens if the agent switched conversations while Restart ran.
  Pressing Restart again resumes the new conversation. If the agent had not saved it yet, there is no Restart on offer,
  except for Claude, which then starts afresh. The reason: checking once more just before the stop would only make the
  gap smaller.
- **A new Grok conversation can be ignored after the computer's clock was set back.** Restart then resumes the earlier
  one, and nothing says so, until Grok starts or loads a conversation with a later time. The reason: going by the order
  in which reports arrive would risk accepting late ones.
- **A tab opened while a question about closing tabs is on screen, such as Delete's, closes with the others.** The
  reason: you can't type into a tab while the question holds the keyboard. There may be a narrow exception; see the
  follow-ups.

**An accepted gap in what your answer covers lasts longer than the rule said**

- Suppose a question to stop or delete several sessions, or the Replace with launcher, is open, and an agent that
  Farhelm runs directly, without a terminal, fails again with the same words. Your answer then also covers the newer
  failure, so a session can be stopped, deleted or replaced although you weren't shown that it failed again. The rule
  said that this lasts one frame. It really starts one frame after the new failure and lasts as long as the question or
  launcher stays open. The app always did this.

**One principle for settings**

- A control may show your new choice while it is being saved, and that choice applies nowhere else until it is saved.
  The exceptions are layout: the sidebar's width, the terminal's text size, the list's Compact view, collapsed groups
  and the expanded host list. The app applies these at once on purpose.

**Where the final texts differ from the plan**

- **Restart that refuses after stopping the agent (R-BPTZ2).** The text you approved said that Restart also refuses when
  Farhelm changes what it recorded for the same conversation. Since then another plan landed that makes one such change
  harmless: when only the form in which the same Claude conversation is stored changes, Restart goes on. I added that
  exception, because the two rules would otherwise contradict each other. What you accepted is unchanged.
- **Restart with, when Claude saved nothing (R-KFY26).** Restart with then runs the new launch's start command, not the
  old one's. The rule had lost that sentence. I reworded it to fit a paragraph that the other plan had rewritten.
- **New's preselected host, in a second place (R-4B1P8).** The plan listed this technical rule as one to keep. It
  repeated the old promise about New's host, so it now says, as your approved text does, that the check is made when New
  opens.

One finding, about "Pick" instead of "Choose" in a quoted message, was already fixed by an earlier plan. Only its
bookkeeping was left.

### Open questions and possible follow-ups

- **The reason for the late tab may not hold in one case.** Suppose you press Replace on a session with open tabs, agree
  to close them, and the host then asks about YOLO. That second question seems to leave the keyboard free. A tab opened
  at that moment could be typed into and would still close when you answer. Two reviewers found this by reading the
  code, and nobody tried it. I left it because you approved this exact sentence, and because closing the hole would
  change the app, which this plan doesn't do. I recommend a small fix that lets the YOLO question hold the keyboard too.
- **One piece of advice has no test.** When an agent in a session made by an old Farhelm version runs
  `farhelm spawn --inherit-agent`, Farhelm refuses and advises starting the new session with its own command. The test
  checks the refusal, not the advice. I left it because the plan asked only for a test of the advice that
  `farhelm agent clone` gives, and this one is in another component, whose rules would all have needed a review for one
  line.
- **Pressing Enter on the launcher's real Agent or Command tab has no test.** Only the shared tab strip's behavior is
  tested. I left it because it is a new test for something this plan didn't change.

### The PRs

Each one only corrects rules, and comments that repeat them:

- #6638: which launch folders stay tied to their machine.
- #6639: Duplicate in the Templates editor counts as inside the editor, for where the keyboard goes afterwards.
- #6640: the launcher's tabs are the shared tab strip.
- #6641: words after a bare `--` are sent again on Restart.
- #6642: the two accepted Restart gaps, what Restart with runs when Claude saved nothing, and what follows when a Delete
  in a sandbox or container answers that it is still deleting.
- #6643: which advice each refusal gives for a session from an old Farhelm version. An agent that asked for a copy is
  pointed only to Clone, since Replace with would delete the original. This PR also has the one changed test check.
- #6644: a refused Replace may or may not have made its new session already, and how long the accepted gap above lasts.
- #6645: why a tab opened after a question closes with it.
- #6646: the principle for settings that are being saved.
- #6647: a session list that was cut says "list truncated", as the rules now quote. They also no longer promise a
  warning about an unsupported filter: today's app applies the list's filters or refuses the request.

### Checks

Run now:

- `cargo nextest run --locked -p farhelm-helm --lib -E 'test(clone_of_a_legacy_source_is_refused_with_a_remedy)'`, the
  one test whose check changed: passed, run `8e35816a-57c6-4681-844b-f69e2e8051fe`. Afterwards only comments changed in
  that crate.
- `python3 -B scripts/spec-for check`: no errors, and the same warnings as before the plan.
- `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python -B scripts/check-test-sleeps.py` and `cargo fmt --all --check`: no errors.
- `dprint check`: complains only about files that main already has unformatted.

Skipped, with the reason:

- All other tests, and clippy: apart from that test, only documents and comments changed.
- The user-facing text review: no words on screen changed.

### Reviews

- **Code review** (Opus, high effort), once per PR. Its one real finding was the contradiction about how Claude
  conversations are stored, above. The rest were inexact comments, missing test references and a commit message that
  claimed too much. All are fixed.
- **Spec-compliance review**, once per PR and then on the whole stack. Per PR it asked for one fix, in #6638: the rule
  about New's preselected host, named above. A limited second review of that fix asked for one more entry in the list
  that says which rules apply to which code, and a third found nothing further. The other nine PRs were clean, and so
  was the whole stack. After it, only links to the PRs were added to the record of settled findings.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole`
  (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to #6599); `session-pane-cards-offer-help`
  (#6600 to #6605); `menus-and-help-stay-clear` (#6582 to #6589); `tests-direct-agent` (#6620 to #6623);
  `rules-terminal-and-agents` (#6606 to #6619); `rules-hosts-and-app` (#6624 to #6637).
- After it: `trash-counts-and-warnings` (#6671 to #6674 and #6681); `rules-reach-their-code` (#6691 to #6695).

Three of the other plans meet this one:

- `host-setup-questions-hold` changes the rule on what a control shows while a choice is being saved (R-H800G): a host's
  open menu keeps the words it opened with. I joined that with this plan's principle (#6646).
- `session-pane-cards-offer-help` can move the question about starting without approvals from the session's row to the
  open session. This matters for the late tab; see below.
- `settings-pages-keep-edits` changes rules about failed saves. They agree with this plan's.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps). While I checked the round,
main also gained #6706 and #6709, which record reviews, TODO entries and opinions of the product council, and #6708,
which corrects the words of one refusal about configuration imports. The rest that main gained is a change for dictation
apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found one text that was not quite true, which I corrected. Nothing needs a decision from you.

The text is the technical rule on New's preselected host (R-4B1P8, #6638). It said that New compares the host with what
Farhelm noted when you selected the session. Farhelm notes nothing then. The rule now says what the app does: when New
opens, it compares the machine recorded for the open session with the one recorded for its host. What you approved is
unchanged.

Three fresh reviewers then read all the corrections that the landing made after the first reviews. They confirmed the
new text. No new words appear on screen because of the landing, so the wording review was not repeated.

#### What changed in the report

- **The first follow-up, about the late tab, is not a problem.** The report supposes that you can open a tab while
  Farhelm asks about YOLO after a Replace. You can't: while that question is open, the app refuses New terminal, both
  its button and its shortcut. One reviewer found this in the code and I checked it. The other three had thought that
  the follow-up still stood. So the reason you approved holds, and the suggested fix isn't needed.
- "The other nine PRs were clean, and so was the whole stack": that was before the rule on saving was joined at landing.
  The landing's reviewers read the joined text.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's two follow-ups about missing tests still stand, with the reasons given in the report. The landing's
reviewers added none.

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

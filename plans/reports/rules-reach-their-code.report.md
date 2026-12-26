## What this was about

Nothing changed in the app. This plan is about the lookup that agents use before they change Farhelm's code: they ask
which written rules apply to a file, and read those. Fourteen findings in the review queue showed that the lookup left
rules out, or that a rule pointed to the wrong place. Someone changing how Farhelm connects to a running terminal, for
example, was not shown the rules about deleting and restarting sessions. The risk is that such a change breaks a promise
to users that its author never saw. On 2026-12-24 you decided to correct wrong or contradictory rules, in the rules
only, which covers thirteen of them. The fourteenth, on the launcher's list, came under your decision to fix what gives
a wrong result. All fourteen are done.

- **Missing entries.** Each part of the code lists the promises it keeps and the other parts it uses, and the lookup
  follows those lists. I added what was missing for the session list, for the parts of the supervisor that start, stop
  and reconnect to sessions and pass them credentials, for the launcher, and for the ten-minute limit on dictated
  recordings. One list had the opposite fault: the one for the dialogs in which Farhelm asks you something claimed every
  rule about terminal tabs, though only two concern it.
- **Rules in a file that the lookup doesn't show.** Earlier splits had moved rules into the files of smaller parts,
  although the larger part around them follows those rules too. Twelve rules are back in the shared files of the session
  launcher and of Settings, and six in the one for the supervisor's core. Two more moved to files that the core's lookup
  includes. The texts of these rules are unchanged.
- **Wrong references.** Five references to the rule about ending a terminal's processes named the file it was in before
  a split.
- **One rule that didn't say what it allows.** If a session is deleted while it restarts, Farhelm has to clean up what
  the restart started. For an agent that Farhelm integrates directly, without a terminal, it cleans up less. The rule
  (R-9A5TQ) said so only in passing and referred to another rule for the reason, which gives none. It now says so
  itself. If the session were deleted during the restart and the new agent failed to start, that agent could keep
  running with nothing recorded to clean it up later. If the new agent did start, the previous run's host process would
  be left running, and a failure to end the new one would not be reported. This is accepted because Delete waits until a
  restart is finished, and a failed create can only remove a session that was never restarted, so no known path leads
  there. The app's behavior is unchanged. I checked this against every place in the current code that deletes a session.

## Things you should know

- **Some entries go beyond the findings.** While checking the same lists the reviewers and I found a few more gaps of
  the same kind, and I closed them: the rule about Stop for the terminal connection, two rules about Delete for the code
  that starts sessions, one missing link between two parts of the supervisor, and the second rule for the dialogs. I
  also moved the rule on when a restart checks a Codex or Grok conversation, which one finding had named but the plan
  had not listed.
- **One rule went elsewhere than planned.** The rule on conversation reports (the message in which an agent tells
  Farhelm which conversation it is in) that arrive before a session is ready had been moved by another change in the
  meantime. I put it where both parts that follow it are shown it.
- **Some of the work was already done.** Other changes had added several of the missing entries (the one for templates,
  for example) and corrected a sixth wrong reference before this plan ran. I left those as they were.

## Open questions and possible follow-ups

Nothing here blocks approval. The first is already in the review queue, recorded at your request on 2026-12-24. The
others are not in the queue or in TODO.md.

- **A few launcher rules still don't reach the file that draws the launcher.** That file also has a part in at least
  four rules that stay with the launcher's smaller parts (R-RJ347, R-SSYB3, R-N11WK, R-GCKJP). The plan decided this:
  moving every rule that the file touches would undo the split. The finding in the queue
  (`launcher-rules-not-shown-for-view`) suggests splitting the file instead, or stating what it must keep in the search
  part's public rules.
- **Three rules on how a conversation report is accepted or rejected are not shown to someone changing the checks for a
  single agent** (R-BT97N, R-3ZMF0, R-E88T9). No finding named them. Unlike the gaps I closed, adding an entry would not
  help: the lookup shows only another part's public rules, so the three would have to move out of the part that mainly
  follows them.
- **Someone changing the database code is not shown three rules** on how Farhelm stores which agent process a session's
  conversation reports may come from (R-9KS5Z, R-DAA2M, R-ARM0G). That was so before this plan. The finding asked only
  that the supervisor's core be shown them, so I left it.
- **The launcher's shared file is nearly full.** It has about 600 bytes left of its 20 KB limit. The next plan that adds
  a rule there has to shorten something or record an exception. Shortening rules was outside this plan.
- **Wrong references could be found automatically.** A reference names a rule and its file, and nothing checks that the
  rule is in that file. The five corrected here would have been caught by such a check. The plan excluded changes to the
  lookup tool, so I didn't add it.

## The PRs

- [#6691](https://github.com/scode/farhelm/pull/6691/changes): the supervisor's and the session list's entries.
- [#6692](https://github.com/scode/farhelm/pull/6692/changes): the entries for the launcher, the checks of each agent's
  conversation reports and the dictation limit, and the narrower list for the dialogs.
- [#6693](https://github.com/scode/farhelm/pull/6693/changes): the shared rules on conversation reports.
- [#6694](https://github.com/scode/farhelm/pull/6694/changes): the launcher's and Settings' rules.
- [#6695](https://github.com/scode/farhelm/pull/6695/changes): the references, and the rule about a session deleted
  while it restarts.

## Checks run, reused and skipped

- `scripts/spec-for check --warnings`, after every PR: 0 errors and no new warning. 368 warnings remain, against 374
  before.
- `scripts/spec-for` on each file that a finding names: the missing rules are now listed.
- `scripts/check-agents-md.py`: passed.
- Reused: none.
- Skipped: all builds and tests, because only rule files, their history and the review queue's records changed. The
  review of user-facing texts, because no text in the app changed.

## The review gate's outcome

- **Code review**: each PR was reviewed by a separate Opus agent at high effort. None found anything above medium
  severity, and everything that needed a fix is fixed. The code reviewers did not look again after those fixes, but the
  spec-compliance reviews below ran on the fixed text.
- **Spec-compliance review**: each PR was reviewed on its own, and then the whole stack. On single PRs the reviews asked
  for a few more entries and more exact introductions, which I fixed. For #6691, a second, narrower review checked the
  fixes, and its own one finding is fixed too. The whole stack was then reviewed clean by four reviewers, apart from the
  missing PR numbers in the record of settled findings, which I filled in and checked locally. Nothing needed your
  decision.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole`
  (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to #6599); `session-pane-cards-offer-help`
  (#6600 to #6605); `menus-and-help-stay-clear` (#6582 to #6589); `tests-direct-agent` (#6620 to #6623);
  `rules-terminal-and-agents` (#6606 to #6619); `rules-hosts-and-app` (#6624 to #6637); `rules-sessions-and-launching`
  (#6638 to #6647); `trash-counts-and-warnings` (#6671 to #6674 and #6681).

This plan changes only the lists and files from which the lookup takes its rules. Eight of the other plans change some
of the same rule files, and both sides are kept everywhere. Two cases are worth naming:

- `settings-pages-keep-edits` had reworded the rule about the two Tensorlake key forms that this plan moves. The moved
  text is the new one.
- `terminal-links-open-whole` adds one of the missing links between two parts of the supervisor that this plan was going
  to add.

Main had gained the last six plans of the round before this one (#6489 to #6545, with gaps), which are mostly tests.
While I checked the round, main also gained #6706 and #6709, which record reviews, TODO entries and opinions of the
product council, and #6708, which corrects the words of one refusal about configuration imports. The rest that main
gained is a change for dictation apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found one problem with the order of landing, which I fixed. Nothing needs a decision from you.

The rules about Settings have a file that starts with a short summary of each rule. In this round these summaries grew
over the size limit that they have of their own. This plan gave them an exception, but only in its fourth PR, so the
check of the rules would have failed on main until then. The exception now comes with `rules-terminal-and-agents`
(#6608), and this plan only words its reason (#6694). The check passes at every one of the round's 118 commits.

I also corrected the description of #6691, which counted the link above as this plan's. Three fresh reviewers then read
all the corrections that the landing made after the first reviews. They had nothing to add here. I corrected the
description of #6691 without another review. No new words appear on screen because of the landing, so the wording review
was not repeated.

#### What changed in the report

- Of the entries that "go beyond the findings", "one missing link between two parts of the supervisor" now comes from
  `terminal-links-open-whole`.
- "The launcher's shared file is nearly full" still holds, with 624 bytes left. The file for Settings is now fuller,
  with 245 bytes left.
- "374 before" is the number of warnings on the older main. It is 373 on the newer one, and still 368 afterwards.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. The landing's reviewers added one: the next
plan that adds a rule to the shared file for Settings also has to shorten something or make another exception. I left
it, because the file is still within its limit and shortening rules is outside this plan.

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

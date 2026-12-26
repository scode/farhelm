## What this was about

Twelve findings in the review queue about tests of the app's connection to its helm and of the helm's connections to
hosts. In each, a protection could have broken without a test noticing. On 2026-12-24 you gave one answer for all 189
findings of this kind: repair the tests that have an obvious fix and guard real behavior, and drop the rest. This plan
covers twelve of those to repair, and all twelve are done. Farhelm itself does not change, and there is no release note.

A test now fails if one of these stops being true:

- **Sending files.** The app never follows a redirect while it sends a file, so it can't take another server's answer
  for its helm's. An uploaded file's name reaches the host as the user wrote it, also with an accented letter.
- **Exporting a configuration.** If the export can't be put in place, you get the error, what was there stays as it was,
  and no partial file with possible credentials is left in the folder.
- **The app against a real helm.** A configuration can be exported, inspected and imported again. The lists of SSH
  sign-in questions, finished SSH sign-ins and custom agents arrive readable. They are empty in this test, and other
  tests check their entries. If someone adds a list to the live updates, the test that compares them stops compiling
  until the list is named there.
- **SSH sign-in.** The app can read every field of a sign-in question and of a finished sign-in, and the finished one is
  filed under its own attempt.
- **Tunnels.** An agent's request to open a web page through a tunnel, already approved, is refused if the host has
  reconnected since. No tunnel appears and no browser opens.
- **Hosts left alone.** A host that was removed or set aside is not contacted again, and after Farhelm shuts down no
  host is. A stopped container is started automatically only once each time it stops, and one whose setup isn't finished
  is not started at all.
- **"Sign-in needed".** A leftover mark on a host that isn't waiting for sign-in goes away at the next connection
  attempt, without a press of Retry.
- **Phone alerts.** A session that needed you only for an instant sends none.
- **Creating a session from an agent** gets the long wait that allows a sandbox to be built.
- **The app's own terminal tests** run against a stand-in for the terminal connection, which now reports the end of old
  output once per attachment, as the real one does.

One finding was about a rule. It said that a host's state and its connection are always read together, and named a test
as its whole protection. That test can't see every way to break it. The rule now says which part rests on review, as the
triage outcome asked.

## Things you should know

- **Each repaired test was seen to fail.** I took away the protection it guards, watched the test fail, and restored the
  code. No repaired test found a fault in Farhelm itself.
- **The test of the state and connection pair still can't catch every fault,** and the rule now says so. The triage
  outcome that followed from your answer asks for that, instead of a test that would catch the fault only sometimes.
- **The configuration test covers one launch template,** exported and imported without credentials, on a helm without
  other hosts. Bundles with credentials and hosts are covered only by the tests on each side alone, as planned.
- **Two rule files gained a reference the plan did not list.** The rule that answers to SSH sign-in questions are never
  logged (`R-9AFPY`) already covered the app's connection to its helm, but the rule files for the two ends of that
  connection didn't list it. Now they do, so whoever changes that code is shown the rule. The rule itself is unchanged.
- **The finished sign-in is checked without a real one.** The test helm can't finish an SSH sign-in, so the test gives a
  made-up result to the code that prepares the list for the app. The plan chose this over building a sign-in service for
  the test.
- **Following a redirect would do something else than the plan said.** The plan feared that the file and the sign-in
  secret would go to the other server. From reading the network libraries, neither would. The app would take that
  server's answer for its helm's, and could report an upload as done that never was. The test's description says that.
- **Tests that a host is not contacted, or a container not started, used to check too early.** They now wait long enough
  for a wrong attempt to happen. That includes the test for a container whose setup isn't finished, which the plan
  covered only in general terms.

## Open questions and possible follow-ups

Nothing here blocks approval, and all twelve findings are settled.

- **No rule says that the app follows no redirects when it sends files.** The code does this, and now a test guards it.
  Farhelm's other clients that handle secrets have such a rule. I left it out because a new rule about which servers the
  app trusts needs your approval, and the plan did not ask for one.
- **The rule about "Sign-in needed" names the test for a leftover mark, but doesn't say that such a mark is cleared**
  (`R-MX1T3`). The code does it. I left the rule alone: the gap is older than this work, and none of these PRs touches
  its file.

## The PRs

- [#6553](https://github.com/scode/farhelm/pull/6553/changes): redirects, and exports that can't be put in place.
- [#6554](https://github.com/scode/farhelm/pull/6554/changes): the stand-in for the terminal connection.
- [#6555](https://github.com/scode/farhelm/pull/6555/changes): the app against a real helm.
- [#6556](https://github.com/scode/farhelm/pull/6556/changes): hosts and containers left alone, the sign-in mark, and
  the rule about a host's state and connection.
- [#6557](https://github.com/scode/farhelm/pull/6557/changes): a tunnel request after the host reconnected.
- [#6558](https://github.com/scode/farhelm/pull/6558/changes): SSH sign-in in the live updates.
- [#6559](https://github.com/scode/farhelm/pull/6559/changes): an uploaded file's name.
- [#6560](https://github.com/scode/farhelm/pull/6560/changes): the phone alert test.
- [#6561](https://github.com/scode/farhelm/pull/6561/changes): the wait for an ordinary create.

## Checks run, reused and skipped

Run, and passed:

- All tests of the app's client, the shared types, the desktop app and its terminal grid, and the helm's tests of host
  connections, tunnels, the app's connection, uploads and phone alerts: 6,843 passed,
  `cargo nextest run -p farhelm-helm-client -p farhelm-proto -p farhelm-helm -p farhelm-gui -p farhelm-grid-model` with
  a filter for the helm (recorder run `55a61a1f-2967-47a0-9d89-bc4cb39f71eb`). Afterwards only comments, links in the
  triage archive and the two rule references changed, so I did not repeat it.
- `cargo clippy -p farhelm-helm-client -p farhelm-helm -p farhelm-proto --all-targets -- -D warnings`.
- `cargo check --tests` on those three packages for every PR by itself. The last PR is the finished stack.
- `cargo fmt --all --check`, `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  the changelog check, on the final code.

Failed on purpose, with the protections taken away (recorder runs `a60c4beb-1df1-48d5-bd19-8ef950f4b41c` and
`6fc337e0-2fdf-40c5-ab33-ff2abd9af420`): every repaired test, at the check meant to catch the fault, with one exception.
The phone alert test noticed it one check later, because the alert is sent in the background. The old version of that
test passed with the same fault (`a9978139-9eb4-444b-9d50-50751d5b8b56`). After these runs only comments in the tests
changed.

Three of these tests failed their check and then ran into the five-minute time limit instead of ending. The two against
a real helm hung only because of another fault I had put in at the same time. Without it, they fail the same check and
end at once. The upload test does the same whenever its check of the name fails, because its pretend host is then gone
and the request keeps waiting. It did that before this work too. I left it, because it only delays the report of a real
failure.

Skipped:

- The comparison of the app's pictures, because nothing it draws changed.
- The other test suites and the installer, because no code outside tests changed.
- The review of on-screen wording, because no text in the app changed.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): no blocking finding, and everything it raised is
  fixed. The ones that mattered:
  - The phone alert test looked for the alert before the moment it would be sent. It now looks after that.
  - The test that compares the live updates accepted a list that had arrived unreadable. It no longer does.
- **Spec-compliance review:** the PRs that edit a rule file and the whole stack were reviewed. The review of the whole
  stack asked for the two references named above and for one comment to cite a rule instead of repeating it. Both are
  fixed, and a second review of just those changes was clean. The three planned rule edits are as the plan approved
  them.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680).
- After it: `settings-pages-keep-edits` (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to
  #6571); `terminal-links-open-whole` (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to
  #6599); `session-pane-cards-offer-help` (#6600 to #6605); `menus-and-help-stay-clear` (#6582 to #6589);
  `tests-direct-agent` (#6620 to #6623); `rules-terminal-and-agents` (#6606 to #6619); `rules-hosts-and-app` (#6624 to
  #6637); `rules-sessions-and-launching` (#6638 to #6647); `trash-counts-and-warnings` (#6671 to #6674 and #6681);
  `rules-reach-their-code` (#6691 to #6695).

None of the other plans changes what these tests check. `rules-hosts-and-app` rewords rules about hosts that some of
them cite, and `rules-reach-their-code` adds entries to the same lists of rules. Both sides are kept.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps), and seven plans of the round
before that one, among them those on app updates, on how the app starts and on host settings (#6393 to #6459, with
gaps). They changed several of the files under these tests: the helm's host connections, its tunnels, and the messages
between app and helm. No line of this plan had to change. While I checked the round, main also gained #6706 and #6709,
which record reviews, TODO entries and opinions of the product council, and #6708, which corrects the words of one
refusal about configuration imports. The rest that main gained is a change for dictation apps on a Mac (#6675), a test
fix (#6676) and bookkeeping.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found no broken rule, no bug, and no repaired test that would pass without what it guards. The test of a
host's state and connection still can't catch every fault, as the report says. They also confirmed that the two
references the plan had not listed, for the rule that sign-in answers are never logged, are right.

I changed nothing in this plan apart from bookkeeping where both sides had added entries. The landing made small fixes
in other plans of the round. None changes this plan. No new words appear on screen because of the landing, so the
wording review was not repeated.

#### What changed in the report

- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's two follow-ups still stand, with the reasons given in the report: no rule says that the app follows no
redirects when it sends files, and the rule about "Sign-in needed" doesn't say that a leftover mark is cleared.

The executor also left one weakness that is older than this work, described in the report under the checks. If the
stand-in host in the upload test finds something wrong, the test reports it only after five minutes. A landing reviewer
noted it too. I left it as well, because it delays a failure and hides none.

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

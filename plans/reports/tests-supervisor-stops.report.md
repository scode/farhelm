## What this was about

Twelve findings in the review queue about tests of what a Farhelm host does when you stop or delete a session, when its
supervisor (the program that runs your sessions) starts, when you upload a file, and when it reads an agent's report
about its conversation. Eleven said that a test could miss the very mistake it is named after. One said that a test was
missing. On 2026-12-24 you decided to repair the tests that have an obvious fix and guard real behavior.

All twelve are settled. **Nothing changes in how Farhelm behaves.** None of the repaired tests found a fault.

A test now fails if:

- **Uploads:** Farhelm accepts more of a file than was announced, or Delete doesn't wait until the session's uploads
  have stopped.
- **Failed Delete:** a Delete that fails halfway gives up the session's retry key, the ID that lets a repeated create
  find the same session.
- **Refused archive:** Delete removes Claude's trust in a folder that Farhelm couldn't archive and left in place.
- **Reused process number:** Stop or Delete kills another program that now has the process number of a dead terminal.
- **Supervisor start:** a start ends a launch that is still in progress, for a session in its database.
- **Mac app:** a new session gets the path of one Farhelm version instead of the path that survives updates.
- **Reading a program's command line:** Farhelm gets it wrong, or on Linux accepts one that is too long or cut off.
- **Agent reports:** Farhelm reads a report over the size limit, or a field of the report file is renamed without a new
  format version.
- **Resizing:** Farhelm sends the scrollback again at every step of a window drag instead of once at the end.
- **Mouse:** the state built for the app names the wrong mouse mode, or always "off". This is the test that was missing.

Two parts needed no work, because `main` already had it:

- **Attachments of a session Farhelm no longer knows.** The finding was about a test that claimed Farhelm deletes such a
  folder. You decided against deleting it: a start keeps it and logs it. An earlier plan changed the behavior and
  settled the finding (#6181).
- **Uploads that are still being saved** count against the limit of eight. An earlier plan repaired that test (#6474). I
  checked that it fails when a slot is freed too early.

## Things you should know

- **I put each mistake in on purpose, watched the test fail, and restored the code**, also for the upload test repaired
  earlier. After my first repair, three tests could still miss a mistake: the window drag, the wait of Delete for
  uploads, and command lines that are too long on Linux. The code reviews found that. I fixed all three and repeated the
  check.
- **One small edit outside the tests:** reading a program's command line on Linux is split into two functions, so that a
  test can give it exact bytes. The result is the same.
- **I corrected a comment that was wrong before this plan.** Next to Delete's last step it said that a retry with a
  deleted session's key is refused. In fact it creates a new session, as the rules say.
- **The mouse test covers the state that Farhelm builds, not its journey to the app.** See the first point under the
  follow-ups.

## Open questions and possible follow-ups

None for you to decide. Two things are left:

- **No test covers mouse modes across a whole reconnect.** The triage outcome for this finding leaves it out. A small
  test program for it exists, unused. The outcome allowed removing or keeping it, and the plan kept it, because removing
  it would delete much more than the new test adds.
- **The tool that lists the rules a change must respect misses some.** Four rules about Delete and supervisor starts
  apply to these tests, and the tool didn't list them for the reviewers, because they are written down in parts of the
  code that these tests only use indirectly. The plan named all four, so they were checked. A reviewer suggests that the
  tool also list every rule that names a changed test. I left it because it changes a development tool that this plan
  doesn't touch.

## The PRs

- [#6677](https://github.com/scode/farhelm/pull/6677/changes): the upload tests.
- [#6678](https://github.com/scode/farhelm/pull/6678/changes): what Delete, Stop and a supervisor start leave alone.
- [#6679](https://github.com/scode/farhelm/pull/6679/changes): the Mac app's path, command lines and agent reports.
- [#6680](https://github.com/scode/farhelm/pull/6680/changes): resizing and mouse modes.

## Checks run, reused and skipped

Run on the finished stack, and passed:

- The supervisor's unit tests: 2508 passed, `cargo nextest run -p farhelm-supervisor --lib` (recorder run
  `6bf4b814-cff7-4133-91ad-5eb680f5cf31`). 12 others never run by default.
- The end-to-end tests of uploads: 38 passed, `cargo nextest run -p farhelm --test e2e -E 'test(attachment_uploads)'`
  (recorder run `621ad3c1-77d7-4ac7-8331-c9f84b940b9b`).
- `cargo clippy -p farhelm-supervisor -p farhelm --all-targets -- -D warnings`, `cargo fmt --all --check` and
  `scripts/spec-for check`.

After these, only the PR links in the triage archive changed.

Run just before, and still valid because only the wrong comment and those links changed since: `cargo check --tests` of
the first three PRs by themselves, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`, and `dprint check`,
which reports seven files that are unformatted on `main` already.

**The deliberate mistakes** all made their tests fail in the end:

- Before the code reviews: recorder runs `80e6befa-9ab0-45cf-b48e-1c1f3eba2343`, `9ed62696-ad8f-4ba4-ac2a-bb5d492b05bd`,
  `e1ebbd0f-dc5a-4312-8da2-01fc0a37c905`, `6dace63e-6ae0-4c06-ba86-9562006bc1c7`, `e7e612fe-94fb-489c-b1e5-97294ad061ca`
  and `40f0dd71-f81e-4a48-9173-e05de34ecdde`. In these runs two mistakes went unnoticed at first: sending the scrollback
  again without waiting for the drag to pause, and a Delete that waits for only one of a session's uploads.
- After the reviews' fixes, for the tests whose checks had changed: `3bdc166e-9a2b-4f67-a4ab-0de6b9eb1a51` and
  `212f4d99-964f-4ed4-b396-c0710b27cd54`. These include the two that went unnoticed and the three from the reviews.

**One failure without a deliberate mistake:** my first version of the test about the announced size (recorder run
`25ca9e57-8bb6-40dd-bf64-d1186f63ec3e`). It sent the whole file at once, which Farhelm rightly takes as one piece. The
test now sends the second part after the first is acknowledged.

Skipped: the tests of the desktop app and the browser, because nothing they build on changed. Any run on a Mac, because
this work ran on Linux. The test of the Mac app's path runs on Linux too, and passed. The stricter test of reading a
live command line has not yet run against the separate code that does this on a Mac.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): no fault in Farhelm. Of 15 findings, three were
  about tests that could still miss a mistake, as described above. I fixed those and the rest, mostly comments that
  claimed too much. One was only a reminder to add the PR links.
- **Spec-compliance review:** the PRs that edit rule files, and the whole stack, were reviewed clean. The only edits are
  to the lists of tests that three rules name. Afterwards I corrected the wrong comment described above, without another
  review, because only that comment changed and the rules already settle what it should say.
- **User-facing text review:** skipped, because no wording in the app changed.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590).
- After it: `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits` (#6540, #6542, #6544 and #6546 to
  #6550); `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole` (#6573, #6574 and #6576 to #6581);
  `launcher-environments-explain` (#6591 to #6599); `session-pane-cards-offer-help` (#6600 to #6605);
  `menus-and-help-stay-clear` (#6582 to #6589); `tests-direct-agent` (#6620 to #6623); `rules-terminal-and-agents`
  (#6606 to #6619); `rules-hosts-and-app` (#6624 to #6637); `rules-sessions-and-launching` (#6638 to #6647);
  `trash-counts-and-warnings` (#6671 to #6674 and #6681); `rules-reach-their-code` (#6691 to #6695).

None of the other plans changes what these tests check. `terminal-links-open-whole` changes one of the same test files,
about the stream of a terminal, and adds a message to that stream. The repaired test of resizing still holds with it.

Main had gained eight of the plans of the round before this one, from `keyboards-type-their-letters` to
`tests-helm-store`, and most of `voice-stops-and-sends` (#6479 to #6545, with gaps). `terminal-scrolls-and-draws`
changed the same part of the terminal's stream. No line of this plan had to change. While I checked the round, main also
gained #6706 and #6709, which record reviews, TODO entries and opinions of the product council, and #6708, which
corrects the words of one refusal about configuration imports. The rest that main gained is a change for dictation apps
on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found no broken rule, no bug, and no test that would pass without what it names.

I changed nothing in this plan apart from bookkeeping where both sides had added entries. The landing made small fixes
in other plans of the round. None changes this plan. No new words appear on screen because of the landing, so the
wording review was not repeated.

#### What changed in the report

- The report says that a formatting check names seven files that main already had unformatted. The landing checked only
  the files that this round changes, and two of those were already unformatted on main. I didn't count the rest again.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The stricter test of reading a live command line still hasn't run on a Mac. The landing's run on a hosted Mac covers
only the app, not the supervisor.

The executor's two follow-ups still stand, with the reasons given in the report. The landing's reviewers confirmed the
second: the rule lookup still doesn't list the four rules about Delete and starts (R-HQJ57, R-FHJE0, R-3JDHA and
R-BRTEW) for these tests. Changing it means changing a tool that this plan doesn't touch.

One test elsewhere in the supervisor failed in this round's full run, and in 164 of 400 repeats. The fault is in the
test, not in Farhelm. It is not one of this plan's tests, and no plan of the round changes it, so I left it. The checks
below describe it. I will record it in FLAKES.md and TODO.md after the round.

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

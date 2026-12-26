## What this was about

Someone who uses Farhelm with a screen reader missed most of what the app says by itself. A refused launch, a lost
connection, a failed attachment or a failed answer appeared on screen and nothing was spoken. Parts of Farhelm's own
questions, such as the line under the title and the reason an answer failed, could not be found by a screen reader. And
the **Sign in** button of an SSH host looked ready during a launch but did nothing.

You decided on 2026-12-24 that everything should be read out by a screen reader, and that an action which fails, is
refused or is dropped always says so where the user is looking. This plan carries out twelve recorded findings. Your two
answers settled six. The other six were recorded without asking you, because Farhelm's written rules already required
the behavior.

What changes for a user:

- These are spoken when they appear: notices across the top of the window, the screens shown while Farhelm is not
  connected (the very first one, while the app starts, may only be readable), "Opening microphone…" and "Listening —
  speak now", the warning that switching agents made permissions riskier, why a launch was refused, each step of a slow
  launch, a failed attachment, and why an answer to a question failed. Running seconds are never spoken. The permission
  warning interrupts what is being read, because its Undo is offered for a few seconds only. The others wait.
- These can be read when the user goes to them: the summary and failure reason of a question, the steps of a host's
  setup or uninstall, the address of a host to remove or forget, the status of each session in a question about several,
  that a host's sessions stay unreachable until it is updated (in the name of its row in the sidebar), the reconnect
  card, "Loading sessions…", and three hints in Settings.
- The permission choices keep keyboard focus when the permission warning starts and ends.
- **Sign in** is unavailable, and says what to wait for, while a session launches or Farhelm handles another request for
  that host.

## Things you should know

- **Nobody has tried this with a real screen reader.** The tests check what Farhelm hands to the operating system for
  one: the words and whether they are marked to be spoken. How VoiceOver or Orca reads them is untested. The changelog
  entries about spoken and readable text say so.
- **Two fixes are larger than the limit of about 100 lines that their triage gave them.** The spoken warnings (#6663)
  add 153 lines and remove 57. The readable questions (#6665) add 145 and remove 75. Both work and are tested; each
  covers four or more places, and each place needed its change and a test. I blocked on this, and the landing monitor
  accepted both at that size on your behalf on 2026-12-25. They have not grown since.
- **A microphone that fails while you talk is spoken too.** If audio had already been recorded, the reason shows on the
  bar of the kept recording, which was silent. The wording you approved promises that an error is spoken, so I included
  it. Once you dictate again in that session, the old reason stays readable but isn't spoken again, unless a Send of
  that recording fails or Farhelm restarts. Otherwise "Not sent" right after a Send would sound like the new
  recording's. You were not asked about this part (R-EF4P7).
- **With two recordings waiting in one session, the bar shows only the older one**, as before. So the newer one's reason
  is neither shown nor spoken until the older one is dealt with. I left it alone because it is how the bar worked
  before, and no finding here covers which recording it shows.
- **Three written rules say slightly more than the plan had.** Besides the one above, the rule that a launch holds back
  other work on a host now also names a host's **Retry** and **Take over** (R-X9EF2), and the rule about Sign in waiting
  also names the check after changing a host's address (R-9ZQ3Y). Both describe what Farhelm already did, so I did not
  ask you.
- **Some messages can be spoken twice.** A notice that is still there after the window reconnects, or a failed
  attachment when you come back to its session, is drawn anew and spoken again. The plan accepted this.
- **A host row says more to a screen reader, in a new order.** A row that asks you to sign in now also says when that
  host's last setup or update needs attention. Only the row's colored edge showed that before. The plan did not ask for
  this; it is the same gap in the same line of code. "Open Hosts for details" now always comes last.

## Open questions and possible follow-ups

- **A file refused beside the prompt in the Farhelm interface is shown but not spoken.** The plan left it out on
  purpose, with other alerts that no finding names.
- **Retry in a host's menu still looks available during a launch** and is then refused with a line that only Hosts
  shows. Left alone because the plan `host-setup-questions-hold` changes it. That plan is delivered but had not landed
  when I finished. It also greys **Sign in** during a launch and adds window notices, so whichever of the two lands
  second has to keep one version of Sign in's reason and have the new notices spoken.
- **Other status and alert messages stay silent.** Many have the role of a status but are not marked to be spoken. One
  of them is the reason shown on an approval card when your answer to it is refused. No finding names them, and each
  needs its own look at what would repeat, so the plan left them out.
- **The system's error text about a microphone that fails while you record is still joined to Farhelm's own words**
  without the marker that keeps right-to-left text apart. Main has meanwhile fixed the same for listing and choosing
  microphones. The rest is an older gap that no finding here covers, and it changes nothing for left-to-right text.

## The PRs

- [#6660](https://github.com/scode/farhelm/pull/6660/changes): window notices are spoken; also the shared parts the
  others use.
- [#6661](https://github.com/scode/farhelm/pull/6661/changes): the connecting, reconnecting, taken-over, refused and
  stopped screens.
- [#6662](https://github.com/scode/farhelm/pull/6662/changes): dictation says when it listens, and why it stopped.
- [#6663](https://github.com/scode/farhelm/pull/6663/changes): permission warning, refused launch, slow launch, failed
  attachment.
- [#6664](https://github.com/scode/farhelm/pull/6664/changes): the permission warning no longer moves focus.
- [#6665](https://github.com/scode/farhelm/pull/6665/changes): the words of Farhelm's questions can be read.
- [#6666](https://github.com/scode/farhelm/pull/6666/changes): why an answer failed is spoken.
- [#6667](https://github.com/scode/farhelm/pull/6667/changes): three hints in Settings.
- [#6668](https://github.com/scode/farhelm/pull/6668/changes): the reconnect card and the loading lines.
- [#6669](https://github.com/scode/farhelm/pull/6669/changes): what a required update holds back, in the host row's
  name.
- [#6670](https://github.com/scode/farhelm/pull/6670/changes): Sign in waits, and says for what.

## Checks run, reused and skipped

This plan was finished on an older `main`, blocked, and then moved onto a newer one, so the checks ran again on the
final state of the eleven pull requests, except that one entry in the index of the written rules was added after the
app's checks. It touches no code, and `scripts/spec-for check` and the other quick checks ran after it. These ran now:

- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`: passed.
- Every unit test of the desktop app (`cargo nextest run --locked -p farhelm-gui --lib`): 5937 passed, 19 skipped
  because they only run when asked for (run `1c67a316-998a-4ef3-830f-9a9c0aed4c43`).
- `cargo check --locked -p farhelm-gui --tests` on each of the first ten pull requests by itself: all pass.
- `scripts/check-gui-goldens.py` (the app's reference pictures): passed (run `8d7d2c77-2ccd-4000-bac0-aaa908703bc6`).
- The vendored toolkit's own tests, because both this plan and `main` changed it: passed (run
  `9bda70a3-82d5-42d2-adc6-d36458ec8889`).
- `scripts/spec-for check`, `scripts/check-agents-md.py`, `releasing/check-changelog.py format`,
  `scripts/check-test-sleeps.py`, `cargo fmt --all --check`: passed.

Nothing is reused from before the move.

Skipped: the helm, supervisor, installer and end-to-end suites, because the plan changes only the desktop app, its
vendored toolkit and one test stand-in for the helm. No test with a real screen reader, because none is set up for
automated runs.

## The review gate's outcome

- Each pull request had its own code review by a fresh reviewer. They found no product bug. Their corrections, mostly
  tests that would have missed a likely regression and comments that said too much, are in the pull requests. A further
  review of later additions found one fault, an old recording's reason being spoken again after a new dictation. It is
  fixed.
- The review against Farhelm's written rules: every pull request that changes a rule was reviewed, then all eleven
  together, which came back clean. The fix above was then reviewed on its own. That review asked for one clearer
  sentence in a rule and one test reference, both corrected locally.
- After the move onto the newer `main`, one more fresh reviewer checked the stack against every rule that `main` had
  changed meanwhile. It came back clean. After it I added only one bookkeeping entry, which allows the summary of the
  dictation rules to be 126 bytes over its usual limit, since both sides had lengthened it.
- The move itself changed one thing in the code: `main` had gained a notice about a microphone that can't be listed or
  chosen, and it is now spoken like the others and covered by the same test.
- The wording review found one thing, the order of a host row's name, which is fixed. Everything else was clean. It ran
  before the move, which changed no words that users see.

### Landing

#### What else landed

Six plans landed together in this round.

- Before this one: `recipes-and-containers-settings` (#6683 to #6690).
- After it: `screen-readers-reach-controls` (#6651 to #6659); `launcher-finds-agents-and-models` (#6649, #6650, #6682,
  #6704, #6705, #6707, #6710 and #6711); `replies-match-session-changes` (#6712 to #6720);
  `agent-commands-answer-cleanly` (#6698 to #6703).

Two of the other plans meet this one:

- `screen-readers-reach-controls` lands right after it and changes how waiting buttons are named for a screen reader.
  This plan's "Sign in unavailable: wait for the pending launch to finish" becomes "Sign in: wait for the pending launch
  to finish", because the system or Farhelm already adds that the button is unavailable. That plan also lets the
  keyboard scroll the launcher's messages, among them the reason for a refused launch that this plan reads out.
- `launcher-finds-agents-and-models` adds reasons for a launch that didn't start. They use the message that this plan
  reads out, so they are spoken too.

Main had gained all fifteen plans of the round before this one (#6540 to #6695, with gaps), and 17 test PRs of the round
before that one. Several of them had changed the same places, so I joined five PRs by hand (#6660, #6662, #6665, #6666
and #6670). What matters to you comes from `host-setup-questions-hold`:

- Its new window notices are spoken now, like the older ones. They are about a host setup or an Update all that didn't
  start, a refused host command, and a question about a host that stays open.
- It already greyed **Sign in** while a session starts. This plan's check covers that and more, so only this plan's is
  left. One of main's tests became superfluous, and I removed it. Two tests of this plan cover the same.

While I checked the round, you merged two more fixes in the app. #6734 ignores the later clicks of a double-click on
permission requests, forms and approval cards. #6739 puts the warning at the top of the question about importing
settings. Neither touches what this plan changes. The rest that main gained is one small correction to a message, one
test fix, and bookkeeping.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all six plans against each other and against what main gained, partly in samples. They worked by
reading, before #6734 and #6739 came in. I read those two against the round myself. They found no broken rule and one
small bug, which is not new. It is under Leftovers. Nothing needs a decision from you.

They asked for corrections to texts, which I made in #6670: two sentences in the rule on Sign in, one entry in the
history of the rules, and the description of the PR. The rule now says that Sign in waits only for launches from this
window, not for one that an agent starts. The report says only "while a session launches". The entry for the release no
longer repeats that Sign in waits for a launch, because main's entry says that already. These corrections change no
behavior, so I checked them myself and did not ask for another review. No words on screen changed at landing, so the
wording review was not repeated.

#### What changed in the report

- **"Retry in a host's menu still looks available during a launch"** is settled. Main greys it and says why. The rest of
  that follow-up is done too: there is one version of Sign in's reason, and the new notices are spoken.
- **What is new about Sign in** is less than the report says. Main already made it wait for a launch. This plan adds the
  wait for another request on that host, and for a check that is between two of its own sign-in questions.
- "Three written rules say slightly more than the plan had": two do. Main's own text already named Retry and Take over.
- "The move itself changed one thing in the code" was true of the executor's own move. The landing's rebase changed
  more, as said above.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main,
  also those it calls "final". The results below are from after it.

#### Leftovers

Three of the executor's four follow-ups still stand, with the reasons given in the report: a refused file beside the
prompt is not spoken, other status messages stay silent, and the system's error text about a microphone is joined
without the marker for right-to-left text. Nobody has tried any of this with a real screen reader.

From the landing's reviewers:

- **A failed microphone can go unnoticed when an older recording waits.** The report says that the bar then shows only
  the older recording. It doesn't say what that means. If the microphone fails while you dictate again, the sign that
  Farhelm is listening goes away and the older recording's bar comes back, now with "1 of 2 recordings". Nothing says
  that the microphone failed, and a screen reader says nothing at all, so someone who can't see the screen may talk on.
  The entry for the release says that a microphone error is read out, and doesn't mention this exception. This was so
  before. I left it because it needs new words, such as "Another recording stopped and was kept". It is recorded only
  here, and I recommend a small task for it.
- **One sentence about a required update stands twice in the code,** with different punctuation. The plan wanted it
  once. Tests check both, so I left it.

#### Checks

Checks run now, on the six plans of this round together. What lands is the content of commit 581f6aec, which includes
#6734 and #6739. Merging gives the commits new ids. A few runs are from earlier states of the round, and each says so.
Between those states and 581f6aec, the landing changed only tests, comments, the text of rules, a release entry and
review records. The only other difference is #6734, #6739 and a TODO entry from main. Both of these PRs change only the
app. #6741 reached main while this round was landing and is not in 581f6aec. It changes only an explanation in
`vendor/README.md`, next to one that `screen-readers-hear-changes` adds, so I rebased the plans that were still to land
and kept both texts. What lands otherwise equals 581f6aec. After that rebase I repeated only the checks that read the
documentation, and they passed.

On the test worker (Linux on arm64):

- On 581f6aec: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6277 passed, and
  the 19 others are ignored by design (run 16b1f8bc-52a9-4768-8463-b4b42adf1d0a).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On an earlier state, 9c6722f2: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the first, 48 passed, and the one that pastes
  is always skipped on Linux (run ca8e533b-a334-4799-9f7b-49e21540c289). Every step of the second passed (run
  77df37e3-720b-4946-a460-3254976e628e).
- On an earlier state, 0274a3b7: Farhelm's own tests of the interface toolkit,
  `cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support` with the test files that
  `.agents/validation.md` lists; all passed (run c72167ce-c649-4714-b044-3162b98dc9cd). The toolkit has not changed
  since.

Two earlier runs of the app's tests, while I fitted the plans to main, failed: 5 of 6274 tests (run
b68987b9-7795-43fe-986b-eb5399ac1d86), then one (run 582861ab-1900-439c-a1a2-a13c6b5af790). These tests, some from main
and some from the plans, still expected what one side alone did. I adapted them, and they pass in the run above.

On a rented cloud machine (Linux on x86_64):

- On an earlier state, fa014cc6: all tests except the app's,
  `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7654 passed, one failed, and the 180 others are
  ignored by design (run 2630b34c-4530-4b36-b402-10fe82e6406b). The end-to-end tests are among them, also the one that
  builds a real container image. One of those that passed checked nothing, because it needs zsh and the machine had
  none.
- **The one failure is a known fault in a test, not in this round's work.** The test is
  `a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server`. It looks too early whether tmux has moved its
  program to a place of its own, and fails before it reaches what it is about. FLAKES.md and TODO.md already describe it
  with that cause, and no plan of this round changes the test. On the final tree I ran it alone on the same machine, and
  it passed (run b73f8a20-da23-4c37-a02b-e8039bc9175a).

On a Mac hosted by GitHub, started for this landing because `screen-readers-reach-controls` changes how the interface
toolkit reports to a screen reader on each system:

- On 581f6aec: the tests of the app, of the desktop program around it, of the terminal's text model and of the key
  mapping, `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`
  (run 75456827-84eb-4da1-8d91-26f5a3ce2ca9). It started 6653 tests, left out the 19 that are ignored by design, and
  ended as a success. GitHub's copy of the log lost lines, the closing summary among them: it shows 5543 of the tests
  passing and none failing, so for the rest the evidence is the run's own successful result. Also the tests of the
  interface toolkit's Mac part, `cargo test --locked -p gpui_platform_macos --lib` (run
  63521959-de1d-4184-b6dc-7410d9c94129): 23 passed, and one is ignored because it needs someone logged in at the Mac.
  Both are in GitHub's run 51893164635.

On the development machine, all on 581f6aec:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  497ffb48-2eb8-45f3-93b7-e2e9119ca8c7).
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98 passed (run
  843c9257-f174-43b9-9ff7-c1598ee7f79d).
- These passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 51 commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. Farhelm's patches to the interface toolkit
  still rebuild the changed files from the originals.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- The tests of the installer. The round changes nothing that they cover.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.

## What this was about

Eight findings in the review queue about the Farhelm interface, the chat view of an Antigravity session. Two were faults
in the app. Six were tests that would have kept passing if what they guard had broken. All eight are done.

**A permission request could hide the command it was about.** An agent describes a step, "run this command", and
finishes its answer while Farhelm still shows the step as running. Farhelm marks it cancelled and forgets what it does.
If the agent then asked permission for that step, the request passed for one about a new step: you saw the agent's short
wording and an Allow, and the command nowhere. On 2026-12-24 you decided that such a request is refused with a warning,
also about steps that had already ended when Farhelm restarts or briefly loses its connection to the agent. That is what
it does now. The same goes for steps that Farhelm ended because some of the agent's output was lost. The refusal lasts
until the agent starts the step again or reports its end itself.

**The note on shortened text gave the wrong number.** Long output ends in a note such as "[40000 bytes cut]". The number
was the size of the whole text, so a page that had lost two lines read as if nearly everything was missing. It is now
what the cut left out.

**The tests.** You decided to repair tests with an obvious fix that guard real behavior. Nothing in the app changes for
these. A test now fails if:

- a sideways swipe over a table also scrolls the conversation, also at the table's edge;
- Shift with the mouse wheel no longer pans a table, or a new swipe or a moved pointer doesn't let go of the table
  panned before;
- the app accepts a second full copy of the conversation on one connection, or the end of the catch-up before any copy;
- a paste goes on to read the clipboard after you left the editor;
- a voice recording runs a one-second clock of its own beside the view's;
- a narrow heading of a group of steps cuts the count of unfinished steps too early.

## Things you should know

- **A harmless request can be refused after a restart.** After Farhelm restarts, or loses its connection to the agent
  for a moment, it can't tell who ended a step. So it also refuses requests about steps the agent had finished itself,
  with the same warning. You accepted that on 2026-12-24.
- **A request already on screen can be withdrawn.** If Farhelm loses its connection to the agent before it has saved a
  request about a step that had ended, the request disappears with a warning. The rule you approved says so, and I left
  a note for the next docs refresh.
- **An agent that reuses one step ID can be refused more often.** If it asks for permission under the same ID in turn
  after turn and never announces the step, the first request is shown and those in later turns are refused with a
  warning. This follows from the rule you approved. No recorded session shows an agent doing it, or asking about a step
  after its answer at all.
- **A request about a very old step can still leave the command out.** Farhelm remembers an agent's last 256 steps. You
  accepted this on 2026-12-24.
- **Text that is cut twice counts only the second cut.** The plan accepted that. The everyday case, an agent's error
  output quoted in an error, is now cut only once. `main` already did that for most lines. I added the rest: lines with
  bytes that aren't valid text.
- **I broke each guarded behavior on purpose, watched the tests fail, and restored the code.** For the late paste I had
  to remove two safeguards together, the check that the editor has the focus and the one that notices you left it.
  Either one alone still drops the paste, so removing only one changes nothing you would see, and no test fails.

## Open questions and possible follow-ups

Nothing here blocks approval, and all eight findings are settled. The reviews suggested two small additions to rule
files. I left both, because the first changes the text of a rule you didn't approve a change to, and the second is in
files this plan doesn't touch:

- **The rule on panning tables** lists what ends a pan: a pause, a moved pointer, or a turn up or down. A new swipe ends
  it too, when the system reports its start. The app does that already and a test now checks it, so only the list is
  incomplete (`R-PW8TS`).
- **Two rules don't name a test that now guards them:** the one on late pastes (`R-5W6NH`) and the one on the shared
  one-second clock (`R-43P5B`).

## The PRs

- [#6620](https://github.com/scode/farhelm/pull/6620/changes): the number in the note on shortened text.
- [#6621](https://github.com/scode/farhelm/pull/6621/changes): requests about steps that Farhelm ended, with the three
  rules you approved.
- [#6622](https://github.com/scode/farhelm/pull/6622/changes): the table tests.
- [#6623](https://github.com/scode/farhelm/pull/6623/changes): the other tests of the view.

## Checks run, reused and skipped

Run on the stack before its last text-only edits, and passed:

- The supervisor's unit tests: 2501 passed, `cargo nextest run -p farhelm-supervisor --lib` (recorder run
  `26636744-d82f-4f87-b76e-a4ebd1f20067`). 12 others never run by default.
- The app's unit tests: 5877 passed, `cargo nextest run -p farhelm-gui --lib` (recorder run
  `beda4a2f-f627-463d-a6f3-55e57c288c24`). 19 others never run by default.
- `cargo clippy -p farhelm-supervisor -p farhelm-gui --all-targets --locked -- -D warnings`, and `cargo check` of each
  PR by itself.
- `cargo fmt --all --check`, `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  the changelog check.

Afterwards I changed only two comments, one docs note, a dead reference between review findings and the PR links in the
triage archive. None of that changes what the tests or clippy cover, so I did not run them again. `cargo check` of both
parts, formatting, the spec check and the changelog check passed after the comments and notes were changed.

**The deliberate breaks:** for the view, recorder runs `475eee25-db15-4b8b-ab34-4a817d4ca084` and
`22fb0207-7384-4232-8d6e-6289fb62ef89`, on the final code; for the two faults, `fb114683-157f-4847-a237-2c714f9dc542`
and `373ae347-5890-4429-a6b2-7c0d76bf7e37`, after which only comments changed there. The breaks of the view had also
been run once before the last changes to its tests, with the same result.

**Failures without a deliberate break** were all mistakes in my new tests or breaks, corrected since: three failed runs
(`823070cb-fd0d-4ac6-bbcc-c8591537e0b4`, `545d88dc-e8fc-4f5c-9b0c-321ce922d027` and
`6f3e264b-4393-4d78-a67b-e3c69fb43a3b`) and two that didn't compile (`d57de5d0-9eaa-40ee-939c-42bd27902df1` and
`987291b6-94e8-4827-9b4d-ea98265ffdb5`).

Reused: none.

Skipped: the reference pictures of the app and the other test suites, because the app draws nothing differently and the
two fixes are in the supervisor alone. A session with a real agent, because it spends vendor turns and no agent is known
to ask for permission in the way the permission fix handles.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): no bug. All 17 findings were low, and I fixed
  them, with one exception. For the test about the end of the catch-up coming too early, the reviewer wanted a check
  that the app is connected by then. The test's stand-in for the connection reports that only together with its first
  message, so the test now checks that nothing has failed yet. That leaves nothing unguarded: if the app were not
  connected, the test would fail in its next step.
- **Spec-compliance review:** first the PR about ended steps, where it found three comments that were no longer
  accurate. I corrected those. Then the PRs with the table tests and the view tests, and the whole stack, which is what
  covers the PR on shortened text. Those came out clean. Afterwards I corrected two more comments and a dead reference
  that the reviews had mentioned as optional, and added the docs note, without another review. All rule texts are the
  ones you approved.
- **User-facing text review:** skipped, because no wording in the app changed. The note has another number in it, and
  the refusal uses a warning that Farhelm already had.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole`
  (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to #6599); `session-pane-cards-offer-help`
  (#6600 to #6605); `menus-and-help-stay-clear` (#6582 to #6589).
- After it: `rules-terminal-and-agents` (#6606 to #6619); `rules-hosts-and-app` (#6624 to #6637);
  `rules-sessions-and-launching` (#6638 to #6647); `trash-counts-and-warnings` (#6671 to #6674 and #6681);
  `rules-reach-their-code` (#6691 to #6695).

Two of the other plans meet this one:

- `rules-terminal-and-agents` writes down that a permission question can leave out details that an agent puts only in
  its private fields. That is another gap than the one this plan closes, and the texts agree.
- `terminal-links-open-whole` changes the links in the same chat view, but none of the code that this plan changes.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps). None of it changes how a
permission request is handled. While I checked the round, main also gained #6706 and #6709, which record reviews, TODO
entries and opinions of the product council, and #6708, which corrects the words of one refusal about configuration
imports. The rest that main gained is a change for dictation apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found no broken rule, no bug, and nothing that needs a decision from you.

I corrected one comment about how long error lines are cut (#6620). Three fresh reviewers then read all the corrections
that the landing made after the first reviews. They had nothing to add here. No new words appear on screen because of
the landing, so the wording review was not repeated.

#### What changed in the report

- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's two follow-ups still stand, with the reasons given in the report: the rule on panning tables lacks one
way a pan ends, and two rules don't name a test that now guards them.

From the landing's reviewers. I left it alone:

- **After an update from an older Farhelm, permission requests can be refused longer than the rule says.** It happens
  when a step that an old version had saved is still running after the host's update, and the agent then starts and
  finishes a new step under the same ID. Permission requests about that ID are then refused until the turn ends,
  although the rule says that a new start lifts the refusal. I left it because it was so before this plan, it refuses
  rather than allows, and it is rare: it needs saved state from an old version.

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

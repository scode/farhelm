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

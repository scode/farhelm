### What this was about

Earlier code reviews found eleven places where Farhelm's tests could not notice a break: the test passed whether or not
the thing it names worked, or there was no test. They concern the messages between Farhelm's parts and the small
programs that keep a terminal or an agent alive while Farhelm restarts (its hosts). Nobody using Farhelm saw a problem.
The risk was a later change breaking one of these things unnoticed: an agent receiving a long message with parts
swapped, an agent running without approvals because an earlier choice survived switching agents, or a helper process
left running after its session ended. You accepted all eleven findings as "fix code" in triage.

The plan repaired the tests or added the missing ones. No shipped code changed, so there is nothing new to see in the
app and no release note.

### Things you should know

- **Every checked behavior was already right.** No repaired or new test failed on today's code.
- **Every new or repaired test was shown to fail.** I put 49 deliberate mistakes into the product code or the test's own
  program, one at a time, at least one for each test, and each was caught by the test meant for it. None of them is in a
  commit. One more went unnoticed because I had put it in code that ordinary terminal pictures never pass through; moved
  to code they do pass through, it was caught.
- **What a later mistake would now trip over:**
  - Parts of a long message to an agent repeated, skipped or swapped.
  - A reconnecting Farhelm being given a fresh allowance of unread input for a stuck agent, which would let the host's
    memory grow without end.
  - A helper process missed when an agent's host is stopped, or someone else's process hit because the agent had already
    exited.
  - A host that waits forever on a connection that stopped reading.
  - The terminal host accepting one byte too many or too few. It outlives every release, so what it accepts today binds
    later versions.
  - Missing checks on who owns a host when two parts of Farhelm connect.
  - You pick YOLO for Codex, switch to Goose, Pi or OpenCode (which run YOLO by default) and back to Codex, and Codex
    still has YOLO. It should be back at its own default, Guarded, as the launcher's rule already says.
  - A request to open a kind of terminal this version does not know, answered with the agent's terminal instead of an
    error.
  - A list of file types to open that is too long being saved anyway.
  - Typed text that never reaches the program. The old test took the terminal's own repetition of the typed text for the
    program's answer.
  - A terminal picture restored wrongly after emoji with a text or picture selector, or Korean letters that join up.
- **Four small departures from the plan's wording,** each because the planned version would have missed something:
  - The emoji test also sends the bare emoji. The terminal ignores a selector unless a bare emoji comes just before it,
    so the planned lone selectors would almost never have done anything.
  - The shared-allowance test also closes the second connection, because closed connections go through a check of their
    own.
  - An owner ID that is too long is tried as well as one that is too short.
  - The typing test now fails if it cannot turn the terminal's echo off, instead of quietly passing on the echo again.

### Open questions and possible follow-ups

No open questions. One possible follow-up: the setting for the file types to open with Cmd-click has three limits (512
bytes in all, 32 types, 24 bytes per type) that no written rule states. Past one of them, the setting is not saved and
the field says which limit was exceeded. All three are tested; two of them only since this plan. I left the rule alone
because the limits are older than this plan, which was to change no rule's wording. Adding one sentence to that
setting's rule (R-BTDV3) would close it.

### The PRs

Together they settle all eleven findings: three in the first, three in the sixth, one in each of the others.

- [#6433](https://github.com/scode/farhelm/pull/6433/changes): five tests of typing, long messages and giving up on a
  stalled connection.
- [#6434](https://github.com/scode/farhelm/pull/6434/changes): a new connection shares the agent's input allowance.
- [#6435](https://github.com/scode/farhelm/pull/6435/changes): who is hung up when an agent's host ends.
- [#6436](https://github.com/scode/farhelm/pull/6436/changes): the terminal host's size limits, each at its edge and one
  past it.
- [#6437](https://github.com/scode/farhelm/pull/6437/changes): bad ownership details in the greeting between Farhelm's
  parts.
- [#6438](https://github.com/scode/farhelm/pull/6438/changes): unknown terminal kinds, the limits on file types to open,
  and YOLO not coming back.
- [#6439](https://github.com/scode/farhelm/pull/6439/changes): emoji selectors and joining Korean letters in the random
  snapshot tests.

### Checks

Run now, on Linux. After these runs only comments, PR texts and triage links changed:

- `cargo nextest run --locked -p agent-host -p terminal-host -p farhelm-terminal-emulator` (both hosts and the terminal
  emulator, whole): 358 passed, 22 skipped. The skipped ones run only by hand: long runs, measurements and tools that
  write test files. The two in the third item are among them. Run `3b817399-d8c5-489d-8bc6-0dbeb5c61a26`.
- `cargo nextest run --locked -p farhelm-proto --lib` (the messages between Farhelm's parts, and the shared launcher
  rules, so the YOLO test is here): 425 passed, 1 skipped. Run `c00edcc9-6297-4ab2-82c5-dda2e140c9fe`.
- The two large random snapshot tests, normally skipped, with `--release --run-ignored ignored-only`, because the longer
  input lists change every random sequence: both passed. Run `41a6d0cd-4997-40a4-ac00-5ee8c0289de6`.
- `cargo clippy --all-targets -- -D warnings` on the four crates, `cargo fmt --check`, the check for unexplained waits
  in tests, the rule-tree check and the instruction-file check: clean. The first five PRs also build and lint by
  themselves, for the parts they change; for the last two, the runs above already cover the code as they leave it.

The deliberate mistakes ran separately, one recorded run of the named tests each; their results are in the plan's
working log (`plan/tests-protocol-and-hosts`). Most were tried before the reviewers' fixes, which made some tests
stricter and otherwise changed only wording. Every check those fixes added had its own mistake tried afterwards.

Reused: nothing.

Skipped:

- macOS: not run. The changed host tests also run there in CI, but CI runs only on request, and the changes use nothing
  specific to Linux.
- The app, helm and installer suites, because no shipped code changed and none of their tests did.
- The review of user-facing text, because none changed.

### Review outcome

- **Code review, one independent reviewer per PR:** no serious finding. Eleven small ones and one medium one, all fixed
  in the PR they belong to. The medium one was the bare emoji above; the others were gaps in what a test tried, unclear
  failure messages, and comments or PR texts that claimed too much.
- **Review against the written rules:** the whole stack and, separately, the three PRs that add a test's name to a rule
  were reviewed clean. Three wording fixes suggested as optional were then made locally, in two test comments and one PR
  text. The three rules only list one more test each; no rule changed its meaning.

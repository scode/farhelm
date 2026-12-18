### What this was about

A session with a directly integrated agent runs under an agent host: a small process that keeps the agent running while
the desktop and the supervisor come and go, and that keeps running across Farhelm upgrades. That makes its wire format
and behavior a promise to every future release, exactly as for the terminal host behind terminal sessions. The terminal
host is held to a higher testing bar than the rest of the code for that reason (at least 95% line coverage, mutation
testing, a check that the documented limits match the code, and its own macOS CI run); the agent host, added later, was
not, and its spec rule carried an open question about it. You decided at planning that the agent host should get full
parity with the terminal host: at least 95% line coverage with branch coverage only reported, no fault-injection layer
for system-call failures, mutation testing when the crate changes with every surviving mutant either killed or recorded
with a reason, a limits check, and the focused macOS CI job.

The plan did all of that without changing the agent host itself: only tests, the CI job, the crate's testing notes, its
spec rule and history, and the agent instructions that list manual checks changed. Nothing a user runs is different.

### Things you should know

- Coverage now stands at 96.3% of lines (95.7% before the new tests) and 81.0% of branches (82.1% before). The branch
  figure went down slightly because the coverage tool counts the new in-file tests as part of the file they live in.
  What stays uncovered is mostly system-call failure handling; a few such failures a test forces by lowering the
  open-file limit.
- The mutation baseline listed 674 mutants. Two were left out before running (below). Of the other 672, 383 were caught,
  124 timed out (which counts as caught), 58 did not compile and 107 survived. New tests killed 63 of the 107. The other
  44 are recorded with their reasons in the crate's testing notes: mutants that behave identically, calls that only do
  work early, performance-only changes, races and system-call failures no test can arrange, macOS-only code a Linux run
  never compiles, and a peer-credential check that needs a second user account.
- The two mutants left out would turn the host's hang-up and kill of the agent's process group into a signal to a single
  process id. The plan excluded them as a precaution, since the run's containment does not limit which processes a
  mutated signal can reach, and once the agent is gone its id can belong to any process of the same user. Whether the
  tests would catch them is not known.
- The mutation run needed one guardrail beyond the ones you approved. The first attempt stopped after 447 of 672 mutants
  when one mutant pushed a test past the 8 GB memory cap and systemd stopped the whole run. The rest ran with the run
  set to lose only the offending test rather than stop as a whole when that happens, and it happened once. The testing
  notes and the manual-check list now include it, with the caveat that after a memory kill you check which process died
  before counting the mutant as caught.
- Two mutants that the terminal host's notes call "performance only" turned out to matter here. With either change
  applied, a request to end the agent could be silently ignored when a connected client stops reading while exactly a
  certain amount of output is waiting for it. The real host handles it correctly, and new tests now hold it to that. The
  same probably holds for the terminal host, which nobody has checked.
- One mutant was first accepted as unreachable, and the review showed otherwise: if the program starting a host is down
  to its last few file descriptors at one specific step, a mutated host would crash with a panic instead of failing with
  its usual one-line error. A new test covers that case.
- Two of the new tests lower the test process's own open-file limit, to make accepting a connection and creating a
  socket fail for real. That is safe because the crate's tests already must run one test per process or on one test
  thread; with more threads under the standard test runner, they would starve their neighbors.
- The CI workflow runs only on demand, and this plan did not dispatch it, so the macOS job's new agent-host steps have
  not run yet. The macOS-only tests among them (the macOS half of the peer-credential and accept checks) have therefore
  not run anywhere during this plan.

### Open questions and possible follow-ups

- Run the CI workflow on main to see the macOS job's new agent-host steps pass; the macOS-only tests have never run.
- Check the terminal host's two "performance only" mutants against the case above. The final spec review read the
  terminal host's spec the same way: there too, a request to end the host must take effect at that exact amount of
  waiting output, so this looks like a test gap rather than a bug. Porting the agent host's two tests would close it.
- A small check could pin what the focused macOS job runs for both hosts. The spec rules that state the testing bar are
  enforced only by review today, and a change to the CI workflow does not route a reviewer to them.
- An older agent-host test that lowers the open-file limit closes every inherited descriptor before starting the host,
  which could hide a failed start of the test's own child process; the new test marks them close-on-exec instead.
  Changing the older test the same way is a small cleanup.

### The PRs

- PR 1 (#5688): a test that checks the limits in the agent host's contract against the code, and the agent host's tests
  in the focused macOS CI job.
- PR 2 (#5698): tests written against the mutation baseline (test code only).
- PR 3 (#5699): the crate's testing notes, the testing-bar rule and its history, the manual-check entries for both
  hosts, and the TODO entry removed.

### Checks run, reused and skipped

Runtime tests through the test recorder, and the static checks after them; all on Linux:

- Limits check: `cargo nextest run -p agent-host --test spec_bounds` (1ca2d0a7, 3 passed), and once more with two
  contract limits changed by hand to confirm the test fails (06f5742d, both failed as intended; the contract was
  restored).
- Full crate suite: `cargo nextest run -p agent-host` on PR 1 (38d8dde4, 83 passed, 1 skipped) and on PR 2's final tests
  (6e11a417, 119 passed, 1 skipped); the agent-host entry test in the CLI,
  `cargo nextest run -p farhelm --test agent_host_entry` (39ab1372, 4 passed). The skipped test is the golden-fixture
  writer, which runs only on request.
- The test added to PR 2 after PR 3's review found that mutant reachable, the descriptor-limit start test, on its own
  (53c55d55, passed), and then the full crate suite once more on the final stack (e9566bc8, 120 passed, 1 skipped).
  `cargo fmt --check` and clippy below ran after it was added.
- Coverage: `cargo +nightly llvm-cov -p agent-host --branch --summary-only -- --test-threads=1` before the new tests
  (de926162) and after them (5699bf7b), which is also the one-test-thread run the crate requires under the standard test
  runner.
- Mutation baseline and verification with cargo-mutants 27.1.0 inside a capped systemd scope: the first attempt
  (99467406, stopped at 447 of 672), the rest (8c20d21a), the survivors against the new tests (a4a26b1a, then a full
  rerun of all 107 survivors, 6d0e790f, with 62 caught and 45 left; 63 and 44 with the mutant killed after review), and
  the one mutant killed after review (42f31717, caught).
- `cargo fmt --check`, `cargo clippy -p agent-host --all-targets -- -D warnings`, the test-sleep check (325 delays, none
  without a reason), dprint on every changed Markdown and workflow file, `python3 scripts/check-agents-md.py` (no
  errors) and `python3 -B scripts/spec-for check` (no errors).

Reused: PR 1's limits check (1ca2d0a7) and its run of the CLI's agent-host entry test (39ab1372) stand for the final
stack. The later PRs change neither those tests, the contract table they read, nor the host's code. Coverage (5699bf7b)
and the full rerun of the survivors (6d0e790f) ran before the one test added after review, which only adds coverage and
kills one more mutant (42f31717).

Skipped: the macOS job (CI is on demand and was not dispatched; see above), the rest of the workspace's tests (nothing
outside the agent host's tests and documentation changed), and the user-facing text review (no in-app wording changed).

### The review gate's outcome

Every PR passed its review gate (a fresh reviewer at the model and effort the plan names, with the test-authoring
checklist). PR 1 was clean in one round. PR 2 took four rounds: the findings strengthened tests and their premises, and
the last round found nothing; the test added later got its own narrow round, whose three small findings were fixed. PR
3's round found eight wording problems in the testing notes and manual-check entries, all fixed, one of which led to the
extra test above.

The spec-compliance review of PR 3, the PR that edits specs, was clean, with one optional wording note applied
afterwards (reviewed, then corrected locally). The review of the whole stack before delivery was clean too. Every note
it raised was for the record; one, a survivor name the testing notes used twice for two different checks, was fixed
afterwards (reviewed, then corrected locally). It found no rule change beyond the testing-bar rule you approved, and
confirmed that nothing in the stack changes what the agent host does.

The user-facing text review was skipped: no in-app wording changed.

### Landing

#### What else landed, and how it met this plan

The plan's three PRs (#5688, #5698, #5699) merged in order. This plan was the only one in the round. Since the stack was
based, main gained the Host settings redesign (a split dialog with a section sidebar, in the desktop app and its specs),
a cleanup of the release brick test's virtual machines, a new TODO entry about macOS login PATH and Tailscale, and queue
bookkeeping. None of it touches the agent host, the CI workflow or the instruction files this plan edits, and none of it
changes a rule this plan relies on. The rebase met one conflict, in TODO.md, where main and this plan had each removed a
neighboring entry; both removals were kept. Apart from that, the stack's changes were identical before and after the
rebase. The stack changes neither the wire protocol nor a database schema.

#### Fixes the landing made

None.

#### Reviews at landing

The landing's spec-compliance review ran, since main had gained more than queue bookkeeping since the stack's base. It
covered the whole rebased stack and what main gained, in one reviewer, and came back clean. It confirmed that the stack
changes no agent-host behavior (every change to the host's source is inside its test module), that the testing-bar rule
now says what you approved at planning word for word with its open question removed, and that the two contract rules
listing the agent host's limits did not change; they only gained the new check that compares those limits with the code.
Its notes for the record repeat the report's follow-ups: no check pins what the focused macOS CI job runs for either
host, and the terminal host's two "performance only" mutants look like the same test gap the agent host had.

A separate check for interactions with what main gained (the cross-plan review) found none. No PR touches the plan queue
or a published docs page.

#### Things you should know

Nothing in the report was made untrue by the landing. Its first follow-up still stands: the CI workflow has not been run
on the landed code, so the macOS job's new agent-host steps, including the agent host's macOS-only tests, have still not
run anywhere.

#### Checks

Checks run now, on the rebased stack's tip: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --check`,
`dprint check` on the changed files, `python3 releasing/check-changelog.py format`,
`python -B scripts/check-test-sleeps.py` (325 delays inspected, none lacking a rationale) and
`python3 scripts/check-agents-md.py` (0 errors). On the test worker (Linux):
`cargo clippy -p agent-host --all-targets -- -D warnings` (clean), and through `python3 scripts/record-test-run.py`:
`cargo nextest run -p agent-host` (recorder run e3525008-433f-42d2-83e8-ff31a2593194, 120 passed, 1 skipped: the
golden-fixture writer, which runs only on request) and `cargo nextest run -p farhelm --test agent_host_entry` (recorder
run 9ffd5dcf-e9f7-4a70-9276-600cfab1c66a, 4 passed).

Reused: the executor's coverage and mutation runs listed in the report, made on the stack before the rebase. The rebase
changed nothing in the stack's own diff apart from the TODO.md entry, and nothing main gained touches the agent host, so
they still cover the landed code.

Skipped: the macOS job (the CI workflow runs only on demand), and every other Rust, JavaScript, desktop, installer and
provisioning test. The stack changes only the agent host's tests, its testing notes and specs, the CI workflow and agent
instructions. The checks above cover all of that except the CI workflow change, which only the macOS job exercises.

# Bring down the memory needed to compile Farhelm

Status: open

Compiling Farhelm's tests has outgrown a `large` boat (8 vCPU, 16 GB), and the need keeps growing with the code. The
goal is that a cold build of the whole workspace's tests fits a 16 GB machine with room to spare, and keeps fitting as
Farhelm grows, by splitting the crates whose unit-test builds dominate. Faster builds are a welcome second result, not
the measure of success.

Two stopgaps came first, together with this brief: debug builds keep only file and line numbers as debug info
(`[profile.dev]` in `Cargo.toml`), and `scripts/boat/sandbox/build-workspace-tests.sh` compiles the helm's unit tests in
a step of their own. Together they brought the peak from 15.8 GB to about 10 GB. They buy time but don't change the
trend, and the two-step build costs some: nothing else compiles beside its longest step any more. I have no clean number
for how much longer a cold build takes.

## Findings (2026-12-24)

NOTE: These are mostly single runs on a busy 18-core development machine, limited to 8 CPUs to resemble a `large` boat.
Nothing here was measured on a boat. The supervisor's peak differed by about 1.5 GB between two runs of the same
compile, so smaller differences mean little, and the CPU times are rough.

A cold `cargo test --workspace --exclude farhelm-desktop --no-run` peaked at 15.8 GB of anonymous memory across all its
processes, before either stopgap. Unit-test builds dominate it:

| Crate      | rustc without tests | rustc with unit tests | Linking the test binary |
| ---------- | ------------------- | --------------------- | ----------------------- |
| Helm       | 3 GB                | 12 GB                 | 7 GB                    |
| GUI        | 3 GB                | 7 GB                  | 7 GB                    |
| Supervisor | 2 GB                | 6 to 7.5 GB           | 3.6 GB                  |

- **What the memory is:** rustc compiles a crate in one process and holds on to most of what it learned until code
  generation ends. The helm's test build used about 3.6 GB after type and borrow checking, and the rest came with
  working out and generating the code. Checking the same tests without generating code peaked at 3.5 GB.
- **Fewer parallel jobs don't fix it:** with a single code generation slot the helm's test build still needed 9.4 GB.
- **It follows the number of tests, but not in proportion.** With only some of the unit tests kept, the helm's test
  build peaked at 1.9 GB (none), 5.9 GB (a quarter), 8.2 GB (half) and 11.9 GB (all); the supervisor's at 1.7, 3.7, 5.0
  and 7.5 GB. A quarter of the tests needs half the memory because it still reaches much of the same product code.
- **So splitting only the tests of one crate over several test builds is a weak fix.** Each build compiles the shared
  product code again: a quarter of the helm's tests took about half the CPU time of all of them. Code in a dependency
  crate is mostly compiled once, generic code aside, so real crates should do better. That is an expectation; no split
  has been measured.
- **Moving only product code out does little,** because the builds without tests are already small. The tests have to
  move along with the code they test.
- **Wall time:** in the cold build the helm's test build started about 30% of the way in and finished last, so it
  largely decides how long the build takes. Splitting it should shorten cold builds. The effect on rebuilds after an
  edit has not been measured.
- **What the stopgaps did:** reduced debug info without incremental compilation, still in one step, peaked at 14.1 GB.
  Adding the second step brought that to 10.4 GB, and to 9.7 GB with incremental compilation on, so incremental
  compilation makes no clear difference to memory. It does to disk: `target/` came to 8.5 GB without it and 20 GB with
  it, against 39 GB before either stopgap. What's left of the peak is the helm's unit tests compiling alone, or
  everything else compiling side by side, which came to about the same.
- **Growth:** the helm's `src` went from 88,000 lines on 2026-09-24 to 277,000 on 2026-12-24, tests included, and the
  supervisor's from 112,000 to 275,000. The GUI's went from 327,000 to 483,000 in the last month.

## Constraints

- Behavior doesn't change, and no test is dropped to save memory.
- The crate layering holds (`scripts/check-crate-layering.py`): the helm and the supervisor meet only over the wire
  (R-8F135), and the GUI crates never reach the helm. New crates get their place in that check.
- Peak memory across the build is the sum of what compiles at the same time, so several mid-sized crates that build side
  by side can need as much as one large one. Judge a split by the whole build's peak, not only by its largest process.

## Direction

Start with the helm, the largest and the one that decides the build's length. The obstacle is cycles: storage,
provisioning, environments, Tensorlake, the connection manager and session management all refer to one another, and Rust
allows no cycles between crates. The GUI has the same problem (the session list, hosts, launcher and settings refer to
one another), and it links larger test binaries than its share of the code suggests. The supervisor looks better layered
from a count of its module references: most of them point from `service` down.

The first step is one prototype, not a plan for all three crates. Find the part of the helm that is cheapest to separate
and still carries a real share of its tests, move it out with those tests, and measure the whole build again. How much
that saves decides whether and how to continue.

## Open questions

- Which part of the helm can leave first? The store is an obvious candidate by size, but it uses types from launches,
  environments, SSH, notices and several others, which would have to move below it first.
- What makes the helm's tests so much more expensive than the GUI's, which are more code? Large async functions compiled
  into each test are a guess. If it is something specific, fixing it could be cheaper than splitting.
- Where do shared test helpers live once tests span several crates, and does that bring the memory back?
- Would a check that fails when a crate's test build grows past a limit keep this from creeping back, and what could it
  measure reliably?
- When do the stopgaps go away? The two-step build should, once the helm no longer dominates.

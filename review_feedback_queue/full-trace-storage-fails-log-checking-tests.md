# A test run whose trace storage is full makes correct log-checking tests fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Running the tests through the recorder, which is the prescribed way, can turn passing tests red for a reason unrelated
to what they test. When the space for saved traces is full, or one test logs more than its saved files hold, tests that
check their own log messages fail with "trace capture is incomplete". Maintainers and agents are affected, not product
users.

## Details

Bucket: `other`. False test failures in recorded runs; no product user is affected.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `common-teststate-3/l1`, `common-teststate-2/l3`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: No rule or record accepts it. The `LossCounters` and `is_complete` doc comments describe
the behavior without a reason, so part of it may be deliberate.

Location: `crates/farhelm-testtrace/src/lib.rs:523`

`LossCounters::is_complete` (`crates/farhelm-testtrace/src/lib.rs:523`) requires the disk-only counters
`persistence_failures`, `persistent_omitted_events` and `rotated_persistent_events` to be zero, and `push_event` adds
losses from encoding the disk copy to the shared `truncated_fields` (`lib.rs:1426`). `CaptureHandle::snapshot` (598),
matching (608) and `matching_events` (618) then return Err though the in-memory events are untouched, and callers
unwrap: `crates/farhelm-helm/src/test_capture.rs` matching, `crates/farhelm-teststate/src/thread.rs:384`,
`crates/farhelm-common/src/db.rs:438`, `crates/farhelm-supervisor/src/store.rs:13161`, `launch.rs:4067`,
`checkout_trash.rs:1277` and others. All routes need `FARHELM_TEST_TRACE_DIR`, which `scripts/record-test-run.py:1891`
always sets:

1. Slots: one root serves the whole command. With 128 slots taken, `automatic_session_with_persistence` marks a
   persistence failure before the body runs (`lib.rs:1079`), so every later log-checking test fails. Passing supervisor
   runs already hold 80 slots, because re-executed helper copies of the test binary leave unfinished ones behind, which
   leaves 48 for failures.

2. Rotation: one 256 KiB head plus three 256 KiB tails hold JSON, while memory holds 4096 events and 1 MiB of field
   bytes without JSON overhead. A test whose events average more than about 256 encoded bytes rotates the files before
   memory evicts anything.

3. An event whose JSON exceeds 16 KiB after escaping.

No slot exhaustion or rotation was seen. In the manifests of 757 retained recorded runs, whose revisions were not
checked, the highest counts of kept slots are 82, 82, 82, 82, 80, 80, 80 and 80, then 3 and below, and the eight fullest
show no used tail files.

Does any text accept it? No spec rule does: `crates/INTERNALS.md` 'Test support' (R-B7SE2, R-1W173, R-TPVZ8) and the
root rules read do not mention capture completeness, and `docs/test-run-evidence.md` 'Persistent test traces',
`.agents/test-evidence.md` and lore/ state the limits but not this effect. Text that describes the behavior without a
reason: the LossCounters doc (`lib.rs:496`, 'Why an otherwise useful capture cannot support ordinary assertion
matching'), the `is_complete` doc (`lib.rs:522`, 'no collector or diagnostic boundary has discarded evidence'), and the
test `persistent_escaping_loss_is_visible_without_mutating_the_memory_event` (`lib.rs:3182`, 3204), which pins route 3.
So counting disk loss was at least partly deliberate, but nothing says recorded runs may fail tests because of it. The
commit that added persistence (d915e06c0, #421) gives no reason either.

Against it: the contract test `ambient_slot_exhaustion_preserves_body_outcome_and_existing_entries`
(`crates/farhelm-testtrace/tests/libtest_contract.rs:1159`) says exhaustion 'stays diagnostic and cannot replace a
successful child verdict', yet its child `success_has_no_dump` never reads its capture, so it cannot see this. The crate
doc's claim (`lib.rs:8-10`) is about the wrapper's return and panic contract, which does hold; the body changes its own
outcome through the handle, so that sentence is only weak support.

Verify: a child fixture calling `current_capture()`.unwrap().matching(..).unwrap() against a full root. Fix: judge
snapshot()/matching() on in-memory losses only, keep disk losses in metadata, dumps and slot retention, adjust the
escaping test, and add that child case.

Reviewer's suggested bucket: other (test tooling only). Confidence: confirmed by source for the mechanism; likely for it
happening in practice (unverified premise: a run that fills 128 slots or a log-checking test that rotates).

Possible cover: the code comments quoted above; no rule or record known.

A slot is kept for every failure, killed test, `should_panic` test, and every successful test whose capture lost
anything (`crates/farhelm-testtrace/src/persistence.rs:370-374`; the 128 slots are set at `lib.rs:62` and
`persistence.rs:181-249`, the file sizes at `persistence.rs:28` and `252-315`). Once the slots run out, the later false
failures also hide the real cause. As an example of rotation, about 3500 events averaging 300 encoded bytes rotate the
files while memory is complete. Another caller that unwraps the result is
`crates/farhelm-supervisor/src/service/sweep.rs:3976-3979`. No such failure text was found in `FLAKES.md` or
`FLAKES_ARCHIVE.md`.

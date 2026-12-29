# Should automated developer tests keep signaling saved helper process numbers under the existing test-tooling rule?

- Outcome: confident
- Reserved: no
- Asked by: triage of hangup-helper-number-reuse.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

This has no visible effect on anyone using Farhelm. It exists only inside two automated developer tests that check how
Farhelm's background terminal helper behaves on shutdown.

Those two tests start short-lived helper processes, confirm they finished, and then run test cleanup that sends a
forced-stop signal to each helper's saved process number without checking whether the operating system reused that
number for another program in the meantime. On an unusually busy test machine, if the operating system wrapped around
and reassigned a finished helper's number during that same test run, cleanup could kill an unrelated program. That has
never been observed.

An existing developer-tooling rule already allows single-user test tools to signal process numbers recorded during the
same run without rechecking them, but the rule omits its explanation. The choices were to keep that rule and add the
missing explanation; to tighten cleanup in those two tests so they cancel cleanup after confirmed exit and verify
process identity on failure; or to make no change.

## As the user

Someone using Farhelm never encounters this. Only a developer running the test suite alongside other work on the same
machine could ever be affected, and only if an unrelated program were killed by a reused process number during a test
run—which has never been seen.

## Decision

Keep the existing developer-tooling exception and add the missing explanation to the written rules. Nothing changes in
Farhelm or in the two tests.

What the user would still run into:

- Farhelm users run into nothing at all.
- For developers running the test suite, same-run process-number wraparound killing an unrelated process remains a
  theoretical risk. It is avoidable by canceling cleanup after confirmed exit and verifying process identity on failure,
  and was considered small because reuse within the seconds a test takes requires cycling through the operating system's
  whole range of process numbers and has never been observed.

Tightening cleanup in just those two tests was turned down. It fixes one instance while leaving the same allowed pattern
across other test tools, complicates the automatic cleanup hooks installed before the helpers start, and in the second
test—which stops waiting as soon as a shutdown signal is logged, slightly before the helper process finishes
exiting—canceling cleanup early could leave a live helper running.

## Why

Farhelm users are completely unaffected, and for developers the exposure window is brief: cleanup runs right after the
helpers stop, so hitting an unrelated process requires the operating system to cycle through its entire process-number
range in seconds (`pid_max` is in the millions on Linux and about 100k on macOS).

On 2026-10-10 (`#1801`), the maintainer enacted `R-JZ3D1` so single-user developer tooling may signal PIDs recorded
within the same run without rechecking identity; the gap raised in review is only that `R-JZ3D1` lacks a `Why:` line of
its own, while the neighboring `R-AZJV7` already documents why short-window reuse is vanishingly unlikely. In
`crates/agent-host/tests/host_lifecycle.rs`, both tests use bounded waits and `KillByPidFile` guards confined to the
test; the first finishes right after observing exit, and the second waits on a marker file that can appear before exit
completes, so disarming its guard early could leak a live helper. Adding a brief rationale (~3 lines) to `R-JZ3D1`
resolves the rule-level gap without adding bespoke cleanup (~25 lines) to individual tests.

## Where the members differed

All three chose keeping the rule and adding its explanation in the first round, so there was no debate. A and B both
noted that the added explanation should stay accurate—describing the short exposure in these tests rather than claiming
every developer run is short—and B noted that a test holding process numbers across long waits or separate runs would
warrant a different answer. The best argument against is that several agents share a development machine, so an
unobserved wrong kill could disrupt other live work, and tightening the two tests would be small.

## Members' answers

### A, first answer

#### As the user

I can't come up with a situation. This happens only inside Farhelm's own automated tests, so someone using Farhelm never
sees it. A developer would notice only if an unrelated program on their machine were killed during a test run, which has
never been observed.

#### Decision

Keep the existing exception for test tools and add the missing reason. Nothing changes for anyone using Farhelm.

#### Why

You already decided that test tools may signal a process number they recorded in the same run. The complaint is only
that the rule doesn't say why.

I checked both tests. Cleanup runs almost immediately after the test sees the helpers exit. For the wrong process to be
hit, the system would have to go through its whole range of process numbers in that moment. A neighboring rule already
explains why that is vanishingly unlikely.

The added sentence should be accurate. Reuse is vanishingly unlikely over the seconds a test takes. For longer runs the
reason is different: checking identity everywhere would complicate every tool to prevent something never seen on
development machines.

Tightening these two tests would leave the same pattern, still allowed, in the others. That fixes an instance and not
the pattern.

#### What the user would still run into

None.

#### Doubts

Several agents share the development machine, so a wrong kill could hit another agent's work. The odds are still tiny.

Option: A Confidence: confident Limits: none

### B, first answer

#### As the user

I wouldn’t encounter this using Farhelm. As a developer running its tests alongside other work, I’d be upset if a test
killed an unrelated program, however unlikely that was.

#### Decision

Keep the existing development-tooling exception and explain why it covers these tests. Leave the tests unchanged.

#### Why

The risk here requires a helper to exit, its process number to become available again, and the operating system to
assign that very number to another program before cleanup runs.

The first test finishes immediately after observing the processes stop. The second waits for the helper to write a
marker, which can happen before it exits. Its cleanup may therefore still have a legitimate job. Both use bounded waits
and guards confined to the test.

The maintainer explicitly accepted signaling process numbers recorded within the same run. These examples fit the
reasoning particularly well. Adding identity tracking for failure paths would complicate guards deliberately installed
before the helpers even exist.

I’d explain the short exposure in these tests without claiming that every development run is short.

#### What the user would still run into

No effect in Farhelm itself. A developer retains a very small risk of an unrelated process being killed. Disarming
cleanup after confirmed exit and checking process identity on failure would reduce it. The rapid reuse required here
makes that additional machinery hard to justify.

#### Doubts

A test retaining these numbers through long waits or across runs would deserve a different decision.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I never run into this as a Farhelm user. It exists only inside two automated developer tests and has no effect on
Farhelm itself.

#### Decision

Keep the existing developer-tooling rule and add the missing explanation of why same-run process-number reuse is
vanishingly unlikely.

#### Why

On 2026-10-10 (`#1801`), the maintainer explicitly enacted `R-JZ3D1` so single-user development tooling may signal
process numbers recorded within the same run without rechecking them, and `R-AZJV7` already documents why reuse within a
short window is vanishingly unlikely (`pid_max` is in the millions on Linux and ~100k on macOS). Adding that three-line
rationale to `R-JZ3D1` fixes the missing explanation at the rule level instead of adding bespoke cleanup to individual
tests (`KillByPidFile` in `host_lifecycle.rs`), where disarming the guard on marker creation in the second test could
also leak a helper that has not yet finished exiting.

#### What the user would still run into

None. No Farhelm user is affected; for developers running the test suite, same-run process-number wraparound remains
theoretically possible (avoidable with ~25 lines of test cleanup) but has never been observed.

#### Doubts

None.

Option: A Confidence: confident Limits: none

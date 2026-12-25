# How much should be spent on tests that can't catch what they claim to?

- Outcome: confident
- Reserved: no
- Asked by: triage of 189 findings about automated tests, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

Nobody using the app sees these. They are automated tests that would still pass if the feature they guard broke, or
safety checks in the app that have no test. The risk is that a later change breaks something unnoticed. For example:

- A test that a permission is cleared passes even if it isn't, because it starts with none set.
- You can allow an agent on a host to open a port on your computer. No test covers what happens to that permission when
  the host reconnects.
- The test for quitting during an export fails before the file is even created, so the cleanup it names is never tried.

No effect on users today.

The choices were to repair all 189 (A), to repair the 161 that have an obvious repair and protect something that matters
(B), to repair the 109 that need up to about 20 lines of code (C), or to leave them (D).

## As the user

I never see a test. I'd care later, if an update quietly broke something a test should have caught: an approval that
outlives its connection, uninstalling Farhelm from a host without checking that the files are its own, or a retry that
loses my first message.

## Decision

This has no visible effect on users today. Repair 163 of the 189: those in B, and two more. One checks that Farhelm
notices when a host is already managed from another of your computers. The other checks that your first message is kept
when you retry a launch that was interrupted.

The other 26 stay as they are; nothing is deleted. To repair them would need special machinery only for tests, repeat
what another test already covers, or protect something trivial.

What you would still run into: a later change could break one of those 26 details unnoticed. This is avoidable, and
small, because hardly anybody would be affected.

Going by size alone (C) was turned down, because it leaves out some of the tests that protect security and privacy.

## Why

Agents write most of Farhelm's code and trust these tests. A test that can't fail is worse than none, because it says
that something is covered. The two additions guard something that matters and can build on existing tests, for about 110
lines. The repairs are about 4,320 lines in all.

## Where the members differed

All three chose B from the start and differed only on which of the dropped tests to add. One wanted nine more at first.
In the debate all three arrived at the same two. The script reports no majority because all wrote “other”. Two members
would also correct the descriptions of dropped tests that claim more than the test checks. The option the maintainer saw
was extended with the two tests after the council had answered.

## Members' answers

### A, first answer

#### As the user

I never see a test. I care later, when an update quietly breaks something that used to work: a removed permission stays,
a retried session loses my first message, or a cancelled download keeps running. I'd want the checks behind things I
rely on to be real. I wouldn't care about a check that repeats another, or one that guards the shade of a finished
notification.

#### Decision

Do B, plus two of the 28 it drops: `hello-helm-field-checks-untested` and `create-retry-tests-skip-stored-session`. That
repairs 163 tests and drops 26.

#### Why

A test that can't fail is worse than none, because agents make most changes here and trust a green result. The repairs
add no product complexity, so line count matters less than whether a test guards something real. That is why I reject C:
it would drop checks on approvals, uninstalling and unsafe launches for their length alone.

The two I add fit rules the maintainer already set:

- **Greeting checks:** these limit what another machine can send when it connects. The maintainer fixes
  security-boundary tests whatever their size. The existing test always leaves these fields empty, so it mainly needs
  more cases.
- **Create retry:** these tests should catch your first message being lost when an interrupted create is retried. They
  use a state the product never creates. A neighboring test already sets up the right one.

The rest of the 28 that I read are mostly covered elsewhere, guard backstops, or need special timing controls.

#### What the user would still run into

None today. A later change could break one of the 26 unguarded details unnoticed. Nothing fundamental requires that, but
a typical user is unlikely to be bothered.

#### Doubts

The line estimates are rough, and nobody ran the tests with the behavior broken. A repaired test may reveal a real
fault, which should then be handled separately.

Option: other Confidence: confident Limits: small

### A, final answer

#### As the user

I never see a test. I care later, when an update quietly breaks something I rely on, such as retrying a session and
losing my first message. A leftover host entry after I deleted its recipe at just the wrong moment would puzzle me, but
I could remove it.

#### Decision

Take B and add two tests: `hello-helm-field-checks-untested` and `create-retry-tests-skip-stored-session`. For the 26
still dropped, correct any description that claims more than the test checks, and delete any check that can never fail.

#### Why

The two additions protect a boundary between machines and the user's own words. Both can reuse existing test setups.

- **`deleted-recipe-rollback-untested`: description only.** An earlier check already refuses a deleted recipe. The later
  one matters only if the recipe disappears in the brief gap between them. The repair needs a pause that exists only for
  tests, and all it protects against is a rare, removable leftover.
- **The other named tests: leave out.** The upload, delete and host-approval cases have little or no established harm.
  The two test bugs affect only a test that is already failing, or a Mac setup where nobody has seen a failure.

#### What the user would still run into

None today. A later change could break one of the 26 details unnoticed. Nothing fundamental requires that, but a typical
user is unlikely to be bothered.

#### Doubts

If the recipe check were lost entirely, setup might continue into paid work. The user had just confirmed that work, so I
still don't think it justifies new test machinery. Including it would be reasonable.

#### What changed

I added the description corrections, because agents trust what a test says it proves. The case for the recipe test
didn't persuade me once I saw the earlier refusal and how small the gap is.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

I wouldn’t notice any of these test failures today. I would care if an update let an agent use a tunnel approval after
its host reconnected, or if retrying an interrupted session creation lost my first message. I expect those things to
keep working through upgrades.

#### Decision

Take B, adding the tests for ownership fields in the connection greeting, recovering a stored session’s first message
and instructions, and undoing sandbox registration when its recipe disappears.

#### Why

A test earns its keep by catching a mistake someone could plausibly make. The tunnel test currently gets a
missing-session error before reaching the check that binds approval to the connection. That distinction matters enough
to justify a longer test.

Three exclusions from B deserve the same treatment. The ownership checks already have a test structure that can accept
more cases. The retry tests explicitly start without a stored session, although another test shows how to create one.
The recipe test fails before registration, so it cannot catch a regression that leaves a host behind and proceeds toward
billed work.

The earlier rule about cheap repairs makes sense for ordinary coverage. A line count alone gives too little weight to
consequences and too much to repetitive setup. Conversely, building elaborate machinery to duplicate an existing check
buys little.

#### What the user would still run into

None. The remaining gaps concern confidence in future changes. Where an existing test claims more than it establishes,
narrow the claim even if a stronger test is unwarranted.

#### Doubts

I checked representative cases by reading the source. I haven’t established that every proposed repair would catch its
intended regression.

Option: other Confidence: confident Limits: none

### B, final answer

#### As the user

I wouldn’t notice these gaps today. I would care if an update let a reconnecting host inherit an approval, or if
retrying an interrupted session creation lost my first message. I want those protections to survive future changes.

#### Decision

Take B plus `hello-helm-field-checks-untested` and `create-retry-tests-skip-stored-session`. Correct misleading
descriptions on tests left alone, including `deleted-recipe-rollback-untested`.

#### Why

The two additions protect meaningful behavior using existing test machinery. The greeting test needs more cases. A
neighboring retry test already demonstrates how to reproduce the stored session that the first-message tests omit.

The other proposed additions have weaker consequences. The user already approved the host address, the extra upload
bytes would be removed, and no harmful consequence of a late upload write was established. The flood case lacks a
realistic sender. The two test-process faults require unusual conditions and would affect an already failing test or an
unusual Mac configuration.

Correcting misleading descriptions prevents future reviewers from relying on coverage that doesn’t exist.

#### What the user would still run into

None today. Some future regressions could escape detection. Closing those gaps would require additional test machinery
or coverage of unlikely conditions with little established consequence.

#### Doubts

None about the revised selection.

#### What changed

I withdrew my request for a new recipe rollback test. I checked the later snapshot preparation and confirmed it
independently refuses a missing recipe. My original concern about billed work overstated the consequence. A possible
leftover host entry doesn’t justify adding a special pause solely to reproduce that race.

Option: other Confidence: confident Limits: small

### C, first answer

#### As the user

I never see automated tests, so nothing looks broken to me today. What I care about is that future updates don't
silently break things I count on: permissions staying enforced, approvals dying when the asking machine reconnects, the
microphone stopping when I switch tabs or apps, uninstalls refusing to touch the wrong files, and cancelled sandboxes
not doing billed work. I don't care whether internal test helpers or already-covered details get duplicate tests.

#### Decision

Fix the tests with a straightforward repair that guard real product behavior, plus the security, billing, upload-limit,
and broken-test items that Option B excluded: connection-greeting ownership checks, host-add approval not contacting
hosts, oversized and stalled upload limits, deleted-recipe rollback, delete waiting for uploads, and the two actual
test-suite bugs. Drop the remaining ~20 redundant, internal, or heavy-machinery test gaps, and update misleading
descriptions on dropped tests so nobody mistakes them for live guards.

#### Why

Option D leaves false safety nets across core protections, and Option C's 20-line cutoff drops major security and
privacy guards (approval and tunnel origin binding, uninstall ownership, displaced-client typing, microphone cutoff,
import column order), conflicting with Principles 7 and 9. Option B states the right principle, but its 28-item drop
list excludes low-complexity or security/billing guards: `hello-helm-field-checks-untested` needs no new machinery (just
more cases in an existing test), `delete-upload-wait-untested` uses an existing seam,
`deleted-recipe-rollback-untested`, `oversize-upload-test-ignores-writes`, `empty-chunk-flood-test-paced`, and
`host-add-approval-contact-test-gap` guard billing or trust boundaries, and `trailing-host-process-test-pre-exec-alloc`
(~5 lines) and `trailing-agent-host-out-of-descriptors-macos-rlim-infinity` (~10 lines) are real test bugs (post-fork
deadlock risk; macOS CI panic).

#### What the user would still run into

If a future change breaks one of the ~20 dropped behaviors (such as waiting for window size on terminal open or a rare
simultaneous-setup race), the test suite may not catch it. Nothing fundamental prevents testing them—they just require
new test seams or synchronization machinery—but nothing is broken today and several are covered elsewhere, so a typical
user is unlikely to be affected.

#### Doubts

Fixing ~169 tests (~4,400 lines) is still a large queue investment. A sensible maintainer might prefer a leaner
bar—fixing security, privacy, billing, and data-loss guards at any size plus only cheap (~20–30 line) repairs, while
dropping large non-security tests like `agent-environment-launch-success-untested` (~180 lines) or
`version-hover-tests-check-unused-function` (~90 lines).

Option: other Confidence: unsure Limits: small

### C, final answer

#### As the user

I never see automated tests, so nothing looks broken today. What I care about is that future updates don't silently
break things I rely on: permissions staying enforced, approvals dying when the asking machine reconnects, my first
message surviving a retried session start, the microphone stopping when I leave a tab or window, and uninstalls checking
file ownership. I don't care about duplicate checks or heavy test-only machinery for tiny edge cases.

#### Decision

Take Option B and add two of the 28 it drops—`hello-helm-field-checks-untested` (ownership fields in the connection
greeting) and `create-retry-tests-skip-stored-session` (keeping the first message and instructions when retrying an
interrupted start)—repairing 163 tests and dropping 26.

#### Why

Option C's 20-line cutoff drops real security and privacy guards, while adding test-only pauses into production code for
minor checks adds real complexity. The two additions guard important behavior without new test machinery:
`hello-helm-field-checks-untested` (~60 lines) guards a connection-greeting boundary by adding cases to an existing
test, and `create-retry-tests-skip-stored-session` (~50 lines) guards user-typed prompts by reusing the stored-row setup
a neighboring test already has. In contrast, `deleted-recipe-rollback-untested` requires a new test-only pause seam
inside `start_tensorlake_add` between two adjacent reads, while the existing test already covers deleting a recipe while
the creation plan is open.

#### What the user would still run into

None today. A future change could break one of the 26 unguarded details unnoticed; nothing fundamental prevents testing
them, but doing so requires new test seams or duplicates existing coverage, and a typical user is unlikely to be hit.

#### Doubts

The line estimates are rough, and repairing tests may uncover a real defect that needs its own fix.

#### What changed

Changed to match Member A's list (Option B plus `hello-helm-field-checks-untested` and
`create-retry-tests-skip-stored-session`). Reading `create-retry-tests-skip-stored-session` showed it guards user
prompts with zero new machinery. I dropped `deleted-recipe-rollback-untested` after checking that it requires a new
production pause gate, and dropped my other six additions because the chair's facts showed each has negligible user risk
or needs new test seams.

Option: other Confidence: confident Limits: small

## Maintainer review

> Correcting descriptions for tests, I would have also agreed with, but it's a judgment call. Overall, agree with the
> outcome here.

In triage the maintainer chose the 163 repairs. The option didn't include correcting the descriptions of the dropped
tests.

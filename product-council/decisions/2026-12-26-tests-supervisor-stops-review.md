# Follow-ups after strengthening host supervisor tests

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tests-supervisor-stops
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work addressed twelve automated-test gaps in the host supervisor — tightening eleven existing tests (covering
file uploads, failed session deletes, keeping a folder's approval when archiving a checkout fails, telling a reused
process number apart from a running agent, supervisor restarts, keeping the Mac app's connection helper at a steady
path, reading a running program's command line, session summaries, and window resize drags) and adding one new test
verifying that terminal mouse modes are reported to the app. Nothing changed in how Farhelm behaves today. Three
follow-up questions came out of reviewing these changes:

1. **Tightened live process command-line test has not yet run on macOS:** No product behavior changed; this concerns
   only automated test coverage on macOS. The test that reads a running program's command line was tightened from
   checking only for non-empty output to asserting exact equality with the running program's arguments. macOS uses a
   separate platform method to read live command lines, and because the hosted Mac test run checked only the desktop app
   and not the host supervisor, this tightened test has only run on Linux so far. Should Farhelm do nothing new here
   (leaving it to an existing planned follow-up that adds these tests to automated macOS checks), run the existing Mac
   test job now, or add host supervisor tests to the manual hosted-Mac check routine whenever macOS supervisor behavior
   or tests change?
2. **Internal rule-lookup tool misses four rules when inspecting indirect supervisor test files:** This has no visible
   effect on Farhelm users; it affects only the internal tool developers and reviewers use to list the written product
   rules that apply to changed files. When inspecting host supervisor test files that exercise session deletion and
   supervisor startup indirectly, the tool omits four written rules about those behaviors because those tests sit
   outside the areas of the codebase that own those rules. Should Farhelm leave the internal lookup tool as it is, or
   plan a small follow-up teaching it to also include any written rule that names a test in a changed file?
3. **Anything else needed after strengthening host supervisor tests:** Beyond those two items, does anything else across
   these twelve test changes need a fix, follow-up, or decision?

## As the user

1. I would never see this change directly, because nothing in Farhelm changed. What I care about indirectly is that if a
   future update broke how Farhelm reads running programs' command lines on my Mac — which Stop and Delete rely on to
   identify processes — automated Mac checks would catch it before release. Nothing here changed Mac behavior or points
   to a bug today.
2. I would never see the internal rule-lookup tool. What I care about indirectly is that if someone later edits a test
   guarding session deletion or supervisor startup and accidentally weakens it, the reviewer sees the written rule that
   test protects.
3. Nothing changes in how Farhelm behaves today; these repairs only strengthen the automated tests that guard Stop,
   Delete, file uploads, supervisor restarts, window resizing, and terminal mouse modes against future regressions.

## Decision

1. **Tightened live process command-line test has not yet run on macOS — confident:** Do nothing new for this change. An
   existing planned follow-up already schedules adding the host supervisor's process-tracking and cleanup tests —
   including this tightened command-line test — to automated macOS test and release runs. Running the existing Mac test
   job right now was turned down because that job does not currently include this test in its selection, so running it
   unchanged would not exercise the command-line check; adding a separate manual Mac check reminder was turned down
   because permanent automated coverage in Mac test and release runs is more reliable and avoids duplicating work
   already planned. Nothing changes for Farhelm users.
   - _Limits:_ None for Farhelm users. Until that existing planned follow-up is completed, a macOS-specific quirk in the
     tightened command-line check will not be caught automatically on macOS (avoidable by prioritizing that existing
     follow-up; small because no macOS product behavior changed here and other macOS tests already exercise reading live
     command lines).
2. **Internal rule-lookup tool misses four rules when inspecting indirect supervisor test files — confident:** Plan a
   small follow-up teaching the internal rule-lookup tool to also include any written rule that names a test in a
   changed file, shown as compact one-line entries so the list stays short, and ignoring rules merely mentioned in code
   comments. Leaving the tool unchanged was turned down because reviewers rely on its output to catch weakened tests
   across different parts of the codebase, and checking the codebase showed almost all rules naming big supervisor test
   files are already shown — adding only a handful of missing one-line entries for typical files. Scanning arbitrary
   comment mentions was turned down because comments often cite an unrelated rule only for contrast rather than testing
   it. Nothing changes for Farhelm users.
   - _Limits:_ None for Farhelm users. Rules mentioned only in a test's comments rather than naming that test as
     enforcing them still will not appear automatically (avoidable by scanning comments too, which pulls in noisy
     contrasting rules; small — when a test genuinely enforces a rule, the remedy is to list that test on the rule).
3. **Anything else — confident:** Nothing else needs to happen beyond item 2's small follow-up to the internal
   rule-lookup tool (and letting the existing macOS test follow-up cover item 1). All twelve test gaps are resolved and
   each repaired test was verified to fail when its safeguard is broken; an unrelated intermittent test failure noticed
   while verifying these changes is already tracked separately for repair; and leaving out a full end-to-end reconnect
   test for terminal mouse modes — while keeping an unused helper test program that had already been added — matches an
   earlier maintainer decision. Nothing changes for Farhelm users.
   - _Limits:_ None directly for Farhelm users. Terminal mouse-mode forwarding still tests mode encoding and app-side
     reconnect handling separately rather than in one end-to-end reconnect test, and keeps an unused helper test program
     (avoidable by adding that end-to-end test or removing the helper program; small because both halves are already
     tested and the maintainer earlier decided to leave the end-to-end check out).

## Why

1. **macOS coverage of live command-line reading:** In `.github/workflows/ci.yml` (`uninstall-macos`, line 104), the
   on-demand Mac job currently filters `farhelm-supervisor --lib` with
   `-E 'test(/managed_supervisor::|procs::tests::finished_exiting/)'`, and `.github/dist-build-setup.yml` /
   `release.yml` also omit `procs::tests::a_process_argv_read_returns_the_live_command_line`. However, `TODO.md` (line
   950, from `agents-start-behind-wrappers`) already has an unplanned entry — _"Run existing process-tracking and
   cleanup unit tests in automated macOS CI checks"_ — to add `procs::` and `service::sweep::` to both
   `.github/dist-build-setup.yml` and `.github/workflows/ci.yml` (`uninstall-macos`) and update `.agents/validation.md`
   and `.agents/run-all-tests.md`. That existing entry is the exact permanent fix, avoids a duplicate plan, and belongs
   in automated CI rather than ad-hoc landing reminders. No macOS production code changed in `tests-supervisor-stops`
   (the only production edit was splitting a Linux reader helper), and macOS `hosts::` tests already exercise
   `read_process_argv`.
2. **`scripts/spec-for` reverse lookup:** `scripts/spec-for` currently routes only `CONTRACT.md` of module dependencies,
   so when run on `crates/farhelm-supervisor/src/service/teardown.rs` and
   `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs` it misses `R-BRTEW`, `R-3JDHA`, and `R-HQJ57`
   even though all three explicitly name those files in `enforced_by:`. Direct measurement across the repository showed
   that most `enforced_by:` references on large supervisor test files are _already_ routed by `spec-for`: the actual
   missed counts are 4 on `agent_requests.rs` (of 250), 6 on `direct_agents.rs` (of 68), 7 on `teardown.rs` (of 27), 22
   on `host_terminals.rs`, 47 on `service/core.rs`, and 60 on `helm/store.rs`. Because `scripts/spec-for` already
   resolves `enforced_by:` paths and supports compact one-line `pinned_rules` at the `INDEX` tier, reverse lookup adds
   under 5 KB even on the single largest file (out of a 175.8 KB shard budget), matching the 2026-12-24 ruling to fix
   internal tools that silently drop rules reviewers need. Arbitrary comment citations are excluded because
   `direct_agents.rs:7645` mentions `R-FHJE0` only to contrast what retry does versus startup, not because the test
   enforces `R-FHJE0`.
3. **Nothing else needed:** All twelve findings in `tests-supervisor-stops` (ten repaired, two already fixed on main)
   were verified against deliberate fault injections. The unrelated flaky supervisor test
   (`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) seen during landing is already
   recorded in `FLAKES.md`, `deflake/known-flakes.txt`, and `TODO.md`. Keeping the unused `mouse-modes` fixture and
   omitting an end-to-end reconnect mouse-mode test honors the maintainer's recorded triage decision.

## Where the members differed

- **Q6 (confident, settled in round 2):** In round 1, Member A chose Option A after spotting the existing `TODO.md`
  entry (line 950) that already covers adding `procs::` and `service::sweep::` to `.github/workflows/ci.yml`
  (`uninstall-macos`) and `.github/dist-build-setup.yml`; Member B chose Option C (selecting relevant macOS supervisor
  tests when landing rents a Mac) and Member C chose `other` (widening `uninstall-macos`, documenting it, and running
  macOS CI once), neither having noticed that `TODO.md` entry. Once round 2 confirmed the existing `TODO.md` entry, B
  and C both moved to Option A, settling Q6 unanimously and confidently. (The best argument against doing nothing new is
  that the existing `TODO.md` entry has no set date, so the tightened assertion waits on macOS until that entry runs.)
- **Q7 (confident, settled in round 3):** In round 1, Member A chose Option A (citing ~210–250 total `enforced_by:`
  references on large supervisor test files as too noisy), Member C chose Option B (reverse lookup on `enforced_by:`
  rendered compactly as `pinned_rules`), and Member B chose `other` (reverse lookup on both `enforced_by:` and explicit
  rule citations, narrowed to changed tests in diff mode). In round 2, A held Option A, B narrowed `other` to changed
  test definitions plus explicit citations (unsure about cross-language test-boundary parsing), and C measured the
  actual _missed_ (not already routed) `enforced_by:` counts (4–7 on `agent_requests.rs`, `direct_agents.rs`, and
  `teardown.rs`, and at most 60 compact one-line titles on `helm/store.rs`) while arguing against routing arbitrary
  comment citations like `R-FHJE0` in `direct_agents.rs:7645`. In round 3, both A and B moved to Option B with
  confidence after weighing the missed-only counts and the comment-citation distinction. One implementation nuance
  remained: Member A also suggested narrowing to changed test functions when `spec-for` is given a diff (especially for
  the largest files), whereas Members B and C favored starting with file-level reverse lookup and deferring diff-based
  test-boundary parsing unless experience shows extra noise. (The best argument against Option B is that no known bug
  has resulted from this gap yet, so it is low priority.)
- **Q8 (confident, settled in round 1):** All three members agreed unanimously and confidently on Option A from round 1;
  no debate round was needed.

## Members' answers

### Q6: A, first answer

#### As the user

I would see nothing, because this only concerns a test. If Farhelm misread a program's command line on my Mac, Stop or
Delete might misjudge a process, and I would care about that. Nothing suggests that it does: the Mac code itself didn't
change here.

#### Decision

Do nothing new for this plan. TODO.md already has an entry to run these process tests automatically in the Mac checks,
and that covers this test.

#### Why

- **The follow-up already exists.** The entry "Run existing process-tracking and cleanup unit tests in automated macOS
  CI checks" adds the whole group that contains this test, both to the on-demand Mac job and to the release checks. A
  second plan would duplicate it.
- **B wouldn't work as written.** The on-demand Mac job picks its tests by name, and this one isn't among them. Someone
  would have to change the job first, which is the TODO entry.
- **C puts it in the wrong place.** An automatic check is better than another item on the landing monitor's list.
- **The risk is low.** Only the test became stricter. Mac tests that already run also rely on the same command-line
  reading, for example when they check a process before stopping it.

#### What the user would still run into

None. Until the TODO entry is done, a Mac-only difference would show up later than it could, but no user would notice
the test itself.

#### Doubts

The stricter test might fail on a Mac the first time it runs. That would then be looked at as part of the TODO entry.

Option: A Confidence: confident Limits: none

### Q6: A, final answer

#### As the user

I would see nothing, because this only concerns a test. I'd care if Farhelm misread running programs on my Mac, but the
Mac code didn't change here and nothing suggests a fault.

#### Decision

Do nothing new for this plan. The entry already in TODO.md adds this whole group of tests, including this one, to the
automatic Mac checks.

#### Why

- **The existing entry is the right fix.** It covers the on-demand Mac job, the release checks and the documentation
  that lists them. A second follow-up would duplicate it.
- **An automatic check beats a reminder.** Guidance for the landing monitor depends on someone judging correctly each
  time. Tests in the release checks run anyway.
- **It isn't urgent.** Only the test became stricter. Mac tests that already run also rely on reading a program's
  command line.

#### What the user would still run into

None.

#### Doubts

The entry has no date. If it is never done, this test stays unrun on a Mac. The stricter test could also fail the first
time it runs there.

#### What changed

Nothing. Members B and C are right that today's Mac jobs skip this test, so waiting for the next run is not enough by
itself. That is what the TODO entry fixes, and neither had seen it. Member C's change to the job is part of that entry.
Running the Mac job once now would mean making that change first.

Option: A Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I wouldn’t notice this test change. I would care if a Mac host eventually stopped recognizing which agent a conversation
belonged to, and nobody caught it because all the checks had run on Linux.

As the maintainer, I’d want a Mac test result when a change depends on how a Mac reads a running process.

#### Decision

Include the relevant supervisor tests in hosted Mac checks when changes exercise Mac-specific behavior. Include the
tightened command-line test in that coverage.

#### Why

The Mac reader obtains its data differently from Linux. Its parsing tests can run on Linux, but they cannot establish
what a live Mac process actually returns.

Waiting for ordinary CI is less reassuring than the brief suggests. The current on-demand Mac job selects particular
supervisor tests, and this one falls outside its filters. The release workflow’s Mac supervisor selection also omits it.
Running the existing jobs unchanged would leave the question open.

The landing already rented a Mac for other changes. Selecting the relevant supervisor tests there would close this
recurring gap without requiring the entire supervisor suite or a separate Mac job for every test repair.

#### What the user would still run into

None.

#### Doubts

There is no evidence of a Mac product regression. The Mac reader itself did not change, and its parser already has
coverage. I would avoid making unrelated supervisor edits a reason to rent a Mac. The additional check is worthwhile
when the behavior under test differs by platform.

Option: C Confidence: confident Limits: none

### Q6: B, final answer

#### As the user

I wouldn’t notice the test becoming stricter. I would care if an update broke how Farhelm recognizes running programs on
my Mac and the automated checks missed it.

Nothing here suggests that the Mac behavior changed.

#### Decision

Do nothing additional for this plan. The existing work item to run process-tracking and cleanup tests automatically on
macOS covers this test.

#### Why

The Mac reader obtains command-line information differently from Linux. Running the live test on a Mac is worthwhile.

The existing work item covers the relevant supervisor tests in both the on-demand Mac job and the release checks. That
provides lasting coverage without relying on someone remembering which tests to select during landing.

The current on-demand job excludes this test, so starting it unchanged would accomplish nothing. The only production
refactoring in the command-line reader was on Linux. There is no evidence that warrants accelerating the Mac work
specifically for this assertion.

#### What the user would still run into

None. A Mac-specific difference in the test might be discovered later, when the existing work item is completed.

#### Doubts

None.

#### What changed

I missed the existing work item in my first answer. A’s finding changes my recommendation. Automated coverage in both
workflows addresses the recurring problem more reliably than the additional landing guidance I proposed, and there is no
reason to commission the same work twice.

Option: A Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I never see internal tests, and nothing changed in how Farhelm behaves. I care indirectly if Mac-specific process
command-line reading breaks or stalls future releases because its live tests never actually run on macOS.

#### Decision

Plan a small follow-up to widen the macOS on-demand CI job so it runs the supervisor's process-table tests (including
the tightened live command-line test), note in the landing and validation docs that hosted Mac landing checks should
include macOS supervisor tests when macOS supervisor code or tests change, and run that macOS CI suite once to verify
the tightened test passes on macOS.

#### Why

Checking the repository shows flaws in all three listed options' premises:

- `.github/workflows/ci.yml`'s `uninstall-macos` job filters only `procs::tests::finished_exiting` (line 104), and
  `release.yml` runs no `procs::tests::` at all—so neither Option A ("until the next macOS CI run naturally exercises
  it") nor Option B (running current on-demand CI) will execute `a_process_argv_read_returns_the_live_command_line`.
- `plans/.agents/landing.md` has no checked-in hosted Mac check list for Option C to edit directly.

Because `uninstall-macos` already builds `farhelm-supervisor --lib`, widening `procs::tests::finished_exiting` to
`procs::tests::` is a one-token filter change that adds macOS `KERN_PROCARGS2` coverage for almost zero cost and fixes
the recurring blind spot (Principle 12).

#### What the user would still run into

- Nothing directly for users. Other macOS-capable supervisor tests outside the selected platform filters still wait for
  full Mac runs (avoidable by running all `farhelm-supervisor` unit tests on macOS CI at higher runner time; small
  because the selected filters cover the macOS-specific code).

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I never see internal tests, and nothing changed in how Farhelm behaves. I only care indirectly that Mac-specific process
command-line reading eventually gets exercised on macOS so a Mac-only quirk would not go unnoticed.

#### Decision

Do nothing new for this plan. An existing `TODO.md` entry already schedules adding the supervisor's process-tracking and
cleanup unit tests (including this tightened command-line test) to automated macOS CI and release checks.

#### Why

Checking `TODO.md` (line 950, from `agents-start-behind-wrappers`) confirms an existing entry already covers adding
`farhelm-supervisor`'s `procs::` and `service::sweep::` unit tests to `.github/dist-build-setup.yml` and
`.github/workflows/ci.yml` (`uninstall-macos`) and updating `.agents/validation.md` and `.agents/run-all-tests.md`. That
is the exact fix needed, and it belongs in automated CI and validation docs rather than a separate landing-only
checklist (Option C), since the landing monitor follows `.agents/validation.md`.

No Mac product code changed in `tests-supervisor-stops`, and `hosts::` tests on macOS already exercise
`read_process_argv`, so creating a duplicate follow-up or running an ad-hoc Mac job now adds churn without value.

#### What the user would still run into

- Nothing directly for users. Until the existing `TODO.md` item runs, a macOS-specific quirk in the tightened
  command-line assertion won't be caught by CI (avoidable by prioritizing that `TODO.md` entry; small because no product
  code changed and the work is already tracked).

#### Doubts

None.

#### What changed

Changed from `other` to Option A after the chair and Member A pointed out the existing `TODO.md` entry (line 950) that
already covers widening `.github/workflows/ci.yml` (`uninstall-macos`), `.github/dist-build-setup.yml`, and
`.agents/validation.md` to run `procs::` on macOS.

Option: A Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I would never see this. It affects only the agents that develop Farhelm, when they ask which written rules apply to a
file. I can't come up with a situation where a Farhelm user is affected.

#### Decision

Leave the rule-lookup tool as it is.

#### Why

- **The proposed change wouldn't find all four rules.** The rule about what a retried create asks (R-FHJE0) lists tests
  only in files this plan didn't change, so it would still be missed.
- **It would add a lot of noise.** Some supervisor test files are huge and serve many rules. The written rules name
  tests in one of them about 250 times, and in another about 210 times. Listing every such rule for any edit there would
  bury the few that matter in a reading list that is already long.
- **Nothing went wrong.** The plan named the four rules itself, and they were checked.

A narrower version, listing only the rules that name a test whose own lines changed, would be quieter. I would wait
until a missed rule has caused a real mistake.

#### What the user would still run into

None. Developers may still have to name such indirect rules by hand in a plan.

#### Doubts

A future plan could forget to name such a rule, and a reviewer might then miss it. The narrower version would be the
right answer if that happens.

Option: A Confidence: confident Limits: none

### Q7: A, final answer

#### As the user

I would never see this. It affects only the agents that develop Farhelm, when they ask which written rules apply to a
file. It matters to me indirectly: if someone weakens a test that guards Delete, I'd want the reviewer to have seen the
rule behind it.

#### Decision

Plan a small follow-up. The rule-lookup tool also lists every rule that names a test in a changed file, as one short
line each. When it is given a diff and can tell which tests changed, it lists only the rules for those tests. It doesn't
follow rules that are merely mentioned in comments.

#### Why

- **It fills a real gap at a low price.** The rules already record which tests enforce them, and the tool can already
  show single rules compactly.
- **There is little noise.** Most rules that name these tests are already listed, so only a few lines are added for most
  files.
- **It fits an earlier decision.** The maintainer chose to fix tools that give reviewers a wrong result.
- **Comments are a poor source.** They often mention a rule only to contrast it with something else. If a test really
  enforces a rule, that rule should name the test.

#### What the user would still run into

None. Developers would still miss a rule that is connected to a test only through a comment. The remedy is to add the
test to that rule's list.

#### Doubts

No known mistake has come from this gap, so it has low priority. For the largest files, the limit to changed tests
matters most.

#### What changed

I moved from A to B. My counts of 210 to 250 included rules the tool already lists. I checked the largest supervisor
file: about 50 references are in rule files the tool doesn't list for it, close to Member C's 47. That removes my main
objection.

Option: B Confidence: confident Limits: none

### Q7: B, first answer

#### As the user

I wouldn’t encounter the lookup tool. I would care if a later update stopped a launch that was still getting started, or
removed an agent’s trust in a folder that Farhelm had left in place.

As someone reviewing a change to the tests for those behaviors, I’d expect the written rules they protect to be easy to
find.

#### Decision

Have the lookup tool include rules that name tests in a changed file, along with rules explicitly cited by those tests.
Keep the additional results focused on the individual rules.

#### Why

The proposed lookup in B is useful but would recover only three of the four examples. R-FHJE0 lists tests in other
files. The changed startup test cites it directly because it explains why retrying a launch may stop a process that
ordinary startup must leave alone.

The tool already parses enforcement references and resolves their paths. Reusing that information and following explicit
rule citations would cover both relationships. Show the additional rule titles and why they were included, without
requiring reviewers to read every internal rule of the neighboring modules.

The maintainer previously agreed to fix incomplete rule lists because reviewers depend on them. This is another instance
of that problem.

#### What the user would still run into

None.

#### Doubts

Large files combine many tests and production functions. A file-wide lookup could add considerable noise. Where a diff
identifies the affected tests reliably, narrow the extra results to those tests. Reviewers will still need judgment for
indirect relationships that nobody has recorded.

Option: other Confidence: confident Limits: none

### Q7: B, final answer

#### As the user

I never see the internal rule-lookup tool. I would care if a future update stopped a launch that was still getting
started or removed trust from a folder Farhelm had failed to archive.

As a reviewer, I’d want the rules protected by the tests I’m changing to appear automatically.

#### Decision

Add reverse lookup for rules that explicitly list tests in changed files. Show newly discovered rules compactly, and
leave ordinary comment citations outside the automatic lookup.

#### Why

Three of the four missing rules have explicit enforcement references to the changed files. The fourth, R-FHJE0, explains
how retrying a launch differs from supervisor startup. That is useful context, but the changed test does not enforce the
retry behavior.

The tool already resolves enforcement references and can display individual rule titles. The additional reading appears
modest once rules already listed are excluded. The two files in question add six and seven rules respectively.

I would implement the file-level lookup first. Narrowing it to changed test definitions can wait until experience
demonstrates that the extra results are distracting.

#### What the user would still run into

None. Reviewers would still have to identify contextual relationships that the enforcement lists do not express.

#### Doubts

None.

#### What changed

C’s measurement changes my recommendation. The earlier counts included many references the tool already covers, which
overstated the cost of file-level lookup. C also makes a convincing distinction between a rule a test enforces and one
its author cites to explain a different operation. That removes my reason to add comment scanning or require test-level
diff analysis now.

Option: B Confidence: confident Limits: none

### Q7: C, first answer

#### As the user

I never see Farhelm's internal rule-lookup script, so nothing changes for me today. I care indirectly if a future edit
to a test guarding Delete or supervisor startup weakens that test without a reviewer seeing the written rule it
enforces.

#### Decision

Plan a small follow-up teaching the internal rule-lookup script to also list any written rule whose listed enforcing
tests reference a changed file, rendered compactly as pinned rules.

#### Why

Running `scripts/spec-for` on `crates/farhelm-supervisor/src/service/teardown.rs` and
`crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs` confirms the gap: `spec-for` routes only
`CONTRACT.md` of module dependencies, so it omits `R-BRTEW` and `R-3JDHA` (`agent_kind/INTERNALS.md`) and `R-HQJ57`
(`host_launch/INTERNALS.md`) even though all three explicitly name those files in `enforced_by:`. (Note that `R-FHJE0`
is only mentioned in a comment in `direct_agents.rs`, not in its `enforced_by:`.)

This matches the 2026-12-24 maintainer-tools ruling to fix tool faults that silently drop rules a reviewer must read
(Principle 12). `scripts/spec-for` already parses and resolves every `enforced_by:` target and already supports compact
`pinned_rules` on `INDEX` entries in `resolve()`, so adding reverse lookup by changed path is small and keeps shard
budgets bounded without pulling whole `INTERNALS.md` files into unrelated changes.

#### What the user would still run into

- Nothing for users. Rules only mentioned in a test's comments without an `enforced_by:` entry (like `R-FHJE0` in
  `direct_agents.rs`) still will not auto-route (avoidable by routing comment citations too, which would add noise;
  small).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I never see Farhelm's internal rule-lookup script, so nothing changes for me today. I care indirectly if a future edit
to a test guarding Delete or supervisor startup weakens that test without a reviewer seeing the written rule it
enforces.

#### Decision

Plan a small follow-up teaching the internal rule-lookup script to also include any written rule whose listed enforcing
tests reference a changed file, rendered compactly as pinned rules (excluding arbitrary comment citations).

#### Why

Running a direct measurement over the repository shows Member A's 210–250 noise figure counted _already-routed_ rules
rather than missed ones. The actual _missed_ `enforced_by:` rule counts are small: 4 on `agent_requests.rs` (of 250), 6
on `direct_agents.rs` (of 68), 7 on `teardown.rs` (of 27), 22 on `host_terminals.rs`, 47 on `service/core.rs`, and 60 on
`helm/store.rs`. Using `scripts/spec-for`'s existing `enforced_by:` path resolution and compact one-line `pinned_rules`
rendering at the `INDEX` tier adds ~0.5 KB on `teardown.rs`/`direct_agents.rs` and under 5 KB even on the single largest
file in the repository (out of a 175.8 KB shard budget).

This catches `R-BRTEW`, `R-3JDHA`, and `R-HQJ57` deterministically without relying on reviewers remembering to manually
grep specs, matching the 2026-12-24 maintainer-tools ruling. I decline Member B's additions: parsing changed test
boundaries across languages adds fragile complexity (as B's own doubts note) for modest savings over already-small
missed counts, and routing arbitrary comment citations like `R-FHJE0` pulls in contrasting background rules a test does
not enforce.

#### What the user would still run into

- Nothing for users. Rules mentioned only in comments without an `enforced_by:` entry (like `R-FHJE0` in
  `direct_agents.rs`) still will not auto-route (avoidable by routing comment citations too, which adds noise; small).

#### Doubts

None.

#### What changed

Held Option B and `confident`. Member A's main objection relied on total reference counts (210–250) rather than the
measured missed counts (4–7 on typical files, ≤60 compact one-line titles at worst), and Member B's diff-parsing plus
comment-citation proposal adds fragility and false positives compared to simple `enforced_by:` reverse lookup via
`pinned_rules`.

Option: B Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

Nothing changes for me. Stop, Delete, uploads and startup behave as before, and the tests that guard them now catch more
mistakes.

#### Decision

Nothing else needs to happen.

#### Why

I went through the report's remaining points:

- **The unreliable test found during the landing** is already recorded in FLAKES.md and TODO.md, with its cause and a
  fix that worked in 400 of 400 tries. It isn't one of this plan's tests.
- **No test covers mouse modes across a whole reconnect.** The new test covers the state Farhelm builds for the app. The
  maintainer's triage outcome left the longer journey out on purpose, and no fault is known there. If it ever broke, the
  mouse would misbehave in a terminal after a reconnect, which is annoying but loses nothing.
- **The unused test program for that journey** was allowed to stay, and it does no harm.
- **The one edit outside the tests** splits a function in two so that it can be tested. The report says the result is
  the same, and all tests passed afterwards.

#### What the user would still run into

None.

#### Doubts

I relied on the report for the runs that showed each repaired test can fail. I didn't repeat them.

Option: A Confidence: confident Limits: none

### Q8: B, first answer

#### As the user

I use a terminal program that handles clicks and drags. After reconnecting, I expect it to keep handling them. I’d
notice immediately if dragging started selecting text instead.

I can’t identify a current failure of that behavior from these changes. The other repairs likewise change what a future
regression would reveal, without changing how my sessions work today.

#### Decision

No further work is needed for this plan beyond the coverage decisions in Q6 and Q7. Keep the unrelated intermittent test
failure in its existing repair queue.

#### Why

The repaired tests now exercise meaningful distinctions, including waiting for both uploads, leaving a genuinely
stoppable launch alone, and recognizing a process number that belongs to somebody else. The report records deliberate
mistakes that demonstrated the checks can fail.

The mouse test covers turning each mode on and off through encoding and client application. The app separately tests
reconnecting with mouse reporting enabled. The remaining gap is whether the supervisor actually sends the right state
during replay. The agreed scope explicitly left out a full reconnect test and allowed retaining the unused fixture. I
see no new evidence that warrants reopening that decision.

The unrelated checkout test failure is already recorded in `FLAKES.md` and the known-flakes list.

#### What the user would still run into

A future regression specifically in replay could escape the separate mouse tests. An automated reconnect test using the
existing fixture could cover it. The gap is small because the mode conversion and the app’s handling after reconnect are
already covered independently.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q8: C, first answer

#### As the user

Nothing in Farhelm's behavior changed; these were internal test repairs so future regressions in uploads, Delete, Stop,
supervisor startup, Mac app paths, command-line reading, reports, window resizing, and mouse modes are caught
automatically. Beyond Q6 and Q7, nothing is left open.

#### Decision

Nothing else needs to happen beyond Q6 and Q7.

#### Why

All twelve findings in `tests-supervisor-stops` are settled (ten repaired, two confirmed already fixed on main) and were
verified against deliberate fault injections. The unrelated flaky supervisor test
(`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) uncovered during landing is already
recorded in `FLAKES.md`, `deflake/known-flakes.txt`, and `TODO.md`. Leaving out an end-to-end reconnect mouse-mode test
and keeping the unused `mouse-modes` fixture matches the maintainer's triage decision.

#### What the user would still run into

- Mouse-mode forwarding still lacks an end-to-end reconnect test and keeps an unused fixture program (avoidable by
  adding that test or deleting the fixture; small because unit tests cover emulator-to-client state encoding and triage
  already deferred the end-to-end check).

#### Doubts

None.

Option: A Confidence: confident Limits: small

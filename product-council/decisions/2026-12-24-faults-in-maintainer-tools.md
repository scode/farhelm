# How much should be spent on faults in the maintainer's own tools?

- Outcome: tentative
- Reserved: no
- Asked by: triage of 52 findings about the maintainer's own tools, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

Nobody using the app sees these. They are faults in the scripts that check rules, run release tests on Macs, try new
agent versions and pick the next piece of planned work. For example:

- The live check that Goose asks before acting only looks at whether Farhelm started Goose with the right setting, not
  at whether Goose asks. If Goose stopped asking, the check would still pass.
- Copying files to a release test machine fails, and the tool can then neither collect results nor stop.
- A check of a new Codex version types into a question instead of the prompt, and could change the maintainer's own
  Codex settings.

No direct effect on users. The maintainer or an agent runs into them during releases and reviews.

The choices were to fix the 42 that give a wrong result or get stuck (A), to fix the 24 that need up to about 20 lines
of code (B), or to leave them (C).

## As the user

I never meet these tools. But I depend on them: if a check says that a release is fine when it isn't, the bad release
reaches me.

The maintainer does meet them. If a test promises to use a private Codex folder, they'd want it never to touch their
real one.

## Decision

Users wouldn't see any of this directly. The recommendation is to fix 44 of the 52: those in A, and two that A leaves
out:

- A test of new Codex versions always stays in its private folder.
- A release test on a Mac records for each step whether the app was restarted. Afterwards a script goes over the results
  again to catch contradictions, but it skips some steps. It will cover them all.

What the maintainer would still run into in the other eight: now and then a check that fails for no good reason, a slow
retry, or a leftover program after a test was killed. This is avoidable and small, because it is visible and hides
nothing.

Going by size alone (B) was turned down, because it drops the faults that let a check pass wrongly.

## Why

The maintainer's earlier rule was to fix only what falsifies results or crashes. A check that passes wrongly is exactly
that. The fault with the Codex folder had been fixed for Grok under the same rule. The 44 fixes are about 1,100 lines.

## Where the members differed

All three chose A from the start and added different ones. After the debate all three include the Codex folder. Two
include the second look at Mac releases, because that check exists to catch results that contradict each other. The
third thinks that the check on the test machine already covers it. The script reports no majority because all wrote
“other”. The option the maintainer saw was extended with both after the council had answered.

## Members' answers

### A, first answer

#### As the user

As someone using Farhelm, I never meet these tools. As the maintainer, I meet them during a release or when a new agent
version comes out. I'd want a pass to mean it passed, and I'd want a failed run to stop cleanly. The worst case reaches
users: a check says Goose still asks before acting when it no longer does, and that ships.

#### Decision

Fix the tools that give a wrong result or get stuck, and drop the other ten.

#### Why

This continues the maintainer's rule of fixing what corrupts evidence or crashes. A check that passes wrongly is the
clearest case of corrupt evidence. The Goose check really does compare only the command Farhelm wrote, never what Goose
did.

Size alone (B) is the wrong filter. It would drop the Goose check, the release trial that gets stuck after a failed
copy, and the review helper that leaves out rules a reviewer must read.

The ten dropped are tolerable. Most fail loudly, waste some time, leave an idle process, or need an unusual setup. One
looks like a wrong pass, the second check of app restarts in release tests. However, the test machine already makes that
check itself, so only a duplicate is missing.

#### What the user would still run into

Nothing for users. The maintainer may still see an occasional false failure, a slow retry, or a leftover process.
Nothing fundamental requires these, but they are visible and recoverable.

#### Doubts

One dropped item can make live Codex checks use the maintainer's real Codex folder. It happens only if their shell
startup files set that folder, and the instructions already warn about it. If the maintainer's shell does that, this
item should be fixed too. Nothing was run to confirm any of these.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

As someone using Farhelm, I never meet these tools. As the maintainer, I'd want a pass to mean it passed. I'd also want
a check that says it uses a private Codex folder never to touch my real one.

#### Decision

Take A and add `trailing-drift-codex-home-login-shell-escape`. Leave the other three out.

#### Why

The Codex fault has a direct precedent. The maintainer's rule led to the same fault being fixed for Grok, although
nobody had seen the trigger there either. A warning in the instructions doesn't make a "private" check private.

The other three don't meet that rule:

- **`trailing-skydive-reconcile-skips-non-common-desktop-track`:** the test machine already checks every step, using the
  same comparison. The second look would only catch a fault in the first one's reporting.
- **`trailing-spec-for-strip-cfg-test-parsing`:** it affects only an advisory check, and no wrong result was shown on
  today's code.
- **`trailing-spec-for-since-drops-added-then-removed-obligations`:** a requirement that came and went leaves nothing
  different from the starting point.

#### What the user would still run into

Nothing for users. The maintainer may still see an occasional false failure, a slow retry or a leftover process. Nothing
fundamental requires these, but they are visible and recoverable.

#### Doubts

The release-test item is the closest call. An independent second look has some value before a release, so including it
would be reasonable.

#### What changed

I moved the Codex item in. I had made it depend on the maintainer's own shell setup, but the Grok fix shows that the
maintainer didn't require that. The argument for the release-test item didn't move me, because the first check already
covers every step.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

As someone running Farhelm, I’d never open these tools. As the maintainer, I’d be upset if checking a new Codex version
changed my usual settings, or if I shipped an update believing I’d verified that an agent asks permission when I hadn’t.

#### Decision

Take A and also fix the private Codex checks that can use the real configuration folder, and the Mac release checks that
accept inconsistent evidence about which app was running.

#### Why

A green result influences a decision to ship. Goose’s check can confirm the permission choice after inspecting Farhelm’s
intended launch command and seeing the agent ready for input. Neither establishes that Goose honored the choice. Report
exactly what was observed if stronger evidence is unavailable.

The private Codex checks can inherit a different configuration folder from the maintainer’s shell startup files. Farhelm
already supports applying a folder choice afterward to both the home lookup and Codex itself. That’s a reasonable cost
for isolation.

The Mac guest tracks which app restarted, but the independent check of exported results skips that comparison for some
steps. Contradictory evidence should stop a pass.

I would leave speculative input variations and machinery for handling extraordinary test-process termination alone.

#### What the user would still run into

An agent check may report that it couldn’t verify a permission mode. Where the agent supplies no reliable indication,
that uncertainty is necessary. A live check can also occasionally need repeating after a missed Enter. Retrying safely
would require knowing the prompt is still active. A visible failure is preferable to answering a new question.

#### Doubts

I couldn’t establish whether Goose exposes a reliable indication of its active mode. The reporting decision holds either
way.

Option: other Confidence: confident Limits: small

### B, final answer

#### As the user

As a maintainer, I expect a private Codex check to leave my usual configuration alone. When reviewing a Mac release
trial, I want to know that the app actually restarted and that the observations came from the intended app. A misleading
pass could affect everyone who installs the release.

#### Decision

Take A plus `trailing-drift-codex-home-login-shell-escape` and
`trailing-skydive-reconcile-skips-non-common-desktop-track`. Leave the other eight findings alone.

#### Why

A shell startup file setting the Codex folder is an ordinary configuration choice. The check can enforce its private
folder after shell startup, using a mechanism Farhelm already supports. A warning and a later failure don’t prevent the
earlier unintended access.

The Mac guest already checks app identity. The independent review of exported results is valuable precisely because it
can catch inconsistent observations even when the guest reports success. Accepting contradictory process identities
defeats that purpose.

I would leave `trailing-spec-for-strip-cfg-test-parsing` and
`trailing-spec-for-since-drops-added-then-removed-obligations` alone. The former concerns an advisory heuristic with no
demonstrated mistake in this checkout. The latter concerns a requirement absent from both the starting and final
versions.

#### What the user would still run into

Maintainers may encounter occasional false failures, slow retries or leftover processes. Additional cleanup and more
sophisticated checks could prevent these, but the remaining cases have limited consequences. Product users should notice
nothing.

#### Doubts

None about the selection.

#### What changed

The Grok precedent strengthens the case for isolating Codex. The guest’s existing identity check is the strongest
objection to my other addition. I still favor independent verification because the exported evidence can contradict
itself, which the existing check cannot establish for the reviewer.

Option: other Confidence: confident Limits: small

### C, first answer

#### As the user

I don't run Farhelm's release-testing or agent-compatibility tools, but I rely on them: if a check for Goose
permissions, Grok versions, or Mac release behavior passes when the feature is broken, a bad release reaches me. As the
person running those tools, I also expect "private" Codex checks never to touch my real Codex settings or credentials,
and a release trial not to get wedged until hand-edited.

#### Decision

Fix every tool fault that gives wrong results, lets broken releases or agent changes pass unchecked, wedges release
checks, or leaks into the maintainer's real agent home: Option A's 42 plus the 4 faults Option A wrongly excluded (Codex
checks escaping into the maintainer's real folder, release validation skipping app-identity checks on secondary steps,
and two rule-checker parsing/delta bugs that silently skip or drop checks). Drop the remaining 6 noisy or rare tooling
rough edges.

#### Why

Option B's 20-line cutoff drops the worst evidence-corrupting bugs: unverified Goose permissions, bypassed Grok version
checks, Codex typing into retirement prompts, downgraded Mac zoom regressions, and wedged release trials. Option A's
rule is right, but four of its 10 dropped items violate that rule in source:
`trailing-drift-codex-home-login-shell-escape` (~35 lines) escapes into the maintainer's real `CODEX_HOME` when shell
startup exports it; `trailing-skydive-reconcile-skips-non-common-desktop-track` (~50 lines, `skydive.py:175`) skips
desktop PID tracking on P2/non-COMMON steps so corrupt release exports pass; `trailing-spec-for-strip-cfg-test-parsing`
(~50 lines) silently skips scanning shipped Rust code; and
`trailing-spec-for-since-drops-added-then-removed-obligations` (~80 lines) drops removed obligations in the same
`--since` code A already fixes. The other 6 fail loudly or hit rare developer-only cases.

#### What the user would still run into

Product users see nothing. Developers or agents may still hit occasional noisy failures (a 3-minute Codex startup
timeout, log-checking tests failing when trace storage fills, an 8-minute retry on a dead records service, or a stray
test process after a hard kill). Removing them (~240 lines) is avoidable, but none corrupts evidence or reaches users.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### C, final answer

#### As the user

I don't run Farhelm's release or agent-compatibility scripts, but I rely on them: if a check for Goose permissions, Grok
versions, or Mac release restarts passes when the feature is broken, a bad release reaches me. As the maintainer running
those scripts, I also expect private Codex checks never to touch my real Codex folder or credentials, and a release
trial not to get stuck until hand-edited.

#### Decision

Take Option A and add two of the ten it drops—`trailing-drift-codex-home-login-shell-escape` (private Codex checks
escaping into the real Codex folder) and `trailing-skydive-reconcile-skips-non-common-desktop-track` (Mac release
validation skipping app-identity checks on secondary steps)—fixing 44 of 52 and dropping 8.

#### Why

Option B's 20-line cutoff drops the worst evidence-corrupting faults (Goose permission checks, Grok version checks,
Codex retirement prompts, Mac zoom regressions, wedged release trials). Both additions belong under Option A's own bar:
`trailing-drift-codex-home-login-shell-escape` (~35 lines) matches the same `GROK_HOME` isolation bug already fixed on
2026-11-24 and prevents drift tests from touching real credentials;
`trailing-skydive-reconcile-skips-non-common-desktop-track` (~50 lines) closes a gap where host-side `reconcile` in
`skydive.py` accepts exports with contradictory or mismatched desktop PIDs on P2 and bonus steps—defeating the point of
independent export validation.

#### What the user would still run into

Nothing for product users. Developers and agents may still hit occasional noisy, fail-closed tooling rough edges on the
8 dropped items (a missed Codex Enter timeout, full trace storage failing log tests, a slow records retry, or a stray
test supervisor after `kill -9`). Fixing them is avoidable, but none corrupts evidence or reaches users.

#### Doubts

None.

#### What changed

Aligned with Member B by dropping `trailing-spec-for-strip-cfg-test-parsing` and
`trailing-spec-for-since-drops-added-then-removed-obligations`: the chair showed the first affects only an advisory
check with no demonstrated error on current code, and the second only hides an obligation added and removed again within
the same change. Held my ground against Member A on `trailing-skydive-reconcile-skips-non-common-desktop-track` because
the host validator exists specifically to catch contradictory guest exports, and kept
`trailing-drift-codex-home-login-shell-escape` for isolation parity with Grok.

Option: other Confidence: confident Limits: small

## Maintainer review

> I agree. This is basically a seriousness filter, and the impact is limited because it's just the maintainers. Serious
> stuff gets fixed, minor stuff doesn't, which seems consistent with this council decision.

In triage the maintainer chose to fix the 44.

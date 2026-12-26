# Follow-ups after fixing rule-lookup and review-routing faults

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tools-spec-lookup
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes fixed eight faults in Farhelm's internal rule-lookup and review-routing tool — the script that tells
reviewers which written product and release rules apply to a code change or a product area, along with a short
explanation beside each listed file saying why it was included. Each code module has a module description that lists
which files belong to it, which written rules apply to it, and which other modules it depends on. The tool also offers a
separate wiring check that warns whenever a written rule mentions a file not routed to it, whenever code comments or
tests cite a rule their module does not list, or whenever code uses another module that its module description does not
list as a dependency. This tool affects only internal repository reviews and has no direct visible effect on Farhelm
users. Two follow-up questions came out of reviewing these changes:

1. **Install-script rules missing from automatic review routing:** Five written product and release rules mention the
   Farhelm install script. Three of them impose real obligations on it: how the install script hands off the protected
   part of an installation (writing files into the app bundle under an install lock so concurrent installs do not
   collide) to the downloaded Farhelm program itself, which checksum file downloads must be verified against, and the
   exact folder where Mac app updates require the app to be installed. The other two come from remote-host setup
   documents and mention the install script only as a best-effort example or to say that a rule does not apply to it.
   Today, reviewers editing the install script are not automatically given any of those five rules on their normal
   reading list (the five appear only when running the separate wiring check), because the module descriptions do not
   wire them in. Should Farhelm leave the module descriptions as they are, wire only the three substantive rules into
   automatic review routing for the install script, or wire all five rules so the install script produces zero wiring
   warnings?
2. **Anything else needed after these changes:** Beyond wiring the three install-script rules above, does anything else
   in these changes need a fix, follow-up, or decision? Specifically, three related rule-lookup issues are already
   recorded in the maintainer's open review-findings queue awaiting ordinary triage: (a) failing with an error when
   asked to look up changes against a branch that shares a name with a folder, (b) when running the wiring check on a
   single change that only removes another module from a module description (without editing the code that still uses
   that removed module), failing to show the resulting broken-dependency warning, and (c) silently answering only for
   the last product area when asked about several product areas in one command. In addition, two minor quirks remain in
   the tool's output: (1) when a second reviewer looks up extra reading for a follow-up fix added after an earlier
   review, the tool marks any inclusion explanation that matched only under the pre-edit module descriptions as
   historical — and because it checks only the files touched by the follow-up fix rather than the whole branch, that
   historical mark can occasionally appear on an explanation that still applies to the rest of the branch (or be missed
   on one that no longer applies); and (2) editing a module description prints all of that module's pre-existing
   warnings about code comments or tests citing unlisted rules alongside any new ones.

## As the user

1. I never see this internal review tool when using Farhelm. Indirectly, I rely on the Farhelm install script not
   breaking download verification, safe installation, or Mac app updates when someone edits it later. As the maintainer
   reviewing an installer change, I want the normal review reading list to include the rules that actually constrain the
   install script without cluttering it with unrelated remote-host rules.
2. Someone using Farhelm would never notice any of this. As the maintainer, I want the review tool to catch broken
   module dependencies, reject multi-area queries it can answer only in part, and handle branch names cleanly, while
   letting already-recorded issues go through normal triage instead of tracking and deciding on them twice.

## Decision

1. **Install-script rules missing from automatic review routing — confident:** Plan a small follow-up to wire the three
   substantive install-script rules — handing off the locked installation step to Farhelm, checksum file verification,
   and the Mac updater's required app folder — into the install script's automatic review routing, leaving the two
   non-obligation remote-host mentions unrouted. Leaving all five unrouted was turned down because reviewers following
   the normal reading list can miss real security and update obligations on the script every user runs; wiring all five
   just to silence wiring warnings was turned down because the remaining two rules impose no obligation on the install
   script and would bloat every installer review with unrelated remote-host setup rules.
   - _Limits:_ None for Farhelm users. Maintainers running the separate wiring check on the install script still see two
     harmless wiring warnings for the two non-obligation mentions (avoidable by adding exemptions or routing unrelated
     rules; small, because they are easily recognized and hide no requirement).
2. **Anything else needed — confident:** Nothing else needs to happen beyond item 1. Leave all three already-recorded
   rule-lookup issues in the maintainer's open review-findings queue for ordinary triage (the branch/folder name error
   fails visibly with an easy workaround, while the hidden broken-dependency warning and silently truncated multi-area
   query deserve fixes at triage), and leave the two minor output quirks alone. Scheduling the two stronger queued
   findings directly from this review was turned down because both pre-existed this work, are already tracked
   individually with their causes and proposed fixes, and belong in ordinary triage rather than duplicate tracking.
   - _Limits:_ None for Farhelm users. Until ordinary triage handles the queued findings, a maintainer may need to pass
     a commit ID instead of an ambiguous branch name that matches a folder, a change-only wiring check on a
     module-description edit can hide a broken-dependency warning (though the full repository wiring check still prints
     it), and asking about several product areas at once silently answers only for the last one unless asked one at a
     time (avoidable by fixing those queued findings now; small, because all three are already tracked and have
     straightforward workarounds). When a second reviewer checks a follow-up fix after an earlier review, the historical
     mark on a file's inclusion explanation can occasionally mislabel a still-applicable reason or be omitted, and
     editing a module description prints all of that module's pre-existing warnings about code citing unlisted rules
     alongside new ones (avoidable tooling rough edges; small, because every required file and rule is still listed).

## Why

1. All three members followed the maintainer's 2026-12-24 ruling (`2026-12-24-faults-in-maintainer-tools.md` and
   `rules-reach-their-code`): fix routing gaps that cause reviewers to miss real obligations, and drop minor warning
   noise. Running `scripts/spec-for` for `scripts/install.sh` omits all three substantive obligations — `R-C9Q55`
   (`crates/farhelm-supervisor/src/installation/CONTRACT.md`, locked-install handoff), `R-XK6S0`
   (`releasing/INTERNALS.md`, uppercase `SHA256SUMS` verification), and `R-PVVC8`
   (`crates/farhelm-desktop/src/updater/CONTRACT.md`, Mac updater install location) — leaving reviewers to rediscover
   which check warnings matter on every installer edit. By contrast, `R-HNJRC` (`CONTRACT/hosts-supported-setup.md`) and
   `R-Q86B5` (`CONTRACT/hosts-provisioning.md`) impose no obligation on `scripts/install.sh`, so routing them (Option C)
   would add unrelated SSH provisioning rules to an already long reading list. One implementation wrinkle to handle in
   the follow-up: `depends` in `packaging/installer/CONTRACT.md` reaches only another module's `CONTRACT.md`, and single
   rule pins work only for root product parts, whereas `R-XK6S0` lives in `releasing/INTERNALS.md`; moving or sharing
   that cross-component rule in a contract (or adding a short pointer if routing whole modules adds too much reading)
   will keep `scripts/install.sh`'s reading list accurate and concise.
2. Across all three landed commits (`533a506c4`, `0508cbf6a`, `4a94aa53d`), all eight targeted `scripts/spec-for` faults
   were fixed and verified by 234 unit tests, a clean `spec-for check`, and 120 random-history checks showing zero
   missing rules, zero unmarked newly-routed entries, and zero duplicate reasons. Every remaining item in the report is
   already handled: the three related lookup issues (`spec-for-diff-fails-on-folder-named-branch.md`,
   `spec-for-hides-dropped-dependency-warning.md`, and `spec-for-keeps-only-last-part.md`) pre-existed this plan and
   already sit in `review_feedback_queue/` for ordinary triage (all three members agreed on merit that the hidden
   check-17 dropped-dependency warning and repeated `--part` flag deserve a yes at triage, without bypassing triage from
   this review); two other findings were already dropped by the maintainer on 2026-12-24; and the remaining advisory
   `(base mapping)` label quirks never hide a required file or rule (and an attempted fix introduced other wrong
   labels).

## Where the members differed

- **Q6:** All three members agreed unanimously and confidently on Option B from round 1. All three also noted the same
  implementation detail: `R-XK6S0` lives in `releasing/INTERNALS.md`, which module `depends` entries do not reach
  directly, so the follow-up may need to move or share that rule in a contract rather than simply adding a dependency.
- **Q7:** In round 1, A and C chose Option A (`confident`), while B chose Option B (`confident`), proposing fixing two
  of the queued lookup issues (`spec-for-hides-dropped-dependency-warning.md` and `spec-for-keeps-only-last-part.md`)
  via the existing review queue. In round 2, B moved to Option A (`confident`) after distinguishing between endorsing
  both fixes for ordinary triage and scheduling duplicate commitments out of this review, while A also came to agree
  with B that the second fault (repeated `--part` flags) deserves a yes at triage alongside the first. This made Q7
  unanimous and **confident**.

## Members' answers

### Q6: A, first answer

#### As the user

I'd never see this directly. I'd only notice if someone changed the installer without knowing a rule, and my install or
updates then broke. As the maintainer, I'd want a reviewer of the install script to be handed the rules that bind it.

#### Decision

Give reviewers of the install script the three rules that really constrain it. Leave out the two that only mention it.

#### Why

The installer is how everyone gets Farhelm, so a mistake there reaches every user. The three rules cover who does the
protected part of an install, which checksum file is trusted, and the one location from which app updates work. I ran
the lookup for the script, and none of the three documents holding them is on its reading list.

This matches the maintainer's 2026-12-24 ruling: fix what makes a review miss a rule that applies, and drop minor rough
edges.

The harm is limited today, because the check prints all five as warnings and nearby required documents cover some of the
same ground. So this should be a small edit to the module descriptions, attached to other work.

C would add reading that doesn't help, only to silence two warnings. The installer's reading list is already long.

#### What the user would still run into

None for users. Maintainers keep seeing two harmless warnings. Nothing fundamental requires them, but they mislead
nobody.

#### Doubts

The setting that pins single rules accepts only product-level rules, and these three live in module documents. The
follow-up may need to list a whole module or move a rule. If that adds a lot of reading, a short pointer in the
installer's own rules would be better.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I never see this tool when using Farhelm. As someone reviewing an installer change, I'd expect the reading list to
include the rules governing what gets downloaded, what can change the app, and where the updater expects to find it.

#### Decision

Make the three substantive rules part of the installer's normal review reading list. Leave the example and the explicit
exclusion out.

#### Why

A reviewer can follow the normal lookup faithfully and still miss an obligation. The separate warning check helps, but
it asks reviewers to rediscover which warnings matter on every change.

The existing list already covers much of the installation location and checksum behavior. The missing rules add useful
detail, particularly the contract that the release's own program performs the locked installation and reports its
result.

There is a wrinkle in the proposed implementation. Dependencies route to a module's `CONTRACT.md` only, and individual
rule pins work only for root product parts. The checksum rule lives in `releasing/INTERNALS.md`. Moving that
cross-component obligation into the already shared release-site contract would make it available to the installer and
its other consumers. Verify the resulting reading list for the script itself.

#### What the user would still run into

Two advisory warnings would remain because a rule can name a file without governing it. Suppressing them would require
distinguishing incidental references or changing how those references are written. They're readily recognizable and
don't justify adding unrelated reading.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

I never see the repository's internal review-routing tool, so this has no direct effect on me. Indirectly, I rely on
Farhelm's install script not breaking updates or download verification: if someone editing the install script isn't
shown the rules about how it hands locked installs to Farhelm, which checksum file it must verify downloads against, or
the exact folder Mac app updates require, a future edit could silently break Mac updates or weaken checksum checks.

#### Decision

Plan a follow-up to wire the three substantive rules (locked-install handoff, checksum file verification, and the Mac
updater's required app location) into the install script's automatic review routing, while leaving the two
non-obligation mentions unrouted.

#### Why

This directly follows the maintainer's 2026-12-24 ruling in `2026-12-24-faults-in-maintainer-tools.md` and
`rules-reach-their-code`: fix routing gaps that cause reviewers to miss real obligations (especially security-relevant
ones like `R-XK6S0`'s uppercase `SHA256SUMS` check and cross-component contracts like `R-C9Q55` and `R-PVVC8`), and drop
cosmetic noise. Wiring `packaging/installer/CONTRACT.md` to reach those three rules (moving or sharing `R-XK6S0` if
needed, since `releasing/INTERNALS.md` is not reached via `depends`) is small and keeps `scripts/install.sh` reviews
trustworthy. Option C is worse because `R-HNJRC` and `R-Q86B5` impose no obligation on `install.sh` (one explicitly
excludes it); routing `CONTRACT/hosts-supported-setup.md` and `CONTRACT/hosts-provisioning.md` would bloat every
installer review with unrelated SSH provisioning rules just to silence two advisory warnings.

#### What the user would still run into

Users see nothing. Maintainers running warning checks on `scripts/install.sh` still see two harmless warnings for the
two non-obligation mentions. Silencing them is avoidable (by adding exemptions to check 16 or bloating the manifest),
and small because they hide nothing and affect no user.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I can't come up with a situation where someone using Farhelm would notice any of this. As the maintainer, I'd want the
lookup to give reviewers complete lists, and known gaps to be recorded somewhere.

#### Decision

Nothing else needs to happen because of this plan.

#### Why

The report describes all eight faults as fixed, and the landing review found nothing further. What it leaves open is
already handled:

- **Three related faults are in the review queue:** a branch named like a folder makes the lookup fail, removing a
  dependency hides its warnings, and asking about several product parts answers only for the last. The second is the
  same kind of gap this plan fixed, so it deserves a yes at triage. It doesn't need a second record here.
- **Two others were dropped** by the maintainer's own decision.
- **Some labels in follow-up lists can mislead.** The files and rules are still listed, and the instructions already
  warn reviewers about it. An attempted repair made other labels wrong, so another try isn't worth it.

#### What the user would still run into

None for users. Maintainers may occasionally see a misleading label in a follow-up list. Nothing fundamental requires
that, but it hides no file or rule.

#### Doubts

I relied on the report for most of this and only skimmed the code. I also started the tool's own test script, although
my instructions said not to run tests. I didn't see its result, so it plays no part in this answer. The checkout shows
no changes from it.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

Someone using Farhelm would never notice this. As the maintainer, I'd want both remaining lookup faults fixed at some
point, but I wouldn't want to decide on them twice.

#### Decision

Nothing else needs to happen because of this plan. Leave the queued findings to ordinary triage.

#### Why

B and I mostly agree. B also says that the landed changes need no more work, and wants the fixes to go through the
existing queue. That is what A does.

On merit, B is right about both faults. Removing a dependency can hide the very warning it causes, and asking about
several product areas silently answers only for the last. Each can make a reviewer miss a rule, which meets the
maintainer's bar for fixing. I'd recommend a yes to both at triage.

But both existed before this plan, and both are already recorded with a cause and a proposed fix. The plan left them
alone on purpose. Scheduling them from here would bypass the step where the maintainer weighs them against everything
else in the queue. Nothing about them is urgent: the full list of warnings still shows the hidden one, and asking about
one area at a time works.

#### What the user would still run into

None for users. Until triage, a reviewer could miss a warning or get only part of an answer. Nothing fundamental
requires that, but both have easy workarounds and are already recorded.

#### Doubts

If queued items about these tools tend to wait for a long time, scheduling them now would be reasonable.

#### What changed

B persuaded me that the second fault also deserves a yes at triage, where I had singled out only the first. That changes
my advice for triage, not my answer here.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

As a maintainer, I might remove a dependency from a module description and check the resulting warnings. I'd want to
know if the code still uses it. If I ask for the rules of two product areas together, I'd also expect either both
answers or a clear error.

#### Decision

Use the existing review queue to fix the hidden dependency warning and reject repeated requests that silently discard
earlier arguments. No additional work on the landed changes is needed.

#### Why

Both findings still apply in this checkout. Check 17 names the source file and module directories, so filtering to a
changed manifest can hide precisely the warning the edit caused. The neighboring check now includes the manifest path.
Apply the same correction here.

Repeated `--part` arguments still produce only the last answer. Rejecting repeated single-value arguments is sufficient.
Both faults meet the maintainer's standard for correcting misleading results, and both already have queue entries.

The branch named like a folder fails visibly and has an easy workaround. I'd leave it alone. I would also leave the
remaining follow-up labels alone. The report's comparison found misleading descriptions of reasons, without missing
rules. Review instructions already require checking the declarations themselves, and the attempted correction introduced
other misleading labels.

#### What the user would still run into

A reviewer may need to use a commit ID for an ambiguous branch name or inspect the declarations to understand an old
routing reason. Sharing revision handling and tracking the origin of each reason more precisely would remove those
inconveniences. Neither conceals required reading in the cases reported.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: B, final answer

#### As the user

As a maintainer, I'd want a review tool to tell me when I've accidentally removed a dependency that the code still uses.
I'd also want it to reject a question it can answer only in part. Neither issue is visible directly to someone using
Farhelm.

#### Decision

Leave the three existing findings to ordinary triage. No additional follow-up is needed from this review beyond Q6.

#### Why

The hidden dependency warning and silently discarded product-area arguments both deserve fixes in my judgment. One can
conceal a missing dependency from a reviewer, and the other can omit requested rules while returning success.

Both are already recorded individually, with the relevant behavior and proposed corrections. Neither was introduced by
these changes. The existing plan deliberately left them for the maintainer's triage. I see no new evidence of urgency
that warrants changing their place in that process.

The remaining imprecise labels don't hide required reading. The review instructions already tell reviewers to check the
underlying declarations, and an attempted repair introduced other inaccuracies.

#### What the user would still run into

Until triage, reviewers can still miss a warning when changing only a dependency declaration or inadvertently request
several product areas and receive only the last. Both are avoidable and worth correcting through the existing queue. The
remaining occasional labeling inaccuracies would require more precise tracking of why each file was listed and have
little practical effect.

#### Doubts

None.

#### What changed

My earlier answer recommended the two fixes through the existing queue. The chair's distinction between endorsing those
fixes and scheduling them here settles the question. I endorse them at triage without creating another commitment.

Option: A Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

This plan changed only an internal script that tells reviewers which rules apply to a code change. Beyond wiring the
three substantive install-script rules in Q6, nothing in these changes touches the app or creates any risk for me as a
Farhelm user.

#### Decision

Take no further action beyond Q6.

#### Why

All eight targeted faults in `scripts/spec-for` (`533a506c4`, `0508cbf6a`, `4a94aa53d`) were fixed and verified by 234
unit tests, a clean `spec-for check`, and 120 random-history checks showing zero missing rules, zero unmarked
newly-routed entries, and zero duplicate reasons. Every other item in the report is already accounted for: the three
related lookup issues (`spec-for-diff-fails-on-folder-named-branch.md`, `spec-for-hides-dropped-dependency-warning.md`,
`spec-for-keeps-only-last-part.md`) are already in `review_feedback_queue/` awaiting ordinary triage, and the two other
findings were already dropped by the maintainer on 2026-12-24. The remaining quirks noted in the report—manifest edits
showing pre-existing check-14 warnings, and rare inaccuracies in the advisory `(base mapping)` label while still listing
every required file and rule—fall cleanly below the seriousness bar set in `2026-12-24-faults-in-maintainer-tools.md`.

#### What the user would still run into

Users see nothing. Reviewers and maintainers may see extra pre-existing check-14 warnings when editing a module
manifest, or an occasionally imprecise `(base mapping)` tag on a follow-up listing (with the file and its rules still
present). Both are avoidable tooling rough edges and small, since they never hide a required rule.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

This plan changed only an internal repository script that tells reviewers which rules apply to a change. Beyond wiring
the three substantive install-script rules in Q6, nothing in these landed changes affects Farhelm users or leaves an
untracked gap.

#### Decision

Take no further action beyond Q6, leaving the three related lookup issues that are already recorded in the review queue
to ordinary triage.

#### Why

All eight targeted faults in `scripts/spec-for` (`533a506c4`, `0508cbf6a`, `4a94aa53d`) landed cleanly with 234 passing
self-tests, a clean `spec-for check`, and 120 random-history checks showing zero missing rules or duplicate reasons. The
two faults Member B highlights—check 17 hiding dropped-dependency warnings on manifest-only edits
(`spec-for-hides-dropped-dependency-warning.md`) and repeated `--part` flags silently keeping only the last
(`spec-for-keeps-only-last-part.md`)—are genuine faults that meet the maintainer's 2026-12-24 bar, but both were
explicitly placed outside this plan's scope and are already tracked in `review_feedback_queue/` for normal triage
(alongside `spec-for-diff-fails-on-folder-named-branch.md`). Scheduling them separately from this landed-plan review
adds duplicate tracking rather than catching something missed.

#### What the user would still run into

Users see nothing. Until ordinary triage schedules those queued items, maintainers may hit a hidden check-17 warning on
a manifest-only dependency removal or a silently dropped `--part` flag, plus the minor advisory `(base mapping)` label
quirks that never hide a file or rule. All are avoidable tooling rough edges and small.

#### Doubts

None.

#### What changed

Held Option A, `confident`, and `Limits: small`. I agree with Member B that
`spec-for-hides-dropped-dependency-warning.md` and `spec-for-keeps-only-last-part.md` deserve a yes under the
maintainer's tooling bar, but since both already sit in `review_feedback_queue/` awaiting ordinary triage and nothing in
`tools-spec-lookup` itself is broken or untracked, they don't need a duplicate follow-up created from this review.

Option: A Confidence: confident Limits: small

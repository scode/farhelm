# Follow-ups after routing internal design rules to their code

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of rules-reach-their-code
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm keeps written design rules beside each area of the project — public rules shared with other areas that depend on
it, and internal rules shown only inside that area — and an internal lookup tool lists the applicable rules whenever
someone edits code. Recent changes updated those lookup listings, moved eighteen shared rules so the lookup tool shows
them to developers and agents editing the surrounding code, corrected five stale file paths in rule cross-references,
and clarified a rule explaining why Restart skips part of its usual cleanup for agents that Farhelm integrates with
directly (rather than running in a plain terminal) if the session is deleted while a restart is already underway. None
of those changes altered Farhelm's behavior for users; they affect only internal development and documentation checks.
Three follow-up questions came out of reviewing these changes:

1. **Two remaining gaps where the internal rule-lookup tool omits relevant background-service rules:** This has no
   visible effect on Farhelm users; it affects only the internal tool that displays written design rules to someone
   editing code. Two routing gaps remain in the background service (supervisor): someone editing the per-agent checks
   used when a running agent reports which conversation it is in is not automatically shown three shared rules governing
   how incoming conversation reports are admitted and kept from changing state when rejected, and someone editing the
   supervisor's database code is not automatically shown three rules governing the stored record that ties a running
   agent process to its conversation and how that database column migrates. Should Farhelm leave both gaps as they are,
   or plan a small text-only follow-up to move or expose those six rules so the lookup tool shows them automatically
   whenever those areas change?
2. **Automated rule checker not catching stale file paths in rule cross-references:** This has no visible effect on
   Farhelm users; it affects only internal documentation checks. These changes fixed five places where a cross-reference
   cited a rule identifier beside the wrong file path, because the automated rule checker confirms that each cited rule
   identifier exists and that named files exist, without checking that the rule actually lives in the file named beside
   it. Should Farhelm leave the checker as it is and rely on code review to catch stale paths, or plan a small follow-up
   adding a check that flags explicit paired file-and-rule references when the named file no longer defines that rule?
3. **Anything else needed after these changes:** Beyond questions 1 and 2, does anything else in these rule-routing and
   citation changes need a fix, follow-up, or decision?

## As the user

1. As someone using Farhelm, I never see this internal lookup tool. I would notice only indirectly if a future code
   change missed one of those rules and caused Restart to resume the wrong conversation or let a rejected agent report
   alter which conversation Farhelm remembers. As a developer or maintainer editing that code, I rely on the lookup tool
   to surface every rule that the code must uphold rather than discovering missing obligations through comments.
2. As someone using Farhelm, I never see internal cross-references or the script that checks them. As someone working on
   Farhelm, when a cross-reference names both a file and a rule identifier and the file path is stale after a rule
   moved, I open the wrong file before searching for the identifier. That costs only seconds, yet I would rather have
   the checker catch the stale path immediately on the change that moves the rule.
3. As someone using Farhelm, nothing in the app changed here. Indirectly, I expect pressing Escape in the session
   launcher to dismiss search results before closing the whole form, Reset to clear the indicator showing which template
   I applied, and an aborted Restart not to restore an old record tying an agent process to a conversation. As the
   maintainer, when a small text-only follow-up is already moving omitted rules so the lookup tool surfaces them, I
   would rather close identical routing gaps on those behaviors in the same pass than do the same job twice.

## Decision

1. **Two remaining gaps where the internal rule-lookup tool omits relevant background-service rules — confident:** Plan
   a small, text-only follow-up to move both sets of rules into the shared public rule documents that the affected areas
   already depend on, so anyone editing per-agent conversation report checks or the supervisor's database code is shown
   them automatically while keeping one authoritative copy of each rule and preserving its meaning. Leaving both gaps as
   they are was turned down because code comments and warnings that the lookup is incomplete undermine a tool that
   developers and agents treat as authoritative, and the maintainer has already ruled that incomplete rule routing
   should be fixed.
   - _Limits:_ None for Farhelm users or developers.
2. **Automated rule checker not catching stale file paths in rule cross-references — confident:** Plan a small follow-up
   adding a narrow check to the internal rule checker that flags explicit, unambiguous paired file-and-rule citations in
   current rule documents and source comments whenever the named file no longer defines that rule (without trying to
   parse loose prose or assuming a match when a list merely names a document and a separate rule side by side), and fix
   the confirmed stale citations already present. Leaving the checker as it is was turned down because stale paths recur
   every time rules move — five were fixed here and more already exist — and code review keeps missing them, whereas
   checking explicit paired forms reuses the rule list the checker already gathers and catches mistakes on the change
   that moves a rule. Forcing a single rigid citation format across all prose or attempting to interpret arbitrary prose
   was turned down as disproportionate and prone to false alarms.
   - _Limits:_ None for Farhelm users. A reference written in unusual free-form prose separating a file name and a rule
     identifier can still go stale and require searching by the identifier (avoidable only by enforcing one mandatory
     citation syntax everywhere or parsing free-form prose; small, because common explicit citation forms are covered
     and the unique rule identifier still leads directly to the rule).
3. **Anything else needed — confident:** Expand the small, text-only rule-routing follow-up from item 1 to close two
   additional routing gaps of the same kind, with no code changes:
   - Move a fourth supervisor database rule — requiring that Restart clears the stored record tying an agent process to
     its conversation and that an aborted Restart does not restore it — alongside item 1's three database rules so
     editing the supervisor database code shows all four.
   - Move the four launcher-search rules that the main launcher screen relies on (including Escape dismissing search
     results before closing the launcher form and Reset clearing the applied-template indicator) out of the launcher
     search area's internal rules and into its shared public rule document so anyone editing the main launcher screen
     receives them automatically, and remove that already-recorded item from the maintainer's open queue of review
     findings in the same change.

   Leave alone the two internal rule documents that are close to Farhelm's file-length cap for rule documents (still
   within their limit), the updated explanation of why Restart skips part of its cleanup if a directly integrated
   agent's session is deleted mid-restart, and an unrelated flaky test already recorded in the project's flaky-test list
   when these changes were merged. Leaving the fourth database rule out was turned down because the database code
   directly implements clearing and not restoring that record on Restart. Leaving the four launcher-search rules in the
   open review queue for a separate pass was turned down because they have the exact same routing fault and text-only
   repair as item 1, the receiving shared rule document currently has plenty of space below its length cap, and moving
   them now does not prevent splitting the main launcher screen's search-handling code into the launcher search area
   later if the maintainer prefers that refactor.
   - _Limits:_ None for Farhelm users or developers. (If the maintainer would rather split the main launcher screen's
     search-handling code into the launcher search area instead of moving those four rules into the shared rule
     document, only the launcher part of the follow-up needs to stay in the open review queue while the supervisor
     database rules still move.)

## Why

1. **Q5 (two supervisor routing gaps):** In `2026-12-24-wrong-written-rules.md` (`TRIAGE_OUTCOMES_ARCHIVE.md`), the
   maintainer agreed to fix incomplete spec routing because developers and agents rely on `scripts/spec-for` as
   authoritative. Both remaining gaps guard real concurrency and data-integrity invariants and have clean, zero-code
   moves that place each contract with its owning module:
   - Move `R-BT97N`, `R-3ZMF0`, and `R-E88T9` (five-step admission, zero side effects on rejection, unbounded capture
     claim) from `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` to `service/capture/CONTRACT.md`, matching
     how `#6693` handled `R-RJK57`. Both `service/core` and `service/core/vendor` already depend on `service/capture`,
     so all three modules receive them automatically.
   - Move `R-9KS5Z`, `R-DAA2M`, and `R-ARM0G` (the `codex_report_pin` column, migration, and atomic CAS update) from
     `crates/farhelm-supervisor/src/service/core/INTERNALS.md` to `crates/farhelm-supervisor/src/store/CONTRACT.md`.
     Their tests already live in `store.rs`, every other schema-step rule lives in `store/CONTRACT.md`, and
     `service/core` and `service/core/vendor` already depend on `store`. (Moving them shifts them from
     `MUST READ IN FULL` to `MUST SCAN IN FULL` for `service/core`, matching `R-ZRWZT` and `R-N0C8H`, while freeing
     space in `service/core/INTERNALS.md`.)
2. **Q6 (stale file paths in paired citations):** `scripts/spec-for check` currently verifies that each cited `R-XXXXX`
   exists and that backticked paths exist, but never checks that the cited rule actually lives in the named file. When
   rules move out of an existing file — as happened in `rules-reach-their-code` and will happen again in Q5 — stale
   paths silently pass. `run_checks` already holds `rule_index` in memory and scans every non-exempt file once, so
   checking narrow, explicit paired forms (such as `` `path.md`, R-XXXXX `` with local or repo paths and multi-ID lists,
   parenthesized pairs, and `` R-XXXXX in `path.md` ``, without guessing across comma-separated lists of unrelated
   sources and while preserving existing exemptions for historical docs/notes) adds a few dozen lines and negligible
   runtime. Scanning `main` found 235 canonical paired references with zero false positives and immediately caught real
   stale citations already on `main` (including `crates/farhelm-proto/src/feedback.rs:2` citing `R-XB4S7` in
   `CONTRACT/feedback-announcements-help.md` instead of `crates/farhelm-helm/CONTRACT.md`, plus an unquoted stale
   comment in `scripts/test-install-sh.sh`; Member B also noted that
   `crates/gui/farhelm-gui/src/templates/apply_tests.rs:3` lists `CONTRACT/templates.md` and `R-JCMPE` as two separate
   sources, reinforcing why comma-separated prose lists must not be assumed to pair). Catching these on the PR that
   moves a rule fixes the recurring pattern rather than relying on review.
3. **Q7 (additional database rule and launcher-search rules):** Both additions belong in Q5's small text-only follow-up:
   - `R-7YANS` (clearing the Muse pin on relaunch and not restoring it on an aborted relaunch) sits directly beside Q5's
     three pin rules in `service/core/INTERNALS.md`, and `crates/farhelm-supervisor/src/store.rs` literally executes
     `codex_report_pin = NULL` in `begin_relaunch_named` and intentionally omits it in `abort_relaunch`. Moving
     `R-7YANS` to `store/CONTRACT.md` with `R-9KS5Z`, `R-DAA2M`, and `R-ARM0G` protects `store.rs` while keeping
     `service/core` and `service/core/vendor` covered through their `store` dependency.
   - `review_feedback_queue/launcher-rules-not-shown-for-view.md` tracks four rules implemented in `launcher/view.rs`
     (`R-RJ347`, `R-SSYB3`, `R-N11WK`, `R-GCKJP`) that `scripts/spec-for` omits. `launcher/CONTRACT.md` already depends
     on `launcher/search` (without re-exporting it), and `launcher/search/CONTRACT.md` currently contains no rules, so
     moving those four rules from `launcher/search/INTERNALS.md` to `launcher/search/CONTRACT.md` routes them to
     `launcher/view.rs` without overflowing `launcher/INTERNALS.md` and resolves the queue entry in the same pass.

   All other items from `rules-reach-their-code` need nothing further: `launcher/INTERNALS.md` and
   `settings/INTERNALS.md` remain within their 20 KB budgets (624 and 245 bytes free at landing); `R-9A5TQ`'s updated
   accepted-gap explanation was verified against all session-delete paths; and the landing flake
   (`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) is already recorded in `FLAKES.md`,
   `TODO.md`, and `deflake/known-flakes.txt`.

## Where the members differed

- **Q5:** All three members agreed unanimously and confidently on Option B from round 1, noting the same contract
  destinations (`service/capture/CONTRACT.md` and `store/CONTRACT.md`) and that the move changes no product behavior.
- **Q6:** In round 1, B and C chose Option B (`confident`), while A chose Option A (`confident`, `small`), arguing that
  rule IDs are globally unique and searchable so stale paths do small harm, while prose parsing risks false alarms and
  unrelated CI failures. In round 2, after C's scan showed 235 canonical paired references on `main` with zero false
  positives and real pre-existing stale citations — and B highlighted `apply_tests.rs:3` to show why the check must stay
  strictly limited to unambiguous paired forms — A moved to Option B (`confident`, `necessary`), making Q6 unanimous.
  Best argument against: the rule ID itself still finds the definition in a quick search, so the check only pays for
  itself as long as it stays narrow and quiet without needing a list of exceptions.
- **Q7:** In round 1, A and C chose Option A (`confident`, `none`, leaving `launcher-rules-not-shown-for-view.md` in the
  review queue), while B chose Option B (`confident`, `none`), raising both `R-7YANS` and the four launcher-search
  rules. In round 2, all three members wrote `Option: B` so the script reported agreement, **but the chair corrected the
  script's comparison** because the members had crossed paths: A and C moved to include _both_ `R-7YANS` and the four
  launcher-search rules in Q5's follow-up, whereas B moved to include only `R-7YANS` and leave the launcher-search rules
  in the review queue. In round 3 (final round), B was persuaded by A and C that having an omission recorded in the
  review queue does not change its merits when Q5 is already making an identical text-only
  `INTERNALS.md`-to-`CONTRACT.md` move and `launcher/search/CONTRACT.md` has plenty of room, bringing all three to
  confident unanimous agreement on including both `R-7YANS` and the four launcher-search rules (and removing the
  resolved queue entry). Best argument against bundling the launcher rules: the launcher queue item also mentions
  splitting `launcher/view.rs` as an alternative, though moving the four rules now does not prevent a later split if the
  maintainer wants one.

## Members' answers

### Q5: A, first answer

#### As the user

I never see this lookup. I'd notice only if someone changed this code without knowing a rule, and Restart then brought
back the wrong conversation. As the maintainer, I'd want the lookup to show whoever edits the code the rules that code
must follow.

#### Decision

Do a small, text-only follow-up so that both groups of rules appear when the code that follows them is changed. The
rules themselves stay the same.

#### Why

The maintainer recently chose to correct all 61 faults in the written rules, including incomplete lists, because agents
treat the lookup as authoritative. These are the same kind of gap.

They are not remote rules. One group gives the order in which a conversation report is checked and says that a rejected
report changes nothing. The per-agent checks carry out part of that. The other group describes a database column, its
migration and a database write, yet someone editing the database code isn't shown it.

There are safety nets. Comments and tests cover much of this, and the per-agent rules file mentions that the lookup
omits the shared ones. But a note saying that the lookup is incomplete is a workaround.

The cost is moving six short rules to places both sides are shown. The first group could go in the rules file shared by
the supervisor's service code, which both sides already receive. The second could go in the database's own public rules.

#### What the user would still run into

None.

#### Doubts

I didn't check whether the moves would exceed a file's size limit. If they do, the follow-up needs a shorter summary or
another location.

Option: B Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

I would never see this lookup while using Farhelm. I would care if an update made Restart open the wrong conversation,
or if an agent's rejected report changed which conversation Farhelm remembered.

As a contributor changing how an agent identifies its conversation, I expect the project's lookup to show the rules that
protect those decisions.

#### Decision

Make both sets of rules visible automatically to the people changing the relevant code. Keep one authoritative copy of
each rule and preserve its existing meaning.

#### Why

I confirmed both omissions in the lookup. The per-agent implementations actually acquire the shared claim, verify
reports and commit the accepted conversation. The store implements the pin migration and the atomic update that prevents
a stale report from replacing a newer decision.

These are substantive obligations. Nearby comments help, but relying on someone to discover them independently defeats
the lookup's purpose.

The existing dependency relationships already lead the per-agent code to the capture and store contracts, and the
supervisor core reads both too. Moving the shared obligations into those contracts would reach their consumers while
keeping them with the parts responsible for them. The plan already used that approach successfully for reports received
before a session is published.

This follows the maintainer's decision to correct incomplete rule listings, with no need to change product behavior.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: C, first answer

#### As the user

I never see Farhelm's internal design rules or the lookup tool that surfaces them. I only feel the consequence if
someone changes how Farhelm tracks agent conversations or stores session pins without seeing the rules governing those
invariants, and an update quietly corrupts conversation capture or breaks Resume.

#### Decision

Plan a small follow-up to move both sets of rules to the shared contract files that the affected code already depends
on, so anyone editing per-agent report checks or the supervisor database is shown them automatically.

#### Why

In `2026-12-24-wrong-written-rules.md`, the maintainer agreed that incomplete routing lists undermine accurate rules
because developers and agents rely on `scripts/spec-for` as authoritative. Both remaining gaps guard real data-integrity
and concurrency invariants (five-step admission, zero side effects on rejection, unbounded capture claim, and the single
atomic compare-and-swap and migration for `codex_report_pin`), and both have clean, zero-code-change fixes that put
information with the owning component (Principle 13):

- Move `R-BT97N`, `R-3ZMF0`, and `R-E88T9` from `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` to
  `service/capture/CONTRACT.md`—exactly how `#6693` just handled `R-RJK57`. Both `service/core` and
  `service/core/vendor` already depend on `service/capture`, so all three modules get them automatically.
- Move `R-9KS5Z`, `R-DAA2M`, and `R-ARM0G` from `service/core/INTERNALS.md` to
  `crates/farhelm-supervisor/src/store/CONTRACT.md`. Every test enforcing those three rules already lives in `store.rs`,
  every other schema-step rule lives in `store/CONTRACT.md`, and `service/core` and `service/core/vendor` already depend
  on `store`. This also frees room in `service/core/INTERNALS.md`.

#### What the user would still run into

None.

#### Doubts

Moving the three pin rules to `store/CONTRACT.md` shifts them from `MUST READ IN FULL` to `MUST SCAN IN FULL` for
`service/core` and `service/core/vendor`—the same tier as every other store schema and CAS contract (`R-ZRWZT`,
`R-N0C8H`), which is the right tradeoff to give `store.rs` direct ownership.

Option: B Confidence: confident Limits: none

### Q6: A, first answer

#### As the user

I can't come up with a situation where a user would notice. As someone working on Farhelm, I'd open the named file, not
find the rule, and search for its identifier. That costs me a few seconds.

#### Decision

Leave the checker as it is. Correct wrong file names when somebody comes across them.

#### Why

Each rule's identifier is unique, and the checker already confirms that it exists. The file name beside it is only a
convenience. When it is stale, the reader still finds the right rule, so it doesn't lead to wrong work the way a missing
or false rule can.

Code review doesn't catch all of these. A rough scan of today's main found about 10 mismatches among some 270
references: three in code or test comments and seven in notes for the documentation. None were in the rule files
themselves.

That supports the case for a check, but it also shows how little harm they do. A check would have to interpret
references written in ordinary prose, and it would add another way for unrelated changes to fail whenever rules move.

#### What the user would still run into

Users: nothing. A developer or agent will sometimes be sent to the wrong file and need one search. Nothing fundamental
requires that, and the proposed check would remove most of it. It is small because the identifier still leads to the
right rule.

#### Doubts

The check would probably be fairly cheap. If stale file names ever cause a real mistake, or rules are split often,
adding it would be reasonable.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I can't think of a way a Farhelm user would notice. As someone working on it, I open the file a reference names, don't
find the rule, and search for its identifier. That costs seconds, but I'd rather the checker had caught it when the rule
moved.

#### Decision

Add a narrow check for references that explicitly pair a file with a rule, and correct the wrong ones it finds. Don't
try to interpret ordinary prose.

#### Why

The harm is small, so the check is worth having only if it is cheap and quiet. The evidence now says that it is. Member
C found no false alarms among 235 paired references, and the checker already knows where every rule is defined.

The mistake also recurs. Five were corrected by this plan, more are on main today, and the follow-up in Q5 will move
several more rules. Review keeps missing these, while a machine finds them reliably. The error would normally reach the
person who moved the rule, which is the right moment to fix it.

My scan also found one in a comment in `scripts/test-install-sh.sh`, written without quotation marks around the path. It
should be corrected too, whether or not the check covers that form. Temporary notes for the documentation can be left
out.

#### What the user would still run into

Loosely worded references can still go stale. Catching them would require understanding prose. The identifier still
leads to the right rule.

#### Doubts

If the check starts to need many exceptions, it should be dropped, not extended.

#### What changed

I had argued that the check would be brittle and fail unrelated changes. C's count answers the first, and limiting it to
explicit pairs largely answers the second. What remained was that the harm is small, and that isn't enough against a fix
this cheap.

Option: B Confidence: confident Limits: necessary

### Q6: B, first answer

#### As the user

As a contributor, I follow a reference to understand how Farhelm decides which processes to stop. The file opens, but
the rule is missing. I can find it by searching for its identifier, though I would rather have the checker catch the
mistake when the rule moves.

#### Decision

Check explicit file-and-rule references in the current written specifications against the actual definitions. Support
local filenames, repository paths, wrapped references and lists of identifiers.

#### Why

This recurring mistake has a straightforward mechanical check. The checker already builds an index of rule definitions
and scans citations. It has enough information to recognize when an explicitly named destination disagrees with the
index.

The five corrections demonstrate how a single file split can leave several plausible-looking references behind. Ordinary
review missed them, and the existence check accepted them.

I would keep the check narrow. A reference such as a quoted specification path followed by a comma and a rule identifier
makes an unambiguous claim. A paragraph that discusses several files and rules may make no such claim. Historical
records also deliberately describe earlier locations.

#### What the user would still run into

An unusually worded reference could still become stale. Catching every possible association in ordinary prose would
require either understanding the prose or requiring all references to use a prescribed format. That additional
restriction is disproportionate given that the rule identifier remains searchable and the common explicit forms are
covered.

#### Doubts

None about checking explicit references. I would reconsider a proposal that tried to infer relationships from arbitrary
nearby words.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

As a contributor, I follow a reference to understand the intended behavior of feedback submission. The named document
exists, but the rule is elsewhere. I can search for the identifier and recover quickly. I would prefer the checker to
catch that mistake when the rule moves.

#### Decision

Add a narrow check for explicit file-and-rule citations in current specifications and source comments. Correct confirmed
mismatches and leave ambiguous prose alone.

#### Why

The checker already indexes definitions and reads the files containing citations. Checking recognized citation forms is
inexpensive, and the five corrections in this plan demonstrate that moves regularly leave working paths pointing at the
wrong definitions.

I confirmed the feedback reference in `feedback.rs` names the wrong file. The second example deserves more caution.
`apply_tests.rs` appears to list the templates specification and a separate Restart rule among several sources. Both are
relevant. Treating every comma as a claim that the preceding file contains the following rule could produce false
positives.

Recognize unambiguous forms, including parenthesized pairs and explicit “in” references. Preserve existing exemptions
and avoid guessing relationships in lists of independent sources.

#### What the user would still run into

A contributor could still encounter a stale reference in an unconventional sentence. Eliminating that would require
stricter citation conventions or broader prose interpretation. The identifier remains searchable, so the remaining
inconvenience is small.

#### Doubts

None about a narrowly scoped check.

#### What changed

C's examples strengthen the case for covering source comments. A's concern about brittle parsing is real, and the
template example illustrates why the check needs a deliberately narrow scope.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

I never see internal rule cross-references or the script that checks them. I only care indirectly: when developers and
agents follow broken pointers to the wrong rule file, they waste time or miss context that keeps Farhelm's behavior
consistent.

#### Decision

Plan a small follow-up adding a check to the internal rule checker that flags any paired file-path and rule-ID reference
when that rule no longer lives in the named file, and fix any stale references it turns up.

#### Why

Module splits and rule moves (like ``rules-reach-their-code`` and Q5) happen regularly. Right now
``scripts/spec-for check`` verifies that a cited ``R-XXXXX`` exists and that a backticked path exists, but never checks
that they match—so whenever a rule moves out of a file that still exists, every reference pointing to the old file
silently passes. Checking the live tree today across the two standard paired citation forms (`` `path.md`, R-XXXXX ``
and
``R-XXXXX in \``path.md\```) finds 235 references with zero false positives and immediately turns up two stale citations already on ``main``: ``crates/farhelm-proto/src/feedback.rs:2`` (``CONTRACT/feedback-announcements-help.md``, ``R-XB4S7``, which lives in ``crates/farhelm-helm/CONTRACT.md``) and ``crates/gui/farhelm-gui/src/templates/apply_tests.rs:3`` (``CONTRACT/templates.md``, ``R-JCMPE``, which lives in ``CONTRACT/sessions-lifecycle.md``). This is a textbook "fix the pattern, not the instance" case (Principle 12). Implementation is small and cheap: ``run_checks``in``scripts/spec-for``already has``rule_index``(mapping each ID to its defining file) and already reads every non-exempt file once, so checking canonical paired forms (taking care not to cross comma-separated``R-A
in path1, R-B in path2` lists) adds a few dozen lines and negligible runtime.

#### What the user would still run into

Free-form English prose that mentions a file path and a rule ID several words apart will not be caught automatically,
because reliably pairing arbitrary prose without false positives isn't feasible. Standard citation forms are covered
cleanly, and product users see nothing.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: C, final answer

#### As the user

I never see Farhelm's internal rule references or the script that checks them. As a developer or agent working on
Farhelm, when a cross-reference names both a file and a rule identifier and the file is stale, I open the wrong file
before realizing the rule moved elsewhere.

#### Decision

Plan a small follow-up adding a narrow check to the internal rule checker that flags explicit paired file-and-rule
references when the named file no longer defines that rule, and fix the stale references it turns up.

#### Why

Module splits and rule moves happen routinely here (including `rules-reach-their-code` and Q5), and
`scripts/spec-for check` currently passes whenever both the old file and the moved rule ID still exist. Checking only
explicit canonical paired forms—such as `` `path.md`, R-XXXXX `` (including multi-ID lists and relative
`CONTRACT.md`/`INTERNALS.md` paths) and `` R-XXXXX in `path.md` ``, without crossing comma-separated lists—requires no
prose parsing. Across today's `main`, that narrow check matches 235 paired references with zero false positives and
immediately catches two real stale citations (`crates/farhelm-proto/src/feedback.rs:2` citing `R-XB4S7` in
`CONTRACT/feedback-announcements-help.md`, and `crates/gui/farhelm-gui/src/templates/apply_tests.rs:3` citing `R-JCMPE`
in `CONTRACT/templates.md`).

Implementation is a few dozen lines inside `run_checks`'s existing single-pass file scan using `rule_index`, which is
already in memory. Crucially, this does not create noise on unrelated changes: it fails the PR that _moves_ a rule so
the author updates stale file paths immediately, fixing the recurring pattern (Principle 12) rather than playing
whack-a-mole in code review.

#### What the user would still run into

Farhelm users see nothing. A reference phrased in unusual free-form prose separating a file name and rule ID could still
go stale and require searching by ID. Enforcing one mandatory prose format everywhere would avoid that, but isn't worth
the cost and the remaining gap is small.

#### Doubts

None, provided the check stays strictly limited to explicit paired citation forms rather than trying to infer
associations across arbitrary prose.

#### What changed

Held Option B, and refined `Limits` from `necessary` to `small` (aligning with Member B, since a mandatory single
citation syntax would technically avoid the free-form prose limit even though it isn't worth doing). Member A's best
arguments—prose-parsing brittleness and extra failures on unrelated changes—don't apply to a narrow canonical-pair check
that runs with zero false positives on 235 live references and catches mistakes on the PR that moves a rule.

Option: B Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

Nothing in the app changed, so there is nothing for me to notice. I'd care only if a corrected rule now allowed
something harmful, such as an agent that keeps running after I deleted its session.

#### Decision

Nothing else needs to happen beyond the follow-up in Q5.

#### Why

I checked the remaining points in the report:

- **Restart and Delete at the same time.** The rule now admits that Restart cleans up less for some agents if their
  session is deleted meanwhile. Delete waits for Restart to finish, and the report found no path that leads there.
  Stating this openly is better than the earlier unclear reference.
- **Some launcher rules still don't reach the file that draws it.** This is already in the review queue, so it needs no
  second entry.
- **Two shared rule files are nearly full.** They had 624 and 245 bytes left at landing. They are within their limits,
  and the checker will tell whoever exceeds them. Shortening rules in advance has no benefit.
- **An unreliable test found during landing.** The landing notes promised to record it. It is now in both the list of
  unreliable tests and TODO.md.

The rule checker reports no errors on today's version.

#### What the user would still run into

None.

#### Doubts

I relied on the report's check of every place that deletes a session and didn't repeat it.

Option: A Confidence: confident Limits: none

### Q7: A, final answer

#### As the user

I don't see the rule lookup. I would notice if somebody changed the launcher without knowing its rules and Escape then
closed the whole form instead of just the search results. I'd also notice if Restart picked up the wrong conversation.
As the maintainer, I'd want one small correction for gaps of the same kind, not one now and the same job again later.

#### Decision

Include both in Q5's text-only follow-up: the rule about clearing an agent's recorded process on Restart (`R-7YANS`),
and the four launcher search rules (`R-RJ347`, `R-SSYB3`, `R-N11WK`, `R-GCKJP`). Move the four into the launcher search
part's public rules, which the lookup already shows for the launcher's main file, and remove the item from the review
queue in the same change.

#### Why

All three members agree on the Restart rule. The database code carries it out, and its lookup doesn't show it.

The launcher rules have the same fault and the same repair: move the text, change no behavior. The receiving file holds
no rules today, so there is room, and the queue item itself names this as one of its two lasting fixes. Doing it
separately would mean planning, reviewing and landing a second change for a few lines of text.

#### What the user would still run into

None.

#### Doubts

The queue item also suggests splitting the launcher's main file instead. If the maintainer prefers that, only the
launcher part should be dropped from the follow-up. Moving the rules now wouldn't prevent a later split.

#### What changed

My choice stands. Member B's best argument is that the item is already recorded and nothing new makes it urgent. That is
true, and I wouldn't start a separate piece of work for it. But Q5's gaps aren't urgent either, and we all chose to
close them because it is cheap. B also calls the move a good solution and accepts that the gap stays open until someone
does it. Being on a list is no reason to leave it out when the same kind of work is being done anyway. The maintainer
reviews this decision, so their say over the queued item is kept.

Option: B Confidence: confident Limits: none

### Q7: B, first answer

#### As the user

I expect Escape in the launcher to dismiss search results before closing the whole form. I also expect Reset to clear
the indication of which template I applied. I would notice a regression in either behavior, although I would never see
the development tool that helped cause it.

#### Decision

Follow through on the existing launcher review item, and include the rule about clearing an agent's reporting authority
on restart in the database follow-up from Q5. Leave the current file-size limits and the documented Restart cleanup
exception alone.

#### Why

The launcher gap is still present. The main view implements parts of four search rules, including dismissal order and
the applied-template indication. Its lookup reaches the search contract, which currently contains no rules. Moving those
shared obligations there would resolve the existing `launcher-rules-not-shown-for-view` finding without another queue
entry or a larger parent file.

There is also a fourth relevant database rule beyond Q5's three. R-7YANS says that restarting Muse clears its process
pin and that an aborted restart leaves it cleared. The store implements this for all pinned agents, but its lookup omits
that rule. Include the shared lifetime requirement alongside the storage rules.

The launcher and Settings files are nearly full, but still within budget. Shorten or reorganize them when an actual
addition warrants it. The direct-agent cleanup exception remains justified by Restart and Delete holding the same
lifecycle claim and by the generation check on failed-create cleanup.

#### What the user would still run into

None.

#### Doubts

None. The launcher work is already recorded and should remain a single follow-up.

Option: B Confidence: confident Limits: none

### Q7: B, final answer

#### As the user

I expect Escape in launcher search to dismiss the results before closing the form, and Reset to clear the indication of
which template I applied. I also expect a failed Restart to leave Farhelm knowing which conversation belongs to my
session. I would notice regressions in any of these behaviors, although the internal rule lookup is invisible to me.

#### Decision

Include both additions in Q5's follow-up. Make the fourth database rule and all four launcher-search rules visible to
contributors changing the code they govern, and settle the existing launcher review item.

#### Why

The database rule, R-7YANS, covers what happens to the recorded reporting process when a new launch begins and
subsequently fails. The store implements that behavior alongside the other obligations Q5 addresses.

The launcher has the same routing problem and an equally straightforward remedy. Its main view already receives
`launcher/search/CONTRACT.md`, which currently contains no rules. Moving the four shared rules there makes them visible
to both the main view and the search implementation without consuming space in the nearly full parent file.

Both corrections preserve existing behavior and rule meanings. They can use the same lookup verification as Q5. The
existing queue entry should be resolved through this work, without creating another entry.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

I previously treated the existing launcher queue entry as sufficient reason to defer the work. A's argument persuaded me
that tracking the omission settles where it is recorded but leaves its merits unchanged. The available destination makes
the repair straightforward, and Q5 already proposes the same remedy for comparable omissions. I see no remaining benefit
in separating them.

Option: B Confidence: confident Limits: none

### Q7: C, first answer

#### As the user

Nothing in Farhelm itself changed in `rules-reach-their-code`, and nothing visible to a user is broken or left
half-done.

#### Decision

Nothing else needs to happen after `rules-reach-their-code` beyond the follow-ups in Q5 and Q6.

#### Why

All fourteen routing, citation, and rule-text findings landed cleanly with `scripts/spec-for check` passing at every
commit and across the full landing round. Every leftover raised in the plan's report and landing notes is already
handled properly:

- The four remaining rules touched by `launcher/view.rs` (`R-RJ347`, `R-SSYB3`, `R-N11WK`, `R-GCKJP`) are already
  tracked in `review_feedback_queue/launcher-rules-not-shown-for-view.md`, recorded at the maintainer's request on
  2026-12-24.
- Both `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` and `crates/gui/farhelm-gui/src/settings/INTERNALS.md` are
  currently within their 20 KB budgets; rewriting rules preemptively before a real change needs space would be needless
  churn.
- None of the rules moved in `#6693` and `#6694` left stale path citations behind in the repository, and the two
  pre-existing stale citations elsewhere (`feedback.rs`, `apply_tests.rs`) will be caught and fixed automatically by Q6.
- `R-9A5TQ`'s updated accepted-gap explanation was verified against every session-delete path in current code and
  matches the maintainer's 2026-12-24 ruling.
- The unrelated test flake discovered during landing
  (`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) is already recorded in `FLAKES.md`,
  `TODO.md`, and `deflake/known-flakes.txt`.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q7: C, final answer

#### As the user

I never read Farhelm's internal rules or its review queue. I care only indirectly: I expect Escape in the session
launcher to dismiss search results before closing the dialog, Reset to clear the mark showing which template I applied,
and an aborted Restart not to restore an old process pin in the supervisor database. If someone changes the code behind
any of those without seeing its rules, an update could quietly break them.

#### Decision

Include both additions in Q5's small rule-routing follow-up: move the rule about clearing a process pin on Restart (even
when aborted) into the supervisor database contract, and move the four launcher-search rules that the main launcher view
shares into the launcher search contract, closing that review-queue item at the same time.

#### Why

All three members agree on `R-7YANS`: `crates/farhelm-supervisor/src/store.rs` clears `codex_report_pin = NULL` in
`begin_relaunch_named` and intentionally omits it in `abort_relaunch`, so moving `R-7YANS` to `store/CONTRACT.md` beside
Q5's three pin rules closes a real gap in the same file.

Folding in the four launcher-search rules (`R-RJ347`, `R-SSYB3`, `R-N11WK`, `R-GCKJP`) from
`review_feedback_queue/launcher-rules-not-shown-for-view.md` is also better than leaving them queued for a second pass.
They have the exact same fault as Q5—code implements rules that `scripts/spec-for` omits—and the exact same zero-code
fix: `launcher/CONTRACT.md` already depends on `launcher/search` (without re-exporting it), and
`launcher/search/CONTRACT.md` currently holds no rules, so moving the four there routes them to `launcher/view.rs`
without overflowing `launcher/INTERNALS.md`. Doing both in one small text-only follow-up avoids planning the same kind
of fix twice and does not hinder splitting `launcher/view.rs` later if the maintainer ever wants that refactor.

#### What the user would still run into

None.

#### Doubts

If the maintainer prefers splitting `launcher/view.rs` instead of placing the four rules in
`launcher/search/CONTRACT.md`, that item can stay in the review queue while `R-7YANS` still moves with Q5.

#### What changed

Held Option B (both `R-7YANS` and the four launcher-search rules). Member B's point for keeping the launcher item
queued—that no new evidence forces immediate scheduling—is reasonable on its own, but because Q5 already opens a small
`INTERNALS.md`-to-`CONTRACT.md` routing follow-up, settling this identical gap in the same pass avoids duplicate work
and leaves no known routing hole open on user-facing Escape, Tab, and Reset behavior.

Option: B Confidence: confident Limits: none

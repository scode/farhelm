# Deciding when a spec review is complete

The caller owns this decision. Section names below refer to `.agents/spec-compliance-review.md` unless otherwise
specified. Keep the reviewers blind to earlier conclusions.

## Repeating a review

Run one complete review of a coherent candidate, then resolve all mandatory findings together. Before pushing,
delivering or merging, compare the final candidate against the last independently reviewed revision (`<prev>`),
including all intervening edits and changed inputs. Repeat the review only for incomplete coverage or a changed premise
of the review — never solely to obtain a `clean` label or to re-check wording polish. Never advance with an unresolved
approval issue, mandatory fix or coverage gap.

Apply these checks in order, keeping every finding visible (an `incomplete` headline must not hide a
`needs the maintainer` finding). The repeat policy has three tiers beyond authority and coverage checks: Tier 0 (local
close, no reviewer), Tier 1b (a fresh blind delta review via `--since <prev>`), and Tier 2 (a full fresh blind all-shard
rerun). Every review pass — full or delta — runs as a fresh-context, blind sub-agent; never resume a prior reviewer to
check its own follow-up.

1. **Authority first.** Check every proposed fix against "Rules that need the maintainer", regardless of author, size or
   file. An entry on the plan's `### Must change` list covers only the authorized change; preserve its product guarantee
   (tightening a summary line to match its own already-approved detail and code is not a change of guarantee and closes
   locally under item 3). An uncovered maintainer-gated edit goes to the planning questions page or blocks — never close
   or defer it, and a review cannot grant approval.
2. **Incomplete is no pass.** Supply the missing input, fix the routing or checker error, and rerun the missing work. On
   identical inputs where peer shards completed cleanly, replace only the failed shard (including all lead duties if it
   was the lead). If the repair changes routing, coverage or the candidate's premises, recompute the listing and apply
   items 3–5 below.
3. **Tier 0 — Close locally (no review) when positively determined.** Do not launch another spec-compliance review when
   the fix is fully determined by already-reviewed, mutually consistent authority: no changed behavior, obligation,
   exception, ordering, accepted gap, approval, test claim, ownership or routing, and no unexamined caller, concern or
   dependent. Typical local closes: bringing a summary line in line with an unambiguous, already-reviewed detail and
   code, replacing a restated contract in a comment with its rule ID, or trimming intra-PR narration from `HISTORY.md`.
   Re-read the final diff against the cited authority and the failed case, run
   `python3 -B scripts/spec-for check --warnings <touched paths>`, and check
   `scripts/spec-for --diff <base>..<head> --since <prev>` (or re-run planning routing) whenever changed lines or
   citations could trip a content trigger or expose a newly routed rule. If `spec-for check` fails, raises a new
   undeclared-part citation warning on a touched path, or `--since <prev>` reports any newly routed path (`newly_routed`
   non-empty) or new blast-radius obligation, it cannot close locally — go to item 4. Otherwise record the disposition
   as "fixed and verified locally" rather than claiming a clean rerun. Verified local prose, comment and spec fixes do
   not restart ordinary code review, scope reassessment or unaffected runtime tests.
4. **Tier 1b — Scoped blind delta review (`scripts/spec-for --diff <base>..<head> --since <prev>`).** Whenever a
   completed review at `<prev>` exists, item 3 does not apply, and item 5 does not require a full rerun, run a fresh
   blind review routed by `scripts/spec-for --diff <base>..<head> --since <prev>` (one reviewer per shard of the delta
   listing, with lead duties on its last shard, per "Fan-out over shards"). This covers:
   - manifest-only routing changes (`implements`, `implements_rules`, `depends`, `wire_depends`, `[[owns]]`,
     `participants` or triggers) (`--since` routes only the root files, the edited manifest and the newly routed or
     dropped-obligation files);
   - `HISTORY.md` confirmations (`R-SMCM7`) or `retired:` IDs (`--since` routes only the root files, the owning module's
     CONTRACT/INTERNALS and the edited history file);
   - localized spec-body edits (new rules, exceptions, `made stale` updates or a newly touched `CONTRACT`, product part
     or `SHARED` file) (`--since` drops untouched areas and implementers from `<base>..<prev>`); and
   - narrow code-behavior fixes (a guard, default, failure branch, ordering edge, test fix or behavior-changing
     code-review fix confined to the touched module's delta scope).

   Give the delta reviewer(s) both `<base>..<head>` and the interdiff `<prev>..<head>` as git commit IDs and the exact
   `scripts/spec-for --diff <base>..<head> --since <prev>` command. Each delta reviewer reads its delta must-read set in
   full, checks `<prev>..<head>` against its delta rules, checks `<base>..<head>` against every file marked
   `(newly routed since <prev>)`, and verifies manifest honesty and `HISTORY.md` accuracy for the touched files. If
   `<prev>` no longer resolves in git (for example, an unpushed rewritten commit after a cross-host handoff), fall back
   to item 5.
5. **Tier 2 — Full fresh blind all-shard rerun (`scripts/spec-for --diff <base>..<head>`).** Require a full rerun over
   the whole candidate whenever:
   - `<prev>..<head>` edits a root spec (`INTERNALS.md`, `CONTRACT/global.md`) or changes the meaning of a category 1 or
     2 rule under "Rules that need the maintainer";
   - `<prev>..<head>` broadly redesigns behavior across multiple areas or amends an earlier PR in a way that invalidates
     conclusions across the stack;
   - prior coverage was broken across shards, or `<prev>` cannot be resolved; or
   - the review is at planning (which routes planned paths or `--part` rather than a git diff) and draft or goal-file
     changes alter planned behavior, obligations, approved rule wording, steps or routing.

   Before launching a third substantive pass (Tier 1b or Tier 2) on the same candidate, state in the working log the
   specific case or changed premise the previous review no longer covers and batch all pending repairs first; no
   identifiable changed premise means no launch.

Whenever a later independent review runs (including Tier 1b delta passes and across stages such as landing after step
11), keep the fresh reviewer blind to prior conclusions. Afterwards the caller compares the new findings against earlier
settled wording and reopens a settled wording choice only on a new concrete failed case, a changed premise or evidence
that the repair failed — never on a phrasing preference alone, never dismissing a `needs the maintainer` finding or a
new substantive finding just because the rule ID appeared before, and always recording the finding and comparison basis
in the working log when declining to reopen settled wording.

Record the review state briefly in the plan's working log (or the landing round record): reviewed base and head as git
commit IDs, scope and completed shards, resulting head after fixes, and the disposition — local verification (Tier 0),
delta review since `<prev>` (Tier 1b), or the concrete changed premise that triggered a full rerun (Tier 2). In public
reports, distinguish "reviewed clean at this revision", "reviewed, then verified via delta review", and "reviewed, then
corrected locally".

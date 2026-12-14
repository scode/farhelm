# Spec text: tightening R-A6JEC summary in #5463 reverted #5383's unsupported model/effort warning fix

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223

## TLDR

No runtime bug, but tightening `R-A6JEC` in `#5463` reverted `#5383`'s fix documenting that an unoffered model or effort
on startup is a warning rather than a failure.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tightening R-A6JEC summary in #5463 reverted #5383's fix for the unsupported model/effort warning exception

Reviewer record `spec-mod-core/f4` (finding, log line 18); location:
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:242`.

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223 Suggested bucket: other (spec summary-vs-detail conservatism
regression; re-introduces a misleading unqualified summary obligation that #5383 had explicitly fixed 12 hours earlier;
runtime code and tests remain unchanged) Confidence: confirmed proposed_drop: none possible_cover: none Caveats: The
warning behavior is still stated in `R-ZE9PQ` (`direct_agent/CONTRACT.md:845`) for startup and in `R-BWGME`
(`direct_agent/CONTRACT.md:766-767`) for `/clear`, and `R-A6JEC`'s summary retains an explicit
`load replay rules in detail` cue for the other clause `71c257c5` added. The gap is specifically that `R-A6JEC`'s
summary now states an unqualified `Apply mode, model and effort before the first turn and after /clear` with no cue to
the unsupported-model/effort exception, and `### R-A6JEC` itself (`direct_agent/CONTRACT.md:577-637`) does not state the
startup warning-not-failure exception either. TLDR: Tightening `R-A6JEC`'s summary removed the warning-not-failure
exception for an unsupported model or effort (`R-ZE9PQ`) that commit `71c257c5` (#5383) had just added, leaving both
`R-A6JEC`'s summary and its own detail section reading as if an unsupported model or effort must apply unconditionally
(or fail) on initial launch. Details: In commit `71c257c55df31598c362f188001afc8a5eea0d82` (#5383,
`docs: carry detail-only obligations into rule summaries`), `R-A6JEC` in
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` was updated specifically to add
`(a model or effort the agent does not offer is a warning, leaving its own: R-ZE9PQ)` after
`Mode, model and effort apply before the first turn`, because an unqualified summary misleads someone reading only the
summary about whether an unoffered model/effort warns or fails the start.

Twelve hours later, commit `26f15b72e18f8c6c420a73599f9c97acb5a7d223` (#5463) tightened `R-A6JEC`
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:242-244`) to:
`Apply mode, model and effort before the first turn and after /clear; named starts continue by resume or load or fail (uncontinuable runs capture nothing new and withdraw Restart of that launch; >128 B IDs fail; load replay rules in detail).`
This dropped `(a model or effort the agent does not offer is a warning, leaving its own: R-ZE9PQ)` completely, without
even naming model/effort fallbacks in the parenthetical detail cue. Moreover, `### R-A6JEC`
(`direct_agent/CONTRACT.md:577-637`) only discusses `/clear` model/effort re-application and never states the
initial-launch warning-not-failure exception (which lives in `R-ZE9PQ:845`). A reader following `R-A6JEC` alone (summary
or detail) would treat an unoffered model or effort as a required application/failure rather than a non-fatal warning
leaving the agent's own choice (violating `.agents/spec-compliance-review.md`, 'Spec edits': an exception that reverses
a decision must be named in the summary or explicitly pointed to).

How to verify: Compare `git show 71c257c5 -- crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` with
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:242-244,577-637` at `ed4d8a9e`.

Fix: Restore the concise exception and citation in `R-A6JEC`'s summary (e.g.,
`Apply mode, model and effort before the first turn and after /clear (unoffered model/effort warns, leaving the agent's own: R-ZE9PQ); ...`)
and note the same exception in `### R-A6JEC`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-core/f4` (finding), group `spec-mod-core`, findings log line 18

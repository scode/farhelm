# R-NFHE1 summary in store/CONTRACT.md contradicts its edited detail and keeps an "old app" history-word warning

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

The store contract's summary line for busy-refusal wording (`R-NFHE1`) was left behind when its detail was updated, so
the summary still forbids domain-specific busy wording that does not port old-app text and triggers a
`spec-for check --warnings` history-word warning.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-NFHE1 summary in store/CONTRACT.md contradicts its edited detail and retains an "old app" history-word warning

Reviewer record `copy-settings-and-chrome/f4` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/store/CONTRACT.md:133`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In commit `6add9ae0fa3031f713300ec3e064f2615a818e5d`, `crates/gui/farhelm-gui/src/store/CONTRACT.md:419-424`
(`### R-NFHE1: Busy refusal wording`) was updated from:

> "Exception: a busy line that ports the old app's wording keeps it verbatim (the terminal's \"Another tunnel action is
> still waiting\", for one); a busy line with no old-app wording to port uses the shared reason."

to:

> "Exception: a busy line with domain-specific wording keeps it (the terminal's \"Another tunnel action is already in
> progress\", for one); a busy line with no domain-specific wording uses the shared reason."

However, the `## Summary` line at `crates/gui/farhelm-gui/src/store/CONTRACT.md:133-134` was NOT updated and still
reads:

> "- R-NFHE1: A busy refusal gives an area's own lead-in (\"Not saved:\", \"Not started:\") and the shared busy reason,
> unless the line ports the old app's wording (exceptions in detail)."

Concrete failed case (per `.agents/spec-compliance-review.md`, "Checks beyond the verdicts", "Spec edits"): A reader
following the summary line would forbid domain-specific busy refusal lines that do not port old-app wording—such as
`Refused::WORDS` in `crates/gui/farhelm-gui/src/settings/refused.rs:37`
(`"Not saved: another change was already saving. Try again."`) rewritten in the same commit—whereas the detail section
explicitly permits domain-specific wording. In addition,
`python3 -B scripts/spec-for check --warnings crates/gui/farhelm-gui/src/store/CONTRACT.md` reports
`R-NFHE1 has history words (old app); move history to spec-lore` because of the stale summary line.

How to verify: Inspect lines 133-134 and 419-424 of `crates/gui/farhelm-gui/src/store/CONTRACT.md` and run
`python3 -B scripts/spec-for check --warnings crates/gui/farhelm-gui/src/store/CONTRACT.md`.

Fix: Update `crates/gui/farhelm-gui/src/store/CONTRACT.md:133-134` to:
`- R-NFHE1: A busy refusal gives an area's own lead-in ("Not saved:", "Not started:") and the shared busy reason, unless the line uses domain-specific wording (exceptions in detail).`

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-settings-and-chrome/f4` (finding), group `copy-settings-and-chrome`, findings log line 5

# focus.rs cites checkouts-trash rule R-SD38R without focus/CONTRACT.md pinning it

Reviewed commit: a03284c3dbfbdce0be79d94d6e0c4eb342a714c1

## TLDR

The focus module cites Checkout Trash rule `R-SD38R` in a doc comment without pinning it in `focus/CONTRACT.md`, adding
a new `scripts/spec-for check --warnings` warning and leaving edits to `focus_as_the_press_began` unrouted to
`CONTRACT/checkouts-trash.md`.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### focus.rs cites checkouts-trash rule R-SD38R without focus/CONTRACT.md pinning it, adding a new spec-for check warning

Reviewer record `direct-agent-and-trash-focus/l2` (finding, log line 6); location:
`crates/gui/farhelm-gui/src/focus.rs:372`.

- Reviewed commit:
  `a03284c3dbfbdce0be79d94d6e0c4eb342a714c1 (also present at pinned tip 9236782a9d43bff28bef935e336314d2cd6887aa)`
- Suggested bucket: other (manifest/routing hygiene warning; no direct runtime user impact).
- Confidence: confirmed (verified by running `scripts/spec-for check --warnings`).
- `proposed_drop`: none
- `possible_cover`: none

Commit a03284c3dbfbdce0be79d94d6e0c4eb342a714c1 (#5683) updated the doc comment on `focus_as_the_press_began` at
`crates/gui/farhelm-gui/src/focus.rs:371-373` to cite `R-SD38R` (from `CONTRACT/checkouts-trash.md`). However,
`crates/gui/farhelm-gui/src/focus/CONTRACT.md` neither includes `checkouts-trash` in `implements` nor pins `R-SD38R` in
`implements_rules`. Running `python3 -B scripts/spec-for check --warnings crates/gui/farhelm-gui/src/focus.rs` reports:
`spec-for: warning: crates/gui/farhelm-gui/src/focus.rs (owned by crates/gui/farhelm-gui/src/focus) cites rules of part checkouts-trash, which crates/gui/farhelm-gui/src/focus does not implement`

Per `.agents/spec-compliance-review.md` ("Manifest honesty"), `focus::focus_as_the_press_began` directly determines
whether `R-SD38R`'s macOS-click prior-focus guarantee holds, so either `crates/gui/farhelm-gui/src/focus/CONTRACT.md`
should declare `implements_rules = ["R-SD38R"]` (so edits to `focus.rs` route `R-SD38R`), or if `focus.rs` should stay
product-feature-agnostic (like `R-DK175` in `keyboard-focus`), the comment should avoid citing the unimplemented part's
rule ID.

How to verify: Run `python3 -B scripts/spec-for check --warnings crates/gui/farhelm-gui/src/focus.rs` and inspect
`crates/gui/farhelm-gui/src/focus/CONTRACT.md:1-5` and `crates/gui/farhelm-gui/src/focus.rs:365-375`.

Fix: Add `implements_rules = ["R-SD38R"]` to `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (or remove the `R-SD38R`
citation from `focus.rs` if `focus` intentionally keeps only `keyboard-focus` obligations).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-and-trash-focus/l2` (finding), group `direct-agent-and-trash-focus`, findings log line 6

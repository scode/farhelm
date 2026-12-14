# Manifest over-declaration: prompt/CONTRACT.md adds whole-part `terminal-tabs` to `implements` instead of `implements_rules = ["R-M0DN7"]`

Reviewed commit: 7be36015c40cbf1cba2dea29d4534183e53ba7b0

## TLDR

The prompt module's spec manifest now claims to implement the entire `terminal-tabs` product part, even though it only
references a single rule (`R-M0DN7`) as an example of `when_shown` and live-state refusal, unnecessarily widening spec
routing for both `prompt` and `terminal-tabs` changes.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Manifest over-declaration: prompt/CONTRACT.md adds whole-part `terminal-tabs` to `implements` instead of `implements_rules = ["R-M0DN7"]`

Reviewer record `slash-menu-navigation-and-picks/f3` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md:4`.

Reviewed commit: 7be36015c40cbf1cba2dea29d4534183e53ba7b0 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: The prompt module's spec manifest now claims to implement the entire `terminal-tabs`
product part, even though it only references a single rule (`R-M0DN7`) as an example of `when_shown` and live-state
refusal, unnecessarily widening spec routing for both `prompt` and `terminal-tabs` changes. Details: At
`eb65f30ac97ace103892d916d4adaabb1ef9858b` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md:4`), commit 7be36015 changed:
`implements = ["destructive-consent","keyboard-focus","desktop-chrome-and-ui","helm-connection"]` to:
`implements = ["destructive-consent","keyboard-focus","desktop-chrome-and-ui","helm-connection","terminal-tabs"]`.
Across `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` and `crates/gui/farhelm-gui/src/prompt.rs`, the only rule from
`CONTRACT/terminal-tabs.md` cited anywhere is `R-M0DN7` (cited in `R-TS3VJ` and `R-2TZ5M`); `prompt` does not implement
terminal tabs. Why it is wrong: Per `.agents/spec-compliance-review.md` ("Manifest honesty"), modules that only touch
one to three specific rules of a broad part should use `implements_rules = ["R-M0DN7"]` rather than whole-part
`implements = [..., "terminal-tabs"]`, which fans out across all 32 rules (25.6 KB) of `CONTRACT/terminal-tabs.md` and
pulls `prompt` into unrelated `terminal-tabs` diffs. How to verify: Inspect
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md:4` and grep `R-` citations across `prompt/CONTRACT.md` and `prompt.rs`;
run `python3 -B scripts/spec-for check --warnings crates/gui/farhelm-gui/src/prompt/CONTRACT.md` after replacing with
`implements_rules = ["R-M0DN7"]`. Fix: Remove `"terminal-tabs"` from `implements` in
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` and add `implements_rules = ["R-M0DN7"]`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-navigation-and-picks/f3` (finding), group `slash-menu-navigation-and-picks`, findings log line 4

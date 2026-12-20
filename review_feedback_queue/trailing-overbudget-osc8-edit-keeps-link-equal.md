# Over-budget OSC 8 link text edit between press and release leaves `TerminalLink` equal

Reviewed commit: ae528207975d5613b12fbdcb3e09e954fb4e1b97

## TLDR

If a terminal hyperlink's text is longer than Farhelm's label-check budget (so hovering shows the "Incomplete" warning
alongside the full destination URL), and the program edits the hyperlink's visible cell text between mouse-down and
mouse-up without changing its target URL, ID, ranges, or over-budget status, Farhelm treats the link as unchanged and
still opens it on release. The target URL cannot change without invalidating the click, and the hover already displayed
the real destination and an incomplete-check warning, but the spec does not explicitly state this over-budget
press-invalidation gap as accepted.

## Details

Bucket: `other` (contract/consistency gap; retained after independent drop check `DR2` returned `DISAGREE` because the
cited rules scope positive within-budget behavior without explicitly accepting over-budget cell-text edits across
press/release and stating why. Not `highest` because there is no established route to opening a changed or undisclosed
destination: `verdict` at `link_disclosure.rs:459-467` shows only `WarningReason::Incomplete` with empty `label` and the
authoritative real `target`, and any change to `uri`, `id`, `ranges`, `evidence`, or in-budget status invalidates
`TerminalLink` equality. Moving this to `highest` would require a route where relabelling over-budget text causes the
click to open a different or undisclosed target). From the trailing review of
`0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Over-budget `resolve_osc` emits constant `OscLabel(None)`, so cell text edits leave `TerminalLink` equal

Reviewer record `gui-wrapped-terminal-links/c1` (candidate, log line 2; conservatively submitted to independent drop
check `DR2` and retained as a finding after `DR2` returned `DISAGREE`); location:
`crates/gui/farhelm-grid-model/src/link_disclosure.rs:314-346` and
`crates/gui/farhelm-gui/src/terminal/attached.rs:2629`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `ae528207975d5613b12fbdcb3e09e954fb4e1b97`,
  `#5767`)
- Suggested bucket: `other` (reviewer marked `could_be_highest: no`; retained after `DR2` `DISAGREE`)
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: originally set aside by reviewer citing `R-7ED6A` and `R-WESKB`; independent drop check `DR2`
  (`29d6321d-04d2-4b34-aa47-ed2a4015188d`) returned `DISAGREE`
- `possible_cover`: `CONTRACT/terminal-links.md` (`R-7ED6A`, `R-ZS6G6`, `R-BTRYC`, `R-6KVKF`),
  `crates/gui/farhelm-grid-model/CONTRACT.md` (`R-WESKB`), and `spec-lore/HISTORY.md:1229-1232`

In `crates/gui/farhelm-grid-model/src/link_disclosure.rs:314-346`, when `over` is true or a lone-row stretch exceeds
`MAX_UNITS`, `emit` stores `osc: Some(Arc::new(OscLabel(None)))`, `label: ""`, and `unseen: false`. Editing cell text
(even on the hovered stretch itself) while keeping `id`, `uri`, `ranges`, `evidence`, and over-budget status unchanged
produces an equal `TerminalLink`, so `AttachedTerminal::link_released` (`attached.rs:2629`, checking
`still.as_ref() != Some(&press.link)`) does not invalidate the press.

Independent drop check `DR2` verified the mitigating code facts (`verdict` at `link_disclosure.rs:459-467` displays only
`WarningReason::Incomplete` and the full real `target`; any `uri`, `id`, `ranges`, `evidence`, or in-budget transition
invalidates `TerminalLink` equality), but returned `DISAGREE` under `review_feedback_queue/.agents/recording.md` because
none of the cited rules explicitly states that over-budget visible-text edits leaving `TerminalLink` equal across press
and release are accepted and why (`R-7ED6A` and `R-WESKB` only scope positive within-budget rules, `R-ZS6G6`/`R-BTRYC`
and `spec-lore/HISTORY.md:1229-1232` describe only the fallback underline/warning, and `R-6KVKF` does not list this
gap).

Fix options for triage: either explicitly record this over-budget press-invalidation gap and rationale in
`CONTRACT/terminal-links.md` (`R-6KVKF` / `R-7ED6A`) and `crates/gui/farhelm-grid-model/CONTRACT.md` (`R-WESKB`), or
include a bounded digest of the hovered stretch's visible text in the over-budget `OscLabel` so cell edits under the
pointer invalidate the press.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`, retained after independent drop check `DR2` (`29d6321d-04d2-4b34-aa47-ed2a4015188d`) returned
`DISAGREE`.

- `gui-wrapped-terminal-links/c1` (candidate escalated to finding on `DR2` `DISAGREE`), group
  `gui-wrapped-terminal-links`, findings log line 2

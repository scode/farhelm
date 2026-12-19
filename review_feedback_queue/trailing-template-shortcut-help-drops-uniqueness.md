# Template shortcut hover help drops key uniqueness, ineligible-bolt context, and Agent vs Command eligibility

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

Hovering a template's number-shortcut button no longer explains that each number key belongs to only one template,
hovering an ineligible quick-launch bolt drops what quick launch does and its one-template uniqueness rule, and the
ineligible hint blurs Agent vs Command eligibility requirements.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Template shortcut hover help drops key uniqueness and ineligible-bolt behavior (violates R-MMHY4) and blurs Agent vs Command eligibility (R-W7W3F)

Reviewer record `copy-launcher-and-templates/l5` (finding, log line 11); location:
`crates/gui/farhelm-gui/src/templates/shortcuts.rs:198`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

CONTRACT/templates-quick-launch.md R-MMHY4 states: 'Key and bolt hover explain launching, uniqueness and the current
choice; the bolt keeps its own eligibility rule.' Commit 6add9ae0fa3031f713300ec3e064f2615a818e5d edited
CONTRACT/templates-quick-launch.md without updating R-MMHY4, yet broke R-MMHY4 in two places in
crates/gui/farhelm-gui/src/templates/shortcuts.rs (and dropped the test assertion in shortcuts_tests.rs:155-160):

1. key_help (shortcuts.rs:248) changed `format!("{behavior} Only one template can hold each key. {state}")` to
   `format!("{behavior} {state}")`, completely removing the uniqueness explanation from every number-key hover tooltip.
2. bolt_help (shortcuts.rs:198-202) added an early return when `!marked && !eligible && refusal.is_none()` that returns
   only `"Can't mark for quick launch ({chord}). Choose a built-in or registered custom agent, or enter a command."`,
   omitting both what the quick-launch chord does and that only one template can be marked ⚡.
3. Both bolt_help (shortcuts.rs:200) and the Templates editor quick-launch line
   (crates/gui/farhelm-gui/src/templates/editor.rs:1219-1220) replaced the per-kind R-W7W3F rule ('Agent needs a
   built-in or registered custom agent. Command needs a nonblank command.') with 'Choose a built-in or registered custom
   agent, or enter a command.', which is misleading for a Command template that already has an agent selected without a
   command (choosing an agent does not make a Command template eligible under R-W7W3F) and for an Agent template that
   has no command field. Verify by inspecting crates/gui/farhelm-gui/src/templates/shortcuts.rs:196-249,
   crates/gui/farhelm-gui/src/templates/editor.rs:1219-1220, and CONTRACT/templates-quick-launch.md R-MMHY4 and R-W7W3F.
   Fix by restoring uniqueness wording in key_help (or updating R-MMHY4 if intentionally dropped), restoring
   launching/uniqueness context in ineligible bolt_help, and distinguishing Agent vs Command requirements in the
   eligibility hint.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-launcher-and-templates/l5` (finding), group `copy-launcher-and-templates`, findings log line 11

# R-EJQPF quotes "Pick" while FOLDER_INSTALLATION_MOVED displays "Choose"

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

The product contract for retargeted-host folder refusals quotes "Pick the host or folder again" while the launcher
actually displays "Choose the host or folder again".

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-EJQPF in CONTRACT/launcher-flow.md says 'Pick' while FOLDER_INSTALLATION_MOVED in draft.rs says 'Choose'

Reviewer record `copy-launcher-and-templates/l1` (finding, log line 7); location: `CONTRACT/launcher-flow.md:243`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

Commit 6add9ae0fa3031f713300ec3e064f2615a818e5d updated both CONTRACT/launcher-flow.md (R-EJQPF, lines 243-244) and
crates/gui/farhelm-gui/src/launcher/draft.rs (line 467, FOLDER_INSTALLATION_MOVED), but they disagree on one word:

- CONTRACT/launcher-flow.md:243-244 quotes the fixed refusal as: "This host now connects to a different machine or
  Farhelm setup than the one that folder came from. Pick the host or folder again before launching."
- crates/gui/farhelm-gui/src/launcher/draft.rs:467 (and folder_default_tests.rs:519) sets FOLDER_INSTALLATION_MOVED to:
  "This host now connects to a different machine or Farhelm setup than the one that folder came from. Choose the host or
  folder again before launching." Verify by comparing CONTRACT/launcher-flow.md:243-244 with
  crates/gui/farhelm-gui/src/launcher/draft.rs:467. Fix by aligning the word ('Choose' or 'Pick') across
  CONTRACT/launcher-flow.md, draft.rs, and folder_default_tests.rs.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-launcher-and-templates/l1` (finding), group `copy-launcher-and-templates`, findings log line 7

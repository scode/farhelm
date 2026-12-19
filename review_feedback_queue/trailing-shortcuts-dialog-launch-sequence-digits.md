# Keyboard shortcuts dialog gives contradictory digit guidance and omits punctuation for launch sequences

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

The Keyboard shortcuts dialog now tells users to type "Letters / digits" for a template name right above telling them
"1–9, 0" adds a numbered template, without explaining that bare digits only continue a name already in progress and
omitting that hyphens/punctuation are also valid in template names.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Keyboard shortcuts dialog gives contradictory digit guidance and omits punctuation for launch sequences

Reviewer record `copy-settings-and-chrome/f6` (finding, log line 7); location:
`crates/gui/farhelm-gui/src/shortcuts.rs:223`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/shortcuts.rs:223-231`, the launch-sequence rows were changed from:

- `In a sequence: type a template name` -> `Characters (digits continue a word)`
- `In a sequence: add a numbered template (no word in progress)` -> `1–9, 0`
- `In a sequence: add a numbered template after any unfinished word` -> `⌘0–9` / `Ctrl+Shift+0–9`

to:

- `In a sequence: type a template name` -> `Letters / digits`
- `In a sequence: add a numbered template` -> `1–9, 0`
- `In a sequence: add a numbered template while typing` -> `⌘0–9` / `Ctrl+Shift+0–9`

Per `CONTRACT/templates-quick-launch.md` `R-93XYS`, all printable characters (not just letters and digits—template names
commonly use hyphens or underscores) build a word, and a bare digit only extends a word already in progress; at the
start of a sequence (with no word in progress), pressing `1`–`9` or `0` queues the numbered template instead of typing a
digit. Removing `(digits continue a word)` and `(no word in progress)` leaves two adjacent rows claiming bare digits do
different things with no disambiguation.

How to verify: Inspect `crates/gui/farhelm-gui/src/shortcuts.rs:222-234` against `CONTRACT/templates-quick-launch.md`
`R-93XYS`.

Fix: Clarify both rows in `crates/gui/farhelm-gui/src/shortcuts.rs:223-228` (for example,
`Characters (digits continue a name)` and `In a sequence: add a numbered template (between names)` or similar plain
wording) and update `crates/gui/farhelm-gui/src/shortcuts/tests.rs`.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-settings-and-chrome/f6` (finding), group `copy-settings-and-chrome`, findings log line 7

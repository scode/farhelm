# Custom-agent restart refusal quotes "Supports resumption" instead of "Supports session resumption"

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

When a custom agent no longer supports restarting conversations, the refusal tells you to turn on "Supports resumption"
in Settings, but the actual checkbox in Settings is labeled "Supports session resumption".

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Custom-agent restart refusal quotes '"Supports resumption"' instead of the Settings checkbox label '"Supports session resumption"'

Reviewer record `copy-launcher-and-templates/l2` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/launcher/custom_registration.rs:71`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In commit 6add9ae0fa3031f713300ec3e064f2615a818e5d, crates/gui/farhelm-gui/src/launcher/custom_registration.rs:71 was
updated to: "This custom agent no longer supports resuming conversations. Turn on \"Supports resumption\" in Settings to
restart it." However, the checkbox in Settings (crates/gui/farhelm-gui/src/settings/custom_agents.rs:712) is labeled
"Supports session resumption" (unchanged across #5669). Quoting the wrong exact label can confuse users scanning
Settings. Verify by comparing crates/gui/farhelm-gui/src/launcher/custom_registration.rs:71 with
crates/gui/farhelm-gui/src/settings/custom_agents.rs:712. Fix by updating custom_registration.rs:71 to quote "Supports
session resumption" (and updating any matching test assertions).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-launcher-and-templates/l2` (finding), group `copy-launcher-and-templates`, findings log line 8

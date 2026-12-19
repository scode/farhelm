# Send feedback dialog's Close (×) tooltip says "Close without sending" even after feedback was sent

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

After you send feedback successfully, hovering or focusing the top-right Close (×) button in the Send feedback dialog
still says "Close without sending", contradicting the sent confirmation.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Send feedback dialog's Close (×) button tooltip says "Close without sending" even after feedback was sent

Reviewer record `copy-settings-and-chrome/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/feedback.rs:809`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/feedback.rs:757-766`, the footer button branches on `sent`
(`if sent { "Close this dialog" } else { "Close without sending" }`). At lines 807-812, however, the dialog header
`.close(...)` tooltip was rewritten from `"Close: leave this feedback dialog"` to an unconditional
`HoverHelp::tooltip("Close without sending")` without branching on `sent`.

How to verify: Inspect `FeedbackDialog::render` in `crates/gui/farhelm-gui/src/feedback.rs:757-812`.

Fix: Branch the `.close(...)` tooltip on `sent`, matching the footer button
(`if sent { "Close this dialog" } else { "Close without sending" }`).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-settings-and-chrome/f2` (finding), group `copy-settings-and-chrome`, findings log line 2

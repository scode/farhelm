# Restart with refusal and Reset tooltip hardcode "conversation ID" for session-file agents (Pi, OMP)

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

When restarting a Pi or OMP session without a saved conversation, the form asks for a "Session file" path, yet clicking
Restart refuses with "Enter a conversation ID to restart" and Reset choices' tooltip says "clear the conversation ID".

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Restart with refusal and Reset tooltip hardcode 'conversation ID' even for session-file agents (Pi, OMP) per R-2H1PS / R-QD59H

Reviewer record `copy-launcher-and-templates/l10` (finding, log line 24); location:
`crates/gui/farhelm-gui/src/launcher/request.rs:404`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

Under CONTRACT/session-creation.md R-2H1PS and R-QD59H, Pi and OMP take a session file path (labeled 'Session file'),
whereas Goose and OpenCode take a 'Session ID' and Claude/Codex/Grok/Muse/Antigravity take a 'Conversation ID'. In
commit 6add9ae0fa3031f713300ec3e064f2615a818e5d:

1. crates/gui/farhelm-gui/src/launcher/request.rs:404 (`LaunchDraft::restart_refusal`) changed
   `"Enter a conversation to restart"` to `"Enter a conversation ID to restart"`, contradicting the 'Session file' field
   label and the adjacent helper in crates/gui/farhelm-gui/src/launcher/view/more_options.rs:355 ('Enter its ID or
   session file to restart it here.').
2. crates/gui/farhelm-gui/src/launcher/view.rs:3199 changed the Restart with 'Reset choices' tooltip from 'clear the
   conversation selector' to 'clear the conversation ID.'. (Note:
   crates/gui/farhelm-gui/src/launcher/view/more_options.rs:129 'when you enter an ID manually' was also checked and
   does NOT affect Pi/OMP because `named_conversation_capture()` in crates/farhelm-proto/src/launch.rs:792-808 only
   returns `Never` for OpenCode/Cursor/shells plus non-reporting Custom agents.) Verify by comparing request.rs:404 and
   view.rs:3199 against more_options.rs:355 and CONTRACT/session-creation.md R-2H1PS / R-QD59H. Fix by using the
   harness's selector label (e.g., `conversation_label` / 'conversation ID or session file') in request.rs:404 and
   view.rs:3199.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-launcher-and-templates/l10` (finding), group `copy-launcher-and-templates`, findings log line 24

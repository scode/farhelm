# Skip session confirmations help drops "single", misstating bulk Delete behavior for open terminal tabs

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

The Settings description for "Skip session confirmations" now says that deleting a session with open terminal tabs still
asks to confirm, dropping the "single" qualification. A user who enables the switch relying on that guarantee can mark
multiple sessions (including one with open terminal tabs) and click bulk Delete expecting a confirmation prompt, only to
immediately lose the session and its open terminal-tab processes with no prompt.

## Details

Bucket: `highest`. Borderline `highest`/`high` — placed in `highest` under the unattended bucketing rule because this
Settings help text inaccurately describes the exclusion boundary of a destructive-confirmation bypass switch and can
mislead a user into unconfirmed bulk deletion of live terminal-tab processes. Triage can move it to `high` if it judges
Settings switch help text not to cross the data/process-loss boundary. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Skip session confirmations help drops 'single', misstating that deleting any session with open terminal tabs still confirms

Reviewer record `copy-hosts-approvals-and-goldens/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/environment_ui.rs:1013`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: highest (borderline with high: this is Settings help copy rather than an execution bug in bulk
  Delete, but it inaccurately describes the exclusion boundary of a destructive-confirmation bypass switch and can
  mislead a user into unconfirmed bulk deletion of live terminal-tab processes; bucketed as highest per unattended
  uncertainty rules, and would move to high if triage judges Settings switch help text not to cross the
  data/process-loss boundary).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/environment_ui.rs:1009-1019`, commit `6add9ae0fa3031f713300ec3e064f2615a818e5d` rewrote
`skip_session_confirmations_help()` from: "... Deleting a single session that has terminal tabs open, or any sandbox or
container session, still asks. ..." to: "... Deleting a session with open terminal tabs, or any sandbox or container
session, still asks to confirm. ..."

This violates `CONTRACT/destructive-consent.md` R-0CP42 ("Its help names Stop, Delete, Replace, Restart and tab Close
and notes the exclusions: YOLO, host, trash and configuration-import questions, deleting a single session with open
terminal tabs (R-PAD9D), and deleting a sandbox or container session (R-KZ5JW)") and contradicts
`CONTRACT/sessions-delete.md` R-PAD9D ("Exception: a bulk Delete of marked sessions still follows the Skip session
confirmations switch, open tabs or not", verified in `crates/gui/farhelm-gui/src/session_list/bulk_tests.rs:860-893`).
Even the function's own doc comment at `crates/gui/farhelm-gui/src/environment_ui.rs:1002-1004` notes: "Deleting a
single session with terminal tabs open still asks (R-0CP42 names that exception; a bulk Delete follows the switch, hence
\"a single session\")".

How to verify: Inspect `crates/gui/farhelm-gui/src/environment_ui.rs:1002-1019` against
`CONTRACT/destructive-consent.md` R-0CP42 and `crates/gui/farhelm-gui/src/session_list/bulk_tests.rs:860-893` (where
bulk Delete with `skip_session_confirmations: Some(true)` deletes session `a` with 1 open terminal tab without opening a
prompt). Conclusion is supported directly by source and contract analysis.

Fix: Restore the "single" qualification (and/or explicitly note that bulk Delete does not ask), e.g., "Deleting a single
session with open terminal tabs, or any sandbox or container session, still asks to confirm." and add a regression check
in `crates/gui/farhelm-gui/src/settings/transfer_tests.rs` (alongside
`the_skip_confirmations_help_names_configuration_import`).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-hosts-approvals-and-goldens/f1` (finding), group `copy-hosts-approvals-and-goldens`, findings log line 1

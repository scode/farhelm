# Unchecking "Include credentials (unencrypted)" while the modeless Save panel is open still exports all saved credentials in plaintext

Reviewed commit: 4f0df7b5a531df4295bfd7bdafb8029bcad16cee

## TLDR

On macOS (and any setup where the Save panel does not block the Settings window), if a user checks "Include credentials
(unencrypted)", clicks "Export configuration…", then unchecks the checkbox while the Save panel is still open (causing
the "Not encrypted." warning banner to disappear) and clicks Save, Farhelm still writes all saved secrets (GitHub
tokens, API endpoint tokens, Tensorlake API key, ntfy token and topic) unencrypted to the exported file.

## Details

Bucket: `highest`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Unchecking "Include credentials (unencrypted)" while the modeless Save panel is open still exports all saved credentials in plaintext

Reviewer record `config-bundle-gui/f1` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/settings/transfer.rs:1103`.

Reviewed commit: 4f0df7b5a531df4295bfd7bdafb8029bcad16cee Suggested bucket: highest (security / unintended plaintext
credential disclosure: user explicitly unchecks the opt-in and sees the "Not encrypted." danger banner disappear before
confirming Save in the file panel, yet all saved credentials are written unencrypted to the chosen destination)
Confidence: confirmed proposed_drop: none possible_cover: none TLDR: On macOS (and any setup where the Save panel does
not block the Settings window), if a user checks "Include credentials (unencrypted)", clicks "Export configuration…",
then unchecks the checkbox while the Save panel is still open (causing the "Not encrypted." warning banner to disappear)
and clicks Save, Farhelm still writes all saved secrets (GitHub tokens, API endpoint tokens, Tensorlake API key, ntfy
token and topic) unencrypted to the exported file. Details: At eb65f30ac97ace103892d916d4adaabb1ef9858b:

1. In `crates/gui/farhelm-gui/src/settings/transfer.rs:1103-1116` (`Transfer::export_card`), the `CREDENTIALS_ID`
   `Checkbox` (`"Include credentials (unencrypted)"`) does not pass `.disabled(self.busy())` (unlike `EXPORT_ID` at line
   1163 and `IMPORT_ID` at line 1218, which both pass `.busy(self.busy())`).
2. In `crates/gui/farhelm-gui/src/settings/transfer.rs:1164-1169`, clicking `Export configuration…` captures
   `let include_credentials = self.include_credentials;` and passes it to `page.export(include_credentials, cx)`
   (`transfer.rs:269-341`), which opens the native Save panel (`cx.prompt_for_new_path`, setting
   `self.phase = Phase::Choosing`) and later calls `transfers.export_config(include_credentials, destination.clone())`
   (line 323) with that pre-panel boolean.
3. On macOS, GPUI's `prompt_for_new_path` (`vendor/gpui-pre-macos/src/platform.rs:922-996`) opens `NSSavePanel`
   modelessly via `panel.beginWithCompletionHandler(&handler)`, so the Settings window stays interactive during
   `Phase::Choosing`.
4. Consequently, unchecking `Include credentials (unencrypted)` while `NSSavePanel` is open mutates
   `page.include_credentials = false`, unchecks the box, and removes the `CREDENTIALS_WARNING_ID` ("Not encrypted.")
   danger banner (`transfer.rs:1118`), yet clicking Save in `NSSavePanel` still exports all saved credentials
   unencrypted to disk (and displays the "delete it once you have imported it" line only after the plaintext file has
   already been written, violating R-5YFKT / R-GTD84's opt-in expectation). Conversely, checking the box while
   `NSSavePanel` is open displays the danger banner and checked box but exports without credentials. How to verify: in a
   GPUI test (or on macOS), check `CREDENTIALS_ID`, click `EXPORT_ID` with a deferred path prompt, click
   `CREDENTIALS_ID` to uncheck it (verifying `CREDENTIALS_WARNING_ID` disappears), then resolve the Save panel and
   observe `FakeTransfer::ExportConfig { include_credentials: true, .. }`. Fix: pass `.disabled(self.busy())` to
   `CREDENTIALS_ID` in `Transfer::export_card` (matching the buttons' `.busy(self.busy())`) so the credentials opt-in
   cannot be changed while a file panel or transfer is in flight (and/or re-check or cancel if toggled before sending).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-gui/f1` (finding), group `config-bundle-gui`, findings log line 10

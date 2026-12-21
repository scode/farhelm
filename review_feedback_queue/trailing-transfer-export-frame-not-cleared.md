# Transfer export presentation frame is never cleared when leaving Export & import or entering Settings search

Reviewed commit: 0b965189a601aaa9b7118da23b1b2a7c219506b0

## TLDR

After checking an export opt-in in Settings -> Export & import, switching to another Settings page (or searching
Settings), and returning to Export & import (for example by jumping directly to Export configuration from Settings
search), pressing Export before the returned page paints on screen immediately opens the Save dialog with the previously
checked credentials or SSH host tunnel options, bypassing the presentation guard.

## Details

Bucket: `high` (borderline `high`/`other`; elevated from the reviewer's suggested `other` under unattended
bucket-uncertainty surfacing because it bypasses `R-DT3YT`/`R-TS3VJ` presentation gating on credential and SSH tunnel
export opt-ins; triage may lower to `other` since the user already toggled the checkbox in the same Settings session and
must still confirm a path in the OS Save panel). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Transfer::export_frame is never cleared when leaving Export & import or entering Settings search, bypassing the presentation gate on return

Reviewer record `ssh-tunnels-gui/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/settings/transfer.rs:1197`.

Reviewed commit: 0b965189a601aaa9b7118da23b1b2a7c219506b0 Suggested bucket: other (uncertainty: involves
credential/tunnel export opt-in presentation under R-DT3YT/R-TS3VJ, so could be argued up to high, though below highest
because the user already toggled the checkbox in the same Settings opening and must still confirm a path in the OS Save
panel) Confidence: confirmed proposed_drop: none possible_cover: none

TLDR: After checking an export opt-in in Settings -> Export & import, switching to another Settings page (or searching
Settings), and returning to Export & import (for example by jumping directly to Export configuration via Settings
search), pressing Export before the returned page has been painted on screen can immediately open the Save dialog with
the previously checked credentials or SSH host tunnel options, bypassing the frame-presentation guard.

Details: In crates/gui/farhelm-gui/src/settings/transfer.rs:183 and 1197, `Transfer` holds
`export_frame: prompt::ActionFrame<ExportConfigRequest, bool>` and captures `(self.options, self.busy())` inside
`export_card()`. `ActionFrame::capture` (`crates/gui/farhelm-gui/src/prompt.rs:1248-1255`) reuses the previous
`ShownAction` (with `shown == true`) whenever `data` and `offer` equal the previous capture.

Unlike `SettingsDialog::page_frame` and `SettingsDialog::custom_frame`
(`crates/gui/farhelm-gui/src/settings.rs:2025-2035`), and unlike `HostCredentialsSection::clear_footer` /
`HostTunnelsSection::footer_answers` (`crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs:205-208`), nothing ever
calls `export_frame.clear()` when `SettingsDialog` leaves `Section::Transfer` or enters Settings search
(`crates/gui/farhelm-gui/src/settings.rs:1045`, `1892`, `2025-2035`). Because `SettingsDialog.transfer` stays alive
across section switches, returning to `Section::Transfer` with unchanged `(self.options, self.busy())` reuses the
pre-departure `shown == true` snapshot on the very first dirty redraw (e.g., if a user jumps to
`Target::Transfer(Control::Export)` via Settings search and presses Enter before the new frame is presented).
Additionally, the Export button's click handler (`transfer.rs:1207-1211`) does not check that `Section::Transfer` is
still the active non-search section at click time.

How to verify: Open Settings -> Export & import, check `settings-transfer-tunnels` (or `settings-transfer-credentials`),
present a frame, switch to `Section::Sessions` (or search Settings), switch back to `Section::Transfer` focusing
`settings-transfer-export`, draw without presenting (`window.draw(cx).clear(cx)`), and trigger
`settings-transfer-export` before `show_next_frame`; `export()` fires immediately instead of waiting for presentation.

Fix: Expose a `clear_export_frame(&mut self)` method on `Transfer` and call it from `SettingsDialog::render` whenever
`searching || self.shown != Section::Transfer` (matching `page_frame` and `custom_frame` at `settings.rs:2025-2035`),
and optionally guard the Export click handler with a check that `Section::Transfer` is still shown (not searching).

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `ssh-tunnels-gui/f1` (finding), group `ssh-tunnels-gui`, findings log line 1

# Confirmed ACP switch to a withdrawn bypass-labeled mode fails to latch YOLO

Reviewed commit: 171c1d10761252263a8a5484a87537bc1382f8c1

## TLDR

If you switch a direct agent to a mode whose label identifies it as unrestricted (for example ID `unattended`, name
`Bypass permissions`) and the agent's reply explicitly confirms `currentValue: "unattended"` while omitting or renaming
that option in the returned `options` list (or after an intervening `config_option_update` withdrew it), Farhelm sets
the current mode to `unattended` but fails to latch observed YOLO — even though a weaker reply that omitted
`currentValue` entirely does latch YOLO.

## Details

Bucket: `other`. Not `highest` because Guarded startup/clear fails closed on unlisted modes regardless
(`current_mode_is_guarded` requires an explicit listed asking mode), and observed YOLO is display-only
(`CONTRACT/session-status-row.md` `R-9K96Q`, `R-SGT28`).

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `AcpDriver::reported_config_options` discards `requested_mode` whenever `currentValue` is present

Reviewer record `antigravity-acp-mode-config/f1` (finding, log line 6); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:2380`.

- Reviewed commit: `171c1d10761252263a8a5484a87537bc1382f8c1`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

`AcpDriver::send_set_config` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:2305`) records whether the requested
mode was unrestricted in the menu at send time (`ModeSwitch { id, unrestricted }`, persisted in `Call::SetConfig` via
`explicit_override: Some(false), effort_override: true`).

However, in `AcpDriver::reported_config_options` (`acp.rs:2376-2386`), `requested_mode` is discarded whenever the reply
supplies a `currentValue`:

```rust
let report = mode_from_config_options(options, id, self.adapter);
// Only an omitted current value permits the conservative
// inference. Dropping the whole option withdraws the menu.
let unconfirmed = match &report {
    Some((_, None)) => requested_mode,
    _ => None,
};
let (modes, current) = report.unwrap_or_default();
self.reported_mode(modes, current, unconfirmed, in_startup_setting, plan, out);
```

Then in `AcpDriver::reported_mode` (`acp.rs:2568-2571`), `self.state.meta.modes = modes` runs before
`self.mode_changed(mode)`. When `current` is `Some("unattended")` and the reply's `options` list no longer contains
`unattended` (matching the `withdrawn` or `pending_after_refresh` scenarios in `acp/tests.rs:1630-1768`, except the
agent explicitly echoes `"currentValue": "unattended"` as ACP requires), replacing `self.state.meta.modes` first drops
`unattended` and its `Bypass permissions` label. `self.mode_changed("unattended")` then calls
`self.current_mode_is_unrestricted()`, finds `None` in the new menu, and leaves `self.state.yolo` as `false`.

Because `unconfirmed` was cleared when `current` was `Some`, both the saved send-time classification
(`requested_mode.unrestricted`) and the pre-replacement menu classification (`self.mode_is_unrestricted(&mode)`) are
lost: a bare `{}` or omitted `currentValue` latches YOLO, while an explicit `currentValue: "unattended"` does not.

How to verify: In `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`
(`a_pending_bypass_switch_survives_a_menu_refresh`), add a case where the agent answers `session/set_config_option` with
`{"configOptions": [{"id": "mode", "currentValue": "unattended", "options": remaining}]}`: `view.meta.current_mode`
becomes `Some("unattended")` while `view.yolo_latched` stays `false`.

Fix: Pass `requested_mode` (or check both `requested_mode` matching `current` and `self.mode_is_unrestricted(current)`
before replacing `self.state.meta.modes`) into `reported_mode` so that when `current` confirms `switch.id` (and
`switch.unrestricted` is true, or `current` was unrestricted in the previous menu before replacement), `mode_changed`
latches `self.state.yolo` when `current_mode` changes.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `antigravity-acp-mode-config/f1` (finding), group `antigravity-acp-mode-config`, findings log line 6

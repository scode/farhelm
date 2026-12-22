# The direct-agent pane's connecting placeholder is not announced

Reviewed commit: a92aff981c0eae5ddd4bdd2aadca8099be0674b3

## TLDR

When a direct agent's pane opens while it is still connecting, neither macOS (VoiceOver) nor Linux (AT-SPI/Orca)
announces the placeholder ("Connecting — catching up on this agent's transcript…").

## Details

Bucket: `high` (borderline `high`/`other`), carried over from the original finding, most of which is fixed. Triage may
lower it to `other` if one announcement missing for screen-reader users is weighed lower than control failures.

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

The review also found the pane's plain labels silent (command status, the activity line, the turn clock, waiting prompts
and message times). That part is fixed: a plain label now exposes its name as the text a screen reader reads. What
remains is `CONNECTING_ID` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`, which sets `Role::Status` and
`.aria_label(CONNECTING_TEXT)` with no `aria_value` and no live setting. GPUI defaults `Live` to `Live::Off`
(`accesskit_consumer-0.38.0/src/node.rs:889-893`), so neither macOS (`accesskit_macos-0.26.3/src/event.rs:236,299`,
which needs both `value().is_some()` and `live() != Live::Off`) nor Linux AT-SPI
(`accesskit_atspi_common-0.19.1/src/adapter.rs:72-77`) announces it on arrival. Other `Role::Status` nodes, such as
`ENDED_ID` and one in `terminal/chrome.rs`, share the pattern.

How to verify: the accessibility node for `CONNECTING_ID` has no value and no live setting.

Fix: on `CONNECTING_ID`, set `.aria_value(CONNECTING_TEXT)` and
`.a11y_synthetic_children(|b| b.parent_node().set_live(Live::Polite))`, as `session_pane/trust_band.rs` and
`launcher/view/checkout.rs` set their live regions.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-transcript-and-header/f2` (finding), group `direct-agent-transcript-and-header`, findings log line 8
- `direct-agent-activity-and-spinner/c2` (finding, revised from candidate), group `direct-agent-activity-and-spinner`,
  findings log line 13

# Direct-agent Role::Label nodes omit aria_value and connecting status omits Live::Polite

Reviewed commit: a92aff981c0eae5ddd4bdd2aadca8099be0674b3

## TLDR

Screen-reader users on macOS (VoiceOver) and Linux (AT-SPI/Orca) hear nothing for command status labels (`exit unknown`,
`failed`, `running`, `cancelled`), the direct-agent activity line (`Ready`, `Sending`, `Working`, active tool,
`Waiting for your answer`, `Not connected`, `Setup failed`, `Ended`), its elapsed turn clock, and queued/sending prompt
status labels, because those `Role::Label` nodes set only `aria_label` and omit `aria_value`. In addition, the
connecting placeholder (`Role::Status`) omits `Live::Polite` and `aria_value`, so neither platform announces it when a
pane opens while connecting.

## Details

Bucket: `high` (borderline `high`/`other`: materially degrades direct-agent usability for screen-reader users on macOS
and Linux by silencing the pane's sole readiness/state indicator and newly added command status labels against
`R-R6TZG`, matching existing `Role::Label` missing-`aria_value` items in `high`; triage may lower to `other` if
screen-reader-only omissions on status labels are weighed lower than interactive control failures).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `stat_label`, `activity_line`, `direct-agent-turn-time`, `waiting_prompt`, and `Timing::label` omit `aria_value`, and `CONNECTING_ID` omits `Live::Polite`/`aria_value`

Combines two verified reviewer findings from sibling direct-agent groups:

- `direct-agent-transcript-and-header/f2` (finding, log line 8); location:
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:5302-5308,6150-6151,6930-6933` (commits `9f978bbfb55c` and
  `0d58dbb4bb9f`; at pinned tip `f7c380967876`: `5405-5411`, `6255-6258`, `7072-7075`).
- `direct-agent-activity-and-spinner/c2` (finding, revised from Turn 2 candidate at log line 13); location:
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:6230-6259,7581-7588` (commits `c64edbc0a047` and `a92aff981c0e`, tip
  `f7c380967876`).

- Reviewed commits: `9f978bbfb55c8e6f4f5c937f76f86ba6015912e6`, `0d58dbb4bb9fe55257f5b43a29bdb6d2639ddeb9`,
  `c64edbc0a04752cf49668a804a667d75f38ded5a`, and `a92aff981c0eae5ddd4bdd2aadca8099be0674b3` (all live at
  `f7c380967876199507cee652fc7ab56e9749c3ba`)
- Suggested bucket: `high` (borderline `high`/`other`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-P2FZ3` (`CONTRACT/direct-agents.md`,
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-F20D9` (`direct_agent/CONTRACT.md`), `R-0STE1`
  (`CONTRACT/direct-agents.md`) — these rules require the text to reach assistive technology rather than accepting the
  omission.
- Caveats: Source and AccessKit adapter analysis only; not executed against VoiceOver or Orca. Note that
  `direct-agent-turn-time` (`#5858`), `waiting_prompt`, `Timing::label`, and `CONNECTING_ID` (`#5248`) predate this
  range and were touched or relocated in `#5915`/`#5916`/`#5918`, while `stat_label` was introduced in `#5915` and
  `ACTIVITY_LINE_ID` became the sole readiness/pending-request indicator in `#5916` and was relocated/extended in
  `#5918`/`#5919`.

In `crates/gui/farhelm-gui/src/direct_agent/view.rs` (line numbers at `f7c380967876199507cee652fc7ab56e9749c3ba`):

1. `stat_label` (`view.rs:5405-5411`, introduced in `#5915` specifically to satisfy `R-R6TZG` for `exit unknown`,
   `failed`, `running`, `cancelled`), `ACTIVITY_LINE_ID` (`view.rs:6254-6259`, renamed/relocated from `TURN_HEADER_ID`
   in `#5918` and extended for `Sending`/dots in `#5919`), `direct-agent-turn-time` (`view.rs:6230-6237`, moved inside
   `activity_line` in `#5918`), `waiting_prompt` (`view.rs:7072-7075`, touched in `#5915`), and sibling `Timing::label`
   (`view.rs:5371-5400`) all build `div().id(...).role(Role::Label).aria_label(...)` with no `.aria_value(...)` and no
   id-bearing text child (`activity_line` and `waiting_prompt` also pass `.named_by_parent()` on their `HostSentence`).
2. GPUI's `Div::write_a11y_info` (`vendor/gpui-pre/src/elements/div.rs:3651-3683`) maps `.aria_label(...)` only to
   `node.set_label(...)` and `.aria_value(...)` only to `node.set_value(...)`. Plain string children have no element ID,
   so `vendor/gpui-pre/src/elements/text.rs:191-196` emits no `TextRun` child.
3. In AccessKit:
   - `accesskit_consumer-0.38.0/src/node.rs:727-729,823-839` sets `label_comes_from_value() == true` for `Role::Label`
     and returns `None` from `Node::value()` when `data().value()` is unset and there are no text runs.
   - Linux AT-SPI (`accesskit_atspi_common-0.19.1/src/node.rs:38-44,70`) implements `NodeWrapper::name()` via
     `if self.0.label_comes_from_value() { self.0.value() } else { self.0.label() }`, ignoring `aria_label` and exposing
     `name: ""`.
   - macOS VoiceOver (`accesskit_macos-0.26.3/src/node.rs:44,323-343,536-551`) maps `Role::Label` to
     `NSAccessibilityStaticTextRole` (`AXStaticText`), whose `accessibilityValue` returns `nil` when `node.value()` is
     `None` (the same platform constraint documented in `crates/gui/farhelm-gui/src/host_text.rs:495-499`,
     `settings/card.rs:112-122`, and `terminal/tunnels.rs:1000-1003,1087-1088`).
4. `CONNECTING_ID` (`view.rs:7581-7588`, relocated into `scroller` in `#5918`) sets `Role::Status` and
   `.aria_label(CONNECTING_TEXT)` without `.aria_value(...)` or `Live::Polite`. Because GPUI defaults `Live` to
   `Live::Off` (`accesskit_consumer-0.38.0/src/node.rs:889-893`), neither macOS
   (`accesskit_macos-0.26.3/src/event.rs:236,299`, requiring both `value().is_some()` and `live() != Live::Off`) nor
   Linux AT-SPI (`accesskit_atspi_common-0.19.1/src/adapter.rs:72-77`) emits a live announcement on arrival. (Note:
   pre-existing `Role::Status` nodes such as `ENDED_ID` and `terminal/chrome.rs:307` share the missing `Live::Polite`
   pattern.)

Existing tests (`a_commands_status_is_named_folded_and_open`, `a_request_waiting_between_turns_shows_in_the_header`,
`h.exposed(ACTIVITY_LINE_ID)`, `check_times`) assert only `node.label` and never `node.value` or live politeness.

How to verify: Inspect the accessibility frame in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` for `stat_label`,
`ACTIVITY_LINE_ID`, `direct-agent-turn-time`, `waiting_prompt`, and `CONNECTING_ID` and confirm `node.value` is `None`
(and `node.live` is `None` on `CONNECTING_ID`).

Fix: Set `.aria_value(...)` alongside `.aria_label(...)` on `stat_label`, `ACTIVITY_LINE_ID`, `direct-agent-turn-time`,
`waiting_prompt`, and `Timing::label` (keeping them non-live `Role::Label` so ticks do not spam announcements); on
`CONNECTING_ID`, set `.aria_value(CONNECTING_TEXT)` and
`.a11y_synthetic_children(|b| b.parent_node().set_live(Live::Polite))` (matching `session_pane/trust_band.rs:447-448`
and `launcher/view/checkout.rs:1027`), and assert `node.value` in the unit tests.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-transcript-and-header/f2` (finding), group `direct-agent-transcript-and-header`, findings log line 8
- `direct-agent-activity-and-spinner/c2` (finding, revised from candidate), group `direct-agent-activity-and-spinner`,
  findings log line 13

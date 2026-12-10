# Direct-agent permission ask bar's scrollable details box cannot be scrolled with the keyboard

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

When a directly integrated agent asks permission for a command or file diff longer than 12 lines, the scrollable details
box in the ask bar has no keyboard scroll stop, preventing keyboard-only users from reading past line 12 before deciding
whether to approve.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Ask bar's scrollable tool-call details box has no keyboard scroll stop (violates R-W4PPP, R-A06TZ, R-KNSJK)

Reviewer record `g20/f7` (finding); location: crates/gui/farhelm-gui/src/direct_agent/view.rs:2207-2214 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: high (material UX/accessibility
degradation: a keyboard-only user cannot read past line 12 of a command or diff in a permission request before approving
it) **Confidence**: confirmed **TLDR**: When an agent asks permission for a command or file diff longer than 12 lines,
the scrollable details box in the ask bar cannot be reached or scrolled with the keyboard, preventing keyboard-only
users from inspecting the full action before approving it. **Details**: In `DirectAgentView::ask_bar`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:2207-2214`), `ASK_DETAILS_ID` is rendered as a plain
`div().id(ASK_DETAILS_ID).max_h(self.metrics.line_height() * ASK_DETAIL_LINES).overflow_y_scroll().children(details)`
with no `ScrollHandle`, no `components::scroll_stop`, and no focusable children inside it. This violates:

- `CONTRACT/keyboard-focus.md` R-W4PPP ("Every scrollable region can be reached and scrolled by keyboard alone on every
  platform the desktop app ships on"),
- `CONTRACT/keyboard-focus.md` R-A06TZ ("A scrollable region whose content holds nothing focusable gets its own tab stop
  with an accessible name"),
- `crates/gui/farhelm-gui/src/components/CONTRACT.md` R-KNSJK ("A region with nothing focusable gets its named tab stop
  from the component layer's one scroll stop"), and undermines `CONTRACT/direct-agents.md` R-N40W8 (untruncated review
  of the command, path, or diff before approval) for keyboard users. **How to verify**: Inspect `view.rs:2207-2214`:
  `ASK_DETAILS_ID` uses `.overflow_y_scroll()` directly without `components::scroll_stop` or any `ScrollHandle`.
  **Fix**: Give `DirectAgentView` a `ScrollHandle` for the ask-bar details (reset when the request changes) and wrap
  `ASK_DETAILS_ID` with `components::scroll_stop` (giving it an accessible name such as "Permission details") so
  keyboard users can Tab to it and scroll it with arrows/PageUp/PageDown/Home/End. **possible_cover**: none
  **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f7` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 12

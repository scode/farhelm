# Direct-agent top link/tunnel notice overflows 44px transcript viewport into ask_bar and collides with strip and pill

Reviewed commit: 7a7add6c09ba55bd051fcbdec34817b4101175f0

## TLDR

When a long permission request shrinks a directly integrated agent's transcript area down to its 44-pixel floor (or
smaller on panes under 320 pixels), a link refusal banner or tunnel failure notice pinned to the top overflows behind
the transparent permission bar and collides with the bottom-right upload strip and new-lines button, hiding error text
and blocking pointer clicks on Dismiss.

## Details

Bucket: `high`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty: borderline between `high` and `other`. Kept in `high` under the unattended trailing-review rule
because at the 44 px minimum viewport a tunnel failure notice's Dismiss button can be visually covered by `strip` and
pointer-intercepted by `pill`, while overflowing danger text muddles the permission prompt; triage can lower it to
`other` if the simultaneous narrow/short + permission-prompt + tunnel-notice condition is judged rare.

### Direct-agent top link_message/tunnel_notice overlay overflows 44px transcript viewport into ask_bar and collides with upload strip and new-lines pill

Reviewer record `link-tunnel/f8` (finding, log line 15); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:4052`.

Reviewed commit: 7a7add6c09ba55bd051fcbdec34817b4101175f0 (cross-group interaction with acp-attach commit
bcc99b7af06ff2e0f8e49b996c5a109f224c36da) Suggested bucket: other Confidence: confirmed Proposed drop: none Possible
cover: none

TLDR: When a long permission request shrinks a directly integrated agent's transcript area down to its 44px minimum
height (or smaller on panes under 320px), a link refusal banner or tunnel failure notice pinned to the top of the
transcript overflows downward behind the transparent permission bar and collides with the bottom-right upload status
strip and new-lines button, obscuring error text and covering the tunnel notice's Dismiss button.

Details:

- Verified in response to interface neighbor `acp-attach`'s cross-group check on
  `bcc99b7af06ff2e0f8e49b996c5a109f224c36da` (`view.rs:4056`,
  `.when(reserve, |body| body.min_h(px(slash::MENU_MIN_ROOM)))`, where `MENU_MIN_ROOM = 44.` at
  `crates/gui/farhelm-gui/src/direct_agent/slash.rs:94`).
- In `crates/gui/farhelm-gui/src/direct_agent/view.rs:4052-4069`, the transcript `body` container has
  `.relative().flex_1().min_h_0().when(reserve, ...)` with NO `.overflow_hidden()` (only the outer `DirectAgentView`
  root at `view.rs:4043` clips overflow).
- Inside `body`, child order is:
  1. `link_message` (`view.rs:3787-3801`, line 4065):
     `.absolute().top(px(4.)).left(px(PANE_PADDING + 4.)).right(px(PANE_PADDING + 4.)).flex().flex_col().gap(px(4.))`,
     stacking `disclosure::message_line` (`crates/gui/farhelm-gui/src/terminal/disclosure.rs:243-253`,
     `px(6.) py(4.) max_h(54.) bg(palette.bg_2)`) above `tunnels::notice_line`
     (`crates/gui/farhelm-gui/src/terminal/tunnels.rs:936-976`,
     `occlude() px(10.) py(8.) border_1() bg(palette.danger_bg_dim)` with wrapping `HostSentence` lines and
     right-aligned `Dismiss` `Button`). Even a single-line `tunnel_notice` (~38-44px) at `top(4.)` reaches or exceeds
     44px; stacked with `link_message` (up to 54px) or wrapping to multiple lines it reaches ~70-110px+.
  2. `pill` (`view.rs:3870-3895`, line 4066): `.absolute().bottom(px(4.)).right(px(PANE_PADDING))` containing an
     interactive `Button` (`NEW_LINES_ID`).
  3. `strip` (`crates/gui/farhelm-gui/src/terminal/attachments.rs:308-328`, line 4067):
     `.absolute().right_0().bottom_0().max_w(relative(0.8)).bg(palette.bg_2)` (opaque background).
- Two concrete layout collisions result whenever a long permission request compresses `body` to 44px (or to 0px when
  pane height < 320px so `reserve` is false):
  1. **Overflow behind `ask_bar`**: Because `body` does not clip overflow and `ask_bar` (`view.rs:3050-3086`, inside
     `prompt_area` at line 4070) has no opaque `.bg(...)`, the bottom of `link_message`/`tunnel_notice` paints directly
     behind the permission request's title, scrolling details, and buttons, visually colliding with the permission text.
  2. **Overlap with `strip` and `pill` inside the 44px band**: Because `pill` and `strip` are painted after
     `link_message` at the bottom-right of `body`, at 44px height `strip` paints its opaque `bg_2` directly over the
     right 80% of `link_message`/`tunnel_notice` (covering refusal/error text and visually covering `tunnel_notice`'s
     right-aligned `Dismiss` button), and `pill` both visually covers and intercepts pointer clicks over `Dismiss`.
- Bucket note: Recorded in `other` (borderline `high` when a tunnel failure notice cannot be dismissed by pointer while
  `pill` sits over it, or when overflowing `danger_bg_dim` text muddles a permission prompt's legibility; not `highest`
  because permission buttons paint after `body` and link refusals have already blocked the click).
- How to verify: Render `DirectAgentView` at 320px height with a long permission request (`body` compressed to 44px), an
  active tunnel failure notice (or refusal + tunnel notice), and either an active upload strip or unread lines pill;
  inspect bounds of `terminal-tunnel-notice`, `terminal-tunnel-notice-dismiss`, `terminal-attachment-status`,
  `direct-agent-new-lines`, and `direct-agent-ask`.
- Fix: Add `.overflow_hidden()` to `body` (or give `prompt_area`/`ask_bar` an opaque `TERMINAL.background` and move/cap
  the link-message/tunnel-notice stack out of the 44px transcript viewport when compressed, or place `tunnel_notice` in
  non-overlapping flex flow / above `strip` and `pill`).

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `link-tunnel/f8` (finding), group `link-tunnel`, findings log line 15

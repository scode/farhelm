# Multi-line attachment failure strip overflows upward out of 44px transcript viewport over turn_header

Reviewed commit: bcc99b7af06ff2e0f8e49b996c5a109f224c36da

## TLDR

When a long permission request shrinks a directly integrated agent's transcript area to 44 pixels (or less on very short
panes), a wrapped or multi-line upload failure strip grows upward over the session's turn header; adding clipping to the
transcript container alone would instead hide top upload failure lines.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Multi-line attachment strip overflows upward out of 44px transcript viewport over turn_header (and would clip if body is overflow_hidden)

Reviewer record `acp-attach/f4` (finding, log line 9); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:4051-4069`.

Reviewed commit: bcc99b7af06ff2e0f8e49b996c5a109f224c36da Suggested bucket: other (UI overlay overlap/clipping on
narrow/short panes when a permission request is open alongside upload failures; no data loss or security impact)
Confidence: confirmed Proposed drop: none Possible cover: none (distinct from link-tunnel/f8: link-tunnel/f8 covers the
top-pinned link_message/tunnel_notice overflowing downward into ask_bar and colliding with strip/pill; this finding
covers the bottom-pinned attachments::strip growing upward out of the 44px body over turn_header/banner — and warns that
fixing link-tunnel/f8 solely with overflow_hidden on body would silently clip upload failures in strip, violating
R-EDBS2) TLDR: When a permission request shrinks the transcript area to its 44-pixel floor (or less on very short
panes), a wrapped or multi-line upload failure strip grows upward out of the transcript area and covers the session's
turn header; conversely, clipping the transcript area alone would hide the top upload failure lines. Details: Confirmed
by source analysis at tip fca597bcf592c2bdb32b49cc7ac4c7c090312381 (commit bcc99b7af06ff2e0f8e49b996c5a109f224c36da).

In crates/gui/farhelm-gui/src/terminal/attachments.rs:

- strip() (lines 291-329) draws STRIP_ID as
  .absolute().right_0().bottom_0().max_w(relative(0.8)).px(px(10.)).py(px(2.)).flex().flex_col().bg(theme::color(palette.bg_2)).text_size(theme::metrics::TEXT_SM)
  with no max_h or scroll container.
- bcc99b7af added refuse_preserving_failures() (lines 684-692), which preserves prior upload failure lines and appends
  the disconnected/inert refusal line, producing stacked multi-line strips.

In crates/gui/farhelm-gui/src/direct_agent/view.rs:

- body (lines 4051-4069) holds transcript, link_message, pill, and strip with
  .relative().flex_1().min_h_0().when(reserve, |body| body.min_h(px(slash::MENU_MIN_ROOM))) (MENU_MIN_ROOM = 44 px), and
  has no .overflow_hidden().
- self.turn_header(cx) (line 4050) and banner (line 4049) paint before body.
- When a long permission request is open (up to 12 lines in ASK_DETAILS_ID), body shrinks down to 44 px (or down to 0 px
  when height < ASK_CONTROLS = 320 px and reserve becomes false at view.rs:3207).

Concrete trigger route:

1. Open a direct-agent session at narrow width (320 px, where strip max_w(0.8) = 256 px and inner text width = 236 px).
2. Trigger an upload failure or directory rejection (e.g., "src is a directory — this version attaches files only, so
   nothing was uploaded", 76 chars -> wraps to 3 lines, ~50-55 px tall) or a preserved failure + disconnected refusal
   via refuse_preserving_failures (~85-100+ px tall).
3. While a long permission request shrinks body to 44 px (or < 44 px when reserve is false), strip grows upward past
   body's top edge and paints its opaque bg_2 background directly over turn_header (and banner).
4. Note on interaction with link-tunnel/f8: a_refused_drop_and_an_unsent_prompt_stay_visible_as_the_last_upload_finishes
   (tests.rs:1120) only exercised a 1-line busy strip ("Attaching Cargo.toml…", ~21 px <= 44 px), missing
   wrapped/multi-line strips. Simply adding .overflow_hidden() to body to fix link-tunnel/f8 would clip the top lines of
   strip (the busy line and oldest preserved upload failure), breaking R-EDBS2 ("Upload failures must be visible").

Verification: Add a real-text-system layout test at 320x460 with a long ask_bar and a directory/upload failure (plus
refuse_preserving_failures) and assert strip stays within body without intersecting turn_header or clipping its failure
text. Fix: Either move attachment failure notices out of the 44 px transcript overlay into the bounded/scrollable prompt
warning area (or give strip a bounded max_h matching body with a scroll region/overflow handling) alongside fixing body
clipping for link-tunnel/f8.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-attach/f4` (finding), group `acp-attach`, findings log line 9

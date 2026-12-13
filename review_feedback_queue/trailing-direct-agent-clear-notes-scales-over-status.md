# Direct-agent clear_notes() scales with terminal text size inside unclipped prompt_area

Reviewed commit: bcc99b7af06ff2e0f8e49b996c5a109f224c36da

## TLDR

At a narrow window size with large terminal text, running `/clear` while a permission request is pending can push the
prompt editor across the status line and off the bottom of the pane because the `/clear` notices still grow with
terminal text size.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### clear_notes() scales with terminal text size inside unclipped prompt_area, pushing the editor over status_line and off-pane at narrow width

Reviewer record `acp-attach/f3` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3400-3417`.

Reviewed commit: bcc99b7af06ff2e0f8e49b996c5a109f224c36da Suggested bucket: other (moderate rare UI layout failure
requiring narrow pane + large terminal text size + /clear note while an ask bar is open; no data loss or security
impact) Confidence: confirmed Proposed drop: none Possible cover: none TLDR: At a narrow window size with large terminal
text, running /clear while a permission request is waiting can push the prompt editor across the status line and off the
bottom of the pane, because the /clear notices still grow with the terminal text size unlike the other pinned warnings.
Details: Confirmed by source analysis at tip fca597bcf592c2bdb32b49cc7ac4c7c090312381 (layout change introduced in
bcc99b7af06ff2e0f8e49b996c5a109f224c36da).

In bcc99b7af:

- prompt_warnings() (crates/gui/farhelm-gui/src/direct_agent/view.rs:3511-3515) and ASK_KEYS_ID (view.rs:3078-3081) were
  pinned to compact fixed typography (.text_size(theme::metrics::TEXT_MD).line_height(px(17.))) citing R-7V91N ("growing
  both with terminal text would crowd out the editor at the narrowest width").
- prompt_area (view.rs:3961-3978) was changed from .flex_none() to .min_h_0() (with no .overflow_hidden()) holding
  ask_bar, warnings, clear_notes(), and composer, while body gained .when(reserve, |body|
  body.min_h(px(slash::MENU_MIN_ROOM))) (44 px, view.rs:4056) and fit_composer (view.rs:3201-3228) budgeted
  ASK_CONTROLS = 320 px (view.rs:403) without accounting for clear_notes().
- However, clear_notes() (view.rs:3400-3417) is .flex_none() inside prompt_area and sets no .text_size or .line_height,
  so it inherits VIEW_ID's self.metrics.font_size() and self.metrics.line_height() (view.rs:4047-4048) — up to
  TextSize::MAX (28 pt, line_height ~36 px), contrary to R-7V91N (CONTRACT/terminal-core.md:86).

Concrete trigger route:

1. Open a direct-agent session at MIN_WINDOW_SIZE (720x560, pane ~320x460) and step terminal text size to 28 pt
   (TextSize::MAX).
2. With a permission request pending (ask_bar open; reserve = true because 460 >= 320), run /clear (explicitly supported
   while a permission request is pending per R-QHC43 and R-51AQN).
3. DISCARD_ID ("Discarded N prompts and M attachments here. /clear discards waiting prompts at the agent on receipt.",
   ~99 chars, view.rs:2101-2105) is neither clamped nor sized to TEXT_MD; at 28 pt monospace (~18 chars per 304 px line)
   it wraps to ~6 lines (~216 px).
4. Non-shrinkable heights sum to ~513-608 px (turn_header ~36 + body min_h 44 + ask_bar min ~139 + DISCARD_ID ~216 +
   optional warnings up to 68 + composer ~42-69 + status_line ~36) inside a 460 px pane. Because prompt_area has
   .min_h_0() without .overflow_hidden(), Taffy shrinks prompt_area above status_line and composer overflows out of
   prompt_area, painting over status_line and clipping off the bottom of VIEW_ID (overflow_hidden).

Verification: Extend a_refused_drop_and_an_unsent_prompt_stay_visible_as_the_last_upload_finishes (or add a test with
real text system at 320x460 and TextSize::MAX) that dispatches /clear with a pending permission request and asserts
composer and status_line stay inside VIEW_ID and non-overlapping. Fix: Style clear_notes() with fixed
.text_size(theme::metrics::TEXT_MD).line_height(px(17.)) (matching prompt_warnings() and R-7V91N), apply a bounded
height/line_clamp where appropriate (while keeping full accessible names), and include clear_notes() in fit_composer's
height budget.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-attach/f3` (finding), group `acp-attach`, findings log line 8

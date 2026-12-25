# On Linux, wrapped Hebrew or Arabic text is out of order in approvals and mostly missing elsewhere

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On Linux, the app can't wrap Hebrew or Arabic text properly. In many places outside approval cards, a long line in those
scripts shows about one character and hides the rest: notices, session titles, launch progress, and the dialog that asks
whether an agent may add a host. On an approval card all of the text is visible, but its wrapped lines stand in reverse
order, so the user has to read it from the bottom up.

## Details

Bucket: `high`. It was `highest` while an approval card hid text the user was asked to allow. That part is fixed; what
is left is a display problem. No Linux build of the app is released yet (`scripts/install.sh`), and the maintainer
decided on 2026-12-24 that proper right-to-left wrapping comes before a Linux release (triage outcome
`approval-hides-right-to-left-prompt.md`, plan `approvals-show-hidden-text`).

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-1/f2`. The plan above reproduced the wrapping fault with the Linux text
system; the places listed below are from source.

- `host_text::element` draws a value alone with no isolate, so its first strong letter sets the direction of the whole
  line (leading digits and punctuation do not count).
- For a right-to-left line cosmic-text 0.19.0 emits glyphs from the right edge with x falling.
  `vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs` keeps that order and nothing in the vendored GPUI corrects it.
- `compute_wrap_boundaries` (`vendor/gpui/src/text_system/line_layout.rs`) assumes x grows. On a line wider than its box
  it sets one boundary at the second glyph; every later width is negative, so it sets no more. (An overflow of only a
  character or two sets none, and the line just runs past the edge.)
- `paint_line` (`vendor/gpui/src/text_system/line.rs`) then draws one glyph past the right edge and every glyph after
  the second to the left of the box.

Where text is still lost: wherever a bare `host_text::element` wraps. The one that matters most is the Add host dialog
for an agent's request (`approvals/host_add.rs`, "From session" and "Alias to add"), since the user approves something
there. Others are the session summary's title (`session_list/summary.rs`), notice text (`notices_bell.rs`), the host
name of a waiting request (`approvals/region.rs`, `waiting_header`), a blocked agent's reason and a failed cleanup's
(`rail_notices.rs`), a failed deletion's reason (`session_list/attention.rs`), a setup step's explanation
(`hosts/setup.rs`) and launch progress (`launcher/pill.rs`). Single-line truncated labels do not wrap and are not
affected.

Where the order is wrong: the wrapping values of an approval card, which are drawn inside an isolate
(`approvals/card.rs`, `wrapping` and `prose`). The isolate keeps every glyph inside the box, but the wrapped lines of a
right-to-left text then stand in reverse order. R-V21EK accepts that until the app ships for Linux. A directly
integrated agent's surface draws its text in a left-to-right isolate too (R-67S0N), where a sentence that mixes Hebrew
and file names also shows its parts in the wrong order on one line. A card's prose avoids that by going by its first
letter (`HostSentence::by_first_letter`).

Fix: wrap and paint in text order in the vendored GPUI, for x positions that fall. Then the sentence in R-V21EK that
accepts the reversed lines goes, and `a_wrapped_right_to_left_value_stays_inside_its_box` in `host_text.rs` loses its
premise that a value without the isolate leaves its box.

`right-to-left-paragraph-lines-reversed.md` is about the same reversal in transcripts and dialogs. One fix in GPUI's
wrapping would settle both.

macOS was not checked: GPUI's own test for wrapping right-to-left text uses glyphs with x growing, which fits CoreText,
but nobody has looked at it on a Mac.

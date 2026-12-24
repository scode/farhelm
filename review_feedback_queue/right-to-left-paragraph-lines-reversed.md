# Hebrew or Arabic text that wraps in a transcript or dialog shows its lines in reverse order

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent replies in Hebrew or Arabic and a paragraph takes more than one line, the first line shows the end of the
paragraph and the last line shows its beginning. The same happens to such text in dialogs.

## Details

Bucket: `high`. A reply of several lines in these languages is hard to read; copying it is the workaround.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-1/l4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/host_text.rs:909`.

A HostSentence draws each host value inside a left-to-right isolate (`host_text.rs:933-937`), so the shaper returns the
whole value on one line in drawing order, its last words leftmost (cosmic-text 0.19.0 `src/shape.rs:136-140`, 1091-1093,
1514, 2910-2980). GPUI wraps by cutting that one line at widths, walking glyphs from the left
(`compute_wrap_boundaries`, `vendor/gpui/src/text_system/line_layout.rs:373-466`), and `paint_line` stacks the pieces
top to bottom. The Unicode rules break lines in text order and then reorder each line. GPUI's comment there calls its
handling a workaround for 'the lack of complete UAX #9 support'; it covers where a break may fall, not which piece comes
first, and its `test_wrap_right_to_left_text` (`line_layout.rs:1222`) expects the visual cut. Text that switches
direction is reversed within each right-to-left run.

Route: the transcript builds prose, prompts and tool titles as HostSentences (`direct_agent/view.rs`, sentence) and
draws them in cells that wrap (row, `view.rs:6784-6789` and 6871-6879). So opening a cut row shows all its text, but
with its lines reversed if it wraps. Dialog and question lines that name a host value use the same element.

A host value drawn alone, outside a HostSentence, fails differently on Linux: most of it is drawn outside its box. The
shared cause is that GPUI wraps after reordering.

Tests: `a_sentence_wraps_between_words_not_at_its_parts` uses text whose order is left to right for its line checks, and
`check_isolation` shapes on one line; no test found checks the line order of wrapped right-to-left text.

Verify: lay out a two-line Hebrew sentence and compare the text index of the first glyph on each line. Fix: break in
text order and shape each line by itself.

Confidence: confirmed from source on Linux, not observed running; likely on macOS, unverified premise: CoreText returns
runs and glyphs left to right.

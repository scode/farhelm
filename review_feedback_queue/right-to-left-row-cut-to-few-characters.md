# A closed Hebrew or Arabic transcript row that is slightly too long shows only a few characters

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a directly integrated agent's transcript, a closed row whose text is right-to-left and just too wide for the pane
shows only its first few characters and an ellipsis, leaving most of the row empty. The less it overflows, the less is
shown. Opening the row shows the text.

## Details

Bucket: `other`. A display defect with the full text one click away.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-1/l3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-Z6HX9 allows a row cut at the pane's edge but does not describe a cut far short of it.

Location: `crates/gui/farhelm-gui/src/host_text.rs:763`.

`HostSentence::folded_title` starts its cut at `line.index_for_x`(room) (`host_text.rs:771`) and keeps text[..end]; the
loop only shortens that. `index_for_x` (`vendor/gpui/src/text_system/line_layout.rs:250-263`) walks the glyph list from
its end and returns the text index of the first glyph at or left of x.

Shaper order, Linux: `folded_title` draws every host value inside a left-to-right isolate (`host_text.rs:933-937`) after
app words that are English or absent, so the paragraph's base direction is left-to-right (cosmic-text 0.19.0
`src/shape.rs:1348-1353` takes it from `unicode_bidi`, which skips isolate contents when choosing it). For that base,
`shape.rs` shapes a right-to-left span with a RightToLeft buffer (136-140), whose output is in drawing order, reverses
the span's words (1091-1093), reorders spans (reorder, 1514), and emits glyphs with x growing (2910-2980).
`vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs` copies that list in order with index = glyph.start. GPUI does not
reorder it. So glyph order is drawing order and the text index falls as x grows inside right-to-left text: the glyph
near the right edge is one of the run's first characters, and the kept prefix ends there. That is what
`direct_agent/columns.rs:57` says.

Limit of that statement: with a right-to-left base cosmic-text emits glyphs from the right edge with x falling (2774,
2913-2914, 2988), so 'drawing order' would not hold. No HostSentence reaches that case, because its host values are
isolated.

macOS: `gpui_platform_apple` 0.3.0 `src/text_system.rs:664-708` copies CoreText's runs and glyphs in CoreText's order.
CoreText is closed source, so its order was not established from source.

How much is lost: the right-to-left run that crosses the edge loses nearly all of its visible part; text before that run
is kept. A line wholly in Hebrew or Arabic therefore keeps only a few characters.

Route 1: `DirectAgentView::row` uses `folded_title` for a non-indented row whose drawer is closed
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:6755`, 6774-6783): a thought's first line after 'thinking: ' and a
tool call's title. A thought's first line is agent prose, so a user working in Hebrew or Arabic can meet this without
any unusual name.

Route 2: a waiting prompt that is a single voice recording (`view.rs:8663`), which has no drawer. Its host text is the
recording file's name, so right-to-left text there was not established.

Opening the row shows the whole title (route 1), copying the closed row gives the whole line (R-Z6HX9), and the
accessible name is whole.

Tests: `a_shortened_title_is_a_label_only_when_no_parent_names_it` (`host_text.rs:3020`) uses English text; no
folded-title test with right-to-left text was found. Verify: shape a Hebrew title slightly wider than the room and
compare the kept prefix with the longest one that fits. Fix: search for the longest prefix whose shaped width with the
ellipsis fits.

Confidence: confirmed from source on Linux (not observed running); likely on macOS, unverified premise: CoreText returns
runs and glyphs left to right.

Possible cover: R-Z6HX9 allows a row cut at the pane's edge but does not describe a cut far short of it.

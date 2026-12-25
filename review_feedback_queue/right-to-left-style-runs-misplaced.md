# Colors and underlines land on the wrong words in styled Hebrew or Arabic text

Reviewed commit: 3f43f94222623e3d1026027cdf622e72550ca6da

## TLDR

When part of a Hebrew or Arabic text has its own color or underline, such as a link inside a sentence, the wrong words
can be colored. The whole stretch takes the color of its last part, so a link in the middle looks like plain text, and a
link at the end colors the words before it too. An underline can be missing or cover too much.

## Details

Bucket: `other`. The text itself is right and readable; only its styling is misplaced.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source reading only;
not reproduced.

Coverage check when recorded: not covered.

- The order of wrapped lines is fixed (R-V21EK). PR 8 of the plan that did it,
  `plans/queue/terminal-scrolls-and-draws.md`, says that the colors and underlines of a styled part inside right-to-left
  text can still be wrong, "as today; that is not part of this".
- `right-to-left-row-cut-to-few-characters.md` is about text that is cut off, and
  `approval-hides-right-to-left-prompt.md` about the order of a sentence's parts within one row.
- No TODO.md, BUGS.md or `TRIAGE_OUTCOMES.md` entry covers it.

Location: `vendor/gpui/src/text_system/line.rs:642` (`paint_line`) and `:878` (`paint_line_background`)

`paint_line` visits the glyphs in drawing order and takes the next style run whenever a glyph's text index reaches the
end of the current one. It only moves forward. In right-to-left text the first glyph drawn has the highest text index,
so the loop skips at once to the last style run of that stretch. All later glyphs have lower indexes, so
`glyph.index >= run_end` stays false and they keep that run's color. Underlines and strikethrough start and end in the
same block. `paint_line_background` has the same loop for background colors.

It needs a style change within one unbroken right-to-left stretch. Host values are normally drawn inside a left-to-right
isolate (`crates/gui/farhelm-gui/src/host_text.rs`), so Latin code or a file name between Hebrew words splits the text
into stretches that are drawn in text order, and each of those starts with the right style.

Places in Farhelm that style part of a text this way: link labels and inline code in a directly integrated agent's prose
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:6737`), the underline of a link (`HostSentence::drawing`), and matched
letters in the quick switcher (`host_text::marked`). Bold and italic come from the font chosen while shaping, so they
should not be affected.

What the rules say: no rule was found that describes this.

Verify: in the tests of `line.rs`, use `make_shaped_line` with descending glyph indexes, as
`test_split_at_descending_glyph_indices` does, and three decoration runs with different colors, the middle one
underlined. Paint it and compare each glyph's color and the underline's extent with the run that holds its index. By
reading, every glyph gets the last run's color and there is no underline.

Fix: find the style run by the glyph's text index instead of only moving forward, and end an underline, strikethrough or
background whenever the run changes in drawing order. Text whose glyphs follow the text can keep today's path;
`ShapedGlyphs` already records that order. A styled part can then be drawn as more than one piece, which callers of the
underline callback must accept. It is a change to vendored GPUI and needs its patch file (`vendor/README.md`). Best done
after PR 8 of the plan.

Confidence: confirmed from source for glyphs in that order, which is how the Linux shaper returns right-to-left text.
Not confirmed: that the Mac's text system returns them the same way. Not seen on a screen.

Possible cover: none found. The plan's sentence quoted above leaves the problem out of its scope and doesn't accept it.

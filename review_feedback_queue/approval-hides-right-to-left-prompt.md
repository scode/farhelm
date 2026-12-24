# On Linux, an approval card hides almost all of a long Hebrew or Arabic prompt it asks the user to allow

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent asks to start a session with a long prompt in Hebrew or Arabic, the approval card on Linux shows about one
character of each long line and hides the rest. Scrolling cannot bring it back. The user is asked to approve text they
cannot read. Other long names and messages in those scripts break the same way.

## Details

Bucket: `highest`. The user consents to text the card hides, and the requesting agent chooses that text. The route is
confirmed from source on Linux. Uncertain: whether macOS is affected, and how much weight it carries while no Linux
build of the app is released (`scripts/install.sh`); it is `high` if counted as display only.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-V21EK describes the direction isolation but accepts no loss.

Location: `crates/gui/farhelm-gui/src/host_text.rs:262`.

- element() (`host_text.rs:262-264`) draws a value alone with no isolate, so its first strong letter sets the direction
  of the whole line (leading digits and punctuation do not count).
- For a right-to-left line cosmic-text 0.19.0 emits glyphs from the right edge with x falling (`src/shape.rs:2774`,
  2913-2914, 2988). `vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs` keeps that order and nothing in the vendored
  GPUI corrects it.
- `compute_wrap_boundaries` (`vendor/gpui/src/text_system/line_layout.rs:373-466`) assumes x grows. On a line wider than
  its box it sets one boundary at the second glyph; every later width is negative, so it sets no more. (An overflow of
  only a character or two sets none, and the line just runs past the edge.)
- `paint_line` (`vendor/gpui/src/text_system/line.rs`, the wraps.peek() branch and the anchor arithmetic) draws glyph
  one past the right edge and every glyph after the second at a negative offset from the box's left edge.

Both the wrap and the paint path are used by every wrapping text element (`elements/text.rs`, `shape_text` with
`wrap_width`).

Route: `approvals/card.rs:668-672` draws each line of 'initial prompt', 'command', 'resume command' and 'wrapper prefix'
with `host_text::element` inside a ScrollBox. That box scrolls vertically only (`components/scroll_box.rs:160`), and
GPUI's overflow mask then clips both axes (`vendor/gpui/src/style.rs:648-683`), so the misplaced text is hidden. The
text comes from the requesting agent (`approvals/model.rs` boxed facts), so whether it is shown should not depend on its
first letter.

Other wrapping users of element(): card names, titles and refusals (`card.rs:140`, 448), the session summary's title
(`session_list/summary.rs:399`), notice text (`notices_bell.rs:765`), a failed deletion's reason
(`session_list/attention.rs:1066`), launch progress (`launcher/pill.rs:256`). Single-line truncated labels do not wrap
and are not affected.

Contradicts R-2Q33Z ('render the full message escaped in a scrollable multiline block'), R-NXJE0 (a box 'that keeps all
of their text') and, for commands, R-PQBQ7.

Tests: `an_approvals_complete_initial_prompt_is_keyboard_scrollable` is the rule's GUI test and uses English filler text
drawn outside the approval card; no wrapping test with right-to-left text was found in the GUI crate. GPUI's
`test_wrap_right_to_left_text` builds glyphs with x growing, which is not what the Linux shaper returns for a
right-to-left line.

Verify: lay out a long Hebrew line with the Linux text system at a narrow width and check that every glyph falls inside
the box. Fix: wrap in text order in the vendored GPUI. Isolating the value in element() would stop the hiding but leaves
wrapped right-to-left text with its lines in reverse order.

Confidence: confirmed from source on Linux, not observed running. macOS was not established: CoreText's glyph order is
not in the source.

No check that withholds Allow for unreadable text was found in `approvals/card.rs`; the rest of the answer path was not
searched for one. No Linux build of the app is released yet (`scripts/install.sh`), so released users meet this only if
macOS is affected too.

Possible cover: R-V21EK describes the direction isolation but accepts no loss.

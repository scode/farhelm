# Pasting into a prompt can panic when an added caret falls inside a multiline selection

Reviewed commit: 9cace0a08e98a78c996992e9d5dabdcb766d206b

## TLDR

The desktop can quit during an ordinary paste in a launcher or template prompt with multiple cursors.

## Details

Review composer-5/l2 at 9cace0a08e98a78c996992e9d5dabdcb766d206b

At range end crates/gui/farhelm-gui/src/components/text_input.rs:2216-2245 sorts selections without merging, then slices
before[offset..range.start] with offset equal to the previous end. This runs even for plain text before the fallback
at 2252. In pinned gpui-base 1.1.0 input/base/state.rs:260-270,6446-6454 the multiline add-cursor actions are bound.
Lines 2899-2934 exclude duplicate cursor points only. Moving a new cursor vertically from the end of a selection
spanning several rows can put it strictly inside that selection. cursor.rs:183-185 appends unchanged and
state.rs:4393-4404 returns both. The next start is then smaller than offset, an invalid Rust slice. Compare Kit paste at
state.rs:3817-3819 and cursor.rs:205-235. Merge overlapping and touching ranges while retaining the primary before
computing distribution and slicing. Synthesis verified the production control, independently of Kit’s code-editor tests.
In crates/gui/farhelm-gui/src, launcher/view.rs:1063 and templates/editor.rs:1728-1729 use
components/text_input.rs:825-832,2764-2780, a Textarea with a synchronous paste hook. bootstrap.rs:98 initializes Kit.
gpui-base input/textarea/mod.rs:10 and input/base/kind.rs:448-449 select TextareaMode with MULTI_LINE true.
state.rs:965-966,6337,6446-6454 install the Input action handlers for this mode. base/movement.rs:107-148 maps the caret
vertically by displayed row. gpui-component input/input.rs:1033-1040 invokes the hook in capture before Kit can merge
ranges. This concerns synchronous text pastes. The existing multiple-selection test at
components/tests/text_input.rs:1232 supplies disjoint ranges via a setter that already merges them.

Suggested bucket: high, rare desktop crash interrupting unrelated work. No demonstrated permanent loss of saved work.
Confidence: confirmed by source, no execution.

Possible coverage: none

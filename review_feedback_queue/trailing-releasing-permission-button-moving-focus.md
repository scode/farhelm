# Releasing a permission button after moving focus to Sessions can pull focus back into the answer form

Reviewed commit: 0ec8074ade65f841690a704fa9b8da1d20a8a877

## TLDR

If you move to Sessions with the keyboard while holding a permission button down, releasing it can send your next
keystrokes back into the form.

## Details

Review agent-5/l8 at 0ec8074ade65f841690a704fa9b8da1d20a8a877

Closing the lead because the click path survives an intervening focus change. Under crates/gui/farhelm-gui/src/,
direct_agent/view.rs:5473-5480 saves the engaged answer and position on press. The same drawing checks at 5495-5514 and
readiness checks at 5582-5591,5605-5611 allow an uncovered form after focus moves to the sidebar (main_view.rs:287-294,
corrected here because :303 is the reverse direction). With the pointer stationary over the option,
vendor/gpui/src/elements/div.rs:3275-3308 still delivers the click and components/mod.rs:559-568 filters prevented mouse
ups. direct_agent/view.rs:5544-5548 requests focus return based on engagement at press.
direct_agent/view/question_dock.rs:786-812 and the fallback at direct_agent/view.rs:7899-7911 take a fresh focus mark at
release, so focus.rs:980-988 cannot see the intervening move. This conflicts with CONTRACT/direct-agents.md:602-604
R-N40W8. Check the press, keyboard focus move and release sequence with Sessions already visible. Carry the press-time
focus mark through the click and guard both restore paths against a later move.

Suggested bucket: other, a narrow interaction that misdirects focus. Confidence: likely, assumes the option stays
hovered and mounted across the sidebar shortcut. Source analysis only. Synthesis qualification:
CONTRACT/keyboard-focus.md:330-335 applies to later results, so that general rule alone would not establish a bug. The
slash menu explicitly treats release as the new action (direct_agent/view.rs:6382-6383). I retain this narrower finding
because the permission-specific return promise at CONTRACT/direct-agents.md:602-604 forbids moving back after the user
moved on and the remembered field predates the move. If that promise is intended only for acknowledgement, the dispatch
itself already precedes acknowledgement. This is separate from accepting a withdrawn request (c4).

Possible coverage: none.

Possible overlap with CONTRACT/direct-agents.md — R-N40W8: The ask bar. The user moved focus after press but before
release. Whether the permission return rule also binds the click itself is unsettled.

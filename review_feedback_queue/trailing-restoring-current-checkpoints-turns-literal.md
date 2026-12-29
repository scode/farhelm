# Restoring current checkpoints turns literal tool output into a false missing-parts warning

Reviewed commit: eb504f00028141d71daba9ffbada30c5f3361bb6

## TLDR

After a supervisor restart, a tool's actual final line can disappear and the chat can claim the output was partial.

## Details

Review chat-4/l2 at eb504f00028141d71daba9ffbada30c5f3361bb6

Static trace in crates/farhelm-supervisor/src/direct_agent/ from acp.rs:7133-7155 through checkpoint.rs:440,753,911-914.
Even format 13 runs the legacy count migration on every ordinary body without totals or omissions.
transcript.rs:1065-1093 removes or rewrites a final text part matching the historical marker. The exact string in
only_a_restore_recognizes_the_old_part_count is preserved live but that test checks restore only under format 2. The
introducing writer used format 10. Limit this ambiguous migration to versions that could write that marker, and check
current-format round trips. Unlike CUT_DIFF_TEXT, R-PS4ZX only calls for interpreting older builds' counts. The GUI at
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2922-2982 labels the changed body partial.

Suggested bucket: other, rare display and replay error in bounded history. Confidence: confirmed by source.

Possible coverage: R-PS4ZX, R-F20D9

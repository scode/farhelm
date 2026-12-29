# Template effort removal and preset choices can erase typed custom effort on return from approval

Reviewed commit: ea7d7137a229989ba97119ce363fbb1a601b6267

## TLDR

After switching a template from a custom agent to a built-in agent, returning from an approval can leave Enter on a
control that silently erases the effort text the user typed.

## Details

Review launch-12/l5 at ea7d7137a229989ba97119ce363fbb1a601b6267

Source only. Under crates/gui/farhelm-gui/src/templates/, editor/rows.rs:347–368 renders a free-form effort for custom
agents and retains the literal beside a picker after an agent switch (464–465). editor.rs:875–896 drops the input entity
on that switch. removal_discards at 487–505 then returns false before checking the changed effort. The row still exists
(fields.rs:129), so its remove button (editor/rows.rs:274–282) remains eligible for focus return and Enter erases the
literal (fields.rs:180). Preset choices replace it too (editor/rows.rs:360–363) but the discard check at 492–497 covers
only permissions. R-XY93X and R-EN4P4 require skipping these controls. Verify by tracing a new non-preset literal
through the switch and approval return with focus on remove. Track edited effort independently of the mounted input and
mark both removal and replacing options, retaining the neutral Name fallback.

Suggested bucket: other, unusual interaction losing short form text. Confidence: confirmed by source.

Possible coverage: none.

Synthesis confirms the replacement path with templates/editor_tests.rs:1364–1425. That test initializes a saved literal
and verifies replacing it, so it cannot detect lost focus protection for newly typed text after a switch. The new model
and flags tests do not exercise that unmount.

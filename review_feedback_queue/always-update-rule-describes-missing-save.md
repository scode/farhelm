# R-4NQ49 describes an optimistic save with rollback that Always update does not have

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The product spec describes a way of saving the automatic-update choice that the app does not have, so a maintainer or
agent following it would build or test the wrong thing. What the user sees is otherwise as the neighboring rules say; no
user-visible failure is established.

## Details

Bucket: `other`. Spec wording only; no harm to users was shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-4/l1`. Source and contract analysis only, unless the text says
otherwise.

Location: `CONTRACT/hosts-ui.md:785`.

`CONTRACT/hosts-ui.md:785` (R-4NQ49) says Always update 'turns that preference on using Settings' optimistic save,
newest-choice rollback and corrective read'. `crates/gui/farhelm-gui/src/hosts/status.rs:549-574` (`save_auto_update`)
sends one PUT under `OpKey::preferences` and only records a failed save; `auto_updates_on` (`status.rs:506-515`) reads
only the pushed row. Settings' switch has no optimistic copy either: `crates/gui/farhelm-gui/src/settings.rs:34`
('Nothing is optimistic') and `settings/choices.rs:576` ('There is no optimistic copy').
`crates/farhelm-helm/src/ui_channel/CONTRACT.md` R-898GY allows optimistic values only for the sidebar width and the
terminal text size, so the product part and the module spec disagree about this code. Verify by reading those lines.
Fix: reword R-4NQ49 to say it saves the preference as the Settings switch does, with a failed save reported per R-Q69SB.

Confidence: confirmed from source.

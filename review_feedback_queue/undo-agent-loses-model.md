# Undoing an agent switch loses the model text that was waiting for an agent

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Undoing an agent switch loses the model text that was waiting for an agent

## Details

### Source from `launcher/l2`

Change under review: 5bcc2d181ceada540a9257b67b9ded8338041bc2

Location: `crates/gui/farhelm-gui/src/launcher/view/escalation.rs:191`

Source inspection only. Paths under crates/gui/farhelm-gui/src/. With explicit Guarded and no agent
(launcher/escalation_tests.rs:77–102), leave a custom ID pending for want of an agent, then select OpenCode.
launcher/view/choices.rs:129–134 retries it after the switch. The old LaunchDraft contains no such pending text, which
belongs to launcher/view/model_field.rs:132–140. launcher/view/escalation.rs:93–103 keeps no editor snapshot and 183–193
drops the text unconditionally. Undo restores neither the ID nor its launch block despite R-VBMRS and R-2456G. Preserve
the pre-switch unresolved text and its reason separately from edits made after switching. Check Undo against the field
and reason as well as the draft.

Suggested bucket: other, recoverable input lost on Undo

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none

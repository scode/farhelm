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

## Further evidence through 6551db14

Undoing a template that only reset permissions can silently clear the model text and its correction message, allowing
the old model to be used instead.

Review launch-6/l10 at 1b949d508155d7d98eecada515f85df7a0d30950

R-BFTM7 in CONTRACT/launcher-composer.md:570-589 keeps refused text and names Undo that changes agent or model as a
replacement. The new reset-only banner changes neither. Under crates/gui/farhelm-gui/src/launcher, compare
escalation_tests.rs:93-157 (Goose on Approve, template resetting permissions) with an unapplied other-agent model still
in the field. view.rs:1535-1537 and view/model_field.rs:381-392,646-666 keep refused text. No model assignment or
harness change occurs at view.rs:1614-1628. Undo at view/escalation.rs:176-187 unconditionally calls drop_typed_model,
which at view/model_field.rs:477-481,744-749 clears that text and its refusal, restoring the selected model display. The
test only compares LaunchDraft, which excludes the unapplied input. Preserve preexisting text and its reason on a
reset-only Undo. Check both field and refusal alongside draft equality.

Suggested bucket: other, loss of short form input and explanation. Confidence: confirmed by source. The shipped family
carbon is Antigravity only (crates/farhelm-helm/src/launches.rs:128-132). Goose has its own model field
(crates/farhelm-proto/src/launch.rs:334-351,575-593). launcher/model.rs:132-153 refuses that family, leaving the pending
input that blocks launch at view/model_field.rs:267-276. typed_model_tests.rs:774-792 covers a different case, text
entered after a switch which Undo reverses. No execution.

Possible coverage: R-BFTM7 distinguishes Undo that changes the agent or model. R-2456G restores the pre-template draft.

### Additional case from agent-5/l7

Undo restores the Command tab but can silently replace a model the user had typed on Agent with the previous selection.
Returning to Agent no longer retries the text or shows why it was refused.

Review agent-5/l7 at 8e87820375ee67231d614a890d5bb5596c8b4ef7

In crates/gui/farhelm-gui/src/launcher/, typed_model_tests.rs:333-360 demonstrates a pending family word kept across
Command. With an explicit Guarded choice before any agent (draft.rs:1254), a model search pick for OpenCode after
catalog arrival raises the new warning. view/model_field.rs:381-412,626-639 keeps pending text outside LaunchDraft.
view/search.rs:633-661 drops that state before chose captures the banner. view/escalation.rs:76-89,176-187 restores only
the draft and drops any typed text. R-2456G and R-VBMRS require the pre-switch draft and raw editor ownership. Preserve
the pre-pick unresolved text and state separately, retry on returning to Agent. typed_model_tests.rs:770-793 covers only
text entered after the switch.

Suggested bucket: other, a short recoverable edit. Confidence: confirmed by source.

Possible coverage: none.

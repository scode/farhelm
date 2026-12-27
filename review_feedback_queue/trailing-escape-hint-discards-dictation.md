# Escape can discard new audio while the menu promises to close

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

Pressing Escape to dismiss the menu can discard a new recording or the part added since Continue.

## Details

Later partial change only. R-2P4J5 protects previously kept audio on Continue. The hint can still promise menu closure
when Escape discards the new recording or its new portion. See `CONTRACT/voice-dictation.md` (R-2P4J5: Stopping, keeping
and discarding), `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs` (prompt strip hint).

### Evidence at the reviewed revision

Later partial change only. R-2P4J5 protects previously kept audio on Continue. The hint can still promise menu closure
when Escape discards the new recording or its new portion. See `CONTRACT/voice-dictation.md` (R-2P4J5: Stopping, keeping
and discarding), `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs` (prompt strip hint).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-2/l13` at `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:669–675`.

Commit `4ff332644007c5a6aae2bce3a8c7a25a91097394` reimplements the hint in the strip. The same misleading wording
predates it in parent view.rs:8868–8877.

For a directly integrated agent with no reported settings and no queued prompts, keep / open and start recording.
crates/gui/farhelm-gui/src/direct_agent/tests.rs:8044 describes coexistence. view/prompt_strip.rs:663–679 checks the
menu and turn but never active dictation. view.rs:1171 says “Esc closes”. CONTRACT/direct-agents.md:921–923 says Escape
leaves this menu open, and CONTRACT/voice-dictation.md:170–174 specifies discard without upload. The running-turn hint
has an analogous problem. Suppress or replace the Escape guidance during opening and listening. Check the visible and
accessible hint through start and end of capture with the menu still open. Additional source verification:
crates/gui/farhelm-gui/src/session_pane/tests.rs:3054–3081 explicitly checks the first Escape stops capture and only a
later press closes the menu. voice/controller.rs:600–616 removes the recording, including previously kept audio for a
continued recording. CONTRACT/keyboard-focus.md:315–325 distinguishes focus-taking menus from this editor popover. Check
toggle mode in a wide pane after the half-second guard expires. This is a display defect. Keep the existing key routing.

Suggested bucket: highest, possible loss of a substantive recording when relying on the wrong shortcut. Uncertain
whether the user would act on that hint while recording.

Confidence: confirmed conflicting wording by source, no observed user action.

Possible cover: R-P8XKC, R-Y35VV and R-2P4J5 define priority but give no rationale for misleading the user about it.

Proposed drop: none

### Related checks

speech-3/c3 (crates/gui/farhelm-gui/src/voice/controller.rs:600-616). Refuted as a separate speech routing regression.
CONTRACT/voice-dictation.md:170-174 expressly requires discarding prior audio in continued capture, and
session_pane/tests.rs:3054-3081 checks menu coexistence. The conflicting guidance is at
direct_agent/view/prompt_strip.rs:663-679, already covered by composer-2/l13 including continued audio. Potential
whole-take loss could be highest.

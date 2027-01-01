# Selecting the newly named System Default can leave dictation recording from the old microphone

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the Mac switches from one connected input to another, explicitly choosing the new default by name in the live menu
leaves the original input recording.

## Details

Review report dictation-1/l6 on 6c2b96a71f454c57d544240ac0629af78943662a

crates/gui/farhelm-gui/src/session_pane/tests.rs:3298-3349 establishes exactly this divergence but escapes the menu. In
the same src tree voice/overlay.rs:1047-1050,1082-1096 offers the new name with None as its value. Selection does not
disable activation (components/menu_item.rs:427-440). On success voice/overlay.rs:1142 passes None to
voice/controller.rs:855, where the current pin is also None, skipping the switch.
crates/farhelm-desktop/src/voice.rs:562-577,735-743,811-821 binds to a concrete UID until reopened. The equality check
predates this commit, but offering the newly named device as a live choice is new. settings/voice.rs:26 promises a
switch on choice. Verify by tracing that test with a selection instead of Escape. Re-resolve System Default on explicit
selection, retaining the default preference and previous samples. Keep passive refresh separate.

Suggested bucket: other, a specific two-device case with an accurate chip and a manual pin workaround. Confidence:
confirmed from source.

Possible cover: R-PPJJJ and R-EF4P7 preserve the opened name across passive changes but do not address explicit
reselection.

Proposed drop: none

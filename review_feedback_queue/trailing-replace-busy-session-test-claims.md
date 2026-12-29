# Replace’s busy-session test claims Pin and Mark unread can run during the setting save, but both are blocked

Reviewed commit: f6e74377da130b810deb0080a3da39d029d6a9a9

## TLDR

The test checks what the app says when another operation blocks Replace, but gives a false account of how a user can
reach that state.

## Details

Review agent-2/f1 at f6e74377da130b810deb0080a3da39d029d6a9a9

Static inspection at range end. crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs:2287-2296 claims Pin and Mark
unread can occupy the session during the host write. It directly reserves Rename through bulk::hold. In the same
directory replace_yolo.rs:191-195 keeps the question open during the write and menu.rs:988-993 includes it in refused.
availability.rs:226 and menu.rs:1284,1498 feed that busy flag to the pin menu, seen.rs:252,285 checks it and
marking.rs:1507-1518 skips both marked actions. Trace those admission checks before treating the synthetic hold as
coverage of a user race. Describe it as defensive store coverage or exercise a reachable overlap through its actual
control. Synthesis recheck of actual admission: prompt.rs:1770-1771 reads answered, which stays false through the write
at launcher/view/yolo_question.rs:1012-1037. pins.rs:310 disables the menu item, and marking.rs:1507 checks the other
Pin entry before pins::send_pin. rename.rs:175 checks the same refusal. The test bypasses these gates because
operations.rs:1383-1391 checks only retirement and a reservation on this key, while the save occupies the host key. The
assertion can catch removal of the defensive busy message, but cannot demonstrate the claimed user actions. No runtime
observation.

Suggested bucket: other, inaccurate test premise only. Confidence: confirmed for the named controls.

Possible coverage: none

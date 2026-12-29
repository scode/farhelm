# Saving a Restart preference clears text Undo across unrelated launcher fields, including the initial prompt

Reviewed commit: 56d651cc75a8eed944f2a566468d53fbadfb136d

## TLDR

After choosing Don't ask again, the launcher stays open but Undo no longer restores earlier edits to the initial prompt
or other text. Even a refusal before the setting is sent erases that history.

## Details

Review launch-14/f1 at 56d651cc75a8eed944f2a566468d53fbadfb136d

Source only. Follow launcher/view/hook_question.rs:718-740, which freezes inputs before command admission for either
answer, to launcher/view.rs:1703-1743. Every spelled field including Prompt and the other editors enters read-only mode.
components/text_input.rs:889-908 documents that this irreversibly clears Kit history. Release at
launcher/view.rs:3566-3571 just toggles the flag back. Verify by tracing the dismissal branch which never launches, so
the user continues editing the same text. Preserve editor history while blocking edits, e.g. a Kit input lock that
retains undo and redo including raw paste state. Additional validation: Cargo.lock:2854-2856 pins gpui-base 1.1.0. Its
src/input/base/state.rs:1642-1643 disables undo on read-only and src/input/base/undo_manager.rs:365-369 calls clear() on
disable. This confirms the loss independently of the wrapper comment. Synthesis: CONTRACT/session-creation.md:492-505
(R-YQCPT) explicitly specifies one Undo for an ordinary paste spelling out hidden characters and restoration of literal
codes on first-edit Undo. It names exceptions for delayed Wayland paste and rare edits exposing hidden characters,
neither required here. components/text_input.rs:20-24,555-558 relies on Kit's visible undo branch to return to that
loaded state. Dismissing setup can remove this ability without saving or replacing the prompt. This is separate from the
permission banner timer in R-2456G.

Suggested bucket: other. Current text remains, losing the ability to undo an edit is inconvenient. Confidence: confirmed
from the component contract, no runtime observation.

Possible coverage: crates/gui/farhelm-gui/src/store/CONTRACT.md:605-612 R-QDXYX says “Accepted gap: making the field
read-only for a save erases its undo history, so after a refused save the text is still there but Undo does not reach
the edits made before it.” This describes DraftInput during its own save. The launcher's prompt is not a bound field
being saved and even a successful dismissal clears it.

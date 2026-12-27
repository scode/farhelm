# A pending Wayland paste can change a form after Enter sent its previous text

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Likely, based on source inspection. A delayed paste can change a text answer shown as sending after the app has already
submitted a different value.

## Details

The independent check found that a late paste can persist in the saved draft after a refusal or reconnect. The answer
already sent stays unchanged, but the draft can require manual repair.

### Evidence at the reviewed revision

The independent check found that a late paste can persist in the saved draft after a refusal or reconnect. The answer
already sent stays unchanged, but the draft can require manual repair.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l23` at `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1049`.

Consider a valid focused one-field answer with an external Wayland paste pending.
vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs:693-709 and pinned gpui-base 1.1.0
src/input/base/state.rs:3736-3766 read asynchronously and insert if still editable, focused and unchanged. Enter on a
composer leaves document, selection and focus unchanged (components/text_input.rs:647-654, Kit state.rs:2751-2763).
crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:615-616,962-972,1020-1055 sends current content and sets
sending, but sets no input lock until follow_dock calls sync_field at :546-548,628 on the next draw. A clipboard
callback between these events still passes Kit's checks (gpui-base src/input/task_window.rs:11-17). :659-692,697-713
incorporates that edit while sending. Compare the frozen response with the resulting displayed draft. Set read-only
synchronously on dispatch as supported by ../components/text_input.rs:687-698. CONTRACT/direct-agents.md:554 requires
locking until settlement.

Suggested bucket: other, rare mismatch in transient form text.

Confidence: likely from source, depends on clipboard completion after dispatch and before the redraw. No runtime
observation.

Possible cover: questions-3/l3 concerns a change before release and dispatch, not a post-dispatch edit.

Proposed drop: none Confidence update: confirmed the source ordering is possible. Wayland clipboard.rs:704-731 runs a
foreground task awaiting a background read. vendor/gpui/src/window.rs:2623-2634,7249-7253 redraws before key dispatch,
not before a clipboard callback. app.rs:3596-3615 enters the callback directly and window.rs:2395-2416 draws dirty state
on the separate frame request. components/text_input.rs:961-1008 passes Enter straight to the subscriber. Thus no
intermediate frame is required before completion. This is a timing-dependent route, not an observed paste.

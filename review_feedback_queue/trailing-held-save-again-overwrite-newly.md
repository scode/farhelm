# A held Save again can overwrite a newly registered custom agent instead of attempting to create one

Reviewed commit: 9c4ac59d97d446ec1bced4e1a334af0d1c2dd34a

## TLDR

Someone pressing Save again to restore a deleted custom agent can overwrite a different registration that arrived while
the button was down, losing its command and options.

## Details

Review settings-4/l11 at 9c4ac59d97d446ec1bced4e1a334af0d1c2dd34a pre-existing footer in the registration flow reviewed
at 15cb208d8d0a210010c1269da05a4d7abaabf75d.

Under crates/gui/farhelm-gui/src, settings/tests.rs:766-805 shows how a deleted registration retains a dirty editor with
Save again. While pressed, a new registration with the same ID but different fields can arrive before release.
settings/custom_agents.rs:248-264,478-489 changes removed to false without replacing dirty fields or switching away. The
footer keeps the same button ID at 913-929. vendor/gpui/src/elements/div.rs:3130-3156,3275-3309 retains mouse-down by
element state and calls current listeners on release over the button. After presentation, prompt.rs:1491-1500 shown()
accepts the newer action. Its revision matches the new state at custom_agents.rs:833-838. Lines 503-526 now send PUT.
crates/farhelm-helm/src/custom_agents.rs:134-156 writes the entire definition by ID where the original POST would have
refused a collision. Require shown_before_press(cx) like settings/editing.rs:944-948. Check a held press across
re-registration with the release over the new Save, then a fresh press.

Suggested bucket: highest, the existing saved registration is replaced without preserving the other client's definition.
Confidence: confirmed by source alone.

Possible coverage: R-G9KB0, R-2JC9M, R-DT3YT. The helm accepts the changed operation and there is no automatic undo.
This is a presented change during a held click, not early input.

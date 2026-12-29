# A same-frame capability click can edit a custom agent during Save and disappear when Add succeeds

Reviewed commit: df0dff4c9b925534b0aae763c325155279a58829

## TLDR

Clicking a reporting or resumption checkbox just after Save can change what the form shows without changing what gets
saved. Adding an agent clears that edit on success. Editing an existing agent leaves an unexpected unsaved change.

## Details

Review agent-1/l7 at df0dff4c9b925534b0aae763c325155279a58829 introduced the callback. Attribution corrected after
checking history. The same-frame Save fix e26857b74c2f22fd5b535c2499ad131947ca0235 covers Discard and leaves this
pre-existing sibling path unchanged.

Under crates/gui/farhelm-gui/src, settings/custom_agents.rs:501-528 snapshots the draft. Lines 584-586 set saving and
immediately make text fields read-only. Discard rechecks busy at :828. The capability controls instead disable only at
render (:802) and unconditionally mutate the draft at :803-811. components/checkbox.rs:260-266,385-389 captures the
enabled handler and next value at render. vendor/gpui/src/window.rs:7174-7186 uses the rendered mouse listeners
(:6965-6969 dispatches without the key path's redraw). components/mod.rs:559-568 forwards ordinary pointer clicks. A
second pointer click before redraw thus reaches the old handler. settings/custom_agents.rs:545-556 stores the submitted
snapshot on Edit or resets the Add draft, with the differing checkbox counted as dirty on Edit (:429-444). Compare
settings/tests.rs:1804-1842 using the checkbox as the second control and check the pending draft as well as the sent
body. Recheck editor.busy() inside the toggle callback. This is the same short-operation overlap the Discard fix
addresses, distinct from the close wait in settings/INTERNALS.md R-4EZSC.

Suggested bucket: other, a narrow timing window and a readily recreated checkbox change. Confidence: confirmed from
source for two pointer clicks delivered before redraw, no runtime observation.

Possible coverage: R-5NHH8 permits early input generally, R-2JC9M covers footer actions only. The form explicitly
disables these switches while saving.

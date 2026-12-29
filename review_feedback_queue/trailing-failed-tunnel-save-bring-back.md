# Failed tunnel Save can bring back a Wayland paste after the user left the field

Reviewed commit: f2a010120c22efe71f3290db85f5e2f4c8cbdc7c

## TLDR

On Wayland, leaving an empty tunnel port and saving can put delayed clipboard text into that port and clear the error
without a new edit by the user.

## Details

Review misc-7/l7 at f2a010120c22efe71f3290db85f5e2f4c8cbdc7c

Under crates/gui/farhelm-gui/src, consider a slow external clipboard read in the empty listener after Add. Tab away to
Save before it answers. The new local failure path in hosts/settings/tunnels.rs:284-302 returns focus to the very same
editable input after layout (focus.rs:1242-1257). settings/recipes/editor.rs:600-613 does likewise. No typing,
composition or selection change is required. components/tunnel.rs:193-205,295-299 retains a plain line input. The
wrapper's blur counter (components/text_input.rs:692-695) gates owner pastes only (2554-2567). The pinned gpui-base
1.1.0 src/input/base/state.rs:3736-3782 async read tests current editability, focus, document revision and selections on
reply. Leaving and regaining an empty field preserves all of them (4895-4943). Thus a reply after automatic refocus
inserts text. The edit clears Host's failure (hosts/settings/tunnels.rs:179-184) or hides the recipe error
(settings/recipes/editor.rs:535-539). The library behavior predates this patch, which adds the automatic return. Verify
against a deferred external read spanning Tab, local refusal and refocus, asserting the empty port and error remain.
Include a generation invalidated on departure in the async paste check, preserving Undo. Additional source verification
of the platform condition: vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs:711-738 gives no synchronous item
for external text. gpui-component 1.1.0 src/input/input.rs:1033-1041 leaves Paste to Kit in that case.
vendor/gpui_platform_linux/src/linux/wayland/client.rs:1542-1560 checks window focus, which Tab between controls
retains. hosts/settings/tests.rs:4867-4872 exercises the Add and Tab route, and components/tunnel.rs:110-134 picks the
empty listener first. This confirms that neither the clipboard hook nor platform focus cancellation blocks the route.

Suggested bucket: other, uncommon delayed input, still requires a further Save. Confidence: confirmed by static source
analysis only.

Possible coverage: CONTRACT/terminal-links.md:194-200 R-5W6NH promises dropping on leaving the field. Its two-paste
exception does not apply.

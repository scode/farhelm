# Releasing a slash row can erase a draft just restored by Undo

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Releasing a command row just after Undo restores a draft can erase that draft.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l55`, log line 130, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1667-1679`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
When Undo restores a prompt while a slash command is pressed, the release can still send the command and erase the
recovered writing before it appears.

Details: Reviewed crates/gui/farhelm-gui/src/direct_agent/view.rs:1652-1658,1667-1679,1283-1291 and slash.rs:824-827
capture the displayed row but never check whether the menu or its draft still exists when the click runs.

At tip an option press preserves editor focus (components/option_row.rs:202-216, layers/CONTRACT.md:330-334 R-RWZ0K). A
selected substantial unsent prompt replaced by a slash has an undoable edit. gpui-base 0.9.1
src/input/base/state.rs:281-283,305,325,3409-3451 binds Select All and Undo and restores old text. Undo of that edit
leaves ordinary text and closes the menu (view.rs:1863-1871,1926-1936, slash.rs:631-638, layers.rs:1590-1601,1640-1653).
Production GPUI schedules a frame after effects (vendor/gpui-pre/src/app.rs:2197-2257). Unlike another keyboard event,
mouse input still uses the last rendered listeners (vendor/gpui-pre/src/window.rs:6220-6224,6429-6463,6509-6512). A
stationary release after a key is suppressed. Slight motion within the pressed row before release restores mouse
modality (:789-797,6088-6098) and leaves the pending press intact (elements/div.rs:3031-3080,3178-3215). This requires
motion and release before redraw or another key, including key-up. Wayland delivers pointer releases independently
(vendor/gpui-pre-linux/src/linux/wayland/client.rs:2637-2663). The stale callback updates the still mounted direct
agent, which sends the captured agent command and clears the live draft and saved copy at tip
direct_agent/slash.rs:823-826, direct_agent/view.rs:1941-1952,1539-1551,1876-1886. components/text_input.rs:426-430 and
Kit state.rs:1281-1302 clear undo history as well. The sent command has none of the restored text.

Check the menu instance and draft revision before accepting a row click. Verify editing during a press invalidates its
release. This differs from l31 (intentional Tab completion), l6 (live attachments), l54 (history and remount) and l56
(two activations).

Bucket: highest for possible loss of substantial original work, not the transient slash filter.

Confidence: confirmed by the source for the stated event order, no runtime frequency claimed. Requires an advertised
command, normal editor operations and tight timing.

possible_cover: R-5NHH8 CONTRACT/helm-connection.md:83-86,321-325 permits early actions as delivered, R-2J825
CONTRACT/keyboard-focus.md:106-107,517-521 accepts some selection races. Neither gives a rationale for erasing a
different unsent draft. The row's action does use the displayed command under R-DT3YT prompt/CONTRACT.md:154-160, but
changes the live draft out of step with it. No R-CYFE7 confirmation.

R-F8PMQ direct_agent/INTERNALS.md:404-412 concerns retaining the draft. proposed_drop: false. Basis: cited source. No
execution.

Further source check: on Wayland vendor/gpui-pre-linux/src/linux/wayland/client.rs:2564-2570 sends a motion with the
held button. wayland/window.rs:1577-1599 routes input and :1043-1058,2084-2086 only schedules the frame.
vendor/gpui-pre/src/window.rs:2282-2292 dispatches it. The row action at slash.rs:823-826 holds the weak reference to
the still-mounted parent view, not a weak reference to the discarded menu. The replacement uses Kit gpui-base 0.9.1
src/input/base/state.rs:4664-4672,4822-4829 (selected range saved), :3441-3451,4279-4289,4882-4888 (Undo restores it and
emits Change), components/text_input.rs:572-579 and direct_agent/view.rs:2948-2954 (changed draft). Thus a native editor
Undo can invalidate a pending menu action without a second key or an artificial callback. Timing is a condition, not an
observation. Flagging the unintended editor overwrite even if the direct request itself falls within early input.

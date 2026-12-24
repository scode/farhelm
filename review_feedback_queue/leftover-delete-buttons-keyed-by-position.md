# Delete buttons of leftover sandboxes and containers follow the list position, not the item

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In Settings, the lists of leftover sandboxes and containers can be read again while a row's Delete has keyboard focus or
is being pressed. The focus or press then belongs to whichever row is now in that position. The question that opens is
about that other one. It names it and starts on Cancel, so nothing is deleted unless you confirm the wrong name.

## Details

Bucket: `other`. A wrong deletion also needs the user to confirm a question that names the other sandbox or container
and starts on Cancel.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-settings-env-4/l5`, `gui-goldens-4/f2`, `gui-settings-env-3/l1`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-5NHH8 and R-NX2GG accept some input that lands before the screen updates, which may
cover a quick click. They do not cover focus that stays on another row afterwards. R-SAMRN and R-ZQ9X6 forbid this.

Location: `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:436`.

row() builds its ids from the enumeration index ('tensorlake-sandbox-{index}' and '-delete'), and the click closure
captures the row drawn at that index. GPUI keeps a pending mouse press in element state keyed by element id
(vendor/gpui/src/elements/div.rs:3110), and Button keeps its focus handle under '{id}-focus'
(crates/gui/farhelm-gui/src/components/button.rs:1005). So when an answer inserts, removes or reorders rows, a press
begun on one sandbox's Delete completes on whichever row now has that index, if it is still under the pointer, and
keyboard focus moves to that row too. It breaks R-ZQ9X6 (CONTRACT/keyboard-focus.md:544), 'Focus follows the thing, not
the position', and R-SAMRN (crates/gui/farhelm-gui/INTERNALS.md:178), 'Ids from indices go wrong: ... an index id
follows the position, not the thing'.

Route: a Tensorlake host pushed or removed triggers follow_fleet and a read, and rows sort by name in the helm
(crates/farhelm-helm/src/tensorlake/orphans.rs), so a new leftover can appear above the focused one between Tab and
Space.

How to verify: focus row 0's Delete, answer a read that puts another sandbox first, press Space, and check whose
question opens.

Fix: key the ids by sandbox id; discovery and cleanup rows never share one.
crates/gui/farhelm-gui/src/settings/containers.rs:451 builds 'containers-leftover-{index}-delete' the same way.

The action itself is safe: each click handler captures the row it was drawn for (asked = row.clone()), and the question
freezes that row and sends its id, so this does not breach R-CYFE7 or R-DT3YT.

Focus is kept by element id: a Button given no handle takes focus::control_handle under the key "{id}-focus"
(components/button.rs:1005-1011), which is window.use_keyed_state on that key
(crates/gui/farhelm-gui/src/focus.rs:2085-2093). An index-derived id therefore hands the same focus handle to whichever
row is at that position in the next frame.

Containers:

leftover_row names its button containers-leftover-{index}-delete (containers.rs:451). R-SAMRN
(crates/gui/farhelm-gui/INTERNALS.md) says element ids are '(component, domain id) pairs, never derived from indices'
because 'an index id follows the position, not the thing'. The button's focus handle is keyed by that id
(components/button.rs:1005-1012, focus.rs:2085), so it survives a refresh and belongs to the new row at that index. GPUI
keeps the pending mouse press in element state by the same id (vendor/gpui/src/elements/div.rs:3110-3134) and fires the
current frame's handler if the release is still over the button (3255 on); that handler carries the new row. Keyboard
activation runs on key down and ignores a held key (crates/gui/farhelm-gui/src/components/mod.rs:482-492), so a held
Enter does not carry over; only kept focus does. Rows stay drawn and enabled while a Refresh is out (disabled only by
`deleting`), so the overlap is reachable.

The limit of the harm: ask() freezes the row in the question, names it, and starts on Cancel; delete() sends that frozen
row's place and id. The container host rows use an index too (386, 398) but have no controls.

Fix: build the ids from the sandbox id, and from the container's place and id.

Confidence: confirmed from source for the ids and the focus and press state keyed by them; the input sequence was not
run.

Possible cover: R-5NHH8 accepts an action in the sub-second window before the screen updates, which may cover a quick
click, but not focus that stays on the wrong row afterwards. R-2J825 is about two input means racing, not this. R-NX2GG
accepts some stale input too, and cancelling the wrong question is trivial.

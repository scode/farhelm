# Unavailable buttons, menu commands, checkboxes and lists read as available to screen readers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A greyed-out command or choice looks unavailable, but a screen reader presents it like any other. While another action
runs on a session, its Rename still reads 'Rename, Give this session a new title', and pressing it does nothing with no
explanation.

## Details

Bucket: `other`. Confusing for screen reader users, but nothing wrong is sent and many controls give the reason in their
help.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-components-2/f3`, `gui-components-3/f5`, `gui-components-1/f5`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-R6TZG is about text, not control state. No rule found accepts or requires the omission.

Location: `crates/gui/farhelm-gui/src/components/menu_item.rs:278`

a grep for aria_disabled and set_disabled over vendor/gpui/src and crates/gui/farhelm-gui/src finds nothing, and the
aria_ builders in vendor/gpui/src/elements/div.rs:1389-1550 include none for it. AccessKit has the state:
accesskit_macos 0.26.3 src/node.rs:634-636 reports isEnabled as not is_disabled, so every Farhelm control reports itself
enabled. In the menu components the disabled state changes only opacity and handlers: MenuItem (menu_item.rs, render), a
radio or segment option (radio_group.rs, the !state.enabled branch) and OptionRow (option_row.rs, disabled). MenuItem's
module docs say it does what the old menus' aria-disabled did, but only the focusable half was carried over. Shipped
examples whose words do not change when unavailable: session_list/menu.rs:1047-1058 (Rename, disabled while busy),
session_list/pins.rs:302-310, session_list/groups.rs:400-409, hosts/menu.rs:339-347 (Retry) and 556-565 (Remove). A
disabled control also offers no press action, since it has no click handler, but that is not an announcement.
components/button.rs has the same gap for its disabled and busy states. How to verify: inspect the accessible node of
session-menu-rename while a delete of that session is in flight. Fix: add a disabled builder to vendored GPUI that calls
AccessKit's set_disabled, and set it in the shared controls.

Reviewer's bucket suggestion: other. Reason: confusing for screen reader users, but no wrong action runs. Confidence:
confirmed by source; not observed with a screen reader. Possible cover: none found in the spec. R-R6TZG
(CONTRACT/keyboard-focus.md:176) is about text, not state.

No GPUI patch is strictly needed: `a11y_synthetic_children(|b| b.parent_node()...)` already gives an element its own
node, and session_pane/trust_band.rs:447 sets the live flag that way. The driver record would need the field for a test
to see it.

The other shared controls have the same gap:

- Button (components/button.rs:1137-1160 and the `else` branch after `focus::track`): a disabled button drops its click
  handler and focus tracking and is dimmed or recolored, but sets no accessible state. The docs of `Button::busy`
  (474-479) call it "the old aria-disabled button", say GPUI cannot report the state, which the route above contradicts,
  and tell callers to put the unavailability in the name. The docs of `Button::disabled` don't.
- Checkbox (components/checkbox.rs:240) does the same, and handles only an unread value (`value_unknown`).
- Select (components/select.rs:416, and the early return at 534) changes only its opacity, tracking and handlers. An
  unavailable option in its list is a disabled MenuItem. Such an item stays focusable, so it is read out.

More row menu examples that go disabled while a request is out, with their ordinary description: Rename and Ungroup on a
group (session_list/menu.rs:1294-1335), Mute (menu.rs:1384), Move to group (groups.rs:412).

Many callers put the reason in the hover help, which is also the accessible description, so those are covered in part.
Two in Settings' credential editor don't (settings/credentials/editor.rs:340-385). Delete is disabled while the
credential is in use and is described as "Delete this saved credential"; the editor shows the reason (542-547), but as a
bare string with no accessibility node. Save is disabled while a new credential's value is empty and is described as
"Save this credential". The help of every other disabled control was not checked.

A test comment records the missing state as a fact (session_list/rename/tests.rs:760).

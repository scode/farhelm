# A menu command's hover help never reaches screen readers, including why Suspend is off and what Adopt clears

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a host's menu, someone using a screen reader hears only 'Suspend' or 'Resume', even when the command is refused
because a session is still starting there. For Adopt they hear which identity is accepted, but not that it resets the
host's permissions and clears its credential choices and tunnels. Adopt runs at once with no question.

## Details

Bucket: `other`. An explanation is missing. The refused commands do nothing, and Adopt's warning is also in the host
row's details. If Adopt clearing a host's saved credential choices without saying so counts as a credential loss, it is
higher.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-components-2/l7`, `gui-components-4/l1`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-R42A3's gap list covers approval text, not menus.

Location: `crates/gui/farhelm-gui/src/components/menu_item.rs:441`

every shared control passes its help to with_hover_help. MenuItem passes describe=false
(components/menu_item.rs:439-441, 'The visible description is the accessible description, so the help is the tooltip
alone'), so the accessible description is only description or suffix. That is right where the two say the same, and most
callers repeat the reason. Two in hosts/menu.rs do not:

- Suspend and Resume (about lines 356-380) set help to host_lifecycle_refusal ('A session is still starting on this
  host. Try again once it finishes.', launcher/launch.rs:236-239) or the provider's explanation, and set no description
  at all.
- Adopt (about lines 384-408) describes itself as 'Accept identity ...' and puts 'This resets its permissions to ask and
  clears its saved credentials and configured outbound tunnels.' only in the help. Its handler calls remedies::adopt
  (hosts/remedies.rs:195-203), which sends without asking. The shown tooltip does not make up for it: app words are
  drawn as a bare string (layers/tooltip.rs:1018-1023), and GPUI gives text without an id no accessible node
  (vendor/gpui/src/elements/text.rs:183-189). R-R6TZG (CONTRACT/keyboard-focus.md:176) requires consent, warning and
  status text to reach assistive technology. Mitigation for Adopt: hosts/identity/phase.rs:703-705 gives the same
  warning in the host's identity-mismatch line, outside the menu. How to verify: read the accessible description of
  host-menu-suspend during a launch on that host, and of host-menu-adopt. Fix: in MenuItem, use the help as the
  accessible description when there is no description, and append it when it says something different; or give these
  items descriptions that carry the reason and the consequence.

Reviewer's bucket suggestion: other. Reason: a missing explanation; the refused command does nothing, and Adopt's
warning is on the host's row. Confidence: confirmed by source for the missing descriptions; I did not check whether the
row's line is always drawn while Adopt is offered. Possible cover: R-R42A3's gap list covers approval text, not menus.

The assumption behind it is stated at components/menu_item.rs:426-441: "the visible description is the accessible
description, so the help is the tooltip alone". An item with neither a description nor a suffix therefore has no
accessible description. An enabled Suspend or Resume doesn't say what it does either. The session row's Suspend and
Resume (session_list/menu.rs:1451-1486) do it right: the reason or an explanation is the visible description. R-4J7VJ's
exemption and R-XWXS5 concern items that show a description.

Route: open the menu of a sandbox or container host that offers Suspend or Resume while the launcher is still submitting
a session to it.

Other callers with neither a description nor a suffix, none carrying a reason or warning: the Move to group destinations
(session_list/groups.rs:431; "Global pins" has help that says more than its label, "Leave the group and stay pinned
above all groups"), Tunnels' "Close all" (terminal/tunnels.rs) and unassigned template number keys
(templates/dialog.rs). The callers read in session_list/menu.rs, pins.rs, mute.rs, order.rs, marking.rs,
session_pane/header.rs, help_menu.rs, update_readout/view.rs and the rest of hosts/menu.rs set one. No shipped radio
option was found whose description differs from its help.

A driver-record test cannot check this today, since the record has no description field (hover_help.rs and
radio_group.rs say so). That R-R6TZG counts a disabled item's reason as status text is a reading of the rule, not its
words.

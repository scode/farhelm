# A host permission, Tailscale or icon change refused after settings closed is reported only in Hosts

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user opens Settings from a host avatar in the sidebar, turns a permission off (or flips Tailscale) and closes the
dialog straight away. If the change is refused, the reason appears only in the Hosts view, which is closed. The user
believes the change took effect; for a permission turned off, the host's agents keep that authority.

## Details

Bucket: `other`. The established refusal is a Tailscale change, and reopening settings shows the true value. A
permission the user turned off but that stayed on would be a security consequence, but no ordinary refusal was found for
that route; one would move this to `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-VJ0D4 specifies that the dialog may close over a switch's save, but neither accepts nor
explains the unseen refusal. Same blind spot as the host menu's refused commands, by a different route.

Location: `crates/gui/farhelm-gui/src/hosts/settings.rs:1128`.

`close_state` (`hosts/settings.rs:1128`) leaves the switches, Tailscale and the icon picker out, as R-VJ0D4 says for
switches. Once the dialog is gone the completion reaches no control (`drafts.rs:183-191`), and the failure kept under
the host's key is drawn only on the Hosts panel's row (`hosts.rs:603`). The dialog also opens from a rail avatar's menu
with Hosts closed (`hosts/menu.rs:546`, `session_list/host_rail.rs`). Reachable refusal: a Tailscale change waits up to
5 s for a sign-in check and is then refused as busy, or is refused at once during a setup, update or uninstall
(`crates/farhelm-helm/src/hosts.rs:1274-1286`, 1704). No ordinary refusal was found for the permission and appearance
routes, only a helm-side store error or a host that is gone.

Why it still stands: R-VJ0D4 gives no reason for the exception and does not say an unseen refusal is accepted. In the
same paragraph it gives the reason other saves are kept visible: so the save's outcome, 'a refusal included, stays
readable on its page'. R-0GZCQ (`CONTRACT/global.md`) requires every failed operation to surface an actionable error in
the client, and none of its listed exceptions is a host switch. R-DBKX9 (`layers/CONTRACT.md`) says 'an editor whose
save is in flight stays open', and R-NR1D5 makes the main Settings dialog wait for 'a switch's save included'. So the
spec pulls two ways here, and a fix has to settle that.

How to verify: read R-VJ0D4 with `scripts/spec-for expand R-VJ0D4`, then `close_state` and the readers of
`Operations::failure` for host keys. Not run.

Fix: either report a refusal that settles after the dialog closed somewhere visible from the rail, which leaves R-VJ0D4
as it is, or change R-VJ0D4 and hold the dialog for switches as Settings does.

Confidence: confirmed from source; not observed running.

Possible cover: R-VJ0D4 (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`): 'Switches save without holding the dialog
open.' It covers the close, gives no reason, and says nothing about a refusal nobody sees.

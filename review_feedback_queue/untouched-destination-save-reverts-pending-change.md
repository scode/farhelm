# Saving a host's address without changing it can undo an address change that is still waiting

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user changes a host's address while that host is updating and is told the change is waiting. If they then cancel the
field, open it again (it still shows the old address) and press Save without typing, Farhelm queues the old address
behind the new one. When the update ends, the new address is applied and then replaced by the old one.

## Details

Bucket: `other`. The user has to press Save on the old value, the list then shows the address the host really has, and
retyping it takes a moment.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-hosts-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-G409B gives this protection for the alias only. R-MXNY1 accepts operations that follow
an entry across a destination change, not a lost change. (crates/gui/farhelm-gui/src/hosts/INTERNALS.md R-G409B;
CONTRACT/hosts-connection.md R-MXNY1)

Location: `crates/gui/farhelm-gui/src/hosts/settings.rs:993`.

`set_destination` answers 504 after 20 s while retarget keeps waiting for the provisioning lock
(`crates/farhelm-helm/src/hosts.rs:1124-1141, 1163`). The 504 is an ordinary refusal to the GUI: it settles the draft
and frees the host's operation key, and the existing GUI test sends the destination again right after such a 504
(`hosts/settings/tests.rs:621-633`). cancel() closes the field when no save is in flight, and edit() seeds a new one
from the stored value, still the old address (`settings.rs:943-984`). `save_field` returns early for an untouched draft
only for the alias (`settings.rs:993`), and neither `DraftInput::save` nor `drafts::save` refuses an untouched value
(`crates/gui/farhelm-gui/src/drafts.rs:173, 348`). `check_ssh_destination` accepts the value the row still has
(`crates/farhelm-helm/src/store.rs:9099`), and the second retarget queues on the same fair tokio mutex, so it runs last.
Verify with a destination twin of `saving_an_untouched_alias_closes_it_without_writing` (`settings/tests.rs:839`).

Fix: treat an untouched destination like an untouched alias.

Confidence: likely, from source only, nothing executed; the lock ordering is the one step not shown by an existing test.

Possible cover: R-G409B states this protection for the alias only. R-MXNY1 accepts operations following an entry across
a destination change, not a lost destination change.

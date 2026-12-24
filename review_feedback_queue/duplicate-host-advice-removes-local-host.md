# An SSH entry that leads back to this machine is told to remove the local host, which is impossible

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user adds an SSH address that leads back to the machine Farhelm runs on, the entry reads Duplicate and advises
'Remove Local (this machine) or change this host's SSH destination'. The local host has no Remove, so half the advice is
impossible, and the obvious fix, removing the new entry, is not mentioned.

## Details

Bucket: `other`. Misleading advice with another remedy named beside it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-1/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-JWFRY (`CONTRACT/hosts-connection.md`) prescribes the general wording but does not
address a local twin.

Location: `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:712`.

remedy()'s Duplicate arm (`phase.rs:712-720`) names the twin whatever its kind. The caller, `hosts.rs:568-573`, finds
the twin by id in the whole list, the local host included, and passes `display_name`, which is 'Local (this machine)'
for it. `HostKind::removal_only_forgets` (`offers.rs:96-103`) and provider() give the local host no removal at all;
`offers/tests.rs`, `the_local_hosts_update_is_greyed_and_points_at_the_installer`, asserts remove: None. The state is
reachable: a test in `crates/farhelm-helm/src/provisioning.rs:9146-9148` waits for a remote entry to become
`HostState::Duplicate` with the local host as its twin. R-JWFRY asks the row to say remove 'that entry' or change this
one's destination, so the rule also needs an exception for a local twin. Fix: pass the twin's kind, or offer removing
this entry.

Confidence: confirmed from source.

Possible cover: R-JWFRY (`CONTRACT/hosts-connection.md`) prescribes the general wording but does not address a local
twin.

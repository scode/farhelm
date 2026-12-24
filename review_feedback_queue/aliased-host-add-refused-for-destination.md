# Adding a host under its own name is refused because its destination matches another host's name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One host is renamed to, say, "devbox", and the user adds a second host whose SSH destination is literally "devbox",
giving it a different name. Farhelm contacts the machine, may show the setup plan and take the confirmation, and only
then refuses because a host is already displayed as "devbox". The chosen name clashes with nothing, and choosing another
one does not help.

## Details

Bucket: `other`. A narrow naming coincidence, no data loss, and a workaround exists.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-store-6/l3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Related but different: the queue item
trailing-host-collision-omits-unaliased-environments.md is about the same functions (`alias_collision`,
`new_entry_conflict`) letting a real duplicate name through. This one refuses a name that does not clash. The doc
comment on `HostStoreError::AliasTaken` (`store.rs:2644-2654`) says a destination matching another row's alias is
refused, without discussing a new row that has its own alias; it is not a rule.

Location: `crates/farhelm-helm/src/store.rs:8831`

`register_probed_ssh_host_with_mode` calls `alias_collision`(&tx, None, &destination) for every new row
(`store.rs:8831`), regardless of the alias it is about to insert in the same statement. R-4V6T5
(`crates/farhelm-helm/src/manager/CONTRACT.md:67-69`) limits the check: 'Registering or retargeting an SSH host that
displays its destination checks it against other hosts' aliases and the local host's display name.' A new row with an
alias does not display its destination. The retarget path follows the rule: `change_ssh_destination` runs the check only
when the row has no alias (`store.rs:9184`), pinned by
`update_ssh_destination_allows_aliased_host_to_match_another_alias` (`store.rs:24402`). Registration has no such
condition and no test for it: the registration tests cover an unaliased destination matching an alias, and a new entry's
alias matching a display name. The two up-front checks do not see the case either: `new_entry_conflict`
(`store.rs:2842-2886`), used by `provisioning/service.rs:1242` (before contact) and :1786 (at confirmation), compares
destination only with destinations and alias only with display names, so the refusal comes from register() at
`service.rs:1598`. The same gap makes the correct refusal of an UNALIASED add with such a destination come only after
contact and confirmation. R-NDRWS (`crates/farhelm-helm/src/provisioning/CONTRACT.md`) lists the dialog's refusals and
does not include this one. No partial install results: confirmation registers the row before `start_run`, so the harm is
a wrong and late refusal only.

Verify by reading the places above.

Fix: run `alias_collision` only when the new row has no alias, and make the same comparison in `new_entry_conflict` for
an unaliased entry so it is refused before contact.

Confidence: confirmed from source, not executed.

Possible cover: the doc comment on `HostStoreError::AliasTaken` (`store.rs:2644-2654`) says a proposed destination
matching another row's explicit alias is refused, without discussing a new row that has its own alias. It is a comment,
not a rule.

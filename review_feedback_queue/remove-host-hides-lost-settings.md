# Remove host does not say that the host's settings, pins and groups are deleted for good

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host misbehaves, so the user removes it and adds it again. The question said that the supervisor and sessions keep
running and that the host can be added again anytime. The sessions do come back, but the host's alias, icon,
permissions, credentials choice, tunnels and checkout folder are gone, and its sessions have lost their pins, groups,
mutes and read marks. Nothing warned the user, and nothing brings these back.

## Details

The words are `EXPLANATION` and `REMOVE_HELP` in `crates/gui/farhelm-gui/src/hosts/remove.rs:114-119`: "Farhelm will
remove this host from your list. Its supervisor and sessions keep running, and you can add the host again anytime to
reconnect."

`remove_host_row` (`crates/farhelm-helm/src/store.rs:9961-9964`) deletes the host's row, which holds its alias,
appearance, permissions, credentials choice and tunnels, and then prunes session groups that became empty. These tables
go with the row through `ON DELETE CASCADE`: read marks (`crates/farhelm-helm/src/store.rs:794`), notification marks
(833), the checkout folder and post-clone command (890), launch history (3816), mutes
(`crates/farhelm-helm/src/store/session_mutes.rs:14`) and group membership
(`crates/farhelm-helm/src/store/session_groups.rs:23`). Adding the host again makes a new row with defaults.

Two things make it easier to walk into. The question starts on its confirming button, because removal was thought to be
undone by adding the host again. "Remove, don't ask again" then makes every later Remove immediate. Adopt, a smaller
action, does list what it resets (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:713-716`). The website mentions
pins, groups and read marks, but not the settings (`website/src/content/docs/docs/using/manage-hosts.mdx:146`).

Verify by reading the two constants and the schema lines above. Fix: add one sentence to the question and the hover
help, for example "Farhelm forgets its name, permissions, credentials, tunnels and checkout folder, and the pins, groups
and mutes of its sessions." Suggesting Host settings for a changed address would save some users the removal. The
agent's host-removal card has entries of its own.

Bucket: `highest`. The confirmation leaves out a permanent loss of things the user set up, and its words suggest the
opposite. It is not certain that settings and arrangement count as user-owned work in the sense of `highest`. Since that
could not be settled, the higher bucket is used. No session, file or credential value is lost. If settings that can be
entered again do not count, this is `high`.

Confidence: confirmed from source for the words and the deletion. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-JM5AR (`CONTRACT/hosts-connection.md`) says that re-adding a removed host starts pins, groups, seen
stamps, mutes and marks fresh, and R-NJ35R says that removal merely forgets the host. Both specify the loss. Neither
accepts leaving it out of the question.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.

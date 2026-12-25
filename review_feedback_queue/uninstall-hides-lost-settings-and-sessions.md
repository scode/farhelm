# The Uninstall question does not say that the host's settings go and its ended sessions leave the list

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user uninstalls Farhelm from a server to reinstall it cleanly. The question ends with "Remove the host from the list"
and a note that the host's Farhelm data is kept. Afterwards the ended sessions are gone from the list, and nothing says
that they are the data that was kept. When the user sets the host up again, its name, icon, permissions, credentials
choice, tunnels, pins and groups are gone too.

## Details

The last step of the plan is named "Remove the host from the list" and has no explanation
(`crates/farhelm-helm/src/provisioning/plan.rs:444`). It runs the same deletion as Remove
(`crates/farhelm-helm/src/provisioning/service.rs:4045-4057`), so the host's row and everything that cascades from it go
(`crates/farhelm-helm/src/store.rs:9961-9964`).

The only other statement is the note at `crates/farhelm-helm/src/provisioning/plan.rs:562`: "Kept: the host's Farhelm
data in <path>. Deleting that directory by hand removes the data too." The menu's help says "Remove Farhelm from this
host while keeping its data" (`crates/gui/farhelm-gui/src/hosts/uninstall.rs:85`), and the notice afterwards says "data
kept" (`crates/gui/farhelm-gui/src/hosts/uninstall.rs:569`). None of them says that the data is the session history, or
that setting up the host again is what brings it back. Someone tidying up may delete that directory as leftover
configuration.

Fix: give the last step an explanation that the host's settings, pins and groups in this app are deleted and that its
sessions leave the list. Let the note say that the kept directory holds the sessions and that a new setup with the same
data directory shows them again. Change it together with the Remove question (`remove-host-hides-lost-settings.md`).

Bucket: `highest`, uncertain. The same settings, pins and groups are lost for good through the same deletion as with
Remove, and the question says only "Remove the host from the list" beside a note about data being kept. As in
`remove-host-hides-lost-settings.md`, it is not certain that settings and arrangement count as user-owned work, so the
higher bucket is used. If they do not, both are `high`. This question is less misleading than the one for Remove,
because it does not promise a return, and an uninstall is a bigger step. The part about ended sessions would not be
`highest` on its own, since their data stays on the host.

Confidence: confirmed from source for the words and the shared deletion. That a new setup lists the old sessions was
read from the default data directory, not observed. The warning that main added to the uninstall plan since then is
about unchecked sessions only, so the gap is still there at `f3cacd97a`.

Possible cover: R-8E8F5 says that the host and its cached sessions leave the list, R-D9RM5 fixes the plan's contents,
and R-790N1 makes the last step a Remove. None accepts leaving the loss out.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.

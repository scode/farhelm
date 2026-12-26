# Uninstall never says that hidden copies of repositories stay in the checkout folder

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm keeps an extra, ready copy of every repository that sessions were started from. The copies are in a hidden
folder inside the checkout folder. When Farhelm is uninstalled from a computer or a remote host, it says that the kept
data is in one other folder. A user who deletes that folder believes the machine is clean, while full copies of the
repositories stay, and nothing will ever remove them.

## Details

Ready clones live in `<checkout folder>/.farhelm-spares/<owner>/<repository>` (R-YM25R), outside the data folder, and
only a running supervisor removes them. The setting that keeps them is on by default.

The plan for uninstalling a remote host has one note about what is kept, built from the data folder alone
(`crates/farhelm-helm/src/provisioning/plan.rs:560-566`): deleting that directory by hand removes the data too. The
local command prints one `retain data under` line and says that other custom data locations and projects are untouched
(`crates/farhelm/src/uninstall.rs:153-154`). The website's uninstall page mentions cached copies in the checkout folder,
but gives neither the folder's name nor the fact that it is hidden.

Plan `host-uninstall-is-complete` has the local command name every data folder. Its planner decided not to list checkout
folders, because finding them would mean reading the app's settings. It leaves the remote note as it is apart from the
agents' hook files.

Fix: remove the ready clones during uninstall, since they never hold the user's work, or name the hidden folder in both
texts and on the website. The supervisor knows the configured folder, so the remote plan could name it. A sentence that
says to look for `.farhelm-spares` in the checkout folder needs no lookup.

Confidence: confirmed from source; no uninstall was run.

Suggested bucket: `other`. It costs only disk space, but possibly a lot of it, and it is hard to discover.

Possible cover: R-S2GM6 says that repository caches and prepared checkouts are retained and that completion names the
retained locations. R-YRHPX accepts having no purge option. `uninstall-omits-retained-data-locations.md` leaves naming
checkout folders as a small choice, and the plan declines it for the local command.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.

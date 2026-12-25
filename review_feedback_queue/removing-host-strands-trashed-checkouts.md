# Remove and Uninstall do not mention trashed checkouts that stay on the host's disk

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user is done with a build machine that has a dozen deleted checkouts in Trash. They uninstall Farhelm there and then
delete the data directory, as the question suggests, believing the machine is clean. The trashed checkouts are somewhere
else, in a hidden folder beside the user's checkouts, and Farhelm no longer lists them. Gigabytes can stay behind.

## Details

Trashed checkouts are kept in an archive folder under each checkout root
(`crates/farhelm-supervisor/src/checkout_trash.rs:403-406`), not in the supervisor's data directory. Trash in the app
lists only registered hosts. Remove's text (`crates/gui/farhelm-gui/src/hosts/remove.rs:114`) and the uninstall note
(`crates/farhelm-helm/src/provisioning/plan.rs:562`) do not mention Trash. The note even says that deleting the data
directory by hand "removes the data too".

After a plain Remove, adding the host again brings its Trash back. After an uninstall and the deletion of the data
directory, the records of these folders are gone as well, and only a search of the disk finds them.

Fix: when the host has trashed checkouts, say so in both questions with their number, size and folder, and point to
Trash.

Bucket: `other`. Disk space is wasted and nothing is lost.

Confidence: confirmed from source for the words and the locations. It assumes that the checkout root lies outside the
data directory, since the two are configured separately. The warning that main added to the uninstall plan since then is
about unchecked sessions only, so the gap is still there at `f3cacd97a`.

Possible cover: R-NJ35R says that removal merely forgets the host. No rule was found that mentions its Trash here.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.

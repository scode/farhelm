# Farhelm forgets a prepared checkout when its folder's disk is not mounted at startup

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the folder that holds checkouts is itself a mount point (an external or network disk) and the disk is not mounted
when Farhelm starts, Farhelm decides its prepared checkout there is gone and forgets it. When the disk comes back, the
copy stays on it. Turning spares off or the 30-day cleanup no longer reaches it.

## Details

Bucket: `other`. It leaks disk space (a whole clone) and stalls spare preparation. No user work is lost, and the
checkout root itself has to be the mount point.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-CH45P may cover the leaked copy in part, since it is at most one ready copy plus
leftovers per repository and event. It does not cover the later refusals to prepare a spare. R-NCW8M speaks of
manipulation, and an unmounted disk is not that.

open_namespace opens the recorded root by path with no identity check (spare_checkouts.rs:495-498; the record holds only
the owner directory's identity). With the disk absent, the bare mount-point directory still opens, .farhelm-spares is
NotFound and the function returns Ok(None) (:505). sweep_namespace returns Ok(false) (:525-527), and sweep_locations
drops the location and, if it was the last one, deletes the record (:198, :210-212). Startup runs this for every
repository with a lock file. After the disk returns, the ready slot and any building, claimed or trash directories there
have no record, and later sweeps return early because the record is missing (:182). prepare() for that root then refuses
with 'occupied spare has no recorded identity' (:433-440) before it writes a record, so background preparation fails
until a create with spares on takes the slot. A missing root is handled the other way: the open fails and the location
is retained. The archived-checkout side verifies the root's recorded identity before it trusts absence
(working_copies.rs, verified_root_dir).

Contradicts R-9D0NT (checkouts/INTERNALS.md): 'An old spare location stays recorded until this repository's ready slot
and generated private names there are positively absent.'

Verify: record a location, replace the root with an empty directory of the same path, run sweep, restore the original
root, sweep again; the spare remains and the record is gone.

Fix: store the checkout root's identity in the namespace record and treat a missing reserved directory as absence only
under the matching root. This is evidence for an existing sweep, not a new sweep or an ownership marker between
processes; triage may still want to check it against R-7NVTN.

Confidence: confirmed from source; the trigger needs the configured root to be the mount point itself and the volume to
be absent at a sweep.

Possible cover: R-CH45P in part, since the leak is at most one ready copy plus leftovers per repository and event.
R-NCW8M does not apply: an absent mount is not manipulation, and R-QQNRA supports ordinary remounts.

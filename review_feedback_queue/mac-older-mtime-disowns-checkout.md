# On macOS, an older modification time set on a checkout folder may make Farhelm disown it for good

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, an ordinary command inside a checkout, such as extracting a tar archive that has an entry for '.', may make
Farhelm decide that the folder was replaced. Restart of the session that created the checkout is then refused for good,
and Delete leaves the folder behind. This depends on macOS behavior nobody has checked yet.

## Details

Bucket: `other`. If the premise holds, Restart of the session that made the checkout is refused for good and Delete
leaves the folder behind. The files stay intact and Replace works. It would be high if an ordinary command triggers it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover, judged insufficient. (review_feedback_queue/FILTER.md, "Harm whose route
is not established in shipped code")

same_directory (working_copies.rs:593-600) requires observed.birth_ns == recorded exactly when a creation time was
recorded. On macOS observe() reads st_birthtime through Metadata::created (565-579). BSD-derived utimes moves the birth
time back when the new modification time is earlier, so st_birthtime is not fixed there as Linux btime is. The mismatch
gives IdentityStatus::DifferentObject (1615). Consumers: Restart of the origin session calls
recover_checkout_destination (service/core.rs:13252), whose verify_identity check bails with 'allocated checkout
identity no longer matches'; Delete goes through teardown.rs:1279-1283 and releases the checkout unarchived. Nothing
re-records the identity, so the refusal never clears. The same change to the checkouts root (rsync -a into it) fails
verified_root for every checkout below it, but the root is Farhelm's dedicated folder (R-CAKMB), so that route is
weaker.

How to verify: on an APFS Mac, compare stat -f %B of a directory before and after touch -t 200001010000 on it; no
Farhelm run is needed. Fix sketch: on macOS, accept the same device and inode with an observed birth time earlier than
the recorded one, since a re-created folder can only have a later birth time.

Confidence: likely. Unverified premise: that APFS applies the birth-time adjustment. It is known HFS+ and BSD utimes
behavior; not executed here.

Possible cover: CONTRACT/checkouts-trash.md R-W0T59 defines identity as inode plus creation time without mentioning a
changed creation time on the same folder. CONTRACT/checkouts.md R-NCW8M accepts 'Out-of-band manipulation of
Farhelm-owned checkout paths (snapshot restores, kernel-level overrides, uncommon filesystems such as FAT)'; unpacking
files inside a checkout is ordinary session work, so it does not clearly cover this.

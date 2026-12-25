# On an old Linux host Trash can never be emptied, and the message gives no way out

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds an older Linux server. Setup works, and deleted sessions' checkouts move to Trash there. When the disk fills
up and they press Delete in Trash, every entry answers "this system cannot confine permanent deletion to the archive
(openat2 is unavailable or denied); folder left untouched". Trying again gives the same. Nothing says that the cause is
the age of that system, or that the folder can be removed by hand on the host, after which the entry disappears by
itself.

## Details

`open_archive` (`crates/farhelm-supervisor/src/checkout_trash.rs:232-238`) turns the missing or denied system call into
that text, and the reply adds "folder left untouched" once more. Listing works without it, so the entries appear, but
their sizes stay unknown. When a folder is gone, the next listing drops its entry (`list`, `:437-500`).

A fix says plainly that this host's Linux is too old for Farhelm to delete trash safely, names the full path to remove
by hand, and shows this on the host's card before the user tries.

Confidence: confirmed from source for the refusal and its words. The unverified premise is how many supported hosts lack
the call; it arrived in Linux 5.6.

Suggested bucket: `other`. Few hosts are affected, but for them it is permanent.

Possible cover: `R-SSM0S` specifies that permanent deletion refuses without `openat2`, and says nothing about telling
the user what to do.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.

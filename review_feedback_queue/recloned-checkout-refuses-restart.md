# Restart is refused for good after the user clones a checkout again at the same path

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's checkout gets into a bad state, so they delete the folder and clone the repository again at the same path. Or
their disk is full, and they move the folder to another disk and leave a link. The session still offers to resume its
conversation. Pressing Restart fails with "allocated checkout identity no longer matches (DifferentObject)", every time.
The folder is there and is a good clone. Another session that was started in the same folder restarts without complaint.
The message names no folder and does not say how the user can go on with their conversation there.

## Details

For the session that created the checkout, `restart_session_named` calls `recover_checkout_destination`
(`crates/farhelm-supervisor/src/service/core.rs:13447-13460`, function at 10929-10985). It compares the folder's inode
and creation time with the recorded ones and fails with the internal name of the result (10981). A checkout root behind
a symlink fails in `verified_root` (10939) with "refusing to act on an object the row does not own". A third route is
10975-10979: when the filesystem reports no creation time and the device number changed after a reboot, the refusal
explains device numbers and gives no next step.

A session that only borrowed the folder has no such record and gets the ordinary check of its path
(`ensure_cwd_identity`, 3872). Tests near `core.rs:41314-41352` pin the refusal, and 41224-41232 pin that the other
session restarts.

The check guards against running the clone and the post-clone command a second time, which a finished checkout never
does. A fix could let a session with a finished checkout start in the folder at that path, as other sessions do. If the
refusal stays, it should say: "The folder at <path> is not the one Farhelm created. Start a new session in it and name
this conversation to continue there." A new session with the conversation named does work today. The refusal comes
before the agent is stopped, so nothing running is lost.

Confidence: confirmed from source, not run. Suggested bucket: other, because it needs a manual re-clone or move and the
conversation can still be reached by a route the user is not told about.

R-FRD6K says that a Restart validates the recorded identity, without calling this refusal accepted. R-469DZ calls a
re-clone "ordinary replacement" that the guard protects against. R-NCW8M accepts out-of-band changes to checkout paths
such as snapshot restores and kernel overrides, and could be read to cover the moved folder. Related:
`missing-checkout-restart-error-unnamed.md` for a folder that is gone. This came from the whole-product user-experience
review.

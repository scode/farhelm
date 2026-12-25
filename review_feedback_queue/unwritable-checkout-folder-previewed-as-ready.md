# A checkout folder the user cannot write to looks ready, and each launch leaves a dead session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host's checkout folder is /srv/checkouts, which belongs to root. The user picks a repository, sees a normal path and
presses Launch. The launcher returns with "Not launched." and "allocating the managed checkout directory for session …:
allocation outcome is uncertain: Permission denied (os error 13)". It names neither the folder nor the setting. Although
it says "Not launched", a dead session is now in the list. It keeps the checkout name, so the next Launch complains that
a directory with that name already exists, which is not true. With automatic names, the launch after that fails on the
permission again and leaves another dead session. Restart is refused on those sessions; only Delete clears them.

A second route needs no root-owned folder. A user saves /Users/me/checkouts as the default on a Mac and later picks a
Linux host. The path is shown as ready there too, and Launch answers only "could not create the checkout folder on this
host: Permission denied (os error 13)".

## Details

`resolve_checkout_root` (crates/farhelm-supervisor/src/service/core.rs:10321) serves both the preview and the create. It
resolves the path and checks that an existing one is a directory, but not that the account can write there. For a folder
that exists, `allocate_with_fault` then fails at `create_dir` (crates/farhelm-supervisor/src/working_copies.rs:1420).
Every error except "already exists" becomes `AllocationFailure::Uncertain` (line 1429). The comment there explains why:
an interrupted call may still have created the directory.

Because the outcome counts as uncertain, the create keeps an Error session
(crates/farhelm-supervisor/src/service/core.rs:12155-12203 and `retain_create_refusal`, line 16878). Its planned
checkout still claims the name (`registry_claimed_basenames`, line 2830). Restart is refused because the checkout was
never accepted (line 13437). If the folder is missing, creating it fails earlier (line 10512), with a short message and
no session.

A fix has three parts. The preview checks that the deepest existing folder is writable, which creates nothing and so
respects R-7WKAX. A definite refusal from the operating system, such as no permission or a read-only file system, counts
as proof that nothing was created, so no session is kept. The message names the folder and where to change it, using the
advice that already exists for an unusable folder (crates/farhelm-supervisor/src/service/core.rs:10336-10346). To
verify, use a checkout folder with mode 0555 in a supervisor test and check that the preview refuses it and that no
session is left.

R-T6ZVQ keeps the session when a launch fails after its checkout was allocated. Here none was. R-0GZCQ asks for a
concrete, actionable error.

Confidence: confirmed from source; the sequence of launches was read, not run. Suggested bucket: high. The setup is not
very common, but on such a host every checkout launch fails without a usable explanation and each one leaves something
to clean up. No user data is lost.

This entry came from the whole-product user-experience review.

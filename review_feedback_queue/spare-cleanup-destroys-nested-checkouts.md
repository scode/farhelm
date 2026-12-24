# Checkouts created inside a hidden ready checkout are deleted with it, uncommitted work included

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm keeps ready-made clones in a hidden folder and accepts a checkout folder set inside one of them. Later it throws
that ready-made clone away and permanently deletes every checkout inside it, including the folder a running agent is
working in. Nothing goes to Trash and nothing is asked.

## Details

Bucket: `highest`. Uncommitted work and a running session's folder are deleted for good without a question, by a route
the source establishes through shipped controls. The folder choice is very unusual, but rarity does not lower the
bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `checkouts-3/f6`, `helm-settings-1/f2`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-AT4SS accepts deleting 'Anything in that container that Farhelm did not put there'.
Farhelm itself put these checkouts there and has them in its registry, so the text does not fit. R-CAKMB claims the
container and does not say that such a checkout folder is accepted.

Nothing refuses such a folder at any stage. The helm checks only that the folder is absolute (or \~) and its length
(crates/farhelm-helm/src/checkout_config.rs:1677-1711). The supervisor's resolve_checkout_root checks only that it is a
usable directory (service/core.rs:10159-10242). fresh_root_constraint_error (service/core.rs:2801-2835), run at preview
(6081), planning (10437) and recording (11647), refuses paths inside a recorded checkout or a recorded root's
.farhelm-trash; it does not consider .farhelm-spares. reserved_checkout_name protects only the new child's own name
(6052).

The launch does not check either. run_checkout_preparation (launch.rs:2813-3000) and clone_with_repo_cache /
clone_from_repo_cache (3187-3285) have no check on where the target sits. spare_take.rs:330-370 looks for a spare only
under the new folder, finds none and falls back to the clone.

Cleanup: discard_except (spare_checkouts.rs:151-168) marks a recorded location for eviction whenever its root differs
from the launch's root, or for all locations when spares are off. sweep_namespace (518-574) verifies the ready folder's
inode and creation time, which adding children does not change, and discard_child (601-633) renames it and removes the
tree. Nothing on this path reads the checkout registry or session folders. remove_opened_tree
(checkout_trash.rs:298-399) stops only at mounts, the depth limit and errors. The trash's permanent delete does compare
session folders first (R-NN29A).

Every path that reaches it, all without that check: (1) the start of each background attempt (spare_builder.rs:337-343);
(2) its final cleanup (414-421, 431-442); (3) startup's sweep, which evicts the ready checkout after 30 unused days with
no launch at all (repo_cache.rs:241-259) and removes unprotected claimed, building and trash names. Separately, a take
does not delete but moves the ready checkout's entries, nested checkouts included, into another session's folder
(spare_take.rs:142-175; preflight at 459-473 looks only for mounts).

Route: a ready checkout for acme/bar exists at R/.farhelm-spares/acme/bar. Set the checkout folder to that path in
Settings, a host's settings or `farhelm helm checkout-config`. Launch another repository there and work in it; its own
attempt sweeps only its own record, so the work survives. Then launch acme/bar: its attempt sees the old location's root
R differs from the new root and deletes the folder with the other checkout inside. If acme/bar itself is the first
launch there, its own attempt deletes the checkout just made for it.

The same-repository case in detail: background work is registered after the launch with the create's own folder
(service/core.rs:12208-12224 and 12829-12832). It proceeds once the clone finished, which includes while the post-clone
command runs (service/spare_builder.rs:219-298). attempt() calls discard_except with the new folder (:339), which marks
the ready spare at every other folder for removal. With spares switched off it passes no folder, so every ready spare of
that repository goes. LiveClaims covers launch claims, not checkout records. A mount inside, or a busy repository cache,
stops or delays the removal.

Verify: a discard_except test with a child directory in the ready slot and root set to that slot, plus a preview test
for a root inside .farhelm-spares.

Fix: refuse any resolved root with a .farhelm-spares or trash component in resolve_checkout_root, after symlinks are
resolved, at preview and at recording. As a second guard, have the sweep and the take skip a location that contains a
recorded checkout or a session folder.

Confidence: confirmed from source; not run. Two reviewers found it independently.

Possible cover: R-AT4SS and R-CAKMB (CONTRACT/checkouts.md) say that Farhelm owns the container and may delete 'Anything
in that container that Farhelm did not put there'. Farhelm put these checkouts there itself, so the text does not cover
them.

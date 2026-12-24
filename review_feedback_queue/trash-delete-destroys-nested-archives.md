# Permanently deleting one trashed checkout also destroys other trashed checkouts stored inside it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm accepts a checkout folder that lies inside its own trash, for example inside an older deleted checkout.
Checkouts made there and later deleted are stored inside that older one. Permanently deleting the older one then also
removes the newer ones with their uncommitted work, although Trash lists them separately and the user chose only the
older one.

## Details

Bucket: `highest`. Trashed work the user did not choose to delete is lost for good, by a route that the source
establishes through shipped controls. The setup is very unlikely, but rarity does not lower the bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `checkouts-2/f6`, `helm-settings-1/l1`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-569FE could be argued, but it accepts conditions 'deliberately set up outside Farhelm',
and the checkout folder is a Farhelm setting. R-NCW8M covers out-of-band manipulation, which this is not. R-CAKMB gives
Farhelm the trash folder without accepting such a root.

fresh_root_constraint_error skips Retired rows (core.rs:2807-2809) before it tests the row's archive directory
(:2823-2832), so once every checkout of a root is retired, that root's .farhelm-trash is no longer refused.
resolve_checkout_root (:10159-10242) has no trash check. refuse_pending_archive (:10077-10147) refuses only accepted
removals and pending archives. The archive side does not stop it either: refuse_overlapping_archive and
refuse_archive_path_checkout (working_copies.rs:1058-1064, :1099-1103) also skip Retired rows, and the inner checkout's
own archive directory is a different path from the outer one. Sequence with shipped controls: (1) delete the last
sessions of all checkouts under root R, so A sits at R/.farhelm-trash/A and no active row remains; (2) set the host's
checkout folder to R/.farhelm-trash/A or a folder in it; (3) create checkout B there, leave uncommitted work, delete its
session, which archives it to R/.farhelm-trash/A/.farhelm-trash/B under its own row; (4) press Delete on A in Trash. The
checks before removal are A's member count and retained session paths (checkout_trash.rs, delete_timed and
guard_session_paths); neither asks whether another row's root or archive lies inside A. The remover deletes the whole
tree, B included; B's row then has no folder behind it.

Nothing refuses such a folder earlier. The helm's validate_root and validate_root_path
(crates/farhelm-helm/src/checkout_config.rs:1677-1711), used by Settings, host settings, the CLI and import
(store/config_bundle.rs:2756), take any absolute or \~/ path, and the desktop field adds no check of its own. The
supervisor compares reserved names only with the new checkout's own basename (working_copies.rs:87-94), which is what
missing_checkout_roots_refuse_ambiguous_paths_reserved_names_and_changed_binding tests.

What the permanent delete checks: it reads all checkout records (checkout_trash.rs:657) but uses them only to look up
the selected ids (:660-681). A selected archive is then tested for its own members (:690), its own root and folder
identity, and retained session folders inside it (:729, :817-836). The remover checks only the selected row again
(:984-997), and remove_opened_tree_with (:313-399) descends into everything. A nested checkout that a session still uses
is therefore protected. A nested checkout already in the trash is not. Neither is a nested folder that Farhelm stopped
managing because it could not be archived (working_copies.rs:2306, release_unarchived), which has no record at all.

R-3GKXF (CONTRACT/checkouts-trash.md) has a trash delete remove only recorded archives whose identity matches, for the
selected records; R-CEGA0 selects records by ID. B was never selected.

Verify: read the guards for a planned path below a retired row's archive; or create two retired rows, one rooted inside
the other's archive, and call delete_timed for the outer.

Fix: refuse a resolved root that contains a reserved component (trash, legacy trash, spares) in resolve_checkout_root,
after symlinks are resolved, and keep the archive-directory refusal for Retired rows. As a second guard, have the trash
delete refuse an archive that contains another row's root.

Confidence: confirmed from source for each step; not executed. Two reviewers found it independently.

Possible cover: R-569FE (CONTRACT/global.md) could be argued: 'the test is whether a reasonable user would hit the
trigger by accident'. It does not clearly apply, because its accepted class is conditions 'deliberately set up outside
Farhelm', and the checkout folder is a Farhelm setting whose nested use the code already tries to refuse
(core.rs:2826-2831). R-NCW8M covers manipulation of the paths outside Farhelm, which this is not.

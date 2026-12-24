# Mac Uninstall can delete a volume mounted inside Farhelm's folder when its name confuses the mount check

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Before removing Farhelm's program folder on a Mac, Uninstall checks that no other disk is mounted inside it, because the
removal would delete that disk's files too. If the disk's path contains ' on ' or ' (', the check skips it without a
word and the files on it are deleted.

## Details

Bucket: `highest`. Uninstall deletes the user's files on another volume without saying so. The route is an ordinary
Uninstall; only the mount it needs is rare, and rarity does not lower the bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-1/f4`, `helm-payloads-2/f1`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: `R-KKKEH` says a nested mount with an ambiguous name 'can therefore go undetected'. It
does not say that files are then deleted, nor that this is accepted or why, so it does not cover the finding. The reason
(unrelated volumes blocked uninstall) exists only in the message of commit ba25ddf3d (#3267) and does not cover lines
that name the folder being removed.

Location: `crates/farhelm-helm/src/provisioning/macos.rs:407`

`MAC_MOUNT_POINTS_SH` (`macos.rs:407-440`) skips every line of mount output that has a second ' on ' or a second ' ('.
It does so even when the line plainly names the folder about to be removed, for example 'source on name on
/owned/lib/nested (apfs)' with /owned/lib as the folder. All three checks (planning, confirmation, removal) use this
function, and `remove_directory` then runs rm -rf (`crates/farhelm-helm/src/provisioning/backend.rs:3870`). The test
`mount_guard_preserves_spaces_and_skips_ambiguous_lines` (`macos.rs:1225`) asserts the empty answer for that very line.

Route: Uninstall in the host menu of a remote Mac where the user mounted such a volume at or under
`~/.local/lib/farhelm`. The deletion itself was not run.

How to verify: the test table above, then the script in `remove_directory`.

Fix: refuse when a skipped line contains ` on <folder> (` or ` on <folder>/`, and keep skipping other ambiguous lines.
Unrelated oddly named volumes would still not block Uninstall.

Confidence: confirmed that the check misses it; that anyone mounts a volume there is doubtful.

Possible cover: R-KKKEH.

Further points from a second reviewer:

- Both callers treat empty output as "nothing mounted": the inspection (`backend.rs:3626`, 3650) and the last check
  directly before `rm -rf -- "$d"` (`backend.rs:3848`, 3865-3871). There is no other mount guard, such as `rm -x`.
- An example line to read the parser with: `/dev/disk9s1 on /Users/u/.local/lib/farhelm/a (b) (apfs, local)`.
- The fix needs the two rows of `mount_guard_preserves_spaces_and_skips_ambiguous_lines` that name the folder ('source
  on name on /owned/lib/nested (apfs)' and 'disk on /owned/lib/odd (name (apfs)') and the text of `R-KKKEH` changed.

Case for dropping: `R-KKKEH` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`) says: "Uninstall refuses a mount
unambiguously on or inside the lib directory and silently skips ambiguous, malformed or non-absolute lines. A nested
mount with an ambiguous name can therefore go undetected." Against dropping: the rule does not say why that is
acceptable or that files are deleted. The reason stands only in commit ba25ddf3d (#3267): an unrelated volume with such
a name could prevent uninstall, and the check was called best effort.

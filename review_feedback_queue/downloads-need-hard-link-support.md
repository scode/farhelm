# Desktop downloads always fail when the Downloads folder is on a drive without hard links

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone whose Downloads folder is on an exFAT or FAT drive, or on a network share without hard links, cannot save any
file from a session in the desktop app. Each click transfers the whole file, then fails with a system error and saves
nothing.

## Details

Bucket: `high`. For a user with such a Downloads folder no save ever works and the app offers no other destination. The
setup is uncommon, the failure is visible and the source file is intact, so `other` is defensible; the higher bucket is
taken because of the doubt. That such filesystems refuse hard links was not observed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `common-teststate-1/l8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `R-NCW8M` calls uncommon filesystems such as FAT unsupported, but only for
managed checkout paths. `R-DCCV6` is about faulty filesystems, not a healthy one without hard links.

Location: `crates/farhelm-common/src/files.rs:665`

`StagedStream::publish_no_clobber` (`crates/farhelm-common/src/files.rs:642-693`) publishes only through
`FaultSeam::link`, which is `fs::hard_link` (:217-219). Any error other than AlreadyExists is terminal and removes the
staged file (:675, fail()). Desktop saves use it on the user's own folder: `crates/farhelm-desktop/src/lib.rs:717`
passes `dirs::download_dir()`, `crates/farhelm-helm/src/downloads.rs:314-332` stages inside it and :341-347 publishes
there, after EOF. A filesystem without hard links refuses the call (EPERM or not supported), so no save can succeed;
there is no other publish path and no early check. This breaks `CONTRACT/file-links.md` R-M10FN, 'The desktop app saves
into Downloads under a unique name, shows where, and leaves no partial file on failure', for that user. R-SH24Q
(`crates/farhelm-helm/src/sessions/CONTRACT.md`) requires atomic no-clobber saves but does not name hard links or limit
the filesystem. Attachments use the same helper but publish in the supervisor's state directory, which sits with its
SQLite database and sockets, so that use is not claimed here. Verify by reading the match arms. Fix: when link is
unsupported, publish with an exclusive rename (renameat2 `RENAME_NOREPLACE`, `renamex_np` `RENAME_EXCL`) where the
filesystem has it, or reserve the name with `create_new` and rename over it.

Reviewer's suggested bucket: other. The failure is visible, the source file is intact on the host, and the setup is
uncommon. Confidence: likely; the route is confirmed from source, the refusal by such filesystems is general platform
knowledge and was not observed, and which of them support an exclusive rename was not checked.

Possible cover: R-DCCV6 covers a faulty filesystem, not a healthy one without this feature.

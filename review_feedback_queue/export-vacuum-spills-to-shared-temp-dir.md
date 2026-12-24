# Exporting a large configuration with credentials can write a copy to the shared temporary folder

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When you export with credentials included and your configuration is larger than about 2 MB, a full copy of it, saved
tokens included, can be written to the machine's general temporary folder. Farhelm promises those copies stay in its own
private folder.

## Details

Bucket: `other`. No route by which another party reads the data is established (the file is likely mode 0600 and
unlinked at once). If one is shown, it is highest, because the copy can hold saved credentials.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-config-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-JVDBW promises the opposite: copies go 'on the state directory's private filesystem
rather than a shared temporary directory'. (crates/farhelm-helm/src/store/INTERNALS.md R-JVDBW)

Location: `crates/farhelm-helm/src/store/config_bundle.rs:976`.

`build_bundle` runs a plain VACUUM on the scrubbed copy (`config_bundle.rs:976`). Cargo.lock pins libsqlite3-sys 0.38.2
(SQLite 3.53.2). In its sqlite3/sqlite3.c, VACUUM without INTO sets zOut to an empty string and attaches it as the
output database (about 161480-161520), which is an anonymous temporary database, gives it the main database's cache size
and turns `PAGER_CACHESPILL` on. The default cache is -2000, about 2 MB (14849). `SQLITE_TEMP_STORE` defaults to 1, file
(15743), and `build.rs` changes it only for the sqlcipher (175) and Android (260) builds. unixTempFileDir (46470) picks
`SQLITE_TMPDIR`, TMPDIR, /var/tmp, /usr/tmp, then /tmp. Nothing in `crates/farhelm-helm` sets `temp_store` or a temp
directory. R-JVDBW says copies go beside helm.db 'on the state directory's private filesystem rather than a shared
temporary directory', and the scratch directory's doc comment says a bundle's secrets never touch a shared temporary
directory. Mitigation from general knowledge of SQLite, not traced here: the file is created exclusively, mode 0600, and
unlinked at once on Unix, so what remains is unzeroed blocks on another filesystem.

Verify by watching opened files during an export above 2 MB.

Fix: PRAGMA `temp_store` = MEMORY on the copy's connection (the database is capped at 128 MiB), or VACUUM INTO a second
file in the scratch directory.

Confidence: confirmed from source that the spill goes there when the cache fills; not executed.

Possible cover: none.

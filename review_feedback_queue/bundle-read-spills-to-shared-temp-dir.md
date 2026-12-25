# Reading an older configuration file could put parts of it in the shared temporary folder

Reviewed commit: affc0f2aa40ec2f016bef5e6e69967426ef97296

## TLDR

When the user checks or imports a configuration file from an older version, Farhelm first upgrades a private copy of it.
The database library may use the computer's shared temporary folder for scratch data during that, and the file can hold
credentials. No current upgrade step was found that writes enough for this to happen, so today it is a gap in the
protection and not a known leak.

## Details

Bucket: `other`. No current route is established, and the scratch files would be readable by the user only and unlinked
at once. A route by which another user could read them would make it `highest`.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered. `export-vacuum-spills-to-shared-temp-dir.md` (`fix code`) and the plan
`config-transfer-is-safe` are about the export (`build_bundle`) only. No accepted gap, TODO.md entry or BUGS.md entry
covers it.

Location: `crates/farhelm-helm/src/store/config_bundle.rs:1768` (`open_untrusted`), used by `load_bundle` (1567)

`load_bundle` puts the file's database in a private directory and opens it with `open_untrusted`. If its schema is older
than the current one (115), it runs `apply_schema` on that connection, then decodes the contents. No connection in the
workspace sets `temp_store`, and the bundled SQLite is built with its default, which keeps temporary data in files. Two
kinds could be written: a statement journal, which moves to a file once it passes 64 KiB, and a large sort. SQLite puts
these in the system's temporary folder, not beside the database.

What a genuine file can reach today is small. Configuration files were introduced at schema 110, so only the steps from
there to 115 run. Steps 111 and 115 update stored delivery records in `hosts`, and the others add or rename columns.
None of them was shown to pass 64 KiB. Whether any query in the decode sorts enough data to spill was not established
either. A later migration that rewrites a large table would open the route without anyone noticing.

What the rules say: R-JVDBW (`crates/farhelm-helm/src/store/INTERNALS.md`) puts copies "on the state directory's private
filesystem rather than a shared temporary directory". R-XQSR9 (`store/CONTRACT.md`) has the database "opened from a
private temporary directory". Neither mentions SQLite's own temporary files.

Verify: check that a connection from `open_untrusted` reports `PRAGMA temp_store` as 2. To see a spill, run a migration
that updates many large rows on such a connection and trace which files are opened.

Fix: set `PRAGMA temp_store=MEMORY` in `open_untrusted` right after the open, with a comment that says why. It is one
line and the same setting the export's plan uses, so doing both together is cheapest.

Confidence: confirmed from source that nothing prevents a spill. Not confirmed: that any current migration or query
spills. Not executed.

Possible cover: none found.

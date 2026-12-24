# Settings says turning off ready checkouts discards every cached clone on a host, but only one repository's goes

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You turn off the ready-checkout switch to get disk space back. The help says any cached clone is discarded the next time
you create a checkout on that host. Only the clone of the repository you check out goes; clones of other repositories
stay until each is checked out again or goes 30 days unused.

## Details

Bucket: `other`. A wrong expectation about disk space; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-settings-core-1/f1`, `gui-settings-core-5/l5`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-A4C2C (CONTRACT/checkouts.md) asks the help to explain 'discard on the next create or
after 30 days unused'. That is loose about whose create, and R-9D6XX in the same file is exact, so it does not accept
the wrong scope.

Location: `crates/gui/farhelm-gui/src/settings/checkouts.rs:49`.

SPARE_HELP (crates/gui/farhelm-gui/src/settings/checkouts.rs:49-55) says 'any cached clone is discarded the next time
you create a checkout on that host, or after 30 days unused'. CONTRACT/checkouts.md R-9D6XX says 'each repository's
spare is discarded after its next clone stage on that host'. The supervisor follows the rule: discard_except
(crates/farhelm-supervisor/src/spare_checkouts.rs:151-169) takes one repository and its cache and reads only that
cache's spare record (sweep_locations, :174-), and the background attempt calls it with its trigger's repository
(crates/farhelm-supervisor/src/service/spare_builder.rs:339, 441).

To verify: compare the help with those two places.

A fix rewords the help, for example 'each repository's cached clone is discarded the next time you check that repository
out on that host'.

The supervisor's cleanup after a create is for one repository: crates/farhelm-supervisor/src/service/spare_builder.rs,
the cleanup at the end of the background attempt calls discard_if_cache_free (431-442) with that attempt's cache and
repository, and crates/farhelm-supervisor/src/spare_checkouts.rs:151 discard_except reads only that cache's own record.
The comment on sweep_namespace there says 'Other repositories and unknown files in the shared owner directory stay
untouched'.

R-9D6XX (CONTRACT/checkouts.md) agrees with the supervisor: 'each repository's spare is discarded after its next clone
stage on that host'. So does the docs website (website/src/content/docs/docs/using/start-a-session.mdx:162): 'on your
next checkout of that repository after you turn the setting off'.

Confidence: confirmed by source; not run.

Possible cover: R-A4C2C lists what the help must explain, including 'discard on the next create or after 30 days
unused', which does not say whose create. It is loose, not an acceptance of the wrong scope.

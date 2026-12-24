# An update blocked by a macOS permission may only advise running the installer again

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user whose terminal lacks the macOS App Management permission may get an update failure whose only advice is to run
the installer again, which would fail the same way. The message that names the permission sits on a path that real runs
cannot reach. Whether macOS actually blocks this update has not been checked.

## Details

Bucket: `other`. Established is only that the permission advice sits on a path shipped runs cannot reach; the installed
version keeps working.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-1/l7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The failure itself might fit the filter "Harm whose route is not established in shipped
code", since nobody verified that macOS denies these writes. The misplaced advice is established from source, so the
item is kept.

Location: `crates/farhelm-supervisor/src/installation/install.rs:1009`

The one mention of App Management in `scripts/install.sh`, `scripts/test-install-sh.sh`, `docs/install_uninstall.md`,
website/src/content and crates is the move-aside error in rebuild() (`install.rs:1009-1013`). That branch needs an
existing app, and `check_upgrade_floor` (`install.rs:576-581`) refuses every existing app that would be rebuilt, so
shipped runs cannot reach it. The live update path writes inside the existing bundle (`write_record` is first,
`install.rs:648`) and reports errors through `Context::fail`, whose advice is 'Re-run the installer to retry.' R-0GZCQ
asks for a concrete, actionable error.

Checks done: grep for the permission's name in the places above; reachability of rebuild() with an existing app.

Missing premise: whether macOS denies these writes for this bundle and terminal. What would settle it: a Mac run, or a
recorded observation, of an update from a terminal without the permission.

Fix if it holds: give the same advice for a permission error on the update path.

Reviewer's suggested bucket: other; the installed version keeps working. Confidence: the misplaced advice is confirmed
by source, the failure itself is not.

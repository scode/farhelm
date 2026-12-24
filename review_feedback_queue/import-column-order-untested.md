# No test would notice an import swapping two host permissions, trust switches or preferences

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The import writes settings by position in long hand-written lists. If a later edit put two of them in the wrong order,
an imported host could, for example, be allowed to start unrestricted sessions because it had been allowed to open
links, and the tests would still pass. The order is correct today.

## Details

Bucket: `other`. A missing test with no present defect, though the values include security permissions.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-config-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-3F6RH promises only that each column is named in the statements, not that the values are
in the right order. (crates/farhelm-helm/src/store/INTERNALS.md R-3F6RH)

Location: `crates/farhelm-helm/src/store/config_bundle.rs:4174`.

`SSH_HOST_INSERT` binds the five grants as ?7 to ?11, `CHECKOUT_UPDATE` eight switches and `PREFERENCES_UPDATE` 35
values (`config_bundle.rs` \~3248-3300). `every_carried_column_is_written_by_an_import` (4174) checks only that a column
name occurs in a statement, over the union of a table's statements, so it cannot see order; that is all R-3F6RH
promises. The import tests do not fill the gap. The shared fixture gives its SSH host only `commands_without_asking`
(3752), and `import_keeps_this_machine_and_replaces_its_remote_hosts` reads back only that grant for it (4810).
`an_imported_host_claiming_this_machine_arrives_without_its_trust` sets all five and compares their sum (5069-5087). So
a swap among yolo, links, `local_links` and `own_sessions` passes. The fixture sets `claude_trust` alone among the
checkout switches (3800s), and no test in this file or `config_routes_tests.rs` reads the other switches back.
`import_keeps_per_install_preferences_and_resets_tunnel_consent` (4889) checks a few carried preferences and none of the
sounds, appearance, sidebar, text size, confirmation skips or dismissed hints; a search of the import tests found no
others. The bindings were compared with the statements by eye and match, so nothing is broken now.

Fix: one round-trip test giving neighboring columns distinct values and comparing each grant, switch and preference by
name; for booleans, set one at a time.

Confidence: confirmed from source; tests not run.

Possible cover: none.

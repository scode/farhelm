# A crafted configuration file can pass the layout check with a foreign key that points nowhere

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a user imports a configuration file, Farhelm checks that its database is laid out exactly as Farhelm exports it. A
deliberately crafted file can pass that check although one of its links between tables no longer works. No harmful
import was found, because Farhelm checks the values again itself, but the check promises more than it does.

## Details

Bucket: `other`. A check on untrusted files has a hole, but no harmful import was found: the host IDs are checked again
and the data goes into the importing helm's own tables. A harmful import through it would make this highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-config-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Only the foreign-key position is recorded. In the other positions tried (column types, NOT
NULL, PRIMARY KEY, CHECK, DEFAULT, partial index conditions and the STRICT option) SQLite rejects the crafted text, so
those are refuted. trailing-config-bundle-quick-check-skips-unique.md is about the same import's checks but a different
gap.

Location: `crates/farhelm-helm/src/store/config_bundle.rs:1858`

`check_schema` compares the SQL of every schema object in an imported file with that of a fresh database, after
`normalize` has collapsed whitespace. `normalize` uses `str::split_whitespace`, which splits on Unicode whitespace.
SQLite treats only ASCII whitespace as space and reads a character such as U+00A0 as part of a name. The comment above
says 'A crafted file cannot use the normalization to hide a difference: a comment it strips is a comment to SQLite too,
and anything else changes the text.' That is not true for these characters.

The position where it matters is a foreign key. `checkout_config_host` declares
`host_id INTEGER PRIMARY KEY REFERENCES hosts (id) ON DELETE CASCADE` (`crates/farhelm-helm/src/store.rs:891`). With
U+00A0 in place of the space after `hosts`, the key refers to a table whose name ends in that character, which does not
exist. A small in-memory check with SQLite 3.53.1 confirmed that a STRICT table accepts this, that `PRAGMA quick_check`
answers ok, and that the foreign key is listed against the other name. Farhelm's normalization turns the text back into
the expected one, so the comparison passes with that constraint effectively gone.

Why it does no harm that was found: `decode_checkout` (`config_bundle.rs:2687-2746`) checks itself that each override
names a host in the bundle, and the import writes the decoded values into the destination's own tables, not the crafted
ones.

How to verify: export a bundle, change that one space in the stored schema text, and import it. By reading,
`check_schema` accepts it; the import itself was not run.

Fix: split only on the characters SQLite treats as whitespace (space, tab, line feed, form feed and carriage return),
and add a test with U+00A0 in the `REFERENCES` clause. `sql.lines()` and the `--` handling can stay. If the fold is
kept, correct the comment.

Confidence: confirmed for SQLite's behavior and for the normalization by reading; the whole import was not exercised.

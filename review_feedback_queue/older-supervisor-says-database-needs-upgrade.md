# An older supervisor started beside a newer one says the newer database needs upgrading

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If someone starts an older Farhelm supervisor while a newer one is running on the same state, the older one refuses, as
it should. But its message says that the database needs upgrading to a lower version number because another supervisor
holds the folder. The real cause is that the program is older than the data, so the reader is sent to the wrong remedy.

## Details

Bucket: `other`. The refusal is correct and nothing is written. Only the message is wrong.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-store-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md, 'Rare, self-correcting glitches and imprecise diagnostics', fits the
consequence (a misleading error). Its trigger condition (a narrow window, a crash, or input no shipped client sends)
does not clearly fit starting an older supervisor by hand, so it was not applied.

Location: `crates/farhelm-supervisor/src/store.rs:1825`

apply_schema tests `version != SCHEMA_VERSION && !may_migrate` (store.rs:1825-1831) before anything compares direction,
so a database ABOVE this build's schema gets "is at schema version 45 and needs upgrading to 44" (example numbers). The
accurate refusal for a newer schema is at the end of the function (store.rs:2831-2834) and is unreachable without the
claim. Route: service/core.rs:6700-6727 takes the state-directory claim, continues without it when another supervisor
holds it, and opens the store with may_migrate = ownership.is_some(). Tests: open_refuses_an_unrecognized_schema_version
(store.rs:13340) opens newer databases only with the claim, and
opening_without_the_right_to_migrate_refuses_an_old_database (store.rs:8982) only an older one, so neither covers this
pair. Verify by reading those lines; not executed. Fix: use the first refusal only when version < SCHEMA_VERSION,
letting a higher version fall through to the final one (no migration step matches a higher version).

Confidence: confirmed by source reading.

possible_cover: R-BPV4V and R-K25S1 require the refusal but say nothing of this wording; R-0GZCQ asks for a concrete,
actionable error.

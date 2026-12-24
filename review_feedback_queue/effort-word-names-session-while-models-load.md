# Typing an effort word such as `high` before the model list loads names the session 'high'

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Right after opening the launcher, a user who picks Codex and types `high` can get a session named 'high' that runs at
the default effort. The search does not say that the effort choices have not loaded. `effort:high` is wrong too: it
warns that no effort matches.

## Details

Bucket: `other`. The wrong row is visible and labeled before Enter, the wait is normally short, and the result is a
misnamed session at the default effort.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-1/f7`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-CZ78B offers the name row for unmatched text in general, and R-PZ31S lists pending model
lists as a reason to show; neither accepts this case.

Location: `crates/gui/farhelm-gui/src/launcher/search.rs:867`

Effort rows come only from the model catalog: search.rs:779 passes `inputs.catalog.unwrap_or_default()` to
compatible_efforts, which with an empty list returns nothing (crates/farhelm-proto/src/launcher.rs:112-135). The guard
for choice words, needs_harness (search.rs:111), returns false as soon as an agent is chosen. So with the Agent tab,
Codex chosen and `catalog: None`, unlabelled `high` produces no row (unless a past model, folder or recent setup
contains the word) and reaches the name fallback at search.rs:867, which makes "Set session name" the preselected row.
Enter sets the name and empties the box; the next Enter launches with no effort. `effort:high` offers nothing and
empty_message answers "No effort matches" with warning set (search.rs:973), with no pending case, although Scope::Model
has one (search.rs:968). Family words are protected from exactly this: search.rs:648-665 returns "Loading models…" for
them, and the docs of a_family_search_waits_for_the_release_catalog (search_tests.rs:296-299) say such a word must not
"set the session name". The state is reached on each new launcher until its catalog read answers, and for the rest of
that launcher's life if the read failed (view.rs:510-517, view/search.rs:254). The name row is visible and labelled, so
this is a misleading default, not a silent change.

Tests: effort_rows_follow_the_agent_and_its_model has a no-catalog case (search_tests.rs:768) but checks only a bare
`effort:`. No test covers an effort word with an agent chosen and no catalog.

How to verify: call search with Codex, catalog None, catalog_pending true and the queries `high` and `effort:high`. By
source the first gives Row::Name("high") and the second the warning.

Fix: when the chosen agent offers an effort control and the catalog is out, treat an exact effort word like a family
word: no rows and a loading line. Give Scope::Effort the same pending line. After a failed read, say that the choices
could not be loaded instead of offering the word as a name.

Confidence: confirmed by source; not run. How long the window lasts was not measured.

Possible cover: R-CZ78B (CONTRACT/launcher-composer.md) offers the name row for unmatched text in general. R-PZ31S asks
for a harness first only "when none is chosen", and lists "a pending model or template list" among the reasons a scoped
query shows; neither accepts this case. `recent:` and `folder:` have the same kind of defect, from a different read.

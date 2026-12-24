# No launcher screenshot shows the Experimental badge on a highlighted or marked row

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. The amber Experimental label cannot be read on the selection color, so it must change
on a highlighted row. Two screenshot tests say they hold that look, but neither shows a labeled row highlighted, so
losing the change would go unnoticed.

## Details

Bucket: `other`. Test defect; the shipped rows pass the right selected state.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-goldens-2/f1`, `gui-goldens-3/f2`. Source and contract analysis only, unless
the text says otherwise.

Location: `crates/gui/farhelm-gui/src/goldens/launcher.rs:879`

The scene doc (crates/gui/farhelm-gui/src/goldens/launcher.rs:879-883) says the badge shows on the recent setup or the
search result, 'inverse rather than amber on the chosen chip and the marked or highlighted row', and that without these
scenes nothing pins how the badges on those rows look. The staging (goldens/launcher.rs:2139-2183) waits only for the
row's badge to have visible bounds; it never highlights that row. In the stored light pictures named by
tests/goldens.txt at this commit, launcher-experimental-agent (blob be5d1e38) shows the recent setup unhighlighted with
an amber badge, and launcher-experimental-agent-narrow (blob 97aa88d1) highlights plain Antigravity, which has no badge,
while both badged rows are amber. The inverse look itself is pinned only on the chosen chip (the wide scene and
goldens/foundations.rs:950-992). What is not pinned is that each row passes its own selected state:
launcher/view/search.rs:1380, 1405, 1531 and launcher/view/search/start.rs:547, 735. Other coverage: a search of all
goldens/ files finds no other scene with an experimental agent's row. A search of crates/gui finds warn_badge and its
colors only in product files, and no launcher, templates or component test compares against the palette's warn color.
The row tests check the badge's word, the row's name and its help (launcher/search_view_tests.rs:2494-2658, 2854-2929;
launcher/recents_view_tests.rs:1217-1270). To verify, change one of the listed calls to pass false and see which tests
notice. A fix highlights the badged row in one scene and waits for its selected state before capture. From source and
stored pictures; no test was run.

Confidence: confirmed from source and the light pictures; the dark pictures were not viewed, but the staging is the
same.

Why neither scene highlights the badged row:

- Wide: the row is `launcher-recent-0`. `start.rs:296-297` selects a row only when `start_highlight` or `source` names
  it. The scene presses no arrow key, applies no setup and opens through `entry::open_with(draft, None, ...)`
  (`goldens/launcher.rs:1361`).
- Narrow: the scene types `antigravity`. `default_index` (`launcher/search.rs:900-945`) prefers the row whose lowercased
  label equals the query, which is plain Antigravity. The badged Antigravity (Farhelm) row is second;
  `search_view_tests.rs:2537-2542` needs a Down press to highlight it.

The chosen agent chip shows the inverse badge through a different caller (`components/radio_group.rs:1120`).

Fix in detail: press Down once in the narrow scene and require the badged row to be selected before capture; do the
same, or apply the setup, in the wide scene.

Possible cover: `R-ZXHK1` leaves golden coverage to review; it does not accept this gap.

### What this was about

When work summaries shared the left edge with replies, it was easy to miss the next update. In Codex (Farhelm) and
Antigravity (Farhelm), the triangle now starts four text cells to the right of a reply bullet. The summary, guide, tool
calls and their output move together. Reply bullets stay in one column.

### Things you should know

The indent gives way as the pane narrows. At 320 logical pixels the old layout has all its space back. Failure counts
stay amber. You can still click the blank margin to open a group and copy the full summary without extra spaces. This
leaves the agents' own terminal interfaces alone.

### Open questions and possible follow-ups

I recommend stopping here on reply scanning. In the side-by-side images of successive updates, I could follow the
bullets past both short summaries and open drawers. The compact pictures were unchanged. I saw no reason to change
wording, color or vertical spacing. The assigned TODO is gone.

### PRs

- [#7127 — Indent work groups in agent replies](https://github.com/scode/farhelm/pull/7127/changes)

### Checks run, reused and skipped

Linux development runs used the test recorder. The GUI tests used `cargo nextest run --locked -p farhelm-gui --lib` with
the following filters.

- `-E 'test(/direct_agent::tests::work::/)'` passed 21 of 22 (a565df5d-7807-49b5-9f75-64cf4fd789c7). An old double-click
  test aimed at a fixed distance from the pane edge and missed the shifted URL. It now uses the preceding URL's measured
  position. The rerun with
  `-E 'test(/direct_agent::tests::work::showing_every_line_holds_back_the_link_that_takes_its_place/)'` passed
  (19b3be39-0ebc-4098-8a06-eabce088f876).
- `-E 'test(/direct_agent::/)'` passed all 1,211 selected tests (5720aa66-3b4b-4c13-b627-440f32da3cd7), including
  transcript grouping, resize and zoom, clipped links, selection, keyboard scrolling, reconnect and accessible labels.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` rendered all 826 pictures twice
  (d9bf470d-55c4-4322-81fc-9c4fef5d644d and f74a43ba-8828-40f9-bdd5-4b39cda36671). I inspected all 80 changed pairs.
  Only wide agent scenes changed. The final render matched the first byte for byte.
- Formatting, diff, instruction, changelog and test-delay checks passed. I reran the interrupted portion of the static
  checks. The spec checker reported no errors and 370 warnings, including existing wording and routing warnings. The
  final suite and render cover 76d8c19a. Only the resulting picture references changed afterward. I skipped unrelated
  workspace tests because the change is confined to desktop transcript layout.

### Review outcome

Opus High reviewed the change. I removed an unnecessary text measurement, made the reconnect test verify a new
connection, clarified which sessions the changelog describes and updated the reviewed pictures. The whole-plan spec
review was clean at eaf21bd6. The only change to the contract was the planned inset. I skipped the wording review
because no in-app text changed.

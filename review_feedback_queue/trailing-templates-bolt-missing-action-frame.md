# Templates quick-launch bolt lacks an ActionFrame guard on Space/Enter

Reviewed commit: 6aeca1bf5b435a5f6630b2eb491ff7fc7a0a5514

## TLDR

In the Templates dialog, pressing Space or Enter on a template's quick-launch bolt right after an agent or the CLI marks
or unmarks that template — before the redraw reaches the screen — can undo the agent's or CLI's change instead of
leaving it alone.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Templates quick-launch bolt Space/Enter can undo an agent's or CLI's mark before presentation

Reviewer record `visible-ctrl/f5` (finding, log line 7); location: `crates/gui/farhelm-gui/src/templates/dialog.rs:885`.

Reviewed commit: 6aeca1bf5b435a5f6630b2eb491ff7fc7a0a5514 Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: In the Templates dialog, pressing Space or Enter on a template's quick-launch bolt right
after an agent or CLI marks (or unmarks) that same template — before the redraw reaches the screen — can undo the
agent's or CLI's change instead of leaving it in place. Details: `templates/shortcuts.rs:158-174` explicitly enforces
R-EJJ1R ("A GUI write must not undo a change an agent or the command line made") by computing `mark = !was_lit` from
what the user saw so a press meant to mark a template an agent just marked is a no-op. However, `TemplatesDialog::row`
(`crates/gui/farhelm-gui/src/templates/dialog.rs:868-891`) captures `marked` directly in `IconButton::on_click` without
an `ActionFrame` (`prompt::when_shown`) guard. Concrete trigger route (source-verified, not executed): (1) Open
Templates and focus template A's unlit bolt (`marked == false`). (2) An agent or the CLI sets
`quick_launch_template = Some("A")`, dirtying the window. (3) Before GPUI presents the redraw showing A's bolt lit, the
user presses Space or Enter intending to mark A. (4) GPUI redraws the dirty window before dispatching the key, binding
`marked = true` in the new `on_click` closure, then dispatches Space/Enter to `dialog.toggle_mark("A", true, cx)`. (5)
`shortcuts::mark_write("A", true, Some("A"))` computes `mark = !true = false`, sees `mark != holds` (`false != true`),
and sends `PUT /api/preferences {"quick_launch_template": null}`, clearing the agent's mark. The reverse (agent clears A
while user sees it lit and presses Space/Enter) re-marks A. Violates R-EJJ1R (`CONTRACT/settings-and-preferences.md`)
and R-TS3VJ (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`). Verification: in a GUI test, focus an unlit bolt, push
`quick_launch_template = Some("A")` without calling `show_next_frame`, simulate raw `Space`, and assert no
`PUT /api/preferences` clearing the mark is sent. Fix: gate each row's bolt toggle with an `ActionFrame<bool, bool>`
(capturing `marked` and `!busy`) keyed on the row/template name so keyboard activation acts only on the presented bolt
state.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `visible-ctrl/f5` (finding), group `visible-ctrl`, findings log line 7

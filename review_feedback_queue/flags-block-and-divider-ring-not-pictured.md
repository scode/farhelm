# The Custom permission flags block and the sidebar divider's focus ring are in no screenshot

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. The striped box that warns that custom permission flags count as YOLO, and the outline
that shows a keyboard user the sidebar divider has focus, could change or become unreadable without any test noticing.
The spec says every component has a screenshot.

## Details

Bucket: `other`. Test defect; no wrong rendering was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-goldens-2/f2`, `gui-goldens-3/f3`, `gui-goldens-3/f4`. Source and contract
analysis only, unless the text says otherwise.

Location: `crates/gui/farhelm-gui/src/components/custom_flags.rs:26`

R-ZXHK1 (crates/gui/farhelm-gui/src/components/CONTRACT.md:378-388) says each component has a golden screenshot and that
review holds whether every component has a case. (1) CustomFlags (components/custom_flags.rs:26) is drawn in shipped
code by launcher/view/choices.rs:684, when Custom permissions are chosen, and by templates/editor/rows.rs:650. A search
of goldens/ finds one staged draft with Custom permissions, goldens/templates.rs:196-203, a Bash template. A shell
offers no permission choices, so the editor takes the early return at rows.rs:610-636 and draws plain stored words,
never the block. The two launcher-recent-custom-flags scenes only highlight a recent setup; the stored light picture
(blob 0a977b8e) shows Guarded chosen and no block. The unit tests check accessible names and that the error replaces the
words (components/tests/custom_flags.rs:14-43, launcher/view_tests.rs:1895-1899, launcher/custom_flags_tests.rs,
templates/editor_tests.rs:1832-2068), not the stripe, colors or layout. (2) Divider (components/mod.rs:91) paints only a
focus ring, in DividerGrip (components/divider.rs:229-251). The only shipped caller of the grip is main_view.rs:316
through sidebar.rs:336-349, and no scene calls it; the Welcome pane scene mounts the Sidebar
(goldens/session_pane.rs:177), which draws only the unpainted strip. components/tests/divider.rs:57 checks that the help
adds no second ring, and sidebar/tests.rs checks focus and position, not the ring. Verify by searching goldens/ for
permission_flags, CustomFlags, grip and divider. A fix adds two foundations scenes: the flags block with valid and
unparsable text, and a keyboard-focused divider. From source and one stored picture; no test was run.

Confidence: confirmed.

Possible cover: R-ZXHK1 leaves the check to review; it does not accept a missing case.

More on the scenes:

- The launcher draws the flags block only when the draft's permission is Custom (`launcher/view.rs:2287`). The
  `launcher-recent-custom-flags` scenes have a similar name but draw a different element, the recent setup's plain
  footer (`launcher/view/search.rs:1332-1339`). The Bash fixture is also used by `goldens/approvals.rs:67`.
- Only the three scenes using `welcome_pane` (`goldens/mod.rs:1620-1638`) mount a real Sidebar. `welcome_pane`
  (`goldens/session_pane.rs:191-213`) leaves out the sidebar's grip (`sidebar.rs:331-347`), which the main view draws
  after the pane, and neither welcome setup focuses the divider.

Fix in detail: a component scene with parsed words, a hidden character and a parse error, as the component's own test
already builds; and a scene with the strip and grip, focused through a Tab press.

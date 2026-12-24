# New opened by a template shortcut never names the template that filled it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a quick launch, a number key, a sequence or a Cmd+J pick opens New with a template filled in, New does not say
which template it came from and does not mark it in the side list. A banner may name it for a few seconds; after that
the form looks filled in by hand. Applying the same template inside New does show the source.

## Details

Bucket: `other`. A missing label and row mark; the form's values are right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/templates/dispatch.rs:423`

apply::apply reports the last applied template (Applied::template, apply.rs), and Launcher::apply_now stores it as
search_box.source (launcher/view.rs:1238-1240), which draws the 'From a template' line and the marked row
(view/search/start.rs:297, 405-415). The page path does not go through apply_now: on_the_page's finish closure
(dispatch.rs:423-441) builds Prepared::Launch or Prepared::Show from applied.notice only and drops applied.template;
Prepared has no field for it (launcher/view.rs:316-324), and prepared() sets only note and notice. The writers of
search_box.source are apply_now (view.rs:1239), the recents fill (view/recents.rs:124), escalation Undo
(view/escalation.rs:180) and Reset (view.rs:1762); none runs here.

Routes: (1) any of the four on an incomplete template, which opens New with the banner; (2) a quick launch the
launcher's own check or the helm refuses, which brings the same launcher back with the template's values and no template
name. R-7Y3X4 (CONTRACT/launcher-composer.md:251): 'The row that filled the form remains marked, and the form names its
source, across hand edits. Reset clears the mark, another fill sets it'. It makes no exception for a fill made by a
shortcut. Tests cover only the in-launcher routes (search_view_tests.rs:1418, 1763, 1768); no test of the page path
looks at the source.

Fix: carry applied.template in Prepared and set the source in prepared().

Confidence: confirmed by source (not executed).

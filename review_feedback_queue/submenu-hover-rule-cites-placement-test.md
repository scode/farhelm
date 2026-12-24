# R-PQ8Y1 cites a help-placement test that cannot fail for its submenu hover rule

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The rule that a pointer passing over a menu may only close a submenu in certain cases is listed as covered by a test
about something else. If that guard were removed, the test the spec points to would still pass.

## Details

Bucket: `other`. A wrong citation in the spec. The behavior is right and mostly tested.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-1/l10`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/layers/CONTRACT.md:495`

R-PQ8Y1 (layers/CONTRACT.md:490-495) says hover can replace a submenu only when its parent contains the hovered item and
the submenu is the top usable layer. Its enforced_by is submenu_help_leaves_the_parent_menu_clear, a pure placement test
of place_menu (layers/beside_tests.rs:80-103) that opens no layer and never calls prepare_menu_hover
(layers.rs:1311-1336). The same test is cited, correctly, for R-TNW54 (CONTRACT/desktop-chrome-and-ui.md:746). Tests
that do exercise the rule exist and are not cited: components/submenu.rs
a_menu_hover_does_not_replace_an_anchored_question (the question on top stays) and session_list/menu_tests.rs:328
hovering_switches_submenus_and_preserves_the_expanded_parent_highlight (a sibling in the parent replaces the submenu).
No test found has a submenu on top and hovers a menu item outside its parent. How to verify: read the cited test. Fix:
cite the two tests above. Reviewer's bucket suggestion: other: wrong citation, the behavior is right and mostly tested.
Confidence: confirmed by source. Possible cover: the entry also says 'review', so the rule is not claimed to be fully
tested.

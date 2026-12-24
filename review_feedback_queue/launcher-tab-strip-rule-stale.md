# R-XBXJ6 says the launcher draws its own tab strip, but it uses the shared one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

No user-visible effect today. The written contract describes an arrangement the app no longer has, so a later change
checked against it can be judged by the wrong rule.

## Details

Bucket: `other`. Spec and doc accuracy. The app behaves correctly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/components/CONTRACT.md:422`

R-XBXJ6 (components/CONTRACT.md, 'The launcher's tab strip') says 'The launcher draws its own Agent and Command tab
strip and gives its tabs the choice controls' Enter rule through components::on_enter_choice'. The launcher in fact
builds components::TabStrip (launcher/view.rs:3025-3050) and hands it on_enter; the only non-test caller of
on_enter_choice is the component itself (components/tab_strip.rs:298). Two docs repeat the stale claim:
on_enter_choice's ('the launcher's Agent and Command tabs, which the launcher draws itself', components/mod.rs:549-552)
and the cited test's ('the launcher draws its own Agent and Command tabs', components/tests/enter_choice.rs:18-20).
tab_strip.rs:22 says the launcher and Add Host both use the strip. The enforced_by test,
components/tests/enter_choice.rs::an_areas_own_tab_takes_the_enter_rule_through_the_helper, draws a hand-made tab. It
can fail if the helper's rule breaks, but not if the launcher's tabs stop following it; the shipped strip's Enter is
covered by components/tests/tab_strip.rs, which the rule does not cite. How to verify: search for on_enter_choice and
TabStrip::new. Fix: restate the rule as 'the shared tab strip takes the Enter rule', cite the tab strip test, and
correct both docs.

Reviewer's bucket suggestion: other (spec and doc accuracy, behavior is correct). Confidence: confirmed by source.
Possible cover: none known.

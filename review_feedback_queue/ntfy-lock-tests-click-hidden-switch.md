# Two tests of the locked ntfy switch click where the switch is probably scrolled out of view

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

No user-visible defect today. The ntfy form must not accept changes while a save or a Send test is running. The tests
that say they check this for the main switch click a point where the switch is probably not visible, so they would still
pass if it stopped being locked.

## Details

Bucket: `other`. A test gap; the production lock is present.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-5/l2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/settings/tests.rs:6301`.

test_support::click (crates/gui/farhelm-gui/src/test_support.rs:373-378) clicks the center of the element's drawn bounds
and checks neither visibility nor what was hit. settings/tests.rs:5669-5671 warns about this ('A click lands wherever
the element's center is drawn, and below the body's fold that is the footer or nothing'), and the other clicks on this
switch call into_view first (5743, 5804, 5922, 6048).

- nothing_edits_the_form_while_its_save_is_in_flight (6291): save_ntfy Tabs through the form to the footer Save, passing
  Send test at the page's end. Line 6301 then clicks ntfy-enabled with no into_view.
- send_test_sends_nothing_of_the_form_and_reports_how_it_went (6534): Send test is reached with Tab, then line 6579
  clicks ntfy-enabled the same way. Its text claims 'meanwhile Save and the switch send and change nothing'.

In both, switch_on(ntfy-enabled) == Some(false) is also the value before the click.

Layout: ntfy-enabled is the first row of the ntfy card. Below it, in order, come the waiting switch with its help, the
blocked switch with its help, the grace period, server and topic, the topic warning, token and priority, Clear saved
token, quiet hours, and the Send test block (ntfy.rs, render). The estimate is about 800 px or more from the switch to
the page's end, against about 600 px of visible page in the 780 px dialog (settings.rs:199; the tests' window is 1600 by
1000). The topic field and the priority segments are nearer the end and probably visible, so the first test's other
checks are probably real.

The production lock is present: Checkbox .disabled(self.locked()) in NtfyAlerts::switch and the guard in edit() at
ntfy.rs:748. The save test's priority-segment and typing checks exercise that shared lock during a save; no check of a
form control was found during a Send test, where only the footer Save is checked.

Verify: assert shows_whole(ntfy-enabled, DIALOG_BODY) just before each click, or make locked() ignore self.testing and
see whether the Send test test still passes.

Fix: call into_view before both clicks.

Confidence: likely. Unverified premise: that the switch is outside the visible page at those two points, estimated from
the layout, not run.

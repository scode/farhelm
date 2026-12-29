# Enter on the already selected launch tab or agent dismisses a waiting confirmation without changing the draft

Reviewed commit: daec1140864c45fd04b3cac96823e3a415c4b375

## TLDR

A user returning to a launch while another starts can lose the confirmation by pressing Enter on the already selected
agent. They must request it again.

## Details

Review launch-6/l2 at daec1140864c45fd04b3cac96823e3a415c4b375

Source resolves the lead. Under crates/gui/farhelm-gui/src, components/radio_group.rs:581-589,611-620 sends the change
callback even on reselect for button chips. launcher/view/choices.rs:548-584,147-160,123-127 calls changed before
press_after_choice. launcher/view.rs:1403-1429 clears both questions even for the unchanged draft, before testing for a
repeated pick. Thus confirmation_waiting at :1840-1842,2222 never protects this Launch press. Synthesis extends this to
the selected launch tab. components/tab_strip.rs:149-152,314-316 calls choose on Enter without checking selection.
launcher/view.rs:4016-4037 calls launcher/view/hook_question.rs:219-227, which calls changed even when the tab stays the
same. This also provides a no-op route independent of agent reconciliation. Compare R-G2CDR and R-Q8HQG. Trace the
waiting Replace with fixture with a selected built-in agent and unchanged settings. Preserve the question for a no-op
pick while busy and test Enter on that chip alongside the name-field test.

Suggested bucket: other, extra steps and lost question, no launch or lost work. Confidence: confirmed by static
inspection. The existing cancellation on edit predates the fix, which missed this submission route.

Possible coverage: none

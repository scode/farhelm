# The launcher's permission warning running out makes the permission choice lose keyboard focus

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After an agent switch raises the red permission warning, a keyboard user who tabs to the permission choices to change
them loses focus there when the warning goes away by itself. The app then guesses the nearest control, which is usually
the same choice but is not guaranteed to be. If the user instead applies a template with its shortcut while on a
permission choice, and that template switches the agent, focus jumps to the search box even though the choice is still
on screen.

## Details

Bucket: `other`. Focus is always recovered inside the launcher, and nothing launches or is lost by itself. Which control
the timer's route lands on was not established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-5/l2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/view/escalation.rs:291`

RadioGroup takes each option's focus handle from focus::control_handle (components/radio_group.rs:661-666), which keeps
it in GPUI keyed state (focus.rs:2085-2093). use_keyed_state keys by the global element id, that is, by the whole id
path, and creates new state when that path was not in the previous frame (vendor/gpui/src/window.rs:5358-5376).
RadioGroup is a RenderOnce component, rendered inside its parent's layout pass, so inside
AnimationElement::request_layout with the animation's id on the path. with_escalation_outline
(launcher/view/escalation.rs:291-314) adds that id only while a banner shows, and the id carries the banner's
generation. So when a banner appears, is replaced or goes, every permission option gets a new focus handle, the handle
holding focus is no longer drawn, and GPUI reports focus lost (window.rs:4354-4367). The coordinator's listener runs
recover (focus.rs:592, 2071-2080).

Route 1, the timer: no preference is set, so recover takes the drawn tab stop closest to where the old control was last
recorded (closest_control, focus.rs). The form has just moved up by the banner's height, because DialogFrame puts the
banner in the card's own column (components/dialog.rs:697-716), so the same option is that far from the recorded place.
It wins over its row neighbours, but a control in the row below that is horizontally near could win; which one it is
depends on the drawn geometry and I did not establish a layout where another one wins. This happens with no user action,
against R-1AA63 (only the user moves focus) when another control wins.

Route 2, a template: with focus on a permission option, press the quick-launch or a number chord whose template switches
the agent. The banner showing is removed, or one is raised (Launcher::follow_escalation), so the wrapper changes.
apply_now has asked for the search box as the recovery target (launcher/view.rs, focus::recover_in_layer_to), meant for
a control the edits remove. An option that exists before and after (YOLO, or Guarded while an earlier banner is cleared)
counts as removed, so focus goes to search. R-ESBSE (CONTRACT/templates-quick-launch.md) says the shortcut 'leaves focus
and the search text alone while the focused control survives the edits'. The next Enter or typing then acts on the
search box instead.

Verify: by source. No test covers it: escalation_tests.rs puts focus only on the banner's own buttons and the search
box, and dispatch_tests.rs::a_shortcut_removing_the_focused_control_moves_focus_to_the_search removes the control for
real. The in-process focus invariant (R-8GH0R) cannot catch it, since recovery leaves some control focused. Fix: keep
the element path constant whether or not a banner shows (this also fixes a click on a permission option being dropped
when the banner ends between press and release); a test should focus a permission option, let the banner run out, and
check the same option holds focus.

Reviewer's bucket suggestion: other: focus is always recovered inside the launcher, and nothing launches or is lost by
itself. Confidence: confirmed from source, not run; the control that route 1 lands on is not established. Possible
cover: none known.

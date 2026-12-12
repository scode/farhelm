# A display-only overlay can obscure the ACP tunnel warning at the link

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

A floating indicator can cover part of the warning about where a tunnel opens.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l14`, log line 71, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:645-655,757-771`

TLDR: With tunnel consent already granted, a remote link can open through a tunnel even when a floating indicator covers
part of the hover explaining where it goes.

Details: crates/gui/farhelm-gui/src/direct_agent/links.rs:483-494,645-655,757-771 relies on
terminal/disclosure.rs:125-134 and layers::pointer_covers. The latter counts only mouse-blocking hitboxes. Display-only
layers can paint above it without contributing such a hitbox (layers.rs:102-110,128-130,1760-1762,2348-2359,2551-2559).

R-3EVZS (layers/CONTRACT.md:398-406) explicitly records “Known gap against R-7RPY1 and R-M5XPE ... the product rules are
the intended behavior” and names sequence pill, launch pill and keyboard-focus tooltip.

R-99F5K (direct_agent/CONTRACT.md:134-144) requires a visible display. Prevent overlap with those layers or include
their visible bounds in the check. templates/armed.rs:231-264 permits a centered pill while the disclosure floats
without focus (layers.rs:855-864). The capture handler at templates/armed.rs:365-378 ends the sequence on a press but
does not stop that press, so the obscured frame can admit the click.

R-CST41 in CONTRACT/templates-quick-launch.md specifies the pill above the main area.

Check overlap separately from a real approval card or slash menu, whose blocking hitboxes already count.

Confidence confirmed source for the missing check, precise window placement not executed.

Bucket other on established partial cover, potentially highest if the cover can hide a trust-critical host distinction
during a user action.

possible_cover: R-3EVZS explicitly describes this gap for terminals. proposed_drop: false, this detail identifies a
violation, not an acceptance with rationale, and Cmd-click in ACP is new.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 the sequence route requires focus outside a Kit editor (its Cut can win,
templates/armed_tests.rs:381-399). Use ordinary page focus and an available quick launch, not a busy launch or dialog.
actions.rs:284-291,531 and main_view.rs:385-387 bind that prefix. launcher/entry.rs:87-89 and
templates/armed.rs:231-264,447-459 let the pill coexist with the session. It is centered in the main pane and lowered by
9 px on Mac (templates/armed.rs:76, layers.rs:3047-3069) and paints a filled capsule
(components/sequence_pill.rs:158-179,224-233). A short panel anchored above and to the left of that center can fit
normally below the pointer at x+12,y+16 and intersect the capsule (direct_agent/links.rs:407-428,
layers.rs:2733,2788-2798). The pointer need not be under the pill. Its drawing order is above the panel
(layers.rs:2431-2442,2643-2652). components/tests/sequence_pill.rs:33-39 specifies click pass-through.
vendor/gpui-pre/src/window.rs:830-847 consults the rendered frame and ignores Normal hitboxes. Thus ending the sequence
in capture does not make the prior frame readable.

R-3EVZS at layers/CONTRACT.md:418-426 is a known gap. Confirmed missing occlusion check, likely overlap on a suitably
positioned link. No claim that a particular label, host or warning is fully hidden, or that the first-consent dialog is
bypassed.

Bucket other retained. At the pin direct_agent/view.rs:3572-3594,3721-3727 gives the transcript a genuine keyboard stop
distinct from the editor, reachable by Shift+Tab. Arm with focus there, then hover the link while the pill is up. That
move restores mouse modality (vendor/gpui-pre/src/window.rs:6086-6098) and avoids relying on a hover persisting across a
keyboard action. The slash menu is a different case: direct_agent/slash.rs:605-618 uses a floating popover whose wrapper
occludes (layers.rs:935-944,2571-2588), so this pass-through route does not extend to the slash menu.

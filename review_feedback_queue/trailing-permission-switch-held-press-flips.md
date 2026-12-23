# A press held while a host permission switch changes can grant the permission being removed

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

In a host's settings, a switch that lets agents act without asking can change under a held mouse button (a save is
refused, or another client changes it). If the user pressed on 'on' to turn it off, and the switch goes to 'off' before
they let go, letting go turns it back on. The app then grants the permission the user was taking away.

## Details

Bucket: `highest`. The bucket rests on an agent getting a permission the user was removing. It would be `other` if the
maintainer reads `R-NX2GG` ("trivially undone") as covering a visible switch that can be pressed again. The plan
`act-on-shown-frame.md` handles presses before the value is shown, not one held across the change.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `questions-and-guards/f1` (findings log line 12); location:
`crates/gui/farhelm-gui/src/settings/configured.rs:158`. Source and contract analysis only.

Commit: 978691bc633d7968c3051835e68b93a68128b843 (#5991). The gap existed before it for these switches; this commit is
the fix for it, and it leaves the mouse half open while describing it in a code comment.

Details (source analysis, not executed): presented_switch (crates/gui/farhelm-gui/src/settings/configured.rs:158-185)
keeps an ActionFrame of !value, and its on_toggle asks only toggle.shown() for the snapshot of the frame whose handler
runs. Pointer input runs on click, at mouse up. GPUI keeps pending_mouse_down in the element's state by id
(vendor/gpui-pre/src/elements/div.rs:3046-3118, 3200-3231), so it survives redraws and the latest frame's listener gets
the click. Sequence: value true on screen; mouse down; the value becomes false (a refused save returns the stored value
through shown(), hosts/settings.rs, or a push); that frame is shown, so !false = true is marked shown; mouse up;
dialog.toggle(permission, true) posts the grant. The keyboard half is closed, because Space acts on key down. The
permissions are more than YOLO: enum Permission (hosts/settings.rs:478) also has 'Manage sessions on this host without
asking', 'Run farhelm commands without asking' and the two link permissions. The same helper serves the shared Settings
switches (settings/choices.rs:811), the terminal one (settings/terminal.rs:259) and creating sandboxes without asking
(settings/tensorlake.rs:237), which allows billed creation.

Rule text: R-G9KB0: an action 'uses the target, consent and preconditions of the frame the user was shown, or is ignored
when that frame has not been shown yet'. R-DT3YT: 'Its handlers carry the drawn session key, row, skip preference and
the parts of the environment's state that determine the command.' Neither says whether the press or the release decides.
The doc comment on presented_switch does: 'a mouse press that began on the old value and is released once the new one is
on screen asks for the opposite of the new one', while its first paragraph promises 'the opposite of what the user was
shown'. The permission ask bar in the same range does it right: option_pressed records eligibility at mouse down and
option_clicked requires that press on the same drawing (direct_agent/view.rs:3790-3840).

Helm side: none. set_yolo_without_asking (crates/farhelm-helm/src/hosts.rs:490) writes the boolean it is sent and
carries no expected old value; I read only this one of the five routes. The GUI sends no old value for any of them
(Permission::command).

Tests: a_permission_switch_ignores_a_press_until_its_value_is_on_screen and the Tailscale one press Space only, so they
cannot see this.

Verify: with the switch shown on, dispatch mouse down, refuse the save, show a frame, dispatch mouse up; a command goes
out with true. Fix: record the snapshot at mouse down and act only if the same snapshot is current at release.

Suggested bucket: highest, with stated uncertainty: the result is an agent permission the user meant to remove, and
every step is in shipped code, but the value must change inside one mouse press. If the maintainer sees a visible switch
that can be pressed again as enough, it is other. Confidence: confirmed from source.

possible_cover: R-NX2GG (an exception R-G9KB0 names): 'A control the screen still shows after its target changed may be
used, as long as the helm refuses what is no longer valid or the result is trivially undone (accepted)'. The switch can
be pressed again, so the maintainer may read it as covering this. I do not think it does: its examples are a stale
question the helm refuses and a pin drag, and a permission can be used by an agent before the user notices. R-5NHH8
covers an action 'before the screen updates ... carried out as delivered'; here the screen has updated and the press is
reinterpreted.

proposed_drop: none

# Closing a covering question before a queued switch to Agent draws can lose the launcher's safe focus return

Reviewed commit: 023bc9ac4bb112dee20900d2e6be1bb695e95a7f

## TLDR

When Keep sessions running disappears under a dialog, closing it during a template update can leave the next Enter on an
unintended launcher control.

## Details

Review focus-2/l12 at 023bc9ac4bb112dee20900d2e6be1bb695e95a7f

Further source validation establishes the old-frame dismissal route. templates/dispatch.rs:474-497 hands the shortcut to
the open launcher. A template can wait on the catalog in a Command draft
(crates/gui/farhelm-gui/src/launcher/view.rs:1518-1554,626-665). With an unfinished session message the quit question
can cover that launcher while the warning has focus (desktop/quit.rs:94-114,219-272). A host update removes the button
(launcher/view/placement.rs:451-483). The catalog answer switches to Agent while covered and replaces the fallback with
More options at launcher/view.rs:1655-1663. A pointer Cancel released before the new frame uses the old question
(vendor/gpui/src/window.rs:7174-7208 versus key dispatch at 7254-7257). prompt.rs:956-976,1069-1072 exempts Cancel from
presentation checks and closes immediately. layers.rs:1965-1973 passes the replacement to focus::return_to. Command has
no More options (launcher/view.rs:4049, launcher/view/more_options.rs:300). focus.rs:2751-2755 filters out that
not-yet-drawn target, so lines 2772-2817 cannot retain it for recovery. With the opener gone, ordinary recovery at
3045-3054,1887-1913 uses the nearest drawn control or container in the earlier Command frame instead of the required
More options (R-8A4M7, R-0ECGQ). The covered cases in launcher/environment_view_tests.rs:1444-1459 settle and use Escape
after the switch. Check the return preference across a pointer dismissal before the switched frame. Retain the pending
fallback for validation in the next frame even if absent in the old tab.

Suggested bucket: other, rare focus timing, no demonstrated destructive outcome. Confidence: likely, the lost preference
follows from source. The final control depends on geometry and whether the nearest control survives the redraw.

Possible coverage: R-ESBSE addresses removal by a template, here the host push took the warning away first.

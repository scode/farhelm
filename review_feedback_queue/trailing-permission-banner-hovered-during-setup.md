# A permission banner hovered during setup can stay indefinitely after a refused launch returns the form

Reviewed commit: 56d651cc75a8eed944f2a566468d53fbadfb136d

## TLDR

The permission warning and its whole-draft Undo can remain available long after the eight seconds expire, even while
editing away from the banner.

## Details

Review launch-14/l9 at 56d651cc75a8eed944f2a566468d53fbadfb136d changes the hold and resume logic. Blame traces the
retained hover listener to fbda5bf0d10632d9e4d2679bb564407cf21d6fd2. This is a pre-existing gap in the changed resume
condition, not a new hover listener.

Source only. In crates/gui/farhelm-gui/src/launcher, escalation_tests.rs:1064-1074 shows an agent switch with both
banner and setup answer. During Set up and launch, view/hook_question.rs:718-727 stops the timer and
view/escalation.rs:271-282 still records hover. If the pointer rests on the band when the save succeeds,
view/hook_question.rs:748-769,690 and view.rs:2442-2444,2518-2523 hide the form for launch without clearing hovered. Let
a frame without the launcher be drawn and the pointer move away before a refused create returns that same form via
launch.rs:1674-1721,1797-1825. vendor/gpui/src/window.rs:1174-1175,1250-1255,8651-8656 carries state for elements
accessed in the new frame only. The recreated band starts with false and only calls its listener on transitions
(vendor/gpui/src/elements/div.rs:3322-3368). Moving outside the band therefore sends no false to the retained true flag.
view/escalation.rs:139-151 keeps the timer paused until a new enter and leave. Clear cached hover on hide and let the
remounted listener report actual hover. Validation of the return path: Cargo.toml:291 selects vendored GPUI.
vendor/gpui/src/window.rs:4346-4355 finishes and swaps frames, then clears the old one. launcher/view.rs:1688-1694 keeps
the banner on refusal, and :232-241,1343-1352 starts New back on search, outside the banner. Only view/escalation.rs:279
updates the cached hover bit. The existing pause test at escalation_tests.rs:1110-1135 moves off the band before
settlement and exercises neither a successful setup followed by refused create nor remount.

Suggested bucket: other, a lingering warning with a longer than intended Undo window. Confidence: confirmed conditional
on the stated pointer and frame ordering from source, no runtime observation.

Possible coverage: R-2456G and R-V6FWR pause for actual hover, focus or setup save only. l8 addressed time hidden, not
stale hover once shown.

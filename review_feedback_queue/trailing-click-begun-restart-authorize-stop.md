# A click begun on Restart can authorize Stop and restart after a status push

Reviewed commit: 817a8a8b81f2969ebdd8d9db940cc198f7581c54

## TLDR

Work that starts while the user holds Restart can be stopped when the button is released. The user began the click
before the stop warning appeared.

## Details

Review hosts-2/l14 at 817a8a8b81f2969ebdd8d9db940cc198f7581c54 (original Restart with, pre-existing, guard added in
9e73f7585615757712d2a7bf4238d6f633e08a5c, still incomplete in 5df98fd7ae80391e9b616992608595f6370e132f)

Static source analysis under crates/gui/farhelm-gui/src/. launcher/view.rs:2965-2987 changes the verb when a waiting
agent starts background work. Lines 2016-2046 and 3626-3641 redraw consent with stop_working true but reuse wake and
revision marks because neither wake nor draft loss changed. vendor/gpui/src/elements/div.rs:3126-3134,3276-3309 retains
the down event and calls the new listener on release inside the same control. view.rs:4367-4398 uses stable
launcher-launch and action.shown(), allowing a newly presented stop warning to supply consent. Lines 2114-2124,2343 and
launcher/request.rs:954-977 propagate stop_if_running. Revision traces the consequence through
crates/farhelm-supervisor/src/service/core/direct_agents.rs:1263-1272,4319-4330,4392-4395. A working run can pass both
checks because they use the supplied stop permission. Compare R-45WFZ (prompt/CONTRACT.md:480-482) and
prompt.rs:941-957,1491-1502 which rejects a press begun before rewording. Verify by following an idle-to-working update
between down and release on the overlapping portion of the two buttons. Include stop and delete consent in the
before-press guard, keeping availability separate for model edits. Replace can likewise acquire permission for newly
live tabs. This is separate from the accepted identically worded failed-run case.

Suggested bucket: highest because a working process can be stopped without a fresh press. Confidence: likely, requires
the update to be presented before release and the pointer to remain over the button, not observed.

Possible coverage: R-6S5D7 explicitly withholds stop permission from plain Restart. R-XRNS6, R-MSEN9 and R-DT3YT govern
the press. R-2PHC8 covers a different same-text transition.

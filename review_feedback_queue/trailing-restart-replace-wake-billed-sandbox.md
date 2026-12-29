# Restart with and Replace with can wake a billed sandbox while its changed phase is scrolled out of view

Reviewed commit: 5df98fd7ae80391e9b616992608595f6370e132f

## TLDR

A sandbox can suspend while the user edits lower fields. Restart or Replace can then restart billing without showing the
change beside the button.

## Details

Review hosts-2/l8 at 5df98fd7ae80391e9b616992608595f6370e132f

Static source analysis. In crates/gui/farhelm-gui/src/launcher/view.rs:4076-4107 the destination sits at the top of a
scrollable form. view/host_picker.rs:399-422 wraps the phase there. view.rs:3626-3640 records wake consent on render
even when that field is above the viewport. The pinned phase at 4469-4482 is excluded for both modes by 2134-2138. The
button visibly draws only its verb (2965-2971, 4367-4377), though its accessible name includes the phase. Once a frame
passes, 2114-2124 and 4389-4398 accept the changed state and 2397,4650-4688 dispatch the wake. Compare
wake_tests.rs:1284-1338, which checks the field against the address box only. Verify by tracing a short, scrolled form
through a suspension push and the next presented frame. Include the phase in the pinned actions for source modes too,
keeping their existing consent guard.

Suggested bucket: other, a disclosure gap with potential billing impact when scrolled, no established loss of work.
Confidence: likely, actual clipping not measured. The change attempts to fix an existing gap and leaves this case
uncovered.

Possible coverage: CONTRACT/helm-connection.md R-XRNS6, CONTRACT/launcher-flow.md R-MQ2SJ specifically addresses New and
Clone. This is after presentation, outside the early input exception.

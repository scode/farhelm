# After confirming a leftover sandbox's Delete, nothing says that it is being deleted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Delete on a leftover sandbox in Settings and confirms. The question closes. The row still shows the
same state and the same button, now greyed, and so does every other row. Nothing says that a deletion has started, so
they cannot tell whether the confirmation worked.

## Details

`delete` sets only `self.deleting` (`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:413`). The row's label
and help come from the cleanup state in the last list that was read, and the next read happens only after the answer.
The status line says 'Checking…' for a refresh and never mentions a delete.

To verify, read `delete` and the code that draws a row. A fix shows 'Deleting…' on the confirmed row while the request
is out. The container list in Settings may have the same gap.

Confidence: confirmed from source.

Suggested bucket: `other`. The wait is bounded and the result shows in the end.

Possible cover: None found. The plan `sandbox-setup-recovers` changed only what is shown after the 20 seconds.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.

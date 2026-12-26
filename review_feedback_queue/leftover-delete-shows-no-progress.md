# Deleting a leftover container shows nothing while it runs

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user confirms Delete on a leftover container in Settings, Containers. The question goes away and the row is still
there, exactly as before. Its Delete button, every other Delete and Refresh turn grey without a reason. On a slow host
this lasts up to 20 seconds. The user cannot tell whether the click worked or the page is stuck.

## Details

Bucket: `other`. The wait is bounded and nothing goes wrong; only feedback is missing.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`Containers::delete` (`crates/gui/farhelm-gui/src/settings/containers.rs:339-381`) sets `self.deleting`. Rendering uses
that flag only to disable the row buttons (456) and Refresh (494). No status words exist for it, it does not record
which row is being deleted, and the disabled buttons keep their ordinary hover help. The helm answers within 20 seconds
(R-TV9YX).

The Tensorlake list shows 'Cleaning up...' on the row for the same act (`settings/tensorlake_sandboxes.rs:475`), and
R-DNXMR says this list follows that pattern.

Fix: remember the row being deleted and show 'Deleting...' on it as a status that a screen reader also hears.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: none that accepts it. Since the triage outcome `container-delete-drops-keyboard-focus.md`, the buttons
are busy instead of disabled, which keeps keyboard focus but still does not say what is running.

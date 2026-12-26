# Working through Trash by keyboard loses the place after each removal, and a host's total blinks

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a deleted checkout leaves the Trash list, keyboard focus moves to whichever control is closest, not to the next
checkout's button. While a host frees space, its total also changes to "Measuring…" and back every few seconds.

## Details

Bucket: `high` for clearing many checkouts by keyboard, `other` for the rest. No data is lost.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, which added these to a
finding about buttons that switched off, and lost focus, at every recheck of a host that is freeing space. That finding
is fixed: a recheck no longer pauses other hosts' buttons, a focused button keeps focus while it is unavailable, and
each checkout keeps showing its size (R-3N7MJ; `TRIAGE_OUTCOMES_ARCHIVE.md`, under this file's name). Its outcome
covered that only, so these points are what remains, and they have no decision of their own.

- Focus after the row goes. A pressed Delete now keeps focus as "Removing…" until its row leaves the list, and then
  focus goes to the closest control that can take it, as for any control that goes (R-KR9GC). The other entries' buttons
  are paused at that moment because the rows moved, so it is never one of them: it is a host's "Delete all on" button or
  one of the dialog's own. The review asks for the next entry's button, or the previous one's at the end of the list,
  without letting a held or repeated Enter act on it. Which control is closest in a typical layout was not worked out.
- The host's total still switches to "Measuring…" for the length of every recheck (`host_section` in
  `crates/gui/farhelm-gui/src/trash/dialog.rs`). A fix keeps the last total during a recheck on the same connection.
- A recheck asks the host to measure sizes while the dialog is open (`read` in `crates/gui/farhelm-gui/src/trash.rs`),
  though it only has to learn whether the removal has ended. Not measuring would shorten each read by up to the two
  seconds that the host may spend on it (`crates/farhelm-supervisor/src/checkout_trash.rs`), at the cost of sizes that
  are as old as the dialog's opening.
- Nothing says why a button does nothing while its host is being read: it keeps its ordinary hover help. The button that
  has focus also keeps its ordinary red outline, a Delete that was just pressed included, while the others turn gray,
  because an outlined button has no look of its own for "busy" (`Tier::DangerOutline` in
  `crates/gui/farhelm-gui/src/components/button.rs`). Giving it one also changes the permanent answers of other
  questions while they are busy.

`trash-total-turns-partial-while-reading.md` is about the dialog's own total during the same read.

Confidence: confirmed from source; not observed running.

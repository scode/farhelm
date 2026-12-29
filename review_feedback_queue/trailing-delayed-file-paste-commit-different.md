# Delayed file paste can commit a different recalled prompt and attach the file to it

Reviewed commit: c3967540ea92e281cd7677106229cb8dc058c879

## TLDR

Paste a file into a draft and press Up while Farhelm reads the clipboard. The file can land on the older message and
Down no longer restores the draft.

## Details

Review messages-15/l5 at c3967540ea92e281cd7677106229cb8dc058c879

Static trace in crates/gui/farhelm-gui/src/direct_agent/view.rs:7271-7298 starts the asynchronous read, 6175-6198 swaps
the shown draft, 7475-7494 bypasses the paste target check for files/images. Paste via file upload at 7519-7536 also
calls offer on live state. Lines 6963-73 and 7238-45 charge the shown choice and newly commit it as an edit, displacing
the original into history (6117-44). The earlier paste is handled like a fresh drop on the recalled message. R-PGWZB,
R-FSQB0 and R-1S9PD require separation. Track draft ownership from paste initiation through classification, route to
that draft or visibly refuse a stale target. Check both paths with a delayed clipboard read across Up and Down.

Suggested bucket: other, timing dependent and the original remains recoverable. Confidence: confirmed by source, no
execution.

Possible coverage: R-1S9PD describes offers accepted on the shown choice but does not address changing choices during a
clipboard read.

### Related report from messages-16/f1

Paste an image into a draft and browse to an earlier message while the clipboard is still reading. The file can attach
to the earlier message and Down no longer restores the original draft. The original is now in history.

Review messages-16/f1 at c3967540ea92e281cd7677106229cb8dc058c879

Static trace in crates/gui/farhelm-gui/src/direct_agent/view.rs:7289-7298 and 7475-7481. The asynchronous paste holds
its text target but calls offer for files without checking it. Paste via file upload likewise reads no draft identity at
7523-7536. Up at 6175-6202 can change which entry is displayed meanwhile. The new admission path 6965-6981 and 7238-7245
counts the currently shown entry’s slots and commits it as an edit at completion. Lines 6117-6144 move the original
draft to history and leave the newly admitted upload on the recalled message. The comment at 7456-7463 assumes files
never affect the walk, which #7119 changed. Compare R-F8PMQ, R-1S9PD and R-DT3YT. Tie each read to the initiating draft,
including an entry while browsing, and route to that owner or visibly refuse if it changed. Check both paste paths with
history navigation before clipboard resolution, distinct from navigation after upload admission.

Suggested bucket: other, incorrect attachment destination and unexpected history exit. The user can recover the original
with Up. Confidence: confirmed by source, no execution.

Possible coverage: messages-15 l5 overlaps the delayed clipboard admission path. R-5W6NH concerns editor text paste.
This concerns file admission after navigation.

Synthesis: Both attachment classifications at view.rs:7479 and 7534-7535 enter as ordinary files including pasted audio
files, not dictated recordings. Dictation enters separately at 6952-6959 and explicitly targets the set-aside draft via
6964-6981. R-FSQB0 requires keeping editing available. tests.rs:17081 tests a delayed text payload and
tests/undelivered.rs:613-632 tests an already admitted file. Neither covers navigation before file classification.

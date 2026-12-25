# Trash opened before the first answers says that it holds nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Open Trash right after the app starts, while hosts are still answering for the first time. Its header says "0 checkouts
· 0 B measured · partial on reachable hosts". Nothing there says that the trash is still being checked, so a user
looking for a deleted session's work reads that it is empty.

## Details

Bucket: `other`. A false status text with no effect on what is deleted.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, which added it to a finding
about the Trash button. That finding is fixed: while a host's first answer is awaited, the button now says "checking
hosts", or "found so far (still checking hosts)" once something is found (`TRIAGE_OUTCOMES_ARCHIVE.md`, under this
file's name). Its outcome covered the button only, so the header is what remains, and it has no decision of its own.

Location: the header's `summary` in `TrashDialog::render` (`crates/gui/farhelm-gui/src/trash/dialog.rs`), with the count
and sum from `crates/gui/farhelm-gui/src/trash/listing.rs`. A slow host can take up to 20 seconds to answer, and the
header reads this way until then. `Snapshot::known` (`trash/listing.rs`) already tells a first answer that is awaited
from a failed read, so the header can use the same distinction as the button.

`trash-total-turns-partial-while-reading.md` is about the same line's "partial" during a later read, when all sizes are
known. One change could settle both.

Confidence: confirmed from source; not observed running.

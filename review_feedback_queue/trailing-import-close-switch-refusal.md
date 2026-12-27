# A second Close after picking an import file can swallow a refused Tensorlake switch save

Reviewed commit: 449899e86dd27a6bafab60389bb34537dace9f6d

## TLDR

If a user changes a Tensorlake switch while the file picker is open, closes Settings, chooses a file and closes again,
Settings can disappear without showing that the change failed.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `config-1/l15` at `crates/gui/farhelm-gui/src/settings/editing.rs:1137`.

Source only. In crates/gui/farhelm-gui/src/settings/editing.rs:1325-1378 the first Close arms the section's receipt
against its own counter. settings/transfer.rs:729-742 takes back that close on file choice. editing.rs:1136-1141 drops
the pending state but leaves the section armed. Let inspection finish and cancel its question while the switch save is
outstanding. The next Close allocates a fresh zero counter but skips the armed section (1371).
operations.rs:1130-1141,1199 queues notification before settings/tensorlake.rs:192-204 defers the refusal via
editing.rs:230-237. The observer (settings.rs:1000-1004, editing.rs:1427-1435) therefore sees no outstanding operation,
no armed receipt for this close and no refusal. With no drafts it closes at 1419-1421 before the old callback can report
failure. R-NR1D5 requires staying on the refused page. Rebind receipts on a fresh close or detach the old ones when
taking back the close. Check the two Close presses around a file choice with the switch reply last. Additional source
validation: drafts.rs:163-169,193-197 clears saving synchronously, and settings/editing.rs:677-679 includes the key
form, not the switch, in the draft list. vendor/gpui/src/app.rs:2459-2484 processes Notify before the later Defer in
FIFO order, app/context.rs:893-907 invokes the observer synchronously. Inspection uses independent HTTP
(settings/transfer.rs:570), and a failed inspection also suffices without a question to cancel. The switch need only
remain pending through the second Close.

Suggested bucket: other, uncommon sequence and hidden failure.

Confidence: confirmed by source for this ordering, timing dependent.

Possible cover: none.

Proposed drop: none

# A host edit that waits for an update looks refused, and Cancel does not stop it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While a host is updating, the user gives it a new name and presses Enter. After 20 seconds the field is still open, with
a long red message that the change is still waiting. When the update ends, the new name appears in the list, but the
field and its message stay. If the user changes their mind and presses Cancel, the field closes on the old name, and
minutes later the host is renamed, or pointed at the new address, after all.

## Details

The helm answers a change that waits for a setup or update after 20 seconds with a timeout whose words say so
(`crates/farhelm-helm/src/hosts.rs:1134-1152`), and applies the change when the run ends. In the app, `Draft::settle`
treats it like any refusal: it keeps the typed text and stores the words as a refusal
(`crates/gui/farhelm-gui/src/drafts.rs:161-168`). `Draft::follow` then ignores the pushed value, because the field was
touched (`crates/gui/farhelm-gui/src/drafts.rs:148-154`), so the arrival of the new value clears nothing.

Cancel only drops the draft (`crates/gui/farhelm-gui/src/hosts/settings.rs:1020-1029`), and its help says "Keep the
current value" (1926). If the waiting change is refused in the end, only the log says so.

Fix: show this answer as pending and not as an error. Close the field when the pushed value equals the typed one, and
say on Cancel that the change is still queued.

Bucket: `other`. It takes an edit during an update, and the list shows the final state.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-MBSGY says that the change waits for the run and "lands when the run ends". Neither the message that
stays nor the silent Cancel is accepted there. `untouched-destination-save-reverts-pending-change.md` is a different
result of the same wait: saving the old value again undoes the change.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.

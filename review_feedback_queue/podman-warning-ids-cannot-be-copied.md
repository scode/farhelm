# The leftover Podman container warning gives IDs that cannot be copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a session ends, Farhelm may warn that it could not confirm that Podman stopped up to four containers. It gives
their IDs, 64 characters each, and says to remove them with `podman rm -f` and the ID. The text in the notification list
cannot be selected, and there is no Copy. The user must retype part of an ID or look the containers up again on the
host.

## Details

Bucket: `other`. Rare, and `podman ps -a`, which the message also names, lists the IDs on the host.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

The message is built in `crates/farhelm-supervisor/src/service/sweep.rs:52-69`. The list draws it with `entry_text`
(`crates/gui/farhelm-gui/src/notices_bell.rs:756`) as plain text that cannot be selected, and offers no Copy; Clear all
(565) is the list's one button.

Fix: add a Copy control to a notification entry, or make its text selectable. A shorter ID in the message would also
help, since Podman accepts an unambiguous prefix.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: none found for copying from the notification list.

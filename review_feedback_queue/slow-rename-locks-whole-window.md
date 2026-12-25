# Saving a rename on a slow host locks the whole window for up to 20 seconds

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A remote host's connection has silently died, or is very slow. The user renames a session there and presses Enter. The
dialog turns read-only, Cancel and Close grey out, and Escape does nothing. Because the dialog covers the whole window,
the user cannot reach any other session, including ones on healthy hosts, until the wait ends after up to 20 seconds.
Nothing in the dialog says that it is waiting for a host, or which one.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

While the draft is saving, the dialog's dismissal handler returns `Dismissal::Stay`
(`crates/gui/farhelm-gui/src/session_list/rename.rs:255-259`), cancel returns early (:496) and the buttons are disabled
(:529). The helm answers a rename within `HOST_REPLY_BOUND`, 20 seconds (`crates/farhelm-helm/src/sessions.rs:3961`).
When that passes, its message says the request is still being carried out (:3975), so the work does not depend on the
dialog staying open. A slow Restart or Replace, by contrast, shows a line naming the host and the time spent.

To verify, hold the reply to a rename in the editor's tests and send Escape.

Fix: let Cancel, Close and Escape close the dialog after a second or two and leave the outcome to the session's row, as
Stop does. At the least, say in the dialog which host it is waiting for.

Confidence: confirmed from source.

Suggested bucket: `other`. The wait is bounded and the situation is uncommon.

Possible cover: R-2N1JJ says no complexity is added to compensate for a slow remote host as long as the helm never
freezes. That accepts the slow rename. It does not discuss locking the rest of the app meanwhile, so this was not
treated as covered. R-SA17S makes Close follow Cancel's busy state and gives no reason for the wait.

# The failed-deletion line attaches the reason to the advice to retry

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Deleting a sandbox fails. Its details say that some of it may still exist and keep billing, and then "Click Retry to try
again: Tensorlake refused the termination". It reads as if a retry had been refused. The next line repeats the advice to
choose Retry. There is no Retry on the row. It is in the menu behind the three dots.

## Details

`deleting_detail(true)` ends with "Click Retry to try again" (`crates/gui/farhelm-gui/src/environment_ui.rs:794-808`),
and `host_evidence` adds a colon and the reason after it (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:449-454`).
`remedy` then adds its own sentence about Retry. The command exists only as a menu item
(`crates/gui/farhelm-gui/src/hosts/menu.rs:331-348`). The remedy for a disconnected host says it properly: "Choose Retry
from this host's menu" (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:733-735`).

`crates/gui/farhelm-gui/src/hosts/environment_tests.rs` and `crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs`
pin the joined sentence. Fix: take the advice out of `deleting_detail`, so that the reason follows the failure, and word
the remedy like the one for a disconnected host.

Bucket: `other`. It is clumsy wording in an uncommon state, though the user reads it when something may still be
billing.

Confidence: confirmed from source. Main has changed other parts of `environment_ui.rs` since then, not this text, as of
`f3cacd97a`.

Possible cover: R-4S0RT asks for the reason together with Retry. It does not fix this wording.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.

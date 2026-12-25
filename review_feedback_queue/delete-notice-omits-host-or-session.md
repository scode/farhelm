# A Delete's leftover notice does not say which host or session it is about

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with three SSH hosts deletes finished sessions on two of them. A notice says that the checkout at a path "was not
archived and stays where it is", or that Podman containers may still be running and should be checked "on the session's
host". Neither says which host that is or which session it was. Checkouts usually live under the same path on every
host, and the deleted row that named the host is gone.

A Delete that took long, or that an agent asked for, puts its notice in the bell. That one names the host, but not the
session.

## Details

Bucket: `other`. It needs a leftover, and with one host the answer is obvious.

The supervisor writes the texts and does not know its host's display name:
`crates/farhelm-supervisor/src/service/teardown.rs:926` and `965`, and `service/sweep.rs:62` for Podman. The helm
returns them unchanged for a prompt Delete. The window publishes them without the row's host or title, and `band`
(`crates/gui/farhelm-gui/src/session_list/delete_notice.rs:225`) draws them with nothing in front. The bell's title is
"Session deleted on HOST" (`crates/gui/farhelm-gui/src/rail_notices.rs:733`), and `NoticeContent::LateDelete`
(`crates/farhelm-proto/src/notices.rs`) carries only the detail text.

Fix: keep the host's name and the session's title when the Delete is sent, and show both in front of the notice, in the
band and in the bell. The planned work on the band (a list of notices) and on failed Deletes in the bell touches the
same code, so check what landed first.

Rules: R-BBMQG (`CONTRACT/sessions-delete.md`) requires the host in the bell. R-74JV4 requires path and reason. Neither
accepts leaving the host or session out.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.

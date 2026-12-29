# A takeover reported with a protocol mismatch leaves messages waiting for /clear instead of returning them

Reviewed commit: 9b6be1491a43e36ffad97134e49befa49dc8167b

## TLDR

If another installation takes over and updates the host while this desktop is disconnected, the desktop can show the
other owner yet keep the messages pending instead of returning them as unsent.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review messages/l3 at `crates/gui/farhelm-gui/src/session.rs:338`.

CONTRACT/hosts-connection.md R-FS03P and R-QPEP8 cover a version refusal naming another owner.
crates/farhelm-helm/src/manager.rs:5605 learns that owner and hosts.rs:135-154 publishes VersionSkew with other_manager.
crates/gui/farhelm-gui/src/session.rs:335-345 only handles OwnedElsewhere, so direct_agent/outbox.rs:379-390 never
returns this batch as required by direct_agent/CONTRACT.md:271. Compare the refusal paths with manager.rs:13621 and the
takeover test in direct_agent/tests/clear_hold.rs:547 onward. Pass confirmed ownership changes through both states,
distinguishing remembered names from a fresh report. Synthesis distinguishes fresh proof from a cached label. With a
clear pending, lose the connection, then have a second installation take over at the same version and update the
supervisor before the old helm reconnects. The first answer can be Skew with peer_owner_refusal, which
crates/farhelm-helm/src/manager.rs:5600-5629 stores and publishes without entering OwnedElsewhere.
CONTRACT/hosts-connection.md:122-137,675-679,696-715 covers this. The update help in
crates/gui/farhelm-gui/src/hosts/update.rs:455-480 consumes the alternate field when Update is offered. The return path
at drafts.rs:542-555 is skipped. direct_agent/outbox.rs:286-296,380-390,504-523 leaves Held eligible for a later
decision rather than making it Returned immediately. The unavailable card can still copy Held as unsent
(outbox.rs:118-129, view.rs:1662-1682). The missing transition affects recovery in the editor/history. A subsequent
OwnedElsewhere would resolve it. No proof of a send to another conversation. Tests in
direct_agent/tests/clear_hold.rs:569-582,642-666 use explicit ownership or transport failure only. A fix must
distinguish fresh owner evidence for this host from a remembered tag or a different installation at that address.

Reviewer priority — other, delayed recovery. No later unintended send established. Confidence: confirmed from source for
the missing return on this report.

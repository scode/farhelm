# Updating a reinstalled machine works but ends as failed, with advice that cannot help

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user reinstalls a server at the same address and chooses Update, which does put Farhelm back. The run still ends as
failed: the message says that the machine reports a new identity, to adopt it or fix the destination, and then 'rerun
provisioning to continue'. Re-run is offered in the menu and is refused every time until the user has chosen Adopt.
Nothing said beforehand that the old installation was gone.

## Details

`fail_action` (`crates/farhelm-helm/src/provisioning/service.rs:3930-3936`) appends the advice to run again to every
failed setup or update, whatever the cause. `attach_refusal` (483 to 533) has already written the right remedy into the
reason. The same suffix follows 'Remove that host or change this host's destination, then choose Retry', 'Use Take over
in Hosts first' and 'Sign-in needed. Use Sign in ...'.

`require_update_trusted` (about 3705) then refuses the rerun. Planning goes ahead when nothing answers
(`ProbeObservation::Absent`) and does not mention that the previous installation is missing.

Verify: use a backend that first reports no supervisor and then a new identity. Fix: leave out the advice to run again
when the failure names its own remedy. For this case say that Farhelm was installed as a new installation without the
old sessions, and to choose Adopt.

Suggested bucket: `other`, because the host's row states the right remedy and the update itself loses nothing.

Confidence: Confirmed from source; the composed message was not seen on screen.

Possible cover: R-NEN0F explains why a changed identity is asked about and uses a wiped machine as its example. It does
not cover the contradicting advice.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.

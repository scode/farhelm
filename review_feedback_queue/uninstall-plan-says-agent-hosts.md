# The uninstall plan speaks of "terminal and agent hosts", which are not hosts

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with five hosts uninstalls Farhelm from one. The numbered list says "Stop the supervisor and its terminal and
agent hosts". In this app a host is a computer in the list, so they stop to work out which other hosts will be affected.
The line also does not say in plain words that terminals still open on this machine will end.

## Details

The step's name is at `crates/farhelm-helm/src/provisioning/plan.rs:401-405` for a Mac and 431-435 for Linux, and it is
shown again as the running step. `crates/farhelm-helm/src/provisioning.rs` has a test that pins the text.

Fix: for example "Stop Farhelm's background service and any terminals it still has open on this host".

Bucket: `other`. It is wording only, in a question about removing software.

Confidence: confirmed from source. How users read it is a judgment. Main has changed nearby uninstall texts since then,
not this one, as of `f3cacd97a`.

Possible cover: R-D9RM5 describes the step ("any terminal hosts and agent hosts are ended"). It does not require these
words in the question.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.

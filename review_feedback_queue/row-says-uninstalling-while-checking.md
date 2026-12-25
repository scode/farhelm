# The host's row says "Uninstalling…" before the user has confirmed anything

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Hosts, the user picks Uninstall to see what it would do, expecting a question. The menu closes and the row reads
"Uninstalling…" for as long as the check takes, which can be 20 seconds. There is no Cancel. It looks as if a slip of
the mouse has started removing Farhelm from the machine. Then the question opens after all.

## Details

`progress::status` (`crates/gui/farhelm-gui/src/hosts/progress.rs:317-320`) maps every request of an uninstall to
`Status::Pending(Run::Uninstall)`. Asking for the plan and confirming it are both `Work::UninstallHost`
(`crates/gui/farhelm-gui/src/hosts/uninstall.rs:101-121`), so the row cannot tell them apart. A setup probe has the same
problem: it reads as setting up while a Re-run is only being checked.

`crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs` (about line 253) pins the word before the plan has arrived. Fix:
say "Checking host…" while the plan is being made. Update needs no change, since its click is the authorization.

Bucket: `other`. It is a false alarm. Nothing has been removed.

Confidence: confirmed from source and tests. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-ZCG2R (`CONTRACT/hosts-provisioning.md`) says that the row shows the progress. It does not give these
words or accept them.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.

# A new sandbox or container cannot be cancelled once its setup has started

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches into a new sandbox or container, or creates a sandbox in Add host, and notices at once that they chose
the wrong recipe. The progress pill has no Cancel. In Hosts, Delete sandbox or Delete container is greyed out while
setup runs, without saying why. The recipe cannot be deleted either while the new host uses it. The user waits through
minutes of work, billed for a sandbox, only to delete the result.

## Details

`offers` (`crates/gui/farhelm-gui/src/hosts/offers.rs`, line 620) enables Delete only while the host is idle, and the
menu item keeps its ordinary description when it is disabled. The pill takes no input by rule (R-E733N,
`crates/gui/farhelm-gui/src/launcher/pill.rs`). The launch runs to its end in its own task
(`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:577`), and Add host's setup does too (line 1191). Cancelling
exists only for recipe deletion, which stops image and snapshot work at its next step.

Fix: a Cancel in the launch's progress and in the host's menu that stops at the next safe point and runs the cleanup a
failed launch already has. Until then, say on the disabled Delete that it waits for setup to finish.

Confidence: confirmed from source. Suggested bucket: `other`, because it costs time and a small bill, and a failed
launch cleans up after itself.

Possible cover: R-EDWSR and R-0QNVS say that closing the client does not cancel a launch. They do not say that a launch
cannot be cancelled on purpose. Related: `environment-launch-blocks-all-launches.md` and
`snapshot-build-cannot-be-stopped.md`.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.

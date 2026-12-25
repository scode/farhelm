# Re-run on the sandbox left by a failed launch builds a billed sandbox that no launch can use

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A launch into a new sandbox fails and Farhelm cannot delete the sandbox, so it stays in Hosts. Its menu offers Re-run,
described as trying the failed setup again. The user confirms the charges, and minutes later the setup completes. No
session starts, and the sandbox is not in the launcher's host list. The user has paid for a sandbox that can only be
deleted.

## Details

A launch's run is recorded with the operation `Add` (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:315`), and
the app offers the setup rerun for any failed `Add` (`crates/gui/farhelm-gui/src/hosts/offers.rs:593`). The rerun has no
session to create. The launcher leaves out hosts that belong to a session
(`crates/gui/farhelm-gui/src/launcher/view/host_picker.rs:131`), and the helm refuses ordinary creates there (R-QNERE).
The rerun's question says only "If the sandbox has no sessions, delete it in Hosts."

The test `setup_retry_on_a_leftover_session_owned_row_keeps_the_idle_timeout`
(`crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs:2445`) pins that such a rerun completes. The queued plan
`sandbox-setup-recovers` will offer the rerun after a restart too, also for a session's own sandbox, so more users will
meet it.

Fix: do not offer a rerun on a session's own host that has no session. Offer Delete sandbox alone and say to launch
again.

Confidence: confirmed from source. Suggested bucket: `other`, because it needs a failed launch and a failed cleanup, and
the bill is small.

Possible cover: R-QNERE, R-KGN2Y and R-HW2HV describe this rerun's limits and lifetime. None says that offering it is
useful or accepted.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.

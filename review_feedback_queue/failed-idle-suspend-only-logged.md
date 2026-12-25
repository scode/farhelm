# When automatic suspension of an idle sandbox fails, only the log says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user relies on Farhelm to suspend an idle sandbox after 30 minutes. They have cleared or replaced the Tensorlake
key, or the old one has expired. The sandbox stays connected and looks healthy. Each time the timer runs out, Tensorlake
or Farhelm refuses the suspension, Farhelm writes a line to its log, and the timer starts again. In the morning the
sandbox is still running and billing, and nothing says that suspension was tried and refused.

## Details

`Timers::finished` in `crates/farhelm-helm/src/environment/auto_suspend.rs:184-215` handles the error with a warning in
the log and arms a fresh interval. No host state and no notice is published. The test
`a_provider_refusal_rearms_a_full_interval` (`:334-370`) pins this for a missing key. The connection to the sandbox does
not use the API key, so nothing else reveals the problem. The setting's help promises the suspension without a condition
(`crates/gui/farhelm-gui/src/environment_ui.rs:1679-1690`).

To verify, follow the error from the suspend call. A fix shows the last failed automatic suspension on the host, or as a
notice, with its reason and a Suspend button, and clears it on success.

Confidence: confirmed from source.

Suggested bucket: `high`. Charges go on without a signal, in the feature that exists to prevent them. The trigger is
uncommon.

Possible cover: R-6HA0W and R-4EN7D specify that the failure goes to the log and that a new interval starts. Neither
gives a reason or calls it accepted. R-0GZCQ asks every failed operation to show a concrete error.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.

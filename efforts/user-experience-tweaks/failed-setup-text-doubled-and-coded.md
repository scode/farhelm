# A failed host setup or update prints its error twice, in code words, with advice that names no control

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When setup or an update fails, the row shows a message such as 'step 3 (install-farhelm) failed: ...; rerun provisioning
to continue' under the failed step, and the identical message again below the steps. 'install-farhelm' appears nowhere
else in the app, and there is no control called provisioning; the menu item is Re-run. If Farhelm's own check before the
first step fails, for example because the host stopped answering, 'Create directories' is marked as failed although it
was never tried, and the user goes looking for a permission problem.

## Details

`fail_action` (`crates/farhelm-helm/src/provisioning/service.rs:3921-3955`) builds one string from the step's number,
`action.label()` (the code-like name, `crates/farhelm-helm/src/provisioning/plan.rs:313-335`), the error and the remedy,
and stores it on both the step and the run. `run_section` (`crates/gui/farhelm-gui/src/hosts/progress.rs`, about 560)
draws both.

`finish_preflight_failure` (`crates/farhelm-helm/src/provisioning/service.rs:3813-3835`) marks the first step as failed
and repeats the message on the run. `finish_use_as_is` (3740 to 3759) puts one sentence on every step and on the run.

The app's test for this (`crates/gui/farhelm-gui/src/hosts/tests.rs`, about 964) uses a short step reason and a
different run message, which the helm never sends, so it hides the repetition.

Verify: read `fail_action` and `run_section`. Fix: keep the bare reason on the step, let the run's message say what to
do with the control's name ('Choose Re-run in the host's menu'), use the step title that the row shows, and put a
failure before the first step on the run only.

Suggested bucket: `high`, because this is the text a user depends on when their first host fails, and it points to the
wrong step when the check before the run fails.

Confidence: Confirmed from source.

Possible cover: R-ZCG2R asks for the failed step and its reason. It does not accept the repetition, the code name or the
wording. `helm-errors-quoted-as-host-stderr.md` concerns only the 'host stderr' label.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.

Check the Tailscale machine mismatch on both setup and Update. When the reason already says to choose Retry,
`fail_action` must not also append a generic instruction to choose Re-run. If recovery really takes both actions, say
which comes first.

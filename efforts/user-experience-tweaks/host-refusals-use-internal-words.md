# Setup and update messages talk about plans and probes the user never saw

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Update starts on one click, with no plan to see. If the host has changed by the time the work begins, the user reads
'the host changed since UPDATE planning ...'. Nothing in the app is called a plan. Other messages say 'probe again' or
'Start the check again'. A setup that found Farhelm already running ends well with 'ADD used it as-is' under every step.

## Details

In `crates/farhelm-helm/src/provisioning/service.rs`, see 649 ('UPDATE requires a verified identity'), 3666 and 4281
('ADD used it as-is'), 3772 and 3833 ('changed since UPDATE planning'). 'Probe again' is still in
`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1219`. 'Start the check again' appears in
`crates/farhelm-helm/src/provisioning/http.rs:28` and 35 and in
`crates/farhelm-helm/src/provisioning/setup_sign_in.rs:517`. The app draws them as sent.

'This plan is no longer valid or was already used. Start the check again.' appears after Farhelm restarted while an
Uninstall question was open, because plans live only in memory.

Fix: say what happened and which control to use, for example 'Farhelm was already running on this host, so nothing was
installed' or 'Choose Update again'.

Suggested bucket: `other`, because the situations are uncommon and nothing is lost, though the text then leaves the user
without a way on.

Confidence: Confirmed from source for the texts and that they are shown. How often a user meets each one was not
established.

Possible cover: R-0GZCQ asks for concrete, actionable errors. `plans/queue/host-updates-land-safely.md`, PRs 3 and 4,
reworded the refusals for a changed or duplicate identity and the 'host stderr' label, and not these.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.

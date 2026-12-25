# Setup and update messages talk about plans and probes the user never saw

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Update starts on one click, with no plan to see. If the host has changed by the time the work begins, the user reads
'the supervisor identity changed after UPDATE planning ... Plan again.' Nothing in the app is called a plan, and
choosing Update again is refused, because what helps is Adopt or a corrected destination. Other messages say 'probe
again' or 'Start the check again'. A setup that found Farhelm already running ends well with 'ADD used it as-is' under
every step.

## Details

The texts are in `crates/farhelm-helm/src/provisioning/service.rs`: 547 ('UPDATE requires a verified identity'), 3321
and 3777 ('ADD used it as-is'), 3425 and 3490 ('changed since UPDATE planning'), 3441 to 3442 ('Plan again.') and 3587
('discard this plan and plan again'); in `crates/farhelm-helm/src/provisioning/http.rs:28` ('probe again') and 33
('Start the check again'); and in `crates/farhelm-helm/src/provisioning/setup_sign_in.rs:439`. The app draws them as
sent.

'The provisioning plan is unknown or has already been used; probe again' appears after Farhelm restarted while an
Uninstall question was open, because plans live only in memory.

Tests pin some of the wording ('identity changed after UPDATE planning' and 'Plan again' in
`crates/farhelm-helm/src/provisioning.rs`, about 4621). Fix: say what happened and which control to use, for example
'Farhelm was already running on this host, so nothing was installed' or 'Choose Update again', and for a changed
identity name Adopt and the SSH destination.

Suggested bucket: `other`, because the situations are uncommon and nothing is lost, though the text then leaves the user
without a way on.

Confidence: Confirmed from source for the texts and that they are shown. How often a user meets each one was not
established.

Possible cover: R-0GZCQ asks for concrete, actionable errors. `identity-refusal-shown-as-host-error.md` and its plan
reword the refusals for a frozen or duplicate identity (service.rs, about 3705 to 3740) and the 'host stderr' label, and
not these.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.

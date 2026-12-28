# A Launch press that applies a highlighted model can drop a waiting template and still launch on release

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A Launch press that applies a highlighted model can drop a waiting template and still launch on release

## Details

### Source from `launcher/l8`

Change under review: f49354cd2a7529209fb156c3a3f43a6b6968bc5c

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:1239`

Source inspection only. Paths under crates/gui/farhelm-gui/src/. Use the state in templates/dispatch_tests.rs:1977–2001
(existing model, pending family word, queued template, Down highlights default). Instead of the second shortcut,
mouse-down on Launch settles the highlighted default via launcher/view/model_field.rs:261–268,444–473,506–510,617–623.
This changes the draft and drops the batch via launcher/view/model_field.rs:504–509 and
launcher/view.rs:1198–1200,1218–1229. A frame while held presents the line (launcher/view/search.rs:868–873). At release
launcher/view.rs:3537–3550 checks only applied batches, so revision zero passes at 1728. press_at at 1779 tests only
whether the line is shown now, then submit clears it at 1887 and can send the otherwise complete draft. R-4VP47 forbids
launching on that same press. Require the notice to have been shown before mouse-down using prompt.rs:1272–1275. Check a
held click like the applied-template test, with a waiting template instead.

Suggested bucket: other, uncommon order can start a session without intended setup

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none

Revision: verified the default row calls changed directly. The held click precedent is templates/dispatch_tests.rs:2262.

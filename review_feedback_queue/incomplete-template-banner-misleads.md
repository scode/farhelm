# The banner about an incomplete template names nothing missing, and appears when nothing is missing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A template that cannot start by itself opens New with a line such as "web needs a few more settings before it can
launch. Fill them in above." It does not say which settings. Six seconds later it is gone, and the grey Launch button
gives its reason only when the user points at it or presses it.

For a template that sets only a model, the line is wrong. Farhelm works out the agent from the model, the form is
complete, and the button already reads "Launch Codex". The user looks for a missing field that does not exist.

## Details

`on_the_page` (`crates/gui/farhelm-gui/src/templates/dispatch.rs:408-441`) decides from the templates' own fields
(`stacked_quick_launch_eligible`, `:422`) before the model catalog has filled in the agent. `pick_from_switcher` decides
just as early, with the comment "Whether the template can launch on its own does not depend on the catalog" (`:330`),
which is untrue here. The test `a_model_only_template_picks_its_agent_type_from_the_catalog` in `dispatch_tests.rs` pins
the banner together with the complete "Launch Codex" button.

`incomplete_banner` (`crates/gui/farhelm-gui/src/templates/dispatch.rs:362-390`) uses only the template's name, and the
banner shows for six seconds (`crates/gui/farhelm-gui/src/launcher/view.rs:314`). New already knows the exact reason:
`launch_refusal` (`crates/gui/farhelm-gui/src/launcher/view.rs:1425`) answers, for example, "Choose an agent or shell
before launching".

Fix: after applying, ask New's own check whether the draft can launch. Show the banner only when it cannot, put that
reason in it, and keep it until the draft is complete. Launching a model-only template directly would be a larger change
that the rules on eligibility do not allow today. Verify with a template that sets only a host and one that sets only a
model.

Confidence: confirmed from source and the existing test, not run. Suggested bucket: other; the reason is one press away.
Possible cover: R-S53ZM, R-4FH5Z and R-KANNM specify the banner, its wording and its six seconds, and R-N1B4X and
R-AFV1Z the coarse eligibility rule. None accepts the false case or the missing detail.

Source: the whole-product user-experience review of the commit above; source analysis only.

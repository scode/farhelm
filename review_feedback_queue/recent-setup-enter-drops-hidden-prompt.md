# Enter on a recent Goose, Pi or shell setup launches at once and loses a prompt typed earlier

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user writes an initial prompt with Claude chosen, then decides to use an earlier Pi setup. Only Claude's setups are
listed, so they press Reset choices, which brings back the full list and hides the prompt box. They press Down to the Pi
setup and Enter. The launcher closes and Pi starts with nothing to do. Pi cannot take an initial prompt, the launcher
never says so, and the text is gone.

## Details

`LaunchDraft::reset_choices` (crates/gui/farhelm-gui/src/launcher/draft.rs:1001-1019) keeps the prompt in the draft
while the prompt box is drawn only for a chosen agent that takes one (crates/gui/farhelm-gui/src/launcher/view.rs,
`prompt_offered`). Enter on a highlighted recent setup fills the draft and calls `press_at` in the same step
(crates/gui/farhelm-gui/src/launcher/view/search/start.rs:154-161), so the filled form is never shown. `active_prompt`
(crates/gui/farhelm-gui/src/launcher/request.rs:608) leaves out the prompt for Goose, Pi, custom agents and shells
(`supports_initial_prompt`, crates/farhelm-proto/src/launch.rs:351), and nothing reports it. An accepted launch discards
the launcher and its draft.

The review first described this without Reset choices. That route does not exist: while an agent is chosen the list
holds only its setups (crates/gui/farhelm-gui/src/launcher/view/recents.rs:40-49). Switching by hand to Pi first and
then taking one of its setups reaches the same loss, with the prompt box already gone from the form.

To verify, type a prompt with Claude, press Reset choices, press Down to a Pi setup and Enter, and read the request.

A fix would, when a typed prompt cannot be sent, only fill the form and say that this agent takes no initial prompt.

Confidence: confirmed from source. Bucket: `other`; the steps are uncommon. Unsaved form input is not user-owned work
under the queue's bucket rules, which keeps it out of `highest`, though a long prompt is not retyped in a moment.
R-Q6GC6 specifies that Enter launches and R-0Z8G0 that these agents have no prompt box; neither accepts the silent loss.
This finding came from the whole-product user-experience review and was read from source, not run.

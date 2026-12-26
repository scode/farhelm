# The recipe editor does not tell subscription users what to choose

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You use Claude Code or Codex with a subscription and write your first recipe. The form says "Choose how each agent signs
in" and offers None or API endpoint. None sounds as if the agent will not be signed in, and you have no endpoint.
Nothing says that None is your choice, or that you will sign in to the agent inside each new sandbox or container. You
either look for a login option that does not exist, or are surprised by the sign-in prompt in every new environment.

## Details

The Agents card's text is at `crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:442`, the per-agent help
at `:95` and `:107`; they speak of endpoints and restarts only. None's explanation is a hover text, "Don't configure
sign-in for this agent" (`crates/gui/farhelm-gui/src/settings/named_credentials.rs:105`). The website says it plainly in
the Tensorlake sandboxes guide: leave the agent on None and sign in directly inside the sandbox, or carry your own setup
in a custom base.

Fix: put that sentence in the Agents card, for example "With a Claude or ChatGPT subscription, leave the agent on None
and sign in inside each new sandbox or container."

Confidence: confirmed from source for the wording; what each agent shows on its first start was not observed. Suggested
bucket: `other`. Possible cover: R-RCF9H and R-4GJDX settle that Farhelm offers no subscription login; neither accepts
leaving the form silent about it.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.

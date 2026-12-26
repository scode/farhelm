# The missing-effort message blames the agent instead of the model

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You switch to a model that takes no effort, or your default is one. Effort disappears from the strip above the prompt.
You run `/effort` and read "This agent doesn't have an effort setting." You may have set the effort in this same session
an hour ago. Nothing connects its absence to the model, so you conclude that this agent can't do it.

## Details

`Refusal::NoOption` (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:640-655`) is raised whenever the agent reports no
such setting at the moment, and its sentence always speaks of the agent. The rules already know the case: the
supervisor's direct agent contract says what to save "when the new model offers no effort option", and `R-GSEYX` in
`CONTRACT/harness-antigravity.md` says that Antigravity's Orchestrator models take none.

A fix, when the agent reports a model setting, is to say that the current model has no effort setting and that `/model`
can choose another.

Confidence: likely. The sentence and its condition are confirmed from source. It was not checked that Antigravity
(Farhelm) stops reporting an effort for such a model. `R-GSEYX` describes its command line.

Suggested bucket: `other`, a wrong explanation with nothing lost.

Possible cover: none found.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.

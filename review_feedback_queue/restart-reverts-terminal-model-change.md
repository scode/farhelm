# Restart of a terminal agent goes back to the model chosen at launch without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches Claude Code or Codex with a model chosen in Farhelm. During the work they switch to another model inside
the agent, for a harder task or to save usage. Later the host reboots, or they press Restart. The conversation comes
back on the model from the launch. Restart says only that it resumes this conversation. The user may continue for
several turns on a model they had left, paying more or getting weaker answers, until they notice the agent's own status
text.

## Details

The model and effort chosen at launch are part of the arguments that starting and resuming share
(`crates/farhelm-helm/src/launches.rs:585-603`). The expected resume arguments in that file's tests carry `--model` too
(for example 1895-1908). Restart's hover text is one fixed clause for every session with a saved conversation
(`offer_clause`, `crates/gui/farhelm-gui/src/session_list/restart.rs`, about 188). The website explains what Restart
keeps only for Antigravity (Farhelm), where Restart does keep `/model` and `/effort`
(`website/src/content/docs/docs/using/stop-restart-resume.mdx:208-212`), and a reader can take that for the general
rule. A session launched without a chosen model or effort passes neither and is not affected.

The smallest fix is to say it when the launch set a model or effort: "Uses the model and effort chosen at launch".
Leaving the arguments out on a resume would let the agent keep the conversation's own model, but needs a check for each
agent.

Confidence: confirmed that Restart passes the launch's model and effort and that nothing says so. The unverified premise
is that the argument wins over the model saved with the conversation. To verify, for each agent: launch with a model,
change it inside the agent, press Restart and read the agent's status. Suggested bucket: other, because the agent shows
its model and one command fixes it. It could be high if confirmed for the common agents.

R-QHC43 describes the opposite behavior for directly integrated agents only. R-2S4A6 is about changes made on purpose
through Restart with. Neither accepts this. Related: `replace-drops-mid-session-model-choice.md`. This came from the
whole-product user-experience review.

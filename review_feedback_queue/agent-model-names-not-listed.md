# An agent has no way to look up model names, and a short or misspelled one is accepted silently

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user says "start a codex session with sol". In the app, typing that short name picks the current model. On the command
line the same word is passed on as it is. No command lists the valid names, and a name Farhelm does not know gets no
remark. The user sees "sol" on the card, the word they used, and allows a session that may not be able to work.

## Details

`apply_template` (`crates/farhelm-proto/src/launcher.rs:1142-1168`) refuses a model only when the catalog lists it as a
current model of another agent type. A name the catalog does not know passes. The app's short names come from
`matches_family_word` (`launcher.rs:56`). `farhelm agent agents` reports only whether an agent type takes a model
(`agent_listing`, `crates/farhelm-helm/src/custom_agents.rs:271-294`), although the helm holds the catalog. A wrong
`--effort`, by contrast, is answered with the choices.

Fix: list each agent type's model names in `farhelm agent agents --json`. For a family's short name, suggest the full
name. An unknown name has to stay allowed, since new models appear before the catalog knows them, but a note on stderr
or the card would help.

Suggested bucket: `other`, because some agents accept their own short names, and the model is shown on the card.

Confidence: confirmed from source for what Farhelm accepts and prints. That the session then fails is likely; how each
agent treats such a name was not checked.

Possible cover: R-PZTP9 (`CONTRACT/launch-agent-options.md`) says that model words on the command line "are literal IDs,
with no family shorthand". It gives no reason and does not address the missing list.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.

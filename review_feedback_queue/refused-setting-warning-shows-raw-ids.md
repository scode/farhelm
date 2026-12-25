# Warnings about a refused setting use the agent's internal names

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You pick a higher effort from the `/effort` list and the agent refuses it. The warning says that the agent did not set
`thought_level` to some value. You never chose anything called that. If the agent instead accepts the change and keeps
another value, the warning does say "effort". In every case the choice is named by its internal ID and not by the name
you picked in the list.

## Details

Three warnings speak of a failed change. The agent's refusal prints the option's ID
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:3834-3842`), and so does the notice after lost output
(`retire_setting_changes`, 3008-3032). `setting_not_taken` uses `setting_label` (2831), which turns the ID into "model",
"effort" or the option's own name. All three print the ID of the choice. If the permission mode is refused at the start,
the word is "mode", while the strip says Permissions.

Google documents the option IDs `model` and `thought_level` ("Documented IDs, unreliable categories" in
`efforts/direct-agent-experience.md`), so the effort warning differs from the menu with the shipped agent.

A fix is to use `setting_label` in all three places and the choice's listed name where the menu has one, with the ID as
the fallback.

Confidence: confirmed from source for the words. How far the choices' IDs differ from their names in the shipped agent
wasn't checked.

Suggested bucket: `other`. The message can be worked out.

Possible cover: none.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.

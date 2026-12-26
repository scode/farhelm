# The slash command menu is silent to screen readers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A person using a screen reader types / in the prompt of an agent that Farhelm shows directly. A menu of commands opens
with /clear highlighted. Focus stays in the prompt, so nothing is spoken: not the menu, and not the row that the arrow
keys reach. Enter runs the highlighted command. Pressed straight after the slash beside an idle agent, it starts a new
conversation without a question. The only warning is the text of the menu row, which this user does not hear.

## Details

The finding also said that waiting prompts are deleted. That part is fixed: `/clear` now refuses while the agent is busy
or prompts wait, and changes nothing then (`R-BWGME`).

Bucket: `high`. The menu is close to unusable for these users, and an unheard Enter on a bare or partly typed slash
replaces an idle agent's conversation, which can usually be reopened. It was `highest`, uncertain, for the waiting
prompts. Likely: the missing link and announcement are confirmed from source, but no screen reader was run.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The menu is a popover that never takes focus (`direct_agent/slash.rs:73`, R-RWZ0K). Its rows have full names and a
selected state (`:2388-2495`), and tests pin those names, so the menu is meant to work with a screen reader. But nothing
connects the editor to the highlighted row, and the only status in the menu is the "No matching command" line
(`:2240-2300`).

Possible cover: R-CE2QH (`launcher/model/INTERNALS.md:52-57`) accepts the same gap for the launcher's model input and
explains it: the toolkit honours the link to a highlighted row only when an ancestor of that row has focus, which a
separate popover does not give. The rule does not mention this menu.

Verify by reading those places. Fix: until the toolkit allows the link, announce the highlighted command on a polite
live label with a value, once as the menu opens and again as the highlight moves. The quick switcher, recorded
separately, needs the same thing, so one helper could serve both.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.

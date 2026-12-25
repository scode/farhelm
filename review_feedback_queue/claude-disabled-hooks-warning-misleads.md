# When Claude's own settings turn hooks off, Farhelm warns in every session and never names the cause

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Claude Code has a setting that turns all hooks off, and companies can allow only their own hooks. Farhelm follows Claude
conversations through a hook, so for these users Restart never works. About a minute after the first prompt, every
Claude session shows a red notification that Claude should have reported by now. It says to check a custom command or
send feedback. The actual cause, a Claude setting, is never named.

## Details

Farhelm passes its hook to Claude through a settings argument that contains only hooks
(`crates/farhelm-supervisor/src/agent_kind/mod.rs:1828-1852`). According to Claude's documentation on hooks and settings
(read 2026-12-24), `disableAllHooks` set in the user's or project's settings then still applies, and
`allowManagedHooksOnly` blocks hooks that do not come from the company. Farhelm still treats the launch as one with a
hook, so the clock runs (`service/capture.rs:374`) and the general text is shown (`service/notifications.rs:203`,
`hook_silent_text`).

Neither setting is mentioned in the app, the rules or the guide, including the guide's list of common reasons why
Restart is unavailable (`website/src/content/docs/docs/how-it-works/agent-hook-injection.md`).

To verify, set `"disableAllHooks": true` in a private Claude configuration, start Claude through Farhelm and submit a
prompt.

Fix: add to Claude's notification that Claude's own settings may turn hooks off, naming `disableAllHooks`, and add both
settings to the guide's list. Overriding the setting from Farhelm would go against the user's choice, so better words
are the safer fix.

Suggested bucket: other. The settings are uncommon, though users who have them are affected in every session.
Confidence: likely. Farhelm's part is confirmed from source; the effect of the settings rests on Claude's documentation
and was not tried.

Possible cover: R-TPNTJ specifies the words of the notification and R-S25PS asks it to say what the user can do. Neither
accepts leaving this cause out.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.

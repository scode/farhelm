# Clicking the explanation of folder trust or hook setup turns it on

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On an agent's Settings page, the long text that explains what folder trust allows is itself the switch. Click anywhere
in it, to focus the window or to try to select a sentence, and trust is granted and saved. From then on repositories'
hooks and commands run without the agent's question on new launches. The only sign is the switch at the far right
changing.

The hook pages for Grok and Antigravity do the same with text that invites a click: it names the file to delete to
remove the hooks. Someone who turned hook setup off and presses on that path to copy it turns it back on, and the next
start of the agent installs the hooks again.

## Details

`agent_trust::block` passes the title and every paragraph of `agent.help()` as the switch's content
(`crates/gui/farhelm-gui/src/settings/agent_trust.rs:442-475`). `hook_settings::row` does so with the consent and
removal text (`crates/gui/farhelm-gui/src/settings/hook_settings.rs:28-55`), and its comment says that they "stay in one
click target". The paths are in `crates/gui/farhelm-gui/src/hook_setup.rs:115-123`. `Checkbox` makes everything it holds
the click target (`crates/gui/farhelm-gui/src/components/checkbox.rs:128-133`, `311-321`, `353-356`). Both switches save
at once (`R-2743Q`). Claude's caution box is already outside the target
(`crates/gui/farhelm-gui/src/settings/agent_trust.rs:490`).

A fix limits the click target to the title line and the switch, draws the paragraphs below as plain text, and makes the
paths selectable or gives them a copy button. The switch's accessible description can keep the full text.

Confidence: confirmed from source for the click target and the immediate save. How often people click in the text was
not established.

Suggested bucket: `highest`, uncertain. One click in explanatory text grants every repository the right to run its code
unasked on all hosts, which is a security consequence reached by a shown control. Against that, the switch visibly
changes, a second click reverses it, and the whole row shows a pointer cursor. If triage does not count an accidental
grant as a security impact, it belongs in `other`. For hook setup, files installed meanwhile have to be deleted by hand
on each host.

Possible cover: none. `R-ZASES` and `R-C8CGS` govern what the text says. The click target is explained only in code
comments.

This came from the whole-product user-experience review. It was read in source, not run.

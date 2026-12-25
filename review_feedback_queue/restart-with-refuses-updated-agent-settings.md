# Restart with refuses to apply a changed custom agent or trust setting until something else is changed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user moves their custom agent's program and corrects its command in Settings. Existing sessions keep the old command,
and the documentation says that "Restart with…" picks up the new one. They open it, see the same model and effort as
before, and the Restart button refuses with "Change a setting before restarting". They did change a setting, in
Settings. The only way on is to alter the model, the effort or another field they wanted to keep. The same happens after
turning on an agent's folder-trust switch.

## Details

`restart_refusal` (`crates/gui/farhelm-gui/src/launcher/request.rs:466-473`) refuses when the draft equals the baseline.
Both are launch selections that hold the custom agent's ID and not its command or abilities. Workspace trust is set to
none on both sides (`crates/gui/farhelm-gui/src/launcher/draft.rs:136`, `request.rs:590`). A change in Settings can
therefore never make them differ.

Once a restart is sent, the current registration and trust policy do apply (R-H4WEE, R-ZTZX0). Both are promised to the
user: `website/src/content/docs/docs/agents/custom-agents.md` says that Restart with picks up the updated registration,
and the trust switch's own help (`crates/gui/farhelm-gui/src/settings/agent_trust.rs`, `TRUST_LAUNCHES`) lists Restart
with among the launches it covers.

To verify, read those places; nothing was run. A fix allows an unchanged Restart with when the resulting command or
trust choice would differ from the stored one, or whenever the session can resume. Otherwise the refusal should say that
another field has to change.

Possible cover: R-RXD4A keeps the main action inactive "until a setting changes or a conversation is entered". It gives
no reason and doesn't mention changes made in Settings.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.

# A one-turn reroute can suppress the reconnect warning for a lost next-model selection

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

If Codex temporarily switches from model A to B and the user chooses B for future work, a dropped command can go
unreported. The next prompt still starts on A.

## Details

Review codex-5/l10 at 88d4fd3346988017f7e2ef337539e8392c5fb834

CONTRACT/harness-codex.md:269-274 separates a one-turn switch from a next-start selection. In
crates/farhelm-supervisor/src/direct_agent/codex/settings.rs:475-495,888-894 current can be the reroute B with no
pending choice, even though select at 599-640 would create a new pick against A. In
crates/gui/farhelm-gui/src/direct_agent/view.rs:6582-87 the command goes through action_notes.rs:14-21,167-198. With no
previous action, already_displayed suppresses tracking altogether. Lose the link before the command reaches the
supervisor, let the turn finish during disconnection (settings.rs:780-783 clears the reroute), and reconnect with A, no
pending pick. action_notes.rs:387-417 cannot warn even though the refreshed display no longer matches. GUI
CONTRACT.md:304-315 requires the unresolved note. Distinguish the thread default from a reroute when tracking settings,
or retain same-value model commands during a steerable turn through the next snapshot.

Suggested bucket: other, missing feedback on a lost choice, with the actual model visible on return. Confidence:
confirmed by static source.

Possible coverage: codex-4 l11 concerns parameters sent during clear, not reconnect evidence.

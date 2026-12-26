# Typing another agent's model, a new model ID or 'claude opus' in the launcher offers only to name the session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who has Codex chosen and wants Claude's Opus types "opus" in the launcher's command box, as they could with no
agent chosen. The only row, already highlighted, is "Set session name: opus". Enter names the session and Codex stays.
"claude opus", "opus high" and a model ID the list does not know yet end the same way. A user who does not notice
launches the wrong agent or model under an odd name.

## Details

Model rows are filtered to models the chosen agent offers (crates/gui/farhelm-gui/src/launcher/search.rs:725-731) and
past models to the chosen agent (crates/gui/farhelm-gui/src/launcher/search.rs:762), so an exact family word of another
agent matches nothing. The guard for family words (crates/gui/farhelm-gui/src/launcher/search.rs:649) applies only while
the model list is missing. Every query is compared as one string, so two choices typed together match nothing either.
The text then reaches the name fallback (crates/gui/farhelm-gui/src/launcher/search.rs:868-869), whose row is
preselected, unless a saved folder or recent setup contains it.

The Model field handles the first case properly by naming the agent that owns the model (R-0WA5C). The search treats
`grok` specially so that a missing model cannot "become a session name"
(crates/gui/farhelm-gui/src/launcher/search.rs:609-611), so the hazard was recognized for that one word.

To verify, call `search` with a loaded catalog, Codex chosen and the query `opus`; the result is one name row.

A fix would, before the name row, offer or name the owning agent when the text is or contains an agent, a model family
word or a known model ID.

Confidence: confirmed from source. Bucket: `other`; the row says what it does and the form shows the agent and model
before Launch. R-5N5HH, R-EYQVX and R-CZ78B specify the matching and the fallback and do not accept this consequence.
The queued `shell-chosen-search-cannot-switch-to-grok.md` notes `opus` only when a shell is chosen. This finding came
from the whole-product user-experience review and was read from source, not run.

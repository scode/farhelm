# An agent advertisement can rewrite literal text in a pasted slash prompt

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

An advertised command can turn literal text in a pasted prompt into hidden characters when you send it.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

I used highest because agent text replaces part of what the user sends without a selection. Treating this as a display
issue alone would put it lower.

Reviewer `slash/l47`, log line 112, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:479-482,514-529`

TLDR: An ordinary pasted prompt starting with a slash can be sent with a different first word, including invisible
characters supplied by the agent. This happens even in multiline text when the user never picked a command.

Details: At review crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:138-147 R-P8XKC says other slash text is sent “as
a prompt as typed”. crates/gui/farhelm-gui/src/direct_agent/slash.rs:186-197 keeps the menu off multiline drafts.
view.rs:1233-1242 falls back to typed, and slash.rs:479-482 calls agent_prompt even for text containing a line break. At
:514-529 it replaces the first word whenever it matches the displayed escape spelling of an advertised name, without
checking that Tab or recovery inserted it. A user can paste literal notation followed by whitespace and ordinary text.
Tip view.rs:2140-2150 leaves text paste with the editor, :1465-1499,1528-1551 sends the substituted text, and
crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,2753-2767 admits command names with presentation-unsafe
non-control characters. crates/farhelm-proto/src/text.rs:121-154 distinguishes those from literal notation. This needs
only one agent-supplied name. No history walk, restore, menu selection, race or assumption about a vendor's
interpretation. Preserve completion provenance for the word and decode only actual completions or escaped put-backs,
keeping literal user-authored input verbatim.

Check the same visible start from manual paste and Tab with an argument and with a newline. Highest for established
agent-controlled substitution of hidden text into a user submission across the trust boundary, not for hypothetical
downstream execution. If considered text fidelity alone the impact would be lower.

Bucket: highest.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: l10 uses two names and a recalled raw prompt.

R-3K9DF crates/gui/farhelm-gui/src/components/CONTRACT.md:167-170 says “completed into its prompt editor, or a command
name in a prompt put back there” is read back raw.

R-51AQN direct_agent/INTERNALS.md:301-315 likewise concerns completion and recall. Neither accepts rewriting unrelated
user input.

R-P8XKC at tip direct_agent/CONTRACT.md:171-182 retains the as-typed promise.. proposed_drop: false. Basis: cited source
and contract above. End-to-end check at pinned tip: with a live ready idle editor
direct_agent/view.rs:1369-1377,1407-1432 dispatch the changed bytes.
crates/farhelm-supervisor/src/direct_agent/acp.rs:1586-1597 forwards them into session/prompt and records them as
UserPrompt. No claim that a specific agent executes the word or that the originally typed literal was invisible. The
input can be ordinary visible text, including a literal notation prefix. The actual hidden substitution happens at
submission.

R-07RYQ CONTRACT/security.md:380-387 gives display context, the narrower sending guarantee is R-P8XKC. Retain highest
for submission integrity, with the bucket caveat above.

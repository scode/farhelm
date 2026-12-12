# A recalled command can put hidden agent text back in the editor

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Recalling a command can put invisible agent-supplied text into the prompt editor.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l3`, log line 51, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:548-557`

TLDR: An agent command can look safe in the menu but hide or reorder text when the user recalls it or a dropped send
returns to the editor.

Details: The host’s full command name goes into a prompt at slash.rs:444 via view.rs:1233-1242 or the click path at
1676-1679. Whitespace and Unicode format characters are admitted by
crates/farhelm-supervisor/src/direct_agent/acp.rs:2753-2767, transcript.rs:85-90 and
crates/farhelm-proto/src/direct_agent.rs:648-654,818-831 (tip). slash.rs:552-557 considers only the first
whitespace-delimited word and leaves the rest untouched, although the rest may still be the agent’s name.
view.rs:1570-1574,2581-2586 puts the result in the plain editor on history or put-back. A direction override following
an ordinary space survives even if the command is gone. This is a host display trust violation, not a claim of code
execution. CONTRACT/security.md:380-387 R-07RYQ explicitly includes this surface. components/CONTRACT.md:167-170 R-3K9DF
says “the agent's invisible or direction-changing characters never sit there unseen.” direct_agent/CONTRACT.md:142-153
R-67S0N does not exempt the rest of the command. Track the entire raw command and its display spelling separately,
handling old history safely too.

Check whitespace and withdrawal on both return paths.

Bucket: highest.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: The shipped click path slash.rs:770-781,823-826 supplies the full agent name
via :444 and view.rs:1941-1952. It never needs to pass through command completion or a user's raw text entry. The queued
prompt is already in history (:1814-1819), or :1416-1437 sends raw text and supervisor acp.rs:1587-1598 emits
UserPrompt, preserved at direct_agent/transcript.rs:379-387,673-679. Up (:1802-1805,1842-1855) restores through
components/text_input.rs:422-430 with no host escaping after editor_spelling. A known unsafe format character
(crates/farhelm-proto/src/text.rs:102-107) after a space is not a control character, so passes wire_id. Tests
direct_agent/tests.rs:5423-5449 only put one before the space. Ready r8's user_message_chunk path at acp.rs:2027-2032
can also feed history but is unnecessary. Host-controlled raw editor contents are established. Particular visual glyph
order, downstream execution, and prevalence with real vendors are not claimed. Keep highest for violating the display
trust boundary.

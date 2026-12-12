# Tab sends the displayed escapes of a multiword agent command literally

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Tab can send a multiword agent command using its displayed escapes, changing the command.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l24`, log line 68, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:518-528`

TLDR: A command selected with Tab can reach the agent with a different name than the same command selected by clicking.

Details: At tip crates/farhelm-supervisor/src/direct_agent/acp.rs:2753-2767 and transcript.rs:85-90 accept bounded names
with ordinary spaces and non-control format characters. In reviewed slash.rs:459-465 Tab escapes the whole name. For a
multiword name whose first word is not a built-in and whose second needs escaping, query at :186-197 closes the menu.
Tip direct_agent/view.rs:2072-2089,1926-1932 then :1465-1498 take the typed path. Reviewed slash.rs:514-529 compares
only the first word to the entire escaped name and returns the display string unchanged. A click at tip slash.rs:823-826
uses :444 and sends the raw name.

R-3K9DF components/CONTRACT.md:167-170 says “It is read back to the raw value when sent while the agent still advertises
it”.

R-51AQN direct_agent/INTERNALS.md:301-306 agrees. Preserve exact completed-name boundaries and identity until edited.
Compare the two control paths with unchanged ACP metadata, no recall or reattach (unlike l3/l10). No assertion that
particular agents offer such names or execute the altered spelling.

Bucket: other.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above.

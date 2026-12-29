# A visible control beside a tilde fence can disappear and end a literal code block early

Reviewed commit: be36ef95379b4dd1b83c1f0815902f6147b6582c

## TLDR

A line of code containing tildes and a control character can disappear from the reply and its copy. Later code can be
formatted as prose instead.

## Details

Review chat-4/l9 at be36ef95379b4dd1b83c1f0815902f6147b6582c

In crates/gui/farhelm-gui/src/direct_agent/transcript.rs:3512-3542, trim_start and after.trim() treat Unicode whitespace
as layout around a closing marker. U+0085 survives farhelm-proto/src/direct_agent.rs:2141-2150 and is visible content
under R-67S0N, as transcript.rs:3419-3425,3588-3590 explicitly note. When it precedes an otherwise matching tilde run in
fenced code, the parser closes the block, :3576-3580 skips the row entirely and :3637-3656 formats subsequent code as
prose. The shared table scan in table.rs:77-97 also resumes. Only ignore layout spaces and tabs around markers,
accounting for CRLF in the caller. Check the literal-code rule with visible whitespace on the line and a following
heading-like code line. This trim already affected backticks, but the change introduces the same effect for tildes.

Suggested bucket: other, rare rendering and copy error. Confidence: confirmed from source.

Possible coverage: R-Z6HX9, R-67S0N

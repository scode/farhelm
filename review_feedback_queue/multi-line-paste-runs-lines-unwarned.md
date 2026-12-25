# Pasting several lines into a simple prompt runs each line at once without a warning

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user copies a few commands from a web page and pastes them into a shell on an older server, meaning to look them
over first. The shell runs each line as it arrives, including a line they wanted to change. In current shells and agents
the same paste waits as one block, so the user has no reason to expect the difference, and Farhelm does not mention it.

## Details

`encode_paste` (`crates/farhelm-supervisor/src/grid_input.rs:231-259`) puts the markers for a bracketed paste around the
text only when the running program has asked for them. Without them the line breaks reach the program as if the user had
pressed Enter. The programs concerned are older versions of bash and simple prompts.

Fix: when a paste holds a line break and the program did not ask for bracketed paste, ask first and show the lines, with
a way to turn the question off.

Verify: in a terminal tab run a program that does not turn on bracketed paste, such as `cat` or an old shell, paste two
lines, and see both taken at once.

Suggested bucket: `other`. The user pasted the text themselves, and current shells and agents are not affected. It is
not `highest`, because what runs is what the user put in.

Confidence: confirmed from source. Which shells on users' hosts lack bracketed paste was not checked, nor was what other
terminals do; some are said to warn by default.

Possible cover: R-DMFXM (`CONTRACT/attachments.md`) lets tabs and line breaks through "whether or not the program asked
for bracketed paste" and gives its reason only for removing control characters. It does not mention that lines run.
R-XDFJ3 (`CONTRACT/terminal-core.md`) concerns terminal modes lost in an output gap.
`input-encoded-before-replay-ends.md` is about a program that did ask for bracketed paste, just after a supervisor
restart.

This came from the whole-product user-experience review at the reviewed commit. It was read from source, and nothing was
run.

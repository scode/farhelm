# Pasted text loses hidden control characters

A paste into a terminal now loses every ASCII control character except tab and line breaks (R-DMFXM,
`CONTRACT/attachments.md`). `using/work-in-a-session.mdx` says that plain `Cmd+V` "pastes text straight into the
terminal", which is no longer the whole story.

What a user can trip over: someone who pastes such a character on purpose, an escape sequence for example, does not get
it. **Paste via file upload** still keeps the exact text. The supervisor does the filtering, so a remote host has it
only once its supervisor is updated.

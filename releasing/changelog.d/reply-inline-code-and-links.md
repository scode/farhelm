---
kind: fixed
---

In a reply shown in the Farhelm interface, code that itself contains backticks keeps them, so a command such as
`` echo `date` `` reads and copies as the agent wrote it. A link with a missing closing parenthesis no longer turns off
the formatting and links in the rest of its line. A prompt with a recording no longer shows an empty first line when the
text after the recording has Windows line breaks.

(Findings `double-backtick-code-loses-backticks`, `trailing-inline-markdown-unclosed-link-whitespace-break` and
`trailing-prompt-parts-misses-crlf-after-instruction`, plan `direct-transcript-reads-right`.)

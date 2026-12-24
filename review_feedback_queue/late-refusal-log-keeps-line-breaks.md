# A remote host can add forged lines to the helm's log through a late refusal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a request runs past 20 seconds and then fails, Farhelm logs the host's own error text with its line breaks intact.
A compromised host could make the log show lines Farhelm never wrote.

## Details

Bucket: `other`. Integrity of diagnostics only; Farhelm takes no action from its log. It crosses a trust boundary, which
is why it could be read as security-impacting.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-sessions-2/l10`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-RJVZX covers session IDs only ('it is not a general validation framework for every
externally supplied value'). R-GZX6D promises escaping for the host manager's diagnostics only. R-JY959 accepts log
volume, not content. None accepts forged lines.

Location: `crates/farhelm-helm/src/sessions.rs:4098`

`log_late_failure` (`crates/farhelm-helm/src/sessions.rs:4081-4102`) logs reply = %text, where text is `log_excerpt` of
the response body (4076-4079, 400 characters, no escaping). `http_error` builds that body from the error chain
(`crates/farhelm-helm/src/lib.rs:1898-1899`), and a supervisor's refusal keeps its message verbatim
(`crates/farhelm-helm/src/client.rs:3071-3084`, 322-343). The locked tracing-subscriber 0.3.23 escapes ESC and other
control characters in its formatter (`fmt/format/escape.rs`) but passes newlines, so terminal control is not
established, only extra lines. The same module says peer-supplied values are 'escaped and bounded before it reaches a
log line, like every other peer-supplied value this process writes' (1714-1716), and `manager::peer_text` exists for it
(`manager.rs:816-851`). A host reaches it by answering any bounded request with an Error after 20 s.

Verify: read the paths above.

Fix: log `manager::peer_text` of the excerpt.

Confidence: confirmed that the text is unescaped here; that newlines survive the formatter is read from `escape.rs`, not
executed.

Possible cover: R-GZX6D (escaping promised for the host manager's diagnostics only), R-RJVZX (session IDs only), R-JY959
(log volume accepted, not content).

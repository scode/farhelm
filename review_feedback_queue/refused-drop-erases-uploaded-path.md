# A file refused by a disconnected terminal erases the only record of an earlier upload's path

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An upload finishes while the terminal is reconnecting, so the app shows where the file landed instead of typing it. If
the user pastes or drops another file before the terminal is back, that one is refused and the first file's path
disappears. Once the terminal reconnects, the refusal goes too and nothing is left on screen.

## Details

Bucket: `other`. The uploaded file is kept on the host and its path had been shown, but the path is then nowhere on
screen.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-files-2/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The code comment on `refuse()` calls the clearing deliberate for terminals ("as the old
app's refusal did"); no spec rule accepts it.

Location: `crates/gui/farhelm-gui/src/terminal/attachments.rs:922`

AttachedTerminal::offer() (attached.rs:1697) calls Attachments::refuse() when the terminal is not live or is inert.
refuse() (attachments.rs:922) runs self.lines.clear() before adding the refusal, dropping every earlier failure and
every not_typed() line ('... uploaded to \<path>'), which is where the user is given that path. live()
(attachments.rs:942) then removes the refusal on reconnect. voice_attach() (attached.rs:1837) takes the same path. The
two states coincide naturally: not_typed() lines are produced when the terminal is not ready, which is when the next
offer is refused. The direct agent's surface avoids this on purpose with refuse_preserving_failures(), whose doc says an
earlier failure stays 'until a drop or paste is admitted again'. The doc of the failure test at
attachments/tests.rs:1086 says the lines stay 'until the next paste that attaches something'; a refused one attaches
nothing. The refusal tests start with an empty strip, and going_live_takes_away_the_refusal_and_keeps_a_failure refuses
before the failure arrives, so no test covers this order.

How to verify: let an upload land with the link down, paste a file, reconnect: lines() is empty.

Fix: have the terminal use refuse_preserving_failures() too.

Confidence: confirmed from source, not executed.

Possible cover: the code comment on refuse() ('replacing the lines before it, as the old app's refusal did') says it is
deliberate for terminals; no spec rule accepts it. R-EDBS2 says an attachment must never disappear silently.

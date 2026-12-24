# An approval card can show two different commands or folders identically because some hidden characters are not escaped

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that hidden characters in text from hosts and agents are made visible. Some are not. An agent can ask
to start a session whose command or folder contains a character that draws as nothing, and the approval card then looks
the same as one for the ordinary program or path.

## Details

Bucket: `highest`. The user's approval can cover a different program or folder than the card appears to show. Uncertain:
the look-alike must already exist on the host, and a host that asks before YOLO launches refuses agents' command
launches (R-8C1PK). If that is judged to have no security impact, high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-launch-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-07RYQ promises escaping and excepts only raw terminal output. The exception for
variation selectors stands only in a code comment and its test. (CONTRACT/security.md R-07RYQ)

Location: `crates/farhelm-proto/src/text.rs:86`.

`HostText::from_host` (`crates/gui/farhelm-gui/src/host_text.rs:101`) escapes exactly what `is_presentation_unsafe`
(`crates/farhelm-proto/src/text.rs:86-119`) lists. Every direction-changing character is listed. Hidden ones are not all
listed: the doc comment above it says variation selectors U+FE00-FE0F and U+E0100-E01EF are 'deliberately NOT' there,
'although they render as nothing', because emoji carry them. Tests pin that choice for all text, not just emoji
(`text.rs:316-319` checks bare U+FE0F and U+E0100). `crates/farhelm-desktop/src/local_host.rs:130` already treats the
same gap as unsafe for installation identities and escapes all non-ASCII there; approval cards get no such treatment.
From general Unicode knowledge, not the repository, U+180B-180D, U+180F, U+2065, U+FFF0-FFF8 and U+E0080-E0FFF are also
hidden and absent. `CONTRACT/security.md` R-07RYQ says host text 'is escaped so invisible and direction-changing
characters are visible' and excepts only raw PTY output.

Route: an agent runs `farhelm agent create` or `farhelm spawn` with a command; `CommandLaunch::validate`
(`crates/farhelm-proto/src/session_launch.rs:163-191`) refuses only NUL and bad placeholder placement; the card draws
the command through boxed() (`crates/gui/farhelm-gui/src/approvals/model.rs:737-739, 817-881`). A template save uses the
same table (`launcher.rs:739`), so it passes there too.

Verify by comparing the match arms with the comment and the rule.

Fix: escape a variation selector unless it follows a character that takes one (never after ASCII), or use the stricter
identity() form for commands and paths; add the missing ranges; or state the emoji exception in R-07RYQ.

Confidence: confirmed for the table, the rule text and the route; likely for the visual result, which rests on the
code's own statement and was not observed.

Possible cover: R-07RYQ covers the subject but does not accept the exception; only the code comment and its test do.

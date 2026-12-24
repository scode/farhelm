# The test that input reaches only its own terminal misses tab input also sent to the agent

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If text typed into a shell tab were also sent to the coding agent, the test that promises to catch this would still
pass.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-hosts-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/terminal_tabs.rs:1456`.

`input_reaches_only_the_terminal_it_was_sent_to` (`terminal_tabs.rs:1408`) says in its doc that each transcript is
checked for the other's marker, because 'it arrived' and 'it arrived only here' are different claims. In the
tab-to-agent direction the command sent is "printf 'FORTHE%sONLY\\n' TAB" (line 1444), and the agent transcript is
checked for FORTHETABONLY (line 1456). That string exists only after a shell runs printf. The fake agent merely echoes
its input, so a duplicated delivery would appear as the literal command text with %s and never match. The assertion
therefore catches only leaked tab OUTPUT, not misdirected input, which is what the test's name and doc promise. The
agent-to-tab direction (sent at 1436, checked at 1460) works, because 'for-the-agent-only' is sent literally and the
tab's pty would echo it. Input delivered to the agent INSTEAD of the tab is caught, because the tab must print the
marker; only duplicate delivery is missed.

How to verify: compare the sent bytes with the asserted needle.

Fix: also assert that the agent transcript contains no fragment of the sent command, such as FORTHE%sONLY. No product
misrouting was found.

Reviewer's suggested bucket: other (test gap; no product defect is shown).

Confidence: confirmed from source.

Possible cover: none.

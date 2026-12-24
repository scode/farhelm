# A pending Claude question in a narrow terminal can be listed as idle

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the session pane is narrow, Claude can be asking the user a question while Farhelm shows the session as idle after
a moment. No waiting mark, sound or phone alert follows, so the user may not notice that the agent is stuck.

## Details

Bucket: `other`. It needs an unusually narrow pane, and the question is visible on opening the session. The missed alert
is the whole harm.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-agent-kind-3/l1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover for triage: R-HSP22 accepts that 'status may be wrong, especially at the
boundary between waiting and idle'. Against it, R-X67KB calls a clear, definite gap in reading Claude's activity a
defect.

Location: `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:950`.

With no input box on screen, ClaudeReader::read recognizes a dialog only by finding 'esc to cancel' in one of the last
two non-blank rows (screen_reader.rs:944 and :950). any_contains (:582) tests each row by itself. The comment on
CLAUDE_FOOTER_LINES (:896-897) says two rows are kept to cover a wrapped footer, but if the wrap falls inside the phrase
neither row holds it. The reading is then generic change counting (:953), which becomes Idle after three unchanged
samples. The captured question footer, 'Enter to select · ↑/↓ to navigate · Esc to cancel'
(tests/fixtures/screens/claude/2.1.319/waiting-question.txt), is 49 columns, and a word wrap at 39 to 48 columns splits
the phrase. Such widths are reachable: the main pane may shrink to 320 px (crates/gui/farhelm-gui/src/sidebar.rs,
MAIN_PANE_MIN_WIDTH), roughly 40 columns by estimate. The trust question has the same per-row test (:927-928), but its
shorter footer splits only at about 26 to 31 columns. Codex has the same per-row test (:1160), but its title also
signals that it needs the user. The Muse and Antigravity trust rules join rows before matching, so they do not have this
gap. No fixture or unit test has a Claude dialog with a split footer.

How to verify: capture Claude's question form in a terminal of about 45 columns and run the reader on it.

Fix: join the last rows with single spaces before looking for the footer phrases, and add a narrow capture.

Suggested bucket: other. It needs an unusually narrow pane, and the user can still see the question by opening the
session.

Confidence: likely. The matching gap is confirmed from source. Unverified premise: that Claude word-wraps this footer at
narrow widths rather than clipping it; clipping would also lose the phrase. No capture in the repository shows Claude
below 133 columns.

possible_cover: R-HSP22 and R-5TEBF accept that screen-read status is heuristic and may be wrong. R-X67KB says a clear,
definite gap in reading Claude's activity is a defect.

The reviewer read the reader source, the captured footers, the pane's minimum width and the rules above.

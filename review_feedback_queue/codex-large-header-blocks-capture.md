# A large custom Codex instructions file disables Restart for every conversation

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Codex copies a user's custom instructions file into the first line of every saved conversation. If that file is large,
the line exceeds Farhelm's 64 KiB limit, and Farhelm refuses every report for those conversations. Restart is then
unavailable, or still opens a conversation the session has left.

## Details

Bucket: `high`. Restart is lost, or opens an earlier conversation, for every Codex conversation of a user with a large
custom instructions file. No conversation data is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-agent-kind-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover, judged insufficient. (review_feedback_queue/FILTER.md, "Harm whose route
is not established in shipped code")

Location: `crates/farhelm-supervisor/src/agent_kind/codex.rs:211`.

CodexLocator::verify reads the header through read_first_line, capped at RECORD_PREFIX_BYTES = 64 KiB
(agent_kind/mod.rs:486, records.rs). parse_record fails with 'Codex metadata exceeds the record prefix bound' when no
newline falls inside the cap (codex.rs:207-211). Admission maps that to an InvalidRequest refusal before the store write
(service/core/vendor/codex.rs, locator.verify()), so the previous binding stays, and every later report for that
conversation fails the same way. lore/2026-10-08-supervisor-idle-cpu.md records a real header of about 23 KB, 22,026
bytes of it payload.base_instructions.text, so about a third of the budget is used before any customization; the same
file calls the cap a ceiling the header 'has since grown' toward. What the user sees: with no conversation stored, the
silent-hook notice (service/capture.rs:144) can appear about a minute after the first prompt, but its text blames a
custom command or asks for feedback. After a switch from an already captured conversation, that notice does not apply
and Restart keeps naming the old one.

Verify: compare the cap with the header of a transcript created with long custom instructions.

Fix: a larger bound for Codex's header, or a bounded parse that skips base_instructions.

Suggested bucket: other by the established-route rule, since no shipped control or observed setup is shown to produce
such a header; high once it is, because it disables Restart for every conversation in that setup. No conversation data
is lost. Confidence: likely. Confirmed from source: the cap, the refusal and its effects. Unverified premise: that Codex
writes user-supplied base instructions, or another large field, into session_meta; the reviewer found no evidence for or
against in crates, lore, spec-lore, CONTRACT or docs.

possible_cover: R-B30XK says the record is read by 'a bounded no-follow regular-file reader' but names no size and does
not accept this outcome. R-RW2D3's allowance excludes Codex.

Added when recorded: an independent check found the missing route, which supersedes the statements above that none is
known. In Codex's public source (`openai/codex`, main branch on 2026-12-23), `core/src/config/mod.rs:4641-4656` reads
the user's `model_instructions_file` into `base_instructions` with no size limit in that reader, and
`rollout/src/recorder.rs:1008-1035` writes `base_instructions` into the session header. A file that takes the header
line past 64 KiB therefore reaches the refusal on every report. This was read in the current main branch, not in a
particular release, and was not run.

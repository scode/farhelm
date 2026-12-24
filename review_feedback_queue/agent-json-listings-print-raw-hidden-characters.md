# `farhelm agent` JSON listings print hidden and direction-changing characters from other hosts raw

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

'farhelm agent sessions --json' shows titles and folders chosen on other machines. Someone who can name a session there
can include characters that reverse or hide text, so what a person or a tool sees printed is not what the name contains.
The ordinary table shows such characters as visible escapes.

## Details

Bucket: `other`. The established effect is misleading display. No terminal that acts on a C1 control sent as UTF-8 was
shown; if one in common use does, a remote host could drive the viewer's terminal, and this would move to `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `cli-1/f4`, `cli-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-GAA80 covers table cells only. R-6AS5M's allowance is for an agent's own echo and does
not excuse unsafe rendering of remote input.

Location: `crates/farhelm/src/main.rs:2977`

`print_agent_listing` serializes the reply with `serde_json::to_string` and prints it
(`crates/farhelm/src/main.rs:2970-2977`). `serde_json` escapes quotes, backslashes and characters below 0x20, so
newlines and ESC are safe, but DEL, the C1 controls (0x80-0x9f) and the invisible and bidirectional characters in
`farhelm_proto::text::is_presentation_unsafe` (`crates/farhelm-proto/src/text.rs:86`) pass through. Upstream, the helm's
projection copies row.info.title and row.info.cwd unchanged (`crates/farhelm-helm/src/agent_requests.rs:5253-5254`), and
the helm's aggregate and client modules do not use the shared unsafe-character check. A supervisor refuses a supplied
title only for control characters (R-EGXWB), so a bidirectional override needs no compromised host; a C1 control needs a
host that skips that check. The table path escapes the same fields through `safe_cell`
(`crates/farhelm/src/render.rs:503`). Host names, template names and template prompts take the same JSON path; their own
save checks were not traced.

Fix: write the unsafe characters as JSON \u escapes, which leaves the decoded value exact as R-G98D3 requires.

Nothing upstream cleans the fields either: `drain_sessions` (`crates/farhelm-helm/src/manager.rs:881-929`) checks only
ids, through `session_reference_problem` (`crates/farhelm-helm/src/session_cache.rs:58`). A healthy supervisor's title
check uses `char::is_control` (`crates/farhelm-supervisor/src/service/handlers.rs:3969`), so it lets invisible and
direction-changing characters through. U+009B is the 8-bit CSI on terminals that honor C1. Characters above U+FFFF need
surrogate pairs in the JSON escape.

Route: an attached remote host reports such a title, and any session on any attached host runs
`farhelm agent sessions --json`. An agent harness usually captures this output instead of showing it on a terminal.

Test gap: the two JSON tests in `crates/farhelm/tests/agent_cli.rs` use plain ASCII values only. No rule states escaping
for JSON output; R-RMDS0 asks for exact IDs, which JSON escapes preserve.

Confidence: confirmed by source that the characters reach stdout, not executed.

Possible cover: R-GAA80 (`crates/farhelm/src/agent/CONTRACT.md`) covers table cells only. R-18PXT and R-HVXRH
(`CONTRACT/agent-cli-core.md`) cover treating titles as data and prompt injection, not display. R-6AS5M says it 'does
not excuse unsafe rendering of remote input by the helm or the GUI'.

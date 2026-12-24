# Turning off an agent's folder trust can be undone by a power loss

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user turns off folder trust for an agent in Settings and Farhelm confirms it. If the machine loses power or crashes
shortly afterwards, the switch can come back on. Later launches then trust repositories without asking, which lets their
hooks and commands run.

## Details

Bucket: `highest`. A withdrawn security grant can come back, through an established though rare route. The loss follows
SQLite's documented NORMAL behavior and was not observed. It would be `other` if the maintainer reads R-ZVRRD's accepted
gap as covering these switches.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-settings-1/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: R-ZVRRD (crates/farhelm-helm/src/store/CONTRACT.md) says 'Accepted gap:
the last commits may be lost on an OS crash or power loss.' Its summary names R-7D4YH as an exception, and R-7D4YH's
reason ('so a power loss cannot restore acknowledged trust revocations') fits these switches, while its list of writes
omits them. The acceptance and its exception leave this case unclear, so it counts as not covered.

Location: `crates/farhelm-helm/src/checkout_config.rs:1361`

`set_agent_trust` (`checkout_config.rs:1361-1380`; `set_claude_trust` delegates to it) commits with a plain
conn.lock().execute. Ordinary connections run WAL with synchronous=NORMAL (`store/CONTRACT.md` R-ZVRRD), where the last
commits can be lost on power loss. Every comparable withdrawal uses `call_full_sync_if`: tunnel consent
(`store.rs:7193`), the host permissions, and the closest sibling, agent hook-setup consent, a column of the same
`checkout_config` table (`agent_hook_setup.rs:109-129`). R-7D4YH is titled 'Trust revocations are written at FULL' with
the reason 'so a power loss cannot restore acknowledged trust revocations', but its list of writes omits these five
switches, and `trust_revocations_commit_with_full_sync` (`store.rs:22940`) does not cover them. The change that
introduced the rule (771864ac3, #3023) says trust changes need the stronger barrier and does not mention the switches,
which already existed (0f982643c, #2255); the review found no recorded reason for leaving them out. Effect of a restored
switch: `launches::workspace_trust_enabled` reads it for every new composition on hosts that follow Settings
(`workspace_trust.rs:103-132`), and R-0E0D6 / R-C8CGS say granted trust lets the repository's hooks and commands run.

Route: Settings > Agents > an agent > trust switch off; power loss or OS crash before the WAL reaches disk; restart;
launch in an untrusted folder. The Settings page would show the switch on again.

How to verify: compare the two setters. Not reproduced.

Fix: use `call_full_sync_if` in `set_agent_trust`, add the switches to R-7D4YH's list and to its test.

Confidence: confirmed that the write is not synced; the loss itself follows SQLite's documented NORMAL behavior and was
not observed.

Possible cover: R-ZVRRD, `crates/farhelm-helm/src/store/CONTRACT.md`: 'Accepted gap: the last commits may be lost on an
OS crash or power loss.' It names R-7D4YH as an exception, whose summary covers 'Trust-revoking writes', so the two
rules leave this case unclear.

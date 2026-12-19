# Folder-trust scope disclosure in Settings misstates Restart with, persistent sandbox hosts, and auto-approved agent requests

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

The scope explanation for automatic folder trust in Settings (which lets repository hooks, settings, and commands run
without prompting) now misstates three boundaries: it says restarting a session keeps its original trust setting (false
for Restart with, which re-applies the current Settings switch), says sandbox and container sessions trust their folder
by default (false for persistent Tensorlake sandbox hosts created via Add host, which follow Settings), and omits both
that Command launches are excluded and that auto-approved agent requests automatically trust whatever folder the agent
chooses.

## Details

Bucket: `highest`. Borderline `highest`/`high`/`other` — placed in `highest` under the unattended bucketing rule because
this is in-app security-setting disclosure governing automatic execution of repository hooks, settings, and commands,
and it misstates `Restart with` (claiming restarts keep original trust) and drops the warning about auto-approved agent
folder selection. Triage can move it to `high` or `other` if it considers the remaining opt-in risk warning sufficient.
From the trailing review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Folder-trust scope disclosure in Settings misstates Restart with, persistent sandbox hosts, and auto-approved agent requests

Reviewer record `copy-settings-and-chrome/f3` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/settings/agent_trust.rs:60`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: highest (borderline high/other — surfaced as highest per unattended-review rule because this is
  in-app security-setting disclosure for automatic execution of repository hooks/commands and misstates Restart with and
  omits auto-approved agent folder selection; could move to high or other if triage considers the remaining opt-in risk
  warning sufficient)
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/settings/agent_trust.rs:60-62`, `TRUST_LAUNCHES` was shortened from:

> "On local hosts, SSH hosts and persistent hosts created with Add host, this setting applies to structured launches. It
> covers New, Clone, Restart with, Replace with, Replace as guarded instead and launches an agent requests, including a
> folder the agent chooses for a request Farhelm approves without asking. Structured launches in a session's own sandbox
> or container trust the workspace by default. Plain Restart and any Replace that reuses the saved command keep the
> saved trust choice."

to:

> "Applies to sessions started through Farhelm on local and remote hosts, including sessions an agent asks to start.
> Sandbox and container sessions trust their folder by default, and restarting a session keeps its original trust
> setting."

Three concrete mismatches against shipped behavior and contracts:

1. **Restart with (`R-ZTZX0` vs `R-JRBR8`)**: Only plain Restart (and plain Replace reusing the saved command) keeps the
   stored trust choice (`R-JRBR8`). `Restart with` and `Replace with` re-resolve trust from current Settings
   (`R-ZTZX0`). Telling users "restarting a session keeps its original trust setting" can lead a user who turned on the
   switch to use Restart with on an untrusted session expecting it to remain untrusted, silently executing repository
   hooks/commands.
2. **Persistent sandbox hosts (`R-DAWVX` vs `R-WCNA4`)**: Only structured launches in a _session's own_ sandbox or
   container trust automatically (`R-WCNA4`). Persistent Tensorlake sandbox hosts created via Add host follow Settings
   (`R-DAWVX`). Saying "Sandbox and container sessions trust their folder by default" misstates persistent sandbox
   behavior.
3. **Auto-approved agent requests & Command launches**: The rewrite dropped the explicit warning that when a host has
   agent auto-approval on, an agent can pick an arbitrary folder and have Farhelm trust it without asking, and omitted
   that Command launches never receive workspace trust (`R-NGR72`).

How to verify: Compare `TRUST_LAUNCHES` in `crates/gui/farhelm-gui/src/settings/agent_trust.rs:60-62` against
`CONTRACT/launch-agent-options.md` `R-WCNA4`, `R-DAWVX`, `R-ZTZX0`, `R-JRBR8`, and `CONTRACT/harness-antigravity.md`
`R-NGR72`.

Fix: Restore accurate, concise scope statements in `TRUST_LAUNCHES`: distinguish persistent hosts (including persistent
sandboxes) from a session's own sandbox/container, distinguish plain Restart from Restart with / Replace with, note that
Command launches are excluded, and warn that auto-approved agent requests can trust folders the agent chooses without
asking.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-settings-and-chrome/f3` (finding), group `copy-settings-and-chrome`, findings log line 4

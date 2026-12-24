# A user's own Claude --settings in Custom flags is silently overridden by Farhelm's

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In the launcher, Custom lets the user give Claude their own permission flags. A natural one is `--settings` with rules:
commands Claude must never run, files it must not read, hooks that block actions. Farhelm then adds a second
`--settings` for conversation tracking, and by the project's own account Claude uses only the last one. The user's rules
are ignored for that session and nothing says so; if the flags also skip permission prompts, the agent runs with no
limit.

## Details

Bucket: `highest`. Deny rules and guard hooks the user set on an agent stop applying without notice, through an ordinary
launcher route. That Claude keeps only the last `--settings` is stated by the repository, R-KRQ5X included, but no
reviewer observed it; if current Claude merges repeated flags there is no defect.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-agent-kind-1/l10`, `sup-agent-kind-2/l6`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: No cover found. R-RRFDG says Farhelm does not check what Custom flags do; it does not say
Farhelm may override them. R-KRQ5X states the vendor behavior and protects legacy sessions only.

Location: `crates/farhelm-supervisor/src/agent_kind/mod.rs:846`.

compile puts the Custom words before `{farhelm_args}` in both the start and the resume command
(crates/farhelm-helm/src/launches.rs, recompose: words added under LaunchPermission::Custom, the placeholder pushed
afterwards, only a bare `--` tail after it). At launch ClaudeIntegration::farhelm_args (agent_kind/mod.rs, impl for
ClaudeIntegration) returns hook_tail_args (mod.rs:846-874), whose doc says 'nothing here looks at the user's command',
and the tail is `--settings <json>` (mod.rs:1853). The final argv is therefore
`claude ... --settings <user's> ... --settings <Farhelm's>`. validate_custom_options (launches.rs:823-835) accepts any
words for Claude.

The project knows the vendor behavior and guards the old path against it: claude::hook_refusal
(agent_kind/claude.rs:22-36, 'a second one appended after the user's would silently discard theirs'), the hook_argv doc
(mod.rs:1793-1805, which still says with_hook_argv refuses in this case), R-KRQ5X in agent_kind/INTERNALS.md, and the
test with_hook_argv_yields_to_a_users_own_settings_flag_on_claude_only (service/core.rs). All of these cover only legacy
sessions. New launches stopped using that path with 18880aaa0 (2026-10-04, launch kinds), and the protection was not
carried over. For Antigravity's own --settings the helm does yield to the user's (workspace_trust_blocked_by_selection,
R-QSBGB).

A command launch declared as Claude has the same collision when the user writes `--settings` before `{farhelm_args}`;
written after it, Farhelm's hooks are lost instead. The docs page custom-commands.md does not mention it in the lines
read.

Related, same cause, smaller: Muse takes `-c hooks=<json>` and muse.rs:63-65 says Muse rejects clashing config keys, so
a Custom `-c hooks...` there would probably fail the launch visibly. OMP keeps only the last --append-system-prompt
(omp.rs:430), so one in Custom flags is dropped.

Route: launcher, Claude Code, Custom, type `--settings /path/file.json`, launch. Restart uses the same order.

How to verify: the argv order is settled by the source above. The vendor premise needs one run of a current Claude with
two --settings flags, checking which file's deny rule applies. The reviewer did not run it.

Fix: merge the hooks into the user's settings value, or refuse --settings in Claude Custom flags with a message as for
Codex --profile, or drop Farhelm's hooks when it is present, as the legacy path does. Refusing or merging keeps
conversation tracking.

Suggested bucket: highest: it silently removes restrictions the user set on an agent, by an ordinary route in shipped
code. Confidence: likely; the unverified premise is that current Claude Code still keeps only the last --settings, which
the repository states in four places but the reviewer did not observe.

possible_cover: none found. R-QTED7 (CONTRACT/launch-agent-options.md) lists reserved Custom flags for Grok and Codex
only and says nothing about Claude's --settings. The start-a-session docs say Farhelm does not inspect what Custom flags
allow, which concerns YOLO classification, not dropping them.

A second reviewer confirmed the same path independently and adds:

- `validate_custom_options` (`crates/farhelm-helm/src/launches.rs:782`) refuses the words Farhelm also passes for Grok
  Build and Codex but does nothing for Claude. R-QTED7 defines a harness-reserved flag as 'one Farhelm passes that
  harness itself', which `--settings` is for Claude, yet its list names only Grok and Codex. It is the rule to extend.
- The launcher's help (`crates/gui/farhelm-gui/src/components/custom_flags.rs:72`) asks only that the flags change
  permissions, which a `--settings` permissions block does. The launcher also previews the flags as given.
- A launch with hooks turned off (`FARHELM_AGENT_HOOKS`) is not affected.
- No test covers it. `with_hook_argv_yields_to_a_users_own_settings_flag_on_claude_only` exercises the legacy injection,
  and the real-agent drift case for Claude's Custom flags uses `--permission-mode manual`.
- Refusing `--settings` and `--settings=...` before a bare `--` would match how Codex's `--profile` is handled. Stored
  launches that already carry the flag need a decision, such as skipping Farhelm's hooks with a notice or merging the
  two. For command launches, R-Z3TQ4 and R-V7NRR keep Farhelm from reading the command.

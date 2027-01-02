+++
summary = "The CLI agents are taught: farhelm spawn and farhelm agent verbs, listings, instructions, the relay client."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-supervisor","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/service/capture","crates/farhelm/src/hook"]
wire_depends = ["crates/farhelm-helm/src/agent_requests","crates/farhelm-supervisor/src/service"]
implements = ["agent-cli-core","agent-cli-approvals","agent-cli-launch","agent-cli-environments","open-url-and-tunnels","agent-integration","session-identity","sessions-restart","templates-quick-launch","harness-cursor","harness-custom","harness-grok","session-creation","session-view","launch-agent-options","harness-codex","harness-antigravity"]
implements_rules = ["R-X7A0R","R-06X43","R-V8RAK","R-GGHZ4","R-A9P49","R-RXWXY","R-QHC43"]

[[owns]]
path = "crates/farhelm/src/agent_client.rs"
tag = "move"
reason = "session-env contract and one-request round trip for spawn and agent verbs"

[[owns]]
path = "crates/farhelm/src/agent_instructions.rs"
tag = "move"
reason = "the taught instructions text and generated help"

[[owns]]
path = "crates/farhelm/src/main.rs"
tag = "move"
reason = "DECLARED SHARE with crates/farhelm (owner): the AgentCmd/TemplateCmd/HostCmd/CustomAgentCmd/Spawn definitions and their handlers belong here once split out"
shared_with = ["crates/farhelm","crates/farhelm/src/hook"]

[[owns]]
path = "crates/farhelm/src/render.rs"
tag = "move"
reason = "listing tables and JSON rendering of agent replies"

[[owns]]
path = "crates/farhelm/tests/agent_cli.rs"
tag = "permanent"
reason = "process-level tests of the agent verbs; cargo integration tests live in tests/"

[[owns]]
path = "crates/farhelm/tests/cli_support/mock_supervisor.rs"
tag = "permanent"
reason = "mock supervisor answering spawn and relayed agent requests"

[[owns]]
path = "crates/farhelm/tests/cli_support/mod.rs"
tag = "permanent"
reason = "mock-supervisor harness for the agent CLI tests"

[[owns]]
path = "crates/farhelm/tests/spawn_cli.rs"
tag = "permanent"
reason = "process-level tests of farhelm spawn"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the taught CLI surface is about sixty one-promise rules (grammar, output streams, listings, refused flags, the manual); splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "55 rule summaries come to 9.9 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# The agent CLI

What an agent in a Farhelm session may rely on when it runs `farhelm spawn` and the `farhelm agent` verbs: their
grammar, what they print and where, which flags are refused and how, and the manual that teaches them. The product
promises behind these commands (approval, targets, what each verb may do) are in the agent CLI product parts; the rules
here add the command-line surface on top of them. Agents are taught this surface, so it is also a cross-version contract
(R-ZZXEG).

## Summary

**Spawn**

- R-25XFK: `farhelm spawn [--cwd <dir>] (--inherit-agent | <launch flags>) [--title ...] [--idempotency-key ...]` is the
  in-session spawn CLI; `--inherit-agent` needs `--cwd` (R-96QQ9), and a hidden `--parent` is accepted and ignored
  (R-WFSX2).
- R-TMYWJ: clap refuses `--inherit-agent` beside a launch flag or `--conversation`, and a spawn with neither
  `--inherit-agent` nor a launch flag, as a usage error before anything is dialed.
- R-FTXSA: `farhelm spawn --inherit-agent` needs the helm, because the owning helm decides every spawn (approval or
  waiver, R-RS4TZ).
- R-K80C8: A keyed `--inherit-agent` spawn retried across the update that moved its key reservation to the helm is not
  replayed: the retry is a new request on a card and can create a second child if allowed (accepted gap).
- R-ZZF7A: Sessions launched before the spawn credential existed must be restarted before an agent in them can use
  `farhelm spawn` or the `farhelm agent` verbs that need the credential; the refusal says so
  (`farhelm agent instructions` needs none: R-41NWD).

**Discovery listings**

- R-583WC: `farhelm agent hosts|sessions|agents|templates [--json]` is the in-session asking CLI, on the same injected
  credential `farhelm spawn` uses.
- R-8REE2: A listing prints an aligned table on stdout with `*` marking the asking session and its host; a refusal goes
  to stderr with a non-zero exit, as for spawn. For both table and JSON listings a broken stdout pipe ends successfully
  and quietly. Other stdout errors fail with a diagnostic. A cut table still gets its stderr warning.
- R-RMDS0: Listing JSON uses schema version 8 with exact IDs, caller identity and completeness fields, writes the
  characters a table spells out as JSON escapes, and omits command lines, credentials, resume templates and provider
  configuration. A session row also omits custom permission flags and wrapper words. Its `launch` (R-FK4GN) and
  `agent_instance`, absent for a session's first agent, are additive within version 8.
- R-P932B: In listing JSON, session IDs and `caller.session_id` are full entry-bound references, and host IDs and
  `caller_host_id` are canonical entry UUIDs.
- R-4WHFW: Beyond R-W5QJT, the templates listing shows command and resume command only as `sets_command` and
  `sets_resume_command` in JSON (`command (set)` in the table), and names the host its install identity resolves to.
- R-ZA0RA: Beyond R-W5QJT, the templates table labels the quoted title as a base or fixed name, and JSON spells out
  `name_kind` as `base` even where the wire reply omits it; storage and write replies still omit Base, and the schema
  stays 8.
- R-59EY3: Host rows carry an additive `tailscale` flag (schema stays 8); the table shows it as a last `TAILSCALE`
  column (`yes` or `no`), and `KIND` stays the host's kind.
- R-7XYR0: A listed session's `agent` is its agent type's word (including `claude-direct`, `codex-direct`,
  `antigravity-acp`, `open_code`, `bash` and `zsh`) or `custom` (R-Y95TV), never a profile name or a custom agent's ID.
  Unified Grok uses `grok-build`. Old Grok retains `grok` and Cursor `cursor`, which new launches refuse.
- R-NW1CY: A session row's `OFFER` is `resume` or the reason Restart cannot resume (spellings in detail), and never
  discloses the template, the captured conversation locator or a live-stop recommendation.
- R-Q21HW: The sessions listing's restart offer has no `fresh_only` or `fallback_template` value; `resume` keeps its
  spelling and meaning.
- R-GAA80: Every dynamic table cell is escaped to one printable line and non-final descriptive columns are capped at 48
  characters; exact host, session and template selector columns print whole (session reference bound in detail).
- R-W3J69: `--host` takes a NAME as `farhelm agent hosts` prints it, and that NAME column is never truncated.
- R-WH3TY: Hosts with the same name stay separate listing rows and are refused as ambiguous `--host` targets.
- R-2RPHB: A cut table prints its rows on stdout and one warning on stderr. A cut JSON listing reports the cut in the
  envelope alone.
- R-M4ZPY: The listing CLI has no timeout of its own; the supervisor bounds the relay.

**Acting on sessions**

- R-57JZH: `farhelm agent rename|stop|restart` are the in-session acting CLI, on the same relay and credential; every
  target is explicit, including a deliberate self-action.
- R-MQNF3: On success, rename, stop and restart print one plain escaped confirmation line on stdout
  (`renamed <id> to "<title>"`, `stopped <id>`, `restarted <id>`; self-stop and self-restart: R-FBN7Q).
- R-K9R36: `farhelm agent restart` uses Restart's single resuming path (narrow exceptions in R-KFY26, R-X7AK4 and
  R-Q6EV7's older launches) and forwards the caller's consent unchanged to the owning supervisor, which rechecks
  resumability and working state. Without `--stop-if-running` the helm refuses before any card if its session list shows
  a resumable target working. The CLI never infers consent or grants permission to resume an active or unknown goal.
- R-ZR5ST: For the self-restart warning (R-NBH5C), a target equal to the caller's own bare session ID wins before
  parsing; a full target whose bare component is the caller's bare ID is checked by read-only Hosts discovery before the
  restart is sent.
- R-FBN7Q: An explicit self-stop or self-restart may end the CLI before it prints its confirmation line (accepted gap).
- R-CY42M: `farhelm agent delete --session <id> [--stop-if-running]` deletes an explicitly named session; the relay and
  the helm both refuse a self-delete.
- R-3NK5P: A successful delete prints `deleted <id>` on stdout and any Delete notice on stderr.
- R-MDQ4B:
  `farhelm agent replace --session <id> [<launch flags>] [--title ...] [--prompt ...|--prompt-file ...] [--stop-if-running]`
  replaces an explicitly named session. The relay refuses the caller's exact bare ID. The helm refuses both bare and
  full self-targets (R-568QD). There is no flag for a host, folder, repository, conversation or retry key.
- R-YAQJ3: On success replace prints only the new session's id on stdout, and one escaped
  `replaced <old id> with <new id> "<title>"` line and any cleanup notice on stderr.
- R-PQZDH: Without `--stop-if-running`, delete and replace refuse a live main program or terminal tab. The usual
  teardown can still reap background jobs left after the main program exits and end verified unreachable leftover agent
  runs (R-YJHT6).

**Creating sessions**

- R-FTJJ4: `farhelm agent create` and `farhelm agent clone --source-session` are the in-session creating CLI, on the
  same relay and credential (grammar in detail).
- R-EEEAM: On success, create and clone print only the new session's id on stdout and one escaped
  `created <id> "<title>" on <host> in <cwd>` line on stderr (an unwritable stderr: R-MCNT4).
- R-MCNT4: The notices printed on stderr around a request that was sent (waiting for the user, created, replaced, a
  cleanup notice, a cut listing) are written fallibly and their failure ignored, so an unwritable stderr never turns a
  request that succeeded into a failed command or loses what it prints on stdout.
- R-PZPBN: clap requires nothing a template can supply, and the helm refuses what is still missing, naming the flag;
  clone requires `--source-session`, and `--host` for an ordinary source (sandbox and container sources in detail).
  Replace requires only `--session`.
- R-GB5BP: A `--prompt-file` is read after the whole command line parses and before anything is dialed; errors in its
  content exit 1, not as usage errors.

**Template writes**

- R-9FN1W: `farhelm agent template create|edit|delete <name>` are an agent's template writes (grammar in detail).
- R-9WBEC: Template writes take `farhelm agent create`'s edit flags; `--template` is parsed, hidden, only to be refused
  as a usage error.
- R-8JK9F: `--key` and `--title-kind` take clap's possible values, so a refusal lists the choices.
- R-2C6C4: A template edit sends only the fields given and the fields to clear. An omitted name kind keeps the saved
  kind, a kind-only edit merges with the saved template first, and a kind without a name after merging is refused (Base
  and clear handling in detail).
- R-HD9FB: Each template write is relayed to the helm and waits for approval; on success stdout gets one line naming the
  template.
- R-WB4DB: Template writes use the same initial prompt field as create and spawn, and the templates listing includes the
  prompt's text.

**Values that start with a hyphen**

- R-T5BK9: On every `farhelm agent` verb and `farhelm spawn`, a free-text option takes a hyphen-leading value only as
  `--opt=-x`, and a free-text positional (`farhelm helm checkout-config`'s `set-root` and `set-post-clone` included)
  only after `--` (exceptions: `--prompt` (R-QHSGV) and a bare `--prompt-file -`, which reads stdin; the hidden internal
  commands keep theirs: R-W2FDS).
- R-QHSGV: `--prompt` still takes a separate hyphen-leading value, so a `--prompt` whose text was forgotten takes the
  next flag as its message (accepted).
- R-W2FDS: The hidden `farhelm internal install --expect` and `farhelm internal hook --extra-instructions` keep taking a
  separate hyphen-leading value, for callers from earlier releases.
- R-5D35T: The help of a verb that also takes a positional (rename, template writes, host add and edit) names the `=`
  form for hyphen-leading option values.
- R-RH61W: `--permissions` has a closed set of values; `--agent` accepts built-in agent names (the experimental
  `antigravity-acp`, `claude-direct` and `codex-direct` included) and registered custom-agent IDs (except one a built-in
  type's word took over, R-8TTK1), which start with a lowercase letter or digit.

**Refused flags and commands**

- R-YM73E: `--confirm-yolo` and its alias `--allow-yolo-on-sensitive-host` on `farhelm agent create`, `clone`, `replace`
  and `farhelm spawn` are parsed, hidden, only to be refused with a message saying an agent cannot confirm a YOLO launch
  for the user.
- R-7XW7R: `--agent` is the agent type flag; `--profile-id` on `farhelm spawn` is parsed, hidden, only to be refused
  with a message naming the launch flags and `--template`.
- R-8H7F9: On `farhelm agent create`, `--profile` and `--profile-id` are parsed, hidden, only to be refused naming the
  launch flags and `--template`, and `--invocation` only to be refused naming `--command` and the YOLO flags.
- R-YTD5P: `farhelm agent profiles` is parsed, hidden, only to be refused with a message saying profiles were removed
  and naming `farhelm agent templates`.
- R-YD6ZS: Agent profiles are removed with no conversion: their CLI flags and commands are refused naming the
  replacement, and a profile-backed create's idempotency key from before the removal is refused, not replayed.
- R-97ZB5: `farhelm agent create --invocation` and the REST create body's `invocation`, `agent_kind` and
  `resume_template` are refused naming `--command` or `command` and its fields; the sessions listing may offer
  `no_resume_command`.
- R-AZYTS: `farhelm agent restart --mode` is parsed, hidden, only to be refused with a message saying Restart has a
  single mode and to drop the flag.

**The manual**

- R-0M53W: `farhelm agent instructions` (alias `farhelm agent help`) prints the agent manual locally, its verb list
  generated from the `AgentCmd` and `Cmd::Spawn` clap definitions the CLI parses with.
- R-YSDNY: For conversational `$farhelm help` the manual tells the agent to summarize the verbs as user-level actions
  with natural-language examples, without CLI usage, restart caveats, or credential and relay details.
- R-MZYZQ: There is no hand-maintained action catalog, installed skill, fleet lookup or help-specific network request
  behind `$farhelm help`.

**Across versions**

- R-ZZXEG: What agents were taught (`farhelm spawn`, the `farhelm agent` verbs, their flags and aliases, and the output
  agents are told to read) is part of the cross-version surface newer binaries keep accepting. The exceptions are the
  refusals above, R-8TTK1 and the exceptions R-6W088 lists (Cursor, old Grok, a template write's nonblank resume command
  without a YOLO answer, how stacked templates' YOLO answers combine, and template writes that fail the save checks). A
  separate `--host` is also refused when the ordered templates select a sandbox or container, even for an agent taught
  the old form. Explain how to retry without the host or retry key. A new retirement is a decision to surface (R-V6CP2).

## Rules

### R-25XFK: The spawn grammar

Beyond R-96QQ9 (spawn requires `--cwd`, except that with launch flags a template that sets the folder may stand in, and
either `--inherit-agent` or the launch flags `farhelm agent create` takes): this is its command line.

enforced_by:
test:crates/farhelm/tests/spawn_cli.rs::success_is_one_stdout_line_and_the_wire_request_preserves_every_flag,
test:crates/farhelm/tests/spawn_cli.rs::an_inherited_spawn_requires_cwd

### R-TMYWJ: Spawn's usage errors

Beyond R-D5BQ2 (`--inherit-agent` is exclusive with every launch flag): the refusal comes from a required argument group
at parse time, before anything is dialed, and also covers `--conversation` beside `--inherit-agent` and a spawn with no
launch at all. `--conversation` alone is not a launch.

enforced_by: test:crates/farhelm/src/main.rs::spawn_requires_inherit_agent_or_a_launch_flag,
test:crates/farhelm/tests/spawn_cli.rs::inheritance_with_a_launch_flag_is_refused,
test:crates/farhelm/tests/spawn_cli.rs::a_spawn_must_say_what_the_child_runs

### R-FTXSA: An inherited spawn needs the helm

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::an_inherited_spawn_is_carded_and_held_to_the_yolo_rule,
review

### R-K80C8: Keyed inherited spawns across the update

Before that update the asking session's own supervisor reserved the key of an `--inherit-agent` spawn; since then the
key is reserved through the helm like every other agent create's, so the old reservation is not found.

enforced_by: review

### R-ZZF7A: Sessions older than the spawn credential

enforced_by: test:crates/farhelm/tests/spawn_cli.rs::a_preupgrade_session_is_told_to_restart_before_spawning, review

### R-583WC: The asking CLI

Beyond R-C0PHS (agent verbs reach the owning helm through the session's supervisor): these are the four listing verbs,
each with an optional `--json`.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::hosts_asks_as_its_own_session_and_prints_the_marked_table

### R-8REE2: Listing output

For both table and JSON listings a broken stdout pipe ends successfully and quietly. Other stdout errors fail with a
diagnostic. A cut table still gets its stderr warning.

Why: the reader is usually a model quoting its own shell output.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::a_closed_listing_pipe_preserves_only_the_cut_table_warning,
test:crates/farhelm/src/main.rs::catalog_listings_accept_a_closed_pipe,
test:crates/farhelm/src/main.rs::session_listing_handles_early_readers_and_reports_other_output_errors,
test:crates/farhelm/tests/agent_cli.rs::hosts_asks_as_its_own_session_and_prints_the_marked_table,
test:crates/farhelm/tests/agent_cli.rs::a_refusal_is_the_supervisors_own_sentence_on_stderr

### R-RMDS0: The listing JSON envelope

Beyond R-K8HYX (discovery JSON is schema version 8 with a full `caller.session_id`): what the envelope includes and what
it leaves out.

Hidden, direction-changing and control characters, the ones R-GAA80's cells spell out, are written as JSON escapes:
JSON's own short form where it has one (`\n`, `\t`), otherwise `\uXXXX`, as a surrogate pair above U+FFFF. The decoded
value is unchanged, so this needs no new schema version.

Why: names and folders come from other hosts, and a person or a model often reads this output as text.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::hosts_json_has_the_exact_discovery_envelope,
test:crates/farhelm/tests/agent_cli.rs::sessions_json_has_the_exact_entry_bound_discovery_envelope,
test:crates/farhelm/src/render.rs::listing_json_escapes_hidden_characters

### R-P932B: IDs in listing JSON

Beyond R-K8HYX: the supervisor relays the same typed fields as before, and the CLI formats the caller's identity from
the reply's caller-host field and its own bare credential.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::sessions_json_has_the_exact_entry_bound_discovery_envelope

### R-4WHFW: The templates listing

Beyond R-W5QJT (the templates listing withholds command text): in the table the withheld text shows as `command (set)`,
and the host named is the one the template's install identity currently resolves to.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::templates_json_and_table_list_what_each_template_sets,
test:crates/farhelm/src/render.rs::a_templates_sets_cell_reads_as_its_flags

### R-ZA0RA: A template's name kind in discovery

Beyond R-W5QJT (the templates listing and what it shows): the table labels the quoted title as a base or fixed name.
Spelling the default out is an additive discovery default: it changes neither the schema version nor the normalized
storage and write replies, which omit Base.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::templates_json_and_table_list_what_each_template_sets

### R-59EY3: The Tailscale column

enforced_by: test:crates/farhelm/tests/agent_cli.rs::hosts_asks_as_its_own_session_and_prints_the_marked_table,
test:crates/farhelm/tests/agent_cli.rs::hosts_json_has_the_exact_discovery_envelope

### R-7XYR0: A session's agent label

The direct agents' session labels are `antigravity-acp` for Antigravity (Farhelm), `claude-direct` for Claude (Farhelm)
and `codex-direct` for Codex (Farhelm). Terminal Claude and Codex retain `claude` and `codex`. Use the same word for the
session label and the corresponding `--agent` choice.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::session_labels_follow_the_recorded_agent_type,
test:crates/farhelm-helm/src/agent_requests.rs::session_labels_never_come_from_the_command_line,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::grok_generations_survive_adoption_without_permitting_old_launches,
test:crates/farhelm-proto/src/lib.rs::agent_kind_restart_and_terminal_selector_vocabulary_json_shapes_are_pinned

### R-NW1CY: The OFFER cell

The cell is non-secret. The reasons are `not-captured`, `no-reporting` and `no-resume-command` in the table, and
`not_captured`, `no_conversation_reporting` and `no_resume_command` in JSON.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::sessions_prints_the_marked_table_with_staleness,
test:crates/farhelm/src/agent_instructions.rs::the_restart_paragraph_names_every_offer_spelling, review

### R-Q21HW: Retired restart offers

The two values went in JSON envelope schema version 3, when Restart came to mean resume only.

enforced_by: review

### R-GAA80: Table cells

A session reference is bounded at 77 bytes before display escaping.

Why: these values are fleet-wide user text printed straight to a terminal: a raw newline forges a row, an ESC drives the
terminal, and one long title would otherwise be padded onto every other row.

enforced_by: test:crates/farhelm/src/render.rs::control_characters_in_a_cell_are_escaped_into_one_visible_line,
test:crates/farhelm/src/render.rs::invisible_characters_in_a_cell_are_escaped,
test:crates/farhelm/src/render.rs::non_final_columns_are_clamped,
test:crates/farhelm/tests/agent_cli.rs::sessions_table_keeps_full_selectors_and_the_callers_marker

### R-W3J69: Host names print whole

The NAME column is a selector rather than a description, so it is exempt from R-GAA80's 48-character cap.

Why: a name cut at 48 characters is a host an agent can see and can never target.

enforced_by: review

### R-WH3TY: Duplicate host names

Beyond R-93YW1 (acting commands never reinterpret a name as an ID): a `--host` name that matches more than one host is
refused.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::session_discovery_distinguishes_duplicate_host_names,
review

### R-2RPHB: A cut listing

A cut table prints its rows on stdout and one warning on stderr. A cut JSON listing reports the cut in the envelope
alone.

Why: a script capturing stdout still gets nothing but the table.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::sessions_json_has_the_exact_entry_bound_discovery_envelope,
test:crates/farhelm/tests/agent_cli.rs::a_truncated_listing_prints_its_rows_and_warns_on_stderr,
test:crates/farhelm/src/render.rs::a_truncated_listing_warns_and_a_complete_one_does_not

### R-M4ZPY: No listing timeout

Why: the supervisor is the only party that can tell the relay's two failures apart (`ErrorKind::Unavailable` and
`ErrorKind::Timeout`).

enforced_by: review

### R-57JZH: The acting CLI

Beyond R-CRBR1 (Restart needs an explicit resumable `--session` target): the verbs are
`farhelm agent rename --session <id> --expected-title=<old> -- <new>`, `farhelm agent stop --session <id>` and
`farhelm agent restart --session <id> [--stop-if-running]`.

enforced_by:
test:crates/farhelm/tests/agent_cli.rs::rename_sends_the_title_and_named_target_and_prints_the_confirmation,
test:crates/farhelm/tests/agent_cli.rs::stop_delete_and_replace_need_an_explicit_session,
test:crates/farhelm/src/main.rs::agent_restart_requires_its_explicit_target

### R-MQNF3: Lifecycle confirmations

The dynamic cells go through the escaping of R-GAA80.

Why: a scripted caller gets exactly one line rather than a table with one row.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::a_rename_confirmation_escapes_and_delimits_both_of_its_fields,
test:crates/farhelm/tests/agent_cli.rs::a_stop_confirmation_escapes_control_characters_in_the_target

### R-K9R36: Restart's consent

Beyond R-B9YFG (the supervisor revalidates resumability and status): the consent is `--stop-if-running`, and the CLI
never infers it from discovery. Explain in the flag's help and the agent manual that a waiting agent with a running
subagent or command still counts as working. Waiting alone doesn't require the flag (R-CRBR1).

The helm's early refusal and its translation of the supervisor's later `ErrorKind::RestartNeedsStopConsent` refusal both
name `--stop-if-running`. The early check uses the helm's cached row, which can briefly lag, for example just after a
restart (R-DGZFS). It can refuse a restart the supervisor would have accepted, but never permits one.

The manual explains that a resumed goal can start work and spend money before the first message. Neither
`--stop-if-running` nor a standing command permission authorizes that work. If the goal is active or its state unknown,
the owning helm requires the user's Allow on each Restart, create or spawn that would resume it (R-Q6W9B).

enforced_by: test:crates/farhelm/src/main.rs::agent_restart_requires_its_explicit_target,
test:crates/farhelm-helm/src/agent_requests.rs::working_restarts_need_stop_consent_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_restart_preserves_the_supervisors_consent_check,
test:crates/farhelm/src/agent_instructions.rs::the_instructions_explain_the_approval_prompts, review

### R-ZR5ST: Resolving a self target

Beyond R-JTDPH (agents use full targets except their own exact bare ID): the discovery distinguishes the caller's own
entry before the mutation is sent. A discovery failure stops before dispatch and keeps read-only failure semantics:
nothing is mutated.

enforced_by:
test:crates/farhelm/tests/agent_cli.rs::full_self_restart_warns_before_dispatch_but_a_foreign_equal_suffix_does_not,
test:crates/farhelm/tests/agent_cli.rs::bare_self_and_unrelated_restart_targets_do_not_discover,
test:crates/farhelm/tests/agent_cli.rs::full_self_restart_discovery_refusal_does_not_claim_a_mutation

### R-FBN7Q: A self-action can cut its own confirmation

The CLI belongs to the process tree being ended.

enforced_by: review

### R-CY42M: Agent delete

Beyond R-1SZ6C (a session cannot delete itself through the agent CLI): both the relay and the helm refuse it.

enforced_by: test:crates/farhelm/tests/e2e/agent_relay.rs::agent_delete_relay_preserves_consent_and_refuses_self,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_refuses_self_and_running_targets_without_consent

### R-3NK5P: Delete's output

A Delete notice is, for example, a checkout left behind or an unconfirmed container stop.

enforced_by:
test:crates/farhelm/tests/agent_cli.rs::delete_transmits_consent_reports_notices_and_keeps_lost_outcomes_unknown

### R-MDQ4B: Agent replace

The launch flags describe the new launch (R-M69AZ). Title and prompt alone leave the saved launch in use. See R-1SZ6C
for self-targets.

enforced_by: test:crates/farhelm/src/main.rs::replace_keeps_the_target_and_launch_separate,
test:crates/farhelm/tests/agent_cli.rs::stop_delete_and_replace_need_an_explicit_session, review

### R-YAQJ3: Replace's output

If the reply is lost, checking the old session alone could miss a second agent running in the same checkout (R-66SF7).

enforced_by: test:crates/farhelm/tests/agent_cli.rs::replace_reports_the_new_id_and_cleanup,
test:crates/farhelm/tests/agent_cli.rs::lost_replace_reply_calls_for_a_second_session_check

### R-PQZDH: Delete without consent to stop

Beyond R-YJHT6 (without `--stop-if-running`, delete and replace refuse a session whose main program or any terminal tab
still runs, but end verified unreachable leftover agent runs with the session): background jobs left after the main
program exits do not count as running.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_refuses_self_and_running_targets_without_consent,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_guard_covers_ended_tabs_live_and_unknown_states, review

### R-FTJJ4: The creating CLI

Beyond R-FEWG9 (a session an agent creates appears like any other create): the verbs are
`farhelm agent create [--host <name>] [--cwd <dir>] <launch flags> [--title ...] [--idempotency-key ...]` and
`farhelm agent clone --source-session <id> [--host <name>] [--cwd <dir>] [--title ...] [--idempotency-key ...]`.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::create_sends_every_flag_and_prints_only_the_new_id_on_stdout,
test:crates/farhelm/tests/agent_cli.rs::a_clone_sends_every_option_and_escapes_control_characters_in_its_confirmation

### R-EEEAM: Create's output

Beyond R-6CH56 (the id on stdout, the confirmation on stderr): the line's format, escaped the way the listing tables
escape their cells (R-GAA80). This inverts the stream convention of the lifecycle verbs and matches `farhelm spawn`'s.

Why: the id is the one agent output meant to be captured as a single value and handed back as `--session`, so a
confirmation on stdout would make the two verbs that need parsing the two that cannot be; a table that grows a column is
still a table, while an id with a sentence beside it is not an id.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::create_sends_every_flag_and_prints_only_the_new_id_on_stdout,
test:crates/farhelm/tests/agent_cli.rs::a_clone_sends_every_option_and_escapes_control_characters_in_its_confirmation

### R-MCNT4: An unwritable stderr around a request

Each notice goes through a fallible write whose result is discarded, not through `eprintln!`, which panics on an
unwritable stderr. `farhelm spawn` is included. The warning before a session restarts itself is not: it comes before the
request is sent, so no finished work is reported as failed.

Why: the user may still approve a request whose command crashed while it waited. Turning a create that succeeded into a
failed command would tell a caller to retry a create it must not repeat.

enforced_by: test:crates/farhelm/tests/spawn_cli.rs::a_closed_stderr_does_not_lose_a_slow_answer, review

### R-PZPBN: What create and clone require

What `create` needs is a folder, a host, a launch, and for a command launch its YOLO assertion; any of it may come from
a template. For a sandbox or container source, clone takes neither `--host` nor `--cwd`.

enforced_by:
test:crates/farhelm-helm/src/agent_launch.rs::a_launch_without_its_required_fields_is_refused_naming_the_flag,
test:crates/farhelm/tests/agent_cli.rs::clone_without_source_is_refused_before_sending, review

### R-GB5BP: When a prompt file is read

It is not read by clap's value parser.

Why: a usage error later on the line should show at once, rather than after `-` waited for stdin.

enforced_by: test:crates/farhelm/src/main.rs::prompt_files_are_read_after_the_command_line_parses,
test:crates/farhelm/tests/agent_cli.rs::prompt_file_dash_does_not_wait_for_stdin_before_a_usage_error, review

### R-9FN1W: The template write grammar

Beyond R-62JFN (a template write's fields and `--host`): the verbs are
`farhelm agent template create <name> [--cwd <dir>] [--title ...] [--title-kind base|fixed] [--host <name>] <launch flags>`,
`farhelm agent template edit <name> ...` with the same flags plus `--no-quick-launch`, `--no-key`, `--clear-model`,
`--clear-effort`, `--clear-permissions` and `--clear-prompt`, and `farhelm agent template delete <name>`.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::a_template_create_sends_its_fields_and_refuses_template,
test:crates/farhelm/tests/agent_cli.rs::template_edit_and_delete_send_their_verbs,
test:crates/farhelm/tests/agent_cli.rs::template_shortcut_only_edits_send_their_flags,
test:crates/farhelm/src/main.rs::template_clears_are_edit_only_and_conflict_with_setting_the_field

### R-9WBEC: No template from templates

Why: a template written from other templates would copy command text the agent never saw.

enforced_by: test:crates/farhelm/src/main.rs::a_template_write_refuses_template_however_it_is_given,
test:crates/farhelm/tests/agent_cli.rs::a_template_create_sends_its_fields_and_refuses_template

### R-8JK9F: Closed template choices

enforced_by: test:crates/farhelm/src/main.rs::template_keys_and_title_kinds_are_closed_choices

### R-2C6C4: What a template edit changes

Beyond R-FVC4K, an explicit Base replaces a saved Fixed before the shared writer normalizes Base out. The merge, clears
included, happens before the shape and save checks, so a kind-only edit can use the existing name. A clear-only edit
counts as a change. Setting and clearing the same field is refused by the CLI, before it reads a prompt file (R-GB5BP),
and by the helm.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::template_name_kind_edits_preserve_omission_and_validate_the_merged_name,
test:crates/farhelm/src/main.rs::template_title_kind_is_optional_and_scoped_to_template_writes,
test:crates/farhelm/src/main.rs::template_clears_are_edit_only_and_conflict_with_setting_the_field,
test:crates/farhelm/tests/agent_cli.rs::prompt_file_dash_does_not_wait_for_stdin_before_a_usage_error,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_clear_only_the_requested_choices,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_refuse_setting_and_clearing_the_same_field

### R-HD9FB: Template writes wait for approval

Beyond R-3C414 (what waiting for approval holds): the stdout line confirms the way the lifecycle verbs do.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::a_template_create_sends_its_fields_and_refuses_template, review

### R-WB4DB: A template's prompt

Templates carry the same prompt field (R-CJ1T5), and the listing shows its text.

enforced_by: review

### R-T5BK9: Hyphen-leading values

The options are `--session`, `--cwd`, `--host`, `--title`, `--template`, `--prompt-file`, `--idempotency-key`,
`--wrapper`, `--command`, `--resume-command` and the rest. The positionals are a rename's title, a template's name, a
host add's destination, a host edit's or remove's host, and `farhelm helm checkout-config set-root` and
`set-post-clone`. Either form leaves the value's validation to the target. A separate hyphen-leading word is read as a
flag, so a forgotten value is a usage error rather than the next flag taken as the value. Bare `--prompt-file -` still
reads stdin, since clap takes a lone `-` as a value.

Why: a forgotten value must be a usage error, not the next flag silently taken as the value.

enforced_by: test:crates/farhelm/src/main.rs::free_text_options_refuse_an_omitted_value_instead_of_taking_the_next_flag,
test:crates/farhelm/src/main.rs::free_text_positionals_read_a_hyphen_word_as_a_flag_and_take_one_after_double_dash,
test:crates/farhelm/src/main.rs::checkout_config_cli_parses_all_verbs_with_hyphen_leading_values,
test:crates/farhelm/tests/agent_cli.rs::hyphen_leading_create_values_are_not_misparsed_as_flags,
test:crates/farhelm/src/main.rs::only_the_listed_arguments_take_a_separate_hyphen_leading_value

### R-QHSGV: The prompt's exception

Why: a message often starts with a Markdown bullet or `---`, and clap's refusal of one is a cryptic "unexpected
argument".

enforced_by: test:crates/farhelm/src/main.rs::only_the_listed_arguments_take_a_separate_hyphen_leading_value

### R-W2FDS: The internal commands' exception

enforced_by: test:crates/farhelm/src/main.rs::only_the_listed_arguments_take_a_separate_hyphen_leading_value

### R-5D35T: Help names the joined form

Why: on such a verb clap's refusal of an option's hyphen-leading value suggests `--`, which is wrong for an option.

enforced_by: review

### R-RH61W: Closed and well-formed launch choices

Neither can begin with `-`, so R-T5BK9 need not cover them. A built-in name never becomes a new custom agent ID:
registration refuses any ID the built-in decoder accepts, including `antigravity-acp`, `claude-direct` and
`codex-direct`. A registration saved before its ID became a built-in word keeps its sessions and templates, but
`--agent` with that word selects the built-in type (R-8TTK1, R-7K330).

enforced_by: test:crates/farhelm/src/main.rs::an_unknown_launch_choice_lists_the_choices,
test:crates/farhelm/src/main.rs::direct_agents_have_built_in_words,
test:crates/farhelm-proto/src/launcher.rs::a_reserved_custom_id_in_a_template_still_selects_the_registration,
test:crates/farhelm-proto/src/launch.rs::antigravity_acp_has_its_hyphenated_wire_word, review

### R-YM73E: No agent-confirmed YOLO

There is no working override: the flag exists only as this hidden refusal, so no agent can confirm a YOLO launch through
the command line (R-HB607).

enforced_by: test:crates/farhelm/src/main.rs::the_yolo_override_is_refused_under_both_names

### R-7XW7R: The agent flag and spawn's profile ID

enforced_by: test:crates/farhelm/src/main.rs::removed_profile_selectors_are_refused_by_name

### R-8H7F9: Create's removed selectors

Beyond R-BA5NJ, the `--profile` and `--profile-id` refusals name the launch flags and `--template`. The hidden
`--invocation` refusal names `--command` and the YOLO flags (R-97ZB5).

enforced_by:
test:crates/farhelm/tests/agent_cli.rs::create_with_the_removed_profile_flag_is_refused_before_anything_is_sent,
test:crates/farhelm/tests/agent_cli.rs::create_refuses_retired_and_malformed_launch_flags,
test:crates/farhelm/src/main.rs::removed_profile_selectors_are_refused_by_name

### R-YTD5P: The profiles listing

enforced_by: test:crates/farhelm/src/main.rs::agent_profiles_is_refused_before_dialing

### R-YD6ZS: Profiles are gone

Beyond R-BA5NJ: the refused flags and commands are `farhelm agent profiles` (R-YTD5P), `farhelm agent create --profile`
and `--profile-id` (R-8H7F9), and `farhelm spawn --agent <name>` and `--profile-id` (R-7XW7R; a profile name given to
`--agent` is not an agent type); each refusal names what to use instead. A session's `agent` in the sessions listing
carries no profile name (R-7XYR0). Schema version 4 of the listing JSON envelope is this removal.

enforced_by: test:crates/farhelm/src/main.rs::removed_profile_selectors_are_refused_by_name,
test:crates/farhelm/src/main.rs::agent_profiles_is_refused_before_dialing, review

### R-97ZB5: Fields replaced by launch kinds

`no_resume_command` is the offer for a command launch with no resume command. These changes came with launch kinds,
schema version 5 of the listing JSON envelope.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::create_refuses_retired_and_malformed_launch_flags,
test:crates/farhelm-helm/src/sessions_tests.rs::bodies_naming_a_retired_launch_field_are_refused_by_name

### R-AZYTS: Restart's removed mode

Beyond R-BA5NJ: earlier releases required the flag, and agents in sessions started then may still type it.

enforced_by: test:crates/farhelm/src/main.rs::agent_restart_refuses_the_removed_mode_flag_by_name

### R-0M53W: The manual is generated

Beyond R-TFNEP (what the manual prints): the verb list comes from walking the same clap definitions.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::instructions_print_every_verb_without_a_session,
test:crates/farhelm/src/agent_instructions.rs::every_agent_verb_appears_in_the_instructions,
test:crates/farhelm/src/agent_instructions.rs::spawn_usage_lists_combinable_launch_flags

### R-YSDNY: Conversational help

Beyond R-M6C59 (`$farhelm help` asks for an introduction, actions and examples): the manual tells the agent to
distinguish this from an acting request.

enforced_by: review

### R-MZYZQ: Help needs nothing beyond the manual

Beyond R-2GDM3 (the agent derives the actions from the generated inventory and queries nothing): no separate machinery
backs it.

enforced_by: review

### R-ZZXEG: What agents were taught

Beyond R-A2BX8 (a newer `farhelm` accepts everything a running or resumable session was handed): the output agents are
told to read includes the `--json` fields and values the instructions name, the `*` that marks the agent's own session
or host, the session id that spawn, create, clone and replace print, and the flags a refusal tells them to add.

One such decision was surfaced and taken: an agent told to pass a custom agent's ID to `--agent` reaches the built-in
type once a later release makes that ID a built-in type's word (R-8TTK1).

Why: the instructions pointer and `farhelm agent instructions` put that text in the agent's context, and in a resumed
conversation's, so the agent keeps typing and parsing what it was told after the binary behind it has changed.

An agent taught to choose Cursor or old Grok gets a refusal with a remedy, including when it tries to save that choice
in a template (R-6W088). An agent taught that a template write's resume command needs no YOLO answer, or that one
template's "not YOLO" covers a command line another template or a flag supplies, gets a refusal that names the flags to
add (R-HC4R4, R-GGHZ4, R-6W088).

For a new sandbox or container the instructions tell the agent to omit both `--host` and `--idempotency-key`. An agent
following the old advice gets the same remedy in the refusal (R-RWJSJ).

An agent whose template write fails the save checks gets a refusal that names each field and how to fix or clear it
(R-6W088). That includes `--permissions` for an agent type that always runs in YOLO mode, and `default` for a choice the
agent type does not have, both accepted before.

enforced_by: test:crates/farhelm/src/agent_instructions.rs::the_manual_distinguishes_grok_launch_and_restart_choices,
test:crates/farhelm/src/agent_instructions.rs::the_manual_asks_for_a_yolo_answer_with_a_templates_resume_command,
test:crates/farhelm-helm/src/agent_requests.rs::a_template_edits_resume_command_needs_its_own_yolo_answer,
test:crates/farhelm-helm/src/agent_requests.rs::a_template_creates_resume_command_needs_its_own_yolo_answer,
test:crates/farhelm-helm/src/agent_launch.rs::stacked_command_templates_need_an_answer_for_every_command_line,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_creates_report_all_bad_values_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_check_retained_fields_before_approval, review

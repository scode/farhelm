+++
participants = ["crates/farhelm","crates/farhelm/src/agent","crates/farhelm/src/hook","crates/farhelm/src/uninstall","packaging/installer","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/installation","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/direct_agent","crates/terminal-host","crates/agent-host","crates/farhelm-terminal-emulator","crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/provisioning","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm-supervisor/src/service/core/host_handover","crates/farhelm-supervisor/src/store","crates/farhelm-desktop","packaging","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/service/core/vendor"]
parts = ["sessions-restart","durability-and-upgrades","agent-integration","agent-cli-core","terminal-core","harness-goose","harness-pi","harness-omp","harness-claude","agent-cli-launch","agent-cli-environments","templates","harness-cursor","harness-grok","harness-antigravity","direct-agents"]
+++

# What running sessions hold across versions

Sessions outlive the binary that started them. This file is the umbrella promise that what a running or resumable
session was handed keeps working under any newer `farhelm`, the practice that keeps it so, and the decided exceptions.
The rules for each surface live with the module that owns it and are listed in R-A2BX8; the terminal host's permanent
surfaces are its own: its CONTRACT holds the rules that keep them permanent, and its `crates/terminal-host/SPEC.md`
binds any change to the host or to code that starts or talks to one. The agent host's are likewise its own, in
`crates/agent-host/CONTRACT.md`.

## Summary

**The surface**

- R-A2BX8: A newer `farhelm` must accept everything a running or resumable session was handed and will hand back; these
  values are a compatibility surface held to wire-format care (the surfaces are listed in detail). Keep every Claude
  adapter protocol.
- R-9GJ9F: The injected hook command line outlives the binary that wrote it, so newer binaries must keep accepting it.
- R-KGEXY: Every path a session holds (hook program, reporter variables, PATH entry, `-e` asset, Claude adapter,
  supervisor socket) must keep naming a working `farhelm` or file; nothing may move or remove one while a session can
  reach it.
- R-SNEXS: Supervisor-private state (database, launch records, scope unit names) follows its own migration and adoption
  rules, and terminal and agent hosts have their own permanent surfaces, outside this surface.
- R-PR8CE: The supervisor's `LaunchSpec` JSON under `launch/` and its status file are outside the surface: in the Mac
  versioned layout the shim is the supervisor's own versioned program, never removed while it runs.
- R-8373X: On Linux, a session launched between provisioning's binary rename and the supervisor restart runs the new
  shim against the old supervisor's launch description; this window is not covered (accepted gap).

**Changing the surface**

- R-ZD671: On the session surface, add new spellings beside old ones, never make an optional argument required, and
  never give an existing spelling a new meaning.
- R-V6CP2: An old spelling may become an alias or no-op but stays accepted; retiring one is a decision to surface to the
  maintainer, not a cleanup.
- R-V7BFG: Any wrapper between a session and its target binary `exec`s the binary directly with arguments, environment
  (apart from R-YMYVG), standard streams, and exit status unchanged (silent on success; custom conversation reporters
  stay silent and exit 0 even on launcher failure, and an agent hook for which the launcher cannot choose or claim a
  version shows no error and exits 0; detail).
- R-6TQQR: Reviewers check every change touching the session surface against this file.

**Decided exceptions**

- R-6W088: This file is the maintainer's compatibility decision for what sessions hold. Earlier exceptions stand (list
  in detail). Refusing new Cursor and old Grok launches, copies and template selections is an explicit exception
  (R-BA5NJ, R-HPYP7, R-WQSFF). So are refusing an agent's template write that gives a nonblank resume command without a
  YOLO answer (R-HC4R4), refusing a command launch whose stacked templates and flags leave a command line without a YOLO
  answer (R-GGHZ4, R-RWJSJ), keeping such a stack YOLO despite a later template's "not YOLO" (R-GGHZ4), and refusing a
  template write that fails the save checks (R-V8RAK). Old Grok Restart also requires proof of compatibility (R-SMPC8).
  Refuse a separate `--host` when the ordered templates leave a sandbox or container destination, even for an agent
  taught the old override. Explain how to retry without `--host` or the retry key (R-V8Z4G, R-RWJSJ).
- R-20Q1W: Entry-bound session identity is an explicit exception: spawn, create and clone print full session IDs, and
  bare targets learned earlier are refused as R-XY671 says.
- R-48TET: The exact authenticated own-bare ID stays accepted on its requesting entry, with equality checked before full
  parsing.
- R-TR19B: Self-Delete, self-Replace and self-Prompt compare resolved (entry, session) pairs.
- R-HDD92: Discovery host IDs become entry UUIDs, the JSON envelope became schema version 7 with a full caller ID (today
  version 8, R-K8HYX), and own-session/own-host markers derive from entry-bound identity.
- R-WYR92: Across the entry-bound identity update, supervisors, credentials and their typed relay are unchanged and
  sessions keep running across the helm update.
- R-DZJJT: Approval targets, asking keys and deletion counters carry the internal (entry, session) pair through waits,
  so a removed entry cannot redirect consent to a re-added one.

## Rules

### R-A2BX8: A newer farhelm accepts what sessions hold

A newer `farhelm` must accept everything a running or resumable session was handed and will hand back to whatever
`farhelm` it reaches. An update replaces the installed `farhelm` while sessions keep running, and once Farhelm restarts
on the new version, the sessions it adopts and the conversations it resumes reach the new binary with whatever the old
one handed them. So these values are a compatibility surface, held to the same care as a wire format. Each owner's rules
state its part of the surface:

- The hook command lines, their flags and outer timeouts, the supervisor's syntactic recognition of them, and the
  versioned report files they write: R-P6AC4, R-ESFX7, R-WH6NC, R-HP63B
  (`crates/farhelm-supervisor/src/service/capture`), and R-9GJ9F here.
- Goose's stored reporter declaration: R-4XC14 (`crates/farhelm-supervisor/src/agent_kind`).
- The Pi and OMP reporters, their hook JSON and their materialized `-e` assets, and the Claude (Farhelm) adapter and its
  stdio protocol: R-TA0BV (`crates/farhelm-supervisor/src/agent_kind`). A replacement supervisor can inherit a live Node
  process with unanswered requests. Version 1 uses one UTF-8 JSON object per line, at most 1 MiB including LF, with
  `v: 1` in both directions. Version 2 keeps the same framing with `v: 2` and adds manual compaction and context
  summaries (R-KJKNC). Version 3 keeps both with `v: 3` and adds the message when a hook blocks a prompt (R-S4ME6).
  Version 4 keeps all of that with `v: 4` and adds the effort in use (R-A6JEC). Match the running version even after
  supervisor replacement.
- The environment a launch sets, including the `farhelm` directory first on `PATH`: R-EMBB6, R-3SVDF
  (`crates/farhelm-supervisor/src/launch`).
- What agents were taught (`farhelm spawn`, the `farhelm agent` verbs, their flags, aliases and the output agents read):
  R-ZZXEG (`crates/farhelm/src/agent`).
- In the Mac app's side-by-side layout, the forwarder, the Running record and the version claim: R-5AK0E, R-271E8,
  R-XK559 (`crates/farhelm-supervisor/src/installation`), with the layout itself in the Mac bundle layout shared
  contract.
- A directly integrated agent's checkpoints, which its agent host holds for whichever supervisor adopts it next: R-AE47K
  and R-HADPJ (`crates/farhelm-supervisor/src/direct_agent`).

The terminal host is the exception that outlives every binary; its protocol, client tag and snapshots are permanent
surfaces with rules of their own in its CONTRACT: R-66XZH, R-57NB0, R-MAH6H, R-X6EM7, R-AY60M and R-F9ZKP
(`crates/terminal-host`). Its `crates/terminal-host/SPEC.md` binds any change to the host or to code that starts or
talks to one. The agent host outlives every binary the same way: its protocol, child spec, journal and process setup are
permanent surfaces in its CONTRACT, R-D5JYH and the rules it governs, with R-7T27V for how it is started
(`crates/agent-host`).

Why: sessions outlive the binary that started them, nothing re-issues their values, and the protocol hello does not
help, since no handshake stands between a session's command line and the program it ends up running.

enforced_by: check:scripts/test-install-sh.sh,
test:crates/farhelm-supervisor/src/pi_extension.rs::claude_adapter_keeps_other_versions_and_refuses_collisions,
test:crates/farhelm-supervisor/src/direct_agent/claude/wire.rs::v1_commands,
test:crates/farhelm-supervisor/src/direct_agent/claude/wire.rs::v1_frames, review

### R-9GJ9F: Injected hook command lines outlive their writer

The hook command line the supervisor injects into a launch is part of what newer binaries keep accepting.

enforced_by: review

### R-KGEXY: Held paths keep naming a working farhelm

Every path among those values (the hook's program, the reporter variables, the `PATH` entry, the `-e` asset, the Claude
adapter, the supervisor socket) must keep naming a working `farhelm` or file after an update. An installer, a change of
layout, or a cleanup of old versions may not move or remove one while a session can still reach it.

enforced_by: test:crates/farhelm-supervisor/src/installation/install/tests.rs::a_busy_or_running_version_is_kept,
test:crates/farhelm/tests/version_lock_forwarder.rs::a_program_started_through_the_forwarder_holds_its_version_while_it_runs,
review

### R-SNEXS: What is outside the surface

State the supervisor keeps for itself, such as its database, its launch records and its scope unit names, follows its
own migration and adoption rules instead of this surface. A terminal host is the exception that outlives every binary:
its protocol, its client tag and the snapshots it keeps are permanent surfaces with rules of their own (R-66XZH,
R-57NB0; R-A2BX8 lists them). An agent host is the same kind of exception, with its protocol, child spec and journal
permanent under its own change policy (R-D5JYH).

enforced_by: review

### R-PR8CE: The launch shim's description is outside the surface

The launch description a supervisor writes for its launch shim (the `LaunchSpec` JSON under `launch/` and its status
file) is outside this surface: in the Mac app's versioned layout the shim is the supervisor's own versioned program,
which an update never removes while that supervisor runs (the Mac bundle layout shared contract).

enforced_by: review

### R-8373X: The Linux rename window

Accepted gap: on a Linux host, provisioning renames a new binary over the running one before it restarts the supervisor,
and a session launched in between runs the new shim against the old supervisor's description. This file does not cover
that window.

enforced_by: review

### R-ZD671: Add beside, never replace

enforced_by: review

### R-V6CP2: Old spellings stay accepted

An old spelling may become an alias or a no-op, but it keeps being accepted. Retiring one is a decision to surface to
the maintainer, not a cleanup.

enforced_by: review

### R-V7BFG: Nothing stands between a session and its binary

Common ground: anything placed between a session and the binary it reaches, such as a launcher that picks which
installed version to run, replaces itself with that binary (`exec`) rather than running it as a child and passes
arguments and environment through unchanged (apart from what R-YMYVG lists: the shell's `PWD`, `SHLVL` and `_`, and
`FARHELM_VERSION_LOCK_FD` on a claimed start). For every invocation other than a custom agent's conversation reporter it
also passes stdin, stdout, stderr and exit status through unchanged and prints nothing of its own when it succeeds.

Exception: a custom agent's conversation reporter promises to stay silent and exit successfully even when it cannot
write a report (R-6GZAH), and a launcher in front of it keeps that promise for its own failures too. The Mac forwarder
(R-YMYVG) discards the reporter's output and exits 0 even when the forwarder itself fails before reaching the binary.
Agent hooks promise the same (R-EM332, R-Z9T8Q): when the forwarder cannot choose or claim a version, it shows no error
and exits 0, and gives Antigravity the empty answer it expects (R-F9NYV).

Why: hook attribution walks the reporter's process ancestry to the session's agent terminal's root process, and an extra
process in that chain is an unclassified intermediary that gets the report refused.

enforced_by: check:scripts/test-install-sh.sh,
test:crates/farhelm/tests/version_lock_forwarder.rs::the_forwarder_keeps_agent_hooks_quiet_during_an_exclusive_version_hold,
test:crates/farhelm/src/main.rs::the_forwarders_answer_for_every_hook_is_the_hooks_own, review

### R-6TQQR: Changes to the surface are reviewed against it

Reviewers check every change that touches the surface R-A2BX8 lists against this file.

enforced_by: review

### R-6W088: The compatibility decision for what sessions hold

Beyond R-JPMV3 (the upgrade floor governs update mechanics; data compatibility is decided with the maintainer per
feature): this file is that decision for what sessions hold, and it applies from here on. Breaks already decided before
it stay as they were: R-GFN9V, R-ZZF7A, R-AZYTS, R-Q21HW, R-YD6ZS, R-97ZB5, R-EY4Z6, R-E1GAQ, R-NE68J, R-YM73E, R-FTXSA
and R-K80C8. Entry-bound session identity is one further explicit exception (R-20Q1W, R-48TET, R-TR19B, R-HDD92,
R-WYR92, R-DZJJT). These refusals also apply to agents taught the old selections by an earlier release. An agent taught
by an earlier release that a template write takes a nonblank `--resume-command` alone is refused too, with a message
that names `--yolo` and `--no-yolo` (R-HC4R4). So is one that relies on a template's "not YOLO" for a command line that
another template, `--command` or `--resume-command` supplies, in either order (R-GGHZ4, R-RWJSJ). A "not YOLO" template
stacked on a YOLO command line that stays no longer makes the launch "not YOLO". Only `--no-yolo` does.

An agent whose template write holds a setting its agent type does not offer, a current model only other agents offer, a
blank model ID or one with whitespace, or a folder other than an absolute path, `~` or a path under `~/` is refused as
well. The message names each field and how to fix or clear it (R-D3VJ6).

An agent following earlier advice to supply a host for a keyed create must not silently lose the sandbox or container
its templates select. The refusal names both flags to omit (R-RWJSJ).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_template_edits_resume_command_needs_its_own_yolo_answer,
test:crates/farhelm-helm/src/agent_requests.rs::a_host_flag_cannot_bypass_a_recipe_template,
test:crates/farhelm-helm/src/agent_requests.rs::a_template_creates_resume_command_needs_its_own_yolo_answer,
test:crates/farhelm-helm/src/agent_launch.rs::stacked_command_templates_need_an_answer_for_every_command_line,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_creates_report_all_bad_values_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_check_retained_fields_before_approval, review

### R-20Q1W: Entry-bound identity: full IDs and refused bare targets

Beyond R-XY671 (bare IDs remembered from before entry-bound identity are refused, except the exact own-bare case, with
`farhelm agent sessions` as the remedy): spawn, create and clone now print full session IDs.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::target_references_bind_the_entry_and_own_bare_equality_wins_first,
review

### R-48TET: The own bare ID stays accepted

Beyond R-XY671: the exact authenticated own-bare ID remains accepted on its requesting entry, with equality checked
before full parsing.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::target_references_bind_the_entry_and_own_bare_equality_wins_first

### R-TR19B: Self checks compare resolved pairs

Self-Delete, self-Replace and self-Prompt compare resolved (entry, session) pairs, not bare IDs.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::full_self_targets_cannot_enter_delete_or_prompt_request_fences

### R-HDD92: Taught fields under entry-bound identity

Beyond R-XY671: discovery host IDs become entry UUIDs, the JSON envelope becomes schema version 7 with a full caller ID
(a later version bumped it to 8, which R-K8HYX states as today's), and own-session and own-host markers derive from
entry-bound identity rather than global bare ownership. This exception covers those taught fields, values and markers
together.

enforced_by: review

### R-WYR92: What the entry-bound identity update leaves alone

Beyond R-XY671: supervisors, credentials and their typed relay remain unchanged by the entry-bound identity change, and
sessions keep running across the helm update.

enforced_by: review

### R-DZJJT: Consent stays with its entry

enforced_by: review

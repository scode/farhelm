# Agents start and stop cleanly behind wrappers

Farhelm no longer claims that something stopped while it still runs under `sudo`, picks up a conversation reported while
its background service was down, and starts in time after a crash with many open tabs. Launch refusals and Restart
messages say what is really wrong and what to do.

## Goal

- A conversation an agent reported while no supervisor ran is recorded when the supervisor is back, also when the
  agent's terminal is gone by then. Restart resumes that conversation, and Replace of several sessions no longer refuses
  because of such a report. A report that has to wait is retried at a slowing pace, in the end about once or twice every
  two seconds, instead of ten times a second without end.
- After a crash or power loss with many terminal tabs open, the time the supervisor needs before it answers no longer
  grows by about three seconds with every tab.
- On a Mac, and for a Linux session an earlier release started without a systemd scope, Stop, Restart, Delete and
  closing a tab follow a program started through `sudo` and what it started. When a program of another user is still
  running at the end, the action fails and says so, instead of reporting success. Delete ends the terminal first and
  fails only if the program survives that.
- A Pi or OMP add-on file that a power loss left empty or cut short is written again at the next launch, so later
  sessions are linked to their conversations again.
- The error of a Codex launch that got no answer says that a wrapper can't ask for input in the terminal during the
  check and points to a custom command instead. A check that ends without an answer leaves nothing of it running.
- On a Linux host where the supervisor runs as Farhelm's systemd service, that service's group, which holds every
  terminal on the host, is marked as one a memory-pressure service should avoid.
- Custom permission flags refuse `--append-system-prompt` for OMP, and `--no-daemon` and
  `--dangerously-bypass-hook-trust` for Codex, each with an explanation.
- The small losses that remain (reports that can't be tied to a launch once the terminal is gone, and Linux hosts that
  hide other users' processes) are named in the rules as accepted gaps, as the maintainer decided (see Spec compliance).
- An ended Grok Build 2.x session no longer says that Farhelm never captured its conversation. It says what Restart
  with… says.
- The app tells users of an old Grok choice to choose Grok Build 2.x, without naming a command-line option. Agents that
  passed `--agent grok` still get the option to use.
- Restart with… names a session file, session ID or conversation ID as the field does.

## Outcomes

No entry states a size gate. Line counts in the entries are estimates.

- `trailing-stale-report-file-terminal-less-spin-loop.md` (`fix spec+code`), PR 1. Restart resumes a conversation it
  once saw. Either save the launched program's identity and accept the report against it when the terminal is gone (a),
  or have Restart refuse or say so when a report is left waiting (b). In either case, slow down retries that the pass
  itself triggers. R-ARERC states the behavior. This plan does (a).
- `stale-tab-sockets-delay-startup.md` (`fix code`), PR 2. Settle the records at once, then remove their sockets
  together under one hold of the lock, as the orphan scan does. (The entry's alternative, a budget shorter than the
  app's wait, is not taken.)
- `unscoped-stop-misses-sudo-processes.md` (`fix code`), PR 3. Narrow: look again at accepted roots missing from the
  listing and report them as not confirmed stopped. Wide: keep other users' processes in the listing, both to follow
  their children and as evidence. This plan does the wide one.
- `torn-pi-omp-extension-never-repaired.md` (`fix code`), PR 4. Sync the file to disk before publishing it, or replace
  an existing file that is empty or a cut-off copy of the expected one; the second also repairs affected hosts. This
  plan does both with one write.
- `codex-wrapper-prompt-blocks-launch.md` (`fix spec+code`), PR 5. State in the wrapper rule and in the error's advice
  that a Codex wrapper must not ask for input, and point to a command launch instead. R-ERPMS and R-JNRYZ change.
- `trailing-bounded-cmd-ended-skips-kill-group.md` (`fix code`), PR 5. Kill the process group right after the leader is
  reaped when the check ends without an answer too; R-AZJV7 accepts the short window. Test with a background child.
- `memory-pressure-kill-can-end-all-sessions.md` (`fix code`), PR 6. Set `ManagedOOMPreference=avoid` in the service
  file and update its exact-text test.
- `omp-custom-system-prompt-overridden.md` (`fix spec+code`), PR 7. Refuse the option for OMP with an explanation, as
  decided for Claude's settings option (or join both texts into one value). R-QTED7 states the behavior.
- `codex-custom-flags-repeat-farhelm-flags.md` (`fix spec+code`), PR 7. Refuse both options for Codex with an
  explanation, and add them to R-QTED7's list.
- `trailing-grok-build-ended-never-captured-wording.md` (`fix spec+code`), PR 8. Add a Grok Build 2.x case for ended
  sessions in the app and in the supervisor's refusal, reusing the words Restart with… already shows, and name the
  exception in R-1DHJ0. R-C34JG changes with it.
- `trailing-grok-require-offered-leaks-cli-flag.md` (`fix code`), PR 9. Give the shared refusal neutral words ("choose
  Grok Build 2.x instead") and add the option only where a command line or agent asked.
- `trailing-restart-with-hardcodes-conversation-id.md` (`fix code`), PR 10. Build both sentences from the field's
  existing per-agent name.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

**The maintainer's, of 2026-12-24:**

- "Fix all" for Restart: it resumes a conversation it once saw, and a read that fails once is tried again. Extreme
  complexity for a rare case would be a reason to decide otherwise. (PRs 1 and 4)
- "Fix all" for slow work: one slow or failed thing must not block what is around it. (PRs 2 and 5)
- "Close them all" for things left running or lost. (PRs 3, 5 and 6)
- "Refuse that flag with an explanation", for OMP's and Codex's flags in the same way as for Claude's `--settings`.
  (PR 7)
- "Fix them all" for messages: each gets the smallest correction that makes it true. (PRs 8 to 10)
- May Farhelm discard a conversation report that it can't tie to a launch once the session's terminal is gone? "Discard
  it, and name this as an accepted gap". (PR 1)
- May cleanup keep missing `sudo` programs on Linux hosts that hide other users' processes? "Accept it as a named gap".
  (PR 3)

**The planner's:**

- **A waiting report is tied to its launch through the socket the launch already recorded.** Every terminal host serves
  a socket with a random name used for one launch, and the session's row, or its launch record, keeps that name after
  the host is gone. A report carries its process ancestry with each command line, including the host's, which ends with
  `--socket <path>`. So the identity (a) asks for is already saved: the process directly below that host in the report
  is the launched program. Saving its number and start time instead would need new stored state, and would not help
  sessions whose host is already gone at the update.
- **(b) is not built.** With (a), a report is left waiting only while something cannot be read.
- **Doubling pause between passes, 100 ms up to 2 s.** Two seconds is the pace of the ticker, which drains the same
  files anyway. The first retries stay fast, because a report can arrive just before its new session is published. One
  task serves all sessions, so while one session's report waits, another's can be picked up up to two seconds late, as
  the ticker already bounds. A pause per session is not worth its bookkeeping.
- **Other users' processes are kept in the listing, not only checked at the end.** The narrow variant would still miss
  `sudo` run by the agent and everything below it.
- **A signal refused for lack of permission is no longer a failure by itself.** The last check decides: gone is success,
  still running is a failure. Otherwise a `sudo` that ends by itself with its terminal would still fail the cleanup.
- **The three flags are refused whatever the current settings are**, although `--dangerously-bypass-hook-trust` is added
  only with hooks on and `--append-system-prompt` only with agent instructions on. Both are decided again at every
  start, so a flag that fits today would collide later. The user can use a command launch.
- **Delete ends the terminal before it gives up over another user's program.** Today that step normally ends an agent
  started through `sudo`. Failing before it would make such a session undeletable while its agent runs, which nobody
  decided.
- **Codex's `--enable` and OMP's `-e` stay allowed**, although Farhelm passes them too. The outcomes don't name them,
  and both are expected to accept repeats (not checked).
- **PR 7 holds two outcomes.** They are one change of one sentence in one rule. It refuses words the agent would refuse
  or ignore, and changes no permission, approval or trust decision.
- **The option `--agent grok-build` is added where the helm applies the agent's own flags**, the one place every create
  and spawn with flags passes, disposable environments included. An agent that applies an old template gets the neutral
  words, since another `--agent` would not repair the template.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-QTED7,
  R-ERPMS, R-JNRYZ, R-1DHJ0, R-C34JG, R-VWAAM, R-6HGQG, R-Q6EV7, R-75ND8, R-3XDE5, R-TMNM3, R-A2RY0, R-TC54G.

## Implementation outline

PRs are independent of each other apart from the rule texts named below. File names without a directory are under
`crates/farhelm-supervisor/src/`.

### PR 1, waiting reports

Today `host_agent_anchor` (`service/core.rs`) answers `Internal` when the session's published entry has no terminal.
`judge_report_file` (`service/report_files.rs`) puts such a report back, and putting it back wakes the watch task
(`service/report_watch.rs`) again after 100 ms.

- Pass the report's chain into `owned_terminal_anchor` and `host_agent_anchor`. When the published entry has the row's
  generation and no terminal, ask `named_socket` (`service/core/host_handover.rs`) for the launch's socket name:
  - a name: find the first link of the chain whose command line passes `may_name_socket` (`hosts/process.rs`, made
    visible in the crate, as are `named_socket` and `NamedSocket`) for that name, and use the link directly below it,
    with its process number and start time, as the anchor. `procs::anchor_chain` then checks the chain as today. No such
    link, or nothing below it: `Conflict`, which settles the report and logs the refusal.
  - `NoHostStarted` (also sessions from the time of tmux, whose address the migration emptied): `Conflict`. Nothing ties
    such a report to its launch. The maintainer accepted discarding it, and likewise a report whose chain was cut short
    below the host.
  - `Unknown` (the launch record cannot be read): `Internal`, as today.
- An entry that is not published yet, one of another generation, and a host that is there but gives no anchor keep
  answering `Internal`.
- `collect_ancestry` (`procs.rs`), which the hook runs, ends the chain at a process whose program can't be read. For a
  terminal host that is likely on a Mac after an update replaced Farhelm's program file (expected of `proc_pidpath`, not
  tested). Keep that link, with an empty program, when its command line can be read and ends with `--socket` and an
  absolute path, then stop there. The re-read at the end treats a program that still can't be read as unchanged. No
  per-agent check reads a link above the terminal root, and an empty program matches none of them.
- `apply_report_files` returns whether any session's drain ended in `Disposition::Retry`. The watch task keeps its pause
  in a local variable: doubled up to 2 s after a pass that put something back, 100 ms again after one that did not. The
  events themselves are still never dropped.
- Correct the docs of `ChainLink` and `collect_ancestry` (`procs.rs`), and of `serialize_within_cap` (`hook_report.rs`),
  whose cut can now drop a host's link that a session without a terminal needs.
- Correct the docs of `host_agent_anchor`, `DRAIN_GAP` and the `report_files` module, and the comment of
  `may_name_socket`, which says it is safe in one place only. It is safe here because the name is random and unique per
  launch, and a match only selects a link of the report's own chain.

Not built: new columns or files, a limit on how often a report is retried, a message about waiting reports.

Tests: a session reloaded without a terminal and with a waiting report records the new conversation, and Restart resumes
it; Replace of several sessions no longer refuses it; a chain that names another socket is refused and removed; a row
without address and launch record settles its report; an unreadable launch record keeps it; the pause grows, stops at 2
s and starts over; a chain that holds the launched program but stops before its host is refused, and admitted while the
terminal is still published; collection keeps a host's link whose program can't be read (with an injected read), and no
other such link. `a_host_agents_hook_anchor_is_its_child` gains the case without a terminal.

Uncertain: that nothing later in admission (`report_conversation` and the per-agent proofs) needs a live terminal.
Reports of an ended host whose terminal is still published are admitted today, so none is expected; the first test
settles it. An ancestry whose collection stopped before it reached the host is refused. Collection stops after 64
levels, past 1 MiB of command lines, at a process other than the host whose program can't be read, below a link that
changed meanwhile, and where the report file would exceed 2 MiB. All are rare, and the maintainer accepted the loss.

Rules: R-BDF3S, R-BT97N, R-VCBN1, R-TN3Y6, R-6EKEX, R-BXHPM; changes R-ARERC, R-T2GB1, R-3M9FH, R-BD3SZ, R-D1NGW,
R-6HGQG, R-Q6EV7, R-75ND8 and R-3XDE5.

### PR 2, the startup cleanup of tabs

`reclaim_record` (`service/core/host_reclaim.rs`) calls `remove_ended_socket` for each record. That takes `host_scan`
exclusively for the whole removal, about 3 s, so the records queue behind each other.

- For a record whose socket is gone, `reclaim_record` returns the socket and the record's path as a new `Done` variant
  instead of removing them. The loop in `reclaim_orphaned_hosts` collects those. Whenever some are waiting and no
  removal runs, it starts one task that takes `host_scan` exclusively once, runs `remove_ended_socket_file` for all of
  them together, then removes the records and reports each result. `scan_for_orphans` already has the block that removes
  several at once and reports a panicked removal: move it into a private helper that both use. The caller holds the
  lock, since the scan holds it for longer.
- What arrives while a removal runs goes into the next one, so a record that takes long to settle holds up no other.
- A removal task cut off by the budget or by a panic leaves its items for the next start, each one logged, as today.
- Correct the docs that say everything runs at once (`ORPHAN_RECLAIM_BUDGET`, the module docs).

`remove_ended_socket` stays for its other callers. The budget, what counts as an orphan, and what is reclaimed do not
change (R-7NVTN).

Tests: extend the style of `an_existing_sessions_dead_tabs_are_cleaned_up_after_a_restart`
(`crates/farhelm/tests/e2e/host_reclaim.rs`) to several killed tab hosts, and check that no record or socket is left and
that the start took clearly less than the sum of the refusal windows (about 3 s per tab), with enough tabs for a wide
margin. Do not add a counter to product code for the test.

Rules: R-S9BVK (true again), R-JNRMR, R-T7MEZ, R-BJ60B, R-6WJ4G, R-4445Z, R-2BBXB, R-SSKFZ, R-7NVTN.

### PR 3, processes of other users

`procs::snapshot` leaves out other users' processes on both platforms. `enumerate_tree` (`service/sweep.rs`) then drops
a root it had already validated, and `expand_ppid_closure` cannot walk through `sudo`.

- Give `procs` a listing that keeps other users' rows and says which they are; `snapshot` becomes that listing without
  them. On Linux, a row of another user that cannot be read is skipped without an error, as an ordinary restriction. The
  sweep's `snapshot_proc` uses the full listing. `socket_process` in `hosts/process.rs` keeps `snapshot`, whose contract
  is this user's processes.
- Do not read the environment of another user's process. Such a process gets into the sweep only as a validated root, or
  as a descendant of a process already claimed.
- `signal_validated` treats `EPERM` like a signal that reached nobody. `confirm_gone` already reports every survivor.
  For one this user may not signal (`kill` with signal 0 answers `EPERM`) it says, for example: "process 123 runs as
  another user, for example through sudo, so Farhelm can't stop it. End it in a terminal on that host, then try again."
- When the only survivors are processes this user may not signal and nothing else failed, the sweep's error carries
  their process numbers and start times. Every caller treats it as the failure it is, except Delete:
  `finish_teardown_steps` (`service/teardown.rs`) goes on to end the session's terminal and agent hosts, then looks at
  those processes again with the same bounded wait (`confirm_gone`), and fails with the same message if one still runs.
  The order of R-FYA95 stays, and the row and its launch records stay on failure, as today.
- Correct the docs of `snapshot`, which say that such rows are of no use, and those of `signal_validated`.

What users will notice: Stop, Restart, Delete or closing a tab now fails while a `sudo` program survives it. A program
in a tab's foreground often does not survive, because ending the tab's shell hangs it up. An agent wrapped in
`sudo -u someone` has to be ended by the user before Stop or Restart succeeds. Delete ends its terminal, which normally
ends it.

Remains: on a Linux host that hides other users' processes (`hidepid`), a session from an earlier release without a
scope still cannot be checked this way: the hidden program reads as gone. This is so today. The maintainer accepted it
as a named gap. Also, after a failed attempt ended the agent, a later attempt no longer finds a `sudo` program the agent
had started, as with any detached process (R-EWWP0).

Tests, on tables and with injected reads, since tests cannot run `sudo`: the walk reaches a user's process below another
user's one; a validated root of another user stays in the result; an unreadable row of another user gives no error; a
survivor that refuses the signal fails the sweep with the new words; one that refuses it and then ends does not; Delete
with such a survivor ends the hosts, succeeds when it is gone then, and keeps the session when it is not; any other
sweep failure still stops Delete before the hosts.

Rules: R-A2RY0, R-TMNM3, R-VWAAM, R-EWWP0, R-MMTRR, R-M2CHK, R-SQN98, R-KQHJK, R-AZJV7, R-FYA95, R-FKDYP, R-K3WPG,
R-V41AF, R-W9PAV; changes R-5FYAM, R-1P2ZG, R-VWAAM, R-TMNM3, R-A2RY0 and R-TC54G.

### PR 4, the Pi and OMP add-on

`materialize_asset` (`pi_extension.rs`) publishes with a hard link and no sync, and refuses any file that differs.

- Read the existing file first as raw bytes: `records::open_regular_file`, which follows no link, and at most one byte
  more than expected, as `agent_kind/persistent_hooks.rs` does. Today's read decodes the text and replaces a character
  cut in half, and OMP's file holds such characters, so a cut-off copy would not be recognized. Equal bytes: use it.
  Missing, empty, or a shorter beginning of the expected bytes: write it with `overwrite_private_file_sync`
  (`crates/farhelm-common/src/files.rs`), which syncs the file and renames it into place, inside `spawn_blocking`.
  Anything else, including a link: refuse, as today.
- Two launches that write at the same time write the same bytes.
- Name this file in the module docs of `files.rs`, whose best-effort tier says it has one user.

Tests: an empty file and a cut-off one are replaced, for both agents, with the exact bytes and mode 0600, also when
OMP's file is cut inside a character; the existing refusal tests stay.

Rules: R-GC9N8, R-YT575, R-TA0BV, R-A3KJQ, R-Q6EV7; changes R-EAW2W.

### PR 5, asking Codex for its folder

- Advice in `codex::home_probe` (`agent_kind/codex.rs`), added to the present text: "A wrapper can't ask for a password
  or other input in the terminal during this check. If yours does, start Codex with a custom command instead, and set
  permissions and effort in that command."
- In `exchange_request` (`bounded_command.rs`), the case where the output ended without an answer calls `kill_group`
  right after the leader is reaped, before it returns, also when the write failed. Whether the leader exited by itself
  or not, its status is still reported.
- The docs of `run_until_answered` and `ask_profile_home` say what now holds.

Not built: handing the terminal to the check, or noticing a stopped child.

Tests: the refusal of a launch behind a wrapper that never answers names input and the custom command
(`a_codex_that_cannot_be_asked_fails_to_start_and_says_why` and the unit test of the advice); a program that starts a
background child with redirected output and exits without an answer leaves no such child.

Rules: R-T7RS3, R-3E2NR, R-85Y2P, R-EM332, R-AZJV7; changes R-ERPMS and R-JNRYZ.

### PR 6, memory pressure

Add `ManagedOOMPreference=avoid` to `[Service]` in `crates/farhelm-helm/units/farhelm-supervisor.service.in`, the line
to `the_supervisor_unit_renders_to_its_exact_reviewed_text` (`crates/farhelm-helm/src/units.rs`), and the reason to the
docs of `render_supervisor_unit`: the group holds every terminal and agent host, while the agents have groups of their
own. systemd-oomd honors the setting for memory pressure when the group and the watched ancestor have the same owner,
which is the case for user services, and picks the group only when nothing else is left. It does not cover swap-based
kills. An older systemd ignores an unknown setting with a log line.

The desktop app starts its own machine's supervisor without the unit, so a Linux desktop running the app does not get
the setting. The outcome asks only for the service file. The setting reaches an existing host when its unit is next
written, by an install or an update. Units are written when their content differs (R-GK76R). Check that no other test or
fixture holds the old text.

Uncertain: which distributions turn this kill on, and whether Farhelm's group would have been picked. The maintainer
decided to set it regardless.

Rules: R-VN3V4, R-SCDAF, R-GK76R; adds a rule for the setting, whose ID `scripts/spec-for new-id` gives. The docs then
give the reason in short and cite it.

### PR 7, flags Farhelm passes itself

In `validate_custom_options` (`crates/farhelm-helm/src/launches.rs`):

- Codex: also refuse `--no-daemon` and `--dangerously-bypass-hook-trust`, compared before any `=`. Message: "Remove the
  --no-daemon option from Custom permission flags. Farhelm already passes it to Codex." The other one is passed only
  with hooks on, so: "Remove the --dangerously-bypass-hook-trust option from Custom permission flags. Farhelm passes it
  to Codex itself when it follows the conversation."
- OMP moves out of the group without checks: refuse `--append-system-prompt`, value separate or joined. Message: "Remove
  the --append-system-prompt option from Custom permission flags. Farhelm uses it for its own instructions, and OMP
  keeps only the last one. Put your instructions in the first message instead."

Only words before a bare `--` count. The match repeats this scan for each option already; put it in one private helper
that takes the option names, except for Codex's joined `-pVALUE`. Sessions, templates and recent setups saved with such
a flag behave as R-QTED7 says for the flags reserved earlier. As with those, an agent's copy of such a session is
refused on a host that asks before YOLO launches (R-6HYAQ). Whether Codex refuses the repeated options was not checked,
so no text may claim it. An optional note in `website/docs-notes.d/`, beside `claude-settings-flag-refused.md`, can name
the new flags.

Tests: modeled on `codex_custom_flags_refuse_a_profile_option_before_the_delimiter` and
`claude_custom_flags_refuse_a_settings_option_before_the_delimiter`: each spelling is refused, words after `--` and
similar names are not, and `--enable` and `-e` still pass. The hook-trust message does not claim that Farhelm always
passes the option.

Rules: R-JW1F1, R-89YGK, R-6HYAQ, R-ZW5KV, R-46AQ9, R-YD5T9, R-QGPGP, R-ANJE2; changes R-QTED7.

### PR 8, ended Grok Build 2.x sessions

- `not_captured_clause` (`crates/gui/farhelm-gui/src/session_list/restart.rs`): for an ended session whose launch
  `reports_before_records`, "Farhelm couldn't find a saved conversation to resume for this Grok session;" and then the
  way to start over. The verification and feedback sentences after it stay. Its docs and those of the function below
  name the case.
- `RestartOffer::unavailable_reason` (`crates/farhelm-proto/src/lib.rs`): an arm for an ended session whose readiness is
  `RestartReadiness::GrokBuild`: "Restart needs this session's own conversation, and Farhelm couldn't find a saved
  conversation to resume for this Grok session; Replace starts the session over".

Old Grok launches and hook setup problems are answered before these arms, as today. Tests: both texts for an ended Grok
Build 2.x session, and unchanged words for a running one, an ended Claude one and old Grok. The loop in the
`farhelm-proto` test that expects "never captured" of every agent gets the exception by readiness.

Rules: R-S249S, R-MJ1HM, R-BJG3D; changes R-1DHJ0 and R-C34JG.

### PR 9, the old Grok refusal

- `LaunchHarness::require_offered` (`crates/farhelm-proto/src/launch.rs`) ends, for old Grok, with "Choose Grok Build
  2.x instead." in place of the sentence with the option.
- Beside it, a small method on the exhaustive launch compatibility names the agent type to choose instead, for a flag:
  `grok-build` for old Grok, none otherwise.
- `agent_launch::resolve_with` (`crates/farhelm-helm/src/agent_launch.rs`) applies the request's own flags last, for
  every `farhelm agent create`, `--recipe` and recipe templates included, and every `farhelm spawn` with launch flags.
  When that step refuses the agent type named in the flags and there is a replacement, it appends "Use --agent
  grok-build." to the refusal, which still goes through `flag_refusal` and so names the flag (R-WKNSN). The order of
  checks does not change (R-HVVWM). `spawn --inherit-agent`, `agent clone` and writing a template with an old type have
  their own words and stay.

Every other caller keeps `require_offered`. Tests: the app's launcher, templates list, editor and template application
show no `--agent`; the end-to-end test of retired Grok still finds `--agent grok-build` for `create` and `spawn`; a unit
test finds it for `create --recipe` and for a create with a recipe template, and finds `--agent` in Cursor's refusal; an
old template applied by an agent gets the neutral words.

Rules: R-BA5NJ, R-WKNSN, R-HVVWM, R-89YGK, R-MDN9D, R-RQBTB, R-SMPC8, R-WQSFF, R-SN1KA.

### PR 10, Restart with… names the field

Turn the match of `conversation_label` (`crates/gui/farhelm-gui/src/launcher/view/more_options.rs`) into one that gives
the name as used inside a sentence, and make the label from it with the existing `capitalized` (`launcher/request.rs`):
"conversation ID", "session ID", "session file". Use it in `restart_refusal` (`launcher/request.rs`) for "Enter a … to
restart", and in the Reset choices help (`launcher/view.rs`) for "… and clear the …." With no agent chosen, both say
"conversation ID". The label's own capitals stay.

Tests: both sentences for Pi or OMP, Goose and Claude; the existing expectations for the conversation ID stay.

Rules: R-QD59H, R-2H1PS, R-RXD4A.

## PR stack

| #  | Bookmark             | Findings                                                                            | Size | Rule files edited                                                                                                                                                                                                                                                |
| -- | -------------------- | ----------------------------------------------------------------------------------- | ---- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `reports-settle`     | `trailing-stale-report-file-terminal-less-spin-loop`                                | 150  | `crates/farhelm-supervisor/src/service/capture/INTERNALS.md`, `crates/farhelm-supervisor/src/service/capture/CONTRACT.md`, `crates/farhelm-supervisor/src/procs/CONTRACT.md`, `crates/farhelm-supervisor/src/procs/INTERNALS.md`, `CONTRACT/sessions-restart.md` |
| 2  | `reclaim-together`   | `stale-tab-sockets-delay-startup`                                                   | 90   | none                                                                                                                                                                                                                                                             |
| 3  | `sudo-seen`          | `unscoped-stop-misses-sudo-processes`                                               | 150  | `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, `CONTRACT/process-cleanup.md`                                                                                                             |
| 4  | `addon-repaired`     | `torn-pi-omp-extension-never-repaired`                                              | 55   | `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`                                                                                                                                                                                                          |
| 5  | `codex-check`        | `codex-wrapper-prompt-blocks-launch`, `trailing-bounded-cmd-ended-skips-kill-group` | 65   | `CONTRACT/launch-agent-options.md`, `crates/farhelm-supervisor/src/launch/CONTRACT.md`                                                                                                                                                                           |
| 6  | `memory-pressure`    | `memory-pressure-kill-can-end-all-sessions`                                         | 15   | `crates/farhelm-helm/src/provisioning/CONTRACT.md`                                                                                                                                                                                                               |
| 7  | `reserved-flags`     | `omp-custom-system-prompt-overridden`, `codex-custom-flags-repeat-farhelm-flags`    | 60   | `CONTRACT/launch-agent-options.md`                                                                                                                                                                                                                               |
| 8  | `grok-ended-words`   | `trailing-grok-build-ended-never-captured-wording`                                  | 50   | `CONTRACT/session-view.md`                                                                                                                                                                                                                                       |
| 9  | `old-grok-words`     | `trailing-grok-require-offered-leaks-cli-flag`                                      | 45   | none                                                                                                                                                                                                                                                             |
| 10 | `restart-with-words` | `trailing-restart-with-hardcodes-conversation-id`                                   | 30   | none                                                                                                                                                                                                                                                             |

Every PR is a `fix` and adds a changelog fragment. PRs 1, 3, 5, 7 and 8 add dated entries to history files: PR 1 for
R-ARERC and R-T2GB1 in the capture module's (the `procs` module has none) and for its accepted gap in
`spec-lore/HISTORY.md`; PR 3 for R-VWAAM ("Close them all") and its accepted gap there, and for R-1P2ZG in the sweep
module's; PR 5 for R-JNRYZ in the launch module's and for R-ERPMS in `spec-lore/HISTORY.md`; PR 7 for R-QTED7 and PR 8
for R-1DHJ0 and R-C34JG there too, naming the outcome and "Fix them all". The entries for the two gaps name the
maintainer's answers of 2026-12-24.

## Dependencies

- `restart-finds-the-conversation`. It adds reports that are tried again for up to a minute, and rewrites the same rule
  about them (R-ARERC). This plan changes how fast every such report is tried again, and which are tried at all.

Shared text only, in either order:

- `restart-finds-the-conversation` also adds a read to `bounded_command.rs`, where PR 5 edits another function, and
  edits R-75ND8's detail.
- `deletes-finish-or-say-why` edits process cleanup in the sweep's callers. PR 3 changes only what the sweep sees and
  how it reports a survivor, and an unconfirmed cleanup already means the same there. Both edit R-1P2ZG's list.
- `tab-closes-ask-and-report` shows why closing a tab failed, which PR 3's new message uses.
- `launch-answers-tell-the-truth` and `folders-stay-with-their-machine` edit the launcher near PR 10's sentences.
- `direct-agent-codex` (held) edits R-1DHJ0, R-QTED7 and the list of agent types beside `require_offered`.

Where another plan has changed a quoted text first, start from the text then on main and add only this plan's change.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/agents-start-behind-wrappers`: after claiming the plan, find its directory with
`cargo xtask records path plan/agents-start-behind-wrappers`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/agents-start-behind-wrappers/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-agents-start-behind-wrappers-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-BDF3S, R-BT97N, R-VCBN1: drains never overlap, the watch task loses no event, the ticker drains too, and admission
  keeps its five steps.
- R-6EKEX: a host that may still run is never treated as gone.
- R-BXHPM: a socket name in a command line is matched only where a match can't pick a foreign process.
- R-E424H: collection climbs, then re-reads every link and cuts below one that changed. R-QFMDE, R-8FZZA: custom agents'
  reports count alike.
- R-0T985: the same account is the trust boundary for reports.
- R-TN3Y6: a report is anchored at the host's child, and waits while the session's entry is not published.
- R-GC9N8: a conversation learned just before a crash may be forgotten.
- R-S9BVK, R-4445Z, R-2BBXB, R-SSKFZ: the reclaim's budget, ordinary cost, known gap and limits.
- R-JNRMR, R-T7MEZ, R-BJ60B, R-6WJ4G, R-ZBTJ4: an ended host's socket is removed under an exclusive `host_scan` hold and
  after a second look, its record last. PR 2 takes the hold once for several.
- R-XDD1K: start-up work after the socket is bound survives a kill. PR 2's comes before it and keeps that property too.
- R-7NVTN: no new or wider start-up sweep or lock between processes. PR 2 reorders an approved one.
- R-A2RY0, R-TMNM3: cleanup that is not confirmed fails visibly (both also change, below).
- R-EWWP0, R-MMTRR, R-M2CHK, R-SQN98: the accepted limits of cleanup without a scope stay.
- R-WBB7X, R-CCZG5, R-PHXYW: a failed Stop, Delete or tab close keeps its consequences for Replace and Suspend.
- R-FYA95, R-K3WPG, R-FKDYP: Delete ends the hosts after the sweep and removes the session in any state; a session kept
  after a failed Delete may have lost its terminal.
- R-V41AF, R-YQ043: when the sweep is left out for a scoped launch or tab. PR 3 changes what the sweep sees, not when it
  runs.
- R-W9PAV, R-YDVED: a tab close that can't be confirmed says so and keeps the tab. It retries on its own, except a
  user's close that fails while the shell still runs. A tab whose host is confirmed ended is hidden at once.
- R-0GZCQ, R-AXJCJ: a failure is concrete and can be acted on without SSH.
- R-KQHJK, R-JYC0E: kill roots, and when a scope replaces the sweep.
- R-AZJV7: a process number may be reused within a short window.
- R-YT575, R-TA0BV, R-A3KJQ, R-KGEXY: exact bytes, a private file, no links, and the older OMP file is never
  overwritten.
- R-T7RS3, R-3E2NR, R-85Y2P, R-EM332: how Codex is asked, and that a launch without an answer fails visibly.
- R-VN3V4, R-SCDAF: stopping the supervisor leaves the hosts running, in the supervisor's group. R-GK76R: a unit is
  rewritten when its content differs. R-JDFW5, R-AHQVJ, R-FF6BP: what the unit already sets, and only for supervisors it
  started. R-Y06B7, R-8E43S, R-2CT9W: the desktop app starts its own machine's supervisor without the unit.
- R-JW1F1, R-89YGK, R-EC7RJ, R-P2C21: stored commands are reused as they are. R-6HYAQ: only a launch this version would
  compose counts as non-YOLO for agents.
- R-ZW5KV, R-46AQ9, R-YD5T9, R-QGPGP, R-ANJE2: what Farhelm passes to Codex and when, and its instructions.
- R-QSBGB, R-6CA7Y, R-416A7, R-NZB2S, R-DHX8N: the trust options users may give in Custom flags stay allowed, and words
  after a bare `--` stay as typed.
- R-A2100, R-2EJVX: how a wrapper runs, and that Farhelm does not inspect it.
- R-S249S, R-MJ1HM, R-BJG3D: when Grok's conversation can be resumed. Only words change.
- R-BA5NJ, R-ZZXEG: `--agent grok` is refused with the option to use, on every create path.
- R-WKNSN, R-HVVWM: templates apply first, then flags, and a flag's refusal names the flag.
- R-48XTJ: per-agent decisions stay in exhaustive matches.
- R-RQBTB, R-SMPC8, R-WQSFF, R-SN1KA, R-FYFY9, R-MDN9D, R-QWZHF, R-S701A: old Grok and Cursor choices stay readable and
  refused.
- R-QD59H, R-2H1PS, R-RXD4A: the field's name per agent, and when Restart with… can be used.

### Must change

All but the last two entries follow from the outcomes, apart from the last sentence of R-T2GB1's new paragraph. Those
follow from the maintainer's two answers of 2026-12-24. No security, approval or global rule changes beyond what the
outcomes decide: R-QTED7 is about permission flags, and its change is the maintainer's decision.

**R-ARERC**, `crates/farhelm-supervisor/src/service/capture/INTERNALS.md`, PR 1. Follows from the outcome. "Current" is
what `restart-finds-the-conversation` leaves.

Current summary: "Settled reports are deleted; unreadable, `Internal`-refused or generation-raced ones are put back
unless the slot was refilled, ending that session's pass; anchor mismatches are discarded."

Proposed summary: "Settled reports are deleted; unreadable, `Internal`-refused or generation-raced ones are put back
unless the slot was refilled, ending that session's pass, and are tried again after a pause that grows to at most two
seconds; anchor mismatches are discarded."

Current detail:

> An `Internal` refusal is a store or terminal host that could not be read, or a reporting process or a Codex
> conversation file that could not be read. The process and file failures count as `Internal` for at most one minute
> from the first of them since the session last settled a report. After that the report is refused, or ignored as
> unproven. A Grok report whose conversation files could not be read is tried again for the same time, after it was
> stored without a Restart offer (R-WAVPT). Such a report was admitted, not refused (R-8XGJP); only its file check is
> repeated. A report put back while its slot was refilled loses to the newer report. An ended terminal host can still
> supply its retained child anchor for a report from that launch; a missing or unavailable terminal or child anchor
> gives the retryable `Internal` result.

Proposed detail:

> An `Internal` refusal is a store or terminal host that could not be read, or a reporting process or a Codex
> conversation file that could not be read. The process and file failures count as `Internal` for at most one minute
> from the first of them since the session last settled a report. After that the report is refused, or ignored as
> unproven. A Grok report whose conversation files could not be read is tried again for the same time, after it was
> stored without a Restart offer (R-WAVPT). Such a report was admitted, not refused (R-8XGJP); only its file check is
> repeated. A report put back while its slot was refilled loses to the newer report. An ended terminal host can still
> supply its retained child anchor for a report from that launch. When the session is published without a terminal, the
> report is anchored through the socket its launch recorded (R-T2GB1) and then judged like any other. The retryable
> `Internal` result remains for a session not published yet, a terminal host that is there but gives no anchor, and a
> launch record that cannot be read.
>
> Putting a report back wakes the watch task again. Its pause between passes therefore doubles while passes put
> something back, from 100 ms up to the ticker's two seconds, and starts over after one that does not. The pause is
> shared: while one session's report keeps being put back, another session's new report can wait as long (R-D1NGW).

**R-T2GB1**, `crates/farhelm-supervisor/src/procs/CONTRACT.md`, PR 1. Follows from the outcome, except the last sentence
of the new paragraph, which follows from the maintainer's answer of 2026-12-24 on reports that can't be tied to a
launch.

Current summary: "The hook records its own ancestry when it reports, and the supervisor anchors that chain at the
session's current terminal root process and cuts it there; the chain must be one unbroken parent line within the depth
and argv budgets."

Proposed summary: "The hook records its own ancestry when it reports, and the supervisor anchors that chain at the
session's current terminal root process (when the session holds no terminal, at the link directly below its host in the
chain; detail) and cuts it there; the chain must be one unbroken parent line within the depth and argv budgets."

Current detail:

> The hook records its own process ancestry when it makes a report (collection, R-3M9FH). Anchoring runs in the
> supervisor, when it applies the report: the chain must contain the session's current terminal root process (its
> terminal host's child), by pid and start token pinned while that process ran, and by pid alone for a child that had
> already exited when its host was adopted (`procs::TerminalAnchor`), and the chain is cut there. It must be one
> unbroken line of parents within the depth and argv budgets, re-checked here because by now the chain is file input.
>
> Why: the chain arrives as file input, so the supervisor cannot trust the hook's own checks; and since every launch
> runs a new root process, the anchor is what ties a report to its launch.

Proposed detail:

> The hook records its own process ancestry when it makes a report (collection, R-3M9FH). Anchoring runs in the
> supervisor, when it applies the report: the chain must contain the session's current terminal root process (its
> terminal host's child), by pid and start token pinned while that process ran, and by pid alone for a child that had
> already exited when its host was adopted (`procs::TerminalAnchor`), and the chain is cut there. It must be one
> unbroken line of parents within the depth and argv budgets, re-checked here because by now the chain is file input.
>
> When the session is published without a terminal, the supervisor holds no host that could name its child. The chain
> must then contain the host itself: a link whose command line ends with `--socket` and a path with the socket name the
> session's current launch recorded. The link directly below it is the terminal root process. A chain without such a
> link is refused, also when it contains the terminal root process but was cut below the host (accepted gap, R-6HGQG).
>
> Why: the chain arrives as file input, so the supervisor cannot trust the hook's own checks; and since every launch
> runs a new root process, the anchor is what ties a report to its launch. A socket name is random and used for one
> launch, so it ties a report to its launch as well.

**R-3M9FH**, `crates/farhelm-supervisor/src/procs/INTERNALS.md`, PR 1. Follows from the outcome (accept the report when
the terminal is gone). The summary and the rest of the detail stay.

Current sentence in the detail: "Each edge captures its image (an unreadable image ends collection there) and its argv
as optional evidence: the /proc exe link plus a bounded NUL-separated cmdline on Linux, a bounded `KERN_PROCARGS2` argv
reader on macOS, 64 KiB per process and 1 MiB per walk."

Proposed: "Each edge captures its image (an unreadable image ends collection there; the edge is kept, with an empty
image, only when its command line is a terminal host's, whose program file an update may have replaced, since R-T2GB1
can need it) and its argv as optional evidence: the /proc exe link plus a bounded NUL-separated cmdline on Linux, a
bounded `KERN_PROCARGS2` argv reader on macOS, 64 KiB per process and 1 MiB per walk."

**R-5FYAM**, `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, PR 3. Follows from the outcome. The summary
stays: "Ending a terminal is not enough to reap a session: the portable sweep combines the terminal root's descendant
tree with environment-marker selection."

Current detail:

> Beyond R-6EZDQ (a session owns its whole process tree): a terminal's hangup reaches only its foreground processes, and
> daemonized descendants escape it. The portable sweep therefore combines the descendant tree of the terminal's root
> process (its terminal host's child) with environment-marker selection through the platform process API.

Proposed detail:

> Beyond R-6EZDQ (a session owns its whole process tree): a terminal's hangup reaches only its foreground processes, and
> daemonized descendants escape it. The portable sweep therefore combines the descendant tree of the terminal's root
> process (its terminal host's child) with environment-marker selection through the platform process API. The tree
> includes processes of other users that the host lets Farhelm see, such as `sudo`, and is followed through them.
> Farhelm may not be able to signal them, so one that still runs at the end leaves the cleanup unconfirmed (R-TMNM3).

**R-BD3SZ**, `crates/farhelm-supervisor/src/service/capture/INTERNALS.md`, PR 1. Follows from the outcome. The detail
stays.

Current summary: "A drain takes a slot by renaming it to a private name, checks the report's basics, anchors its chain
at the current terminal root, then runs the five-step admission."

Proposed summary: "A drain takes a slot by renaming it to a private name, checks the report's basics, anchors its chain
at the launch's terminal root (when the session holds no terminal, found through the recorded socket, R-T2GB1), then
runs the five-step admission."

**R-D1NGW**, `crates/farhelm-supervisor/src/service/capture/CONTRACT.md`, PR 1. Follows from the outcome ("slow down
retries that the pass itself triggers"). The summary stays.

Current detail:

> macOS backend batching can add latency; pickup on Linux is normally well below a second. A report made while no
> supervisor runs waits on disk for the next one. A supervisor older than the hook binary (mid-update) may miss reports
> briefly.

Proposed detail:

> macOS backend batching can add latency; pickup on Linux is normally well below a second. While a report that has to
> wait is being tried again (R-ARERC), pickup of other reports can take up to the ticker's two seconds. A report made
> while no supervisor runs waits on disk for the next one. A supervisor older than the hook binary (mid-update) may miss
> reports briefly.

**R-1P2ZG**, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PR 3. Follows from the outcome ("report them as
not confirmed stopped"). The summary, the other list items and the other paragraphs stay.

Current end of the detail's first paragraph: "and an agent host whose tag the session's runtime found foreign or cannot
read (R-FYA95)."

Proposed: "an agent host whose tag the session's runtime found foreign or cannot read (R-FYA95); and a root process of
another user, such as an agent started through `sudo`, that a process sweep (R-V41AF) finds running and that survives
the end of its terminal or agent host, until someone ends it."

**R-VWAAM**, `CONTRACT/process-cleanup.md`, PR 3. Follows from the outcome. The summary and the accepted gap stay.

Current end of the detail's first paragraph: "A host never read to pin its child gives no root, so then only markers
reach the tree."

Proposed: "A host never read to pin its child gives no root, so then only markers reach the tree. Processes of other
users in that tree, such as a program started through `sudo`, are followed too, where the host lets Farhelm see them
(R-TMNM3). Farhelm may not be able to end them. One that still runs makes the operation fail (R-A2RY0), for Delete only
if it also survives the end of its terminal, and the user ends it on the host. A later attempt no longer finds one whose
parent has ended meanwhile, as with any detached process (R-EWWP0)."

**R-EAW2W**, `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`, PR 4. Follows from the outcome.

Current summary: "Pi loads a versioned TypeScript extension that Farhelm materializes with private permissions under its
state directory."

Proposed summary: "Pi loads a versioned TypeScript extension that Farhelm materializes with private permissions under
its state directory, and writes again when the file there is empty or cut short."

Current detail: "Beyond R-A3KJQ."

Proposed detail: "Beyond R-A3KJQ. A file that already holds the expected bytes is used as it is. A power loss can leave
the file empty or as a shorter beginning of the expected bytes. Farhelm writes such a file again. Anything else at that
path, a link included, is refused. OMP's asset follows the same rule (R-YT575)."

**R-ERPMS**, `CONTRACT/launch-agent-options.md`, PR 5. Follows from the outcome ("State in the wrapper rule and in the
error's advice that a Codex wrapper must not ask for input, and point to a command launch instead").

Current summary: "The wrapper prefix is a shell-style word list placed before both start and resume commands (also
before Goose's `env` words, and before Codex's home probe, R-T7RS3), each word kept exactly as typed."

Proposed summary: "The wrapper prefix is a shell-style word list placed before both start and resume commands (also
before Goose's `env` words, and before Codex's home probe, R-T7RS3, during which it must not ask for input in the
terminal), each word kept exactly as typed."

Current detail:

> Each word keeps its quotes and escapes exactly as typed. A Codex launch that carries a per-session profile also runs
> the prefix once before the session, in front of the launch's own Codex program with `app-server --listen stdio://`, to
> ask Codex for its configuration home (R-T7RS3). A wrapper therefore runs twice for such a launch. Such a launch fails,
> with an error saying so, when the wrapper does not pass that subcommand through or Codex behind it does not answer.

Proposed detail:

> Each word keeps its quotes and escapes exactly as typed. A Codex launch that carries a per-session profile also runs
> the prefix once before the session, in front of the launch's own Codex program with `app-server --listen stdio://`, to
> ask Codex for its configuration home (R-T7RS3). A wrapper therefore runs twice for such a launch. Such a launch fails,
> with an error saying so, when the wrapper does not pass that subcommand through or Codex behind it does not answer.
>
> During that first run the wrapper must not ask for input in the terminal, such as a password: the probe is not given
> the terminal, so nobody can answer there and the launch fails. Someone whose wrapper has to ask uses a command launch
> declared as Codex instead, which is not asked first. That launch carries no effort, workspace trust or Guarded
> settings from Farhelm (R-T7RS3), so the command has to set them itself.

**R-JNRYZ**, `crates/farhelm-supervisor/src/launch/CONTRACT.md`, PR 5. Follows from the outcome. The first paragraph of
the detail and its last two ("With an answer …" to "… when it stayed open") stay word for word, except as given here.

Current summary: "A profile's home probe runs the given argv with one request line on stdin, in the agent's directory
and environment minus the session token and supervisor socket, as its own process group with stdout and stderr capped
and one deadline; no usable answer refuses the launch through the sentinel, naming the agent, the reason, exit status
when available, bounded control-escaped stderr (never stdout) and the probe's advice, and writes no profile and no
record (detail)."

Proposed summary: "A profile's home probe runs the given argv with one request line on stdin, in the agent's directory
and environment minus the session token and supervisor socket, as its own process group, killed however the probe ends,
with stdout and stderr capped, one deadline and no use of the terminal to ask for input; no usable answer refuses the
launch through the sentinel, naming the agent, the reason, exit status when available, bounded control-escaped stderr
(never stdout) and the probe's advice, and writes no profile and no record (detail)."

Current second paragraph of the detail:

> The shim runs the probe after the trust edit and right before the profile write, with the agent's environment contract
> (PATH, session markers, the spec's extra environment, `PWD`) but without the session token and supervisor socket: the
> probe is not the agent and authorizes nothing. It writes the request line and a newline to the probe's stdin and keeps
> stdin open until a stdout line answers, then closes it. It captures a bounded prefix of stderr and drains the rest so
> a noisy wrapper can still answer. It reads at most 64 KiB of stdout before the answer, and gives it 30 seconds to
> answer (a wrapper may start a container or fetch Codex first); at the deadline or past the stdout cap it kills the
> probe's process group. An answered probe gets up to 2 seconds more (never past the 30) to exit at the end of its
> input, and its process group is then killed whether or not it did, so nothing it started outlives the probe. The
> answer is the first stdout line that parses as JSON, carries the request's `id` when the request has one, and holds a
> nonempty absolute path at the pointer. With an answer the exit status is ignored. A relative or empty path, other
> output, a probe that cannot be started, a timeout and a flood are no answer.

Proposed second paragraph of the detail:

> The shim runs the probe after the trust edit and right before the profile write, with the agent's environment contract
> (PATH, session markers, the spec's extra environment, `PWD`) but without the session token and supervisor socket: the
> probe is not the agent and authorizes nothing. It writes the request line and a newline to the probe's stdin and keeps
> stdin open until a stdout line answers, then closes it. It captures a bounded prefix of stderr and drains the rest so
> a noisy wrapper can still answer. It reads at most 64 KiB of stdout before the answer, and gives it 30 seconds to
> answer (a wrapper may start a container or fetch Codex first); at the deadline or past the stdout cap it kills the
> probe's process group. An answered probe gets up to 2 seconds more (never past the 30) to exit at the end of its
> input, and its process group is then killed whether or not it did. The group of a probe that exits without an answer
> is killed right after the probe is reaped (R-AZJV7). So nothing in its process group outlives the probe. The answer is
> the first stdout line that parses as JSON, carries the request's `id` when the request has one, and holds a nonempty
> absolute path at the pointer. With an answer the exit status is ignored. A relative or empty path, other output, a
> probe that cannot be started, a timeout and a flood are no answer. The probe is not given the terminal, so a wrapper
> that asks for input there gets none; one that can't go on without it leaves the probe without an answer.

Current sentence in the third paragraph: "The sentinel's text is the error the session shows: Farhelm could not ask the
agent where its configuration folder is, the reason, any observed exit status and bounded control-escaped stderr (never
stdout), that the session was not started without its settings, then the probe's advice (Codex's names `app-server`)."

Proposed: "The sentinel's text is the error the session shows: Farhelm could not ask the agent where its configuration
folder is, the reason, any observed exit status and bounded control-escaped stderr (never stdout), that the session was
not started without its settings, then the probe's advice (Codex's names `app-server`, says that a wrapper can't ask for
input in the terminal here, and points to a custom command that has to set permissions and effort itself)."

**R-QTED7**, `CONTRACT/launch-agent-options.md`, PR 7. Follows from the outcomes and the maintainer's decision of
2026-12-24, "Refuse that flag with an explanation".

Current summary: "Custom (for Claude, Antigravity (TUI), Codex, Grok, Muse and OMP) takes user permission flags, split
into literal previewed words with no expansion. Empty lists and incomplete quotes are refused, and so are
harness-reserved option words before a bare `--` (`--leader`/`--no-leader` on Grok, `-p`/`--profile` in any spelling on
Codex, `--settings` on Claude), with a clear message."

Proposed summary: "Custom (for Claude, Antigravity (TUI), Codex, Grok, Muse and OMP) takes user permission flags, split
into literal previewed words with no expansion. Empty lists and incomplete quotes are refused, and so are
harness-reserved option words before a bare `--` (`--leader`/`--no-leader` on Grok, `-p`/`--profile` in any spelling,
`--no-daemon` and `--dangerously-bypass-hook-trust` on Codex, `--settings` on Claude, `--append-system-prompt` on OMP),
with a clear message."

Current detail:

> Custom is offered for Claude, Antigravity (TUI), Codex, Grok, Muse and OMP. The user supplies permission flags instead
> of Farhelm's own. The launcher splits quotes and escapes into literal words and previews those words. It evaluates no
> expansions.
>
> A harness-reserved flag is one Farhelm passes that harness itself: Grok's `--leader` and `--no-leader` in any
> spelling, Codex's `-p` and `--profile` with the value separate or joined (`-pVALUE`, `--profile=VALUE`), and Claude's
> `--settings` with the value separate or joined (`--settings=VALUE`). Only option words before a bare `--` count; the
> message says Farhelm supplies the flag. A session stored with such a flag before it was reserved keeps it on plain
> Restart, plain Replace, `farhelm agent clone` and `farhelm spawn --inherit-agent`, which reuse the stored command
> (R-JW1F1, R-89YGK). Clone, Replace with, Restart with, templates and recent setups compose a new launch and are
> refused until the flag is removed.

Proposed detail:

> Custom is offered for Claude, Antigravity (TUI), Codex, Grok, Muse and OMP. The user supplies permission flags instead
> of Farhelm's own. The launcher splits quotes and escapes into literal words and previews those words. It evaluates no
> expansions.
>
> The harness-reserved flags are the following, and no others: Grok's `--leader` and `--no-leader` in any spelling,
> Codex's `-p` and `--profile` with the value separate or joined (`-pVALUE`, `--profile=VALUE`), its `--no-daemon` and
> `--dangerously-bypass-hook-trust`, Claude's `--settings` with the value separate or joined (`--settings=VALUE`), and
> OMP's `--append-system-prompt`, likewise. Farhelm supplies them itself, and a user's own could conflict with
> Farhelm's. They are refused also when the current settings would leave Farhelm's own out, since that is decided again
> at every start. Other flags Farhelm passes stay allowed, such as Codex's `--enable`, OMP's `-e`, and Antigravity
> (TUI)'s `--settings`, which counts as the user's trust override (R-QSBGB). Only option words before a bare `--` count;
> the message says Farhelm supplies the flag. A session stored with such a flag before it was reserved keeps it on plain
> Restart, plain Replace, `farhelm agent clone` and `farhelm spawn --inherit-agent`, which reuse the stored command
> (R-JW1F1, R-89YGK). Clone, Replace with, Restart with, templates and recent setups compose a new launch and are
> refused until the flag is removed.

**R-1DHJ0**, `CONTRACT/session-view.md`, PR 8. Follows from the outcome. The summary stays: "Unavailable-Restart reasons
name the agent and when Restart becomes available (or point to Restart with… for direct agents, or Replace with for
incompatible old Grok Build 2.x sessions) and invite feedback (wording in detail)." The paragraphs about directly
integrated agents and the "Why" stay.

Current first paragraph of the detail:

> When compatibility prevents restarting an old Grok session, explain instead that Farhelm cannot verify that Grok Build
> 2.x can reopen this conversation with its saved command and permissions. Point to Replace with where available and
> invite feedback. Otherwise, for an agent that reports conversations a running session's explanation says, naming the
> agent, when Restart normally becomes available for it (Codex, for instance, once the first prompt is submitted), and
> an ended session's explanation says its conversation was never captured. Both invite the user to send feedback if that
> is not what happened.

Proposed first paragraph of the detail:

> When compatibility prevents restarting an old Grok session, explain instead that Farhelm cannot verify that Grok Build
> 2.x can reopen this conversation with its saved command and permissions. Point to Replace with where available and
> invite feedback. Otherwise, for an agent that reports conversations a running session's explanation says, naming the
> agent, when Restart normally becomes available for it (Codex, for instance, once the first prompt is submitted), and
> an ended session's explanation says its conversation was never captured. An ended Grok Build 2.x session's says
> instead that Farhelm couldn't find a saved conversation to resume, because Grok can have reported the conversation
> while only the check of its saved records failed. All of them invite the user to send feedback if that is not what
> happened.

**R-C34JG**, `CONTRACT/session-view.md`, PR 8. Follows from the outcome. The paragraph about directly integrated agents
and the "Why" stay.

Current summary: "Supervisor refusals and agent instructions match the UI's timing or old-Grok 2.x compatibility
explanation without the feedback invitation (or name the kept conversation for a direct agent, R-A6JEC; detail)."

Proposed summary: "Supervisor refusals and agent instructions match the UI's timing or old-Grok 2.x compatibility
explanation without the feedback invitation, and refusals also its reason for an ended Grok Build 2.x session (or name
the kept conversation for a direct agent, R-A6JEC; detail)."

Current first paragraph of the detail:

> When 2.x compatibility prevents restarting old Grok, the supervisor and agent instructions explain the same
> restriction as the UI, without a timing claim or feedback invitation. Otherwise, a conversation-reporting agent other
> than a directly integrated one uses the same timing as the UI explanation of R-1DHJ0.

Proposed first paragraph of the detail:

> When 2.x compatibility prevents restarting old Grok, the supervisor and agent instructions explain the same
> restriction as the UI, without a timing claim or feedback invitation. Otherwise, a conversation-reporting agent other
> than a directly integrated one uses the same timing as the UI explanation of R-1DHJ0. For an ended Grok Build 2.x
> session, the supervisor's refusal gives the same reason as the UI.

**A new rule**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, "The Linux supervisor unit", PR 6. Follows from the
outcome. Current text: none; the unit's other lifecycle settings each have a rule there.

Proposed summary, after R-JDFW5's: "The unit sets `ManagedOOMPreference=avoid`, asking systemd-oomd not to pick the
supervisor's control group, which holds every terminal and agent host, when memory pressure is high; it is a preference,
not a guarantee (limits in detail)."

Proposed detail, titled "`ManagedOOMPreference=avoid`":

> systemd-oomd ends whole control groups. For a supervisor started through the unit, the unit's group holds every
> terminal host and agent host on the host (R-SCDAF), so picking it would end every session at once, while each agent
> normally has a scope of its own that can be picked instead.
>
> Accepted gaps: systemd-oomd can still pick the group when it has no other candidate. For memory pressure it honors the
> setting only when the group and the watched ancestor have the same owner, and for swap use only for groups owned by
> root, so a user service is not covered there. A systemd that does not know the setting ignores it. A host set up by an
> earlier release gets the setting when its unit is next written (R-GK76R). A supervisor the unit did not start does not
> get the setting. That includes the one the desktop app starts on its own Linux machine (R-Y06B7) and one started by
> hand.

**R-6HGQG**, **R-Q6EV7**, **R-75ND8** and **R-3XDE5**, `CONTRACT/sessions-restart.md`, PR 1. Follows from the
maintainer's answer of 2026-12-24, "Discard it, and name this as an accepted gap".

R-6HGQG, current summary: "Conversation reports made while a host's supervisor is down wait on the host and are applied
when it returns, so a later Restart uses the recorded conversation."

R-6HGQG, proposed summary: "Conversation reports made while a host's supervisor is down wait on the host and are applied
when it returns, so a later Restart uses the recorded conversation (accepted gap in detail: some reports whose session's
terminal is gone)."

R-6HGQG, current detail:

> A report is, for example, a new session or a `/clear`. This is subject to the tracking limits R-BPTZ2, R-J0AV3 and
> R-GC9N8 and to the harness parts' own limits.

R-6HGQG, proposed detail:

> A report is, for example, a new session or a `/clear`. This is subject to the tracking limits R-BPTZ2, R-J0AV3 and
> R-GC9N8 and to the harness parts' own limits.
>
> Accepted gap: once a session's terminal is gone, a report that can't be tied to its launch is discarded. That is a
> report of a session with no recorded terminal, such as one from the time of tmux (R-4XKDA), whether it was waiting or
> comes later from an agent still running in an old tmux server (R-GYJQN); and a report whose recorded process chain was
> cut short before the terminal's host (R-T2GB1). Restart can then only resume the conversation recorded before it.

R-Q6EV7, current summary: "A new conversation Farhelm never learns of, leaving it undiscoverable long term, is a defect,
except where an accepted gap names it (R-WB6GW, R-T7RS3, and older launches with a bare `--` in Custom flags, in
detail)."

R-Q6EV7, proposed summary: "A new conversation Farhelm never learns of, leaving it undiscoverable long term, is a
defect, except where an accepted gap names it (R-WB6GW, R-T7RS3, R-6HGQG's reports that can't be tied to their launch,
and older launches with a bare `--` in Custom flags, in detail)."

R-Q6EV7's detail gains one last paragraph: "A report discarded because it can't be tied to its launch once the terminal
is gone (R-6HGQG) is an accepted exception as well."

R-75ND8's summary and detail and R-3XDE5's detail list the accepted gaps by ID. Each list gains R-6HGQG after R-GC9N8:

- R-75ND8, summary, now: "(accepted tracking gaps: R-BPTZ2, R-J0AV3, R-GC9N8, R-WB6GW, R-T7RS3, and R-Q6EV7's older
  launches with a bare `--` in Custom flags; evidence loss: R-XH7Z4)". Proposed: "(accepted tracking gaps: R-BPTZ2,
  R-J0AV3, R-GC9N8, R-6HGQG, R-WB6GW, R-T7RS3, and R-Q6EV7's older launches with a bare `--` in Custom flags; evidence
  loss: R-XH7Z4)".
- R-75ND8, detail, now: "The accepted tracking gaps under which Restart may resume an earlier conversation or none are
  R-BPTZ2, R-J0AV3, R-GC9N8, R-WB6GW, R-T7RS3 and R-Q6EV7's older launches with a bare `--` in Custom flags;". Proposed:
  "The accepted tracking gaps under which Restart may resume an earlier conversation or none are R-BPTZ2, R-J0AV3,
  R-GC9N8, R-6HGQG, R-WB6GW, R-T7RS3 and R-Q6EV7's older launches with a bare `--` in Custom flags;".
- R-3XDE5, detail, now: "A Restart that silently loses the conversation is a bug, not a fallback, apart from the
  accepted cases R-BPTZ2, R-J0AV3, R-GC9N8, R-WB6GW and R-T7RS3 name,". Proposed: "A Restart that silently loses the
  conversation is a bug, not a fallback, apart from the accepted cases R-BPTZ2, R-J0AV3, R-GC9N8, R-6HGQG, R-WB6GW and
  R-T7RS3 name,".

**R-TMNM3**, **R-A2RY0** and **R-TC54G**, `CONTRACT/process-cleanup.md`, PR 3. Follows from the maintainer's answer of
2026-12-24, "Accept it as a named gap". The behavior itself exists today.

R-TMNM3, current summary: "Cleanup counts as confirmed only under every mechanism used: a scoped launch or tab needs its
scope confirmed gone even if the sweep found nothing (accepted gap in detail: some sessions from earlier releases), and
an unexaminable process counts as unconfirmed."

R-TMNM3, proposed summary: "Cleanup counts as confirmed only under every mechanism used: a scoped launch or tab needs
its scope confirmed gone even if the sweep found nothing, and an unexaminable process counts as unconfirmed (accepted
gaps in detail: some sessions from earlier releases)."

R-TMNM3's detail gains a paragraph after its accepted gap: "Accepted gap: on a Linux host that hides other users'
processes (`hidepid`), a program running as another user, such as `sudo`, reads as gone. For a session or tab an earlier
release started without a scope, cleanup can then count as confirmed while that program and what it started still run."

R-A2RY0, current last paragraph of the detail: "Exceptions: the accepted limits of unscoped launches and tabs (R-M2CHK),
the accepted gap in R-TMNM3, and coinciding rare faults and exactly timed crashes (R-XJFA6, in the durability part)."

R-A2RY0, proposed: "Exceptions: the accepted limits of unscoped launches and tabs (R-M2CHK), the accepted gaps in
R-TMNM3, and coinciding rare faults and exactly timed crashes (R-XJFA6, in the durability part)."

R-TC54G, current summary: "Teardown need not reach shell-startup services, programs that left the session's groups, tmux
jobs moved out, or unscoped detached descendants whose environment cannot be read (list in detail)."

R-TC54G, proposed summary: "Teardown need not reach shell-startup services, programs that left the session's groups,
tmux jobs moved out, unscoped detached descendants whose environment cannot be read, or unscoped programs of other users
that the host hides (list in detail)."

R-TC54G's detail gains one last list item: "under unscoped cleanup on a Linux host that hides other users' processes,
programs running as another user, such as `sudo`, and what they started (R-TMNM3)."

`enforced_by` lines gain the tests each PR adds; R-BA5NJ gains PR 9's.

### Concerns

Triggers in root `INTERNALS.md`:

- R-3BX7G (supervisor wire): no. No message, field or stored launch changes. Only the words of some refusals change, and
  older peers show them as text.
- R-6D400 (terminal and agent host wire): yes, read only. PR 1 relies on a terminal host's command line ending with
  `--socket <path>`, which running hosts already do and which the hosts CONTRACT and `crates/terminal-host/SPEC.md` fix.
  Nothing a host is sent or stores changes.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes. PR 1 changes which waiting reports survive a supervisor restart: one whose session has
  no terminal is recorded or discarded instead of kept. It reads the recorded socket as today, and a report file can now
  hold a host's link with an empty program, which an older supervisor reads and cuts off. No schema or default changes.
  PR 4 rewrites a damaged file with the same bytes.
- R-QMPWJ (running sessions): yes. PR 1 has to accept reports of sessions started in a terminal host by an earlier
  Farhelm. PR 3 concerns Linux sessions from earlier releases. Sessions stored with flags PR 7 reserves keep working on
  plain Restart (R-QTED7).
- R-C5698 (installer and updater layout): no. PR 6 adds one line to a unit file; its place and name stay.

Path-independent questions:

- What an older or newer component sees: no.
- What survives a restart, or what a running session needs after an update: yes, as under R-QMPWJ.
- Installer, updater, Mac bundle, release site: no.
- The CLI surface, or what an agent sees in its terminal: no command or option changes, only words of refusals. They
  keep `--agent grok-build` for agents; Restart's refusal for an ended Grok session has new words.
- Outbound connections, credentials, trust decisions, destructive actions: none added. PR 3 lets the sweep signal the
  user's own processes below `sudo`, which belong to the session (R-6EZDQ), and can refuse an action it used to report
  as done. PR 1 accepts another proof of which launch a report belongs to, from a file only this user can write, as now.
- A per-agent branch outside the named places: no. PR 7 uses the exhaustive match in `launches.rs`, PR 8 the agent's
  readiness, PR 9 the exhaustive launch compatibility, PR 10 the launcher's exhaustive label match.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

- **R-QTED7**, PR 7: "The harness-reserved flags are the following, and no others: Grok's `--leader` and `--no-leader`
  in any spelling, Codex's `-p` and `--profile` with the value separate or joined (`-pVALUE`, `--profile=VALUE`), its
  `--no-daemon` and `--dangerously-bypass-hook-trust`, Claude's `--settings` with the value separate or joined
  (`--settings=VALUE`), and OMP's `--append-system-prompt`, likewise."
- **R-QTED7**, PR 7: "Farhelm supplies them itself, and a user's own could conflict with Farhelm's."
- **R-QTED7**, PR 7: "They are refused also when the current settings would leave Farhelm's own out, since that is
  decided again at every start."
- **R-QTED7**, PR 7: "Other flags Farhelm passes stay allowed, such as Codex's `--enable`, OMP's `-e`, and Antigravity
  (TUI)'s `--settings`, which counts as the user's trust override (R-QSBGB)."
- **R-ERPMS**, PR 5: "During that first run the wrapper must not ask for input in the terminal, such as a password: the
  probe is not given the terminal, so nobody can answer there and the launch fails."
- **R-ERPMS**, PR 5: "Someone whose wrapper has to ask uses a command launch declared as Codex instead, which is not
  asked first."
- **R-ERPMS**, PR 5: "That launch carries no effort, workspace trust or Guarded settings from Farhelm (R-T7RS3), so the
  command has to set them itself."
- **R-JNRYZ**, PR 5: "An answered probe gets up to 2 seconds more (never past the 30) to exit at the end of its input,
  and its process group is then killed whether or not it did."
- **R-JNRYZ**, PR 5: "The group of a probe that exits without an answer is killed right after the probe is reaped
  (R-AZJV7)."
- **R-JNRYZ**, PR 5: "The probe is not given the terminal, so a wrapper that asks for input there gets none; one that
  can't go on without it leaves the probe without an answer."
- **R-JNRYZ**, PR 5: "The sentinel's text is the error the session shows: Farhelm could not ask the agent where its
  configuration folder is, the reason, any observed exit status and bounded control-escaped stderr (never stdout), that
  the session was not started without its settings, then the probe's advice (Codex's names `app-server`, says that a
  wrapper can't ask for input in the terminal here, and points to a custom command that has to set permissions and
  effort itself)."
- **R-1DHJ0**, PR 8: "An ended Grok Build 2.x session's says instead that Farhelm couldn't find a saved conversation to
  resume, because Grok can have reported the conversation while only the check of its saved records failed."
- **R-1DHJ0**, PR 8: "All of them invite the user to send feedback if that is not what happened."
- **R-C34JG**, PR 8: "For an ended Grok Build 2.x session, the supervisor's refusal gives the same reason as the UI."
- **R-6HGQG**, PR 1: "That is a report of a session with no recorded terminal, such as one from the time of tmux
  (R-4XKDA), whether it was waiting or comes later from an agent still running in an old tmux server (R-GYJQN); and a
  report whose recorded process chain was cut short before the terminal's host (R-T2GB1)."
- **R-Q6EV7**, PR 1: "A report discarded because it can't be tied to its launch once the terminal is gone (R-6HGQG) is
  an accepted exception as well."
- **R-75ND8**, PR 1: "... (accepted tracking gaps: R-BPTZ2, R-J0AV3, R-GC9N8, R-6HGQG, R-WB6GW, R-T7RS3, and R-Q6EV7's
  older launches with a bare `--` in Custom flags; evidence loss: R-XH7Z4) ..."
- **R-TMNM3**, PR 3: "Accepted gap: on a Linux host that hides other users' processes (`hidepid`), a program running as
  another user, such as `sudo`, reads as gone."
- **R-TC54G**, PR 3: "under unscoped cleanup on a Linux host that hides other users' processes, programs running as
  another user, such as `sudo`, and what they started (R-TMNM3)."

## Release note

No release note needed.

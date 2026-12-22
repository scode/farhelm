# Triage outcomes

## trailing-claude-legacy-cleanup-skips-agent-credentials.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). In `crates/farhelm-helm/src/provisioning/credential_delivery.rs`
  (`apply_agent_environment`), `Option<EndpointStamp>::None` is overloaded for both an unknown on-disk slot (cleared to
  `NULL` by schema 107/109/111 or `forget_delivered_files` after Take over) and a slot withheld for retry after legacy
  settings cleanup fails. The sync gate
  `record.claude_environment != claude_stamp || record.codex_environment != codex_stamp` evaluates to `false` when an
  unknown slot is withheld and the other slot matches (or both unknown slots are withheld after Take over), skipping
  `sync_file` and leaving retired or previous-helm launch credentials active in `agent-credentials`. This contradicts
  `CONTRACT/environments-credentials.md` (`R-VRQS8`: "The refresh removes the old Claude token from Farhelm's launch
  credentials file (R-RCF9H)"), `crates/farhelm-helm/src/credentials/CONTRACT.md` (`R-5QXB1`: "A failed legacy cleanup
  keeps its stamp for retry and withholds that agent's entry; the other agent and GitHub still proceed, and the warning
  names the agent."; `R-VFXDK`: "drops the state-file stamps ... before the connection's delivery pass, so the pass
  writes or removes both files whatever the record said"), and `crates/farhelm-helm/src/credentials/INTERNALS.md`
  (`R-0FYHC`: "Unknown slots retry.").
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-VRQS8`, `R-5QXB1`, `R-VFXDK`, and `R-0FYHC`
  state the required behavior directly and the fix needs no design or spec choice.
- Completion criteria: Update `apply_agent_environment` in `crates/farhelm-helm/src/provisioning/credential_delivery.rs`
  so `sync_file` still runs whenever an applicable on-disk slot is unknown (`record.claude_environment.is_none()` or
  `codex.is_some() && record.codex_environment.is_none()`) even if its legacy cleanup fails and withholds the slot,
  keeping the failed slot's stamp `None` for retry. Add regression tests in `credential_delivery_tests.rs` for both the
  schema-migration settled-Codex path and the Take-over dual-failure path. Size gate: block and return to the user if
  the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and
  changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/recipe-claude-legacy-credential-cleanup.md`

## trailing-plain-replace-yolo-missing-presentation-wait.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs` (`question`)
  omits `.wait_until_shown()`. In plain Replace (`session_list/replace_yolo.rs` -> `launcher/entry.rs`), the inline YOLO
  confirmation opens asynchronously without calling `refresh_value`, leaving `wording == drawn_wording` so `Tab` +
  `Enter`/`Space` before the first presented frame can permanently disable YOLO confirmations on the host and replace
  the session. This contradicts `CONTRACT/helm-connection.md` (`R-XRNS6`: "destructive confirmations and launches that
  retire a session act only on the action and consent already shown"; `R-G9KB0`: "a pointer or keyboard action uses the
  target, consent and preconditions of the frame the user was shown, or is ignored when that frame has not been shown
  yet"), `CONTRACT/destructive-consent.md` (`R-MSEN9`: "A destructive confirmation authorizes only what the prompt on
  screen at the click said"), and `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-TS3VJ`: "`prompt::when_shown`
  admits an action snapshot only once its frame is shown, not merely drawn").
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-XRNS6`, `R-MSEN9`, `R-G9KB0`, and `R-TS3VJ`
  state the required behavior directly and chaining `.wait_until_shown()` follows directly without design or spec
  changes.
- Completion criteria: Add `.wait_until_shown()` to `yolo_question::question` in
  `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs` and add a GPUI regression test proving plain Replace's
  inline YOLO confirmation ignores non-Cancel answers until a frame showing it has been presented. Size gate: block and
  return to the user if the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`,
  queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/plain-replace-yolo-presentation-wait.md`

## trailing-bulk-replace-direct-agent-split-lock.md

- Outcome: `fix code`
- Assessment: Partly correct on `main` (`649b5362`). The `replaying` half of Route 1 was already fixed by `#5542`
  (`981fd19d2`), which finishes journal replay before installing `state.core` and publishing `Link::Connected`. The
  uncommitted-conversation split-lock TOCTOU remains: `Supervisor::check_bulk_replace`
  (`crates/farhelm-supervisor/src/service/core.rs:14589-14612`) reads `direct.carried_run()`, `direct.status()`, and
  `super::status::entry_info(entry)` across three unsynchronized reads, allowing host adoption or an in-flight
  conversation report between reads to let bulk Replace delete a resumable direct-agent session. This contradicts
  `crates/farhelm-proto/CONTRACT.md` (`R-M429Y`: "The supervisor checks the marked session is still eligible at
  dispatch. Before each half of Replace it drains pending conversation reports and refuses a resumable or unverifiable
  source.").
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-M429Y` states the required behavior directly
  and taking one atomic snapshot under `shared.state` + `shared.status` follows directly with no design or spec choice.
  Scope is narrowed to the remaining uncommitted-conversation split-lock race (`replaying` is already gone).
- Completion criteria: Add a single-lock snapshot helper on `DirectAgentHandle` (locking `shared.state` before reading
  `shared.status`, without cloning the transcript) returning the status, conversation, and `continues_no_conversation`
  coherently, and use that single snapshot for both the direct-agent eligibility check and the `entry_info` computation
  in `check_bulk_replace`. Add a regression test covering an uncommitted conversation read atomically with status. Size
  gate: block and return to the user if the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`,
  `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/bulk-replace-direct-agent-snapshot.md`

## trailing-readoption-placeholder-drops-adopted-process.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). `HostTerminal::unavailable_again` and `HostTerminal::gone`
  (`crates/farhelm-supervisor/src/hosts/terminal.rs:2003-2098`) preserve `adopted_process` but call
  `HostTerminal::ended`, which unconditionally sets `placeholder: true`. `Supervisor::session_hosts`
  (`crates/farhelm-supervisor/src/service/session_hosts.rs:397-406`) and `SessionHosts::end`
  (`session_hosts.rs:1110-1143`) treat every `is_placeholder()` handle as a never-adopted startup placeholder,
  discarding `adopted_process` and settling or signalling whatever now occupies the socket path instead of the adopted
  host. This contradicts `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-FYA95`: "the verified signal to
  the process the runtime adopted, which the runtime keeps from its adoption whatever happens to it since. Never
  whatever now serves the socket: a process renamed over the socket is neither shut down nor signalled, and its socket
  file stays."; `R-DMQQK`: "A session whose agent terminal is a startup placeholder (a host a restarted supervisor could
  not adopt) has no runtime: the launch record naming its socket is settled like any other.").
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-FYA95` and `R-DMQQK` state the required
  behavior directly and restricting startup-placeholder settlement to handles with no `adopted_process` follows directly
  with no spec change.
- Completion criteria: Update `crates/farhelm-supervisor/src/service/session_hosts.rs` (and `host_restart.rs` where it
  checks `is_placeholder()` for ending) so a terminal handle is treated as a startup placeholder only when
  `is_placeholder() && adopted_process().is_none()`, keeping handles that carry `adopted_process` on the adopted-process
  shutdown/signal path without probing or signalling a replacement process at the socket path. Update the stale
  `teardown.rs:137-139` comment on `can_defer_main_probe` and add a regression test proving Delete ends the adopted
  process and leaves a replacement process at the socket untouched after a failed re-adoption. Size gate: block and
  return to the user if the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`,
  queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/readoption-placeholder-adopted-process.md`

## trailing-terminal-tab-switch-preserves-link-press.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). `TerminalSet::show_tab`
  (`crates/gui/farhelm-gui/src/terminal/set.rs:1488-1499`) calls `tab_hidden` only on `MainSurface::DirectAgent`,
  leaving an `AttachedTerminal`'s `link_press`, `press_visibility`, unfinished selection, `drag_notice.pressed`, and
  `TerminalView::painted_grid` intact across tab switches (and notifying nothing at all when switching away from a shell
  tab). Because hidden tabs stop painting and registering window-level mouse listeners, switching tabs by keyboard
  shortcut during a link press, dragging/releasing elsewhere, and switching back lets a later release open an OSC 8
  hyperlink or remote localhost tunnel without a visible preview. This contradicts `CONTRACT/terminal-links.md`
  (`R-Y6G4A`: "Dragging across a terminal link never opens it, downloads a file or opens a saved file, even under mouse
  reporting"; `R-7RPY1`: "The hover discloses the target only while fully visible and uncovered; a click (or a Cmd-click
  tunnel open) without that is refused with an explanation"), `CONTRACT/open-url-and-tunnels.md` (`R-47Y29`: "In a
  remote session, either click also requires the host-and-port hover (R-EAST9) to be visible on screen at mouse down and
  unchanged at release"), and `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (`R-ESYF1`).
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-Y6G4A`, `R-7RPY1`, `R-47Y29`, and `R-ESYF1`
  state the required behavior directly and mirroring `DirectAgentView::tab_hidden` onto `AttachedTerminal` needs no
  design or spec choice.
- Completion criteria: Add `AttachedTerminal::tab_hidden` clearing `link_press`, `press_visibility`, unfinished
  `select`, `drag_notice.pressed`, `painted_grid`, and calling `leave_voice_target`, and invoke it in
  `TerminalSet::show_tab` whenever the previously shown main terminal or shell tab is being hidden
  (`self.chosen != id`). Add GPUI regression tests covering both main-terminal and shell-tab switches during a link
  press. Size gate: block and return to the user if the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`,
  `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/terminal-tab-switch-link-press.md`

## trailing-acp-adopted-call-id-collision.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). `AcpDriver::restore` adopts format 1/2 `open_tools` with `run_tag = 0`,
  `next_call = 0`, and `action: None`, while `remember_call` mints `c0000000000000000-N` without checking collisions;
  untrusted format 3–6 checkpoints can also carry duplicate `call.id` entries. Because `call_action`, `note_report`,
  `keep_action`, and `on_request`'s `unshowable` check
  (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3682-3686, 4174-4230`) scan `self.state.calls` by stream `id`
  rather than the resolved `CallRef` entry/index, a colliding adopted call borrows another call's benign `CallAction`
  instead of cancelling and bypasses the retained-action byte budget. This contradicts
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`: "a call they left running keeps no action, so a
  request about it is cancelled until the agent's own update gives the call's whole action again (R-2G0T3)"; `R-2G0T3`:
  "A request about a running call whose action was not kept is cancelled whatever fields it gives, until the agent's own
  update gives the call's whole action again" and "at most 256 KiB for one call and 512 KiB for all of them, and a call
  past either keeps none").
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-AE47K` and `R-2G0T3` state the required
  behavior directly and keying `call_action`, `note_report`, `keep_action`, and `on_request`'s `unshowable` lookup by
  the resolved `CallRef` index (rather than stream `id`) follows directly without breaking `R-AE47K` compatibility.
- Completion criteria: Key `call_action`, `note_report`, `keep_action` (summing `others` over all entries except the
  target index), and `on_request`'s `unshowable` check by the resolved `CallRef` index/entry rather than scanning by
  `call.id`. Do not reject duplicate `call.id` on format 3–6 restore so previously adopted format 1/2 checkpoints remain
  readable under `R-AE47K`. Add unit tests covering both format 1/2 collision and duplicate-`id` checkpoint restore.
  Size gate: block and return to the user if the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`,
  `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/acp-duplicate-call-id-isolation.md`

## trailing-layout-lines-strips-trailing-cr.md

- Outcome: `fix code`
- Assessment: Partly correct on `main` (`649b5362`). `layout_lines`
  (`crates/farhelm-proto/src/direct_agent.rs:1152-1166`) still strips a lone trailing `\r` at EOF (`layout_lines("a\r")`
  returns `["a"]`), hiding trailing `\r` in tool titles, ask-bar commands, replies, notices, and diff display
  (`diff_line_shown`). The sub-claim that `ToolBody::Diff` draws zero changed lines for `old = "KEY=val"` ->
  `new = "KEY=val\r"` is outdated since `#5654` (`a01cf8ac9`) switched diffing to raw `diff_lines`, though
  `diff_line_shown` still hides the `\r` so `- KEY=val` and `+ KEY=val` look identical. Stripping a lone EOF `\r`
  contradicts `CONTRACT/security.md` (`R-07RYQ`: "Host-supplied text the GUI shows outside a terminal is escaped so
  invisible and direction-changing characters are visible, accessible names included; raw terminal output is exempt, a
  directly integrated agent's transcript is not."), `CONTRACT/direct-agents.md` (`R-TVR0D`: "Every piece of host or
  agent text in the surface, controls and transcript alike, is escaped (R-07RYQ)."),
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-67S0N`), and `layout_lines`'s own doc comment ("A lone `\r`
  and every other control character stay, to be escaped.").
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-07RYQ`, `R-TVR0D`, and `R-67S0N` state the
  required behavior directly and fixing `layout_lines` to strip only `\r\n` or `\n` follows directly with no spec
  change.
- Completion criteria: Fix `layout_lines` in `crates/farhelm-proto/src/direct_agent.rs` so only `\r\n` or `\n` line
  breaks are stripped while a lone trailing `\r` stays for escaping. Preserve `diff_as_drawn`'s v0.47 wire compatibility
  (`R-BGGMT`) by keeping its internal `drawn_prefix` calculation on v0.47's exact layout behavior (avoiding a protocol
  bump). Add unit tests in `crates/farhelm-proto/src/direct_agent/tests.rs` (and a transcript/escaping check) confirming
  lone EOF `\r` is retained and escaped. Size gate: block and return to the user if the diff (code, tests, and docs,
  excluding `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100
  lines.
- Execution: planned in `plans/queue/layout-lines-keep-lone-cr.md`

## trailing-acp-diff-coerces-malformed-text.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). In `crates/farhelm-supervisor/src/direct_agent/acp.rs:5276-5289`
  (`body_part`), a `type == "diff"` content block coerces missing or non-string `newText` to `""` via
  `.and_then(Value::as_str).unwrap_or("")` and coerces non-null, non-string `oldText` to `None` via
  `.and_then(Value::as_str)`, instead of returning `None` so the call is marked unshowable and permission requests
  cancel. This contradicts `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-2G0T3`: "A request carries the
  whole action it asks about beside its options: the title, the paths and the body (a diff, a command), as the agent
  gave them" and "A request whose action cannot be held whole is answered cancelled at once, with a warning naming the
  cause") and `CONTRACT/direct-agents.md` (`R-N40W8`: "The ask bar shows the exact command, path or diff the agent asks
  about, untruncated").
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-2G0T3` and `R-N40W8` state the required
  behavior directly and requiring string `newText` and absent/null/string `oldText` in `body_part` follows directly with
  no design or spec choice.
- Completion criteria: Update `body_part` in `crates/farhelm-supervisor/src/direct_agent/acp.rs` to return `None` when
  `newText` is missing or not a JSON string, or when `oldText` is present and neither `null` nor a JSON string (keeping
  valid `""` strings accepted). Add unit tests in `acp/tests.rs` confirming malformed diff blocks mark the call
  unshowable and cancel permission requests. Size gate: block and return to the user if the diff (code, tests, and docs,
  excluding `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100
  lines.
- Execution: planned in `plans/queue/acp-diff-non-string-text-reject.md`

## trailing-refused-direct-agent-closed-flips-ended.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). In `DirectStatus::agent_running`
  (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2494-2504`), the second match arm
  `(_, Some(core)) if core.exit.is_some() && self.stopped_for_good().is_none() => Some(false)` shadows
  `Link::Closed => None` because `stopped_for_good()` returns `None` on `Link::Closed`. When Delete or supervisor
  shutdown closes a permanently refused runtime that had earlier witnessed an exit, `set_link(Link::Closed)` keeps
  `status.core` and flips `agent_running()` from `None` to `Some(false)`, publishing `agent_ended: true` during teardown
  (bypassing Uninstall's `require_no_running_sessions`) and breaking `close_if`'s refusal check. This contradicts
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-N0Z5E`: "clear ... once the runtime refused the host for
  good, even after an exit it witnessed"), `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-CF6Z6`), and
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-1PMHJ`).
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-N0Z5E`, `R-CF6Z6`, and `R-1PMHJ` state the
  required behavior directly and ordering `(Link::Closed, _) => None` before the `core.exit` arm fixes the shadowed
  match with no design or spec choice.
- Completion criteria: Update `DirectStatus::agent_running` in `crates/farhelm-supervisor/src/direct_agent/runtime.rs`
  so `Link::Closed` (and `Link::Unavailable { stopped: Some(_), .. }`) always returns `None` even when
  `core.exit.is_some()`, and add unit tests covering `Link::Closed` with a witnessed exit after permanent refusal
  (including `close_if`). Size gate: block and return to the user if the diff (code, tests, and docs, excluding
  `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/refused-direct-agent-closed-ended.md`

## trailing-config-bundle-unpack-oom-bomb.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`) and verified against pinned `tar 0.4.46`. `unpack()`
  (`crates/farhelm-helm/src/store/config_bundle.rs:1526-1575`) passes `flate2::read::GzDecoder::new(bytes)` straight
  into `tar::Archive::new` with no decompressed-byte cap. Inside `tar 0.4.46` (`Entries::next_entry`), GNU longname
  (`'L'`), GNU longlink (`'K'`), and PAX extension (`'x'`) headers call `read_to_end` with no upper bound before
  yielding an entry, letting a small crafted `.tar.gz` under 64 MiB allocate gigabytes of RAM and OOM-crash the embedded
  helm during inspection or import. This contradicts `crates/farhelm-helm/src/store/CONTRACT.md` (`R-XQSR9`: "Loading
  (shared by inspection and import) accepts at most 64 MiB of bundle, 256 KiB of manifest and 128 MiB of database, and
  exactly the two members as regular files by exact name.") and `CONTRACT/security.md` (`R-GTD84`: "Inspection and
  import treat bundles as untrusted. Cap the body at 64 MiB, manifest at 256 KiB and unpacked database at 128 MiB.
  Accept only those two regular files under bare names, no links.").
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-XQSR9` and `R-GTD84` state the required caps
  and bare-member rules directly and bounding the decompressed stream follows directly with no design or spec choice.
- Completion criteria: Wrap `GzDecoder` in `unpack()` (`crates/farhelm-helm/src/store/config_bundle.rs`) with a bounded
  `Read` adapter capping total decompressed bytes tightly around `MAX_MANIFEST_BYTES + MAX_DATABASE_BYTES` plus tar
  framing overhead (mapping limit violations to `ConfigBundleError::Malformed`), reject entries with PAX/GNU extended
  headers, and add a unit test with a crafted compressed PAX/GNU longname bomb confirming fast refusal without unbounded
  allocation. Size gate: block and return to the user if the diff (code, tests, and docs, excluding
  `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/config-bundle-unpack-oom-cap.md`

## trailing-slash-menu-release-after-tab-inert-park.md

- Outcome: `fix code`
- Assessment: Partly correct on `main` (`649b5362`). The `send_prompt` inert-guard sub-claim was already fixed in
  `#5607` (`e763e7331`), which added `!self.inert` to `send_prompt`. The primary bug remains:
  `DirectAgentView::tab_hidden` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1836-1843`, called on both shell-tab
  switch and `SessionPane::park`) and `DirectAgentView::set_inert(true)` (`view.rs:1853-1878`) do not clear
  `self.slash.pressed`, and `click_slash_entry` (`view.rs:4349`) / `run_slash` (`view.rs:4436-4453`) lack an early
  `self.inert` guard. Releasing a held slash-menu press before the next frame draws still fires `/clear` on a
  hidden/parked agent tab or mutates draft/refusal state on an inert surface. This contradicts
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-51AQN`: "A click on a row ... runs that row only if the
  same menu stays open ... from press through release" and "It closes when the editor goes (an inert, failed, lost or
  ended surface, or one kept attached out of view while another session is shown, R-CZFGC)"),
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-CZFGC`: "draws dimmed and sends nothing while inert" and "A
  surface held out of view takes no keys and marks nothing read"), and `CONTRACT/session-view.md` (`R-WHJ9X`).
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-51AQN`, `R-CZFGC`, and `R-WHJ9X` state the
  required behavior directly and clearing `self.slash.pressed` in `tab_hidden` and `set_inert(true)` plus guarding
  `click_slash_entry` on `self.inert` follows directly with no design or spec choice.
- Completion criteria: Clear `self.slash.pressed = None` in `DirectAgentView::tab_hidden` and
  `DirectAgentView::set_inert(true)` (without altering `Slash::follow`'s lost-pick preservation), guard
  `click_slash_entry` with `if self.inert { return; }`, and add GPUI regression tests covering release after tab switch,
  park, and going inert. Size gate: block and return to the user if the diff (code, tests, and docs, excluding
  `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/slash-menu-tab-inert-release.md`

## trailing-put-back-leading-space-lookalike-unescaped.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). `slash::put_back`
  (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:878-880`) returns `(prompt.to_owned(), None)` early whenever
  `rest.starts_with(char::is_whitespace) && !hidden(possible)` before checking `advertised_name(rest, meta)`. Because
  `check_id` allows leading spaces in advertised command names, recalling an older prompt (`Sent::Unknown`) for a
  leading-space literal-escape command (e.g. `"/ <U+202E>cmd x"`) skips escaping `<U+`, displaying it identically to a
  leading-space hidden-character command. This contradicts `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`
  (`R-67S0N`: "a name's literal escape notation escaped as Tab escapes it, so a command name Farhelm places there by its
  record of the send or by an advertised command never reads as the escaped spelling of another command's name") and
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-51AQN`).
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-67S0N` and `R-51AQN` state the required
  behavior directly; removing the premature `rest.starts_with(char::is_whitespace)` early return still falls through to
  `first_word` returning `(prompt.to_owned(), None)` for ordinary `/ x` prompts when no leading-space command is
  advertised.
- Completion criteria: In `slash::put_back` (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:878-880`), check only
  `rest.is_empty()` for the early return so `advertised_name` runs for leading-space advertised commands even when
  `!hidden(possible)`. Add unit tests covering leading-space literal-`<U+...>` advertised commands on `Sent::Unknown`
  recall alongside ordinary `/ x` non-commands. Size gate: block and return to the user if the diff (code, tests, and
  docs, excluding `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds
  about 100 lines.
- Execution: planned in `plans/queue/slash-put-back-leading-space-escape.md`

## trailing-skip-confirmations-help-drops-single.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). `environment_ui::skip_session_confirmations_help`
  (`crates/gui/farhelm-gui/src/environment_ui.rs:1711-1723`) states "Deleting a session with open terminal tabs, or any
  sandbox or container session, still asks to confirm", omitting "single" even though bulk Delete of marked sessions
  deletes sessions with open terminal tabs without asking (`R-PAD9D`) and the function's own doc comment at lines
  1703-1705 explains why "a single session" is required. This contradicts `CONTRACT/destructive-consent.md` (`R-0CP42`:
  "Its help names Stop, Delete, Replace, Restart and tab Close and notes the exclusions: YOLO, host, trash and
  configuration-import questions, deleting a single session with open terminal tabs (R-PAD9D), and deleting a sandbox or
  container session (R-KZ5JW).") and `CONTRACT/sessions-delete.md` (`R-PAD9D`).
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-0CP42` and the function's own doc comment
  specify the exact wording requirement and restoring "single" needs no design or spec choice.
- Completion criteria: Restore "single" in `environment_ui::skip_session_confirmations_help`
  (`crates/gui/farhelm-gui/src/environment_ui.rs`), add an assertion covering it in
  `crates/gui/farhelm-gui/src/settings/transfer_tests.rs`, and run the user-facing text review per `AGENTS.md`. Size
  gate: block and return to the user if the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`,
  `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/skip-confirmations-help-single.md`

## trailing-async-stop-suspend-prompt-unpresented-confirm.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). `session_list::environment::question`
  (`crates/gui/farhelm-gui/src/session_list/environment.rs:647-670`), invoked solely from an async host-activity read
  callback, omits both `.starts_on_cancel()` and `.wait_until_shown()`, so the delayed prompt focuses the destructive
  Stop and suspend / Suspend button immediately and accepts Enter/Space before its first frame reaches the screen. The
  sibling async Suspend prompt in `crates/gui/farhelm-gui/src/hosts/lifecycle.rs:196-215` also omits
  `.wait_until_shown()`. This contradicts `CONTRACT/keyboard-focus.md` (`R-DJG9G`: "If the user has not moved on, a
  result may take focus and lands somewhere safe: a new session's terminal, or a question's harmless answer (Cancel),
  never the risky one." / "Questions that arrive later always start on their harmless answer."),
  `CONTRACT/helm-connection.md` (`R-XRNS6`, `R-G9KB0`), and `CONTRACT/destructive-consent.md` (`R-MSEN9`).
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-DJG9G`, `R-XRNS6`, `R-MSEN9`, and `R-G9KB0`
  state the required behavior directly and chaining `.starts_on_cancel().wait_until_shown()` follows directly with no
  design or spec choice.
- Completion criteria: Chain `.starts_on_cancel().wait_until_shown()` on `environment::question`
  (`crates/gui/farhelm-gui/src/session_list/environment.rs`) and `.wait_until_shown()` on the sibling async prompt in
  `crates/gui/farhelm-gui/src/hosts/lifecycle.rs`, and add GPUI regression tests confirming focus starts on Cancel and
  non-Cancel answers are ignored until a frame showing the prompt has been presented. Size gate: block and return to the
  user if the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal,
  and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/async-stop-suspend-presentation-wait.md`

## trailing-async-bulk-env-prompt-unpresented-confirm.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). `session_list::bulk_environment::question`
  (`crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:726-739`), opened asynchronously after parallel
  host-activity reads complete, omits both `.starts_on_cancel()` and `.wait_until_shown()`, so the delayed prompt
  focuses the destructive bulk Stop and suspend / Suspend button immediately and accepts Enter/Space before its first
  frame reaches the screen. This contradicts `CONTRACT/keyboard-focus.md` (`R-DJG9G`: "Questions that arrive later
  always start on their harmless answer."; `R-ZQNZD`), `CONTRACT/helm-connection.md` (`R-XRNS6`, `R-G9KB0`), and
  `CONTRACT/destructive-consent.md` (`R-MSEN9`). Five existing tests (`bulk_environment_tests.rs:537, 744, 776, 844`,
  `context_menu_tests.rs:365`) assert `focused_id == Some("prompt-confirm")` incidentally without any comment intending
  to override `R-DJG9G`.
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-DJG9G`, `R-XRNS6`, `R-MSEN9`, and `R-G9KB0`
  state the required behavior directly and chaining `.starts_on_cancel().wait_until_shown()` follows directly with no
  design or spec choice.
- Completion criteria: Chain `.starts_on_cancel().wait_until_shown()` on `bulk_environment::question`
  (`crates/gui/farhelm-gui/src/session_list/bulk_environment.rs`), update the 5 incidental focus assertions to expect
  Cancel (`prompt-cancel`), and add GPUI regression tests confirming focus starts on Cancel and Confirm is ignored until
  the prompt frame is presented. Size gate: block and return to the user if the diff (code, tests, and docs, excluding
  `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines.
- Execution: planned in `plans/queue/async-bulk-env-presentation-wait.md`

## trailing-settings-recipes-summary-unescaped.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`). Settings → Recipes
  (`crates/gui/farhelm-gui/src/settings/recipes.rs:686-691`) renders `summary(view)` raw via `.child(summary(view))`
  without escaping, whereas `ContainerImage` recipe `reference` and `user` accept arbitrary non-NUL UTF-8 (including
  Unicode BiDi overrides and control characters) and can arrive via configuration bundle import or API. Sibling Add host
  (`hosts/add/tensorlake.rs:571, 637-643`) already wraps the exact same `recipe_summary` in `HostText::from_host` and
  `host_text::element`. Rendering raw host-supplied text contradicts `CONTRACT/security.md` (`R-07RYQ`: "Host-supplied
  text the GUI shows outside a terminal is escaped so invisible and direction-changing characters are visible,
  accessible names included... This holds wherever the text appears and however it reached the helm") and
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-7KPFS`, `R-BHA03`).
- Decision: Recorded `fix code` without asking under the clearly-settled triage rule
  (`review_feedback_queue/.agents/triage.md`, "Preparing each item"): `R-07RYQ`, `R-7KPFS`, and `R-BHA03` state the
  required behavior directly and escaping `summary(view)` via `HostText` / `host_text::element` (or `HostSentence`)
  follows directly with no design or spec choice.
- Completion criteria: Render the recipe summary in `crates/gui/farhelm-gui/src/settings/recipes.rs` through `HostText`
  escaping (`host_text::element` or `HostSentence`), matching Add host's escaping of `recipe_summary`, and add a
  regression test in `recipe_tests.rs` verifying BiDi/control characters in a `ContainerImage` recipe's reference and
  login user are escaped in Settings → Recipes. Size gate: block and return to the user if the diff (code, tests, and
  docs, excluding `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds
  about 100 lines.
- Execution: planned in `plans/queue/settings-recipes-summary-escape.md`

## trailing-settings-consent-switches-unpresented.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. All four Settings switch paths
  (`settings/tensorlake.rs`, `settings/choices.rs` wired by `settings.rs`, `settings/checkouts.rs`, and
  `settings/terminal.rs`) wire `Checkbox::on_toggle` directly without an `ActionFrame` / `when_shown` presentation
  guard, letting Space before a frame is presented invert the visible switch state during in-flight saves or concurrent
  updates.
- Decision: Maintainer chose "Fix all 5" on Q1 (`fix code` for this item): guard the four Settings
  consent/billing/tunnel switch paths with presentation snapshots so toggles act only on the shown switch state.
- Completion criteria: Guard the four Settings switch paths (Tensorlake auto-create, Skip confirmations / host-setup /
  host-remove / auto-update choices, Checkouts spare switch, and Allow tunnels) with `ActionFrame` presentation
  snapshots (ideally via a shared helper matching `Configured::consent_switch`), and add GPUI tests verifying Space
  before presentation does not invert an in-flight or concurrently updated switch state.
- Execution: planned in `plans/queue/settings-consent-switches-presentation.md`

## trailing-refused-fallible-prompt-rearms-unpresented.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `Prompt::settle`
  (`crates/gui/farhelm-gui/src/prompt.rs:886-921`) clears `in_flight` on failure without incrementing `self.wording`, so
  non-Cancel consequential answers (such as "Remove, don't ask again" or permanent YOLO opt-out) re-arm immediately and
  accept Enter/Space while the prompt still appears busy on screen.
- Decision: Maintainer chose "Fix all 5" on Q1 (`fix spec+code` for this item): require a presented frame before a
  re-armed non-Cancel answer on a refused fallible prompt acts, and record that rule in
  `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-VMEW7`).
- Completion criteria: Increment `self.wording` in `Prompt::settle` when `reason.is_some()` so non-Cancel answers wait
  for presentation (keeping Cancel/Escape immediately available), update `R-VMEW7` in
  `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` to state that re-armed non-Cancel answers after a refusal wait for
  presentation, and add a GPUI regression test.
- Execution: planned in `plans/queue/refused-fallible-prompt-presentation-wait.md`

## trailing-restart-with-skips-presentation-guards.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `Launcher::apply_now`, `Launcher::render`, and
  `Launcher::shown_consent` (`crates/gui/farhelm-gui/src/launcher/view.rs`) gate `replace_template_revision`,
  `replace_available`, and `hook_question` withdrawal on `source.delete.is_some()`, skipping them for
  `Mode::RestartWith` (`stop_working: true, delete: None`) and allowing unseen template applications or
  refused-to-available flips to stop a working agent before presentation.
- Decision: Maintainer chose "Fix all 5" on Q1 (`fix code` for this item): extend the launcher's presentation guards for
  button availability, template application, and hook-question withdrawal to `Restart with`.
- Completion criteria: Extend `SourceAction`'s availability and `template_revision` presentation guards (and
  `hook_question` withdrawal on template apply) in `crates/gui/farhelm-gui/src/launcher/view.rs` to cover
  `Mode::RestartWith` (not just `source.delete.is_some()`), and add GPUI tests proving an unpresented template
  application or availability transition in `Restart with` cannot stop a working agent before presentation.
- Execution: planned in `plans/queue/restart-with-presentation-guards.md`

## trailing-ask-bar-guard-arms-while-covered.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection across all five scenarios and the `#5849`
  option-visibility gate. `DirectAgentView::ask_bar` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:6402-6437, 6607`)
  constructs `RenderedAsk`, starts its 400 ms `ASK_GUARD`, and satisfies per-option `visible` `ActionFrame<bool>` while
  covered by `reconnect_card`, `inert_scrim`, a modal/popover layer, an inactive OS window, or another tab/parked
  session, and never resets on `went_live()`, `set_inert(false)`, or returning to view.
- Decision: Maintainer chose "Fix all 5" on Q1 (`fix spec+code` for this item): hold back arming and require fresh
  presentation / guard timing across covers, inactivity, and tab/session hides while preserving the selected option for
  the same request, and state the covered/hidden guard rules explicitly in `CONTRACT/direct-agents.md` (`R-N40W8`) and
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-K1HWE`).
- Completion criteria: Update `CONTRACT/direct-agents.md` (`R-N40W8`) and
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-K1HWE`) to specify that the 400 ms guard and per-option
  presentation gate do not arm while the ask bar is covered (`reconnect_card`, `inert_scrim`, modal/focus layer),
  inactive, or hidden/parked, and reset on returning to an uncovered active view while preserving `pick`. Implement the
  matching checks and resets in `DirectAgentView` (covering `went_live`, `set_inert(false)`, `tab_hidden`, layer cover,
  and window activation) with GPUI tests for each transition.
- Execution: planned in `plans/queue/ask-bar-covered-guard.md`

## trailing-parked-direct-agent-keeps-armed-state.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`) for the two remaining sub-parts (`rendered_ask` and `escape_frame`; the
  third sub-part about link gestures on park was already fixed when `SessionPane::park` began calling `tab_hidden`).
  `DirectAgentView::tab_hidden` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1836-1843`) does not clear
  `escape_frame` or reset `rendered_ask`, allowing Escape to act before the returned-to frame paints and letting
  `rendered_ask` stay armed across tab switches and parking (the `rendered_ask` half overlaps
  `trailing-ask-bar-guard-arms-while-covered.md`).
- Decision: Maintainer chose "Fix all 5" on Q1 (`fix code` for this item): clear `escape_frame` on `tab_hidden` / park,
  and reset `rendered_ask` alongside `trailing-ask-bar-guard-arms-while-covered.md`.
- Completion criteria: Clear `self.escape_frame.clear()` in `DirectAgentView::tab_hidden` (and reset `self.rendered_ask`
  presentation/guard state per `trailing-ask-bar-guard-arms-while-covered.md` if not already done by that PR), and add
  GPUI tests verifying Escape cannot cancel a running turn or retract a queued prompt before the returned-to frame is
  presented after tab switch or session park.
- Execution: planned in `plans/queue/parked-direct-agent-escape-disarm.md`

## trailing-terminal-ignores-non-left-release-and-outside-press.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection (including vendored macOS Control-click translation
  in `vendor/gpui-pre-macos/src/window.rs:2915-2965`). `AttachedTerminal`
  (`crates/gui/farhelm-gui/src/terminal/attached.rs:2269-2299`) ignores non-left `MouseUpEvent`s and has no window-level
  capture `MouseDownEvent` listener (unlike `TranscriptLinks::press_follower`), leaving `link_press` and unfinished
  `select` stranded while suppressing hover disclosures so a later left release on an overlay within 4 px can fire the
  stranded link without a preview.
- Decision: Maintainer chose "Fix all 3 uniformly" on Q2 (`fix spec+code` for this item): mirror the direct-agent
  transcript's single-undisturbed-gesture cancellation onto terminals and document it in
  `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`.
- Completion criteria: Add window-level non-left `MouseUp` and outside-press capture `MouseDown` cancellation to
  `AttachedTerminal` (clearing `link_press`, `press_visibility`, unfinished `select`, and `drag_notice.pressed` without
  disturbing PTY `self.reporting` or `terminal-grid`'s `capture_any_mouse_down`), document the
  single-undisturbed-gesture invariant in `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, and add GPUI tests
  covering Control-release / non-left release and outside-press cancellation.
- Execution: planned in `plans/queue/terminal-non-left-outside-press-cancel.md`

## trailing-tunnel-hint-presentation-clears-while-covered.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `disclosure::witnessed`
  (`crates/gui/farhelm-gui/src/terminal/disclosure.rs:195-219`) schedules `prompt::when_shown` once on the first paint
  and clears `awaiting_presentation` unconditionally even when the disclosure panel was clipped or covered (e.g., by an
  approval card), allowing a later uncovered dirty draw to accept a click before the uncovered preview is presented.
- Decision: Maintainer chose "Fix all 3 uniformly" on Q2 (`fix spec+code` for this item): require an actually presented,
  fully visible, uncovered frame before clearing `awaiting_presentation` (re-arming if temporarily covered or clipped),
  and state the presentation-wait rule clearly in `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (`R-SZ05K`) and
  `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (`R-E8249`).
- Completion criteria: Update `disclosure::witnessed` (and its post-paint/presentation check) so `awaiting_presentation`
  clears only after a presented frame where the panel both fit the content area and was uncovered
  (`!layers::pointer_covers`), and re-arms whenever a frame paints clipped or covered until a subsequent visible frame
  presents. Document the presentation-wait invariant in `R-SZ05K` / `R-E8249` and add GPUI tests covering approval-card
  cover and clipped-window uncover transitions.
- Execution: planned in `plans/queue/tunnel-hint-covered-presentation-wait.md`

## trailing-osc8-and-file-disclosure-skip-presentation-wait.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `disclosure::witnessed`
  (`crates/gui/farhelm-gui/src/terminal/disclosure.rs:184-219, 419`) and `files::panel`
  (`crates/gui/farhelm-gui/src/terminal/files.rs:585`) gate `awaiting_presentation` behind `tunnel_hint == true`,
  letting unpresented dirty draws admit clicks on spoofed OSC 8 hyperlinks (including all Linux links) and file-link
  disclosures (including Cmd/Ctrl-click download-and-open). File-link specs (`CONTRACT/file-links.md` `R-M5XPE`,
  `terminal/INTERNALS.md` `R-PZMVY`) currently say "painted".
- Decision: Maintainer chose "Fix all 3 uniformly" on Q2 (`fix spec+code` for this item): remove the tunnel-hint-only
  opt-out so every link and file disclosure waits for a presented, visible, uncovered frame, and update `R-M5XPE`,
  `R-PZMVY`, `R-7RPY1`, `R-E8249`, and `R-SZ05K` to state presented/shown consistently.
- Completion criteria: Remove the `tunnel_hint: bool` opt-out from `disclosure::witnessed` so OSC 8 hyperlink
  disclosures, tunnel hints, and file disclosures all wait for a presented, visible, uncovered frame before admitting
  clicks; update `CONTRACT/file-links.md` (`R-M5XPE`), `CONTRACT/terminal-links.md` (`R-7RPY1`),
  `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (`R-PZMVY`, `R-E8249`), and
  `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (`R-SZ05K`); and update/add GPUI tests confirming unpresented OSC 8
  and file-link disclosures ignore clicks until shown.
- Execution: planned in `plans/queue/osc8-file-disclosure-presentation-wait.md`

## trailing-slash-menu-click-on-unshown-frame.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `Slash::press` and `Slash::release`
  (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:1630-1662, 2063-2069`) check only `drawn_in`, not `self.presented`.
  Because GPUI redraws a dirty window in memory during key dispatch before presenting, an agent removing a command
  shifts bottom-anchored `/clear` down under the pointer and a click on the unshown frame executes `/clear` and discards
  host-queued prompts.
- Decision: Maintainer chose "Fix all 5 slash-menu guards" on Q3 (`fix spec+code` for this item): require slash-menu
  clicks to act only on a presented menu frame (unified with `trailing-slash-click-reconnect-guard-unpresented.md`) and
  update `R-51AQN`.
- Completion criteria: Gate slash-menu row presses/clicks in `crates/gui/farhelm-gui/src/direct_agent/slash.rs` and
  `view.rs` on `Slash::presented` matching the drawn frame's rows, scroll/layout, and connection (`prompt::when_shown`),
  update `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-51AQN`) to require a presented frame for clicks
  (removing the `R-5NHH8` drawn-only caveat at `view.rs:4340-4342`), and add GPUI tests verifying a key-drawn unshown
  menu shift cannot fire `/clear`.
- Execution: planned in `plans/queue/slash-menu-click-unshown-frame.md`

## trailing-slash-pick-wiped-on-mouse-down-switch.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. Clicking another session in the sidebar or a shell
  tab closes the slash popover on `MouseDown` (`layers.rs:2648-2650`), while the switch runs on `MouseUp`. Any
  intermediate frame during a normal click (>16 ms) runs `Slash::follow` while `anchor.drawn_bounds().is_some()`,
  misclassifying the close as `Closed::ByUser` and wiping `PromptDraft::pick` before the switch so pressing Enter on
  return runs Farhelm's `/clear`.
- Decision: Maintainer chose "Fix all 5 slash-menu guards" on Q3 (`fix spec+code` for this item): preserve a conflicting
  slash pick across outside mouse-down closes (so only explicit Escape or an edit dismisses it) and update `R-51AQN`.
- Completion criteria: Distinguish explicit Escape dismissal from outside-press closure for the slash menu so an outside
  press preserves a conflicting pick as a lost-pick warning across session/tab switches, update
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-51AQN`) to state this rule, and add a GPUI regression test
  covering `MouseDown` -> frame -> `MouseUp` switching sessions or shell tabs and returning.
- Execution: planned in `plans/queue/slash-pick-mouse-down-preserve.md`

## trailing-tab-completes-unseen-moved-slash-default.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `DirectAgentView::complete_slash`
  (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4616-4665`) checks only `refused_pick_unshown` (which returns
  `false` when `highlighted` is `None`), skipping `in_view` and `moved_default` checks and letting Tab + Enter complete
  and send an unseen swapped default command or scrolled-out-of-view `/clear` even right after Enter refused it.
- Decision: Maintainer chose "Fix all 5 slash-menu guards" on Q3 (`fix spec+code` for this item): enforce the same
  `in_view` and `moved_default` presentation guards on Tab as Enter and state Tab parity in `R-51AQN`.
- Completion criteria: Apply the `in_view` and `moved_default` guards in `DirectAgentView::complete_slash` (matching
  `submit`, including scrolling a scrolled-out-of-view default back into view without completing and refusing while
  `moved_default` is held), update `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-51AQN`) to state Tab's
  parity with Enter for automatic highlights, and add GPUI tests.
- Execution: planned in `plans/queue/slash-tab-unseen-moved-default.md`

## trailing-moved-default-refusal-retires-on-pre-refusal-frame.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `Slash::moved_default_held` and `Slash::in_view`
  (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:1550-1598`) ignore `frame.refusals == self.refusals.get()`, so when
  an agent swaps the default away and restores it before the refusal frame is acknowledged, `"Choose again"` retires
  against the old pre-refusal frame and Enter sends while the screen still displays the swapped command and refusal
  note.
- Decision: Maintainer chose "Fix all 5 slash-menu guards" on Q3 (`fix spec+code` for this item): require a post-refusal
  presented frame before retiring a moved-default refusal (matching relisted explicit picks) and align `R-51AQN`.
- Completion criteria: Require `frame.refusals == self.refusals.get()` in `Slash::moved_default_held` (and while
  `moved_default` is active in `in_view` / `submit` / `complete_slash`), update
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-51AQN`) so moved-default recovery requires a frame drawn
  after the refusal and presented on screen, and add a GPUI regression test.
- Execution: planned in `plans/queue/slash-moved-default-pre-refusal-frame.md`

## trailing-slash-click-reconnect-guard-unpresented.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. The reconnect click guard (`DrawnIn::connection` in
  `slash.rs:1807-1823`, `view.rs:4315-4375`) checks the last drawn frame rather than a presented frame (explicitly
  citing `R-5NHH8` in a code comment at `view.rs:4340-4342`), so a key-triggered dirty draw after a reconnect snapshot
  admits a `/clear` click before the reconnected transcript reaches the screen.
- Decision: Maintainer chose "Fix all 5 slash-menu guards" on Q3 (`fix spec+code` for this item): include connection
  identity in the presented-frame slash click guard (aligned with `trailing-slash-menu-click-on-unshown-frame.md`) and
  update `R-51AQN`.
- Completion criteria: Include `connection` in `Slash::presented` and require the presented frame's connection to match
  the live view's connection before admitting a slash-menu click, remove the drawn-only `R-5NHH8` comment at
  `view.rs:4340-4342`, update `R-51AQN` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, and add a GPUI test
  proving a key-drawn unshown post-reconnect frame does not admit a `/clear` click.
- Execution: planned in `plans/queue/slash-click-reconnect-presentation.md`

## trailing-replace-with-silently-rebinds-failed-run.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `Launcher::render`
  (`crates/gui/farhelm-gui/src/launcher/view.rs:2635-2664`) recomputes `source_consent` every frame and calls
  `refresh_value` on inline YOLO and hook-setup questions while `replace::launcher_warning` stays byte-for-byte
  identical, silently switching `failed_run` to a newer failed direct-agent run after ~16 ms—unlike plain Replace, which
  freezes `Sent.guard` across its YOLO confirmation.
- Decision: Maintainer chose "Freeze Replace with's YOLO/hook prompt to match plain Replace (#9); document live
  rewording in bulk modals (#10)" on Q4 (`fix spec+code` for this item): freeze `failed_run` once Replace with enters
  its inline YOLO or hook-setup confirmation so it matches plain Replace, and document in spec that the open launcher
  before submission follows live warnings while confirmed inline prompts keep their frozen `failed_run`.
- Completion criteria: Freeze `failed_run` in Replace with's inline YOLO and hook-setup confirmations once opened
  (matching plain Replace so a newer failed run is refused by the supervisor instead of silently rebound), update
  `CONTRACT/sessions-lifecycle.md` (`R-2PHC8`) and `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-6DWQA`) to state
  both the frozen inline-prompt guarantee and the accepted live-rebind behavior for the open launcher before submit, and
  add GPUI tests.
- Execution: planned in `plans/queue/replace-with-failed-run-pin.md`

## trailing-bulk-modal-silently-switches-failed-run.md

- Outcome: `fix spec`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `SessionList::reconcile_bulk_question`
  (`crates/gui/farhelm-gui/src/session_list/bulk.rs:1441-1467`) rewords an open bulk Stop/Delete modal in place when
  `failed_run` changes, re-arming Confirm after one presented frame (~16 ms) even when the visible error wording is
  unchanged (already asserted by `bulk_tests.rs:1043-1071`). Current rules (`R-G7ACS`, `R-5939G`, `R-45WFZ`) describe
  the mechanism without stating an explicit accepted gap and rationale for identical-text re-arming.
- Decision: Maintainer chose "Freeze Replace with's YOLO/hook prompt to match plain Replace (#9); document live
  rewording in bulk modals (#10)" on Q4 (`fix spec` for this item): keep live in-place rewording in bulk modals and
  explicitly document the 1-frame same-text re-arming behavior and rationale as an accepted gap in the spec.
- Completion criteria: Update `CONTRACT/destructive-consent.md` (`R-G7ACS`) and
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-5939G`) to explicitly state as an accepted gap (with
  rationale) that live in-place rewording of an open bulk modal re-arms Confirm after one presented frame even when a
  newer failed run produces identical error text.
- Execution: planned in `plans/queue/bulk-modal-failed-run-spec.md`

## trailing-acp-gap-keeps-stale-tool-actions.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `AcpDriver::on_gap`
  (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4666-4743`) withdraws pending permissions and marks the turn
  uncertain, but leaves pre-gap running `CallRef` entries and their `CallAction`s intact in `self.state.calls` and does
  not mark tool-call tracking uncertain for calls started inside the gap—letting post-gap permission requests show stale
  or empty details with an active Allow button, and letting new calls reuse old stream IDs.
- Decision: Maintainer chose "Fix all 4 with a unified lost-tool-state guard + field-by-field parsing" on Q6
  (`fix spec+code` for this item): invalidate pre-gap kept actions and guard follow-up permission requests after an
  output gap using the unified lost-tool-state mechanism (shared with `trailing-acp-overlong-tool-call-dropped.md` and
  `trailing-acp-max-open-tools-eviction-forgets-action.md`), and update `R-2G0T3` / `R-5B6V2`.
- Completion criteria: Update `AcpDriver::on_gap` to invalidate kept pre-gap `CallRef::action`s (and end/retire pre-gap
  running call identity as needed under `R-5B6V2`) and activate the unified lost-tool-state guard so post-gap permission
  requests for calls not freshly started after the gap are cancelled rather than approved with stale or empty details
  (persisting the guard across restarts via a checkpoint format bump if needed for cleanest durability, per `R-AE47K`),
  update `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-2G0T3`) and
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-5B6V2`), and add unit tests.
- Execution: planned in `plans/queue/acp-gap-stale-tool-actions.md`

## trailing-acp-malformed-tool-call-dropped.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `on_update`
  (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3904-3911`) deserializes `tool_call` and `tool_call_update`
  all-or-nothing via `parse(update)` (`unwrap_or_default()`), silently dropping the entire message—including
  `toolCallId`—whenever any field has an unexpected shape (e.g., negative/non-integer `AcpLocation.line`), so a
  follow-up `session/request_permission` approves stale or empty details instead of cancelling under `R-2G0T3`.
- Decision: Maintainer chose "Fix all 4 with a unified lost-tool-state guard + field-by-field parsing" on Q6 (`fix code`
  for this item): replace all-or-nothing `parse()` on tool-call payloads with field-by-field parsing so malformed
  display fields mark the call unshowable.
- Completion criteria: Parse `tool_call` and `tool_call_update` payloads (and `PermissionParams.tool_call`)
  field-by-field from `serde_json::Value` in `crates/farhelm-supervisor/src/direct_agent/acp.rs`, preserving
  `toolCallId`/`kind`/`status` and recording any malformed non-null display field (`title`, `locations`, `content`) so
  `Supplied::of` marks the call `unshowable = true` and subsequent permission requests cancel with a clear cause. Add
  unit tests covering malformed `tool_call`, `tool_call_update`, and `PermissionParams`.
- Execution: planned in `plans/queue/acp-malformed-tool-call-field-parse.md`

## trailing-acp-overlong-tool-call-dropped.md

- Outcome: `fix spec+code`
- Assessment: Partly correct on `main` (`649b5362`). The `session/load` >4 MiB response wedge sub-part was already fixed
  in `#5616` (`00680fbf3`). The primary live-session bug remains: when a `session/update` notification
  (`tool_call`/`tool_call_update`, e.g., a whole-file diff on a ~2+ MiB file) exceeds `MAX_PARTIAL` (4 MiB),
  `is_notification_head` returns `true` and `AcpDriver::on_dropped` (`acp.rs:4745-4758`) does nothing, letting a
  subsequent `session/request_permission` approve with empty or stale details.
- Decision: Maintainer chose "Fix all 4 with a unified lost-tool-state guard + field-by-field parsing" on Q6
  (`fix spec+code` for this item): preserve `#5616`'s `session/load` and already-pending-prompt handling while
  activating the unified lost-tool-state guard when a >4 MiB notification is dropped in a live session, and update
  `R-2G0T3`.
- Completion criteria: Update `AcpDriver::on_dropped` (`crates/farhelm-supervisor/src/direct_agent/acp.rs`) so dropping
  a >4 MiB notification during live operation (`Phase::Ready`, outside `session/load` replay) activates the unified
  lost-tool-state guard (invalidating kept actions and cancelling follow-up permission requests for calls not freshly
  established after the drop) while keeping `#5616`'s behavior for `session/load` and already-pending prompts. Update
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-2G0T3`) to state this rule and add unit tests.
- Execution: planned in `plans/queue/acp-overlong-tool-call-guard.md`

## trailing-acp-max-open-tools-eviction-forgets-action.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. Evicting the oldest running call past
  `MAX_OPEN_TOOLS = 256` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4027-4053`) removes it from
  `self.state.calls` without recording that an active call was forgotten, so a later `session/request_permission` treats
  it as a fresh call with empty details and allows approval.
- Decision: Maintainer chose "Fix all 4 with a unified lost-tool-state guard + field-by-field parsing" on Q6
  (`fix spec+code` for this item): engage the unified lost-tool-state guard whenever a running call is evicted past
  `MAX_OPEN_TOOLS` and document it in `R-2G0T3`.
- Completion criteria: When `remember_call` (`crates/farhelm-supervisor/src/direct_agent/acp.rs`) evicts a still-running
  call past `MAX_OPEN_TOOLS`, engage the unified lost-tool-state guard (persisting it across restarts via checkpoint
  format bump if the unified guard is persisted, per `R-AE47K`) so permission requests for calls not freshly established
  after eviction are cancelled rather than approved with empty details. Update
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-2G0T3`) and add unit tests.
- Execution: planned in `plans/queue/acp-max-open-tools-eviction-guard.md`

## trailing-guarded-clear-gap-releases-prompts.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection (updated for `#5860`'s `session/set_config_option`
  mode flow and `#5616`'s `on_dropped`). `clear_cut_short`
  (`crates/farhelm-supervisor/src/direct_agent/acp.rs:2980-3018`) drops unanswered Guarded mode-switch and startup
  setting calls on an output gap during `/clear` and moves to `Ready` releasing held prompts whenever a pre-gap
  `current_mode_is_guarded()` report existed, unlike initial startup which fails closed on any output gap.
- Decision: Maintainer chose "Fail closed on Guarded `/clear` gaps (#16) & record `rawInput`/`_meta` rationale in spec
  (#24)" on Q7 (`fix spec+code` for this item): fail closed on Guarded `/clear` setup cut short by lost output, matching
  startup's `on_gap` behavior, and update `R-BWGME` / `R-3CZP5`.
- Completion criteria: Update `AcpDriver::clear_cut_short` (`crates/farhelm-supervisor/src/direct_agent/acp.rs`) so a
  Guarded `/clear` cut short by an output gap or dropped non-notification reply fails closed instead of moving to
  `Ready` and releasing held prompts, update `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-BWGME` and
  `R-3CZP5`), and update/add unit tests in `acp/tests.rs` (replacing
  `a_guarded_clear_keeps_an_asking_mode_reported_before_a_gap`).
- Execution: planned in `plans/queue/guarded-clear-gap-fail-closed.md`

## trailing-acp-permission-ignores-raw-input-meta.md

- Outcome: `fix spec`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `AcpDriver` deliberately ignores `rawInput` and
  `_meta` in permission requests (`acp.rs:1088-1096, 5301-5303`), matching `R-2G0T3`'s statement ("Only the display
  fields ACP defines count (the title, content and locations); `rawInput` and `_meta` never do"), but `R-2G0T3` omits
  the rationale and explicit accepted-gap statement explaining why.
- Decision: Maintainer chose "Fail closed on Guarded `/clear` gaps (#16) & record `rawInput`/`_meta` rationale in spec
  (#24)" on Q7 (`fix spec` for this item): document the rationale and accepted gap directly in `R-2G0T3`.
- Completion criteria: Update `R-2G0T3` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` to explain why
  `rawInput` (agent-private schema that cannot be rendered faithfully) and `_meta` (vendor metadata routinely sent
  alongside standard display fields) are ignored, explicitly stating as an accepted gap that parameters placed solely in
  `rawInput` or `_meta` are not shown before Allow.
- Execution: planned in `plans/queue/acp-raw-input-meta-spec-rationale.md`

## trailing-config-export-uncheck-creds-while-save-open.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection, now covering both
  `"Include credentials (unencrypted)"` and `"Include SSH host outbound tunnels"`
  (`crates/gui/farhelm-gui/src/settings/transfer.rs:1126-1197, 274-345`). Because `NSSavePanel` on macOS is modeless,
  unchecking either opt-in while the Save panel is open hides the red `"Not encrypted."` banner yet clicking Save still
  exports all saved credentials in plaintext (or includes tunnels) from the pre-panel capture.
- Decision: Maintainer chose "Fix both trust boundaries" on Q8 (`fix spec+code` for this item): disable both export
  opt-in checkboxes while the Save panel or export transfer is active, and update `R-5YFKT` to state that both opt-ins
  are locked while export is in flight.
- Completion criteria: Pass `.disabled(self.busy())` to both `CREDENTIALS_ID` and `TUNNELS_ID` checkboxes in
  `Transfer::export_card` (`crates/gui/farhelm-gui/src/settings/transfer.rs`), update the `Transfer::export` doc comment
  and `CONTRACT/settings-and-preferences.md` (`R-5YFKT`) so both opt-in choices are locked while picking a destination
  or exporting, and add a GPUI regression test in `transfer_tests.rs`.
- Execution: planned in `plans/queue/config-export-lock-opt-in-checkboxes.md`

## trailing-import-colliding-ssh-host-keeps-grants-and-creds.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection for both the original finding (all five
  `*_without_asking` permission grants and `credentials_json`) and the `#5775`/`#5782` extension (`tunnels_json`).
  `apply_contents` (`crates/farhelm-helm/src/store/config_bundle.rs:2803-2840`) strips `host_identity` when it matches
  `local_identity` but retains all permissions, credentials, and outbound tunnels on the now-unpinned SSH host row,
  letting them silently attach to an unjudged machine on first dial or after editing the destination.
- Decision: Maintainer chose "Fix both trust boundaries" on Q8 (`fix spec+code` for this item): clear all five
  permission grants, saved credential choices, and outbound TCP tunnels whenever a colliding SSH host's identity is
  stripped on import, and update inspection/import counts and specs accordingly.
- Completion criteria: When an imported SSH host's `host_identity` matches `local_identity` and is stripped during
  configuration import (`crates/farhelm-helm/src/store/config_bundle.rs`), also clear all five `*_without_asking`
  permissions, `credentials_json`, and `tunnels_json` on that row, and ensure inspection and import counts reflect only
  what will actually be installed. Update `crates/farhelm-helm/src/store/CONTRACT.md` (`R-YQD2C`),
  `crates/farhelm-proto/src/gui_api/CONTRACT.md` (`R-1Z8ZE`), and `CONTRACT/destructive-consent.md` (`R-D49ES`) to
  match, and add tests covering colliding SSH hosts with grants, credentials, and tunnels.
- Execution: planned in `plans/queue/import-colliding-ssh-host-clear-trust.md`

## trailing-config-bundle-unbounded-snapshot-brick.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. An imported bundle under
  `MAX_DATABASE_BYTES = 128 MiB` (even <100 KiB compressed) can decode collections exceeding
  `UI_CHANNEL_MAX_MESSAGE = 64 MiB`, causing `ServerMessage::Snapshot` to exceed the desktop UI channel frame cap and
  permanently brick the desktop UI across restarts until manual SQLite edits. Separately, `decode_templates`
  (`crates/farhelm-helm/src/store/config_bundle.rs:2249-2308`) skips non-grandfathered template invariants
  (`TEMPLATE_FIELDS_CAP`, prompt/permission/wrapper checks, placement exclusivity) and `imported_template` (`3016-3030`)
  can create impossible dual-placement templates via `manifest.local_host_templates`.
- Decision: Maintainer chose "Fix both: snapshot cap + template invariants (#30) and import generation check (#33)" on
  Q9 (`fix spec+code` for this item): enforce an aggregate pushed-collection byte cap well below 64 MiB (with sensible
  string bounds) plus non-grandfathered template invariants on bundle import, and update `R-XQSR9` / `R-GTD84`.
- Completion criteria: Add a stored-template validator in `decode_templates` enforcing non-grandfathered invariants
  (`TEMPLATE_FIELDS_CAP`, placement exclusivity, `local_host_templates` exclusivity, `check_initial_prompt`,
  `check_permission_flags`, `check_wrapper_prefix`, `custom_agent` ID shape), add an aggregate decoded/pushed-collection
  size cap well below `UI_CHANNEL_MAX_MESSAGE` (64 MiB) plus reasonable bounds on unbounded host/wrapper strings so no
  imported bundle can exceed the UI snapshot limit, update `crates/farhelm-helm/src/store/CONTRACT.md` (`R-XQSR9`) and
  `CONTRACT/security.md` (`R-GTD84`), and add unit tests.
- Execution: planned in `plans/queue/config-bundle-snapshot-cap-invariants.md`

## trailing-config-import-recipe-build-toctou.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection across all three recipe-work admission entry points
  (`RecipeBuilds::start_definition`, `RecipeBuilds::start_preparation` in `crates/farhelm-helm/src/tensorlake/build.rs`,
  and `Podman::rebuild_recipe` in `crates/farhelm-helm/src/environment/podman.rs`). Each reads recipe/API-key state
  outside the `Registry::importing` barrier, allowing a concurrent configuration import to commit and release
  `importing` between the read and admission so the build runs against the pre-import recipe and revoked Tensorlake API
  key.
- Decision: Maintainer chose "Fix both: snapshot cap + template invariants (#30) and import generation check (#33)" on
  Q9 (`fix code` for this item): add a monotonic import generation counter checked under the build registry lock across
  all three entry points.
- Completion criteria: Add a monotonic `import_generation: u64` on `Registry`
  (`crates/farhelm-helm/src/environment/build.rs`), increment it when a configuration import commits, capture it under
  the registry lock before reading recipe/key/SSH access in `start_definition`, `start_preparation`, and
  `Podman::rebuild_recipe`, and refuse admission with `ConfigImport` if `is_importing()` or `import_generation`
  advanced. Add a unit test exercising an interleaved configuration import commit.
- Execution: planned in `plans/queue/config-import-recipe-build-generation.md`

## trailing-agent-launch-env-card-omits-size-and-prepare.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `ApprovalAction::LaunchEnvironment`
  (`crates/farhelm-proto/src/approvals.rs`, `crates/farhelm-helm/src/agent_requests.rs:4844-4905`,
  `crates/gui/farhelm-gui/src/approvals/model.rs:502-543`) omits the bound Tensorlake sandbox CPU/memory/disk size and
  conditional billed snapshot preparation that `Allow` authorizes as the user's sole confirmation (`R-VC2HW`), even
  though the helm already binds `CreationScope`.
- Decision: Maintainer chose "Show size & preparation on agent approval cards (#49); document current-recipe size for
  skip switches (#50, #51)" on Q10 (`fix spec+code` for this item): carry and display the bound machine size and
  conditional billed preparation on agent `LaunchEnvironment` approval cards and update `R-GHTWC`.
- Completion criteria: Carry the bound sandbox size and conditional billed preparation scope on
  `ApprovalAction::LaunchEnvironment` (bumping/splitting the card tag if needed per `R-YKJJ5` so older UIs cannot
  approve without showing it), render both clearly in `crates/gui/farhelm-gui/src/approvals/model.rs`, update
  `CONTRACT/agent-cli-environments.md` (`R-GHTWC`), add protocol/helm/GUI tests, and run the user-facing text review per
  `AGENTS.md`.
- Execution: planned in `plans/queue/agent-launch-env-card-size-prepare.md`

## trailing-launcher-creation-question-reads-live-state.md

- Outcome: `fix spec`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. When "Create Tensorlake sandboxes without asking"
  is enabled, `Launcher::hold_for_creation_question`
  (`crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs:60-152`) and `hook_question::continue_launch` read live
  `Collection::Recipes` / `Collection::RecipePlaces` at press time rather than a shown-frame snapshot, while `R-H5QV0`
  and `R-EPZTY` already state launcher skips send no confirmed size on the wire.
- Decision: Maintainer chose "Show size & preparation on agent approval cards (#49); document current-recipe size for
  skip switches (#50, #51)" on Q10 (`fix spec` for this item): clarify explicitly in spec that turning on "Create
  Tensorlake sandboxes without asking" authorizes creating from the chosen recipe at its current saved size without
  pinning the pre-press preview size.
- Completion criteria: Update `CONTRACT/environments-sandbox-sessions.md` (`R-H5QV0`) and
  `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (`R-EPZTY`) to state explicitly (with rationale) that
  enabling "Create Tensorlake sandboxes without asking" authorizes launching the chosen recipe at its current saved size
  without pinning a pre-press preview snapshot (including across the inline hook-setup question).
- Execution: planned in `plans/queue/launcher-sandbox-skip-live-state-spec.md`

## trailing-add-host-skip-ignores-displayed-size.md

- Outcome: `fix spec`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. When "Create Tensorlake sandboxes without asking"
  is enabled, `TensorlakeForm::planned` (`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:445-486`) auto-submits
  `SetupConsent::Skipped` after probing without comparing `plan.creation.resources` against the recipe summary displayed
  when Continue was pressed.
- Decision: Maintainer chose "Show size & preparation on agent approval cards (#49); document current-recipe size for
  skip switches (#50, #51)" on Q10 (`fix spec` for this item): clarify explicitly in spec that turning on "Create
  Tensorlake sandboxes without asking" authorizes creating from the chosen recipe at its current saved size without
  pinning the form's pre-probe preview size.
- Completion criteria: Update `CONTRACT/tensorlake-hosts.md` (`R-2BNDN`) and
  `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (`R-F21VA`) to state explicitly (with rationale) that enabling "Create
  Tensorlake sandboxes without asking" authorizes creating from the chosen recipe at its probed/current saved size
  without pinning the size displayed on the Add host form at Continue.
- Execution: planned in `plans/queue/add-host-sandbox-skip-size-spec.md`

## trailing-non-strict-loopback-uri-bypasses-mac-refusal.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `Tunnels::destination`
  (`crates/gui/farhelm-gui/src/terminal/tunnels.rs:517-536`) classifies loopback links solely via strict `tunnel_port`
  (`<= 4096` raw bytes, `plain == true`), while OSC 8 disclosure/opening uses lenient `web_target(_, false)` and printed
  URLs allow >4096-byte strings that normalize shorter. Non-strict OSC 8 loopback URIs (e.g.,
  `" http://localhost:5173/admin"`, `"http:localhost:5173/admin"`) and >4096-byte printed loopback URLs therefore bypass
  Mac locality refusal and remote-host warnings and open local Mac loopback even on Cmd-click.
- Decision: Maintainer chose "Fix spec & code: key Mac loopback protection off the parsed host" on Q11
  (`fix spec+code`): apply Mac locality gating, remote-host warnings, and Cmd-click protection to every actionable link
  whose parsed destination host is loopback (never silently opening local Mac loopback on Cmd-click), and update the
  governing specs.
- Completion criteria: Separate loopback destination classification (from the parsed `Url` host in `R-RN9SB`'s set) from
  strict raw tunnelability (`tunnel_port`) so every actionable loopback link waits for known session locality on macOS,
  shows remote-host disclosure/warning in remote sessions, and refuses Cmd-click with an explanation instead of opening
  local Mac loopback when its raw URI cannot be tunneled (or rejects non-strict OSC 8 spellings). Update
  `CONTRACT/open-url-and-tunnels.md` (`R-47Y29`), `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (`R-SZ05K`),
  `crates/gui/farhelm-grid-model/CONTRACT.md` (`R-458GX`), `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`
  (`R-99F5K`), and `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-NFHM0`), and add
  grid-model/terminal/direct-agent tests.
- Execution: planned in `plans/queue/non-strict-loopback-mac-refusal.md`

## trailing-trash-delete-all-cancel-delayed-focus-jump.md

- Outcome: `fix code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. On macOS, cancelling or dismissing Trash Delete all
  when prior focus was on an individual checkout's Delete/Retry button (or another host's unavailable "Delete all on"
  button) hits `InLayer::Wait` because those buttons use `.disabled(true)` during the 400 ms settle pause / refresh;
  focus rests visibly elsewhere for 400 ms and then jumps onto the unconfirmed permanent Delete button with no
  presentation guard (`crates/gui/farhelm-gui/src/trash/dialog.rs:274, 424-446, 943-953`).
- Decision: Maintainer chose "Fix code: keep the prior button focusable-while-busy + guard entry Delete" on Q12
  (`fix code`): generalize `asked_by` so whichever prior Trash button held focus stays `.busy(unavailable)` and receives
  focus immediately on cancel/dismiss (eliminating the 400 ms jump while preserving `R-SD38R`), and guard entry Delete
  with `ActionFrame` when settling ends.
- Completion criteria: Generalize `asked_by` in `crates/gui/farhelm-gui/src/trash/dialog.rs` so whichever prior Trash
  button held focus (entry Delete/Retry, global Delete all, or any host's Delete all on) stays focusable via
  `.busy(unavailable)` and receives focus immediately on cancel/dismiss with no delayed `Pending` jump; gate individual
  entry Delete (`Handles::delete`) with an `ActionFrame` presentation guard so clearing `.busy` after the 400 ms settle
  pause waits for presentation; and add GPUI tests for both entry Delete/Retry and non-asking host Delete-all-on cancel
  flows.
- Execution: planned in `plans/queue/trash-delete-focus-guard.md`

## trailing-terminal-voice-guard-after-drain.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection and an existing test
  (`session_pane/tests.rs:2526-2582`). `Capture::stop(Intent::Send, cx)` hides the recording pill immediately while
  macOS asynchronously drains the audio buffer, and `AttachedTerminal::voice_attach`
  (`crates/gui/farhelm-gui/src/terminal/attached.rs:1743-1804`) snapshots `VoiceGuard` only when `VoiceEvent::Finished`
  arrives—so terminal typing, pastes, IME composition, or dialogs during the drain window still receive automatic Enter
  (`\r`) on upload completion. `R-D30DP` currently says "during upload".
- Decision: Maintainer chose "Fix spec & code: start the auto-submit guard at Send, before audio drains" on Q13
  (`fix spec+code`): snapshot `VoiceGuard` when Send stops capture rather than waiting for audio drain, and clarify
  `R-D30DP`.
- Completion criteria: Snapshot `VoiceGuard` on `AttachedTerminal` when `Capture::stop(Intent::Send, ...)` runs (falling
  back to capture at handoff for the 10-minute auto-cap), pass that guard into `voice_attach`, update
  `CONTRACT/voice-dictation.md` (`R-D30DP`) to state the auto-submit guard begins when Send stops capture (not only
  after audio drain / upload start), and add a GPUI regression test verifying keystrokes or dialogs during audio drain
  suppress auto-Enter.
- Execution: planned in `plans/queue/terminal-voice-drain-guard.md`

## trailing-r-pqbq7-dropped-launch-card-requirements.md

- Outcome: `fix spec`
- Assessment: Confirmed on `main` (`649b5362`) by spec and git history inspection (`#5463` / `26f15b72e`). Tightening
  `R-PQBQ7` in `CONTRACT/agent-cli-approvals.md` accidentally dropped the launch-card display obligations for agent
  choices, full start and resume commands, and showing the conversation ID on prompt and wrapper approvals for a named
  conversation without moving them into `### R-PQBQ7: The launch card`. Shipped code (`approvals/model.rs`) and unit
  tests remain intact.
- Decision: Maintainer chose "Fix both (and pin folder-trust disclosures in spec)" on Q14 (`fix spec` for this item):
  restore the accidentally dropped launch-card obligations into `R-PQBQ7`.
- Completion criteria: Restore the dropped obligations (agent choices, full start and resume commands, and showing the
  escaped full conversation ID on prompt and wrapper approvals for a named launch) in `CONTRACT/agent-cli-approvals.md`
  (`### R-PQBQ7: The launch card` and its summary as needed) and run `python3 -B scripts/spec-for check`.
- Execution: planned in `plans/queue/restore-launch-card-spec-requirements.md`

## trailing-agent-trust-scope-disclosure-inaccurate.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source and git history inspection (`#5669` / `6add9ae0`).
  `TRUST_LAUNCHES` (`crates/gui/farhelm-gui/src/settings/agent_trust.rs:60-62`) misstates `Restart with` (and
  `Replace with`) as keeping original trust ("restarting a session keeps its original trust setting"), misstates
  persistent Tensorlake sandbox hosts created via Add host as trusting by default, omits the Command-launch exclusion,
  and softened the warning about auto-approved agents choosing arbitrary folders.
- Decision: Maintainer chose "Fix both (and pin folder-trust disclosures in spec)" on Q14 (`fix spec+code` for this
  item): rewrite `TRUST_LAUNCHES` in accurate plain language and pin the required scope disclosures in the
  launch-agent-options spec.
- Completion criteria: Rewrite `TRUST_LAUNCHES` in `crates/gui/farhelm-gui/src/settings/agent_trust.rs` in concise plain
  language distinguishing plain Restart from Restart with / Replace with, persistent sandbox hosts from a session's own
  sandbox/container, agent launches from Command launches, and warning about auto-approved agent-chosen folders; pin
  those required disclosure points in `CONTRACT/launch-agent-options.md`; add a unit test; and run the user-facing text
  review per `AGENTS.md`.
- Execution: planned in `plans/queue/agent-trust-scope-disclosure.md`

## trailing-sentinel-error-misclassifies-retained-failure.md

- Outcome: `fix code`
- Assessment: Partly correct on `main` (`649b5362`). Two of the original three sub-parts are already fixed
  (`SessionEntry::recorded_address()` in `#5553` fixed `entry.direct.is_some()` address loss, and `#5374` fixed
  `session_hosts` checking `AgentLaunchRecord` files). The remaining bug is confirmed by source inspection: when a
  direct-agent launch leaves an on-disk `AgentLaunchRecord` with `entry.direct == None` (such as after a database
  confirmation failure or while `<state>/agents` is refused on reload), `entry_evidence`
  (`crates/farhelm-supervisor/src/service/status.rs:137-142`) returns `Absent` instead of `Unattributed`, letting
  `observe_entry` commit `SentinelError { address: None }`. On the next reload, `direct_agents::failed_before_host`
  (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:602-607`) infers "failed before any host started" from
  `(AgentHost && terminal_address.is_empty() && Error)`, dropping host adoption, publishing `agent_ended: true`
  (allowing host Uninstall while `farhelm-agent-host` or wrapper processes may still run), and skipping running-agent
  warnings on Delete/Replace.
- Decision: Maintainer chose "Best code & semantics for each: explicit SQLite column for #8 + report `Unknown` for #28"
  on Q5 (`fix code` for this item), explicitly noting that schema bumps are routine and should not bias away from the
  cleanest solution: fix `entry_evidence` for unresolved no-runtime direct launches and replace the empty-address
  heuristic with an explicit durable `failed_before_host` boolean column in SQLite set only when a launch genuinely
  fails before starting a host.
- Completion criteria: Update `entry_evidence` in `crates/farhelm-supervisor/src/service/status.rs` so an unresolved
  direct-agent launch with `entry.direct.is_none()` and `!entry.run.failed_before_host` returns
  `TerminalEvidence::Unattributed` (preventing `observe_entry` from committing `SentinelError { address: None }` while
  recovery is unresolved). Add an explicit durable `failed_before_host` boolean column to the supervisor's SQLite
  sessions table (with schema migration defaulting existing rows to `false` unless explicitly set, failing closed)
  written only by the pre-host failure paths (`retain_create_refusal` and pre-host named Restart), replacing the
  `(AgentHost && terminal_address.is_empty() && Error)` heuristic in `direct_agents::failed_before_host`. Add
  unit/reload tests covering both unresolved sentinel observation and reload with an on-disk `AgentLaunchRecord`.
- Execution: planned in `plans/queue/direct-agent-failed-before-host-column.md`

## trailing-exited-unusable-direct-agent-delete-deadlock.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. When an `Exited` direct-agent session's host enters
  `Link::Unavailable { stopped: Some(Stopped::NewerCheckpoint | Stopped::Unusable), .. }`,
  `DirectStatus::agent_running()` returns `None` (`R-1PMHJ`), yet `direct_evidence`, `DirectStatus::session_status`, and
  `session_status` keep listing `SessionStatus::Exited`. Consequently: (1) GUI Delete sends `DeleteGuard::NothingAlive`
  / `AgentEnded` and permanently deadlocks at `crates/farhelm-supervisor/src/service/core.rs:14815-14825` with a false
  "cannot be read right now … try again" message while Stop/Restart tell the user to delete; (2) single Replace creates
  a duplicate session before failing to delete the old one; and (3) `SessionInfo::agent_known_ended()` returns `true`
  for `Exited`, allowing host Uninstall (`require_no_running_sessions`) over a permanently refused host. Current specs
  contradict each other (`R-N0Z5E` says a recorded exit still shows after permanent refusal, while `R-1PMHJ` says that
  exit cannot satisfy Delete's ended guard and `R-0GZCQ` requires actionable refusals).
- Decision: Maintainer chose "Best code & semantics for each: explicit SQLite column for #8 + report `Unknown` for #28"
  on Q5 (`fix spec+code` for this item): report a permanently refused Exited direct-agent session as
  `SessionStatus::Unknown` so the session list, Delete, Replace, and Uninstall all agree from one truthful status,
  replace the false "try again" refusal with a concrete permanent cause, and update the governing specs.
- Completion criteria: When a direct-agent runtime has `stopped_for_good().is_some()` and there is no `Error` outcome,
  report `SessionStatus::Unknown` instead of `SessionStatus::Exited` (so Uninstall refuses and GUI Delete/Replace
  request unconditional consent), update `crates/farhelm-supervisor/src/service/core.rs:14815-14825` so a guarded Delete
  against a permanently refused direct host returns an actionable refusal naming the permanent cause rather than "cannot
  be read right now … try again", update `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-N0Z5E`) and
  `crates/farhelm-supervisor/src/service/status/CONTRACT.md` to remove the spec contradiction, and add tests covering
  status listing, Uninstall refusal, and Delete/Replace on an `Exited` + permanently refused direct-agent session.
- Execution: planned in `plans/queue/exited-unusable-direct-agent-unknown.md`

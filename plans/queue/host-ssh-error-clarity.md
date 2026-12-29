# Readable host connection, SSH, and sign-in errors

## Project identity and checkout check

This plan targets GitHub repository `scode/farhelm`. Run it inside the nearest Git worktree or Jujutsu workspace
containing your working directory (a `.git` file counts as a checkout; do not walk past the nearest checkout to an
enclosing one). Before running the resume protocol or writing anything — the working log included — verify that at least
one remote of that nearest checkout points at `scode/farhelm` (comparing host, owner, and repository name across SSH and
HTTPS forms, with or without `.git`). If it does not, stop immediately, write nothing, and report that this goal must
start from a checkout of `scode/farhelm`.

Every repository path in this file is relative to the root of the checkout the executing session runs in.

## Goal and acceptance criteria

Make host connection failures, provisioning step errors, offline-host refusals, SSH sign-in failures, SSH destination
validation, and stopped-host recovery advice clear, readable, and actionable across the helm, desktop GUI, and agent
CLI.

This plan resolves all seven verified findings from `efforts/user-experience-tweaks/`:

1. **Reason-first "Last connection error" (`last-connection-error-buries-reason.md`):**
   - Put the failure reason and SSH/command error output first on its own line in Hosts' "Last connection error" block,
     with the failed step, whether SSH started, exit status, and the bounded command invocation structured on separate
     lines below it.
   - Keep each command's exit status with its own step when a failure combines two commands (`and_then_command`), and
     update the places outside `diagnostic.rs` that append the reason after `command.detail()` (`manager.rs`) as well as
     `failure_summary`.
   - Preserve every field `R-H3RQE` and `R-FNM4N` require (failed step, whether SSH started, executable and arguments,
     exit status when available, and command stderr/stdout) in both Hosts and Copy.
   - Render multi-line diagnostics inside one `HostSentence` (joining lines with `.text("\n")` between
     `HostText::from_host(part)` segments, matching `CheckoutField::comparison_line` in `settings/checkout_field.rs`) so
     Hosts display and Copy (`line.accessible_name()`) automatically produce the exact same multi-line text (`R-NBDPZ`,
     `R-H3RQE`, `R-07RYQ`, `R-V21EK`).
   - Recompute `invocations` byte ranges accurately after reordering (including across `and_then_command`) so
     `ConnectionFailure::sign_in` stays free of the command invocation and never leaks an aliased host's destination
     (`R-SD8RV`). Render `connection_failure.sign_in` line by line on the unavailable session card
     (`session_pane/unavailable.rs`) using the same multi-line `HostSentence` helper (so line breaks never appear as
     `<U+000A>`), and keep `provisioning/setup_sign_in.rs::gui_reason` formatting cleanly (flattening newlines inside
     its parenthetical and handling `starts_with` safely).

2. **Clean SSH error text without Rust `Debug` quoting or duplicate causes (`ssh-errors-shown-as-escaped-strings.md`):**
   - Leave `peer_text` and `peer_text_capped` untouched for logs, identifiers, and single peer values quoted inside
     sentences (preserving log field quoting, session-ID spoofing protection under `R-RJVZX`/`R-GZX6D`, and sentence
     delimiting across existing callers).
   - Add a bounded, truncation-marked, unquoted display escaper (single-line and multiline-preserving variants, sharing
     the line-escaping logic with `environment/podman_probe.rs::escaped_lines`) that escapes at least every character
     `farhelm_proto::text::can_be_spelled_out` lists while leaving ordinary quotes and backslashes alone (and in the
     multiline variant, keeping `\n` and folding `\r\n` to `\n`). Use it only for assembled user-facing diagnostics:
     - `manager.rs::failure` uses the **single-line** variant, because `last_error` is logged and drawn as a single
       value in `phase::evidence` and `sessions::refusal_text` (also covering `failure_summary`'s input);
     - `CommandFailure::reason` and `CommandFailure::with_cause` use the unquoted display escaper;
     - `BackendFailure::render_diagnostic` uses the single-line variant and `BackendFailure::rendered_for_app` uses the
       multiline-preserving variant (subject to `R-7WGKD` below);
     - log display text with `?` wherever logged.
   - Keep `excerpt` in `diagnostic.rs` and `append_process_detail` in `manager.rs` quoting SSH's own stderr lines
     explicitly, without wrapping the assembled diagnostic around them in outer quotes.
   - Strip a single trailing carriage return (`\r`) ONLY when formatting lines for display (in `append_process_detail`
     and `CommandFailure::new`), leaving `transport.rs::observe_chunk` and the SSH log relay lines untouched (`R-H3RQE`,
     `R-PY2WX`).
   - Deduplicate the root cause in `ssh_failure_detail` while keeping the leading root cause first (so truncation cannot
     hide it), dropping the repeated chain entry when `error.root_cause()` matches `{error:#}`.
   - Update `remote_supervisor_remedy`'s exactness check (`manager.rs`) to test that the new unquoted display escaper
     returns the command unchanged (instead of comparing `peer_text(&command) == format!("\"{command}\"")`), and keep
     `start_remedy_is_exact_after_the_final_escaping_or_descriptive` asserting an exact, pasteable command.
   - Update `crates/gui/farhelm-gui/src/goldens/hosts.rs` and `crates/farhelm-helm/src/connection_failure.json` so
     fixtures match real helm output, and refresh any affected GUI test goldens.

3. **Multi-line host step errors in the GUI (`host-step-errors-shown-escaped.md`):**
   - Keep `BackendFailure::rendered` single-line, bounded, and control-escaped (using the single-line unquoted display
     escaper, without Debug outer quotes or `\"` escaping) for `Display`, logs, and single-line delivery warnings
     (`R-GZX6D`).
   - Have `BackendFailure::rendered_for_app` preserve intentional `\n` line breaks (normalizing `\r\n` to `\n`) ONLY for
     stderr and Farhelm's own detail while bounding, marking truncation, and escaping all other unsafe characters; keep
     the startup stdout excerpt a single, quoted, fully escaped line (`R-7WGKD`).
   - Render multi-line step messages, run messages, and preflight failure messages in `hosts/progress.rs`, the progress
     hover card (`hosts/progress/card.rs`, preserving whole-line tail previews under `R-CM77P`/`R-1JGF5`), and
     setup/add/settings error views using the same multi-line `HostSentence` helper (`.text("\n")` between
     `HostText::from_host(part)` pieces) so every line stays readable and direction-isolated (`R-07RYQ`, `R-V21EK`).

4. **Offline-host refusals name the host and plain state (`offline-host-refusal-names-number.md`):**
   - Replace `HostStatus.provider` with `kind: HostKind` (updating `environment/auto_suspend.rs` and `sessions_tests.rs`
     to use `kind.environment_provider()`) and carry the host's display name computed via `aggregate::host_display_name`
     on the same snapshot (`R-FP9RZ`, `R-PBV73`, `R-SD8RV`: alias when set, `"this machine"` for the local host, else
     environment resource name or SSH destination). Use `manager.status(twin)` directly for duplicate twins without
     adding a separate lookup method.
   - Rewrite `sessions::refusal_text` so each state arm writes a full plain-English sentence naming the host and its
     state (no numeric `host <n>`, no `HostState::phase()` kebab-case label, and no second table of GUI phase labels
     duplicated into the helm), keeping `"nothing was queued"` and the host's state named (`R-85V5V`, `R-5Z5D9`,
     `R-K5YDV`, `R-6DFVM`, `R-1QASV`), preserving both protocol versions and remediation on `VersionSkew` (`R-SRMYE`),
     and respecting host kind so local and environment hosts are never told to edit a destination they do not have
     (`R-NEN0F`, `R-DRFP1`).
   - For a `Duplicate` host, name the twin by its display name (or `"another entry"` when the twin is no longer
     registered) and point to **Hosts** for what to do — never say which entry to remove or to edit a destination,
     because that depends on the twin's kind (`R-JWFRY`).
   - Keep `HostState::phase()` unchanged for structured diagnostic logs, preserve `R-S63QS` (do not grey out Restart,
     Replace, Rename, or Delete on unreachable hosts), and update stale doc comments on `sessions::refusal_text` and
     `farhelm_proto::AgentHost::state`.
   - Add unit tests verifying that no refusal leaks `host <n>` or an internal `HostState::phase()` kebab-case label, and
     that a duplicate whose twin is a sandbox does not advise removing it.

5. **SSH destination port guidance and specific validation refusals (`ssh-destination-form-omits-ports.md`):**
   - Keep `destination_is_usable` / `require_usable_destination` (`crates/farhelm-helm/src/store.rs`) accepting the
     exact same set of destinations as today, and replace its single generic `InvalidDestination` refusal with distinct,
     plain-English messages with valid examples for the four existing invalid cases: empty input, leading `-`
     (explaining not to include `ssh` options and how to give a port), embedded NUL byte, and `podman:` prefix. Reuse
     those specific messages in `ensure_ssh_hosts`'s initial check as well (keeping `"entry {index}"` naming under
     `R-7W95T`, and keeping config-bundle import's refusal a fixed sentence that echoes no bundle value under `R-XQSR9`,
     `R-GTD84`, `R-5YFKT`).
   - Add the bare `host:port` refusal (single colon after optional `user@`, no `://` scheme, non-empty host part,
     all-ASCII-digit port suffix — leaving IPv6 literals such as `::1`, `2001:db8::1`, or bracketed addresses untouched
     — advising `ssh://user@host:2222` or an entry in `~/.ssh/config`) as a **separate check for newly entered
     destinations only**:
     - Add host (both its setup probe and `add_ssh_host`, letting the existing "already a host entry" duplicate check
       win over `host:port` so re-adding a saved `host:2222` still names that entry per
       `R-0JSSM`/`R-NDRWS`/`R-KT1WH`/`R-9W7KC`),
     - Host settings destination edit only when the destination actually changed (and its probe when changed),
     - `ensure_ssh_hosts` only for entries not yet registered, inside the existing `!already_registered` block (beside
       `check_host_value_length`, `alias_collision`, and `require_usable_remote_paths`, honoring `R-408VG` and
       `R-7W95T`), after the Tailscale destination check for a `tailscale` entry, so its refusal never suggests
       `ssh://`.
   - Keep saved destinations on the looser `require_usable_destination` rule: configuration export and import
     (`store/config_bundle.rs`), Set up again (`provisioning/service.rs`), Update, registering a probed existing host
     (`store.rs`), unchanged Host settings saves, and already-registered `ensure_ssh_hosts` entries (`R-408VG`,
     `R-YDKKK`, `R-XQSR9`, `R-CC2S1`).
   - Update SSH destination help text in Add host (`crates/gui/farhelm-gui/src/hosts/add.rs`) and Host settings
     (`crates/gui/farhelm-gui/src/hosts/settings.rs`) to explain how to specify a custom port (`ssh://user@host:2222` or
     a `Host` entry in SSH config). Say that a Tailscale host takes its port only from a `Host` entry in SSH config,
     because Tailscale mode refuses `ssh://` destinations (`R-8NGCK`).
   - Update `R-X2H20` (`crates/farhelm-helm/src/client/CONTRACT.md`) and `R-XQSR9` detail
     (`crates/farhelm-helm/src/store/CONTRACT.md`) in the same PR.

6. **Distinct SSH sign-in failure reasons and repeated-prompt notices (`refused-password-never-named.md`):**
   - Carry a closed, non-secret `sign_in_outcome: Option<SignInOutcome>` (`Rejected`, `Cancelled`, `Expired`,
     `#[serde(default)]`, in-memory only) on `ConnectionFailure` (`crates/farhelm-proto/src/ui_channel.rs`) rather than
     changing the unit `HostState::SignInNeeded` / `HostStateView::SignInNeeded` variants.
     `AttemptOutcome::SignInNeeded` already carries `ConnectionFailure` (`None` after helm restart, kept out of agent
     listings, preserved across `Retry` while `Connecting`, cleared on destination edit, and preserved on
     `OwnedElsewhere`), with no database migration and no answer ever stored or logged (`R-9AFPY`).
   - Decide `sign_in_outcome` ONLY from how the attempt ended (recording the case-by-case translation reasoning beside
     the translation per `R-R73TB`):
     - `Cancelled` and `Expired` come from `process.step` (`QUESTION_CANCELLED` / `QUESTION_EXPIRED`).
     - `Rejected` applies ONLY when the attempt ends with exit 255 and an authentication or permission-denied refusal
       after a password, key passphrase, or verification-code answer (never a host-key confirmation or a non-answer
       notice such as a security-key touch or Tailscale browser check) was sent.
     - Every other ending (such as a dropped connection after an answer, "no" to a host key, helper crash, or a
       post-restart wait) leaves `sign_in_outcome` as `None`. A repeated prompt alone NEVER sets `Rejected` (Farhelm
       sets `NumberOfPasswordPrompts=1` per hop, so a `ProxyJump` hop and target sharing an encrypted key produce two
       identical passphrase prompts even when the first passphrase was accepted).
   - Keep `"Sign-in needed"` as the host status (`R-K0SBY`, `R-9ZQ3Y`) while wording each known outcome distinctly in
     the attention row, Hosts details, and the unavailable session card — saying the sign-in was refused (never
     asserting which earlier answer was wrong, because a jump host may have accepted a password or a passphrase may have
     unlocked an unauthorized key), and keeping today's general wording when `sign_in_outcome` is `None`.
   - Add two `#[serde(default)]` non-secret flags on `SshQuestion` (`crates/farhelm-proto/src/ui_channel.rs`), both set
     by `InteractiveChild::run`:
     - `repeated_prompt: bool`: true when SSH repeats the exact same prompt after an answer within one attempt; show
       `"SSH is asking this again. Another server on the way may need the same answer, or the previous one may not have been accepted."`
       above the prompt in `SignInForm`.
     - `first_prompt: bool`: true on the first question of an attempt that takes an answer. Show
       `"The last sign-in was not accepted."` above the prompt ONLY when `first_prompt` is true, the question is for the
       host's saved address (`new_address` is `None`) and `SshConnectionPurpose::Sessions`, and that host's
       `connection_failure.sign_in_outcome` is `Some(SignInOutcome::Rejected)` (read from the host's view via
       `SshQuestion.target`). Never blame a specific earlier answer. Later prompts of the same attempt, setup questions
       (Add host, Update, Setup, Uninstall), and new-address checks (`R-17698`) never show this retry notice.
   - Update `R-K0SBY` and `R-D1FSJ` (`CONTRACT/hosts-connection.md`), `R-9ZQ3Y` (`CONTRACT/hosts-ui.md`), and add
     `R-K0SBY` to `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`'s `implements_rules` in the same PR.

7. **Stopped or missing remote Farhelm points to Update (`stopped-host-advice-omits-update.md`):**
   - Add `UnreachableCause::RemoteSupervisorStopped` (projected via a `farhelm_proto::http` constant beside
     `LOCAL_SUPERVISOR_NOT_RUNNING`).
   - Define panel-updatable cleanly from the `HostRow` available at dial time: `ProcessRoute::DirectSsh`,
     `row.kind.panel_updates()` is true (exhaustive dispatch per `R-48XTJ`), and `row.remote_farhelm` is `None` or an
     absolute path (matching `plan_for_row` in `provisioning/plan.rs`). Set `RemoteSupervisorStopped` ONLY behind the
     `R-18MN3` guard (`can_classify`, `startup.is_none()`, direct SSH route, exit code in `{75, 126, 127}`, and
     panel-updatable), so a shell startup file exiting 127 with output and container executions (`LocalPodman` /
     `NestedSsh`) are never misclassified. Decide the cause together with the text wherever `ssh_failure_detail`
     classifies the exit, including the attempt-deadline path (`timeout_detail` / `connection_timeout`), so the text and
     the cause never disagree.
   - In `ssh_failure_detail` (`last_error`), for those panel-updatable direct SSH entries on exits 75, 126, and 127,
     state ONLY what was found (Farhelm isn't running / could not be executed / could not be found) with no start
     command and no Update sentence (matching `LocalSupervisorNotRunning` / `R-QG53M`, avoiding duplicate advice in
     Hosts, and keeping `Connecting` wording ordinary under `R-08DR0`). Keep `remote_supervisor_remedy` ONLY on exit 75
     for non-updatable direct SSH entries (never for exits 126 or 127, and leave container arms unchanged). On a remote
     Mac with the desktop app (which cannot be detected from an exit status), pointing to Update lets Update's own probe
     refuse and direct the user to the desktop app without offering any manual-start workaround (`R-5SQ6A`, `R-CAMDZ`).
   - Across the GUI and refusals, once the host settles to `Unreachable` with `RemoteSupervisorStopped`:
     - Hosts reads **`Farhelm not running`** with `Tone::Attention` (matching a stopped environment host per `R-X5SGW`,
       keeping the avatar dimmed, no Update badge or Update row per `R-CCWQD`/`R-X9NQB`/`R-KNYCP`/`R-4NQ49`, and no
       amber edge per `R-XJVWX`), its evidence line shows `last_error` (what failed), and `phase::remedy` gives the
       `"Choose Update from this host's menu to start it."` advice without duplicating that sentence in `last_error`.
       Hosts leaves this advice out while a setup, Update, or uninstall is running on the host, because the menu offers
       no Update then. The session card keeps it.
     - The attention list (`session_list/attention.rs::problem()`) gives the row cause and advice in one phrase —
       `"Farhelm not running — choose Update from this host's menu in Hosts"` — with confirmed absence keeping
       precedence (`R-ER9V6`), and `identity_line` wraps it as it wraps the missing-machine advice (no amber edge per
       `R-XJVWX`, and `Connecting` alone still gets no row per `R-9Z36J`).
     - `session_list/status.rs::cause()` returns a non-waiting cause that does not start with `"Farhelm"` (because
       `Notice::heading` lowercases the first letter — e.g., `"Host isn't running Farhelm"`), so session rows and the
       unavailable card heading never say `"Waiting for supervisor"`.
     - The unavailable session card (`session_pane/unavailable.rs`) explains that Farhelm isn't running on that host and
       to choose **Update** from its menu in **Hosts**, without a spinner (`Indicator::Missing`) or reconnect promise,
       and without adding a direct Update button on the card. This advice is determined by whether Update accepts the
       entry (`R-NH767`), so it stays while an Update or another request for that host is under way. Background probes
       continue (`R-HJNNB`), `Connecting` keeps ordinary wording, and confirmed absence (`R-ER9V6`) and
       higher-precedence states stay first.
     - `sessions::refusal_text` updates its `Unreachable` arm so refusals for a `RemoteSupervisorStopped` host say
       Farhelm isn't running and point to **Update** in its menu in **Hosts** rather than telling the user to wait.
     - Broaden `Update::description` and `Update::help` (`crates/gui/farhelm-gui/src/hosts/offers.rs`) so Update covers
       starting or reinstalling Farhelm on a stopped/missing host as well as installing a newer version, keeping the two
       strings distinct (`R-95RYK`, `R-4J7VJ`).
   - Update `R-NH767` (`crates/farhelm-helm/src/manager/CONTRACT.md` +
     `spec-lore/crates/farhelm-helm/src/manager/HISTORY.md`), `R-V5KSH` (`crates/farhelm-helm/src/client/CONTRACT.md` +
     `spec-lore/crates/farhelm-helm/src/client/HISTORY.md`), `R-JPHQX` (`CONTRACT/hosts-ui.md` +
     `spec-lore/HISTORY.md`), and `R-08DR0` (`CONTRACT/session-view.md` + `spec-lore/HISTORY.md`), plus stale doc
     comments on `UnreachableCause`, `phase.rs::remedy` / `Tone`, `manager.rs::remote_supervisor_remedy`,
     `manager.rs:6222`, `manager.rs:10390-10391` (`an_old_host_without_a_running_supervisor_says_so`),
     `crates/farhelm/src/main.rs:3202-3205`, `hosts.rs:113`, `farhelm-proto/src/http.rs`
     (`LOCAL_SUPERVISOR_NOT_RUNNING`), and `session_pane/unavailable.rs:351`, and update
     `crates/farhelm/tests/e2e/host_connection.rs` plus unit and GUI tests.

8. **Effort bookkeeping, review-queue cleanup, and TODO cleanup:**
   - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its entry from
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
     - PR 1: `last-connection-error-buries-reason.md`, `ssh-errors-shown-as-escaped-strings.md`,
       `host-step-errors-shown-escaped.md`
     - PR 2: `offline-host-refusal-names-number.md`, `ssh-destination-form-omits-ports.md`
     - PR 3: `refused-password-never-named.md`
     - PR 4: `stopped-host-advice-omits-update.md`
   - In PR 4, remove `review_feedback_queue/update-offered-as-newer-version-always.md` and its
     `review_feedback_queue/INDEX.md` entry, or narrow both if the new Update wording leaves part of the report open
     (for example, the service restart is still not mentioned).
   - Remove this plan's `TODO.md` entry in the last code PR (PR 4).

## Decisions already made

- **Scope:** Keep changes focused on the seven verified findings above; drop out-of-scope polish (such as greying out
  Restart/Replace/Rename/Delete on offline hosts, excluded by `R-S63QS`, or adding a direct Update button on the
  unavailable session card, which is not asked for by the TODO and would duplicate Update's busy/launch-pending guards
  onto a second surface).
- **Product Council principles:** Follow `product-council/PRINCIPLES.md` — fix the cause rather than patching symptoms,
  avoid needless state or subtle interactions, keep short UI operations modal/non-overlapping, and rely on automated
  tests.
- **Execution mode:** No-workhorse mode (settled for Farhelm plans).
- **Per-PR review gate:** Option 1 — a single fresh-context reviewer on `opus` at `high` effort with the general review
  charter below (no swarm).
- **Effort brief & docs boundaries:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` untouched
  (do not edit `Status:`, direction, existing decisions, `## Review of ...`, or add new TODOs); reassess the effort in
  the delivery report. Do not edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"); add a factual pointer note
  under `website/docs-notes.d/` only if a subtle gotcha would otherwise be easy to miss from the diff and `CONTRACT/`
  (for example, `using/session-list.mdx`, `using/manage-hosts.mdx`, and `get-started/add-a-remote-host.mdx`).

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled triage decisions:** Address the seven verified `user-experience-tweaks` findings above in
  focused, clean PRs, following Product Council principles, no-workhorse mode, and the `opus` `high` per-PR review gate.
  Any answers settled in `## Decisions` are authoritative over planner defaults below.
- **Binding repository constraints:**
  - `CONTRACT/hosts-connection.md`: `R-H3RQE`, `R-FNM4N`, `R-SD8RV`, `R-9AFPY`, `R-REZPK`, `R-CVWH9`, `R-K0SBY`,
    `R-D1FSJ`, `R-Q2R2Z`, `R-JWFRY`, `R-NEN0F`, `R-HJNNB`, `R-8E43S`, `R-QPEP8`, `R-XTWEW`, `R-0JSSM`, `R-N4JZD`,
    `R-8NGCK`, `R-17698`
  - `CONTRACT/hosts-ui.md`: `R-NBDPZ`, `R-QSNZS`, `R-JPHQX`, `R-9ZQ3Y`, `R-CM77P`, `R-1JGF5`, `R-X5SGW`, `R-CF9KE`,
    `R-B6TC1`, `R-CCWQD`, `R-X9NQB`, `R-KNYCP`, `R-4NQ49`, `R-XJVWX`, `R-GE1TY`, `R-FAQTN`, `R-H9CKS`, `R-9Z36J`,
    `R-2CZJV`, `R-6KH77`, `R-M37S7`, `R-3YMM2`, `R-TSR6T`
  - `CONTRACT/hosts-provisioning.md`: `R-WXT75`, `R-V0PFN`, `R-R7GRE`, `R-67TBP`, `R-1JVBZ`, `R-39HEM`, `R-8R68W`,
    `R-NNKM3`, `R-6F85B`, `R-ZCG2R`, `R-ADE27`, `R-C8FF5`
  - `CONTRACT/hosts-supported-setup.md` & `CONTRACT/durability-and-upgrades.md`: `R-6CS4N`, `R-HNJRC`, `R-5SQ6A`,
    `R-CAMDZ`, `R-PQN2N`, `R-5TGQN`, `R-N565P`, `R-CC2S1`, `R-7H7DZ`
  - `CONTRACT/session-view.md`, `CONTRACT/session-list.md`, & `CONTRACT/session-status-row.md`: `R-08DR0`, `R-5Z5D9`,
    `R-S63QS`, `R-58N4A`, `R-WHJ9X`, `R-48MNQ`, `R-RVVD7`, `R-MYHGM`, `R-AW509`, `R-XV0HA`
  - `CONTRACT/security.md`, `CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/keyboard-focus.md`,
    `CONTRACT/settings-and-preferences.md`, & `CONTRACT/global.md`: `R-07RYQ`, `R-GTD84`, `R-4J7VJ`, `R-2A0B1`,
    `R-AMC9A`, `R-1V053`, `R-S0XCJ`, `R-R6TZG`, `R-5YFKT`, `R-0GZCQ`, `R-AXJCJ`, `R-KJ5VF`, `R-9TEP1`, `R-D81RN`,
    `R-CZJE4`, `R-BN9KY`, `R-EF0DR`
  - `CONTRACT/agent-cli-core.md` & `crates/SHARED/agent-relay.md`: `R-K5YDV`, `R-6DFVM`
  - `crates/farhelm-proto/CONTRACT.md` & `crates/farhelm-proto/src/gui_api/CONTRACT.md`: `R-5MTN3`, `R-GHG95`,
    `R-BHMV9`, `R-62WE3`, `R-ER9V6`
  - `crates/farhelm/CONTRACT.md` & `crates/farhelm/src/agent/CONTRACT.md`: `R-H2BKR`, `R-XWR3K`, `R-W3J69`, `R-WH3TY`,
    `R-GAA80`
  - `crates/farhelm-helm/INTERNALS.md`: `R-VZZNA`
  - `crates/farhelm-helm/src/client/CONTRACT.md` & `INTERNALS.md`: `R-GZX6D`, `R-SGMFC`, `R-PY2WX`, `R-S0XTZ`,
    `R-D97SY`, `R-V5KSH`, `R-18MN3`, `R-WAPH7`, `R-9T0QR`, `R-6E396`, `R-X2H20`, `R-MX1T3`, `R-CGPVE`, `R-J37MS`,
    `R-9242Z`
  - `crates/farhelm-helm/src/manager/CONTRACT.md` & `INTERNALS.md`: `R-NH767`, `R-SKZ9H`, `R-ZE16Y`, `R-7W95T`,
    `R-408VG`, `R-FP9RZ`, `R-PBV73`, `R-DRFP1`, `R-SRMYE`, `R-AGKEP`, `R-H7FQC`, `R-542A7`, `R-Y54PP`, `R-QG53M`
  - `crates/farhelm-helm/src/store/CONTRACT.md`: `R-YDKKK`, `R-XQSR9`, `R-YQD2C`
  - `crates/farhelm-helm/src/provisioning/CONTRACT.md`: `R-7WGKD`, `R-0AYHN`, `R-C4QBW`, `R-WP8W5`, `R-SWJ9D`,
    `R-NDRWS`, `R-KT1WH`, `R-9W7KC`
  - `crates/farhelm-helm/src/environment/CONTRACT.md` & `INTERNALS.md`: `R-C2J4H`, `R-H9ZJQ`, `R-0GR9Q`, `R-EH3SH`,
    `R-Q0BDK`
  - `crates/farhelm-helm/src/sessions/CONTRACT.md` & `crates/farhelm-helm/src/agent_requests/CONTRACT.md`: `R-85V5V`,
    `R-RQXKQ`, `R-1QASV`
  - `crates/gui/farhelm-gui/src/components/CONTRACT.md`: `R-V21EK`, `R-N9C6S`, `R-7KPFS`, `R-BHA03`, `R-95RYK`
  - `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` & `INTERNALS.md`: `R-D7K2G`, `R-PJQMQ`, `R-9XYC5`, `R-G409B`,
    `R-VJ0D4`, `R-EZSBF`
  - `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`: `R-DKCFE`, `R-VBSGD`, `R-EQYJ5`, `R-936S3`, `R-1WSEW`
  - `INTERNALS.md`: `R-48XTJ`, `R-R73TB`, `R-RJVZX`, `R-F64VS`
  - `.agents/spec-compliance-review.md`, "Short UI operations"
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation"
  - `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`
- **Planner-proposed implementation choices:** Four-PR slicing, shared display-escaping and multi-line `HostSentence`
  helpers, placing `sign_in_outcome` on `ConnectionFailure` and `repeated_prompt`/`first_prompt` on `SshQuestion`, and
  exact phrasing (subject to the holistic user-facing text review at step 11).

### Existing mechanisms to reuse or generalize

- **Control-character escaping:** Leave `peer_text` / `peer_text_capped` untouched. Move
  `environment/podman_probe.rs::escaped_lines` where both callers can reach it, and add one bounded, truncation-marked
  unquoted display escaper using `farhelm_proto::text::can_be_spelled_out` (with a multiline-preserving variant that
  keeps `\n` and folds `\r\n`). Use the single-line variant in `manager.rs::failure` (since `last_error` is logged and
  drawn as one value) and `BackendFailure::render_diagnostic`, and the multiline-preserving variant in
  `BackendFailure::rendered_for_app` (keeping the startup stdout excerpt single-line quoted per `R-7WGKD`), alongside
  `CommandFailure::reason`/`with_cause`.
- **Multi-line GUI host text:** Reuse the `CheckoutField::comparison_line` (`settings/checkout_field.rs:650`) pattern —
  split on `\n` and fold into one `HostSentence` with `.text("\n")` between `HostText::from_host(part)` pieces — for
  `phase::failure_line` (fixing Hosts display and Copy together), `hosts/progress.rs`, `hosts/progress/card.rs`,
  `session_pane/unavailable.rs` (`connection_failure.sign_in`), and preflight failure renders.
- **Host display name & refusals:** Replace `HostStatus.provider` with `kind: HostKind` and carry `name` computed from
  `aggregate::host_display_name` on the same snapshot so `sessions::refusal_text` needs no extra `helm.db` read and uses
  `manager.status(twin)` directly for duplicate twins. Reuse `crate::environment::stopped_refusal` / `suspended_refusal`
  (`R-48XTJ`).
- **Destination validation:** Keep `require_usable_destination` / `destination_is_usable` (`store.rs`) as the single
  gate for storable destinations (with specific messages per invalid case), and add the `host:port` check separately
  only for newly entered destinations (Add host, changed Host settings, and `!already_registered` entries in
  `ensure_ssh_hosts`).
- **Sign-in outcome & prompt flags:** Add `sign_in_outcome: Option<SignInOutcome>` (`#[serde(default)]`) to the existing
  `ConnectionFailure` struct (`farhelm_proto::ui_channel`) rather than changing `HostState::SignInNeeded` /
  `HostStateView::SignInNeeded`, and add `repeated_prompt: bool` and `first_prompt: bool` (`#[serde(default)]`) on
  `SshQuestion`.
- **Unreachable cause typing:** Extend the existing `UnreachableCause` enum (`manager.rs`) and its `farhelm_proto::http`
  string constants (beside `LOCAL_SUPERVISOR_NOT_RUNNING`) so stopped/missing remote Farhelm flows through
  `HostStateView::Unreachable { cause, last_error }`, `phase::remedy`, `phase::tone`, `attention.rs::problem`,
  `Indicator::Missing`, `session_list/status.rs::cause()`, and `sessions::refusal_text`.

### PR slicing (4 PRs)

1. **PR 1 (`plan/host-ssh-error-clarity/01-readable-connection-and-step-errors`) — Connection and step error
   readability**
   - `crates/farhelm-helm/src/environment/podman_probe.rs`, `crates/farhelm-helm/src/manager.rs`,
     `crates/farhelm-helm/src/diagnostic.rs`: leave `peer_text` / `peer_text_capped` untouched; move `escaped_lines` to
     a shared location (checking `spec-for check` if a new source file is created) and add bounded unquoted single-line
     and multiline display escapers (escaping at least `farhelm_proto::text::can_be_spelled_out`, leaving ordinary
     quotes and backslashes alone). Use the single-line variant in `manager.rs::failure` (so `last_error` stays
     single-line when logged or drawn in `phase::evidence` / `sessions::refusal_text`, and add a unit test that
     `last_error` built from multi-line input contains no line break), and use the unquoted display escaper in
     `CommandFailure::reason` / `with_cause` and `BackendFailure`. Strip one trailing `\r` ONLY when formatting display
     lines in `append_process_detail` and `CommandFailure::new` (leaving `transport.rs` and SSH log relay unchanged per
     `R-H3RQE`). Keep `excerpt` and `append_process_detail` quoting SSH's own stderr lines explicitly. Deduplicate root
     cause in `ssh_failure_detail` while keeping the leading root first. Update `remote_supervisor_remedy`'s exactness
     guard to test unchanged output under the new display escaper, and keep
     `start_remedy_is_exact_after_the_final_escaping_or_descriptive` asserting an exact pasteable command.
   - `crates/farhelm-helm/src/diagnostic.rs`, `crates/farhelm-helm/src/manager.rs`,
     `crates/farhelm-helm/src/provisioning/setup_sign_in.rs`, `crates/farhelm-helm/src/connection_failure.json`: order
     `CommandFailure::detail` with reason/stderr first on its own line, followed by step + SSH started + exit status,
     then bounded `Command: ...` (keeping each command's exit status with its own step in `and_then_command`, and
     updating callers outside `diagnostic.rs` that append reasons after `command.detail()` plus `failure_summary`).
     Recompute `invocations` byte ranges accurately so `into_sign_in_view` strips invocations cleanly (`R-SD8RV`).
     Update `setup_sign_in.rs::gui_reason` so parenthetical formatting and `starts_with` stay clean with the new
     `sign_in` text. Update `connection_failure.json` and stale doc comments (`with_inline`, `failure_summary`).
   - `crates/farhelm-helm/src/provisioning/backend.rs`: use the single-line unquoted display escaper in
     `BackendFailure::rendered` / `render_diagnostic` (no Debug outer quotes) and preserve `\n` line breaks in
     `rendered_for_app` for stderr and Farhelm's own detail ONLY while keeping the startup stdout excerpt a single,
     quoted, fully escaped line (`R-7WGKD`).
   - `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, `crates/gui/farhelm-gui/src/hosts.rs`,
     `crates/gui/farhelm-gui/src/hosts/progress.rs`, `crates/gui/farhelm-gui/src/hosts/progress/card.rs`,
     `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` (plus preflight failure renders in `hosts/add.rs` /
     `hosts/settings.rs` as applicable): add a small helper joining `\n`-split pieces into one `HostSentence` with
     `.text("\n")` between `HostText::from_host(part)` pieces; apply it in `phase::failure_line` (fixing Hosts display
     and Copy together), `hosts/progress.rs`, `hosts/progress/card.rs` (keeping whole-line tail previews per
     `R-CM77P`/`R-1JGF5`), and `unavailable.rs` (`connection_failure.sign_in`). Add tests for multi-line card display,
     multi-line hover-card preview, and aliased destination stripping on the card.
   - `crates/gui/farhelm-gui/src/goldens/hosts.rs`: replace synthetic clean fixture strings with realistic helm output;
     refresh any affected GUI test goldens (`scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish`
     per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report").
   - Remove
     `efforts/user-experience-tweaks/{last-connection-error-buries-reason,ssh-errors-shown-as-escaped-strings,host-step-errors-shown-escaped}.md`
     and their `INDEX.md` entries. Add changelog fragment.

2. **PR 2 (`plan/host-ssh-error-clarity/02-clear-host-refusals-and-ssh-destinations`) — Offline-host refusals and SSH
   destination guidance**
   - `crates/farhelm-helm/src/manager.rs`, `crates/farhelm-helm/src/environment/auto_suspend.rs`,
     `crates/farhelm-helm/src/sessions.rs`, `crates/farhelm-helm/src/sessions_tests.rs`,
     `crates/farhelm-helm/src/agent_requests.rs`, `crates/farhelm-proto/src/lib.rs`: replace `HostStatus.provider` with
     `kind: HostKind` (updating `environment/auto_suspend.rs` and `sessions_tests.rs` to use
     `kind.environment_provider()`), carry `name` from `aggregate::host_display_name` on the snapshot, use
     `manager.status(twin)` for duplicate twins, and rewrite `refusal_text` with full plain-English sentences per state
     naming the host and plain state, keeping `"nothing was queued"` (`R-85V5V`, `R-5Z5D9`) and version-skew details
     (`R-SRMYE`), avoiding destination advice on non-SSH hosts (`R-NEN0F`, `R-DRFP1`), and naming a duplicate twin (or
     `"another entry"`) while pointing to **Hosts** without advising which entry to remove (`R-JWFRY`). Update stale doc
     comments on `refusal_text` and `AgentHost::state`. Add unit tests covering no numeric `host <n>`, no internal phase
     label, and sandbox duplicate twins.
   - `crates/farhelm-helm/src/store.rs`, `crates/farhelm-helm/src/store/config_bundle.rs`,
     `crates/farhelm-helm/src/ensure.rs`, `crates/farhelm-helm/src/provisioning/service.rs`,
     `crates/farhelm-helm/src/provisioning/http.rs`, `crates/farhelm-helm/src/hosts.rs`: keep `destination_is_usable` /
     `require_usable_destination` accepting the same destinations as today with distinct plain-English messages and
     examples for empty, leading `-`, NUL, and `podman:` (keeping `"entry {index}"` naming in `ensure_ssh_hosts` and
     fixed non-echoing refusals in `config_bundle.rs`); add the bare `host:port` (excluding IPv6) refusal separately
     ONLY on newly entered destinations (Add host probe + add — letting duplicate checks win over `host:port` so
     re-adding a saved `host:2222` still names the existing entry — changed Host settings destination probe + save, and
     `!already_registered` entries in `ensure_ssh_hosts`, after the Tailscale destination check for a `tailscale` entry
     so its refusal never suggests `ssh://`). Test that a saved `host:2222` row still exports, imports, can be set up
     again, survives an unchanged destination save, and survives an `ensure_ssh_hosts` restart, while new `host:2222`
     entries are refused in all three new-entry paths, and a new Tailscale ensure-hosts entry written as `host:2222`
     gets the Tailscale refusal.
   - `crates/gui/farhelm-gui/src/hosts/add.rs` & `crates/gui/farhelm-gui/src/hosts/settings.rs`: add port guidance
     (`ssh://user@host:2222` or an SSH config `Host` entry) to SSH destination help text, and say that a Tailscale host
     takes its port only from a `Host` entry in SSH config, because Tailscale mode refuses `ssh://` destinations
     (`R-8NGCK`).
   - Spec updates in the same PR: update `R-X2H20` (`crates/farhelm-helm/src/client/CONTRACT.md`, heading, summary, and
     detail) and `R-XQSR9` detail (`crates/farhelm-helm/src/store/CONTRACT.md`).
   - Remove `efforts/user-experience-tweaks/{offline-host-refusal-names-number,ssh-destination-form-omits-ports}.md` and
     their `INDEX.md` entries. Add changelog fragment.

3. **PR 3 (`plan/host-ssh-error-clarity/03-sign-in-outcomes-and-retry-notices`) — SSH sign-in outcomes and
   repeated-prompt notices**
   - `crates/farhelm-proto/src/ui_channel.rs`, `crates/farhelm-helm/src/ssh_sign_in.rs`,
     `crates/farhelm-helm/src/manager.rs`, `crates/farhelm-helm/src/diagnostic.rs`: add
     `sign_in_outcome: Option<SignInOutcome>` (`Rejected`, `Cancelled`, `Expired`, `#[serde(default)]`) on
     `ConnectionFailure` and `repeated_prompt: bool` plus `first_prompt: bool` (`#[serde(default)]`) on `SshQuestion`
     (never storing or logging answers per `R-9AFPY`). Decide `sign_in_outcome` only from how the attempt ended:
     `Cancelled` and `Expired` from `process.step`; `Rejected` only when the attempt ends with exit 255 and an
     authentication or permission-denied refusal after a password, passphrase, or verification-code answer was sent
     (recording the case-by-case translation reasoning per `R-R73TB`); every other ending is `None`. A repeated prompt
     alone never sets `Rejected`. Set `first_prompt` in `InteractiveChild::run` on the first question of an attempt that
     takes an answer, and `repeated_prompt` when SSH repeats the exact same prompt after an answer within one attempt.
     Add tests verifying: two hops asking the identical passphrase prompt after an accepted answer produce the repeat
     notice and never `Rejected`; a repeat followed by Cancel, expiry, or a dropped connection produces `Cancelled`,
     `Expired`, and `None`; and a dropped connection after an answer, "no" to a host key, and a non-answer notice never
     produce `Rejected`.
   - `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, `crates/gui/farhelm-gui/src/session_list/attention.rs`,
     `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`, `crates/gui/farhelm-gui/src/sign_in.rs`,
     `crates/gui/farhelm-gui/src/sign_in_form.rs`: keep `"Sign-in needed"` status (`R-K0SBY`, `R-9ZQ3Y`) while wording
     `Rejected`, `Cancelled`, and `Expired` distinctly in Hosts details, attention rows, and the unavailable session
     card — saying the sign-in was refused without asserting which answer was wrong (and keeping general wording when
     `sign_in_outcome` is `None`). In `SignInForm`, display
     `"SSH is asking this again. Another server on the way may need the same answer, or the previous one may not have been accepted."`
     above a repeated prompt (`SshQuestion.repeated_prompt`), and display `"The last sign-in was not accepted."` ONLY
     when `SshQuestion.first_prompt` is true, `purpose == SshConnectionPurpose::Sessions`, `new_address` is `None`, and
     that host's `connection_failure.sign_in_outcome` is `Some(SignInOutcome::Rejected)` (read via
     `SshQuestion.target`). Add GUI tests for a two-prompt retry after a refusal (passphrase then verification code —
     retry notice on first prompt only), a new-address check, and setup/Add-host questions (no retry notice). Update
     stale `SignInNeeded` evidence comment in `phase.rs`.
   - Spec & manifest updates in the same PR: update `R-K0SBY` and `R-D1FSJ` (`CONTRACT/hosts-connection.md`), update
     `R-9ZQ3Y` (`CONTRACT/hosts-ui.md`), and add `R-K0SBY` to `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`'s
     `implements_rules`.
   - Remove `efforts/user-experience-tweaks/refused-password-never-named.md` and its `INDEX.md` entry. Add changelog
     fragment.

4. **PR 4 (`plan/host-ssh-error-clarity/04-stopped-host-update-advice`) — Stopped or missing remote Farhelm points to
   Update**
   - ``crates/farhelm-proto/src/http.rs``, ``crates/farhelm-helm/src/manager.rs``, ``crates/farhelm-helm/src/hosts.rs``,
     ``crates/farhelm-helm/src/sessions.rs``, ``crates/farhelm/src/main.rs``: add
     ``UnreachableCause::RemoteSupervisorStopped`` (projected via a ``farhelm_proto::http`` constant beside
     ``LOCAL_SUPERVISOR_NOT_RUNNING``) ONLY when ``ProcessRoute::DirectSsh``, ``can_classify``, ``startup.is_none()``,
     code is 75, 126, or 127 (``R-18MN3``), ``row.kind.panel_updates()`` is true (``R-48XTJ``), and
     ``row.remote_farhelm`` is ``None`` or an absolute path. Decide the cause together with the text wherever
     ``ssh_failure_detail`` classifies the exit, including the attempt-deadline path (``timeout_detail`` /
     ``connection_timeout``), so the text and the cause never disagree; update
     ``a_deadline_during_settlement_preserves_the_protocol_error`` to expect ``RemoteSupervisorStopped`` and no start
     command for an entry Update accepts, and ``TransportFailure`` when a protocol error explains the failure. In
     ``ssh_failure_detail`` (``last_error``), for panel-updatable direct SSH entries, state ONLY what was found (not
     running, could not be executed, could not be found) with no start command and no Update sentence; keep
     ``remote_supervisor_remedy`` on exit 75 ONLY for non-updatable direct SSH entries (never for 126/127, and keep
     container arms unchanged). Update ``sessions::refusal_text``'s ``Unreachable`` arm so ``RemoteSupervisorStopped``
     refusals say Farhelm isn't running and point to **Update** in its menu in **Hosts**. Update stale doc comments on
     ``UnreachableCause``, ``remote_supervisor_remedy``, ``manager.rs:6222``
     (``"and (when exact on a non-updatable entry) the start command"``), ``manager.rs:10390-10391`` on
     ``an_old_host_without_a_running_supervisor_says_so``
     (``"Why: its helper refuses the option before it looks for the supervisor, so only the second dial can find that out, and without it the user would not learn that Farhelm is stopped there."``),
     ``crates/farhelm/src/main.rs:3202-3205`` (replacing the clause after ``"running \``internal stdio\` by
     hand;"``with``"what a remote host's row shows for exit 75 is the helm's own text
     (R-NH767)."``), ``hosts.rs:113`` (``"only on the ones
     above"``), and ``farhelm-proto/src/http.rs`` (``LOCAL_SUPERVISOR_NOT_RUNNING`).
   - `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, `crates/gui/farhelm-gui/src/hosts.rs`,
     `crates/gui/farhelm-gui/src/hosts/offers.rs`, `crates/gui/farhelm-gui/src/session_list/attention.rs`,
     `crates/gui/farhelm-gui/src/session_list/status.rs`, `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`:
     - Hosts surfaces **`Farhelm not running`** with `Tone::Attention` (`R-X5SGW`), evidence from `last_error`, and
       `phase::remedy` pointing to **Update** from this host's menu (no Update badge, Update row, or amber edge). Hosts
       leaves this advice out while a setup, Update, or uninstall is running on the host, because the menu offers no
       Update then. The session card keeps it.
     - In `session_list/attention.rs`, when the host's cause is `RemoteSupervisorStopped`, `problem()` gives the row
       cause and advice in one phrase: `"Farhelm not running — choose Update from this host's menu in Hosts"` (with
       confirmed absence keeping precedence), and `identity_line` wraps it as it wraps the missing-machine advice.
     - Update `session_list/status.rs::cause()` (and its row/summary/compact tests) so `RemoteSupervisorStopped` never
       says `"Waiting for supervisor"` and does not start with `"Farhelm"` (e.g., `"Host isn't running Farhelm"`).
     - Update the unavailable session card (`unavailable.rs`) to explain that Farhelm isn't running and to choose
       **Update** from its menu in **Hosts**, with `Indicator::Missing` (no spinner, no reconnect promise, no direct
       Update button), keeping that advice while an Update or another request for that host is under way. Update the
       stale comment at `unavailable.rs:351` (adding the remote stopped/missing host and noting that its probes continue
       per `R-HJNNB`, so "no attempts to wait for" does not cover it).
     - Broaden `Update::description` and `Update::help` (`offers.rs`, keeping them distinct per `R-95RYK`/`R-4J7VJ`) to
       cover starting or reinstalling Farhelm on a stopped/missing host. Update stale doc comments on `phase.rs::remedy`
       and `Tone`.
   - Spec & history updates in the same PR: update `R-NH767` (`crates/farhelm-helm/src/manager/CONTRACT.md` +
     `spec-lore/crates/farhelm-helm/src/manager/HISTORY.md`, adding the new cause test to `enforced_by`), `R-V5KSH`
     (`crates/farhelm-helm/src/client/CONTRACT.md` + `spec-lore/crates/farhelm-helm/src/client/HISTORY.md`), `R-JPHQX`
     (`CONTRACT/hosts-ui.md` + `spec-lore/HISTORY.md`, adding the new attention test to `enforced_by`), and `R-08DR0`
     (`CONTRACT/session-view.md` + `spec-lore/HISTORY.md`, adding the new card test to `enforced_by`).
   - Tests: add GUI and helm tests covering:
     - `RemoteSupervisorStopped` across session row, card heading, card explanation, attention row (words + wrapping in
       narrow sidebar + confirmed-absence precedence + no amber edge + no row for Connecting alone), and Hosts row
       verifying none says `"waiting"`, `"retrying"`, or `"keeps trying"`;
     - An open Hosts row for a `RemoteSupervisorStopped` host shows the Update advice when idle and not while a first
       setup is running;
     - Card keeping the Update advice while an Update runs, and the Connecting card plus `last_error` never containing
       the Update advice;
     - `Tone::Attention`, unmarked shell exit 127 with output (`R-18MN3`), container exit 75 not classified as
       `RemoteSupervisorStopped`, and updated `crates/farhelm/tests/e2e/host_connection.rs`.
   - Remove `efforts/user-experience-tweaks/stopped-host-advice-omits-update.md`, its `INDEX.md` entry, and this plan's
     `TODO.md` entry. Remove `review_feedback_queue/update-offered-as-newer-version-always.md` and its
     `review_feedback_queue/INDEX.md` entry, or narrow both if the new wording leaves part of the report open (for
     example, the service restart is still not mentioned). Add changelog fragment.

### Validation approach

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/test-authoring.md`, and the applicable
entries in `.agents/validation.md` (running slow builds/tests on boats or the SSH test worker when slot settings assign
them, and recording local/worker runtime test runs through `python3 scripts/record-test-run.py`). Run targeted unit and
GUI tests per PR (`farhelm-proto`, `farhelm-helm`, `farhelm-gui`, plus `crates/farhelm/tests/e2e/host_connection.rs` for
PR 4), GUI golden checks if rendered golden scenes change, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, `python3 releasing/check-changelog.py format`,
`python -B scripts/check-test-sleeps.py` (when changing Rust tests), and `dprint check` on changed Markdown/JSON files.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new database migration,
changing the helm–supervisor wire protocol, introducing a new parser or persistence layer, duplicating an existing
mechanism, or generalizing a mechanism beyond the callers this plan has), run one fresh-context review at your own model
and effort with the following charter verbatim. Supply the original request, settled decisions, this outline, your
current diff, and the proposed departure (what changed, why it is necessary, and which simpler alternative was ruled
out). Name a private findings file in your scratch directory.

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

Repeated corrective reviews of the same component also require reassessing its necessity before another repair round. A
close reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within
agreed scope: decide it after the reassessment and log it as `DECISION`. If a sub-agent discovers an unapproved new
mechanism mid-unit, leave that part unimplemented and report the dependency at its report-back checkpoint instead of
building it.

## Resume protocol

Right after the checkout check, invoke the `agent-resumeable` skill with the working log at `log.md` in the directory
printed by `cargo xtask records path plan/host-ssh-error-clarity` (never beside the checkout; see
`plans/.agents/outside-files.md`, "Files outside the repository"). If `log.md` already exists, read it in full and
resume where the previous session left off — cross-checking the log against VCS state and open
`plan/host-ssh-error-clarity/*` PRs on GitHub — rather than starting over. If it does not exist, treat this as a fresh
start.

## Execution mode

This plan runs in **no-workhorse mode**:

- Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  somehow active when this run starts, stop it immediately; this goal file is the explicit instruction to run without
  it.
- Do not send any unit of your own decomposition to a weaker model or lower reasoning effort than your own.
- Sub-agents at your own model and effort are allowed and worth considering when independent investigations or parallel
  work will finish sooner without costing quality; concurrent writers that might conflict may use separate worktrees or
  `jj` workspaces whose results you integrate back, while you retain sole ownership of the `jjstack` stack and every PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and delivery reports, whole-stack spec-compliance review, and the final holistic user-facing text review on
  `gemini-4-neon` at `high` effort via Antigravity), plus the per-PR review gate demanded below, are exempt from the
  no-delegation constraint and keep their demanded models and efforts. Launch any sub-agent whose demanded model is
  unavailable natively through `$scode-harness-shellout`.

## PR discipline

- Build a linear stack of reviewable draft PRs using the `jjstack` skill, with bookmarks
  `plan/host-ssh-error-clarity/01-readable-connection-and-step-errors`,
  `plan/host-ssh-error-clarity/02-clear-host-refusals-and-ssh-destinations`,
  `plan/host-ssh-error-clarity/03-sign-in-outcomes-and-retry-notices`, and
  `plan/host-ssh-error-clarity/04-stopped-host-update-advice`.
- Base the stack on `main@origin` at step 6 (or on this plan's own open `plan/host-ssh-error-clarity/*` PRs when
  resuming, never on another plan's PRs). Never rebase onto `main@origin` mid-stack or before delivery
  (`plans/.agents/executing.md`, steps 6, 8, and 11).
- PRs stay drafts: never mark a PR ready and never merge.
- Never edit anything under `plans/`.
- Restructure an earlier PR in this plan's stack rather than stacking a fixup PR on top when a defect belongs to that
  PR.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments" for every PR.

## Review gate

Before finishing each PR in the stack, delegate an independent fresh-context code review to a single reviewer running on
**`opus` at `high` effort** (as a native sub-agent when available at that model and effort, otherwise through
`$scode-harness-shellout` — do not hardcode CLI invocations here). Supply the executing checkout root, the PR's bookmark
or commit range, the goal's acceptance criteria and settled decisions, a private findings file path in your scratch
directory, and this complete charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named findings file, most
> severe first, with the file path, the quoted code, what is wrong, and the smallest fix. Edit no repository files and
> touch no VCS state.

Address every valid finding in its owning PR before moving on.

Do **not** run a spec-compliance review or user-facing text review per PR at step 8. Instead, once the whole stack is
built at step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11):

- Run the whole-stack **spec-compliance review** once over `<stack-base>..<stack-tip>` per
  `.agents/spec-compliance-review.md`.
- Run one holistic **user-facing text review** over `<stack-base>..<stack-tip>` per `.agents/user-facing-text-review.md`
  (`gemini-4-neon` at `high` effort via Antigravity), since this plan modifies user-visible in-app wording.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run:

- **Paths and thresholds:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at
  run time. Put the status file at `farhelm-plan-host-ssh-error-clarity-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the
  `plan/host-ssh-error-clarity` record directory, per `plans/.agents/outside-files.md`). Pass `--path` for: the
  executing checkout root (added at run time), the user's home directory, `/tmp`, the directory holding the status file,
  your session's scratch directory (added at run time), and any worktree or build directory created later on another
  filesystem (restart the sampler with it added). Use the 60-second interval and default alert levels (filesystem under
  5 GiB free — or under a quarter of its size for one smaller than 20 GiB — or under 10% free while also under 20 GiB;
  memory including any cgroup limit under 10% available while also under 4 GiB).
- **Verification:** Before starting the real monitors in each session, prove the delivery mechanism on new throwaway
  status files in your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers `ALERT`;
  killing a sampler via the `pid` in its status file reports an exit; and a sampler with `--stall-after 2`, watched by
  an observer armed first, delivers `STALE` within two intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one `Monitor` tool and
  `watchdog sample --status <file> --path <dir>...` under a second `Monitor` (both at the 30-minute maximum timeout),
  observer first, keeping both in step whenever either is restarted or re-armed, then run
  `watchdog check --status <file>`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` as two separate
  runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit 10,
  acknowledge it and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`, act on any
  alert in its `stdout.log`, and re-arm both.
- **Fallback:** If the harness has neither mechanism or verification fails, log that fact, run the sampler as a plain
  background process, and run `watchdog check --status <file>` before every new workload launch and at natural
  boundaries (never poll on a timer or lengthen the interval). Missing `deno` is a dead monitor: pause launches until it
  is installed.
- **Acting and lifecycle:** An `ALERT`/`WORSE` or failing `check` pauses new launches until owned worktrees/caches or
  offending delegates are cleaned up and `check` passes (or logs a blocker if nothing owned can free enough). A
  `STALE`/`ERROR` or monitor exit pauses launches until monitoring is restored and `check` passes (stopping any hung
  sampler first so two never write the status file). Record monitor handles, paths, and delivery mechanism in `log.md`;
  on resume, stop any still-fresh earlier sampler before starting yours and run `check` before the first launch. Stop
  owned monitors when the run finishes.

## Decision logging

Log major design decisions in the plan's working log (`log.md` in `plan/host-ssh-error-clarity`) as they happen, tagged
with `DECISION`, recording the alternatives considered and why the chosen option won.

## Unattended fallback

This plan runs unattended. Follow `plans/AGENTS.md`, "Unattended means no questions" and `plans/.agents/executing.md`,
"Executing one plan", step 10 (Blocking):

- Never ask the maintainer anything in conversation — not a direct question, not a harness question prompt, not an
  optional follow-up offer.
- Resolve routine implementation forks within the agreed scope and log them as `DECISION`.
- If a remaining step requires a maintainer decision (such as a material scope expansion, weakened guarantee, omitted
  required behavior, or an unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules
  that need the maintainer"), push all consistent work and block via `queue block` per step 10. Put non-blocking
  observations and possible follow-ups in the delivery report.

## Dependencies

None. (Independent of all currently queued plans; `held-click-consent-changes.md` touches only the Resume button in
`session_pane/unavailable.rs` and `uninstall-manual-advice.md` touches only `inspect_uninstall`/`HostPath` in
`provisioning/backend.rs`.)

## Done criterion

The goal is complete when:

1. All four draft PRs exist on GitHub as a clean linear stack rooted at the step-6 base and each has passed its `opus`
   `high` per-PR review gate.
2. All seven finding files under `efforts/user-experience-tweaks/` and their `efforts/user-experience-tweaks/INDEX.md`
   entries are removed in their respective PRs, `review_feedback_queue/update-offered-as-newer-version-always.md` (and
   its `INDEX.md` entry) is removed or narrowed in PR 4, and this plan's `TODO.md` entry is removed in the final code PR
   (PR 4).
3. Whole-stack spec-compliance review and holistic user-facing text review (step 11) pass, with any required spec,
   manifest, and golden updates folded into their owning PRs.
4. Any latest `## Decisions` entry on this plan is satisfied.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `CONTRACT/hosts-connection.md` `R-H3RQE`, `R-FNM4N`, `CONTRACT/hosts-ui.md` `R-NBDPZ`, `R-QSNZS`: Hosts and Copy keep
  every required failure field (failed step, whether SSH started, executable and arguments, exit status when available,
  and command stderr/stdout), bounded, truncation-marked, and control-escaped; Copy matches what Hosts displays (also
  when opened from the attention list and through retries); environment status results without command evidence say
  nothing about SSH; the existing SSH log relay stays unchanged.
- `CONTRACT/hosts-connection.md` `R-SD8RV`, `R-N4JZD`, `crates/farhelm-helm/src/manager/CONTRACT.md` `R-FP9RZ`,
  `R-PBV73`, `CONTRACT/hosts-ui.md` `R-3YMM2`, `crates/farhelm/src/agent/CONTRACT.md` `R-W3J69`, `R-WH3TY`, `R-GAA80`,
  `crates/farhelm-helm/INTERNALS.md` `R-VZZNA`: An alias replaces the SSH destination everywhere outside explicitly
  allowed surfaces; `ConnectionFailure::sign_in` continues stripping every invocation so the unavailable session card
  does not leak an aliased destination; refusals use the coherent snapshot display name (and exact resource name where
  an unaliased session-owned environment is identified), keeping agent-facing host names whole and selectable and agent
  host-add/edit checks unchanged.
- `CONTRACT/hosts-connection.md` `R-9AFPY`, `R-REZPK`, `R-CVWH9`, `R-Q2R2Z`, `R-17698`,
  `crates/farhelm-helm/src/client/INTERNALS.md` `R-9242Z`, `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-SWJ9D`:
  Sign-in answers are never stored, logged, or added to diagnostics; `SignInOutcome` and the prompt flags are in-memory
  closed values with no answer or SSH text; security-key and Tailscale browser-check notices never count as answers;
  post-question SSH stderr stays local-GUI/Copy only and never enters logs, persistent state, or agent replies; Add
  host, setup, and new-address sign-in checks stay distinct from retries of a saved address.
- `crates/farhelm-helm/src/client/CONTRACT.md` `R-MX1T3`, `R-CGPVE`, `crates/farhelm-helm/src/manager/CONTRACT.md`
  `R-SKZ9H`, `R-ZE16Y`, `crates/farhelm-helm/src/manager/INTERNALS.md` `R-Y54PP`,
  `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` `R-D7K2G`, `CONTRACT/keyboard-focus.md` `R-2A0B1`, `R-AMC9A`,
  `R-1V053`, `R-S0XCJ`: Sign-in waiting, two-minute deadlines, restart freeze survival, inert expired fields,
  single-question form lifetime, focus rules, and `Sign in` unavailability guards stay unchanged.
- `CONTRACT/security.md` `R-07RYQ`, `R-GTD84`, `CONTRACT/settings-and-preferences.md` `R-5YFKT`,
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-V21EK`, `R-N9C6S`, `R-7KPFS`, `R-BHA03`, `R-95RYK`,
  `CONTRACT/desktop-chrome-and-ui.md` `R-4J7VJ`, `CONTRACT/keyboard-focus.md` `R-R6TZG`, `CONTRACT/hosts-ui.md`
  `R-CM77P`, `R-1JGF5`: Every host-supplied string shown outside a terminal (including each line of multi-line
  connection, sign-in, and provisioning errors) is rendered via `HostText` inside `HostSentence` with invisible and
  direction-changing characters escaped and direction isolated; import refusals never repeat a stored value; hover cards
  preserve whole-line tail previews; new notice/outcome text reaches assistive technology; Update's description and help
  stay distinct.
- `crates/farhelm-helm/src/client/CONTRACT.md` `R-GZX6D`, `R-SGMFC`, `R-PY2WX`, `R-S0XTZ`, `R-D97SY`,
  `CONTRACT/hosts-connection.md` `R-XTWEW`, `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-7WGKD`,
  `crates/farhelm-helm/src/environment/INTERNALS.md` `R-Q0BDK`, `INTERNALS.md` `R-RJVZX`: Host-manager diagnostics
  remain bounded and escaped, logs and `last_error` remain single-line and quote-delimited where logged (keeping
  `peer_text` unchanged so invisible characters and field boundaries in session IDs/logs stay visible), startup stdout
  excerpts stay single-line quoted/escaped and out of logs/agent replies, stderr lines stay capped at 128 raw bytes
  before normalization, the 128-byte lead precedes the invocation, and moving `escaped_lines` changes no masking.
- `crates/farhelm-helm/src/client/CONTRACT.md` `R-18MN3`, `R-WAPH7`, `R-9T0QR`, `R-6E396`, `R-J37MS`,
  `crates/farhelm/CONTRACT.md` `R-H2BKR`, `R-XWR3K`: Exit 75, 126, and 127 classify as stopped/missing Farhelm only over
  direct SSH with the start marker seen or no output and no startup diagnosis; old-host retry still identifies a stopped
  supervisor; signals/absent exit codes never synthesize an exit status; the SSH option terminator remains the security
  boundary.
- `crates/farhelm-helm/src/store/CONTRACT.md` `R-YDKKK`, `R-YQD2C`, `CONTRACT/durability-and-upgrades.md` `R-CC2S1`,
  `crates/farhelm-helm/src/manager/CONTRACT.md` `R-408VG`, `R-7W95T`, `CONTRACT/hosts-connection.md` `R-0JSSM`,
  `R-8NGCK`, `crates/farhelm-helm/src/environment/CONTRACT.md` `R-EH3SH`,
  `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-NDRWS`, `R-KT1WH`, `R-9W7KC`,
  `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` `R-9XYC5`, `R-G409B`, `R-VJ0D4`: Already-stored `host:port` rows keep
  exporting, importing, running Setup/Update, saving unchanged settings, and surviving `ensure_ssh_hosts` startup;
  `--ensure-hosts` validation stays all-or-nothing, keeps Tailscale validation ahead of `host:port`, and names failing
  entries; `podman:` stays refused for SSH hosts; Tailscale hosts keep their node/DNS/IP destination rules; duplicate
  checks on Add keep their wording and order (preceding `host:port`); untouched Host settings fields write nothing.
- `crates/farhelm-helm/src/sessions/CONTRACT.md` `R-85V5V`, `R-RQXKQ`,
  `crates/farhelm-helm/src/agent_requests/CONTRACT.md` `R-1QASV`, `CONTRACT/session-view.md` `R-5Z5D9`, `R-S63QS`,
  `R-58N4A`, `R-WHJ9X`, `R-48MNQ`, `R-RVVD7`, `CONTRACT/session-list.md` `R-MYHGM`, `CONTRACT/session-status-row.md`
  `R-AW509`, `R-XV0HA`, `crates/farhelm-helm/src/manager/CONTRACT.md` `R-SRMYE`, `CONTRACT/durability-and-upgrades.md`
  `R-7H7DZ`, `CONTRACT/agent-cli-core.md` `R-K5YDV`, `crates/SHARED/agent-relay.md` `R-6DFVM`: Non-connected hosts
  refuse session operations uniformly with one sentence naming the host's state and nothing queued; `VersionSkew` keeps
  both protocol versions and remediation; only single-session Stop / Stop and suspend are disabled offline; terminals
  still reconnect automatically and focus rules hold; session rows keep a neutral cause mark without turning host
  unreachability into a session status; agent CLI escapes and caps refusals.
- `CONTRACT/hosts-connection.md` `R-NEN0F`, `R-JWFRY`, `R-8E43S`, `crates/farhelm-helm/src/manager/CONTRACT.md`
  `R-DRFP1`, `crates/farhelm-helm/src/manager/INTERNALS.md` `R-QG53M`, `crates/gui/farhelm-gui/src/hosts/CONTRACT.md`
  `R-PJQMQ`: Refusals fit the host's kind and never advise local or environment hosts to edit a destination; duplicate
  refusals never advise which entry to remove; the local host keeps its own cause and remedy with no manual start
  command.
- `CONTRACT/hosts-ui.md` `R-CCWQD`, `R-X9NQB`, `R-KNYCP`, `R-4NQ49`, `R-XJVWX`, `R-GE1TY`, `R-FAQTN`, `R-H9CKS`,
  `R-9Z36J`, `R-2CZJV`, `R-6KH77`, `R-M37S7`, `R-X5SGW`, `R-CF9KE`, `R-B6TC1`, `R-TSR6T`, `CONTRACT/global.md`
  `R-KJ5VF`, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` `R-DKCFE`, `R-VBSGD`, `R-EQYJ5`, `R-936S3`,
  `R-1WSEW`, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` `R-EZSBF`, `crates/farhelm-proto/src/gui_api/CONTRACT.md`
  `R-ER9V6`: A stopped remote host gets `Tone::Attention`, stays a problem row with **Details** (not an Update row, no
  Update badge, not counted in Update all / Always update, no amber edge or cue, no second Update button on the card),
  keeps `Connecting` unshown alone and live progress first, counts new words in row layout keys, keeps the local host
  non-updatable, and yields to confirmed absence of a sandbox or container.
- `CONTRACT/hosts-supported-setup.md` `R-6CS4N`, `R-HNJRC`, `R-5SQ6A`, `R-CAMDZ`, `R-PQN2N`, `R-5TGQN`,
  `CONTRACT/durability-and-upgrades.md` `R-N565P`, `CONTRACT/hosts-provisioning.md` `R-WXT75`, `R-V0PFN`, `R-R7GRE`,
  `R-67TBP`, `R-1JVBZ`, `R-39HEM`, `R-8R68W`, `R-NNKM3`, `R-6F85B`, `R-ZCG2R`, `R-ADE27`, `R-C8FF5`,
  `CONTRACT/hosts-connection.md` `R-HJNNB`, `R-QPEP8`, `crates/farhelm-helm/src/manager/CONTRACT.md` `R-AGKEP`,
  `R-H7FQC`, `crates/farhelm-helm/src/manager/INTERNALS.md` `R-542A7`,
  `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-C4QBW`, `R-0AYHN`, `R-WP8W5`: Background probing and retry
  cadence continue for stopped hosts; Update starts the supervisor after a remote Mac reboot; remote Macs with the
  desktop app continue refusing Update with no manual-start workaround; best-effort setups, failed-uninstall retry
  guidance, and Update/automatic-update behavior stay unchanged.
- `INTERNALS.md` `R-48XTJ`, `R-R73TB`, `R-F64VS`, `crates/farhelm-helm/src/environment/CONTRACT.md` `R-C2J4H`,
  `R-H9ZJQ`, `R-0GR9Q`, `CONTRACT/global.md` `R-0GZCQ`, `R-AXJCJ`, `R-9TEP1`, `R-D81RN`, `R-CZJE4`, `R-BN9KY`,
  `R-EF0DR`, `crates/farhelm-proto/CONTRACT.md` `R-5MTN3`, `R-GHG95`, `R-BHMV9`, `R-62WE3`: Exhaustive
  per-host-kind/per-provider dispatch only (`HostKind::panel_updates()`); case-by-case translation reasoning recorded
  beside `SignInOutcome::Rejected` (a repeated prompt alone does not count) and exit-status classification; actionable
  errors without requiring a command line; shared UI-channel types stay in `farhelm-proto` with no supervisor wire
  change.

### Must change

All nine rule edits below are routine feature-level updates directly covered by the kept findings (none qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer"). Carry each edit in its owning PR:

1. **`R-X2H20`** (`crates/farhelm-helm/src/client/CONTRACT.md`, PR 2):
   - **Current:** Summary: "The host registry refuses option-shaped destinations at registration with a clear error."
     Heading/detail: "### R-X2H20: Option-shaped destinations are refused at registration" / "The registry refuses
     option-shaped destinations when they are registered, so the user gets a clear error rather than a puzzling ssh
     failure."
   - **Planned:**
     - Summary: "The host registry never takes an SSH host destination that is empty, starts with `-`, contains a NUL
       byte or starts with `podman:`, whether typed, listed in an ensure-hosts file or imported. A newly entered one
       written as `host:port` is refused too, because SSH would read it as a host name. Refusals where a destination is
       entered say what to enter instead. Destinations saved earlier as `host:port` keep working (detail)."
     - Heading & detail: "### R-X2H20: Destinations the registry refuses" / "The registry refuses these destinations up
       front, so the user gets a clear error rather than a puzzling ssh failure. The `host:port` check applies to Add
       host, to a changed destination in Host settings and to a new ensure-hosts entry, and its refusal explains how to
       give a port. IPv6 addresses aren't mistaken for it. Earlier versions could save such a destination, so
       configuration export and import, unchanged saves, Set up again, Update and already-registered ensure-hosts
       entries don't apply that check. An import's refusal stays a fixed sentence that doesn't repeat the value
       (R-XQSR9)."
2. **`R-XQSR9`** (`crates/farhelm-helm/src/store/CONTRACT.md`, detail only, PR 2):
   - **Current (detail):** "Records are checked with the live write paths' validators ..."
   - **Planned (append to that sentence in detail):** "An SSH destination written as `host:port` loads too, because
     earlier versions could save one (R-X2H20)."
3. **`R-K0SBY`** (`CONTRACT/hosts-connection.md`, PR 3; also pin `R-K0SBY` in
   `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`'s `implements_rules`):
   - **Current:** "After a sign-in question is cancelled, expires after two minutes, or sign-in fails, the host waits
     for an explicit retry, even across a helm restart, ..."
   - **Planned (append to summary and detail):** "While a host reads **Sign-in needed** and the running helm knows that
     its last sign-in was refused, cancelled or expired, Hosts, the attention list and the unavailable session card say
     so. They say it was refused only when SSH reported an authentication refusal after a password, passphrase or code
     was sent. A repeated question alone is no such proof, and an authentication refusal does not establish which answer
     was wrong. After any other ending, or in a wait restored after a helm restart, their own words say only that
     sign-in is needed or did not finish. SSH's error text still shows where R-H3RQE requires it. The outcome is kept in
     memory only and never contains an answer or SSH text."
4. **`R-D1FSJ`** (`CONTRACT/hosts-connection.md`, PR 3):
   - **Current:** "The sign-in popover shows the purpose and the host's question with line breaks kept and control
     characters escaped. ..."
   - **Planned (append to summary and use as detail's first paragraph):** "When SSH asks the same question again within
     one attempt, a notice above it says so and says that another server on the way may need the same answer or the
     previous one may not have been accepted. When the user retries a host's saved address after its last sessions
     sign-in was refused (R-K0SBY), a notice above the first question that takes an answer says that the last sign-in
     was not accepted. Later questions of the same attempt, and setup questions (including Add host and new-address
     checks), don't show that retry notice."
5. **`R-9ZQ3Y`** (`CONTRACT/hosts-ui.md`, PR 3):
   - **Current (summary):** "…take precedence over the host's other status; with no question open, Sign in is
     unavailable…"
   - **Planned (summary + detail):** "…take precedence over the host's other status; **Sign-in needed** also states
     whether the last sign-in was refused, cancelled, or expired when the running helm knows which (R-K0SBY); with no
     question open, Sign in is unavailable…" (Add a detail paragraph stating that when this helm saw the last attempt
     end, the attention list, Hosts, and the unavailable session card state whether the sign-in was refused, the user
     cancelled, or the question expired — saying it was refused only as R-K0SBY allows, while dropped connections after
     an answer and post-restart waits keep the general wording.)
6. **`R-NH767`** (`crates/farhelm-helm/src/manager/CONTRACT.md` +
   `spec-lore/crates/farhelm-helm/src/manager/HISTORY.md`, PR 4):
   - **Current:** "For a remote host with no supervisor (`internal stdio` exits 75), the row shows the helm's own start
     command from the entry's program and state directory."
   - **Planned (heading + summary + detail + `enforced_by` + history):**
     - Heading: "### R-NH767: A remote host without a running Farhelm"
     - Summary: "When SSH reaches a remote host directly and finds Farhelm stopped or missing (`internal stdio` exits
       75, or its program exits 126 or 127, as R-18MN3 allows), the failure text says which. If Update accepts the entry
       (the panel can update that kind of host, and its program is unset or an absolute path), the text gives no
       command. Once the host reads Unreachable, Hosts, the attention list, the session card and refusals advise
       **Update** from the host's menu in Hosts. Hosts leaves that advice out while a setup, Update or uninstall is
       running on the host. For any other entry, exit 75 shows the helm's own start command from the entry's program and
       state directory (R-V5KSH), and exits 126 and 127 show none."
     - Detail: Keep the existing `internal stdio` sentence and add that the helm cannot tell from an exit status that a
       Mac has the desktop app, so such a Mac receives the same Update advice and Update then refuses and says to use
       the app (R-5SQ6A, R-CAMDZ); background probes continue so a supervisor started another way still connects by
       itself (R-HJNNB).
     - Add the new stopped-host cause test to `enforced_by`.
     - History: One-line entry noting Update replaced the start command because a hand-started supervisor occupies a
       terminal and blocks Uninstall, while Update starts the installed service.
7. **`R-V5KSH`** (`crates/farhelm-helm/src/client/CONTRACT.md` + `spec-lore/crates/farhelm-helm/src/client/HISTORY.md`,
   PR 4):
   - **Current:** "Before hello, natural ssh exit 255 means a connection or login failure, 126 and 127 a remote Farhelm
     that could not be executed or found, 75 no supervisor running (with the start command when it can be shown exactly,
     otherwise a description), and any other status a failed remote command (known gap in detail). Over SSH, statuses
     other than 255 mean this only when the start marker was seen or the host printed nothing (R-18MN3)."
   - **Planned (summary + detail + history):**
     - Summary: "Before hello, natural ssh exit 255 means a connection or login failure, 126 and 127 a remote Farhelm
       that could not be executed or found, 75 no supervisor running, and any other status a failed remote command
       (known gap in detail). On a direct SSH connection whose entry Update accepts, 75, 126 and 127 say what is wrong
       without a start command, and the user is pointed to **Update** once the host reads Unreachable (R-NH767). On
       other direct SSH entries 75 gives the start command when it can be shown exactly, otherwise a description, and
       126 and 127 say only what failed. For a container these statuses report only that running the command in it
       failed. Over SSH, statuses other than 255 mean this only when the start marker was seen or the host printed
       nothing (R-18MN3)."
     - Detail (replaces the first paragraph): "Before hello, natural SSH exit 255 identifies an SSH connection or login
       failure, 126 and 127 a remote Farhelm that could not be executed or found, and 75 Farhelm with no supervisor
       running. On a direct SSH connection whose entry Update accepts, the diagnosis names the problem and gives no
       start command. Hosts, the session card and refusals point to Update once the host reads Unreachable (R-NH767). On
       other direct SSH entries 75 supplies the start command, or describes it when the shown command would not be exact
       (too long, or altered by the diagnostic's escaping), and 126 and 127 say only what failed. For a container,
       whether local or behind a container host, these statuses report only that running the command in it failed. Other
       numeric statuses, including zero before hello, report a failed remote command."
     - History: One-line entry matching `R-NH767`.
8. **`R-JPHQX`** (`CONTRACT/hosts-ui.md` + `spec-lore/HISTORY.md`, PR 4):
   - **Current:** Summary omits the stopped-host case; detail reads "Unreachable reads **Unreachable, retrying** except
     when the provider confirms absence (R-08DR0). Then name the missing sandbox or container and point to deleting the
     host in **Hosts**."
   - **Planned (summary + detail + `enforced_by`):**
     - Summary: Append "An Unreachable remote host where Farhelm is stopped or missing, and whose entry Update accepts
       (R-NH767), reads **Farhelm not running** and points to **Update** in its menu in Hosts. Confirmed absence takes
       precedence."
     - Detail: Keep the existing absence paragraph scoped cleanly ("Unreachable reads **Unreachable, retrying**, except
       in two cases, below and in the next paragraph. When the provider confirms absence (R-08DR0), name the missing
       sandbox or container and point to deleting the host in **Hosts**. While Connecting, include the same cause and
       advice on an otherwise applicable problem row. Keep the other warning, **Details** and the priority of live
       progress. Connecting alone still gets no row (R-9Z36J).") and add a second paragraph: "When Farhelm is stopped or
       missing on an Unreachable remote host whose entry Update accepts (R-NH767), the row reads **Farhelm not running**
       and points to **Update** in the host's menu in **Hosts**. Confirmed absence takes precedence. It is still a
       problem row with **Details**, not an Update row (R-CCWQD), and has no amber edge of its own (R-XJVWX)."
     - Add the new attention test to `enforced_by`.
9. **`R-08DR0`** (`CONTRACT/session-view.md` + `spec-lore/HISTORY.md`, PR 4):
   - **Current:** Summary ends "…the card and even the folded Hosts row lead with deleting that host, without a spinner
     or reconnect promise. Keep confirmation and the existing priority of other remedies (detail)."
   - **Planned (summary + detail + `enforced_by` + shared history entry with `R-JPHQX`):**
     - Summary: Insert before "Keep confirmation…": "When a remote host reads Unreachable because Farhelm is stopped or
       missing on it, and its entry is one Update accepts (R-NH767), the card says so and points to **Update** in the
       host's menu in Hosts, also without a spinner or reconnect promise."
     - Detail (new paragraph after "Clear that advice when the evidence changes…"): "When SSH reached the host and its
       exit status shows that Farhelm is stopped or missing there (R-V5KSH), say that Farhelm isn't running on that host
       and to choose **Update** from its menu in **Hosts**. Show no spinner and don't promise that waiting will bring it
       back. Probing goes on, so a Farhelm started another way still reconnects by itself (R-HJNNB). Give this advice
       only for an entry Update accepts (R-NH767). It stays while an Update or another request for that host is under
       way. Confirmed absence (R-ER9V6) and identity, ownership, sign-in and lifecycle states come first. It starts once
       the active attempts end and the host reads Unreachable. While Connecting, keep the ordinary wording."
     - Add the new card test to `enforced_by`.
     - History (`spec-lore/HISTORY.md`, covering `R-08DR0` and `R-JPHQX`): record that a reachable host whose Farhelm is
       stopped or missing gets its own words and points to Update because "Unreachable, retrying" and the reconnect
       promise told users to wait although after a remote Mac's reboot nothing starts Farhelm until they choose Update
       (`R-6CS4N`), source: plan `host-ssh-error-clarity`.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No. No helm–supervisor protocol messages, framing, hello, streams, or stored launches
  change (`PROTOCOL_VERSION` unchanged). Only embedded helm–GUI `ui_channel` views (`ConnectionFailure`, `SshQuestion`)
  and `farhelm_proto::http` constants gain optional `#[serde(default)]` fields or constants.
- **`R-6D400` (terminal and agent host wire):** No. Terminal-host and agent-host wire formats, framing, adoption, and
  checkpoints are untouched.
- **`R-RDJKN` (release site and web):** No. No changes to `get.farhelm.io`, `farhelm.io`, or feedback endpoints.
- **`R-ZM4W8` (persisted state):** Yes (compatibility only — no schema or file-format changes). Configuration
  export/import (`store/config_bundle.rs`), Setup/Update, and `ensure_ssh_hosts` re-read stored destinations (opened
  `crates/farhelm-helm/src/store/CONTRACT.md` and `CONTRACT/durability-and-upgrades.md`). Keeping
  `require_usable_destination` unchanged and applying the bare `host:port` refusal only to newly entered destinations
  ensures already-stored rows keep working across export, import, restart, and setup (`R-408VG`, `R-YDKKK`, `R-XQSR9`,
  `R-CC2S1`). `SignInOutcome` is in-memory only (`None` on helm restart).
- **`R-QMPWJ` (running sessions):** No. No changes to session-held paths, hook CLI surfaces, or resumed-conversation
  compatibility.
- **`R-C5698` (installer and updater layout):** No. No changes to installer, updater, Mac bundle, or release-site
  layout.
- **Older/newer wire or persisted format:** No, beyond the stored-destination compatibility handled under `R-ZM4W8`
  above. Embedded helm and GUI ship in one binary (`R-D81RN`); `connection_failure.json` fixture updates in step with
  `CommandFailure` in PR 1.
- **Restart survival / running sessions across update:** No. Persisted `sign_in_needed` freeze (`R-K0SBY`) is unchanged;
  `SignInOutcome` cleanly starts `None` after restart.
- **Installer/updater/Mac bundle/release site:** No.
- **Agent CLI surface / agent terminal:** Yes (wording improvement only). `sessions::refusal_text` is returned to
  `farhelm agent` verbs when a target host is not connected; it keeps `ErrorKind::Conflict`, the host's state named,
  `"nothing was queued"`, and `R-SD8RV`/`R-9AFPY`/`R-6DFVM` redaction/escaping while replacing
  `host <n> is <kebab-phase>` with the host display name and plain state wording (opened `CONTRACT/agent-cli-core.md`,
  `crates/SHARED/agent-relay.md`, and `crates/farhelm-helm/src/sessions/CONTRACT.md`).
- **Outbound connection / credential flow / trust decision / destructive action:** No. No new connections, credentials,
  trust boundaries, or destructive actions; `R-9AFPY`, `R-07RYQ`, `R-RJVZX`, and `R-J37MS` guarantees are preserved.
- **Per-harness or per-provider branch outside maps:** No. All host-kind and provider wording uses `HostKind` (including
  `HostKind::panel_updates()`), `ProviderUi`, and `environment::stopped_refusal` / `suspended_refusal` (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Checked. No new overlapping
  async UI operations or new card buttons are introduced; Add host, Host settings, `SignInForm`, and Hosts Update retain
  their existing modal/busy/in-flight guards.

### Execution-time review

At step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11), run the whole-stack spec-compliance review
once across `<stack-base>..<stack-tip>`, governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule
change not listed in `### Must change` (or `## Decisions`) that qualifies under `.agents/spec-compliance-review.md`,
"Rules that need the maintainer" is a block (step 10). Verified local text and spec corrections do not restart ordinary
code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.

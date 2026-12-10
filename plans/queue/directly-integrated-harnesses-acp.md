# Goal: Directly integrated agent harnesses via ACP (`directly-integrated-harnesses-acp`)

## Source and intent

Original `TODO.md` entry (`## Near term`):

> **Support directly integrated harnesses (e.g., via ACP).** Support directly integrated harnesses, such as through ACP.
> We want to support this concept generally, with the initial implementation being Antigravity based on ACP, without
> hardcoding things for just Antigravity.
>
> We want to make this fit cleanly into the existing abstractions of how agent kinds are handled, and in the case of
> Antigravity, there will be two kinds: the ACP kind and the normal TUI kind that we already have. We want the user
> interface to still feel like it's a terminal, even though under the hood it's not.

Additional instructions from the maintainer during planning:

> - Land as an **experimental feature**, clearly called out as experimental in relevant UI elements (launcher, session
>   surface, Settings).
> - Make the local TUI experience **snappy and local** (rendering, scrolling, selection, copying, folding, and prompt
>   editing happen locally in GPUI; only the actual harness operations, like ACP RPCs behind it, are remote and have
>   latency).
> - Manage the actual state durably on the host side so the supervisor keeps consuming data from a `terminal-host`
>   equivalent (`agent-host`) even when the laptop is closed, and supervisor restarts/updates do not interrupt live ACP
>   sessions.
> - Research differences between common ACP implementations and native Codex (`codex app-server`) / Claude
>   (`stream-json`) SDKs, and take a reasonable first stab at separating general direct-integration, ACP-specific, and
>   harness-specific layers without boiling the ocean.
> - **Dedicated `crates/agent-host` protocol-permanence review (verbatim):** "For the new agent host, please run a
>   dedicated review by 6.2 Sol and Opus exclusively focused on any unnecessary mechanisms that may Increase the
>   probabilities of having to change the protocol in backward-incompatible ways in the future, as well as anything that
>   might be necessary but is designed in some way that makes it more likely to cause incompatible upgrades to be
>   required in the future. Basically, these are two agents reviewing solely for the property that we almost never have
>   to change these in any backwards-incompatible way, nor do we want to add backwards-compatible upgrades more often
>   than we absolutely 100% must, because we want these things to just run and users not to be asked to have to do some
>   special restart that interrupts their state. This is very similar to the terminal host."

### Goal and acceptance criteria

Add general support for directly integrated agent harnesses across `agent-host`, wire protocol, host supervisor, helm,
client, CLI, and GPUI — structured in three distinct layers (general direct integration, ACP v1 JSON-RPC 2.0 protocol
driver, and harness-specific adapter) — with **Antigravity (ACP)** (`antigravity-acp`, `agy acp`) as the initial
experimental implementation coexisting alongside **Antigravity** (TUI) without displacing raw terminal mode.

Done when:

1. **`crates/agent-host`** ships inside the single multi-call `farhelm` binary as `farhelm internal agent-host` (zero
   new packaged binaries, zero version lock, pre-tokio entry, zero protocol parsing, standard 3-pipe POSIX stdio,
   private mode-`0700` `<state>/agents/` sockets fitting macOS's 20-character username `sun_path` limit, bounded
   in-memory raw stdout/stderr journal + opaque supervisor checkpoint + `initial_snapshot`, wire-compatible
   `Hello`/`Shutdown` envelope with `terminal-host` so `stop-terminal-hosts` and `farhelm-teststate` cleanly stop both
   `hosts/` and `agents/`), and PR 1 passes both the **dedicated dual protocol-permanence review (`gpt-6.2-sol` high AND
   `Opus 5.5` high)** and the standard Opus 5.5 high review gate.
2. **Supervisor direct-agent runtime (`crates/farhelm-supervisor/src/direct_agent/`)** separates `DirectAgentRuntime`
   (general), `AcpDriver` (`clientCapabilities: { fs: false, terminal: false }`, capability-driven `resume`/`load`), and
   `AntigravityAcp` (`agy acp`, model/effort/Guarded mode applied via ACP
   `session/set_config_option`/`session/set_mode`, `_meta.antigravity.systemPrompt.append` instructions/blocked-agent
   delivery honoring `FARHELM_AGENT_INSTRUCTIONS=off`, no persistent hooks or `--settings` trust); continuously consumes
   from `agent-host` while the laptop/helm is disconnected; survives supervisor restarts/updates (including approved
   `R-7NVTN` orphan startup reclaim mirroring `R-AVBFC`/`R-ZS4XF`, DB-rollback safe) without dropping live turns or
   pending permission requests; derives exact `Running`/`Waiting`/`Idle`/`Exited`/`Error` status and
   `last_activity_at`/`last_work_started_at` dating directly from protocol state; supports Restart with transcript
   carry-over above a subtle separator and ACP `session/resume`/`session/load`; supports non-interactive managed
   checkouts (`GIT_TERMINAL_PROMPT=0`) with login-shell/checkout stdout isolated from ACP pipes; keeps ordinary PTY
   `terminal-host` shell tabs working in the same directory; and passes end-to-end tests with a deterministic fake ACP
   binary in `farhelm-fixtures`.
3. **Protocol, helm, and CLI** bump `PROTOCOL_VERSION` with `LaunchHarness::AntigravityAcp`,
   `AgentKind::AntigravityAcp`, exhaustive `AgentKind::stream_kind() -> StreamKind::{Grid, DirectAgent}` on
   `Attach`/`Attached`, and bounded `"t"`-tagged JSON `DirectAgentOutput`/`DirectAgentInput` frames over
   `/api/sessions/{id}/term`; keep `Antigravity` (TUI) as the unprefixed single owner of Gemini models/families while
   offering those models/efforts when `Antigravity (ACP)` is selected; refuse `antigravity-acp` as a Command-launch
   declared agent (`R-8TXJ4` parallel) and reserve its ID against custom agents (`R-8TTK1`); expose
   `--agent antigravity-acp`, `--conversation <ID>`, and initial prompt as first ACP turn in `farhelm agent`; offer
   `Guarded` and `YOLO` (no `Custom` flags) plus `Wrapper prefix`; and peek only `DirectAgentInput` variant tags in
   `attention.rs` (`R-QFDQ8`/`R-4DZA6`) to clear `session_blocked` and withdraw waiting alerts.
4. **Local GPUI terminal-styled surface (`MainSurface::DirectAgent`)** implements the settled **Hybrid (B + A + C)**
   design using standard GPUI monospace layout elements (`TERMINAL_FONT`, Ghostty `#282c34`, flat zero-padding rows,
   2-cell left status gutter, collapsible tool/thought drawers, sticky turn header with `plan n/m`, pinned permission
   ask bar above the composer, shared `TextSize`, optional host frame, local scrolling/selection/WYSIWYG copy, styled
   monospace markdown with clickable web links & file paths, local prompt queue while a turn runs, empty-composer single
   keys with 400 ms guard + `Alt+1/2/3` with draft, `components::TextInput` composer inheriting Emacs keys `R-RSZ8T`,
   `Entity<Attachments>` composer chips, full `R-07RYQ` `HostText`/`HostSentence` escaping for both structured controls
   and transcript prose/diffs, and quiet experimental callouts in Launcher, `Agent` tab `exp` chip, scrollable first
   line, status line `· exp`, and Settings → Agents page, while omitting from Welcome pane `R-TSY1J` and preserving
   `R-HD5JQ`/`R-57121`).
5. Every approved product, shared, module, and manifest spec edit in `## Spec compliance` lands in the PR whose code
   changes that behavior, `python3 -B scripts/spec-for check` passes with 0 errors, every affected docs page and golden
   is updated, and the covered `TODO.md` entry is removed.

## Requirement sources and settled decisions

Keep these three sources distinct while executing:

1. **Maintainer request and settled decisions** (do not silently reverse):
   - **Three-layer separation:** Separate general direct integration (reusable for future `codex app-server` and Claude
     `stream-json`), ACP v1 protocol driver, and `AntigravityAcp` harness adapter cleanly without boiling the ocean.
   - **Experimental status & quiet callouts:** Clearly labeled experimental in Launcher
     (`Antigravity (ACP) · experimental` chip/search result + selection notice), Session (`Agent` tab `exp` chip + dim
     scrollable first-line notice + `· exp` status line, zero steady-state height loss `R-HD5JQ`, preserving 650 px
     top-row fit `R-57121`), and Settings → Agents (own page per `R-AP3N5`); omitted from empty-fleet Welcome pane
     (`R-TSY1J` exception); raw terminal mode remains primary and unchanged.
   - **Local snappy UI + host-side durability:** Rendering, scrolling, selection, copying, folding, and prompt editing
     are 100% local in GPUI; host supervisor continuously consumes from `agent-host` even when the laptop is closed;
     `agent-host` outlives supervisor restarts/updates without interrupting live ACP turns.
   - **Mandatory dedicated dual protocol-permanence review on PR 1 (`crates/agent-host`):** Fresh-context **gpt-6.2-sol
     high** AND **Opus 5.5 high** reviewing `crates/agent-host` solely for protocol permanence (zero avoidable
     backwards-incompatible or backwards-compatible upgrades), in addition to the ordinary per-PR Opus 5.5 high review
     gate.
   - **UI direction (Hybrid B + A + C):** Concept B's 2-cell left status gutter, collapsible tool/thought rows (running
     tools, edits capped at ~12 lines, and failures open; finished reads/searches collapsed with right-aligned stats;
     thoughts collapsed to a dim preview; manual fold sticks), and sticky turn header with `plan n/m` + Concept A's flat
     zero-padding Ghostty `#282c34` monospace typography + Concept C's pinned permission ask bar directly above the
     composer (leaving a single record line in history once answered).
   - **Composer, permissions, markdown & keyboard:**
     - Prompts while a turn runs queue locally (`◌ queued`) and send automatically when the active turn ends (`Esc` with
       empty composer cancels active turn or drops last queued item; `Ctrl+C` clears non-empty composer to prompt
       history or cancels active turn; global `R-REG31` 500 ms post-dialog Escape guard applies).
     - Permission ask keys: bare `y`/`a`/`n`/digits/`↑↓⏎` answer **only while the composer is empty** with a ~400 ms
       type-through guard; with a draft typed, show and accept `Alt+1/2/3`; display the exact, untruncated
       command/path/diff and act on the rendered frozen option ID (`prompt` rule).
     - Styled monospace markdown (bold/colored headings, faint code-block well, clickable web links & file paths) and
       WYSIWYG copy (collapsed row copies visible summary, expanded copies content, gutter excluded).
     - Session home surface for global/session shortcuts (`R-S0XCJ`, `R-CAC7H`, `R-M8STH`, `R-WTM2M`, `R-X3S14`,
       `R-JV4T2`, `R-NV6YA`, `R-QAPWR`, `R-MV5XQ`), while its local prompt editor honors Emacs editing keys (`R-RSZ8T`),
       leaves Linux Delete chord (`R-QZBPF`) and template prefix (`R-NJ651`) safe while typing in the composer.
   - **Lifecycle & Restart:**
     - **Approved `R-7NVTN` extension:** Approve `agent-host` orphan startup reclaim (mirroring `R-AVBFC`/`R-ZS4XF`,
       DB-rollback safe, unreadable hosts left alone per `R-3PDFZ`).
     - **Approved `R-GYJQN` extension:** Add `'agent_host'` beside `'tmux'` and `'host'` in `sessions.terminal_kind`.
     - **Restart transcript continuity (`R-TK73X`):** Spawn a fresh `agent-host` (never reusing the old host,
       `R-VYRDE`), carry over prior transcript above a subtle restart separator (`initial_snapshot`), and resume via ACP
       `session/resume` (keeping carried transcript) or `session/load` (replacing/rehydrating cleanly without
       duplicating prior turns, falling back to carried transcript on error).
   - **Feature surface:**
     - Expose `--agent antigravity-acp` in `farhelm agent` CLI (`create`/`spawn`/`template`/`agents`/`sessions`, keeping
       `R-WF3TF`'s four listing fields unchanged with experimental marked in the harness display name / GUI only),
       support `--conversation <ID>` named starts via ACP resume/load, and deliver initial prompts as the first ACP
       `session/prompt` turn.
     - Refuse `antigravity-acp` as a Command-launch declared agent (paralleling `R-8TXJ4`), and automatically reserve
       `antigravity-acp` against custom-agent IDs (`R-8TTK1`).
     - Offer `Guarded` (ACP mode `auto`/default) and `YOLO` (`--dangerously-skip-permissions`), omitting `Custom` CLI
       flags; keep `Wrapper prefix` (wrapping `agy acp` with stdout fd isolated).
     - Support managed checkouts by streaming clone/fetch/post-clone output as non-interactive notices into the direct
       surface (`GIT_TERMINAL_PROMPT=0`, stdout isolated from ACP pipes).
     - Paste/drop attachments and **Paste via file upload** (including Mac Edit → **Paste via File Upload**, `R-Q3Z6C`)
       upload non-blockingly via the existing host attachment pipeline (`R-PGWZB`/`R-E2PP7`/`R-FSQB0`/`R-DMFXM`/
       `R-MV5XQ`/`R-ZQQ17`) and attach uploaded host paths as deletable chips in the composer (sent as host paths in
       `SendPrompt.attachments`, never inline file bytes).
     - Web links in a direct-agent surface open unconditionally on click (subject to hover disclosure and mismatch
       warnings), scoping Settings → Terminal → Web links (`R-VSRPH`/`R-MMYJW`) to PTY terminals.
     - Omit experimental `Antigravity (ACP)` from the empty-fleet Welcome pane (`R-TSY1J` exception); give it its own
       **Settings → Agents** page (`R-AP3N5`).
   - **Security escaping (`R-07RYQ`):** Full `R-07RYQ` coverage — escape **both** structured controls (permission
     prompts, option labels, tool headers, slash commands, plan entries, notices, accessible names) **and** transcript
     prose/diffs via `HostText`/`HostSentence`.
   - **Product rule updates:** All approved wording and new `CONTRACT/direct-agents.md` in `## Spec compliance`.
   - **Per-PR review gate:** Fresh-context **Opus 5.5** agent at **high** effort with the general review charter below.
2. **Binding repository constraints:**
   - `AGENTS.md` ("The live install is off-limits", "Code rules" / `R-48XTJ` exhaustive dispatch in
     `crates/farhelm-supervisor/src/agent_kind/mod.rs`, "Conventional Commits", "Changelog fragments", "TODO.md and
     FLAKES.md", "Tests and validation"), `plans/AGENTS.md` ("Unattended means no questions", "Public-repo hygiene",
     "Editing rules"), `plans/.agents/executing.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
     `.agents/test-evidence.md`, `.agents/test-authoring.md` (apply to every test/fixture change and pass verbatim to
     the reviewer), `website/AGENTS.md` (incidental docs edits in unattended runs start no preview server and name
     changed pages), `crates/terminal-host/SPEC.md` ("Change policy" — leave `crates/terminal-host` untouched),
     `R-F84Q2` (single multi-call `farhelm` binary), `R-WT484`/`R-M19G2` (no GPL/git deps), `R-BN9KY`/`R-07RYQ`/
     `R-BHA03`, `R-6HYTC` (20-char username macOS `sun_path` bound), `R-BPV4V`/`R-VMF9S` (no split schema fence),
     `R-4DZA6`/`R-QFDQ8` (tag-only helm peeking, 64 KiB client frame ceiling), `R-S6GA7`/`R-CWTPV`, `R-C3KTG`/
     `R-PYF94`/`R-MVW53` (crate layering and `unwrap_used`/`expect_used` bans in GUI and `farhelm-helm-client`).
3. **Planner-proposed implementation choices** (changeable with logged `DECISION` if a simpler equivalent preserves all
   requirements and constraints):
   - **5-PR linear stack:** PR 1 (`crates/agent-host`), PR 2 (`farhelm-proto` + helm + CLI), PR 3 (supervisor runtime +
     schema bump + fake-ACP e2e), PR 4 (`farhelm-helm-client` + GPUI surface), PR 5 (docs + `TODO.md`).
   - **Minimal permanent `crates/agent-host`:** Standard 3-pipe POSIX stdio (no 4th `protocol_fd` in `Spawn` spec),
     omitting PTY fields (`cols`/`rows`, `Resize`, `ATOMIC_INPUT`) and omitting `delivered_end` (replaying from
     checkpoint offset instead so unanswered human-blocking ACP permission RPCs are never skipped), while keeping
     `Hello`/`Welcome`/`Busy`/`Shutdown`/`Goodbye`/`Error` wire-compatible with `terminal-host` so `stop-terminal-hosts`
     and `farhelm-teststate` need zero second shutdown client.
   - **Single `StreamKind::{Grid, DirectAgent}` wire enum in `farhelm-proto`:** Drop redundant `SessionBackend` and
     single-variant `DirectProtocol` from `farhelm-proto`; derive `AgentKind::stream_kind(self) -> StreamKind`
     exhaustively (`R-48XTJ`) and keep `DirectAgentDriver` / protocol selection supervisor-internal. Encode
     `DirectAgentOutput`/`DirectAgentInput` as bounded `"t"`-tagged UTF-8 JSON matching `GridInput`.
   - **Standard GPUI monospace elements (not a second cell-grid canvas):** Render `MainSurface::DirectAgent` with GPUI
     monospace layout elements (`TERMINAL_FONT`, Ghostty `#282c34`, flat zero-padding rows, 2-ch gutter, `HostText`/
     `HostSentence`) plus a lightweight multi-row selection/WYSIWYG-copy handler, reusing `components::TextInput`
     (`TextInputState::new_growing`), `Entity<Attachments>`, `SessionPane`'s existing `R-8XZ82` capture-phase attention
     watcher, `focus`'s global `R-REG31` Escape guard, factored stream-agnostic
     reconnect-card/`Hold`/red-band/host-frame helpers from `AttachedTerminal`, and `farhelm-grid-model`'s pure URL/path
     tokenizers (`links.rs`, `paths.rs`).
   - **Lean v1 composer mechanics:** Use a pending queue / ephemeral `sending…` slot (cleared on supervisor `UserPrompt`
     or replay, obeying `R-PXT0D` never silently resending on unknown-fate disconnect) rather than fragile client-minted
     optimistic-echo reconciliation; send `/cmd` text directly in the composer (deferring a full slash-command popover
     unless trivial with the existing never-focus `layers` + `OptionRow` + `HostText` primitives); decouple `FileLinks`
     minimally with a 2-variant link-range enum so clickable file paths share full `CONTRACT/file-links.md` disclosure
     and download behavior.

## Implementation outline

Existing mechanisms reused:

- **`crates/farhelm-supervisor/src/hosts/` & `crates/farhelm-teststate/src/hosts.rs`:** Reuse `hosts/names.rs`
  (`HostName`), `hosts/tag.rs` (`HostTag` v1 `HostRole::Agent { generation }`), and `hosts/process.rs`
  (`--socket <abs path>`) as-is; thinly parameterize `hosts/dir.rs` (`ensure_private_dir`/`existing_private_dir` for
  `"hosts"` and `"agents"`), `hosts/spawn.rs` (two-stage spawn parameterized by subcommand, socket dir, and spec bytes),
  `hosts/stop.rs`, and `farhelm-teststate/src/hosts.rs` (scanning both `"hosts"` and `"agents"`), plus share the
  `SCAN_CONCURRENCY = 16` `Live`/`Unavailable`/`Gone` scan classifier while keeping `DirectAgentRuntime` handover
  separate from PTY tab/tmux handover.
- **`crates/farhelm-supervisor/src/launch/` & `installation/`:** Reuse `$SHELL -l -i -c` + `farhelm internal launch` +
  `internal hold` (`R-AB3RT`/`R-PZH2F`) + `systemd-run --user --scope` + credential/GitHub-token/`BROWSER`/spawn-token
  env injection + managed-checkout clone/hook, isolating ACP stdout inside the mutable pre-shell/`launch` shim.
- **`crates/farhelm-helm/src/terminal.rs` & `attention.rs`:** Reuse `/api/sessions/{id}/term`, `AttachmentLease`,
  backpressure, stall detach, and tag-only `attention.rs` peeking (`R-QFDQ8`).
- **`crates/farhelm-helm-client/src/terminal.rs`:** Parameterize the 794-line stream core over a 2-variant codec
  (`Grid`, `DirectAgent`) instead of duplicating reconnect/watchdog/backpressure/replay-idle machinery.
- **`crates/gui/farhelm-gui/src/`:** Reuse `SessionPane` capture-phase `R-8XZ82` interaction watch, `focus`'s global
  `R-REG31` 500 ms Escape guard, `components::TextInput` (`TextInputState::new_growing` + Emacs `R-RSZ8T` + IME + undo),
  `Entity<Attachments>` (`terminal/attachments.rs`), factored stream-agnostic reconnect-card/`Hold`/red-band/host-frame
  helpers from `AttachedTerminal`, `HostText`/`HostSentence`, `TextSize`, `farhelm-grid-model` URL/path tokenizers, and
  `FileLinks` (narrowly decoupled).

### PR 1 — `plan/directly-integrated-harnesses-acp/01-agent-host`

Permanent sibling `crates/agent-host` daemon, `farhelm internal agent-host` entrypoint, teardown integration, golden
fixtures, and permanent specs (**must pass BOTH the dedicated dual protocol-permanence review AND the Opus 5.5 high
review gate before moving on**):

- **`crates/agent-host/`** (standalone library crate with zero dependencies on other Farhelm crates; leave
  `crates/terminal-host/` completely untouched):
  - Invoked as `farhelm internal agent-host --socket <abs path>` inside `crates/farhelm/src/main.rs` **before** tokio
    starts (single-threaded stage-1 `fork()`, no version lock, clearing `FARHELM_VERSION_LOCK_FD` and closing inherited
    fds, matching `R-EPFWC` and `R-61X00`, empty host env `R-TSAJ6`, outside session scope `R-EXVER`, silencing stdio to
    `/dev/null` once ready `R-AC1JV`).
  - Owns one child process with standard 3-pipe POSIX stdio (`stdin`, `stdout`, `stderr`; no PTY, no `SIGWINCH`, no 4th
    `protocol_fd` in the permanent `Spawn` spec), spawned via two-stage `fork`/`setsid` with stdin child spec and
    optional `initial_snapshot` bytes (for in-memory Restart transcript carry-over).
  - Keeps wire protocol ruthlessly minimal for permanence:
    - Exact same outer frame header and `Hello`/`Welcome`/`Busy`/`Shutdown`/`Goodbye`/`Error` message layout as
      `terminal-host` (so `stop-terminal-hosts` and `farhelm-teststate` require zero second shutdown client).
    - No PTY fields (`cols`/`rows`, `Resize`/`Resized`, `ATOMIC_INPUT`) and **no `delivered_end`** watermark (replaying
      from the supervisor's checkpointed byte offset guarantees unanswered human-blocking ACP permission RPCs are never
      skipped on replay).
    - Minimal message set: `Hello`/`Welcome`/`Busy`, `Info`/`InfoReply` (carrying `HostTag` v1 bytes, child identity,
      journal bounds, exit status, and opaque checkpoint slot), `Input` (framed bytes written to child `stdin`),
      `Output` (tagged `Stdout`/`Stderr` raw chunks + monotonic offset), `Gap` (explicit oldest-byte eviction notice),
      `Checkpoint` (supervisor stores versioned opaque snapshot bytes + journal offset atomically in memory), `Signal`/
      `CloseStdin` (clean child exit grace before `SIGKILL` per `R-W1MDY`; host stays alive after child exit so final
      transcript stays viewable per `R-7BF1B`, emitting `Exited` only after draining stdout/stderr per `R-SMVSX`),
      `Shutdown`/`Goodbye`.
    - Sockets live in private mode-`0700` `<state>/agents/<8-char base32 HostName>` (15 bytes total = `supervisor.sock`
      length, satisfying `R-6HYTC` for 20-character usernames on macOS; update any `<` length assertion to `<=` for
      `agents/`).
- **Shared host-lifecycle plumbing & remote uninstall (`R-R8SFF`, `R-D5CQS`):**
  - Export `AGENTS_DIR_NAME` (`"agents"`) beside `HOSTS_DIR_NAME` in `crates/farhelm-common/src/terminal_hosts.rs`.
  - Thinly parameterize `crates/farhelm-supervisor/src/hosts/dir.rs` (`ensure_private_dir`/`existing_private_dir` for
    `"hosts"` and `"agents"`), `hosts/stop.rs` (`farhelm internal stop-terminal-hosts` stops both `hosts/` and `agents/`
    while keeping its CLI and exit-0 contract per `R-MAH6H`/`R-Y439T`), and `crates/farhelm-teststate/src/hosts.rs`
    (`R-B7SE2` stops both `hosts/` and `agents/`).
  - Update both Linux and macOS remote uninstall scripts (`crates/farhelm-helm/src/provisioning/backend.rs` and
    `macos.rs`) so `farhelm internal stop-terminal-hosts` and directory cleanup trigger whenever **either**
    `$data/hosts` or `$data/agents` exists (fixing the agent-host-only uninstall leak where `$data/hosts` is absent).
- **Tests & tooling:**
  - Golden byte-fixture suite (`crates/agent-host/tests/protocol_codec.rs`) pinning every v1 wire frame and `Spawn`
    spec.
  - Entrypoint no-version-lock test mirroring `crates/farhelm/tests/terminal_host_entry.rs`.
  - Integration tests verifying `<state>/agents/` never produces `Unavailable` hosts in `terminal-host` discovery
    (`R-QQJMH`/`R-SS40A`), `stop-terminal-hosts` stops both host kinds, remote uninstall scripts stop and clean an
    `agents/`-only state directory (`R-R8SFF`/`R-8TA7N`), `farhelm-teststate` cleans up `agent-host`s, and 20-char macOS
    username socket paths fit `sun_path` (`R-6HYTC`).
  - Update `scripts/check-crate-layering.py` to enforce `crates/agent-host`'s zero-Farhelm-dependency boundary (peer of
    `R-3P6FJ`).
- **PR 1 spec & manifest co-changes:**
  - New `crates/agent-host/{CONTRACT.md, INTERNALS.md}` holding the permanent wire specification and strict "Change
    policy" directly inside `CONTRACT.md` + `INTERNALS.md` (do NOT create an unregistered `crates/agent-host/SPEC.md`,
    which `scripts/spec-for check` Check 12 refuses unless registered).
  - `INTERNALS.md` (`R-AC1JV`, `R-6D400`), `CONTRACT/index.md` (`[[trigger]]` blocks for `crates/agent-host/**` and
    `internal agent-host`), `crates/INTERNALS.md` (standalone `agent-host` rule + `R-B7SE2`),
    `SHARED/running-sessions.md` (`R-A2BX8`, `R-SNEXS`, add `crates/agent-host` to `participants`),
    `CONTRACT/hosts-provisioning.md` (`R-D9RM5`, `R-8TA7N`), `crates/farhelm-supervisor/INTERNALS.md` (`R-A9FF3`),
    `crates/farhelm-supervisor/src/hosts/{CONTRACT,INTERNALS}.md` (`R-YQ6Q2`, `R-M3TA9`, `R-ZRHFN`, `R-9Q4QD`,
    `R-R8SFF`, `R-R41GB` `<` → `<=`), `crates/farhelm-supervisor/src/installation/CONTRACT.md` (`R-61X00`), and
    `crates/farhelm-helm/src/provisioning/{CONTRACT,INTERNALS}.md` (`R-D5CQS`, `R-9JSRZ`, `R-W9YGA`, `R-KZKK4`,
    `R-WV2G8`).

### PR 2 — `plan/directly-integrated-harnesses-acp/02-proto-helm-cli-direct-stream`

Wire types, `LaunchHarness::AntigravityAcp`, helm catalog/compiler/relay/attention, `farhelm agent` CLI support, and
proto/helm/CLI/product specs (**do NOT bump `SUPERVISOR_SCHEMA_VERSION` here** — keep schema bump atomic with PR 3 per
`R-BPV4V`/`R-VMF9S`):

- **`crates/farhelm-proto/`**:
  - Bump `PROTOCOL_VERSION` (no cross-version shims, `R-BHMV9`/`R-5V0X2`).
  - Add `LaunchHarness::AntigravityAcp` (wire/CLI word `antigravity-acp`, display name `Antigravity (ACP)`, experimental
    flag, reserved against custom agent IDs per `R-8TTK1`, refused as Command-launch declared agent paralleling
    `R-8TXJ4`) and `AgentKind::AntigravityAcp`.
  - Add `StreamKind::{Grid, DirectAgent}` and exhaustive `AgentKind::stream_kind(self) -> StreamKind` (`R-48XTJ`).
    Extend `ControlMsg::Attach`/`Attached` and `/api/sessions/{id}/term` negotiation with `StreamKind` (no
    `SessionBackend` or `DirectProtocol` wire enum in `farhelm-proto`).
  - Add `crates/farhelm-proto/src/direct_agent/` (with its own `CONTRACT.md` and `[[owns]]` claim if in `mixed` `src/`):
    bounded `"t"`-tagged UTF-8 JSON `DirectAgentOutput` (`Snapshot`, `UserPrompt`, `AssistantTextDelta`, `ThoughtDelta`,
    `ToolCallStarted`/`Updated`/`Finished` with protocol-neutral `ToolKind` and structured `ToolBody::{Diff, Text}`,
    `PlanUpdated`, `PermissionRequested`/`Resolved`, `TurnStarted`/`Finished`, `SessionMetaUpdated` [advertised modes,
    models, efforts, commands], `Notice` [checkout prep, experimental notice, warnings, errors], `OutputGap`, `Exited`)
    and `DirectAgentInput` (`SendPrompt { text, attachments }`, `CancelTurn`,
    `RespondPermission { request_id, option_id }`, `SetConfigOption`, `SetMode`), enforcing hardened decode caps
    (`R-29ZYE`) and an explicit `SendPrompt` payload cap strictly below the 64 KiB client frame ceiling (`R-4DZA6`;
    `attachments` carries uploaded host paths only, never raw bytes).
  - Add protocol-resumable launch support to `SessionLaunch` (`resumable_without_cli_template` / direct-protocol resume
    semantics) so `AntigravityAcp` needs no `{conversation}` CLI flag while preserving `R-AB6EZ` for PTY agents and
    preserving `R-MD34X`/`R-W1XCE` create-fingerprint byte stability for all existing launches.
- **`crates/farhelm-helm/`**:
  - `launches.rs`: register `AntigravityAcp` with the same Gemini models and effort levels as `Antigravity` (TUI), while
    keeping `Antigravity` (TUI) as the sole unprefixed single owner of Gemini models/families (`R-CYK8Y`/`R-TZYXB`/
    `R-T25SQ`); compile to `agy acp` (Guarded = no CLI flag, ACP mode `auto`/default; YOLO =
    `--dangerously-skip-permissions`; omit `Custom`; keep `Wrapper prefix`; no `{farhelm_args}` and no CLI resume
    selector); refuse `antigravity-acp` on Command launches (`R-T0VGE` / `R-8TXJ4` parallel) and on templates declaring
    it as a Command agent; allow initial prompts and `--conversation <ID>`.
  - `terminal.rs` & `attention.rs`: negotiate `StreamKind::DirectAgent` alongside `StreamKind::Grid` over the existing
    `/api/sessions/{id}/term` WebSocket with the same `AttachmentLease`, backpressure, pause/resume (never silently
    dropping direct events), and 64 KiB input cap; peek **only** the `"t"` tag of `DirectAgentInput` (`SendPrompt`,
    `RespondPermission`, `CancelTurn`) on the existing non-blocking per-session task (`R-QFDQ8`/`R-4DZA6`) to clear
    `session_blocked` and withdraw held ntfy alerts.
  - `notices` / `yolo_guard`: include `AntigravityAcp` in blocked-agent instruction delivery (`R-WZ1M0`), waiting alerts
    (`QuestionsAndApprovals`), and Guarded/YOLO recomposition guard (`R-6HYAQ`).
- **`crates/farhelm/src/agent/`**:
  - Expose `--agent antigravity-acp` in `farhelm agent create|spawn|template|agents|sessions` (keeping `R-WF3TF`'s four
    fields unchanged — no extra `experimental` JSON field or table column; experimental appears in the harness display
    name / GUI — accepting `--conversation <ID>` and `--prompt`, refusing `--command ... --agent antigravity-acp`, and
    regenerating agent CLI help/manual per `R-JF35D`).
- **PR 2 spec & manifest co-changes:**
  - New `CONTRACT/direct-agents.md` (linked from `CONTRACT/index.md`, with `[[trigger]]` update for
    `crates/farhelm-proto/src/direct_agent` and `INTERNALS.md` `R-3BX7G`).
  - `CONTRACT/global.md` (`R-B9WN9`, `R-VVQ91`, `R-Y06B7`, plus "and agent hosts" in `R-0T985` detail),
    `CONTRACT/launch-agent-options.md` (`R-GGZXH`, `R-ANTM3`, `R-98DHP`, `R-PZTP9`, `R-0WA5C`, plus TUI disambiguation
    on `R-QTED7`, `R-WCNA4`, `R-AB9VF`), `CONTRACT/launcher-composer.md` (`R-5N5HH`), `CONTRACT/agent-cli-launch.md`
    (`R-26DT9`, `R-EA1D2`, `R-CYK8Y` + new Command-launch refusal rule), `CONTRACT/session-creation.md` (`R-Q5K2X`,
    `R-QD59H`, `R-EKYNT`, `R-Y27QW`, `R-0Z8G0`, `R-TG9PR`, `R-1R3C6`), `CONTRACT/sessions-lifecycle.md` (`R-0B625`),
    `CONTRACT/agent-integration.md` (`R-9PXZ6`, `R-FN3KM`, `R-KPPX6`, `R-VH2PB`, `R-XCQ5R`, `R-SF10P`, `R-B7TTN`,
    `R-ANJE2`, `R-V10HW`, `R-0QJFB`, `R-WZ1M0`, plus `R-H041Z` detail scoping change-counting-alone to raw-TUI agents),
    `CONTRACT/notifications-alerts.md` (`R-E7RV8`, `R-5TEBF`, `R-GY219`, `R-8XZ82`), `CONTRACT/harness-antigravity.md`
    (scope TUI rules + add `Antigravity (ACP)` rules).
  - `crates/farhelm-proto/CONTRACT.md` (`R-1RGP7`, `R-5T2HF`, add `direct-agents` to `implements`, add
    `crates/farhelm-proto/src/direct_agent` to `exports`, `spec-lore/crates/farhelm-proto/HISTORY.md`),
    `crates/farhelm-proto/src/grid/CONTRACT.md` (`R-HJEGZ`), `crates/farhelm-proto/src/launch/CONTRACT.md` (`R-50PZM`,
    `R-TZYXB`, `R-Q9RWS`), new `crates/farhelm-proto/src/direct_agent/CONTRACT.md`,
    `crates/farhelm-helm/src/launches/{CONTRACT,INTERNALS}.md` (`R-DHX8N`, `R-T25SQ`, `R-5JQT6`, TUI disambiguation on
    `R-YPZ4N`/`R-BK5AV`/`R-72T7N`/`R-1MZQ5`/`R-P8B0C`, new `AntigravityAcp` rule, add `direct-agents` to `implements`),
    `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-4DZA6`, `R-9Z1BY`, `R-G31KT`, add `helm-connection` and
    `direct-agents` to `implements`, record `spec-lore/` reconciliation for `R-4DZA6` per `R-4DGJ9`),
    `crates/farhelm-helm/src/session_list/{CONTRACT,INTERNALS}.md` (`R-X79PX`, `R-QFDQ8` + `spec-lore/` reconciliation
    per `R-4DGJ9`), `crates/farhelm/src/agent/CONTRACT.md` (`R-RH61W`, `R-7XYR0`).
  - Add initial changelog fragment under `releasing/changelog.d/`.

### PR 3 — `plan/directly-integrated-harnesses-acp/03-supervisor-direct-agent-acp`

Supervisor `SUPERVISOR_SCHEMA_VERSION` bump, three-layer direct-agent runtime + ACP driver + `AntigravityAcp` adapter,
stdout-fd isolation, non-interactive managed checkouts, handover/reclaim, Restart, and fake-ACP e2e suite:

- **`crates/farhelm-supervisor/src/store.rs`**:
  - Atomically bump `SUPERVISOR_SCHEMA_VERSION` adding `'agent_host'` to `sessions.terminal_kind` `CHECK` constraint
    (`R-BPV4V`, `R-VMF9S`, `R-GYJQN`), with migration and downgrade-fence tests.
- **`crates/farhelm-supervisor/src/agent_kind/mod.rs`**:
  - Add `AgentKind::AntigravityAcp` to every exhaustive per-harness map (`R-48XTJ`): `offers_persistent_hooks = false`,
    `offers_workspace_trust = false`, `waiting_alert_support = QuestionsAndApprovals`, `restart_readiness = AtStart`,
    `FarhelmArgs::none()`, `PromptDelivery::Direct`, no screen reader / vendor hook admission.
- **`crates/farhelm-supervisor/src/direct_agent/`** (with `CONTRACT.md` and `INTERNALS.md`, claiming `direct_agent.rs`
  in `mixed` `src/`):
  - **Layer 1 (`DirectAgentRuntime` + thin `DirectAgentDriver` trait):**
    - Owns the single connection to `agent-host`, runs continuously on a supervisor-owned task (`R-S6GA7`/`R-CWTPV`)
      even when the helm/laptop is disconnected.
    - Keeps a bounded in-memory structured transcript (fixed byte/event budget comparable to `R-B1E1E`/`R-Q0KMA`) +
      active turn state + pending permission requests + advertised session metadata.
    - Encodes/restores versioned opaque checkpoints into `agent-host` on tokio's blocking pool (`R-A0SMK`), treating
      restored blobs as untrusted (`R-N3SAM`/`R-VTYRT`/`R-4QTDA`) with golden + hostile-blob decode tests.
    - Derives exact `SessionStatus` (`Running`, `Waiting` while a permission request is pending, `Idle`, `Exited`,
      `Error`), updates `last_activity_at` (1-minute quantum `R-RRR6Z`) and `last_work_started_at` (monotonic `R-E9Y4G`,
      reload-safe `R-89R2Z`), emits content-free `SessionsChanged` hints (`R-R609P`), and captures bounded stderr
      never-started error excerpts (last 5 nonblank lines, ≤ 500 bytes, `R-XSS0B`/`R-NB4RF`).
    - Serves `DirectAgentStream` (`Snapshot` + tail + live events + `ReplayComplete`) over `AttachmentLease`,
      maintaining `SessionInfo::terminal_missing` (`R-NMG3V`) and handling `PromptDelivery::Direct` (`R-ZD519`).
  - **Layer 2 (`AcpDriver` implementing `DirectAgentDriver`):**
    - Owned minimal serde types for ACP v1 JSON-RPC 2.0 over NDJSON (zero GPL/git deps, `R-WT484`/`R-M19G2`).
    - `initialize` (`protocolVersion: 1`, `clientCapabilities: { fs: false, terminal: false }` so the agent runs tools
      locally inside its own cwd and cgroup/scope, `R-KT45S`/`R-BN9KY`).
    - Capability-driven `session/new`, `session/resume` / `session/load` (honoring advertised `sessionCapabilities`),
      `session/prompt`, `session/cancel`, `session/set_mode`, `session/set_config_option`, `session/update`
      notifications (text, thought, tool call lifecycle/diffs, plan, available commands, config/mode updates; unknown
      update types rendered as dim `· unhandled <type>` notice, never fatal), and server→client
      `session/request_permission` RPCs (retaining pending RPC IDs across viewer reconnects and supervisor re-adoption;
      explicitly resolving/surfacing any pending permission lost across an `OutputGap` rather than wedging the turn).
    - Mid-session `SetMode`: if the user switches to an unrestricted/bypass mode via `SetMode`, latch observed YOLO
      escalation (`screen_yolo`, `R-X3YRS`/`R-P951M`).
  - **Layer 3 (`AntigravityAcp` adapter):**
    - Applies launch model/effort via `session/set_config_option` and Guarded mode (`auto`/default) via
      `session/set_mode` after `session/new`/`session/resume`/`session/load`.
    - Passes `$farhelm` instructions pointer and blocked-agent instruction via `_meta.antigravity.systemPrompt.append`
      when advertised and `FARHELM_AGENT_INSTRUCTIONS != off` (`R-035YF`/`R-2353K`).
    - Captures conversation ID natively at start (`RestartReadiness::AtStart`, `R-H4XZZ`), delivers initial prompt as
      first `session/prompt`, and supports named `--conversation <ID>` starts via ACP resume/load.
- **Launch shim stdout isolation, managed checkouts, handover/reclaim, Restart, Delete, and shell tabs:**
  - Isolate ACP stdout in the mutable pre-shell / `farhelm internal launch` shim (`dup` fd 1 → fd 3, `dup2(2, 1)` before
    `$SHELL -l -i -c`, then restore `dup2(3, 1); close(3)` right before `exec`ing `agy acp` / wrapper prefix) so
    login-shell rc banners (`R-ZBF29`/`R-0FF8E`) and managed-checkout clone/fetch/post-clone output (`R-74159`, running
    with `GIT_TERMINAL_PROMPT=0`) stream onto `agent-host`'s `stderr` pipe and render as non-interactive notices without
    corrupting ACP NDJSON stdout. Preserve `internal hold` (`R-AB3RT`/`R-PZH2F`), session cgroup/scope (`R-SCDAF`), and
    all guaranteed env vars (`R-FXNS8`..`R-BCPHA`).
  - Reuse `hosts/names.rs`, `hosts/tag.rs` (`HostTag` v1), `hosts/process.rs`, parameterized `hosts/spawn.rs`, and the
    `Live`/`Unavailable`/`Gone` scan classifier for `agent-host` re-adoption and approved `R-7NVTN` orphan startup
    reclaim (mirroring `R-AVBFC`/`R-ZS4XF`, DB-rollback safe, unreadable hosts left alone per `R-3PDFZ`). Give
    `agent-host` launch records under `<state>/launch/` a distinct format header (e.g., `farhelm launch agent-host 1`,
    updating `R-M9NRD` and preserved by `R-CKFZJ`) so Delete, Reload, Restart settle, Pending Restart cleanup, and
    DB-rollback-safe startup reclaim unambiguously resolve `<state>/agents/` vs `<state>/hosts/` even without a DB row.
  - Mirror `host_handover/INTERNALS.md`'s orderly-stop checkpoint, close, and publication-fence invariants
    (`R-1W9X6`/`R-1YFQW`/`R-MMB7S`/`R-CTVCG`) for `DirectAgentRuntime` so supervisor reload/shutdown checkpoints cleanly
    before disconnecting.
  - Restart spawns a fresh `agent-host` (`R-VYRDE`), passes carried-over prior transcript via `initial_snapshot` above a
    subtle separator, resumes via `session/resume` (keeping carried transcript) or `session/load` (rehydrating without
    duplication, falling back to carried transcript on error), and leaves ordinary PTY `terminal-host` shell tabs
    untouched (`R-RS0C3`, `R-HHQBD`, `R-S9BQ7`).
  - Delete settles and stops `agent-host` via launch records under the same 60+60 s budgets and holds natural
    `DirectAgentStream` verdicts until Delete detaches viewers (`R-DCQ1C`..`R-6BWN3`).
- **Deterministic fake ACP e2e suite (in `crates/farhelm-fixtures`, `dist = false`, `R-20YJ5`):**
  - Covers `initialize` + `session/new` + config/mode/systemPrompt injection, login-shell rc stdout noise resilience,
    non-interactive managed checkout streaming, streaming text/thought/tools/diffs/plan, `session/request_permission`
    surviving viewer disconnect AND supervisor kill/restart re-adoption, `OutputGap` overflow recovery, Restart with
    transcript carry-over + `session/resume` / `session/load`, shell-tab coexistence, Stop leaving final transcript
    viewable, Delete reaping all descendants, and `PromptDelivery::Direct`.
- **PR 3 spec & manifest co-changes:**
  - `INTERNALS.md` (`R-7NVTN` approved case, `R-QMPWJ`), `CONTRACT/index.md` (`[[trigger]]` for
    `crates/farhelm-supervisor/src/direct_agent/**` checkpoints), `CONTRACT/durability-and-upgrades.md` (`R-GYJQN` +
    `spec-lore/HISTORY.md` reconciliation per `R-4DGJ9`), `CONTRACT/terminal-core.md` (`R-XSEK7`, `R-6GBV1`, `R-EQ4P1`,
    `R-X38E6`, `R-D454N` + `spec-lore/HISTORY.md` reconciliation for `R-6GBV1`/`R-EQ4P1`/`R-X38E6`),
    `CONTRACT/sessions-restart.md` (`R-4JAN2`, `R-H4XZZ`, `R-A01NM`, `R-TK73X`, plus TUI disambiguation on `R-K9YVJ`/
    `R-JCVYT`/`R-S249S`), `CONTRACT/checkouts.md` (`R-20EX4`, `R-P0G71`), `CONTRACT/session-status-row.md` (`R-2FVZK`,
    `R-X3YRS`).
  - New `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md` (adding `direct-agents` to `implements`,
    documenting orderly-stop checkpoint/close/publication-fence rules, and adding to `SHARED/running-sessions.md`
    `participants`).
  - `crates/farhelm-supervisor/src/store/INTERNALS.md` (`R-SCDD0`, `R-VMF9S`, `R-HSF8C`, `R-D2PVJ`, `R-AK4Y0`),
    `hosts/CONTRACT.md` (`R-12JQZ`, `R-T7E3N`, `R-8570K`, `R-7GRHV`, `R-QQJMH`, `R-CXYPQ`, `R-21907`, `R-2SM19`),
    `launch/CONTRACT.md` (`R-ZBF29`, `R-74159`), `checkouts/CONTRACT.md` (`R-NNCYK`), `installation/CONTRACT.md`
    (`R-AB3RT`, `R-PZH2F`), `service/status/CONTRACT.md` (`R-E37RX`, `R-BDDCN`, `R-GPJJR`, `R-R1Z4Y`, `R-YV3H2`,
    `R-NB4RF`, `R-FFRWB`, `R-30RW7`, `R-8XQ6X`), `service/capture/CONTRACT.md` (`R-X4A5H`),
    `service/core/{CONTRACT,INTERNALS}.md` (`R-AB6EZ`, `R-F9K19`, `R-VE4WN`, `R-RG0ME`, `R-FKKYZ`, `R-K2W85`, `R-ZD519`,
    `R-5AZYG`, `R-G8JK3`, plus manifest honesty `terminal-core`/`direct-agents`/`host_handover`/`host_launch` edges),
    `service/core/host_handover/{CONTRACT,INTERNALS}.md` (`R-ZS4XF`, `R-3PDFZ`, `R-QGMNC`, `R-S9BVK`, `R-AVBFC`,
    `R-0S6R5`, `R-SZKEH`, `R-XA5BZ`, `R-JWCYN`, `R-0P9V7`, `R-ZBTJ4`),
    `service/core/host_launch/{CONTRACT,INTERNALS}.md` (`R-M8Q1Y`, `R-SCDAF`, `R-RDTSP`, `R-HHQBD`, `R-VYRDE`,
    `R-J75PP`, `R-817Q5`/`R-KTME5` + `spec-lore/` reconciliation, `R-C1KZ2`, `R-E956A`, `R-PDDWJ`, `R-HQJ57`, `R-SC37A`,
    `R-SQ6T4`), `service/sweep/CONTRACT.md` (`R-M9NRD`, `R-DCQ1C`, `R-QNMRT`, `R-CKFZJ`, `R-FYA95`, `R-GPRZM`,
    `R-6BWN3`).

### PR 4 — `plan/directly-integrated-harnesses-acp/04-gui-direct-terminal-surface`

Parameterized stream client in `farhelm-helm-client`, GPUI Hybrid B+A+C `MainSurface::DirectAgent`, Launcher & Settings
integration, goldens, GPUI tests, and GUI specs:

- **`crates/farhelm-helm-client/src/terminal.rs`**:
  - Narrowly parameterize the single stream state machine (reconnect ladder, `AttachmentLease`, per-attachment stamps,
    watchdog, replay-idle bound, bounded `EVENT_QUEUE` backpressure, `DetachCode`, `Dial` test seam) over a 2-variant
    codec (`Grid`, `DirectAgent`), keeping `TerminalHandle`/`TerminalEvents` intact and exposing typed
    `DirectAgentHandle`/`DirectAgentEvents`.
- **`crates/gui/farhelm-gui/src/direct_agent/`** (with `CONTRACT.md` and `INTERNALS.md`, claiming `direct_agent.rs` in
  `mixed` `src/`) & **`terminal/set.rs`**:
  - Introduce `MainSurface::{Terminal(Entity<AttachedTerminal>), DirectAgent(Entity<DirectAgentView>)}` inside
    `TerminalSet`, keeping plain-shell PTY tabs as `AttachedTerminal` beside `MainSurface::DirectAgent`.
  - Factor stream-agnostic reconnect-card (`status_card`/`reconnect_line`/`Reconnect now`), `Hold` suppression during
    Restart/Suspend/Delete, detached/refused/protocol-fault red status band + 6-attempt fault ladder, and host-colored
    frame + inert dimming helpers from `terminal/attached.rs` into a small shared module under `terminal/`.
  - Render the settled **Hybrid (B + A + C)** design with standard GPUI monospace layout elements (`TERMINAL_FONT`,
    Ghostty `#282c34` ground, flat zero-padding rows, shared `TextSize` 9..28 pt, ANSI 16 semantic slots, fixed 2-ch
    left status gutter, right-aligned dim stats, collapsible tool/thought drawers with sticky manual fold state, sticky
    turn header with `plan n/m`, pinned permission ask bar directly above the composer leaving a single history record
    line once answered, dim scrollable first-line experimental notice, `· exp` status line, subtle elapsed time on
    active turns, `↓ N new lines` pill when scrolled up, and calm exit/ended state leaving transcript selectable).
  - **Full `R-07RYQ` escaping:** decode and render **every** host/agent-supplied string — both structured controls
    (permission prompts, option labels, tool headers, plan entries, notices, accessible names) AND transcript prose and
    diffs — through `HostText`/`HostSentence` (`R-7KPFS`/`R-BHA03`/`R-V21EK`).
  - **Composer & attachments:**
    - Build on `components::TextInput` (`TextInputState::new_growing` + `TextInput::control_key_bindings`) styled flat
      monospace `#282c34`, inheriting Emacs keys (`R-RSZ8T`), IME, undo (`R-BN6N3`), Edit menu, and `TEXT_FIELD_KEYS`
      protection (`R-QZBPF`/`R-NJ651`); add Enter-submit / Shift+Enter-newline, prompt history (`↑` on first line),
      local `◌ queued` prompt queue while a turn runs (`sending…` slot cleared on `UserPrompt`/replay, obeying
      `R-PXT0D`), `Esc`/`Ctrl+C` turn cancel & queue drop, and draft preservation (`drafts.rs`).
    - Rely on `SessionPane`'s existing capture-phase `R-8XZ82` interaction watcher (do not add a duplicate listener) and
      `focus`'s global `R-REG31` 500 ms post-dialog Escape guard (add a regression test).
    - Permission ask keys: handle bare `y`/`a`/`n`/digits/`↑↓⏎` ONLY in `DirectAgentView`'s key listener (never as GPUI
      keymap bindings in `actions.rs`, honoring `R-AMSNJ`) and only when a permission ask is active, 400 ms have
      elapsed, the composer is empty, and IME `marked_text` is empty; show and accept `Alt+1/2/3` when a draft is
      present; show untruncated command/path/diff; act on frozen rendered option ID.
    - Instantiate `Entity<Attachments>` (`terminal/attachments.rs`) directly for paste/drop & `Paste via file upload`
      (and enable Mac Edit → **Paste via File Upload** in `desktop/menu.rs` while `DirectAgentView` has focus,
      `R-Q3Z6C`), rendering uploaded host paths as deletable chips in the composer sent via `SendPrompt.attachments`.
  - **Markdown, selection, links, clock & file paths:**
    - Styled monospace markdown (bold/colored headings, faint code-block well) + lightweight multi-row selection
      (honoring `R-D132T` drag-copy on release, `R-W4PPP`/`R-KNSJK` keyboard transcript scrolling, and
      `R-SCPF4`/`R-43P5B` shared one-second clock for turn elapsed time) and WYSIWYG copy using Farhelm's tracked
      clipboard write helper (so `R-1JGRX` cancels pending file-contents copies; collapsed row copies summary, expanded
      copies content, gutter excluded; `Cmd+C` / `Ctrl+Shift+C`).
    - Reuse `farhelm-grid-model` URL/path tokenizers (`links.rs`, `paths.rs`) opening web links unconditionally on click
      (`R-VSRPH`/`R-MMYJW` scoped to PTY terminals) with `disclosure` popover + link-label honesty (`R-458GX`/`R-PZBP1`/
      `R-QFVNG`), and minimally decoupled `FileLinks` (`LinkRange::{Grid, Span}`) for `CONTRACT/file-links.md`
      hover-stat/download parity.
- **Launcher, Session details bar, Settings, and Welcome:**
  - `harness.rs` & `launcher/`: show `Antigravity (ACP) · experimental` chip/search result and selection notice; omit
    `Custom` permissions; keep `Guarded`, `YOLO`, model, effort, `Wrapper prefix`, managed checkout, `--conversation`,
    and initial prompt; exclude `Antigravity (ACP)` from the Command-tab "Declared agent type" dropdown.
  - `session_pane/details.rs` & `terminal/set.rs`: show `exp` chip on `Agent` tab inside the tab button or wrapped in
    `desktop::title_band::claims_presses` (`R-656ZK`, zero steady-state height loss `R-HD5JQ`, preserving 650 px top-row
    fit `R-57121`), and show compiled `agy acp` plus ACP-configured model/effort/mode in the details bar
    (`R-X68AF`/`R-SEM24`).
  - `settings/`: add dedicated **Settings → Agents → Antigravity (ACP)** page (`R-AP3N5`) explaining experimental status
    and that no hook or workspace-trust setup is needed; Settings → Notifications → Blocked agents automatically names
    `Antigravity (ACP)` (`R-0QJFB`).
  - Omit `Antigravity (ACP)` from empty-fleet Welcome pane (`R-TSY1J` exception).
- **Tests & goldens:**
  - GPUI unit tests covering `R-07RYQ` BiDi/control escaping in both permission prompts and transcript prose/diffs, 400
    ms permission type-through guard + empty-composer vs draft `Alt+1/2/3`, `R-REG31` post-dialog Escape guard not
    cancelling an active turn, local prompt queueing & cancel, fold persistence & WYSIWYG copy, attachment chip upload &
    removal, and launcher/Settings/Welcome visibility. Update affected GPUI goldens.
- **PR 4 spec & manifest co-changes:**
  - `CONTRACT/terminal-core.md` (`R-G77EW`, `R-E29QB`, `R-869QJ`), `CONTRACT/terminal-tabs.md` (`R-K1MAG`),
    `CONTRACT/session-view.md` (`R-0BN45`, `R-RSRBF`, `R-KXZG3`, `R-TSY1J`), `CONTRACT/session-status-row.md`
    (`R-X68AF`, `R-PE5YE`, `R-SEM24`), `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/attachments.md` (`R-PGWZB`,
    `R-E2PP7`, `R-DMFXM`, `R-MV5XQ`, `R-Q3Z6C`, `R-ZQQ17`, `R-FSQB0`), `CONTRACT/terminal-links.md` (`R-VSRPH`,
    `R-MMYJW`), `CONTRACT/keyboard-focus.md` (`R-Y35VV` + `spec-lore/` reconciliation),
    `CONTRACT/desktop-chrome-and-ui.md` (`R-RSZ8T`, `R-QZBPF`), `CONTRACT/templates-quick-launch.md` (`R-NJ651`).
  - `crates/farhelm-helm-client/CONTRACT.md` (`R-GTBE3`, `R-FCWQN`, `R-GRV1B`, `R-MSPRF`, `R-NVPBC`, add `direct-agents`
    to `implements`), new `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md` (adding `direct-agents` to
    `implements`), `crates/gui/farhelm-gui/src/terminal/{CONTRACT,INTERNALS}.md` (`R-WZMRH`, `R-6YTCT`, `R-P79B4`, add
    `direct-agents` to `implements`), `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-AMSNJ`, `R-C6Q1P`, `R-VDCN9`,
    `R-TWPXK`), `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-2JEE1`),
    `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-H800G`), `crates/gui/farhelm-gui/src/settings/CONTRACT.md` (add
    `harness-antigravity` and `direct-agents` to `implements`), `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`
    (`R-RXT95`), `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md` (manifest honesty `implements`/`depends`).

### PR 5 — `plan/directly-integrated-harnesses-acp/05-docs-and-todo`

Documentation sync, website manifest mapping, changelog fragment finalization, and `TODO.md` cleanup:

- Update every mapped docs page affected by the spec edits (incidental in unattended run per `website/AGENTS.md` — start
  no preview server and list every changed page in the report):
  - `website/src/content/docs/docs/agents/antigravity.md`
  - `website/src/content/docs/docs/agents/index.mdx`
  - `website/src/content/docs/docs/how-it-works/agent-hook-injection.md`
  - `website/src/content/docs/docs/how-it-works/the-pieces.md`
  - `website/src/content/docs/docs/how-it-works/what-survives-what.md`
  - `website/src/content/docs/docs/how-it-works/security-model.md`
  - `website/src/content/docs/docs/using/start-a-session.mdx`
  - `website/src/content/docs/docs/using/work-in-a-session.mdx`
  - `website/src/content/docs/docs/using/stop-restart-resume.mdx`
  - `website/src/content/docs/docs/using/new-terminals.md`
  - `website/src/content/docs/docs/using/settings.md`
  - `website/src/content/docs/docs/using/keyboard-shortcuts.mdx`
  - `website/src/content/docs/docs/using/approve-agent-requests.md`
  - `website/src/content/docs/docs/using/manage-hosts.mdx`
- Update `website/CONTRACT.md` `[[docs]]` mappings to include `direct-agents`.
- Update PR 2's changelog fragment under `releasing/changelog.d/` if anything user-facing drifted from the plan's
  release note, and remove the covered `## Near term` entry (`Support directly integrated harnesses (e.g., via ACP).`)
  from `TODO.md`.

## Scope reassessment

Before implementing a substantial departure from the outline above — such as adding a new parser, compatibility layer,
recovery protocol, a new mechanism that duplicates an existing one, or a generalization the outline did not plan, or
after repeated corrective reviews of the same component — run a fresh-context review at the executing session's own
model and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). Apply the unattended decision boundary below. Give any
same-model sub-agent bounded units within the outline; unapproved new mechanisms are outside its task and must be
reported back unimplemented rather than built to satisfy completion.

## Checkout, resume protocol, execution mode, and watchdog

### Checkout check (first action)

This goal runs inside the checkout the executing session runs in — the nearest Git worktree or jj workspace containing
the session's working directory. Confirm that one of its remotes points at GitHub repository `scode/farhelm` (comparing
host, owner, and name, SSH or HTTPS, with or without `.git`). If not, stop before the resume protocol, write nothing
(the log included), and report the error. All repository paths in this file are relative to that checkout's root.

### Resume protocol

Right after the checkout check, resolve the plan's record directory with
`cargo xtask records path plan/directly-integrated-harnesses-acp` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log. Invoke the `agent-resumeable` skill with that resolved `log.md` path: if
`log.md` already exists, read all of it, cross-check against GitHub (`plan/directly-integrated-harnesses-acp/*` PRs are
authoritative for what was pushed) and local jj state, and run the resume check (`plans/.agents/executing.md`,
"Executing one plan", step 7); if it does not exist, this is a fresh start.

### Execution mode

Explicit **no-workhorse mode** (if `scode-galaxy-brain` is active, this goal file is the express instruction to stop
it):

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than its own, and
  never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point.
- Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
  costing quality (concurrent writers may use separate worktrees or jj workspaces and merge back; the executing agent
  still owns the `jjstack` stack and every PR; launch via native sub-agent or `$scode-harness-shellout`).
- Exempt from any no-delegation rule: the per-PR review gate (demanded model/effort below), the mandatory PR 1 dedicated
  dual protocol-permanence reviews (`gpt-6.2-sol` high AND `Opus 5.5` high), the scope reassessment review (executing
  session's own model and effort), and every fresh-context read-only native sub-agent required by `plans/AGENTS.md`,
  "Sub-agents this file requires" (the resume check, cold reads of Blocked questions and reports, and the mandatory
  spec-compliance reviews).

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` resource watchdog (script
at `scripts/watchdog` inside the `scode-build-goal` skill directory, resolved with `realpath` at run time; requires
`deno` — without `deno`, launches pause as a dead monitor). Put its status file at
`farhelm-plan-directly-integrated-harnesses-acp-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files", never inside the `plan/directly-integrated-harnesses-acp` record
directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file,
the executing session's scratch directory, and any worktree or build directory on another filesystem, at a 60-second
interval with default alert levels (filesystem under 5 GiB free, or under a quarter when smaller than 20 GiB, or under
10% while under 20 GiB; memory including cgroup limit under 10% available while under 4 GiB).

- **Verification:** Before starting the real monitors in each session, prove the delivery mechanism on throwaway status
  files in the scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`, killing the sampler `pid`
  reports an exit, `--stall-after 2` with an observer armed first delivers `STALE`), then stop the throwaway runs.
- **Claude Code:** Run `watchdog observe --status <file>` and `watchdog sample --status <file> --path <dir>...` under
  two Monitors at 30-minute timeout, keeping them paired on re-arm (observer first, then `check`).
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` through
  `skillette-codex-wake-on-exit`, then run `check`.
- **Fallback:** If neither mechanism is available or verification fails, log it, run the sampler in the background, and
  run `watchdog check --status <file>` before every workload launch and at natural boundaries.
- **Acting & lifecycle:** On `ALERT`/`WORSE` or failed `check`, pause launches and reclaim run-owned build/worktree
  space until `check` passes (or record a blocker if nothing owned can free enough). On `STALE`/`ERROR`/dead sampler,
  pause launches until monitoring is restored and `check` passes. Reconcile any live earlier session's sampler on
  resume, log handles/paths/mechanism, and stop owned monitors when closing.

## PR discipline, validation, and review gates

- **Stack and bookmarks:** Base the stack on `main@origin` (or the plan's own open PRs on resume, per
  `plans/.agents/executing.md`, step 6), never on another plan's PRs. Use `jjstack` with bookmarks
  `plan/directly-integrated-harnesses-acp/<nn>-<short-name>`. Keep all PRs as drafts; never mark ready and never merge.
  Restructure existing PR commits rather than stacking corrections on top. Never edit anything under `plans/`. Before
  every bookmark push, follow the `queue status` claim-id fence (`plans/.agents/executing.md`, step 9).
- **Conventions:** Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests
  and validation"), `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` (supplying
  `.agents/test-authoring.md` verbatim to the reviewer for PRs changing tests or fixtures). Run
  `python3 -B scripts/spec-for check`, `python3 scripts/check-crate-layering.py`,
  `python3 releasing/check-changelog.py format`, `dprint check`, `python -B scripts/check-test-sleeps.py` (when Rust
  tests change), and targeted cargo/e2e/GPUI golden tests through `python3 scripts/record-test-run.py`.

### Mandatory PR 1 dedicated dual protocol-permanence review (explicit demand)

Before finishing **PR 1 (`01-agent-host`)**, in addition to the standard Opus 5.5 high PR review gate below, launch
**two** independent fresh-context reviewers — one on **`gpt-6.2-sol` at high effort** and one on **`Opus 5.5` at high
effort** (natively or via `$scode-harness-shellout`; do not hardcode a launch command) — each writing to its own private
findings file in the executor's scratch directory, given the repo root, PR 1 commit range/bookmark,
`crates/terminal-host/SPEC.md` for reference, and this dedicated permanence charter:

> Review `crates/agent-host`, its wire protocol, framing, child `Spawn` spec, client tag, checkpoint envelope, and
> socket/entrypoint contract exclusively for **protocol permanence**. Identify: (1) any unnecessary mechanism, field,
> flag, option, or coupling that increases the probability of having to change the `agent-host` protocol in a
> backwards-incompatible way in the future; and (2) anything genuinely necessary whose current design shape makes future
> incompatible upgrades — or even avoidable backwards-compatible upgrades — more likely than strictly required. The goal
> is that shipped `agent-host` processes keep running across years of supervisor updates without ever forcing users into
> disruptive restarts that interrupt live agent state (same permanence bar as `crates/terminal-host`). Report concrete
> findings most severe first with quoted code/spec text, the exact future-evolution hazard, and the minimal change that
> removes or isolates it; edit nothing and touch no VCS state.

Reconcile and address every valid permanence finding from both reviewers (and re-run the affected reviewer(s) after any
material wire/spec change) before finishing PR 1. Record both reviewers' findings summaries and resolutions in the
working log and delivery report.

### Per-PR review gate (explicit demand, every PR 1–5)

Before finishing each PR, launch a fresh-context **Opus 5.5** reviewer at **high** effort (natively or via
`$scode-harness-shellout`; do not hardcode a launch command) with no other context besides the repo root, commit
range/bookmark, private findings file in the executor's scratch directory, `.agents/test-authoring.md` verbatim when
tests/fixtures change, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.
> Address what it finds before moving on.

## Decision logging, unattended fallback, and done criterion

- Log consequential implementation decisions in the working log with a scannable `DECISION` label and the alternatives
  considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no direct
  questions, no harness question tool, no optional menus or offers. Decide routine implementation forks within agreed
  scope and log them as `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or
  unlisted rule change that needs the maintainer blocks per `plans/.agents/executing.md`, "Executing one plan", step 10.
  Things the maintainer should know and optional follow-ups go into the delivery report as statements.
- **Done criterion:** Every PR in the stack exists as a draft on `plan/directly-integrated-harnesses-acp/*`, PR 1 has
  passed its mandatory dedicated dual protocol-permanence review (`gpt-6.2-sol` high AND `Opus 5.5` high), every PR has
  passed its Opus 5.5 high review gate, the execution-time spec-compliance reviews pass with no unresolved findings, and
  the latest `## Decisions` entry (if any) is satisfied. Delivering the report is the executor's closing step
  (`plans/.agents/executing.md`, step 11), not part of this goal.

## Spec compliance

Run the execution-time spec-compliance review (`.agents/spec-compliance-review.md`) per `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11: before the push that first carries any spec edit (PRs 1–5 all edit specs), and on
the whole stack from its base on `main@origin` to its tip before delivery. Any rule change not listed below that needs
the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block (step 10).

### Must honor

- `INTERNALS.md`: `R-QDBET`, `R-5HAG9`, `R-48XTJ`, `R-S6GA7`, `R-CWTPV`, `R-PKF9T`, `R-6DMQT`, `R-KT45S`, `R-YNDD0`,
  `R-R73TB`, `R-JF35D`, `R-AZJV7`, `R-RVEBF`, `R-RJVZX`, `R-WT484`, `R-8YPZK`, `R-973H7`, `R-NVVVC`, `R-F64VS`,
  `R-4DGJ9`.
- `CONTRACT/global.md`: `R-S2AWK`, `R-D81RN`, `R-GQR9N`, `R-AXJCJ`, `R-KJ5VF`, `R-0GZCQ`, `R-X0VQ2`, `R-GQKEJ`,
  `R-DCCV6`, `R-2N1JJ`, `R-CZJE4`, `R-S4PS3`, `R-039HR`, `R-3EAYV`, `R-6HYTC`, `R-EF0DR`, `R-0T985`, `R-569FE`,
  `R-BN9KY`, `R-7RVP9`, `R-X654M`, `R-9TEP1`, `R-RKENV`.
- `CONTRACT/durability-and-upgrades.md`: `R-RGH57`, `R-X1JQC`, `R-5519D`, `R-4EKRW`, `R-T1RQ1`, `R-5CS5T`, `R-RATX7`,
  `R-8D35C`, `R-2DFP2`, `R-W0R12`, `R-M2A6W`, `R-0776A`, `R-7H7DZ`, `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-7J8AC`,
  `R-W79B6`, `R-K25S1`.
- `CONTRACT/terminal-core.md` & `CONTRACT/terminal-tabs.md`: `R-H9Y9G`, `R-J1KKS`, `R-SQK2W`, `R-64VZZ`, `R-Y77ME`,
  `R-8DYB5`, `R-QHKAV`, `R-1G35Z`, `R-WQ1JJ`, `R-0VDWM`, `R-7V91N`, `R-688BZ`, `R-XSS0B`, `R-7BF1B`, `R-1S5V7`,
  `R-CQ5K5`, `R-A2QJ0`, `R-FA3JX`, `R-25MYT`, `R-X59H1`, `R-7VNHE`, `R-BGYHC`, `R-QT6HH`, `R-F6GJV`, `R-QX3VH`,
  `R-X2Z4P`, `R-13JEK`, `R-DR3QM`, `R-W8CDF`.
- `CONTRACT/agent-integration.md`: `R-HSP22`, `R-GK71Z`, `R-4MQ7F`, `R-4ANQM`, `R-RW2D3`, `R-035YF`, `R-2353K`,
  `R-ZWYMS`, `R-VPWKV`, `R-EM332`, `R-X67KB`, `R-J5SR4`.
- `CONTRACT/agent-cli-core.md`, `CONTRACT/agent-cli-approvals.md`, `CONTRACT/agent-cli-environments.md`: `R-W3QEM`,
  `R-WF3TF`, `R-XX7N9`, `R-ZNH3T`, `R-JWP00`, `R-5T1E8`, `R-6HYAQ`, `R-8C1PK`, `R-8TVE4`, `R-AWCHE`, `R-BT402`,
  `R-6FCWV`.
- `CONTRACT/launch-agent-options.md`, `CONTRACT/launcher-composer.md`, `CONTRACT/launcher-flow.md`,
  `CONTRACT/harness-custom.md`, `CONTRACT/templates.md`, `CONTRACT/templates-quick-launch.md`: `R-65SFS`, `R-EGCND`,
  `R-KRCHY`, `R-ERPMS`, `R-A2100`, `R-BCYZQ`, `R-QJB3P`, `R-53A55`, `R-N4N6K`, `R-79PS0`, `R-58YZZ`, `R-XB084`,
  `R-SBTHP`, `R-8RFZD`, `R-2456G`, `R-5RZZ4`, `R-RMC2Y`, `R-XTM9M`, `R-KQFHG`, `R-QGM1Z`, `R-6PJ1J`, `R-NDFEJ`,
  `R-YA7TT`, `R-B42JS`, `R-XJ5AA`, `R-1QBY8`, `R-V6G9Y`, `R-M95NG`, `R-W3WBW`, `R-Y0FQK`, `R-F8ZQN`, `R-W7PNN`,
  `R-T8V44`, `R-MHZA5`, `R-RJXW9`, `R-RCSSY`, `R-7TR73`, `R-89C82`, `R-ZHZ9W`, `R-T7A0N`, `R-EYQVX`, `R-6HS4Y`,
  `R-ZVB57`, `R-YPHS5`, `R-9RDJC`, `R-BFTM7`, `R-5QZ93`, `R-0S4WZ`, `R-DA72H`, `R-S5F31`, `R-W2PMD`, `R-8TTK1`,
  `R-RP52A`, `R-DSP39`, `R-94924`, `R-W7W3F`, `R-SNQ66`, `R-DBRVK`, `R-HMNHB`, `R-4TAWW`.
- `CONTRACT/session-view.md`, `CONTRACT/session-list.md`, `CONTRACT/session-status-row.md`,
  `CONTRACT/sessions-restart.md`, `CONTRACT/sessions-delete.md`, `CONTRACT/process-cleanup.md`,
  `CONTRACT/destructive-consent.md`, `CONTRACT/host-operation-waits.md`, `CONTRACT/notifications-notices.md`: `R-5H8MK`,
  `R-G7VND`, `R-7HFD2`, `R-ZW3YM`, `R-S4T8H`, `R-2ASCV`, `R-5Z5D9`, `R-08DR0`, `R-WHJ9X`, `R-58N4A`, `R-48MNQ`,
  `R-81NFE`, `R-3TSBX`, `R-57121`, `R-46TP5`, `R-1DHJ0`, `R-C34JG`, `R-CTR2H`, `R-RDWSH`, `R-F7DP1`, `R-HD5JQ`,
  `R-PKGSY`, `R-2RQ74`, `R-13BRV`, `R-PFCSP`, `R-8TS0Q`, `R-B2FTA`, `R-MYHGM`, `R-D7JN9`, `R-Q8MNT`, `R-RS0C3`,
  `R-2S4A6`, `R-5JTFV`, `R-AHMF8`, `R-ZHVGQ`, `R-2AHS7`, `R-6EZDQ`, `R-YQ043`, `R-V41AF`, `R-WTDKM`, `R-A2RY0`,
  `R-W1MDY`, `R-K3WPG`, `R-PAD9D`, `R-MSEN9`, `R-9BG71`, `R-T55JR`, `R-A4QZ1`, `R-CR7XB`, `R-BTHWQ`, `R-N7GHQ`,
  `R-R9RPJ`, `R-1QVQG`, `R-F7JYD`, `R-C7QWK`, `R-QCJFR`.
- `CONTRACT/file-links.md`, `CONTRACT/open-url-and-tunnels.md`, `CONTRACT/terminal-links.md`, `CONTRACT/attachments.md`,
  `CONTRACT/helm-connection.md`, `CONTRACT/settings-and-preferences.md`, `CONTRACT/keyboard-focus.md`,
  `CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/environments-*.md`: `R-0XTTT`, `R-57YR9`, `R-N67K8`, `R-017WP`,
  `R-F53V8`, `R-KBW56`, `R-M5XPE`, `R-FAJVX`, `R-N7S0F`, `R-EDXZZ`, `R-3RJ9Q`, `R-6NG78`, `R-XH6XQ`, `R-E25N5`,
  `R-1JGRX`, `R-NY7J3`, `R-S05N7`, `R-6WGM2`, `R-XRKHP`, `R-M10FN`, `R-9XT34`, `R-S89FH`, `R-EAST9`, `R-RN9SB`,
  `R-6D18Q`, `R-D132T`, `R-TASG4`, `R-3FK26`, `R-Y6G4A`, `R-EFMN6`, `R-7RPY1`, `R-2VP7A`, `R-ZT4FW`, `R-9A5T9`,
  `R-6KW0W`, `R-3N6VC`, `R-A24HN`, `R-FGZ0Q`, `R-49MEY`, `R-EDBS2`, `R-DYVZK`, `R-8QVF2`, `R-632BV`, `R-WP6AH`,
  `R-W5BYY`, `R-E2H8W`, `R-E830M`, `R-97RYH`, `R-HTCR3`, `R-PT9X1`, `R-RPC8S`, `R-J5DDH`, `R-YDC47`, `R-TQH4R`,
  `R-KD04V`, `R-JF0J0`, `R-D7EJM`, `R-QSAZ4`, `R-6R5W6`, `R-FF3JB`, `R-A39SS`, `R-AP3N5`, `R-N04HD`, `R-JTDBW`,
  `R-ZQNZD`, `R-R6TZG`, `R-1AA63`, `R-8E0C9`, `R-GF2M4`, `R-S0XCJ`, `R-QTNR6`, `R-KE5VJ`, `R-RVVD7`, `R-CAC7H`,
  `R-9K1CK`, `R-REG31`, `R-M8STH`, `R-DK175`, `R-W4PPP`, `R-VZAZZ`, `R-M5CSB`, `R-VM3S6`, `R-X3S14`, `R-JV4T2`,
  `R-SSWX3`, `R-WTM2M`, `R-KBCWJ`, `R-NV6YA`, `R-8SP9C`, `R-4J7VJ`, `R-DQXPF`, `R-01W00`, `R-MQEMM`, `R-865TB`,
  `R-CEJ97`, `R-QNERE`, `R-NE49M`.
- `crates/CONTRACT.md`, `crates/INTERNALS.md`, `crates/farhelm-common/CONTRACT.md`,
  `crates/terminal-host/{SPEC,CONTRACT}.md`, `crates/SHARED/agent-credentials.md`, `SHARED/test-automation-bridge.md`:
  `R-F84Q2`, `R-20YJ5`, `R-C3KTG`, `R-07KG1`, `R-9ET1B`, `R-PYF94`, `R-8F135`, `R-3P6FJ`, `R-M19G2`, `R-MVW53`,
  `R-EPFWC`, `R-66XZH`, `R-906SP`, `R-57NB0`, `R-MAH6H`, `R-X6EM7`, `R-AY60M` (leave `crates/terminal-host` completely
  untouched), `R-12NBF`, `R-0WZT4`, `R-TJG0J`.
- `crates/farhelm-proto/**`, `crates/farhelm-helm/**`, `crates/farhelm/**`: `R-5MTN3`, `R-AF6SM`, `R-KMQPJ`, `R-GHG95`,
  `R-BHMV9`, `R-62WE3`, `R-0V1J5`, `R-069ZK`, `R-YNFPR`, `R-K81QC`, `R-SC433`, `R-A265B`, `R-NVBSA`, `R-0QZ1T`,
  `R-PSX9S`, `R-C8037`, `R-AF06S`, `R-CHFBM`, `R-TM18F`, `R-E8PAW`, `R-B9GGV`, `R-D8EV6`, `R-HXE7S`, `R-1ARWD`,
  `R-0FJN8`, `R-29ZYE`, `R-89FMC`, `R-Q543M`, `R-1JE66`, `R-4W7XQ`, `R-MH24P`, `R-Q190K`, `R-EQTSB`, `R-MWNX1`,
  `R-05AM3`, `R-AZKKN`, `R-53JY9`, `R-M72RW`, `R-0MJYJ`, `R-HX6HR`, `R-59V36`, `R-D243J`, `R-NK265`, `R-6QE7B`,
  `R-2VD3M`, `R-NZB2S`, `R-JB7V7`, `R-0BF8P`, `R-X51GJ`, `R-1MZQ5`, `R-P8B0C`, `R-4X5BZ`, `R-BK5AV`, `R-YPZ4N`,
  `R-XZ82Q`, `R-33B77`, `R-Y7NHS`, `R-43TD4`, `R-86HKJ`, `R-JEEEJ`, `R-85V5V`, `R-2MM5W`, `R-QT4W7`, `R-D3VHJ`,
  `R-7MAKJ`, `R-2VW0Z`, `R-66338`, `R-F0H4X`, `R-898GY`, `R-QFYPG`, `R-P9FQE`, `R-GYDYA`, `R-6CE4M`, `R-SRMYE`,
  `R-NGYDM`, `R-7NBWR`, `R-QT6FT`, `R-M1NZM`, `R-YVY2M`, `R-VD530`, `R-8HBF7`, `R-HC5E9`, `R-BT1JW`, `R-02HMA`,
  `R-JXKJC`, `R-NW1CY`, `R-Q21HW`, `R-28TJF`, `R-0M53W`, `R-ZZXEG`.
- `crates/farhelm-supervisor/**`: `R-BPV4V`, `R-MD34X`, `R-W1XCE`, `R-3374B`, `R-NCDCD`, `R-KF45V`, `R-E26KG`,
  `R-TSAJ6`, `R-2BWZ4`, `R-SS40A`, `R-B2T5W`, `R-Y439T`, `R-EXVER`, `R-KQHJK`, `R-SMVSX`, `R-4TBST`, `R-A0SMK`,
  `R-NNGTQ`, `R-PXT0D`, `R-6EKEX`, `R-WQRM7`, `R-46B1R`, `R-MT8AT`, `R-N72GW`, `R-S9BQ7`, `R-FXNS8`, `R-EMBB6`,
  `R-HV33S`, `R-ND8DR`, `R-ZVWEX`, `R-SQYV8`, `R-BCPHA`, `R-MV2N4`, `R-HWJTJ`, `R-7W50T`, `R-V9P78`, `R-R609P`,
  `R-MQYER`, `R-AR0S4`, `R-NMG3V`, `R-RRR6Z`, `R-2Y4WV`, `R-89R2Z`, `R-E9Y4G`, `R-AY3K9`, `R-DDMCR`, `R-N3SAM`,
  `R-VTYRT`, `R-4QTDA`, `R-B1E1E` (durability/memory-bound pattern).
- `crates/farhelm-helm-client/**` & `crates/gui/**`: `R-APDH7`, `R-VJ8GN`, `R-EKDXV`, `R-NBRS5`, `R-NGDBY`, `R-PZBP1`,
  `R-458GX`, `R-QFVNG`, `R-1CA9Z`, `R-T2TN6`, `R-Z4SXM`, `R-Q6PFX`, `R-4K6V3`, `R-8MRC4`, `R-S6WTM`, `R-MMSW3`,
  `R-G645K`, `R-WRGZB`, `R-6ZC3N`, `R-7S9W2`, `R-WTHDF`, `R-F7X9C`, `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-V21EK`,
  `R-N9C6S`, `R-95RYK`, `R-NJES0`, `R-1A6DV`, `R-EC8PY`, `R-KNSJK`, `R-2ZY9Q`, `R-ZXHK1`, `R-BN6N3`, `R-BB5SS`,
  `R-CEG08`, `R-S3PJN`, `R-7KSHE`, `R-J71VR`, `R-XBPQ5`, `R-GTEKC`, `R-8GH0R`, `R-VWZ6A`, `R-BKMZE`, `R-R3P45`,
  `R-834EB`, `R-ZTWH0`, `R-9ZHBH`, `R-3G09N`, `R-B73XR`, `R-MRDFC`, `R-X7RG1`, `R-RWZ0K`, `R-X9JFN`, `R-GZTRS`,
  `R-YNWCW`, `R-F4JWS`, `R-48FS7`, `R-CYFE7`, `R-DT3YT`, `R-A8JR4`, `R-CA47T`, `R-BQP53`, `R-0Y33Y`, `R-11XY6`,
  `R-WKF9D`, `R-PFA82`, `R-XC6EG`, `R-TA0MY`, `R-EKCCH`, `R-J76YW`, `R-30C28`, `R-XBJDM`, `R-PQZHY`, `R-NY4Y2`,
  `R-1ASHS`, `R-6HJWY`, `R-A84PB`, `R-MGAHC`, `R-QN2WF`, `R-2K6VH`, `R-WNZFC`, `R-KG94Z`, `R-4HZHE`, `R-VRV5Q`,
  `R-K76XK`, `R-NQFDG`, `R-Z88Y9`, `R-04JD0`, `R-7V1TS`, `R-HS80C`, `R-PZMVY`, `R-KA8SW`, `R-E8249`, `R-MFT3Y`,
  `R-2ZPSB`, `R-VKBN0`, `R-EY9J7`, `R-6S398`, `R-TBNWK`, `R-T7TEN`, `R-2KSKJ`, `R-XK5ZE`, `R-656ZK`, `R-SCPF4`,
  `R-43P5B`.

### Must change

#### Product-part rules and approval-conditioned rules (all explicitly approved by the maintainer on the planning questions page)

1. **`R-7NVTN`** (`INTERNALS.md`, maintainer-confirmed 2026-10-20 — PR 3):
   - Current: Approved start-up sweeps cover `terminal-host` startup reclaim (`R-AVBFC`) and three other listed cases.
   - Approved: Add `agent-host` orphan startup reclaim (mirroring `R-AVBFC`/`R-ZS4XF`, DB-rollback safe, unreadable
     hosts left alone per `R-3PDFZ`) to `R-7NVTN`'s approved start-up sweeps; record reconciliation in
     `spec-lore/HISTORY.md` (`R-4DGJ9`).
2. **`R-B9WN9`**, **`R-VVQ91`**, **`R-Y06B7`** (`CONTRACT/global.md` — PR 2):
   - Current: v1 non-goals exclude prompt composer/message abstraction; ACP may come later without displacing raw
     terminal mode; a session has a main terminal; supervisor owns terminals.
   - Approved: Experimental directly integrated harnesses (starting with ACP) provide a terminal-styled structured
     surface and local prompt editor alongside — and never displacing — raw terminal mode (message wrappers over raw PTY
     terminals remain a non-goal); a session's main surface is either a main PTY terminal or a direct-agent surface
     backed by an `agent-host`, both owned by the supervisor with optional PTY shell tabs.
3. **`R-G77EW`**, **`R-E29QB`**, **`R-XSEK7`**, **`R-6GBV1`**, **`R-EQ4P1`**, **`R-X38E6`**, **`R-869QJ`**,
   **`R-D454N`** (`CONTRACT/terminal-core.md` — PR 3/PR 4) and **`R-K1MAG`** (`CONTRACT/terminal-tabs.md` — PR 4):
   - Current: Real TUI is the only surface, no composer, every session runs in a terminal host, `Shift+Enter` is
     `ESC CR` in every tab, terminal programs always get `TERM*`, main tab shows real TUI.
   - Approved: Scope these rules to raw PTY terminals and shell tabs; direct-agent sessions run in an `agent-host`
     process (same non-interface implementation-detail stance as `R-6GBV1`/`R-EQ4P1`/`R-X38E6`) and render the
     experimental direct-agent surface (with `Shift+Enter` inserting a newline in the local prompt editor) while keeping
     ordinary PTY shell tabs in the same working directory.
4. **`R-9PXZ6`**, **`R-FN3KM`**, **`R-KPPX6`**, **`R-VH2PB`**, **`R-XCQ5R`**, **`R-SF10P`**, **`R-B7TTN`**,
   **`R-ANJE2`**, **`R-V10HW`**, **`R-0QJFB`**, **`R-WZ1M0`** (`CONTRACT/agent-integration.md` — PR 2):
   - Current: Name "Antigravity" unqualified for workspace-trust-only status, no approval waiting, opt-in persistent
     hooks, and no instructions pointer; instructions pointer delivered only via hooks; blocked-agent list omits
     `Antigravity (ACP)`.
   - Approved: Qualify TUI status/hook rules to `Antigravity` (TUI); extend instructions-pointer and blocked-agent
     delivery (`R-ANJE2`, `R-V10HW`, `R-0QJFB`, `R-WZ1M0`) to cover direct-integration system-prompt delivery (honoring
     `FARHELM_AGENT_INSTRUCTIONS=off`) and include `Antigravity (ACP)`.
5. **`R-EJJFQ`–`R-F9NYV`** (`CONTRACT/harness-antigravity.md` — PR 2):
   - Current: Single TUI Antigravity harness (`agy` flags, `--settings` trust, persistent hook capture, trust-only
     Waiting).
   - Approved: Scope existing TUI rules to `Antigravity` (TUI); add `Antigravity (ACP)` rules beside them (`agy acp`,
     protocol model/effort/Guarded mode via ACP, YOLO `--dangerously-skip-permissions`, no `Custom` flags,
     `Wrapper prefix` kept, initial prompts as first ACP turn, `--conversation <ID>` named starts via ACP resume/load,
     exact Waiting on ACP asks, native capture & resume, `_meta.antigravity.systemPrompt.append` instructions, no
     persistent hooks or `--settings` trust).
6. **`R-GGZXH`**, **`R-ANTM3`**, **`R-98DHP`**, **`R-PZTP9`**, **`R-0WA5C`** (`CONTRACT/launch-agent-options.md`),
   **`R-5N5HH`** (`CONTRACT/launcher-composer.md`), and **`R-26DT9`**, **`R-EA1D2`**, **`R-CYK8Y`** + new Command-launch
   refusal rule (`CONTRACT/agent-cli-launch.md` — PR 2):
   - Current: Ten built-in agent types; Guarded compiles to CLI flags; shared model IDs are ambiguous without a harness;
     initial prompts list omits `Antigravity (ACP)` and assumes literal argv; Command launches forbid only shells
     (`R-8TXJ4`).
   - Approved: Eleven built-in agent types (adding experimental `Antigravity (ACP)`); Guarded may compile to a protocol
     mode; experimental direct variants sharing a primary harness's model catalog do not make unprefixed model/family
     selection ambiguous (`Antigravity` TUI remains the unprefixed owner); add `Antigravity (ACP)` to `R-26DT9` and
     cover protocol-level initial prompt delivery in `R-EA1D2`; refuse `antigravity-acp` as a Command-launch declared
     agent (paralleling `R-8TXJ4`).
7. **`R-Q5K2X`**, **`R-QD59H`**, **`R-EKYNT`**, **`R-Y27QW`**, **`R-0Z8G0`**, **`R-TG9PR`**, **`R-1R3C6`**
   (`CONTRACT/session-creation.md` — PR 2) and **`R-0B625`** (`CONTRACT/sessions-lifecycle.md` — PR 2):
   - Current: Resume uses CLI flags with `{conversation}`; selector is literal argv with no existence check; initial
     prompt is in start argv; Command launch agent type excludes only shells; `Restart with` requires stored resume
     command.
   - Approved: Extend to direct-integrated launches: protocol-level resume without CLI `{conversation}` flags,
     `--conversation <ID>` via ACP resume/load, initial prompt as first ACP turn, `Wrapper prefix` supported with stdout
     isolated, Command launches refuse direct-integrated agent kinds, and `Restart with` covers protocol-resumable
     direct launches.
8. **`R-0BN45`**, **`R-RSRBF`**, **`R-KXZG3`**, **`R-TSY1J`** (`CONTRACT/session-view.md` — PR 4):
   - Current: Attached client owns PTY dimensions; replay covers current screen + 10,000 lines scrollback; Welcome pane
     shows every supported agent.
   - Approved: Scope PTY dimensions and 10,000-line scrollback floor to PTY terminals (and shell tabs); state bounded
     direct-agent transcript replay floor on reconnect; omit experimental direct-integrated harnesses from the
     empty-fleet Welcome pane (`R-TSY1J`).
9. **`R-4JAN2`**, **`R-H4XZZ`** (maintainer-confirmed 2026-10-01), **`R-A01NM`**, **`R-TK73X`**
   (`CONTRACT/sessions-restart.md` — PR 3):
   - Current: Lists 7 TUI harnesses; reports via hook/plugin/extension with vendor discriminator; Restart carries old
     scrollback above a blank screen.
   - Approved: Add `Antigravity (ACP)` / directly integrated harnesses to `R-4JAN2`; admit native protocol session IDs
     beside explicit hook/plugin/extension reports in `R-H4XZZ` (recording reconciliation in `spec-lore/HISTORY.md` per
     `R-4DGJ9`); scope `--vendor` discriminator (`R-A01NM`) to external hook/extension channels; on direct-agent
     Restart, carry over prior transcript above a subtle separator (`session/resume`) or rehydrate cleanly without
     duplication (`session/load`).
10. **`R-E7RV8`**, **`R-5TEBF`**, **`R-GY219`**, **`R-8XZ82`** (`CONTRACT/notifications-alerts.md` — PR 2):
    - Current: Only Claude and Codex report Waiting generally; heuristic screen-scraping waiting detection;
      terminal-only attention withdrawal.
    - Approved: `Antigravity (ACP)` reports Waiting generally via ACP permission requests (exact, not screen heuristic);
      update waiting switch wording (`R-GY219`) to cover screen reading and direct-integration protocols; cover
      direct-agent inputs (`SendPrompt`, `RespondPermission`, `CancelTurn`) and local key/click/scroll inside an active
      waiting direct-agent surface in `R-8XZ82`.
11. **`R-D9RM5`**, **`R-8TA7N`** (`CONTRACT/hosts-provisioning.md` — PR 1):
    - Current: Remote uninstall ends terminal hosts and keeps the lib directory if terminal hosts cannot be confirmed
      ended.
    - Approved: Remote uninstall ends both terminal hosts and agent hosts (via `stop-terminal-hosts`) and keeps the lib
      directory if either cannot be confirmed ended.
12. **`R-GYJQN`** (`CONTRACT/durability-and-upgrades.md`, maintainer-confirmed — PR 3):
    - Current: Each session records whether its agent's terminal runs in `tmux` or `host` (terminal host).
    - Approved: Extend recorded backend kinds to `tmux`, `host` (terminal host), and `agent_host` (direct-agent host);
      record reconciliation in `spec-lore/HISTORY.md` (`R-4DGJ9`).
13. **`R-07RYQ`** (`CONTRACT/security.md`, maintainer-confirmed 2026-10-10 — PR 4):
    - Current: Host-supplied text shown outside a terminal is escaped; terminal output is exempt.
    - Approved: Full `R-07RYQ` coverage for the direct-agent surface — escape both structured controls (permission
      prompts, options, tool headers, slash commands, plan items, notices, accessible names) AND transcript prose/diffs
      (only raw PTY terminal output remains exempt); record reconciliation in `spec-lore/HISTORY.md`.
14. **`R-20EX4`**, **`R-P0G71`** (`CONTRACT/checkouts.md` — PR 3):
    - Current: Checkout preparation runs in the session terminal.
    - Approved: For direct-integrated sessions, managed-checkout clone, spare take, and post-clone commands run
      non-interactively (`GIT_TERMINAL_PROMPT=0`) with output streamed into the direct-agent surface as notices before
      clean stdio handoff to the agent protocol.
15. **`R-2FVZK`**, **`R-X68AF`**, **`R-PE5YE`**, **`R-SEM24`**, **`R-X3YRS`** (`CONTRACT/session-status-row.md` — PR
    3/PR 4):
    - Current: Screen-sampled post-restart status recovery; details bar shows stored CLI command only.
    - Approved: Direct-agent sessions recover status from `agent-host` checkpoint + journal after supervisor restart
      (`R-2FVZK`); details bar displays compiled `agy acp` alongside protocol-applied model/effort/Guarded mode
      (`R-X68AF`/`R-PE5YE`/`R-SEM24`); mid-session `SetMode` to an unrestricted mode latches observed YOLO (`R-X3YRS`).
16. **`R-PGWZB`**, **`R-E2PP7`**, **`R-DMFXM`**, **`R-MV5XQ`**, **`R-Q3Z6C`**, **`R-ZQQ17`**, **`R-FSQB0`**
    (`CONTRACT/attachments.md` — PR 4):
    - Current: Pasted/dropped files, images, and Paste via file upload insert host path at cursor; plain text passes
      through as terminal input; Paste via File Upload works/enables only while a terminal has focus; disconnected
      terminal refuses visibly; non-blocking upload inserts at cursor on completion.
    - Approved: Direct-agent sessions upload non-blockingly via the same host attachment pipeline (`R-PGWZB`, `R-E2PP7`,
      `R-FSQB0`), append uploaded host paths as deletable chips in the local prompt composer (sent with `SendPrompt`),
      pass pasted plain text to the local composer (`R-DMFXM`), enable `Shift+Cmd+V`/`Ctrl+Alt+V` and Mac Edit → **Paste
      via File Upload** while a terminal or direct-agent surface has focus (`R-MV5XQ`, `R-Q3Z6C`), and refuse visibly
      when disconnected (`R-ZQQ17`).
17. **`R-VSRPH`**, **`R-MMYJW`** (`CONTRACT/terminal-links.md` — PR 4):
    - Current: `R-VSRPH`: "Settings' **Terminal** section chooses whether web links open in Farhelm without passing the
      click on (the default), open and pass it on, or only pass it on; the choice is the helm's and applies live."
      `R-MMYJW`: "Terminal web links open their http(s) target on click with no confirmation, unless the link choice
      passes the click on only."
    - Approved: Scope `R-VSRPH` and `R-MMYJW`'s pass-click-to-program choice to PTY terminals; web links in a
      direct-agent surface always open their `http(s)` target on click (subject to hover disclosure and mismatch
      warnings).
18. **`R-Y35VV`** (`CONTRACT/keyboard-focus.md`), **`R-RSZ8T`**, **`R-QZBPF`** (`CONTRACT/desktop-chrome-and-ui.md`),
    **`R-NJ651`** (`CONTRACT/templates-quick-launch.md` — PR 4):
    - Current: Terminal vs text-field key ownership assumes every main session surface is a raw PTY terminal.
    - Approved: Direct-agent surface acts as the session's home surface for global/session shortcuts and `R-REG31` 500
      ms Escape guard, while its local prompt editor honors Emacs editing keys (`R-RSZ8T`) and text-field protection for
      `R-QZBPF` and `R-NJ651`; record `spec-lore/` reconciliation for `R-Y35VV`.
19. **New product part `CONTRACT/direct-agents.md`** (linked from `CONTRACT/index.md` — PR 2):
    - Current: No current rule.
    - Approved: Product promises for experimental directly integrated harnesses: quiet experimental callouts (Launcher,
      `Agent` tab `exp` chip, dim first-line notice, status line `· exp`, Settings → Agents), local Hybrid B+A+C GPUI
      surface (flat monospace Ghostty palette, 2-cell gutter, collapsible tool/thought drawers, sticky turn header with
      `plan n/m`, pinned permission ask bar with empty-composer single keys + 400 ms guard + `Alt+1/2/3`, local prompt
      queue, styled monospace markdown & WYSIWYG copy, full `R-07RYQ` escaping), host-side durability via `agent-host`
      across supervisor restarts and disconnected laptops, in-memory-only bounded journal with `OutputGap` notice, final
      transcript viewable after exit/Stop, and ordinary PTY shell tabs in the session directory.

#### Shared, module, and manifest changes (`fix in this work`)

- **PR 1:** New `crates/agent-host/{CONTRACT,INTERNALS}.md` (permanent wire spec + "Change policy" inside `CONTRACT.md`
  — no separate nested legacy spec file); `INTERNALS.md` (`R-AC1JV`, `R-6D400`); `CONTRACT/index.md` (`[[trigger]]` for
  `crates/agent-host/**` and `internal agent-host`); `crates/INTERNALS.md` (standalone `agent-host` crate rule +
  `R-B7SE2`); `SHARED/running-sessions.md` (`R-A2BX8`, `R-SNEXS`, add `crates/agent-host` participant);
  `crates/farhelm-supervisor/INTERNALS.md` (`R-A9FF3`); `hosts/{CONTRACT,INTERNALS}.md` (`R-YQ6Q2`, `R-M3TA9`,
  `R-ZRHFN`, `R-9Q4QD`, `R-R8SFF`, `R-R41GB` `<` → `<=`); `installation/CONTRACT.md` (`R-61X00`);
  `crates/farhelm-helm/src/provisioning/{CONTRACT,INTERNALS}.md` (`R-D5CQS`, `R-9JSRZ`, `R-W9YGA`, `R-KZKK4`,
  `R-WV2G8`).
- **PR 2:** New `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (with `[[owns]]` claim if in `mixed` `src/`);
  `INTERNALS.md` (`R-3BX7G`) + `CONTRACT/index.md` (`[[trigger]]` for `direct_agent`); `CONTRACT/global.md` (`R-0T985`
  detail: "and agent hosts"); `CONTRACT/launch-agent-options.md` (TUI disambiguation on `R-QTED7`, `R-WCNA4`,
  `R-AB9VF`); `CONTRACT/agent-integration.md` (`R-H041Z` detail scoping change-counting-alone to raw-TUI agents);
  `crates/farhelm-proto/CONTRACT.md` (`R-1RGP7`, `R-5T2HF`, add `direct-agents` to `implements`, add
  `crates/farhelm-proto/src/direct_agent` to `exports`, `spec-lore/crates/farhelm-proto/HISTORY.md`);
  `farhelm-proto/src/grid/CONTRACT.md` (`R-HJEGZ`); `farhelm-proto/src/launch/CONTRACT.md` (`R-50PZM`, `R-TZYXB`,
  `R-Q9RWS`); `crates/farhelm-helm/src/launches/{CONTRACT,INTERNALS}.md` (`R-DHX8N`, `R-T25SQ`, `R-5JQT6`, TUI
  disambiguation on `R-YPZ4N`/`R-BK5AV`/`R-72T7N`/`R-1MZQ5`/`R-P8B0C`, new `AntigravityAcp` rule, add `direct-agents` to
  `implements`); `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-4DZA6`, `R-9Z1BY`, `R-G31KT`, add `helm-connection`
  and `direct-agents` to `implements`, `spec-lore/` reconciliation for `R-4DZA6`);
  `crates/farhelm-helm/src/session_list/{CONTRACT,INTERNALS}.md` (`R-X79PX`, `R-QFDQ8` + `spec-lore/` reconciliation);
  `crates/farhelm/src/agent/CONTRACT.md` (`R-RH61W`, `R-7XYR0`).
- **PR 3:** New `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md` (claiming `direct_agent.rs`, adding
  `direct-agents` to `implements`, documenting orderly-stop checkpoint/close/publication-fence rules, added to
  `SHARED/running-sessions.md` `participants`); `INTERNALS.md` (`R-QMPWJ`) + `CONTRACT/index.md` (`[[trigger]]` for
  `direct_agent/**` checkpoints); `CONTRACT/sessions-restart.md` (TUI disambiguation on `R-K9YVJ`/`R-JCVYT`/`R-S249S`);
  `store/INTERNALS.md` (`R-SCDD0`, `R-VMF9S`, `R-HSF8C`, `R-D2PVJ`, `R-AK4Y0`); `hosts/CONTRACT.md` (`R-12JQZ`,
  `R-T7E3N`, `R-8570K`, `R-7GRHV`, `R-QQJMH`, `R-CXYPQ`, `R-21907`, `R-2SM19`); `launch/CONTRACT.md` (`R-ZBF29`,
  `R-74159`); `checkouts/CONTRACT.md` (`R-NNCYK`); `installation/CONTRACT.md` (`R-AB3RT`, `R-PZH2F`);
  `service/status/CONTRACT.md` (`R-E37RX`, `R-BDDCN`, `R-GPJJR`, `R-R1Z4Y`, `R-YV3H2`, `R-NB4RF`, `R-FFRWB`, `R-30RW7`,
  `R-8XQ6X`); `service/capture/CONTRACT.md` (`R-X4A5H`); `service/core/{CONTRACT,INTERNALS}.md` (`R-AB6EZ`, `R-F9K19`,
  `R-VE4WN`, `R-RG0ME`, `R-FKKYZ`, `R-K2W85`, `R-ZD519`, `R-5AZYG`, `R-G8JK3`, plus manifest honesty `terminal-core`/
  `direct-agents`/`host_handover`/`host_launch` edges); `service/core/host_handover/{CONTRACT,INTERNALS}.md` (`R-ZS4XF`,
  `R-3PDFZ`, `R-QGMNC`, `R-S9BVK`, `R-AVBFC`, `R-0S6R5`, `R-SZKEH`, `R-XA5BZ`, `R-JWCYN`, `R-0P9V7`, `R-ZBTJ4`);
  `service/core/host_launch/{CONTRACT,INTERNALS}.md` (`R-M8Q1Y`, `R-SCDAF`, `R-RDTSP`, `R-HHQBD`, `R-VYRDE`, `R-J75PP`,
  `R-817Q5`/`R-KTME5` + `spec-lore/` reconciliation, `R-C1KZ2`, `R-E956A`, `R-PDDWJ`, `R-HQJ57`, `R-SC37A`, `R-SQ6T4`);
  `service/sweep/CONTRACT.md` (`R-M9NRD`, `R-DCQ1C`, `R-QNMRT`, `R-CKFZJ`, `R-FYA95`, `R-GPRZM`, `R-6BWN3`);
  `spec-lore/HISTORY.md` reconciliation for `R-6GBV1`/`R-EQ4P1`/`R-X38E6`.
- **PR 4:** `crates/farhelm-helm-client/CONTRACT.md` (`R-GTBE3`, `R-FCWQN`, `R-GRV1B`, `R-MSPRF`, `R-NVPBC`, add
  `direct-agents` to `implements`); new `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md` (claiming
  `direct_agent.rs`, adding `direct-agents` to `implements`); `gui/farhelm-gui/src/terminal/{CONTRACT,INTERNALS}.md`
  (`R-WZMRH`, `R-6YTCT`, `R-P79B4`, add `direct-agents` to `implements`); `gui/farhelm-gui/src/focus/CONTRACT.md`
  (`R-AMSNJ`, `R-C6Q1P`, `R-VDCN9`, `R-TWPXK`); `gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-2JEE1`);
  `gui/farhelm-gui/src/store/CONTRACT.md` (`R-H800G`); `gui/farhelm-gui/src/settings/CONTRACT.md` (add
  `harness-antigravity` and `direct-agents` to `implements`); `gui/farhelm-gui/src/session_list/INTERNALS.md`
  (`R-RXT95`); `gui/farhelm-gui/src/session_pane/CONTRACT.md` (manifest honesty `implements`/`depends`).
- **PR 5:** `website/CONTRACT.md` (map `direct-agents` in `[[docs]]`).

### Planning checklist of concerns

- **`R-3BX7G` (supervisor wire):** Yes — bumps `PROTOCOL_VERSION`, adds `LaunchHarness::AntigravityAcp` /
  `AgentKind::AntigravityAcp`, adds `StreamKind` on `Attach`/`Attached`, and adds `DirectAgentOutput`/`DirectAgentInput`
  (opened `crates/farhelm-proto/CONTRACT.md`, `src/grid/CONTRACT.md`, `src/launch/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`).
- **`R-6D400` (terminal host wire):** Yes (adjacent isolation verified) — opened `crates/terminal-host/SPEC.md` and
  `CONTRACT.md`, `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, and `host_handover/CONTRACT.md`;
  `crates/terminal-host` is left completely untouched, `agent-host` sockets live in private mode-`0700`
  `<state>/agents/` so `terminal-host` discovery is never poisoned, and `agent-host` keeps `Hello`/`Shutdown`
  wire-compatible for `stop-terminal-hosts` and `farhelm-teststate`.
- **`R-RDJKN` (release site and web):** No — zero changes to release-site endpoints or feedback submission.
- **`R-ZM4W8` (persisted state):** Yes — bumps `SUPERVISOR_SCHEMA_VERSION` atomically in PR 3 adding `'agent_host'` to
  `sessions.terminal_kind`, plus new `LaunchHarness`/`AgentKind` enum serialization in supervisor/helm DBs (opened
  `crates/farhelm-supervisor/src/store/{CONTRACT,INTERNALS}.md`, `crates/farhelm-helm/src/store/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`).
- **`R-QMPWJ` (running sessions):** Yes — existing `'host'` PTY sessions survive supervisor upgrades undisturbed, and
  running `agent-host` sessions survive future supervisor restarts/updates via `agent-host` re-adoption and lockless
  `farhelm internal agent-host` pre-tokio entry (opened `SHARED/running-sessions.md`, `SHARED/mac-bundle-layout.md`,
  `crates/farhelm-supervisor/src/installation/CONTRACT.md`).
- **`R-C5698` (installer and updater layout):** No (verified) — opened `SHARED/mac-bundle-layout.md`,
  `SHARED/updater-installer.md`, `crates/CONTRACT.md` (`R-F84Q2`), `crates/farhelm/CONTRACT.md` (`R-HC5E9`); shipping
  `crates/agent-host` as `farhelm internal agent-host` inside the single multi-call `farhelm` binary leaves installer,
  updater, Mac bundle, and release artifacts unchanged while extending `stop-terminal-hosts` for uninstall.
- **Path-independent concerns:**
  1. _Older/newer component visibility:_ Yes — `PROTOCOL_VERSION` bump, atomic `SUPERVISOR_SCHEMA_VERSION` bump in PR 3,
     permanent `agent-host` wire v1 golden fixtures.
  2. _Restart/update survival:_ Yes — `agent-host` outlives supervisor restarts/updates; supervisor keeps consuming
     while laptop/helm is closed; pending permission RPCs survive viewer reconnects and supervisor re-adoption.
  3. _Installer/updater/Mac bundle/release site:_ No (`farhelm internal agent-host` inside single `farhelm` binary).
  4. _CLI surface agents are taught / what an agent sees:_ Yes — `--agent antigravity-acp`, `--conversation <ID>`,
     initial prompt, `farhelm agent agents`/`sessions`, and `_meta.antigravity.systemPrompt.append` instructions
     delivery (opened `crates/farhelm/src/agent/CONTRACT.md`, `CONTRACT/agent-cli-launch.md`,
     `CONTRACT/agent-integration.md`).
  5. _Outbound connections, credential flows, trust decisions, destructive actions:_ Yes — zero new Farhelm outbound
     connections (`R-X654M`); `clientCapabilities: { fs: false, terminal: false }` (`R-KT45S`); full `R-07RYQ`
     `HostText` escaping on controls and prose/diffs (`R-BN9KY`); Guarded/YOLO confirmation (`R-NDFEJ`/`R-YA7TT`);
     ordinary Stop/Delete process/scope reaping (`R-6EZDQ`/`R-W1MDY`).
  6. _Per-harness/per-provider branches outside `AGENTS.md` "Code rules":_ No — all dispatch stays exhaustive on
     `LaunchHarness`, `AgentKind`, and `AgentKind::stream_kind()` (`R-48XTJ`; opened
     `crates/farhelm-supervisor/src/agent_kind/mod.rs`, `crates/gui/farhelm-gui/src/harness/CONTRACT.md`).

## Release note

**Experimental direct integration for Antigravity via ACP.** You can now launch Antigravity using the Agent Client
Protocol alongside the existing terminal mode, with a local terminal-styled interface, inline tool-approval prompts, and
exact Waiting status. This is experimental and labeled as such in the launcher and session view; raw terminal mode
remains unchanged.

## Decisions

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-10 (claim 5d0dc6).
>
> ### Restart's "why unavailable" wording is false for Antigravity (ACP) when its agent cannot continue a conversation
>
> The work is built and pushed as draft PRs (agent host #5245, protocol and helm #5246, supervisor runtime #5247,
> desktop view #5248, docs #5249). Every review gate passed except this one point, which needs a product-rule decision.
> No earlier decision of yours covers it.
>
> This plan adds Antigravity (ACP): Antigravity driven by Farhelm itself over the Agent Client Protocol, with a session
> view Farhelm draws, instead of through Antigravity's terminal UI. The plan and its rules call such an agent "directly
> integrated"; Antigravity (ACP) is the only one. When the agent advertises resume or load (the Agent Client Protocol's
> capabilities for continuing an earlier conversation), Farhelm captures the session's conversation as soon as the
> session starts, and Restart resumes it over the protocol. When the agent advertises neither, nothing is captured.
> Whether real Antigravity (its `agy` command) advertises either is not verified: no test in this plan ran a live agent,
> and nothing is known either way.
>
> #### What happens today
>
> The plan gave the executor latitude over what Restart does when the agent cannot continue a conversation. The executor
> decided that Restart never quietly opens a new conversation in its place, and wrote that down as a rule the plan adds
> to the supervisor's specs (R-A6JEC):
>
> - A Restart that the agent cannot continue fails, and the session keeps the conversation it had. The failed Restart's
>   error names that conversation's ID, and the session list keeps showing the error.
> - While the session's current agent is known to be unable to continue any conversation (it advertises neither resume
>   nor load), plain Restart is greyed out, and the supervisor refuses it up front, naming the kept conversation.
> - The way back is Restart with… in the Restart menu, naming that ID, with a launch whose agent can continue it.
>
> #### The rule it contradicts
>
> `CONTRACT/session-view.md`, R-1DHJ0, current text: "For conversation-reporting agents, the reason names the agent and
> when Restart normally becomes available, or says the conversation was never captured, and invites feedback." Its
> detail says a running session's explanation gives the agent's timing, and an ended session's says the conversation was
> never captured. R-C34JG adds: "The supervisor's refusal of such a Restart and the agent instructions state the same
> timing, without the feedback invitation."
>
> Antigravity (ACP) counts as a conversation-reporting agent (one whose conversation ID Farhelm records so Restart can
> resume it), so the desktop app shows the wording the rule requires. Running: "...for Antigravity (ACP) sessions,
> Restart becomes available as soon as it starts; until then, Restart with… in the Restart menu can restart this session
> on a conversation you name by ID, with a launch whose agent can continue it (a failed Restart's error names the ID),
> and ...". Ended: "Farhelm never captured this Antigravity (ACP) session's conversation, so Restart can't resume it;
> Restart with… ...". The `farhelm` CLI's restart offer, which agents read, says the same.
>
> That wording is false in two cases:
>
> - A session that captured a conversation in an earlier run, whose current agent cannot continue any (the agent was
>   updated to a build without resume or load, or a Restart with… chose a launch whose agent lacks them). The running
>   message is wrong because Restart will not become available, and the ended message is wrong because a conversation
>   was captured. The supervisor's refusal names the kept conversation rather than a timing, which also departs from
>   R-C34JG. This case is rare.
> - If real `agy` advertises neither resume nor load, no Antigravity (ACP) session ever captures a conversation, and
>   every running session says Restart "becomes available as soon as it starts", which never happens. In that case the
>   false message is the normal one, not a rare one.
>
> The executor added the pointer to Restart with… so the user still finds the way back, and left R-1DHJ0 alone because
> changing a product rule is not its call. All four spec-compliance reviewers of the whole stack found that the built
> behavior contradicts R-1DHJ0 and R-C34JG in these cases, and that settling it is a product-rule decision for you.
>
> #### Options
>
> - **(a) Accept it as a known gap.** Deliver as built, with a Plan follow-ups entry to reword the message once real
>   `agy`'s support for resume or load is known. No more work now. The first half of the reason is false in the cases
>   above, and the pointer after it is right. If real `agy` turns out to advertise neither, this ships a wrong message
>   for every Antigravity (ACP) session.
> - **(b) Reword the two rules for directly integrated agents, and make the app and the CLI say it.** Proposed R-1DHJ0
>   summary: "For conversation-reporting agents, the reason names the agent and when Restart normally becomes available,
>   or says the conversation was never captured, and invites feedback; a directly integrated agent's reason instead says
>   Farhelm has no conversation it can resume for the session and points to Restart with… in the Restart menu." Proposed
>   R-C34JG summary: "The supervisor's refusal of such a Restart and the agent instructions state the same timing,
>   without the feedback invitation; a directly integrated agent's refusal names the conversation the session kept
>   instead (R-A6JEC)." The executor would then change the desktop app's reason and the CLI's restart offer text for
>   these agents, with tests, inside this plan (a few hours), with no protocol change. Without a protocol change the app
>   cannot tell these cases from a session that has not captured its conversation yet, so one message serves all of
>   them. That costs little: a session whose agent can continue conversations captures its conversation as soon as it
>   starts, so the timing the message drops is almost never the useful part.
> - **(c) Add a separate restart-offer reason to the protocol** for "this run's agent can continue no conversation",
>   carrying the kept conversation's ID when there is one, so the app and the CLI can say exactly that. The most precise
>   wording, and it keeps the timing message for sessions that simply have not captured yet. But it is a protocol
>   change, a new state that agents reading the CLI must handle, and new product wording, for an experimental agent.
>
> Recommendation: (b). It makes every sentence the user and agents see true in all of these cases, with no protocol
> change, at the cost of a few hours inside this plan.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

Take option (b), with one change: the directly integrated agent's reason keeps the feedback invitation.

- Reword R-1DHJ0 in `CONTRACT/session-view.md` to this summary: "For conversation-reporting agents, the reason names the
  agent and when Restart normally becomes available, or says the conversation was never captured, and invites feedback;
  a directly integrated agent's reason instead says Farhelm has no conversation it can resume for the session, points to
  Restart with… in the Restart menu, and invites feedback." Bring its detail text in line with that.
- Reword R-C34JG to this summary, as proposed: "The supervisor's refusal of such a Restart and the agent instructions
  state the same timing, without the feedback invitation; a directly integrated agent's refusal names the conversation
  the session kept instead (R-A6JEC)."
- This answer is the approval for those two rule changes, and only for that wording; record it in the plan's
  `## Decisions`. Any further change to a root product rule still blocks.
- Change the desktop app's reason and the `farhelm` CLI's restart offer for directly integrated agents to match, with
  tests. No protocol change. Run the spec-compliance review on the stack again before delivery.
- The feedback invitation stays because the rule asks for it whenever Restart is unexpectedly unavailable, and an
  experimental agent whose resume support nobody has checked is where feedback helps most.
- If the executor can find out whether the installed `agy` advertises resume or load without spending a model turn (the
  protocol's start-up handshake, say), it should say what it found in the report. This is not required.

Why (b): (a) would ship a message that is false for every Antigravity (ACP) session if `agy` turns out to advertise
neither resume nor load. (c) adds a protocol state that agents reading the CLI must handle, all for one experimental
agent. With (b), every sentence the app and the CLI show is true in all these cases, for a few hours of work inside this
plan.

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-10 (claim 59d0c8).
>
> ### Text size in an Antigravity (ACP) session: which wording do you approve?
>
> An Antigravity (ACP) session shows a transcript and a prompt editor that Farhelm draws in a terminal style, instead of
> a terminal. The plan's design has both follow the terminal text size: the **Larger terminal text** and **Smaller
> terminal text** shortcuts (and the magnifier buttons) change the transcript and the editor along with every terminal.
> In an Antigravity (ACP) session with no shell tab open, the shortcut still works, since the transcript is what you
> read there. All of this is built in the stack, tested, and described on the Work in a session docs page.
>
> The spec-compliance review before delivery found that two product rules about text size still say otherwise, and no
> approval covers new wording for them:
>
> - R-7V91N: "Text size changes only the terminal text; the rest of the UI keeps its size."
> - R-WQ1JJ: "While a terminal is open, the text size shortcut works wherever focus is and never reaches the terminal's
>   program." (This is the rule the shortcut working with no shell tab open contradicts.)
>
> The new product part for directly integrated agents says an Antigravity (ACP) session's main surface is "not a
> terminal", so read literally, both rules are now false for these sessions. The plan listed them as rules to keep, not
> rules to change; the desktop app's own module spec currently bridges the gap by reading "terminal text" to include the
> transcript, which a module spec may not do for a product rule. So the behavior is the plan's, but the wording needs
> your approval.
>
> ### Options
>
> 1. **Approve one sentence in the directly integrated agents' product part** (recommended): "A directly integrated
>    agent's transcript and prompt editor draw at the terminal text size and step with it, and its surface counts as an
>    open terminal for the text size shortcut." R-7V91N and R-WQ1JJ stay as they are, the exception sits beside the
>    other promises about these sessions, and the app's module rule cites it. Nothing a user sees changes. The sentence
>    says "directly integrated agent" rather than Antigravity (ACP) on purpose, so a later agent of the same kind gets
>    the same text size behavior without another rule change. The cost: read on their own, R-7V91N and R-WQ1JJ still say
>    only terminal text changes and only an open terminal counts; the exception is visible only to someone who also
>    reads the directly integrated agents' part.
> 2. **Reword R-7V91N and R-WQ1JJ themselves** to name the transcript and editor of an Antigravity (ACP) session (or of
>    directly integrated agents in general) next to terminal text. Same behavior, and the text size rules are complete
>    where they are stated; the cost is that the terminal rules then carry a mention of a surface that is not a
>    terminal.
> 3. **Keep both rules as written and change the app**: the transcript and editor stay at a fixed size, and the text
>    size shortcut does nothing in an Antigravity (ACP) session until a shell tab is open. Someone who enlarged their
>    terminal text for readability would get a small transcript in exactly the sessions where they read the most text.
>
> Recommendation: option 1. It records what the plan already intended, in the place a reader of these sessions' promises
> looks, and leaves the terminal rules untouched.
>
> Everything else the review raised is fixed in the stack, which is pushed as it stands.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

Take option 1, and point the two text size rules at the new sentence.

- Add this sentence, as you proposed, to the directly integrated agents' product part as a rule: "A directly integrated
  agent's transcript and prompt editor draw at the terminal text size and step with it, and its surface counts as an
  open terminal for the text size shortcut." Keep the behavior as built.
- Also add a short pointer to that new rule in the summary lines of R-7V91N and R-WQ1JJ, naming its rule ID. For
  example, R-7V91N becomes "Text size changes only the terminal text (and a directly integrated agent's transcript and
  editor, R-xxxxx); the rest of the UI keeps its size." R-WQ1JJ gets a similar pointer on "While a terminal is open".
  The spec's own rule for summary lines is that a reader who follows only the summary never breaks the rule, so an
  exception has to be visible from the rule it qualifies, not only from another part. The pointers change no behavior.
- This answer approves the new sentence and the two pointers, and only that wording. Record it in the plan's
  `## Decisions`. Have the desktop app's module rule cite the new rule instead of reading "terminal text" broadly. Run
  the spec-compliance review on the stack again before delivery. Any other change to a root product rule still blocks.

Why: the behavior is what the plan intended, and a reader of these sessions' promises looks for it in their own part, so
option 1 is the right home. Without the pointers, though, R-7V91N and R-WQ1JJ would read as complete when they are not.
Option 2 would put a surface that is not a terminal into the terminal rules' own wording. Option 3 would shrink the
transcript in exactly the sessions where people read the most text.

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-10 (claim a848fa).
>
> ### Two spec wordings need your approval before this plan can deliver
>
> The Antigravity (ACP) stack is built, rebased on main as of 2026-12-10, and pushed as drafts. Everything else the
> reviews found is fixed, apart from a few comment and wording touch-ups the next executor makes alongside your answer.
> The whole-stack spec-compliance review left two product-rule changes that no approval in this plan covers. The plan's
> Decisions say any other change to a root product rule blocks, so both wait for you. Each has a recommendation, and you
> can answer them independently.
>
> ### 1. Custom agents saved under a word that later became a built-in agent type
>
> **What happens.** Adding Antigravity (ACP) reserves the agent-type word `antigravity-acp`, so nobody can register a
> new custom agent with that ID. A user may already have one saved under it from an earlier release. That user's saved
> custom agent, its sessions and templates must keep working: one stored session that fails validation makes the
> supervisor refuse to load every session. So the stack checks the reservation only when a registration is created and
> when `farhelm agent ... --agent <ID>` reads an ID. Saved registrations, stored sessions and templates check only the
> ID's shape.
>
> **What that costs that user.** `--agent antigravity-acp` names the built-in type, so the agent CLI cannot reach their
> custom agent by its ID. `farhelm agent agents` lists two rows with that ID, the built-in one and theirs. Their saved
> agent still loads, launches from the app and can be edited. This is rare: it needs a custom agent registered under
> exactly a word that a later release turns into a built-in type.
>
> **Which promises it breaks.** Three product rules say otherwise for that user:
>
> - R-8TTK1 (`CONTRACT/harness-custom.md`): "A custom agent ID is lowercase letters or digits with internal hyphens, at
>   most 32 characters, not a built-in harness name or reserved word, and never changes."
> - R-4R0NA (`CONTRACT/agent-cli-launch.md`): "`--agent` accepts a registered custom agent's ID; a command launch may
>   declare `--agent custom` without a registration."
> - R-WF3TF (`CONTRACT/agent-cli-core.md`): the agents listing shows each entry with its ID, which then appears twice.
>
> The stack records this as an accepted gap only in module rules (R-7K330, which R-128QJ and R-RH61W cite), not in a
> product rule. A review, not you, settled that, and a module rule cannot make an exception to a product rule. It also
> touches what agents were taught, which the agent CLI keeps working across versions (R-ZZXEG, a module rule that says a
> new break there is a decision to surface): an agent told to use `--agent antigravity-acp` for that user's custom agent
> now reaches the built-in one.
>
> **Options.**
>
> - (a) Approve this exception in the product spec. Add to R-8TTK1's detail, with a pointer from its summary: "A
>   registration saved before its ID became a built-in agent type's word keeps loading, launching from the app and being
>   editable; `--agent` with that word then names the built-in type, and the agents listing shows both." Add a short
>   pointer to R-8TTK1 in R-4R0NA and R-WF3TF. Approving (a) also accepts the break for agents described above; R-ZZXEG
>   gets a pointer to R-8TTK1 as the decision it surfaced. Code stays as built.
> - (b) Keep R-8TTK1 strict and refuse such saved IDs wherever they are read. A stored session launched from such an
>   agent then fails validation, so the supervisor cannot load any of that user's sessions, and their saved agent stops
>   working. That trades a rare CLI gap for lost access to every session.
> - (c) Make the CLI reach the custom agent too (a prefix such as `custom:<ID>`, say). That is a new CLI surface that
>   needs its own product wording and tests, and it is out of this plan's scope.
>
> **Recommendation: (a).** It keeps every saved session loading, matches how the code already behaves, and limits the
> cost to one CLI spelling for a rare case.
>
> ### 2. Where focus goes "home" in a directly integrated agent's session
>
> **What happens.** In a terminal session, when nothing holds keyboard focus on the main screen, focus goes back to the
> session's terminal (R-S0XCJ, `CONTRACT/keyboard-focus.md`). An Antigravity (ACP) session has no main terminal. Its
> home is the agent's own surface, the transcript and prompt editor. The stack builds it that way. Approval 18 (item 18
> in the plan's list of rule changes you approved at planning) made that surface the session's home for shortcuts and
> for the Escape guard (R-REG31: a second Escape within half a second of closing the last dialog goes nowhere).
>
> **What the spec says now.** The stack added to R-S0XCJ's detail: "In a directly integrated agent's session, its
> surface is home in place of the terminal (R-Y35VV)." R-S0XCJ's summary still says focus goes to "the selected
> session's terminal". Such a session's only terminals are its shell tabs, so a reader of the summary alone would send
> focus to a shell tab. No approval names R-S0XCJ, and approval 18 does not say "focus goes home" in so many words, so
> the review did not treat it as covered.
>
> **Options.**
>
> - (a) Approve the detail sentence above and a pointer in the summary: "whenever nothing holds focus it goes to the
>   selected session's terminal (a directly integrated agent's surface, R-Y35VV), whatever the cause (shell-tab exit and
>   accepted gap in detail)."
> - (b) Approve the detail sentence only and leave the summary as it is. The summary then stays incomplete for these
>   sessions.
> - (c) Reject it. Focus then goes to a shell tab when one is open, and nowhere sensible when none is. That contradicts
>   approval 18's home surface.
>
> Several other focus summaries say focus returns to "the terminal" (R-CAC7H, R-M8STH, R-DJG9G, R-JV4T2, R-Y88B9,
> R-RDWSH). The focus rulebook makes every focus detail follow R-S0XCJ (R-ZQNZD), so one approved pointer in R-S0XCJ's
> summary makes them all read correctly in these sessions; they need no wording of their own. The desktop app's focus
> module repeats "the selected session's terminal" in its introduction; the next executor aligns it with whatever you
> approve.
>
> **Recommendation: (a).** It is what approval 18 intends, and it follows the same pattern as the text-size pointers you
> approved on 2026-12-10 for R-7V91N and R-WQ1JJ. The history entry for this edit would then cite your answer rather
> than approval 18.
>
> ### What happens after the answer
>
> The executor that next claims this plan applies the approved wording (spec text and history entries, no code change
> for either recommendation), re-runs the spec-compliance review, and delivers. If you choose 1(b) or 1(c), that
> executor also changes how saved registrations are validated or adds the CLI spelling, with tests.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

Take the recommendation on both questions: 1(a) and 2(a).

1. Custom agents saved under a word that later became a built-in agent type: option (a). Add the exception to R-8TTK1's
   detail as proposed, with a pointer from its summary: "A registration saved before its ID became a built-in agent
   type's word keeps loading, launching from the app and being editable; `--agent` with that word then names the
   built-in type, and the agents listing shows both." Add a short pointer to R-8TTK1 in R-4R0NA and R-WF3TF, and in
   R-ZZXEG as the decision that rule asks to surface. Keep the code as built.
2. Focus home in a directly integrated agent's session: option (a). Keep the detail sentence the stack added to R-S0XCJ,
   and add the pointer to its summary as proposed: "whenever nothing holds focus it goes to the selected session's
   terminal (a directly integrated agent's surface, R-Y35VV), whatever the cause (shell-tab exit and accepted gap in
   detail)." Align the desktop app's focus module introduction with it. The other focus rules that say "the terminal"
   need no wording of their own.

This answer approves exactly that wording for R-8TTK1, R-4R0NA, R-WF3TF and R-S0XCJ, and the pointer in R-ZZXEG, and
nothing more. Record it in the plan's `## Decisions`, cite this answer in the history entries, run the spec-compliance
review on the stack again before delivery, and make the comment and wording touch-ups the block mentions. Any other
change to a root product rule still blocks.

Why: for the first question, option (b) would make a user's saved sessions fail to load to keep a rule strict, and
option (c) is a new CLI spelling outside this plan. Option (a) keeps every saved agent and session working and costs one
CLI spelling in a rare case, which the spec then states where a reader of the custom agent rules looks. For the second,
the behavior is what approval 18 intended, and without the pointer a reader of R-S0XCJ's summary alone would send focus
to a shell tab. It follows the same pattern as the text size pointers approved for R-7V91N and R-WQ1JJ.

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-10 (claim a7525f).
>
> ### Approve wording: a prompt, answer or cancel in an Antigravity (ACP) session clears its blocked mark
>
> The Antigravity (ACP) stack is built, rebased on main as of 2026-12-10, and pushed as drafts (agent host #5245,
> protocol and helm #5246, supervisor runtime #5247, desktop view #5248, docs #5249). The wording the landing monitor
> approved on your behalf on 2026-12-10 is applied: custom agents saved under an ID that later became a built-in agent
> type keep working, and keyboard focus returns to the agent's own surface, not a shell tab. Everything else the
> whole-stack spec-compliance review found is fixed, except one product-rule wording that no approval covers. The plan's
> Decisions say any other change to a root product rule blocks, so it waits for you.
>
> #### What happens
>
> When an agent tells Farhelm it is blocked, its row in the session list gets a blocked mark. Product rule R-KAMR0 (the
> session status row part) says when that mark clears. Its summary reads: "The blocked mark clears when the user
> switches to the session or acts in its terminal, or when the session stops, restarts, ends, is replaced, deleted or
> unlisted (details in detail)." Its detail spells out acting in the terminal as typing, pasting, clicking or dragging
> in it.
>
> An Antigravity (ACP) session has no terminal of its own. The product part for these agents says the session's main
> surface "is the direct-agent surface, not a terminal" (R-GB343). As built, the mark on such a session also clears when
> the user sends the agent a prompt, answers its permission question or cancels its turn. Changing the agent's mode or a
> setting such as its model does not clear it. Neither does clicking in the transcript or typing a prompt that has not
> been sent yet: the mark clears only when the agent receives something. You approved exactly that behavior at planning,
> on 2026-12-08, together with the same inputs counting as attention for waiting and blocked alerts (for alerts, a key,
> click or scroll inside a waiting surface counts too). For alerts, the approval also put the wording into the product
> rule (R-8XZ82 now says "For a directly integrated agent, sending a prompt, answering a permission question or
> cancelling the turn counts as typing into its terminal"). For the blocked mark, the plan recorded it only in the
> helm's own module rule (R-X79PX), and R-KAMR0 was never brought in line. A reader of R-KAMR0 alone would conclude that
> in these sessions of everything the user types or clicks, only input in a shell tab clears the mark.
>
> #### Options
>
> - (a) Approve one sentence in R-KAMR0's detail, following the pattern of R-8XZ82: "For a directly integrated agent,
>   sending a prompt, answering a permission question or cancelling the turn counts as typing into its terminal;
>   changing its mode or a setting such as its model does not." Also change its summary to: "The blocked mark clears
>   when the user switches to the session or acts in its terminal (a directly integrated agent's prompt, answer or
>   cancel included), or when the session stops, restarts, ends, is replaced, deleted or unlisted (details in detail)."
>   This is a wording change only: nothing users see changes, and the code stays as built and approved.
> - (b) Approve the detail sentence only, leaving R-KAMR0's summary line unchanged. Nothing users see changes either.
>   The summary's "(details in detail)" already points there, but a reader who stops at the summary still reads "acts in
>   its terminal" as the whole story for these sessions.
> - (c) Keep R-KAMR0 as written and change the app: in an Antigravity (ACP) session, the mark clears only by switching
>   to the session or by its other end conditions. A user who answers the agent in a session that is already open then
>   keeps seeing the blocked mark until they click the session's row again or switch to it from elsewhere. The alerts
>   rule would still count that answer as attention, so the blocked alert is held back while the mark stays: the two
>   rules would disagree about the same act. The cost only matters when the user is already in the session, since
>   switching to a session clears its mark anyway: one extra click, plus a blocked mark that sits next to an answer they
>   already gave. This reverses part of the 2026-12-08 approval.
>
> **Recommendation: (a).** It writes down the behavior you approved, where a reader of the blocked mark's rules looks
> for it. It also follows the pattern of the alerts rule and of the summary pointers approved on your behalf on
> 2026-12-10 for the text-size rules (R-7V91N, R-WQ1JJ) and the focus rule (R-S0XCJ).
>
> #### What happens after the answer
>
> The next executor applies the approved wording (spec text and a history entry citing your answer; no code change for
> (a) or (b)). It then re-runs the spec-compliance review on the stack and delivers. For (c), it also changes the helm's
> clearing rule and its tests. A draft of the delivery report is in the plan's record.

The maintainer's answer:

### Answered by the landing monitor on the maintainer's behalf (2026-12-10)

The landing monitor answered this block on the maintainer's behalf under `plans/.agents/landing.md`, "Answering blocks"
(the maintainer's standing instruction of 2026-10-28: unless a question is huge, make the call and record it for them to
revisit). The question changes no behavior users see and needs no authorization, so it does not wait for the maintainer.
The decision is recorded in TODO.md's "Plan decisions to revisit"; a later change of mind is a follow-up, not a reason
to stop this plan.

### Decision: option (a)

Approve, in R-KAMR0, exactly the two texts the Blocked question gives under option (a):

- the detail sentence "For a directly integrated agent, sending a prompt, answering a permission question or cancelling
  the turn counts as typing into its terminal; changing its mode or a setting such as its model does not.";
- the summary "The blocked mark clears when the user switches to the session or acts in its terminal (a directly
  integrated agent's prompt, answer or cancel included), or when the session stops, restarts, ends, is replaced, deleted
  or unlisted (details in detail)."

It writes down the clearing behavior the maintainer approved at planning on 2026-12-08, where a reader of the blocked
mark's rule looks for it, and matches the alerts rule R-8XZ82. The code stays as built.

### What the next executor does

Apply both texts with a spec history entry citing this answer, re-run the spec-compliance review on the whole stack, and
deliver. This answer approves only this wording; any other product rule change still blocks.

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-10 (claim aa6d3f).
>
> ### Blocked at landing: what Error means for an Antigravity (ACP) session
>
> The landing monitor blocked this plan while landing it (round 419). None of its five PRs (#5245 to #5249) has merged,
> and main holds none of the plan's code.
>
> Antigravity (ACP) is the new agent type this plan adds: Farhelm starts `agy acp` and drives it over the Agent Client
> Protocol (ACP) instead of through a terminal. The plan's rules call agents driven this way "directly integrated
> agents"; Antigravity (ACP) is the first.
>
> #### The problem
>
> The session list shows each session's status. Two product rules define two of those statuses in terms of the agent's
> process:
>
> - R-NDD3T (session status row), detail: "**Exited**: the process ended." and "**Error**: the agent process could not
>   be started at all."
> - R-158VX (session creation), summary: "A created session's launch failure shows on it: Error if the program handed to
>   exec could not start, Exited if it started then ended (detail)."
>
> An Antigravity (ACP) session can fail although its program started. After starting `agy acp`, Farhelm has to open a
> conversation with it over the protocol. The plan shows Error when:
>
> - `agy` does not answer the protocol's opening exchange properly;
> - a Restart or a start that names a conversation cannot continue that conversation;
> - a Guarded launch cannot be guarded, because the agent offers no mode in which it asks before acting;
> - the agent closes its output without exiting. This one can also happen mid-conversation, not only at the start.
>
> In the first three cases the agent's process is left running, idle, until the user stops, restarts, replaces or
> deletes the session; in the fourth it has stopped talking to Farhelm and may or may not end on its own. The session
> shows Error throughout, with a message naming the cause, and keeps showing it after the process ends.
>
> By the letter of the two rules none of these is Error, since the process did start. A failed session whose process is
> still running would read as Idle (alive, at rest), and as Exited once the process ends. The plan always meant Error
> here: its outline says the supervisor derives Error "directly from protocol state", and the supervisor rules this plan
> adds say "Error for a failed start" (R-N0Z5E). But no approval covers new text for either product rule, and neither
> was edited. The spec-compliance review run at landing therefore flags it as your decision, because it changes what a
> product status means.
>
> #### Options
>
> 1. **Widen Error to cover these failures (recommended).** The code stays as built. Approve this wording:
>    - R-NDD3T's Error becomes: "**Error**: the agent process could not be started at all, or, for a directly integrated
>      agent, it started but its protocol session could not be opened or kept (R-N0Z5E); that Error stays after the
>      process ends."
>    - R-158VX's summary becomes: "A created session's launch failure shows on it: Error if the program handed to exec
>      could not start, Exited if it started then ended; a directly integrated agent whose protocol session cannot be
>      opened or kept shows Error, also after its process ends (detail)."
>    - R-158VX's detail gains: "A directly integrated agent's program can start and its launch still fail: when its
>      protocol session cannot be opened or kept (R-N0Z5E), the session shows Error with a message naming the cause, and
>      keeps it after the process ends." ("Or kept" covers the agent closing its output mid-conversation.)
> 2. **Keep the rules' wording and change the code.** A failed session would show Idle while its idle agent process
>    stays, and Exited with an exit code once it ends. The session list would no longer show that anything went wrong;
>    the user would have to open the session to find the cause. A variant ends the agent's process at once on a failed
>    start, so the session shows Exited straight away; that also changes the plan's own rule that the process stays
>    until the user acts.
>
> I recommend option 1. It is what the plan intended, it keeps a failed session visibly failed in the list, and it needs
> only the wording above, no code change.

The maintainer's answer:

### Answer from the landing monitor (2026-12-10)

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks": it is not a huge question (no feature is dropped or reversed, no data or security is at risk, nothing is
irreversible or published, and no required authorization is involved). If the maintainer later decides otherwise, that
is a follow-up, not a reason to stop the plan.

#### Decision: option 1, widen Error

A directly integrated agent whose program started but whose protocol session could not be opened or kept shows Error,
with the message naming the cause, and keeps showing it after the process ends. The code stays as built. Edit the two
product rules with exactly this wording, and approve it only for this wording:

- R-NDD3T (`CONTRACT/session-status-row.md`), the Error bullet of its detail becomes: "**Error**: the agent process
  could not be started at all, or, for a directly integrated agent, it started but its protocol session could not be
  opened or kept (R-N0Z5E); that Error stays after the process ends."
- R-158VX (`CONTRACT/session-creation.md`), its summary becomes: "A created session's launch failure shows on it: Error
  if the program handed to exec could not start, Exited if it started then ended; a directly integrated agent whose
  protocol session cannot be opened or kept shows Error, also after its process ends (detail)."
- R-158VX's detail gains: "A directly integrated agent's program can start and its launch still fail: when its protocol
  session cannot be opened or kept (R-N0Z5E), the session shows Error with a message naming the cause, and keeps it
  after the process ends."

Record the edits in the rules' history as approved by this answer, and keep R-N0Z5E's wording consistent with them.

#### Also fix before delivering again

The landing's review and checks found these; each is a fix in this work, with no decision needed:

1. R-TW6AZ (`crates/farhelm-helm/src/launches/INTERNALS.md`): its summary says model, effort, Guarded mode, initial
   prompt and conversation "stay launch data", while its detail says only model, effort and Guarded stay "in the stored
   selection". The initial prompt and a named conversation travel with the create and are never stored (R-EA1D2,
   R-0BF8P). Make the summary say that (model, effort and Guarded mode stay in the stored selection; an initial prompt
   or named conversation travels with the create, never stored; the supervisor applies all of them over the protocol),
   add the matching sentence to the detail, and state the start command's contents as a contract rather than naming
   `compile` and the direct compiler.
2. R-HRGEV (`crates/farhelm-supervisor/src/launch/CONTRACT.md`): its summary leaves out the detail's accepted gap (a
   daemon the login shell's startup leaves running inherits descriptors 40 and 41) and its obligation (a launch missing
   either descriptor fails with an error). End the summary with "...; the shim restores them for the agent alone, and a
   launch missing either fails with an error (accepted gap in detail)."
3. Two comments made false by the stack's rewording of R-Q3Z6C: the module doc of
   `crates/gui/farhelm-gui/src/desktop/menu.rs` ("Paste via File Upload, after Paste, is the terminal's alone") and the
   doc of `the_menus_commands_are_handled_app_wide_...` in `crates/gui/farhelm-gui/src/desktop/tests.rs` ("only a
   terminal has one"). Both should say a terminal or a directly integrated agent's surface.
4. `python3 -B scripts/test-gui-agent.py` fails `test_the_launch_choices_are_the_wires`: `LAUNCH_HARNESSES` in
   `scripts/gui-agent.py` lacks `antigravity_acp`, which the wire's `LaunchHarness` now has. Add it (and anything else
   in the harness that lists launch choices), and run the test.
5. The workspace test run at landing (recorder run 00b93976, arm64 Linux; 9,640 tests, one failure) fails
   `agent_listing_real_stack::a_custom_named_start_uses_the_catalog_and_restarts_after_removal`
   (`crates/farhelm/tests/e2e/agent_listing_real_stack.rs`, around line 647): the agent types it expects in the listing
   lack `antigravity-acp`, which the listing now includes. Update the expectation, then search the tests for other
   hand-written lists of every agent type that the stack's targeted runs did not reach, and run the full farhelm e2e
   binary once before delivering.

For the record, not to fix: the GUI end-to-end smoke at landing failed once on its Remove host step (run 26da7a00, the
question did not appear on the second Remove) and passed on a re-run at the same tree (run b3b50e68). The stack does not
touch that flow, so it is noted as a single observation, not as a finding against this plan. The app lifecycle suite,
the desktop app's tests, the doctests and clippy (including the desktop app with and without its test bridge) passed.

Run `python3 -B scripts/spec-for check` and the spec-compliance review on the PRs these edits touch before pushing, and
re-run the checks the fixes call for.

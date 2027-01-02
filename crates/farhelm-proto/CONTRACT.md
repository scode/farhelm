+++
summary = "The helm-supervisor wire protocol (hello and skew, framing, multiplexing and flow control, request/reply and upcall vocabulary, TCP relay and file-read channels, session identity types, the rule that every wire type exists once, here) and the disposable-environment vocabulary (ProviderKind static policy, recipe shapes and validation grammar)."
depends = ["crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/gui_api"]
wire_depends = ["crates/farhelm-helm/src/client","crates/farhelm-helm/src/environment","crates/farhelm-supervisor/src/agent_kind"]
implements_rules = ["R-5SAXR","R-E7RV8","R-GY219","R-8XZ82","R-J2P84","R-W8CDF","R-1TMAS","R-PEVNX","R-2D97P","R-JWW47","R-W2PMD","R-RHA5A","R-VZRF9","R-V8Z4G","R-GHTWC","R-MHSFN","R-KBW56","R-632BV","R-S2GM6","R-A2RY0","R-4KYS3","R-6PA0Z"]
exports = ["crates/farhelm-proto/src/grid","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/ntfy"]
implements = ["durability-and-upgrades","hosts-connection","agent-cli-core","agent-cli-launch","security","environments-recipes","environments-credentials","environments-containers","tensorlake-hosts","checkouts","open-url-and-tunnels","session-identity","hosts-ui","environments-sandbox-sessions","terminal-core","direct-agents","harness-antigravity","harness-claude","harness-codex","session-view","sessions-restart","sessions-lifecycle","session-list","session-status-row","sessions-delete","destructive-consent","harness-grok","agent-integration","notifications-notices","hosts-provisioning"]
mixed = ["crates/farhelm-proto/src","crates/farhelm-proto/src/ui_channel"]

[[owns]]
path = "crates/farhelm-proto/src/environment.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[owns]]
path = "crates/farhelm-proto/src/github_checkout.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[owns]]
path = "crates/farhelm-proto/src/io.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[owns]]
path = "crates/farhelm-proto/src/lib.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[owns]]
path = "crates/farhelm-proto/src/recipes.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[owns]]
path = "crates/farhelm-proto/src/session_ref.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[owns]]
path = "crates/farhelm-proto/src/tcp_relay.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[owns]]
path = "crates/farhelm-proto/src/text.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[owns]]
path = "crates/farhelm-proto/src/time.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[owns]]
path = "crates/farhelm-proto/src/version.rs"
tag = "permanent"
reason = "stays in crates/farhelm-proto/src"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 70 atomic wire rules (hello and skew, framing and flow control, session identity, supervisor connection heartbeat, browser forwarding, recipe shapes); splitting needs new submodules"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "73 wire rules take 14.3 KB to summarize. The hello, version gate, framing and message vocabulary have to agree at both ends of the connection."
+++

# The helm-supervisor protocol

What the helm, the supervisor and the other crates may rely on from the shared protocol crate: the hello and version
skew, framing and flow control on the one connection per host, the session identity types, the supervisor connection
heartbeat, browser forwarding, and the recipe vocabulary. The grid stream, the direct-agent stream, the GUI's API types,
the launch vocabulary and the ntfy/blocked-agent instruction shapes are the exported children `src/grid`,
`src/direct_agent`, `src/gui_api`, `src/launch` and `src/ntfy`. Several rules here describe how the helm or the
supervisor use the protocol; they live here because both ends must agree on them.

## Summary

**Wire types and the hello**

- R-5MTN3: UI channel wire types (envelope, push messages, every collection's entry type) live in one framework-free
  crate shared by helm and GUI; no hand-written mirrors.
- R-AF6SM: Connection setup exchanges protocol and build versions and refuses protocol incompatibility before any
  transfer begins; build versions never make the hello incompatible, and mixed builds with a compatible protocol are
  normal.
- R-KMQPJ: Beyond R-AF6SM, the helm-supervisor hello carries protocol and build versions, and an incompatible protocol
  is refused with a clear error at connect.
- R-GC02T: Every retained free-text field of the hello is length-capped at handshake decode (in detail), refused rather
  than truncated, with only length (never shape) checked; the helm's id and display tags are checked by fixed length and
  character class, and the unretained role is uncapped. On a protocol difference, helm and owner values that fail are
  ignored instead; later protocol versions neither add, remove nor rename a required field of either object, nor change
  the type of any field in them, so that each side still decodes the other's.
- R-V2WEV: The hello rejects a supervisor older than protocol 84, which would accept the trust selection and start
  Claude without applying it.
- R-AM8G7: The hello rejects a supervisor older than protocol 106, which would start a Codex launch without the
  reasoning effort, workspace trust and Guarded settings for later conversations that the supervisor now carries in its
  profile.
- R-P57RP: The hello's optional `helm` object carries the helm's owner id and display tag on both host connection and
  provisioning probe; the id is a domain-separated SHA-256 of the registry namespace.
- R-SJNQK: Only the host connection can claim ownership or answer agent requests; a provisioning probe only checks
  ownership; identity-less local tools keep full authority without claiming, except managed credential files (R-4FXJF).

**Versions and compatibility**

- R-X5BBH: The whole workspace carries one version number.
- R-GHG95: Within one protocol version, only a new optional defaulted field on a tolerantly decoded wire type is
  additive; any new field on a strictly decoded type, new tagged variant, or required field requires a bump once shipped
  (R-62WE3; strict types in detail).
- R-BHMV9: The protocol version bumps for any incompatible change to frames, messages or relied-on behavior, including a
  serde-additive field that is semantically load-bearing. Only Linux x86-64 and Apple silicon Mac supervisors advertise
  Claude (Farhelm) support. Require explicit true before approval. This does not establish installed prerequisites. Both
  terminal and direct sessions must identify the launch whose settings they report. Older saved rows without a number
  have unknown order. Only the helm marks disputes (R-86HKJ).
- R-62WE3: Once a protocol version has shipped, a new tagged variant, a required field, a new field on a strictly
  decoded type (R-GHG95), or a non-additive edit (such as making a field nullable) needs a version of its own; an
  additive field on a tolerantly decoded type (R-GHG95) does not.
- R-5ED51: A new tagged agent request or reply needs an exact-version handshake refusal for older peers, as R-GHG95 and
  R-AF6SM give every new tagged variant (protocol 25's `Restart` and `Restarted`, say).
- R-CQRM0: With a compatible hello, the helm compares build strings as SemVer for an advisory age signal; an unparsable
  value leaves age unknown and false.
- R-X5DJ0: The age signal adds `old_version`/`newer_version` to the connected REST state without changing the phase or
  routing; incompatible protocol shows `Needs update`, or `Too new` when the peer's is higher.
- R-HQCDG: A development helm (0.0.0 with a prerelease) never calls a peer newer and never refuses Setup or Update as a
  downgrade. It judges skew by protocol version alone.
- R-4R937: `farhelm_proto::version::UPGRADE_FLOOR` holds the release's minimum supported update source, currently
  `0.39.0`.
- R-DV5XJ: The floor comparison uses SemVer precedence without build metadata and never treats a development build or
  unparseable version as below the floor.

**Framing, flow control and writers**

- R-YNFPR: On top of the byte pipe runs one multiplexed framing protocol (JSON control, raw data channels), identical
  over the local unix socket and remote ssh.
- R-0V1J5: One framed connection per host carries control, terminals, uploads, downloads and TCP relays; frames are
  length(4) + kind(1) + channel(4) + body, channel 0 is control.
- R-069ZK: MAX_FRAME_LEN (8 MiB) counts kind, channel and body, not the length prefix; it bounds decode allocation, not
  the ordinary data chunk.
- R-K81QC: Each side has one writer that writes and flushes one complete frame before the next; partial frames from
  different channels never interleave.
- R-SC433: A frame already being written is never preempted.
- R-YQ1ZW: Uploads, downloads and relay data use at most 32 KiB per frame and a 4 MiB byte-credit window per stream
  direction, with cumulative-byte acks.
- R-30A29: The 32 KiB transfer chunk matches OpenSSH's default session-channel packet size; the 4 MiB window is byte
  credit, whatever the chunk size.
- R-HPH6N: Credit is earned after the bytes are consumed: uploads after each disk write, relays after a socket write,
  downloads when the helm's consumer takes a chunk from its queue.
- R-YX8B6: Uploads are rechunked independent of HTTP body boundaries; downloads fill frames across short reads (partial
  only at EOF); relays forward short reads at once.
- R-1RGP7: Grid messages target 32 KiB and may need a larger frame for one row; terminals and direct-agent streams use
  pause and resume, not transfer credit; a direct-agent stream never drops the agent's events to relieve backpressure
  and detaches a viewer whose input refusals fill its backlog.
- R-NVBSA: Terminal output toward the helm deliberately outranks downloads and tunnel data, which can slow or stall
  under heavy output; upload/tunnel credit toward the host outranks output (accepted gap).
- R-A265B: On either writer, 60 s without byte progress ends the whole connection and its channels; progress rearms it
  without dropping a partial frame, and a never-completing flush is bounded.

**Session fields**

- R-NBMWX: `SessionInfo` carries the agent ID, absent for the session's first agent. Restart keeps it and in-place
  Replace changes it. Receivers use it to drop the previous agent's state. Stop (including grouped Stop), Restart,
  Delete, Prompt and in-place Replace target that agent. Only a Stop whose card couldn't describe the target sends "no
  check" (R-CPAAY). Never treat an unreadable session as one with its first agent. Stop replies identify the stopped
  agent even without that check. Attach replies identify the attached agent. On forwarded agent requests the supervisor
  supplies the asking agent's ID and launch number. These checks require matching protocol versions (R-BHMV9).
- R-90XZN: `ReplaceAgent` names the session, supervisor launch number, agent ID and launch settings. If any changed,
  refuse before stopping the agent. Consent covers an ended agent, an agent that isn't working or even a working one.
  Ending an agent Farhelm can't judge takes separate permission at every level. A verified leftover needs neither
  (exceptions in detail, R-FWBYQ). A displayed failed run must match, including an unidentified failure only with the
  separate permission and while still unidentified. The request grants no authority over tabs.
- R-QN2KD: `AgentReplaced` gives a typed outcome. It distinguishes refusal (including whether only the separate
  permission was missing), a confirmed or uncertain stop without a start, failed start with or without restoration,
  uncertain start, unsaved start, success with the current session and any later failure as a notice, and nothing known.
  Report deletion and Restart availability where known (cases in detail). No message claims more than the outcome
  establishes.
- R-ATZEG: `TabInfo.number` is a tab's stable number, optional and omitted when absent, so replies from older
  supervisors and older cached rows still decode without a protocol bump (R-GHG95, R-W8FW7). Zero counts as absent, and
  no request names a tab by number. The supervisor and app use one function for displayed numbers (R-PEVNX, mixed
  versions in detail).
- R-399SH: `DeleteSession.guard` is always required; Stop and Delete independently guard tabs and either an ended agent
  or (for a non-ended direct Error) the displayed failed run (never both). Stop can independently refuse a working
  agent. The hello excludes peers lacking the guard (flag mapping in detail). An agent Stop card is the exception
  (R-1K60C). Its displayed zero guards tabs, but its status sets no agent guard.
- R-BE18C: `DeleteSession.force_damaged_records` (false and omitted by default) requires an `unconditional` guard and
  skips only launch records that cannot be read or decoded. `DeleteNeedsUnconditional` and `DeleteNeedsForce` mark
  refusals that an ordinary Delete of one session can override.
- R-CVRP0: `ErrorKind::RestartNeedsStopConsent` marks a Restart refused only because the target session's agent is
  working and the request did not permit stopping it (R-2AHS7), rather than a message-matched `Conflict`. The helm maps
  it to HTTP 409 for REST and GUI callers with the supervisor's text unchanged, and on the agent path turns it into a
  `Conflict` naming `--stop-if-running` (R-1QASV).
- R-6HNVR: Before resuming Codex (Farhelm), the owning helm gets the captured thread, goal state and launch from
  `InspectResumeGoal`. For an agent request the helm first authorizes the command, including any wrapper, and sets
  `use_authorized_launch` so inspection runs only that launch. On an agent Restart the supervisor refuses a stored
  launch mismatch before inspection. For a user request inspection runs the launch that captured the thread. An active
  or unknown goal requires explicit consent for that host and observation. For an agent request only a separate Allow
  counts, even with a standing grant. The supervisor checks again before stopping or resuming.
- R-M429Y: Marked Restart and both halves of marked Replace carry the batch precondition through YOLO answers, refusing
  changed actions and any resume with an active or unknown goal. Each half of Replace drains reports, refuses a source
  that can resume or can't be verified even where Delete's guard allows stopping it, and enforces that guard (fields,
  unverifiable cases and version gate in detail).
- R-0RPAD: An agent's Replace sends the same source, Delete guard and any copied launch on `CreateSession` and
  `DeleteReplacedSession`. A changed copied launch refuses either step (R-2TJWS). The supervisor refuses before creating
  when the guarded Delete would refuse, when an agent command is in flight on the source, when the source's launch was
  never confirmed, or when a recorded startup process of the source, a tab's included, may still be running. That check
  changes nothing on the source. It checks again on the removal. The hello excludes peers that would ignore it
  (R-BHMV9). A failed launch that leaves a session behind returns its ID in `AgentReplacementRetained`.
- R-5T2HF: SessionInfo.last_activity_at is unix seconds of the last time the supervisor saw the agent working or
  starting to wait for the user (R-R1Z4Y); absent decodes to 0, meaning unknown, never 1970, and a receiver then falls
  back to `created_at` for the displayed age.
- R-0QZ1T: `last_work_started_at` orders work bursts; absent is zero, zero falls back to `created_at * 1000`, never to
  `last_activity_at`.
- R-8F034: SessionInfo distinguishes an authoritative unknown status (from a permanently refused host, an unreadable
  later host or launch folder, another agent's later launch or a conflict at the recorded launch (cases in R-6EKEX), or
  a later launch of the session's own directly integrated agent awaiting its first state (R-N0Z5E), whose Unknown must
  replace any cached status, R-PR742) from a provisional unknown; the field defaults to provisional when absent so older
  cached rows decode (R-W8FW7), and the hello refuses older protocol versions because a peer ignoring it retains stale
  Exited (R-BHMV9, R-62WE3).
- R-SCEC9: `SessionInfo` carries confirmed background work and incomplete child observations separately (Codex and
  Claude child-wait gap in detail). Waiting can coexist with either. Stop clears both flags. Both default to false and
  are omitted when false.
- R-36NEP: `SessionInfo.restart_settling` is an additive bool, omitted when false (R-GHG95) and set only beside
  `SessionStatus::Running` while a restarted session is still starting up (R-54KKX). Receivers use it only to silence
  that restart's turn-finished sound (R-5SAXR).
- R-3YVZD: `AgentSession::host` is optional, so a reply can say a session exists without a host name the helm can vouch
  for.
- R-PSX9S: Every terminal detach carries a DetachCode (`taken_over`, `stalled`, `tab_closed`, `replaced`,
  `input_failed`, `other`) beside its free-text reason. A reported grid input failure uses `input_failed`, including
  when delivery is uncertain. The helm forwards both code and reason in its detached notice. A non-displacing attach
  refused because another client holds the terminal returns `ErrorKind::TakenOver` rather than a message-matched
  `Conflict`.
- R-JARWN: On an initial terminal or chat `Unavailable` attach refusal the supervisor marks `lasting_refusal` when
  waiting alone cannot help. It describes the same refusal as the reason. Missing or false establishes nothing. Keep the
  error kind and all permissions. Omit false and default to false on receipt.
- R-7WTY8: `ResolvedGithubCheckout` carries the frozen `keep_spare`; the hello refuses older protocols, and omitting
  false keeps old fingerprint bytes.

**Checkout caches**

- R-94R08: `ClearCheckoutCaches` names a closed scope (`ready_checkouts_only` or `all`) and requires full authority
  (R-SJNQK). After the sweep, `CheckoutCachesCleared` reports the number of repositories cleared, the number skipped as
  busy, the number of failures and the first failure's text cut to 4096 bytes at a character boundary. The helm
  reapplies that limit on receipt.

**Session identity**

- R-C8037: Inside the helm a session is `SessionKey { host, session_id }`; publicly it is a `SessionRef`: entry UUID,
  `:`, bare ID.
- R-AF06S: A `SessionRef` is split at byte 36, never at the first colon.
- R-CHFBM: Every list/create/mutation ingress admits session IDs of at most 40 bare bytes (77 full) and rejects empty,
  control-containing and dot-segment suffixes.
- R-R8TJB: Old cache payloads with unrepresentable IDs are skipped from public rows and counts without deleting their
  raw membership.
- R-TM18F: Supervisor wire IDs and credentials stay bare, under the existing larger relay limit.
- R-E8PAW: Snapshots and mutation claims carry the entry UUID; projection always qualifies a peer suffix with that
  captured prefix, even if removal wins after the reply.

**Supervisor connection heartbeat**

- R-GFD8X: Current helms set a two-minute input-silence limit on every environment and ordinary SSH supervisor
  connection. On those connections the client writer sends an empty channel-zero data frame every 30 s as heartbeat,
  without a new control variant or protocol bump.
- R-EPJJZ: The heartbeat timer belongs to the writer, independent of refresh, cache or database completion.

**Browser forwarding**

- R-B9GGV: After identity acceptance and before publishing Connected, the connection manager tells the supervisor to
  forward BROWSER (SSH rows) or not (Local rows) and awaits the acknowledgement.
- R-F2WFM: Mismatched and duplicate identities never configure browser forwarding.
- R-M1XH1: A refused or missing forwarding acknowledgement follows the existing connection-attempt deadline and retry
  path.
- R-HEM2F: The supervisor applies a process-local forwarding boolean before acknowledging; disconnect leaves it, and
  each accepted reconnect sets it explicitly.
- R-Z1YHJ: Actual link requests still require the owning helm's connection.
- R-J8ZYZ: Forwarding has no schema or per-session field: every next launch and new tab reads the current policy.

**Managed credential files**

- R-YRX91: `SyncCredentialFile` names a fixed slot (`agent_credentials` or `github_token`) with a nonzero per-slot order
  and bounded content redacted in `Debug`, answered by `CredentialFileSynced`, `CredentialFileBehind`,
  `CredentialFileReplaced`, or `Error` (bounds and semantics in detail).

**Recipes**

- R-MV2BV: Recipe wire types and validation live in the shared proto crate. Ordinary SSH hosts share the recipe checks
  for outbound tunnels (limits in detail). The UI runs the same checks before sending either kind of save.
- R-9HM01: Recipe saves, reads and configuration bundles allow a missing size only for a container-only base. Every
  supplied size must meet the same bounds, even when dormant (limits in detail).
- R-FDPRD: `RecipeBase` is tagged by `kind`: `tensorlake_ubuntu`, `image` (with `image`), `snapshot` (with
  `snapshot_id`), plus a container-image reference with login user.
- R-NKEZ1: Save and view payloads carry `base` separately from `packages`; the snapshot view records the base and
  packages actually built so staleness compares both. A container place carries a typed fact that its image's base or
  packages differ from the recipe's, set only while the recipe's base can run in containers.
- R-XD598: A recorded built snapshot without a `base` reads as Tensorlake Ubuntu.
- R-VF8M8: The recipe API refuses the old `source` payload shape.
- R-T1DS6: Recipe request decoding rejects the old `claude.token` / `codex.token` fields and the removed
  `claude_login_credential` / `codex_login_credential` names; credential decoding rejects the removed `claude_login` /
  `codex_login` kinds.
- R-8STPK: A recipe name is embedded verbatim, unsanitized, in its builder's sandbox name, so the name grammar only
  admits valid Tensorlake name parts.
- R-CC888: A recipe label is one line of at most 64 Unicode scalar values, counted without surrounding whitespace, which
  is dropped. A control character or a line or paragraph separator anywhere in the text, its edges included, is refused
  rather than trimmed. A blank label is no label. A payload or stored row without one has no label.
- R-EB2EB: Recipe package words must start with a lowercase letter or digit.
- R-EAETN: Outbound tunnel destinations for recipes and ordinary SSH hosts take DNS names, IPv4 literals or bracketed
  IPv6 literals.
- R-595EX: Endpoint base URLs, in recipes and in ordinary SSH hosts' credential choices, are http(s) without
  credentials, query or fragment.
- R-H8X3D: Recipe write bodies are capped at 64 KiB.
- R-W991D: An undecodable recipe request is refused 400 with its JSON decode diagnostic, and an undecodable stored row
  fails the listing with its decode diagnostic (recipes store credential names, never secret values).
- R-5S7YT: Successful recipe writes bump the invalidation feed. Settings reads the updated catalog and place state from
  the UI channel's pushed collections.
- R-WVPRC: The helm publishes readiness by immutable recipe name and place, including places without a host. Typed
  provider details drive status and actions wherever shown. Catalog build and preparation fields derive from the same
  projection.

## Rules

### R-5MTN3: Wire types exist once

Wire types live in one framework-free crate (`farhelm-proto` holds shared types today): the envelope, the push messages
and every collection's entry type. The helm serializes them and the GUI deserializes the same types. There are no
hand-written mirrors on either side.

Why: two copies of one type drifting apart is a documented bug class of the earlier GUI.

enforced_by: review

### R-AF6SM: The hello settles protocol compatibility

Beyond R-A3JGM and R-15A3P (what a host row says about an incompatible protocol): connection setup exchanges protocol
and build versions and refuses protocol-version incompatibility, so mixed protocol versions are refused before any
transfer begins. As far as the hello is concerned, build versions travel for diagnostics only: they never make it
refuse, and mixed builds with a compatible protocol are the normal steady state. The advisory age signal (R-CQRM0) and
Update's downgrade refusal (R-V0PFN) read the build versions separately.

enforced_by: test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch,
test:crates/farhelm-proto/src/io.rs::handshake_accepts_matching_versions,
test:crates/farhelm-proto/src/lib.rs::v30_and_v31_peers_refuse_each_other

### R-KMQPJ: A clear error at connect

Beyond R-AF6SM (the hello exchanges both versions and refuses an incompatible protocol): the refusal is a clear error at
the helm-supervisor connect.

enforced_by: test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch,
test:crates/farhelm-helm/src/manager.rs::version_skew_names_both_versions_and_recovers_when_the_host_upgrades

### R-GC02T: Hello field caps

The length-capped fields are `build_version`, `host_identity`, `helm.expected_host_identity`, `helm.take_over` and
`helm_owner_refusal.owner_revision` (256 bytes each), `auth.session_id` (1024 bytes, the session id cap) and
`auth.token` (128 bytes). The helm's `helm.id` must be 64 ASCII hex characters and its display tags (`helm.tag`,
`helm_owner_refusal.tag`) 4 lowercase ASCII letters or digits. `role` is not capped, because nothing retains it.

When the protocol versions differ, a `helm` or `helm_owner_refusal` value that fails these checks counts as absent, so
that the refusal still names both versions (R-7H7DZ). Only a value that decodes can be ignored: if a later protocol
version added, removed or renamed a required field of either object, or changed the type of any field in them, one side
could not decode the other's hello, and the version refusal would be lost.

Why: the peer's counterpart retains these for the connection's whole life, so an unbounded one is a memory cost a peer
chooses for the other side on every reconnect; a shortened identity would map two distinct hosts onto one claim; a host
identity is opaque to every consumer, so a format check would invent a compatibility rule nothing else has.

enforced_by: test:crates/farhelm-proto/src/io.rs::handshake_refuses_over_long_hello_fields,
test:crates/farhelm-proto/src/io.rs::handshake_accepts_ordinary_hello_field_lengths,
test:crates/farhelm-proto/src/io.rs::a_version_refusal_keeps_the_owner_and_ignores_malformed_ones,
test:crates/farhelm-proto/src/lib.rs::helm_hello_claim_and_refusal_are_structured, review

### R-V2WEV: The workspace-trust floor

Why: a supervisor before protocol 84 would accept the workspace-trust selection and start Claude without applying the
choice.

enforced_by: test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch, review

### R-AM8G7: The Codex profile floor

Why: from protocol 106 the helm leaves a new Codex launch's reasoning effort and workspace trust out of its start and
resume commands, and the supervisor writes them into the launch's per-session profile instead (R-46AQ9). For a Guarded
launch the supervisor also writes there the approval and sandbox settings that keep later conversations Guarded
(R-T7RS3), because the command's `--approve-for-me` covers only the conversation the launch opens. Supervisors released
before 106 never write that profile, so they would start Codex without these settings and say nothing.

The hello's exact-version check (R-AF6SM) is what enforces the floor: it refuses every other protocol version, older
supervisors included, before any launch can reach them.

enforced_by: test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch, review

### R-P57RP: The helm object in the hello

The id is a domain-separated SHA-256 hash of the helm's random registry namespace; the namespace itself stays in the
helm.

enforced_by: test:crates/farhelm-proto/src/lib.rs::helm_hello_claim_and_refusal_are_structured,
test:crates/farhelm-proto/src/lib.rs::hello_json_shape_is_pinned_with_and_without_host_identity, review

### R-SJNQK: What each kind of connection may do

Beyond R-231E4 (an unowned host records the first helm that connects to manage it): only the host connection can claim
ownership or answer agent requests (the shared agent relay's R-3Y589 says how the hello marks that). A provisioning
probe checks ownership and never claims it. An identity-less local tool keeps its full-authority path without claiming
the host or becoming eligible for agent requests, except managed credential files: the supervisor takes those only from
a helm's host connection (R-4FXJF). A session credential keeps its restricted authority.

enforced_by: test:crates/farhelm-proto/src/io.rs::handshake_distinguishes_host_connection_probe_and_tool,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_request_on_an_undeclared_connection_is_refused, review

### R-X5BBH: One version number

enforced_by: check:releasing/candidate.py, review

### R-GHG95: The additive rule

A new optional field with a decode default, whose omission a receiver can ignore harmlessly, is additive and may join a
protocol version whether or not that version has shipped, but only on a wire type that decodes tolerantly, ignoring
fields it does not know. A peer on an older build of the same version decodes the newer messages, ignoring the field,
and the newer peer fills the default when the older one omits it, so the older host keeps working and its sessions
simply lack the new detail. `todays_messages_decode_under_a_later_same_version_decoder` pins that today's messages still
decode under a later build of the same version that grew an optional field.

A type marked `#[serde(deny_unknown_fields)]`, or one that decodes through such a type, decodes strictly: an older build
of the same version refuses a field it does not know, and that refusal fails the whole message carrying the type. A new
field on a strict type is therefore never additive, however optional. The strict types include `SessionLaunch`, which
rides on the wire in session lists, creates and restarts, and `LaunchRequest`, with the launch types nested in them
(`CommandLaunch`, `LaunchSelection`, and a container's configuration, which decodes through the marked
`ContainerConfigWire`); the `NamedConversationStart` that creates and restarts carry beside the launch; and agent verb
payloads such as `SpawnPlacement`, `TemplateShortcutEdit`, `TemplateFieldClear` and `TemplateFields`. `SessionInfo`
itself decodes tolerantly, but its `launch` is a `SessionLaunch`, so a new launch field reaching an older helm of the
same version would fail the whole session list it rides in. A new tagged variant or a required field is not additive on
any type. Where a database also stores the type, its schema version has a rule of its own (R-DEZFA).

Why: a new tagged variant, or an unknown field on a strict type, is what an older decoder refuses outright instead of
ignoring, whereas a harmless defaulted field on a tolerant type stays compatible with peers on the same version. Do not
distort a wire design just to qualify as additive (R-Y8JWQ).

enforced_by: test:crates/farhelm-proto/src/lib.rs::todays_messages_decode_under_a_later_same_version_decoder,
test:crates/farhelm-proto/src/launch.rs::structured_selection_rejects_unknown_fields, review

### R-BHMV9: When the protocol bumps

The bump covers any incompatible change to frames, messages or behavior the helm relies on from a communicating
supervisor. A serde-additive field can still be semantically load-bearing: the non-displacing attach is the worked
example (a peer that ignores it displaces a client it was asked to leave alone, silently, on both ends). Decode
tolerance is why such a bump is required, not why it is unnecessary. A needed bump is routine, never a downside to
design around (R-Y8JWQ).

The helm also relies on the supervisor to identify the launch in each session sample, including terminal sessions.
`SessionInfo.launch_order` carries the supervisor generation within that session, independent of any direct permission
reading. Without it an older Rename can restore the wrong command and permission settings. Missing means unknown for
older saved rows. Only the helm marks an unresolved conflict as disputed (R-86HKJ).

The helm relies on the supervisor's hello to check platform support before offering Claude (Farhelm) approval. Only a
Linux x86-64 or Apple silicon Mac supervisor sends `claude_direct_supported: true`. Absence means unsupported. This does
not promise that Node, the SDK or the CLI is installed.

enforced_by: test:crates/farhelm-proto/src/lib.rs::screen_yolo_is_additive_and_false_is_omitted,
test:crates/farhelm-proto/src/lib.rs::hello_requires_explicit_claude_direct_support,
test:crates/farhelm-supervisor/src/service/connection.rs::supervisor_hello_carries_a_real_stable_host_identity, review

### R-62WE3: Shipped versions take only additive fields

Adding anything beyond R-GHG95's additive fields to a protocol version in flight is a one-time allowance for a version
that has not shipped, not a standing license. Once a protocol version has shipped, only an additive field on a
tolerantly decoded type (R-GHG95) may join it: a new tagged variant, a required field or a new field on a strictly
decoded type needs a version of its own, and so does a non-additive edit (such as making a field nullable) or a
semantically load-bearing field (R-BHMV9).

enforced_by: review

### R-5ED51: New tagged agent verbs need the exact-version refusal

This adds nothing to R-GHG95 (a new tagged variant is not additive) and R-AF6SM (the hello refuses an incompatible
protocol); it names the agent case. `AgentVerb::Restart` and `AgentReply::Restarted`, added in protocol 25, are such a
tagged request and reply, so older peers are refused at the handshake. `AgentSession::restart_offer`, added with them,
is a non-secret discovery field.

enforced_by: review

### R-CQRM0: The advisory age signal

Beyond R-W45YC (an unparsable build string leaves age unknown): prerelease ordering applies, and build metadata does not
change precedence.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::connected_build_age_uses_semver_and_tolerates_unknown_values

### R-X5DJ0: The age signal in the host's state

Beyond R-A3JGM (an older compatible build reads `Old version`; an incompatible protocol `Needs update`): the signal adds
`old_version` and `newer_version` to the connected REST state, without changing the `connected` phase or operational
routing.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::connected_build_age_uses_semver_and_tolerates_unknown_values,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::a_newer_host_reads_too_new_with_both_versions_on_hover,
review

### R-HQCDG: A development helm

Beyond R-15A3P (a newer supervisor reads `Too new` and gets no Update): a development helm is version `0.0.0` with a
prerelease, what every build from source reports. It sorts below every release, so it never calls a connected peer newer
and never refuses Setup or Update as a downgrade. A skewed host with the higher protocol still reads `Too new` there.

enforced_by: test:crates/farhelm-proto/src/version.rs::a_development_build_is_zero_zero_zero_with_a_prerelease, review

### R-4R937: Where the upgrade floor lives

Beyond R-Q1FGJ (every release has an upgrade floor, currently v0.39.0): the constant is
`farhelm_proto::version::UPGRADE_FLOOR`.

enforced_by:
test:crates/farhelm-proto/src/version.rs::the_upgrade_floor_uses_release_precedence_and_exempts_unknown_builds

### R-DV5XJ: The floor comparison

The shared comparison takes both the source version and the floor as inputs.

enforced_by:
test:crates/farhelm-proto/src/version.rs::the_upgrade_floor_uses_release_precedence_and_exempts_unknown_builds

### R-YNFPR: One framing protocol over any byte pipe

Frames are length-prefixed and carry a channel id and a type tag. Control messages are serde_json; data channels carry
their stream's own bytes (a terminal's grid messages, a file's or a relay's bytes). The same protocol runs over the unix
socket locally, so a local host and a remote host differ only in transport.

Why: JSON control frames keep the protocol debuggable by eye; binary data channels keep terminal and transfer throughput
off the control path.

enforced_by: test:crates/farhelm-proto/src/lib.rs::frame_roundtrip_control_and_data, review

### R-0V1J5: The frame layout

A frame has a four-byte length followed by a one-byte kind, a four-byte channel id and its body; channel zero carries
control.

enforced_by: test:crates/farhelm-proto/src/lib.rs::frame_wire_format_is_pinned

### R-069ZK: The frame ceiling

enforced_by: test:crates/farhelm-proto/src/lib.rs::frame_size_boundary_accepts_the_maximum_and_rejects_one_more

### R-K81QC: One writer per side

enforced_by: review

### R-SC433: No preemption mid-frame

enforced_by: review

### R-YQ1ZW: Transfer chunks and windows

enforced_by: test:crates/farhelm-proto/src/lib.rs::upload_consts_are_pinned,
test:crates/farhelm-helm/src/client.rs::send_upload_chunk_stalls_at_the_credit_window_then_progresses_after_an_ack

### R-30A29: Why the chunk is 32 KiB

Larger frames bought little on remote hosts. Smaller chunks increase the number of frames and acks per window without
changing its byte credit, so the window stays 4 MiB.

enforced_by: review

### R-HPH6N: Credit follows consumption

A download's credit is earned before the helm writes or forwards those bytes, when its consumer takes the chunk from its
bounded receive queue.

enforced_by: review

### R-YX8B6: How each stream fills its frames

enforced_by: test:crates/farhelm-helm/src/client.rs::send_upload_chunk_rechunks_a_single_buffer_at_upload_chunk_bytes,
test:crates/farhelm-supervisor/src/service/downloads.rs::short_reads_fill_frames_before_consuming_byte_credit,
test:crates/farhelm/tests/e2e/tcp_relays.rs::short_http_request_receives_response_without_half_closing

### R-1RGP7: Grid messages and terminals' flow control

Pause and resume is the grid stream's (`src/grid`). A direct-agent stream (`src/direct_agent`) rides the same attachment
machinery, so it pauses and resumes the same way and never drops the agent's events to relieve backpressure: a viewer
that cannot keep up is detached instead, as one paused past the stall timeout is (R-HXE7S), and a new attach starts from
a fresh snapshot. An attachment holds a few refusals of the viewer's own input. If another refusal won't fit, the
supervisor detaches that viewer with `other` so it reattaches automatically. The snapshot and the prompt record that
follows it settle the viewer's outstanding prompts (R-A70GF). Otherwise a viewer could wait forever for an answer.

enforced_by: test:crates/farhelm-helm/src/client.rs::a_grid_stream_is_paused_and_bounded_by_its_reply,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_full_refusal_backlog_detaches_for_a_new_snapshot,
review

### R-NVBSA: Terminal output outranks transfers toward the helm

Accepted gap: terminal output from a host intentionally takes precedence over downloads and tunnel data toward the helm,
so those transfers can slow or stall while terminal output stays heavy. Uploads and tunnel data toward the host are not
queued behind that output; their returning credit has priority over it.

enforced_by: test:crates/farhelm/tests/e2e/attachment_uploads.rs::an_ack_arrives_ahead_of_a_backlog_of_terminal_output,
review

### R-A265B: A stalled writer ends the connection

This is separate from a terminal's pause deadline and from an upload's progress deadlines.

enforced_by:
test:crates/farhelm-supervisor/src/service/connection.rs::drain_writer_aborts_and_awaits_on_sustained_no_progress,
test:crates/farhelm-supervisor/src/service/connection.rs::drain_writer_waits_through_progress_and_returns_on_completion,
review

### R-ATZEG: A tab's number on the wire

Decoding accepts zero rather than failing, since one bad value would otherwise reject the whole session list. The
supervisor and the app derive shown numbers through one shared function (R-PEVNX), so a Stop's notice names tabs as the
strip does when both run the same version of it on the same tabs. Otherwise a name in the notice can differ from the
strip's (accepted). An older helm ignores the field and numbers tabs by position, and a tab without a stored number is
named from a list that may have changed. That costs only a word in a message, because Close and attach use the tab's ID.

enforced_by: test:crates/farhelm-proto/src/lib.rs::tab_numbers_round_trip_in_lists_and_open_replies,
test:crates/farhelm-proto/src/lib.rs::tab_numbers_reserve_stored_numbers_before_filling_gaps

### R-NBMWX: Which agent a session has

A changed ID means Replace recorded a launch. It doesn't prove the new agent started. Undo restores the previous ID. An
older cached row decodes as a first agent. That is a specific target, distinct from waiving the check. Each Stop inside
a grouped Stop and suspend names its own target (R-RTG00). A shell tab has no agent ID on attachment.

`SessionStopped.agent_instance` comes from the entry under the lifecycle claim. An unchecked Stop may have waited behind
Replace, or another Replace may have followed the Stop before the helm handled its reply.

enforced_by: test:crates/farhelm-proto/src/lib.rs::stop_requires_an_explicit_target,
test:crates/farhelm-proto/src/lib.rs::attached_json_shape_is_pinned,
test:crates/farhelm-proto/src/lib.rs::agent_relay_pair_has_pinned_json_tags,
test:crates/farhelm-proto/src/session_requests.rs::grouped_stop_request_is_strict, review

### R-90XZN: What a Replace names and allows

The app sends what the row or question showed (R-9BG71). For an agent's request the card fixes the agent ID and any
copied launch settings (R-2TJWS). The launch number, and the settings when the request describes a new launch, come from
the helm's live reading after Allow. That lets a Restart happen while the card waits and still detects a change between
the reading and the stop. Only `--stop-if-running` authorizes stopping a running agent here. It grants the highest level
and the separate permission.

The launch number must come from the supervisor. A repeated request after a launch fails that check, so Replace has no
retry key. The failed-run check follows R-399SH except that `unknown` matches a still unidentified failure with the
separate permission. If the failure is gone or the run can now be identified, refuse.

A leftover belongs to another launch, or to the session's own run if its runtime was lost while it showed as ended.
Another agent's host at the session's launch number or later needs the separate permission. So does a host whose process
is known but that doesn't answer usefully (R-FWBYQ). An unverifiable process still refuses.

enforced_by: test:crates/farhelm-proto/src/lib.rs::replace_keeps_the_target_and_separate_unknown_consent, review

### R-QN2KD: How a Replace ended

A refusal means the session's agent wasn't stopped. Settling a leftover can still have ended its starter. A confirmed
stop without a start and a restored record say whether Restart is offered. A confirmed stop, failed restoration or
uncertain start reports a known deletion. Even a saved start doesn't mean the agent is still running. The message is for
display. A lost connection is a separate case, outside these outcomes. The hello excludes peers without the message
(R-5ED51).

enforced_by: test:crates/farhelm-proto/src/lib.rs::replace_keeps_the_target_and_separate_unknown_consent,
test:crates/farhelm-proto/src/lib.rs::replace_returns_the_new_agent_with_a_notice, review

### R-399SH: Delete guard

The helm sends the guard from the displayed action (R-9BG71), including on the source Delete of a Replace. In the Delete
query and Replace body, `only_if_agent_ended` requests `agent_ended` and `refuse_if_tabs_open` requests `no_tabs`. Both
together, or `only_if_nothing_alive` alone or with other liveness flags, request `nothing_alive`. With no checks
requested the helm sends `unconditional`. `force_damaged_records=true` in the ordinary Delete query is refused beside
any liveness flag, `failed_run` or environment-Delete flag, and is sent with an `unconditional` guard.

An agent Stop card is the exception (R-1K60C). Its displayed zero guards tabs, but its status sets no agent guard.

A direct Error carries the supervisor's opaque `failed_run` (32 lowercase hexadecimal digits). It also carries
`agent_ended`, set when the supervisor knows that run's agent has ended; it defaults to false and is omitted from the
wire when false, so a cached row written before the field existed reads it as false (not known to have ended), and a
grid session's Error never carries it (a terminal agent's Error counts as ended regardless). While `agent_ended` is
false, a displayed direct Error requires the run check: without an identity, including one cached before the field
existed, it requires the check with `unknown`, which never matches. Once `agent_ended` is set, the displayed row takes
the ended-agent check like any ended session, and connected environment session Delete omits `failed_run` for it. The
row keeps its `failed_run` all the same, because a run check sent while the agent was still shown running must keep
matching the same run after it ends (`SessionInfo::failed_run`, beside the guard selection in
`SessionInfo::failed_run_guard`); a queued bulk Replace's run check likewise still describes a source whose run has
since ended. An omitted request field means no run check. Terminal errors keep their ended-agent check.

Stop and connected environment session Delete send `failed_run` on `StopSession` and `DeleteSessionOrSeal` respectively.
The ordinary Delete query and Replace body send it as `failed_run` too. The helm forwards it in `DeleteSession.guard` as
`failed_run` with `run` and `refuse_if_tabs_open`. The helm refuses a run check combined with an ended-agent
requirement. Support is required at the hello (R-BHMV9) because a peer ignoring a check could end a new run or tab.

`StopSession.refuse_if_working` requests the supervisor's working-agent check (R-9BG71), independently of all three
conditions above. It defaults to false and is omitted when false. The hello must exclude peers that could ignore a true
value (R-BHMV9).

enforced_by: test:crates/farhelm-proto/src/lib.rs::stop_and_delete_json_shapes_are_pinned,
test:crates/farhelm-proto/src/lib.rs::failed_run_uses_one_strict_spelling_for_query_and_json,
test:crates/farhelm-proto/src/lib.rs::a_direct_error_requires_positive_evidence_of_the_same_failed_run,
test:crates/farhelm-proto/src/lib.rs::an_ended_direct_error_takes_ended_agent_guards_and_still_matches_its_run,
test:crates/farhelm-helm/src/sessions_tests.rs::delete_and_replace_reject_conflicting_agent_conditions,
test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_forwards_its_precondition,
test:crates/farhelm-helm/src/sessions_tests.rs::mixed_force_delete_leaves_approvals_alone_before_routing,
test:crates/farhelm-helm/src/sessions_tests.rs::standalone_delete_only_offers_stronger_consent,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_forwards_its_source_delete_precondition,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_preserves_the_card_guard_and_checkout_notice,
test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch, review

### R-BE18C: Consent to override a refused Delete

Any other guard with `force_damaged_records` is `InvalidRequest`. An unconditional guard alone gives no permission to
skip a record (R-A2RY0). `DeleteNeedsUnconditional` means only something an unconditional Delete can end is in the way.
`DeleteNeedsForce` means a launch record cannot be read or decoded. Neither is sent when something no override can clear
was also found in the way (R-M9NRD, R-JTD92). `DeleteSessionOrSeal` answers with the same kinds but has no override. The
helm uses them there only to say that deleting the whole environment removes the session.

A peer that ignored the flag or did not know the kinds would act wrongly, so they need a protocol bump (R-GHG95,
R-BHMV9, R-62WE3).

enforced_by: test:crates/farhelm-proto/src/lib.rs::stop_and_delete_json_shapes_are_pinned,
test:crates/farhelm-proto/src/lib.rs::stop_and_delete_roundtrip_through_frames,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_reports_override_refusals_as_conflicts,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_forwards_its_source_delete_precondition,
test:crates/farhelm-helm/src/lib.rs::bare_delete_override_kinds_are_unmarked_conflicts, review

### R-CVRP0: Restart needs permission to stop work

The wire spelling is `restart_needs_stop_consent`. The agent remedy applies only to this refusal from the supervisor on
a Restart sent without stop consent. A refusal of Stop itself still uses `Conflict` for a working agent.

enforced_by: test:crates/farhelm-proto/src/lib.rs::restart_needs_stop_consent_round_trips_on_the_wire,
test:crates/farhelm-helm/src/lib.rs::restart_needs_stop_consent_stays_a_plain_conflict,
test:crates/farhelm-supervisor/src/service/core.rs::unconfirmed_restart_is_refused_only_while_the_agent_is_working,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_rechecks_background_work_at_close,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_asks_again_for_consent_after_settling_earlier_starts,
test:crates/farhelm-helm/src/agent_requests.rs::agent_restart_preserves_the_supervisors_consent_check

### R-6HNVR: Consent to work before the first prompt

`InspectResumeGoal` checks metadata without stopping a session or resuming a thread. For Restart the helm sends the bare
session ID and any edited launch and named start. For a named create or a Replace with that names a conversation, it
sends the directory, resolved launch and named start. For an agent request the helm sets `use_authorized_launch` and
supplies the command it authorized, including on plain Restart. The supervisor checks that launch against the stored one
on Restart before running it. Otherwise inspection runs the capture's launch (R-KA324).

The supervisor answers `ResumeGoalInspected` for a captured Codex (Farhelm) root on this host, with the thread ID, the
proposed launch, the stored launch on Restart and the goal state. An active goal carries a fingerprint so one active
goal cannot stand in for another. A failed goal read counts as unknown. No goal text travels here.

The owning helm binds the observation to the destination entry, incarnation and installation identity. Only an inactive
goal can proceed without the user's own answer. An agent's request for any other state requires Allow on
`LaunchWithGoal` or `RestartWithGoal`, whose distinct tags prevent a window that cannot show the warning from approving.
No standing permission substitutes.

`CreateSession`, `RestartSession` and `ReplaceAgent` carry the observation as `goal_consent`. Omission grants nothing.
The supervisor checks the thread, launches and goal state again before stopping or resuming. A change refuses the
request. No field in the observation supplies a command to execute. The hello excludes peers that would ignore this
check (R-BHMV9).

enforced_by: test:crates/farhelm-proto/src/lib.rs::resume_goal_inspection_roundtrips,
test:crates/farhelm-proto/src/approvals.rs::goal_cards_require_a_window_that_can_warn, review

### R-M429Y: Restart/Replace on marked sessions

For R-CH7N8 and R-T6SEX, `bulk` on the restart or replace body survives a YOLO answer, including a guarded Replace that
supplies a new launch. The helm sets `RestartSession.bulk` for Restart. For Replace, `CreateSession.bulk_replace` names
the source on that supervisor and carries its Delete guard. `DeleteSession.bulk_replace` asks for the eligibility check
again alongside the ordinary guard on that source. Omission means an individual action.

A batch cannot grant goal consent (R-6HNVR). The supervisor refuses a marked Restart with an active or unknown goal even
if the request carries an answer. A row that needs an individual Restart never falls through to Replace.

The supervisor checks the marked session is still eligible at dispatch. Before each half of Replace it drains pending
conversation reports and refuses a resumable or unverifiable source. A directly integrated agent's session listed as
Error only for a recorded launch error, while its run is still going and hasn't failed, is unverifiable: the agent can
still name a conversation. It is refused even where the Delete guard allows stopping that run (R-9BG71). So is one whose
host ended before Farhelm had read the output it knew was there. The same goes for a host that answered a new connection
and was lost before Farhelm had finished checking the agent's process, unless all its output is known to have been read.
Accepted gap (R-XJFA6): a chat session whose agent opened a conversation and ended unseen while the supervisor was not
running has no recorded conversation or unread output and is treated as replaceable. The same goes for a chat session
whose newly started agent wrote more output than is kept for it (32 MiB) while the supervisor was disconnected from it,
so that its opening reply was dropped. Why: no agent is known to write that much before its first prompt, and no message
sent through Farhelm had been answered. Before creation the Delete guard must still match (a run check whose run has
since ended still matches, R-399SH). After creation the original guard limits what Delete can stop. A tab closing in the
meantime need not leave two sessions. The hello excludes older peers (R-BHMV9) because one ignoring these fields could
erase a resumable session.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_lost_while_its_output_waits_leaves_it_unread,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_lost_during_pinning_leaves_unread_unless_the_exit_was_read,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_input_poll_can_report_output_ahead_of_the_stream,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_closed_input_poll_keeps_unread_output_without_settling_input,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::bulk_replace_keeps_a_session_lost_during_pinning,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::bulk_replace_refuses_a_run_whose_output_was_never_all_read,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::bulk_replace_refuses_an_unsaved_conversation_after_a_failed_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_lost_clear_hides_the_old_id_but_still_blocks_bulk_replace,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_lost_while_catching_up_leaves_its_conversation_to_the_reading,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::the_conversation_named_furthest_into_the_output_is_kept,
test:crates/farhelm-helm/src/sessions_tests.rs::bulk_replace_checks_the_live_offer_before_creating,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_forwards_its_source_delete_precondition,
test:crates/farhelm-helm/src/sessions_tests.rs::restart_session_conflict_reaches_the_caller_as_409_with_its_message,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::bulk_replace_keeps_a_session_whose_first_report_is_waiting_at_exit,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::bulk_replace_keeps_the_source_on_a_retry_and_on_a_late_resume,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::bulk_restart_refuses_a_live_idle_agent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_agent_that_can_continue_nothing_withdraws_restart_and_keeps_the_capture,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::bulk_replace_refuses_an_ended_run_whose_conversation_was_never_recorded,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::bulk_replace_refuses_a_launch_error_beside_a_run_still_going,
review

### R-0RPAD: The source of an agent's Replace

`CreateSession.agent_replace` carries the source's bare session ID (R-TM18F) and the guard for its later Delete
(R-399SH). A marked Replace's `bulk_replace` would also refuse a resumable source (R-M429Y). An agent can deliberately
replace one.

For a copy, `expected_launch` is the saved launch before applying destination trust. The supervisor compares it under
the source's lifecycle claim at each step. A different launch at removal leaves both sessions. A request describing a
new launch omits the comparison. `DeleteReplacedSession` uses the ordinary Delete handler and reply, with the
agent-request fence and without an override.

Finding a reason to refuse only after creation can leave two programs running in one folder. The first check must leave
the source alone even when Delete would settle an unfinished launch by ending it (R-5ET5A). It reserves nothing. The
later Delete can still refuse if more has started meanwhile (R-SBZ3E).

For an agent's Replace, a retained session after a failed launch is neither a clean refusal nor a successful create.
`AgentReplacementRetained` names the new record so the helm can tell the caller which session to inspect and save a
notice even if the caller has stopped listening (R-3SVK0). The original stays untouched (R-5ET5A).

enforced_by: test:crates/farhelm-proto/src/lib.rs::agent_replace_create_requires_its_source_and_guard,
test:crates/farhelm-proto/src/lib.rs::agent_replace_removal_preserves_the_copied_launch,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::agent_replace_checks_the_copied_launch_before_creation_and_removal,
test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::agent_replace_reports_only_a_retained_session,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::agent_replace_reports_an_unconfirmed_launch_by_id,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::agent_replace_checks_tabs_before_creating,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::crossed_agent_replacements_start_nothing,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::agent_replace_refuses_an_unconfirmed_launch_under_every_guard,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::agent_replace_leaves_a_running_tab_starter_alone,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::agent_replace_leaves_a_direct_agents_starter_alone,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::agent_replace_can_remove_an_unresponsive_adopted_host,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::agent_replace_refuses_incompatible_create_fields_before_admission,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::agent_replace_checks_scopes_without_marking_the_session_for_deletion,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::agent_replace_requires_readable_records_and_identifiable_processes

### R-5T2HF: Last activity

`last_activity_at` sits beside `created_at` in `SessionInfo`: the last time the supervisor saw that session's agent
working or starting to wait for the user, on its terminal or, for a directly integrated agent, in its protocol. Which
samples and lines count, and the accepted gap after the supervisor was away, are in
`crates/farhelm-supervisor/src/service/status`, R-R1Z4Y. Absent means the sender predates the field; it decodes to 0,
which means unknown and never an instant in 1970. A receiver reads unknown as "fall back to `created_at`": the protocol
crate's effective activity is the creation time then, and the session list shows that as the age (R-7X9TB).

enforced_by: test:crates/farhelm-proto/src/lib.rs::the_effective_activity_falls_back_to_creation_time_only_when_unknown,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::only_what_the_agent_does_dates_its_activity

### R-0QZ1T: The work-burst ordering key

`SessionInfo::last_work_started_at` is the millisecond ordering key for the session list's stable work bursts. The
fallback uses saturating integer arithmetic.

Why: falling back to `last_activity_at` would let continued output undo the stable ordering.

enforced_by: test:crates/farhelm-proto/src/lib.rs::effective_work_start_falls_back_stably_and_saturates

### R-8F034: Authoritative and provisional unknown

`SessionInfo.unknown_authoritative` is a bool, omitted when false and set only beside the Unknown it describes. The helm
stores these rows as JSON in `helm.db`'s `session_cache`, and rows cached before protocol 113 omit the field, so they
decode as provisional with no schema change.

enforced_by:
test:crates/farhelm-proto/src/lib.rs::an_authoritative_unknown_is_marked_and_an_unmarked_one_is_provisional,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::another_terminal_agent_blocks_recovery_until_its_host_is_gone,
test:crates/farhelm-supervisor/src/service/status.rs::a_host_refused_for_good_lists_as_an_authoritative_unknown,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_later_terminal_launch_is_unknown_whatever_the_backup_says

### R-SCEC9: Background work on a session row

`SessionInfo.has_background_work` reports a running subagent or a command continuing past its turn.
`SessionInfo.background_work_unknown` says Farhelm cannot account for all child activity. The two booleans are
independent. For example, losing track of one child needn't change what Farhelm knows about another. Each missing field
reads as false so rows cached without them still decode.

`reports_work` counts Running and Waiting with confirmed background work. `activity_uncertain` counts Unknown and
incomplete child reports. Restart uses the former (R-ZHVGQ). Suspend considers both (R-AM9XZ, R-0QQ0X). Keep both flags
with a retained status (R-PR742) and clear them when recording a successful Stop.

Accepted gap (temporarily accepted): `has_background_work` counts only running subagents and outliving commands. When
only a child awaits permission and neither is present, `reports_work` is false even with an active main Codex or Claude
turn (R-ZHVGQ, R-N0Z5E, R-AM9XZ, R-0QQ0X).

enforced_by: test:crates/farhelm-proto/src/lib.rs::waiting_background_work_round_trips_independently,
test:crates/farhelm-helm/src/session_cache.rs::provisional_reply_preserves_background_work_and_gaps, review

### R-36NEP: A restart that is still settling

An absent field reads as false, so older supervisors, older helms and rows cached before the field existed keep working,
and no protocol bump is needed (R-62WE3). Ignoring it only brings back the sound (R-BHMV9). It never changes the
displayed status, effective waiting (R-12H9H) or a lifecycle guard. Whenever the helm keeps a cached status, it keeps
this flag with it (R-PR742). When Stop turns a recorded live status into Exited (R-86HKJ), the helm clears the flag.
Otherwise it takes the incoming value.

enforced_by: test:crates/farhelm-proto/src/lib.rs::restart_settling_defaults_to_false_and_only_true_is_sent, review

### R-3YVZD: A session without a vouched host

A reply carrying a row the helm just mutated or created can say "there is a session here but no host name I can vouch
for" instead of encoding that as an empty string indistinguishable from a real value.

enforced_by: review

### R-PSX9S: Detach codes

A non-displacing attach refused because another client holds the terminal is `ErrorKind::TakenOver`, never a `Conflict`
recognized by its message. The reason is display text and its wording is free to change.

A viewer recognizes a reported grid input failure by its code, even when the reason changes. An unavailable shell tab's
initial refusal still uses `other` with the separate marker in R-2VD3M.

enforced_by: test:crates/farhelm-proto/src/lib.rs::detach_code_spellings_are_pinned,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::rejected_grid_input_detaches_without_echoing_or_accepting_more_input,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::unconfirmed_grid_input_detaches_without_another_key,
test:crates/farhelm-proto/src/lib.rs::error_kind_json_shape_is_pinned, review

### R-JARWN: A lasting attach refusal

Only an initial `Unavailable` reply to a terminal (including a shell tab) or chat attach can carry
`lasting_refusal: true` on `ControlMsg::Error`. The supervisor derives the bit and reason from the same observation. A
confirmed unsafe directory needs repair even if Farhelm keeps checking it. An inconclusive read does not establish that
waiting cannot help. Omit false and default to false on receipt. This changes neither the error kind nor what the user
may do.

enforced_by: test:crates/farhelm-proto/src/lib.rs::lasting_refusal_is_additive,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unsafe_folder_marks_main_and_tab_refusals_until_repair,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_leaves_a_direct_agent_unavailable_while_its_socket_directory_is_refused,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_grid_attach_to_a_placeholder_is_refused_until_a_runtime_replaces_it,
review

### R-7WTY8: The frozen spare choice

Why: a receiver ignoring `true` would behave differently, so older protocols are refused.

enforced_by: test:crates/farhelm-proto/src/github_checkout.rs::payloads_round_trip

### R-94R08: Clearing a host's cached repositories

The supervisor, helm and GUI share the scope and result types defined here (R-5MTN3). Cutting the first error to 4096
bytes at a character boundary keeps the reply far below `MAX_FRAME_LEN` (R-069ZK). The helm applies the limit again to
what a host sends (R-BN9KY).

enforced_by: test:crates/farhelm-proto/src/lib.rs::checkout_cache_clear_roundtrips_and_correlates,
test:crates/farhelm-helm/src/checkout_config.rs::reenable_skips_discard_and_clear_bounds_host_errors,
test:crates/farhelm-supervisor/src/service/handlers.rs::github_checkout_dispatch_paths_preserve_authority_and_require_configuration,
review

### R-C8037: SessionKey and SessionRef

`SessionKey` holds the never-reused integer registry entry number and the supervisor's bare session ID. Public REST
paths and replies, agent replies, and selection and approval descriptions use `SessionRef`.

enforced_by: test:crates/farhelm-proto/src/session_ref.rs::a_reference_round_trips_its_exact_entry_and_opaque_suffix,
review

### R-AF06S: Parsing a SessionRef

The 36 bytes are the entry UUID; the bare suffix may itself contain colons.

enforced_by: test:crates/farhelm-proto/src/session_ref.rs::a_reference_round_trips_its_exact_entry_and_opaque_suffix,
test:crates/farhelm-proto/src/session_ref.rs::malformed_and_noncanonical_prefixes_are_refused

### R-CHFBM: The session ID admission bound

The limits are UTF-8 bytes. The shared admission predicate also validates checkout-origin IDs, and the bound holds at
every peer ingress independently of the supervisor relay allowance (R-TM18F).

enforced_by: test:crates/farhelm-proto/src/session_ref.rs::the_small_bare_and_full_limits_are_inclusive,
test:crates/farhelm-proto/src/session_ref.rs::empty_control_and_dot_suffixes_are_refused, review

### R-R8TJB: Unrepresentable cached IDs

These are payloads cached before the bound whose IDs cannot be represented as a `SessionRef`.

enforced_by: test:crates/farhelm-helm/src/store.rs::cache_admission_and_reads_require_representable_session_references

### R-TM18F: The supervisor wire stays bare

They are not entry-qualified, and the relay limit bounds them rather than the 40-byte admission bound.

enforced_by: test:crates/farhelm-helm/src/terminal.rs::qualified_terminal_attach_and_later_resize_keep_bare_wire_ids,
review

### R-E8PAW: Projection uses the captured entry

Host snapshots and mutation claims carry the entry UUID together with their connection provenance. Projection never
parses a peer's suffix as a full reference.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::session_views_qualify_prefix_looking_suffixes_and_related_references,
test:crates/farhelm-helm/src/sessions_tests.rs::mutation_replies_qualify_all_session_reference_fields, review

### R-GFD8X: The supervisor connection heartbeat

The input deadline and heartbeat go together (R-D7275, R-6E396). The client's writer emits the heartbeat between queued
frames, giving a due heartbeat priority. No channel can be allocated at zero, so the supervisor's data router ignores
the frame, older supervisors included.

enforced_by: test:crates/farhelm-helm/src/manager.rs::tensorlake_heartbeats_survive_cache_work_beyond_the_proxy_budget,
review

### R-EPJJZ: The writer owns the heartbeat

enforced_by: test:crates/farhelm-helm/src/manager.rs::tensorlake_heartbeats_survive_cache_work_beyond_the_proxy_budget

### R-B9GGV: Forwarding is set before Connected

Beyond R-EEXD3 (the helm's own machine gets no BROWSER): the request is `SetBrowserForwarding`, answered by its
operation-specific `BrowserForwardingSet` acknowledgement. Identity acceptance includes accepted identity-less peers.

enforced_by: test:crates/farhelm-proto/src/lib.rs::browser_forwarding_has_distinct_request_and_reply_wire_directions,
test:crates/farhelm-helm/src/manager.rs::browser_forwarding_acknowledgement_is_required_before_connection,
test:crates/farhelm-helm/src/manager.rs::browser_forwarding_is_explicitly_disabled_on_local_connections

### R-F2WFM: Only accepted identities configure forwarding

enforced_by: review

### R-M1XH1: A failed acknowledgement

enforced_by: test:crates/farhelm-helm/src/manager.rs::browser_forwarding_refusal_fails_connection_and_recovers

### R-HEM2F: The supervisor's forwarding switch

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::browser_forwarding_is_applied_before_its_acknowledgement, review

### R-Z1YHJ: Link requests need the owner

The link requests are the ones the forwarded BROWSER makes.

enforced_by: review

### R-J8ZYZ: No stored forwarding state

Beyond R-S89FH (agents get BROWSER at their next launch and new tabs at once): no per-session placement field is needed.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::browser_forwarding_is_remote_only_and_preserves_tab_environment,
review

### R-YRX91: Managed credential file requests

The slots are `<state_dir>/agent-credentials` and `<state_dir>/github-token`, the files the supervisor already reads at
every spawn (the agent-credentials shared contract). A closed slot set means a helm cannot use the request to write
anywhere else on the host, a vendor's configuration included. Agent-credentials content is at most 1 MiB and a GitHub
token at most 4096 bytes. The agent-credentials bound equals the supervisor reader's own cap (`MAX_FILE_BYTES` in
`crates/farhelm-common/src/recipe_credentials.rs`), so the supervisor never installs a file its spawn path would refuse;
this crate does not depend on `farhelm-common`, so a supervisor test pins the equality. The content travels as
`SecretText`, whose `Debug` is redacted, because `ControlMsg` derives `Debug` and a misrouted message is logged with it
(R-TD045). Only a helm's declared host connection may send it (R-4FXJF, R-SJNQK).

`order` is the helm's place for the delivery among its deliveries to that host's slot, and later deliveries carry
greater orders. `CredentialFileSynced` means the slot holds this request's content (or no file, for a removal).
`CredentialFileBehind { tried }` means the supervisor wrote nothing because the request's order is not above `tried`,
the last order whose file operation it attempted on that slot (successfully or not), so that a request read late cannot
undo a newer one (R-4FXJF); a helm that still wants its content in place resends it above `tried` (R-0FYHC).

`CredentialFileReplaced` means the supervisor wrote nothing, whatever the order, because a helm connection it admitted
after the request's own has sent it a credential file since (R-4FXJF). It is a reply variant of its own rather than an
`Error` text, so no wording is part of the protocol; what the helm makes of it is R-26B5T's and R-0FYHC's.

enforced_by: test:crates/farhelm-proto/src/lib.rs::credential_file_slots_report_their_own_bounds,
test:crates/farhelm-proto/src/lib.rs::credential_file_sync_is_a_request_reply_pair_with_a_stable_wire_shape,
test:crates/farhelm-proto/src/lib.rs::credential_file_sync_debug_never_prints_the_secret,
test:crates/farhelm-supervisor/src/service/credential_files.rs::the_synced_agent_file_bound_is_the_readers_cap,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_request_read_on_a_replaced_connection_is_refused,
test:crates/farhelm-helm/src/client.rs::credential_file_sync_succeeds_only_on_its_own_reply

### R-MV2BV: One recipe vocabulary

The types live in `farhelm_proto::recipes` (re-exported at `farhelm_proto::tensorlake::recipes` for compatibility). Its
`check_tunnels` accepts at most 32 mappings. Both ports must be nonzero, and the remote listening ports must be distinct
and exclude port 22. The destination host follows R-EAETN.

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::wire_shapes_are_tagged_and_saves_are_strict,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::tunnels_are_checked,
test:crates/farhelm-proto/src/recipes.rs::stored_tunnels_fail_closed_without_echoing_input, review

### R-9HM01: Size validation across recipe representations

The bounds are 1–64 CPUs, 1–512 GB of memory and 1–4096 GB of disk, all whole numbers. A dormant size can become active
again on a base change (R-BDE4P), so it has to pass the same checks.

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::recipe_size_follows_base_support,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::sizes_are_bounded_and_non_zero,
test:crates/farhelm-helm/src/store/config_bundle.rs::scrubbed_bundles_keep_optional_recipe_sizes, review

### R-FDPRD: The recipe base's wire tag

Beyond R-M6SGN (which providers each base supports): the container-image base is the Podman base. The managed Ubuntu
base keeps its spelling `tensorlake_ubuntu` and supports both providers.

enforced_by:
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::shared_bases_preserve_stored_tags_and_provider_compatibility,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::container_base_validation_preserves_literal_inputs

### R-NKEZ1: Base and packages in payloads

Beyond R-1Q83D (the row warns when the base or packages changed since the build): staleness is the row's "definition
differs" warning. The container fact compares the recipe with what the host's image recorded when it was built; package
order alone is no difference.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_place_says_when_its_recipe_changed_since_the_image_was_built,
review

### R-XD598: Snapshots built before bases

Built snapshot records written before recipes had a base carry none and persist as written.

Why: Tensorlake Ubuntu was the only base old builds used.

enforced_by: review

### R-VF8M8: The old source shape

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::wire_shapes_are_tagged_and_saves_are_strict

### R-T1DS6: Old token and login fields

enforced_by: test:crates/farhelm-proto/src/credentials.rs::removed_login_kinds_do_not_decode,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::removed_login_selections_are_refused_on_save, review

### R-8STPK: Recipe names are sandbox name parts

Beyond R-M101V (the recipe name grammar): the name grammar is narrower than a template's because the name is embedded
verbatim in the snapshot builder's sandbox name (`farhelm-build-<helm tag>-<recipe>`).

Why: mapping the name without sanitizing keeps two recipes from sharing a builder.

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::recipe_names_follow_the_sandbox_name_grammar

### R-CC888: Recipe labels

Any other character is accepted, direction controls included, because the label is escaped and isolated where it is
drawn (R-07RYQ). The limit counts what is left after trimming. A line break or control character is refused even at the
edges, so a pasted block of text is never quietly shortened to something that looks like a label.

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::recipe_labels_are_one_short_line_in_any_script,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::a_missing_label_stays_missing_on_the_wire,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::a_label_pasted_with_a_line_break_is_refused_rather_than_joined

### R-EB2EB: Package words

Why: the build shell-quotes package words, but apt-get still reads a quoted `-o...` word as an option.

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::package_words_are_debian_names_only,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::every_base_accepts_optional_packages_and_refuses_apt_options

### R-EAETN: Tunnel hosts

Why: this is the shape an ssh `-R` forward carries without quoting.

NOTE: recipe tunnels now ride the supervisor connection rather than a separate `-R` forward (R-VV5QV), so whether that
reason still holds is unconfirmed; the rule stands as written until someone re-confirms or replaces it.

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::tunnels_are_checked

### R-595EX: Endpoint URLs

enforced_by: test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::endpoint_urls_and_credential_names_are_checked,
test:crates/farhelm-helm/src/hosts.rs::host_credential_saves_refuse_names_the_catalog_does_not_hold_with_that_kind

### R-H8X3D: Recipe write bodies

enforced_by: review

### R-W991D: Undecodable recipe diagnostics

Recipes store credential names and endpoint URLs, never secret values, so JSON decode diagnostics on write requests and
stored rows are safe to surface.

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::an_unreadable_row_fails_the_listing_with_its_decode_diagnostic,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::recipe_writes_report_the_json_error, review

### R-5S7YT: Recipe writes notify

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_recipe_edit_reaches_the_connected_ui_and_the_reads_start_nothing,
review

### R-WVPRC: Recipe readiness by place

The Tensorlake account is one place in its own right. Its snapshot build and preparation can each fail or be
interrupted. A single busy flag would lose which operation needs a retry. Each Podman host has its own image state, so
even two hosts building the same recipe need distinct entries.

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::account_place_and_catalog_share_snapshot_and_job_state,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::account_actions_follow_the_pushed_place, review

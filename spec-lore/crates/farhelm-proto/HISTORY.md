# History: crates/farhelm-proto

Read before changing or removing a cited rule; nothing here is a current rule.

Protocol and schema changelog entries behind the protocol crate's rules. They are recorded here because the per-version
changelog in `lore/2026-08-20-protocol-version-changelog.md` is frozen at the moment it was written (it stops at
version 11) and is not maintained as the protocol grows; source: I0306.4

## Chat diagnostics

- 2026-12-29 (R-6A50T): the pinned prefix now covers only notices still in the supervisor's transcript. The maintainer
  chose to remove the trim pins and let startup output use the ordinary 2 MiB / 8,192-event ring (R-PS4ZX), so a replay
  longer than the ring can drop them. This narrows the 2026-12-14 entry and that part of the 2026-12-12 triage decision
  `trailing-replay-startup-notices.md`. A replay longer than the snapshot but inside the ring still keeps them. Source:
  plan `chat-backend-diagnostics`.

## Permission requests in the snapshot

- 2026-12-26 (R-6A50T): the snapshot leaves out a restored permission request with unusable choices until it is
  cancelled. Cancellation normally precedes the first attachment. An adoption whose output waits for room can serve
  viewers earlier. Source is the `chat-malformed-requests-and-transcript` plan.

## Protocol changelog

- 2027-01-01 (R-8F034) Finding another agent where the restored database expects its own invalidates the cached status
  just as an unreadable later host does (R-6BT3F). The authoritative unknown flag already says this to every compatible
  helm.
- 2026-12-31 (R-MG4R6, R-6A50T, R-77XBE, R-BHMV9) Protocol 133 distinguishes manual Compact from a prompt and from
  Clear. Older peers cannot decode the request, Stop target or refusal. A viewer ignoring the new metadata could also
  offer to send during compaction or show an estimate as an ordinary report. The operation and reading travel together
  so a reconnect can recover the outcome without replaying the command. Source is the `context-after-compact` plan.

- 2026-12-29 (R-CVRP0, R-1QASV, R-GHG95) Protocol 129 adds `RestartNeedsStopConsent`. A target can start work while the
  approval card waits. The helm needs to recognize that refusal across builds to suggest `--stop-if-running` without
  depending on the wording of a `Conflict`. Source is the `agent-cli-ergonomics` plan.

- 2026-12-28 (R-MQ6EB, R-Q6JN1) The `claude-conversation` plan keeps host path attachments for Claude (Farhelm). Passing
  a path says nothing about whether the model can interpret an image or a recording. The plan defers native image input
  and dictation.

- 2026-12-29 (R-BHMV9) Protocol 130 distinguishes `claude-direct` from terminal `claude`. An older helm can't decode
  that kind in a session list. Reusing `claude` would tell it to attach a terminal to an agent stream.

- 2026-12-30 (R-BHMV9) Protocol 131 requires the helm to check the destination supervisor's platform before offering a
  Claude (Farhelm) approval. Older helms would offer the card even when the host cannot run the adapter.

- 2026-12-27 (R-399SH, R-BHMV9) Protocol 128 adds `StopSession.refuse_if_working`. An older supervisor could silently
  ignore it and stop an agent that started working after the user saw it idle. Source is the `confirm-stop-work` plan.

- 2026-12-26 (R-PSX9S, R-48MNQ) Protocol 126 adds `input_failed`. An older peer cannot decode it. Matching the reason's
  wording would silently lose warnings when the message changes. Source is the `terminal-lost-input-warnings` plan.

- 2026-12-26 (R-399SH, R-BE18C, R-BHMV9): Protocol 127 adds `DeleteSession.force_damaged_records` and the error kinds
  `DeleteNeedsUnconditional` and `DeleteNeedsForce`. An older peer cannot read the kinds, and one that ignored the flag
  would go on refusing a Delete the user had confirmed. The flag is separate from `DeleteGuard`, which Replace and agent
  approvals share and which must never force. Source is the `durable-launch-records-and-force-delete` plan.

- 2026-12-27 (R-MG4R6, R-6A50T, R-7KWMV, R-77XBE, R-BHMV9): PR 5 of `direct-agent-codex`, Decision 7, distinguishes
  child permission requests and nonblocking forms, limits the actions on a form and requires an explicit choice for
  consent. A single choice can take custom text instead of a listed option. The defaults preserve the bytes and meaning
  of saved ACP requests. A viewer ignoring these fields could offer actions the agent doesn't support or submit a
  consequential answer with a single key. Protocol 127 also gained the live child roster before release. A viewer
  reattaching needs the current workers even when the transcript has lost all evidence of them.

- 2026-12-27 (R-5B6V2, R-MG4R6, R-77XBE, R-BGGMT, R-62WE3) The maintainer chose one representation of replies and
  thoughts for all direct agents. Protocol 127 gained required item IDs, revisions and a replacement flag before
  release. A viewer ignoring them could append a correction to the original or keep withdrawn text. It also gained
  reported command exit codes and a tagged patch body so the viewer can show an edit without guessing file contents.
  Source is decision 8 of the `direct-agent-codex` plan.

- 2026-12-27 (R-SCEC9, R-BHMV9) The background work flags joined protocol 127 before it shipped. An older reader could
  overlook work behind a question when deciding whether to ask before a Restart, or freeze a billed sandbox despite
  missing child reports. Rows cached before the change still decode. Source is decision 3 of plan `direct-agent-codex`.

- 2026-12-27 (R-MG4R6, R-6A50T, R-77XBE, R-7KWMV, R-MQ6EB, R-BHMV9): the `direct-agent-codex` plan distinguishes a
  prompt for the current turn from one explicitly queued for the next. An older peer could ignore the target and send a
  stale steer as a new prompt, or lose a refusal after the supervisor wrote the prompt. The two sides also have to agree
  on the extra bytes in the held prompt. These changes joined protocol 127 before it shipped. Session metadata
  distinguishes confirmed and pending values and reports audio support. Codex (Farhelm) checks attachment provenance
  because the agent can read a local media file named by the prompt.

- 2026-12-26 (R-ATZEG, R-PEVNX, R-GHG95): an older peer can ignore a tab's number because Close and attach still name
  the tab by id. The protocol version stays the same. Source is the `shell-tab-numbers-guard-and-wording` plan.

- 2026-12-26 (R-MG4R6, R-GHG95) Protocol 121 adds the `superseded` stop reason for a turn overtaken by another prompt.
  An older viewer cannot decode it. From plan `chat-malformed-requests-and-transcript`.

- 2026-12-26 (R-36NEP, R-54KKX, R-5SAXR, R-GHG95): Restart keeps reporting Running during startup because lifecycle
  checks depend on it. The optional `restart_settling` flag lets the app tell startup going idle from a turn finishing.
  Ignoring the flag can only bring back the sound, so the protocol version stays the same. Source is the TODO to
  preserve age and read state and suppress turn-finished sounds on Restart, `restart-startup-marks-session-unread.md`
  and the `session-activity-and-status-follow-ups` plan.

- 2026-12-24 (R-MG4R6, R-6A50T, R-QEZRK, R-7KWMV, R-77XBE, R-BHMV9): the maintainer chose to keep messages the agent did
  not get or may not have got on the host, across restarts. Protocol 119 carries their list beside the prompt record and
  reports additions live. The viewer and the host both keep the newest 128 within 1 MiB, so the same messages are under
  Up before and after a reconnect. This replaces losing the messages when the run ends. Source is the
  `keep-typed-messages` plan and the triage of `trailing-closed-run-discards-later-in-flight-prompts.md`,
  `restart-unwritten-prompt-unnamed.md`, `echoed-prompt-lost-at-supervisor-stop.md`,
  `trailing-rehydrate-failed-discards-recovery-warnings.md`, `trailing-restart-fallback-stale-queued-warnings.md`,
  `trailing-reopened-runtime-lost-prompt-unwarned.md` and `closed-run-carry-test-never-closes.md`.

- 2026-12-24 (R-MG4R6, R-6A50T, R-QEZRK, R-7KWMV, R-77XBE, R-1RGP7, R-BHMV9): the maintainer chose to keep the app's
  copy until the host can account for the message. Protocol 119 gained the prompt record and live save notices before
  release. A full refusal backlog now ends the attachment so the viewer can settle its prompts on reconnect. This
  replaces the 2026-12-22 decision to drop excess refusals. Counting opened conversations and saying when a pending
  clear has opened one lets the app hold drafts while it waits for the new one. Source is the `keep-typed-messages` plan
  and the triage of `trailing-multiple-before-clear-in-flight-dropped.md`,
  `trailing-retracting-missing-before-clear.md`, `trailing-bind-run-clears-retracting-on-replacement.md`,
  `trailing-cutoff-prompt-note-claims-not-received.md` and `trailing-closed-run-cutoff-retraction-maybe-sent.md`.

- 2026-12-24 (R-MG4R6, R-QEZRK, R-6A50T, R-7KWMV, R-62WE3): the maintainer approved one ID per message throughout its
  life. This replaces protocol 107's separate queue ID and take-back input. Escape can name the prompt before it knows
  whether the prompt queued. The stop takes it back if it did and stops its turn otherwise. Even a queue entry saved
  without an ID now has one on the wire. Each entry reports its size as saved, since the saved ID may also be a repeated
  one that the supervisor replaced on restore. This joined protocol 119 before it shipped. Source is the
  `keep-typed-messages` plan.

- 2026-12-24 (R-5T2HF): `last_activity_at` of a directly integrated agent stopped meaning its last protocol event, which
  a changed model or a usage report at rest also moved, and means the last time the supervisor saw it working or
  starting to wait. The field and its format did not change. Source: triage outcome
  `direct-agent-activity-dated-by-any-line.md`, plan `status-follows-the-agent`.
- undated (R-GHG95): every protocol version since 3 has followed the additive rule; source: I0306.1
- undated (R-5T2HF, R-GHG95): `last_activity_at` was added within protocol version 11 rather than bumping it; source:
  I0306.3
- undated (R-GHG95): the identity hook's pair, `ControlMsg::ReportConversation` and `ConversationReported`, took the
  protocol to version 12, since two new tagged variants are what an older decoder refuses. The pair was later removed
  without a bump, when reports moved to files: only a hook ever sent it, a helm and a supervisor sharing a version never
  exchange it, and a hook older than its supervisor during an upgrade is the accepted gap that move describes; source:
  I0306.3
- undated (R-62WE3, R-3YVZD): version 13 carried `AgentVerb::Rename`/`Stop` and the two creating verbs
  `AgentVerb::Create`/`Clone` (answered by `AgentReply::Created`), all added additively within the version rather than
  as bumps of their own. That was possible only because 13 had not shipped when they landed (still in development on its
  branch, no released build speaking it). The same one-time allowance covered the one non-additive change in 13:
  `AgentSession::host` became `Option<String>`, which a decoder built earlier in 13's own development rejects as
  `host: null`. R-62WE3 forbids both kinds of change once a version ships; source: I0344.9
- undated (R-62WE3, R-1JE66, R-CDEEH): version 14 replaced session-list pagination with a bounded whole-list reply;
  version 15 carried helm-resolved launch bundles and upward profile resolution, which protocol 38 removed with
  profiles; version 19 added OpenCode to the structured-harness enum; version 26 retired session archival and its wire
  fields and messages. When this note was written, released additions had taken the wire to 26 (the protocol has moved
  on since; `PROTOCOL_VERSION` in `crates/farhelm-proto/src/lib.rs` is current); source: I0344.4
- undated (R-0QZ1T): `last_work_started_at` was added within protocol version 20 under the additive rule (the source
  does not say whether 20 had shipped by then); source: I0335.1
- undated (R-5ED51): version 25 added `AgentVerb::Restart`, `AgentReply::Restarted` and the non-secret
  `AgentSession::restart_offer` discovery field; source: I0345.1
- undated (R-NVPBC, R-PSX9S): protocol version 31 gave every terminal detach a code beside its reason. Before 31 the
  helm and the old browser app's terminal.js compared English sentences they each kept a copy of, and only that app's
  disabled browser suite would have noticed a rewording; source: I0307.3
- undated (R-657YV, R-AWNXH, R-B227N, R-RNE2D, R-Z74K5): protocol version 46 added the tagged `AgentVerb::OpenUrl` and
  `AgentReply::UrlOpened` variants; source: I0890.6
- undated (R-B9GGV): protocol 47 added `SetBrowserForwarding` and its operation-specific `BrowserForwardingSet`
  acknowledgement; source: I0901.1
- undated (R-1VRAE, R-7WTY8, R-CHPVY, R-GEQ3K, R-JZFWY, R-KK22G, R-VX02Y, R-YAZMV): protocol 62 added the frozen
  `keep_spare` field to `ResolvedGithubCheckout`; helm schema 67 added `checkout_config.keep_spare` with a constrained
  default of true; source: I0404.9
- undated (R-30A29, R-AF6SM): protocol 71 made the transfer chunk-size change an explicit incompatible change: a former
  peer can send 256 KiB chunks that the new size checks refuse, and in the other direction its 17-slot file receiver
  cannot hold a new 128-frame window; source: I0321.2
- undated (R-P57RP, R-SJNQK): protocol 78 replaced `owning_helm` with the optional `helm` object; source: I0328.2
- undated (R-A2G8C, R-V2WEV): protocol 84 made the stored workspace-trust choice active for Claude launches, which is
  why the hello must refuse older supervisors; source: I0819.3
- 2026-12-08 (R-YRX91): protocol 96 added `SyncCredentialFile` and its `CredentialFileSynced` reply, which deliver an
  ordinary SSH host's managed credential files over the helm connection rather than a second SSH session; older
  supervisors cannot decode their tags; source: maintainer decision 2026-12-08, planning of ssh-host-credentials
- 2026-12-08 (R-1RGP7, R-CWSC0, R-HJEGZ, R-MG4R6, R-W3HK1): protocol 97 added the experimental `antigravity-acp` launch
  harness and agent kind, the required `stream` field on `Attach` and `Attached` (with `?stream=` on the helm's `/term`
  WebSocket), and the `direct_agent` messages a directly integrated agent's terminal streams; a peer at 96 refuses the
  new variants and lacks the field, so the bump is an ordinary incompatible change. Protocol-resumable launches add no
  stored field: a launch's resumability is derived from its kind's stream, so every existing create fingerprint keeps
  its bytes; source: PR 2 of the `directly-integrated-harnesses-acp` plan
- 2026-12-10 (R-YRX91, R-4FXJF): before protocol 96 was released, `SyncCredentialFile` gained the helm's `order` and the
  `CredentialFileBehind` and `CredentialFileReplaced` replies, without another bump, so that a delivery the helm
  abandoned and the supervisor reads late (from a stalled old connection) cannot undo a newer one: the supervisor
  answers Replaced to a connection once a later-admitted helm connection has delivered (the newest-sender fence), and
  Behind to an order at or below the slot's last tried order. Until then the supervisor ordered deliveries by the order
  it read them in, which left that case open; source: resolved on the maintainer's behalf by the plans landing monitor
  2026-12-10 (a decision to revisit), ssh-host-credentials
- 2026-12-24 (R-YRX91): the maintainer approved stating both size limits in the rule's detail again, 1 MiB for the agent
  credentials and 4096 bytes for a GitHub token. No limit changed. A rewording of 2026-12-13 had dropped the numbers
  while the summary still pointed to the detail for them, so a later change could have altered a limit without
  contradicting any rule; source: triage outcome `trailing-r-yrx91-dropped-github-token-4096-bound.md`, plan
  `rules-terminal-and-agents`
- 2026-12-11 (R-119V8, R-BHMV9, R-MG4R6): protocol 98 added the `new_conversation` direct-agent input, a viewer's
  request for a fresh conversation on the running agent (the `/clear` slash command), stated in the new R-119V8, and
  R-MG4R6 now describes the viewer's inputs as well as the agent's events. A supervisor at 97 cannot decode the new tag,
  so the bump is an ordinary incompatible change. The change stops at the helm-supervisor protocol: the agent host and
  its own protocol are unchanged; source: PR 1 of the `acp-slash-commands` plan
- 2026-12-11 (R-6A50T, R-MG4R6, R-BHMV9): protocol 99 added the direct-agent phase (starting, ready, failed, lost): a
  required `phase` on the catch-up snapshot and the live-only `phase_changed` event, which a snapshot's transcript may
  not hold. A viewer at 98 cannot decode the new tag and lacks the field, so the bump is an ordinary incompatible
  change. The agent host's protocol and the supervisor's checkpoint formats are unchanged: the phase is derived from
  state the checkpoint already held; source: PR 1 of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-119V8, R-MG4R6, R-6A50T, R-BHMV9): protocol 100 changes what the fieldless `new_conversation` input
  does. A supervisor at 99 refuses it with prompts queued. At 100 a ready driver discards those prompts even if it
  cannot open a conversation. The same bytes can now discard work, so the peers have to agree on the version. The next
  snapshot replaces the held rows without a delivery event for the discarded prompts. The agent host's protocol and the
  supervisor's checkpoint formats are unchanged. Source is the `acp-clear-queue` plan.
- 2026-12-12 (R-5B6V2, R-62WE3): before protocol 105 was released, what a direct-agent tool call's `id` means changed
  without another bump: the supervisor now mints one `id` per call, where it passed the agent's own tool call ID
  through, so calls the agent numbered alike (a later call under an ended one's ID, or a Restart's agent counting as the
  earlier run did) no longer share an `id`, and a viewer may key a fold or the ask bar's lookup by `id` alone. No
  message's shape changed, and 105 had not shipped, so R-62WE3's in-flight allowance covers it. A desktop at 105 that
  relies on the new meaning meets the old one only beside a development build of 105 from before this change, where such
  calls share a drawer as before; source: PR 1 of the `permission-request-integrity` plan
- 2026-12-12 (R-6A50T, R-BGGMT, R-62WE3, R-BHMV9): before protocol 105 was released, a direct-agent permission request
  also began to carry the whole action it asks about, as optional `locations` and `body` fields beside its title, with a
  diff cut to its changed lines by dropping only the byte-identical lines around them (`diff_as_drawn`, R-BGGMT). A
  viewer at 105 may show a request from these fields alone, never from the transcript. Both fields are left out when
  empty and default when absent, and 105 had not shipped, so R-62WE3's in-flight allowance covers it without a bump.
  Beside a development build of 105 from before this change, such a viewer shows a request's title alone; source: PR 2
  of the `permission-request-integrity` plan
- 2026-12-13 (R-5B6V2): accepted the cases in which output the agent host's journal dropped can give a tool call a new
  `id`, or give a call the `id` a viewer saw on another, as R-5B6V2 states them, so a viewer's fold choice for that `id`
  resets or lands on the other call; closing them would mean numbering calls by their position in the agent's output.
  The cases came with PR 1 of the `permission-request-integrity` plan; decided by the landing monitor's answer of
  2026-12-13, on the maintainer's behalf, to that plan's question at landing (option 1)
- 2026-12-22 (R-BGGMT): when the desktop stopped comparing diff lines as laid out (#5654), the reduction of a permission
  request's diff kept serving viewers that do, because the released v0.47 desktop did and shared protocol 107 with
  `main`. Protocol 108 ended that overlap, so when `layout_lines` stopped dropping a `\r` that ends the text,
  `diff_as_drawn` took the change as it was, with no copy of v0.47's layout beside it (R-5V0X2, R-JS9B1). That needed no
  bump: every desktop at protocol 112 compares lines as written and finds the same changed lines in either cut, and
  R-BGGMT's bump clause now says so; source: `TRIAGE_OUTCOMES_ARCHIVE.md`,
  "trailing-layout-lines-strips-trailing-cr.md", and the `layout-lines-keep-lone-cr` plan
- 2026-12-27 (R-8F034) A verified later chat launch invalidates the backup's status even before the host sends its first
  state. The supervisor uses the existing authoritative unknown flag. No wire change.
- 2026-12-24 (R-8F034): `SessionInfo.unknown_authoritative` is also set for a session whose later launch has a host the
  supervisor cannot read. The field and every reader stay as they were, so the protocol version did not change; source:
  triage outcome `restart-stops-hidden-working-agent-unasked.md` ("Recognize the newer running agent at startup"), plan
  `restored-backup-keeps-newer-work`.

## Recipe schema changes

- undated (R-595EX, R-5S7YT, R-8STPK, R-CNNSD, R-EAETN, R-EB2EB, R-H8X3D, R-T1DS6, R-W991D): schema 76 removed the old
  `claude.token` and `codex.token` JSON fields from recipes without importing their values or changing `state_json`, so
  users re-enter their endpoint tokens in Credentials; this is why request decoding rejects those fields; source:
  I0648.6
- undated (R-FDPRD, R-MV2BV, R-NKEZ1, R-VF8M8, R-XD598): schema 78 converted old package sources to the Tensorlake
  Ubuntu base with their packages and current snapshot preserved, leaving `state_json` byte-for-byte unchanged, which is
  why built snapshot records without a base persist. Old image and snapshot sources became the corresponding base with
  empty packages and no built snapshot; their existing hosts were unchanged; source: I0647.4, I0647.5, I0647.6
- 2026-12-08 (R-T1DS6): schema 107 removed the recipe login names `claude_login_credential` and `codex_login_credential`
  and the `claude_login` / `codex_login` credential kinds with subscription logins (R-RCF9H, R-VRQS8); like schema 76's
  token fields, request decoding now refuses them; source: maintainer decision 2026-12-08, planning of
  remove-oauth-credential-shipping

## Rationale under review

- undated (R-EAETN): tunnel hosts were limited to DNS names, IPv4 literals and bracketed IPv6 literals as the shape an
  ssh `-R` forward carries without quoting. Recipe tunnels have since moved onto the supervisor connection, so this
  reason may no longer hold; the rule stands until someone re-confirms or replaces its reason; source: I0648.3

## Decisions

- 2026-12-28 (R-M429Y): the maintainer chose that bulk Replace leaves a session alone when the agent's host answered a
  new connection and was lost before Farhelm finished checking the process, unless all output is known to have been
  read. A host already gone at the new connection is not covered. Source: triage outcome
  `trailing-bulk-replace-unread-during-pinning.md`, plan `chat-sessions-after-failures`.

- 2026-12-28 (R-M429Y) The maintainer accepted that marked Replace treats a chat session as having no conversation when
  its opening reply was dropped because the new agent wrote too much while disconnected. Source: triage outcome
  `trailing-replace-trimmed-opening-reply.md`.

- 2026-12-22 (R-1Z8ZE): the maintainer chose to have the tunnel counts of an inspected or imported configuration cover
  only what the import installs, leaving out an SSH host whose identity matches the importing machine's. The fields and
  their defaults are unchanged; source: triage outcome `trailing-import-colliding-ssh-host-keeps-grants-and-creds.md`

- 2026-12-19 (R-W991D) The maintainer confirmed during planning of `redaction-audit` that recipe writes and listings
  should report JSON decode diagnostics. Recipes now refer to credentials by name, so suppressing the diagnostic no
  longer protects a stored token.

- 2026-12-08 (R-5T2HF, R-7X9TB): decided that an absent `last_activity_at` falls back to `created_at` for the displayed
  age, settling the open question between P0319.1 (which states both "show nothing" and the creation-time stand-in) and
  I0306.2 (fall back to `created_at`); source: resolved on the maintainer's behalf 2026-12-08, at their request, as a
  question needing no product judgment
- 2026-12-08 (R-GHG95, R-62WE3): decided that a new optional field with a decode default may join a protocol version
  that has already shipped, settling the open question between I0344.10 (a shipped version takes no wire-shape addition)
  and I0306.1 (the additive rule every version since 3 has followed); source: resolved on the maintainer's behalf
  2026-12-08, at their request, as a question needing no product judgment
- 2026-12-11 (R-MG4R6): the summary now says that a Restart's line between runs is an information notice with one shared
  text that never changes, since checkpoints keep it; the detail already said so, and a test now pins the text; source:
  the review of PR 3 of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-6A50T, R-MG4R6): R-6A50T now states that a `session/load` replay carries the conversation's earlier
  prompts as `UserPrompt` events with no turn of their own, only while the phase is starting, and that no prompt goes to
  the agent before the phase is ready, so a viewer reads a `UserPrompt` that comes while the agent starts as history.
  The supervisor already behaved so; the desktop app's queue gate and ready cue now rely on it, and a runtime test pins
  the order. R-MG4R6's vocabulary names the user's prompt "as sent or as a load replays it"; source: the round-2
  spec-compliance review of PR 3 of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-6A50T, R-MG4R6): the step that makes the agent ready tells the move after its own events (R-ZE9PQ), so a
  prompt sent in it and that prompt's `TurnStarted` come while the phase still reads starting; R-6A50T now says a load's
  replayed prompts come while starting with no `TurnStarted`, a prompt sent to the agent is always followed by its
  `TurnStarted`, and a prompt of any later step comes after the move to ready, where it had said no `UserPrompt` comes
  while starting. R-MG4R6's detail says the supervisor reads the Restart separator too, to keep the current run's
  checkout notices across a load's replay; source: the round-3 reviews of PR 3 of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-6A50T, R-MG4R6): reworded both to say the step that makes the agent ready can send several prompts (a
  launch's initial prompt and prompts held while it started), each relayed with its `TurnStarted` before the move to
  ready, where they had named a single prompt; no change of meaning; source: the round-4 spec-compliance review of PR 3
  of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-6A50T): a sent prompt's `TurnStarted` now comes directly after its `UserPrompt`, with no event between,
  where the rule had said only that it follows; the supervisor already relayed them back to back, the desktop app
  decides on the very next event whether a `UserPrompt` while starting is a sent prompt, and the runtime test now pins
  the adjacency; source: the round-5 spec-compliance review of PR 3 of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-MG4R6, R-6A50T): R-MG4R6's summary now says the stream carries the phase of the agent's protocol session
  (starting, ready, failed or lost) and each change of it, which the detail had added without the summary saying so;
  R-6A50T's summary now says a prompt the readying step sends comes with its `TurnStarted` before the move to ready,
  which only its detail had said; no change of meaning; source: R-MG4R6's as directed by the landing monitor's answer on
  the maintainer's behalf, 2026-12-11, and R-6A50T's from the spec-compliance review that followed it in the
  `acp-agent-ready-cue` plan
- 2026-12-12 (R-6A50T, R-BHMV9): protocol 105 adds a required `run` to the direct-agent catch-up snapshot, the same
  identity a direct Error carries as its failed run, or `unknown`, which matches no run. The desktop app binds the
  prompts waiting in it to that run and drops them, with a warning, when a snapshot names another run or none, so the
  field is required rather than additive: a peer that ignored it would send the waiting prompts to whichever run
  answered. R-6A50T also now says input on an attachment reaches only the run its snapshot named. The agent host's
  protocol and the supervisor's checkpoint formats are unchanged; source: PR 2 of the `queued-prompt-delivery` plan
- 2026-12-12 (R-GHG95, R-62WE3): the 2026-12-08 additive decision now covers only types that decode tolerantly; a new
  field on a type that refuses unknown fields (`SessionLaunch` and the launch types in it, `NamedConversationStart`, and
  agent verb payloads such as `SpawnPlacement`) fails the whole message at an older build of the same version, so it
  needs a protocol bump. The rule had said every defaulted optional field was additive, which a code comment on
  `SessionInfo::launch` and R-4X5BZ already contradicted; source: the maintainer's triage decision of 2026-12-12
  (outcome `trailing-additive-protocol-rule-false-for-launch-types.md`)
- 2026-12-14 (R-6A50T): a snapshot taken while the agent starts or after its start failed now puts a bounded prefix of
  the current run's checkout-preparation notices ahead of the newest transcript that fits, so a `session/load` replay
  longer than the snapshot no longer pushes out the notices that say why a start failed; `earlier_omitted` covers events
  dropped between them. The manifest now declares `durability-and-upgrades`, which the stream's checkpointed separator
  and replay ordering serve. Source: the maintainer's triage decision of 2026-12-12 (outcome
  `trailing-replay-startup-notices.md`).
- 2026-12-13 (R-AM8G7, R-BHMV9): protocol 106 changes no message. It marks the point where the helm stops compiling a
  Codex launch's reasoning effort and workspace trust into its command as deprecated `-c` overrides and leaves them to
  the supervisor's per-session Codex profile. For a Guarded launch the profile also carries the approval and sandbox
  settings that keep later conversations Guarded, since the command's `--approve-for-me` covers only the first. A
  supervisor that predates the profile would drop all of them silently. The new R-AM8G7 records why the hello refuses
  those supervisors; source: PR 2 of the approved `codex-profile-launches` plan
- 2026-12-14 (R-6A50T, R-MG4R6): protocol 107 gives each prompt the supervisor holds a required `id`, adds the live-only
  `queue_updated` output (the whole held list after every change, naming a retracted id) and the `retract_queued` input.
  A 106 decoder refuses the new tagged messages and a 107 one requires the id, so the change is a bump rather than
  additive. The ids live only in the supervisor process: a checkpoint does not keep them and a restored queue gets fresh
  ones, so the agent host's protocol and the supervisor's checkpoint formats are unchanged; source: PR 1 of the
  `acp-supervisor-prompt-queue` plan
- 2026-12-19 (R-GFD8X): The maintainer approved extending the environment heartbeat to ordinary SSH supervisor
  connections with outbound tunnels in the `ssh-host-outbound-tunnels` plan. Both the heartbeat frame and the tunnel
  claim already exist on the wire, so this needs no new protocol version.
- 2026-12-24 (R-GFD8X): the maintainer decided that every ordinary SSH supervisor connection sends the heartbeat, which
  supersedes the choice of 2026-12-19 to send it only with outbound tunnels. The frame is unchanged, so this needs no
  new protocol version either. Source: the triage outcome of `agent-command-hangs-on-dead-link.md`, plan
  `hosts-reconnect-with-reasons`.
- 2026-12-20 (R-DPFP7, R-BHMV9): Protocol 108 adds `TabInfo.has_running_children` to distinguish an idle shell from one
  with work in progress. Older cached rows still decode. The helm needs a supervisor that supplies the sample before it
  can safely suspend idle environments. The terminal-host and agent-host protocols stay unchanged.
- 2026-12-21 (R-59V36, R-AM9XZ, R-HECB1): Protocol 109 marks the recording activity report. Only the window and embedded
  helm exchange that message. The landing monitor's answer on the maintainer's behalf for `voice-dictated-prompts`
  explicitly requested a bump, so the hello still excludes older supervisors.
- 2026-12-21 (R-MG4R6, R-6A50T, R-BHMV9): Protocol 110 lets a direct agent's turn end without a known finish time. A 109
  peer requires that time and cannot read the new live `TurnUncertain` event. The snapshot now requires
  `ActiveTurn.uncertain` because a gap can fall outside the retained transcript. Reply, tool and permission times are
  optional live observations. Neither host protocol changed. During planning of `antigravity-acp-turn-timing`, the
  maintainer confirmed the optional turn finish time, the protocol bump and clearing turn finish times from checkpoints
  older than format 5.
- 2026-12-21 (R-DPFP7, R-BHMV9, R-AM9XZ): During planning of `sandbox-idle-shells`, the maintainer confirmed that jobs
  in extra shell tabs no longer block idle suspension. Protocol 111 removes `TabInfo.has_running_children`. The hello
  excludes peers that would read the missing field as evidence of an idle shell. The helm still reads cached listings
  with the field. This supersedes the shell check from December 20 and leaves recording activity alone.
- 2026-12-21 (R-Q6JN1, R-6A50T, R-BHMV9): Protocol 112 carries a recording's attachment index, duration and optional
  instruction range from submission through the queue and into the transcript. An older peer would ignore the list and
  undercount a held prompt (R-7KWMV), so the hello refuses it. Checkpoints from format 5 onward retain known times.
- 2026-12-22 (R-5B6V2, R-MG4R6): Lost output now ends every running tool call as cancelled, with no finish time, so a
  start under the same agent ID afterwards gets a new `id`. It used to rejoin the older call's drawer, though the lost
  part could have ended that call and given its ID to another. No message changed, so the protocol version stays.
  Source: triage outcome `trailing-acp-gap-keeps-stale-tool-actions.md`, plan acp-gap-stale-tool-actions.
- 2026-12-22 (R-8F034, R-BHMV9, R-62WE3): Protocol 113 adds `SessionInfo.unknown_authoritative`. An older helm would
  ignore it and keep a cached Exited over an agent that may still run, so the hello refuses it. The maintainer chose
  marking the unknown on the wire so that provisional unknowns keep protecting cached statuses; source: the maintainer's
  triage of `trailing-exited-unusable-direct-agent-delete-deadlock` and planning answers of 2026-12-22 for the
  `exited-unusable-direct-agent-unknown` plan.
- 2026-12-22 (R-QEZRK, R-6A50T, R-MG4R6, R-7KWMV, R-BHMV9): Protocol 114 requires an ID on every prompt sent to a direct
  agent. The supervisor returns it on the held prompt, the `UserPrompt` and the new live `PromptRefused`, whose tag an
  older viewer cannot read. A refusal used to be a warning that named no prompt. The app relies on the ID coming back,
  so a field that merely decoded without one would not have been enough: a supervisor that ignored it would leave every
  prompt unanswered. It also counts toward the queue's measure. The maintainer decided on the ID, with the supervisor
  naming it in its answers and history; source: plan direct-agent-prompt-ids.
- 2026-12-23 (R-MG4R6, R-6A50T, R-77XBE, R-7KWMV, R-5B6V2, R-BHMV9, R-1RGP7): Protocol 115 adds the questions an agent
  asks the user through a form: three output messages, one input message and the snapshot's `pending_questions`. An
  older viewer cannot read the new tags, and one that ignored the field would show an agent waiting for an answer as if
  it were working. Answers travel as a list of field and value, not as a map keyed by field, because decoding a map
  keeps only the last of two answers to one field. Numbers stay JSON numbers instead of becoming floats, which would
  lose the difference between 5 and 5.0 and the last digits of a large integer. The agent's own property names and
  option values identify nothing on the stream, so a viewer cannot send the agent anything its form did not offer. They
  are shown only where the agent gave no title of its own. A refused response shares the refusals' bounded backlog, so
  one can be dropped; unlike a prompt it leaves something to settle it, since the question resolves or the viewer
  reconnects; source: plan direct-agent-antigravity-questions.
- 2026-12-24 (R-8GDN4, R-BHMV9): Protocol 116 raises the cap on a host's outbound tunnel connections from 64 to 256. No
  message changed, but each side counts on its own, and a helm at 64 would refuse most of a burst that a supervisor at
  256 accepts. It got its own number because v0.48.0-rc.12 was already tagged with 115 and the old cap; source: plan
  localhost-tunnel-cap.
- 2026-12-23 (R-8R7K7, R-CHFBM, R-D11RG, R-BHMV9): Protocol 117 removes the session parent: a create, a listed session
  and a spawn's placement each lose the field. The list filter that read it is gone, and so is the rule about it. No
  control ever offered the filter, so the maintainer chose to remove the tracking rather than make it useful; source:
  maintainer decision 2026-12-23, planning of the `remove-session-parent-tracking` plan.
- 2026-12-25 (R-MG4R6): A tool still running when the agent ends, or when its session fails or is lost, is now cancelled
  whether or not a turn is open. The rule used to name only the turn's end, a finished load and lost output, so a step
  that an agent had started between turns went on reading as running in a session that had ended, until a Restart. The
  maintainer decided on 2026-12-24 that a message is tied to what it is about and goes away with it; source: triage of
  `between-turns-call-runs-after-agent-end` and `tool-between-turns-stays-running-after-exit`, plan
  direct-approvals-show-the-action.
- 2026-12-24 (R-NKEZ1): a container place carries a typed fact for a recipe changed since its image was built, so the
  app can warn as it does for a snapshot. The maintainer's decision is in the root history (R-1Q83D); source: triage
  outcome `container-recipe-ready-after-edit.md`.
- 2026-12-25 (R-MG4R6, R-6A50T, R-BHMV9): the notice kind `InputRefused` joined protocol 117, which no tag had yet (the
  newest, v0.48.0-rc.12, has 115). A refused input without an ID used to arrive as an ordinary warning, so a viewer
  could not tell it from one the conversation keeps, and needs to: only the refusal is gone after a reattach. Guessing
  from its text, or joining the text around every warning, would have been wrong for recorded ones. Source: triage
  outcome `refused-input-splits-streaming-reply.md`, plan `direct-transcript-reads-right`.
- 2026-12-25 (R-BGGMT): the reduction to the changed lines, until then only for permission requests, became the first
  step for the diffs in a tool call's own events too. Their two texts used to be cut each by itself, so a small edit to
  a large file could show untouched lines as changed or no change at all. That changes are missing is said in a text
  part rather than a field of the diff, so checkpoints and the stream keep their shape; one part serves the whole call,
  since a part for each diff would upset every count of parts. Source: triage outcome
  `cut-diff-shows-untouched-lines-changed.md`, plan `direct-transcript-reads-right`.
- 2026-12-24 (R-GC02T): the maintainer decided that a supervisor reports its owner even when it refuses a helm for its
  protocol version. The hello already had the field, and helms before this ignore it there, so no new protocol version
  was needed. A bad helm or owner value is ignored in that case, because refusing the hello over it would lose the
  version refusal, which is what offers the update. Source: the triage outcome of
  `older-protocol-host-hides-other-owner.md`, plan `hosts-reconnect-with-reasons`.
- 2026-12-25 (R-5B6V2): a permission request about an ended call no longer always names a call of its own. One about a
  call that Farhelm ended rather than the agent is cancelled, following the maintainer's answers of 2026-12-24 recorded
  with R-2G0T3 in the direct agent's history. Source: triage outcome `permission-after-turn-hides-reported-action.md`,
  plan `tests-direct-agent`.
- 2026-12-24 (R-MG4R6, R-6A50T, R-BHMV9): Protocol 118 replaces the direct-agent input `cancel_turn` with `stop`, which
  names the turn, prompt, permission request or pending change it is aimed at, and adds the pending change to the
  snapshot and as the live-only `pending_changed`. An older supervisor cannot read the new input's tag, and an older
  viewer cannot read the new event's. A stop without a target is refused rather than taken for whatever turn is open,
  since that is the mistake the maintainer decided to end
  (`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`, R-HCKBW). Source: plan `stop-first-then-clear`.
- 2026-12-24 (R-119V8, R-MG4R6, R-6A50T, R-1RGP7, R-BHMV9): Protocol 119 adds the live-only event `clear_refused`, which
  an older viewer cannot read. `new_conversation` keeps its shape and no longer discards held prompts, as it had since
  protocol 100. Source: plan `stop-first-then-clear`.
- 2026-12-26 (R-3YGV0, R-BHMV9): protocol 120 adds `clear` to `AgentVerb::TemplateEdit`. An older helm could otherwise
  ignore the request to remove fields and save them again. The stored template format stays the same. Source is the
  `template-validation-and-stacking` plan.
- 2026-12-26 (R-MG4R6, R-77XBE, R-BHMV9): Protocol 122 lets a tool call mark each shortened diff and report its line
  counts before the cut and how many parts it left out. An older viewer would ignore those fields and show what remains
  as the whole edit. A permission request with a shortened diff is refused, as is an update or finish with counts for a
  body it doesn't supply. The fields default on read so earlier checkpoints stay readable. Source is the
  `chat-shortened-file-edits` plan.
- 2026-12-26 (R-BGGMT): this supersedes the text part that said a diff was cut. A text part could name neither the file
  nor the size of the whole edit, and the counts beside it covered only the lines shown. The mark is now a field of the
  diff, and the counts and the number of parts left out are fields of the event, so neither takes a part's place. The
  old text stays as `CUT_DIFF_TEXT` because checkpoints hold it. Source is the `chat-shortened-file-edits` plan.
- 2026-12-26 (R-94R08, R-BHMV9): protocol 123 adds `ClearCheckoutCaches` and `CheckoutCachesCleared`. Older peers cannot
  decode the new tags. The same request covers discarding ready checkouts when the switch goes off and clearing both
  copies on one host. Source is the `ready-checkout-and-cache-follow-ups` plan.

- 2026-12-24 (R-QEZRK): the maintainer chose one record on the host for every message. A launch's first prompt now has
  an ID too, and a send cannot reuse one the record still holds. The launch uses the existing optional ID on the echo,
  so a viewer need not change to read it. Source is the `keep-typed-messages` plan.

retired: R-8R7K7

retired: R-DPFP7

- 2026-12-27 (R-MG4R6, R-77XBE) A busy turn doesn't tell a viewer whether a choice has been sent. An unverified attempt
  in the pending field could also fool older viewers into acknowledging a change. Use separate optional display fields
  so old snapshots and viewers still work. See plan `codex-model-confirm-and-notices`.

- 2026-12-31 (R-6A50T) The maintainer chose to leave a message sent to Codex during a turn at the end of the
  conversation until Codex adds it. Its `UserPrompt` therefore comes with Codex's own item instead of the accepted
  reply. See plan `prompt-pickup-status`.

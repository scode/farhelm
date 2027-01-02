# History: crates/farhelm-supervisor/src/service/core/host_launch

Read before changing or removing a cited rule; nothing here is a current rule.

## An in-place Replace

- 2027-01-01 (R-FWBYQ, R-RZ3CE) The maintainer wanted a question even with confirmations skipped when Farhelm can't tell
  whether the agent still runs. Agreeing to interrupt work doesn't answer that question. This leaves the 2026-12-13
  decision on verified leftover runs intact (R-9BG71). See `efforts/replace-agent-in-place.md`.

- 2027-01-01 (R-FWBYQ, R-RZ3CE, R-6T2HM) An unknown agent can have work in a host the session never adopted. With
  consent to stop it regardless, the supervisor can end that host as Delete would. This includes earlier chat hosts that
  a terminal Restart leaves to Delete (R-R68CG, R-SC37A). Undo can put back the record but can't make the old status
  trustworthy. A request from another agent still can't displace a different agent found at or above the session's
  launch number.

- 2027-01-01 (R-FWBYQ, R-VYRDE, R-9QPBX, R-RZ3CE, R-9A5TQ) A terminal can replace a chat and vice versa. The old agent's
  kind decides which hosts to settle. The new agent gets a new host. Even if the row disappears, each host keeps its own
  cleanup rules. Tabs belong to the session throughout.
- 2027-01-01 (R-FWBYQ, R-QQ90R) An old alias can lead into a checkout the session never joined. While replacement can
  still undo that membership, another operation mustn't decide whether the checkout is still in use.
- 2027-01-01 (R-RZ3CE) Even a gone host can leave work in its scope. A failed sweep needs the launch record for a retry.
  Checking earlier records also catches one pointing at a tab or another session before a connection could displace it.
- 2027-01-01 (R-6T2HM, R-H47Y8, R-NKQG2, R-KTME5) Restart can recover history after an ambiguous failure because both
  hosts belong to the same agent. In-place Replace can show the old history only on a successful undo. Between chats,
  the undelivered list lets the user recover their messages without carrying the old transcript. See the effort
  `replace-agent-in-place`.

## Undo of an in-place Replace

- 2027-01-01 (R-5P8S9) An undone Restart keeps the failed launch's number. Doing that for an in-place Replace would let
  a failure file or a late report of the new agent count as the previous agent's. Advancing again avoids depending on
  successful cleanup.

## Restart without a transcript

- 2026-12-30 (R-KTME5) A replacement host can disappear before it answers a request for earlier messages. Forgetting
  which conversation was loading would send the next Restart straight back into a load that might never answer. The
  supervisor keeps that ID alongside the prompt record for as long as it can still help a retry. See plan
  `antigravity-restart-history`.

## Chat diagnostics

- 2026-12-29 (R-C1KZ2) The maintainer confirmed that a directly integrated agent runs over pipes and gets neither `TERM`
  nor `COLORTERM` (chat-backend-diagnostics, colour-codes-litter-output.md).

## Decisions

- 2027-01-02 (R-RZ3CE, R-K6QFQ) Checking one record at a time could end an earlier starter before Restart found a record
  pointing at an open tab. Checking only at the start missed terminals recovered during settlement. Restart used to
  continue past another session's tag. The maintainer chose to refuse because that tag says nothing about whether the
  recorded agent still runs, even though recovery can then take a reboot. See plan `restart-spares-other-terminals`.

- 2027-01-01 (R-HQJ57, R-XKDVE) An undone start can leave a chat record at a terminal row's generation. Once that launch
  is gone the record cannot identify the terminal, so the earlier launch search applies. A surviving launch of either
  kind still stops the search. Source is plan `tell-agents-apart`.
- 2027-01-01 (R-RZ3CE, R-R68CG, R-SC37A) Startup still ends only superseded terminal hosts in terminal sessions. A
  terminal Restart has to end chat hosts itself and sweep even a gone chat's scope, since processes can outlive the
  host. Chat launches older than the held terminal stay outside that Restart's reach. Only Delete cleans them up. Source
  is plan `tell-agents-apart`.

- 2027-01-01 (R-HQJ57, R-RZ3CE, R-KTME5, R-E956A) A host can belong to the session and still have the wrong history for
  Restart. A replaced agent's earlier host is left for cleanup, but another agent's host at or above the row's
  generation can still have work nobody agreed to stop. This limits the recovery decisions of 2026-12-24 to launches of
  the same agent. See R-6BT3F and plan `tell-agents-apart`.

- 2026-12-28 (R-7FHN1) The maintainer accepted the risk that cleanup ends a live adopted tab after external socket
  removal. Removing private state is unsupported and does not warrant extending the placeholder check. See triage
  outcome `trailing-automatic-cleanup-end-live-adopted.md`.

- 2026-12-28 (R-JBGB5, R-FHJE0, R-HQJ57): the maintainer chose that a later launch of the session, recorded or
  unreadable, counts as already started or as not yet known before a repeated create starts an agent. This narrows the
  2026-12-24 entry's "A keyed retry still uses only the row's own": a retry now also looks for later launches' records,
  but only to decide whether to start anything. It still adopts none of them. Source: triage outcome
  `trailing-retry-after-unsettled-restore.md`, plan `chat-sessions-after-failures`.

- undated (R-BB0YW) The old Codex run can change its goal while stopping. Decision 2 of `direct-agent-codex` requires
  checking before both stop and resume, even though a refusal at the latter boundary leaves the old run ended.
- undated (R-TTSY5): the startup retry of failed Restart cleanup after a session's deletion was approved as an exception
  to the rule against start-up sweeps (R-7NVTN); the source calls it approved but says neither when nor by whom; source:
  I0022.1
- 2026-11-02 (R-KTME5): the terminal-host goal said a Restart seeds its history "from the old emulator"; the maintainer
  approved narrowing that to a running runtime only, so a host that died while the supervisor ran gives no seed and the
  new terminal starts empty; source: I0260.9, I0260.8.
- 2026-11-02 (R-SC37A): superseding an earlier generation's agent host at reload, once a later launch is confirmed, was
  decided during the terminal host's design; source: I0260.23.
- 2026-12-08 (R-817Q5, R-KTME5): a directly integrated agent's Restart carries a transcript instead of a terminal seed,
  copied from its runtime before the agent stops, so neither the stop-during-encode refusal nor the seed encode applies
  to it; as with a seed, only a runtime that adopted its host gives one; source: follows from the maintainer's approval
  of 2026-12-08 on the planning questions page of the `directly-integrated-harnesses-acp` plan ("Must change" item 9's
  Restart transcript); the mechanism was derived during execution
- 2026-12-08 (R-P4JPM, R-KBE93): the maintainer decided that a user's close of a live tab whose sweep before the end
  fails stays unmarked, so the reap never retries it and only the shell's own exit lets the reap close it, writing down
  the behavior the code already had; source: maintainer decision 2026-12-08
- 2026-12-12 (R-HQJ57, R-1PMHJ): the maintainer's triage decision on a direct agent whose launch was never confirmed in
  its row, quoted: "Use the saved launch information to find the matching agent, without sending the same prompt twice."
  The same outcome asked for "a gate on actual complexity"; source: triage outcome
  `trailing-direct-agent-reload-skips-launch-records` (`TRIAGE_OUTCOMES_ARCHIVE.md`).
- 2026-12-24 (R-RZ3CE, R-KTME5, R-NKQG2, R-817Q5, R-E956A, R-5S878): the maintainer decided on 2026-12-24 that nothing
  typed or shown in the chat view is lost silently and that a failed restart keeps the old conversation. For a directly
  integrated agent this replaces the accepted loss of the history after an ambiguously failed Restart (R-NKQG2), which
  stays accepted for terminal agents, and the 2026-12-08 choice that only a runtime that adopted its host gives a
  transcript (R-KTME5); source: triage outcome `trailing-ambiguous-restart-loses-transcript.md`, plan
  failed-restart-keeps-conversation, PR 01.
- 2026-12-24 (R-HQJ57, R-1PMHJ): the maintainer decided that a start recognizes a newer running agent. For a direct
  agent that is a second use of the launch records at a reload, beside the maintainer's choice of 2026-12-12 above: the
  records of launches later than the row's, which only a restored older database leaves, are asked first. A keyed retry
  still uses only the row's own; source: triage outcome `restart-stops-hidden-working-agent-unasked.md` ("Recognize the
  newer running agent at startup"), plan `restored-backup-keeps-newer-work`.
- 2026-12-24 (R-9A5TQ): the rule now states what a directly integrated agent's Restart leaves behind when its row is
  deleted meanwhile, and why that is accepted. On 2026-12-19 #5732 had limited two parts to terminals without recording
  a reason: the cleanup at confirmation, and the obligation when the host or launcher is uncertain. It cited R-BQ832,
  which gives none; source: triage outcome `trailing-r-9a5tq-rewrite-and-r-bq832-miscitation.md`, plan
  `rules-reach-their-code`.

- 2026-12-24 (R-KTME5): a supervisor that saw a directly integrated agent's host end keeps the prompt record and
  undelivered list for Restart. Losing the transcript with the host no longer costs the user the text of prompts the
  agent might never have read. Source: the maintainer's recall decision in plan `keep-typed-messages`.

- 2026-12-26 (R-KW9AD, R-W9XEF): the maintainer confirmed that Close and Stop can end a frozen tab by its adopted
  process or by its launch record and verified socket peer. A readable tag must name the exact tab because the
  confirmation authorizes no other terminal, even in the same session. See the planning answers for
  `close-and-delete-frozen-shell-tabs`.
- 2026-12-26 (R-7KBNE, R-P4JPM, R-7FHN1): the same plan keeps automatic cleanup out of an unreadable tab unless a close
  marked it for retry. A placeholder never reports a shell exit. Once its host is confirmed gone, a failed sweep must
  therefore mark it for retry even when the close found it gone in the first place. The retry then sweeps only.

- 2026-12-26 (R-BWNEN): the maintainer chose one above the highest number held or shown, so a new tab normally follows
  the others in number as well as in opening order. Reusing the highest number once its tab goes avoids storing a
  counter in the database. Source is the approval of `shell-tab-numbers-guard-and-wording`.

- 2026-12-26 (R-RDTSP, R-WBJ5C): During planning for `durable-launch-records-and-force-delete` the maintainer approved
  putting the boot in the file name so startup can identify a previous boot even when the record is empty. Older records
  have no boot tag and stay readable. The maintainer accepted that putting an older build back on the same boot and
  database schema can end live tabs at startup and miss hosts on Delete because that build ignores tagged records.

## Earlier behavior

- undated (R-C1KZ2, R-0QARV, R-DJRXS): until 2026-11 a host's child got `TERM_PROGRAM=tmux`, the private tmux server's
  version, and a placeholder `TMUX` that held a login shell's tmux autostart back. A host started then keeps that
  environment until its agent is restarted, so long-lived hosts can still show it; source: I0257.11.
- until 2026-12-12 (R-HQJ57, R-1PMHJ): a launching `agent_host` row with no address started no runtime at reload, and a
  keyed create retry that found its host answered "created" without adopting it, so a direct agent whose supervisor
  stopped between its host's start and the row's confirmation kept running out of the user's reach until a Restart or
  Delete settled it. Implementing the decision above, reload and every keyed retry of the create now recover and confirm
  only the current launch's host, verified by its tag after the socket folder check, and an inconclusive check leaves
  the row as it was. Terminal hosts' convergence is unchanged; source: plan agent-run-cleanup, PR 02.
- until 2026-12-12 (R-JBGB5): a retried create that found the interrupted attempt's host left it running for a restarted
  supervisor's reload to adopt, a directly integrated agent's included. A direct agent's keyed retry now adopts the
  verified host itself (R-1PMHJ), so the summary names that case; a terminal host's retry is unchanged; source: plan
  agent-run-cleanup, PR 02, and its review.
- until 2026-12-12 (R-SQ6T4): a failed direct Restart's launch record was said to be ended by the session's next Restart
  or its Delete, any Delete. A Delete whose consent covers only an ended agent or the failed run on screen now refuses
  while that launch's agent still runs, so the rule says so; source: plan agent-run-cleanup, PR 03 review.
- 2026-12-12 (R-SQ6T4): the startup retry's shutdown of a deleted session's failed Restart host now says it pins no
  child. Restart's ends of agent hosts gained a pin in the same change, and routing this retry through one would leave a
  host whose running child cannot be read running, and the obligation retried, at every start; source: review of PR 04
  of plan agent-run-cleanup.
- until 2026-12-13 (R-RZ3CE): the summary said Restart settles the records newer than its held host, all of them when it
  holds none. A directly integrated agent's Restart settled every record but its runtime's host's, and with no runtime
  still set the current launch's record aside, contrary to the rule. It now settles that record too, and the summary and
  detail name the direct agent's scope and the current launch's record when no host is held; source: triage of
  `trailing-direct-agent-restart-skips-current-gen-settle`, plan agent-run-cleanup, PR 05.
- until 2026-12-13 (R-R68CG): the rule said without qualification that Restart's settle leaves the records at or before
  the held host's generation. A directly integrated agent's Restart never did: it settles every record but its runtime's
  host's (R-BQ832). The summary and detail now scope the rule to a terminal host's Restart and point the direct agent's
  case at R-BQ832; wording only, no change in what either requires. Source: review of plan agent-run-cleanup, PR 05.
- 2026-12-13 (R-BB0YW, R-J75PP): the repeated consent check was enforced for a host agent's Restart only. A directly
  integrated agent's Restart checked consent once, when it decided, and closed its runtime and detached its viewers
  before the settle, so an agent set working during the settle was stopped without consent. Its Restart now repeats the
  check as the old runtime stops taking input, in one hold of the lock that input takes, and a refusal there leaves the
  runtime and its viewers attached; the detail says so for both rules. R-J75PP's summary named only a grid viewer and
  now names a directly integrated agent's viewer and a refused Restart keeping it attached too; source: triage of
  `trailing-direct-agent-restart-drops-consent-recheck`, plan agent-run-cleanup, PR 06.
- 2026-12-14 (R-SQ6T4): a Delete whose consent covered only an ended agent or the failed run on screen refused while a
  failed Restart's leftover host still ran its agent; that Delete now ends the host with the session
  (`CONTRACT/destructive-consent.md`, R-9BG71); source: plan `delete-leftover-agent-runs`, PR 01.
- until 2026-12-17 (R-DJRXS, R-VAM0C, R-72YG4): a terminal host's child never inherited `FARHELM_TMUX`, a retried keyed
  create kept an interrupted tmux row's kind through the store's takeover, and a tmux-era create the takeover claimed
  was refused before anything started. All three went with the tmux kind: the schema 42 upgrade (R-4XKDA) settles a
  pending create on a tmux row before any retry can find it, and nothing reads `FARHELM_TMUX`, so a supervisor whose
  unit an earlier release wrote passes it on unread until its next Update rewrites the unit; source: the maintainer's
  planning answers for the `remove-remaining-tmux-remnants` plan.
- 2026-12-23 (R-FHJE0): decided that a retried create whose first attempt's scope cannot be asked about stays unresolved
  when nothing else shows the launch. It had read a user manager it could not ask as "no scope", and could start a
  second agent beside a first one that only its scope would show; source: the `TODO.md` entry "Require a systemd user
  manager on Linux, with no fallback", plan `require-systemd-linux`.

retired: R-DJRXS

retired: R-VAM0C

retired: R-72YG4

- 2026-12-26 (R-KTME5): A failed Restart can leave no runtime or one that never reads its host. Neither has a new
  account of the user's messages, so the supervisor still owes the previous one. This preserves the recall decision of
  2026-12-24 across repeated failures. Source: plan `chat-reconnect-and-reload-warnings`.

- 2027-01-01 (R-5S878): The maintainer confirmed that a chat's Restart should keep opening a new connection to check the
  old host's tag before shutting it down, even when the runtime identified the process. The old rule described the
  terminal path for both. Source: `efforts/replace-agent-in-place.md`, "What was decided".

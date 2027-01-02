# History: crates/farhelm-supervisor/src/direct_agent

Format changes and reconciliations behind the rules of the direct-agent runtime. Read before changing or removing a
cited rule; nothing here is a current rule.

## Recovering a chat

- 2027-01-01 (R-HADPJ, R-BQ832) An unreadable checkpoint can hide work without hiding which session owns the host. With
  consent to stop that work, replacement can proceed without the old history, subject to the same host checks as
  unconditional Delete. See R-FWBYQ.

- 2027-01-01 (R-1PMHJ, R-KMFRF, R-BQ832, R-K32D7, R-ACCKR) An in-place Replace can discover work just as Restart can.
  Refusal for lack of consent reconnects the chat it read, even an idle one when another launch caused the refusal. Once
  replaced, its last conversation can identify what the user lost, but can't count for the new agent. Only undelivered
  messages carry over between chats. A successful undo gets a fresh launch number to exclude late writes from the
  replacement. See plan `replace-agent-in-supervisor`.

- 2027-01-01 (R-BQ832) A chat Restart used to treat a terminal launch record as damage. It can be a replaced agent's.
  Restart requires an answer from a surviving host and an exact launch match, since Delete's checks alone would allow
  ending a silent host or a tab. Source is plan `tell-agents-apart`.

- 2027-01-01 (R-KMFRF, R-1PMHJ, R-BQ832) The 2026-12-24 decisions to recognize a later launch and keep the old
  conversation after a failed Restart both assume one agent per session. A host of a replaced agent could otherwise
  supply its transcript, unsent messages or the conversation ID that refuses a Restart. The agent ID now limits recovery
  even when the generation matches. See R-6BT3F and plan `tell-agents-apart`.

## Claude in the home folder

- 2026-12-31 (R-A6JEC) The maintainer dropped the exclusion of home and its ancestors recorded on 2026-12-29 (see the
  root history). Removing the folder check alone would have failed next on the rule that tools inside the project never
  run, since `~/.local/bin` and most version managers are inside home. A release candidate had published only
  `claude-v1.mjs`, so the still unreleased `claude-v2.mjs` changed in place. The supervisor names home because a launch
  wrapper's `HOME` can lie inside a project, which could then supply its own Claude.

## Manual compaction

- 2027-01-01 (R-GB1W8) The maintainer approved estimates from Codex 0.180.0 and later so routine updates keep the
  context meter. The same checks on event order and token counts still apply.

- 2026-12-31 (R-KJKNC, R-ACCKR) The maintainer approved a separate built-in action and ongoing Claude context readings.
  A summary on the same Query can measure the effective window without another model turn. Literal prompts still use
  client_composed.

- 2026-12-31 (R-BED4Q, R-GB1W8) The maintainer approved one estimate after manual compaction. Codex 0.180.0 recomputes
  it after installing the replacement history. A synthetic fill can report an increment below the window, so the counts
  alone cannot identify a replacement. Keep the item and turn boundaries as evidence.

- 2026-12-31 (R-AE47K, R-N0Z5E, R-650Q4, R-HCKBW, R-S4ME6, R-ACCKR, R-D4659, R-BWGME, R-ZE9PQ, R-PS4ZX) The maintainer
  chose to pause desktop submissions while the agent compacts. A compaction can use the model but need never produce a
  prompt or ordinary turn. Format 17 distinguishes its dispatch from a prompt or a clear so adoption cannot send the
  command twice.

## Restart without a transcript

- 2026-12-30 (R-A6JEC, R-AE47K) Resuming an ACP conversation needn't return its earlier messages. Asking for a replay
  first can recover them, but the user still needs a way in if the agent refuses the load or never answers. Format 16
  keeps the opening choice and the first error on fallback so a supervisor restart can't change the choice or start the
  exchange over. Earlier checkpoints keep resume first. See plan `antigravity-restart-history`.
- 2026-12-30 (R-BQ832, R-05KGH) A failed run can have no calls outstanding and still have left a load unfinished. Keep
  that ID with the transcript Restart chose, even across a racing clear, so the interruption can affect only the order
  in which Farhelm tries to reopen that same conversation. The prompt record still comes from close. See plan
  `antigravity-restart-history`.

## Chat diagnostics

- 2027-01-01 (R-GB1W8, R-A6JEC) The maintainer chose to only log an update from Claude that Farhelm doesn't know. Claude
  Code 2.1.358 sends one around every prompt, so each new session in a release candidate showed a notice that nobody
  could act on, and any later version can add another. The accepted cost is that nothing in the conversation hints at a
  missing update that matters. Codex and ACP keep their notices.

- 2026-12-29 (R-GB1W8) One notice for all missing reply parts hid gaps in later answers. Mark each missing reply or
  thought part where it belongs. An echoed user message can come from earlier history, so use one neutral notice. Other
  unknown updates share a plain explanation, with safe identifiers in the log. Count startup banners separately so they
  cannot hide warnings after initialization. See plan `chat-supervisor-notices-copy`.

- 2026-12-29 (R-8SQ2T) The maintainer chose to clean stderr before counting or cutting lines. This keeps terminal
  formatting out of the space set aside for a failure message. A repeated permission request may need to restore the
  original text in the drawer even when the stored action is identical (R-2G0T3, R-TVR0D).

- 2026-12-29 (R-8SQ2T, R-PS4ZX, R-A6JEC, R-ZE9PQ) The maintainer chose oldest-first trimming for startup and replay in
  the same transcript. This narrows the 2026-12-12 decision in `trailing-replay-startup-notices.md`. A snapshot can
  reserve space only for notices the transcript still holds. New checkpoints write zero in the old counter field for
  compatibility. Clearing the excerpt at Ready prevents a crash from quoting startup output. A Stop, Restart or Delete
  does not count as a crash, even on reopening the original host.

## Stopping an idle chat

- 2026-12-28 (R-BYFGV) The maintainer chose to refuse incoming messages at the same time Stop checks for work, so the
  sender can recover a message that would otherwise reach a dying agent. The transcript stays available and taking back
  a waiting message remains safe. See `trailing-guarded-desktop-stop-accept-turn.md`.

## Launches the row does not know

- 2026-12-24 (R-1PMHJ): the maintainer decided that a start recognizes a newer running agent, so a reload also follows
  the launch record of a launch later than the row's, which a restored older database leaves behind. Until then it asked
  only about the row's own launch, and a direct agent restarted since the backup ran unseen; source: triage outcome
  `restart-stops-hidden-working-agent-unasked.md` ("Recognize the newer running agent at startup"), plan
  `restored-backup-keeps-newer-work`.

## Conversation clear

- 2027-01-02 (R-3CZP5, R-BWGME, R-2G0T3, R-AE47K, R-CR9TC) The maintainer chose to keep the old ACP conversation until
  the new one is ready. If setup fails, the old one continues in its own mode. Escape can give up on a Guarded clear
  too. A discarded conversation leaves no permission warning because it never took a prompt. The maintainer's condition
  was "Provided this option means that only in the event of this thing that we don't think should happen happens, do we
  stay in the old conversation. I want to make sure this does not result in a decision whereby, in practice, for some
  under reasonable circumstances, suddenly people can't use clear, and that this only triggers if there's some actual
  bug."

  A late update can repeat the opening mode even after the agent has confirmed a switch. Giving up then could break a
  healthy clear. When a later report puts the mode in doubt, Farhelm asks once more for the last confirmed asking mode
  after setting the model and effort. Only an answer confirming an asking mode lets the switch through. The maintainer
  chose no time limit on ACP, unlike Codex. An unanswered clear waits for Escape.

  This replaces three decisions that assumed there was no old conversation to return to. Lost output during Guarded
  setup always failed the run (2026-12-22), even before the agent got the setup request (2026-12-24), and the user
  couldn't give up on that setup ("Accept: Restart ends it", 2026-12-24). The guard for lost tool details during setup
  (2026-12-23) stays. Format 20 saves it with the candidate.

  A clear saved after the switch by an older supervisor still has no way back. In a Guarded run Escape still can't end
  it and interrupted setup fails the run. This now includes a broken stdin, which used to leave the run idle. Otherwise
  the new conversation continues with a warning about the model and effort, now even when output was lost before the
  agent got the setup request. That case used to keep waiting. See plan `antigravity-background-clear`.

- 2026-12-11 (R-BWGME, R-650Q4, R-N0Z5E, R-A6JEC, R-3CZP5, R-ZE9PQ, R-05KGH): a viewer's `NewConversation` input
  (`/clear`) became a fresh conversation in the running agent; until then the runtime refused it as unsupported. Its
  rule set the reset apart from startup (Idle throughout, no checkout notices, never an early-end error), made it a
  written-ahead message, re-applied Guarded and the model and effort in use, and added a clear as a cause of the viewers
  attaching again. Before it merged, review added that a permission request during a clear or from another conversation
  is cancelled, that an answer naming the current conversation keeps it, that each carried setting is resolved against
  the configuration when it comes due, that a clear lost to a broken stdin ends there, and that an output gap leaves a
  clear whose request is still unsent waiting; source: plan acp-slash-commands, PR 2.
- 2026-12-11 (R-AE47K): checkpoint format 2 added, with its own goldens beside format 1's. Its body is format 1's field
  for field; the number changed because format 1 readers refuse a driver phase, a pending request kind and write-ahead
  message kinds that a clear in progress saves. This build writes only format 2 and still reads and adopts format 1,
  refusing a format 1 header over a body that holds any of those; source: plan acp-slash-commands, PR 2.
- 2026-12-11 (R-K32D7): Restart's decision-time commit now waits, under the capture claim, for a commit of the same
  conversation the tick already started, instead of returning as soon as it saw the value had been tried. Before,
  Restart could decide on the capture from before a clear and resume the cleared conversation; source: plan
  acp-slash-commands, PR 2 review.
- 2026-12-11 (R-K32D7, R-BQ832): the commit reads the runtime's conversation again under the claim; a runtime rebuilt at
  a reconnect reports no conversation until it has replayed to where the host's output stood at adoption; and Restart is
  refused while that replay runs, or when the runtime's conversation is not the one it would resume. Before, a
  reconnect's replay, or a clear finishing after the decision-time commit, could have Restart resume the cleared
  conversation, or one conversation under another's transcript; source: plan acp-slash-commands, PR 2 review.
- 2026-12-11 (R-BWGME, R-3CZP5, R-A6JEC): from the same review, a clear refuses a conversation ID the capture would
  refuse; a Guarded clear whose new conversation turns unrestricted during its setup fails the run; a carried setting
  matches choice IDs only; a report repeating the recorded mode latches no YOLO; and the first whole message after lost
  output is read; source: plan acp-slash-commands, PR 2 review.
- 2026-12-11 (R-3CZP5, R-BWGME, R-BQ832, R-A6JEC): from the final review round, lost output that cuts a Guarded clear's
  setup short fails the run, as a finished setup does, when the agent reported the new conversation in a mode that does
  not ask; Restart of a run still replaying goes ahead once its host is gone, carrying no transcript; the refusal of an
  unnamed Restart tells a conversation not yet captured apart from one the capture refuses, naming the captured one for
  the latter; and a carried setting is judged against options the agent reports after the clear opened; source: plan
  acp-slash-commands, PR 2 review.
- 2026-12-11 (R-BWGME, R-D4659, R-S4ME6, R-ZE9PQ, R-05KGH, R-650Q4, R-4TAK1): each `/clear` on a ready run discards the
  prompts still queued when the driver takes it. Discarding on the agent's answer or on adoption would also lose later
  prompts. A nonempty discard refreshes viewers even if the conversation stays, since a discarded prompt has no delivery
  event to remove its row. The counts survive an immediate switch in the same runtime. A discard alone requests a
  checkpoint. Until the host accepts it a replacement can bring the prompts back, so a live replacement warns the user
  to check the queue before clearing again. Source is the `acp-clear-queue` plan.
- 2026-12-14 (R-2G0T3, R-BWGME): a stdout line the runtime drops for running past its 4 MiB bound became lost output,
  recovered like a journal gap at that point in the stream (without a gap in the transcript), unless its first bytes
  show a JSON-RPC notification, which still only warns. Before, every such line only warned that a message was ignored,
  so a dropped answer to a clear's `session/new` or setup step left the clear waiting for good, the session Idle with
  every prompt held and every later `/clear` refused as already being started. Notifications stay warn-only because an
  agent's large update is replayed by every `session/load`, and recovering from it would fail every Restart of that
  conversation; the planned wording, recovery from any line dropped while the driver waits on protocol output, was
  narrowed to this because the driver's phase cannot tell an awaited reply from the updates a load replays around it.
  Source: triage outcome `trailing-clear-oversize-reply.md`, plan direct-agent-clear-recovery, PR 02.
- 2026-12-14 (R-2G0T3): lost output in a ready session now also retires every mode or setting change the user asked for
  that the agent has not answered, with a warning that whether the agent made it is unknown; a late answer is ignored by
  its ID. Before, a gap that swallowed such an answer left the change waiting for good, and since a waiting change
  refuses a conversation clear, every later `/clear` was refused (discarding the held prompts each time) until Restart.
  Changes not yet written to the agent are retired too: the runtime cannot single them out by kind, and the warning is
  true of them as well. Since a retired change's answer is ignored even when it does arrive (written after the gap, or
  replayed after it on a reconnect), a retired switch to a mode that does not ask counts as made, showing that mode and
  firing the YOLO latch as the switches would have in order (R-3CZP5), rather than leaving an asking mode shown while
  the agent may run unrestricted; keeping retired IDs to honor late answers was rejected as it would add checkpoint
  state. Source: triage outcome `trailing-clear-setting-reply-lost.md`, plan direct-agent-clear-recovery, PR 04.
- 2026-12-14 (R-A6JEC, R-BWGME): an answer to a setting change (a launch's or a clear's setup step, or the user's own
  `/model` or `/effort`) that reports the option at another value, or omits the option or the value, now warns, naming
  what the agent reports, and the session keeps the agent's value; one that lists the option with no current value but
  still offers the value asked for is taken as having made it. Before, the driver adopted whatever the answer reported
  without a word, so a change that did not take only showed the old value, and a carried setting could fall back
  silently where a clear warns about one the new conversation does not offer. A change that a later pending change of
  the same option supersedes is not judged, since the agent may already report the later value. Answers are assumed to
  come in request order (accepted gap); telling an out-of-order answer apart was rejected because it would need a
  checkpointed record of the last change sent per option. Whether any real agent refuses a setting this way rather than
  with an error is unverified. Source: triage outcome `trailing-clear-setting-fallback.md`, plan
  direct-agent-clear-recovery, PR 08.
- 2026-12-15 (R-3CZP5): a listed mode that counts as unrestricted is no longer Guarded's asking mode even when its ID is
  one Guarded names (Antigravity (ACP): `auto` or `default`): Guarded never switches to it, and the agent being in it
  does not keep a Guarded launch or clear going. Before, the asking mode was recognized by its ID alone while the YOLO
  latch read the ID and the name together, so an `auto` named like a bypass mode was both: a switch to it latched YOLO
  while the same report let a Guarded clear finish and send its held prompts into that mode. ID precedence was the
  alternative; failing closed was taken because the two readings of the same mode disagree about whether it asks, and
  Guarded holds only on evidence that it does. No agent is known to list such a mode. Source: triage outcome
  `trailing-conflicting-guarded-mode.md`, plan direct-agent-clear-recovery, PR 10.

## The agent's phase

- 2026-12-11 (R-ZE9PQ, R-8SQ2T): viewers are served the agent's phase, in the snapshot and as live changes that never
  enter the transcript. A conversation clear in progress stays ready rather than starting again; a clear that fails the
  run reads failed, since the new conversation its viewers hold never took a prompt; a session that opened and then lost
  its protocol stream reads lost, not failed. R-8SQ2T's summary gained the checkout-preparation notices its detail
  already stated; source: PR 1 of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-A6JEC, R-20EX4): a `session/load` that replaces a Restart's carried transcript with its replay keeps the
  current run's checkout-preparation notices ahead of it, where it had dropped them with the rest of the carried
  transcript, so a load that then failed had lost the notices saying how the start went; the carried transcript set
  aside for a failed load is kept whole. No checkpoint format change: the notices are ordinary transcript events;
  source: the review of PR 3 of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-A6JEC, R-20EX4): a checkout notice written while a `session/load` replays also goes into the set-aside
  carried transcript, so a load that fails puts it back with the carried history rather than dropping it with the
  replay; viewers still get it once; source: the round-2 review of PR 3 of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-ZE9PQ): the move to ready is told after the events of the step that made it, where every phase change
  had come ahead of its step's events. That step can send a prompt (a launch's initial prompt, or one held while the
  agent started), and the desktop app sends its own waiting prompts on `Ready` unless it knows of a running turn: told
  first, `Ready` could release a prompt the user queued, which then only waited behind that turn at the supervisor, out
  of the user's reach. Other changes still come ahead of their step's events, and a later step's events after them;
  source: the round-3 review of PR 3 of the `acp-agent-ready-cue` plan
- 2026-12-11 (R-ZE9PQ): the summary now says each phase change is told ahead of its step's events except the move to
  ready, told after its own step's events and before any later step's, and that a step that detaches the viewers leaves
  its change to their next snapshot, which only the detail had said; no change of meaning; source: the
  post-landing-block reviews of the `acp-agent-ready-cue` plan

## Re-adoption

- 2026-12-12 (R-1PMHJ): the socket the row recorded had been the only one a reload connected to, so an `agent_host` row
  whose launch was never confirmed got no runtime, and a keyed create retry answered "created" for a host it did not
  adopt. Reload and a keyed retry now take the socket from the current launch's record while the row awaits
  confirmation, verify the host's tag against the session and launch generation, confirm the socket in the row and adopt
  the host from its checkpoint, so the first prompt is not sent again; source: triage of
  `trailing-direct-agent-reload-skips-launch-records`, plan agent-run-cleanup, PR 02.
- 2026-12-12 (R-3CZP5, R-P951M): a keyed create retry can now adopt a host an earlier supervisor left unconfirmed
  (R-1PMHJ). That adoption is the starting supervisor's first adoption of the run, so it may clear the YOLO latch as the
  startup reload's would have; a host a runtime of this supervisor already drove keeps its latch. The rule's wording
  names both first adoptions; no change for any other runtime; source: plan agent-run-cleanup, PR 02, and its review.
- 2026-12-22 (R-N0Z5E, R-HADPJ, R-05KGH, R-1PMHJ): A runtime that refused its host for good used to go on showing an
  exit it had witnessed or the record held. The app's Delete for an Exited row promises that no agent runs, which the
  supervisor refused with advice to try again, so the session could not be deleted, while Uninstall counted its agent as
  ended. Such a session now lists as an Unknown marked authoritative, whose Delete asks first; the exit still settles
  the launch's hold wait; source: the maintainer's triage of `trailing-exited-unusable-direct-agent-delete-deadlock` and
  planning answers of 2026-12-22 for the `exited-unusable-direct-agent-unknown` plan.
- 2026-12-24 (R-N0Z5E): a durable exit stopped showing while an open runtime cannot say that the agent ended, as after a
  supervisor restart, which forgets an earlier refusal of the host. The session reads provisional Unknown with its stop
  annotation until the host is read or found gone, or the computer has restarted, so the session list goes on showing
  the exit while Uninstall waits. No route to an agent still running behind a recorded exit was found; the change closes
  the gap in case there is one. The maintainer approved the rule's new wording the same day. The exception for an exit
  from before a restart of the computer was added while the change was made, for the reason the approved wording gives
  for Interrupted: the restart ended the process. Source: triage outcome
  `trailing-refused-host-exited-after-supervisor-restart.md`, plan `status-follows-the-agent`.

## Delete

- 2026-12-12 (R-BYFGV): Delete closed the runtime, swept, and only then ended the agent hosts the launch records name,
  so it neither counted an earlier run still alive for its guard nor refused a bad record before teardown. It now checks
  every recorded run first, using the runtime's status for the host the runtime holds, and keeps each other verified
  host's connection through shutdown, counting one found gone after an unconfirmed shutdown as ended; source: triage of
  `trailing-direct-agent-delete-skips-recorded-hosts`, plan agent-run-cleanup, PR 03, and its review.
- 2026-12-12 (R-BYFGV): Stop's and Delete's sweeps had no root for a direct agent, so an unmarked tree under its agent
  host survived them on a launch with no scope. Stop's sweep now roots at the runtime's pinned child, Delete's also at
  each verified agent host's, and both refuse before signalling when whether the runtime's pinned child still runs
  cannot be read; source: triage of `trailing-direct-agent-missing-child-sweep-root`, plan agent-run-cleanup, PR 04, and
  its review.
- 2026-12-12 (R-KMFRF): adoption had no pin step. It now pins the host's child between two `Info`s before the runtime
  reports itself connected, and a host whose running child cannot be read is not adopted; source: triage of
  `trailing-direct-agent-missing-child-sweep-root`, plan agent-run-cleanup, PR 04, and its review.
- 2026-12-12 (R-BQ832): Restart ended each earlier launch's agent host as it settled it, before the sweep, and swept
  with no root at any agent host's child; a settled launch's record was removed once the sweep was confirmed. Settling
  now ends no agent host: each one's child is pinned over the connection its tag was checked on, which is kept; the
  sweep roots at those children and at the replaced runtime's pin, read before any earlier host is settled, and is
  refused, reopening the previous runtime, when either cannot be read; and the hosts are shut down over their kept
  connections only once the sweep is confirmed, so a refusal before that leaves every host and record for the next
  attempt to pin again. A host whose end is then not confirmed refuses the Restart after the agent's processes were
  stopped, with its record kept. A failed start's new host is ended with its child pinned, and the failed launch's sweep
  roots at that child; source: triage of `trailing-direct-agent-missing-child-sweep-root`, plan agent-run-cleanup, PR
  04, and its review.
- 2026-12-13 (R-BQ832): with no runtime, Restart set the current launch's record aside as if a runtime held its host, so
  it neither fenced that launch's first stage nor swept or ended its host, and nothing ended that host after the new one
  was published. Only the host a runtime holds is now left out: with no runtime every recorded launch is settled, the
  current one's included, its host ended after the sweep with the others, and the refusals say "an agent host" rather
  than "an earlier" one, since the host in the way may be the current launch's; source: triage of
  `trailing-direct-agent-restart-skips-current-gen-settle`, plan agent-run-cleanup, PR 05.
- 2026-12-13 (R-BQ832): Restart closed the old runtime and detached its viewers before settling the earlier launches,
  and made its consent check only when it decided. A prompt sent while the settle waited, or one a clear released then,
  was taken by the closed runtime and lost, or set the agent working, and the Restart went on to stop it without
  consent; a settle that refused put a fresh runtime back, and the viewers were told of a restart that never happened.
  The settle now runs while the runtime is open, and the runtime closes under the lock its input takes, after a last
  check of the run (consent, whether it can tell its agent runs, replaying) that refuses with the runtime and its
  viewers left as they were; a closed runtime refuses input. The sweep's pin is read after the settle rather than before
  it. A runtime that lost its host during the settle's waits, with its caught-up core still installed, had passed the
  transcript check and was stopped even with consent; the last check now refuses it, as R-BQ832 always required; source:
  triage of `trailing-direct-agent-restart-drops-consent-recheck` and `trailing-restart-link-recheck`, plan
  agent-run-cleanup, PR 06.
- 2026-12-14 (R-BYFGV, R-BQ832): Delete ended an agent host by asking it to shut down and took its `Goodbye` as the end.
  It now waits for the host's process or socket to go and otherwise ends it with the verified signal to the process the
  runtime adopted, or, on an unconditional Delete, to the known process at a recorded socket that does not answer
  usefully; a host with a foreign or unreadable tag is still never shut down or signalled; source: triage of
  `trailing-direct-agent-delete-cannot-signal-stopped-host`, plan direct-agent-supervisor-lifecycle, PR 01.
- 2026-12-14 (R-BYFGV): a run still alive in another recorded agent host was a live agent for Delete's guard, so a
  Delete or Replace confirmed as "the agent has ended", or for the failed run on screen, refused over a run the user was
  never shown. Such a verified run is now rooted, swept and ended with the session (`CONTRACT/destructive-consent.md`,
  R-9BG71); a host that cannot be verified, or that does not answer usefully, still refuses; source: plan
  `delete-leftover-agent-runs`, PR 01.

## Restart

- 2026-12-19 (R-AE47K, R-A6JEC, R-BWGME): checkpoint format 4 distinguishes the pair of choice IDs saved for Restart
  from ordinary launch selectors and records a pending fallback across adoption during setup. Formats 1–3 recorded the
  active settings without saying whether the user picked them. Inferring a switch from those settings would save startup
  defaults too, so adopting one of those checkpoints starts with no override. Source is the `acp-restart-model-effort`
  plan, Q1 and Q4.

- 2026-12-14 (R-BQ832): a direct agent's failed Restart restored the previous run whenever no new agent host remained,
  even when it could not confirm the failed launch's processes swept, and swept before fencing the failed launch's first
  stage and removing its spec. It now unwinds in a terminal Restart's order, keeping the replacement as launching unless
  the failure is definitive, as R-C0AHZ already required.
- 2026-12-24 (R-BQ832, R-05KGH): the maintainer decided on 2026-12-24 that nothing typed or shown in the chat view is
  lost silently and that a failed restart keeps the old conversation. After a Restart whose cleanup could not be
  confirmed, the next one now reads the conversation from the newest agent host still recorded before it stops anything,
  and ends that host only once the new one runs. Until then such a Restart started with an empty transcript and ended
  the host that still held the old one, with its waiting prompts, without a word; source: triage outcome
  `trailing-ambiguous-restart-loses-transcript.md`, plan failed-restart-keeps-conversation, PR 01.
- 2026-12-24 (R-BQ832, R-KMFRF, R-K32D7): the maintainer decided on 2026-12-24 that a failed restart keeps the old
  conversation, also when undoing the Restart cannot be saved. The running supervisor then reads the previous host again
  under the new launch. A supervisor that starts later does not pick that host up by itself: following an earlier
  launch's host at startup would mean guessing between launches, and the next Restart reads it anyway. The maintainer
  accepted that limit on the same date; source: triage outcome `refused-restart-undo-wedges-session.md`, plan
  failed-restart-keeps-conversation, PR 02.
- 2026-12-26 (R-BQ832): the 2026-12-14 rule for restoring a previous run counted a successful sweep as confirmation even
  if the replacement host had answered and then died before its child could be read. The sweep could miss an unmarked
  agent that survived it. In that case Restart now sweeps by marker too, warns and keeps the replacement as launching. A
  host already gone at the first look still allows restoration. Source is the failed-start cleanup TODO, plan
  `chat-restart-and-helper-cleanup`, PR 2.
- 2026-12-26 (R-BQ832): A connection failure while reading the old conversation used to offer only a retry and refer to
  a terminal host. Restart now describes the connection failure and explains what deleting the session would remove if
  retrying keeps failing. An unidentified Error blocks that advice only while the agent is not shown ended. The earlier
  check of the recorded processes keeps its narrower advice. A guarded Delete would also refuse a process it could not
  reach or whose child it could not read. Source: the history-read TODO from `failed-restart-keeps-conversation`, plan
  `chat-restart-and-helper-cleanup`.
- 2026-12-26 (R-BQ832, R-05KGH, R-K32D7): the TODO entry on refusing plain chat Restart with both conversation IDs
  (`pf-010` in plan `chat-restart-and-helper-cleanup`) narrows the 2026-12-11 decision that Restart of a run still
  replaying goes ahead once its host is gone. Replay can have seen a different conversation. That is enough to refuse an
  unnamed Restart and tell the user which ID they can name, even though it is too little to commit the switch. A clear
  no accepted checkpoint holds still ends with its host. An ambiguous failure can leave even the runtime gone. The
  session keeps the observation across such failures because claiming a new generation says nothing about which
  conversation the agent opened. A supervisor restart loses the evidence.
- 2026-12-26 (R-BQ832): calling the agent process a host in Restart refusals suggested a problem with the machine
  connection. A refusal still says "earlier" only when the process cannot be the current launch's. Source: TODO
  `Replace "agent host" wording in Antigravity (Farhelm) refusals and warnings`, queue item
  `agent-host-wording-blames-machine.md`, plan `session-activity-and-status-follow-ups`, PR 04.

## Startup reclaim

- 2026-12-14 (R-45HRB): the agent-host reclaim had connected to the socket of a pending Restart scope cleanup that its
  startup retry was settling at the same moment, never removed a record-only session's launch record once its host was
  gone, and ran inline with only a deadline check between sockets, so a hung host or a panic could hold or stop the
  supervisor's start. It now leaves pending cleanups to the retry, settles record-only records as the terminal reclaim
  does, and runs as an isolated task under the shared startup deadline; source: triage of
  `trailing-direct-agent-startup-reclaim-and-record-handling`, plan direct-agent-supervisor-lifecycle, PR 06.

## Tool call identity

- 2026-12-12 (R-AE47K, R-5B6V2): checkpoint format 3 added, with its own goldens beside formats 1 and 2. Until then a
  tool call's stream ID was the agent's own ID for it, or a digest of one the stream could not carry, so two calls the
  agent numbered alike (a later call under an ended one's ID, or a new run's agent counting as the earlier run did)
  shared a drawer, its fold and the ask bar's lookup. Format 3's driver state holds a per-run random tag, a call counter
  and the calls the driver still matches the agent's messages to, in place of the IDs of the calls left running. This
  build writes only format 3; formats 1 and 2 are read and adopted, each call they left running keeping its ID. The
  goldens of formats 1 and 2 are now checked by decoding and adopting them; only format 3's are compared with what this
  build writes; source: plan permission-request-integrity, PR 1.
- 2026-12-12 (R-AE47K, R-2G0T3): before format 3 was released it was extended in place, without a new number: its driver
  state also keeps each pending permission request's whole action and each running call's last reported one, both read
  as unknown when absent, and marks a running call whose last report held content Farhelm cannot show
  (`CallRef.unshowable`, written only when set, to word the cancellation warning), and format 3's mid-turn golden was
  regenerated (its request no longer repeats its call's title to the drawer). A pending request kept without its action
  (from formats 1 and 2, and a development build's format 3 from before) now lists only its refusing options and refuses
  approval, or, with none that refuses, is answered cancelled whichever option is chosen; formats 1 and 2's mid-turn
  views were edited by hand to match, their blobs unchanged. Until then the ask bar showed a running call's drawer, cut
  to the transcript's bounds, beside a title cut to 1 KiB; source: plan permission-request-integrity, PR 2.
- 2026-12-13 (R-2G0T3, R-AE47K): a running call keeps its own title, the one the agent's `tool_call` and
  `tool_call_update` messages last gave, and a permission request's title no longer replaces it; only a call no such
  message has titled takes the first held request's title. A request that gives the call another title carries the
  call's own title as the first part of its body, then an empty part when more body follows, and is cancelled when those
  parts would take it past 512. A request about a running call whose action was not kept (past the kept-action bounds,
  holding content Farhelm cannot show, or left running by a format 1 or 2 checkpoint) is cancelled whatever it gives,
  since the call's own title is then unknown; that includes one about an adopted call under a digest-shaped agent ID,
  which the driver cannot otherwise match (R-AE47K's first accepted gap) and which until then minted a call of its own.
  Format 3's kept action keeps its shape, its title now meaning the call's own. Before, a request titled with a short
  summary ("Run shell command") showed only that, the call kept the summary as its title, and the command in the call's
  title was on screen nowhere while the user decided; and a request giving every field about a running call whose action
  was not kept was held, with whatever title it gave; source: plan permission-request-integrity, PR 6.
- 2026-12-13 (R-PS4ZX, R-HADPJ, R-2G0T3, R-AE47K): a tool call event is fitted to the 128 KiB event bound as a whole
  encoded event: one that cutting its body text leaves past the bound (many long paths, text or paths that escape six to
  a byte) keeps the paths and at most 64 parts that fit, its body ending with a part saying how many it left out (an
  update without a body has its paths cut with no count, since a body would replace the drawer's), and the transcript's
  record of a permission request is cut likewise. Until then only body text was cut, so such an event was kept, shown
  and checkpointed past the bound, and a restore skipped it without a notice: the call vanished from its drawer, or
  showed what an earlier update said. A restored event that fitting still leaves past the bound, or leaves invalid on
  the stream, now becomes the unreadable notice instead of a silent gap. A request adopted from format 1 or 2 without
  its action now also brings a warning saying why it can only be refused, once, from the adoption that reads the older
  format; formats 1 and 2's mid-turn views were edited by hand to match, their blobs unchanged; source: plan
  permission-request-integrity, PR 8.
- 2026-12-13 (R-A6JEC, R-2G0T3, R-5B6V2): a `session/load` that finishes now forgets the tool calls its replay showed,
  reporting those left running as cancelled, and a permission request while the replay runs is answered cancelled. A
  request still waiting from a `session/resume` that failed is answered cancelled, with a warning, before the fallback
  `session/load` goes out, and the calls reported until then are forgotten, so the replay's calls take IDs of their own.
  Until then a replayed call without an ending stayed running in the new run until its first turn ended, so a request in
  the new run reusing its agent ID before the new call's start took the earlier run's command, paths and diff in place
  of those it left out, and showed them over the new request's buttons; source: plan permission-request-integrity, PR 9.
- 2026-12-13 (R-AE47K): accepted the two gaps R-AE47K states for checkpoints that older builds wrote: a call left
  running there whose agent ID has the shape of the older builds' substitute IDs (`id-` and 24 lowercase hex digits)
  loses its link to the agent's later messages about it, a permission request about it being cancelled rather than shown
  without its command, and a call that had already ended there shows none of the agent's late messages about it. Both
  came with PRs 1 and 6 of the `permission-request-integrity` plan; decided by the landing monitor's answer of
  2026-12-13, on the maintainer's behalf, to that plan's question at landing (option 1).
- 2026-12-13 (R-BQ832, R-BWGME): stated where an unnamed Restart's conversation check falls: when Restart reads the
  run's conversation and transcript together. A clear the agent completes after that, while the earlier launches settle
  or the old run closes, leaves Restart resuming the conversation it chose with that conversation's own transcript, and
  R-BWGME's promise that Restart does not revert after a published switch excepts such a Restart. The code already
  behaved this way; the wording records the cutoff the maintainer approved (`CONTRACT/sessions-restart.md`, R-BPTZ2);
  source: triage of `trailing-clear-during-restart`, plan clear-and-restart, PR 02.
- 2026-12-13 (R-BQ832, R-BWGME): Restart and Restart with now refuse, with or without consent and before detaching any
  viewer, while a conversation clear holds prompts for the conversation it is setting up. Before, the session read Idle
  through the clear, so Restart asked no consent, and the prompts viewers had been shown as waiting at the agent were
  dropped when the old agent stopped, without a notice; source: triage of `trailing-clear-restart-held-prompts`, plan
  clear-and-restart, PR 03.
- 2026-12-13 (R-BWGME, R-650Q4): a clear in flight when a runtime is rebuilt after a lost connection now carries every
  recovery warning into the new conversation's transcript. Before, only the warning that discarded prompts may still be
  sent was carried; the one-per-item warnings about a lost message or a queued prompt the stored checkpoint missed went
  into the restored transcript, which the replayed opening then replaced, so no viewer saw them; source: triage of
  `trailing-clear-replay-lost-prompt`, plan clear-and-restart, PR 04.
- 2026-12-14 (R-K32D7, R-BQ832): a runtime adopting its host, at start or at a reconnect, keeps the core it restores to
  itself, its link connecting, until that core has processed the host's output through the adoption `Info`'s end and any
  exit an `Info` before the `Read` reported. A core whose output waits for room is published where it stopped and begins
  only once caught up. Before, the restored core was published at once and only withheld its conversation while
  replaying. A session could read Idle over a journaled permission request, a viewer's snapshot could lack it, a prompt
  or `/clear` could get through (the clear then cancelled the request), and an agent that exited with no output was sent
  its handshake. Restart's refusal of a replaying core, and its rule to carry nothing when the host went mid-replay,
  went with that state; source: triage of `trailing-direct-agent-connects-before-journal-replay`, plan
  direct-agent-runtime-stability, PR 03.
- 2026-12-14 (R-ZE9PQ, R-05KGH, R-BQ832): a runtime whose agent host went away (killed, or ended by another client) only
  set its link gone, so its viewers' channel stayed open: open views waited on events that never came, input was refused
  with "try again shortly" for good, and an attach racing the host's end could be served the old snapshot. The runtime
  now drops the core and replaces the channel once its link reads gone, and an attach is refused as not found, with the
  way out. A Restart then carries no transcript, as R-KTME5 in host_launch already said; before, the kept core let a
  Restart carry it; source: triage of `trailing-direct-agent-gone-host-leaves-viewers-stuck`, plan
  direct-agent-runtime-stability, PR 06.
- 2026-12-14 (R-PS4ZX): the session's meta and plan updates are no longer kept in the transcript, and the live update
  viewers get gives way in a snapshot's order. Before, both were bounded only by their lists and kept and shown whole:
  an agent advertising enormous settings made each update a message past the stream's bound, which ended every viewer's
  attachment, and enough kept updates pushed a conversation clear's discard counts and warnings out of every snapshot.
  The driver still keeps both whole, since settings resolve against the whole lists; source: triage of
  `trailing-direct-agent-unbounded-live-events-detach-viewers`, plan direct-agent-runtime-stability, PR 07.
- 2026-12-14 (R-650Q4, R-N0Z5E): a direct agent that stops reading its input while its session is still starting now
  fails the start, once it has stayed alive five seconds past the lost message. Before, the lost message was only warned
  about and the session read Starting for good, holding prompts nothing could send. The five seconds are a closed
  stdout's (R-8SQ2T) because an ending agent breaks its stdin on the way out: a Stop during startup must still read
  Exited, and an agent that dies reads as having ended before its session opened. The triage had suggested failing at
  once on the lost message; source: triage of `trailing-startup-write-discarded`, plan direct-agent-runtime-stability,
  PR 08.
- 2026-12-14 (R-A6JEC, R-HADPJ): a launch that changes the model now picks its effort only once the model's answer
  reports the configuration, as a clear's carried effort already did, matching its selector by ID or label as at launch;
  before, it was resolved against the options from before the model change. An opening answer that names no
  conversation, an empty one or one with a control character now fails the start instead of leaving every later request
  without a usable conversation. A restore refuses request or turn counts near overflow, setting values the stream
  cannot carry and oversized initial prompts, but keeps a conversation ID this build would not open (too long, empty or
  with a control character), since earlier builds opened them and refusing one would strand a running session: such a
  run sends nothing that names it. The deferred effort is kept in checkpoint format 3's carried-setting step rather than
  a new format 4, as the maintainer chose on 2026-12-13; a format-3 reader from before this change matches its value by
  choice ID alone; source: triage of `trailing-direct-agent-acp-protocol-parsing-and-limits`, plan
  direct-agent-runtime-stability, PR 09.
- 2026-12-14 (R-8SQ2T, R-ZE9PQ, R-0HQSX): a run that already failed keeps its own Error when its stdout then closes,
  rather than having the closed-stream error replace the message that names the way out. Stdout and output gaps after
  the agent's exit (a descendant that kept the pipe) are passed over, so it no longer counts as activity, reaches the
  driver or pushes the exit out of later snapshots. An unfinished line still assembling when stdout closes after the
  exit is dropped too: when the agent alone held the pipe, this build's agent host normally journals its closing before
  the exit, so this only meets a descendant's line or the agent's own output past the host's bounded drain at exit. A
  mode an agent lists twice is kept once, at the opening and when an earlier build's saved state is restored, so a
  snapshot's current mode is one entry; source: triage of `trailing-direct-agent-core-edge-cases`, plan
  direct-agent-runtime-stability, PR 10.
- 2026-12-14 (R-ACCKR, R-650Q4): a Restart drops the prompts the old run still held, a run whose core went with its host
  included, and names each in a warning that opens the new run, after the Restart separator, or alone when the old run
  left no transcript; a run that continues its conversation by `session/load` gives every warning it gave before the
  replay again right after it, ahead of the events of the step that ends the load, since the replay takes the carried
  transcript's place; a recovery's lost-input warnings are among them; source: PR 02 of the
  `acp-supervisor-prompt-queue` plan.
- 2026-12-22 (R-2G0T3, R-AE47K): a tool call message or permission request is read field by field, and a title, paths or
  content Farhelm cannot read leaves the call with no kept action, or cancels the request. Until then one such field
  dropped the whole message, its call ID included, so the call kept its older action and a later request about it could
  be approved on that. The saved mark that words the cancellation (`CallRef.unshowable`) now covers this too, and lasts
  until the agent gives the whole action again rather than until it gives new content; source: triage outcome
  `trailing-acp-malformed-tool-call-dropped.md`, plan acp-malformed-tool-call-field-parse.
- 2026-12-22 (R-2G0T3, R-AE47K): Lost output now retires the running tool calls, and until the agent answers a turn or
  `/clear` opens a new conversation, a permission request about a call not started since is cancelled. Until then a call
  kept its action across the loss, so a request that left the command out could show an older one, or a bare summary for
  a call started in the lost part, and still offer Allow. Checkpoint format 7 saves that state, with two more causes
  that nothing sets yet. The maintainer confirmed saving it, and keeping it when a new prompt supersedes the turn, when
  the user cancels an uncertain turn, and after a loss between turns. In each of those the agent may still ask about a
  call from before the loss. Formats 1–6 only marked the turn uncertain. The maintainer chose to count that as lost
  output on adoption and leave a request waiting there open to refusal only, since a restore can't answer the agent.
  Source: triage outcome `trailing-acp-gap-keeps-stale-tool-actions.md`, plan acp-gap-stale-tool-actions.
- 2026-12-23 (R-2G0T3): a notification dropped past 4 MiB in a ready session now also costs the running calls their kept
  actions and starts the lost-tool-state guard. Until then it only warned, so a permission request right after a dropped
  tool call message (a whole-file diff, say) could show an older action, or a bare title, and still offer Allow. The
  calls stay running, unlike after a gap, since only one message is missing. What the 2026-12-14 entry settled stands: a
  dropped notification fails no start and settles no waiting request, setting change or turn, and one replayed by
  `session/load` has no effect beyond the warning. So does one dropped while a conversation clear runs, since the
  approved guard covers only a ready session. The maintainer confirmed the guard at triage and the wording at planning
  (2026-12-22). Source: triage outcome `trailing-acp-overlong-tool-call-dropped.md`, plan acp-overlong-tool-call-guard.
- 2026-12-23 (R-2G0T3): evicting a running tool call past the 256 the driver tracks now starts the lost-tool-state
  guard. Until then the call was forgotten silently, so a permission request about it passed for one about a new call
  and could be allowed with only its own short title on screen. The other tracked calls keep their actions, unlike after
  a gap or a dropped notification, since nothing about them was lost. Format 7 already had this cause, so the saved
  format does not change. An eviction during a `session/load` replay or while a conversation clear runs does not count:
  the approved guard covers a live ready session. The maintainer confirmed the guard at triage and the wording at
  planning (2026-12-22). Source: triage outcome `trailing-acp-max-open-tools-eviction-forgets-action.md`, plan
  acp-max-open-tools-eviction-guard.
- 2026-12-23 (R-2G0T3): the rule now says why a permission request's `rawInput` and `_meta` are ignored, and accepts
  that what an agent puts only there is not shown before Allow. It already said they never count, but the reason was
  only in a code comment, so a review could not tell an accepted gap from an oversight. No behavior changes. The
  maintainer confirmed recording the reason and the gap at triage (2026-12-22), instead of showing those fields or
  cancelling such requests. Source: triage outcome `trailing-acp-permission-ignores-raw-input-meta.md`, plan
  acp-raw-input-meta-spec-rationale.
- 2026-12-23 (R-2G0T3, R-GB1W8): two more messages now cost the running calls their kept actions and start the
  lost-tool-state guard, as a dropped notification does: a line that starts as a JSON object but does not parse, and a
  `tool_call` or `tool_call_update` without a readable call ID. Until then a broken line was only noticed and skipped,
  and a tool message without an ID was taken for one about a call whose ID is empty, so a permission request could show
  an older action, or a bare title, and still offer Allow. One known way to a broken line is half of an emoji escaped as
  `\ud83d` in a diff, which the JSON parser refuses. The saved cause for a dropped notification covers these two as
  well, and its warning now says "too large or damaged". A cause of its own would have changed the frozen saved state
  only to say which of the two it was, which the notice shown for the ignored message usually says already. The
  maintainer confirmed cancelling after these two kinds of message, and the wording, at planning (2026-12-22). Source:
  TODO entry "Refuse a direct agent's permission request when its details were lost"
  (`lore/2026-12-22-structural-improvement-assessment.md`, item 2), plan lost-tool-details.
- 2026-12-23 (R-2G0T3): an ignored message and an evicted running call now start the lost-tool-state guard in every live
  conversation: while one is opened, resumed or set up, and while a clear runs, not only in a ready session. The earlier
  entries of this date limited them to a ready session with the maintainer's confirmation, so a request in the old
  conversation after a failed clear, or in a new one after its setup, could still show an outdated action. The
  maintainer has since agreed to the extension. A `session/load` replay stays exempt. The warning now names a message
  that Farhelm had to ignore, which is true of every message this cause covers. The maintainer confirmed those words at
  planning. Source: `product-council/decisions/2026-12-23-damaged-message-approval-leftovers.md`, plan
  clear-start-lost-details.
- 2026-12-25 (R-2G0T3, R-AE47K): a permission request about a call that Farhelm ended, with its turn or because output
  was lost, is now cancelled with a warning. Until then it passed for one about a new call and showed only its own
  wording, with Allow, though the agent had described the command before. On 2026-12-24 the maintainer chose "Refuse it,
  with a warning" over showing it with the earlier command, answered "Refuse them, with a warning" for every step that
  had already ended when Farhelm restarts or loses its connection to the agent, and "Yes, as today" to whether a request
  about a step pushed out by 256 newer ones may still show only the agent's wording; the maintainer approved the wording
  too. The sentence on evicting an ended call replaces the one confirmed on 2026-12-22, which said that a request under
  such a call's ID is about a new call. Who ended a call is kept in memory only, so no saved format changed. No recorded
  session shows an agent asking this way. Source: triage outcome `permission-after-turn-hides-reported-action.md`, plan
  `tests-direct-agent`.

## Direct-agent timing

- 2026-12-26 (R-S4ME6) A prompt during a turn ends the open turn as `superseded` with no finish time, where it ended as
  `end_turn`. From the TODO "Report overtaken turns truthfully in the chat view" and plan
  `chat-malformed-requests-and-transcript`.

- 2026-12-21 (R-AE47K, R-2G0T3, R-ZE9PQ): Format 5 keeps the time a pending permission request arrived even if
  transcript trimming removed the request. Optional times give way before exact requests at the byte limit. Tool starts
  stay in the bounded transcript. Formats 1–4 could record reconnect as the end of a turn, so adoption discards their
  finish times even in history set aside for a failed load. The existing turn uncertainty flag survives a trimmed gap
  and now reaches viewers. During planning of `antigravity-acp-turn-timing`, the maintainer confirmed keeping tool times
  only for retained rows and adding only the pending request time to the frozen driver state.

## Antigravity (ACP) permission modes

- 2026-12-21 (R-3CZP5, R-A6JEC, R-ZE9PQ): The deprecated modes interface could miss a switch reported only through
  configuration. During planning of `antigravity-acp-mode-config`, the maintainer confirmed using only the `mode` config
  option, ignoring deprecated updates and requiring a listed, exact `auto` or `default` for Guarded. A successful switch
  reply must confirm an asking mode even if the conversation opened in one. The maintainer also confirmed keeping the
  bypass keyword check as an exception to R-K9N6P. A misleading name can rule out an asking mode or show YOLO
  unnecessarily. Count a user's switch to an unrestricted mode even on an empty success or a missing current value. Mode
  reports now need deduplication after opening too, and the model and effort rules for inferring and saving a setting
  don't apply to permission modes.

- 2026-12-22 (R-BWGME, R-3CZP5): Lost output that cuts a Guarded clear short after its new conversation opened now
  always fails the run, whatever mode was reported before. From 2026-12-11 the clear went on, and sent the prompts held
  for it, if the agent had reported an asking mode before the loss. The lost output could have held a refused switch or
  a change to a mode that does not ask, so that report proved nothing about the mode the prompts would run in. The
  maintainer confirmed failing the run during triage of `trailing-guarded-clear-gap-releases-prompts`.
- 2026-12-24 (R-BWGME, R-3CZP5): A Guarded clear now also fails when output is lost before its next setup step reached
  the agent. The 2026-12-22 change left such a clear waiting, on the reasoning that the lost output could not hold the
  answer to a step the agent had not seen. It could hold a report that the agent left its asking mode, and the answer to
  a model or effort step need not name the mode, so the held prompts could still go out on the old report. The rule
  covers Guarded's own switch too, whose answer would name the mode, because one rule for the whole setup is simpler.
  The maintainer confirmed the new text of both rules word for word at planning; source: plan guarded-clear-any-loss.

## Sent recordings

- 2026-12-21 (R-AE47K): Format 6 keeps a waiting prompt's recording list in frozen driver state so taking the prompt
  back after adoption preserves the recording. Formats 1–5 never wrote that field. A saved transcript can lose a bad
  list without losing the prompt, including in the copy set aside during a load.

## Prompt IDs

- 2026-12-22 (R-AE47K, R-QEZRK, R-HADPJ): A waiting prompt keeps the ID its app gave it in format 7's frozen driver
  state, so that an app reconnecting after a supervisor restart finds its own prompt in the queue. Format 7 had not been
  released (no release tag's tree had its fixtures), so the optional field extends it in place instead of taking
  format 8. The format 7 goldens written before that stay as they were, and a further one holds a turn with IDs. A
  transcript event needs no reader of its own for a bad ID, since every ID is checked when it arrives and a bad one
  therefore means a damaged checkpoint; source: plan direct-agent-prompt-ids.
- 2026-12-22 (R-HCKBW, R-1RGP7): a refused prompt goes back to the viewer that sent it under its ID instead of as a
  warning naming nothing. Refusals keep their own path and their bounded backlog, so one can still overtake the events
  of an earlier input, or be dropped; source: plan direct-agent-prompt-ids.
- 2026-12-25 (R-HCKBW, R-HADPJ): the refusal of an input without an ID became a notice of its own kind. The transcript
  drops that kind when it comes back from a checkpoint. Farhelm never writes one there, but a snapshot holding one is
  refused by every viewer. Source: triage outcome `refused-input-splits-streaming-reply.md`, plan
  `direct-transcript-reads-right`.

## Questions

- 2026-12-23 (R-AE47K, R-HADPJ): Format 8 keeps the questions waiting for the user, so a supervisor restart leaves them
  answerable, and records whether the connection was offered forms at all. That second part is why it is a new format
  even for a run that never asks: a supervisor that adopts a connection an older one opened must not start taking
  questions from an agent that was never told it may ask; source: plan direct-agent-antigravity-questions.
- 2026-12-23 (R-PS4ZX, R-ZE9PQ): waiting questions join permission requests as state a snapshot never sheds, since the
  user can only answer what they see whole. An answered question is never cut in the history either. Its bounds were
  chosen so that the largest form with the largest answer fits one event, because half an answer would misreport what
  the user told the agent; source: plan direct-agent-antigravity-questions.
- 2026-12-23 (new R-FW5K0; R-GB1W8, R-HCKBW, R-A6JEC, R-3CZP5): the supervisor answers ACP forms itself wherever the
  user could not answer them as meant, instead of showing a cut-down version. The agent's line is read a second time for
  this, since the ordinary JSON reading keeps only the last of two members with one name and loses their order. Lost
  output cancels the waiting forms, as it does permission requests, rather than failing the run: a cancel means the same
  to the agent whether or not it had already moved on. The maintainer confirmed at planning (2026-12-23) that a
  suggested text answer with hidden or direction-changing characters is refused here, and that a form plainly asking for
  a credential is refused without a promise to catch every one; source: plan direct-agent-antigravity-questions.
- 2026-12-23 (R-FW5K0, R-N0Z5E, R-ZE9PQ, R-8SQ2T): two waiting requests under one ID now end the session's protocol, two
  permission requests included, which used to be held side by side. Which of them an answer settles is up to the agent,
  so an Allow could have reached the wrong command. The state is the one a closed stdout already left, not a new one, so
  that a checkpoint needs nothing more to restore it; source: plan direct-agent-antigravity-questions.
- 2026-12-23 (R-N0Z5E, R-S4ME6, R-ACCKR, R-BWGME, R-HCKBW, R-A6JEC): a waiting form holds prompts and `/clear`'s switch
  as a permission request does. Setting changes are refused under a form, since the agent may drop the question over one
  and the user would then write an answer nobody reads. A permission request still allows them, as before: the plan did
  not take that up; source: plan direct-agent-antigravity-questions.
- 2026-12-23 (R-FW5K0, R-GB1W8): stray output that starts like a message is no longer quoted where the agent may ask
  forms, although the quote helps to find a fault in the agent. One bad character is enough to make a form unreadable,
  and the warning would then have repeated the start of it; source: plan direct-agent-antigravity-questions.
- 2026-12-24 (R-FW5K0): the detail names the characters a suggested text answer is declined for, instead of pointing at
  what display hides or escapes. Which forms are declined did not change: the code had read the "hidden" characters of
  the maintainer's confirmation of 2026-12-23 above as the per-character test, and the planner kept that. Display now
  spells out variation selectors and a few other characters too (R-07RYQ), and a default that holds one still reaches
  the user, spelled out above its text box; source: triage outcome `invisible-characters-unescaped-in-approvals.md`,
  planned in `approvals-show-hidden-text`.
- 2026-12-24 (R-HCKBW, R-2G0T3): the maintainer decided that input sent from a view older than the runtime's last
  rebuild is refused, and that permission numbers are not reused after lost output. A late Allow for a request in the
  lost output could approve the next request, which had got its number, for as long as the old view's attachment lasted
  (up to a minute when it was paused). A retraction from such a view stays the silent no-op it was. Source: triage
  outcome `stale-allow-approves-reused-request-id.md` ("Ignore stray input everywhere"), plan
  `chat-answers-match-the-screen`.
- 2026-12-24 (R-AE47K, R-2G0T3): the maintainer decided that a session adopted from a format before 7 counts as having
  lost output when its current run did, whether or not a turn is still marked uncertain, and also when dropped history
  leaves it unknown. The rule used to accept the first as a gap because those formats "record no other loss", but the
  saved transcript does show it. Long sessions that lost nothing pay for this too, once each: until the agent's next
  answer, requests about calls it has not reported starting since are declined. It was the plan's own choice that a loss
  counts even when a later turn finished, since the saved turns do not show whether the agent really answered. Builds
  before format 5 saved the lost-output warning as a plain one, which has to be told by its text. Source: triage outcome
  `trailing-old-checkpoint-output-gap-ignored.md` ("Accept six, fix the outdated approval"), plan
  `chat-answers-match-the-screen`.
- 2026-12-24 (R-A6JEC, R-BQ832): a `session/load` replay a Restart interrupts is one more load that never finishes, so
  the transcript set aside for it is the one carried, as the maintainer decided for R-TK73X (`spec-lore/HISTORY.md`).
  Source: triage outcome `restart-during-load-drops-set-aside-history.md`, plan `direct-history-survives-restart`.
- 2026-12-25 (R-A6JEC): a resume or load answered with another conversation, and a protocol version other than 1, now
  fail the start. The maintainer decided on 2026-12-24 to refuse both ("Fix the two that could mislead you, drop the
  rest"). That reverses, for these two only, the decision of 2026-12-21 that Farhelm can ignore agent behavior no agent
  has been seen to show: going on in the other conversation replaced the recorded one, and an unknown protocol version
  failed later without its reason. No load is tried after a resume that opened another conversation, since the agent has
  just opened the wrong one. The error of every start that cannot continue its conversation now says that the session
  did not start, where it said that no conversation was opened, which is untrue here. The maintainer approved the
  wording of the rule. Source: triage outcomes `restart-adopts-different-conversation-silently.md`,
  `agent-protocol-version-not-checked.md` and `trailing-load-resume-skip-session-result.md`, plan
  `direct-approvals-show-the-action`.
- 2026-12-25 (R-A6JEC): after a model change during a launch, Restart or `/clear`, the effort is sent unless the model's
  own answer lists the settings. A report before that answer (a Guarded launch's mode answer, or an unasked update) used
  to settle the effort, and a `/clear` skipped one that looked current. The rule's text for `/clear` differed from its
  text for a launch without giving a reason. The maintainer decided on 2026-12-24 that a session runs with the settings
  it was given or says why it can't. A bare success to the user's own permission mode change now warns that the mode was
  not confirmed, also when the mode asked for is the one already shown, since that is only the last one the agent
  confirmed; the maintainer decided on 2026-12-24 that whatever was dropped or refused is reported. Source: triage
  outcomes `trailing-config-update-clears-deferred-effort-unknown.md`, `trailing-clear-bare-model-skips-effort.md` and
  `trailing-acp-bare-mode-reply-omits-warning.md`, plan `direct-approvals-show-the-action`.
- 2026-12-25 (R-2G0T3): a permission request with more than 64 options, or with an option whose wording is over 1 KiB,
  is cancelled with a warning. Farhelm used to show the first 64 and cut the wording, so the user could pick an answer
  without seeing all of it, against R-N40W8. The maintainer decided on 2026-12-24 that every question shows the whole
  action and what it leads to, or says what it can't show, and approved this wording. The limits are the ones already
  kept: no agent is known to come near them, and raising them would change what every list of answers may take up.
  Source: triage outcome `permission-choices-cut-or-left-out.md`, plan `direct-approvals-show-the-action`.
- 2026-12-25 (R-2G0T3): a `tool_call` for a call still running is an update to it, so a title, paths or body it leaves
  out stay as last reported. Farhelm used to read them as reported empty, a choice no rule stated: a later request could
  then show a short summary with Allow, without the command or diff reported before, and a call whose action was not
  known counted as known. No agent has been seen to send such a repeat. The maintainer decided on 2026-12-24 that every
  question shows the whole action, or is withdrawn where Farhelm no longer knows what was reported, and approved this
  wording. The start that the chat shows for such a repeat carries the kept details too, as far as Farhelm kept the
  action. Source: triage outcome `repeated-tool-start-blanks-approval-action.md`, plan
  `direct-approvals-show-the-action`.
- 2026-12-25 (R-2G0T3, R-GB1W8): a damaged protocol message that is not a notification now counts as lost output, as an
  overlong one does. This replaces the treatment confirmed on 2026-12-22 and recorded on 2026-12-23, under which every
  line that starts as a JSON object and does not parse cost only the running calls' kept details: a damaged permission
  request or answer then left the agent, a start or a `/clear` waiting without a way out, sometimes without a notice. It
  also narrows the exemption for a `session/load` replay agreed on 2026-12-23
  (`product-council/decisions/2026-12-23-damaged-message-approval-leftovers.md`): a damaged notification there still has
  no effect beyond the notice, but any other damaged message fails the start, as an overlong one does. The maintainer
  decided on 2026-12-24 that a damaged message gets the overlong line's recovery, and approved the wording, which
  includes that a stray line that opens like a message counts as one. The planner chose the rest. Repairing the damaged
  character, which the triage outcome allowed instead or as well, was left out, since an approval would then show
  something the agent did not write. Skipping the recovery until `initialize` is answered was left out too, since it
  would leave a start waiting on a damaged first answer. No shipped agent has been seen to write such a request or
  answer. Source: triage outcome `trailing-broken-line-permission-request-unanswered.md`, plan
  `direct-approvals-show-the-action`.
- 2026-12-26 (R-2G0T3, R-GB1W8): a damaged or overlong permission request or form counts as lost output wherever its ID
  is, and so does a complete update with visible text after it on the same line. This narrows the 2026-12-25 treatment
  of a damaged notification during a `session/load` replay. One with such text now fails the start. The maintainer
  authorized this change at planning. Source: TODO "Recognize damaged chat permission and form requests even when their
  ID follows the body", plan `chat-malformed-requests-and-transcript`.
- 2026-12-25 (R-2G0T3, R-AE47K): a permission request adopted from formats 3 to 8 now loses its details whether or not a
  loss shows, so it can only be refused, and a running call loses its kept action. The builds that wrote those formats
  could misread, shorten or lose part of what the agent said, and the saved state cannot tell. For formats 3 to 6 this
  replaces the choice of 2026-12-22, and the one in plan `chat-answers-match-the-screen`, that a session showing no loss
  keeps Allow. For formats 7 and 8 the maintainer answered "Take Allow away once" on 2026-12-24, and for running calls
  "Distrust them too". The maintainer accepted that honest requests lose Allow once, and approved the wording. Format 9
  has format 8's fields and exists so that this build's own requests keep Allow. What a loss does beyond that, ending
  the running calls and cancelling requests about unseen ones, still needs a sign of one. Source: triage outcome
  `trailing-upgraded-checkpoint-keeps-misread-approval-details.md`, plan `direct-approvals-show-the-action`.
- 2026-12-25 (R-PS4ZX): the text part that says a diff was cut (R-BGGMT) stays out of the count of parts, so that a call
  with the full 64 keeps them all and the count of parts left out names only the call's own. Source: triage outcome
  `cut-diff-shows-untouched-lines-changed.md`, plan `direct-transcript-reads-right`.
- 2026-12-26 (R-PS4ZX): the number of parts left out moved from a text part to `omitted_parts`, so the 64-part cap on
  what the agent sent is reported too. It used to drop parts silently. A restore turns the older text into that number
  so viewers needn't interpret text an agent could have written. An agent's own closing text with exactly those words is
  then taken for it, which can mark a whole call `partial`. A restored call without totals gets none, because they could
  only count what is left. Source is the `chat-shortened-file-edits` plan.
- 2026-12-26 (R-FW5K0): the maintainer confirmed that ordinary line breaks belong in suggested answers where the
  multi-line box shows them. Count an incoming CRLF as one LF before checking length and saving the suggestion. Refuse
  any carriage return on restore. The other hidden characters and line breaks in formatted fields still decline the
  form. See plan `form-multiline-defaults`.
- 2026-12-26 (R-2G0T3, R-AE47K, R-PS4ZX): the maintainer authorized cancelling a permission request with a blank choice
  label or a missing, empty or duplicate agent answer ID, with a warning, when planning
  `chat-malformed-requests-and-transcript`. A saved one is hidden and cancelled once adoption has caught up. Until then
  new input is refused apart from stops confined to the queue. Earlier builds offered those requests, so two choices
  sharing an answer ID could send the wrong answer. Source is the TODO "Cancel chat permission requests with blank
  choice labels or missing, empty, or duplicate answer IDs".

## Stops that name their target

- 2026-12-24 (R-HCKBW, R-2G0T3, R-3CZP5, R-A6JEC, R-650Q4, R-PS4ZX, R-S4ME6, R-BWGME): the maintainer decided that a
  stop names what the user saw and does nothing once that is gone. A cancel used to end whichever turn was open, so
  Ctrl+C at a turn that had just finished stopped the next queued prompt. This replaces the choice made earlier the same
  day to accept that case (triage outcome `ctrl-c-interrupts-next-queued-turn.md`, "Accept six, fix the outdated
  approval"). A stop can also refuse one permission request between turns, and give up on a setting change or a `/clear`
  that the agent never answered, which nothing but Restart could end before. The maintainer accepted that a Guarded
  `/clear` whose new conversation is still being set up can't be given up ("Accept: Restart ends it"), because nobody
  would then read an answer that says the agent left its asking mode. Source: `efforts/direct-agent-slash-and-clear.md`,
  plan `stop-first-then-clear`.
- 2026-12-24 (R-ZE9PQ): the host shows what it waits for between turns, because a stop has to name it and the app could
  not see it. A stop that meant "whatever is in the way" was rejected: it would also refuse a permission request that
  arrived a moment ago. Source: plan `stop-first-then-clear`.
- 2026-12-24 (R-BWGME, R-650Q4, R-D4659, R-S4ME6, R-PS4ZX, R-ZE9PQ, R-ACCKR, R-05KGH, R-4TAK1): a conversation clear no
  longer discards queued prompts. It is refused while anything runs or waits, which replaces the discard of 2026-12-11
  (root history, R-QHC43). With no discard there is no count to carry into the new transcript. A retraction is now the
  only removal that a checkpoint has to hold before viewers see it. Source: `efforts/direct-agent-slash-and-clear.md`,
  plan `stop-first-then-clear`.
- 2026-12-24 (R-HCKBW): a refused clear reaches its sender as an event of its own, since the app has emptied the message
  box by then and has to know that the command should come back. Source: plan `stop-first-then-clear`.

## Input during a reconnect

- 2026-12-24 (R-ZE9PQ, `trailing-reattach-snapshot-before-old-link-removed.md`): A reconnect must account for input
  accepted on the old link. Otherwise a message could come back as unsent and still run, or a take-back could lose the
  message.

## Which prompts the agent read

- 2026-12-24 (R-ACCKR, R-AE47K, R-PS4ZX, R-650Q4): the maintainer chose one record on the host for what became of each
  prompt and accepted that output the agent was already finishing can count as a read. Format 10 keeps that evidence
  across adoption. The limit of 64 sent without evidence of a read applies to new admissions, since an older checkpoint
  can already hold more. A close and a handoff must also be ordered. Otherwise a Restart can show a waiting message as
  sent when the old runtime could no longer send it. Sources are the `keep-typed-messages` plan and triage outcome
  `prompt-released-as-restart-closes-shown-sent.md`.
- 2026-12-24 (R-HCKBW, R-ACCKR, R-PS4ZX): Escape can take back a prompt before the viewer learns that it waited. The
  same press after release can stop the turn it started. A press on a prompt already shown waiting still cannot cancel a
  turn. One stop decided against both the queue and the open turn avoids a second race at release. The prompt record
  supplies the ID across adoption, replacing the process counter. The attachment check keeps a late press from acting on
  a rebuilt queue. Source: plan `keep-typed-messages`.

## What a reconnect tells the sender

- 2026-12-24 (R-650Q4, R-ZE9PQ, R-HCKBW): a viewer gets the prompt record with its snapshot and learns which prompts
  each checkpoint first holds as waiting or sent. The record can tell two sends of the same words apart. It also lets a
  viewer recover from a missed refusal, so a refusal that finds the backlog full now ends the attachment, replacing the
  choice of 2026-12-22 to drop the refusal. A retraction missing from the checkpoint leaves the prompt waiting again,
  where the user can take it back. This replaces the warning to check the queue. Source: plan `keep-typed-messages`,
  triage outcomes `trailing-bind-run-clears-retracting-on-replacement.md`,
  `trailing-cutoff-prompt-note-claims-not-received.md` and `trailing-closed-run-cutoff-retraction-maybe-sent.md`.
- 2026-12-24 (R-BWGME, R-HCKBW, R-ZE9PQ, R-S4ME6, R-ACCKR, R-D4659): a message typed during a clear must never reach the
  old conversation. This replaces the choice of 2026-12-13 to send it to the host at once. The app holds it until a
  snapshot shows the new conversation. The supervisor refuses a viewer's prompt while the agent has yet to name that
  conversation, then refuses input from the old attachment even before the checkpoint that lets the viewer see the
  switch. Another agent's prompt still goes to whichever conversation remains. Source: plan `keep-typed-messages`,
  triage outcomes `trailing-multiple-before-clear-in-flight-dropped.md` and
  `trailing-retracting-missing-before-clear.md`.

## Prompts the agent might never have read

- 2026-12-24 (R-ACCKR, R-650Q4, R-A6JEC, R-ZE9PQ, R-05KGH): the maintainer chose recall under Up after the app closes
  and across Restart, including messages that might have arrived. The warning alone, chosen on 2026-12-14, could name
  the prompt but could not return its text. A separate list survives transcript trimming and a load's replay. The
  maintainer chose 128 messages and 1 MiB, dropping the oldest with a warning. Source: plan `keep-typed-messages`,
  triage outcomes `restart-unwritten-prompt-unnamed.md`, `trailing-reopened-runtime-lost-prompt-unwarned.md` and
  `trailing-rehydrate-failed-discards-recovery-warnings.md`.
- 2026-12-24 (R-BWGME, R-BQ832): the maintainer chose to empty that list on a successful clear and to keep any prompt a
  clear still holds when Restart closes the run. This replaces the refusal of 2026-12-13. A clear completed during
  Restart can still decide which transcript matches the chosen conversation. Taking the earlier prompt record too would
  lose later sends and undo later take-backs. Source: plan `keep-typed-messages`, triage outcomes
  `trailing-restart-fallback-stale-queued-warnings.md` and `closed-run-carry-test-never-closes.md`.
- 2026-12-24 (R-4TAK1, R-AE47K): a supervisor could stop after showing a prompt but before its first checkpoint. A
  viewer still holding a copy could recover it, but another agent had no such copy. The last save on orderly stop covers
  both, within the existing deadline. Source: plan `keep-typed-messages`, triage outcome
  `echoed-prompt-lost-at-supervisor-stop.md`.
- 2026-12-26 (R-A6JEC): the refusal of 2026-12-25 for a resume or load that names another conversation now covers an
  unreadable ID too. Only an omitted ID or JSON `null` lets Farhelm assume the agent continued the conversation it asked
  for. This is one more exception to the 2026-12-21 decision to ignore behavior no agent has shown. Source: the TODO to
  refuse chat Restart or Restart with… on an explicit unreadable conversation ID, plan
  `chat-restart-and-helper-cleanup`.

- 2026-12-26 (R-A6JEC, R-ACCKR, R-BQ832): A failed continuation can leave the transcript intact but still lose its
  warnings when a later replay replaces it. The maintainer chose to keep the warnings separate until the agent is ready,
  including after a failed setup. When the host is gone, the supervisor can still be the only place that knows which
  prompts were waiting. An unconfirmed replacement must not cost the user that copy. Source: plan
  `chat-reconnect-and-reload-warnings`.

## Codex (Farhelm)

- 2026-12-27 (R-AE47K, R-PS4ZX, R-650Q4, R-CR9TC, R-GB1W8): A replacement supervisor inherits a live app-server
  connection. Repeating initialization or renewing an unanswered call on each adoption would change the exchange. Format
  11 keeps the outstanding calls and deadlines alongside the prompt record, with separate IDs for Codex and the app.
  Earlier ACP formats and their fixtures stay frozen. Source: plan `direct-agent-codex`.
- 2026-12-27 (R-A6JEC, R-3CZP5): The maintainer accepted using Codex's existing sign-in on the host. The gateway check
  comes before authenticated calls. The stable API lets Guarded use automatic review. The probes did not establish
  complete permission and decision details for human review, so it stays unavailable. Interrupting an active turn cannot
  guarantee containment after a settings change. Stop sending prompts and grants and fail the run visibly. Source: plan
  `direct-agent-codex`, decision 4 and the sign-in decision of 2026-12-27.
- 2026-12-27 (R-A6JEC): Codex re-injects developer instructions on compaction. Its override replaces the whole value.
  The maintainer accepted that opening a writable thread can cause Codex to save trust before the first prompt. That can
  change which project instructions apply between reading the configuration and opening the thread. Omit the override
  when the effective value is uncertain. Source: plan `direct-agent-codex`, decision 5 and the folder trust decision of
  2026-12-27.
- 2026-12-27 (R-K32D7, R-BQ832, R-QNCX4, R-05KGH, R-ZE9PQ): Codex can issue an ID for a thread it has yet to save.
  Keeping the previous capture until the new one is resumable could bring back a conversation the user cleared. Withdraw
  it before showing the new root, even though Restart then has no target. The maintainer accepted that Codex can still
  lose an accepted turn before flushing it. Source: plan `direct-agent-codex`, decision 6.
- 2026-12-27 (R-AE47K, R-S4ME6, R-HCKBW, R-D4659, R-ACCKR, R-05KGH): A steer has one possible destination. Sending it
  after that turn ends could start work the user never asked for. The maintainer chose to return a refused steer to its
  sender, or list it as undelivered if that attachment is gone. A new viewer has no copy to return. Keeping every
  accepted prompt ID on the turn lets Stop find it even after the transcript loses the row. Source: plan
  `direct-agent-codex`, message handling and decision 8.
- 2026-12-27 (R-A6JEC, R-K32D7, R-HCKBW): A queued prompt can outlive both a model pick and an uploaded file. A steer
  can even go to a different model than the next queued message. Check media support for the actual destination and
  check publication again before handoff. A reroute changes no saved preference. Source: plan `direct-agent-codex`.
- 2026-12-27 (R-AE47K, R-PS4ZX, R-ZE9PQ): Codex can correct or withhold a reply after streaming a preview. Appending the
  correction would let reattachment replay the old answer. The maintainer chose one keyed stream for both protocols. ACP
  and older checkpoints supply no IDs, so adjacent pieces continue the same item and the journal provides fresh numbers
  beyond the ranges reserved for saved text. Source: plan `direct-agent-codex`, decision 8.
- 2026-12-27 (R-2G0T3, R-ZE9PQ): A Codex command can finish during another turn. Keep the turn-end cancellation rule
  specific to ACP. A patch reports an operation and its outcome, even on failure. Inventing file contents from it would
  misrepresent both what Codex proposed and what it changed. Source: plan `direct-agent-codex`.
- 2026-12-27 (R-AE47K, R-PS4ZX, R-2G0T3, R-GB1W8): Codex can reuse a request ID or revise a patch while someone is
  reading it. Keep the whole proposal and issue a new handle for each decision so an old answer can never grant the new
  request. The stable API doesn't establish everything command approval could allow. The maintainer chose to leave human
  review unavailable without that proof. Source: plan `direct-agent-codex`, decision 4.
- 2026-12-27 (R-FW5K0, R-S4ME6, R-ACCKR, R-HCKBW): A form can ask for connector consent even if the caller looks like an
  ordinary tool. Require an explicit answer. The maintainer chose to keep root input available while a child waits or a
  nonblocking form is open. Source: plan `direct-agent-codex`, decision 7.
- 2026-12-27 (R-N0Z5E, R-ZE9PQ, R-BQ832): One child can be waiting for permission while another is still working.
  Neither Waiting nor the few rows that fit on screen tell Restart what it would stop. The maintainer chose to ask about
  confirmed work and keep billed environments awake when tracking is incomplete. Source: plan `direct-agent-codex`,
  decision 3.
- 2026-12-27 (R-AE47K, R-2G0T3, R-3CZP5, R-GB1W8, R-ACCKR): A lost Codex reply can leave a submitted message's receipt
  in history. Only its client ID ties that receipt to the outstanding submission. History carries neither a live
  approval callback nor proof of the current sandbox. Require fresh evidence for each before continuing. Source: plan
  `direct-agent-codex`, decision 4 and gap recovery.
- 2026-12-27 (R-A6JEC, R-BQ832, R-K32D7): Resuming a Codex goal can spend money without another prompt. The maintainer
  chose to check the captured thread with a separate app server and require explicit consent for an active or unknown
  goal before stopping or resuming. Source: plan `direct-agent-codex`, decision 2.
- 2026-12-27 (R-BWGME, R-N0Z5E, R-650Q4, R-05KGH): A clear can fail while the old Codex conversation is still usable.
  Keep it until the candidate passes, then withdraw its capture before showing the new conversation or sending a prompt.
  The maintainer chose to let background work carry on across a clear with a warning. Source: plan `direct-agent-codex`,
  decisions 6 and 11.
- 2026-12-26 (R-BQ832, R-1PMHJ) The maintainer confirmed that Restart must check the work of a chat recovered from its
  launch record. A refusal reconnects it so the next attempt can ask. Without that, the user would see unknown again and
  have no way to give consent. Source is the TODO entry “Narrow unreadable past-launches folder failures, recover
  automatically, ask before Restart stops a working recovered chat agent, and tighten the two weak safety tests.” and
  the first default in plan `post-restore-recovery-follow-ups`.
- 2026-12-27 (R-A6JEC, R-K32D7, R-3CZP5, R-2G0T3) Codex can apply a switch silently. A read after acceptance can confirm
  the conversation defaults for Restart. It can't establish permissions or identify the settings of a turn that another
  has overtaken. A gap or successor therefore costs an unresolved switch its chance at confirmation. See “Codex model
  switches and startup notices” in `efforts/direct-agent-experience.md`.
- 2026-12-27 (R-AE47K, R-PS4ZX, R-ACCKR, R-BWGME, R-ZE9PQ) The next prompt could change the very settings being checked.
  Hold new starts briefly and refuse a clear without offering a stop. Format 12 keeps the check across adoption. A
  format 11 switch already accepted has no read to wait for, so only a report in replay can still settle it before the
  queue runs. See plan `codex-model-confirm-and-notices`.
- 2026-12-27 (R-A6JEC, R-ZE9PQ) A new pick can arrive while an earlier one is being checked. Publish the phase of the
  choice that wins and drop it with the selection if space runs out. An unverified attempt stays separate so it can't
  acknowledge a change on reconnect. See plan `codex-model-confirm-and-notices`.
- 2026-12-27 (R-GB1W8, R-AE47K, R-PS4ZX) Routine MCP startup consumed the notice meant for unknown Codex updates. A
  server can also fail before the opening reply identifies the root. Keep those failures until the reply and remember
  which ones the user has seen, even across adoption. See “Codex model switches and startup notices” in
  `efforts/direct-agent-experience.md`. That brief also expects cancellation to stay quiet during shutdown. Codex's
  report doesn't give the cause and the plan ruled out separate teardown tracking, so one that arrives before the exit
  can still warn. See plan `codex-model-confirm-and-notices`.
- 2026-12-27 (R-ACCKR) The maintainer asked for Up to restore attachments. Advising the user to add every file again
  could leave two copies on the same prompt. New warnings still count the files but advise adding only those missing on
  recall. Keep stored warnings and the existing limits on the undelivered list. See plan `recall-prompt-attachments`.
- 2026-12-28 (R-2G0T3, R-3CZP5): For a live permission change the maintainer chose to keep a possible bypass apart from
  a confirmed mode. This replaces the 2026-12-14 choice to count a retired switch as made, which now applies only to
  switches from before live permission requests. See plan `prompt-setting-help`.
- 2026-12-29 (R-PS4ZX) The 2026-12-26 decision to count parts past the 64th in `omitted_parts` now covers ACP content
  Farhelm can't read or show, including images, terminals and malformed diffs. Dropping them silently made a call look
  empty or complete. A malformed diff also leaves `diff_totals` unset because counting the other edits could understate
  the change. See plan `chat-transcript-layout-and-copy`.
- 2026-12-29 (R-A6JEC) The maintainer chose native auto for Guarded Claude (Farhelm). The model must advertise support
  and the SDK must accept the switch before any prompt. Neither proves that Claude reviews every action. See the settled
  choices in plan `claude-conversation`.
- 2026-12-29 (R-A6JEC) The maintainer requires the resolved folder and current trust before Claude (Farhelm) runs
  project code, even for a folder already trusted by terminal Claude. Home and its ancestors are excluded. See the
  settled choices in plan `claude-conversation`.
- 2026-12-29 (R-2G0T3) The maintainer requires the session folder, requesting child if any, exact tool and complete
  input for Claude (Farhelm) approvals. A partial action must be denied. See the settled choices in plan
  `claude-conversation`.
- 2026-12-29 (R-2G0T3) The maintainer approved one-shot Claude decisions on unchanged input without saved grants.
  Cancellation, lost output and exit withdraw pending requests. See the settled choices in plan `claude-conversation`.
- 2026-12-29 (R-FW5K0) The maintainer approved only supported root Claude forms with unique question texts. A tool
  approval can't stand in for an answer. See the settled choices in plan `claude-conversation`.
- 2026-12-30 (R-A6JEC, R-ANTM3, R-3CZP5) The maintainer chose native auto for Guarded Claude (Farhelm). Verify model
  support and SDK acceptance before input. Only explicit YOLO requests bypass. A conflicting report halts prompts and
  approvals, interrupts once and warns that work may continue. Unknown risk warrants caution without latching a reported
  bypass.
- 2026-12-30 (R-A6JEC) Plan `claude-conversation` requires a fresh Claude Code preset. A recorded system prompt can
  preserve Farhelm's instructions after the user turns them off and restarts the session.
- 2026-12-30 (R-FW5K0) The maintainer requested Claude multi-select questions using the pane's existing checkboxes. The
  SDK accepts a single string per question, even when more than one box is checked.
- 2026-12-30 (R-S4ME6) The SDK's perTaskStopAffordance tells Claude that the user can stop tasks individually. The pane
  has no such controls. Leaving it unset still doesn't guarantee that an interrupt ends a background command.
- 2026-12-28 (R-ZE9PQ, R-P2FZ3) A random nickname hid the task name the parent had chosen. The maintainer chose the task
  path without its leading `/root/`, keeping nested names so `ui/review` and `host/review` stay distinct, with the
  nickname while no path is known, and the assignment on hover. See “Pinned subagents without child history” in
  `efforts/direct-agent-experience.md` and plan `codex-child-names`.
- 2026-12-31 (R-S4ME6) The maintainer chose to drop the transcript warning for a prompt Claude hasn't picked up after a
  minute. A slow start isn't a failure, and the warning stayed in the conversation after Claude had answered. See plan
  `prompt-pickup-status`.
- 2026-12-31 (R-S4ME6, R-ACCKR, R-HCKBW) In the same plan the maintainer chose to keep a message Codex accepted out of
  the conversation until Codex adds it. Its acceptance says only that Codex holds it.
- 2026-12-31 (R-S4ME6) In plan `prompt-pickup-status` the maintainer settled the line for a prompt that a Claude hook
  blocked: the hook's own words without the copy of the prompt, cut after 300 characters. There is no way to see the
  rest, which the maintainer accepted.

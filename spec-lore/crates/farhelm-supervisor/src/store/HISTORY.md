# History: crates/farhelm-supervisor/src/store

Read before changing or removing a cited rule; nothing here is a current rule.

## Restart after restoring an older database

- 2026-12-27 (R-5P8S9, R-N0C8H, R-ZRWZT) The move described on 2026-12-24 could change the row even if Restart never
  claimed the replacement. Restart now takes the highest launch number directly into its claim. This preserves saved
  choices without a special adoption mode. Undo keeps the higher number, so when a later host survived, the row must
  stay open to recovery or the next startup could discard that host as obsolete.

## Terminal kind and the tmux columns (schemas 32 to 34)

- undated (R-VMF9S, R-HSF8C, R-FBJMY, R-D2PVJ): supervisor schema 32 added the session column `terminal_kind` with
  default `tmux`, and every existing row became `tmux`. Older supervisors refuse the upgraded database on downgrade,
  which is why the kind got a schema bump instead of riding on an existing column: a supervisor from before terminal
  hosts would otherwise take a host's socket name for a tmux pane, find no such pane, and record a live session as
  exited. Schema 32 alone did not fence every such build: builds at 32 decode the kind but do not act on it everywhere,
  so the change that let a supervisor be started with host terminals bumped the schema again, to 33, so that every one
  of them refuses a database that may hold host rows; source: I0554.5
- undated (R-65S99, R-906SP, R-BB46B, R-EPFWC, R-SCDD0, R-T7E3N, R-X6Y2C): supervisor schema 33 changed no table or row.
  It came with the flag that first turned host terminals on, `farhelm supervisor run --new-terminals` (since removed),
  so that every build at 32, which stores the kind without handling a host row everywhere, refuses a database that a
  supervisor able to create host terminals has opened; source: I0240.9 / I0555.1
- undated (R-DKVDX, R-GYJQN, R-K25S1): the product's reason for those two fences: the upgrade that added the terminal
  kind recorded every existing session's agent terminal as a tmux one, and those sessions kept running. The refusal by
  older supervisors is the point: such a supervisor would treat a session whose agent's terminal runs outside tmux as
  having ended, record it as exited, and leave the process keeping that terminal running with nothing to end it. The
  second upgrade, which changes nothing stored, came with the first build that could be started with the outside-tmux
  terminal turned on; builds between the two record each session's terminal kind but do not handle an outside-tmux
  terminal everywhere, so they would misread such a session the same way, and the second upgrade makes them refuse the
  database with the same consequences; source: P0713.4
- undated (R-65S99, R-906SP, R-BB46B, R-EPFWC, R-SCDD0, R-T7E3N, R-X6Y2C, R-AK4Y0, R-AC917): schema 34 dropped
  `sessions.tmux_name` and `create_reservations.tmux_name` (a session's tmux name was `fh-` and its id) and renamed
  `sessions.pane`, which had held a host's socket name too, to `terminal_address`; the rebuilt `terminal_kind` lost the
  `tmux` default schema 32 gave it; source: I0240.11
- undated (R-07M6A, R-4AQ0Y, R-K25S1): the product's account of that third upgrade: it stopped storing tmux details for
  terminals that do not run in tmux, changed nothing a user sees, and every session survived it. It was accepted as
  one-way with the same consequences as the other supervisor database upgrades: older supervisors refuse the database
  and the machine stays unreachable until a build at least as new runs; a helm from v0.31.0 on refuses to Update such a
  host, naming its newer schema; going back needs a pre-upgrade copy of the state directory restored with the older
  version; source: P0714.1
- 2026-12-17 (R-BB46B, R-SCDD0, R-VMF9S, R-4XKDA): schema 42 retired the `tmux` terminal kind once the upgrade floor
  reached v0.39.0: pending creates on tmux rows were settled, tmux rows became terminal-host rows with an empty address
  (a live one interrupted), and the kind's check narrowed to `host` and `agent_host`. With no tmux row left, the rule
  that no row stores a tmux concept for a terminal that is not a tmux one had nothing to govern; the maintainer
  confirmed this conversion (settling pending creates first, clearing the address, interrupting live rows, keeping
  notifications and migrations 1 to 41) in the planning answers for the `remove-remaining-tmux-remnants` plan.

retired: R-BB46B

## Launch hook and boot-finality columns (schemas 29 and 30)

- undated (R-Q9024, R-V4F5W): supervisor schema 29 added the session column `launch_hooked` (integer, default 0). Older
  supervisors refuse the upgraded database on downgrade; the upgrade preserved stored conversations and notifications;
  source: I0552.1
- undated (R-BPV4V): supervisor schema 30 added the session column `launch_boot_ended` (integer, default 0), the
  boot-finality proof of the supervisor's runtime state. Older supervisors refuse the upgraded database on downgrade;
  source: I0553.1

## Reservation retention

- undated (R-09180, R-3D9K1, R-AGESK, R-E4DAG, R-YHZGJ): the writable-open cleanup of reservations replaced an older
  startup digest sweep, without a schema change; source: I0377.6

## Refused create retries

- 2026-12-28 (R-DS43B) The maintainer accepted removal when a session ran but left no launch evidence. A reboot can
  leave the same record for a create that never started, and keeping that entry would leave the reservation pending. See
  triage outcome `refused-retry-no-launch-sign.md`.

- 2026-12-28 (R-DS43B): the maintainer approved that a launch record of a later launch, readable or not, or launch
  records that can't all be listed, now also keep the session of a refused retry. Until then only the session's row was
  checked, which a database restored from a backup can leave behind the launches on disk. The known gap accepted on
  2026-12-24 stays. Source: triage outcome `trailing-retry-after-unsettled-restore.md`, plan
  `chat-sessions-after-failures`.

- 2026-12-24 (R-DS43B): the maintainer approved that a refused retry removes the earlier attempt's session only while
  its row shows no sign of a launch, and accepted as a known gap that a session that ran without leaving one is still
  removed. Until then only a later generation kept it; source: the maintainer's planning answers of 2026-12-24 for the
  `checkout-spares-never-block` plan (triage outcome `refused-create-retry-deletes-used-session.md`).

## Profiles and launch kinds (protocols 38 and 39, schemas 25 and 26)

- undated (R-FBGS0, R-J3J0B, R-ZR9C0): across profile removal (protocol 38), a raw create into an existing directory,
  whose fingerprint was a frozen tuple, still replayed until launch kinds. The frozen fingerprint encoder for a
  helm-resolved profile bundle (`"resolved_profile"`, added in protocol 15) was deleted with profiles: nothing produces
  that shape any more, and its stored rows need no encoder to stay unmatchable; source: I0842.4
- undated (R-3DX2F, R-E1GAQ, R-MD34X, R-Z29RZ): launch kinds (protocol 39, supervisor schema 26) deleted the raw,
  parented and structured fingerprint encoders, moved the fresh-checkout snapshot from `github_checkout_v3` to
  `github_checkout_v4`, and moved the helm's fresh-create request identity to `github_create_request_v2`; source:
  I0843.5
- undated (R-7YWEQ, R-G2DD6, R-TWG51, R-W5AQ1): under profile removal alone, a fresh-checkout row stored before it still
  decoded, because the decoder ignored the removed `source_profile` member, and the helm's fresh-create retry reused the
  stored string, so such a lost reply was still recovered. Launch kinds ended that: every row from before them is
  `github_checkout_v3`; source: I0844.2
- undated (R-TWG51): the frozen text quoted the undecodable-mode refusal as "no compatible fresh-checkout recovery
  snapshot"; the code at the cutover says "this intent key has no compatible managed-checkout recovery snapshot", which
  the rule now states; source: I0844.3
- undated (R-0FPGP, R-BP4V9, R-W4NAV): supervisor schema 26 converted each session row in one transaction by
  `SessionLaunch::from_pre_launch_kinds`: a row with a stored structured selection became an agent launch whose stored
  start and resume commands gained `{farhelm_args}` at the end, and every other row, or a structured one that would not
  make a valid agent launch, became legacy. The migration code still runs for upgrades from before schema 26; source:
  I0856.1

## The YOLO classification (schema 39)

- undated (R-78B0E, R-DC0AK, R-K205G, R-QYFNR): supervisor schema 39 began recording YOLO for agent launches with an
  omitted permission; source: I0499.5

## Direct agents' model and effort (schema 43)

- 2026-12-19 (R-ZRWZT, R-QHC43): the maintainer chose to keep mid-session choices for plain Restart even after a host
  reboot. Schema 43 added `sessions.direct_config_overrides` because the agent host and its checkpoint are gone after a
  reboot and copies of the launch must still get the original settings. The upgrade left existing rows at SQL `NULL`.
  Source is the `acp-restart-model-effort` plan, Q1–Q4.
- 2026-12-24 (R-ZRWZT, R-N0C8H): a reload can now move a row to a later launch, found after an older database was
  restored. The move clears a direct agent's saved model and effort, which the maintainer's choice of 2026-12-19 above
  keeps for a plain Restart, because the later launch's host may run with a pair the row never saw. A Restart that makes
  the same move, past a launch the start could not read (R-6EKEX), keeps the pair, since that launch's agent has already
  been stopped. It also clears the mark that a launch left no host. Both follow from the maintainer's decision that a
  start recognizes a newer running agent; source: triage outcome `restart-stops-hidden-working-agent-unasked.md`
  ("Recognize the newer running agent at startup"), plan `restored-backup-keeps-newer-work`.

## Launches known to have left no host (schema 44)

- 2026-12-22 (R-N0C8H, R-CF6Z6, R-1PMHJ): supervisor schema 44 added `sessions.failed_before_host`. Until then a direct
  agent's Error row with no address was read as a launch that failed before any host started. A launch whose host still
  ran could be recorded in the same shape, so after a restart its agent was listed as ended. The maintainer chose an
  explicit column over a narrower guess. Existing rows got 0. The app cannot delete a failed session whose run it can
  neither name nor tell ended, so a reload settles such a row by its launch record instead of leaving every refusal from
  before the upgrade undeletable. Source: the `direct-agent-failed-before-host-column` plan, from triage item
  `trailing-sentinel-error-misclassifies-retained-failure.md` (Q5).

## Session parent tracking removed

- 2026-12-23 (R-MD34X, R-J3J0B, R-PWQWX): the maintainer chose to remove session parent tracking. New creates write null
  where `session_launch_v1`, `named_session_launch_v1` and `github_checkout_v4` held a spawn's parent. A new tag would
  have refused every outstanding key, so only keys first used with `--parent` stop matching. Matching those too would
  have meant carrying the ignored value over the wire for good. Source: the `remove-session-parent-tracking` plan.
- 2026-12-23 (R-BPV4V, R-W79B6): supervisor schema 45 dropped `sessions.parent`, and the recorded parents of existing
  sessions with it. The planning page told the maintainer that they would be deleted. Source: the
  `remove-session-parent-tracking` plan.

## IDs in session notifications

- 2026-12-26 (R-1WTF6): supervisor schema 46 added separate fields for a dropped conversation's ID and the Podman
  container IDs a warning names. Earlier rows kept their text alone so Copy would never depend on parsing a message.
  Source: the TODO entry on copying the conversation ID and plan `delete-trash-and-bell-notices`.

## Model and effort for Restart

- 2026-12-27 (R-ZRWZT): Codex can acknowledge a turn without applying its requested settings. Restart keeps the last
  confirmed choice. The settings report supplies the ordering position even when the turn's acceptance arrives later, so
  replay cannot promote an older report over a newer one. Source: plan `direct-agent-codex`.
- 2026-12-27 (R-ZRWZT) A metadata-only read can confirm a switch even when Codex sends no settings update. Ordering that
  reply by its own output offset preserves the replay guard without changing schema 43. See plan
  `codex-model-confirm-and-notices`.

## The agent across launches

- 2027-01-01 (R-6F34G): schema 48 gives the session's current agent a separate ID. Restoring an older database and
  launch files can reuse a launch number while a host from after the backup still runs. Every existing session has its
  first agent, so NULL matches what its host already carries. Source: plan `tell-agents-apart`.

- 2027-01-01 (R-6F34G, R-D2PVJ, R-ZRWZT, R-N0C8H, R-9KS5Z, R-1WTF6) An in-place Replace can change the kind even though
  the session stays. The agent ID, choices and evidence about its host have to change together. The old conversation's
  ID goes in the same column as a dropped Claude conversation's, saved with the new launch so a crash can't separate
  them.

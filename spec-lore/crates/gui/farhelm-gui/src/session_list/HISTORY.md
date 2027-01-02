# History: crates/gui/farhelm-gui/src/session_list

Read before changing or removing a cited rule; nothing here is a current rule.

## Rows

- 2026-12-26 (R-5939G): The maintainer chose a second check on the host. Consent to close tabs alone doesn't cover work
  begun since the click. Skipping Stop confirmations permits ending that work but keeps the other checks.

- 2026-11-14 (R-WA74T): measured on the test Mac: with every row built, 200 rows idled at about 12% of a core, against
  about 2% for five; the list was virtualized after this; source: I0086.1

## Checkout trash

- 2026-11-15 (R-63DS4): decided by the other-dialogs area's coordinator and recorded in
  `crates/gui/farhelm-gui/src/trash.rs`: no recheck after any failed trash read; source: I0423.2
- 2026-11-15 (R-RN38S): decided and recorded at `TrashButton::deleted`: a trash delete the helm answers with a host
  timeout (504) is followed by no read; source: I0424.7

## Decisions

- 2027-01-02 (R-5939G, R-M29V6, R-WCVME, R-P529B) The session key alone no longer identifies the agent the user saw.
  This applies even to a Delete override and a marked session waiting its turn behind another host request.

- 2026-12-30 (R-08Z5Q, R-M29V6, R-WCVME): The landing monitor accepted the product council’s recommendation to wait for
  a fresh check rather than copy disputed settings. A late Rename could otherwise offer YOLO again after a switch to
  Guarded. A Guarded retry of plain Replace also copies launch settings. Source: the decision in
  `rename-keeps-session-warnings`.

- 2026-12-08 (R-EQYJ5, R-JPHQX): decided that a sandbox's or container's failed resume, stopped or failed-to-delete
  environment, undelivered credentials and failed tunnels are attention problem rows and its deletion a working Deleting
  row, as the code shows, settling the open question between P0300.1 (resume and tunnel failures only) and I0786.4 (the
  further conditions not classified yet); source: resolved on the maintainer's behalf 2026-12-08, at their request, as a
  question needing no product judgment
- 2026-12-08 (R-EQYJ5, R-JPHQX): the maintainer decided that "Credentials not delivered" is a problem row on an ordinary
  SSH host as well as a sandbox or container, amending the decision above, which listed it only among an environment
  host's own trouble; source: maintainer decision 2026-12-08, planning of ssh-host-credentials
- 2026-12-08 (R-936S3, R-M8TK3): decided that an update-reminder dismissal does not track the helm's build, since a helm
  on another build starts a new UI session anyway, settling the open question between P0303.2 (a helm build change ends
  it) and I0787.3 (no helm-build condition); source: resolved on the maintainer's behalf 2026-12-08, at their request,
  as a question needing no product judgment
- 2026-12-08 (R-63DS4, R-HHXP7): decided that a failed trash read does not end the rechecks of a removing host, which go
  on every few seconds until a listing reports completion, settling the open question between P0197.2 (rechecks until
  completion) and I0423.2 (a failed read pauses them); this reverses the 2026-11-15 coordinator decision above, and the
  code still pauses after a failed read; source: resolved on the maintainer's behalf 2026-12-08, at their request, as a
  question needing no product judgment
- 2026-12-08 (R-MM3BQ, R-Z7E2H): decided that the archive cue's row outline flying into the trash stays the intended
  cue, with the wiggle alone an unfinished step, settling the open question between P0198.1 (the outline flies, then the
  can wiggles) and I0424.15 (the flight not built yet); the code plays only the wiggle until an overlay above the
  sidebar exists, and no code change is asked for now; source: resolved on the maintainer's behalf 2026-12-08, at their
  request, as a question needing no product judgment
- 2026-12-08 (R-WA74T, R-FPE95, R-H5R6G): decided that the session list builds only the rows in view and a few beyond,
  with every row reachable by scrolling, so assistive technology and the test bridge see only those rows, settling the
  open question between P0285.1 (the client renders the whole list) and I0086.1, I0086.3 (virtualized rows); source:
  resolved on the maintainer's behalf 2026-12-08, at their request, as a question needing no product judgment
- 2026-12-13 (R-B7W3Y): the switch signal keeps its waiting gate; its earlier reason, that a switch to a row not reading
  as waiting would withdraw nothing, was wrong for a row that has not yet received a wait or blocked mark the helm
  already holds, and that window is now an accepted gap (for a quick switcher pick judged by the switcher's own listing,
  it runs from the switcher's read to the pick); rejected: dropping the gate so every switch sends; source: the
  maintainer's triage decision (`fix spec`) of 2026-12-12 on `trailing-switch-before-row-update-sends-no-attention.md`,
  carried out by the `notifications-and-activity-status` plan
- 2026-12-13 (R-EQYJ5, R-JPHQX): the maintainer decided that a required protocol-skew Update row takes precedence over
  "Credentials not delivered" and an unacknowledged setup or Update warning, amending the 2026-12-08 decision above that
  made undelivered credentials a problem row on any host; source: maintainer decision 2026-12-13, planning of
  host-provisioning-and-creds-ui
- 2026-12-19 (R-EQYJ5, R-JPHQX): the maintainer extended the Tunnels failed problem row to connected ordinary SSH hosts.
  A blocking connection phase still takes precedence. Source: `ssh-host-outbound-tunnels`, decision 6.
- 2026-12-22 (R-5939G): the maintainer accepted that an open bulk Stop, Delete, or Stop and suspend question follows a
  newer failed run, re-arming Confirm after one shown frame even when the error text is the same (R-G7ACS has the
  decision); source: triage outcome `trailing-bulk-modal-silently-switches-failed-run.md`, question 4, which said "bulk
  modals"; the `bulk-modal-failed-run-spec` plan names the three.
- 2026-12-24 (R-77RVK, R-Y84VP, R-Y8BEK, R-B2D43): a later listing settles Trash's notice for a delete that got no
  cleanup report. Before, only a later delete report naming the same checkouts did, or the host leaving the registry,
  and no Delete can name a checkout that is no longer listed, so the notice stayed until the app restarted. A dismiss
  button was rejected: the listing needs no press, and the helm settles its own trash notices that way. The maintainer
  accepted the known gap in R-77RVK, that the notice goes although the folder is still on disk when the lost answer said
  that the host left the folder in place and stopped tracking it; source: triage outcome
  `trash-delete-warning-never-clears.md` and the maintainer's planning answers of 2026-12-24 for the
  `trash-counts-and-warnings` plan.
- 2026-12-24 (R-3N7MJ): a read in progress no longer starts Trash's settle pause. Before, the start and the end of every
  read did, which covered whatever a read could move but kept every entry's Delete, on every host, off for part of each
  recheck of a host freeing space. What a read can move now starts the pause itself, and sizes and totals are drawn
  where they move nothing. The maintainer approved the rule's wording; source: triage outcome
  `trash-recheck-disables-buttons-and-moves-focus.md` and the maintainer's planning answers of 2026-12-24 for the
  `trash-counts-and-warnings` plan.

- 2026-12-26 (R-TJJMT, R-3N7MJ) The maintainer reversed immediate deletion from a Trash row in the triage outcome for
  `trash-row-delete-asks-nothing.md` (R-HVZFM). The settle pause still guards the initial press. The question now holds
  the checkout ID and host incarnation through confirmation so a refresh cannot change the target.

- 2026-12-26 (R-08Z5Q, R-5939G): The maintainer chose the same question for an interrupted session from the row and
  header. No process need remain for Delete to cost the user a chance to resume. Source:
  `interrupted-sessions-deleted-without-question.md` in #6855.

## Rule moves

- 2026-12-12 (R-RXT95, R-75PZX): R-RXT95 bound both the session list and the session pane; its pane half, which store
  and connection state decide what the pane mounts, moved to R-75PZX in the pane's INTERNALS, so a change to the pane is
  routed to it. It also gained whether the session is retired, which the pane already followed, and the parked set a
  directly integrated agent's submitted work keeps (R-CZFGC): mounted once terminals are allowed, kept behind the
  unavailable card, dropped by the recovery card (R-S4T8H); source: plan `queued-prompt-delivery`, PR 03's
  spec-compliance review

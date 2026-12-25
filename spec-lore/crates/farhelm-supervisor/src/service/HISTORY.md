# History: crates/farhelm-supervisor/src/service

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-19 (R-4FXJF): the maintainer confirmed that failed credential writes and removals should return the OS error
  so the helm can explain the failure. Refusals for invalid content still use fixed text to avoid echoing the
  credential.

- 2026-12-24 (R-4FXJF): the maintainer decided that removing a credential also removes the staged copies an interrupted
  write left for its slot ("Clean up copies on removal"). Source: triage outcome
  `interrupted-delivery-leaves-token-copy.md`. That a write clears them too is the choice of the plan
  `removed-credentials-stay-removed`, since a removal may never follow.

- 2026-12-24 (R-4FXJF): the maintainer decided that a new owner records the credential cleanup before it takes over, not
  after, so its description of a take-over changed. Source: triage outcome
  `take-over-credential-cleanup-lost-on-restart.md`.

- 2026-12-08 (R-B18YY): the maintainer accepted, as a known limitation with no code change, that an owed hint can stay
  owed behind terminal output on a saturated connection until the helm's 30-second backstop poll, so a host's session
  list can lag by up to about 30 seconds; preferred over queueing the owed hint in line with the output or the helm
  polling faster while hints are held; source: maintainer decision 2026-12-08
- 2026-12-10 (R-4FXJF): before protocol 96 was released, the supervisor began ordering managed credential file
  deliveries by the helm's order for each slot, answering one at or below the slot's order `CredentialFileBehind`, and
  answering `CredentialFileReplaced`, whatever its order, to one from a connection admitted before the newest helm
  connection that has delivered (a fence raised on use, never on admission, and never lowered). Until then it applied
  them in the order it read them, so a delivery the helm had abandoned, read late from an old connection or waiting for
  the lock behind a newer one, could undo the newer one; source: resolved on the maintainer's behalf by the plans
  landing monitor 2026-12-10 (a decision to revisit), ssh-host-credentials

## Protocol changes

- undated (R-FVFVW): protocol version 45 added the helm-only `StatFile`/`FileStat` and `BeginDownload`/`DownloadStarted`
  messages, with `DownloadAck`, `AbortDownload` and `DownloadEnded` for the streamed read; source: I0359.1
- undated (R-TC4QA, R-QRNR9): protocol version 54 added helm-only raw TCP relay channels for the Mac app's localhost
  tunnels; older peers cannot decode these tagged variants, so remote hosts required updating; source: I0311.2
- undated (R-B18YY): until protocol 95 a hint that met a full writer queue could be dropped, and the helm's backstop
  poll ran every three seconds; since 95 hints are owed rather than dropped; source: I0338.10

## The session list

- undated (R-0XJD7, R-F0JX5): protocols 8 through 13 paginated the session list by keyset cursor with a per-page byte
  budget. That contract and everything built on it (cursors bound to order and filter, drain-to-exhaustion with
  termination bounds, wire-order validation) was removed by decision, recorded with the product's session list rules:
  the fleet this product serves fits in one reply, and the paging machinery was the largest source of incidental
  complexity in the codebase. The whole list has been served since protocol 14; source: I0358.3
- 2026-12-21 (R-A6F63, R-MQYER): the maintainer confirmed that a job in an extra shell tab, even one the supervisor
  cannot verify, should no longer keep a sandbox awake. Listings stopped sampling shell children, removing the only
  listed value that could change without earning a hint. Opening and closing tabs still earn hints. Source: maintainer
  decision in the sandbox-idle-shells plan.

retired: R-A6F63

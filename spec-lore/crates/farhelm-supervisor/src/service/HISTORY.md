# History: crates/farhelm-supervisor/src/service

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-08 (R-B18YY): the maintainer accepted, as a known limitation with no code change, that an owed hint can stay
  owed behind terminal output on a saturated connection until the helm's 30-second backstop poll, so a host's session
  list can lag by up to about 30 seconds; preferred over queueing the owed hint in line with the output or the helm
  polling faster while hints are held; source: maintainer decision 2026-12-08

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

# Container hosts, deletion and interrupted builds

## What this was about

A container template could silently follow an SSH entry to another machine. Farhelm now disables the template when an
import strips that entry's identity because it matches this computer, or when a check finds another machine or account
at the saved address of an unused SSH container host without a recorded Farhelm identity. The template stays listed.
Pick a host again to use it.

Adopt now warns about disabled templates and cleared recent setups. Template summaries show the current host name or “on
an unavailable host”. Forget this host points to Host settings if Farhelm can verify a new address. Busy errors no
longer identify hosts by number.

## Things you should know

- On a changed machine or account the helm clears that host's recent container setups and last-used selection in the
  same durable transaction as disabling its templates. That includes a check refused because another entry already owns
  the destination. A read-only counter in live preferences tells an open launcher to discard cached choices even when
  another host was last used. It leaves a draft you've already filled in alone.
- As agreed, a recorded Farhelm identity takes precedence until Adopt. First contact can record one before the Podman
  check. With no previous machine and account there's nothing to compare. Changing the address or Tailscale setting
  yourself resets the comparison. Import keeps other hosts' templates, including hosts that never had a Farhelm
  identity.
- You accepted one exception to picking the host again. Saving an editor opened before disabling, or undoing a template
  deletion, can restore the old entry and make the template usable on the changed machine without another host
  selection. Template writes still take the last save, by design, without checking for intervening changes.
- Once the helm knows a container is marked for deletion, even a scheduled automatic start can't start it. Suspend and
  Resume also refuse for both containers and sandboxes, including after a failed deletion or restart. Retry and status
  checks still work. As agreed, an unread deletion mark can require a start to discover it. If whole-container Delete
  failed without a known mark, the ordinary one automatic start can still happen.
- A new container that exits immediately is discarded. The error gives the state and any Podman reason without
  suggesting Resume. A stopped container kept from an earlier attempt keeps its Resume advice.
- Recipes and the launcher distinguish interrupted builds, unfinished preparation and interrupted rebuilds. The helm now
  retains evidence between build stages. A usable previous image stays usable. Another attempt can be refused for up to
  15 minutes. Once the previous preparation is stale, an interrupted replacement during preparation looks like ordinary
  renewal, so you see the stale reason and cleanup note. A stop just after saving a renewal can look like an interrupted
  Rebuild. Both limits follow from the records available.

## Open questions and possible follow-ups

- Older interruptions between stages can lack a start record. Leftover images alone can also mean a failed Delete, so I
  didn't guess. The plan left out an interruption time because it needs another stored field. A separate issue is a helm
  stop during cleanup after a build error or before reserving a retry. The failure can be lost. Changing when failures
  are saved would require separate recovery and error handling.
- The plan expressly left two other errors saying “probe” when a Tensorlake host changes or disappears or a Tailscale
  setting changes. The latter still gives a host number. It also left the launcher's existing combined recipe and host
  label rendered as one piece of host text. The new template summaries keep names separate from app wording.
- The next docs refresh should cover disabled templates after import (fixing the address alone won't restore them),
  cleared setups after a host change, and the deletion exception to automatic starts in Settings, Manage hosts,
  Containerized sessions and What survives what. Code plans leave those pages to the docs flow.

## Pull requests

- [#6788](https://github.com/scode/farhelm/pull/6788/changes) protects templates and recent setups when a host changes.
- [#6795](https://github.com/scode/farhelm/pull/6795/changes) names hosts and explains Adopt.
- [#6798](https://github.com/scode/farhelm/pull/6798/changes) guards deletion and corrects launch advice.
- [#6808](https://github.com/scode/farhelm/pull/6808/changes) explains interrupted builds, Forget and busy refusals.

## Checks run, reused and skipped

Recorded Linux x86_64 boat runs used cargo nextest run --locked with library filters, four slots and no retries. No
runtime skips in the selected tests.

- At the final tree (5941f2c4, identical to 5ef0f411), 331 GUI tests passed for Adopt, unavailable sessions, host
  actions, recipe status and launcher labels (35880f0e-4b5c-4635-aae1-b4a3bc7ef831). All 150 helm tests selected for
  deletion, launch failures, busy hosts, Forget and image builds passed (82a9bd58-7240-46c9-849b-7e075ff36edc).
- Reused the unaffected parts of 7755f3cb's 233 helm and 929 GUI passes for import, host checks, template summaries and
  launcher history (12830c59-a77c-41b5-a665-a05c6d0f90ad and bc26cf39-5cbf-4927-9f2c-fa807739c5cc). Later changes
  affected stale image advice, copy, fixtures and specs. The stale image selection passed 98 tests at 6cf35520
  (3d0f0f25-1170-4a93-8d5e-4ed163619047). The old Forget reply still decoded at 51494b2d
  (87b3f251-3cdc-4247-b87f-85b7d909cb2b), with no subsequent decoder change.
- Full check-gui-goldens.py --update runs at 82c19d4c for Adopt (0f0556cc-8116-4b35-899b-aacc0602ca37) and 36a9b721 for
  Recipes (07447736-492a-4900-84b5-d4dcc70a272a). Inspected and published the changed light and dark pictures. Later
  copy changes don't appear in the Recipes fixture.
- Spec checks passed with 380 warnings, instruction checks with 15, plus changelog format, changed-file dprint, rustfmt,
  diff and test-delay checks. Full dprint flagged seven unchanged files. Full cargo fmt passed earlier, then repeats
  were interrupted. A combined build (1d6fafca-c21c-4352-be30-160d12856f33) and a later helm launch without a run ID
  also exited 143. I used successful separate runs for evidence.
- Skipped the full workspace and end-to-end suites. The affected decisions, races, older reply and rendered messages
  have focused coverage. This doesn't establish a live provider deployment.

## Review gate

One Opus High reviewer per PR. Fixes included duplicate-host handling, the scheduled start race tests and preserving
build evidence between stages. Independent scope reviews covered the duplicate case, live launcher history and the build
handoff. PRs 1 and 4 had independent spec delta reviews, PR3 had local corrections, and PR2 passed the code-only screen.
Four reviewers checked the full stack. A fresh delta review verified the preferences summary and launcher dependency
repairs at c54954b0. Antigravity Gemini 4 Neon High reviewed the stack once. I addressed eight wording findings and
verified the copy and fixtures locally against the rules, with the affected tests above. No new rules were routed by
those copy changes.

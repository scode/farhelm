## What this was about

A session sandbox can keep costing money after its last session exits. It has no avatar in the navigation rail, and a
failed connection tells you nothing about whether compute stopped. The gauge between the bell and Hosts counts
registered Tensorlake sandboxes that are running or might still be running. Click it to open Hosts at the first one
without changing the session filter.

## Things you should know

- The count includes standalone sandboxes and outstanding creates. Amber means the state is uncertain, deletion failed,
  or a connected sandbox reported no sessions. Hover for the breakdown. A failed registry refresh leaves the last known
  count in place. The gauge hides at zero. Podman, resources outside this helm and snapshot storage charges are outside
  its scope.
- When Tensorlake reports a suspension in progress, Hosts shows **Suspending…** without attributing it to Farhelm. A
  launch during that transition can fail. Wait for suspension to finish before launching there. If the sandbox returns
  to running, Farhelm can reconnect. An existing ownership refusal still needs explicit **Retry** to check again. **Take
  over** stays available.
- Session environments show their alias or a recipe label and short suffix in Hosts and sidebar attention. Long labels
  can truncate. Hover or open the menu for the full label. Details and deletion still identify the exact resource. Agent
  discovery keeps the alias or the full resource name. Editing a recipe won't change the size shown for a sandbox
  already allocated.
- Scripts matching the state from `farhelm agent hosts` must switch from `tensorlake-changing` to
  `environment-changing`. This was the approved spelling change. Discovery stays on schema 8.

## Open questions and possible follow-ups

Continue with the queued grouped lifecycle work. Plan idle auto-suspend next as one separate step. The count is useful
for finding leftovers, but it cannot authorize suspension. A disconnected or empty host can still have work, and a
grouped stop can be partway through. Settle the idle signals, delay and standalone coverage together, then recheck
activity at the helm and inhibit the timer during grouped stops. Keep creation consent and recipe redesign for the
following wave once those interactions have landed.

When another helm owns the supervisor and Retry confirms a fully suspended sandbox, Hosts can still offer Suspend behind
the ownership warning. This plan addresses the unconfirmed transition. Handling confirmed suspension there needs a
separate decision about how Resume should interact with ownership. I recommend keeping the ownership warning and hiding
Suspend once suspension is confirmed.

There is also a pre-existing discrepancy for failed deletes. The sidebar can say **Delete failed** and leave the
provider's reason in Hosts, though the spec says the sidebar gives the reason. I left that alone because deciding how
much provider detail belongs in the sidebar is separate from counting hosts. The Hosts guide omits the gauge. User
documentation waits for the dedicated docs refresh.

The change that aligns session actions across menus and headers
([#5814](https://github.com/scode/farhelm/pull/5814/changes)) landed after this stack branched. The landing review
should check the interaction with disabled session commands during suspension when it combines the two changes.

## PRs

- [#5813](https://github.com/scode/farhelm/pull/5813/changes) shares lifecycle and tunnel types and renames the changing
  phase.
- [#5815](https://github.com/scode/farhelm/pull/5815/changes) distinguishes possible charges from confirmed stops and
  removes duplicate host data.
- [#5816](https://github.com/scode/farhelm/pull/5816/changes) identifies session environments by recipe and tailors
  Settings to the host.
- [#5817](https://github.com/scode/farhelm/pull/5817/changes) adds the billing gauge and its provider policy.

## Checks run, reused and skipped

Recorded Linux runs with pinned `cargo nextest run`, four slots and no retries. Counts are per selection and overlap.

- Final stack at `21e09609` after wording changes. Hosts, lifecycle help, setup failures, attention and the gauge passed
  (554 tests, `40f0f8e4-2dd0-4997-ab22-e259edb6864a`). The full screenshot comparison passed again
  (`eacf2c1c-0f4a-4cd5-b356-488b8ade3b32`).
- Reused phase, tunnel and CLI compatibility at `234a619a` (198 passed, `79ad3762-0fc4-4501-88e3-3f2be4e54340`). The
  later edits kept the phase spelling and tunnel behavior.
- Desktop host-list decoding at `2b650d60` (8 passed, `80b27fba-775e-4a62-b1c4-c836d3823b1e`). The fixture and decoder
  stayed unchanged. Provider observations, lifecycle and ownership at `e6121e72` (247 passed,
  `f1e2574f-3cc1-445e-bb0f-19c71d8f5478`). Reused these for the unchanged decoder and connection decisions.
- Hosts, attention, aliases and text isolation at `5f160264` (518 passed, `10c49052-e532-40f3-891c-3e6b93fb83f1`).
- Rail, assets and attention at `f6dda344` (152 passed, `2e970126-7819-4ff9-bf3c-5ada309bfa56`). Inspected and updated
  three scenes in both themes. Full `check-gui-goldens.py` comparison passed (`02122c4c-78f7-4f3f-8845-c197cfd70504`).
- Retained the failed builds for a stale test import (`b98a728a-893a-4fa2-8f35-271722a7b45b`) and missing fixture
  timestamps (`5d2e000a-20b1-4b68-b488-87b135c1fb31`), plus two stale attention expectations
  (`d82ec708-f2a3-400c-9be1-fd5d47bc93c2`). Corrected the tests and reran the affected checks. The interrupted render
  (`4b3d8a93-c322-4dd0-97b9-c6f178550841`) finished on retry (`35eb66c8-02ba-4a1b-845f-733e5667d728`).
- Formatting, changelog, spec, instruction, test-delay and TODO checks passed. GUI lint demonstrations reported no
  problems. Skipped the full workspace and release suites because the risk was in host projections and GUI behavior.
  Simulated provider responses let the tests reproduce unanswered checks and suspension races without creating billable
  resources. Actual provider charges were outside the scope of validation.

## Review gate

Each PR passed a separate Opus 5.5 High review after fixes. The spec reviews for the first three PRs included
independent checks of the corrections to dependency declarations, ownership handling and label isolation. I verified the
remaining comment fixes locally. The fourth PR and the four-part whole-stack review led to local corrections to
summaries, comments and quoted UI text. No new rules entered scope.

Gemini 4 Neon High found five wording issues across the stack. I applied all five fixes. For example, the gauge now says
how many hosts may still be running, and failed launches no longer suggest resuming a sandbox that Farhelm may already
have removed.

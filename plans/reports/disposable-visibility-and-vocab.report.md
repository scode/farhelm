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

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained one product change besides queue bookkeeping:
the change that makes session actions agree across the row menus, the session header and the recovery cards
([#5814](https://github.com/scode/farhelm/pull/5814/changes)). It edits the same session list and session pane code as
this plan. The rebase applied without conflicts and left this plan's own changes exactly as delivered, so the landing
reviewed the two changes together on purpose.

The question the report left for the landing has an answer: while a sandbox is suspending, whether Farhelm asked for it
or the provider reports it, every session command on that host is unavailable in the combined code. Stop, Restart,
Replace and Suspend explain that the host is suspending (except when another helm owns the sandbox; see "Left over"),
and the Suspend confirmation dialogs refuse to send if a transition starts while they are open. Clone and Delete are
held too for as long as the suspension is under way, which is this plan's intended hold during a transition. Before this
plan, Clone and Delete stayed available during a suspension the provider reported, because it read as already suspended.

#### The landing's spec review

It ran in full on the rebased stack, because main gained a product change since the stack's base. The rules split into
four parts, each with its own reviewer, and those reviewers also checked what main gained against this plan. A separate
reviewer looked at the two changes for interactions that cause no text conflict. Nothing needed the maintainer, and no
rule was found violated. The review asked for three text fixes, which the landing made and verified itself (next
section) without another review.

#### Fixes the landing made

- **Attention list rule wording.** The plan's new wording called a sandbox's recipe label its "short name", which
  another hosts rule reserves for the alias, `Local` or the SSH hostname. The summary now says an unaliased session
  environment shows its Hosts label instead (in #5816).
- **The sidebar count's rule summary.** The plan's rewrite of the sandbox rule dropped the promise that the count has no
  controls of its own, which its detail and the maintainer's decision keep. The summary says so again (in #5817).
- **Rule citations in two comments.** Two new code comments restated when a changing host carries a request time or an
  observed time without citing the rule that sets it (R-43KJ4). They now cite it (in #5815).
- **Old wording in comments.** Eight comments and test docstrings still said "Deleting failed", while the app and the
  rules this plan edited say "Delete failed". They now match (in #5815).

All four changed only rule text or comments. The spec checker reported no errors and no new warnings on the touched
files, and the rules covering the fixed text were the same ones already reviewed, so they closed without another review.

#### Left over

- **A launcher test fails on main, and not because of this plan.** The test checks that the window keeps working while a
  launch is still in progress, including that Stop from another session's menu is sent
  (`launcher::pending_tests::the_window_keeps_working_while_a_create_is_out`). It has failed since the billing-safe Stop
  change ([#5797](https://github.com/scode/farhelm/pull/5797/changes)), which made Stop require the session's host to be
  in the host registry. This test's sessions run on a host its setup never registers, so Stop stays disabled. In real
  use a session's host is registered, so the problem is in the test's setup. The landing monitor found it here: the
  failure reproduces on main alone and on this stack before its rebase. It was missed when that change landed, because
  that landing reused its executor's test runs, which did not include this test. The landing monitor left it because it
  is a fix to another plan's test, outside what this plan changed. It is not filed anywhere else; ask for a follow-up to
  fix it. The likely fix is to register the session's host in that test's setup.
- **Misleading wait text when another helm owns a suspending sandbox.** This state is new with this plan. In it the
  disabled session controls say "Wait for the host to finish changing state", but waiting changes nothing: only Retry in
  Hosts checks again. The Suspend confirmation dialogs already say "Check its status in Hosts", and two reviewers
  suggested reusing that text. The landing monitor left it because the text lives in the session action code that #5814
  added, outside this plan's changes, and changing it alters visible text on several controls and wants a test of its
  own.

#### Checks

Checks run now, on the stack rebased onto the latest main. These passed on the final revision, after the landing's
fixes:

- `python3 -B scripts/spec-for check` (0 errors)
- `cargo fmt --all -- --check`
- `dprint check` on the 22 added or changed Markdown files
- `python3 releasing/check-changelog.py format`
- `python3 -B scripts/todo-picker.py check`
- `python3 scripts/check-agents-md.py` (no errors; its one warning is about an archived triage record this plan does not
  touch)
- `python -B scripts/check-test-sleeps.py` (no unexplained delays)
- `git diff --check` on the stack's changes

On the rebased stack before the landing's fixes, which changed only comments and rule text:

- On an arm64 Linux test machine,
  `cargo clippy -p farhelm-gui -p farhelm-helm -p farhelm-proto -p farhelm-desktop --all-targets -- -D warnings` passed
  (not run through the recorder). This is the first build of the combined code.
- On the same machine, the whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, ran 4,536
  tests: 4,535 passed and 1 failed (`99e887ca-6f8a-4c14-9a72-fe5379d54262`). The failure is the launcher test under
  "Left over". Running its module alone, it failed the same way on the combined code
  (`68aa46a5-2bc1-4a68-80e8-e2e0fd350dfc`), on main alone (`077781f6-87c2-4255-a6f7-51ef96b6830b`) and on this stack
  before its rebase (`36cf7fe8-dba3-4a59-9435-c1622ce1daba`).
- On the landing machine, the full Linux GUI screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed
  (`7af9eb92-ade4-4525-8a98-2cf88853fc24`). Both this plan and #5814 updated screenshots without the other's changes, so
  this was the first comparison of the combined rendering.

After the merge, the landing confirmed that main matches the tested tree outside the plan queue's own files.

Reused: the executor's helm, protocol and command-line runs listed in the report above. They still apply, because main
gained no code in those crates and the rebase left them unchanged.

Skipped: wider suites, since main's new change and this plan meet only in the desktop app, which the full library suite
covered; and on-demand CI, which landing does not require.

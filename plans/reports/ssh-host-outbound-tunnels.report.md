### What this was about

An agent on an ordinary SSH host couldn't use a service reachable only from your computer, such as a local API proxy.
Only environments could forward a port this way. You can now map a remote port to a host and port under **Host settings
→ Tunnels**. Hosts shows the mappings and whether they work. A failed tunnel also shows up in the attention list.

### Things you should know

- **Anyone on the SSH host can use the forwarded ports while connected.** That includes other accounts on a shared
  machine. Farhelm warns before you set up the list. Containers on that host keep their own recipe settings.
- As requested, changing the list reconnects the supervisor through the existing SSH connection where possible. Running
  sessions survive. Saving an unchanged list leaves existing streams alone. Editing offline doesn't wake the host. If
  the connection repeatedly lacks the required timeout, the host stays usable with a visible tunnel failure and no ports
  claimed.
- Adopting a replacement installation clears the mappings. An edit started against the old identity can't authorize the
  replacement. Before first contact a saved list applies to the first accepted identity. If an imported SSH entry claims
  this machine's own identity, Farhelm drops that identity but keeps the imported mappings. A duplicate can't activate
  them. The first installation accepted for that entry gets the grant.
- Export leaves SSH host tunnels out unless you opt in separately from credentials. Import rejects invalid mappings and
  tells you how many tunnels and hosts the file includes. A file without tunnels clears existing SSH host mappings. A
  file with them gives those hosts access to services reachable from the new machine once connected.

### Open questions and possible follow-ups

No product decision is pending. The host management guide still says only two sections need Save. The next docs refresh
should include Tunnels, explain that adoption clears the list and distinguish these grants from consent to open
localhost links from remote sessions.

**Landing handoff.** Preserve both database upgrades. Main's change to refresh Claude endpoints without tokens and this
stack both chose the same migration number. Run migration and import tests after resolving that overlap. Please record
the outcome in the Landing section.

### PRs

- [#5775](https://github.com/scode/farhelm/pull/5775/changes) saves the list per installation and handles configuration
  transfers.
- [#5778](https://github.com/scode/farhelm/pull/5778/changes) connects the tunnels and retires obsolete permissions.
- [#5782](https://github.com/scode/farhelm/pull/5782/changes) adds the editor, health indicators and export and import
  disclosures. The screenshot refresh also picks up five scenes still showing the sign-in message from before
  [#5735](https://github.com/scode/farhelm/pull/5735/changes).

### Checks run, reused and skipped

- Recorded Linux `cargo nextest run` with four slots and no retries passed 725 tests on `88ba9f05` (run
  `3234a652-fe58-487c-b6a9-e791a2962882`). This covered protocol, migrations, bundles, API, client transfers, host
  connections and the TCP relay suite including real local SSH. Reused for runtime behavior because later changes there
  only revised messages.
- Recorded GUI nextest passed 1,311 host, settings, session list and rendering tests on `59f4afb9` (run
  `e330ba08-d766-4a7d-8efe-fbaedcc5ed39`). Reused the unaffected cases. After the validation message and footer fixes
  all 93 host settings and transfer tests passed on `f9974caf` (run `7728d956-0d48-43a4-b737-bba8c73acefd`), showing
  that clicking where Discard will appear cannot erase an edit before the button becomes visible.
- After wording changes, 277 selected protocol, bundle, tunnel, recipe, host settings and transfer tests passed on
  `9e367157` (run `9c7d308e-522b-4867-8a53-168e34ca99c4`). Only screenshot references changed afterward.
- Inspected changed light and dark scenes after a full screenshot update. The final full `check-gui-goldens.py`
  comparison passed on `3e0b4cb4` (run `b0ceaa34-16fa-445c-843c-e57a5bb9f3bf`). All 47
  `python3 -B scripts/test-gui-screenshot-batch.py` checks passed after registering three new scenes. The initial
  catalog check caught those missing entries. This script runs without a recorder.
- Earlier recorded `cargo nextest run` attempts are excluded. A concurrent rebuild appears to have removed executables
  during `b623d6ad-c815-48f3-9a42-782a2177e9fb`. Six UI tests missed the field or clicked below the fold in
  `b9eb6af2-c17b-4b21-bab0-f8a539a1ed5d`. All six passed in `5fcbecc3-a650-4620-b276-8613ffbd6780` after correcting
  those targets.
- Termination signals interrupted GUI nextest runs `6606a1b1-42bf-41f4-a996-b0e48a6a2ba9`,
  `8da60b92-700a-48c4-b90d-1a25df9b405f` and `6bbc9727-539e-437a-8276-2253bbe190f1`, and `check-gui-goldens.py`
  comparisons `ee1d28c7-4503-4f68-a817-4ad181e6220d` and `10cb8a10-5c81-4cb7-8415-dcae12864d43`. Cause unknown. No
  interrupted run counted as a pass.
- Diff checks, dprint, rustfmt, changelog format, test-sleep checks, instruction checks and spec checks passed with
  repository warnings. Skipped unrelated workspace suites and on-demand CI because targeted tests exercise the changed
  paths.

### Review outcome

Opus 5.5 high reviewed each PR. The per-PR spec reviews and follow-up reviews covered all three changes. I corrected one
summary locally to match the existing rule for save errors. Four independent whole-stack reviews were clean at
`f2f521ee`. Gemini 4 Neon at high effort identified 11 wording issues across the stack. I addressed all 11 and verified
the final text, assertions and screenshots locally. No behavior or rule changed after the whole-stack review.

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained these code changes:

- the Muse model catalog update (#5776);
- the placeholder token for Claude Code API endpoints without a token (#5777);
- the Settings waiting-alert wording and search (#5779);
- the Antigravity live agent tests (#5780, #5781).

It also gained three documentation and TODO changes (#5783, #5784, #5786).

Three of them interacted with this plan:

- **The tokenless-endpoint change (#5777) also added a database upgrade, numbered the same as this plan's.** The landing
  put this plan's upgrade after main's. An upgraded helm first runs main's one-time cleanup of Claude endpoints without
  a token, then gives every ordinary SSH host an empty tunnel list. Both upgrades apply whichever earlier version the
  database is on, and the migration and import tests passed on the result (run 6e0aa1f1, below). After the cleanup, each
  SSH host gets the placeholder token on its next connection, before its tunnels are set up. Nothing else in the two
  changes touches the same state.
- **The waiting-alert change (#5779) rebuilt how Settings search matches extra search terms.** The new **Include SSH
  host outbound tunnels** export option is found by its label and help text and needs none of those terms, so it works
  the same. Both changes had also added the same entries to the Settings search spec's list of modules it depends on,
  and the landing kept main's version.
- **The TODO change (#5783) added an entry to refresh the five SSH sign-in scenes (ten images, light and dark).** This
  plan's settings PR had already refreshed them, so the landing removed the entry.

The landing monitor and an independent reviewer each read every change against this plan and found no other interaction.
Main's Antigravity test additions and this plan's tunnel tests use the shared test setup without affecting each other.

#### The landing's spec review

It ran, because main had gained code changes since the stack's base. A fresh review of the rebased stack also checked
what main gained. It was split in four by topic and came back with two small fixes:

- The security spec's summary line for configuration export no longer said that saved secrets (such as the ntfy topic
  and token, or the Tensorlake API key) stay out of an export unless you opt in. Its detail and the approved planned
  text both say so. The landing restored that in the summary line.
- One of the plan's records of a maintainer approval (the connection watchdog for SSH hosts with tunnels) had been filed
  in the environment code's history under retired designs. The landing moved it under decisions.

Both were corrected locally. Every rule change the plan makes, including those to the security, destructive-action and
product-wide rules, matches an approval in the plan's decisions. The reviewers agreed that ordinary SSH hosts now get
the same messages to the supervisor that environment hosts already used, with no protocol version change. They also
noted that once an SSH host has tunnels saved, connecting to it while it runs Farhelm older than v0.37.1 fails with an
error rather than showing that it needs an update. Setup still finds such a host and can update it. The plan's decisions
accept this, and such versions are already older than the oldest one the app updates from.

Notes the review left unchanged, none of which changes what the plan promises:

- The public docs pages for security, Settings and managing hosts do not describe SSH host tunnels or the new export
  option yet, which the report already notes. They are left for the next docs refresh.
- One reviewer suggested also checking the host-storage code against the rule that supervisors never listen on the local
  host, since that code decides which hosts can have tunnels. The rest of the review found that code is already checked
  against the hosts rule making the same promise, so the landing left it. No follow-up is needed.
- One reviewer noted that the architecture rule listing what may reach beyond a supervisor's own host does not name
  outbound tunnels in its detail, though its summary covers them. That gap predates this plan. A one-line wording
  follow-up would close it, but the rule is one a landing does not edit.

#### Fixes the landing made

- **Database upgrade order.** It moved this plan's upgrade after the one main added, in both the upgrade path and the
  setup of a new database, plus their test.
- **Spec dependency list.** It kept main's version of the Settings search list, as above.
- **TODO entry.** It removed the "Refresh the ten out-of-date SSH sign-in desktop golden images" TODO entry, as above.
  The screenshot comparisons below pass on those images.
- **The two spec review fixes above.**
- **Test references.** It added existing tests to the lists of tests that check five rules this plan changed, covering
  four behaviors: SSH host tunnels following the live connection (two rules), only ordinary SSH hosts taking tunnels,
  tunnels travelling in an export only when you opt in, and an invalid tunnel list refusing the whole import. The same
  live-connection test was left off the security rule that forwarded ports close when the helm stops or disconnects,
  because it would push that spec file over its size budget. Nothing needs to follow from that: the rule stays checked
  by review.

The executor's report asked for migration and import tests after the overlap in upgrade numbers was resolved. Both
upgrades are kept, and those tests passed (below).

#### Checks

Checks run now, on the stack rebased onto the latest main, which is the tree that landed. These all passed:

- `python3 -B scripts/spec-for check` (0 errors)
- `cargo fmt -- --check` for every touched crate
- `dprint check` on the changed Markdown
- `python3 releasing/check-changelog.py format`
- `python3 -B scripts/todo-picker.py check`
- `python3 scripts/check-agents-md.py`
- `python -B scripts/check-test-sleeps.py` (no unexplained delays)
- `python3 -B scripts/test-gui-screenshot-batch.py` (47 passed)
- `git diff --check` on the stack's changes

After the merges, the landing confirmed that main matches the tested tree apart from the plan queue's own files and the
review-feedback entries a trailing review recorded meanwhile (#5787).

These ran on an arm64 Linux test machine before the landing's last fixes, which changed only spec text and TODO.md. Both
passed:

- `cargo clippy --all-targets -- -D warnings` for every touched crate (the protocol, helm, helm client, supervisor,
  common, desktop, farhelm and GUI crates).
- The recorder run of
  `cargo nextest run --lib -E 'package(farhelm-helm) | package(farhelm-proto) | package(farhelm-helm-client) | (package(farhelm-gui) & (test(/^settings::/) | test(/host/)))'`
  (run 6e0aa1f1-bdd1-4974-8d01-8a5524890811, 3,767 passed). It covered the whole helm library, including both new schema
  steps, the migration and configuration-bundle import tests and credential delivery to SSH hosts. It also covered the
  protocol and helm client libraries and the GUI's Settings and host tests, including Settings search. The skipped tests
  are the other GUI tests and two ignored real-macOS provisioning tests.

Run locally (screenshots compare on this machine only): the recorder run of
`python3 scripts/check-gui-goldens.py --scene 'settings*' --scene 'host-settings*' --scene 'hosts-panel*' --scene 'ssh-sign-in*'`
(run ca5fa31f-8b22-4e72-9318-4ce40c97c1da) passed. It compared every Settings scene, including main's new waiting-alert
ones and this plan's export and import ones, the host settings and hosts panel scenes, and the ten SSH sign-in images.

Reused: the executor's recorded run that included the tunnel relay suite with real local SSH
(3234a652-fe58-487c-b6a9-e791a2962882) and its full screenshot comparison (b0ceaa34-16fa-445c-843c-e57a5bb9f3bf).
Nothing main gained touches the tunnel relay. Its only supervisor and end-to-end harness changes are test-only additions
for the Antigravity tests, which the tunnel tests do not use. No screenshot scene is changed by both main and this plan.

Skipped: the rest of the end-to-end suite and the tests of the supervisor, common, desktop and farhelm crates. This plan
changes only comments and a test fixture there, the landing's fixes touched none of them, main's only changes there are
the test-only Antigravity additions above, and clippy compiled every test target. Also skipped: on-demand CI.

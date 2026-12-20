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

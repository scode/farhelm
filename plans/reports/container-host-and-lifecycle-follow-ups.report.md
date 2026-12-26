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

### Landing

#### What else landed

Five plans landed together in this round, this one first. The others are:

- `config-transfer-follow-ups` (#6780, #6793 and #6804)
- `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806)
- `template-validation-and-stacking` (#6801, #6807 and #6810)
- `atomic-template-rename` (#6805 and #6809)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `keep-typed-messages` (#6763, #6766, #6769, #6770, #6771 and #6773), the move of many review findings into the user
  experience effort (#6796), and a note about an unreliable test (#6799).
- `host-setup-update-and-uninstall-follow-ups` (#6778, #6779, #6789, #6790, #6791 and #6792),
  `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).

The rename plan of this round adds one way around the disabling of a template, described under "What changed in the
report". The import plan of this round changes when an import is refused, and the two sets of rules are joined.
Everything main gained about hosts fits: a check whose answer can't be read because of a host's startup files never
counts as another machine, so it disables nothing.

#### The landing's review

Five reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the five plans against each other and against what main gained. They found no bug, nothing that
breaks a rule and nothing that needs a decision from you.

The landing changed no code of this plan. It did four small things:

- Two review findings that this plan closes, and four that it narrows or corrects, had moved into the user experience
  effort. They are removed or edited there (#6795 and #6808). In TODO.md only this plan's own entries are gone.
- One of those four quoted an old error message, and now quotes the new one (#6808).
- The rule on shared preferences now also names the test that covers clearing the recent setups (#6788).
- A list of imports in a test file had a conflict, and keeps both sides (#6808).

Three fresh reviewers then checked the fixes of all five plans together. Two found nothing to fix. The third found one
sentence of a rule that no longer matched its details, in the file transfer plan. It was corrected after that, and
nobody reviewed that last correction.

#### What changed in the report

- The exception you accepted has a third way in. The report says that saving an editor opened before the disabling, or
  undoing a deletion, can bring a template's old host back. Renaming a template in such an editor can too, now that the
  rename plan has landed. The rule says so.
- The report says that template writes take the last save without a check. A rename in the app is now the exception: it
  is refused if the old name is gone or another template has the new one.
- The report names two errors that still say "probe". There is a third, when you add an SSH host again with
  **Tailscale** on although its entry in Hosts has it off, or the other way around. It was there before.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- An interrupted build from before this version can lack the record that tells Farhelm about it, and a failure is lost
  if Farhelm stops while it cleans up after a failed build or just before it tries again. The executor didn't want to
  guess at the first, and the second needs its own way of saving failures. The recipe also doesn't say when a build was
  interrupted. The plan left that out because it needs another stored field. Nothing tracks these three.
- The errors that say "probe" are outside the plan. The effort's note on internal words in host errors tracks the one
  for a Tensorlake host. One of the two about Tailscale also shows a host number, which the effort's note on numbered
  hosts tracks. Nothing tracks the word "probe" in those two.
- The launcher still treats a whole label such as "web container on buildbox" as text from a host, although only the
  names in it are. Template summaries now keep the names apart from Farhelm's own words. It was so before, and the plan
  said to leave it. Nothing tracks it.
- The docs pages on Settings, hosts and containers need the changes the report lists. The next docs refresh works from
  the release notes, which have them.

The reviewers noticed one more thing that I left alone. If Farhelm stops while a launch is building again a recipe image
that had been deleted from the host, the recipe can say "Rebuild interrupted. New sessions use the previous image"
although that image is gone. The next launch builds it again correctly. Farhelm keeps no record that tells the two cases
apart. Nothing tracks it.

#### Checks

Checks run now, on the five plans of this round together. What lands is the content of commit 894dab9f. Merging gives
the commits new ids. Some of the large runs are from commits a little before it:

- ce57921b is the version the reviewers read. After it, the landing changed when **Export configuration…** clears an
  earlier result, with a new test, restored one comment in the code, and changed rules, a review finding and a list of
  tests.
- bad55d0a has all of that. After it, only the summary of the rule on downloads changed.

On the test worker (Linux on arm64):

- On bad55d0a: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6472 passed, 19 are
  ignored by design (run 332b00fd-6b63-436e-9c5e-344cc0eb43d5).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. Both had also passed on
  ce57921b, with 6471 tests (run 49d8d118-7256-4700-9673-928c25fe63b6).
- On ce57921b: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  239b24f9-71aa-4659-92ac-4122a92894c6). Every step of the second passed (run 7fc93a52-f223-4764-9d0a-ada3dc614548).
  Neither exports a configuration, so the later change doesn't affect them.

On two rented cloud machines (Linux on x86_64):

- On 894dab9f: all tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7928 passed,
  180 are ignored by design (run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that passed checked nothing,
  because it needs zsh and the machine had none. Two earlier attempts ended before any test started. One ran out of
  memory while compiling, and the other had a wrong option.
- On 894dab9f: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  a5fb3598-3590-4fa1-bce2-5a0c350b9dc8). They had also matched on ce57921b (run 5657fe06-489f-4cfd-8f4b-bbd7b169edc8).
- The tests of the export and import page, `cargo nextest run --locked -p farhelm-gui --lib` with a filter, while the
  landing fixed it: 67 passed with the fix (run 7f73a549-6a65-44d0-882b-0164fe7870fd), and the new test failed without
  it, as it should (runs 2996207b-afba-4dd7-901a-1b74d0d46cc1 and e174b114-296b-4b8f-94e6-a372500ce768). In an earlier
  run with the fix, the new test failed because the test itself scrolled too far (run
  c2e28f8d-976e-435e-9d7b-d653741e9993).

On the development machine:

- On 894dab9f, `python3 -B scripts/spec-for check` passed (0 errors).
- On bad55d0a, these passed: `python3 -B scripts/spec-for check` at each of the round's 16 commits,
  `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
  f7ffd507-dc0b-4bcc-86cb-8d4c902fc162), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
  formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Skipped:

- A Mac, a real network drive and a real remote container host. The tests use stand-ins for all of them.
- The project's own on-demand CI. Landing does not require it.

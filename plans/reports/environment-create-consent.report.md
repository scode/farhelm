# Confirm billed sandbox work

## What this was about

A snapshot can expire between opening the launcher and creating the sandbox. The setup steps could omit a temporary
sandbox that Tensorlake would end up billing for. The question now explains what Farhelm might need to do and the
resources each temporary sandbox may use. Add host and Copy plan disclose a possible build as well. Launching a session
still can't start a missing build.

## Things you should know

- As agreed, the limit is on resources. If you accept 40 GB, a snapshot growing from 20 to 30 GB can still be prepared.
  A 50 GB source cannot. There's no time or dollar cap. Farhelm checks the actual source even after waiting for another
  build.
- The launcher keeps your draft when the recipe, destination, ownership, work or size no longer matches the answer. The
  next press asks again even if a refresh has since enabled skipping. A failed refresh can't grant permission from an
  old offer.
- Add host and setup retries keep the recipe and target from the one-use offer, even across catalog edits. Farhelm
  checks that the work is still possible and that any skip is still allowed. Recipe deletion waits for registration
  before checking for users, so cleanup can't race the new host.
- Agent launches still require a separate Allow. A known oversized snapshot now stops the request before the approval
  dialog. Podman remains experimental and unbilled.

## Open questions and possible follow-ups

Finish the queued Wave 2 creation, launcher build and recipe maintenance plans first. Readiness by recipe and place
works for showing estimated work. The launcher still needs account information when there are no recipes, and readiness
alone can't say what the user approved or which agents are installed on a custom image.

I recommend planning Wave 3 alone after that, separating launcher setup links and template saving from placement cleanup
in templates and the CLI. Leave Settings and the wizard until those entry points settle. Agent selection needs a
separate decision about how to detect custom software and whether Farhelm should install a missing agent, with what
trust and credentials. This increment had no authority to install software on demand or change those flows. Nothing here
suggests abandoning the per-place model.

## PRs

- [#5892](https://github.com/scode/farhelm/pull/5892/changes) binds sandbox creation to the work the user approved.

## Checks run, reused and skipped

The recorded child commands were `python3 scripts/check-gui-goldens.py --update` for the pictures and
`cargo nextest run -p farhelm-proto -p farhelm-helm -p farhelm-gui -p farhelm-helm-client --lib -E '<filter>'` with
these filters by run ID prefix.

- 6096ee9c —
  `package(farhelm-proto) | test(tensorlake) | test(sandbox) | test(environment) | test(recipe) | test(provisioning::) | test(launcher::) | test(host_add) | test(hosts::setup) | test(approval) | test(creation) | test(http_contract_tests) | test(confirmed) | test(place_)`
- b1be8025 — `test(agent_requests::) | test(hosts::add::)`
- 75015b41 —
  `test(environment::recipes::) | test(tensorlake_add::) | test(sandbox_view_tests::) | test(hosts::add::) | test(hosts::setup) | test(creation_proposals) | test(environment_ui::)`
- 60b1d3c0 — `test(sandbox_view_tests::) | test(tensorlake_add::) | test(hosts::setup) | test(environment_ui::)`
- 4a83feca —
  `test(environment::recipes::) | test(tensorlake_add::) | test(sandbox_view_tests::) | test(hosts::add::) | test(hosts::setup) | test(creation_proposals) | test(environment_ui::) | test(agent_requests::) | test(environment::build::)`
- 66287367 and 0a36c5d9 —
  `test(environment::recipes::) | test(tensorlake_add::) | test(sandbox_view_tests::) | test(hosts::add::) | test(hosts::setup) | test(creation_proposals) | test(environment_ui::) | test(agent_requests::) | test(environment::build::) | test(hosts::environment_tests) | test(sandbox) | test(sessions_tests)`

- Recorded filtered cargo nextest runs on the protocol, helm, client and GUI libraries, four slots and no retries. On
  the initial change, 2,526 passed (6096ee9c-63dd-4251-898e-c165e2769603) and 211 passed in an overlapping agent and Add
  host selection (b1be8025-6af0-4a38-b1b7-9527992fe168). Reused those results from the code in 8e210675 for unchanged
  paths. Subsequent targeted runs covered the registration race and launcher refresh (160 passed,
  75015b41-5899-4f30-8d08-db1098b3bc63), loading and read errors (96 passed, 60b1d3c0-dce4-432c-b886-bdee257d7a2c), and
  the approval and retry fixes (330 passed, 4a83feca-33a1-40f7-871b-1bc56df3c7f9). Counts overlap.
- The final wording run was interrupted by a signal after 110 cases (66287367-d0b8-4566-a410-55ab46e49859, cause
  unknown). The same selection completed with 421 passes (0a36c5d9-e2ef-469e-beb4-f6796894e3a9).
- Full GUI golden updates passed at each disclosure revision (cc3a8b7e-095d-47cd-a118-ce5b8b368706,
  70942e45-837f-457d-8e5c-c454248d1f5a, f522235b-78a8-4cb7-9b31-d7e1519e5cad). Inspected and published the two changed
  Add host pictures in light and dark.
- Rust formatting, all-target Clippy with warnings denied, whitespace, dprint, test delay, instructions, spec, TODO and
  changelog checks passed. The spec checker reported 374 warnings and the instructions checker one existing archive
  warning. No new citation warning in the wording changes.
- Used fake providers to exercise billing decisions without spending money. Skipped the full workspace battery and
  installation gates because the change is confined to creation, approval and their displays.

## Review outcome

Opus 5.5 found a gap in deletion race coverage and misleading retry guidance. Both were fixed. The three-part spec
review found that an agent could ask about a known oversized snapshot and a refused answer could let a refreshed skip
bypass the next question. Fixed both and verified by independent delta review across all three parts at f4de551f. Neon
High's twelve wording findings were addressed, including clearer charges, ownership and remedies. Verified the wording
and matching fixtures locally at 8a2a9bf3 with no new spec routing.

### Landing

#### What else landed

This plan was the only one in its round. Since it branched, main gained one code change: the current Claude models and
the launcher search that finds them (#5886). It also gained design documents for direct agent sessions and queue
bookkeeping. The model change can alter which agent or model a launcher draft uses, but not where the session runs or
what the user has approved, and every launch still passes through the same sandbox question. The rebase applied without
conflicts and left the plan's changes as delivered.

#### The landing's reviews

The spec review ran again on the rebased change, in three parts, because main had gained code. All three parts were
clean. A separate review looked for any way a billed sandbox could start without one of the three permitted approvals:
the user's answer, a skip that is still allowed at that moment, or an agent request the user allowed. It found none, and
neither did the landing monitor's own reading.

#### Fixes the landing made

Two code comments the plan had made outdated: what the registration lock covers, and where an agent launch's approval is
checked. Nothing that runs changed. The landing monitor closed these locally, without another review.

#### Left for later

- Two launches that need the same snapshot prepared share one preparation, and it uses the disk limit of whichever
  launch started it. Say the first was approved at 20 GB, and then the recipe was raised to 40 GB and rebuilt before
  that preparation began. A second launch, approved at 40 GB, joins it and is refused with "above the 20 GB limit"
  although its own limit is enough. Trying again works, and nothing is started or billed beyond what was approved. The
  landing monitor left it because the fix changes how shared preparations retry, which is more than a landing should
  improvise, and the timing needed is narrow. It recommends a follow-up only if this is seen in practice.
- If the Tensorlake API key is removed while the launcher is open, the launcher can say "Recipe setup details are
  unavailable. Check the recipe in Settings and try again." That points at the recipe rather than the missing key. This
  plan added that message. It still refuses safely. The landing monitor left it because new wording in the app needs its
  own text review.

#### Checks

Checks run now, on the plan rebased onto the latest main, at f9f63730. The code that landed, 3b05da5c, differs from it
only in the two comments described above, so these results still apply.

- On x86-64 Linux cloud sandboxes:
  - `cargo clippy --locked --workspace --all-targets -- -D warnings` and
    `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
  - `cargo build --locked -p farhelm --bin farhelm` passed first. The helm's real SSH provisioning test installs that
    binary, and a library-only run does not rebuild it.
  - The whole protocol, helm and helm client library suites,
    `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-helm-client --lib`: 2811 passed and 3 were
    skipped (run f7c10fa7-4a4e-4081-9f8e-170cc5a02199).
  - The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4711 passed and 4 were
    skipped (run 3bf11cd7-25fa-46b6-9121-9380e477f5ab).
  - The end-to-end tests that create containers, hosts and structured sessions,
    `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/) | test(/^host_creates::/) | test(/^structured_launches::/)'`,
    passed all 49, including the one that uses real Podman (run 642765f7-2def-49b4-a76d-a29a7ab490f0).

  The library suites were run whole because the executor's broad selections came before its later fixes, and main had
  changed the launcher since. The 7 skipped tests are ignored by design: three run or support the screenshot comparison,
  which ran separately below, two write fixtures or images, and two need a dedicated Mac. No run printed a runtime skip
  notice.
- On the landing machine:
  - The full screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed (run
    03054551-c02a-41d5-b405-631caf8b20dd). It was run because the plan changed pictures and main changed the launcher.
  - `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and `dprint check` on the
    changed Markdown files passed.
  - `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter (319 delays, none
    without a reason) and `python3 -B scripts/spec-for check` (no errors, the same 374 warnings) passed again at
    3b05da5c.

Reused: none of the executor's runs, which are listed in its report above. The landing's own results from f9f63730 carry
over to 3b05da5c because only comments changed.

Skipped:

- The rest of the workspace and end-to-end battery. The clippy build compiles every target, and the suites above cover
  every module the plan changed.
- Creating real Tensorlake sandboxes, which costs money. The tests use fake providers for billing decisions, as the
  executor's did.
- On-demand CI. Landing does not require it.

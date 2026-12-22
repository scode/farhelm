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

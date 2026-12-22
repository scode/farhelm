# Add host and New sandbox

## What this was about

Add host and New sandbox described the same paid setup work differently. Add host could also generate an SSH key before
confirmation without telling you. Both questions now show the recipe, resources, possible billed work, pricing, idle
limits and deletion responsibility. Continue and Re-run warn about key generation even if confirmation is skipped.
Canceling later can leave a new key that still needs registration.

## Things you should know

- Add host can build a missing snapshot. It keeps the numbered steps and Copy plan, starts on Create and offers Back. A
  setup retry uses the saved ownership and has no Back. New sandbox still needs a built recipe and starts on Cancel. At
  small sizes, Enter or Space on a fully scrolled-away answer reveals it first. Press again to answer.
- While connected, the default idle limit is 30 minutes, adjustable or off in Settings → Hosts. Without a Farhelm
  connection, standalone sandboxes on Usage Credits have 24 hours and session sandboxes have 30 minutes. Tensorlake
  still charges for snapshot storage while suspended.
- Both appear in Hosts. Only the standalone host appears in the navigation rail. Delete it in Hosts. Deleting the last
  session deletes a session sandbox and its contents. If recovery leaves a sandbox without sessions, delete it in Hosts.
- The existing unreleased creation consent fragment covers these changes. No separate release entry was requested.

## Open questions and possible follow-ups

A recipe can be ready at one destination and unbuilt at another. Sharing the proposed work proved useful while keeping
build permission and cleanup specific to each action. Keep the explicit Build action in the separate launcher plan.
Readiness still cannot tell us which agents are installed in a custom image or whether to install a missing agent. That
decision needs installation and trust policy outside this plan.

Once launcher builds, recipe maintenance and agent availability are settled, plan Wave 3 alone in separate launcher and
template placement steps. Test the route from the launcher to key registration before planning the Settings wizard. A
successful setup probe can leave the key unregistered, so the wizard still needs a way to explain and recover from that
state.

## PRs

- [#5899 — Explain sandbox costs and cleanup before creation](https://github.com/scode/farhelm/pull/5899/changes)

## Checks run, reused and skipped

- Recorded Linux nextest runs used four slots and zero retries. Reused
  `cargo nextest run -p farhelm-gui -p farhelm-helm --lib` with host, launcher, focus, creation and preparation filters
  at `cd90e1c9` (run `f54ca4e8-68ce-4d4d-995b-9e2ecd5d2c59`, 1,306 passed). Only strings, matching assertions and
  screenshot references changed afterward. Enter and Space both reproduced a hidden submission against a fake helm
  before the fix (`44ecb2d2-158b-4a32-8be0-553ea7ed70c8`) and both passed afterward
  (`c82825f6-935e-43fd-bb23-93d0a4b27962`).
- With final wording, 106 GUI tests passed on a Linux worker using a verified source archive
  (`4bfa8ddb-1ae3-471d-b60c-e77c8aa524c5`). That filter missed the helm module. Both affected Copy plan tests passed
  separately with `cargo nextest run -p farhelm-helm --lib` (`bb73777c-77c4-4dae-8602-a558a32911b3`). Earlier
  interrupted builds, a worker checkout refusal and a worker compiler memory failure produced no test evidence.
- `python3 scripts/check-gui-goldens.py --update` passed (`33123748-d065-4245-9725-0783af6ff572`). Inspected and
  published the four expected changes to the form and confirmation in both themes.
- Checked formatting, spec structure and routing, test delays, agent instructions, TODO assignments and changelog
  format. Reused Clippy with warnings denied on both crates at `cd90e1c9` because only text and matching expectations
  changed.
- Skipped the full workspace and live provider runs. The affected tests use fixtures and a fake helm to exercise the
  disclosures without creating paid sandboxes. No change to provisioning authority or the wire protocol.

## Review gate

Opus identified wording, provider dispatch and menu coverage fixes. The three-part spec review also caught the hidden
action and snapshot wording reaching Podman image preparation. Both parts of the independent delta review passed at
`cd90e1c9`. The final Neon review led to five wording fixes across the UI and Copy plan, verified locally and on the
worker.

### Landing

#### What else landed

This plan landed first in a round with two others: voice prompts in direct Antigravity sessions (#5895, #5897) and
readable replies in those sessions (#5896, #5898). Both change the conversation pane, not host setup or sandbox
creation, and no interaction was found. Main had also moved since this plan branched, with a docs refresh among other
things. The rebase applied without conflicts and left the plan's changes as delivered.

#### The landing's reviews

The spec review ran again on the rebased stack, in three parts, because main had gained code. It asked for small wording
fixes, described below. A separate review read the code of all three plans against each other and against main. Neither
found anything that should hold the landing. A fresh independent review of the fixes was clean.

#### Fixes the landing made

Nothing you see in the app changed.

- The rules about the explanation shown while a sandbox is prepared now name all the cases it covers: first launch,
  rebuild, the 24-hour limit and an update (R-XVXMX, R-778KG).
- The rule about snapshot preparation steps now names the test that checks it (R-B2292).
- Two entries in the notes on how the desktop app differs from the old web app still described the billing message as it
  was before this plan. They now describe the new one.

#### Left for later

- Add host always says Farhelm may create its SSH key and that you would need to register a new one, even when it
  already knows the key exists. That is correct but can be noise. The landing monitor left it because changing it means
  new wording in the app, which needs its own review.
- The docs page on Tensorlake sandboxes does not say that Continue or Re-run can create the SSH key. Someone relying on
  the docs learns it only from the app's own warning. The landing monitor left it because code plans do not edit docs
  pages. It belongs in the next docs refresh.

#### Checks

Checks run now, on Linux, with the round's three plans stacked on the latest main, so they cover the plans together. The
full suites ran at bc1fdf39. The code that landed, 8aec1090, differs from it only in one test, described below.

- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. Clippy passed again on the desktop app at 8aec1090.
- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4758 passed, 1 failed and 4
  were skipped (run 1a5813d5-61a6-4bf4-8ac9-319bcb41da93). The failure was in a test the landing had just written for
  opened recordings. It checked the recording's heading instead of the path below it. The app's behavior was right. With
  the test corrected, every conversation, host text and link test passed at 8aec1090, 587 tests in all (run
  2d72c484-7a5c-40ec-9176-7296ce3786bb).
- The whole protocol, helm client, helm and supervisor library suites,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm-client -p farhelm-helm -p farhelm-supervisor --lib`: 4975
  passed and 15 were skipped (run 96a699d2-b294-402e-8d03-a94c665c27c9).
- The end-to-end tests for direct sessions, their viewers and structured launches, after
  `cargo build --locked -p farhelm --bin farhelm`:
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^direct_agents::/) | test(/^direct_viewer::/) | test(/^structured_launches::/)'`,
  reported 55 passes, of which 54 tested something (run dcfdf7b1-e03c-4006-be1e-53a0bde18488). The other, the check that
  a direct session starts under a zsh login shell, did nothing because the machine has no zsh.
- The first readable replies PR lands on its own before the second, so its conversation, host text and link tests also
  ran at that commit: 579 passed (run 37edf227-830e-4316-bcfd-ee2b2bb9d6a8).
- The full screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed (run
  0374c845-9cce-4644-8e76-e5927eccf434), so every new picture is published.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter (319 delays, none
  without a reason), `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `dprint check` on the changed Markdown
  files passed.

The tests skipped in the library suites are ignored by design: screenshot helpers, fixture and image writers,
measurements run by hand, and helper processes that other tests start.

Reused: the executors' walkthroughs of the real app and their macOS runs, listed in the reports above. The landing
changed only how replies are formatted inside brackets and around stray markers, which those runs did not depend on.

Skipped:

- The rest of the workspace and end-to-end tests. The suites above cover every crate the plans changed.
- A real sandbox, a real microphone and real vendor agents. The plans leave the microphone to the maintainer, and the
  others cost money.
- On-demand CI. Landing does not require it.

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

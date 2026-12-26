## What this was about

Remove suggested that adding an SSH host again would undo the removal. You get the sessions back, but their pins,
groups, mutes and read marks are gone. You asked to explain those losses before removal and keep the existing behavior.

## Things you should know

The question and the approval dialog for an agent's request now explain that you also lose host settings such as
permissions, tunnels and credential choices, along with recent folders and setups. Container templates that used this
host need you to choose a host again.

The supervisor and sessions keep running. Removing a host leaves files there, including any credentials already sent. To
clear those copies first, set the choices to None in **Host settings → Credentials** while connected, save and check
that delivery succeeded. The credentials in **Settings → Credentials** stay saved.

When removal is available, the confirmation still opens with **Remove** focused. With **Remove hosts without asking**
on, removal still starts immediately. The menu help warns about permanent losses even then. Deleting a sandbox or
container still asks separately.

## Open questions and possible follow-ups

None for this decision.

## PRs

- [#6903](https://github.com/scode/farhelm/pull/6903/changes) explains what removing an SSH host forgets.

## Checks run, reused and skipped

- Recorded `cargo nextest run --locked -p farhelm-gui -E 'test(hosts::) | test(approvals::)'` on Ubuntu x86-64 for the
  question, spoken help, skip behavior and approvals. Two of 604 failed initially
  (acbdbd4d-197c-4b47-8373-754fa5a10d7d). One test expected one paragraph and another read the dialog behind **Forget
  this host**. Both passed after correcting the assertions (6321f374-f0e7-49b8-ad1d-d359187215ff). All 604 passed before
  and after wording review (8f2f9a76-2472-4a74-a37c-6619c9eb31fe and d39ab3a1-a459-454a-a755-3a0bca6fef60).
- Both full Ubuntu screenshot updates (`python3 scripts/check-gui-goldens.py --update`,
  ca329b5b-cf92-40eb-969a-ec86fbfb98cb and 217cc20e-3111-4883-822a-9ef025a503c2) succeeded. I inspected both changed
  pictures each time. Only Remove in light and dark changed. I reused the final tests and renders from 44f934fc because
  only the two reference IDs changed afterwards.
- Rust formatting, the test delay check, scene JSON parsing, Markdown formatting of the changes, changelog formatting,
  agent instructions and spec structure checks passed. I reran interrupted checks. I skipped the full desktop smoke and
  broader suites because the opening sentence the smoke uses still matches and removal behavior is unchanged. No native
  macOS run on the Linux worker.

## Review

Spec review deferred to landing (#6855). Opus High caught the smoke test's reliance on the opening sentence, the missing
list removal in spoken help and the need to choose a host again in container templates. I kept the opening sentence,
addressed the omissions and updated the screenshot checks. Neon High suggested one wording revision. I used the
launcher's terms and quoted the confirmation for credential delivery.

### What this was about

Setup and Update could time out waiting for the supervisor while SSH was still checking the answer to a sign-in
question. As agreed at review, the supervisor now gets its full 30 seconds from successful sign-in. This also works when
the last question has already closed by the time setup starts waiting.

### Things you should know

A failed setup can take longer to report. SSH keeps its own deadlines, including between questions. Ordinary retries and
connections that reuse an SSH master get no extra time. Cancelling a prompt ends the run with Sign-in needed. If another
helm owns the host, Hosts still offers Take over and the message points to Retry in the host's menu.

When Setup finds a running supervisor on Tailscale, an earlier ownership refusal can no longer turn a failed sign-in
into a successful setup. An actual refusal from the checked peer still counts as reaching it.

### Open questions and possible follow-ups

None.

### PRs

- [#6933](https://github.com/scode/farhelm/pull/6933/changes) gives the supervisor 30 seconds after SSH sign-in.

### Checks run, reused and skipped

- On `26b2f203`, the recorder ran `cargo nextest run --locked -p farhelm-helm --lib` filtered to the Attach question,
  failure receipt and existing Tailscale supervisor tests. All three passed after the wording edits
  (`f8a2e74c-7674-4f77-bec2-2b4e69be6f9c`). Formatting, agent instructions, changelog format and spec checks passed. The
  spec checker reported 383 existing warnings, none about the changed rules.
- Reused the same command on `553d26f9` filtered to manager, provisioning and SSH sign-in. All 791 passed
  (`0b20189b-681e-456c-8bd5-640e110a4c98`). Helm Clippy for all targets with warnings denied and the test delay check
  passed there too. Only two error strings changed afterwards. Both recorded runs used Linux with four slots and no
  retries.
- Skipped the full workspace and live host setup. The change is confined to the helm's wait and failure handling. Paused
  clocks and scripted connections exercise the deadline and refusal cases directly.

### Review gate

Opus high review led to fixes for tunnel saves and explicit retries during sign-in and tests for unprompted failures.
The full spec review found that a sign-in failure hidden by another owner's refusal could look like a timeout or
success, and that the suggested Sign in control could be absent. Fixed and verified via delta review. Applied both Neon
wording suggestions and verified those edits locally.

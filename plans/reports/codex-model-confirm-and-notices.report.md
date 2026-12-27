### What this was about

In Codex (Farhelm), choosing a model could leave the old name above the prompt and the new choice on a second line.
Codex can accept a switch without sending a settings update, so Restart could bring back the wrong model. Ordinary MCP
server startup could also trigger the one warning meant for an update Farhelm doesn't understand.

### Things you should know

As requested, the prompt strip shows the model and effort together as soon as the host accepts a pick. While work
continues, the strip says “Next turn” and the menu shows what's running, even if the new model doesn't offer the current
effort. Page Up and Page Down reach the explanation in a short menu. Between turns there's no extra label. Restart or a
successful `/clear` discards an unsent pick.

“Checking” means Codex has been sent the switch. If the first check still reports exactly the old settings during work,
Farhelm checks once more when the turn finishes. Restart keeps the last confirmed pair. If verification fails, the strip
says “Unconfirmed” and you can pick again. A confirmed correction from Codex wins. If Codex temporarily switches models
for one turn, you can still steer that turn with a voice recording when the temporary model supports audio. That doesn't
change what Restart uses.

Once the turn is over, a prompt waiting to start can be held for up to two seconds for confirmation. With nothing
waiting, `/clear` can be refused until the check finishes or its 60-second request deadline expires. I kept the short
deadline specific to waiting prompts as agreed. Reconnecting doesn't renew either deadline.

Routine MCP startup adds no work row or warning. Like other live output during work it can refresh the last active time.
A failed server gets advice once per attempt while remembered, up to 64 failures. Retrying allows a fresh warning.
Codex's own conversation warnings appear separately. Farhelm hides unsafe text and never repeats a server's raw error.

### Open questions and possible follow-ups

No decision needed. For the direct agent experience effort, I recommend stopping here on model selection. The two-switch
tests show the existing Codex interface can confirm both changes without a settings notification. The missing effort in
the next model's list showed why the running settings need their own place in the menu. Neither calls for a new settings
screen. On a future Codex upgrade, repeat the timing check in the brief with an isolated home and simulated provider if
switch behavior changes.

Two caveats for later review. A server cancellation received after a stop signal but before exit could still look like a
failure. The isolated shutdown check saw no such message, so I kept the agreed design without separate shutdown
tracking. The website's existing Antigravity instructions describe a status line under the editor. Leave that placement
correction and the Codex explanation to the docs refresh because code plans don't edit those pages.

### The PRs

- [#7058](https://github.com/scode/farhelm/pull/7058/changes) confirms switches for Restart and preserves pending checks
  across supervisor restarts.
- [#7061](https://github.com/scode/farhelm/pull/7061/changes) shows the pick in the prompt strip and distinguishes it
  from current settings in the menus.
- [#7062](https://github.com/scode/farhelm/pull/7062/changes) separates routine MCP startup, failures, conversation
  warnings and unrecognized updates.

### Checks run, reused and skipped

Linux runtime runs used `python3 scripts/record-test-run.py` on a worker. Counts below are per selection, with overlap.
No runtime skips in those passing selections.

- On `f62b8f6b` (same tree as `7e8d5d26`),
  `cargo nextest run --locked -p farhelm-gui -p farhelm-proto -p farhelm-supervisor --lib -E 'test(/^direct_agent::|^terminal::set::|^goldens::render_budget_tests::/)'`
  passed 2,218 tests (`c1417012-7566-4e55-ba8b-ca99dd85b984`). These cover compatibility, menus, checkpoint adoption,
  fake Codex exchanges and rendering limits. Reused after one spec summary alignment and two wording changes.
- After the wording edits, the same command with `-E 'test(/^direct_agent::(codex|tests::(slash_menu|strip))::/)'`
  passed 186 tests on `70ba9f7c` (`d647f275-6963-4e2d-993b-88487c1e95e9`).
- Reused the full Linux `scripts/check-gui-goldens.py --update` on `c4bc356d` (`02bd8fb7-1ba9-44a0-9e40-cb6dea9a220f`).
  Inspected and published four new light and dark pictures. No existing pictures changed. The prompt scenes passed
  against the new references on `4897394f` (`e7360d46-d7fe-4451-b746-c7bdc85c2c42`). Later changes affect menus,
  accessible text and cases outside those pictures.
- The first command above failed to compile a fixture missing the new fields on `2450fd96`
  (`b2dac881-ab0e-4eca-9d4f-bd7aa70d98a8`). The second command failed one short-menu test on `ade55b6d`
  (`d1f37004-7f29-49ea-8928-f6dbf0ce5112`). It read the previous frame after Page Up. Both were fixed and rerun. The
  isolated paging test also passed with actual row bounds (`2f343504-4a7b-4fdd-9f76-8c0157e3ba6a`). A worker sync
  interrupted before returning a run ID was retried. The retained failure summary covers only the two failed runs.
- Spec checks passed with 371 warnings. Agent instructions, changelog, TODO checks, Rust and Markdown formatting, test
  delays and whitespace passed. Skipped live account turns and the optional provider timing experiment because the
  scripted peer controls both reply order and time. No unrelated platform or installer tests.

### Review gate

Each draft received an independent Opus high review. The fixes include withdrawing picks on exit, keeping ordinary
punctuation in warnings and using the shared tracing test helper. The whole stack was reviewed against the specs,
corrected and verified through two independent delta reviews. The last review required only a summary alignment,
verified locally. Gemini 4 Neon high reviewed the combined wording. Both edits were applied and checked locally.

### What this was about

A login script that set only Claude Code's API address could leave the token you selected in Farhelm pointed at a
different server. No request to that server was observed. You chose to set both values together after login shell
startup, warn about other settings and allow launch.

### Things you should know

On updated hosts, Farhelm now restores both values just before it runs the configured Claude Code command. A change
delivered during startup takes effect on the next start or Restart. Host settings and the recipe editor warn that Claude
Code's own settings can still interfere. Delivery doesn't verify which server the agent uses.

Farhelm trusts your shell setup. If it clears the private variables Farhelm needs to restore the pair, Farhelm warns in
the terminal and starts the command without `ANTHROPIC_AUTH_TOKEN`. I chose to drop that variable for this launch
because the remaining token could otherwise go to the wrong server. That can also drop a token the shell supplied. A
wrapper or a command's own Bash startup can still change either value afterwards. Commands typed in terminal tabs keep
their ordinary shell behavior.

### Open questions and possible follow-ups

The Tensorlake docs still describe mixed credentials as entirely unresolved. The next docs refresh can distinguish login
shell overrides from other conflicts. Code plans leave those pages to that flow. Checking Claude Code's own settings or
actual traffic was outside this decision.

### PRs

- [#6907](https://github.com/scode/farhelm/pull/6907/changes) keeps the selected Claude Code address and token together
  through login shell startup.

### Checks run, reused and skipped

All runtime commands ran under `python3 scripts/record-test-run.py`. Redacted selections follow.

- `cargo nextest run --locked -p farhelm-common -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/^host_creates::/) | test(/^host_relaunches::/) | test(/core::host_launch::/) | test(/^launch::/) | test(recipe_credentials::) | test(credential_files::) | test(agent_kind::claude)'`
- `cargo nextest run --locked -p farhelm-common -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/^command_shell::/) | test(/^host_creates::/) | test(/^host_relaunches::/) | test(/core::host_launch::/) | test(/^launch::/) | test(recipe_credentials::) | test(credential_files::) | test(agent_kind::claude)'`
- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(credential) | test(endpoint) | test(recipe) | test(hosts::settings::) | test(settings::search::)'`
- `cargo nextest run --locked -p farhelm-gui -p farhelm --lib --test e2e -E 'test(claude_endpoint_survives_shell_startup) | test(credential) | test(endpoint) | test(recipe) | test(hosts::settings::) | test(settings::search::)'`
- `python3 scripts/check-gui-goldens.py --jobs 16 --update`

Results and coverage

- Linux, recorded nextest with four slots and no retries. The launch, credential and Restart selection passed 207 tests
  before review (`e939f410-c02c-4d09-b8e6-2c965595692d`). With command shell coverage after corrections, 211 passed on
  `410ef08c` (`baa648de-ffd7-4f1f-bc96-932402443661`). The test used a stand-in agent and synthetic credentials. It
  checked rotation during startup, tokenless and legacy selections, a cleared handoff, removal and absence of the token
  from arguments and the launch description.
- The GUI credential, recipe, host settings and search selection passed 337 tests on both `1c13c732`
  (`9af2ee0d-c5a6-4c93-914a-401659798fc2`) and `6d915e11` (`50bae93f-9ed8-4d6a-9bf1-5efabce410cd`). After the wording
  review, 345 selected GUI and end-to-end tests passed on `e60dc382`, the same tree as the final draft
  (`ff7f5b94-d516-4883-afed-a574c0b8c81e`). No runtime skips. All 822 rendered scenes matched on `300f0d17`
  (`24f77303-1c42-4bbc-8324-f4ecbada0f5d`). None showed the new warning.
- Reused the launch tests and all-target Clippy on the three affected packages at `410ef08c` because later edits changed
  only wording, comments, specs and the archive link. Formatting, diff, instruction, changelog and test-delay checks
  passed. The spec checker reported no errors and 386 warnings, including existing version references for Codex.
- Skipped the full workspace, macOS and CI. The affected paths ran on Linux and no platform-specific code changed. No
  live agent or provider traffic.

### Review gate

Opus High found the legacy empty token case and a launch refusal. Both were corrected and retested. The full spec review
called for clearer rules and comments, including the terminal warning exception. All three follow-up reviews passed. I
applied both wording findings from Gemini 4 Neon High through Antigravity and verified those changes locally.

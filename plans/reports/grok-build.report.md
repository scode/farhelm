## What this was about

Farhelm's Grok option ran commands for 1.x. You chose a separate **Grok Build 2.x** option so an upgrade couldn't
silently reinterpret an old command, change permissions or resume the wrong conversation.

New sessions use the unified CLI. Running sessions stay attached as **Grok (old)**. Farhelm keeps their saved commands,
permissions and conversations. I found no old invocation that verifiably reopens the same conversation under 2.x with
the same permissions. **Old Grok cannot Restart.** Keep the session running if you still need it.

## Things you should know

- Switch on the host yourself with `grok update --channel unified`. Check that the first version in `grok --version`
  starts with `2.`. Scripts must use `--agent grok-build`. Farhelm refuses `--agent grok`. If you already had a custom
  agent called `grok-build`, that flag now picks the built-in. You can still pick and edit the custom agent in the app.
- Old choices stay out of recents. Edit an old template before using it again. It keeps its shortcuts, which you can
  clear in Templates. On an old session, use **Clone** or **Replace with…** and pick an agent or clear the declaration
  on a command. Check the command, wrapper and permissions. This starts over. Agents can't copy an old launch and marked
  actions won't replace it.
- Guarded explicitly asks Grok for auto-review. YOLO disables approval checks. Custom counts as YOLO. Each session needs
  its own backend. Farhelm supplies `--no-leader` and refuses conflicting Custom options. Wrappers and authored commands
  are responsible for running 2.x with a private backend.
- The hook preference and installed file carry over. Setup is off by default. Turning it off leaves installed hooks
  working. Grok can ask you to trust a directory in the terminal even when the session says Idle.
- A new conversation normally reports its ID at startup. Restart needs the saved records too, normally after the first
  reply or on loading a conversation. Only a missing ID triggers the missing-report warning. Farhelm checks that the
  reporter belongs to the session and that the reported transcript agrees with both saved records. It checks the records
  again before stopping the agent.
- **Check the terminal after Restart.** Even after those checks, Grok can show a lookup error and open a new
  conversation. I reproduced this by changing Grok's data directory. Farhelm asks for the original ID once. An accepted
  new ID takes over immediately. If you continue there, Restart will follow that conversation. You can reopen the
  original in Grok using the original data directory. A marked or agent-initiated Restart can make this error easy to
  miss.

## Open questions and possible follow-ups

The landing monitor approved the process and saved-record checks and the visible lookup failure exception for later
review. It also approved explaining that Grok can report an ID at startup before it has saved enough to resume. Grok
changing its backend or storage layout can disable Restart. The database and its write-ahead log must fit in 256 MiB
together. The first transcript line, metadata file and database manifest must each fit in 64 KiB. The Grok guide covers
these limits.

The longer agent name wraps the choices onto another line when a custom agent is present. You may need to scroll to
reach more options. Searching for `build` now finds Grok Build ahead of matching directories. The Restart button and
menu use wider help when they need to explain why Restart is unavailable.

For an unwrapped launch, Restart checks the version before stopping the session. The final check runs again just before
starting Grok. A login script that chooses different programs depending on whether it has a terminal, or an installation
change between checks, can still leave the session stopped with a launch error.

The affected guides are Grok Build 2.x, Supported agents, Agent wrappers, Custom commands, Custom agents, Agent hook
injection, Approve what agents do, Launch templates, New terminals, Read the session list, Settings, Start a session and
Stop, restart, and resume.

## PRs

- [#5306](https://github.com/scode/farhelm/pull/5306/changes) gives Grok Build 2.x its own launch choice and keeps old
  sessions distinct.

## Checks run, reused and skipped

I ran the installed unified Grok 2.0.15 on Linux in disposable directories, with its existing login and private hook
files. No upgrade. `python3 -B scripts/run-harness-drift.py --no-upgrade --harness grok` passed base and all seven other
selected categories. These exercise the actual CLI and its saved conversations.

- Start, Restart and recall passed in `d228b812-5802-44ef-b167-f8c0a791353d`.
- Permissions passed in `bd1600cf-db89-4a23-90a7-7e97e4b97e6f`.
- Initial prompts passed in `deed7dad-dab1-4964-b0c5-be430aaf75d8`.
- Named conversations passed in `425b4477-1394-49b7-8ddb-29c9b5c785c2`.
- Hook timing passed in `052bbce4-4968-4d0d-83ec-9839e264c360`.
- Conversation changes passed in `7d734088-4de5-442e-89a5-4bae7eb34b04`.
- Persistent hooks passed in `6e70cab7-6e5c-44ce-a241-5c83b98d4744`.
- Child report rejection passed in `ca654ffc-1686-4224-9501-09230aaf6642`.

I also checked Guarded under a permissive default, the trust prompt and the two-session process layout. Details are in
the `plan/grok-build` record. No positive 1.x Restart case qualified.

I used focused `cargo nextest run` selections with four slots and retries off. Two early builds failed before tests
(`3f8218db-9b73-4dfb-9aa8-cbf8b3963572` and `f7aef250-f783-4896-a5e0-8a48aeb0b9ea`). I fixed the Rust compilation
errors. I excluded interrupted checks and replaced them with recorded runs.

- `--lib --bin farhelm` across the supervisor, helm, protocol, CLI and GUI covered launch, reporting, old choices,
  notifications, screen fixtures and controls. 373 of 374 passed in `e150b5a9-4774-4e12-9762-c7a9a91f4f31`. The failed
  fixture used an impossible legacy row. I replaced it with a valid agent row without a resume command and kept the
  legacy and command checks. The exact test passed in `c062944c-d37a-44e7-8b76-517f0b7e07b1`.
- `-p farhelm --test e2e --test agent_cli` covered upgrading live sessions, the CLI, argument order, checkouts, hook
  ownership, replay and version skew. 221 of 222 passed in `467b7cbe-1b8f-4376-9f06-d1b8efb76a15`. A checkout replay
  finished before the new supervisor had classified the terminal as live. The test now waits for that observation after
  replay and still checks the original process. I reproduced the premature check in
  `d02879c6-504f-4eae-91f4-6dac6baef2cb`. The corrected test passed in `ba4d3562-e5a0-43e6-b9e4-91c751a60a31`. I also
  ran the strengthened upgrade test with a named Restart on the final code. It passed in
  `1e0e94ca-79b8-4984-ae84-baf70d1ce35f`.

Earlier development runs covered the protocol library (353 passed in `1dbd2ebc-961c-44e0-ac11-bc08a64309df`), the
selected GUI tests (2,134 in `90b4da3f-5324-4d44-aca4-e90360ef2f56`) and 372 selected unit tests in
`1d3512ca-11e5-4bcc-a57d-2787afe28c8d`. I used the later focused runs for the changed cases. The final two test
corrections changed no production code. I reused the live Grok runs for launch, permissions, tracking and Restart. The
changes since `7d8f8625` affect help, documentation and tests. They don't change what runs in Grok.

For the desktop I ran these on Linux.

- `scripts/check-gui-goldens.py --update` produced the new screenshots in `eeebaaf2-a318-4ea5-a66a-546109dbe102`. All 80
  changed pictures were inspected, including both themes. I published the reviewed references.
  `scripts/check-gui-goldens.py` matched in `fd055717-776a-433e-b1b3-c353826349f5` and after the help change in
  `aa59c90e-bca8-4450-9a5a-e2371e467118`. No drawing code changed after that comparison at `ab2bccb0`.
- `scripts/gui-e2e-smoke.py` passed 48 steps in `6b81f46b-f97d-4eb2-a3ae-ac702d1a3b8b`. Headless Linux skips clipboard
  paste. The later change to Restart help has its own layout test in the focused run. `scripts/gui-lifecycle.py` passed
  all 12 steps in `0feffe47-1e79-4a62-a44b-53a6ee12751d`.
- `scripts/test-gui-agent.py` passed 97 tests in `8e5c327f-2938-4d9b-bf50-d44a4c9f2801` with resource warnings.
  `scripts/test-run-harness-drift.py` passed 32 in `582fc917-5066-4848-8ad7-128a28530dc9`. Both harnesses needed to
  select the new agent. Their changes were in place for these runs.

The supervisor dependency change passed `scripts/check-crate-layering.py`, its 21 tests in
`142397b4-c71d-41a3-ae31-45349dde8ff0`, `cargo-deny --locked check licenses sources` and
`scripts/dependency-notices.py --check`. The dependency graph hasn't changed since.

`cargo fmt --all -- --check`, the changelog format check, changed-file `dprint check` where configured and
`git diff --check` passed. The test sleep checker found reasons for all 311 delays. The website build
(`bun install --frozen-lockfile && bun run build`) checked the guide edits including MDX and reported valid links on all
41 pages. I ran the spec and instruction checks for the rule, file and instruction changes.

Two repository-wide checks still have unrelated findings. Full `dprint check` flagged the frozen triage archive.
`cargo clippy --all-targets -- -D warnings` stopped on the existing unused `save_ntfy_config` method. I reran with
`--force-warn dead-code` and all other warnings denied. All targets passed at `6ded38a7`. I reused
`cargo clippy -p farhelm --bins` with the same flags at `319a923f`. Later edits only touched desktop help, tests and
documentation.

I kept the two failed builds, the test failures and their retries. The interrupted runs
`7bcb4ee3-7c24-47d8-b301-06dedc3a0cb8`, `8e1340fd-dcee-4b05-b18f-25b9617f4f98` and
`f4809ad9-a696-4a65-a1c1-ceab3df015a9` supply no pass evidence. The run summary found all 30 selected records. I skipped
the full workspace, installer, platform provisioning and release runs. The focused tests exercise the changed paths, and
installation and provisioning didn't change. The real CLI checks covered only Grok on Linux. Other vendors' live turns
were outside the plan.

## Review outcome

The independent Opus 5.5 review at high effort passed after corrections. Those included checking the saved records again
when they changed during admission, refusing conflicting backend options and testing Restart help at its actual display
size. The three independent spec reviewers passed the PR and the full stack after corrections to the warning summary and
the rules included in future reviews. The structural check reported 0 errors and 307 warnings. The instruction check
reported one stale reference in the archive. The pushed tree matches the reviewed tree.

An earlier reviewer also spotted an unrelated OpenCode check in shared launch validation. It predates this work and
could move to the existing per-agent handling separately.

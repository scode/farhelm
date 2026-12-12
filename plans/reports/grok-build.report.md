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

### Landing

#### What landed with it

This plan was the round's only one. Since the plan's PR was built, main gained one change: the trailing code review's
latest batch of review-queue records (#5305). It changes no code or rule, and the rebase applied without conflicts,
leaving the plan's change byte for byte as reviewed.

Some of those new records may now reach old Grok too. Twelve are about how Farhelm handles a retired Cursor session or
template: mostly wording (bulk refusals, Clone and Replace with, template repair, the agent manual's help), one behavior
bug (Save as template drops a cloned session's Custom approvals), a few gaps in the rules and a few missing tests. This
plan routes old Grok sessions and templates through the same retired-agent handling and leaves that code alone, so the
wording and behavior problems likely show for old Grok as well; triage should check each one. Another new record says
some module manifests under-declare which product parts they serve. For the supervisor's conversation capture, one of
the modules it names, this plan declares the Grok part, which leaves only Codex missing there; the record's other
findings stand.

#### Fixes made at landing

One spec addition, no code change. Old Grok sessions are not offered Resume or Restart. When a host was offline through
the upgrade, though, the session list the helm last cached for it can still say an old Grok session is resumable. The
plan makes the helm show such a session as not resumable when it reads the cached row, but no rule said so, and a later
change could have removed it as redundant. The landing added that rule (R-BW23J) to the helm's session list module, with
its history entry, citing the test that already pins the behavior. It is a module rule, which changes with the code and
needs no approval, not a product rule.

#### Review

The three spec-compliance reviewers each checked the change against a third of the rules it touches:

- Every product rule change matches wording that was approved: at planning, or in the two later answers the landing
  monitor gave on your behalf (the report's process and saved-record checks, and its visible lookup failure exception,
  each with its "Plan decisions to revisit" TODO entry).
- The plan's other rule edits are module rules that may change with the code, and each is true of the code.
- One reviewer found the missing rule fixed above. Nothing else needed a fix or your decision.

#### Possible follow-ups

- A queued review finding is now mostly fixed but still listed: "Grok Restart and named start put `--resume` after a
  Custom `--` tail". Grok Build 2.x now puts the conversation selector before such a tail, and old Grok cannot Restart.
  What remains is the initial prompt: a Grok Build launch whose Custom permission words end in `-- <words>` still passes
  its first prompt after those words, behind a second `--`. Triage can narrow the finding to that.
- The twelve new review-queue records about retired Cursor sessions and templates can be widened at triage to cover old
  Grok where the problem carries over, and the record about under-declared manifests narrowed to what remains.
- Optional: the Grok section of the product spec could say that Farhelm checks the version of a `grok` it starts
  directly and refuses anything but 2.x, before starting it or before Restart stops anything. The guide says so, and a
  module rule holds it today. Adding it to the product rules would need your approval.
- Optional: the new rule above is checked only through the session listing the `farhelm agent` commands read; a test
  through the desktop's session list and session details would check it where you see it.

#### Checks

The plan's PR was checked at its rebased tip (`966c18ed`), before the landing added one spec rule (above). The head that
merged (`7c4e2b5f`, squashed into main as `65877eae`) differs from that tip only in that rule, its history entry and
queue bookkeeping under `plans/`, none of which any test reads.

Run on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine:

- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`: passed. They ran without denying warnings, because
  main already carries one: the helm's unused `save_ntfy_config` method. Their output shows no other warning;
- the unit tests of the four crates the plan changes, through the recorder
  (`cargo nextest run -p farhelm-proto -p farhelm-helm -p farhelm-supervisor --lib -p farhelm --bin farhelm`): run
  72268b5a-bd8f-43be-b8ec-00e2b7f923a3, 4,458 of 4,460 passed. The two failures were the helm's provisioning tests that
  install the checkout's own `farhelm` binary and then connect to it. They failed on a protocol version mismatch (v100
  against this plan's v101): that selection builds only test programs, so the installed binary was an older build from
  before the plan's protocol bump. After `cargo build -p farhelm`, both passed in run
  975aef9b-f45b-4612-bb5a-9534dda87236. The failure came from the selection, not from the plan; its run is kept;
- the end-to-end modules the plan edits and the agent CLI tests, through the recorder (`cargo nextest run -p farhelm`
  with `--test e2e --test agent_cli` and a filter selecting the agent CLI binary and the `structured_launches`,
  `real_agent_capture`, `hook_identity`, `github_checkouts` and `agent_listing_real_stack` modules): run
  a0db42bc-5c18-48e4-beef-da2104ae168e, 227 passed;
- the desktop app's unit tests, through the recorder (`cargo nextest run -p farhelm-gui --lib`): run
  41401266-9504-46d0-b6bc-52826dac2fe4, 3,918 passed;
- the test harness checks the plan edits, through the recorder: `python3 -B scripts/test-gui-agent.py`, run
  9ae24fd1-04a0-4de2-9229-9cc6adb957bd, 97 passed; `python3 -B scripts/test-run-harness-drift.py`, run
  2d853422-a781-4ed3-a3bb-4557f41797df, 32 passed;
- `python3 -B scripts/dependency-notices.py --check`, since the supervisor now ships the `tempfile` crate rather than
  only testing with it: the notices are current.

No test printed a runtime `SKIPPED`.

Run locally at the same tip: the screenshot goldens (`python3 scripts/check-gui-goldens.py`), run
8a5d5889-7962-4b50-bf65-51db44ae4b2c, matched; the docs website build (`bun install --frozen-lockfile` and
`bun run build`), since the plan edits thirteen docs pages: passed; `python3 -B scripts/spec-for check`: 0 errors, also
after the landing's rule was added; `cargo fmt --all -- --check`, `dprint check` on every changed Markdown, MDX, JSON
and TOML file, `python3 releasing/check-changelog.py format`, the test-sleep check
(`python -B scripts/check-test-sleeps.py`), `python3 -B scripts/check-crate-layering.py` and
`cargo-deny --locked check licenses sources`: passed; `python3 scripts/check-agents-md.py`, since the plan edits the
agent instructions' check inventory: 0 errors and the one warning main already has.

Reused: the report's live Grok 2.0.15 runs (`scripts/run-harness-drift.py`, every category), which spend real vendor
turns. They ran before the plan's commit `7d8f8625`; the report says nothing after it changes what runs in Grok, and the
landing changed nothing that runs Grok, so they still apply.

Skipped: the rest of the Rust workspace tests and the end-to-end modules the plan does not edit, since every changed
path is covered above; the desktop app's end-to-end smoke and lifecycle runs, which the report ran (the landing changed
no desktop code); and installer and provisioning runs on other systems, since installation did not change.

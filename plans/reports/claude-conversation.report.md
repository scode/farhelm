## What this was about

You can now pick **Claude (Farhelm)** in the session launcher and talk to Claude Code in the Agent tab. Picking a Claude
model alone still opens terminal Claude. On the command line the explicit choice is `--agent claude-direct`.

## Things you should know

- This is experimental. Use a local or SSH session host running Linux x86-64. Sandboxes and containers are excluded. On
  that host you need Claude Code 2.1.354 or later, Node.js 20 or later with npm, and the Claude Agent SDK 0.3.354 or
  later installed globally. The launcher gives you installation links and commands. You can retry with the same draft.
  Farhelm doesn't install them.
- **Settings → Agents → Claude Code → Allow Claude (Farhelm)** is off by default for the whole helm. You can also enable
  it at first launch. Cancel is the default and keeps your draft. You accept responsibility for subscription terms and
  possible charges. Claude uses the session host's sign-in and configuration, including any Claude endpoint you
  explicitly selected there. Farhelm doesn't verify coverage or supply an account. Turning the switch off blocks new
  starts and restarts and leaves running sessions alone.
- In Farhelm under **Settings → Agents → Claude Code**, turn on **Answer Claude's "trust this folder?"** separately.
  This applies across the helm, including agent-requested launches. For terminal Claude it also lets Farhelm mark
  folders trusted on local and SSH hosts and sandboxes added through Add host. Claude (Farhelm) checks it on every
  start, Restart and Replace. Only do this if you trust the projects that can run on those hosts. Hooks, commands and
  servers can run without asking. Even an already trusted project needs the switch. Claude (Farhelm) leaves Claude's
  trust file alone and excludes your home folder and its parents.
- Guarded requires Claude's auto mode. If the model can't use it, choose another model before sending. Auto doesn't
  guarantee a prompt for every action. YOLO still needs its own authorization. You can allow a tool once or deny it, and
  select several answers when a question allows it.
- Escape interrupts the current turn once, including while an approval is pending. It doesn't promise to stop background
  work. I left the SDK's per-task stop option unset because the app offers no individual stop buttons. A background
  shell command kept running in the test. Farhelm tracks it until it ends. Use Stop to end the whole session. Work that
  continues can incur charges.
- Restart and Restart with resume only this session's confirmed conversation in its original folder. You can't paste a
  different ID. Clone starts fresh. If Farhelm can't confirm the conversation, keep the old session for its history and
  start a new one. After `/clear`, Restart stays unavailable until Claude confirms a turn in the new conversation.
  Pasting the same text sends it literally.

## Open questions and possible follow-ups

Proceed with one shared history plan next. The live conversation now survives supervisor replacement and cold Restart,
but a retained transcript can't establish that Claude took a prompt or that a tool still needs an answer. Settle how to
keep and retrieve history across clears and restarts before planning more features around it. I removed the completed
TODO and left the effort brief unchanged.

- macOS session hosts remain disabled because I couldn't verify the isolated setup there. Verify on a disposable Mac
  before enabling them. The Linux results say nothing about a particular subscription or a user's custom hooks.
  Simplifying the per-host installation needs a separate distribution and licensing decision.
- Model and effort changes require Restart with. Voice, native image input, usage totals and richer child controls were
  outside the agreed first delivery.
- Review found two existing issues on sleeping managed hosts. In New or Clone, choosing Guarded while a template waits
  for the model list can leave that template queued. That click doesn't launch anything. Cancel and reopen the form
  before trying again. If the host falls asleep just before a one-time YOLO click in Restart with or Replace with, the
  click can wake it before the updated screen appears. The evidence establishes the wake only. I couldn't establish
  whether the launch would then proceed without another confirmation. Those hosts can't run Claude (Farhelm), so I left
  those separate launcher issues alone.
- The website's Claude and Waiting coverage needs a docs refresh. Code plans leave those pages to the docs workflow.

## PRs

- [#7241](https://github.com/scode/farhelm/pull/7241/changes) add the host adapter for the Claude Agent SDK
- [#7257](https://github.com/scode/farhelm/pull/7257/changes) pin the Claude adapter and its stdio protocol
- [#7268](https://github.com/scode/farhelm/pull/7268/changes) verify Claude setup before releasing prompts
- [#7275](https://github.com/scode/farhelm/pull/7275/changes) match Claude replies to the prompts they answer
- [#7281](https://github.com/scode/farhelm/pull/7281/changes) connect Claude to the supervisor's prompt queue
- [#7282](https://github.com/scode/farhelm/pull/7282/changes) preserve Claude prompt identity across supervisor upgrades
- [#7284](https://github.com/scode/farhelm/pull/7284/changes) check Claude prerequisites before opening a conversation
- [#7285](https://github.com/scode/farhelm/pull/7285/changes) check Claude through the session login shell
- [#7286](https://github.com/scode/farhelm/pull/7286/changes) bind Claude readiness to the launch command
- [#7287](https://github.com/scode/farhelm/pull/7287/changes) pin Claude checkpoints during startup
- [#7288](https://github.com/scode/farhelm/pull/7288/changes) carry the checked Claude installation through startup
- [#7289](https://github.com/scode/farhelm/pull/7289/changes) distinguish Claude agent streams from terminals
- [#7291](https://github.com/scode/farhelm/pull/7291/changes) start the Claude driver with the checked installation
- [#7292](https://github.com/scode/farhelm/pull/7292/changes) interrupt a Claude turn after supervisor runtime
  replacement
- [#7295](https://github.com/scode/farhelm/pull/7295/changes) share the Claude adapter command with launch validation
- [#7313](https://github.com/scode/farhelm/pull/7313/changes) stage typed Claude launches for the agent pane
- [#7316](https://github.com/scode/farhelm/pull/7316/changes) validate the Claude adapter launch and SDK choices
- [#7319](https://github.com/scode/farhelm/pull/7319/changes) pin the folder for Claude readiness checks
- [#7323](https://github.com/scode/farhelm/pull/7323/changes) check the folder Claude sees through a wrapper
- [#7327](https://github.com/scode/farhelm/pull/7327/changes) check Claude before creating a session
- [#7332](https://github.com/scode/farhelm/pull/7332/changes) preserve Claude reply block starts
- [#7335](https://github.com/scode/farhelm/pull/7335/changes) reconcile Claude's streamed replies
- [#7341](https://github.com/scode/farhelm/pull/7341/changes) preserve Claude tool progress and result flags
- [#7345](https://github.com/scode/farhelm/pull/7345/changes) track Claude tool calls across supervisor restarts
- [#7348](https://github.com/scode/farhelm/pull/7348/changes) preserve Claude task identity and progress
- [#7353](https://github.com/scode/farhelm/pull/7353/changes) track Claude tasks across supervisor restarts
- [#7355](https://github.com/scode/farhelm/pull/7355/changes) show Claude's foreground agent reports
- [#7356](https://github.com/scode/farhelm/pull/7356/changes) preserve task IDs in Claude launch receipts
- [#7357](https://github.com/scode/farhelm/pull/7357/changes) match Claude background results to their tool calls
- [#7359](https://github.com/scode/farhelm/pull/7359/changes) show Claude's reported file changes
- [#7360](https://github.com/scode/farhelm/pull/7360/changes) show progress beside Claude child assignments
- [#7361](https://github.com/scode/farhelm/pull/7361/changes) distinguish Claude subagent retries
- [#7362](https://github.com/scode/farhelm/pull/7362/changes) keep Claude approval inputs fixed
- [#7366](https://github.com/scode/farhelm/pull/7366/changes) reject ambiguous Claude request IDs
- [#7368](https://github.com/scode/farhelm/pull/7368/changes) check the origin of Claude tool requests
- [#7370](https://github.com/scode/farhelm/pull/7370/changes) retain the rule behind a Claude permission request
- [#7378](https://github.com/scode/farhelm/pull/7378/changes) size Claude permission requests as the viewer sees them
- [#7382](https://github.com/scode/farhelm/pull/7382/changes) keep Claude child Write approvals across reconnects
- [#7384](https://github.com/scode/farhelm/pull/7384/changes) distinguish waiting Claude children from running ones
- [#7386](https://github.com/scode/farhelm/pull/7386/changes) reserve Claude tool IDs before their first row
- [#7389](https://github.com/scode/farhelm/pull/7389/changes) tie Claude write approvals to the active root turn
- [#7392](https://github.com/scode/farhelm/pull/7392/changes) handle Claude read and edit approvals
- [#7394](https://github.com/scode/farhelm/pull/7394/changes) handle Claude search approvals
- [#7400](https://github.com/scode/farhelm/pull/7400/changes) handle one-time Claude Bash approvals
- [#7402](https://github.com/scode/farhelm/pull/7402/changes) handle Claude notebook edit approvals
- [#7405](https://github.com/scode/farhelm/pull/7405/changes) handle Claude web search and fetch approvals
- [#7408](https://github.com/scode/farhelm/pull/7408/changes) validate Claude single-choice questions
- [#7412](https://github.com/scode/farhelm/pull/7412/changes) map Claude form answers to their original questions
- [#7414](https://github.com/scode/farhelm/pull/7414/changes) distinguish Claude form receipts from approvals
- [#7417](https://github.com/scode/farhelm/pull/7417/changes) validate saved Claude question replies
- [#7419](https://github.com/scode/farhelm/pull/7419/changes) answer Claude questions in the agent pane
- [#7420](https://github.com/scode/farhelm/pull/7420/changes) adopt an active Claude turn after supervisor replacement
- [#7423](https://github.com/scode/farhelm/pull/7423/changes) distinguish overlapping Claude answers at helper exit
- [#7426](https://github.com/scode/farhelm/pull/7426/changes) check pending Claude requests after journal overflow
- [#7429](https://github.com/scode/farhelm/pull/7429/changes) retain Claude tool denials without copying tool input
- [#7436](https://github.com/scode/farhelm/pull/7436/changes) explain missing Claude safety verdicts
- [#7439](https://github.com/scode/farhelm/pull/7439/changes) check Claude's system prompt on launch and resume
- [#7441](https://github.com/scode/farhelm/pull/7441/changes) check that Claude resume omits disabled instructions
- [#7442](https://github.com/scode/farhelm/pull/7442/changes) specify how Claude (Farhelm) gets launch instructions
- [#7444](https://github.com/scode/farhelm/pull/7444/changes) check the instructions Claude (Farhelm) gets at launch
- [#7445](https://github.com/scode/farhelm/pull/7445/changes) keep private Claude blocks out of replies
- [#7446](https://github.com/scode/farhelm/pull/7446/changes) specify what the Claude adapter omits from replies
- [#7449](https://github.com/scode/farhelm/pull/7449/changes) clarify how Claude reports progress in the agent pane
- [#7451](https://github.com/scode/farhelm/pull/7451/changes) check Claude attachment paths and recording refusals
- [#7454](https://github.com/scode/farhelm/pull/7454/changes) explain why Claude (Farhelm) can't take dictation
- [#7482](https://github.com/scode/farhelm/pull/7482/changes) launch and resume Claude in the agent pane
- [#7483](https://github.com/scode/farhelm/pull/7483/changes) guide Claude setup and model changes on the session host
- [#7484](https://github.com/scode/farhelm/pull/7484/changes) check the session host before asking to launch Claude

## Checks run, reused and skipped

Recorded on Ubuntu 24.04 x86-64. Each count is for its own selection.

- `python3 -B scripts/claude-host-proof/run.py --driver` passed before Step 3 at `b04ec7a7` (run
  `c982bb1d-9b17-4fde-8480-afeef57df49e`) and at `1fc10cc7` (same tree as the delivered tip, run
  `9cca2a4a-5de0-4abf-b485-c1be259d255b`). The production Rust driver, agent host, adapter, SDK 0.3.354 and CLI 2.1.354
  ran with dummy credentials and a loopback scripted provider in a network-isolated container. It exercised two prompts,
  Write approval across supervisor replacement, multi-select, Escape during approval and during background Bash. The
  later run also checked denial, clear across reconnect, continued background work, cold Restart before and after
  another prompt, and Stop. No paid prompts or live installation. One separate unrecorded Deno invocation refused at the
  loopback guard before starting the SDK or CLI. It has no run ID and supplies no evidence.
- `cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E 'test(launcher::yolo_tests::) | test(launcher::restart_with_tests::) | test(launcher::replace_with_tests::) | test(launcher::wake_tests::) | test(launcher::checkout_tests::) | test(launcher::pending_tests::) | test(launcher::search_view_tests::)'`
  for launcher interactions at `b4e2dbef` passed 445/445 (run `5d83475b-38eb-4af2-a55b-a7b39daa0bda`). This includes a
  Guarded template regression that failed in `1f3386c2-bcdd-4b26-94fe-0b23ea09459a`. On a connected host, choosing
  Guarded in Restart with now drops the waiting template without launching. The sleeping-host follow-up above concerns
  New and Clone while the host is suspended. Later edits only changed wording, assertions, screenshot references and the
  TODO.
- At `d95306a3`,
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui -p farhelm-helm -p farhelm --lib --bin farhelm -E 'test(claude) | test(agent_instructions::) | test(every_trust_switch_says_which_launches_it_covers) | test(disposable_launches_grant_each_supported_harness_trust)'`
  passed 309/309 Claude, CLI and trust tests (`4f863f77-255c-4d4f-9bd0-b133be958150`).
  `scripts/check-gui-goldens.py --update` passed (`c54a95f3-63a0-4d56-95e2-b3cced7c12dd`). I inspected all six changed
  pictures, including narrow setup, in both themes. Only the reference hashes and TODO differ from that tested tree.
- Reused the desktop smoke (`python3 -B -c '<private desktop bridge smoke>'`) with a scripted peer at `0771f10f`
  (`98da531c-fde9-440d-af7d-66546cfe5d61`) for local and self-SSH launch, visible replies and selected endpoint
  restoration after shell startup. Those successful paths still apply. The earlier smoke couldn't reach an offscreen
  field (`0462cdd9-bb90-4199-b77f-b86a9f30d772`). Reused
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib -E 'test(claude) | test(direct_agent::acp::) | test(direct_agent::codex::) | test(protocol_version) | test(templates::) | test(hello_reject) | test(checkout_approval) | test(workspace_trust) | test(agent_requests::)'`
  at `800c9383` (`26abf38c-d0ff-4cfd-a18a-0210a3f74e46`, 635 passed) for unchanged terminal Claude, Antigravity and
  Codex driver behavior.
- Spec, instruction, formatting and test delay checks passed. Spec checks reported 367 warnings. Strict Clippy remains
  red on pre-existing issues including the size of DirectAgentOutput and FailedStart. I fixed the Claude findings and
  left unrelated code alone. I skipped the full workspace suite and hosted CI because the focused tests exercise the
  affected paths.

## Review gate

Opus High reviewed each draft. The whole stack was reviewed, then verified via delta review. The final wording and
matching test and screenshot updates were fixed and verified locally. Neon High found 17 wording issues, all addressed.
The approved first-use disclosure is unchanged.

### Landing

#### Possible follow-up

When a Claude (Farhelm) subagent waits for approval, the main conversation can still be working. If no other subagent or
background command is running, Farhelm can show Waiting and let Stop or Restart interrupt that work without asking. The
same gap was accepted for Codex (Farhelm) in [#7247](https://github.com/scode/farhelm/pull/7247/changes). The maintainer
chose to revisit Claude after landing. One option is to track the main turn separately while a subagent waits. This
finding comes from code review. We haven't verified it with live Claude subagents.

#### What changed during landing

A full independent review of the rebased stack and four rounds of focused review covered the fixes below. Reviewers also
compared the combined changes with intervening work on main. The earlier review of the delivered stack and its tests did
not count toward these checks.

- After a reset, reconnecting cannot send a held prompt to the wrong conversation. A second reset preserves the
  outstanding prompt record. A Guarded run still interrupts on a permission mismatch when the model is wrong too.
- After Restart, a delayed Create, retry, Rename or permission reply could replace the new launch details or change its
  warning. The supervisor now identifies the launch before the first mode report. Both helm caches use that information
  to order replies. A later Rename can still supply the title. The helm also finishes publishing a refresh before a
  competing change can write to the same cache.
- Settings now explains which folders each Claude integration can trust. Restart with explains what to do when the model
  or effort cannot be changed there. The wording received a separate review. We checked the updated pictures in both
  themes and closed the reference updates and final line wrapping locally.

Main also gained changes to the review page for completed efforts, follow-up items and Mac update guidance. They didn't
affect Claude. The check inventory and TODO keep both sides.

#### Checks before the first merge

All of these ran on `aec6ebe0a5d29731fc65a852c8a3c9331697e4b6`. The worker ran Ubuntu 24.04 on Linux x86-64 with systemd
and SSH to itself. The Node adapter tests ran locally.

- `python3 -B scripts/claude-host-proof/run.py --driver` passed both isolated driver cases with the real SDK, the local
  scripted provider and external networking disabled. Run `cffa8feb-c8fa-4aed-b701-872386067eae`.
- `python3 -B probe404.py` (private desktop probe, supplied as inline Python) passed locally on the worker and over SSH
  to that worker. With the stand-in adapter, enabling Claude created exactly one session. The first Guarded prompt got a
  visible reply. The SSH launch restored the chosen endpoint and token after shell startup and showed the reply. Run
  `9377a6ad-60d3-4680-a0e0-b40e9fa98139`.

`cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm -p farhelm-proto -p farhelm-gui -p farhelm --lib --bin farhelm -E '<focused selection>'`

The Rust selection passed all 2,344 selected tests. These covered Claude's `/clear`, Restart, consent, trust, a new
managed checkout, symlinks, a trailing slash on a folder alias and regressions for terminal Claude, Codex (Farhelm) and
Antigravity (Farhelm). No selected test skipped at runtime. Run `6654c5e5-d704-4baf-8b06-c98fc82d50e0`.

- `node --test crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs` passed all 47 adapter tests. Run
  `70c451b3-e418-49d6-a0bc-cf5146a41d7c`.
- `python3 scripts/check-gui-goldens.py --jobs 16` passed all eight comparison jobs. The local collector stopped early.
  The worker completed the run and its saved output confirmed all eight results. Run
  `3aa3f82f-8ff8-418f-aecc-5c8fea1013ce`.
- Spec routing, test delay rationales, agent instructions, TODO, changelog, Rust and Markdown formatting and whitespace
  checks passed. The spec checker reported 370 warnings and the instruction checker reported two existing heading
  warnings. No new routing warning blocked the changes.

#### Checks on the final PR head

Each squash merge changes the parent of the remaining PRs. Before merging
[#7484](https://github.com/scode/farhelm/pull/7484/changes) we ran the same required checks again on its exact head,
`00d30704d630e9874de64bcc4eac93c9ec5cddf2`.

- Both isolated SDK driver cases passed. Run `1aeec3db-e6e4-4b62-ac1c-00a47fb07a7a`.
- Both desktop launches passed with the stand-in adapter, locally and over SSH. Run
  `9988d35a-eaa7-467a-9b64-9cc3e05720f4`.
- All 2,344 selected Rust tests passed again, including the scenarios listed above. No selected test skipped. The worker
  finished after its local connection closed. We verified its revision, exit status and complete output. Run
  `2e51dfab-5c1c-4252-b4c4-c6d41b20744d`.
- All 47 Node adapter tests passed. Run `12105092-c5de-42a4-81d9-100f2f6e3812`.
- Static checks passed again with 370 spec warnings and no agent instruction warnings. We reused the screenshot
  comparison because no rendering code, assets or references changed. A change to the landing helper on main sped up the
  claim check and left the product unchanged.

After all 68 merges, main at `8a609aff58a320743a42720e738552d83c95797a` matched the tested final tree exactly.

#### Earlier checks

- A compile-only test build on `683983f609819d587ffa2b179427669611c25aae` exposed a missing folder in a Restart fixture.
  We corrected it and rebuilt. An earlier warmup was interrupted and supplied no test evidence.
- The initial focused Rust checks passed 46 tests on `ff1e278d2a7e2a1fe115b182084288c5b36f353c` (run
  `1e90bdd2-0d9e-4764-966d-1fd2a7178e32`) and 2,328 on `44984135ad5202435a99ff17bb766629e7b4c53e` (run
  `f72c18fd-0037-47d4-a2dd-3bda35d8e86e`). The later selection above supersedes both.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` passed on `4d79e4027a67c4e689cf1a02786c1e3ca6693c52` (run
  `b0716f5d-1634-4fdb-b14b-f1e6c6f47831`, 80 changed pictures) and `cce98ce0a5b17c6115974a7fdb96ecb724fe9352` (run
  `83a78e81-7b7c-45f6-9ad2-f7d0c95c0a44`, two Settings pictures). These established the references for the separate
  comparison above.

The focused checks cover the changed integrations. We skipped the full workspace suite, hosted CI and paid live-agent
tests. We didn't use the maintainer's installation.

#### Where the rebase needed judgment

This was the only plan in the round. Main had changed how Farhelm confirms destructive actions, handles unfinished
messages, checks the host and displays permission requests. The conflicts and the changes that merged cleanly needed the
same checks.

- Restart keeps main's check for work before approval and the supervisor's final check before stopping. A recovered chat
  can reconnect and report that it is working even if checking the saved Claude conversation fails. The same session,
  connection, launch settings and folder must still match after approval. Allowing the SDK grants no permission to stop
  work.
- The launcher checks the host before it offers Claude, even when the press also chooses a model. It keeps main's
  protections against changing the target or granting more access between drawing the button and acting on the press.
  Replace also checks the resolved folder. A new recovery copy during account setup requires a fresh press.
- Settings keeps the reason a save failed. The list of agents that can report waiting for input now includes Claude
  (Farhelm) alongside terminal Claude. Alerts still distinguish those waits from an agent reporting a block.
- Voice keeps main's protections for an editor locked by Replace. Neither starting dictation nor sending a kept
  recording is available for Claude (Farhelm). Supported destinations still check attachment space and retain audio they
  cannot deliver.
- The shared agent pane keeps main's blocking questions, text input and undo behavior, and history recovery during
  Replace. Recalling a message preserves whether another agent supplied it. Claude model and effort changes still point
  to Restart with…, and typing a slash alone cannot select Clear.
- The supervisor keeps main's transcript limits, startup warnings, stop checks and terminal recovery. Claude uses its
  own rules for prompt echoes and saved conversations. A missing Claude conversation points to a new session so Replace
  won't discard the old history. The readiness check and launch now agree on terminal environment variables even after
  shell startup.
- Main still used protocol 129 and helm schema 120. The stack's protocol versions 130 and 131 and helm schema 121 were
  free. The supervisor schema stays at 47. Protocol 131 also tells a reconnecting desktop when an independent reset
  opened the current conversation. The desktop returns messages held for a different Clear instead of sending them
  there.

#### What remains unproven

These checks do not establish real-account behavior, how live Claude subagents behave, whether the safety check in
Guarded mode works in practice, or operation on session hosts other than Linux x86-64.

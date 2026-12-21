### What this was about

After stepping away from an Antigravity (ACP) session, you could see a reply without knowing how recently it arrived or
how much time went into the work. Each completed reply block now ages from the last text in that block, as you chose
during planning. Hover over the age for the exact local time. Later work leaves that age alone.

### Things you should know

- A turn includes the time spent waiting for you. Two tools working for the same ten seconds add ten seconds to the
  turn. Expand a group of reads to see the individual durations. Live and finished durations use the same minutes and
  seconds format, adding hours as needed. An ordinary turn with a known duration ends with a “Turn complete” row.
- The approval bar shows how long the agent has waited for your answer. Its record shows the final wait, including when
  the request was withdrawn. Updating a time leaves the highlighted choice and the protection against answering too
  quickly intact. Copying includes the displayed times. A screen reader can read the counts on demand without announcing
  each tick.
- The supervisor records when it sees live events. A reconnect preserves the observations it can recover. Replaying
  older messages supplies no new times. A turn that lost output loses its duration. A tool first seen finished or
  missing its start gets no duration. At the approval size limit, keeping the exact request takes priority over showing
  a time.
- Protocol 109 requires matching peers. As agreed, older checkpoints remain readable, but Farhelm discards their turn
  finish times because a reconnect may have supplied them. Format 5 adds the pending approval time to saved driver
  state. Tool times depend on the retained transcript. The supervisor takes no final checkpoint on orderly stop, so
  recent observations can disappear.

### Open questions and possible follow-ups

I recommend one opt-in trial with a real Antigravity session before planning direct Codex support. Run parallel tools,
let one command fail, answer an approval and reconnect. Check whether a reader can pick out the current operation and
what needs attention. The tests show that a reply can finish well before its turn and that a missing finish is different
from a zero-second result. Only the live trial can tell us whether the agent supplies useful events often enough. It
needs separate approval because it spends a vendor turn.

Keep delegation visible as a tool call. The existing investigation found no reliable way to recover which children are
still working. A timer cannot fill that gap. Revisit pinned rows when the agent documents current child state and
recovery.

### Pull requests

- [#5855](https://github.com/scode/farhelm/pull/5855/changes) records live observations and restores known times.
- [#5857](https://github.com/scode/farhelm/pull/5857/changes) tracks separate spans and preserves selections as replies
  gain ages.
- [#5858](https://github.com/scode/farhelm/pull/5858/changes) displays the times and makes them available to copy and
  screen readers.

### Checks run, reused and skipped

Linux runs used the test recorder and pinned Cargo Nextest with retries off. These are focused selections, with
overlapping coverage.

- Protocol and client tests passed (44, `397e097b-b83b-40f9-b66f-c3a2528624f1`). Supervisor tests passed (376,
  `26c9cacf-e4a7-47fa-866d-0fe1c626267c`), including checkpoint adoption by a running host. Formats 1 through 4 kept
  their original binary fixtures.
- Direct-agent end-to-end tests used simulated agents (30 selected, `0c10e971-a48b-415d-bef2-f9d963e0914a`). The zsh
  login check initially skipped because zsh was missing. It passed separately with an isolated shell
  (`70aa8e2a-01f9-4742-997f-e935292d33e4`). These runs used the first draft on `303f41e2cfdd` (source fingerprints
  `3360398e4289` and `a953221b40b7`). The later desktop changes and the distinction between ordinary warnings and lost
  output leave those normal session and login paths unchanged.
- The desktop selection on `02287234c3d6` passed (557, `c8aba14f-9eca-42dd-bfb8-d377b96a936e`). All four screenshot
  comparison jobs passed on `59fa8e060722` (`1da442fd-54f8-4f10-af3f-83f44cd4c0c1`). Those scenes cover shared controls.
  None renders the direct transcript, so the later retirement and clock changes there left that coverage intact.
- The recorder found all 20 requested runs. Two builds interrupted during the pause had incomplete reports. Three runs
  failed on test assumptions about synthetic cancellations and journal positions, a dated start and omitted-history
  marker, and keyboard dispatch redrawing before copy. The corrected cases passed individually and in their broader
  selections. No interrupted or failed run counted as a pass.
- GUI Clippy passed on `02287234c3d6`. The subsequent changes handle replay after lost output and have separate runtime
  coverage below. Formatting, crate layering, test-delay rationales, changelog, agent instructions and spec checks
  passed with no new rule warnings. The changes affect the direct stream and its desktop view, so I skipped unrelated
  suites. No live vendor session or platform-specific installer was needed.
- The combined selection passed all 1,030 tests at `8edc1ad06e9f` (`fb58eec6-42bf-4753-8fe5-fd548fe9b184`), including
  replay across a loss. The remaining edits changed only comments and spec summaries.

#### Recorded selections

Each line gives the arguments to `cargo nextest run` (four slots, no retries) or the screenshot command. The IDs follow
in run order within each selection.

- `-p farhelm-proto -p farhelm-helm-client --lib -E 'test(/direct_agent|protocol_version/)'`\
  `397e097b-b83b-40f9-b66f-c3a2528624f1`
- `-p farhelm-gui --lib -E 'test(/direct_agent/)'`\
  `8ecceaa1-43df-4dee-bde0-7d316ab021cb` interrupted, `4cdf797e-97fb-47a8-88eb-8717cee8d957`,
  `0b8599e9-62fb-48d4-a04e-67270eac4e79`
- `-p farhelm-supervisor --lib --run-ignored only -E 'test(/^direct_agent::checkpoint::tests::write_golden_fixtures$/)'`\
  `fc66d222-f037-42d0-ad43-87c967d159f2` interrupted, `878782cc-aeb3-495b-9326-fb47d5f080fa`
- `-p farhelm-supervisor --lib -E 'test(/direct_agent|direct_stream/)'`\
  `af599261-c2cc-4daa-b9a8-3481b17076d3` failed, `26c9cacf-e4a7-47fa-866d-0fe1c626267c`
- `-p farhelm --test e2e -E 'test(/^direct_agents::/)'`\
  `0c10e971-a48b-415d-bef2-f9d963e0914a`
- `-p farhelm-supervisor --lib -E 'test(/::(a_call_started_again_with_its_ending_is_not_cancelled_with_its_turn|cancelling_after_a_mid_turn_prompt_ends_the_carried_commands|carried_commands_keep_their_own_identity_beside_a_colliding_id|format_five_golden_checkpoints_are_adopted|a_saved_switch_cannot_be_ahead_of_its_checkpoint)$/)'`\
  `9ae3191e-cc8f-460e-a958-0aa7cf592a90`
- `-p farhelm --test e2e -E 'test(/^direct_agents::the_protocol_survives_a_login_zsh$/)'`\
  `70aa8e2a-01f9-4742-997f-e935292d33e4`
- `-p farhelm-gui --lib -E 'test(/direct_agent|session_list::age|hosts::progress/)'`\
  `ae3f54d6-5391-4461-b69a-82de7e09c4fa` failed, `414dbecf-66cc-487c-85c6-008a75f90076`
- `-p farhelm-gui --lib -E 'test(/::(a_retired_surface_drops_its_waiting_paste_and_its_clock|a_withdrawn_approval_can_time_the_wait_across_a_cut|a_running_tool_keeps_its_first_start_and_first_finish|sealing_a_reply_preserves_the_selected_text)$/)'`\
  `9280d9f3-2fb3-491b-81cb-7351631ff374`
- `-p farhelm-gui --lib -E 'test(/direct_agent|session_list::age|hosts::progress|ticker::/)'`\
  `f1ff39fb-2152-438b-9df1-a77230a826ba`, `9de5373a-9d14-4d98-92c0-279689f5966d` failed,
  `c8aba14f-9eca-42dd-bfb8-d377b96a936e`
- `python3 scripts/check-gui-goldens.py`\
  `1da442fd-54f8-4f10-af3f-83f44cd4c0c1`
- `-p farhelm-gui --lib -E 'test(/::a_clock_tick_preserves_the_selection_and_copy_uses_the_displayed_times$/)'`\
  `49827002-631d-4140-8217-bbdd84e3d1ee`
- `-p farhelm-gui -p farhelm-proto -p farhelm-helm-client -p farhelm-supervisor --lib -E 'test(/direct_agent|direct_stream|protocol_version|session_list::age|hosts::progress|ticker::/)'`\
  `fb58eec6-42bf-4753-8fe5-fd548fe9b184`

### Review outcome

Each draft received an independent Opus 5.5 high review. The fixes included omitting inferred tool finish times, keeping
a selection when a reply gains its age, and hiding live counts when the view retires.

The full spec review found that a reconnect could restart a timer for work already interrupted by lost output. Farhelm
now marks the existing warning so it can clear activity from before the loss and keep work seen afterward. Two
independent reviewers verified the correction via delta review at `8edc1ad06e9f`. I corrected the summary and comments
locally afterward. Gemini 4 Neon reviewed the in-app wording at `873ee4c3f601` and found no issues.

One earlier limitation remains. If an older supervisor dropped an oversized message mid-turn, restoring that session can
still show an earlier tool or thought as current. Those saved warnings do not identify the loss reliably. Inferring it
from warning text could clear genuine activity. Those versions saved no tool starts, so the desktop cannot invent a tool
duration from them.

### Landing

#### What else landed

This plan was the only one in its round. Since it branched, main gained voice dictation (`voice-dictated-prompts`),
which also works inside Antigravity sessions, plus planning and bookkeeping changes. The landing monitor and an
independent reviewer read the two sets of changes against each other. Three interactions needed handling at landing:

- **Protocol version.** Both plans raised the protocol version from 108 to 109. Voice dictation landed first, so this
  plan now raises it to 110. The executor's report still says "Protocol 109 requires matching peers"; read that as 110.
  As before, a desktop app and helm or supervisor on different versions refuse to connect.
- **The recording timer.** This plan lets the session view tick only every 30 seconds when it shows nothing but reply
  ages. Voice dictation's recording timer had borrowed the view's clock whenever one existed, so dictating beside a
  finished reply would have updated the recording's elapsed time only twice a minute. The view now switches to its
  one-second clock while a recording is listening, and the recording uses that same clock, so its timer counts every
  second without the session redrawing more often. A new test checks that the view holds exactly that one clock.
- **The approval bar.** This plan adds "waiting m:ss" to the approval bar's first line, and voice dictation added a
  recording bar that shares the space with an approval. The label shares the title's line rather than adding one, so the
  space budget voice dictation set is unchanged. No test yet draws the label at the smallest pane size (see "Left for
  later").

#### The landing's spec review

It ran in full on the rebased stack, in three parts, and found no rule change that needed you. Every rule edit matches
the plan's approved list. It asked for the clock fix above and for wording and citation repairs, which the landing made.
A fresh review covered the clock fix; the wording and citation repairs were checked against the rules and code without
another review round (see "Fixes the landing made").

#### Fixes the landing made

- **The recording timer**, described above. This is the one behavior change, verified by a fresh review of the fixes.
- **The protocol renumbering**, described above: the version constant, its pinned test, the protocol history entry and
  the first PR's commit message and description.
- **Rule wording, checked against the rules and code without another review round:**
  - The rule for which tools an Antigravity session shows as still running said only an output gap clears earlier
    activity. The plan's new "output lost" and "turn uncertain" signals do the same, and the rule now says so.
  - The product rule's summary said known times are kept on reattachment. Times observed after the supervisor's last
    saved state are lost on a restart, as the rule's detail already says, so the summary now says the times the host
    retained are kept.
  - The supervisor's list of permanent test fixtures now names the rules behind the plan's hand edits to the older
    saved-state fixtures. Three new code comments cite the rules they restate, and two history entries gained a missing
    colon.
- **The review feedback queue.** An item said long replies, thoughts, notices or prompts full of control characters
  could exceed the size limit for one saved event and be dropped after a supervisor restart. This plan fixed the reply
  case when it made room for the reply's observation time. The landing narrowed the item to thoughts, notices and
  prompts, which remain.

#### Left for later

None of these is recorded anywhere else; ask if you want one.

- No test draws the approval bar's new waiting time in the smallest pane, with or without a recording. The existing
  small-pane tests use requests without a time. The label shares the title's first line, so a failure (the waiting time
  cut off in a very small pane) is unlikely; the reviewers proposed the test as optional, and adding it would have meant
  another round of layout checks.
- Reviewers suggested optional tidy-ups: citing a few more existing tests in the rules they check, two rule citations
  missing from the protocol module's list, and mentioning the new "output lost" notice in the protocol 110 history
  entry. The landing monitor left these out rather than reopen the stack after its final checks, since citation-only
  edits would have meant another round of checks. None makes a rule untrue; the protocol 110 history entry is incomplete
  only in not naming the "output lost" notice.
- The plan said no release note was needed, but the executor added a user-facing entry (reply ages and turn, tool and
  approval times in Antigravity sessions), as every `feat` change must. Release curation decides whether it stays.
- Code plans may not edit the docs pages, so describing reply ages and elapsed times waits for a docs refresh.

#### Checks

Checks run now, on the rebased stack on the latest main. The first set ran on the rebased stack before the landing's
fixes; the GUI suite and Clippy ran again after them, since the clock fix is the one code change.

- On an arm64 Linux test machine, `cargo clippy --locked --workspace --all-targets -- -D warnings` passed, before and
  after the fixes.
- On the same machine, `cargo nextest run --locked -p farhelm-gui --lib` passed 4669 tests before the fixes (run
  45d52a7d-5373-487f-8e11-305ae53a70a1) and 4670 after them, including the new clock test (run
  a173e468-e5c1-4d97-b810-ee6b445bae75), each with 4 skipped by design (golden generators that run through the golden
  script instead).
- On the same machine, `cargo nextest run --locked -p farhelm-supervisor --lib` passed 2140 tests, 12 skipped by design
  (run 52cac9eb-6cdf-4c2b-92a6-377d344b6cce). The executor had run only the direct-agent part of this suite.
- On the same machine, `cargo nextest run --locked -p farhelm-helm --lib` passed 2303 tests, 2 skipped by design (macOS
  provisioning tests that need a real Mac); its version-mismatch tests follow the protocol constant (run
  6b7ab15d-aefc-47a3-95d6-056dd899c447).
- On the same machine, `cargo nextest run --locked -p farhelm-proto -p farhelm-helm-client --lib` passed 487 tests, 1
  skipped by design, including the pinned protocol version test at 110 (run bf4c9838-f3a2-48cb-8481-69af66e07e6d).
- On the same machine, the end-to-end direct-agent tests and the test that a peer one protocol version behind is refused
  (`cargo nextest run --locked -p farhelm --test e2e`, filtered to the `direct_agents::` tests and
  `a_peer_one_protocol_version_behind_is_refused_before_it_can_attach`) passed 31 tests through a real supervisor (run
  11c9253e-007e-4626-ba62-50c79607539f). The login-shell check skipped itself because the machine has no zsh.
- Locally, `python3 scripts/check-gui-goldens.py` passed without updating any image (run
  34eb7975-3b02-471b-858f-1aacd0c9ade5).
- `cargo fmt --all -- --check`, `python3 scripts/check-test-sleeps.py` (no unexplained delays),
  `python3 releasing/check-changelog.py format`, `python3 scripts/check-agents-md.py` (no errors; one pre-existing
  warning about a heading cited from the triage archive), `python3 -B scripts/spec-for check` (no errors),
  `python3 -B scripts/todo-picker.py check` and `dprint check` on the changed Markdown, TOML and JSON files passed,
  before and after the fixes.

After the merge, the landing monitor confirmed that main matches the final checked tree outside the plan queue's own
files.

Reused: the executor's login-shell end-to-end check (run 70aa8e2a-01f9-4742-997f-e935292d33e4, on its first draft at
303f41e2cfdd), because the test machine has no zsh. Its coverage still applies because neither voice dictation nor the
landing's fixes touch how a session starts through a login shell. The landing reran in full the suites of the executor's
other focused runs.

Skipped: the full workspace suite and the desktop app's own crate tests. The plan and the landing's fixes change the
protocol, supervisor and GUI crates, whose suites ran in full here, and the desktop app's crate has no code that depends
on the protocol version. On-demand CI was not run; landing does not require it.

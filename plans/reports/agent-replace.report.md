# Let an agent replace another session in place

## What this was about

Switching several sessions to a different agent used to mean opening Replace with… yourself for each session. An agent
can now run `farhelm agent replace --session ID` for each one. It starts fresh in the same folder on the same host,
keeping the managed checkout, group, pin and mute. It then deletes the old session. Use Restart if you want to keep the
conversation or Clone if you want both sessions.

## Things you should know

As requested, each replacement has its own approval unless an existing host permission covers it. There is no batch
approval. The asking session can't replace itself. A running program or open terminal needs `--stop-if-running`. An
agent in a session's own sandbox or container can replace only another session inside it.

- With no launch flags, Replace reuses the saved launch, even if you change the title or give a first message. The
  host's current folder trust setting applies. A template or launch flags describe an entirely new launch. Give
  `--permissions` explicitly to avoid switching to a different default. A host that asks before YOLO refuses agent
  requests for YOLO or command launches, even copies.
- Deleting the original removes its saved output and the option to resume it with Restart. The approval dialog warns
  about unsent text this window knows about. Automatic approval skips that warning. Text typed after approval can also
  be lost.
- Farhelm checks whether it can delete the original before starting a replacement. A new tab or command can still
  intervene afterwards. When the new session exists but removal failed or is uncertain, the command reports both IDs and
  the notices bell tells you what happened. Check `farhelm agent sessions` before retrying a lost reply. The original
  session can still be there even though its replacement started.
- A failed launch can leave a second session listed for inspection or cleanup. In that case keep the original and
  inspect the new session. Farhelm reports both IDs and saves a warning even when the command returns promptly.
- If Restart with… changes the launch being copied, Farhelm refuses before starting or, if the change comes later,
  leaves both sessions. While your own Replace is pending, the chat editor stays read-only. An agent's warning doesn't
  restore editing. If your request fails, you can edit again when the app gets that result.
- Update the helm and supervisors together. Protocol 134 prevents an older supervisor from skipping the source and
  launch checks.

## Open questions and possible follow-ups

The app's own single and marked replacements can still start a second session before discovering that the first can't be
removed. The approved scope kept those flows unchanged. The existing review item now covers just the app.

The next docs refresh should cover the case where a failed launch leaves a new session listed and the bell warns even on
a timely reply. The session list page covers delayed reports. This plan leaves website pages to the separate docs
refresh.

## PRs

- [#7558](https://github.com/scode/farhelm/pull/7558/changes) checks the old session before starting the new one.
- [#7560](https://github.com/scode/farhelm/pull/7560/changes) shows the new launch and the consequences of deletion in
  one approval dialog.
- [#7563](https://github.com/scode/farhelm/pull/7563/changes) adds the command, checks the approved launch again at
  removal and reports which sessions need attention.

## Checks run, reused and skipped

The Linux tests used simulated agents and ordinary test hosts. The supervisor checks covered the source before launch
and again at removal, including a changed launch, redirected folder, an active agent command and unfinished cleanup. The
command tests covered permissions, stale approvals, partial results, lost replies and refusal of a peer one protocol
version behind.

The first combined command run (`9c79a94f`) caught a reference to a retired agent in the launch instructions. After
correcting it I reran the failing test and all 618 selected tests (`d0e79688`). All passed. The retained-session changes
passed 644 tests (`40a729ff`). After adding the launch comparison, all 893 selected tests passed on `3dd4eca6` (run
`8eefa955`). The later notice changes did not affect supervisor admission, removal, relay or CLI behavior.

All 1,133 selected GUI, helm and protocol tests passed on `46a24b1f` (run `89806b17`). They cover drafts, approvals, the
editor lock across a timeout and the two notices arriving together. I reused the GUI results because only comments and
command messages and their checks changed afterwards. The final command and supervisor selection passed all 900 tests on
the same tree as `9edc8373` (run `ce9fd639`).

The commands below ran through the test recorder on Linux with four nextest slots and no retries. The selections
overlap.

```sh
cargo nextest run --locked -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --bins --test agent_cli --test e2e -E 'test(replace) | test(delete) | test(request_mode) | test(failed_creates::) | test(request_modes::) | test(a_create_reply_of_the_wrong_variant_is_reported_as_sent) | test(protocol_version_is_pinned) | test(agent_requests::) | test(agent_relay::) | test(yolo_guard::) | test(approvals::) | test(agent_launch::) | test(panic_fallback) | test(oversized_answer) | test(a_peer_one_protocol_version_behind_is_refused_before_it_can_attach) | binary(agent_cli)'
cargo nextest run --locked -p farhelm-helm -p farhelm-gui -p farhelm-proto --lib -E 'test(replace) | test(notices::) | test(approvals::) | test(direct_agent::tests::undelivered) | test(each_permissions_help_follows_its_switch) | test(every_trust_switch_says_which_launches_it_covers) | test(agent_requests::) | test(session_list::lifecycle_tests::)'
cargo nextest run --locked -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --bins --test agent_cli --test e2e -E 'test(replace) | test(delete) | test(notices::) | test(agent_requests::) | test(agent_relay::) | test(yolo_guard::) | test(approvals::) | test(agent_launch::) | test(panic_fallback) | test(oversized_answer) | test(a_peer_one_protocol_version_behind_is_refused_before_it_can_attach) | binary(agent_cli)'
```

Whitespace, Rust and Markdown formatting, instruction links, test delay rationales, TODO structure, changelog format and
spec checks passed. The instruction checker still warns about two references in the approved goal. The spec checker
reports 377 warnings, including two new flags for “no longer” in approved descriptions of current behavior. I skipped
live vendor sessions, which need separate authorization, and unrelated platform and installer suites. The tests exercise
these paths with controlled agents so they can reproduce timing and lost replies.

## Review gate

Each PR had an independent Opus review. The combined stack passed spec review after corrections verified by follow-up
reviews. The last pass found no remaining behavior issues. I corrected two stale comments locally. The Gemini wording
review led to eleven edits, including clearer instructions for recovering from a lost reply after a title change and for
keeping the original when a failed launch leaves another session behind.

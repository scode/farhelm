### What this was about

A prompt saved on Windows could fail before an agent saw it. Trying to start a second supervisor could produce a
read-only warning and a reference to an internal document. A timeout listing hosts, sessions, agents or templates could
leave the caller wondering whether it was safe to ask again.

### Things you should know

The CLI converts Windows and older Mac line endings to single newlines in `--prompt-file`, including standard input. The
raw file still has a 64 KiB limit, and its contents must be UTF-8. Approvals and retries use the same converted text.
Inline prompts keep their existing validation.

If another supervisor answers for the state directory, startup now stops before opening the store. The refusal names the
directory and points to the app to check the connection. A listing timeout now says nothing changed and gives retry
advice. Actions with possible side effects, including opening a URL or sending a notification, keep their uncertainty
warning.

The first handoff stopped because a question in another queued plan mentioned a rule still in draft. The landing monitor
directed a rebase after [the checker fix](https://github.com/scode/farhelm/pull/7373/changes). The normal check passed
without an exception or edits to that plan.

### Open questions and possible follow-ups

On Unix a prompt file can already have a name containing bytes that are invalid UTF-8. Farhelm opens that exact path
even though its general path rule calls for refusal. The file contents still have to be valid UTF-8. I recommend a
separate decision on whether to reject such names or allow local prompt sources as an exception. Rejecting them here
would break previously usable file paths in a change about line endings.

The three findings and the completed TODO are gone. The user experience effort has no unplanned or stale TODOs. These
fixes support keeping retry advice specific to the operation. I recommend continuing the existing queue and limiting new
planning here to the filename decision.

### The PRs

- [#7369](https://github.com/scode/farhelm/pull/7369/changes) accepts Windows and older Mac line endings in prompt
  files.
- [#7377](https://github.com/scode/farhelm/pull/7377/changes) explains duplicate supervisor startup and when a timed-out
  listing is safe to retry.

### Checks run, reused and skipped

The rebase onto d45b341e preserved both patches exactly. Main changed planning instructions, queue records and how the
spec checker handles queued questions. The stack removes a stale exception in a different part of that checker. No Rust
code, dependencies, wire versions or schemas changed on main.

- Reran `python3 -B scripts/spec-for check` (zero errors, 365 warnings) and `python3 -B scripts/test-spec-for.py` (245
  passed) to verify both changes together. Also checked formatting, whitespace, TODOs, changelog fragments, agent
  instructions and test delays.
- Reused recorded Rust tests from the original stack. At c6b3fe04 five prompt file and stdin tests passed
  (e5a5c933-7557-47f5-b784-d6db5837beac). An earlier invocation rejected the job limit before running any test.
- At 8e91b896 the 28 selected startup, ownership, connection and relay checks passed
  (1101fc4e-4b0c-438a-a9f7-72afbfdf9b11). Removing the early return in a temporary build reproduced the misleading
  warning and a schema error (66b6f241-4a74-4880-8c22-700cf0471f77). Five follow-up checks passed after tightening the
  path assertion at 8a995fda (7780bcb2-de9f-4416-9edf-d9eb303c75c1). Two affected timeout tests passed after final
  wording changes at 9592860e (c7db0706-d639-4f78-8848-b1ed3918e20e). The prior executor reported no runtime skips and
  only existing warnings from Clippy with `--all-targets --no-deps`. The handoff log records selections and run IDs,
  without the exact test filters.
- Skipped a repeat Rust build and broader suites because the rebase preserved all tested runtime code and fixtures. The
  independent checker changes were the only executable overlap.

### Review gate

Both drafts received separate Astra Medium reviews. The first passed cleanly. The second led to clearer comments and a
more precise assertion about the startup error. The single Gemini 4 Neon High review led to splitting the timeout advice
into three sentences. The wording survived the rebase unchanged.

The earlier independent spec review used an unpublished revision unavailable here. A fresh full review of
d45b341e..6e0e2b32 covered all three parts. It found no behavior or approval issues. I corrected two comments locally to
distinguish a lost connection from an expired reply budget and explain the separate check for supervisors sharing a
process. The only changes after that review were those comments.

### Landing

The independent three-part review passed without a landing edit. Prompt files are normalized before approval. The
earlier launcher and startup changes on main leave that order and the supervisor ownership check intact. None of the
other plans change which commands can safely be retried. I reused the command-line and relay tests at the revisions in
the report because their inputs, code and fixtures are unchanged.

Two existing issues remain outside this plan. On Unix a readable prompt file can have a name that isn't valid UTF-8,
despite the general path rule. Rejecting those names would change which files people can use. Also, one description of a
dropped connection says every pending request has an unknown outcome. Listings actually report unavailability, as the
more specific rule says. Connection loss is separate from the reply timeout changed here.

This round covers prompts and forms, terminal input and scrolling, Hosts, credentials and sign-in, and command-line
errors. I compared all five stacks with one another and intervening changes on main, independently of a second review
covering the same changes. I kept each plan's removals in the shared task list and effort index.

`python3 -B scripts/spec-for check` passed on the rebased stack. Rust formatting, instruction links, test delay
rationales, changelog format and task assignments passed on the combined tree. Two earlier plans
(save-template-recreated-original and uninstall-manual-advice) cite a missing Testability and tests heading. Neither
plan changed here. The SSH worker was unreachable, so I used x86-64 Ubuntu boats. The recorder ran
`cargo nextest run --locked -p <crate> --lib -E 'test(/<filter>/)'` with four slots and no retries.

- On d16cd5d9 all 3,055 selected GUI tests passed without runtime skips (`farhelm-gui`,
  `direct_agent::|terminal::|voice|hosts::|credential|sign_in`, 256513fa-c585-4b55-aa4d-e867134f603d). Later edits
  affected screenshot references, prose and a helm fixture. Before the fixes,
  `an_oversized_restore_keeps_the_foot_for_other_commands` (758498c0-eff7-4535-95dc-07944af91d20) and
  `a_voice_upload_leaves_enter_to_the_user_for_unknown_status` (aedece79-d5af-42d5-8e3b-c2e9e69442d3) reproduced the
  menu and dictation problems.
- For `farhelm-helm`, `provisioning::|credential_delivery`, an interrupted attempt gave no usable result or recorder ID.
  On 67fc0774, 632 of 633 passed (599973cb-b323-4780-9f95-44f6a3e52d4f). The wake test
  `automatic_updates_wake_without_a_window` passed in isolation (ac1f60a6-953b-4ce5-9944-774c36072886). After isolating
  the first connection in the fixture, all three `automatic_updates_wake|automatic_failed_run_is_not_retried` tests
  passed on a9600db7 (b571e404-16ef-4d3b-8c10-11642faa3194). No runtime skips.
- `python3 scripts/check-gui-goldens.py` caught two empty permission menu changes
  (d1699e25-e864-4123-bc06-7274023e0daf). I inspected both after a full `--update`
  (8b023c25-54c3-428e-82ee-89e23b77ab67). The full comparison passed on ade4819d (2ad95b21-2f36-4b97-93b3-f40146b2e754).
  Only comments and spec text changed afterward.

I skipped the full workspace and on-demand CI. The checks above cover the interactions and landing fixes. The delivery
checks still cover unchanged behavior.

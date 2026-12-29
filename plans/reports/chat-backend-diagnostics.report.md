### What this was about

When a chat agent failed, you could get a generic error without the reason it sent. A long checkout could fill the first
40 startup lines with Git updates and hide a later failure. After startup a crash could leave only an exit status. Color
codes and repeated progress updates made what did arrive hard to read.

### Things you should know

Antigravity (Farhelm) errors now include readable details in the order supplied. Only the numeric error code goes into
the diagnostic log. Ambiguous objects with repeated keys leave the original message in place. Codex still withholds
protocol error details.

As agreed, chat shows startup output until the agent becomes ready. Routine Git updates are quieter. The oldest messages
can still fall out of the transcript during a long checkout or conversation replay. A crash after startup shows up to
500 bytes of recent error output before Exited, when available. Stop, Restart and Delete suppress that notice. If a
failed Restart or Delete leaves the original agent alive after an attempt to end it, this can also suppress a later
crash notice for that run. Output arriving after exit comes too late. A session taken over from an older build can quote
startup lines or lack lines the older build already dropped.

Chat removes terminal formatting and overwritten progress from error and command output. Approvals and diffs keep the
original text. The same command may therefore look different in a permission request. After a supervisor restart, an
Antigravity tool can show codes until the agent identifies its kind again. A partial code at the start of truncated
Codex output can also remain visible.

### Open questions and possible follow-ups

The four reports and their TODO are resolved. I recommend one check next in the user experience effort. Revisit the
separate report about checkout failures that say only that Git exited with status 128. We now keep more of Git's
explanation in chat, but the short failure message still has to work in terminal sessions too. Check where users see the
cause on both surfaces before planning any wording changes. That broader change was outside these four reports.

### PRs

- [#7293](https://github.com/scode/farhelm/pull/7293/changes) shows the details supplied with Antigravity errors.
- [#7300](https://github.com/scode/farhelm/pull/7300/changes) keeps startup output and explains unexpected exits.
- [#7311](https://github.com/scode/farhelm/pull/7311/changes) cleans up terminal formatting in chat.

### Checks run, reused and skipped

On Linux x86-64 the recorder ran
`cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(direct_agent) | test(launch::) | test(spare_take) | test(service::core::host_launch) | test(service::teardown) | test(service::sweep::)'`
with four slots and no retries. All 1,254 selected tests passed without runtime skips on 88c21610feee, the tree of
83d1c3cfc893 (3d997648-be07-4d15-9d65-d96539c51024). After fixing multiline progress handling I reran the same command
filtered to
`test(direct_agent::ansi::) | test(direct_agent::acp::) | test(direct_agent::codex::) | test(direct_agent::runtime::)`.
All 686 passed on 2ab58e21f246, the tree of bdd5563bc260 (baa84863-5344-4b0b-88ca-9e32f0b1c6f6). I reused the other
results because only the display helper changed. The only later edit qualified an existing test call to remove an unused
import. The first startup compile caught missing test fields (75b0f3fa-e1c6-4021-a1eb-9c88a6fc21e6). The next run found
three obsolete expectations about restored startup output and when an error gains its excerpt
(5d083b49-2e58-407b-9697-31423d236ea5). One checkpoint case still failed on the focused rerun
(29af4576-9e00-4e03-8ece-5b89dc9796b7). I corrected the second fixture's expectation and reran it in the five cases
below. Frozen fixtures are unchanged.

Reused the background spare checkout test from
`cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test spare_builder -E 'test(format_fourteen_blobs_match_the_golden_fixtures) | test(settled_host_replay_honors_a_previous_sweep) | test(direct_cache_fetch_is_quiet) | test(adopted_stops_do_not_look_like_crashes) | test(spare_builder_cli_real_clone_scrubs_after_login_and_dissociates)'`
as part of the five passing cases on 2594d15a77fc, the tree of c186b8307fbb (36432817-0a27-4931-a113-25e8266d182c). The
final change leaves background Git alone.

Strict supervisor Clippy stopped on the first of two existing warnings, the size of the chat event enum and an unrelated
Stop test's error assertion. All targets passed with only `large_enum_variant` and `err_expect` allowed on the command
line. Neither finding concerns changed lines. Rust formatting, changed Markdown covered by dprint, changelog, TODO, spec
structure, whitespace and test delay checks passed. The instruction check passed. I reused formatting of documentation
and changelog checks from 83d1c3cfc893 because those files stayed unchanged. I left two pre-existing broken heading
references in other queued plans alone because execution cannot edit those files. The 364 spec warnings concern existing
rules or unrelated files. Review of warnings in touched files found no new issue with this change. Skipped the full
workspace and visual tests because the behavior changes are in the supervisor and the GUI changes only update comments.

### Review gate

Opus reviewed each draft. The fixes include preserving Stop across replay, fitting command output after cleaning it so
long progress updates cannot crowd out the result, and checking the environment at the first process the host starts.
Whole-stack spec review found an unfinished startup line could displace a crash message, an early cleanup refusal could
suppress one, and some controls could be lost. I corrected these and verified them through independent delta reviews,
including the follow-up fix for progress updates after multiline control strings. The final import cleanup was checked
locally. The holistic Gemini 4 Neon High wording review found no issues.

### Landing

All three PRs merged. The round also landed shared-control-feedback and chat-transcript-ergonomics.

Since the work began, main had gained session-list-nav-switcher, which changed the session list and quick switcher, and
mac-second-display-restore, which decides where a Mac window reopens. Neither touches how chat agents report errors. The
merge conflicts were only in the to-do list and in the index of the user experience effort. I kept every removal and
corrected the index's counts.

**What I changed.** No behavior changed. I corrected these:

- **The specification promised too much.** It said that a restarted supervisor (the part of Farhelm that runs your
  sessions on each host) never shows the crash notice for an ending you caused. That holds for Stop. It doesn't hold if
  the supervisor itself dies in the middle of a Restart or Delete, after ending the agent but before saving that. The
  next one can't tell why the agent ended, so the chat can show "Last output before the agent ended". The specification
  now says so. The report's sentence that Stop, Restart and Delete suppress the notice needs the same exception. I left
  the behavior alone because it takes a badly timed supervisor crash and costs one misleading message.
- **Small corrections.** Two tests were missing from the specification's lists of what enforces its rules. Three notes
  about other findings still described the old 40-line limit or the missing error details.

**Reviews.** I read the whole change. Four fresh reviewers checked it against the whole specification, because it edits
security rules, and another compared it with the round's other two plans and with what main had gained. They found the
overstated promise. Fresh reviewers then checked my corrections, and the final version had nothing left to fix.

**Leftovers.** Reviewers found both by reading the code. Neither is on the to-do list, and I recommend no follow-up for
either.

- **A Stop that failed.** Suppose Stop fails and the agent keeps running. If the supervisor then restarts and the agent
  later crashes, the chat shows no last output, because the supervisor still has the Stop on record. The report mentions
  this kind of gap only for Restart and Delete. I left it because it needs three rare events, and the plan chose to rely
  on that record.
- **A new startup message.** To keep color codes out of the output, chat agents no longer get a terminal type when they
  start. You agreed to that during planning, but the report doesn't mention it. If your shell's startup files run `tput`
  without checking for a terminal, its complaint can appear among the startup messages. It disappears once the agent is
  ready. I left it because it follows from that decision and goes away by itself.

The executor's suggested check of the "status 128" message remains the best next step from this plan.

**Run at landing.** The slow checks ran on Linux cloud machines, because the test worker couldn't be reached. They
covered all three plans together, on the finished version unless I say otherwise.

- All 7,831 of the desktop app's unit tests passed (`6a1e4f5a-6945-45c0-a5f9-887f715e7dab`). Another 28 tests run only
  on request. Most are speed measurements, and a few are parts of the screenshot comparison.
- The screenshot comparison passed (`8a495644-cf4c-45dc-9383-7498bb3250a2`). No executor had compared the three plans
  together.
- All 3,225 of the supervisor's tests and the end-to-end tests for chat, checkouts and launches passed
  (`8ca25aea-b732-4d24-9f5c-c7048fcb8f9f`). One of them skipped itself because the machine had no zsh. It passed in a
  second run with zsh (`2047c98c-87a0-460d-bce3-3ee7ff35a239`). The first run was before my corrections, but in the code
  these tests cover the corrections only added two blank lines.
- I also ran the two tests of the scrolling fix I made to chat-transcript-ergonomics (its own landing notes explain it)
  with one part of the fix taken out at a time. Both failed without the main part. Without the part for output that has
  nothing after it, the test that covers that case failed (`9ee9a0c7-681b-47c3-909b-d12d5b9f98a8`,
  `e2fc2404-fbe2-4e06-a1fe-bf6038739721`).
- The lint passed for the desktop app, the supervisor and the `farhelm` command. I allowed three kinds of warning that
  main already had (`large_enum_variant`, `err_expect` and `cloned_ref_to_slice_refs`), because fixing them means
  changing code these plans don't touch.
- The tests of the script that agents use to drive the desktop app passed, all 98 of them. They also ran before my
  corrections, which don't touch what the script uses. These tests don't keep a run id.
- The specification, changelog, instruction, to-do list, test delay, formatting and whitespace checks passed.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib \
  --test spare_builder --test agent_host_entry --test e2e -E '<selection>'
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(correcting_an_expanded_command_to_failed) | test(a_command_finishing_keeps_the_body)'
scripts/boat/boat-tests.ts goldens --lease <lease> --out <directory>
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings <3 older lints off>
cargo clippy --locked -p farhelm-supervisor -p farhelm --all-targets -- \
  -D warnings <3 older lints off>
python3 -B scripts/test-gui-agent.py
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing from the executor. The tests in the executor's report ran again as part of the supervisor's tests.

**Skipped.** I didn't run the rest of the end-to-end tests, because the change only affects chat sessions and preparing
their folders. I didn't try it against a real Antigravity or Codex. That costs money, and the tests replay their
messages.

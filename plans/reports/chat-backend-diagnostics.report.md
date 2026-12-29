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

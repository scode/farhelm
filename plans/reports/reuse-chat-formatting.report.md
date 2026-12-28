### What this was about

While an answer grows, the chat formats earlier answers again. We tried keeping their formatting and time labels to see
whether typing and scrolling would take substantially less work. I recommend keeping the current renderer. The PR adds a
repeatable measurement and records the results. It changes nothing in the app.

### Things you should know

In a chat with 8,000 entries, reuse cut the amount of text parsed while typing during a reply from about 47 MB to 127 KB
across the replay. Both versions still compared nearly two million rows. Reuse also copied earlier rows.

The CPU readings were inconclusive. The first build in each pair was faster across all eight streaming cases, even after
we swapped which build went first. Typing alone varied from 2.04 to 4.41 ms for the same work. Only the second reuse run
started without a fresh compile. After typing in the long plain chat, reuse took about 7 MiB more resident memory (under
2%). We saw no repeatable CPU saving that would justify that cost.

Selection, reading position, corrections outside the window, approval timing and clock changes passed separate checks on
the experiment. We kept updates immediate. The experiment and those checks stayed out of the PR.

### Open questions and possible follow-ups

Stop this line of work here. The replay cannot tell us how long a keystroke takes to appear on a real display or
separate copying from the work of keeping the reader's place. If a slow interaction turns up, trace that interaction
before planning another change. A single huge answer still needs a full parse because a later line can change earlier
formatting. Changing the parser was outside this experiment.

### PRs

- [#7180](https://github.com/scode/farhelm/pull/7180/changes) measures typing and scrolling in short and long chats with
  and without tables.

### Checks run, reused and skipped

- Ran only selected tests through the recorder with `cargo nextest run -p farhelm-gui --lib --release`. For the
  measurements we added `--run-ignored only -E 'test(/rendering::benchmark_reuse_/)' --no-capture`. All nine cases
  passed in each run, including the final check after review. In order, full, reuse, reuse, full and final run IDs were
  `0d2d244b-1d15-425a-8c2b-b519cb2e14c7`, `50cb0a17-fe61-40e3-98ff-88fcf0bd0abf`,
  `cc2e9707-2d2f-4f1c-813e-085e4212368b`, `3ff9f003-75c4-4f29-890a-298f37cc840b` and
  `f70e62f2-b6bc-47fe-bcf1-f299709d0669`.
- The experiment's `-E 'test(/direct_agent::(tests::reach::|geometry::tests::)/)'` selection passed 14 of 15 in
  `9919a125-8354-43ea-bd0e-fa61301effb3`. One test assumed rows due at the same instant came in a fixed order. Comparing
  all rows per deadline regardless of order passed with
  `-E 'test(/geometry::tests::a_stream_switch_or_rollback_rechecks_the_prefix/)'` on retry
  `e0fb3eca-bcf8-4d21-a4d1-ef2e68c55793`.
- Formatting, diff, TODO and effort checks, agent instructions, changelog format and test delay checks passed. Spec
  checks found no errors. Of 366 warnings, two touched these paths, both unrelated references from the URL and terminal
  specs. Reused the final replay at `d7d6e25aeb80` after a guide-only clarification. Skipped wider suites because only
  ignored benchmarks and notes changed.

### Review outcome

Opus verified the figures. I clarified the timing uncertainty and memory cost, limited memory output to isolated replays
and checked that table cases draw table rows. Whole-stack spec review passed. I clarified which cases report peak memory
in the validation guide. No in-app text changed, so the wording review did not apply.

### Landing

Keeping formatted chat answers cut the formatting work, but the experiment found no repeatable saving in processor time,
so the app is unchanged. This lands only the measurements and what was learned.

This landed last of four plans in the round, after modal-restart-save, session-jump-visibility and safe-session-focus.
Main had also gained the clearer Stop permissions and two fixes for editing prompts since it was based. None of it
affects this change. An independent reviewer read the whole change again and found nothing to fix. The reviewer also
worked out two of the counts in the results from the code, and they matched. I didn't repeat the timings, so they rest
on the executor's runs. Another reviewer compared everything landing together and found no conflict.

I agree with the executor's recommendation to stop this line of work. If typing or scrolling in a chat ever feels slow,
that slow action is the place to start.

**Run at landing, for all four plans together.** All 7,599 unit tests of the desktop app passed on a Linux cloud
machine, because the test worker couldn't be reached (`a196218a-7884-44ac-818c-998753c11728`). Another 28 are marked to
run only on request, so this run left them out. The full Linux screenshot comparison matched
(`d552e738-77b1-4d83-9ec3-30bb57d5eb71`). A lint of the whole project passed on the final code. I turned off three style
rules that earlier landings found main already breaks. The formatting, whitespace, specification, TODO, changelog,
instruction and test delay checks passed.

The screenshot comparison ran before the small landing fix in safe-session-focus. I didn't repeat it, because the fix
changes one condition about where the keyboard goes and nothing that is drawn. The unit tests ran with the fix. I then
corrected its new test and ran the tests for closing a warning opened from an approval again. They passed
(`061c73c1-61f6-4e7f-995a-0d0ebfc9cdef`). Without the fix, and with the check of where focus lands set aside, only the
new test failed, because Enter had sent the answer (`47eceeee-3f05-4136-9848-28922a1ccbb8`).

**Skipped.** End-to-end, helm and supervisor tests, because these plans change only the desktop app. The chat benchmarks
weren't repeated. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(card_warning)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```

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

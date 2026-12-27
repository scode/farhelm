### What this was about

In Checkout Trash, the help for **Delete permanently** promised to delete every folder, even when Farhelm had only
unchecked entries. It also referred to several folders when there was just one.

### Things you should know

For one host or all hosts, the question and button help count checkouts and unchecked entries separately. Farhelm
deletes only folders it can verify. An unchecked entry can disappear from Trash while its folder stays on disk. Both the
question and the help warn that deleting a folder permanently loses any uncommitted or unpushed work in it. The counts
stay fixed while the question is open. What gets deleted hasn't changed.

### Open questions and possible follow-ups

The session list guide says deleting a single checkout skips confirmation. The app already asks. Correct that in the
next docs refresh. This plan covers bulk deletion wording, and code plans leave website docs to a separate pass.

### PRs

- [#6985](https://github.com/scode/farhelm/pull/6985/changes) Clarify which folders Trash can delete.

### Checks run, reused and skipped

All 87 selected Trash tests passed on Linux at `9f9ccb27` (run `173675b8-3b1e-47aa-af25-98b17d838c9f`). The recorder
rejected an earlier invocation with `-j` before running tests. The full screenshot update at `50b6bfdc` (run
`a84ffacb-28a1-42ad-a0ec-635f053bccc9`) changed only the two expected questions in light and dark themes. I inspected
all four and published the references. Later edits to tests, comments, the changelog and the names of the two groups of
text in the code left the rendered content unchanged. Only a comment changed after the tests.

```sh
python3 scripts/record-test-run.py --kind development --runner nextest --selection 'Checkout Trash' --concurrency 'nextest default' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(trash::)'
python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16 --update
```

Formatting, TODO, changelog, test-delay and spec checks passed. The spec checker still warns about an unrelated link to
TODO.md. I skipped the full workspace suite because these edits leave deletion, storage and host communication alone.

### Review gate

Opus high found four minor issues. I corrected the release note, added coverage for multiple unchecked entries, named
the question and help fields and clarified the comments. The full spec review found an outdated explanation of text
wrapping. I removed it and verified the correction locally. Gemini 4 Neon found no wording issues.

### Landing

The full independent spec review and the cross-plan review found no conflict.

Checkout Trash uses the same list of targets for the question and button help. The confirmation for deleting interrupted
sessions that landed on main and this round's wait for a missing container concern different actions. Neither changes
which folders Checkout Trash can delete. Chat file checks and quick switcher selection don't affect those targets
either.

The aarch64 test worker passed all 3,986 selected tests on the combined tree at `4db08880` with no runtime skips.
Recorder run `c1a27656-b6c0-40b1-8f04-2aa1350c9da5` ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib -E 'test(/direct_agent|file_link|quick_switcher|session_list|trash::|templates::|podman|container|launcher::/)'`.
The fixtures cover the shared selection, cancellation and cleanup paths. I skipped live agents and the full workspace
because the changes stay within those paths and the rule lookup tool.

`python3 -B scripts/spec-for check` passed on each rebased plan (382 warnings on the first four, 376 on the last). The
combined tree passed all 239 tests in `python3 -B scripts/test-spec-for.py`, `git diff --check`, `dprint check` on
changed Markdown, `cargo fmt --all -- --check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and
`python -B scripts/check-test-sleeps.py`. I reused these results where only plan bookkeeping changed.

The full desktop screenshot comparison passed on the x86_64 boat at `4db08880`
(`python3 scripts/check-gui-goldens.py --jobs 16`, recorder `a3d04ad1-b57c-4593-9ebe-37007b572daa`). I reused that
comparison after the switcher test edit because neither rendering nor the reference pictures changed. I reran the
formatting, test delay and spec checks on the corrected tree.

### What this was about

Terminal output often showed a valid path that you couldn't open. For example, Farhelm could treat the line numbers in
`src/main.rs:12-58` as part of the filename. It now recognizes the file, even when a table border touches the name. It
also handles balanced brackets in paths like `app/[id]/page.tsx` and recognizes the path after `--out=` in
`--out=/srv/a.csv`.

### Things you should know

Relative links still use the session's starting directory. As agreed in triage, Farhelm leaves the `a/` and `b/` in
printed diffs alone. They could be real directories, and trying both versions would mean checking another file on the
host.

The cursor picks the more legible of its two theme colors against the cell underneath. Text size controls explain when
you've reached either limit. Reconnecting now shows progress, and common signals get an explanation when a terminal
exits. Earlier messages in chat history stay as written.

Dismissing a message about closing a tab lets the close continue. If it fails later, Notifications still tells you. When
you try to add a terminal after the session has ended, the plan called for Restart. Shell sessions don't offer Restart,
so Farhelm points to Replace there. Other sessions may have no saved conversation or may use an agent that Farhelm no
longer supports. The message now says to use Restart if available and points to “Replace with…” to start over. Existing
shell tabs may still work. Choosing “Replace with…” opens a form. Launching from it creates a fresh session, then
removes the old session and closes its tabs. That removes the link to the old conversation in Farhelm. If creation
fails, the old session stays intact. A full disk and a permissions problem now have different explanations.

Failed copies name the file. Save errors say when the problem is on this computer. An interrupted chat upload adds
nothing to the draft. It leaves existing draft text alone. If the session is still available, you can attach the file
again. A request already sent may have left a copy on the host. The notice distinguishes that case from a file that
never left the queue. A failed tunnel open identifies the host and port.

### Open questions and possible follow-ups

This covers the thirteen assigned findings. I recommend one more check before planning further terminal link work. When
an agent prints a link as `#123`, can you copy the underlying address without opening the site? The existing report says
selecting the text copies only the number. This work changes how Farhelm recognizes printed paths and reports file
operations. Copying a hidden web address needs a separate choice of gesture that still lets terminal programs handle
mouse input.

### PRs

- [#7465](https://github.com/scode/farhelm/pull/7465/changes) recognizes printed file paths and strips location
  suffixes.
- [#7471](https://github.com/scode/farhelm/pull/7471/changes) keeps the cursor visible and explains text size limits.
- [#7472](https://github.com/scode/farhelm/pull/7472/changes) explains exits, reconnects and tab failures.
- [#7473](https://github.com/scode/farhelm/pull/7473/changes) identifies failed transfers and tunnel destinations.

### Checks run, reused and skipped

The recorder ran these selections with `cargo nextest run --locked`. Counts overlap.

- `-p farhelm-grid-model -p farhelm-gui -E 'package(farhelm-grid-model) | test(/^terminal::/) | test(/^session_pane::header_tests::/)'`
  passed 1,051 tests on `5487cd2d` (`73aad108-9e01-4e06-b35e-c61a0cabdb94`). I reused grid and header coverage because
  the subsequent correction to the first PR only changed a specification example.
- `-p farhelm-supervisor -p farhelm-gui --lib -E 'test(/^terminal::/) | test(/^session_list::/) | test(/^direct_agent::/) | test(open_tab) | test(/host_terminals::/) | test(/direct_agents::/)'`
  passed 4,564 tests on `3a8e013c` (`e91ea638-37d6-4d38-92ba-928c2874e0d5`). I reused session list and unaffected
  supervisor coverage and repeated the affected tests after review.
- `-p farhelm-gui -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --test e2e -E '(package(=farhelm-gui) & (test(/^terminal::/) | test(/^direct_agent::/))) | (package(=farhelm-helm) & (test(/^downloads::/) | test(/^tunnels::/))) | test(tab_record_failures_keep_the_actionable_cause) | test(a_refused_close_advises_only_a_delete_that_would_end_the_tab) | test(opening_a_tab_) | test(discarding_a_failed_tab_names_both_leftovers)'`
  stopped during compilation with exit 143 (`cb707274-91cc-493c-b242-3a6ee0970681`). On the same revision, `c957f810`,
  the tree of `30493428`, the retry with two build jobs passed all 2,378 tests (`a88735c2-90be-48e3-b76b-b04ba48e0092`).

- `-p farhelm-gui -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/^terminal::attached::/) | test(/host_tabs::/) | test(opening_a_tab_)'`
  passed all 314 tests on `a28756fe` (`f1101529-50a7-40c9-adbf-51106bb239ca`), including the exit line's accessible
  name, the reasons for launch failures and the recovery advice.

- `-p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(opening_a_tab_) | test(/host_tabs::/)'` passed 40 tests on
  `6ef2a99b` (`63c4401b-2f39-4523-9368-5e5e91b6e415`) after correcting which recovery action to use.
- `-p farhelm-gui -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --test e2e -E '(package(=farhelm-gui) & (test(/^terminal::/) | test(/^direct_agent::/))) | (package(=farhelm-helm) & (test(/^downloads::/) | test(/^tunnels::/))) | test(/host_tabs::/) | test(a_refused_close_advises_only_a_delete_that_would_end_the_tab) | test(opening_a_tab_) | test(discarding_a_failed_tab_names_both_leftovers)'`
  passed all 2,409 tests on `b5e55a0b`, the tree of `352c8abd` (`9011dbc7-59b2-40b8-9476-78fe21507bbd`), after the
  wording review.

No selected tests reported runtime skips. These runs used Linux, so they didn't exercise the Mac permission hint. An
earlier build to warm the cache stopped when files changed during sync and its retry stopped with exit 143. Neither
counted as validation. Rust and Markdown formatting, GUI lints, test delay, specification, task index, instruction and
changelog checks passed. I skipped live agent and provisioning tests because these changes don't change how agents or
machines are provisioned.

The full screenshot comparison passed without reference changes on `c957f810`
(`python3 scripts/check-gui-goldens.py --jobs 16`, `b62296a8-c211-4564-a51f-3a0594f9bd9d`). I repeated the full
comparison on `b5e55a0b` because the exit line now has an accessible name. It passed unchanged
(`968d6ebe-c06a-41b5-bc2b-5af754ff7b54`). Strict workspace Clippy stopped on the unchanged protocol crate's large enum.
The scoped check passed on the same revision and on `03e40db6` after the first review fixes with
`cargo clippy -p farhelm-gui -p farhelm-supervisor -p farhelm-helm -p farhelm-grid-model -p farhelm --all-targets --no-deps -- -D warnings -A clippy::large_enum_variant -A clippy::err_expect -A clippy::cloned_ref_to_slice_refs`.
I reused the scoped lint result because subsequent Rust changes only adjusted messages, passed a subject to the shared
signal formatter and updated the matching tests.

### Review

Individual reviews caught an assignment that could turn part of a URI into a file link, missing error details, the shell
recovery advice and a tunnel notice that could change identity when the list moved. I corrected those issues, tightened
the file link rules and made the transfer tests distinguish the files by name. The four-part specification review found
that screen readers couldn't read the terminal exit line, some launch failures lost their cause, and the guidance
assumed Restart was always available. I fixed those issues and aligned the summaries for exit signals and reconnecting.
Three independent reviewers checked the changes. They found that some older sessions only offer “Replace with…”. I
corrected that wording and the matching assertions and checked the available actions against the recovery card.

The wording review led to eight changes, including distinguishing agent and process exits, explaining immediate shell
exits, and fixing punctuation when a local save and cleanup both fail. A second independent review of the changes
covered the final wording, the new test coverage and all newly implicated rules. All three reviewers cleared the final
revision.

### Landing

I found a way to send Enter to the terminal by mistake. If you used the keyboard to change text size, reaching the limit
dropped focus from the button. Pressing Enter again could run a pending command. The button now stays focused at the
limit and does nothing until you can use it again.

In a narrow pane you can hover over a clipped exit message to read the rest. A signal tells you what the process
received, but doesn't establish what caused it. The message now gives the number and explains the signal without
guessing. A shell tab that exits stays quiet even if Farhelm hears about the exit before the tab disappears. If Farhelm
can't confirm a new terminal started, it now tells you where to look for the supervisor log.

This was the only plan in the round. The Hosts panel and test changes that landed in the meantime didn't change how
terminals get focus or how Farhelm identifies a tunnel destination. I kept both sets of removals from the task lists and
joined wrapped lines in the release notes.

An independent review checked the stack against those changes. Four reviewers checked the rebased stack against the
specifications. Two reviewers checked the fixes, including a correction to which grid rules apply to tab startup. That
review caught the shell tab timing issue. A wording review clarified the signal descriptions. A fresh reviewer checked
both final changes.

I ran `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown,
`python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py`, `python3 scripts/check-agents-md.py`,
`python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format` on `4ad0b8d5`. All passed.
The instruction checker still warns about two unrelated plan references.

I reused the executor's grid tests on `5487cd2d` (`73aad108-9e01-4e06-b35e-c61a0cabdb94`) and download, tunnel and tab
end-to-end coverage on `b5e55a0b` (`9011dbc7-59b2-40b8-9476-78fe21507bbd`) from the `cargo nextest run --locked`
selections above. The path parser, file operations and tab operations those cases exercise didn't change during landing.
I also reused the terminal scenes from `python3 scripts/check-gui-goldens.py --jobs 16` on `b5e55a0b`
(`968d6ebe-c06a-41b5-bc2b-5af754ff7b54`). The changed host screenshots don't affect those scenes, which don't show the
size limits, clipped signal explanation or a closing shell tab.

I skipped another strict workspace Clippy run because the unrelated protocol warning still prevents it from passing. The
Linux checks don't cover the Mac permission hint.

The recorder rejected my first invocation with `-j` before starting a run. With two Cargo build jobs,
`cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib -E 'test(/^session_pane::header_tests::/) | test(/^terminal::/) | test(/^direct_agent::/) | test(/host_tabs::/) | test(opening_a_tab_) | test(/host_terminals::/) | test(/hosts::spawn::/)'`
passed all 3,379 selected tests on Linux (`4a910a05`, the tree of `4ad0b8d5`, run
`8464a49a-afcf-4ada-a901-67407fd8ccd8`). I repeated the specification check after rebasing over queue and report
updates. No code changed in that rebase.

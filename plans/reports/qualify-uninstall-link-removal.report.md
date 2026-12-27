### What this was about

When the Mac installer or uninstaller couldn't lock files, its manual removal steps told people to delete both the app
and `~/.local/bin/farhelm`. That path can hold a wrapper or a link to another installation.

### Things you should know

All three messages now separate deleting the app from removing the command. They say to remove the command only if it
belongs to the installation being removed and to keep other links and wrappers. The warning about the background service
and the steps to reboot without reopening windows still come first.

### Open questions and possible follow-ups

One existing risk remains. If someone runs uninstall from a moved app and the home Applications folder doesn't support
locking, the message still names `~/Applications/Farhelm.app`. That might be another copy. Uninstall removes nothing in
this case, but following the manual instructions could delete the wrong app. A separate fix should name the selected app
instead. This plan explicitly preserved app paths and changed only the command advice.

### PRs

- [#7055](https://github.com/scode/farhelm/pull/7055/changes) corrects the three Mac lock messages and manual removal
  guide.

### Checks run, reused and skipped

- All four targeted tests passed on Linux with four slots and no retries both before and after the wording review (runs
  `abbe4ab4-ac8c-42a7-b149-cd80e4737977` and `e391a47f-3cf5-4655-bff2-6f5ee1f7760a`). They check the three messages,
  including a moved app's escaped path and the underlying error, and the separate older-version fallback.
  `cargo nextest run --locked -p farhelm -p farhelm-supervisor --lib --bin farhelm -E 'test(an_unsupported_volume_refusal) | test(an_unsupported_installation_lock) | test(a_refusal_keeps_its_causes) | test(an_update_below_the_floor)'`
- Formatting, whitespace, changelog, spec and test-delay checks passed. All were rerun for the final wording.
- Skipped native Mac installation and removal. These tests exercise the messages directly and no file operations
  changed.

### Review gate

Opus high found one changelog wording issue, corrected before submission. The whole-plan spec review passed at
`b6d5b38f374a` and flagged the moved-app risk above. The user-facing text review suggested naming the command by path
without mentioning a specific terminal app. That wording correction and the corresponding guide and test updates were
verified locally at `65e8c4aa11a9`.

### Landing

When the Mac installer or uninstaller can't lock files, its manual steps now treat the app and the Terminal command
separately. People are told to delete the command only if it belongs to the installation they are removing.

This was the only plan in the round. Since the work was based, main had gained #7052 (drop the `· exp` mark from the
chat prompt line), #7054 (remember maximizing the window on first launch), #7056 (exit quietly when a reader closes the
desktop license output) and #7057 (clearer failures from the agents' records tool). None of them touches installing,
uninstalling or these messages.

The rebase conflicted only in the TODO list, where this plan and two of those changes had each removed their own entry.
I kept all the removals. Everything else is as delivered, and I made no fixes.

Two fresh reviews ran at landing, and both were clean. One checked the whole change against the product's rules and read
each message as it would print. The other compared it with what main had gained. Neither found another Mac lock message
that still says to delete the command unconditionally.

Three things about this change are left. Some unrelated linter warnings are under the checks.

- The wrong-app risk in the executor's report still stands. If uninstall runs from a moved app and the home Applications
  folder can't be locked, the message names the copy in the home Applications folder. I left it because the plan told
  the executor to keep the app paths as they were. Nothing tracks it yet, so it needs a TODO entry if you want it fixed.
- The messages say to remove the command only if it belongs to this installation, but not how to tell. A later wording
  change could say that it should be a link into the app being removed. I left it because the text follows the request
  as you settled it.
- The website's Uninstall page still lacks the restart step. That was already waiting for a docs refresh, and code
  changes don't edit those pages.

I ran no new runtime tests. The code is as the executor tested it, and nothing main gained affects it. I reused the
executor's final run of its four targeted tests, which passed on Linux (`e391a47f-3cf5-4655-bff2-6f5ee1f7760a`). Three
compare the changed messages with their full text. The fourth checks the separate advice for versions too old to update.
None sets up a disk that can't be locked, and nobody ran this on a Mac.

The executor hadn't run the Rust linter, so I ran it for both changed crates on the test worker (arm64 Linux). It passed
with warnings, all in files this plan doesn't touch and all on main already. Three are in code:

- an error type with one much larger case, in the supervisor's session start code (`large_enum_variant`)
- a needless copy in a shell tab test from #6952 (`cloned_ref_to_slice_refs`)
- a roundabout error check in a session delete test from #7007 (`err_expect`)

The others are notices about an unused workspace dependency and a redundant homepage field in two crates. A strict run,
which treats warnings as errors, failed on the last two code warnings with the first one allowed. The first failed a
strict run when I landed #7054. I left all of these because they are unrelated to this work. They have no TODO entry, so
they need one if you want them fixed.

The spec check reported no errors and 371 warnings, the same as main before this plan. The formatting, whitespace,
changelog, instruction, TODO and test delay checks passed. Main now matches the tree I checked, apart from status
changes in the plan queue. I skipped the other test suites because only message text changed.

```sh
cargo clippy --locked -p farhelm -p farhelm-supervisor --all-targets
cargo clippy --locked -p farhelm -p farhelm-supervisor --all-targets -- -D warnings -A clippy::large-enum-variant
python3 -B scripts/spec-for check --warnings
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed-Markdown>
cargo fmt --all --check
git diff --check <base> <tip>
```

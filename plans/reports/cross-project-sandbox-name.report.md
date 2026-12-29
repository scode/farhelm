### What this was about

If Tensorlake created a sandbox but the reply never arrived, Farhelm could have its name without its ID. If the operator
then switched the API key to another project and deleted the host, a matching name there could cause Farhelm to
terminate the wrong sandbox and lose track of the original.

### Things you should know

Triage chose to make accidental matches much less likely while keeping recovery working when operators rotate keys
within a project. New sandbox names use 12 random hex digits instead of four, giving 48 bits of randomness. The readable
part now has room for 32 bytes instead of 40 to stay within the 63-byte limit. Podman session containers share the
generator. Existing names stay unchanged and recognizable.

### Open questions and possible follow-ups

No decision is pending. A name match still cannot prove ownership. A deliberate duplicate or an accidental match can
still trigger the problem, especially for existing short names. Triage left the lookup policy in place because rejecting
every changed key would also block legitimate recovery after key rotation.

### PRs

- [#7277](https://github.com/scode/farhelm/pull/7277/changes) Lengthen the random suffix on new sandbox and session
  container names.

### Checks run, reused and skipped

- All 36 selected helm tests passed twice, including after strengthening the recovery test. They cover naming limits,
  orphan recognition, Podman storage and key changes. With no recorded ID, the fake provider confirmed that rotating
  keys within a project still finds and terminates the intended sandbox and clears the saved record without disturbing
  the other project. No live cloud resources were needed.
- Reused the second run at `28486e33` because only an archive link and spec review coverage changed afterward. Skipped
  broader runtime suites because the code change is confined to name generation.
- Strict Clippy failed on an existing large enum in the protocol. Checking the helm alone exposed an existing
  `err_expect` warning in unrelated Podman tests. The helm passed with only that lint allowed and dependencies excluded.
- Formatting, changelog, test delay, spec and agent instruction checks passed with existing warnings. Checked only the
  new archive entry for formatting because the rest already has unrelated differences.

The test recorder runs were `ad4ac4c7-7e79-42e4-934b-b3ab89cde4e1` and `71d9cacc-c857-4c79-b561-2b141136d4f0`. Both used
this command.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'sandbox names, rotated keys, orphan recognition and Podman store' --concurrency 'nextest default slots, retries 0' -- cargo nextest run -p farhelm-helm --lib -E 'test(tensorlake_add::tests::names_fit_tensorlake_grammar) | test(tensorlake::hosts::tests::key_tests::) | test(tensorlake::orphans::) | test(store::podman::)'
```

### Review gate

Opus review led to stronger recovery assertions and clearer documentation. Full spec review at `f3f22590` found missing
review coverage for the helm tag and the short suffix shown in the UI. Corrected both and verified via independent delta
review at `919093c8`, including all 44 newly covered paths. No outstanding findings. Skipped user-facing text review
because no in-app wording changed.

### Landing

New sandboxes and session containers get 12 random characters at the end of their names, up from four, so two of them
are far less likely to share a name.

This landed in the same round as replace-readonly-prompt-box, quit-tunnel-warning-timer, rename-preserves-status-loss,
trash-delete-all-snapshot and reboot-during-chat-catch-up. None of them creates or looks up sandboxes. Since the work
began, main had also gained clarified documentation, safer uninstall advice, a template editor fix and last round's five
plans. None of that affects this plan either.

Two independent reviewers checked the whole change again because it guards against ending the wrong sandbox. Another
reviewer compared it with the other plans and everything main had gained, and found no conflict. They found no bug. One
asked for a correction to a code comment that still described the old four-character ending. I made it and checked it
myself.

They noted that a sandbox whose creation is still unconfirmed when you update keeps its old short name, with the old
chance of a match. This is the limit for existing names that the report describes. I left it alone because changing the
name would lose track of the sandbox.

**Run at landing.** I ran the tests and the lint on all six plans together, on Linux cloud machines because the test
worker couldn't be reached.

- All 7,768 unit tests of the desktop app passed (`ebb6f04d-38df-4a05-8251-e5531f6ab1d0`). Another 28 aren't part of a
  normal run and were left out. This ran before I fixed the Enter key in replace-readonly-prompt-box and made small
  comment, test and wording corrections in some of the other plans. After those changes I ran the 2,483 tests for chat,
  dictation, hosts and Trash again, and they passed (`470a9c10-bee9-4958-a3e5-0cf8d8b20685`).
- I added one test and extended another for replace-readonly-prompt-box. Both failed as they should when I took out the
  behavior they check (`cf3004fd-32f8-43d3-9290-b445908345cd`).
- The full screenshot comparison matched, also before the corrections, none of which changes what is drawn
  (`37deb710-26d3-4ced-8c09-e27e7fb789d3`).
- All 2,916 helm unit tests passed, with 2 left out of a normal run (`c48481b8-021a-4fd3-a8ec-001da5401b71`). The
  corrections changed only one sentence of documentation there.
- The 98 checks of the script that drives the app for testing passed on the final version
  (`02ee6ec3-e73e-41f3-82bb-f7b0c9440a15`).
- The lint passed for the desktop app and the helm on the final version. I allowed three kinds of warning that main
  already had, because fixing them means changing code these plans don't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed on the final version.
  The Markdown formatter complains only about older entries in the archive of triage outcomes, which must stay as they
  are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E '<chat, session, hosts and Trash tests>'
python3 scripts/check-gui-goldens.py
cargo nextest run --locked -p farhelm-helm --lib
python3 -B scripts/test-gui-agent.py
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing. The executor's tests ran again as part of the helm's unit tests.

**Skipped.** I didn't create a real cloud sandbox. The tests use a stand-in for Tensorlake, as the report says.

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

### What this was about

On a Mac with no `tailscale` command-line tool on its `PATH`, the helm falls back to the Tailscale app's own executable.
Until now it looked only in `/Applications`. A Mac where the Tailscale app sits in the user's own `~/Applications`
folder still could not connect to Tailscale hosts. You asked for `~/Applications` to be checked too, in the order macOS
itself uses.

The helm now tries the `tailscale` tool on `PATH` first, then the app in `~/Applications`, then the app in
`/Applications`. That is Apple's standard order for application folders: the user's own folder before the machine-wide
one. Tailscale still always runs in its command-line mode, whichever copy is found.

### Things you should know

- If the helm's home directory is unset, empty or a relative path, it skips the `~/Applications` check and goes straight
  to `/Applications`. A relative path would otherwise be resolved against whatever directory the helm runs in.
- One change goes beyond the plan, prompted by the review gate. To decide whether a copy can run, the helm now asks the
  operating system whether it may run that file. Before, any execute permission bit was enough, even one granted only to
  other users. With the new fallback, an app in `~/Applications` that its owner cannot run would have stopped the search
  and hidden a working copy in `/Applications`. The same check now applies to `tailscale` on `PATH`. The terminal host
  already searches `PATH` the same way.
- The change has not run on a Mac. Every test ran on Linux. The new tests feed the helm a home directory and app
  locations directly, so they do not depend on the test machine's own Tailscale install or settings. The code that reads
  the real home directory on a Mac is one line and has no test.
- The unreleased changelog entry for the earlier app-only fix now has a paragraph about this follow-up, so the release
  curation can cite both PRs as one entry. Its user-facing first paragraph is unchanged.

### Open questions and possible follow-ups

- Try it on a Mac with Tailscale installed only in `~/Applications`, and with Tailscale in both folders.
- The spec-compliance review noted an older gap that this change does not touch. A spec rule says a path that is not
  valid UTF-8 is refused with a message naming the path. When the Tailscale executable's path is not valid UTF-8, the
  helm's refusal does not name the path. This is hard to hit on a Mac, whose file systems do not allow such names.
  Adding the path to that message would close it.

### The PR

- PR 1 (#5714): the `~/Applications` fallback, the operating-system check of whether a file can run, tests, the two spec
  rules about finding Tailscale on a Mac, the TODO entry removed, and the changelog entry extended.

### Checks run, reused and skipped

All checks ran on Linux:

- The helm's Tailscale tests, through the test recorder:
  `cargo nextest run -p farhelm-helm --lib -E 'test(ssh::tailscale::tests::)'`. Run b36b6213 passed 14 of 14 before the
  review fixes, run 538a3f88 passed 14 of 14 after them. After run 538a3f88 only a test's doc comment changed.
- `cargo fmt --all -- --check` and `cargo clippy -p farhelm-helm --all-targets -- -D warnings`, both clean on the final
  code.
- The test-sleep check (every delay in the tests has a stated reason), `dprint check` on every changed Markdown file,
  `python3 releasing/check-changelog.py format` and `python3 -B scripts/spec-for check` (no errors).

Skipped: the rest of the workspace's tests, because nothing outside the helm's Tailscale discovery changed. The CI
workflow was not dispatched, so the change has not run on macOS.

### The review gate's outcome

The review gate (a fresh reviewer at the model and effort the plan names, with the test-authoring checklist) found one
problem: the permission check described above. It was fixed. A narrow second round confirmed the fix. Its one small
finding was fixed as well. That finding was a test that assumed the root account can always run any file with an execute
bit, which is not true in some containers.

The spec-compliance review covered the PR and the whole plan in one pass, since this plan has a single PR. It was clean.
Both spec edits the plan called for are in the PR as planned. Every rule the plan said to keep still holds. It found no
other rule that needs a change. Its only other note is the older gap listed above.

The user-facing text review was skipped: no in-app wording changed.

### Landing

#### What else landed

Nothing that could interact with this round. Since this PR's base, main gained only the plan's own queue bookkeeping,
and this was the round's only plan. The PR builds directly on the earlier app-only Mac fix (#5708), which was already on
main when the plan started.

#### The landing's spec review

Skipped, because nothing could have changed since the executor's own review. That review covered this PR in full and was
clean, on a tree identical to the one delivered. This was the round's only plan, main gained only this plan's queue
files since the PR's base, and the rebased diff is byte-for-byte the delivered one.

#### Fixes the landing made

None. The landing's cross-plan review (a fresh reviewer that reads the diffs before anything merges, and runs even when
the spec review is skipped) found nothing to fix. It confirmed that the helm has only one place that looks for
Tailscale, that nothing else in Farhelm searches for it and would need to agree with the new order, that the new check
of whether a file can run matches the one the terminal host already uses, and that both spec rules that named
`/Applications` as the only location were updated, in their one-line statement and in their full text.

It noted two small things for the record, neither needing action. A Linux helm running in a Docker container with an
older default security profile could report Tailscale as "not found", because that profile blocks the system call the
new check uses. The terminal host already carries the same risk, and this search matters mainly on a Mac, so the risk is
low. And the PR's added sentence in the changelog entry's background paragraph, "the app's location does not otherwise
change anything for the user", reads oddly; release curation rewrites that paragraph anyway.

Nothing in the executor's report was made untrue. Its open items stand: trying it on a Mac with Tailscale only in
`~/Applications` and with Tailscale in both folders, and the older gap where a non-UTF-8 Tailscale path is refused
without naming the path.

#### Checks

Checks run now, on the rebased PR, which is the tree that landed:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on the changed files,
  `python3 releasing/check-changelog.py format` and `python -B scripts/check-test-sleeps.py` (322 delays inspected, none
  lacking a rationale).
- On the test worker (Linux): `cargo clippy -p farhelm-helm --all-targets -- -D warnings`, clean; and through the
  recorder, `cargo nextest run -p farhelm-helm --lib -E 'test(/^ssh::/)'` (6bde55d7-2d2d-4245-b04f-3483771eee94, 33
  passed), the helm's SSH tests. That is wider than the report's Tailscale-only filter, since every Tailscale connection
  in that code goes through the search the PR changed. All 14 Tailscale tests are among them.

Reused: the executor's runs listed in the report, made on the PR before the rebase. The rebase changed nothing in the
PR's diff, and main gained only the plan's own queue bookkeeping, so they still apply.

Skipped: the rest of the helm tests and the end-to-end suites, for the report's reasons (the change is confined to how
the helm finds the Tailscale executable, which the tests above cover); and a run on a real Mac, which an unattended
landing cannot do. Every check ran on Linux, so the code that reads the real home folder on a Mac has still not run.

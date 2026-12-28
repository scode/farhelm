### What this was about

Before a setup, Update or Uninstall starts, Farhelm checks the host. Automatic updates could take all four places for
those checks, leaving an action you started on another host waiting long enough to time out.

### Things you should know

All four places stay available for manual checks. Background scans and checks that resume after SSH sign-in share four
places of their own. This keeps the previous maximum for automatic checks and lets a signed-in host make progress while
the scan checks another host. Up to eight checks can now run across the fleet.

A fifth check waits for one of its own kind. Work on the same host still has to take turns. The limits on running the
updates themselves stay the same. Automatic updates normally run one host at a time. A successful SSH sign-in still lets
an update start beside an ongoing one, even when SSH succeeded without a prompt.

### Open questions and possible follow-ups

Strict Clippy still fails on the size of a direct agent message and an error assertion in a Podman test. Both are in
unchanged code outside host check scheduling, so I left them for separate work.

### PRs

- [#7074](https://github.com/scode/farhelm/pull/7074/changes) Keep manual host checks available during automatic
  updates.

### Checks run, reused and skipped

All 40 selected tests passed at `b9a18ef2` (`6e16392c-b02e-41a0-9f64-727a38ecf638`). They covered both limits, releasing
a place after a failed check, keeping it through cleanup when a caller disappears, and both kinds of successful sign-in.
Only a comment and the release note changed afterward.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Provisioning automatic checks, sign-in and run limits' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^provisioning::tests::.*automatic/)'
```

Formatting, whitespace, test delay, instruction and changelog checks passed. The spec checker reported 371 warnings and
no errors. The ordinary helm lint finished with no warning in changed files. It reported the existing Podman warning and
workspace manifest warnings. The strict runs failed as described above. One interrupted collection and one interrupted
sync supplied no passing evidence.

```sh
cargo clippy --locked -p farhelm-helm --lib -- -D warnings
cargo clippy --locked -p farhelm-helm --lib --tests --no-deps -- -D warnings
cargo clippy --locked -p farhelm-helm --lib --tests --no-deps -- -D warnings -W clippy::err_expect
cargo clippy --locked -p farhelm-helm --lib --tests --no-deps
```

I skipped live host updates and unrelated suites. The change affects scheduling inside the helm, and the tests hold
individual checks open to make the waiting order observable.

### Review gate

Opus High found a stale comment and unclear release wording. I corrected both. The test entry points remain test-only so
ordinary callers cannot bypass cleanup. No in-app text changed, so I skipped the wording review. The whole-stack spec
review was clean at `91ff65d2`.

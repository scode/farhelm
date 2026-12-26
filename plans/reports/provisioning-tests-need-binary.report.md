## What this was about

The tests for installing, updating and uninstalling a host could pass on a fresh checkout without doing any of those
things. They looked for a debug build of Farhelm and skipped if it was missing. An old build could also give a
misleading result. As requested, the tests now run as integration tests so Cargo builds the binary they exercise.

## Things you should know

This changes test coverage only. A missing binary fails the test, including when `FARHELM_TEST_BINARY` points to a
missing file. The CentOS check still supplies a static musl build because the runner's ordinary binary won't run there.
Ordinary runs can still skip a case if the required systemd user manager or SSH destination is unavailable. The CentOS
check treats a skip as a failure.

## Open questions and possible follow-ups

None.

## PRs

- [#6750](https://github.com/scode/farhelm/pull/6750/changes) requires a current Farhelm binary in the host tests.

## Checks run, reused and skipped

- Both `cargo nextest run --locked -p farhelm --test provisioning_real` (36b68f68-c0e5-4971-a8d8-546b67325e6b) and
  `cargo test --locked -p farhelm --test provisioning_real` (85108ba2-e345-4025-8c61-b31ee2cad975) passed all five tests
  on Linux. The local systemd and SSH cases ran, as did the live terminal host and missing override tests. These runs
  covered the submitted tree after review changes to the fixture.
- `scripts/test-provision-centos.sh` (5b7fa64a-7f54-4f94-9b9c-ccb54d18dade, inner run
  572dfe25-e35c-40cd-801d-c9082d6f18e2) selected and passed exactly the SSH case on CentOS Stream 9, exercising the
  payload override.
- Reused `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/provisioning::/)'`
  (232bbeee-0f12-4a06-b7bf-2d678e8d2d84). All 561 selected tests passed at 29d96cac. Only comments in the new
  integration test changed afterwards. The Rust test sleep check also passed on retry after a timeout.
- Clippy passed with warnings denied for all targets in both affected crates and separately for the shipped binary. Rust
  formatting, crate layering, shell syntax and ShellCheck passed. The spec and agent instruction checks found no errors
  (381 and 11 warnings respectively). Dprint flagged existing wrapping in unrelated parts of the validation and
  full-suite instructions. I left those paragraphs alone to keep the change scoped to provisioning.
- Skipped the full workspace suite because the targeted tests cover the moved fixtures and production behavior is
  unchanged.

## Review outcome

Opus High found no correctness issue. I used the supervisor's existing session lookup to avoid exposing a database query
through the helm. Both spec reviewers completed their checks. I corrected and verified comments locally about the local
test's Update planner, provisional session status and remote uninstall. No product rule changed. I skipped the wording
review because no in-app text changed.

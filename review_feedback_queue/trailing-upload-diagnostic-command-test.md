# Remote upload failure coverage

Reviewed commit: 6c72113281637e92340f9b0eca67017e61efd1aa

## TLDR

The upload test can miss misleading advice when the transfer itself fails, whether or not the host prints an error.

## Details

The added test's login shell exits before the upload script runs. It checks a startup failure, leaving the actual
transfer result untested both with and without error output.

Later test directly covers remote_put with stderr and startup output. The silent-failure assertion via the other path
remains a separate gap. See `crates/farhelm-helm/src/provisioning/backend.rs`
(startup_output_is_private_on_upload_and_environment_failures).

### Evidence at the reviewed revision

The added test's login shell exits before the upload script runs. It checks a startup failure, leaving the actual
transfer result untested both with and without error output.

Later test directly covers remote_put with stderr and startup output. The silent-failure assertion via the other path
remains a separate gap. See `crates/farhelm-helm/src/provisioning/backend.rs`
(startup_output_is_private_on_upload_and_environment_failures).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/f3` at `crates/farhelm-helm/src/provisioning/backend.rs:4923–4953`.

Source only. backend.rs:4923–4953 exercises remote_put with a nonexistent local file but tests both remote errors via
require_shell. The remote transfer handles a failed command separately around backend.rs:1938. Changing how that path
labels a silent remote failure leaves the test green. Exercise remote_put with a readable local file and a remote
transfer failure, checking the rendered origin with and without stderr.

Suggested bucket: other, test coverage.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.

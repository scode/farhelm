# Setup and uninstall diagnostics still misidentify malformed standard output as host stderr

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

When unexpected output breaks setup, the error sends users looking at the wrong output stream.

## Details

The reviewer traced this behavior to an earlier change, 752a0a621a69a0ecf404960a924c22b177d7f5d7. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 752a0a621a69a0ecf404960a924c22b177d7f5d7. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l8` at `crates/farhelm-helm/src/provisioning/backend.rs:4492–4511,3835–3839`.

Commit `752a0a621a69a0ecf404960a924c22b177d7f5d7` (reach) and c53f555e23262fa99d5b23602127840df05b9708 (uninstall),
pre-existing through 6c72113281637e92340f9b0eca67017e61efd1aa.

Source only. backend.rs:3414 passes output.stdout into parse_reach_output. Lines 4492–4511 send it to
BackendFailure::new as stderr, as does uninstall inspection at 3835–3839. Lines 490–504 always label this nonempty
detail host stderr. Distinguish stdout in the diagnostic source or give it an explicit stdout context with escaped
detail. Check a malformed nonempty answer with empty stderr.

Suggested bucket: other, diagnostic accuracy.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.

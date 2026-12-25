# A failed credential upload to a sandbox or container gives no reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm could not put your GitHub token or endpoint settings on a sandbox or container. The message is "could not
install the GitHub token" and nothing more. A full disk, a dropped connection, a timeout and a permission problem all
read the same, so you do not know what to fix. On an ordinary SSH host the same failure comes with its reason.

## Details

`sync_file` turns an upload failure into the fixed wording through `redacted_reason`
(`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1975-1981`; the agents' settings file at `:2463`).
`redacted_reason` (`crates/farhelm-helm/src/provisioning/backend.rs:425-431`) drops the whole failure except one
session-limit case: the host's error output, which could echo the secret, and also Farhelm's own words about which step
failed and with what exit status. Nothing is logged either. An ordinary SSH host gets the supervisor's reason after a
check that it does not contain the secret (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:2045-2082`).

The behavior is deliberate as far as tests go: `credential_delivery_tests.rs` asserts that upload failures omit both the
context and the error output. Withholding the host's output protects the secret. The step and exit status are the helm's
own and cannot contain it.

Fix: add a fixed, helm-chosen cause where it is known (timed out, connection lost, command failed with a status), and
keep the raw output out.

Confidence: confirmed from source. Suggested bucket: `other`. Possible cover: R-JP9V3 says that steps carrying secret
bytes never include those values. It does not accept giving no reason.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.

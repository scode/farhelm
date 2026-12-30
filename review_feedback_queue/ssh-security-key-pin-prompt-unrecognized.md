# SSH security-key PIN prompts are not recognized as authentication prompts

Reviewed commit: 7c17abd8e6d49e891d069c346e54341da8e4890e

## TLDR

When you enter a wrong PIN for a FIDO2 security key or PKCS#11 hardware token during SSH sign-in and SSH refuses the
login, Farhelm does not report that SSH refused the last sign-in in Hosts, the attention list, or the unavailable
session card, and does not show the "The last sign-in was not accepted." notice when you retry.

## Details

In `crates/farhelm-helm/src/ssh_sign_in.rs:854-868`, `authentication_prompt` filters out host-key confirmations
(`yes/no` and `continue connecting`) and then only matches the words
`"password" | "passphrase" | "code" | "otp" | "totp" | "passcode"`.

OpenSSH FIDO2 (`ed25519-sk`/`ecdsa-sk` with `verify-required`) and PKCS#11 prompts use the format strings
`Enter PIN for %s key %s: ` and `Enter PIN for '%s': ` (verified in `/usr/bin/ssh`), which contain `"pin"` and none of
the matched words. Because `authentication_prompt(&prompt)` returns `false` at
`crates/farhelm-helm/src/ssh_sign_in.rs:1089`, `self.before_auth_answer` stays `None`, and the `SignInOutcome::Rejected`
check at `crates/farhelm-helm/src/ssh_sign_in.rs:418-423` never triggers even when SSH exits 255 with
`Permission denied (publickey).`. Farhelm supports security-key sign-in (`R-REZPK`, `R-CVWH9`).

To verify: add a PIN prompt case (for example, `Enter PIN for ED25519-SK key ...:`) to
`a_refusal_needs_an_authentication_answer_and_an_ssh_failure` in `crates/farhelm-helm/src/ssh_sign_in/tests.rs`.

Fix: add `"pin"` to the `matches!` list in `authentication_prompt` (`crates/farhelm-helm/src/ssh_sign_in.rs:864`);
host-key confirmations containing arbitrary hostnames like `pin` are already excluded by the `yes/no` /
`continue connecting` check above it.

- **Suggested bucket**: `other` (wording/diagnostic fidelity gap; SSH's raw error still displays where `R-H3RQE`
  requires it, with no security or data-loss impact).
- **Confidence**: confirmed (source inspection at `714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b` plus verification of
  OpenSSH prompt strings in `/usr/bin/ssh`).
- **Possible cover**: none (`CONTRACT/hosts-connection.md` `R-K0SBY` describes "password, passphrase or code" without
  stating that omitting security-key PIN prompts is an accepted gap).
- **Provenance**: trailing code review (`9fd21953..714c95a7`, `host-sign-in-and-stopped/f1`).

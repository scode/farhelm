# Launch progress summary omits the requirement to translate capacity codes

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Someone implementing launch progress from the product summary could show users a raw provider code instead of explaining
the delay.

## Details

Review report provision-2/l6 on 33d4dd79d463c78c8000cdfbb2b84495d5f077ac

R-XVXMX in CONTRACT/environments-sandbox-sessions.md:74–76 says “after that Tensorlake's reason for the wait, or that
the sandbox has yet to start if it gives none.” The detail at :460–462 says “with an escaped message” and “any reason
Tensorlake gives (known capacity codes in plain words)”. Showing no_resources_available verbatim satisfies the summary
alone but violates the detail. R-198J4 inherits this for Add. The current formatter complies
(crates/farhelm-helm/src/tensorlake/api.rs:229–238), as does the internal rule R-B0VDK. Specify escaped text with known
capacity codes in plain words in the product summary. Fix in this work per Checks beyond the verdicts.

Suggested bucket: other, contract discrepancy only.

Confidence: confirmed from text.

Possible cover: none

Proposed drop: none

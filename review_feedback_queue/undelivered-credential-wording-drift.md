# The spec quotes different words for an undelivered credential than Settings shows

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After replacing a credential that did not reach a host, the line on screen is worded differently from the exact line the
product spec quotes. The meaning is the same.

## Details

Bucket: `other`. Spec text and app wording disagree; behavior is unaffected.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-1/f7`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/settings/credentials.rs:658`.

Credentials::overview (credentials.rs:658) builds 'Saved, but couldn't deliver to {host}: {reason}'. R-GS2BM
(CONTRACT/environments-recipes.md:389) and its summary line (:63) quote `Saved; not delivered to <host>: <reason>` as
what a save reports. The test a_replacement_sends_only_the_secret_and_shows_the_hosts_it_did_not_reach asserts the new
words (crates/gui/farhelm-gui/src/settings/credential_tests.rs:1021) while its own description, which serves as the
specification, still gives the old ones (:974). No other code produces the quoted text; the wording last changed in
6add9ae0f (#5669).

Verify by searching for both phrases.

Fix: update R-GS2BM, its summary line and the test's description to the shipped words.

Confidence: confirmed from source.

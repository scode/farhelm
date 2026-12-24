# The Settings test for an unreadable SSH key checks only a missing one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. A test says it checks that Settings refuses a billed recipe build while Farhelm's SSH
key is unreadable, but it never tries that case.

## Details

Bucket: `other`. A small test gap; the product code is right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-4/l7`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/settings/recipe_tests.rs:1127`.

The docstring of without_a_readable_ssh_key_build_is_unavailable_and_says_why ends 'an unreadable key does the same with
its reason'. The body sends one account with ssh_key state not_created, asserts, and stops. The product code is right:
tensorlake_refusal (crates/gui/farhelm-gui/src/environment_ui.rs:175) refuses SshKeyStatus::Unavailable with a reason,
and Recipes uses it (recipes.rs:524). The launcher's an_unreadable_keys_reason_is_drawn_as_host_text
(crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs:459) does cover the unreadable state there, Build off and the
reason shown, through the same shared check. Only the Settings surface is unchecked. R-VBYPY
(CONTRACT/environments-recipes.md:556) names the Settings test among its enforcers.

How to verify: search crates/gui/farhelm-gui/src/settings/recipe_tests.rs for an ssh_key state of unavailable.

Fix: add the second case, or drop the claim.

Confidence: confirmed from source.

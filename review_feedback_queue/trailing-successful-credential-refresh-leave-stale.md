# A successful credential refresh can leave a stale failure and Retry in the recipe editor

Reviewed commit: fbf53fd977d2aab673a090894996b3bf4808a89b

## TLDR

Returning to Recipes while an earlier read is pending can leave an error beside a freshly loaded list.

## Details

Review environment-1/l8 at fbf53fd977d2aab673a090894996b3bf4808a89b

Source inspection resolves the overlap lead. Under crates/gui/farhelm-gui/src/, settings.rs:1211-1225 retains Recipes
and calls shown_again on return. settings/recipes.rs:572-578 and settings/recipes/editor/credentials.rs:246-248 send
another read on the same editor. settings/choices.rs:674 orders reads but does not wait to enqueue them. Both sends
clear unreadable before either reply (settings/named_credentials.rs:142). An earlier failure then sets unreadable, the
later success replaces only listed (:150-154), and :186-196 still shows the earlier failure. Clear unreadable on
successful completion too. Compare the sequential retry at settings/recipe_credential_tests.rs:332-352, where the
clearing send comes after the failure.

Suggested bucket: other, misleading status with usable choices. Confidence: confirmed by source for a transient first
failure followed by success.

Possible coverage: R-C5M7F requires refreshing on return and keeping previous choices on failure, with no stale failure
exception.

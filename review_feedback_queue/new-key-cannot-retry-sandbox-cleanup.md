# A leftover sandbox's cleanup cannot be retried after the user replaces the API key

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Deleting a leftover sandbox fails because Tensorlake rejects the API key. The user makes a new key for the same project
and saves it. Retry cleanup answers that the cleanup belongs to a different key, and to restore the key that started it.
That key no longer works, and Farhelm never shows it. The row stays with an error and a retry that cannot succeed, and
nothing says that restarting Farhelm would clear it.

## Details

`require_key` in `crates/farhelm-helm/src/tensorlake/orphans.rs:54-61` compares fingerprints of the key's text, so a new
key of the same project counts as another account. The refusal comes before Tensorlake is asked (about `:208-212`), and
the kept entry also hides the sandbox from the ordinary list.
`unfinished_cleanup_is_listed_and_retried_after_the_sandbox_is_gone` pins the refusal.

To verify, read `require_key`. A fix looks the sandbox up under the new key and lets the retry go on if that key can see
it. Otherwise it offers to dismiss the row, with a warning that snapshots may remain.

Confidence: confirmed from source. The likeliest route is a key that is revoked between the listing and the end of the
deletion, or replaced after any other failure.

Suggested bucket: `other`. It is a rare dead end, but the natural remedy is refused.

Possible cover: R-X5F51 specifies the refusal, and R-DNXCK's summary calls it a known gap. Its detail holds no reason
and no acceptance. The plan `replaced-key-keeps-sandboxes` leaves both rules as they are.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.

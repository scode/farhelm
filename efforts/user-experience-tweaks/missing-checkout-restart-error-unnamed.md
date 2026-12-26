# Restart of a session whose checkout folder is gone does not say which folder is missing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session works in a checkout that Farhelm made on an external disk. The disk is not plugged in and the user presses
Restart. They read "No such file or directory (os error 2)" and cannot tell whether the agent's program, the session or
the folder is meant. If they renamed or deleted the checkout folder, they read "allocated checkout identity no longer
matches (Missing)". A session in an ordinary folder gets a plain sentence in the same situation: "working directory does
not exist", with the path.

## Details

For the session that created the checkout, Restart runs `recover_checkout_destination`
(`crates/farhelm-supervisor/src/service/core.rs:13447-13460`) before the ordinary folder check (13724, whose wording is
at 4442), so the clear message is never reached. Inside it, `verified_root(plan)?` (10939) returns a bare I/O error for
a missing checkout root (`crates/farhelm-supervisor/src/working_copies.rs:1762-1768`), and line 10981 prints the
internal status name for a missing checkout. Nothing adds the path on the way to the app.

Two neighbouring refusals have the same problem, reached by a Restart with that names a conversation after a failed
clone: "checkout preparation is missing, incomplete or inconsistent; it will not be repeated" (about 10996) and
"checkout preparation is not Ready; restart will not repeat clone or hook" (about 13457).

A fix checks for a missing root and a missing checkout first and says "The checkout folder <path> no longer exists. Put
it back, or use Clone to start in a new checkout." It should not point to Replace, which starts in the same recorded
folder and fails too.

Confidence: confirmed from source, not run. Suggested bucket: other, because the refusal itself is right and nothing is
lost. R-2S528 requires the error for a vanished directory to name it, and the comment on Restart at about
`core.rs:13291` promises the same, so this departs from the specification. `recloned-checkout-refuses-restart.md` is
about a folder that exists and is not the recorded one. This came from the whole-product user-experience review.

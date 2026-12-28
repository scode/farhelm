# A browser link shown again after a separate SSH question never reappears

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If SSH repeats a browser address after the user answers a different question, the user no longer has a link to open and
sign-in can time out.

## Details

### Source from `ssh/l9`

Change under review: 183f3b1673eaedf8edeaf231b60823998df37356

Location: `crates/farhelm-helm/src/ssh_sign_in.rs:693-697`

Confirmed the lead by tracing one ordinary sign-in under CONTRACT/hosts-connection.md:856-862 (R-REZPK). In
crates/farhelm-helm/src/ssh_sign_in.rs:836-849 the first address opens a notice. Accepting an askpass question removes
that notice at 851-857. Answering it returns to the loop at 890-909. The watch still holds the previous address, so
691-698 suppresses its next identical appearance even with no check on screen. Verify by following the stored value and
notice lifetime through these branches. Deduplicate against the currently displayed check, keeping its deadline for
repeats and replacements, and allow redisplay after a helper question ends.

Suggested bucket: other, requires this particular interleaving within one SSH client and the user can retry.

Confidence: confirmed by source for this input sequence. No claim about frequency or observed server output.

Possible cover: none. R-REZPK limits replacements of an active notice and requires closing it on another question.

Proposed drop: none.

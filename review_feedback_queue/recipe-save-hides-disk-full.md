# A recipe that cannot be saved gives no reason and calls itself a Tensorlake recipe

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The machine that runs Farhelm has a full disk. The user saves a container recipe and reads "could not save the
Tensorlake recipe". They do not use Tensorlake, and nothing mentions the disk. They cannot tell what to fix.

## Details

Bucket: `other`. Storage failures are rare, and the form keeps what was typed.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`storage_failure` (`crates/farhelm-helm/src/environment/recipes.rs:1131`) writes the cause to the helm's log and sends
the fixed sentence. The callers at 1211 and 1252 say 'save the Tensorlake recipe' for every kind of recipe, and those at
1163 and 1184 say the same for reading.

Fix: say 'the recipe', and add a safe reason for the few causes a user can act on, a full disk and a read-only one.

Confidence: likely. The words and the missing reason are confirmed from source, also on the main branch checked while
recording. That a full disk reaches the user by this path was not run.

Possible cover: the queue's filter for rare diagnostics does not clearly match, because the wrong provider's name
appears on every such failure.

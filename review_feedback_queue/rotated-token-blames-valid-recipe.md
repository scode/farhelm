# Deleting a rotated-out token later makes connected hosts blame a valid recipe

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You rotate tokens in the ordinary way: create a new one, choose it in the recipe, and delete the old one, which Farhelm
allows because no recipe uses it any more. A sandbox that has stayed connected still holds the old choice. When you
later replace any other token it uses, Farhelm says it "could not resolve the recipe's Claude endpoint credential" and
marks the sandbox amber. The recipe is fine, the message does not name the missing token, and the token you just
replaced was not delivered either. Retry reconnects the sandbox and fixes it, but nothing says that the sandbox still
uses the recipe's earlier choices.

## Details

Example: a connected sandbox whose recipe uses `old` for Claude Code and `codex-api` for Codex. Create `new`, choose it
in the recipe, save, delete `old`. Then replace the value of `codex-api`.

A connected sandbox or container delivers the choices it connected with (the doc of `push_one`,
`crates/farhelm-helm/src/provisioning/credential_delivery.rs` about `:1440-1450`). `resolve_endpoint` and
`resolve_github` know the missing name and leave it out, saying "the recipe's" (`:2546-2603`). When either agent's
lookup fails, neither agent's entries are sent (`:2234-2242`), so the Codex replacement fails too.
`credential_delivery_tests.rs` pins the words and the sequence.

Fix: name the token and say that this host still uses the recipe's earlier choices until it reconnects, with Retry as
the way to do that. Better, when a held choice is no longer in the catalog, take up the recipe's current choices.

Confidence: confirmed from source and the pinning tests' text. Suggested bucket: `other`: several steps, each ordinary,
with a wrong diagnosis and a delayed token. Possible cover: R-JGYNP specifies keeping both agents' last credentials with
a warning per agent, and R-VWMFB that recipe edits wait for a connection. Neither accepts the wording.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.

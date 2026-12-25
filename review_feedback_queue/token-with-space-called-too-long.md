# A pasted token with a space in it is refused as if it were too long

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You copy a token from a terminal where it wrapped over two lines, or copy "Bearer" along with it, and save it in
Settings, Credentials. The refusal says "a token can contain at most 4096 visible ASCII characters". Your token has 60.
The field shows only dots, so you cannot see the stray space, and the message never mentions one.

## Details

`check_token` (`crates/farhelm-proto/src/recipes.rs:861-869`) gives one message for an empty token, one that is too long
and one with any character outside visible ASCII, a space included. `check_secret`
(`crates/farhelm-proto/src/credentials.rs:86-97`) trims only the ends. A paste with a line break inside becomes a paste
with a space inside (`crates/gui/farhelm-gui/src/components/text_input.rs:1428`). The credential editor shows the
message unchanged, and `settings/credential_tests.rs` pins it for a token with a space. The Tensorlake API key on the
same page has a clearer text, "at most 4096 visible ASCII characters with no spaces"
(`crates/farhelm-helm/src/tensorlake/config.rs:68`).

Fix: use separate fixed messages, for example "The token contains a space or line break. Paste only the token." and one
for the length. Neither reveals any of the value.

Confidence: confirmed from source. Suggested bucket: `other`: pasting again solves it. Possible cover: none found.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.

# An endpoint address with an underscore or a bad port is refused for the wrong reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You point Codex at `http://ollama_server:11434/v1`, or mistype the port as 114340. Farhelm answers "Codex: use an http
or https base URL without credentials, query or fragment". Your address is http and has none of those, so you check the
wrong things. Nothing says that underscores are not accepted in the name or that the port is out of range.

## Details

`check_base_url` (`crates/farhelm-proto/src/recipes.rs:800-857`) gives the same text (`SHAPE`, `:801`) for a wrong
scheme, a query or fragment, credentials, a character outside visible ASCII, a host name it does not accept and a port
outside 1 to 65535. Host names go through `check_tunnel_host` (`crates/farhelm-proto/src/recipes.rs:767-789`), which
allows only letters, digits and hyphens in each part. `check_credential_selections`
(`crates/farhelm-proto/src/credentials.rs:116-119`) only adds the agent's name. Recipes and Host settings share the
check.

Fix: separate fixed messages for the host name ("the host name can use only letters, digits, dots and hyphens") and the
port ("the port must be from 1 to 65535"); neither repeats what was typed. Consider accepting underscores, which
container and local network names often have.

Confidence: confirmed from source. Suggested bucket: `other`: a wrong diagnosis that blocks a setup step, with a
workaround. Possible cover: R-595EX says which addresses are accepted, not what the refusal says.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.

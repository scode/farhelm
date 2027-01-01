# Claude readiness can accept an undecodable supervisor home when the wrapper supplies another home

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A host whose home folder resolves to a name outside UTF-8 can pass Claude startup without the required path diagnostic
if the launch uses a different home.

## Details

Review report readiness-2/l4 on 49126312fd96d9ddd6adf0705ce73beb8be4ced5 (activated by
14328fabd160f851058a35bcb8d191f85986ad03)

crates/farhelm-supervisor/src/service/core.rs:7408-7412 keeps HOME as an OS path.
service/core/direct_agents.rs:2113-2134 canonicalizes it, checks directory type and ancestry, but only verifies the
project path as text. Trace a valid home alias pointing at an undecodable directory and a wrapper selecting a separate
ordinary home. direct_agent/claude-v2.mjs:243-259 validates only that effective home. The original target escapes the
R-A6JEC requirement to refuse undecodable symlink targets (direct_agent/CONTRACT.md:2089-2099,
CONTRACT/global.md:339-349 R-039HR). Validate both home spellings before shell startup and return a HOME-specific
encoding diagnostic. This is a consistency issue, no lossy path use established.

Suggested bucket: other, unusual host configuration. Confidence: confirmed by source for distinct supervisor and wrapped
homes.

Possible cover: none

Proposed drop: none

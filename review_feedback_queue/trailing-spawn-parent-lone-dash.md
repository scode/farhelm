# The new spawn contract wrongly requires an equals sign for a lone dash passed to --parent

Reviewed commit: 4a567706fb8dc330142b5ad4aae9cba29337d1ae

## TLDR

The written compatibility rule would reject an old spelling that the CLI still accepts and ignores.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-1/l5` at `CONTRACT/agent-cli-core.md:726`.

R-WFSX2 says “`--parent` is still accepted, hidden from help, and does nothing” (CONTRACT/agent-cli-core.md:170–172),
but adds “one that starts with a hyphen only as `--parent=-x`” at 726. A lone dash as a separate value is accepted.
crates/farhelm/src/main.rs:126–127 uses the ordinary Option<String> parser and 2060 ff ignores it. Cargo.lock:1099–1101
pins clap_builder 4.6.7. Its src/parser/parser.rs:131,148,213,291–310 takes a pending option value when no flag matches.
clap_lex 1.1.1 src/lib.rs:308–310,324–329,347–355 excludes a lone dash from escape, long and short flags. The cited
R-T5BK9 at crates/farhelm/src/agent/CONTRACT.md:162–165 lists “a bare `--prompt-file -`” as the exception, though its
detail at 529–530 says “clap takes a lone `-` as a value.” Clarify both rules to distinguish a lone dash from
option-like values and preserve the parser. The parsing cases at main.rs:4826–4845 cover an ordinary value only.

Suggested bucket: other, contract accuracy only.

Confidence: confirmed by source, no execution.

Possible cover: R-T5BK9 describes the underlying parser behavior but its exception is too narrow.

Proposed drop: none.

# Claude readiness counts digits in the product label as a second version

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A label containing a digit, such as an architecture designation, makes Farhelm reject an otherwise unambiguous supported
Claude version and recommend installing or updating it.

## Details

Review report launch-2/l11 on 181c18e1fa24a35425e53e3208daa1de0a754f12

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:2097–2099 (R-A6JEC) explicitly says to ignore the product
label. claude-v1.mjs:206–212 and the current claude-v2.mjs:217–223 count every whitespace-delimited word containing any
digit before checking version syntax. A label word containing digits need not be a version at all. Trace that count
through claude-v2.mjs:293–298 and claude/probe.rs:143–153 to the CLI refusal. claude-v1.test.mjs:509–530 distinguishes a
second actual version and prerelease, but the allowed labels contain no digits. Count version candidates independently
of ordinary label text while continuing to refuse multiple versions and prereleases. Keep the adapter versioning
contract.

Suggested bucket: other, compatibility with the documented label rule. No evidence of a current upstream label
triggering it.

Confidence: confirmed parser and contract discrepancy from source. No runtime observation.

Possible cover: none

Proposed drop: none

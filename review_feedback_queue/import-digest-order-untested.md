# Tests for refusing an unconfirmed import file before opening it would pass if it were opened first

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When you confirm an import, Farhelm promises to refuse any other file before opening it. It does so today, but the tests
that claim to check the order cannot notice if that changes, so a later edit could make Farhelm open and process an
unconfirmed file without any test failing.

## Details

Bucket: `other`. A test gap; the shipped order is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-config-2/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-XQSR9 states the order and cites the test; it does not cover the gap.
(crates/farhelm-helm/src/store/CONTRACT.md R-XQSR9)

Location: `crates/farhelm-helm/src/store/config_bundle.rs:5664`.

`load_config_bundle` compares the digest before `load_bundle` unpacks, opens and migrates the file
(`crates/farhelm-helm/src/store/config_bundle.rs:764-774`). `an_import_refuses_a_bundle_other_than_the_confirmed_one`
(5659-5684) says it checks refusal 'before anything is unpacked, even for a valid bundle' but passes only a valid export
with a wrong digest. If the comparison moved after `load_bundle`, the valid file would load and the answer would still
be DigestMismatch. The route test `an_import_of_a_file_other_than_the_inspected_one_is_refused_before_any_lock`
(`crates/farhelm-helm/src/config_routes_tests.rs:276-289`) also uses a valid export; it proves the order against locks,
not against unpacking. R-XQSR9 (`crates/farhelm-helm/src/store/CONTRACT.md`) states 'With a confirmed digest, any other
bundle is refused before unpacking' and cites the first test.

Verify by reading both fixtures: neither pairs a wrong digest with bytes that unpacking would refuse.

Fix: also load bytes that are not a gzip archive with a wrong digest and require DigestMismatch, which unpacking first
would turn into Malformed.

Confidence: confirmed from source; no test was run.

Possible cover: none known.

# The host length-limit test cannot notice an echoed path

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

A test says that an oversized Farhelm path or state folder is never echoed back in an error. For those two values part
of its check always passes, so an error that starts echoing the path through its surrounding context would go unnoticed.

## Details

Bucket: `other`. A test gap with no product defect behind it.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `helm-config/f3`

The host length-limit test's 'value is not repeated' check cannot fail for remote paths, because the value it plants
never contains the text it searches for

Location: `crates/farhelm-helm/src/store.rs:23507` (findings log line 17).

Commit: 8c3b48f69817c40514f329c61c1e01a2303597ce.

Details: host_values_over_the_length_limit_are_refused_everywhere ends with
assert!(!format!("{error:#}").contains("xx")). The destination fixture is a run of x, so the check works there. The path
fixture is long_path = format!("{}x", at("y")): a slash, 4,095 y characters and one x. It never contains 'xx', so for
every remote Farhelm path and remote state folder case (add, probed registration, ensure, and the ensure entry with a
trailing NUL) the assertion passes even if the whole path is in the error. The preceding assertion compares the typed
refusal's own text exactly, so a repeat inside HostStoreError itself would be caught; only a repeat in the anyhow
context around it is not. ensure_ssh_hosts adds such context ('checking entry {index}'), and neighbouring messages in
the same function do quote values. No such leak exists in the code at the range's end.

Verify: read the fixture; long_path has a single x.

Fix: build the path fixture from x after the slash, or search for a long run of the fixture's own fill character.

Suggested bucket: other. A test gap with no product defect behind it today. Confidence: confirmed by reading; the test
was not run or mutated.

possible_cover: none.

proposed_drop: none.

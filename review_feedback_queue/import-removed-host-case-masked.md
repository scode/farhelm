# The test for a remote host removed during an import passes only because another host was added

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test claims to show that importing a configuration is refused when a remote host disappeared after the import looked
at the list. It cannot show that, because in the same case a host was also added, which is refused on its own.

## Details

Bucket: `other`. A test gap; the shipped comparison is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-config-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/store/config_bundle.rs:5642`.

`an_import_refuses_when_the_remote_hosts_changed_since_they_were_locked` inserts new@added.example before both cases.
The 'removed' case passes expected = {`old_ssh`, 9999} (`config_bundle.rs:5642`) while the rows are {`old_ssh`, new}.
Weakening the production comparison from set equality (`config_bundle.rs:876`) to 'every row present was expected' still
refuses both cases, since new was never expected. The production check is an equality today and is correct.

Verify by reading: no other apply test passes a superset of the present hosts.

Fix: use {`old_ssh`, new, 9999} for the removed case, so only the missing host differs.

Confidence: confirmed from source; nothing was run.

Possible cover: none.

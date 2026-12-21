# Skipped rows in the bulk environment confirmation render raw row.host_name instead of full host identity

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81

## TLDR

In a mixed bulk Suspend or Stop and suspend confirmation dialog, skipped local sessions show raw "local" instead of
"Local (this machine)", and a skipped session with an empty host name renders an empty gap ("title — — reason") instead
of "Unknown host".

## Details

Bucket: `other`. From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Skipped rows in the bulk environment confirmation render raw row.host_name instead of full host identity ('Local (this machine)' / 'Unknown host')

Reviewer record `bulk-env-gui/f2` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:145`.

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: In a mixed bulk Suspend or Stop and suspend confirmation dialog, skipped local sessions show raw "local" instead
of "Local (this machine)", and a skipped session with an empty host name renders an empty gap ("title — — reason")
instead of "Unknown host".

Details:

- In `crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:145`, `Row::capture` sets
  `host_name: HostText::from_host(row.host_name.as_str())`, and `Rows::render` (`lines 835-845`) prints
  `.host(&row.title).text(" — ").host(&row.host_name).text(" — ").text(why)`.
- In contrast, `crates/gui/farhelm-gui/src/session_list/bulk.rs:321,344,1628` resolves locality with
  `row_marks::locality(row, collections) == Some(Locality::Local)`, formats the full host name via
  `identity::named(&row.host_name, local)` (turning local's `LOCAL_NAME` into `"Local (this machine)"` per
  `hosts/identity.rs:107-113`), and renders `"Unknown host"` when `row.host_name` is empty.
- Because marking a local session alongside a sandbox/container session is the primary mixed-selection case, skipped
  local rows display a different host name than the rest of the GUI (`R-MVW5B`).
- Fix: Compute `host_name: Option<HostText>` in `Row::capture` using `row_marks::locality` and `hosts::identity::named`,
  falling back to `"Unknown host"` in `Rows::render`, matching `bulk.rs`.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `bulk-env-gui/f2` (finding), group `bulk-env-gui`, findings log line 10

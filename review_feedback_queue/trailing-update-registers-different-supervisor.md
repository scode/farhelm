# A supervisor appearing during download can leave Update registering a different program from the one it installs

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

A host can end up using one Farhelm for its service and another for future connections and updates. The next update can
overwrite an unrelated copy on PATH.

## Details

The reviewer traced this behavior to an earlier change, 752a0a621a69a0ecf404960a924c22b177d7f5d7. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 752a0a621a69a0ecf404960a924c22b177d7f5d7. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l18` at `crates/farhelm-helm/src/provisioning/service.rs:3598–3605,3680–3691`.

Commit `752a0a621a69a0ecf404960a924c22b177d7f5d7` (pre-existing through d827e57d083be67685dee2e1e64ab8af48edb51c and
33df30317d3a2a8049fdba28b86fecfd8eb453c5).

Source only. For an SSH entry with no recorded executable (hosts.rs:1025, provisioning/service.rs:4624), an absent
supervisor leaves the probe by name but plans the private default (plan.rs:1147–1172,723–742). An older program on PATH
and an empty private location both pass the stopped check. If the supervisor starts during download,
backend.rs:1968–2000 resolves the PATH copy. The confirmation registers that path (service.rs:3598–3605,1658–1685,
store.rs:8940–8951) but executes the original private-path installation at service.rs:3329. The next plan uses the newly
recorded PATH location. Refuse changed coordinates and request a fresh plan before registering. Check an Absent to
Supervisor transition with two distinct paths against R-PHV9M and R-FPR86.

Suggested bucket: high, durable split installation and future updates directed at the wrong copy. No loss of user work
established.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.

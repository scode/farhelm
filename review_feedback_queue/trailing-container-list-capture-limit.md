# Large container lists hit the capture limit before Delete selects five names

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

For an image shared by many containers, Delete can report only an output-limit error and give no names to help clear the
blockage.

## Details

Review report recipes-1/f2 on 3b5a660dd1e638fcba2fc8b38f8888eed7997ccd

R-GR406 in crates/farhelm-helm/src/environment/CONTRACT.md:285-289,1207-1217 promises a bounded list. In
crates/farhelm-helm/src/environment/podman/build.rs:1086-1106 the changed command requests every full ID and name,
including stopped containers. At 1195-1204 the five-name limit runs only after complete capture. The ordinary command
route in environment/podman_probe.rs:1905-1920,1061-1094 rejects excess stdout under
provisioning/backend.rs:111,2841-2886,2956-2982,3237-3244. Even 1,000 rows of 64 ID bytes
(environment/podman.rs:2040-2047), one space, one name byte and LF exceed 65,536 bytes. The old ID-only listing was
smaller. This is separate from l11, which ruled out treating partial output as complete. Stream complete rows into a
bounded diagnostic sample and drain the rest, or request a limited sample and state that more users may exist. Preserve
refusal on actual command failure and never infer absence from a cut list. Check the production capture boundary as the
fake in environment/podman/failure_tests.rs:942-963 returns its listing directly.

Suggested bucket: other, rare diagnostic loss. Confidence: confirmed from source for a listing above the bound, no
runtime measurement.

Possible cover: R-GR406 has no size exception for a successful listing exceeding the local capture budget.

Proposed drop: none.
